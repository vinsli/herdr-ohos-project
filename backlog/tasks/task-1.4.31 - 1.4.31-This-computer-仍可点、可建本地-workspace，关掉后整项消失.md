---
id: TASK-1.4.31
title: 1.4.31 This computer 仍可点、可建本地 workspace，关掉后整项消失
status: To Do
assignee: []
created_date: '2026-11-22T06:04:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 79000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户反馈 11（并含 3）：侧栏 This computer 依然可以点，点开有个默认 ~ 工作区（本地无 pty，实际起不了真终端）；把那个工作区关掉，整个 This computer 就消失了。这与 1.4.8 的置灰口径不一致——1.4.8 只禁了「新建本地终端」的入口，没有处理已存在的本地 space 与本地机器行本身。目标：设备上 This computer 要么不可点（整体置灰 + 统一文案），要么点开时明确说明「本机不提供终端」，且不产生默认工作区。另：F2 被 tab.rename 占用（上游默认），需要在文档里写明，并考虑设备上是否改绑（待用户决定）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 设备上无法创建任何本地 space/terminal（入口全灰或不可点）
- [ ] #2 不存在关闭后残留/消失的 This computer 条目
- [ ] #3 F2 的行为要么写进文档，要么按决定改绑
<!-- AC:END -->
