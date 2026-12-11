//! `hishell-probe` — facts about the HarmonyOS terminal app's sandbox.
//!
//! Build for `aarch64-unknown-linux-ohos`, push it to the device, run it *from
//! the terminal app* (not `hdc shell` — different sandbox), paste output back.
//!
//! Every line is a measurement; no conclusions, no inference from `hdc shell`.

use std::collections::BTreeMap;
use std::ffi::{CStr, CString};
use std::fs;
use std::os::fd::{FromRawFd, RawFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn main() {
    println!("== hishell-probe ==");
    if std::env::args().any(|a| a == "--reexec") {
        println!("  reexec-ok pid={}", std::process::id());
        return;
    }
    who();
    tty();
    pty();
    spawning();
    exec_from_home();
    unix_socket();
    tcp_socket();
    tools();
    ssh();
    println!("== end ==");
}

fn who() {
    println!("\n-- who --");
    println!(
        "  pid={} ppid={} uid={} euid={} gid={}",
        std::process::id(),
        unsafe { libc::getppid() },
        unsafe { libc::getuid() },
        unsafe { libc::geteuid() },
        unsafe { libc::getgid() }
    );
    let cwd = std::env::current_dir().map(|p| p.display().to_string()).unwrap_or("?".into());
    println!("  cwd={cwd}");
    println!("  uname={}", uname().unwrap_or_else(|e| e.to_string()));
    for (k, v) in env() {
        println!("  env {k}={v}");
    }
    for line in fs::read_to_string("/proc/self/status").unwrap_or_default().lines() {
        let t = line.trim();
        if t.starts_with("Seccomp") || t.starts_with("CapEff") || t.starts_with("CapPrm") || t.starts_with("NoNewPrivs") {
            println!("  {t}");
        }
    }
    match fs::read_to_string("/proc/self/mountinfo") {
        Ok(s) => {
            let home = std::env::var("HOME").unwrap_or_default();
            for line in s.lines() {
                if (!home.is_empty() && line.contains(&home)) || line.contains(" /data ") {
                    println!("  mount {}", shorten(line));
                }
            }
        }
        Err(e) => println!("  mountinfo: {e}"),
    }
}

fn env() -> BTreeMap<String, String> {
    std::env::vars().collect()
}

fn uname() -> Result<String, std::io::Error> {
    let mut u: libc::utsname = unsafe { std::mem::zeroed() };
    if unsafe { libc::uname(&mut u) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    let s = |a: &[libc::c_char]| unsafe { CStr::from_ptr(a.as_ptr()) }.to_string_lossy().into_owned();
    Ok(format!("{} {} {} {}", s(&u.sysname), s(&u.release), s(&u.machine), s(&u.version)))
}

fn shell() -> String {
    for p in ["/bin/sh", "/system/bin/sh", "/usr/bin/sh", "/vendor/bin/sh"] {
        if fs::metadata(p).is_ok() {
            return p.to_string();
        }
    }
    "sh".to_string()
}

fn tty() {
    println!("\n-- tty --");
    for fd in [0, 1, 2] {
        let tty = unsafe { libc::isatty(fd) } == 1;
        let name = if tty {
            let p = unsafe { libc::ttyname(fd) };
            if p.is_null() {
                "?".to_string()
            } else {
                unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
            }
        } else {
            "-".into()
        };
        println!("  fd{fd}: isatty={tty} name={name}");
    }
    let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
    let r = unsafe { libc::ioctl(0, libc::TIOCGWINSZ as _, &mut ws) };
    println!(
        "  TIOCGWINSZ: r={r} errno={} rows={} cols={} xpix={} ypix={}",
        errno(),
        ws.ws_row,
        ws.ws_col,
        ws.ws_xpixel,
        ws.ws_ypixel
    );
    println!(
        "  getsid={} getpgid={} tcgetpgrp={}",
        unsafe { libc::getsid(0) },
        unsafe { libc::getpgid(0) },
        unsafe { libc::tcgetpgrp(0) }
    );
    for p in ["/dev/ptmx", "/dev/pts", "/dev/tty"] {
        println!("  {p}: {}", match fs::metadata(p) {
            Ok(m) => format!("mode={:o} uid={} gid={}", m.mode(), m.uid(), m.gid()),
            Err(e) => e.to_string(),
        });
    }
    if let Ok(rd) = fs::read_dir("/dev/pts") {
        let names: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned())).take(12).collect();
        println!("  ls /dev/pts: {names:?}");
    }
    // Raw mode on this very terminal: what a TUI does to read keys.
    let mut t: libc::termios = unsafe { std::mem::zeroed() };
    if unsafe { libc::tcgetattr(0, &mut t) } == 0 {
        let before = t;
        unsafe { libc::cfmakeraw(&mut t) };
        let set = unsafe { libc::tcsetattr(0, libc::TCSADRAIN, &t) };
        let mut back: libc::termios = unsafe { std::mem::zeroed() };
        let re = unsafe { libc::tcgetattr(0, &mut back) };
        let changed = re == 0 && back.c_lflag != before.c_lflag;
        unsafe { libc::tcsetattr(0, libc::TCSADRAIN, &before) };
        println!("  raw-mode: set={set} reread={re} lflag-changed={changed} errno={}", errno());
    } else {
        println!("  raw-mode: tcgetattr failed errno={}", errno());
    }
}

