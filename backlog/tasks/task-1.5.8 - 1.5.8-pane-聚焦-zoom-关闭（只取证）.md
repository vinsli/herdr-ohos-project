---
id: TASK-1.5.8
title: 1.5.8 - pane 聚焦 / zoom / 关闭（只取证）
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
ordinal: 55000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
alt-h/alt-l 切焦点看焦点框；ctrl-shift-z zoom；ctrl-shift-w 关闭 pane。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 焦点框随快捷键移动且 zoom/关闭后布局正确
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
证据见 backlog/docs/device/1.5-shell-interactions.md §4：Alt-H/Alt-L 后 [focus] 在两个不同 pane id 之间切换；pane.zoom 铺满 95 列再回原宽；pane.close（Ctrl+Shift+X）后焦点落到留下的 pane。
<!-- SECTION:NOTES:END -->
