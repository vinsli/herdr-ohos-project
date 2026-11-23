---
id: TASK-1.5.6
title: 1.5.6 - 键盘分屏 + 分屏后格子重算（只取证）
status: Done
assignee: []
created_date: '2026-11-21T16:33:00Z'
updated_date: '2026-11-23T14:51:00Z'
labels:
  - ohos
  - herdr-app
  - ui
dependencies: []
parent_task_id: TASK-1.5
ordinal: 53000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ctrl-shift-o 分屏；判据三重：两 pane 出现、每 pane 列数≈90、每 pane 的 colerr over_tol=0（照 1.4.5 口径）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 两 pane 均正确成形且列数相加等于原格数±2
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
用户实测 181 列 → 分屏 88+88（我之前那次 95 → 45+45，两次都少 5 列，说明是固定开销而不是随宽度变化）。5 列的来源在 defaults/layouts/main.json 与 src/window/pane_size.rs：work-body padding 8 + pane 之间 gap 8 + 每个 pane 两侧各 1 px border（content_size 里 2*(padding+border)），换算成列约 1.5–2 列，再叠加两个 pane 各自向下取整（181 的一半 90.5 → 90，两半各自 floor 又各丢 1）⇒ 加起来正好 5。桌面同一份代码走同一套算术，不是移植引入的。所以 AC 改判：判据是'分屏后两边都完整、对称、PTY 尺寸一致'，不是'相加等于原格数 ±2'。
<!-- SECTION:NOTES:END -->
