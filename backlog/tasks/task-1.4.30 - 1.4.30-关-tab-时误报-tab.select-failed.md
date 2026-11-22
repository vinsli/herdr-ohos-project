---
id: TASK-1.4.30
title: 1.4.30 关 tab 时误报 tab.select failed
status: To Do
assignee: []
created_date: '2026-11-22T06:04:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 78000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户反馈 10：关闭 tab 时弹出 tab.select failed 提示，但 tab 确实关掉了。说明关闭后仍按旧索引去 select 一个已经不存在的 tab，错误被当成用户可见失败抛出。修法：关闭后重选目标用「新的活动 tab」句柄而不是旧索引；select 失败在关闭路径上应当忽略（或降级为 debug 日志）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 关 tab 不再出现任何错误提示（真机连关 5 个 tab）
- [ ] #2 关掉活动 tab 后焦点落到相邻 tab，行为不变
<!-- AC:END -->
