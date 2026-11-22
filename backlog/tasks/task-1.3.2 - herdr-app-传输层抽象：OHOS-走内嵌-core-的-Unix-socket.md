---
id: TASK-1.3.2
title: herdr-app 传输层抽象：OHOS 走内嵌 core 的 Unix socket
status: Done
assignee: []
created_date: '2026-11-21T03:35:00Z'
updated_date: '2026-11-21T04:37:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.3
priority: high
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
目标：把 herdr-app/src/hc.rs 的 `Core::connect()` 从「spawn hc connect」抽象成「拿一对 Reader/Writer」，桌面仍 spawn，OHOS 连内嵌 core 的 Unix socket（JSON-RPC hello 带 framed:true 切换成帧）。

依赖 1.3.1（core 必须能为 ohos 构建）。要点：
- OHOS 侧启动内嵌服务：herdr-core 的 crates/herdr-core/src/ohos.rs 已提供 C ABI `herdr_core_service_start(root)`，root 用应用私有文件目录（需经 ArkTS/napi 传入）。
- 传输：std::os::unix::net::UnixStream 连 socket，发 hello 后按 src/hc.rs 现有 9 字节头协议收发。
- 平台判定一律 all(target_os="linux", not(ohos)) / cfg(ohos)，不许在业务文件里散落分支。
验收：桌面 535/0/3 不变；ohos cargo check 0 error；真机日志显示 hello 成功 + framed 切换。
<!-- SECTION:DESCRIPTION:END -->
