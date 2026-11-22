//! TASK-1.4.8 — why does `spawn("/bin/sh")` return EACCES on the device?
//!
//! herdr-app's local-space terminal does `std::process::Command::new("/bin/sh")`
//! and the device answers `Permission denied (os error 13)`. Before we decide
//! whether that is fixable we need to know *which layer* says no:
//!
//!   * the file (mode 0755 root:shell — others can execute it), or
//!   * the app's mount namespace (/bin may not even be there → ENOENT), or
//!   * a seccomp filter installed by AppSpawn, which is the one layer that can
//!     turn `execve` into `EACCES` regardless of the path.
//!
//! Every test below runs inside the real HAP process (the ability entry point),
//! so it sees the sandbox, the uid and the seccomp filter that herdr-app sees.
//! Results go to hilog with the `herdr-probe` tag and the `spawn:` prefix:
//!
//!   hdc shell "hilog -r"; launch; hdc shell "hilog -x" | grep -a 'spawn:'
//!
//! The discriminator that separates "the path is not allowed" from "the syscall
//! is not allowed" is `execve("/definitely/not/here")`: a seccomp filter that
//! blocks exec returns EACCES for a path that does not exist either, while a
//! merely-unreachable path returns ENOENT.
//!
//! Nothing here is a fix. This module is evidence; it is called once from
//! `openharmony_app` before the UI is built and never again.

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_long, c_short};
use std::os::unix::fs::MetadataExt;

use crate::TAG;

extern "C" {
    fn execve(path: *const c_char, argv: *const *const c_char, envp: *const *const c_char) -> c_int;
    fn fork() -> c_int;
    fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
    fn _exit(code: c_int) -> !;
    fn access(path: *const c_char, mode: c_int) -> c_int;
    // Variadic, like libc's open(2): Rust rejects a fixed-arity definition of
    // the runtime `open` symbol.
    #[link_name = "open"]
    fn libc_open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn chmod(path: *const c_char, mode: u32) -> c_int;
    fn posix_spawn(
        pid: *mut c_int,
        path: *const c_char,
        file_actions: *const u8,
        attrp: *const u8,
        argv: *const *const c_char,
        envp: *const *const c_char,
    ) -> c_int;
    fn posix_spawn_file_actions_init(actions: *mut u8) -> c_int;
    fn getuid() -> u32;
    fn getgid() -> u32;
    // musl (the OHOS libc) exposes errno as `int *__errno_location(void)`;
    // `__errno` is a glibc macro and is NOT an exported symbol here. Reading the
    // pointer is async-signal-safe, which matters in the child after `fork()`.
    #[link_name = "__errno_location"]
    fn errno_ptr() -> *mut c_int;
    // Raw syscall, so we can also try `execveat` (281 on aarch64) and see
    // whether the filter keys on the syscall number.
    fn syscall(num: c_long, ...) -> c_long;
}

const AT_FDCWD: c_long = -100;
const SYS_EXECVEAT: c_long = 281;
const O_RDONLY: c_int = 0;
const O_RDWR: c_int = 2;
const O_NONBLOCK: c_int = 0o4000;
const F_GETFL: c_int = 3;
const F_SETFL: c_int = 4;

/// `struct pollfd`.
#[repr(C)]
struct PollFd {
    fd: c_int,
    events: c_short,
    revents: c_short,
}
const POLLIN: c_short = 1;
const AF_UNIX: c_int = 1;
const RTLD_DEFAULT: *mut std::os::raw::c_void = std::ptr::null_mut();
const SOCK_STREAM: c_int = 1;
const X_OK: c_int = 1;
const R_OK: c_int = 4;

/// A statically linked aarch64-ohos ELF (`int main(void){return 42;}`, 204 KB)
/// that the probe writes into its own sandbox. Executing it separates "the app
/// may not exec anything" from "the app may not exec system binaries".
static EXIT42: &[u8] = include_bytes!("../bin/exit42");

fn errno() -> i32 {
    unsafe { *errno_ptr() }
}

fn name(code: i32) -> &'static str {
    match code {
        0 => "OK",
        1 => "EPERM",
        2 => "ENOENT",
        5 => "EIO",
        8 => "ENOEXEC",
        13 => "EACCES",
        14 => "EFAULT",
        20 => "ENOTDIR",
        22 => "EINVAL",
        _ => "?",
    }
}

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
}