fn pty() {
    println!("\n-- pty --");
    let master = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY) };
    if master < 0 {
        println!("  posix_openpt: FAIL errno={} ({})", errno(), errtext());
        return;
    }
    println!("  posix_openpt: ok fd={master}");
    let granted = unsafe { libc::grantpt(master) };
    let unlocked = unsafe { libc::unlockpt(master) };
    let name = unsafe { libc::ptsname(master) };
    let path = if name.is_null() {
        "?".to_string()
    } else {
        unsafe { CStr::from_ptr(name) }.to_string_lossy().into_owned()
    };
    println!("  grantpt={granted} unlockpt={unlocked} errno={} pts={path}", errno());
    let slave = unsafe { libc::open(name.cast(), libc::O_RDWR | libc::O_NOCTTY) };
    if slave < 0 {
        println!("  open(slave): FAIL errno={} ({})", errno(), errtext());
        return;
    }
    println!("  open(slave): ok fd={slave}");
    let mut ws = libc::winsize { ws_row: 24, ws_col: 80, ws_xpixel: 0, ws_ypixel: 0 };
    let sized = unsafe { libc::ioctl(master, libc::TIOCSWINSZ as _, &mut ws) };
    println!("  TIOCSWINSZ(master)={sized} errno={}", errno());
    // A child in the pty, the way a terminal multiplexer starts a shell.
    let s0 = unsafe { libc::dup(slave) };
    let s1 = unsafe { libc::dup(slave) };
    let mut cmd = Command::new(shell());
    cmd.args(["-c", "tty; stty size; echo PTY-CHILD-OK"])
        .stdin(unsafe { Stdio::from_raw_fd(s0) })
        .stdout(unsafe { Stdio::from_raw_fd(s1) })
        .stderr(unsafe { Stdio::from_raw_fd(slave) });
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    match cmd.spawn() {
        Ok(mut child) => {
            let out = read_master(master, Duration::from_secs(3));
            let status = child.wait().map(|s| format!("{s:?}")).unwrap_or("?".into());
            println!("  pty-child: status={status} output={out:?}");
        }
        Err(e) => println!("  pty-child: spawn FAIL {e} errno={}", errno()),
    }
    unsafe { libc::close(master) };
}

fn read_master(fd: RawFd, within: Duration) -> String {
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) };
    let mut out = String::new();
    let started = Instant::now();
    let mut buf = [0u8; 4096];
    while started.elapsed() < within {
        let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        let ready = unsafe { libc::poll(&mut pfd, 1, 100) };
        if ready > 0 {
            let n = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) };
            if n > 0 {
                out.push_str(&String::from_utf8_lossy(&buf[..n as usize]));
            } else if n == 0 {
                break;
            }
        }
    }
    out.trim_end().to_string()
}

