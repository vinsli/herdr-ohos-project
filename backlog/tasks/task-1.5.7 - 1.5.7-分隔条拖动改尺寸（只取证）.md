---
id: TASK-1.5.7
title: 1.5.7 - 分隔条拖动改尺寸（只取证）
status: To Do
assignee: []
created_date: '2026-11-21T16:33:00Z'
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
- [ ] #1 分隔条拖动后分界位置改变 ≥150 px 且两边重排正确
<!-- AC:END -->
