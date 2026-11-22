---
id: TASK-1.5.6
title: 1.5.6 - 键盘分屏 + 分屏后格子重算（只取证）
status: To Do
assignee: []
created_date: '2026-11-21T16:33:00Z'
updated_date: '2026-11-22T17:11:00Z'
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
- [ ] #1 两 pane 均正确成形且列数相加等于原格数±2
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
测量见 backlog/docs/device/1.5-shell-interactions.md §2：单 pane 95×32 → 分屏 45+45，PTY 侧 stty 读到 32×95 / 32×45 / 32×45。但 45+45=90，比 95 少 5 列（分隔条约 1.6 列 + 两侧内边距），AC 写的 ±2 不满足 ⇒ AC#1 暂不勾，待裁决：这个 ±2 是否应把分隔条与 pane 内边距计入（当前是设计使然、两 pane 对称、无重叠、PTY 尺寸一致、colerr max=0.00）。
<!-- SECTION:NOTES:END -->
