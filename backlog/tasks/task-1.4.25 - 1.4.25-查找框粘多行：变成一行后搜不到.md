---
id: TASK-1.4.25
title: 1.4.25 查找框粘多行：变成一行后搜不到
status: To Do
assignee: []
created_date: '2026-11-22T06:04:00Z'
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
- [ ] #1 按选定策略实现，并有单测覆盖 \n / \r\n / 多行
- [ ] #2 真机：从终端复制两行文本粘进查找框，能搜到第一行对应的位置
<!-- AC:END -->
