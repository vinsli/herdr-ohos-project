---
id: TASK-1.4.28
title: 1.4.28 触摸板滚动方向不跟随系统「自然滚动」设置
status: To Do
assignee: []
created_date: '2026-11-22T06:04:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 76000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户反馈 8：关掉再打开系统「自然滚动」，触摸板方向没有跟着回来，仍停在关闭时的方向。根因明确：1.4.14 的实现把方向写死成常量 SCROLL_PROFILE { axis_to_steps: -1.0 }（src/terminal.rs），根本没有读系统设置，所以设置怎么改都不影响。正解：ArkUI 的轴方向本身已经反映了系统设置，应该按平台语义转换而不是乘一个写死的 -1（或用 platform 能力查询）；验收要求连改两次设置都能立刻跟随。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 系统「自然滚动」开/关两种状态各测一次，方向都符合用户预期（无需重启 app）
- [ ] #2 滚轮一档仍是 3 行、触摸板仍攒行不跳变（不回归 1.4.14 的 4 条单测）
<!-- AC:END -->
