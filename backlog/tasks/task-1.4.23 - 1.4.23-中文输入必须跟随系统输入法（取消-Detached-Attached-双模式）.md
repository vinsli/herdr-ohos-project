---
id: TASK-1.4.23
title: 中文输入跟随系统输入法（pre-IME 验证、fork 与上游 PR）
status: To Do
assignee: []
created_date: '2026-11-22T06:04:00Z'
updated_date: '2026-11-22T06:39:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 71000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
（本任务吸收 `TASK-1.4.19`）目标是让设备上的输入**跟随系统输入法**，用户不需要任何「中文模式」开关；同时把 Ctrl/Shift 组合键、Tab 这类终端必需的控制输入治好。全部结论先在设备上验证，再决定是否向上游提 PR。

### 一、为什么今天会有「两种模式」

三层叠出来的，不是设计偏好：

1. 鸿蒙的输入模型：文本只能来自「输入法编辑器组件」（TextInput/RichEditor 一类），没有「窗口级原始按键 + 组字并存」的桌面式模型。
2. 我们依赖的 `openharmony-ability 1.0.0-beta.5` 把它暴露成两个互斥操作——`src/app.rs:1303-1314 try_attach_ime_for`（注释原话 "Attach without opening the soft keyboard. **Ownership transfer** is serialized on the UI thread."）、`:1317-1325 try_detach_ime_for`、`:1327` "Logical editor focus is independent of soft-keyboard visibility"；文本经 `src/input/ime.rs:90` 的 `insert_text` 回调到达。
3. GPUI 是桌面框架，且 `vendor/gpui-ohos/src/ohos/keyboard.rs:133` 对每个键恒定 `prefer_character_input: false`，而 gpui-pre 只在它为真时才把 `key_char` 插进焦点 `InputState`（`vendor/gpui-pre/src/window.rs:6381-6390`）⇒ Detached 下文本框无人补字符（1.4.20 已修，补丁 0007）。

于是 patch 0003 把它做成进程级 `ImeMode`，默认 Detached（终端要 `d` 走 `KeyDown`）。

### 二、pre-IME 链路：上游已经有，而且我们的构建已经启用（2026-11-22 复核后的关键更正）

先前的说法「运行时没在编辑器节点挂 pre-IME」**不准确**，实际是三层都已经接好：

1. 上游 `openharmony-ability` 的 `crates/ability/src/render/xcomponent.rs:534-568`，`KeyboardInputDelivery::ArkUi` 分支：
   - `xcomponent_native.on_key_pre_ime(move |event| { … callback.key(data); None })`（`:540-551`）——**输入法之前**就把 `KeyboardEventData` 交给应用，并留一份 `data.response`；
   - `xcomponent_native.on_key_event(...)`（`:552-566`）在输入法之后检查：若应用 `response.consume()` 过，则 `input.set_consumed(true); input.stop_propagation(true);` ⇒ 输入法不再处理该键。
   - `KeyboardEventData` 带 `ime_consumed: bool`（注释："The transition was handled before post-IME delivery"）与 `response: KeyboardEventResponse`（`consume()`）。
2. 我们这一侧 `vendor/gpui-ohos/src/ohos/platform.rs:631` 已经 `app.set_keyboard_input_delivery(openharmony_ability::KeyboardInputDelivery::ArkUi)`，失败才退回 raw 并 `warn!("Using raw OHOS keyboard input")`。
3. `vendor/gpui-ohos/src/ohos/window.rs:3406-3418` 处理 `InputEvent::ArkUi(ArkUiInputEvent::Key)`：`handle_arkui()` → 逐个 `dispatch_keyboard_input(input, true)`，任一命中就算 consumed → `response.consume()`；而 `vendor/gpui-ohos/src/ohos/keyboard.rs:86` 在 `event.ime_consumed` 为真时只更新修饰键状态、不再派发。
4. `vendor/gpui-ohos/Cargo.toml:38` 已开 `features = ["keyboard", "mouse", "drag"]`，`keyboard` 隐含 `ohos-arkui-binding/api-15`，设备 API 26 满足 ≥14 的校验。

