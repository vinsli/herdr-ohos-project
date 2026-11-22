---
id: TASK-1.5.5
title: 1.5.5 - 键盘导航：space / tab 切换（只取证）
status: Done
assignee: []
created_date: '2026-11-21T16:33:00Z'
updated_date: '2026-11-22T17:11:00Z'
labels:
  - ohos
  - herdr-app
  - ui
dependencies: []
parent_task_id: TASK-1.5
ordinal: 52000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
按 design §3.2 S3 注入 alt-1..alt-3，截图侧栏高亮项逐项核对；必要时补 defaults/AGENTS.md 说明。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 侧栏高亮项随 alt-N 正确变化（三张截图）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
证据见 backlog/docs/device/1.5-shell-interactions.md §1：Alt-1/2/3 切换后侧栏三行平均亮度 37.4/17.0 交替（数字判读，替代三张截图，因为截图管线会返回陈旧帧），且每个 space 的终端在自己的通道上（chan=Some(4)/Some(5)）。
<!-- SECTION:NOTES:END -->
