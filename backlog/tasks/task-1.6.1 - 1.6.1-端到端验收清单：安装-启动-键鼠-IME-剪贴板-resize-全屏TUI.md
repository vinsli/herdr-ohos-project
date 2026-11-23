---
id: TASK-1.6.1
title: 1.6.1 - 端到端验收清单：安装/启动/键鼠/IME/剪贴板/resize/全屏TUI
status: To Do
assignee: []
created_date: '2026-11-23T15:29:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.6
priority: high
ordinal: 84000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
把 1.2–1.5 分散的证据在**当前这一版构建**上重跑一遍，形成单页验收报告。已有材料在 backlog/docs/device/1.4-*.md、blackbox-1.4.md、blackbox-1.5.md，本任务不重复造文档，只做汇总与补跑。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 安装与冷启动：HAP 装机、冷启动首次出帧 ≤ 1100 ms，记录 HAP 体积
- [ ] #2 键鼠：点击/双击选词/三击选行/拖选复制/滚轮一档 3 行/触控板攒行/悬停，逐项有证据指针
- [ ] #3 IME：默认随系统输入法，中文整串与数字都到 PTY，控制键（Tab/Enter/Esc/方向/Ctrl-C）不被吞
- [ ] #4 剪贴板：Ctrl+Shift+C/V 与 Ctrl+V 粘贴，冷缓存首粘可用
- [ ] #5 resize：窗口拖角与 Ability 重建后 PTY 尺寸与显示一致（stty size 对照）
- [ ] #6 全屏 TUI：vim 与 top 可交互，退出后终端恢复正常
- [ ] #7 汇总成一份 backlog/docs/1.6-acceptance.md，每项一行：判据 / 本次结果 / 证据文件
<!-- AC:END -->
