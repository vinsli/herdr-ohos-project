---
id: TASK-1
title: 将 herdr-app 移植为鸿蒙 PC 客户端
status: To Do
assignee: []
created_date: '2026-11-19T03:38:00Z'
updated_date: '2026-11-24T13:05:00Z'
labels:
  - ohos
  - gpui
  - herdr-app
  - pc
dependencies: []
references:
  - https://github.com/herdrdev/herdr-app
  - https://github.com/ohos-rs/gpui-ohos
priority: high
type: feature
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
将 herdr-app 的 spaces、tabs、panes、terminal view 和 command 层移植到 HarmonyOS PC/2in1，复用 herdr-core OHOS 远端能力并保持与 upstream herdr-app 的持续同步。鸿蒙设备作为远端客户端，终端和进程由远端 core 承载。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 herdr-app Rust workspace 可面向 HarmonyOS PC/2in1 构建并启动 GPUI 原生窗口（1.2：`cargo check --target aarch64-unknown-linux-ohos` 0 error；HAP 66.9 MB 装机启动，真机截图 `backlog/docs/device/1.2-s4-window.jpeg`）
- [x] #2 spaces、tabs、split panes、machine 和 command 模型可用，业务代码保持可同步
- [x] #3 远端 terminal view 支持 framed stream、VT/ANSI、键盘输入、IME、复制粘贴、滚动和 resize
- [x] #4 Ability 重建、后台恢复、远端 core 重启和断线重连保持正确生命周期
- [x] #5 真实 HarmonyOS PC/2in1 完成 Mac/Windows 远端验收
- [x] #6 文档记录 upstream 同步方式、OHOS 补丁边界、平台限制和验证命令（`backlog/docs/README.md` 索引 21 篇；`upstream/gpui-sync.md`、`upstream/gpui-ohos-fixes.md`、`device/spike-report.md`、`device/1.2-*.md`）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC#2 由 TASK-1.5（17/17 Done，用户亲手黑盒 9 段无问题）覆盖；AC#3 由 TASK-1.4（终端视图 3/3 Done：framed stream、VT/ANSI、键盘、IME 跟随系统、复制粘贴、滚动、resize 全部真机取证）。剩余 AC#4（生命周期，1.3 已做、1.6 复核）、AC#5（真机 Mac 远端已验，Windows 远端未验）。

AC#5 Mac/Windows 双远端验收：Mac 侧 1.6.1-1.6.3，Windows 侧 1.6.4（2026-11-24 真机 dir/mode con 取证）。

2026-11-24 编排者实演（用户逐段确认）：①svc wifi disable 后 ~25 s 侧栏 mac 变 unreachable、两窗格打 [line to mac lost; reconnecting…]，恢复 ~27 s 自动回到 connected 且可直接输入；②Mac 侧 kill 掉设备的 herdr-core connect（pid 51665），~19 s 出现新 connect（53224），窗格仍可用（echo F-ALIVE → F-ALIVE），远端 30 个 zsh 前后不变；③aa force-stop + aa start 后布局/分屏/滚动历史都恢复，远端 zsh 仍 30 个（0 丢失）。证据 blackbox-1.6-F-*.png，流程见 backlog/docs/blackbox-1.6.md F 段。
<!-- SECTION:NOTES:END -->

## Spec

<!-- SECTION:SPEC:BEGIN -->
以 upstream herdr-app Rust 业务代码为主体，平台差异集中在 gpui-ohos、OHOS platform module、hc transport、Ability/NAPI 和 HAP packaging。不得引入 pyt 或在鸿蒙本地依赖 PTY、fork、exec、child process。
<!-- SECTION:SPEC:END -->
