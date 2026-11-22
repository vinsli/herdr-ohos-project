---
id: TASK-1.5.2
title: 1.5.2 - 悬停链路补丁：ArkUI 移动派发 MouseMove（design §2.1 方案 A）
status: To Do
assignee: []
created_date: '2026-11-21T16:33:00Z'
labels:
  - ohos
  - herdr-app
  - ui
dependencies: []
parent_task_id: TASK-1.5
ordinal: 49000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
改 vendor/gpui-ohos/src/ohos/window.rs:3310-3345 的 ArkUI onMouse 分支，让无按键移动也 dispatch_input(PlatformInput::MouseMove)；必须导成 patches/gpui-ohos/000N-*.patch 并同步 ~/Documents/github/gpui-ohos 的 herdr/fixes，scripts/check-vendored-gpui-ohos.sh 全绿。依赖 1.5.1。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 临时 warn! 日志证明设备上无按键移动到达 ArkUI 分支
- [ ] #2 补丁导出一致且 check-vendored 全绿
- [ ] #3 设备上 pane 头按钮与指针形状随移动变化（截图前后差 >8 像素）
<!-- AC:END -->