fn spawning() {
    println!("\n-- spawning --");
    let sh = shell();
    println!("  shell={sh}");
    match Command::new(&sh).args(["-c", "echo spawn-ok; id -u; pwd"]).output() {
        Ok(o) => println!(
            "  spawn: code={:?} stdout={:?} stderr={:?}",
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).trim(),
            String::from_utf8_lossy(&o.stderr).trim()
        ),
        Err(e) => println!("  spawn: FAIL {e} errno={}", errno()),
    }
}

fn exec_from_home() {
    println!("\n-- exec from HOME --");
    let me = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            println!("  current_exe: {e}");
            return;
        }
    };
    let home = std::env::var("HOME").unwrap_or_else(|_| "/data/local/tmp".into());
    for dir in [home.clone(), "/data/local/tmp".to_string()] {
        let dst = format!("{dir}/hishell-probe-reexec");
        if let Err(e) = fs::copy(&me, &dst) {
            println!("  copy -> {dst}: FAIL {e}");
            continue;
        }
        let _ = unsafe { libc::chmod(CString::new(dst.clone()).unwrap().as_ptr(), 0o755) };
        match Command::new(&dst).arg("--reexec").output() {
            Ok(o) if o.status.success() => {
                println!("  exec {dst}: ok {:?}", String::from_utf8_lossy(&o.stdout).trim())
            }
            Ok(o) => println!(
                "  exec {dst}: FAIL code={:?} stderr={:?}",
                o.status.code(),
                String::from_utf8_lossy(&o.stderr).trim()
            ),
            Err(e) => println!("  exec {dst}: FAIL {e} errno={}", errno()),
        }
        let _ = fs::remove_file(&dst);
    }
}

fn unix_socket() {
    println!("\n-- unix socket --");
    let dir = std::env::var("HOME").unwrap_or_else(|_| "/data/local/tmp".into());
    let path = format!("{dir}/.hishell-probe.sock");
    let _ = fs::remove_file(&path);
    let srv = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0) };
    if srv < 0 {
        println!("  socket: FAIL errno={} ({})", errno(), errtext());
        return;
    }
    let mut addr: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    addr.sun_family = libc::AF_UNIX as _;
    for (i, b) in path.as_bytes().iter().enumerate().take(addr.sun_path.len() - 1) {
        addr.sun_path[i] = *b as libc::c_char;
    }
    let len = (std::mem::size_of::<libc::sa_family_t>() + path.len() + 1) as libc::socklen_t;
    let bind = unsafe { libc::bind(srv, (&addr as *const libc::sockaddr_un).cast(), len) };
    let listen = unsafe { libc::listen(srv, 8) };
    println!("  bind {path}: {bind} listen: {listen} errno={}", errno());
    if bind != 0 {
        unsafe { libc::close(srv) };
        return;
    }
    let cli = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0) };
    let conn = unsafe { libc::connect(cli, (&addr as *const libc::sockaddr_un).cast(), len) };
    println!("  connect: {conn} errno={}", errno());
    if conn == 0 {
        let wrote = unsafe { libc::write(cli, b"ping".as_ptr().cast(), 4) };
        let mut peer_addr: libc::sockaddr_un = unsafe { std::mem::zeroed() };
        let mut alen = std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t;
        let peer = unsafe { libc::accept(srv, (&mut peer_addr as *mut libc::sockaddr_un).cast(), &mut alen) };
        let mut buf = [0u8; 8];
        let got = if peer >= 0 { unsafe { libc::read(peer, buf.as_mut_ptr().cast(), buf.len()) } } else { -1 };
        let n = got.max(0) as usize;
        println!("  roundtrip: wrote={wrote} accept={peer} read={got} bytes={:?}", String::from_utf8_lossy(&buf[..n]));
        unsafe { libc::close(peer) };
    }
    unsafe { libc::close(cli) };
    unsafe { libc::close(srv) };
    let _ = fs::remove_file(&path);
}