⇒ **所以「fork 加 onKeyPreIme」这件事上游已经做完了**；现在要查的是「为什么 Attached 下我们要的键没有按预期被 consume/投递」。三个插桩点（P0 要逐跳取证）：
- A `crates/ability/src/render/xcomponent.rs:540` 的 pre-IME 闭包：键是否到这里、`code/action/unicode/pressed_keys` 是什么；
- B `vendor/gpui-ohos/src/ohos/keyboard.rs:86`：`ime_consumed` 是否为真（为真则不派发）、修饰键快照是否对；
- C `vendor/gpui-ohos/src/ohos/window.rs:3415`：`consumed` 是否为真（为真才 `response.consume()`）；
- 另需确认 `platform.rs:631` 的 `set_keyboard_input_delivery` 没有静默失败（hilog 有 `Using raw OHOS keyboard input` 就说明退回 raw 了）。

只有 A/B/C 三跳都证明「上游无法表达我们的需求」时才需要 fork；否则改我们自己的策略即可（例如：终端模式下把 Ctrl/Alt/Super 组合与 Tab 一律 consume，把可打印键留给输入法组字）。

上游仓库与贡献条件（已 clone 到 `~/Documents/github/ability`，`main` = `9469cf1 chore: release v1.0.0-beta.6`）：
- 真仓库是 `github.com/harmony-contrib/openharmony-ability`（`@ohos-rs/ability` 的 `oh-package.json5` 里 `repository` 字段），**不是** `ohos-rs/ability`（克隆会 404 要求凭据）。
- 结构：Rust 在 `crates/ability` 与 `crates/plugin-*`，ArkTS 在 `native_ability/`（`MainPage.ets:74` 的根容器 `onKeyPreIme` 与 beta.5 一致），另有 `plugins/`、`demo/`、`docs/`。
- `AGENTS.md` 的硬规矩：Rust 与 ArkTS 双栈、napi 只能传具名类型**不许 JSON**、`cargo check --workspace`、`cargo test -p … --lib`、`pnpm run lint`（oxk lint + clippy `-D warnings`）、`pnpm run prek`、host 只能跑单测不能跑应用。

### 三、已知真机事实（用户 + 编排者实测，勿重复推翻）

- Attached 下 vim 能正常输入中文，Tab / Enter 正常；代码侧 `src/terminal.rs:1121` 只对可打印键早退（`typed_char()` 过滤控制字符与 Ctrl/Alt/Cmd 组合），控制键仍走 `key_bytes`。
- Attached 下 `Ctrl+Shift+I`（切模式）、`Ctrl+Shift+P`（命令面板）注入不生效 —— 组合键被吞，是 `TASK-1.4.19` 的现象，本任务一并解决。
- Detached 下所有 `InputState` 收不到字符（已由 1.4.20 补丁 0007 修好，终端按键不受影响）。
- 中文输入法模式下敲 `ls` 会变成拼音组字、`|` `~` 变全角 —— 这是「跟随系统输入法」的必然结果（与其它应用一致），不算缺陷，但必须写进用户文档。

### 四、阶段计划（每阶段都要可判定的产出）

**P0 探针（约 10 分钟设备时间；只加临时日志，不提交）**
按第二节的 A/B/C 三个插桩点各加一行 `hilog`/`tracing::warn!`（A 在 vendored `openharmony-ability`、B/C 在 `vendor/gpui-ohos`），Attached 模式下注入 `c`、`Ctrl+L`、`Ctrl+Shift+I`（切模式）、`Tab`，`hdc shell hilog -r` 后逐次注入、`hilog -x` dump，判定：
- 每次按键在 A/B/C 三跳各留下什么（`code`、`ime_consumed`、`consumed`）；
- `platform.rs:631` 是否静默退回 raw（hilog 有 `Using raw OHOS keyboard input`）；
- 键盘事件是否同时出现在 XComponent raw 通路（双投递）。
结论写进 NOTES 后才动手，并据此选实现路径：
- 若只是策略缺失 → 改 `vendor/gpui-ohos`（导出 `patches/gpui-ohos/0008-*.patch`，校验脚本 8→9 项），不 fork；
- 若上游确实表达不了（例如 pre-IME 回调拿不到某些键、或无法在组字期间区分类别）→ 才 fork `harmony-contrib/openharmony-ability`，按第三节的前置条件做。

