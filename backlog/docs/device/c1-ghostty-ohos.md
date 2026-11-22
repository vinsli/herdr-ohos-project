# C1 探针：`ghostty-sys` 能否为 `aarch64-unknown-linux-ohos` 产出可链接的 Zig/C 库

> 任务来源：`backlog 1.1.10`，`spike-report.md` 的**条件 C1**（1.2 的硬前置）。
> 约束（本文件遵守）：实验全部在 `/tmp/c1`；未修改 `herdr-app` 任何被 git 跟踪的文件（末尾 `git status --porcelain` 为空）；
> 未修改 `~/Documents/github/gpui-ohos`。

- 日期：2026-11-20
- 机器：macOS（Apple Silicon），Zig `0.16.0`（`~/.local/zig-0.16.0/zig`，不在 PATH）
- NDK：`/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/native`

---

> **⚠ 2026-11-20 编排者更正**：本文 §7/§8 关于「本机没有 OHOS rust std、需要 ohrs」的判断**已过期**。
> 实测 `~/.rustup/toolchains/nightly-2026-11-12-aarch64-apple-darwin/lib/rustlib/aarch64-unknown-linux-ohos/lib/` 下有 27 个 `.rlib`（2026-11-19 23:32），
> 且 `cargo check --target aarch64-unknown-linux-ohos` 对一个 `Vec`/`std::env` 的最小 crate 返回 `Finished dev profile`（EXIT=0）。
> 即 **OHOS std 在该 nightly 上可用，不必依赖 ohrs**；`cargo build --target aarch64-unknown-linux-ohos` 属于 1.2 可直接尝试的动作，不再是"缺前提"。
> 另注：`rustup toolchain list` 为空是因为本机 rustup 的 home 非默认位置，不代表没有 toolchain。


## 0. 一句话结论

**可（有条件）**：Zig 0.16 **原生认识** `aarch64-linux-ohos` ABI，`libghostty-vt.a` 能编出来，并且能被 OHOS NDK 的
`aarch64-unknown-linux-ohos-clang` 链进 **PIE 可执行文件 / 共享库**（musl 解释器），无需 `-lc++` 手工补。

**判据一行**：`zig build -Demit-lib-vt -Dtarget=aarch64-linux-ohos` 的退出码 0，且
`aarch64-unknown-linux-ohos-clang main.o libghostty-vt.a -o c1probe` 退出码 0、产物 `file` 为
`ELF 64-bit LSB pie executable, ARM aarch64, ... interpreter /lib/ld-musl-aarch64.so.1`。

**代价**（必须在 1.2 里付）：3 处 vendor 补丁（每处 1–3 行，`ghostty` 的 `src/build/*.zig`）+ 1 处 Zig 标准库 1 行补丁（`std/c.zig`）+ 2 个环境变量。
本文 §6 给出可直接落地的 diff，§7 给出不落这些补丁的替代路线（已实测失败，附原始报错）。

Rust 侧不在 C1 判定范围内：`aarch64-unknown-linux-ohos` 不是 rustup 标准 target（`rustup target list | grep -i ohos` 为空，本机 `rustup toolchain list` 也为空、`~/.ohrs` 不存在），
需要 `ohrs` 提供 std —— 这是 C2/工具链问题，**不是 Zig 失败的证据**。

---

## 1. 结论 / 条件矩阵

| 环节 | 结论 | 证据 |
| --- | --- | --- |
| Zig 认不认 OHOS target | **认**（`abi` 枚举含 `ohos` / `ohoseabi`） | §3 |
| Zig 自带 OHOS libc 头/crt | **不带**，必须外部给 `libc` 配置 | §3、§4 |
| 全量 `libghostty-vt`（含 simdutf/highway）交叉编译 | **成功**，EXIT=0，19.2 MB `.a` + 10 MB `.so` | §5.6 |
| NDK clang 链接静态库 → PIE exe | **成功**，无 `-lc++` | §5.7 |
| NDK clang 链接静态库 → shared lib | **成功** | §5.7 |
| 动态链接（`-lghostty-vt`） | **成功**，`NEEDED` = `libghostty-vt.so.0` + `libc.so` | §5.7 |
| `cargo build --target aarch64-unknown-linux-ohos` 真的跑通 | **本机未验证**（缺 rust std / ohrs），C1 只判 Zig/C 半边 | §8 |
| 纯 Rust 网格（C1'）必要性 | **不需要**，但量化代价留档备查 | 附录 A |

