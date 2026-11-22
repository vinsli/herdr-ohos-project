---
id: TASK-1.1.6
title: A1 herdr-app vendored gpui-pre 0.3.8 升到 0.3.11
status: Done
assignee: []
created_date: '2026-11-19T15:14:00Z'
updated_date: '2026-11-19T18:50:00Z'
labels:
  - ohos
  - gpui
  - herdr-app
dependencies:
  - TASK-1.1.5
parent_task_id: TASK-1.1
priority: high
type: task
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
在 herdr-app 里把 patch.crates-io 指向的 gpui-pre 系列更新到 0.3.11：vendor/gpui-pre、gpui-pre-wgpu、gpui-pre-apple、gpui-pre-macos、gpui-pre-linux、gpui-pre-windows、taffy。逐处重放 HERDR: 补丁（约 38 处 / 25 文件），逐条记录「保留 / 上游已修 / 不再适用」。默认构建（macOS）与测试全绿。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 vendor 的 gpui-pre 系列全部到 0.3.11，Cargo.lock 与 vendor 一致
- [x] #2 每处 HERDR: 补丁有处置记录（保留/上游已修/不适用）写入 backlog/docs/upstream/patch-replay.md
- [x] #3 cargo build 与 cargo test 在 macOS 全绿，附实际命令输出
- [x] #4 新增的 0.3.8→0.3.11 API 变更导致的最小适配改动集中在独立提交
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
分支 `a1/gpui-pre-0.3.11`（从 `ohos-port` 切出，2 个提交，未 push）。

- `4e18326` vendor: replay Herdr's patches onto gpui-pre 0.3.11
- `138d5e0` fix: adapt Herdr and gpui-kit to gpui-pre 0.3.11

结果：`cargo build` EXIT=0（33.00s），`cargo test` 532 passed / 0 failed / 3 ignored（与升级前逐项一致）。
37 处标记：30 保留、7 不适用（5 处被上游 `MetalFrames` 取代、1 处上游已抽 `render_offscreen`、1 处上游已删 `remove_face`）。
详细判定表与 API 差异见 `backlog/docs/upstream/patch-replay.md`。

编排者复核（2026-11-20 02:52）：四条 AC 全部独立复现，通过。

【我自己跑出来的绿，不是采信汇报】
第一次复跑 EXIT=101，两条原因都在环境而非代码：① 本机 PATH 上的 cargo 是 /opt/homebrew/bin/cargo（brew 版），**RUSTUP_TOOLCHAIN 对它静默无效** → 8 处 E0658（cold_path/cfg_select）；② zig 不在 PATH（真实位置 ~/.local/zig-0.16.0/zig），ghostty-sys 在 crates/ghostty-sys/build.rs:46 panic 'cannot run "zig" (Zig 0.16 required)'。
正确调用（值得写进 C7 文档）：
  export PATH="$HOME/.cargo/bin:$HOME/.local/zig-0.16.0:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-11-12
  → cargo 1.102.0-nightly (c07ac2c4d 2026-11-06) + zig 0.16.0 → cargo test --workspace --no-fail-fast EXIT=0
  → **532 passed / 0 failed / 3 ignored，7 个 'test result: ok' 块**，与基线 528+1+2+1 完全一致。
注意 worker 自己在回报里就点明了『RUSTUP_TOOLCHAIN alone is a silent no-op here』——它没藏这个坑。

【其余核验】
- 六件套全部 0.3.11：vendor/{gpui-pre,gpui-pre-wgpu,gpui-pre-apple,gpui-pre-macos,gpui-pre-linux,gpui-pre-windows}/Cargo.toml 的 version 均 0.3.11；Cargo.lock 中 gpui-pre 系列（含 collections/ios）同为 0.3.11；Cargo.toml 的 patch 段改为 gpui-pre = { path = 'vendor/gpui-pre' }（不再钉 =0.3.8）。
- 基线可对照：git show 4deb605:vendor/gpui-pre/src/profiler.rs 里 cold_path 出现 4 次 → 0.3.8 本来就要 nightly，升级没有新增工具链要求；/tmp/a1-baseline-build.log 是 6 处 E0658 + EXIT=101，/tmp/a1-baseline-test.log 528+0+1+2+1 → 起点是红的（工具链层面），不是绿的。
- 补丁面：vendor 六件套现在 38 处 HERDR / 21 文件（升级前 37 处）→ 30 保留重放 + 7 不适用，数字对得上。
- 分支 a1/gpui-pre-0.3.11 从 ohos-port 切出，2 个未推提交（4e18326 vendor 重放、138d5e0 API 适配，AC4 的『独立提交』成立），工作区干净；~/Documents/github/gpui-ohos 仍 pristine（status 空）。
- with_cell_positions 仍在 vendor/gpui-pre/src/text_system/line.rs:54，结构未变 → 报告 C2 关心的那个补丁活着。
- 文档 backlog/docs/upstream/patch-replay.md 24KB，§1 表格给出真实账：**补丁面不是 37 处，0.3.8 的 vendor 里还有约 1266 行无标记 HERDR 改动，跨 42 个源文件 / 6 个 crate**。这条比 '30 保留 7 不适用' 重要的多。

【它列的四条 1.2 变难项，我认可】
1. macOS 输入被上游改写成 objc2，events.rs 得从 pristine 重建 + OptionAsAlt/死键层手工回移 → OHOS IME 会撞同样的重建。
2. Window::text_system() 现在是 Rc（非 Send/Sync），打断了 gpui-base 的 background_spawn → OHOS 侧同样要改。
3. KeyBinding/Keystroke 现在要 &App + &'static str，新增 load_with_mapper 与 secondary- 的宿主 OS 回退（不做则 95 个测试 panic 在 'secondary-enter'）→ 这是每升一次都要重搬的永久 vendor 补丁。
4. render-to-image 只能挂在上游 test-support-only 的 render_offscreen 上 → 上游没有生产级截图路径，OHOS 截图永远是 herdr 自理。

【环境副作用，需要写进 setup 文档】worker 顺手把 vendor/ghostty submodule init 了（现 51 个条目，291fd05），这不在 git 工作区污染里，但换机器/CI 必须  + zig 0.16 才能编译。C7 的『干净 worktree 从零构建』判据要把这两条写进去。
<!-- SECTION:NOTES:END -->
