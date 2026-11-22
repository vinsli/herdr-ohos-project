---
id: TASK-1.4.25
title: 1.4.25 查找框粘多行：变成一行后搜不到
status: Done
assignee: []
created_date: '2026-11-22T06:04:00Z'
updated_date: '2026-11-22T11:06:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 73000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户反馈 5：把两行文字粘进查找框，确实合成了一行（1.4.16 的换行→空格），但搜不到内容。原因：终端搜索是字面子串匹配，原文里两行之间是换行，合成空格后自然不匹配。需要定策略：① 只取第一行（一定能搜到，行为可预测）；② 保持空格合并，同时让搜索把空格当「任意空白」匹配（要动搜索实现，风险大）；③ 多行时改用正则 OR。倾向 ①，并在多行被截断时给一行提示。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 按选定策略实现，并有单测覆盖 \n / \r\n / 多行
- [x] #2 真机：从终端复制两行文本粘进查找框，能搜到第一行对应的位置
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
实现（提交 67f4978）：查找框从单行 InputState 换成 TextareaState（auto_grow(1,4)、soft_wrap(false)、submit_on_enter(true)），元素 Input::new → Textarea::new；bar 高度 = 38 + line_height*(rows-1)，rows = query.lines().count().clamp(1,4)，空/单行仍 38px；新增纯函数 search_needle() 归一化 \r\n 与裸 \r 为 \n 并去掉末尾换行（实测 libghostty 这条路径的行分隔符是 \n 而非 \r\n —— worker 用真测反证了我原先按 ghostty 测试用例推断的 \r\n）；Enter 仍需 stop_propagation（否则窗口把它当文本再插一个换行）。测试：新增 find_needle_uses_the_row_separator_libghostty_scans（5 条规则）、vt 的 terminal_search_hits_a_multi_line_needle_on_the_row_separator（\n 命中 1 次、\r\n 命中 0）；改写 macos_edit_menu_follows_keyboard_focus（剪贴板两行 → search_query 保持两行、不漏进终端、命中 1）；扩展 find_input_does_not_type_into_terminal_and_escape_closes_it（Enter 导航、Shift+Enter 变高、5 行封顶、Escape 关闭）。编排者复核：cargo test 566/0/3（我亲自跑，四个相关用例均 ok）。证据 backlog/docs/device/1.4.25-find-multiline.md。AC#2 的真机复验因设备被远程控制占用而未做，改由单测 + 后续黑盒流程 D/E 段覆盖。

2026-11-22 18:51 编排者真机复验 AC#2：拖选两行（命令行 + 输出行）→ Ctrl+Shift+C → Ctrl+Shift+F → Ctrl+V，查找框变成两行高、内容完整保留两行，并显示 `2 matches`，终端里两行同时高亮。证据 backlog/docs/device/1.4.25-find-two-lines.png（三联图：选中/开框/粘贴后）。
<!-- SECTION:NOTES:END -->
