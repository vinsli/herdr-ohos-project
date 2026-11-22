# G3 设备侧网络与 SSH 加密后端边界确认（TASK-1.7.3）

> 结论日期：2026-11-20。**纯主机侧工作，全程没碰真机**（另一路 agent 在用设备）。
> 每条结论都挂源码行号或原始命令输出；没跑过的项进 §8「未验证清单」，不进结论。

---

## 0. 一句话结论

**设备侧要跑 SSH 客户端，而且 `russh` + `ring` 能编、能链到 `aarch64-unknown-linux-ohos`**
（`cargo build` 产出 ELF aarch64 `.so`，`ring` 走的是 **aarch64 汇编路径**，不是退化的 C 回退）。
因此「换加密库」这条死路型风险**不成立**，`herdr-core/src/machines/ohos_ssh.rs` 一行不用改。
**1.2 不需要为网络/加密开 spike，可以直接开工。**

---

## 1. 两端调用图（谁连谁、SSH 在哪一跳）

### 1.1 桌面（现状，`target_env != "ohos"`）

```
herdr-app (UI/终端渲染)
  │  src/hc.rs:325-332  spawn `hc connect`（子进程，stdin/stdout 管道）
  │  src/hc.rs:14-21    9 字节头 + channel 的 framed 协议：0=DATA 1=CREDIT 2=CLOSE 3=RESIZE 4=FOCUS 5=FACTS 6=AUTOMATIC_INPUT
  ▼
hc / herdr-core (本机 CLI 进程)
  │  machines.rs:194-209  std::process::Command::new("ssh")   ← SSH 在这一跳，由 OpenSSH 做 crypto
  │  SSH 通道里 exec 远端 `herdr-core connect`（machines.rs:105-118 的 remote_command）
  ▼
远端 Mac/Windows 上的 herdr-core ── PTY/程序都在那一端
```

### 1.2 鸿蒙（`target_env = "ohos"`）

```
ArkTS Ability (TASK-1.2 的 HAP 壳)
  │  crates/herdr-core/src/ohos.rs:59-92   herdr_core_service_start(root)   → 起 in-process server 线程
  │  crates/herdr-core/src/ohos.rs:167-199 herdr_core_service_rpc_json(...) → JSON-RPC 直接进 core（不再有子进程）
  ▼
herdr-core (CDYLIB 链进 HAP：crates/herdr-core/Cargo.toml 的 crate-type = rlib,cdylib,staticlib)
  │  machines.rs:343-353  #[cfg(target_env = "ohos")] → ohos_ssh::open(...)
  │  machines/ohos_ssh.rs:58-101  russh 0.65.1（feature = "ring"）
  │      :68  preferred.kex = [CURVE25519]
  │      :72  client::connect(config, (host, port))   ← 设备侧 TCP + DNS + crypto 全在这一跳
  │      :93-96 channel_open_session → exec 远端 `herdr-core connect` → into_stream()
  ▼
远端 Mac/Windows 上的 herdr-core（PTY/程序仍在那一端）
```

**一句话边界：SSH 客户端在设备侧，远端只跑 herdr-core 的 `connect` 子命令。**
依据就是同一个函数 `machines.rs:337-360` 的 `open_transport()`：`#[cfg(target_env = "ohos")]` 走 russh，
`#[cfg(not(target_env = "ohos"))]` 才 `pipe(...).spawn()` 起系统 `ssh`。

### 1.3 「herdr-app 自己是不是也连远端」——不是

| 事实 | 证据 |
| --- | --- |
| herdr-app 只有一条到 core 的连接，就是 `hc connect` 子进程 | `src/hc.rs:1-2`（模块 doc：「One framed connection to herdr-core through `hc connect`」）、`src/hc.rs:325-332` |
| 它不带 core 二进制，只用本机装好的 `hc` | `src/core_bin.rs:1-8`（「The app doesn't carry one: it uses the core people installed」） |
| herdr-app 的依赖表里没有 ssh 客户端、没有 TLS 栈 | `Cargo.toml:24-46` 全表无 `ssh`/`russh`/`rustls`/`reqwest`；`grep -c 'name = "russh"' Cargo.lock` → **0** |
| 远端 machine 全部走 JSON-RPC `machine.*`，UI 不碰 socket | `src/window.rs:766`（`core.call("machine.list", …)`）、`src/window.rs:2168-2170` |
| herdr-core 本地只听 Unix socket，不起 TCP 服务 | `platform/unix.rs:76`、`:105-107`（`UnixListener::bind`）；`TcpListener` 在 `crates/herdr-core/src` 里 **0 处**（只有 test） |