---

## 2. 环境事实（实测，不是假设）

| 项 | 实测值 |
| --- | --- |
| Zig | `0.16.0`，`~/.local/zig-0.16.0/zig`（**不在 PATH**，`build.rs` 用 `ZIG` 环境变量能找到） |
| NDK sysroot | `.../openharmony/native/sysroot` |
| NDK clang | `.../native/llvm/bin/aarch64-unknown-linux-ohos-clang`（clang-15；**注意**不是 `aarch64-linux-ohos-clang`） |
| NDK 头文件 | `sysroot/usr/include/`（`string.h`、`strings.h`…）+ `sysroot/usr/include/aarch64-linux-ohos/{asm,bits}` |
| NDK crt/lib | `sysroot/usr/lib/aarch64-linux-ohos/{crt1.o,crti.o,crtn.o,libc.a,libc.so}` |
| `libc.so` 形态 | `ELF 64-bit LSB shared object, ARM aarch64, static-pie linked, stripped`；含 `.note.ohos.ident` 段与 `OHOS` 标记；头文件（`malloc.h`/`pthread.h`/`signal.h`/`unistd.h`）是 **musl** 系 |
| NDK 里有没有 libc++ | `sysroot/usr/lib/*/` 下 **没有**；`native/llvm/lib/aarch64-linux-ohos/` 下有 `libc++.a`、`libc++_shared.so`、`libc++abi.a`、`c++/` 子目录（clang driver 自己会加） |
| NDK 内建 builtins | `native/llvm/lib/clang/15.0.4/lib/aarch64-linux-ohos/libclang_rt.builtins.a` |
| vendor/ghostty | HEAD = `291fd05`，138 MB，`zig-pkg/`（32 MB）已在树内，构建**不需要联网** |
| rust 侧 | `rustup target list \| grep -i ohos` → 空；`rustup toolchain list` → 空；`~/.ohrs` → 不存在 |

---

## 3. Zig 0.16 的 target 支持矩阵

`zig targets` 输出的 `abi` 列表里**有** `ohos` 和 `ohoseabi`（同列表还有 musl/musleabi/gnu/gnueabi/android/msvc/…）。

| 组合 | Zig 是否接受 | 能否产出可用库 | 备注 |
| --- | --- | --- | --- |
| `aarch64-linux-ohos` | ✅ 接受（内部 triple `aarch64-unknown-linux5.10.0-ohos`） | ✅ **本报告验证通过** | 需外部 `libc` 配置 + PIC + stdlib 补丁 |
| `aarch64-linux-musl` / `aarch64-linux-gnu` | ✅ 接受 | ❌ 未采用 | ABI 不对：产出的 `.a` 里 C 运行时约定按 musl/glibc 走，和 OHOS 的 `libc.so`（带 `.note.ohos.ident`）不匹配；且 zig 的 musl 会自带 libc 头，绕开 NDK sysroot，等于用错 libc 版本——所以直接选 `ohos` 而不是拿 musl 冒充 |
| `aarch64-linux-ohos` + `--sysroot <NDK>` | ✅ 接受 | ❌ **无效** | 见 §5.2：`--sysroot` 对 zig 未知布局的 libc **不**加头文件搜索路径 |
| `aarch64-linux-ohos` + 全局 `--libc <file>` | ✅ 接受 | ❌ 不可用 | libc 配置对 **host 工具**也生效 → 见 §5.4 |

Zig 内部对 OHOS 的认知（`~/.local/zig-0.16.0/lib/std/`）：

- `std/Target.zig:979` `pub inline fn isOpenHarmony(abi: Abi) bool` —— 认识这个 ABI；
- `std/zig/LibCDirs.zig` 把 `.ohos, .ohoseabi` 归到 `"musl"` 家族（`libCGenericName`）；
- 但**没有** OHOS 的 libc 头/crt 目录推断（`LibCDirs` 里没有对应路径），所以 `zig cc --target=aarch64-linux-ohos` 不传 `--libc` 时只搜 `~/.local/zig-0.16.0/lib/include`；
- `std/c.zig:7914` 的 `pthread_mutex_t` switch **没有 `.ohos` 分支** → 走到 `else => @compileError("unsupported ABI")`（§5.5）。

