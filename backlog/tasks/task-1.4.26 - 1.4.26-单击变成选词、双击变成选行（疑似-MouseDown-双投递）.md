---
id: TASK-1.4.26
title: 1.4.26 单击变成选词、双击变成选行（疑似 MouseDown 双投递）
status: Done
assignee: []
created_date: '2026-11-22T06:04:00Z'
updated_date: '2026-11-22T11:06:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 74000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户反馈 6：期望是单击定位、双击选词、三击选行，实际单击就选词、双击选行。链路：src/terminal.rs 的 on_mouse_down → start_selection → Vt::select 把 press 交给 libghostty 的 selection_gesture_event，粒度完全由 ghostty 的「重复点击」判定决定（interval 500ms、distance 4 逻辑 px，见 src/vt.rs 的 select）。因此单次点击被判成重复点击，最可能是同一次物理按下被派发了两遍 MouseDown（gpui-ohos 里 XComponent 与 ArkUI onMouse 两条入口，1.4.12 已发现两条都在派发）。待验：在 on_mouse_down 打一条 click_count/次数日志，一次点击应只出现一条。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 一次物理单击只产生一次 MouseDown（日志证明）
- [x] #2 单击定位、双击选词、三击选行，真机逐项验证并给截图
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
根因（已实证）：一次物理点击被投递两遍 —— XComponent 的 Mouse 流 + 一路 Touch，后者的 event_tool_type 是 Unknown（手指标签是 Finger），旧过滤只挡 TouchPointTool::Mouse。抬起时 gpui 的 tap 合成又补了一次 MouseDown，libghostty 在 400ms 窗口内数到 2 次按下 → 单词粒度。修法：鼠标事件到达时打点，随后 1s 内的 Unknown 触点当作鼠标摹本丢掉（vendor/gpui-ohos/src/ohos/window.rs 的 is_mouse_contact + MOUSE_SHADOW_WINDOW），导出补丁 0010（clone herdr/fixes d438c48），门禁 check-vendored-gpui-ohos.sh 12 项。提交 ce2e41c。证据 backlog/docs/device/1.4.26-27-pointer.md（9 图/日志）。编排者复核：门禁 all 12 present、cargo test 564/0/3（我亲自跑）。

2026-11-22 18:50 编排者真机复验（UU 远程释放后，最新构建）：同一行 `echo alpha beta gamma delta`，uinput -M -g 点击同一坐标 1/2/3 次，三次截图对比 —— 单击：无选区、只有光标落在点击处；双击：命中词高亮（本次落在 echo）；三击：整行高亮。判据与 1.4.26 期望一致，设备侧 AC 补齐。
<!-- SECTION:NOTES:END -->
