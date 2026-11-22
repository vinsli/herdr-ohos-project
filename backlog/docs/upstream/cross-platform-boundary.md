# Windows / Linux 编译边界回归（gpui-pre 0.3.8 → 0.3.11）

对应 backlog 任务 `1.1.7`（A2）。仓库 `herdr-app`，在 A1 的分支 `a1/gpui-pre-0.3.11` 上继续：

| 提交 | 意图 |
| --- | --- |
| `4e18326` | vendor 重放 0.3.11（A1） |
| `138d5e0` | Herdr / gpui-kit API 适配（A1） |
| `ccfd78c` | **本次唯一改动**：Linux wgpu 读回路径适配 wgpu 的 fallible `get_mapped_range`（A2） |

基线对照仓库：`ohos-port` @ `4deb605`（升级前 0.3.8），以 `git worktree add /tmp/a2-base ohos-port` 检出，
`vendor/ghostty` 子模块 `cp -a` 补齐，**同一命令、同一 harness、同一 nightly** 跑。

---

## 1. 结论摘要

| target | 结果 | 归类 |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | 修复后 **check 通过**（0 error） | 失败点 **a**（本次升级新引入，已修）+ 前置 **c**（缺交叉 C 工具链） |
| `aarch64-unknown-linux-gnu` | 修复后 **check 通过**（0 error） | 同上：**a**（已修）+ **c** |
| `x86_64-pc-windows-msvc` | workspace **check 不可达**；Windows 后端单 crate **通过** | **c**（无 MSVC CRT/SDK）+ **b**（quickjs 交叉预处理器，升级前同样失败） |
| `x86_64-pc-windows-gnu` | harness 下 workspace **check 通过**（0 error） | **c**（非项目支持的 target，仅作 Windows Rust 面代理）+ 仓库**既有**限制 |
| `aarch64-apple-darwin`（宿主） | `cargo test --workspace` **532 passed / 0 failed / 3 ignored** | — 与 A1 基线一致 |

一句话：**0.3.11 只引入了一处非 macOS 破损**（wgpu 读回），已修复；Windows / Linux 其余全部红灯都是
环境或升级前就存在的边界，没有第二处。

---

## 2. 复现环境

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/zig-0.16.0:/opt/homebrew/opt/llvm@21/bin:$PATH"
export RUSTUP_TOOLCHAIN=nightly-2026-11-12   # 只对 ~/.cargo/bin 的 rustup 代理生效
rustup target add --toolchain nightly-2026-11-12 \
  x86_64-pc-windows-msvc x86_64-pc-windows-gnu x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu
cargo check --workspace --target <triple>    # 只用 check：不需要链接器，只证明类型/条件编译边界
```

`/opt/homebrew/opt/llvm@21/bin` 里必须有 `llvm-rc`：`vendor/gpui-pre/build.rs:46` 在 Windows target 上
调用 embed-resource，缺了就是 `NotAttempted("llvm-rc")` panic（和 zig 缺失是同一类）。

裸 `/opt/homebrew/bin/cargo` 是 brew 版，`RUSTUP_TOOLCHAIN` 对它静默无效（表现为 `E0658 cold_path` 等 8 处），
本文件所有结论都不来自它。

---

## 3. 本机 harness（全部在 `/tmp`，不进仓库）

macOS 上没有 Linux/Windows 的 C 工具链，而 workspace 里 `quickjs-jit-sys`、`ring`、`wayland-backend`、
`freetype-sys`、`yeslogic-fontconfig-sys` 都有 C 依赖，它们的 build script 会**先于** Rust 类型检查失败。
为了把「C 工具链缺失」和「Rust 代码破损」分开，本轮临时搭了四件东西（可复现，但不需要进仓库）：

| 件 | 作用 |
| --- | --- |
| `/tmp/a2-shim/zig-linux-x86_64`、`zig-linux-aarch64`、`zig-win-msvc`、`zig-win-gnu` | 过滤掉 cc-rs 追加的 Rust triple（zig 不认），转发给 `zig cc -target <zig-triple>` |
| `/tmp/a2-shim/x86_64-w64-mingw32-windres` | 无 MinGW windres 时，把 embed-resource 的参数翻成 `llvm-rc`（版本行伪装成 `GNU windres 2.40`） |
| `/tmp/a2-pc/{freetype2,fontconfig}.pc` | 桩 pkg-config 文件（check 不链接），配 `PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_PATH=/tmp/a2-pc` |
| 临时未提交的 `crates/ghostty-sys/build.rs` 改动 | 只为 windows-gnu 代理跑得动，跑完 `git checkout --` 已还原（见 §5.2） |

`CC_<triple>=<shim> AR_<triple>="zig ar"` 通过环境变量注入，仓库零改动。

---

## 4. 每个失败点的原始报错与判定

### 4.1 `x86_64-unknown-linux-gnu` — 裸跑：环境（c）

```
warning: quickjs-jit-sys@0.12.11: Compiler family detection failed due to error:
  ToolNotFound: failed to find tool "x86_64-linux-gnu-gcc": No such file or directory (os error 2)