/// `fork()` + `execve()` in the child. Returns a human-readable outcome; the
/// child's exit code is the errno when the exec failed or the program's own
/// return value when it worked, so 42 vs 13 is unambiguous.
fn fork_exec(path: &str, argv: &[&str]) -> String {
    let cpath = cstr(path);
    let cargs: Vec<CString> = argv.iter().map(|a| cstr(a)).collect();
    let mut argp: Vec<*const c_char> = cargs.iter().map(|a| a.as_ptr()).collect();
    argp.push(std::ptr::null());
    let envs = [cstr("PATH=/bin:/system/bin"), cstr("HOME=/data/storage/el2/base/haps/entry/files")];
    let mut envp: Vec<*const c_char> = envs.iter().map(|e| e.as_ptr()).collect();
    envp.push(std::ptr::null());

    let pid = unsafe { fork() };
    if pid < 0 {
        let e = errno();
        return format!("fork failed: errno {e} {}", name(e));
    }
    if pid == 0 {
        // async-signal-safe only: execve, then _exit(errno).
        unsafe {
            execve(cpath.as_ptr(), argp.as_ptr(), envp.as_ptr());
            let e = *errno_ptr();
            _exit(if e == 0 { 199 } else { e });
        }
    }
    let mut status: c_int = 0;
    unsafe { waitpid(pid, &mut status, 0) };
    describe(status)
}

fn describe(status: c_int) -> String {
    let sig = status & 0x7f;
    if sig == 0 {
        let code = (status >> 8) & 0xff;
        match code {
            42 => "child exited 42 → EXEC SUCCEEDED".to_string(),
            13 => "child exited 13 → EACCES".to_string(),
            1 => "child exited 1 → EPERM".to_string(),
            2 => "child exited 2 → ENOENT".to_string(),
            8 => "child exited 8 → ENOEXEC".to_string(),
            199 => "child exited 199 → exec returned 0 (?)".to_string(),
            other => format!("child exited {other} (errno {other} {})", name(other)),
        }
    } else if sig == 0x7f {
        "child stopped".to_string()
    } else {
        format!("child KILLED by signal {sig}{}", if sig == 31 { " (SIGSYS — seccomp kill)" } else { "" })
    }
}

fn posix_spawn_report(path: &str, argv: &[&str]) -> String {
    let cpath = cstr(path);
    let cargs: Vec<CString> = argv.iter().map(|a| cstr(a)).collect();
    let mut argp: Vec<*const c_char> = cargs.iter().map(|a| a.as_ptr()).collect();
    argp.push(std::ptr::null());
    let envs = [cstr("PATH=/bin:/system/bin")];
    let mut envp: Vec<*const c_char> = envs.iter().map(|e| e.as_ptr()).collect();
    envp.push(std::ptr::null());

    // bionic's posix_spawn_file_actions_t is < 128 bytes; over-allocate and
    // zero so a null/empty action list is valid.
    #[repr(C, align(16))]
    struct Actions([u8; 256]);
    let mut actions = Actions([0u8; 256]);
    unsafe {
        posix_spawn_file_actions_init(actions.0.as_mut_ptr());
    }
    let mut pid: c_int = -1;
    let rc = unsafe {
        posix_spawn(
            &mut pid,
            cpath.as_ptr(),
            actions.0.as_ptr(),
            std::ptr::null(),
            argp.as_ptr(),
            envp.as_ptr(),
        )
    };
    if rc != 0 {
        return format!("posix_spawn returned {rc} {}", name(rc));
    }
    let mut status: c_int = 0;
    unsafe { waitpid(pid, &mut status, 0) };
    format!("spawned pid {pid}; {}", describe(status))
}

