---
id: TASK-1.5.12
title: 1.5.12 - 右键菜单（design §2.6）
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
ordinal: 59000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
能注入则注入右键（uinput/uinput -M -c 均未验证可用），否则转 design §4.1 人工项。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 右键浮层出现且菜单项可执行（或明确记为人工项）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
记为人工项（AC 允许）：uinput 只有左键、uitest 没有右键，右键浮层无法注入验证。菜单类 overlay 组件本身在设备上可渲染（1.2 首启浮层、命令面板、Add a machine 对话框都是同一套 overlay 路径，见 ��。人工步骤：右键任意 tab，浮层应出现，按 Esc 关闭，点其中一项应执行。
<!-- SECTION:NOTES:END -->
