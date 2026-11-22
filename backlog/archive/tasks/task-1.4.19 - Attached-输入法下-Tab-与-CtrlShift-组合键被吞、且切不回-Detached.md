---
id: TASK-1.4.19
title: Attached 输入法下 Tab 与 Ctrl+Shift 组合键被吞、且切不回 Detached
status: In Progress
assignee: []
created_date: '2026-11-22T04:07:00Z'
labels:
  - ime
  - terminal
  - platform
dependencies: []
parent_task_id: TASK-1.4
priority: high
ordinal: 67000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
1.4.18 把中文输入打通了（双写/退格/Enter/中文四条链路，见 backlog/docs/device/1.4.18-ime-modes.md），但 Attached 模式还剩三个平台级吃键问题，导致「进去容易出来难」：

1. **Tab 丢失**：Attached 下 ech+Tab 停在 ech，终端补全不能用（真机实测）。
2. **Ctrl+Shift+* 组合键被吞**：Ctrl+Shift+I（切回 Detached）连按两次无效，hilog 无新的 [ime] mode 行；worker 侧还观察到 Ctrl+Shift+U/C/V 被系统助手（小艺）截走弹「修改常用语」。这直接威胁 herdr 的查找框（Ctrl+Shift+F）、选区复制（Ctrl+Shift+C）在 Attached 下不可用。
3. **没有可靠的退出路径**：目前只能 aa force-stop 重启回 Detached。

方向（未定，先取证）：
- gpui-ohos 侧（要导 patches/gpui-ohos/0007-*.patch 并同步 clone）：让 IME 编辑器不消费 Tab/Escape/方向键；查 ArkUI onKeyEvent 能否在 IME 之前拿到组合键。
- 或 herdr 侧给中文模式做**不依赖 Ctrl+Shift 的入口与出口**（例如命令面板项 + 一个 UI 按钮，或改绑 F5 / Ctrl+Alt+*），并把「切回」做成幂等可重试。
- 判据（都要真机）：① Attached 下 Tab 能补全 ② Ctrl+Shift+F/C/V 在 Attached 下可用（或给出等价替代并写进 defaults/AGENTS.md）③ 不用重启就能切回 Detached，连按两次切回成功 ④ 默认仍 Detached，全量测试不低于 564/0/3。
<!-- SECTION:DESCRIPTION:END -->