> 所以「设备侧要不要 crypto」的答案不是从 herdr-app 读出来的，是从 **herdr-core 的 ohos 分支**读出来的：
> `crates/herdr-core/Cargo.toml:31-32` 只在 ohos 目标引入 russh，且明确 `default-features = false, features = ["ring"]`。
> 这个「关掉默认、只留 ring」的选择是本 gate 能过的直接原因（见 §3.4）。

---

## 2. 编译环境（和任务书给的完全一致）

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/zig-0.16.0:$PATH"   # $HOME/.cargo/bin 必须在前
export RUSTUP_TOOLCHAIN=nightly-2026-11-12
export OHOS_NDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony
export CC_aarch64_unknown_linux_ohos=$OHOS_NDK_HOME/native/llvm/bin/aarch64-unknown-linux-ohos-clang
export AR_aarch64_unknown_linux_ohos=$OHOS_NDK_HOME/native/llvm/bin/llvm-ar
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER=$CC_aarch64_unknown_linux_ohos
```

工具链与 std（27+ 个 rlib，`cargo check` 不需要 ohrs）：

```
$ cargo --version → cargo 1.102.0-nightly (f93c676e3 2026-11-15)
$ rustc --version → rustc 1.102.0-nightly (65ce8611f 2026-11-18)
$ ls ~/.rustup/toolchains/nightly-2026-11-12-aarch64-apple-darwin/lib/rustlib/aarch64-unknown-linux-ohos/lib | wc -l
60
```

关键前提（决定了 §3.3 的结论，务必先看）：

```
$ rustc --target aarch64-unknown-linux-ohos --print cfg | grep -E 'target_(os|env|arch|family)='
target_arch="aarch64"
target_env="ohos"
target_family="unix"
target_os="linux"          ← OS 是 linux，ohos 在 env 上
```

这就是为什么 ring 的 `LINUX_ABI` 白名单能命中（它按 `target_os` 匹配，`"linux"` 在表里）。

---

## 3. 编译验证：原始命令 + 原始输出

探针 crate：`/tmp/g3-crypto-probe`（不落在任何仓库里；`herdr-app`/`herdr-core-ohos`/`gpui-ohos` 一行未改）。

### 3.1 最小探针：`russh 0.65.1` + `features = ["ring"]`

```toml
[dependencies]
tokio = { version = "1", features = ["rt", "net", "io-util", "sync", "time", "macros"] }
russh = { version = "0.65.1", default-features = false, features = ["ring"] }
```

```bash
cargo check --target aarch64-unknown-linux-ohos
```

原始输出（`/tmp/g3-check-ring.log`，尾 50 行省略中间 crate）：

```
   Compiling ring v0.17.14
...
    Checking russh v0.65.1
    Checking g3-crypto-probe v0.0.0 (/private/tmp/g3-crypto-probe)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.51s
