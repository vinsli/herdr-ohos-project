---
id: TASK-1.5.7
title: 1.5.7 - 分隔条拖动改尺寸（只取证）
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
ordinal: 54000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
uitest uiInput drag 拖分隔条 200 物理 px；判据：应用日志出 resize request，且两 pane 分界 x 坐标差 ≥150 px。依赖 1.5.2（若要鼠标拖动）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 分隔条拖动后分界位置改变 ≥150 px 且两边重排正确
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
证据见 backlog/docs/device/1.5-shell-interactions.md §3。一次成功拖动（物理 1890→2040）：[sepdrag] press → [drag] new_a 413.9→497.2 → 左 pane 45→56 列、右 pane 45→35，分界移动 +11 列 ≈187 px（判据 ≥150），Mac 侧 stty 读到 ttys048 32 56 / ttys049 32 35。坑：抓取带只有 HANDLE=6 逻辑 px，按 1898/1900/1910/1920/1930/1940 全部落空，1890 才中。
<!-- SECTION:NOTES:END -->
