---
id: TASK-1.4.35
title: 1.4.35 拖到 pane 边缘自动滚动
status: To Do
assignee: []
created_date: '2026-11-22T16:24:00Z'
labels:
  - terminal
  - mouse
dependencies: []
parent_task_id: TASK-1.4
priority: low
ordinal: 83000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
从 1.4.27 的可选判据拆出：按住拖选时把指针移到 pane 上下边缘，终端应持续滚动并继续扩展选区（VSCode/终端通用行为）。当前 src/terminal.rs 的拖动路径只按指针坐标算格子，没有边缘滚动。做法：在拖动态下起一个按帧推进的定时器，指针距边缘 < 一行时按方向滚动并重新计算选点；需要单元测试覆盖「边缘触发滚动」「离开边缘停止」「滚到上下界停止」。真机判据：拖到顶部/底部边缘，选区跟随滚动持续变长。
<!-- SECTION:DESCRIPTION:END -->
