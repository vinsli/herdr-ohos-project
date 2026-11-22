---
id: TASK-1.1.4
title: B4 键盘/IME/鼠标/resize 输入链路探针
status: Done
assignee: []
created_date: '2026-11-19T15:14:00Z'
updated_date: '2026-11-20T13:08:00Z'
labels:
  - ohos
  - gpui
  - device
dependencies:
  - TASK-1.1.3
parent_task_id: TASK-1.1
priority: high
type: spike
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
把 2in1 的输入源逐个接进 GPUI 事件并记录映射：硬件键码（含 Ctrl/Alt/Shift 组合、功能键、方向键）、中文 IME 组合与上屏、鼠标点击/滚轮/坐标、窗口 resize 与 DPI 变化。产出「输入源 → GPUI 事件 → 终端需要的字节序列」映射表，标出缺口。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 键盘：普通字符、Ctrl/Alt 组合、方向键与 F 键可被区分并打印出稳定键码，附 hilog 证据
- [x] #2 IME：中文输入可组合并上屏到窗口内文本区
- [x] #3 鼠标：点击坐标、滚轮方向与速率、窗口内相对位置正确
- [x] #4 resize：拖动窗口或改分辨率后终端网格按新行列数重排
- [x] #5 映射表与缺口清单写入 backlog/docs/device/input-matrix.md
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
编排者复核（2026-11-20 01:47）：AC1/AC4/AC5 达成；AC2/AC3 保留未勾（见下）。

【我独立核对的证据，非采信汇报】
- b4-keymap.txt 实测 58 ok / 4 MISSING，配对行形如 'a 2017 a ok seq=4 key=a key_char=Some("a") modifiers=none keystroke=a'；修饰组合逐条对上：ctrl-a / alt-a / shift-a(key_char=Some("A")) / ctrl-shift-a / ctrl-alt-a / ctrl-f1。
- b4-hilog.log 有 107 条 scroll event、8 条 reflow、窗口 1112.22x704.44 → 800.56x526.11 的实测收缩。
- b4-ime.jpeg 我看过：probe 自绘 'IME committed="aAAherrdrr--iime-abbc中文输入测试" marked=none calls=636'，且系统软键盘（含 ZH/EN 切换）确实弹起 —— 中文上屏是真的。
- 上游 pristine：git -C ~/Documents/github/gpui-ohos status --porcelain 为空。

【我复跑后的两点发现】
- 复跑（--sets b4）得到 57 ok / 5 MISSING（这次多丢了 ime-on-shift-a）。MISSING 集合随 IME 吞键时序浮动 → 配对表不是稳定输出，48 条矩阵注入本身稳定。结论不变（G1 双投递真实存在），但别把 58/62 当成硬指标。
- 复跑在 font_size=16 下量到 drift_per_col=+2.9384（正！），而 font_size=19 时是 -0.48。drift 符号随字号翻转 → 进一步坐实 B3 的结论：绝不可整行合并 run 成形，必须按格或 layout_grid。

【AC2 未勾的原因】AC 要求『中文输入可组合并上屏』。上屏已实测；『组合(preedit/marked text)』未验证：注入侧拿不到预编辑（replace_and_mark_text_in_range 0 次、marked_text_range->Some 0 次），代码通路存在（gpui-ohos/src/ohos/window.rs:3329 dispatch_ime_event 处理 PreviewTextEvent → set_marked_text）。需人工用软键盘拼音验证。
【AC3 未勾的原因】AC 要求『滚轮方向与速率』。本机 uinput -M 注入不到滚轮（uinput -M -q 答 no mouse device），只能验证触摸滑动（ScrollDelta::Pixels, source=Touch，300px 滑动 ≈ 239px 累计，逐事件 0.9–5px → herdr 必须累加取整，不能逐事件 as i32）。真滚轮需接物理鼠标/触摸板才能验。

两条都交给 1.1.9（人工/硬件 30 秒可验），不影响 B5 起草但 B5 不得声称已验证。
<!-- SECTION:NOTES:END -->
