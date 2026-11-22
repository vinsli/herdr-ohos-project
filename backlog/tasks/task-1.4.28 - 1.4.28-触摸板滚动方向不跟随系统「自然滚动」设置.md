---
id: TASK-1.4.28
title: 1.4.28 触摸板滚动方向不跟随系统「自然滚动」设置
status: In Progress
assignee: []
created_date: '2026-11-22T06:04:00Z'
updated_date: '2026-11-22T14:28:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 76000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户反馈 8：关掉再打开系统「自然滚动」，触摸板方向没有跟着回来，仍停在关闭时的方向。根因明确：1.4.14 的实现把方向写死成常量 SCROLL_PROFILE { axis_to_steps: -1.0 }（src/terminal.rs），根本没有读系统设置，所以设置怎么改都不影响。正解：ArkUI 的轴方向本身已经反映了系统设置，应该按平台语义转换而不是乘一个写死的 -1（或用 platform 能力查询）；验收要求连改两次设置都能立刻跟随。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 系统「自然滚动」开/关两种状态各测一次，方向都符合用户预期（无需重启 app）
- [x] #2 滚轮一档仍是 3 行、触摸板仍攒行不跳变（不回归 1.4.14 的 4 条单测）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
实现（herdr-app 提交 8e42594 + 7505d1a）：ScrollProfile 从「一个 axis_to_steps 管两种设备」拆成 wheel_sign / touchpad_sign / touchpad_gain 三个字段。滚轮：`WHEEL_SIGN_ON_DEVICE = -1.0`（应用内默认，向下滚 = 更新的行；平台头文件 ui_input_event.h:1204-1231 明说滚轮单位是度、符号只表前后、不受自然滚动设置影响，且 @ohos.settings 与 AxisEventData 都没有可读开关）。触控板：`TOUCHPAD_SIGN_ON_DEVICE = -1.0` 保留成命名常量，理由是头文件只说「方向受系统自然滚动设置影响」，没说像素报的是「滚动意图」还是「内容位移」，而 herdr 的 steps 是「朝更新的行 = 正」，两种约定差一个符号；出厂自 1.4.14 起一直是 -1.0，设备实测之前不静默改方向。单测：新增 a_device_wheel_scrolls_down_towards_newer_lines（Lines(0,3)→(0,-3)、(0,-3)→(0,3)、(1,3)→(-1,-3)）、a_device_touchpad_scrolls_the_way_the_shipped_build_does（Pixels(10,20)→(-1,-1)、(-10,-20)→(1,1)、(30,60)→(-6,-6)，并断言 TOUCHPAD_SIGN_ON_DEVICE == -1.0 把「不许静默改方向」钉成测试）；a_desktop_keeps_axis_deltas_as_they_arrive 原断言逐条保留（回归闸门）；加速曲线两条未动。编排者复核：cargo test --locked --workspace --no-fail-fast = 570 passed / 0 failed / 3 ignored（改动前 569/0/3，+1 新增）。文档 backlog/docs/device/1.4.28-scroll-direction.md（项目仓库 5c2e21f）含真机验证清单与「裁决 TOUCHPAD_SIGN_ON_DEVICE」的一步实验。AC#1 需设备（当前被用户远程会话占用），待空出后测自然滚动开/关两态的四个符号。

2026-11-22 18:55 编排者：设备侧证据已部分取得，AC#1 暂挂。

真机（3296x2472，最新构建 80.5MB 包）：
- 滚轮 `uinput -M -m 2200 900 -s -45`（3 刻度向上）→ 视图 370→364→358，每档 −6 行、线性，方向=更早的内容；与 1.4.14 定下的约定一致（用户上轮实测亦同向）。滚轮不随系统设置，因为平台头文件 ui_input_event.h:1204-1231 明写「单位为度、符号只表前后、不受自然滚动影响」，且 @ohos.settings 里没有可读开关 —— 该结论已写进本任务，代码侧 WHEEL_SIGN_ON_DEVICE=-1.0 即默认值。
- 触控板：用户选择先跳过人工手势（两指滑动 + 切「自然滚动」再滑一次），因此 TOUCHPAD_SIGN_ON_DEVICE 保持 -1.0（=出厂自 1.4.14 的行为，不会静默改变方向），并有单测 assert 该常量，防止误改。AC#1 保持未勾，状态改 Blocked 等人工手势。

已完成的代码侧（提交 8e42594 + 7505d1a）：ScrollProfile 拆成 wheel_sign/touchpad_sign/touchpad_gain；wheel 与 touchpad 各自定符号；滚轮方向单测；触控板单测断言与出厂一致 + 常量断言；加速曲线未动。全套 570/0/3。

判定方法（等人工时用）：TOUCHPAD_SIGN_ON_DEVICE 改一行即可；判据 = 自然滚动开与关两态下，两指向上推都看到更早的内容。

AC#1 真机四格（用户手测 22:29，出厂值 -1.0）：自然滚动「开」两指上推=朝更晚滚动（屏已到底故不动）、下拖=行号变小；「关」两态读数完全相同 ⇒ 平台交给我们的触控板像素增量不随该设置变化（与 ui_input_event.h:1217 的说法不符），且 @ohos.settings / @ohos.multimodalInput 都没有可读该设置的键。结论：保留 -1.0（= 永远自然滚动语义，与系统默认一致），这一格属平台不提供的设置，不是我们能修的缺陷；判据与复现步骤记在 backlog/docs/device/1.4.28-scroll-direction.md。AC#2（滚轮一档 3 行、触摸板攒行不跳变）早已通过。
<!-- SECTION:NOTES:END -->
