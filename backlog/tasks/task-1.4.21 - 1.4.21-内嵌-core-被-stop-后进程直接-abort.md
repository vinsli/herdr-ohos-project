---
id: TASK-1.4.21
title: 1.4.21 内嵌 core 被 stop 后进程直接 abort
status: To Do
assignee: []
created_date: '2026-11-22T04:39:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 69000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用 --features ohos-e2e 构建时，探针最后一步 server.stop（杀掉内嵌 core 以验断线恢复）在设备上导致进程 SIGABRT：hilog 见 'PROCESS_KILL … reason=Cpp Crash'、'exitSigno = 6'、'FaultLogManager: SaveFaultLogToFile: create log cppcrash-com.herdr.app-20020207-20261122123146522.log'，崩溃线程表里有 'name=herdr-holder, tid=…, state=RUNNING'。普通构建不触发（没有 stop 调用方），但 1.4 的断线恢复 AC 与 1.6 的稳定性都要求能安全地重启/杀掉 core。待查：stop 是否在 holder 线程里 unwind/panic、是否与 libghostty 的线程状态有关。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 能解释 abort 的直接原因（panic payload / abort 调用点 / 断言）
- [ ] #2 修复后 server.stop 之后进程存活且 core 能重启（Ready 再起）
- [ ] #3 把这个场景做成宿主可复跑的测试，不留 goto 设备的唯一路径
<!-- AC:END -->
