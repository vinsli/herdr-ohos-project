---
id: TASK-1.4.29
title: 1.4.29 侧栏机器状态一直 asleep，断线提示只在终端里
status: To Do
assignee: []
created_date: '2026-11-22T06:04:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 77000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户反馈 9：终端里出现 line to mac lost; reconnecting...，但左侧 spaces 栏 mac 一直是 asleep，从不反映连接中/已连上。代码：defaults/mods/spaces/main.js 里机器行显示 machine?.state ?? "asleep"，数据来自 hc(machine ls --json) 的拉取；需要查两件事：① 何时刷新（是否只在空间切换/启动时拉一次）；② 断线/重连事件是否通过事件通道推给 mod。目标：机器状态与终端里的连接状态同源同步（connected / reconnecting / asleep），断线时侧栏同步变化。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 拔网/停 core 后侧栏在数秒内反映断线，重连后回到 connected
- [ ] #2 有 space 正在运行且终端连着时，该机器不显示 asleep
<!-- AC:END -->
