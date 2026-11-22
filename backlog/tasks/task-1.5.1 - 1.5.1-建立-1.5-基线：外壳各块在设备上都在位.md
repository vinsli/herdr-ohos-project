---
id: TASK-1.5.1
title: 1.5.1 - 建立 1.5 基线：外壳各块在设备上都在位
status: Done
assignee: []
created_date: '2026-11-21T16:32:00Z'
updated_date: '2026-11-22T16:40:00Z'
labels:
  - ohos
  - herdr-app
  - ui
dependencies: []
parent_task_id: TASK-1.5
priority: high
ordinal: 48000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
设计稿见 backlog/docs/device/1.5-ohos-adaptation-design.md §3.1 的 1.5.1 行。只取证、不改代码：装当前 HAP（bash scripts/build-herdr-hap.sh）、启动、截图核对侧栏 Spaces/This computer/Agents/Settings/Add machine、顶栏标签与 +、底栏 machine 与 agents 计数。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 设备截图显示侧栏与顶栏各块齐全（对照 design §3.1 判据）
- [x] #2 截图与原始日志落 backlog/docs/device/1.5.1-baseline.*
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
基线取证完成（2026-11-23 00:31，构建 617972e，HAP 81,758,941 B）。证据 backlog/docs/device/1.5.1-baseline.jpeg（3296×2472）与 1.5.1-baseline.log（hilog -x 243 行），判据表见 1.5.1-baseline.md：标题栏/侧栏头/机器行/space 行/Agents/侧栏脚/tab 条/终端区/状态栏 九块齐全。基线顺带证明 design §0 的中心结论（设备不产生 MouseMove）是误读 1.4.12，见 1.5-hover-finding.md。
<!-- SECTION:NOTES:END -->
