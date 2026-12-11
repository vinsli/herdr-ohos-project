# 合并上游 herdr-core 0.1.23 + TASK-2 改造记录（2026-12-04）

本次按用户确认范围完成两件事：
1. 完成 `TASK-2`（`TASK-2.1` 瘦身版 + `TASK-2.2` + `TASK-2.3`）可持续上游合并改造；
2. 仅合并 `herdr-core` 上游 `upstream/master`（`81a2cb6`，**0.1.23**，领先 14 个提交）到 `herdr-core-ohos`，同步 `herdr-app` 依赖并重新编译安装鸿蒙 HAP（`herdr-app` 上游 `master` 保持 0.1.18，暂不拉取其未发布提交）。

## 一、合并前本地提交

- `herdr-core-ohos`（分支 `1.3/upstream-merge`）：提交 `f376079`，收拢 `ohos.rs`、`platform/unix.rs`、`remote.rs`、`remote/tests.rs`；`vendor/ghostty` 保持未提交的 `OHOS-PATCH` 状态。
- `herdr-app`（分支 `1.6/upstream`）：提交 `267ce2d`（`defaults/AGENTS.md`、`defaults/mods/machine-add/main.js`、`scripts/machine-add.test.ts` 的 SSH 别名展开）与 `8a730f4`（`README.md`、`docs/ohos-build.md`、`ohos/` 图标、`scripts/ohos-icons.test.ts`）。

## 二、TASK-2 落地情况

- **`TASK-2.1` 瘦身版 + `TASK-2.2`**（`herdr-app` 提交 `515d253`）：
  - Rust 侧：`src/commands.rs` 新增 `LocalTerminalNeed`、`local_terminal_need`、`why_unavailable`、`active_space_is_remote`、`listing_for` 并补充 unit test（覆盖桌面及设备 local/remote space）；`src/mods.rs` 更新 `.function("commands", ...)` 在 `!LOCAL_TERMINALS` 时将 `"spaces"` 写入 `LiveReads` 并调用 `listing_for`；`defaults/herdr.d.ts` 为 `commands()` 返回类型补充 `note?: string`。
  - JS 侧：`defaults/frame/palette/main.js` 与 `defaults/mods/picker/main.js` 移除 `HERE`/`IN_A_SPACE`/`NO_LOCAL` 等硬编码规则判断，改为读取 `commands()` 返回的 `note` 进行薄渲染；`defaults/mods/spaces/main.js`、`defaults/frame/settings/main.js`、`defaults/mods/new-menu/main.js` 为 `capabilities()` 调用增加函数存在守卫。
  - JS 测试隔离：5 个上游测试文件 `scripts/{palette,picker,spaces,settings,agents}.test.ts` 从 `upstream/master` 整文件还原（`git diff upstream/master` 为空）；新增 `scripts/fixtures/device-harness.ts` 与 `scripts/device-{palette,picker,spaces,new-menu}.test.ts`。
  - 验证（`CARGO_TARGET_DIR` 与 `TMPDIR` 置于 `/private/tmp/` 以避开 `ghostty-sys` Zig `EDEADLK`）：`cargo test --locked --workspace --no-fail-fast` 全部测试目标 0 失败（`herdr-app --lib` 619 passed / 0 failed / 2 ignored，`cjk_font` 3/3，`commands` 1/1 + 1 ignored，`notices` 2/2，`ohos_clipboard_mime` 13/13，`shot_pixels` passed，`skill` 1/1，`taffy_flex_min_size` 3/3）；`bun test` **211 pass / 0 fail / 1968 expect() calls**（18 文件）。
- **`TASK-2.3`**（`herdr-app` 提交 `360f67f` + `herdr-ohos-project/scripts/upstream-merge-rehearsal.sh`）：
  - 新增 `scripts/upstream-merge-rehearsal.sh`（临时 worktree 预演合并 + 四类冲突分类打印 + `--regen` 重生成模式）；
  - `herdr-app/AGENTS.md` 新增 `## Upstream merge & generated artifacts` 节；
  - 新增分叉台账 `herdr-app/docs/divergence.md`（覆盖 `src/`、`defaults/`、`scripts/`、`vendor/`、`ohos/` 及 `herdr-core-ohos`）。

## 三、`herdr-core` 合并：`upstream/master`（`81a2cb6`，0.1.23）

在 `herdr-core-ohos` 分支 `1.3/upstream-merge` 合并 `upstream/master`（提交 `4d3d293`）：

