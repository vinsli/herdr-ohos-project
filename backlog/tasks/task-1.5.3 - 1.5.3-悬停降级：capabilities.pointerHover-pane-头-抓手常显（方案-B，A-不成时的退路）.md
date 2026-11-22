---
id: TASK-1.5.3
title: 1.5.3 - 悬停降级：capabilities().pointerHover + pane 头/抓手常显（方案 B，A 不成时的退路）
status: Done
assignee: []
created_date: '2026-11-21T16:33:00Z'
updated_date: '2026-11-22T16:41:00Z'
labels:
  - ohos
  - herdr-app
  - ui
dependencies: []
parent_task_id: TASK-1.5
ordinal: 50000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
src/mods.rs:1329 附近加 pointerHover 能力标志（ohos 为 false），defaults/herdr.d.ts:27-31 与 defaults/mods/pane/main.js:87-91 改常显。注意 defaults/* 是跨平台共享 JS，只能靠能力标志门控，不许复制 defaults、不许猜平台。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 能力标志只在 ohos 为 false，桌面行为不变
- [ ] #2 设备上 pane 头按钮无需 hover 即可见并可点
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
不需要：1.5.2 的对照构建证明 hover 与 pane 头按钮在未改动客户端上就能用（0.2 s 内出现），所以不必做 capabilities().pointerHover 门控与常显 pane 头。保留本条作为历史方案记录。
<!-- SECTION:NOTES:END -->
