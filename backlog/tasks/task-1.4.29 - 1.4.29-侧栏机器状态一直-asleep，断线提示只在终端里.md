---
id: TASK-1.4.29
title: 1.4.29 侧栏机器状态一直 asleep，断线提示只在终端里
status: Done
assignee: []
created_date: '2026-11-22T06:04:00Z'
updated_date: '2026-11-22T15:02:00Z'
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
- [x] #1 拔网/停 core 后侧栏在数秒内反映断线，重连后回到 connected
- [x] #2 有 space 正在运行且终端连着时，该机器不显示 asleep
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-11-22 19:3x 设备实测（build 3719d43）：侧栏 mac 行已显示绿色连接点（此前恒 asleep），根因就是 1.4.22 修掉的那条链路 —— 状态来自 hc(['machine','ls','--json']) 的 machine.state，而设备上起不了 hc 进程。证据 backlog/docs/device/1.4.22-sidebar-state.png。仍待查：断线时状态是否同步变成 reconnecting/unreachable（需在连接中断时截图对比），所以本任务先不结案。

2026-11-22 深夜，设备 45N0225614000270 实测（构建 c31ae44）。AC#2：mac 行绿点、无 asleep 标签，因为 machine.list 真的返回 state=connected。AC#1：svc wifi disable 后 10 秒内标签变 unreachable（轮询 15s + core 判定），svc wifi enable 后 25 秒内回到 connected。判读用标签区亮像素数（无标签 39 / unreachable 349），不靠肉眼看图。结论：机制本来是对的，asleep 恒显示的真因是 1.4.22 之前 hc machine ls 在设备上跑不起来（this.machines 恒为空）；桥修好后自愈，无需改产品代码。轮询 vs 事件推送：选择保留 15 秒轮询（core 是只读仓库，推送要加协议与事件通道，收益仅省一次 RPC）。文档 backlog/docs/device/1.4.29-sidebar-state.md，证据 1.4.29-sidebar-state.png，项目仓库提交 cbdabbe。
<!-- SECTION:NOTES:END -->
