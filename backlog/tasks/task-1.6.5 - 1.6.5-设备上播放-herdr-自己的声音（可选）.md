---
id: TASK-1.6.5
title: 1.6.5 设备上播放 herdr 自己的声音（可选）
status: To Do
assignee: []
created_date: '2026-11-24T13:44:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.6
priority: low
ordinal: 88000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK 新增：设备上的声音（可选，LOW）。

现状：`src/sound.rs` 的做法是在 PATH 上找 afplay/paplay/ffplay 等播放器再 spawn，设备沙箱不能启动程序 ⇒ 永远无声；已在 Settings → Alerts 用 `capabilities().sound` 明确说明（见 `backlog/docs/device/1.6.5-files-changes-and-sound.md`）。

真播放需要：等 `openharmony-ability` 发布带 `plugin-audio`（`ohos.audio`，能力仓库 `crates/plugin-audio/src/lib.rs`）的版本，或自建 napi → ArkTS AVPlayer 桥。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 设备上 Settings → Alerts 的 Play 能听到 Herdr's sound
- [ ] #2 桌面行为不变（PATH 播放器路径仍可用）
- [ ] #3 capabilities().sound 在设备上变真，Alerts 的说明随之消失
<!-- AC:END -->
