---
id: TASK-1.5.15
title: 1.5.15 - 首启空态与 welcome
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
ordinal: 62000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
清 HERDR_APP_HOME 后首启：不自动开本地 space；welcome 里 This computer 入口置灰并显示统一文案。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 首启不尝试本地终端且文案正确
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
证据见 backlog/docs/device/1.5-shell-interactions.md §10：设备首次启动即 Welcome to Herdr BETA 浮层（backlog/docs/device/1.2-s4-window.jpeg），本地终端文案 This computer starts no terminals here. Add a machine, then make the space on it.（1.4.31 的 native 守卫），侧栏机器行 no local terminals here。
<!-- SECTION:NOTES:END -->
