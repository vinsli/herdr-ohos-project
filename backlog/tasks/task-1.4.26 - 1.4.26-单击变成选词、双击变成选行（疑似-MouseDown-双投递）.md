---
id: TASK-1.4.26
title: 1.4.26 单击变成选词、双击变成选行（疑似 MouseDown 双投递）
status: To Do
assignee: []
created_date: '2026-11-22T06:04:00Z'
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
- [ ] #1 一次物理单击只产生一次 MouseDown（日志证明）
- [ ] #2 单击定位、双击选词、三击选行，真机逐项验证并给截图
<!-- AC:END -->