---

## 4. 喂给 Zig 的 libc 配置文件（关键动作）

Zig 的 libc 配置要求 **6 个字段全给**，少一个就 `error(libc_installation): missing field: msvc_lib_dir`。
可用的最小内容（`/tmp/c1/ohos-libc.txt`，路径可指向任意 NDK 安装）：

```
include_dir=/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/native/sysroot/usr/include
sys_include_dir=/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/native/sysroot/usr/include/aarch64-linux-ohos
crt_dir=/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/native/sysroot/usr/lib/aarch64-linux-ohos
msvc_lib_dir=
kernel32_lib_dir=
gcc_dir=
```

---

## 5. 实验记录（原始命令 / 原始报错，按时间顺序）

实验目录：`/tmp/c1/`。`herdr-app` 与 `gpui-ohos` 只读。

### 5.1 复制 vendor/ghostty

```
rsync -a --exclude .git /Users/zhongyuan.li/Documents/github/herdr-app/vendor/ghostty/ /tmp/c1/ghostty/
```
→ 138 MB，`zig-pkg/` 齐全（无联网需求）。

### 5.2 裸跑：`--target=aarch64-linux-ohos`，不配 libc

```
cd /tmp/c1/ghostty
~/.local/zig-0.16.0/zig build -Demit-lib-vt -Demit-xcframework=false -Doptimize=ReleaseFast -Dtarget=aarch64-linux-ohos
```
→ 45/48 之后停在 simdutf，原始报错（节选）：

```
libcxx/include/string.h:98:102: error: unknown type name 'size_t'
libcxx/include/stdlib.h:126:30: error: unknown type name 'ldiv_t'
simdutf.h:75:12: error: 'strings.h' file not found
error: 7 compilation errors
```

### 5.3 加 `--sysroot` 指向 NDK → **仍然失败**

```
... zig build ... -Dtarget=aarch64-linux-ohos --sysroot /Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/native/sysroot
```
→ 同样 `7 compilation errors`（`strings.h` 仍找不到）；并且 zig 把 `--sysroot` 传给**所有** step，host 工具开始报

```
error: unable to find libSystem system library
```

结论：`--sysroot` 对 zig 不认识的 libc 布局**不生效**，别在这上面浪费时间。

### 5.4 全局 `--libc`（`zig build --libc <file>`，build_runner 支持）→ 会话级生效，host 工具崩

```
... zig build ... --libc /tmp/c1/ohos-libc.txt -Dtarget=aarch64-linux-ohos
```
→ simdutf / ghostty-vt **全部编译通过**，但 host 侧三个工具 exe（`combine_archives`、`aro` 的 `generate-def`、`uucode` 的 `generate`）编译失败：

```
error: unable to find libSystem system library
```

原因：`ghostty` 的 static 路径要跑 `CombineArchivesStep`（`src/build/combine_archives.zig`）等 **host 程序**，全局 libc 把 host 也按 aarch64-ohos 编了。

### 5.5 libc 生效范围收窄到单 step 后，剩下 Zig stdlib 的 `pthread_mutex_t`

把 libc 只挂到目标 step 后，`-fcompiler-rt` 阶段报：

```
error: sub-compilation of compiler_rt failed
    ~/.local/zig-0.16.0/lib/std/c.zig:7914:21: note: unsupported ABI
                else => @compileError("unsupported ABI"),
    referenced by:
        c.pthread_mutex_t__struct_4646: ~/.local/zig-0.16.0/lib/std/c.zig:7903:16
        init_mutex: ~/.local/zig-0.16.0/lib/compiler_rt/emutls.zig:151:5
```

修法（1 行，§6.3）：`std/c.zig` 的 musl 分支加上 `.ohos, .ohoseabi`（64 位 40 字节，与 musl 一致）。

### 5.6 PIC：`simdutf`/`highway` 的归档成员不是 PIC → OHOS 的 PIE 链接拒绝

未加 `root_module.pic = true` 时，shared 链接阶段（以及后来用 NDK clang 链接时）原始报错：

```
ld.lld: error: relocation R_AARCH64_ABS64 cannot be used against symbol 'vtable for simdutf::arm64::implementation'; recompile with -fPIC
>>> referenced by simdutf.cpp
（共 126 errors）
...
ld.lld: error: relocation R_AARCH64_ABS64 cannot be used against local symbol; recompile with -fPIC
>>> defined in .../libghostty-vt.a(.../simdutf.o)
>>> referenced by simdutf.cpp
>>>               .../simdutf.o:(simdutf::internal::arm64_singleton) in archive .../libghostty-vt.a
```

