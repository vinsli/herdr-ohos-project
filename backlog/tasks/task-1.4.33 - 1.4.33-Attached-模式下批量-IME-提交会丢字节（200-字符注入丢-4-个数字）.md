---
id: TASK-1.4.33
title: Attached 模式下批量 IME 提交会丢字节（200 字符注入丢 4 个数字）
status: To Do
assignee: []
created_date: '2026-11-22T09:00:00Z'
updated_date: '2026-11-22T09:01:00Z'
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
- [ ] #1 复现脚本可用：一段能稳定产出 196/200 的注入脚本落在 backlog/docs/device/ 下
- [ ] #2 插桩定位到具体层（ArkUI 提交块 / 键盘事件 / herdr 侧去重）并给出 hilog 原始行
- [ ] #3 修好，或给出「不改」的技术理由（含对真实 IME 长串提交的影响评估）
<!-- AC:END -->
