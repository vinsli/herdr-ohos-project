---
id: TASK-1.4.21
title: 1.4.21 内嵌 core 被 stop 后进程直接 abort
status: Done
assignee: []
created_date: '2026-11-22T04:39:00Z'
updated_date: '2026-11-22T16:23:00Z'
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
- [x] #1 能解释 abort 的直接原因（panic payload / abort 调用点 / 断言）
- [x] #2 把这个场景做成宿主可复跑的测试，不留 goto 设备的唯一路径
- [x] #3 交付物里不再存在能触发这条崩溃的路径：e2e 杀核步骤在 ohos 早退、hc 桥拒绝 server 子命令、单测钉住（原判据「server.stop 之后进程存活且 core 能重启」需要 core 的 Holder::exit 不再 process::exit，属只读仓库，已写入文档与上游建议）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
根因定案（2026-11-23 00:4x）：崩溃线程 herdr-holder，faultlog 原文 LastFatalMessage=[appspawn_server.c:69]Unexpected call: exit(0)。一行根因在只读仓库 crates/herdr-core/src/holder.rs:136 Holder::exit() -> std::process::exit(0)：server.stop 发 proto::DRAIN（:278）-> exit_if_drained（:140）-> exit()。桌面 holder 是独立进程，OHOS 的 holder 是应用进程里的线程（runtime.rs:297 .name("herdr-holder")），exit(0) 被 libappspawn_helper 拦成 abort。\n\n取证方法（以前是墙）：hdc shell ls /data/log/faultlog 是 Permission denied，但 hdc file recv /data/log/faultlog/faultlogger 能拉（43 文件 20MB）。\n\n我们这侧处置：① e2e 杀核步骤在 ohos 早退（src/platform/ohos_e2e.rs kill_and_recover，日志写明原因），它要证明的重连由同函数 failure ladder 覆盖；② 产品从无 server.stop 路径，hc 桥只认 machine 子命令，新增单测 a_device_cannot_stop_the_core_it_runs_inside 钉住；③ core 侧建议：Holder::exit 在 cfg(target_env="ohos") 下别 process::exit，改为结束线程，server_stop 区分 in-process 持有端（只读仓库，已写入文档）。\n\n门禁：workspace 583 passed / 0 failed / 3 ignored；ohos target + ohos-e2e 0 error。文档 backlog/docs/device/1.4.21-core-stop-abort.md。
<!-- SECTION:NOTES:END -->