fn tcp_socket() {
    println!("\n-- tcp loopback --");
    let srv = unsafe { libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0) };
    let mut addr: libc::sockaddr_in = unsafe { std::mem::zeroed() };
    addr.sin_family = libc::AF_INET as _;
    addr.sin_addr.s_addr = u32::from_ne_bytes([127, 0, 0, 1]);
    addr.sin_port = 0;
    let alen = std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t;
    let bind = unsafe { libc::bind(srv, (&addr as *const libc::sockaddr_in).cast(), alen) };
    let listen = unsafe { libc::listen(srv, 4) };
    let mut got_addr: libc::sockaddr_in = unsafe { std::mem::zeroed() };
    let mut glen = alen;
    unsafe { libc::getsockname(srv, (&mut got_addr as *mut libc::sockaddr_in).cast(), &mut glen) };
    println!("  bind={bind} listen={listen} port={} errno={}", u16::from_be(got_addr.sin_port), errno());
    if bind == 0 && listen == 0 {
        let cli = unsafe { libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0) };
        let conn = unsafe { libc::connect(cli, (&got_addr as *const libc::sockaddr_in).cast(), glen) };
        println!("  connect 127.0.0.1: {conn} errno={}", errno());
        unsafe { libc::close(cli) };
    }
    unsafe { libc::close(srv) };
}

fn tools() {
    println!("\n-- tools on PATH --");
    let path = std::env::var("PATH").unwrap_or_default();
    println!("  PATH={path:?}");
    let mut dirs: Vec<String> = path.split(':').filter(|d| !d.is_empty()).map(|d| d.to_string()).collect();
    for d in ["/system/bin", "/system/xbin", "/vendor/bin", "/usr/bin", "/bin", "/data/local/tmp", "/usr/local/bin"] {
        if !dirs.iter().any(|x| x == d) {
            dirs.push(d.to_string());
        }
    }
    println!("  searched dirs={dirs:?}");
    for name in [
        "ssh", "scp", "sftp", "ssh-keygen", "git", "curl", "wget", "python3", "python", "node", "npm", "bash", "zsh",
        "fish", "tar", "gzip", "rsync", "tmux", "screen", "rg", "grep", "sed", "awk", "find", "make", "cargo", "rustc",
        "cc", "clang", "openssl", "nc", "env", "stty", "tty", "uname", "id",
    ] {
        let found = dirs.iter().map(|d| format!("{d}/{name}")).find(|p| fs::metadata(p).map(|m| m.is_file()).unwrap_or(false));
        match found {
            Some(p) => println!("  {name}: {p}"),
            None => println!("  {name}: -"),
        }
    }
}

fn ssh() {
    println!("\n-- ssh --");
    for args in [vec!["-V"], vec!["-G", "example.invalid"]] {
        match Command::new("ssh").args(&args).output() {
            Ok(o) => println!(
                "  ssh {args:?}: code={:?} stdout={:?} stderr={:?}",
                o.status.code(),
                shorten(&String::from_utf8_lossy(&o.stdout)),
                shorten(&String::from_utf8_lossy(&o.stderr))
            ),
            Err(e) => println!("  ssh {args:?}: FAIL {e} errno={}", errno()),
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let dir = format!("{home}/.ssh");
        let listed = fs::read_dir(&dir)
            .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned())).collect::<Vec<_>>())
            .unwrap_or_else(|e| vec![format!("<{e}>")]);
        println!("  ~/.ssh: {listed:?}");
    }
}

fn errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

fn errtext() -> String {
    std::io::Error::last_os_error().to_string()
}

fn shorten(s: &str) -> String {
    let s = s.replace('\n', "\\n");
    if s.chars().count() > 300 { s.chars().take(300).collect::<String>() + "…" } else { s }
}
