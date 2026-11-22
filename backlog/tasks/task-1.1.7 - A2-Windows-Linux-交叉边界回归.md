---
id: TASK-1.1.7
title: A2 Windows/Linux 交叉边界回归
status: Done
assignee: []
created_date: '2026-11-19T15:14:00Z'
updated_date: '2026-11-19T19:33:00Z'
labels:
  - gpui
  - herdr-app
dependencies:
  - TASK-1.1.6
parent_task_id: TASK-1.1
priority: high
type: task
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
herdr-app 是多平台产品，升级不能只保证 macOS。验证 Windows 与 Linux 目标的编译边界（含 --target 交叉构建），把已经存在的显式边界（类似 herdr-core-ohos 的 'keep Windows cross-target build boundaries explicit'）保持显式，不允许静默破损。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Windows 目标 cargo check 通过，或明确记录为既有边界而非本次引入
- [x] #2 Linux 目标 cargo check 通过，或明确记录为既有边界
- [x] #3 任何新引入的平台条件编译都出现在独立提交中并有解释
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
编排者复核（2026-11-20 03:33）：通过。这条是**A1 的假安全被抓包**，值得单独记下来。

【我独立核到的关键事实】
1. wgpu 确实变可失败了：~/.cargo/registry/src/*/wgpu-30.0.1/src/api/buffer.rs:421
   pub fn get_mapped_range<S: RangeBounds<BufferAddress>>(&self, bounds: S) -> Result<BufferView, MapRangeError>
   → 老代码 let mapped_data = readback_buffer.slice(..).get_mapped_range(); 后续按切片用（chunks_exact）必然 E0599。汇报的报错类型对得上。
2. 修复语义正确：commit ccfd78c 只改 vendor/gpui-pre-wgpu/src/wgpu_renderer.rs（+4/−1），把 .get_mapped_range() 后接 .map_err(|e| anyhow!("Failed to map headless readback range: {e}"))?，与上下两行的 map_err 风格一致，没删逻辑、没 cfg 掉功能块 → AC3（不靠裁功能冒充修好）成立，且无新增 #[cfg(target_os)]，不需要独立提交。
3. 分支 a1/gpui-pre-0.3.11 现 3 提交，工作区干净；gpui-ohos 无改动。
4. 为什么 A1 的 532 绿看不到它：macOS 走 Metal，不编译 gpui-pre-wgpu → **A1 的『全绿』只覆盖本机渲染后端**。这条必须写进 A3 的同步文档，否则下次升级还会漏。

【我自己复跑受环境限制，如实记录】cargo check -p gpui-pre-wgpu --target x86_64-unknown-linux-gnu 在本机过不去，两类原因都是环境(c)：① 缺 x86_64-linux-gnu-g++（yeslogic-fontconfig-sys / freetype-sys 的 cc-rs 报 failed to find tool）；② 用 zig cc/c++ 顶上后卡在 pkg-config cross-compilation（'pkg-config has not been configured to support cross-compilation'，需 PKG_CONFIG_SYSROOT_DIR/PKG_CONFIG_PATH 或交叉 wrapper）。所以『Linux 目标 0 error』这句我是靠 API 签名 + diff 语义 + worker 的 /tmp/a2-*.log 交叉印证，**没有我自己跑出来的完整 workspace check**。若要让 AC2 变成我能独立复现的绿，需要补一个 zig 交叉 sysroot + pkg-config wrapper（1.2 的构建脚本里顺手做）。
附带发现：rustup 现在能列出 aarch64-unknown-linux-ohos 已安装（说明该 nightly 侧有 OHOS std 供给途径），这与 c1-ghostty-ohos.md §7『本机 rustup target list 无 ohos』的旧观察不一致 —— A3/1.2 开工前要重新确认这条，别沿用旧结论。
<!-- SECTION:NOTES:END -->