error: failed to run custom build command for `quickjs-jit-sys v0.12.11 (...)`
  thread 'main' panicked at .../quickjs-jit/sys/build.rs:88:33:
  run C preprocessor for opcode: No such file or directory (os error 2)
```

cc-rs 对 Linux target 硬找带前缀的 `<triple>-gcc`，不回落宿主 `cc`。→ **c**，最少需要：
`x86_64-linux-gnu-gcc`（或 `CC_x86_64_unknown_linux_gnu=<zig cc 包装>` + 桩 pkg-config）。

### 4.2 `x86_64-unknown-linux-gnu` — harness 下：**真破损（a）**

修好 C 工具链后，第一个 Rust 错误来自 `vendor/gpui-pre-wgpu`：

```
error[E0599]: no method named `chunks_exact` found for enum `std::result::Result<T, E>` in the current scope
    --> vendor/gpui-pre-wgpu/src/wgpu_renderer.rs:1396:14
     |
1395 |         for row in mapped_data
1396 |             .chunks_exact(padded_bytes_per_row as usize)
     |              ^^^^^^^^^^^^ method not found in `std::result::Result<BufferView, MapRangeError>`
     |
help: use the `?` operator to extract the `BufferView` value, propagating a `Result::Err` value to the caller
```

原因：0.3.11 把 wgpu 升到 `BufferSlice::get_mapped_range()` 返回 `Result` 的版本；0.3.8 里它是 infallible 的。
**macOS 完全看不到**：Metal 后端不编译 `gpui-pre-wgpu`，所以 A1 的 `cargo test --workspace` 一直是绿的。

修法（提交 `ccfd78c`，`vendor/gpui-pre-wgpu/src/wgpu_renderer.rs`）：

```rust
-        let mapped_data = readback_buffer.slice(..).get_mapped_range();
+        let mapped_data = readback_buffer
+            .slice(..)
+            .get_mapped_range()
+            .map_err(|error| anyhow::anyhow!("Failed to map headless readback range: {error}"))?;
```

和它上面两行 `map_async().map_err(...)?` 的风格一致；**没有**删读回逻辑、没有 `#[cfg]` 掉功能块。
上游 0.3.11 在同一位置写的是 `get_mapped_range()?`（它在 `render_to_image()` 里内联；herdr 这份把读回重构成了
`WgpuRendererCore::read_texture()`，窗口与 headless 共用）。

修复后：`Finished dev profile`，0 error。

### 4.3 `aarch64-unknown-linux-gnu` — 裸跑：环境（c）

```
error: failed to run custom build command for `wayland-backend v0.3.17`
  cargo:warning=Compiler family detection failed due to error:
    ToolNotFound: failed to find tool "aarch64-linux-gnu-gcc": No such file or directory (os error 2)
error: failed to run custom build command for `quickjs-jit-sys v0.12.11 (...)`
```

两个 C 依赖都在**同一原因**下失败；无 Rust 层面信息。→ **c**。harness 下修复后 0 error。

### 4.4 `x86_64-pc-windows-msvc` — 裸跑：既有边界（b）+ 环境（c）

```
error: failed to run custom build command for `quickjs-jit-sys v0.12.11 (...)`
  thread 'main' panicked at .../quickjs-jit/sys/build.rs:90:9:
  QuickJS opcode macro expansion failed: clang: error: no such file or directory: '/DWIN32_LEAN_AND_MEAN'
  clang: error: no such file or directory: '/std:c11'
  clang: error: no such file or directory: '/experimental:c11atomics'
```

