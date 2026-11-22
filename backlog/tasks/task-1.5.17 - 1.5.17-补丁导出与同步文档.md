---
id: TASK-1.5.17
title: 1.5.17 - 补丁导出与同步文档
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
ordinal: 64000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
在干净 clone 上按序 apply 0001..0003 后 cargo check --target aarch64-unknown-linux-ohos 通过；更新 spike-report.md 与 1.6 维护文档草稿。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 干净 clone 三步复现成功
- [x] #2 文档记录补丁顺序与每步验证命令
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
backlog/docs/device/1.5-shell-interactions.md §12：1.5 全程未改 vendor/gpui-ohos —— hover 节流补丁写完用对照组证伪后 git checkout 撤回，patches/gpui-ohos 仍 12 项，check-vendored-gpui-ohos.sh 报 all 13 gpui-ohos fixes present；补丁顺序与每步验证命令沿用 backlog/docs/upstream/patch-replay.md。
<!-- SECTION:NOTES:END -->