**P1 fork 并实现**
- fork `github.com/ohos-rs/ability`（本机 clone，先不 push）。
- ArkTS 侧：在 pre-IME 钩子里加一条策略分支——「应用声明要原始键时，把该 `KeyEvent` 交给原生侧并 `return true`」，默认关闭，靠一个显式开关打开（保证对既有用户零行为变化，这是 PR 能被接受的前提）。
- Rust 侧（仅当 P0 证明需要主动转发）：`openharmony-ability` 加一个 napi 入口接收该事件；走 `[patch.crates-io] openharmony-ability = { path = "vendor/openharmony-ability" }`，并同步 `patches/` 导出 + 校验脚本（与 gpui-ohos 同一纪律）。
- HAP 侧：`@ohos-rs/ability` 用本地路径依赖（`file:`）指向 fork，避免 `ohpm install` 覆盖。

**P2 设备验证**
Attached 模式下同时满足：中文可打（出候选框）、`Ctrl+Shift+P` 打开命令面板、`Ctrl+Shift+F` 打开查找、`Ctrl+L/C/D/Z` 到 PTY、Enter/Tab/Esc/方向键正常、粘贴与查找框不退化、无丢字。

**P3 收口与上游**
- 无论成败都要产出 `backlog/docs/device/1.4.23-ime-origin.md`（成因链 + 行号 + 实测），它是 PR 正文的底稿。
- 成功 → 起草 PR（ArkTS 补丁 + 可选的 Rust 入口 + 行为说明 + 测试方式），**提交前必须经用户同意**。
- 失败或代价过高 → 退回方案：默认 Attached（保留现状）+ 文档写明组合键限制；另立任务评估「HAP 自建 TextInput 组字管道」。

### 五、与其它任务的关系
- `TASK-1.4.19` 已并入本任务（Attached 下 Tab/Ctrl+Shift 被吞）。
- `TASK-1.4.20`（文本输入框）已完成，补丁 0007 是本任务的前置。
- `TASK-1.4.24`（CJK 字体）独立，不在此任务内。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 P0 探针结论落档：三种情形之一是实测判定（pre-IME 收到 / XComponent 同时收到 / 被菜单层吞），带 hilog 原始行
- [ ] #2 冷启动即跟随系统输入法：设备上直接可打中文（vim 与终端里出候选框），无需任何快捷键
- [ ] #3 Attached 下组合键到达应用：`Ctrl+Shift+P` 开命令面板、`Ctrl+Shift+F` 开查找、`Ctrl+L/C/D/Z` 到 PTY
- [ ] #4 控制键矩阵全部到 PTY：Enter/Tab/Esc/方向/Home/End/PgUp/PgDn/Delete，用 `cat -v` 取证
- [ ] #5 ASCII 逐字符单写不丢字：注入 200 个混合字符（含 . , " ' | ~ / - 与大小写）与期望串逐字节一致
- [ ] #6 键入延迟不退化：p95 ≤ 5.7ms（1.4.10 基线 4.78 × 1.2）
- [ ] #7 上游形态：fork 出的改动对默认配置零行为变化，附带可复跑的验证步骤；PR 是否提交由用户拍板
- [ ] #8 文档：`backlog/docs/device/1.4.23-ime-origin.md` 写完并进 `backlog/docs/README.md` 索引；用户文档写明全角/拼音组字属系统输入法行为
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
本任务吸收并取代 TASK-1.4.19（Attached 下 Tab/Ctrl+Shift 被吞、且切不回 Detached）。1.4.19 的 ID 已归档，不再单独跟踪。派工前置：TASK-1.4.24（字体 worker del_mwrfza1u_kb54）收工、设备空出。P0 探针只需约 10 分钟设备时间。
<!-- SECTION:NOTES:END -->