fn execveat_report(path: &str) -> String {
    let cpath = cstr(path);
    let cargs = [cstr("sh"), cstr("-c"), cstr("exit 42")];
    let mut argp: Vec<*const c_char> = cargs.iter().map(|a| a.as_ptr()).collect();
    argp.push(std::ptr::null());
    let envs = [cstr("PATH=/bin:/system/bin")];
    let mut envp: Vec<*const c_char> = envs.iter().map(|e| e.as_ptr()).collect();
    envp.push(std::ptr::null());

    let pid = unsafe { fork() };
    if pid < 0 {
        let e = errno();
        return format!("fork failed: errno {e} {}", name(e));
    }
    if pid == 0 {
        unsafe {
            syscall(
                SYS_EXECVEAT,
                AT_FDCWD,
                cpath.as_ptr(),
                argp.as_ptr(),
                envp.as_ptr(),
                0 as c_long,
            );
            let e = *errno_ptr();
            _exit(if e == 0 { 199 } else { e });
        }
    }
    let mut status: c_int = 0;
    unsafe { waitpid(pid, &mut status, 0) };
    describe(status)
}

fn read_status() -> String {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let mut out = Vec::new();
    for line in status.lines() {
        for key in ["Seccomp", "Seccomp_filters", "NoNewPrivs", "CapEff", "Uid", "Gid", "TracerPid"] {
            if line.starts_with(key) {
                out.push(line.trim().to_string());
            }
        }
    }
    out.join(", ")
}

fn mounts_of_interest() -> String {
    let info = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let mut hits = Vec::new();
    for line in info.lines() {
        let Some((_, tail)) = line.split_once(" - ") else { continue };
        let mount_point = line.split_whitespace().nth(4).unwrap_or("?");
        if ["/bin", "/system", "/vendor", "/data", "/storage"].contains(&mount_point) {
            hits.push(format!("{mount_point} [{tail}]"));
        }
    }
    if hits.is_empty() {
        "none of /bin /system /vendor /data /storage is a mount point".to_string()
    } else {
        hits.join("; ")
    }
}

fn dir_summary(path: &str) -> String {
    match std::fs::read_dir(path) {
        Ok(entries) => {
            let mut names: Vec<String> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            let total = names.len();
            names.truncate(12);
            format!("{} entries: {}", total, names.join(" "))
        }
        Err(e) => format!("ERR {e}"),
    }
}