原因：`GhosttyLibVt.zig` 只给**主库**设了 `lib.root_module.pic = true`，vendored 的 `simdutf`/`highway` 两个 C++ 依赖没设。

### 5.7 最终成功（全量 simd）—— 推荐配方

```
cd /tmp/c1/ghostty
GHOSTTY_LIBC_FILE=/tmp/c1/ohos-libc.txt \
~/.local/zig-0.16.0/zig build \
  --zig-lib-dir /tmp/c1/ziglib \
  -Demit-lib-vt -Demit-xcframework=false -Doptimize=ReleaseFast \
  -Dtarget=aarch64-linux-ohos \
  --prefix /tmp/c1/out-pic --cache-dir /tmp/c1/zc-pic
```
→ `EXIT=0`，产物：

```
/tmp/c1/out-pic/lib/libghostty-vt.a            19,234,316 B
/tmp/c1/out-pic/lib/libghostty-vt.so.0.1.0     10,082,120 B
（+ libghostty-vt.so → .so.0 → .so.0.1.0 两个 symlink）
```

- 归档成员 12 个，`simdutf.o`、`libhighway_zcu.o` 都在里面；
- `llvm-nm -g --defined-only libghostty-vt.a | grep '^ghostty_'` → **205 个导出符号**（`ghostty_alloc`、`ghostty_terminal_new`、`ghostty_simd_base64_decode` …）；
- 注意：**头文件没有装进 prefix**（`out-pic/include/ghostty` 是空的），bindgen 仍然要指 `vendor/ghostty/include`。

**可复现性**：另起一份干净拷贝 `/tmp/c1/verify`（从 `vendor/ghostty` 重新 rsync + 只打 §6 的补丁）复跑同一命令 → `BUILD_EXIT=0`，`libghostty-vt.a` 19,234,364 B，链接同样成功。

### 5.8 链接实验（NDK clang，全部 `EXIT=0`）

探针 `main.c`（`/tmp/c1/link/main.c`）：`#include <ghostty/vt.h>` → `ghostty_terminal_new(NULL,&t,80,24)` → 写入 `"hello \x1b[1;31mohos\x1b[0m\r\n"` → `ghostty_terminal_free(t)`，并检查 `GHOSTTY_SUCCESS`。

```
NDK=/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/native
CC="$NDK/llvm/bin/aarch64-unknown-linux-ohos-clang"

# 1) 编译探针
"$CC" --sysroot="$NDK/sysroot" -I /tmp/c1/ghostty/include -c main.c -o main.o     # EXIT=0

# 2) 静态库 → PIE 可执行文件
"$CC" --sysroot="$NDK/sysroot" main.o /tmp/c1/out-pic/lib/libghostty-vt.a -o c1probe   # EXIT=0
file c1probe
# ELF 64-bit LSB pie executable, ARM aarch64, version 1 (SYSV), dynamically linked,
# interpreter /lib/ld-musl-aarch64.so.1, with debug_info, not stripped

# 3) 未定义符号只剩 libc/musl 的（35 个：__libc_start_main、mmap、shm_open、posix_memalign、
#    __register_frame_info…），没有 C++ 运行时残留，因此不需要 -lc++

# 4) 静态库 → 共享库
"$CC" --sysroot="$NDK/sysroot" -shared -o probe.so main.o /tmp/c1/out-pic/lib/libghostty-vt.a   # EXIT=0

# 5) 动态链接 zig 产出的 .so
"$CC" --sysroot="$NDK/sysroot" main.o -L/tmp/c1/out-pic/lib -lghostty-vt -o c1probe_dyn    # EXIT=0
llvm-readelf -d c1probe_dyn | grep NEEDED
# (NEEDED) Shared library: [libghostty-vt.so.0]
# (NEEDED) Shared library: [libc.so]
```

结论：**`-nostdlib` 不需要**；`--sysroot` 只在 **NDK clang 这一步**用（zig 那一步用 `libc` 配置文件，别混）。

### 5.9 失败过的替代路线（省得 1.2 再试一遍）

