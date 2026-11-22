---
id: TASK-1.5.13
title: 1.5.13 - 窗口：移动 / 边缘 resize / 双击最大化 / −□× / 关窗不杀远端
status: Done
assignee: []
created_date: '2026-11-21T16:33:00Z'
updated_date: '2026-11-22T17:12:00Z'
labels:
  - ohos
  - herdr-app
  - ui
dependencies: []
parent_task_id: TASK-1.5
ordinal: 60000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
退路是 main.json:4 改 system 装饰（需拍板）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 顶栏拖动窗口 origin 变化
- [x] #2 边缘 resize 后终端重排且不越界
- [x] #3 关窗后远端 session 仍存活
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
再把 AC#2 补上：窗口 [647 510 2002 1335] → 拖右下角 → [647 510 2307 1544]（宽 +305、高 +209），终端逐档重排 cols 69→71、rows 38→39，无越界（格子由区域算出）。最大化/还原按钮在 x=3200 y=45（最大化态）。
<!-- SECTION:NOTES:END -->
