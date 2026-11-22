---
id: TASK-1.4.32
title: CJK 字体体积与首帧代价：subset 或去掉 Bold
status: To Do
assignee: []
created_date: '2026-11-22T06:44:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 80000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-1.4.24 的代价：HAP +33,705,861 B（73,792,809 → 107,498,670，+45.7%），冷启动 +0.28s（约 1053→1341ms，两个 6.5 万字形 CFF face 的注册解析）。可选方向：① 只保留 Regular、Bold 用合成/回退；② 用 fonttools subset 只留 CJK 统一表意区 + 假名 + 谚文（预计 4-8MB）；③ 懒加载（首次出现 CJK 时注册，但 gpui 字体表是启动时固定，需评估）。判据：CJK 全族仍同 face（cjkface 17 行不变）、首发文本首帧 ≤ 1100ms、HAP ≤ 85MB。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 HAP 体积降到 ≤ 85MB 或给出不做的量化理由
- [ ] #2 cjkface 证据仍为单一 family/face_index
- [ ] #3 冷启动首帧回到 ≤1100ms 或给出实测对比
- [ ] #4 notices/licenses 同步
<!-- AC:END -->
