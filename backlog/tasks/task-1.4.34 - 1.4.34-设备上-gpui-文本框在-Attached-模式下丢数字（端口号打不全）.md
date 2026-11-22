---
id: TASK-1.4.34
title: 1.4.34 设备上 gpui 文本框在 Attached 模式下丢数字（端口号打不全）
status: To Do
assignee: []
created_date: '2026-11-22T15:16:00Z'
updated_date: '2026-11-22T15:22:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 82000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
同 1.4.33 的根因在 gpui 的 InputState 上还有一份：vendor/gpui-ohos/src/ohos/keyboard.rs 的 KeyDownEvent 恒 prefer_character_input: false，Attached 模式下文本框只从输入法提交取字，而数字不会被提交（ime_consumed=false）。证据：1.4.22 导入那次在机器地址框里敲 probe@192.168.3.144，落进去的没有数字；1.4.33 已证明数字在终端里因同一原因消失。目标：设备上任何 gpui 文本框（机器地址、查找框、设置项）都能完整打出数字与符号，且不与输入法提交双写。方向：KeyDown 时 prefer_character_input = !ime_consumed（被输入法取走的键根本到不了这里，所以不会双写）；终端侧已有 commit_text 去重，若 prefer_character_input 也让终端收到一次提交，去重逻辑会兜住。验收：① 机器地址框输入 user@host:2222 完整；② 查找框输入 abc123 完整；③ 中文组字仍只进一次；④ 全套测试不退化并新增单测。
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-11-22 23:2x 试过一条路，不成立，已撤回（没有提交代码）：把 vendor/gpui-ohos/src/ohos/keyboard.rs 的 KeyDownEvent.prefer_character_input 从恒 false 改成 !ime_consumed（被输入法取走的键根本到不了这里，理论上不会双写），同时给 TerminalView 加 accepts_text_input() -> false（终端靠 key_down 自己编码 Ctrl/方向键，不能被这条通路劫走；IME 提交走 dispatch_ime_event → replace_text_in_range，不经 accepts_text_input，所以中文不受影响）。真机结果：终端侧正常（a1b2c3d4e5 → 10 字节、中文测试 → 12 字节），但命令面板的搜索框注入 abc123 仍然只显示 abc —— prefer_character_input 只是改变 key_dispatch 的偏好，文本插入那条路没有把字符送到 gpui 的 InputState，所以问题不在偏好位。结论：这条路不解决，已 git checkout 撤回两个文件，设备上装回干净构建（q7w8e9中文 → 12 字节复验）。下一步方向：像 1.4.20 的 Detached 兜底那样，在 vendor/gpui-ohos/src/ohos/window.rs 里对 ime_consumed=false 的可打印键直接调 handler.replace_text_in_range(None, char)，但要先确认它相对 PlatformInput::KeyDown 的执行顺序（终端已经靠 key_down 自己打了一遍，若插入在其后就由 src/terminal.rs 的 commit_text 去重兜住；若在其前就会双写，需要先在插桩里把顺序打出来）。
<!-- SECTION:NOTES:END -->