| 尝试 | 原始报错 | 结论 |
| --- | --- | --- |
| `CPATH` / `C_INCLUDE_PATH` 注入 NDK 头 | 全量构建时 CPATH 排在 zig 自带 libc++ 头之前：`libcxx/include/cstring:69:5: error: <cstring> tried including <string.h> but didn't find libc++'s <string.h> header`（11 errors） | ❌ 单文件 `zig cc` 可用，`zig build` 不可用 |
| 关掉 bundled compiler_rt + 用 NDK builtins（`-Dsimd=false`） | 编译 EXIT=0，但链接：`ld.lld: error: undefined symbol: __extendxftf2`（zig 的 `ubsan_rt.zig:100` 需要 f128 builtins，clang-15 的 `libclang_rt.builtins.a` 只有 `__extenddftf2`） | ❌ 仍要退回 §6.3 的 stdlib 补丁 |
| `zig build` 里重复声明 `-Dlibc-file` | `panic: Option 'libc-file' declared twice` | ❌ 每个 option 名只能声明一次 |

### 5.10 zig build 脚本 API 的坑（写补丁时会撞）

- `std.posix.getenv` 在 0.16 **不存在**（`root source file struct 'posix' has no member named 'getenv'`）→ 用 `std.c.getenv(...)` + `std.mem.span(...)`；
- `b.path()` 不接受绝对路径（`panic: sub_path is expected to be relative to the build root`）→ 用 `.cwd_relative`；
- `lib.setLibCFile(path)` 是 `Compile` 上的方法，**每个 step 单独设**才有作用域（这也正是它能用的原因）。

---

## 6. 最小改法（可直接落地）

### 6.1 `herdr-app/crates/ghostty-sys/build.rs`

三处改动，都很小：

```rust
// 1) target 映射（build.rs:8 的 zig_target()）
fn zig_target(target: &str) -> &'static str {
    match target {
        "x86_64-unknown-linux-gnu" => "x86_64-linux-gnu",
        "aarch64-unknown-linux-gnu" => "aarch64-linux-gnu",
        "x86_64-apple-darwin" => "x86_64-macos",
        "aarch64-apple-darwin" => "aarch64-macos",
        "x86_64-pc-windows-msvc" => "x86_64-windows-msvc",
        "aarch64-pc-windows-msvc" => "aarch64-windows-msvc",
        "aarch64-unknown-linux-ohos" => "aarch64-linux-ohos",   // ← 新增
        other => panic!("ghostty-sys: no Zig target for {other}"),
    }
}
```

```rust
// 2) zig build 之前：给 OHOS 生成 libc 配置文件并导出环境变量
let target = std::env::var("TARGET").unwrap();
if target == "aarch64-unknown-linux-ohos" {
    // 从环境变量取 NDK sysroot；默认给 DevEco 的标准路径，缺失就明确报错
    let sysroot = std::env::var("OHOS_NDK_SYSROOT").unwrap_or_else(|_| format!(
        "{}/../sdk/default/openharmony/native/sysroot",
        std::env::var("DEVECO_STUDIO_HOME").unwrap_or_else(|_| "/Applications/Deveco-Studio.app/Contents".into()),
    ));
    let libc = out.join("ohos-libc.txt");
    std::fs::write(&libc, format!(
        "include_dir={sysroot}/usr/include\n\
         sys_include_dir={sysroot}/usr/include/aarch64-linux-ohos\n\
         crt_dir={sysroot}/usr/lib/aarch64-linux-ohos\n\
         msvc_lib_dir=\nkernel32_lib_dir=\ngcc_dir=\n")).unwrap();
    println!("cargo:rerun-if-env-changed=OHOS_NDK_SYSROOT");
    zig_cmd.env("GHOSTTY_LIBC_FILE", &libc);
}
```

```rust
// 3) 其余不变；bindgen 不用改 target。
//    实测 vt.h 只吃 <stdint.h>/<stdbool.h>/<stddef.h>，已用的 `-I include` 足够；
//    OHOS 构建仍在 macOS 主机上跑 bindgen，因此走既有的 macos / xcrun-sdk 分支即可。
```

**需要的环境变量**（1.2 的构建脚本里设）：

