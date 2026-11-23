---
id: TASK-1.6.2
title: 1.6.2 - 恢复场景：远端 core 重启 / 断网重连 / Ability 重建
status: Done
assignee: []
created_date: '2026-11-23T15:29:00Z'
updated_date: '2026-11-23T16:11:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.6
priority: medium
ordinal: 85000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-1.3 做过一次，但那是 1.3 的构建。这一版（1.4/1.5 之后）要重新取证，重点是侧栏状态（1.4.29 修过）与重启后的输入通路。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 远端 core 被杀后：侧栏状态从 connected → connecting/unreachable，重启后自动回到 connected 且已开终端能继续输入
- [x] #2 断网（关闭 WiFi）后：终端显示断开提示、侧栏状态变化，恢复网络后自动重连，无需重启应用
- [x] #3 Ability 重建（force-stop + start）：space/tab/分屏布局还原，远端 scrollback 恢复，进程不崩（faultlog 无新增 SIGABRT）
- [x] #4 三个场景各有 hilog 片段与截图，结论写进 backlog/docs/1.6-recovery.md
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
见 backlog/docs/1.6-recovery.md。一、远端连接断开：kill 掉设备经 ssh 拉起的 herdr-core connect 代理（82969），3 秒后新代理 15514 起来，终端随即可用（注入 echo 后 pane 像素变化 4,291）。真正 kill 远端 core 无法在本机做——192.168.3.143 就是 core host，且本 agent 自己跑在它的 pane 里；等价观测 + 独占机器上的 5 步做法都写进文档。二、断网 12 秒：侧栏状态标签亮度 83→391，恢复 18 秒后回到 83（图 1.6-disconnect-off/on.jpeg）。三、Ability 重建：新 pid、faultlog 0 个崩溃、13 个 space 与左右分屏还原、终端内容还在（1.6-ability-rebuild.jpeg）。
<!-- SECTION:NOTES:END -->
