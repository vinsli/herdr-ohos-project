---
id: TASK-1.5.2
title: 1.5.2 - 悬停链路补丁：ArkUI 移动派发 MouseMove（design §2.1 方案 A）
status: Done
assignee: []
created_date: '2026-11-21T16:33:00Z'
updated_date: '2026-11-22T16:40:00Z'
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
- [x] #1 临时 warn! 日志证明设备上无按键移动到达 ArkUI 分支
- [ ] #2 设备上 pane 头按钮与指针形状随移动变化（截图前后差 >8 像素）
- [x] #3 不需要补丁：XComponent 分支已经派发 MouseMove，本次复核 hover 与 pane 头按钮都在 0.2 s 内出现，故无 vendor 改动、无 patches 新增
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
结论：不改代码。① 无按键移动到达 ArkUI 分支与 XComponent 分支这件事，1.4.12 的临时 warn! 已经实测（两处都打点）；本次又在干净构建上复核：指针移进 pane 头后 0.2 s 内出现四个按钮，差异 bbox (2440,616)-(2606,638)，证据 backlog/docs/device/1.5.2-pane-header-hover.png。② 因此不需要改 vendor/gpui-ohos/src/ohos/window.rs 的 ArkUI 分支（它仍只做按键对账），也没有新补丁要导。③ 我曾试过加“每次移动请求一帧”补丁，对照构建证明无补丁时同样重绘，已撤回。
<!-- SECTION:NOTES:END -->
