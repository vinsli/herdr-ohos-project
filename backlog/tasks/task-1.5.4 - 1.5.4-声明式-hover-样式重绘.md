---
id: TASK-1.5.4
title: 1.5.4 - 声明式 hover() 样式重绘
status: To Do
assignee: []
created_date: '2026-11-21T16:33:00Z'
labels:
  - ohos
  - herdr-app
  - ui
dependencies: []
parent_task_id: TASK-1.5
ordinal: 51000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
src/window.rs:5548 附近；gpui-pre 只在拖拽中因 MouseMove 重绘，需在 hover 变化时 notify。依赖 1.5.2 或 1.5.3。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 悬停 tab 条前后截图 tab 区域像素差 >8
- [ ] #2 帧耗时 p95 不劣化（对照 1.4.10 基线）
<!-- AC:END -->
