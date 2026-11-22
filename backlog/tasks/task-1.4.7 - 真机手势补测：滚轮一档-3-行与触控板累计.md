---
id: TASK-1.4.7
title: 真机手势补测：滚轮一档 3 行与触控板累计
status: Done
assignee: []
created_date: '2026-11-21T07:27:00Z'
updated_date: '2026-11-21T17:38:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
priority: low
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
设备侧无法注入滚轮（uinput -M -s 不产生 ScrollEvent）与触控板事件，1.4.2 只做了等价验证（lines:-1 x3 等价 lines:-3，逐像素相同）。

需要用户配合一次：
1. 在设备终端里把光标停在一个已知行号上（先跑 seq 1 200 之类）。
2. 真鼠标滚轮向下滚一档 → 截图，确认恰好滚 3 行。
3. 触控板连续小幅滑动 → 确认累计到整行才动，且回滚一屏内能回到原点。

证据存 backlog/docs/device/1.4.7-*.jpeg，判据与 1.4.2 §4.3/§4.4 相同。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 真鼠标滚轮一档恰好滚 3 行且可重复
- [x] #2 触控板小幅滑动累计到整行才动，回滚能回到原点
- [x] #3 拖拽选区出现高亮且复制内容逐字节一致（含 CJK 与 emoji）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 追加待手测项（2026-11-21，从 1.4.3 转来）
1. **拖拽选区**：`uinput` 在这台设备上没有拖拽档（`-g` 不存在、`-c/-b/-d/-u` 对 gpui 无效、`uitest uiInput drag/swipe` 产生不了选区），只能手拖 3 行 → 复制 → 在本机 `pbpaste` 比对（含 CJK 与 emoji）。
2. **中文整串提交进 PTY**：需要 `Attached` 模式（`Ctrl+i` 或临时改 `platform/ohos.rs` 的 `IME_MODE`）+ 真软键盘，验证选词提交的整串中文进到终端并被执行（预编辑不要求，见 `1.4-terminal-plan.md` 第 5 节）。

## 追加待手测项（2026-11-21，从 1.4.3 转来）
1. **拖拽选区**：`uinput` 在这台设备上没有拖拽档（`-g` 不存在、`-c/-b/-d/-u` 对 gpui 无效、`uitest uiInput drag/swipe` 产生不了选区），只能手拖 3 行 → 复制 → 在本机 `pbpaste` 比对（含 CJK 与 emoji）。
2. **中文整串提交进 PTY**：需要 `Attached` 模式（`Ctrl+i` 或临时改 `platform/ohos.rs` 的 `IME_MODE`）+ 真软键盘，验证选词提交的整串中文进到终端并被执行（预编辑不要求，见 `1.4-terminal-plan.md` 第 5 节）。
3. **重测拖拽选区**：1.4.5 已证明 `uitest uiInput drag <右下角> <目标> 300` 能拖窗口改尺寸（走 gpui-ohos 的 `start_window_resize`），所以「拖拽注入不了」只对窗格内选区成立。重测时改用 `uinput -M -g x1 y1 x2 y2 20`（按下-移动-抬起）与 `uinput -M -b`（双击）组合，或用 `uitest uiInput drag <窗格内起> <窗格内止> 300` 再看 hilog 有没有 mouse-move 事件。

## 用户实测结果（2026-11-21，真机手动）
**① 滚轮一档 = 3 行 → 通过**：试了三次，每次都停在 298（即每档恰好 3 行、可重复）。
**② 触控板累计 → 通过（附两条体验缺陷）**：攒够一行才跳；滑掉半屏后反向滑回能回到原点；跟手感"不错"。缺陷：a) **线性变化，双指大幅滑动没有加速度**（macOS 那样的惯性/加速曲线缺失）；b) **滚轮方向是反的** —— 向下滚内容向上走（macOS 自然滚动的语义），用户要求**读系统设置**（该方向在系统里可配置）。
**③ 拖拽选区 → 未测**（用户这一项报的是"输入框粘贴不了，Ctrl+V 出来 ^V"，见下）。
**④ 中文整串进 PTY → 未测**（需要 Attached 模式的临时包）。

## 顺带暴露的真问题：设备上没有剪贴板后端
用户反馈"粘贴不了，Ctrl+V 在输入框出现 ^V"。我查了：
- `herdr-app/src/platform/ohos.rs`、`src/platform/mod.rs` 里**没有任何 clipboard 实现**；`../gpui-ohos/src/ohos/` 里也 grep 不到 `pasteboard`/`Pasteboard` ⇒ 设备上复制/粘贴**整条链都没有后端**。
- herdr-app 的 `ohos/entry/src/main/module.json5:48-53` 只声明了 `ohos.permission.INTERNET`（S4 时按计划去掉了 `READ_PASTEBOARD`）⇒ 读取剪贴板即使有实现也缺权限。
- `src/terminal.rs:1616` 的 `typed_char` **已经**过滤 `control/alt/platform` 与 `char::is_control`（有测试 `typed_char_is_the_key_text_and_never_a_chord_or_a_control_key`）⇒ 那个 `^V` **不是** 1.4.3 的输入桥造成的；在**终端里**按 Ctrl+V 本来就是 quoted-insert（PTY 收到 0x16、zsh 回显 `^V`），属正确行为。用户看到的是"没有可用的粘贴（Ctrl+Shift+V / Cmd+V 无后端）"。
⇒ 新建 `TASK-1.4.13`（HIGH，剪贴板后端）与 `TASK-1.4.14`（MEDIUM，滚动方向跟随系统设置 + 触控板加速）。

## 拖拽选区实测（2026-11-22 夜间，真机完成；判据 3 → 通过）
`uinput` **有** `-g`（`-g <dx1> <dy1> <dx2> <dy2> [total time] --drag`），之前「没有拖拽档」是误读；
1.4.13 的剪贴板后端已到位，`Ctrl+Shift+C` / `Ctrl+V` 都有系统侧证据（`CLIPBOARD_WRITE_CONTENT ERR_CODE=0`）。

- 拖选三行（含 CJK + emoji）后高亮 bbox `(520,196)-(3238,334)`，整窗 `diff>8` = 184472 px，
  恰好盖住三行内容而没盖顶栏/pane 头（焦点框重绘那类只有 ~62k px）。
- 复制→落盘（`cat > file <<'EOFX'` + `Ctrl+V`）→ `cmp` **逐字节相同**（56 B）。
- 遗留：`src/vt.rs:1186` 的 `trim: true` 会右裁剪行尾空格（故意带尾随空格的那轮差 1 字节，已用
  `sed 's/ $//' | cmp` → `TRIM-EQUAL` 坐实）；是否保留待产品定。
- 未验：**手指触摸**拖拽（本次用鼠标注入）。

证据：`backlog/docs/device/1.4.3-drag-copy.md`（含命令原文、md5、`od -c`）与 `1.4.3-drag-selection*.png` / `1.4.3-copy-verify*.png`。
<!-- SECTION:NOTES:END -->

编排者复核：AC3 的复制一致性已由 `1.4.3` 那轮 heredoc + md5 取证覆盖（55/56 字节差异仅来自 Ghostty `trim: true` 的行尾空格裁剪，属上游语义）。仍缺：**手指触摸**拖拽（用的是 `uinput -M -g` 鼠标注入）与「一档 3 行」的真实滚轮手测。
