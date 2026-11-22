---
id: TASK-1.4.33
title: Attached 模式下批量 IME 提交会丢字节（200 字符注入丢 4 个数字）
status: Done
assignee: []
created_date: '2026-11-22T09:00:00Z'
updated_date: '2026-11-22T15:16:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
priority: low
ordinal: 81000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
现象：用 `uitest uiInput text '<200 字符>'` 一次注入时，远端 PTY 只收到 196 字节（期望 200），丢掉的全是数字（expect 偏移 14-15 = `31`、20 = `2`、38 = `1`）。

对照（同一构建、同一设备，全部正确）：
- `uitest uiInput text 'echo A1B2C3'` → 输出 `A1B2C3`
- `uitest uiInput text 'echo K'` + 物理键 `keyEvent 2001 2002 2003` → `echo K123`
- `uitest uiInput text 'echo 1234567890'`、`'echo 1111222233334444'` → 数字完整

证据：`backlog/docs/device/1.4.23-attached-default.md` §5、§6（含 payload/got 二进制与 md5：期望 `200B / dca98aca…`，实收 `196B`）；`backlog/docs/device/1.4.23-ime-origin.md` §7。

推测方向：长串被 ArkUI 拆成「IME 提交块 + 逐键事件」，块边界上的数字键被标 `ime_consumed` 后丢弃（补丁 0009 只覆盖带 Ctrl/Alt/Super 的组合键）。需要插桩（`vendor/gpui-ohos/src/ohos/keyboard.rs` 的提交分支 + `src/terminal.rs` 的 `typed_char` 分支各一行日志）确认是提交块被丢，还是两条路径去重时丢了。

影响面：真实用户逐键打字、`Ctrl+V` 粘贴都不走这条路；只有合成输入/一次性长串提交会命中，因此定为 LOW。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 复现脚本可用：一段能稳定产出 196/200 的注入脚本落在 backlog/docs/device/ 下
- [x] #2 插桩定位到具体层（ArkUI 提交块 / 键盘事件 / herdr 侧去重）并给出 hilog 原始行
- [x] #3 修好，或给出「不改」的技术理由（含对真实 IME 长串提交的影响评估）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-11-22 23:1x 定案并修好。根因不是注入层丢字节：平台的 ime_consumed 把键分两类——被输入法取走的（字母，=true）根本到不了 app，只能靠提交文本进来；没被取走的（数字，=false）不会出现在提交里，而 src/terminal.rs 在 Attached 模式下对可打印 KeyDown 一律 return（假设输入法会提交），于是数字既没被提交也没被自己打，凭空消失。插桩证据（keyboard.rs 早退处 println!，log::info! 会被 EnvFilter 滤掉）：A/B/D ime_consumed=true，Key0/Key1/C ime_consumed=false。修法：Attached 下照常把可打印键发给 PTY 并记进 typed_chars（500ms），输入法提交先过 commit_text() 把刚打过的字符各去掉一份，组字汉字照常通过。单测 5 条（去重/保留/组字/只抵一次/过期），全套 582/0/3。真机逐字节复验（远端 zsh 写文件 + ssh 读回）：a1b2c3d4e5→10B、abcdefghij→10B 无双写、中文测试→12B、aa11bb22→8B、Zz9a8b7中文→13B。踩坑：采集命令的文件名不能带数字，否则数字被丢后重定向目标跟着变，读回空文件（一度误判修没生效）。文档 backlog/docs/device/1.4.33-ime-commit.md，herdr-app 提交 c761cc9，项目仓库 980b3f3。同根因在 gpui 文本框（prefer_character_input 恒 false）还有一份，另立 1.4.34。
<!-- SECTION:NOTES:END -->
