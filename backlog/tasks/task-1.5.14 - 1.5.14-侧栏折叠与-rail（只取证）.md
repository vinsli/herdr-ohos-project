---
id: TASK-1.5.14
title: 1.5.14 - 侧栏折叠与 rail（只取证）
status: Done
assignee: []
created_date: '2026-11-21T16:33:00Z'
updated_date: '2026-11-23T14:51:00Z'
labels:
  - ohos
  - herdr-app
  - ui
dependencies: []
parent_task_id: TASK-1.5
ordinal: 61000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ctrl-shift-b 后侧栏宽度 268→44 逻辑 px（截图量取÷1.8），再按恢复；rail 下分组头变小图标。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 折叠/展开宽度符合 44/268±2 逻辑 px
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
268 不是估算：defaults/layouts/main.json 里 sidebar 节点就是 size.px=268、min=44、max=480，所以 AC 的 44/268 有出处。重测后也吻合：截图上侧栏从窗口左缘 647 到 x=1129（1122..1129 是 divider 的沟槽，1130 是 pane 左边框），(1129-647)/1.8 = 267.8 逻辑 px。我先前报的 263 是把分流条那段漏掉了。
<!-- SECTION:NOTES:END -->
