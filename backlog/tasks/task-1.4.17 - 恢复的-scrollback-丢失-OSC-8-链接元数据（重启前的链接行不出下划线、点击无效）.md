---
id: TASK-1.4.17
title: 恢复的 scrollback 丢失 OSC 8 链接元数据（重启前的链接行不出下划线、点击无效）
status: To Do
assignee: []
created_date: '2026-11-21T17:25:00Z'
labels:
  - terminal
  - remote
dependencies: []
parent_task_id: TASK-1.4
priority: low
ordinal: 65000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
现象（1.4.12 取证时发现，2026-11-22）：应用重启后从远端恢复的 scrollback 里，重启前打印的 OSC 8 链接行不再有下划线、点击也不打开；同一实例里新打印的链接立刻正常。说明恢复路径（attach/replay 或 scrollback 序列化）没有带回 OSC 8 的 URI 元数据。

待查：恢复路径在哪一层丢的——远端 holder 回放的字节里是否含 OSC 8（抓流验证）、herdr-app 侧恢复网格时是否只存了文本与样式而丢了 hyperlink 表（src/vt.rs 的 grid/hyperlink 存储）、还是渲染时 link_at 只查 live 表。

判据：重启前后同一条链接行的下划线/点击行为一致。
<!-- SECTION:DESCRIPTION:END -->
