---
id: TASK-1.4.27
title: 1.4.27 拖拽选区时被滚轮打断
status: Done
assignee: []
created_date: '2026-11-22T06:04:00Z'
updated_date: '2026-11-22T16:24:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 75000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户反馈 7：按住拖选多行时，如果同时触发滚轮，拖拽失效（选区被丢掉 / 不再跟随）。代码线索：src/terminal.rs 的 start_selection 里有个 selection_scroll 任务，50ms 一拍，条件 ——滚动会推进 FRAME 计数，拖拽中的自滚动很可能因此被判成「帧变了」而结束选择；另外 scroll() 里对 selecting 状态没有特殊处理。需要：拖拽中允许自动滚动扩展选区（拖到边缘滚动是桌面终端的标准行为），且滚轮不得结束拖拽。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 按住拖选 + 滚轮，选区继续扩展而不是消失（真机录屏/截图）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
根因（已实证）：滚轮让 ArkUI 补发一串 Pointer 事件，其中约 10ms 报 mouse_buttons_pressed=Some(false) 后又回到 Some(true)；旧代码见一次就 cancel_mouse_input() → MouseUp(-1,-1) → finish_selection，选区随之结束。滚轮事件本身比 cancel 晚 5ms 到，与滚动路径无关。修法：只有 Some(false) 持续 40ms 才认账（BUTTON_LOSS_CONFIRM / confirm_button_loss），Some(true)、新按下、set_hovered(false)、MouseAction::Cancel 语义不变。导出补丁 0011（1433ab4），提交 f6b3158。判据为日志（uinput 起第二个进程会掐断正在喂数据的 -g 拖动，所以拖拽中途滚轮只能以日志判定，不能看截图）：修复前 pointer move buttons=Some(false) → cancels mouse input → finish_selection pos=(-1,-1)；修复后同一串只留 button loss first report，拖动继续收 move。AC#2（拖到边缘自动滚动）不在本次范围，留在 1.4.11 之后的滚动单元里评估。

可选判据「拖到边缘自动滚动」拆成独立任务 TASK-1.4.35（LOW），本任务按已完成的 1 条判据收尾。
<!-- SECTION:NOTES:END -->
