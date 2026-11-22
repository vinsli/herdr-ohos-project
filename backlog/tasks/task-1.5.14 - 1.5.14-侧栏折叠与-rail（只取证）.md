---
id: TASK-1.5.14
title: 1.5.14 - 侧栏折叠与 rail（只取证）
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
ordinal: 61000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ctrl-shift-b 后侧栏宽度 268→44 逻辑 px（截图量取÷1.8），再按恢复；rail 下分组头变小图标。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 折叠/展开宽度符合 44/268±2 逻辑 px
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
backlog/docs/device/1.5-shell-interactions.md §9：Ctrl+Shift+B 折叠/展开侧栏，单 pane 列数 95 ↔ 128（+33 列），切换时所有终端重新 fit。AC 要求的 44/268±2 逻辑 px 未能直接测量：侧栏右缘与 pane 边框在像素上重叠，列差换算受窗口是否最大化影响 ⇒ AC#1 暂不勾，留人工（量一下侧栏宽度即可）。
<!-- SECTION:NOTES:END -->