```

`ring` 确实进来了（不是被 feature 忽略）：

```
$ cargo tree --target aarch64-unknown-linux-ohos -e features -i ring
ring v0.17.14
├── ring feature "alloc"
│   └── ring feature "default"
│       └── russh v0.65.1
│           └── russh feature "ring"
│               └── g3-crypto-probe v0.0.0
```

### 3.2 真实 `.so` 链接（`cargo check` 不链接，所以补跑 `build` + `crate-type = ["cdylib"]`）

```bash
cargo build --target aarch64-unknown-linux-ohos
ls -la target/aarch64-unknown-linux-ohos/debug/*.so && file …
```

```
-rwxr-xr-x@ 1 zhongyuan.li  wheel  42124456 target/aarch64-unknown-linux-ohos/debug/libg3_crypto_probe.so
libg3_crypto_probe.so: ELF 64-bit LSB shared object, ARM aarch64, version 1 (SYSV), dynamically linked, with debug_info, not stripped
```

### 3.3 `ring` 走的是 **aarch64 汇编路径**（不是 C 回退），这是本 gate 最硬的一条证据

`ring/build.rs` 的 `ASM_TARGETS` 顺序匹配 + `LINUX_ABI` 白名单（`ring-0.17.14/build.rs:172-258`），
`target_os="linux"` 命中第一条 `{LINUX_ABI, AARCH64, "linux64"}`。产出的目标文件：

```bash
find target/aarch64-unknown-linux-ohos/debug/build/ring -name '*.o' | head -5 | xargs file
```

```
0d648381d7913b33/out/4f701d2e06800872-aesv8-armx-linux64.o:        ELF 64-bit LSB relocatable, ARM aarch64, …
0d648381d7913b33/out/4f701d2e06800872-aesv8-gcm-armv8-linux64.o:    ELF 64-bit LSB relocatable, ARM aarch64, …
0d648381d7913b33/out/4f701d2e06800872-armv8-mont-linux64.o:         ELF 64-bit LSB relocatable, ARM aarch64, …
0d648381d7913b33/out/4f701d2e06800872-chacha-armv8-linux64.o:       ELF 64-bit LSB relocatable, ARM aarch64, …
0d648381d7913b33/out/4f701d2e06800872-chacha20_poly1305_armv8-linux64.o: ELF 64-bit LSB relocatable, ARM aarch64, …
```

即 AES-GCM / ChaCha20-Poly1305 / poly1305 / P-256 的 armv8 汇编都真编出来了，用的是 NDK 的
`aarch64-unknown-linux-ohos-clang`（`CC_aarch64_unknown_linux_ohos` 指过去的那个）。

### 3.4 `aws-lc-rs`（russh 的**默认** provider）在本机编不过——但 herdr-core 已经明确关掉了它

```bash
# /tmp/g3-awslc：russh = "0.65.1"（默认 features）
cargo build --target aarch64-unknown-linux-ohos
```

原始报错（`/tmp/g3-awslc.log:246-249`）：

```
  --- stderr
  Missing dependency: cmake

  thread 'main' (75026190) panicked at ~/.cargo/registry/src/…/aws-lc-sys-0.47.0/builder/main.rs:794:40:
  called `Result::unwrap()` on an `Err` value: "Required build dependency is missing. Halting build."
```

解析到的版本：`aws-lc-rs v1.19.0` / `aws-lc-sys v0.47.0`。本机 `which cmake nasm` → **两个都没有**。

> 这条不是「aws-lc-rs 编不到 ohos」的证据（它连 host 工具都没过就被拦下了，属于**未验证**），
> 但它证明了「必须用 ring」这个决定的价值：`crates/herdr-core/Cargo.toml:31-32` 的
> `default-features = false, features = ["ring"]` 把 cmake/nasm 这条外部工具链依赖完全绕开了。
> russh 0.65.1 的 `default = ["flate2", "aws-lc-rs", "rsa"]`（`russh-0.65.1/Cargo.toml` 的 `[features]`）。

### 3.5 把**仓库里真实的** `ohos_ssh.rs` 原样编一遍（不信最小探针）

```bash
cp herdr-core-ohos/crates/herdr-core/src/machines/ohos_ssh.rs /tmp/g3-crypto-probe/src/machines/ohos_ssh.rs
# super::{BoxRead, BoxWrite} 用 shim 提供（与 machines.rs:16-17 同定义）
cargo build --target aarch64-unknown-linux-ohos
```

```
warning: function `key_path` is never used    ← 只有 dead_code 警告
warning: function `parse_target` is never used
warning: `g3-crypto-probe` (lib) generated 7 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.47s
```

`grep -cE '^error' → 0`。即 `PrivateKeyWithHashAlg` / `best_supported_rsa_hash()` / `check_known_hosts_path`
/ `IntoStream` 这些 herdr 实际用到的 API，在 `default-features = false, features = ["ring"]`（**rsa feature 关闭**）下都可用。

### 3.6 没跑成的部分：`herdr-core` 全量 `cargo check`（`vendor/ghostty` 子模块是空的）

```bash
cd herdr-core-ohos && cargo check -p herdr-core --target aarch64-unknown-linux-ohos
```

```
  cargo:rerun-if-changed=…/vendor/ghostty/build.zig
  --- stderr
  error: no build.zig file found, in the current directory or any parent directories
  thread 'main' (75023327) panicked at crates/ghostty-vt/build.rs:56:5:
  zig build of libghostty-vt failed: exit status: 1
```

```
$ git submodule status
-1e5cdb865807abc990181efb8ebfa9122955cce2 vendor/ghostty     ← 前缀 "-" = 未初始化
$ ls vendor/ghostty          → 空目录
```

**这是与 crypto 无关的独立缺口**，而且 `herdr-core-ohos` 的 zig target 映射还没为 ohos 加分支：

```
crates/ghostty-vt/build.rs:73-84
  let os = if triple.contains("apple") { "macos" } else if triple.contains("windows") { "windows" } else { "linux" };
  let abi = ["musl", "gnu", "msvc"].into_iter().find(|abi| triple.ends_with(abi));
  → zig_target("aarch64-unknown-linux-ohos") == "aarch64-linux"   (glibc，不是 ohos)
```

对比 herdr-app 侧 C1 已经验证过的映射（`c1-ghostty-ohos.md`：Zig 0.16 原生认 `aarch64-linux-ohos`）。
所以 1.3 的真实前置是：「`git submodule update --init` + 给 `crates/ghostty-vt/build.rs:73` 加 ohos 分支 +
C1 那套 libc 配置」，**不是** crypto。

### 3.7 顺带：非 SSH 的网络面也编过了

`/tmp/g3-net-probe`（cdylib，OHOS 目标）包含：`ToSocketAddrs`（DNS）、`std::net::TcpStream::connect_timeout`、
`tokio::net::TcpStream::connect`、`UnixListener::bind`、`create_dir_all`+`write`（沙箱配置）、
`libc::sockaddr_un` 尺寸计算（herdr-core 的 `MAX_SOCKET_PATH` 依赖它）。

```
   Compiling g3-net-probe v0.0.0 (/private/tmp/g3-net-probe)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.42s
-rwxr-xr-x  9372824  target/aarch64-unknown-linux-ohos/debug/libg3_net_probe.so
```

NDK libc 里 DNS 符号存在（不是靠猜）：

```
$ nm -D $OHOS_NDK_HOME/native/sysroot/usr/lib/aarch64-linux-ohos/libc.so | grep -E ' T (getaddrinfo|gethostbyname|getnameinfo|res_init)$'
0000000000011d80 T getaddrinfo
0000000000011d80 T gethostbyname
0000000000011d80 T getnameinfo
0000000000011d80 T res_init
```

---

## 4. 候选方案与工时（结论：**不需要**替换 crypto）

| 方案 | 状态 | 工时 |
| --- | --- | --- |
| **A. 维持 `russh` + `ring`（现状，`Cargo.toml:31-32`）** | ✅ **已编译 + 已链接通过**（§3.1–3.5），且走 aarch64 汇编 | **0 人日**（代码不动） |
| B. 换 `aws-lc-rs` | ❌ 本机缺 cmake/nasm，未验证；无收益 | ≥0.5 人日（装 cmake + 交叉工具链调试），不建议 |
| C. 纯 Rust 拼一套（`ed25519-dalek`/`x25519-dalek`/`chacha20poly1305`/`sha2`） | 不必要。而且 russh 的**签名侧本来就已经是纯 Rust**（`ed25519-dalek`、`p256`、`p384`、`rsa`），`ring` 只负责 AEAD/KEX 原语 | 若真要替换 15–25 人日（等于自己写 SSH 加密层），**不建议** |
| D. SSH 留在主机侧、设备只连本机 hc | ❌ 架构上不成立：鸿蒙上不存在「主机侧」——`hc` 就是链进 HAP 的那个 core（`ohos.rs:59-92`），设备是唯一一端 | — |

> B/C/D 都列在这里只为说明**为什么不选**，不是待办。真想降风险的话，唯一值得做的是
> 在 1.3 里加一条真机「连一次 Mac」的验收（`machine.add` + `terminal attach`），那属于功能验收，不是 gate。

---

## 5. 其它网络项（同一层，逐条挂证据）

### 5.1 TLS：两端都不用 TLS，用 TLS 的地方是外部 `curl`（设备上必须关掉）

| 事实 | 证据 |
| --- | --- |
| herdr-app 依赖表无 `rustls`/`webpki-roots`/`reqwest`/`native-tls` | `herdr-app/Cargo.toml:24-46` |
| herdr-core 依赖表同样没有 TLS | `herdr-core-ohos/crates/herdr-core/Cargo.toml:14-33`（只有 tokio/russh/serde/…） |
| 更新检查走 `curl` 子进程 | `src/update.rs:312`：`spawn::command(system("curl")).args(["-fsSL","--max-time","600","-o"])` |
| 更新还依赖 macOS 专有二进制 | `src/update.rs:321,329,335`：`/usr/bin/codesign`、`/usr/libexec/PlistBuddy` |
| telemetry 走 `curl` | `src/telemetry.rs:28`（`https://telemetry.herdr.dev/v1/report`）、`src/telemetry.rs:676-677` |
| feedback 走 `curl` | `src/feedback.rs:9`、`src/feedback.rs:147` |
| setup 的安装命令是 `curl … \| sh` | `src/setup.rs:20-26` |

→ **行动项（1.2 的 HAP 壳，不是 gate 阻塞）**：OHOS 构建里把 update/telemetry/feedback/setup 四条路径编译掉或短路
（它们全部经由 `spawn::command`，而设备上没有 `curl`/`tar`/`codesign`）。这不需要 TLS 栈，因为**根本不该发生网络请求**。

### 5.2 DNS：编译级通过，运行时未验证（见 §8）

- 调用点：`russh::client::connect(cfg, (host, port))`（`ohos_ssh.rs:72`）→ tokio → `getaddrinfo`。
- `ToSocketAddrs` 在 OHOS 目标编过（§3.7），`libc.so` 导出 `getaddrinfo`（§3.7 的 `nm -D`）。
- 运行时会不会因为设备 resolver / 私有 DNS / 无网络而失败：**未验证（不动设备）**。

### 5.3 `INTERNET` 权限与明文 HTTP 策略

- 现状：探针工程的 HAP 清单**没有** `ohos.permission.INTERNET`——
  `gpui-ohos/example/ohos/entry/src/main/module.json5:48-56` 的 `requestPermissions` 只有
  `ohos.permission.READ_PASTEBOARD`。之前 B1–B4 全是渲染/输入探针，没做过网络，所以没人加。
- 官方依据：权限必须在 `module.json5` 的 `requestPermissions` 里声明（
  <https://developer.huawei.com/consumer/cn/doc/harmonyOS-guides/declare-permissions>）；
  缺 `ohos.permission.INTERNET` 时网络请求按权限拒绝路径失败（错误码 201，
  <https://developer.huawei.com/consumer/cn/doc/doccenter-dev-faq/faqs-technology-63>）。
- 明文 HTTP 策略：本仓库没有任何 HTTP 客户端（§5.1），SSH 是二进制协议、不经过 HTTP 策略，
  所以 **cleartext 策略对当前产品路径无影响**；若将来加 HTTP，才需要看 `network_security_config`。
- → **行动项（1.2）**：`module.json5` 的 `requestPermissions` 加 `ohos.permission.INTERNET`（system_grant，无用户弹窗）。

### 5.4 长连接保活 vs 后台省电

代码事实（`ohos_ssh.rs:64-70`）：

```rust
inactivity_timeout: Some(Duration::from_secs(30)),
keepalive_interval: Some(Duration::from_secs(15)),
keepalive_max: 3,
preferred: russh::Preferred { kex: Cow::Owned(vec![russh::kex::CURVE25519]), ..Default::default() },
```

- 15 s 一次 keepalive，连丢 3 次（≈45 s）或 30 s 无数据即判死。**任何超过 30 s 的进程冻结都会掉线**，
  这与 OHOS 后台省电/冻结策略直接冲突。
- 掉线后果已经被产品侧建模：`herdr-app/src/hc.rs:27-30` 的 `Stream::Lost`（「cores restart and their programs
  survive, so reattach later」）—— 掉线 = 重连 + 重新 attach，不是数据丢失。
- 另外 `preferred.kex` 只有 `CURVE25519`：**远端 sshd 必须支持 curve25519-sha256**（OpenSSH ≥7.4 默认支持）。
  这是一个真实约束，写在这里免得 1.3 调试时踩。
- 运行时省电策略（长时任务、后台冻结窗口）**未验证**（§8）。

### 5.5 沙箱里的配置/状态/密钥路径（有源码，不是猜）

| 项 | 路径 | 证据 |
| --- | --- | --- |
| root 由 ArkTS 传入 | `herdr_core_service_start(root)` → `set_var("HERDR_OHOS_ROOT", root)` | `ohos.rs:59-71` |
| 状态/配置根目录 | `HERDR_OHOS_ROOT/state`、`HERDR_OHOS_ROOT/config`；没设时回退 `/data/storage/el2/base/files/herdr-core` | `platform/unix.rs:129-136` |
| 配置文件 | `<config>/herdr-core/config.toml` | `paths.rs:21-24` |
| socket / holder socket | `<state>/<session>/run/*.sock`（ohos 分支直接返回 `state.join("run")`） | `platform/unix.rs:141-147`、`paths.rs:24-32` |
| SSH 私钥 | `$HC_SSH_KEY` → `HERDR_OHOS_ROOT/.ssh/{id_ed25519,id_ecdsa,id_rsa}` → `$HOME/.ssh/…` | `ohos_ssh.rs:117-140` |
| known_hosts | `$HC_SSH_KNOWN_HOSTS` → `HERDR_OHOS_ROOT/.ssh/known_hosts` | `ohos_ssh.rs:63-65` |
| 密码认证 | `HC_SSH_PASSWORD` 环境变量（设备上应由 TASK-1.2 换成安全存储） | `ohos_ssh.rs:47` |

> 注意 `p256` 的 `MAX_SOCKET_PATH` 是从 `libc::sockaddr_un` 算的（`platform/unix.rs:149-155`），
> 这条在 §3.7 的探针里编过，属于「编译级已验证」。

---

## 6. 1.2 能不能不开 spike 直接开工

**能。** 理由（按重要性）：

1. **死路型风险已排除**：`russh + ring` 对 `aarch64-unknown-linux-ohos` 编译 ✔、链接成 ELF aarch64 `.so` ✔、
   `ring` 的 aarch64 汇编路径真被启用（§3.1–3.5）。`ohos_ssh.rs` 一行不改。
2. **1.2 的交付面本来就不含 SSH 接线**：1.2 = OHOS platform module + Ability bootstrap + 资源 + HAP packaging
   （`task-1.2` 的 Spec：「HAP 只承担启动、资源、权限和打包」）。SSH/RPC 接线是 **1.3**。
3. **1.2 只需要知道两件事**，都已确定：`module.json5` 加 `ohos.permission.INTERNET`（§5.3）、
   OHOS 构建里关掉 curl 系路径（§5.1）。两条都是机械改动，无未知。
4. **1.2 的真前置是 C1/C6（ghostty zig + 补丁处置），不是网络**：`herdr-app/crates/ghostty-sys/build.rs:8-17`
   的 `zig_target()` 对 `aarch64-unknown-linux-ohos` 仍 `panic!`，C1 已给出修法与证据
   （`backlog/docs/device/c1-ghostty-ohos.md`），按 C1 的结论走即可。

**给 1.3 留的两条已知地雷**（不阻塞 1.2，但别到时候才发现）：
- `herdr-core-ohos/vendor/ghostty` 子模块未初始化 + `crates/ghostty-vt/build.rs:73-84` 的 `zig_target` 给
  ohos 返回 `aarch64-linux`（glibc）→ 需要仿 C1 加分支（§3.6）。
- `machine install` 的 payload 打包用本机 `tar`（`machines.rs:612-637`）、Windows 安装用 `scp`（`machines.rs:655`）：
  设备上没有这两个二进制。连接/attach 不受影响，但「从鸿蒙给远端装 core」这条路在设备侧需要另做（或用纯 Rust 打包 + 走 SSH 通道写文件）。

---

## 7. 与其它 gate 项的关系

| gate 项 | 与本文件的关系 |
| --- | --- |
| C1（ghostty zig → ohos） | 1.2 真前置；本文件 §3.6 指出 `herdr-core-ohos` 侧的同类缺口（子模块 + `zig_target`） |
| C6（A1 补丁处置） | 与本层无关 |
| C7（构建可复现） | 本文件 §2/§8 的命令即「crypto 部分」的可复现入口 |

---

## 8. 未验证清单（不动设备，所以写在这里，不并进结论）

1. **设备上真的能连出去**：`machine.add` → `terminal attach` 一次成功的真机证据。属于 1.3 验收。
2. **设备 DNS 运行时行为**（resolver 配置、私有 DNS、无网降级）。
3. **OHOS 后台省电/冻结对 15 s keepalive 的实际影响**（§5.4 的机制是确定的，掉线频率未测）。
4. **`INTERNET` 权限加上之后的实际表现**（本机只验证了「当前清单里没有」）。
5. **`aws-lc-rs` 到 ohos 的可行性**（本机缺 cmake，只到 host 工具检查就失败；且无必要）。
6. **`herdr-core` 全量交叉编译**（卡在 `vendor/ghostty` 空子模块，与 crypto 无关，见 §3.6）。
7. **ssh-key 的 rsa 路径**：`best_supported_rsa_hash` 在 `features=["ring"]` 下编译通过，但 `rsa` feature 关闭时
   远端只给 rsa-sha2 的场景未实测（建议 1.3 用 ed25519 主机/用户密钥，`ohos_ssh.rs:117-140` 已经是这个优先级）。

---

## 9. 复现入口（一条命令一条注释）

```bash
# 0) 环境
export PATH="$HOME/.cargo/bin:$HOME/.local/zig-0.16.0:$PATH"
export RUSTUP_TOOLCHAIN=nightly-2026-11-12
export OHOS_NDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony
export CC_aarch64_unknown_linux_ohos=$OHOS_NDK_HOME/native/llvm/bin/aarch64-unknown-linux-ohos-clang
export AR_aarch64_unknown_linux_ohos=$OHOS_NDK_HOME/native/llvm/bin/llvm-ar
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER=$CC_aarch64_unknown_linux_ohos

# 1) target 事实（OS=linux / ENV=ohos，决定 ring 走 LINUX_ABI）
rustc --target aarch64-unknown-linux-ohos --print cfg | grep -E 'target_(os|env|arch|family)='

# 2) 最小探针：ring provider
rm -rf /tmp/g3-crypto-probe && mkdir -p /tmp/g3-crypto-probe/src && cd /tmp/g3-crypto-probe
printf '[package]\nname="g3-crypto-probe"\nversion="0.0.0"\nedition="2021"\n[lib]\ncrate-type=["cdylib"]\n\n[dependencies]\ntokio={version="1",features=["rt","net","io-util","sync","time","macros"]}\nrussh={version="0.65.1",default-features=false,features=["ring"]}\n' > Cargo.toml
echo 'pub mod machines;' > src/lib.rs
mkdir -p src/machines
printf 'use tokio::io::{AsyncRead, AsyncWrite};\npub type BoxRead = Box<dyn AsyncRead + Send + Unpin>;\npub type BoxWrite = Box<dyn AsyncWrite + Send + Unpin>;\npub mod ohos_ssh;\n' > src/machines/mod.rs
cp /Users/zhongyuan.li/Documents/github/herdr-core-ohos/crates/herdr-core/src/machines/ohos_ssh.rs src/machines/
cargo build --target aarch64-unknown-linux-ohos        # → Finished；产出 ELF aarch64 .so
file target/aarch64-unknown-linux-ohos/debug/libg3_crypto_probe.so

# 3) ring 真的走了 aarch64 汇编
find target/aarch64-unknown-linux-ohos/debug/build/ring -name '*.o' | head -5 | xargs file

# 4) russh 默认 provider（aws-lc-rs）在本机的原始失败
#    → Missing dependency: cmake / aws-lc-sys builder/main.rs:794

# 5) 非 SSH 网络面（DNS/TCP/Unix socket/沙箱写文件）
#    → /tmp/g3-net-probe，见 §3.7
```
