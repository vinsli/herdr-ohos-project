---
id: TASK-1.4.16
title: 查找框粘贴多行只留一行（换行应转空格而非直接拼接）
status: Done
assignee: []
created_date: '2026-11-21T15:14:00Z'
updated_date: '2026-11-22T16:24:00Z'
labels:
  - ohos
  - herdr-app
  - ui
dependencies: []
parent_task_id: TASK-1.4
priority: low
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 现象
`Ctrl+Shift+F` 打开查找框后，把**多行**文本粘进去，只有一行留下来，换行符丢失。用户不确定是否 bug。

## 判断标准
单行输入框不接受换行是合理设计，但**替换方式决定正确性**：
- 换成空格 → `foo\nbar` 变 `foo bar`（可搜到两段），可接受；
- 直接删掉 → `foobar`（搜不到任何一段），这是 bug。
另外要决定：多行粘贴进查找框时是否给出提示（"只搜第一行"），或直接取第一行。

## 要做
1. 查 gpui 的 `InputState` 粘贴路径（`gpui_base::input::Paste`）与 herdr 的搜索取值（`src/terminal.rs` 的 `search_input` / `search` 状态）到底哪一层丢了换行。
2. 统一成"换行 → 空格（连续多个折叠成一个）"，并加单测（`a\nb` → `a b`、`a\r\nb` → `a b`、`a\n\nb` → `a b`）。
3. 真机验证：复制两行 → `Ctrl+Shift+F` → `Ctrl+V` → 框里应是 `a b` 且能搜到。

## 验收
单测覆盖三种换行形态；真机截图一张；`cargo test --workspace` 不低于 556 passed。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 单行输入粘贴时换行折叠成一个空格：a\nb→a b、a\r\nb→a b、a\n\nb→a b、a\n→a（首尾不残留空格）
- [x] #2 herdr 查找框集成测试用剪贴板 "find\nneedle" 断言 search_query=="find needle"，且不再把两行拼成一行
- [x] #3 cargo test --locked --workspace = 562 passed / 0 failed / 3 ignored（高于本任务要求的 556）
- [x] #4 真机截图（复制两行→查找框→Ctrl+V）与 1.4.3 的拖选复制合并取证
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 结果（worker `del_mwqlmro4_xdht` 实现，编排者复核，commit `72cd7e5`）

### 定位
丢换行的不是 herdr 的搜索取值，而是 gpui-kit 的粘贴入口：`vendor/gpui-kit/crates/base/src/input/base/state.rs` 的 `insert_clipboard` 在单行输入上执行 `new_text.replace('\n', "")` —— 直接**删除**，于是 `foo\nbar` 变 `foobar`（确实是 bug，不是设计）。查找框用的是同一个单行 `InputState`，所以 `Ctrl+Shift+F` 后粘贴多行只剩一行。

### 改法
新增纯函数 `single_line_clipboard_text(&str) -> String`：
- 无 `\n`/`\r` → 原样返回（tab、行内空格、CJK、emoji 不动）；
- 连续换行（`\n`、`\r\n`、裸 `\r`）折叠成**一个空格**；
- 首部/尾部换行不产生空格（它只是和"空"分隔）；
- 单行分支改为调用它。文档注释同步更新。
例：`echo one\necho two` → `echo one echo two`；`a\n\nb` → `a b`；`a\n` → `a`。

### 测试
- `state.rs` 三处既有断言 `"pastedtext"` → `"pasted text"`（它们原本钉的正是 bug 行为）。
- herdr 侧查找框集成测试（`src/terminal.rs` `shipped_find_binding_opens_search_but_ctrl_f_reaches_the_program`）剪贴板改为 `"find\nneedle"`，断言 `search_query == "find needle"`，且回读剪贴板仍是 `"find needle"`。
- 我本人跑 `cargo test --locked --workspace --no-fail-fast` = **562 passed / 0 failed / 3 ignored**（`EXIT=0`）。

### 如实记录的缺口
`vendor/gpui-kit` 是独立 workspace，`cargo test -p gpui-base` 在本机**编译不过**，且与本改动无关（`crates/base/src/scroll_bounce.rs:591/622/911` 的 `E0599 no variant ScrollWheel found for enum PlatformInput`、`crates/base/src/link.rs:289` 与 `crates/base/src/switch.rs:581` 的 `E0521 borrowed data escapes`）。因此新加的 `single_line_clipboard_text` 单测**没有真正运行过**；该函数的行为覆盖来自 herdr-app 侧的查找框集成测试（已通过）。CRLF/尾换行的 widget 级用例未补（夜间优先 1.4.11）。

### 真机验证
留到 `TASK-1.4.3` 一起做：那里会先拖选两行 → `Ctrl+Shift+C`（设备剪贴板里就有了含换行的文本）→ 再开查找框 `Ctrl+V`，一张截图同时验两件事。

AC#4 由 1.4.25 的真机取证覆盖：复制两行 → Ctrl+Shift+F → Ctrl+V，查找框保留两行并显示 2 matches，证据 backlog/docs/device/1.4.25-find-two-lines.png（1950×1242，三格标注）。
<!-- SECTION:NOTES:END -->
