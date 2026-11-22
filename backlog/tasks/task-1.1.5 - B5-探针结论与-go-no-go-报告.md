---
id: TASK-1.1.5
title: B5 探针结论与 go/no-go 报告
status: Done
assignee: []
created_date: '2026-11-19T15:14:00Z'
updated_date: '2026-11-19T17:51:00Z'
labels:
  - ohos
  - gpui
dependencies:
  - TASK-1.1.4
parent_task_id: TASK-1.1
priority: high
type: docs
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
汇总 B1-B4 的证据，回答：GPUI 能否作为 herdr-app 在 2in1 上的渲染与输入基础；终端格子渲染是否够用；0.3.8→0.3.11 升级的主要风险点；1.4（terminal view）与 1.5（spaces/tabs/panes）的先后建议。给出明确的 go / conditional-go / no-go 与条件。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 报告写入 backlog/docs/device/spike-report.md，含每条结论对应的证据文件路径
- [x] #2 明确指出不兼容项与需要长期维护的补丁边界
- [x] #3 给出 1.2/1.4/1.5 的排期建议与理由
- [x] #4 TASK-1.1 的 AC 与状态据实更新
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
交付：`backlog/docs/device/spike-report.md`（约 300 行，中文，先结论表再证据再风险）。

结构：§0 一句话结论（conditional-go）→ §1 三分表 → §2 七条可判定条件（C1–C7）→ §3 证据矩阵（3.1 窗口/B1-B2、3.2 渲染/B3、3.3 输入/B4、3.4 版本-许可证-构建依赖差异、3.5 代码事实）→ §4 不兼容项与补丁边界（4.1 必须改上游 5 项、4.2 herdr 侧 8 项含行数、4.3 补丁量化）→ §5 A 阶段风险预判（明确「未执行」）→ §6 1.2/1.4/1.5 排期与前置改造点 → §7 证据可复现性教训 → §8 未验证清单 8 项 → §9 复现入口。

三条本次复核新增的、B1-B4 文档里没写的代码事实（都影响结论，不是补充说明）：
1. herdr 已有 `with_cell_positions` 自有补丁（`vendor/gpui-pre/src/text_system/line.rs:53-67`，用于 `src/terminal.rs:2061`）——B3 的「绝不可合并 run」在 herdr 里已被挡了一半，所以 1.4 的真实风险变成「该补丁能否在 0.3.11 重放 + 在 OHOS 是否真把误差压到 0」（条件 C2），而不是「会不会串位」。
2. `crates/ghostty-sys/build.rs:8-17` 的 `zig_target()` 只有 6 个桌面三元组，其他 target 直接 `panic!("ghostty-sys: no Zig target for {other}")` —— 这是 1.2 的编译级硬前置（条件 C1），且此前无人记录。
3. `=0.3.8` + `[patch.crates-io] gpui-pre → vendor/gpui-pre` 会把 0.3.8 强塞给要求 0.3.11 的 gpui-ohos —— 所以 A1 不是卫生工作而是 1.2 前置（条件 C6）。

补丁量化用实测值修正了计划里的估计：`vendor/` 111 处 `HERDR:` / 50 文件，其中 `gpui-kit` 74/27 不受影响，非 gpui-kit 37/23。

TASK-1.1 已按 §2 口径勾 AC1/2/3/5，AC4 保持未勾，状态保持 To Do（未标 Done）。

编排者复核（2026-11-20 01:52）：四条 AC 达成，可决策级别。我独立核验了三条承重事实，均成立：
1. crates/ghostty-sys/build.rs:8-17 zig_target() 白名单 6 个桌面三元组、未知 target panic! → 无 aarch64-unknown-linux-ohos，C1 成立；vendor/ghostty 空目录（submodule -291fd050 未 init）。
2. [patch.crates-io] gpui-pre = { path = 'vendor/gpui-pre' } + '=0.3.8' → 确实会把 0.3.8 塞给要求 0.3.11 的 gpui-ohos，C6 是硬前置。
3. 最有价值的新发现（B1-B4 都没抓到）：vendor/gpui-pre/src/text_system/line.rs:53 with_cell_positions() 这个 HERDR 自有补丁，在 src/terminal.rs:2061 于 shape_line 之后被调用，把 glyph.position.x 对齐到显式格边界 → B3 的 -0.48px/列 drift 在真实路径上已被自家补丁挡掉一半；但它在 0.3.11 上能否重放、OHOS 上是否真压到 0，均未验证 → C2 应定义为『量 with_cell_positions 路径』而非『能不能画』，此改判正确。
4. TASK-1.1 AC 据实更新：1/2/3/5 勾选，AC4（A 阶段）保持未勾、1.1 仍 To Do。

保留意见：C1' 降级方案（弃 ghostty-sys 改纯 Rust 网格）工作量未量化；若 Zig 不支持 OHOS target，需重新评估，不能默认便宜。
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
conditional-go；报告 backlog/docs/device/spike-report.md；7 条可判定条件；TASK-1.1 AC1/2/3/5 已勾，AC4（A 阶段）未勾。
<!-- SECTION:FINAL_SUMMARY:END -->
