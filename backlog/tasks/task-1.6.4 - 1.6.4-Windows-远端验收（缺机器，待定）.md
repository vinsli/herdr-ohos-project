---
id: TASK-1.6.4
title: 1.6.4 - Windows 远端验收（缺机器，待定）
status: Done
assignee: []
created_date: '2026-11-23T15:29:00Z'
updated_date: '2026-11-24T10:32:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.6
priority: low
ordinal: 87000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-1 的 AC#5 写的是「Mac/Windows 远端验收」，Mac 侧已验（zhongyuan.li@192.168.3.143）。Windows 侧没有可用机器：需要用户提供一台（或确认放弃这条 AC）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 在一台 Windows 机器上跑 herdr-core，鸿蒙端 machine add 后能开终端、跑命令、剪贴板与 resize 正常
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-11-24 设备实测通过：Add a machine 填 zhong@192.168.3.143:2222（经 Mac mini 的 ssh -L 2222 转发到 Tailscale 上的 PC）→ 40 s 后显示 ✔ Added；sidebar 出现 192.168.3.143 且绿点；space.new{machine} 打开 pwsh，dir 正常；Ctrl+Shift+O 分屏后 mode con 从 32x91 变 32x43（远端 ConPTY 真的跟着变）。剪贴板走设备本地路径，由 1.4.13 覆盖。全过程与命令见 backlog/docs/1.6.4-windows-remote.md，图 device/1.6.4-windows-{space,dir,resize}.*。
<!-- SECTION:NOTES:END -->
