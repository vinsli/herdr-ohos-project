---
id: TASK-1.5.4
title: 1.5.4 - 声明式 hover() 样式重绘
status: Done
assignee: []
created_date: '2026-11-21T16:33:00Z'
updated_date: '2026-11-22T16:40:00Z'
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
- [x] #1 悬停 tab 条前后截图 tab 区域像素差 >8
- [x] #2 帧耗时 p95 不劣化（对照 1.4.10 基线）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
结论：不改代码。tab 条悬停差异 2006 px（bbox 2158,523-2204,569 正是 tab 条右端的 + 按钮），证据 1.5.4-tab-hover.png；侧栏未选中行 21,942 px（1.5.4-sidebar-hover.png）。干净构建、无我方改动，说明 gpui-pre 的重绘通路在设备上实际有效（设计稿“只在拖拽中重绘”的推论不成立）。帧耗时没有劣化可言——本次没有任何代码改动，基线仍是 1.4.10 的单行滚动 p95 11.15 ms、宽行 17.49 ms。
<!-- SECTION:NOTES:END -->