| 变量 | 作用 | 不给会怎样 |
| --- | --- | --- |
| `ZIG=~/.local/zig-0.16.0/zig` | `build.rs:46` 找 zig（要求 0.16） | `cannot run "zig" (Zig 0.16 required)` |
| `OHOS_NDK_SYSROOT=<NDK>/sysroot` | 生成 libc 配置 | 回落到 DevEco 默认路径；路径不对则 `strings.h file not found` |
| `--zig-lib-dir`（zig 参数，见 6.3） | 用打过补丁的 zig stdlib | `sub-compilation of compiler_rt failed` |

### 6.2 `vendor/ghostty` 需要改（3 处，共 5 行）

```diff
--- a/vendor/ghostty/src/build/GhosttyLibVt.zig
+++ b/vendor/ghostty/src/build/GhosttyLibVt.zig
@@ -230,6 +230,8 @@
         .root_module = zig.vt_c,
         .version = zig.version,
     });
+    // OHOS: libc headers/crt come from the NDK (zig has no built-in OHOS libc).
+    if (std.c.getenv("GHOSTTY_LIBC_FILE")) |lf| lib.setLibCFile(.{ .cwd_relative = std.mem.span(lf) });
     lib.installHeadersDirectory(
         b.path("include/ghostty"),
         "ghostty",
--- a/vendor/ghostty/src/build/SharedDeps.zig
+++ b/vendor/ghostty/src/build/SharedDeps.zig
@@ -901,6 +901,9 @@
         })) |simdutf_dep| {
+            // OHOS: pass the NDK libc to the dep build and force PIC (OHOS links PIE).
+            if (std.c.getenv("GHOSTTY_LIBC_FILE")) |lf| simdutf_dep.builder.libc_file = std.mem.span(lf);
+            simdutf_dep.artifact("simdutf").root_module.pic = true;
             m.linkLibrary(simdutf_dep.artifact("simdutf"));
@@ -917,6 +920,8 @@
         })) |highway_dep| {
+            if (std.c.getenv("GHOSTTY_LIBC_FILE")) |lf| highway_dep.builder.libc_file = std.mem.span(lf);
+            highway_dep.artifact("highway").root_module.pic = true;
             m.linkLibrary(highway_dep.artifact("highway"));
```

→ **`vendor/ghostty/build.zig` 本身不用改**（产物名、`libghostty-vt.a`、`zig-out/lib` 布局都保持原样，`build.rs` 里的 `std::fs::copy` 继续可用）。
完整 patch：`/tmp/c1/zig-vendor-ohos.patch`。

### 6.3 Zig 标准库需要 1 行补丁（外部依赖，不是本仓库代码）

```diff
--- a/lib/std/c.zig
+++ b/lib/std/c.zig
@@ -7903,7 +7903,7 @@
-            .musl, .musleabi, .musleabihf => if (@sizeOf(usize) == 8) 40 else 24,
+            .musl, .musleabi, .musleabihf, .ohos, .ohoseabi => if (@sizeOf(usize) == 8) 40 else 24,
```

落地方式（三选一，按侵入度排序）：

1. **给 Zig 提 PR**（这是 Zig 的 bug：OHOS 的 `pthread_mutex_t` 就是 musl 的 40 字节），合入后 1.2 无需任何额外动作；
2. **仓库内脚本打补丁**：`scripts/` 里加一个 `ziglib-ohos.sh`，把 `~/.local/zig-0.16.0/lib` 拷到 `target/ziglib-ohos`、打这 1 行、`build.rs` 里加 `--zig-lib-dir`（本报告 §5.7 就是这么跑的，实测可复现）；
3. 放弃 simd（`-Dsimd=false`）也**不能**绕开它（§5.9 实测 `__extendxftf2`），所以不推荐。

---

## 7. 还剩什么没验证（1.2 要接着做的 3 件事）

1. **真实 `cargo build --target aarch64-unknown-linux-ohos`**：本机没有 ohos 的 rust std（`rustup target list | grep -i ohos` 空、`~/.ohrs` 不存在），
   所以 C1 只验证到「Zig 产出 `.a` + NDK clang 能链」。等 `ohrs` 装好 std 之后，C1 的验收命令 `cargo build --target aarch64-unknown-linux-ohos` 才算真正跑过。
2. **bindgen 对 OHOS 头文件的解析**：理论无风险（`vendor/ghostty/include` 是独立头，macOS 上走既有 xcrun 分支），但没在缺 std 的环境里实跑，`cargo check` 时确认一次即可。
3. **产物体积**：`.a` 19 MB（含 debug info）+ 主库自带 `simdutf`/`highway`；HAP 里最终只保留被引用符号，但首次构建会明显变慢（全量交叉编译约 2–4 分钟/次，冷 cache）。