/// Run every test once and log the transcript.
pub fn run() {
    let sandbox = std::env::var("HERDR_OHOS_ROOT")
        .unwrap_or_else(|_| "/data/storage/el2/base/haps/entry/files".to_string());
    let mut lines: Vec<String> = Vec::new();
    // Log every line as it is produced, not at the end: if a test crashes the
    // process we still keep the transcript up to that point.
    let mut push = |s: String| {
        log::info!("{} spawn: {}", TAG, s);
        lines.push(s);
    };
    push("begin".to_string());

    push(format!("uid={} gid={} cwd={:?}", unsafe { getuid() }, unsafe { getgid() }, std::env::current_dir().ok()));
    push(format!(
        "HOME env={:?} home_dir={:?} HERDR_OHOS_ROOT={:?}",
        std::env::var("HOME").ok(),
        std::env::home_dir(),
        std::env::var("HERDR_OHOS_ROOT").ok()
    ));
    for p in ["/storage/Users/currentUser", "/storage/Users/currentUser/.config", "/storage/Users/currentUser/.config/herdr-app"] {
        let cp = cstr(p);
        let rc = unsafe { access(cp.as_ptr(), X_OK) };
        let e = errno();
        push(format!("access {p} X_OK → {} (errno {e} {})", if rc == 0 { "OK".to_string() } else { format!("FAIL {e}") }, name(if rc == 0 { 0 } else { e })));
        match std::fs::metadata(p) {
            Ok(m) => push(format!("stat {p} → mode {:o} uid {} gid {}", m.mode(), m.uid(), m.gid())),
            Err(e) => push(format!("stat {p} → {e}")),
        }
    }
    push(format!("proc status: {}", read_status()));
    push(format!("mounts: {}", mounts_of_interest()));
    push(format!("readdir /bin: {}", dir_summary("/bin")));
    push(format!("readdir /system/bin (first 12): {}", dir_summary("/system/bin")));

    // 1. Is the path reachable at all from inside the sandbox?
    for (p, mode, label) in [
        ("/bin/sh", X_OK, "access /bin/sh X_OK"),
        ("/bin/sh", R_OK, "access /bin/sh R_OK"),
        ("/system/bin/sh", X_OK, "access /system/bin/sh X_OK"),
        ("/bin", X_OK, "access /bin X_OK"),
    ] {
        let cp = cstr(p);
        let rc = unsafe { access(cp.as_ptr(), mode) };
        let e = errno();
        push(format!("{label} → {} (errno {e} {})", if rc == 0 { "OK".to_string() } else { format!("FAIL {e}") }, name(if rc == 0 { 0 } else { e })));
    }

    // 2. Can we even open/read the ELF header (open is a different syscall than exec)?
    {
        let cp = cstr("/bin/sh");
        let fd = unsafe { libc_open(cp.as_ptr(), O_RDONLY, 0 as c_int) };
        if fd >= 0 {
            let mut magic = [0u8; 4];
            let n = unsafe { libc_read(fd, magic.as_mut_ptr() as *mut std::os::raw::c_void, 4) };
            unsafe { close(fd) };
            push(format!("open /bin/sh O_RDONLY → fd ok, read {n} bytes, magic {magic:02x?}"));
        } else {
            let e = errno();
            push(format!("open /bin/sh O_RDONLY → errno {e} {}", name(e)));
        }
    }

    // 3. THE discriminator: nonexistent path.
    push(format!("execve /definitely/not/here → {}", fork_exec("/definitely/not/here", &["sh"])));

    // 4. The real target, through the three libc entry points herdr could use.
    push(format!("fork+execve /bin/sh -c 'exit 42' → {}", fork_exec("/bin/sh", &["sh", "-c", "exit 42"])));
    push(format!("fork+execve /system/bin/sh -c 'exit 42' → {}", fork_exec("/system/bin/sh", &["sh", "-c", "exit 42"])));
    push(format!("execveat(AT_FDCWD, /bin/sh) → {}", execveat_report("/bin/sh")));
    push(format!("posix_spawn /bin/sh -c 'exit 42' → {}", posix_spawn_report("/bin/sh", &["sh", "-c", "exit 42"])));

    // 5. An app-owned static ELF written into our own sandbox, mode 0755.
    let exe = format!("{sandbox}/exit42");
    match std::fs::write(&exe, EXIT42) {
        Ok(()) => {
            let cp = cstr(&exe);
            let rc = unsafe { chmod(cp.as_ptr(), 0o755) };
            let e = errno();
            push(format!("wrote {exe} ({} bytes), chmod 0755 → {} (errno {e} {})", EXIT42.len(), if rc == 0 { "OK".to_string() } else { format!("FAIL {e}") }, name(e)));
            push(format!("fork+execve {exe} → {}", fork_exec(&exe, &["exit42"])));
            push(format!("posix_spawn {exe} → {}", posix_spawn_report(&exe, &["exit42"])));
        }
        Err(e) => push(format!("could not write {exe}: {e}")),
    }

    // 6. fork/exec from a plain libc path and from std::process (what herdr uses).
    {
        let pid = unsafe { fork() };
        if pid == 0 {
            unsafe { _exit(7) };
        }
        let mut status: c_int = 0;
        unsafe { waitpid(pid, &mut status, 0) };
        push(format!("bare fork()+_exit(7) → {}", describe(status)));
    }
    match std::process::Command::new("/bin/sh").arg("-c").arg("exit 42").output() {
        Ok(out) => push(format!("std::process::Command /bin/sh → status {:?}", out.status.code())),
        Err(e) => push(format!(
            "std::process::Command /bin/sh → {e} (kind {:?}, raw {:?})",
            e.kind(),
            e.raw_os_error()
        )),
    }
    match std::process::Command::new("/definitely/not/here").output() {
        Ok(out) => push(format!("std::process::Command /not/here → status {:?}", out.status.code())),
        Err(e) => push(format!("std::process::Command /not/here → {e} (raw {:?})", e.raw_os_error())),
    }

    // 7. Replicate herdr-core's `spawn_pipe` exactly: a socketpair on all three
    //    stdio fds, `env_clear` + explicit env, and an explicit cwd.
    let env: Vec<(&str, &str)> = vec![
        ("PATH", "/bin:/system/bin"),
        ("HOME", sandbox.as_str()),
        ("TERM", "xterm-256color"),
        ("TERM_PROGRAM", "Herdr"),
        ("HC_TERMINAL_ID", "hc1"),
        ("PWD", "/"),
    ];
    push(format!(
        "core spawn_pipe clone (/bin/sh, socketpair stdio, env_clear, cwd=/): {}",
        spawn_pipe_style("/bin/sh", &["-c", "exit 42"], &env, "/")
    ));

    // 7b. Which part of that env makes the shell behave differently?
    let variants: Vec<(&str, Vec<(&str, &str)>)> = vec![
        ("no env at all", vec![]),
        ("PATH only", vec![("PATH", "/bin:/system/bin")]),
        ("PATH+HOME", vec![("PATH", "/bin:/system/bin"), ("HOME", sandbox.as_str())]),
        ("PATH+HOME+TERM", vec![("PATH", "/bin:/system/bin"), ("HOME", sandbox.as_str()), ("TERM", "xterm-256color")]),
        (
            "core env",
            vec![
                ("PATH", "/bin:/system/bin"),
                ("HOME", sandbox.as_str()),
                ("TERM", "xterm-256color"),
                ("TERM_PROGRAM", "Herdr"),
                ("HC_TERMINAL_ID", "hc1"),
                ("PWD", "/"),
            ],
        ),
    ];
    for (label, vars) in &variants {
        push(format!("env {label} → {}", spawn_pipe_style("/bin/sh", &["-c", "echo hi; exit 42"], vars, "/")));
    }

    // 8. The same, but cwd is each folder a space may ask for: chdir's errno is
    //    what surfaces as `spawn_failed` when the folder is unreachable.
    for cwd in [
        "/",
        "",
        sandbox.as_str(),
        "/storage/Users/currentUser",
        "/storage/Users/currentUser/.config",
        "/data/app/el2/100/base/com.herdr.app/haps/entry/files",
        "/data/storage/el2/base",
        "/data/storage/el2",
        "/data/app/el1/bundle/public",
        "/system",
        "/storage",
        "/data",
        "/root",
        "/home",
        "/home/user",
        "/etc",
        "/data/service",
        "/data/app/el1/bundle",
    ] {
        let label = if cwd.is_empty() { "<empty>" } else { cwd };
        push(format!("cwd {label} → {}", spawn_pipe_style("/bin/sh", &["-c", "exit 42"], &env, cwd)));
    }
    // 8b. Whatever HOME actually is in this process (the app's `home()`), and a
    //     shell that stays, so a working cwd shows a greeting instead of a code.
    if let Some(h) = std::env::home_dir() {
        let h = h.to_string_lossy().into_owned();
        push(format!("cwd home_dir ({h}) → {}", spawn_pipe_style("/bin/sh", &["-c", "exit 42"], &env, &h)));
        push(format!("shell in home_dir ({h}) → {}", shell_greeting(&env, &h)));
    }
    push(format!("shell in sandbox ({sandbox}) → {}", shell_greeting(&env, sandbox.as_str())));

    // 9. Why is an app-owned ELF refused? A noexec mount and a signature policy
    //    both answer EACCES; a copy of the system shell tells them apart by
    //    whether the loader runs it at all.
    {
        let copy = format!("{sandbox}/shcopy");
        match std::fs::copy("/bin/sh", &copy) {
            Ok(n) => {
                let cp = cstr(&copy);
                let rc = unsafe { chmod(cp.as_ptr(), 0o755) };
                let e = errno();
                push(format!("copied /bin/sh → {copy} ({n} bytes), chmod 0755 → {} (errno {e} {})", if rc == 0 { "OK".to_string() } else { format!("FAIL {e}") }, name(e)));
                push(format!("fork+execve {copy} -c 'exit 42' → {}", fork_exec(&copy, &["sh", "-c", "exit 42"])));
            }
            Err(e) => push(format!("could not copy /bin/sh: {e}")),
        }
        push(format!("mountinfo /data rows: {}", mounts_with("/data/")));
        push(format!("mountinfo / rows: {}", mounts_with(" / ")));
    }

    // 9b. A non-shell system binary, to show the allowance is not about `sh`.
    push(format!("fork+execve /system/bin/ls / → {}", fork_exec("/system/bin/ls", &["/"])));
    push(format!("core spawn_pipe clone (/system/bin/ls) → {}", spawn_pipe_style("/system/bin/ls", &["/"], &env, "/")));

    // 9c. Is there a PTY API at all in this libc? A missing symbol answers
    //     "no" for good; a present one is tested against /dev/ptmx below.
    {
        let mut found = Vec::new();
        for name in ["openpty", "forkpty", "posix_openpt", "grantpt", "unlockpt", "ptsname"] {
            let c = cstr(name);
            let sym = unsafe { dlsym(RTLD_DEFAULT, c.as_ptr()) };
            found.push(format!("{name}={}", if sym.is_null() { "absent" } else { "present" }));
        }
        push(format!("libc PTY symbols: {}", found.join(", ")));
    }

    // 9d. openpty(): the call the desktop spawn path makes. `openpty` is present
    //     in this libc, so the pre-gate code compiles here — and this is the
    //     errno it would hand back.
    {
        let mut master: c_int = -1;
        let mut slave: c_int = -1;
        let rc = unsafe { openpty(&mut master, &mut slave, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) };
        let e = errno();
        push(format!("openpty() → rc {rc}, errno {e} {}", name(if rc == 0 { 0 } else { e })));
        let rc = unsafe { posix_openpt(O_RDWR) };
        let e = errno();
        push(format!("posix_openpt(O_RDWR) → {rc}, errno {e} {}", name(if rc == 0 { 0 } else { e })));
    }

    // 9e. A shell with no PTY: does it even say hello?
    push(format!("bare sh over the pipe (no -c, 1s) → {}", shell_greeting(&env, "/")));

    // 10. A PTY: the OHOS build falls back to a pipe pair when it has none.
    {
        let cp = cstr("/dev/ptmx");
        let fd = unsafe { libc_open(cp.as_ptr(), O_RDWR | 0o400, 0 as c_int) };
        let e = errno();
        if fd >= 0 {
            push(format!("open /dev/ptmx O_RDWR → fd {fd} OK (errno {e})"));
            unsafe { close(fd) };
        } else {
            push(format!("open /dev/ptmx O_RDWR → errno {e} {}", name(e)));
        }
        for p in ["/dev/pts", "/dev/pts/0"] {
            match std::fs::metadata(p) {
                Ok(m) => push(format!("stat {p} → {:?}", m.file_type())),
                Err(e) => push(format!("stat {p} → {e} (raw {:?})", e.raw_os_error())),
            }
        }
    }

    push("end".to_string());
}

