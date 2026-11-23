---
id: TASK-1.5.9
title: 1.5.9 - 命令面板：打开、过滤、执行（含 design §2.4 判定）
status: Done
assignee: []
created_date: '2026-11-21T16:33:00Z'
updated_date: '2026-11-23T14:51:00Z'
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
- [x] #2 键盘过滤生效且选中项执行成功
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
用户 2026-11-23 22:50 实测通过：Ctrl+Shift+P → 输入 split → 列表过滤到 Split right / Split down → Enter 分屏成功。
<!-- SECTION:NOTES:END -->
