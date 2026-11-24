# 合并上游 0.1.18 / 0.1.22（2026-11-25）

把 `herdr-core` 从 0.1.21 合到 **0.1.22**、`herdr-app` 从 0.1.16 合到 **0.1.18**，
然后重建 HAP 并在设备上冒烟。

## 一、落后量（合并前实测）

| 仓库 | 本地分支 | 落后 upstream | 领先 | upstream 版本 |
| --- | --- | --- | --- | --- |
| `herdr-core-ohos` | `1.3/core-ohos-build` | 70 | 47 | 0.1.22 |
| `herdr-app` | `1.5/shell` | 72 | 76 | 0.1.18 |

两仓库的 `origin` 都是 vinsli 的 fork，`upstream` 才是 `herdrdev/*`，所以合并前必须
`git fetch upstream`（`origin/master` 只是 fork 的旧 master）。

## 二、herdr-core：13 个冲突，分支 `1.3/upstream-merge`，提交 `19acde8`

| 文件 | 取舍 |
| --- | --- |
| `crates/herdr-core/Cargo.toml` | 版本冲突，取 **0.1.22**；我们的 `[[bin]] herdr-core-service`、`crate-type`、ohos `russh` 依赖自动合并保留 |
| `platform/mod.rs` | 取上游后把门控统一成 `#[cfg(all(target_os = "linux", not(target_env = "ohos")))]`（ohos 的 `target_os` 仍是 `linux`） |
| `platform/unix.rs` | 保留上游新写的 `signal`/`hang_up(pid, still_open)` 语义，ohos 分支继续走 `libc::kill`（无进程组）；`Pty` 补 `signaled_foreground` 字段 |
| `platform/windows.rs` | 取上游 |
| `remote/tests.rs` | 取上游断言，但 `Dialed` 构造用我们 boxed 版（ohos 走 russh 流，无子进程） |
| `viewers.rs`、`runtime/{persistence,tests}.rs`、`remote/tests.rs` 其余、`cli/tests.rs` | 取上游（含新增 `connect_counts_the_plain_lines_the_core_answers`） |
| `tests/persistence.rs` | 取上游（registry 保存失败时 `run --bg` 应变 `unavailable`） |
| `Cargo.lock` | 取上游后 cargo 重生成 |
| `schema/{hc,released}.openrpc.json` | 取上游；前者可由 `HC_UPDATE_SCHEMA=1 cargo test` 重写，测试断言两者一致 |

顺带删掉合并后重复出现的 `fn lost_notice`。

验证：`cargo check --workspace` 0 error、`--all-targets` 0 error、
`cargo test --workspace --no-fail-fast` **213 passed / 0 failed**、
`cargo check --target aarch64-unknown-linux-ohos -p herdr-core` 0 error **0 warning**。

## 三、herdr-app：14 个冲突，分支 `1.6/upstream`，提交 `9550e54`

保留我们的：

- `Cargo.toml` 的 `gpui_macos = "=0.3.11"`（上游 0.3.8）
- `src/terminal.rs` 的 row-id 级 `Drawings` 缓存（滚动把行画一起搬），paint key 加上上游新增的 bold 权重 → `DrawingWith` 变六元组
- `src/window.rs::spawn` 的 pty 守卫（`LOCAL_TERMINALS` 为假且 `on` 为空时直接报 `Connect a remote machine to run terminals.`）
- `defaults/frame/palette/main.js` 的设备置灰（`HERE`/`IN_A_SPACE`/`NO_LOCAL`）
- `defaults/mods/machine-add/main.js` 的 ssh 文件导入流程
- `src/keys.rs` 的 `load_with_mapper`（gpui 0.3.11 的 `load` 要 `&App`）

取上游的：

- `src/mods.rs` + `defaults/herdr.d.ts` 的 `pickFiles`（我们那份是上游的子集：支持 `multiple`、取消返回 `null`、真实报错）；machine-add 的调用改成 `pickFiles({ prompt: "Import", multiple: true })`
- `defaults/AGENTS.md`（两边都改同一段 → 手工合并成一段）
- 新版面板（主题、`appHome`、`themes`、`settings`）—— 在它上面重新接上 `spaces`/`capabilities` 与 `note:`
- 三个 JS 测试文件的上游版本，再把我们的设备夹具补回去（`localTerminals`、`spaceRows`、`capabilities`、`ran`、`localStorage`、`closeOverlay`）

丢掉我们的两个测试（0.1.18 重构让它们失效：`unix_agent_argv` 少了一个参数、`launch_failure` 收 `&str` 而非闭包）；同一片区域上游有自己的新测试。

`THIRD-PARTY-NOTICES` 由 `bun scripts/notices.ts` 重生成（前提：`Cargo.lock` 先被 cargo 刷新，否则 `cargo-about --locked` 报 `cannot update the lock file`）。

验证：`cargo test --locked --workspace --no-fail-fast` **625 passed / 0 failed / 3 ignored**（11 个 suite）、`bun test` **200 pass / 0 fail / 1943 expect**（13 文件）、`cargo check --target aarch64-unknown-linux-ohos -p herdr-app` 0 error。

## 四、设备冒烟（HAP 重装后）

- HAP **85,048,658 B**（合并前 81,742,817 B，+3.3 MB；1.4.32 定的软目标是 85 MB，现在压在线上）
- 启动即见上游的「What's new in Herdr 0.1.17」面板 —— 版本确实换了
- 终端输入（含中文）：`echo MERGE-OK-中文` → 一次键入、一次输出
- 分屏/多窗格、侧栏两台机器（`mac`、`192.168.3.143`）、space 标签上的 git 分支徽标正常
- **Files** 面板列出远端 Mac 的仓库目录；**Changes** 面板显示 `M vendor/ghostty` 与 `@@ -1 +1 @@ Subproject commit …`（`hc exec → machine.exec` 那条桥在合并后仍然通）

## 五、踩到的两个坑

1. `cargo check` 不传 zig 会 panic：`cannot run "zig" (Zig 0.16 required)` —— 必须把 `~/.local/zig-0.16.0` 放进 PATH，并用 `RUSTUP_TOOLCHAIN=nightly-2026-11-12`。
2. 上游有两个测试共用 `$TMPDIR/T/TemporaryItems`，若在 `remove_dir_all` 中途被杀掉，APFS 上那个目录会**永久卡住**（连 `ls`/`rm -rf` 都阻塞），之后整个测试套件挂在该测试上。绕法：给测试跑一个干净的 `TMPDIR`。这是遗留的测试卫生问题，不在我们改动的范围内。