extern "C" {
    fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
    fn openpty(master: *mut c_int, slave: *mut c_int, name: *mut c_char, termp: *mut std::os::raw::c_void, winp: *mut std::os::raw::c_void) -> c_int;
    fn posix_openpt(flags: c_int) -> c_int;
    fn poll(fds: *mut PollFd, n: u64, timeout: c_int) -> c_int;
    fn dlsym(handle: *mut std::os::raw::c_void, symbol: *const c_char) -> *mut std::os::raw::c_void;
    fn socketpair(domain: c_int, kind: c_int, protocol: c_int, sv: *mut c_int) -> c_int;
    fn dup(fd: c_int) -> c_int;
    #[link_name = "read"]
    fn libc_read(fd: c_int, buf: *mut std::os::raw::c_void, count: usize) -> isize;
}

/// herdr-core's `platform::spawn_pipe` (crates/herdr-core/src/platform/unix.rs),
/// copied call for call: one socketpair for stdin/stdout/stderr, `env_clear`
/// then the core's env, an explicit cwd, then `Command::spawn`.
fn spawn_pipe_style(program: &str, args: &[&str], env: &[(&str, &str)], cwd: &str) -> String {
    use std::os::fd::FromRawFd as _;
    let mut sv = [0 as c_int; 2];
    if unsafe { socketpair(AF_UNIX, SOCK_STREAM, 0, sv.as_mut_ptr()) } != 0 {
        let e = errno();
        return format!("socketpair failed errno {e} {}", name(e));
    }
    let (parent, child) = (sv[0], sv[1]);
    let (i, o, x) = unsafe { (dup(child), dup(child), dup(child)) };
    if i < 0 || o < 0 || x < 0 {
        let e = errno();
        return format!("dup failed errno {e} {}", name(e));
    }
    // The parent must not keep the peer end open, or reading for the child's
    // output would block on a shell that prints nothing.
    unsafe { close(child) };
    let mut cmd = std::process::Command::new(program);
    cmd.args(args).env_clear();
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.current_dir(cwd)
        .stdin(std::process::Stdio::from(unsafe { std::fs::File::from_raw_fd(i) }))
        .stdout(std::process::Stdio::from(unsafe { std::fs::File::from_raw_fd(o) }))
        .stderr(std::process::Stdio::from(unsafe { std::fs::File::from_raw_fd(x) }));
    let result = match cmd.spawn() {
        Ok(mut child) => {
            let status = child.wait();
            // The child's stderr shares this socketpair: whatever it said is here.
            let flags = unsafe { fcntl(parent, F_GETFL) };
            unsafe { fcntl(parent, F_SETFL, flags | O_NONBLOCK) };
            let mut buf = [0u8; 512];
            let n = unsafe { libc_read(parent, buf.as_mut_ptr() as *mut std::os::raw::c_void, buf.len()) };
            let said = if n > 0 { String::from_utf8_lossy(&buf[..n as usize]).replace('\n', " | ") } else { String::new() };
            match status {
                Ok(s) => format!("child exited {:?} → EXEC SUCCEEDED, said={said:?}", s.code()),
                Err(e) => format!("wait failed: {e}, said={said:?}"),
            }
        }
        Err(e) => format!("spawn → {e} (kind {:?}, raw {:?})", e.kind(), e.raw_os_error()),
    };
    unsafe { close(parent) };
    result
}