`ohos-port` 基线在**完全相同的位置、完全相同的三条 flag** 上失败（`/tmp/a2base-x86_64-pc-windows-msvc.log`）：
quickjs 的 build script 用 `cc::Build::new().get_compiler()` 拿宿主编译器做 C 预处理，而 cc-rs 对 msvc target
输出 MSVC 风格 flag，宿主 clang 不认。**升级前后一致 → b（既有边界），本轮不动。**

换成 zig 当 msvc C 编译器也不行：

```
error: failed to run custom build command for `ring v0.17.14`
  ring-core/check.h:27:11: fatal error: 'assert.h' file not found
```

zig 只为 `*-windows-gnu` 自带 MinGW 头，`x86_64-windows-msvc` 没有 MSVC CRT/SDK 头 → **c**，
最少需要 Windows SDK + MSVC CRT（或一台 Windows runner）。

**但 Windows 的 Rust 面不是黑的**，窄 target 可以证明：

```
cargo check -p gpui-pre-windows --target x86_64-pc-windows-msvc   # → Finished，0 error
```

第一次跑是 `vendor/gpui-pre/build.rs:46` `NotAttempted("llvm-rc")`，把 llvm@21 加进 PATH 即通过
（唯一输出是 upstream 自带的 `Atomic::fetch_update` deprecated 警告）。

### 4.5 `x86_64-pc-windows-gnu` — 仓库既有白名单（b）+ 代理证据（c）

项目本身不支持这个 target，`crates/ghostty-sys/build.rs:16` 的 `zig_target()` 是硬白名单：

```
thread 'main' panicked at crates/ghostty-sys/build.rs:16:18:
  ghostty-sys: no Zig target for x86_64-pc-windows-gnu
```

这是**升级前就存在的仓库限制**（0.3.8 的 build.rs 同样只有 msvc/darwin/linux 三条），不是 A2 该顺手扩的范围。
但 Windows 的 Rust 面只有靠 gnu triple 才能整体类型检查（宿主没有 MSVC），所以本轮**临时、未提交**地在
`build.rs` 里加了 `"x86_64-pc-windows-gnu" => "x86_64-windows-gnu"` 并把归档名分支（`libghostty-vt.a` vs
`ghostty-vt-static.lib`）做存在性回退，跑完 `git checkout -- crates/ghostty-sys/build.rs` 还原
（`git status --porcelain` 只剩 `vendor/gpui-pre-wgpu/src/wgpu_renderer.rs`，随后即被 `ccfd78c` 收走）。

结果表：

```
cargo check --workspace --target x86_64-pc-windows-gnu
  0.3.11 + ccfd78c  → Finished `dev` profile，0 error
  ohos-port 基线    → Finished `dev` profile，0 error
```

仓库里不存在任何 `#[cfg(target_env = "msvc")]` 分支（`grep -rn 'target_env = "msvc"'` 无命中），
所以 gnu triple 能代表 Windows 的 Rust 面。**结论：Windows Rust 面无回归。**

---

## 5. 与 `ohos-port` 基线（0.3.8 @ `4deb605`）的对照证据

| 命令 | 0.3.8 基线 | 0.3.11 + `ccfd78c` | 判定 |
| --- | --- | --- | --- |
| `check --workspace --target x86_64-unknown-linux-gnu`（裸） | quickjs 缺 `x86_64-linux-gnu-gcc` | 同上 | 环境，**无变化** |
| `… --target x86_64-unknown-linux-gnu`（harness） | **Finished，0 error** | 修复前 `E0599` → 修复后 **Finished，0 error** | **a**：本次新引入，已修 |
| `… --target aarch64-unknown-linux-gnu`（harness） | （同源路径，未单独跑基线） | **Finished，0 error** | a 的修复同样覆盖 aarch64 |
| `check --workspace --target x86_64-pc-windows-msvc`（裸） | quickjs `/DWIN32_LEAN_AND_MEAN` | 同一行同样的三条 flag | **b**：既有 |
| `check --workspace --target x86_64-pc-windows-gnu`（harness + 临时 build.rs） | **Finished，0 error** | **Finished，0 error** | Windows Rust 面**无回归** |
| `check -p gpui-pre-windows --target x86_64-pc-windows-msvc` | —（0.3.8 backend 同样口径） | **Finished，0 error** | Windows 后端本身通过 |
| `test --workspace --no-fail-fast`（macOS 宿主） | 532 / 0 / 3（A1 记录） | **532 passed / 0 failed / 3 ignored** | 未变红 |