- 解决 4 处冲突：`Cargo.lock`（取上游后刷新）、`crates/herdr-core/src/client.rs`、`crates/herdr-core/src/platform/mod.rs`、`crates/herdr-core/src/platform/unix.rs`。
- 在 `crates/herdr-core/src/platform/unix_login.rs` 为 `super::systemd::SESSION` 补上 `#[cfg(all(target_os = "linux", not(target_env = "ohos")))]` 门控。
- 验证：
  - `bash scripts/patch-vendor-ghostty-ohos.sh --check` → `already patched`
  - `cargo check --target aarch64-unknown-linux-ohos -p herdr-core` → 0 errors / 0 warnings
  - `cargo check --workspace --all-targets` → 0 errors / 0 warnings
  - Host `cargo test`（经 `/private/tmp/` target 与 `CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER=/private/tmp/run-in-tmp.sh` 切换 `cwd=/tmp` 以绕过 macOS TCC 对 `~/Documents` 的拦截）：36 个测试目标中 **34 个全部通过**；仅以下 2 项失败且原因明确：
    - `m0`（11/12 passed）：`hc_carries_the_license_of_everything_it_includes` 失败，原因是 `Cargo.lock` 含 OHOS 专属 `russh` 依赖（`aead 0.6.1`、`delegate 0.13.5`），而 `delegate 0.13.5` 未附带 license 文件导致 `scripts/notices` 报错；
    - `stitch`（0/12 failed）：被测试启动的 `launchd` `serve` 进程读取位于受 macOS TCC 保护目录 `~/Documents/` 中的 `fake_tui.py` 失败。

## 四、`herdr-app` 同步、交叉编译与 HAP 重建

- `herdr-app`（分支 `1.6/upstream`，提交 `cc3a97a`）：更新 `Cargo.lock`（`herdr-core 0.1.22 -> 0.1.23`，新增 `"sha2 0.10.9"`）并通过 `bun scripts/notices.ts`（`cargo-about 0.9.3`）重生成 `THIRD-PARTY-NOTICES`。
- 验证：
  - `tests/notices.rs` → 2 passed / 0 failed
  - `cargo check --locked --target aarch64-unknown-linux-ohos -p herdr-app` → 0 errors
  - `bash scripts/check-vendored-gpui-ohos.sh` → `all 13 gpui-ohos fixes present`
  - `bash scripts/patch-zig-stdlib.sh --check` 与 `bash scripts/patch-vendor-ghostty-ohos.sh --check` 通过
  - `bun test` → 211 pass / 0 fail / 1968 expect() calls（18 文件），且 `git diff upstream/master -- scripts/{palette,picker,spaces,settings,agents}.test.ts` 为空
- 产物体积与构建排障：
  - `target/aarch64-unknown-linux-ohos/release/libherdr_app.so`：**112,398,496 B**
  - `ohos/entry/build/default/outputs/default/entry-default-signed.hap`：**85,127,888 B**（81M）
  - 排查并绕过 `/tmp/ohos-sdk-shim` 失效问题：macOS 清理 `/tmp` 删掉了 `/tmp/ohos-sdk-shim/default/openharmony/ets/oh-uni-package.json` 触发 `hvigor ERROR: 00303168`；删除旧目录重生成 `/tmp/ohos-sdk-shim` 后再次执行 `bash scripts/build-herdr-hap.sh --skip-native`，成功完成签名与装机（注：`build_shim_sdk()` 把 `log` 打到 stdout，首次重建时 `$(build_shim_sdk ...)` 会混入日志行，第二次直接复用 shim 路径后通过）。

## 五、设备验证（`45N0225614000270`）

- 安装与启动：`hdc install -r` 成功，`EntryAbility` 启动正常，进程 `com.herdr.app`（PID `44203`）持续运行。
- 日志检查：`hilog -x` 中无 `panic` / `fatal` / `RustStdoutStderr` 异常。
- 截图验收：[1.2-s4-window.jpeg](file:///Users/zhongyuan.li/Documents/github/herdr-ohos-project/backlog/docs/device/1.2-s4-window.jpeg)（`3296×2472`，`563,331 B`）界面正常显示 Spaces、Agents、远端终端标签页与中文内容。
- 仓库工作区：`git status --short` 在 `herdr-app` 与 `herdr-core-ohos` 均仅余 ` m vendor/ghostty`。