---

## 8. 这条结论如何改变 1.2 的计划

- **C1 从「硬前置/未知数」降级成「已知的机械活」**：`build.rs` 3 行 + vendor 3 处（5 行）+ Zig stdlib 1 行，全部有实测 diff，不再需要「先探路」的时间盒。
- **C1'（纯 Rust 网格）正式作废**（附录 A 仍留量化数据，作为万一 vendor 补丁被上游拒绝的退路）。1.2 不必再预留「换 VT 后端」的抽象层，`herdr-app/src/vt.rs` 可以继续按 ghostty 的能力写。
- **新增一条 1.2 的构建前置**：`ZIG`、`OHOS_NDK_SYSROOT`、patched zig lib 三个环境变量要进 `scripts/build-hap.sh` / CI，并且要在 setup 文档里写死 Zig 版本 `0.16.0`（`build.rs` 本来就 panic 要求 0.16）。
- **风险前移到 Zig 版本升级**：stdlib 那 1 行补丁是**跟 Zig 版本绑定**的。1.2 若升级 Zig（比如 0.17），要么上游已修复（验证 `std/c.zig` 的 musl 分支是否含 `.ohos`），要么重放补丁。这是 C1 唯一的长期维护成本。
- 与 C2/C6 的关系不变：C1 通了不代表能在设备上跑，Rust std（ohrs）仍然是 1.2 的另一条硬前置。

---

## 附录 A：C1'（弃 `ghostty-sys`，改纯 Rust 网格）量化代价——留档

即使结论是「可」，也把退路代价记下来（万一 vendor 补丁路线被上游拒绝）。

### A.1 调用面（`herdr-app` 实测，`grep` 统计）

`use ghostty_sys::*;` 出现在两处（`src/vt.rs:4`、`src/terminal.rs:8`，测试里 `src/terminal.rs:4345` 再 glob 一次），
所以 C1' 要先处理 **8,007 行**（`src/vt.rs` 2,966 + `src/terminal.rs` 5,041）。

| 指标 | 数值 |
| --- | --- |
| 直接调用的 `ghostty_*` API 函数 | **83 个**（对得上 `.a` 里 205 个 `ghostty_*` 导出中的 83 个） |
| 调用点 | **189 处** |
| `GHOSTTY_*` 常量/枚举引用 | **184 个不同常量**，344 处引用 |
| 其中 `GHOSTTY_TERMINAL_{OPT,DATA,GET,SET}_*` | 29 个（`terminal_set`/`terminal_get` 的选项面） |
| 其中 `GHOSTTY_RENDER_STATE_*` / `GHOSTTY_RENDER_*` | 19 个 |

按能力分组（调用点数）：

| 组 | 次数 | 典型符号 |
| --- | --- | --- |
| terminal | 58 | `ghostty_terminal_set`(24)、`ghostty_terminal_get`(14)、`ghostty_terminal_scroll_viewport`(4)、`ghostty_terminal_point_from_grid_ref`(4)、`ghostty_terminal_new/resize/vt_write/free` |
| render state | 31 | `ghostty_render_state_get`(8)、`ghostty_render_state_row_cells_get`(6)、`ghostty_render_state_update`(4)、row/row_cells 迭代器 6 个 |
| kitty graphics | 24 | `ghostty_kitty_graphics_image_get`(9)、`..._placement_get`(6)、placement 迭代器、`..._get`、`..._image` |
| mouse | 16 | `mouse_event_*`(8)、`mouse_encoder_*`(6) |
| search | 14 | `ghostty_search_get`(7)、`search_new/set/free/feed/tick` |
| key | 14 | `key_encoder_*`(5)、`key_event_*`(7) |
| selection | 13 | `selection_gesture_event_set`(6)、`select_word/line/all`、`selection_format_alloc` |
| grid ref | 10 | `grid_ref_graphemes`(3)、`grid_ref_row/cell/style/hyperlink_uri` |
| cell / row / 其它 | 9 | `cell_get`(4)、`row_get`(2)、`ghostty_sys_set`、`ghostty_alloc/free` |

### A.2 OHOS 侧是否只需要 VT 解析？

