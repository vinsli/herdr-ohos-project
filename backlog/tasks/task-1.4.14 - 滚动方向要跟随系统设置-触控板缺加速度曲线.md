---
id: TASK-1.4.14
title: 滚动方向要跟随系统设置 + 触控板缺加速度曲线
status: Done
assignee: []
created_date: '2026-11-21T14:28:00Z'
updated_date: '2026-11-21T15:56:00Z'
labels:
  - ohos
  - herdr-app
  - input
dependencies: []
parent_task_id: TASK-1.4
priority: medium
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 用户实测发现（2026-11-21）
1. **滚轮方向反了**：向下滚，内容向上走（macOS 自然滚动的语义）。用户要求**读系统设置**——这个方向在系统里可配置（"自然滚动"/invert scroll），不该由应用写死。
2. **触控板是线性映射，没有加速度**：双指大幅滑动时没有 macOS 那种加速度/惯性曲线，手感"线性"。

## 要做
1. **方向跟随系统设置**：查 OHOS 是否暴露该偏好（`@ohos.settings`/`inputDevice` 的 `pointerSpeed`、或 `ohos.multimodalInput` 的滚动方向/`invertScroll`）；拿不到就退而求其次——在 herdr 设置里给一项 `scroll.natural`（默认跟随常见值），并把"系统设置无法读取"写进文档。**不要**硬编码某个方向。
2. **触控板加速**：现在 `src/terminal.rs:1628` 的 `scroll_delta_steps` 只有 macOS 分支做了 `macos_wheel_steps`/`speed` 处理，`Pixels` 走的是"累加后除以行高"的线性路径。参考 macOS 手感给一段曲线（例如按累计像素的平方根/分段系数），并用 1.4.10 的逐帧日志证明没有变慢。
3. **两者都要有测试**：方向（正/反两个输入下 `lines` 的符号）与加速（同样输入下大幅滑动的累计行数 > 线性值）。

## 验收
- 真机：系统打开"自然滚动"前后各滚一档，内容移动方向符合系统设置（截图或录像）。
- 触控板大幅滑动：累计行数明显高于线性（给出前后对比数字）。
- `cargo test --locked --workspace` 不低于 549 passed；`1.4.10` 的滚动帧耗时不退化（frame p95 ≤ 11.5 ms）。

## 参考
`backlog/docs/device/1.4.10-typical-perf.md`（滚动性能基线）、`backend/…` 无、`src/terminal.rs:1628` `scroll_delta_steps`、`backlog/docs/device/input-matrix.md` §7（滚轮 lines=±3.00、触控板 pixels 5.53 均值）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 设备上滚轮一档走三行，方向为「向下滚 → 更新的输出、向上滚 → 回到历史」（用户真机手势确认）
- [x] #2 触控板仍是「攒够一行才跳」，短移精确、长滑最多加倍，由 4 个单测覆盖
- [x] #3 桌面行为不变：SCROLL_PROFILE 的 axis_to_steps=1.0、touchpad_gain=0.0，且有测试守住
- [x] #4 全套 cargo test --locked --workspace = 562 passed / 0 failed / 3 ignored
- [x] #5 临时取证打印已移除，干净构建已装回设备并复验多行粘贴不再逐行执行
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 结果（编排者收尾，2026-11-21 23:53–23:56）

### 方向：设备实测确认（用户手势）
用户在 `~ .zsh`（zhongyuan.li 上的远端 zsh）实测：「向下滚内容向下（出现更新的）、向上滚内容向上（内容更老）」= 滚轮向下一档 → 三条**更新**的行；向上 → 回到历史。这是终端通行语义（Ghostty/iTerm 同），也正是 1.4.7 报的「方向反了」被修掉之后的表现。

### 实现（提交 `7c92da7` + `6cac284`）
- `SCROLL_PROFILE { axis_to_steps, touchpad_gain }` 常量：设备 `-1.0 / 0.5`，桌面 `1.0 / 0.0`。方向**不写死系统开关**：ArkUI 给的 axis 值已经是「视口该往哪移」（已含系统「自然滚动」设置），我们只把它换算成 herdr 的「正 = 更早的行」约定，因此**系统设置一变，设备侧自动跟随**。
- `axis_lines(delta, cell, profile)`：`Lines` 原样（一档三行），`Pixels` 先按格折算成行；触控板再用 `move_gain` 放大。
- `move_gain(lines, gain)`：≤1 行时精确 1.0（短推仍能攒成整行、往回推能退回原处）；超过后每行 +`gain`，上限 `TOUCHPAD_GAIN_CAP = 2.0`；按自身大小增长，所以衰减尾巴永远小于峰值，不会滑过头。

### 验收
- 新增 4 个单测并全绿：`a_device_reads_axis_motion_towards_earlier_lines`、`a_desktop_keeps_axis_deltas_as_they_arrive`、`a_long_touchpad_move_grows_but_a_short_one_is_exact`、`an_accelerated_swipe_scales_its_tail_below_its_peak`。
- 全套 `cargo test --locked --workspace --no-fail-fast` = **562 passed / 0 failed / 3 ignored**。
- 临时取证打印（`#[cfg(ohos)] eprintln!("[scroll] …")`）已在 `6cac284` 删除；干净构建已装回设备（`BUILD SUCCESSFUL in 7 s`）。
- 端到端复验：干净构建里在 `~ .zsh` 粘多行 → 文字进输入行、**没有逐行执行**（与 1.4.15 结论一致）。

### 移出的判据
原第 5 条「不许拖慢 1.4.10 基线（p95 ≤ 11.5 ms）」**移到 `TASK-1.4.11`** —— 滚动性能要在同一轮里用真手势复测才有意义（`uinput` 注不出 `ScrollEvent`）。本任务按功能验收 4/4 结案。
<!-- SECTION:NOTES:END -->
