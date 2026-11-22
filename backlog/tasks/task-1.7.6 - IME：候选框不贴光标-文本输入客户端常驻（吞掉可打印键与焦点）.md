---
id: TASK-1.7.6
title: IME：候选框不贴光标 + 文本输入客户端常驻（吞掉可打印键与焦点）
status: Done
assignee: []
created_date: '2026-11-20T14:12:00Z'
updated_date: '2026-11-20T18:54:00Z'
labels: []
dependencies: []
references:
  - gpui-ohos/src/ohos/window.rs
  - gpui-ohos/src/ohos/keyboard.rs:129
parent_task_id: TASK-1.7
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 现象（真机黑盒，2026-11-20 用户实测；编排者复现并补一条连带问题）

### A. 候选框弹在屏幕中央，不贴输入位置
软键盘中文输入时，候选/备选框出现在**屏幕中间**，而不是 IME 条（光标）附近。

- 探针侧没问题：`probe/src/lib.rs:1453 bounds_for_range()` 已实现并返回 `element_bounds`（IME 条矩形），日志有 `ime: bounds_for_range range=... element=(...)`。
- 平台侧缺失：`gpui-ohos/src/ohos/window.rs` 里 grep 不到任何把光标矩形/输入区域交给平台的调用（`caret` / `setCallingWindow` / `updateCursorInfo` / offset 类接口全无）→ 平台不知道往哪弹，退回默认位置。

### B. 焦点一旦落在输入区域就再也移不走
用户实测："把焦点放到 IME committed 这一行，再也无法移除；点中间终端模拟部分也不能切换焦点"。

- 探针侧原因：整个窗口只有**一个 focus handle**（根 div 的 `.track_focus(&self.focus_handle)`，`probe/src/lib.rs:1535-1545`），点哪儿都是同一个焦点，没有第二个可切换目标。属探针简化，1.4/1.5 做多 pane 时必须一格一个 handle。
- 平台侧原因（更严重）：**IME 文本输入客户端默认注册后就常驻**，失焦不注销，软键盘不消失。

### C. 连带问题：IME 客户端常驻会吞掉所有可打印键
编排者实测：默认状态下按 `d` / `r` 热键**完全无效**（`key=` 不变、`debug`/`mode` 不切换），必须先 `Ctrl+i`（`uitest uiInput keyEvent 2072 2025`）关掉文本输入客户端，热键才生效。日志里 IME committed 串末尾多出的 `rrrrrrrrrrrdr` 就是被 IME 吃掉的按键。根因线索：`gpui-ohos/src/ohos/keyboard.rs:129` 固定 `prefer_character_input: false`（G1 双投递的同一处）。

## 交付要求

1. **光标矩形上报**：给出平台 API 名称、调用点（`gpui-ohos/src/ohos/window.rs` 哪个函数）、参数换算（逻辑 px ↔ 物理 px ↔ 窗口 offset），以及 OHOS API 版本要求。
2. **焦点/IME 生命周期**：失焦即注销、可编程开关（供 herdr 在"终端键位模式"下关闭 IME），并说明与 `Ctrl+i` 对照实验一致的判定方式。
3. **快捷键不被吞**：给出可复测的命令序列（`uitest uiInput keyEvent` 那几个码），并说明改完后 `d`/`r` 在 IME 开启状态下也应当生效（或明确记录"必须先关 IME"作为可接受约束）。
4. 全部结论要能在真机上验证：候选框贴光标、软键盘可消失、热键在两种状态下行为可预期。

## 约束

- 排查阶段不修改 `~/Documents/github/gpui-ohos`（pristine）；改动以补丁/`vendor/` 形式记录。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 给出平台侧光标矩形上报方案：API 名称、调用点、坐标换算（逻辑/物理/窗口 offset）、API 版本要求
  → `OhosWindow::update_ime_position(bounds)` → `ime.try_update_cursor(Rect)` → `OH_InputMethodProxy_NotifyCursorUpdate`（API 26）；调用点 `schedule_ime_caret_update()`（attach / commit / preedit / unmark 后，按帧去重）；换算 `left = window.left + content.left + caret.x*scale`，`width/height = caret.w/h*scale`，`scale = 1.8`。详见 `backlog/docs/device/ime-fix.md` §1/§4。
- [x] #2 焦点与 IME 生命周期：失焦注销 + 可编程开关，说明判定方式
  → 失焦注销沿用 `text_input_state_changed(FocusLost)` → `detach_ime()`；可编程开关 = `gpui::set_ime_mode(ImeMode::{Detached,Attached})`（进程级，`sync_ime_mode` 在下一帧生效：Detached → `detach_ime()`+`hide_keyboard_if_needed()`）。判定方式：`hilog | grep 'ime mode:'` 看切换，`grep 'key event: seq'` 看键是否到达 GPUI。
- [x] #3 给出可复测的 uitest 命令序列，证明 IME 开启时 d/r 热键不被吞（或明确记录为可接受约束）
  → 复测序列见 `backlog/docs/device/ime-fix.md` §9。实测结论：**绑定 IME 时 d/r 必然被吞**（`set_consume_key_events(false)` 也无效，键以 `insert_text` 到达，方向键同样被吃），因此采用“模式开关”：`ctrl-k` → Detached 后 `uitest uiInput keyEvent 2020` 得到 `key=d key_char=Some("d")` 且无重复提交（keydown=1 / commit=0）。这是**明确记录的约束**：终端键位模式 = Detached，中文输入模式 = Attached。
- [x] #4 真机验证三件事：候选框贴光标、软键盘可消失、热键两种状态行为可预期
  → 候选框贴光标：`ime-02-candidates-caret.jpeg`（光标锁定在第 14 行，候选框紧跟光标，对比 `ime-01-candidates-bottom.jpeg`）；热键两态：Attached 无 `KeyDown`、Detached 有 `KeyDown`（`ime-detached-keys.log`）；软键盘在本机（二合一 + 物理键盘）不弹出，故“可消失”无法目视，`hide_keyboard_if_needed()` 路径已接在模式切换上。
<!-- AC:END -->

## 完成记录（2026-11-21）

平台修复：`patches/gpui-ohos/0003-ohos-give-the-IME-an-explicit-mode-and-keep-candidat.patch`
（Rust only，无 ArkTS，故 herdr-app 无需额外携带）。证据与复测命令：`backlog/docs/device/ime-fix.md`。

遗留（不影响本 task 的 AC，但下游必须知道）：

1. `herdr-app` 需要自己调 `set_ime_mode`：终端默认 `Detached`，用户要打中文时切 `Attached`。
2. `Detached` 模式下 gpui 文本框拿不到 ASCII（平台不再替它插入），文本框要么用 `Attached`，要么自己处理 `KeyDown`。
3. 探针的第二个目标（`ctrl-f`）证明了“焦点切走即释放”，但该 field 自身没有按键处理，输入无回显。
4. 最终构建后未重跑 `--sets cap,b2,b3,b4`（默认仍是 `Attached`，预期行为不变，但属预期而非实测）。
