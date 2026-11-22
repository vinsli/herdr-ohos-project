---
id: TASK-1.5.10
title: 1.5.10 - tab 全链路：新建/关闭/重命名/滚轮/重排（只取证）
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
ordinal: 57000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
远端 space 上 ctrl-shift-t 新建、ctrl-shift-w 关闭、f2 重命名、顶栏滚轮、拖拽重排（需 1.5.2）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 五项各自有截图或日志证据
- [ ] #2 重命名输入走 1.5.9 的输入结论
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
backlog/docs/device/1.5-shell-interactions.md §5：tab.new/tab.close 命中并输出 [cmd]，焦点随切（两个不同 pane id）；tab.select 由 Ctrl-1..9 绑定。未验证：tab.rename（F2，注入文字会被组字）与 tab.move（拖拽未定位到抓取带）。AC#1 要求五项齐全，故不勾，留人工约 30 秒。
<!-- SECTION:NOTES:END -->
