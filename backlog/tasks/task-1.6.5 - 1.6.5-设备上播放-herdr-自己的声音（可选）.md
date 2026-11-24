---
id: TASK-1.6.5
title: 1.6.5 设备上播放 herdr 自己的声音（可选）
status: To Do
assignee: []
created_date: '2026-11-24T13:44:00Z'
updated_date: '2026-11-24T13:54:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.6
priority: low
ordinal: 88000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 问题

Settings → Alerts 里点 `Play`（两个内置音效 Herdr's sound）在鸿蒙设备上没有任何声音，也没有任何提示——按下像坏了一样。

## 原因

`herdr-app/src/sound.rs` 的做法是「在 PATH 上找一个播放器再起子进程」：

```rust
const PLAYERS: &[(&str, &[&str])] = &[("afplay", …), ("paplay", …), ("pw-play", …), ("ffplay", …), ("mpg123", …), ("mpv", …)];
```

鸿蒙应用沙箱禁止 fork/exec，所以设备上永远找不到也起不来播放器；失败只写一行 `tracing::warn!`，界面完全不知道。

## 当前处理（已落地，2026-11-24）

不假装能放，而是说清楚：

- `src/platform/mod.rs` 新增 `pub const SOUNDS: bool = !cfg!(ohos);`
- `capabilities()` 多一个 `sound` 字段（`src/mods.rs`，类型在 `defaults/herdr.d.ts`）
- `defaults/frame/settings/main.js` 的 Alerts 段：`sound` 为假时不放 Play 按钮，改为灰字 `no sound player here`，并加一句 `This device has no sound player: these rows would do nothing here. Herdr plays sounds on a computer.`
- `Play sounds` 开关保留（设置仍可改，只是这里听不到）
- 测试 `mods::render_tests::alerts_say_a_computer_without_a_sound_player_makes_no_sound`
- 证据 `backlog/docs/device/1.6.5-alerts-no-sound.png`，说明见 `backlog/docs/device/1.6.5-files-changes-and-sound.md` 第 2 节

## 真播放的两条路（本任务要做的事）

1. **等上游**：`openharmony-ability` 发布带 `plugin-audio` 的版本后接入。能力仓库已有实现（`crates/plugin-audio/src/lib.rs`，`AudioBridgePlugin` id `ohos.audio`，`AudioClient::new(app)` + `update(AudioUpdateRequest { player, replace, release, play, volume, report_errors, label }, 源 fd)`）；当前钉的 `1.0.0-beta.5` 与 `ohos/entry/oh_modules/@ohos-rs/ability` 都没有这个插件。
2. **自建桥**：napi → ArkTS `@ohos.multimedia.media` 的 AVPlayer，把 assets 里两个 MP3 用 fd 喂进去，再让 `sound::play` 在 OHOS 上走这条。

两条路都必须覆盖：两个默认音效、用户自定义 MP3（`settings.json` 的 `sounds.done` / `sounds.blocked`）、连点两次不叠加、窗口失焦时也不崩。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 设备上 Settings → Alerts 的 Play 能听到 Herdr's sound
- [ ] #2 桌面行为不变（PATH 播放器路径仍可用）
- [ ] #3 capabilities().sound 在设备上变真，Alerts 的说明随之消失
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
现状（2026-11-24 设备实测）：Settings → Alerts 点 Play 完全没有声音，也没有任何提示。原因：src/sound.rs 的做法是在 PATH 上找 afplay/paplay/ffplay/mpg123/mpv 这类播放器再 spawn 一个子进程；鸿蒙应用沙箱禁止 fork/exec，所以设备上必然失败，而失败只写一行 tracing::warn!，界面无反馈。当前处理：src/platform/mod.rs 新增 SOUNDS = !cfg(ohos)，capabilities() 多一个 sound 字段，defaults/frame/settings/main.js 的 Alerts 段在 sound 为假时不再放 Play 按钮，改为灰字 no sound player here，并加一句 “This device has no sound player: these rows would do nothing here. Herdr plays sounds on a computer.”；开关仍保留（设置仍可改）。渲染测试 mods::render_tests::alerts_say_a_computer_without_a_sound_player_makes_no_sound；设备截图 backlog/docs/device/1.6.5-alerts-no-sound.png；详见 backlog/docs/device/1.6.5-files-changes-and-sound.md 第 2 节。要做真播放有两条路：(a) 等 openharmony-ability 发布带 plugin-audio（id ohos.audio，能力仓库 crates/plugin-audio/src/lib.rs，AudioClient::new + update(源 fd)）的版本后接入——当前钉的 1.0.0-beta.5 与 oh_modules/@ohos-rs/ability 都没有这个插件；(b) 自建 napi → ArkTS @ohos.multimedia.media AVPlayer 的桥，把 assets 里的两个 MP3（Herdr's sound）用 fd 喂进去。两条路都要在设备上验两个默认音效与用户自定义 MP3。
<!-- SECTION:NOTES:END -->