/// Runs a bare `sh` (no `-c`) over the core's pipe and reports what it says
/// within a second: an interactive shell on a tty prints a prompt, one whose
/// stdin is a pipe prints nothing and waits.
fn shell_greeting(env: &[(&str, &str)], cwd: &str) -> String {
    use std::os::fd::FromRawFd as _;
    let mut sv = [0 as c_int; 2];
    if unsafe { socketpair(AF_UNIX, SOCK_STREAM, 0, sv.as_mut_ptr()) } != 0 {
        let e = errno();
        return format!("socketpair failed errno {e} {}", name(e));
    }
    let (parent, child) = (sv[0], sv[1]);
    let (i, o, x) = unsafe { (dup(child), dup(child), dup(child)) };
    unsafe { close(child) };
    let mut cmd = std::process::Command::new("/bin/sh");
    cmd.arg("-i").env_clear();
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.current_dir(cwd)
        .stdin(std::process::Stdio::from(unsafe { std::fs::File::from_raw_fd(i) }))
        .stdout(std::process::Stdio::from(unsafe { std::fs::File::from_raw_fd(o) }))
        .stderr(std::process::Stdio::from(unsafe { std::fs::File::from_raw_fd(x) }));
    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(e) => return format!("spawn → {e} (raw {:?})", e.raw_os_error()),
    };
    let mut pfd = PollFd { fd: parent, events: POLLIN, revents: 0 };
    let ready = unsafe { poll(&mut pfd, 1, 1000) };
    let mut said = String::new();
    if ready > 0 {
        let mut buf = [0u8; 256];
        let n = unsafe { libc_read(parent, buf.as_mut_ptr() as *mut std::os::raw::c_void, buf.len()) };
        if n > 0 {
            said = String::from_utf8_lossy(&buf[..n as usize]).replace('\n', " | ");
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    unsafe { close(parent) };
    format!("said={said:?}")
}

/// Every mountinfo row whose device or mount point mentions `needle`.
fn mounts_with(needle: &str) -> String {
    let info = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let mut hits = Vec::new();
    for line in info.lines() {
        if !line.contains(needle) {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        let device = fields.first().copied().unwrap_or("?");
        let mount_point = fields.get(4).copied().unwrap_or("?");
        let options = fields.get(5).copied().unwrap_or("?");
        hits.push(format!("{mount_point} dev {device} opts [{options}]"));
    }
    if hits.is_empty() {
        format!("no row mentions {needle}")
    } else {
        hits.join("; ")
    }
}
