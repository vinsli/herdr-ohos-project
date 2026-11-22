---
id: TASK-1.5.11
title: 1.5.11 - space 全链路：远端新建 / 切换 / 重命名 / 拖拽排序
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
ordinal: 58000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
点 machine-new-<m> 建远端 space；若远端不可达记阻塞。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 新建 space 连上远端并出现在侧栏
- [ ] #2 拖拽排序后应用日志有 space.move
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
backlog/docs/device/1.5-shell-interactions.md §6：space.new 建出 95×32 的新 space 并出现在侧栏；Alt-1/2/3 是 space.select；只剩一个 tab 时 Ctrl+Shift+W 走 tab.close→space.close。AC#2（space.move 拖拽排序出 [cmd] space.move）未验证，理由同 tab.move。
<!-- SECTION:NOTES:END -->