不是「只需要解析」。上表说明 `herdr` 的 OHOS 目标至少需要：**VT 解析 + 终端状态/可选回溯 + 渲染状态快照（render state）+ 选区/搜索 + 键盘/鼠标编码 + kitty graphics 元数据**。
不需要的是 ghostty 的 **GPU/终端 UI 层**（那部分不在 `libghostty-vt` 里，`-Demit-lib-vt` 本来就不编）。

### A.3 有没有现成纯 Rust 替代？

| crate | 能覆盖 | 覆盖不到 |
| --- | --- | --- |
| `vte` | 只有 ANSI 解析器（状态机），token 流 | 终端状态、render state、选区、搜索、kitty graphics、键鼠编码全没有 |
| `alacritty_terminal` | 解析 + 屏幕/回溯/选区/reflow | **无 render state 增量快照**、无 kitty graphics、无 `ghostty` 那套 `terminal_opt_*` 选项面、键鼠编码需自己写 |
| `wezterm-term` | 解析 + 屏幕 + kitty graphics + 部分键编码 | 无 `render_state_update` 等价物；API 与 ghostty 语义差很远（style/underline/OSC 8 细节） |
| `vt100`/`termwiz` | 解析 + 简化屏幕 | 同上，且回溯/选区语义弱 |

即：**没有任何一个 crate 能直接顶掉 83 个函数 / 189 个调用点**；`alacritty_terminal` 覆盖约 50–60%（terminal 组 + 部分 selection/search），其余要靠 `vt.rs`/`terminal.rs` 自己重写适配层。

### A.4 工作量区间与最大风险

- **工作量**：`vt.rs` + `terminal.rs` 的 ghostty 胶水约 3–4 千行需要重写（不是全文件，是「调用 ghostty 的那一半」），
  加上 render state 增量、kitty graphics、选区手势、键鼠编码 4 个自研子系统。
  乐观 **3–4 周**（只求 VT 能跑、放弃 kitty graphics 与部分 search/selection）；现实 **6–10 周**（等价功能面）；悲观 **12 周+**（要重做 render state 增量语义，才能撑住 60fps 重绘）。
- **最大风险**：**行为回归不可见**。ghostty 的 render state 有「脏行增量 + 每帧只刷变化」的语义，1.1 的 B3/B4 证据（80x24 固定格子、滚动、IME、鼠标）都是在 ghostty 语义下拿到的；
  换后端后这类问题不会编译报错，只会在设备上表现为「偶发闪烁 / 滚动跳行 / 选区错位」，回归面覆盖两套 UI（`vt.rs` 与 `terminal.rs` 都要测）。
- **结论**：C1' 的成本（6–10 周 + 不可见回归）远高于 C1 的补丁成本（5 行 vendor + 1 行 stdlib + 3 行 build.rs），
  因此只要 §6 的补丁能被接受，**C1' 不应作为主路线**。

---

## 附录 B：实验材料位置（`/tmp/c1`，非仓库）

| 路径 | 内容 |
| --- | --- |
| `/tmp/c1/ghostty/` | 打过补丁的 ghostty 拷贝（实验用，**不是**仓库文件） |
| `/tmp/c1/verify/` | 干净拷贝 + 只打 §6 补丁的复现副本（BUILD_EXIT=0 验证过） |
| `/tmp/c1/ziglib/` | 只改了 `std/c.zig` 一行的 Zig 标准库副本（`--zig-lib-dir` 用） |
| `/tmp/c1/ohos-libc.txt` | §4 的 libc 配置 |
| `/tmp/c1/out-pic/lib/libghostty-vt.a` | 成功产物（19,234,316 B） |
| `/tmp/c1/link/main.c` | 最小 C 消费者（`ghostty_terminal_new` → `vt_write` → `free`） |
| `/tmp/c1/link/c1probe` `probe.so` `c1probe_dyn` | 三种链接产物 |
| `/tmp/c1/zig-vendor-ohos.patch` | §6.2 的 diff |
| `/tmp/c1/zig-stdlib-ohos.patch` | §6.3 的 diff |
| `/tmp/c1/log-*.txt` | 各轮构建的完整日志 |

### 仓库洁净性检查（本任务结束时）

```
$ git -C /Users/zhongyuan.li/Documents/github/herdr-app status --porcelain
（空）
```
