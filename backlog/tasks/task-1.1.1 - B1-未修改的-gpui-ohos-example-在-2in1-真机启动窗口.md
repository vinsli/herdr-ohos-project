---
id: TASK-1.1.1
title: B1 未修改的 gpui-ohos example 在 2in1 真机启动窗口
status: Done
assignee: []
created_date: '2026-11-19T15:14:00Z'
updated_date: '2026-11-19T15:54:00Z'
labels:
  - ohos
  - gpui
  - device
dependencies:
  - TASK-1.1
parent_task_id: TASK-1.1
priority: high
type: spike
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
在 ~/Documents/github/gpui-ohos/example 零业务改动地跑通：安装 ohrs、配置 OHOS SDK、OHOS_DEVICE_TYPE=desktop 构建 native 模块、复制 HAP 模板、签名、hdc 安装并在 45N0225614000270 上看到窗口。把整条流水线固化成脚本，后续任何人都能一条命令复现。这是全局 go/no-go：example 都起不来，后面都不用做。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 ohrs 与 OHOS SDK 路径、签名材料来源记录在 backlog/docs/device/setup.md，含每条命令与实测输出
- [x] #2 example 在真机启动并显示窗口，附截图或录屏到 backlog/docs/device/
- [x] #3 构建/签名/安装/启动固化为可重复脚本（不依赖手工点击 DevEco）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
编排者复核（2026-11-19 23:53）：
- 我自己执行 scripts/build-example-hap.sh --skip-native --skip-build 复现：install bundle successfully → start ability successfully → 进程 com.example.smoke 存活 → 截图 3296x2472。
- 截图人工确认：窗口标题 Demo，内容 'Hello, GPUI on OpenHarmony!'、'Frame source: XComponent'、'Native capabilities: ready'，在 2in1 桌面上叠加显示 → 窗口真实渲染，非桌面误判。
- 脚本首跑失败：BSD cp -n 在目标已存在时返回 1，被 set -e 中断（违反脚本可重复执行）。已改为 [ -f dst ] || cp，复跑 exit=0。
- hilog 里 libEGL.so.1 加载失败 + 'EglWrapperLayer Init Failed'，但 XComponent 路径仍渲染成功；B3/B5 必须复核渲染后端实际走的路径，不能假定 GL 正常。
- SDK shim 在 /tmp 但脚本 build_shim_sdk 会按需重建，重启不构成阻塞。
<!-- SECTION:NOTES:END -->