> 基线跑 x86_64-linux 时用的是同一套 zig + 桩 pkg-config harness，日志显示
> `Checking gpui-pre-platform v0.3.8` / `Finished dev profile ... in 3m 37s`，是真正走完整个 workspace 的通过，
> 不是被缓存的假阳性。

**新增警告**（不算失败，但记一笔）：Linux / macOS 上都出现 `gpui::ScrollWheelEvent` /
`InteractiveElement::on_scroll_wheel` deprecated（重命名为 `ScrollEvent` / `on_scroll`），共 12 处，
全部在 `vendor/gpui-kit/crates/gpui-base`。macOS 上同样出现（30 次），属 A1 范围内的既有告警，
而且 `vendor/gpui-kit` 是自家 crate、本轮明令不动 → 留给 1.2 / 后续统一清理，不在此处改。

---

## 6. 平台条件编译（AC3）

本轮**没有新增任何 `#[cfg(target_os = …)]` / `#[cfg(target_family = …)]`**。唯一的改动是给一次可能失败的
buffer mapping 加 `?`，与平台无关（该 crate 只在 Linux/其他 wgpu 平台被编译，但代码本身没有 cfg）。
因此 `ccfd78c` 是唯一提交，不需要拆「平台 cfg」独立提交。

反过来说，这也说明 A1 的适配漏掉了一个**平台条件编译面**：`cargo test --workspace` 在 macOS 上不能证明
`gpui-pre-wgpu` / `gpui_pre_linux` / `gpui_pre_windows` 的边界成立。这条已经写进下面的 1.2 清单。

---

## 7. 1.2 需要注意什么

1. **OHOS 目标会踩同一类坑，而且更集中。** 0.3.11 的 wgpu 变更影响所有非 Metal 后端；OHOS 用 `gpui-pre-linux`
   （在 `[cfg(target_os = "linux")]` 下），一旦 wgpu 路径被启用就会碰到同类 `Result` 化 API
   （`get_mapped_range`、`map_async`、`BufferSlice` 一族）。做 OHOS 前先把 `gpui-pre-wgpu` 的
   `read_texture` / `render_to_image` 整段过一遍，不要等编译报错才发现。
2. **`ccfd78c` 必须进「永久补丁清单」。** 它是纯 vendor 改动，下一次 `cargo vendor` 重放 0.3.11 会丢。
   `backlog/docs/upstream/patch-replay.md` 的行 22（`gpui-pre-wgpu/src/wgpu_renderer.rs`，标注为
   「不适用（上游已覆盖）」）需要补一句：herdr 重构成的 `WgpuRendererCore::read_texture()` 里，
   `get_mapped_range()` 必须 `?`（上游内联版本有 `?`，重构成独立函数时被丢了）。A3 收口时一并更新。
3. **Windows 只有「半条腿」的证据。** `x86_64-pc-windows-msvc` 的 workspace check 在本机永远不可达
   （quickjs 的 MSVC flag + ring 的 CRT 头）。1.2 若要真跑 Windows，最省事是 GitHub Actions 的
   `windows-latest` runner（一次 `cargo check --workspace --target x86_64-pc-windows-msvc`），
   而不是继续在本机堆 zig 补丁；本机的 gnu triple 代理只能证明 Rust 类型面。
4. **`ghostty-sys` 的 zig target 白名单值得单独评估。** 现在只认 msvc/darwin/linux(+ohos)。加 gnu 分支
   技术上是一行（`"x86_64-pc-windows-gnu" => "x86_64-windows-gnu"`）+ 归档名回退，但会扩大支持面，
   属于 1.2 的决策，不在 A2 里顺手改。OHOS 目标会直接冲击这份白名单（`aarch64-unknown-linux-ohos`），
   到时候要一次把「白名单 + 归档后缀 + `-Dtarget` 映射」三件事一起定。
5. **macOS 绿灯 ≠ 跨平台绿。** 建议把本轮的三条命令固化成 CI 矩阵（至少 Linux gnu gcc 容器内跑
   `cargo check --workspace`，不需要 zig），否则每次升级都会重演「macOS 532 绿 + Linux 红」。
6. **别再用 `brew cargo`。** `/opt/homebrew/bin/cargo` 忽略 `RUSTUP_TOOLCHAIN`，症状是 8 处
   `E0658 cold_path/cfg_select`，很容易被误判成 0.3.11 的破损。
