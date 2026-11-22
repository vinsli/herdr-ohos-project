---
id: TASK-1.4.34
title: 1.4.34 设备上 gpui 文本框在 Attached 模式下丢数字（端口号打不全）
status: Done
assignee: []
created_date: '2026-11-22T15:16:00Z'
updated_date: '2026-11-22T16:08:00Z'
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
修法已定案并落地（2026-11-23 00:2x）：在 gpui-ohos 后端修，不在 herdr 侧。patch 0012（clone herdr/fixes 提交 6d6162c，导出 patches/gpui-ohos/0012-ohos-insert-the-key-the-input-method-declines-in-eit.patch）。改法：① vendor/gpui-ohos/src/ohos/window.rs 去掉「只在 Detached 插入」的模式门，改成只要应用没消费这个键就插入（终端 stop_propagation → consumed=true，不会被插第二遍）；② 双向去重 IME_COMMIT_WINDOW=300ms + ime_commit/ime_inserted 两个记录，覆盖「提交先到」与「提交后到」两种顺序（第一版真机跑出 abcc123 才补的）。\n\n真机：面板搜索框 abc123 修前 abc、第一版 abcc123、最终 abc123（另测 abc123xyz 完整）；终端 q7w8e9中文 = 12 字节原样，a1b2c3d4e5=10、中文测试=12 未回退。门禁：patches 12 total 0 missing、check-vendored 13 项全绿、diff -r 与 clone 逐字节一致、workspace 582/0/3。VENDORED.md HEAD=6d6162c。文档 backlog/docs/device/1.4.34-text-field-digits.md。\n\n未做：软键盘组字回归（留 1.6 真机顺手看）；上游 PR 与 0009 一起等用户决定。

用户物理键盘复验通过（2026-11-23 00:0x）：命令面板搜索框打 abc123 正常；Add a machine 目标框打 zhongyuan.li@192.168.3.143:2222 → :2222 在、Add 变亮。另：命令面板里搜不到 add machine 是预期行为（它只是 run("mod.open",{name:"machine-add"}) 的按钮动作，src/commands.rs 无 machine.add，上游桌面版同样如此），已写进文档。
<!-- SECTION:NOTES:END -->
