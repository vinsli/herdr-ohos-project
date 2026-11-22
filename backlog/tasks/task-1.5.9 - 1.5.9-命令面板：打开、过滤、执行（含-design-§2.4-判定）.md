---
id: TASK-1.5.9
title: 1.5.9 - 命令面板：打开、过滤、执行（含 design §2.4 判定）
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
ordinal: 56000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ctrl-shift-p 打开；物理键盘敲 split 能过滤；执行项生效。若输入框需切 IME，按 §2.4 结论改 src/window.rs + src/mods.rs 十几行。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 面板可打开并显示命令列表
- [ ] #2 键盘过滤生效且选中项执行成功
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
backlog/docs/device/1.5-shell-interactions.md §7：Ctrl+Shift+P 打开面板（面板区亮度 10 → 36.4/42.1），Esc 关闭。AC#2 未验证：uitest uiInput text 注入的文字没有进入面板输入框（'split'+Enter 后无任何 [cmd] 日志），注入路径在 Attached 输入法下会被组字，留给人工。
<!-- SECTION:NOTES:END -->
