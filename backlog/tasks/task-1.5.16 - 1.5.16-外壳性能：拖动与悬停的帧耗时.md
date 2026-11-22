---
id: TASK-1.5.16
title: 1.5.16 - 外壳性能：拖动与悬停的帧耗时
status: Done
assignee: []
created_date: '2026-11-21T16:33:00Z'
updated_date: '2026-11-22T17:11:00Z'
labels:
  - ohos
  - herdr-app
  - ui
dependencies: []
parent_task_id: TASK-1.5
ordinal: 63000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
照 1.4.10-work 的取数法采 30 帧：静态 / 拖分隔条 / 鼠标扫顶栏；判据 p95 ≤ 24.5ms。依赖 1.5.4、1.5.7。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 三组场景 p95 均 ≤24.5ms 且给出分位数据
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
证据见 backlog/docs/device/1.5-shell-interactions.md §11：三组 frame_ms —— 单 pane 滚轮 n=18 p50 1.15/p95 3.30；分屏滚轮 n=18 p50 1.22/p95 4.22；切 space n=23 p50 4.09/p95 10.96/max 14.34。判据 24.5 ms，最差 10.96。
<!-- SECTION:NOTES:END -->
