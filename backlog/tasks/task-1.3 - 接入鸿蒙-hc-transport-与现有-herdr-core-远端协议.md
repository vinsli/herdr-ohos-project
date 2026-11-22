---
id: TASK-1.3
title: 接入鸿蒙 hc transport 与现有 herdr-core 远端协议
status: Done
assignee: []
created_date: '2026-11-19T03:38:00Z'
updated_date: '2026-11-21T06:31:00Z'
labels:
  - ohos
  - gpui
  - herdr-app
dependencies: []
parent_task_id: TASK-1
priority: high
type: task
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
把 herdr-app 的 hc client 接到 OHOS core service、SSH machine、JSON-RPC 和 framed terminal stream，保留 herdr-app machine/space/terminal API 语义。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 可创建远端 machine、space、tab 和 terminal
- [x] #2 Mac 远端 framed stream 可收发数据
- [x] #3 Ability 重建后可恢复连接或报告可恢复错误
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 参考文档（开工先读，索引见 backlog/docs/README.md）

- 网络与 SSH 边界（含 7 条未验证项）：backlog/docs/device/network-feasibility.md
- core 侧 ghostty 差异（crates/ghostty-vt/build.rs:73-84 对 ohos 返回 glibc 三元组）：backlog/docs/device/c1-ghostty-ohos.md
- 设备操作与签名：backlog/docs/device/setup.md

## 开工勘察（2026-11-21，编排者）

**关键发现：协议层不用重写，1.3 主要是接线。** `herdr-core-ohos`（分支 `ohos-port`，HEAD `e0ab09f`）里已经有「内嵌 core」这一整套：

- `crates/herdr-core/src/ohos.rs`（586 行）导出 C ABI：`herdr_core_service_start(root)` 在**线程里**跑 `crate::server::serve()`（Unix socket 上的 JSON-RPC 服务），并把 `HERDR_OHOS_ROOT` 设成应用私有目录、`HC_SESSION=default`；另有 `herdr_core_abi_version`、session/stream 的 C 接口；`crates/herdr-core/src/ohos.rs:216` 已经实现「连 socket + `hello{framed:true}` 切帧」。
- socket 约定：`platform/unix.rs:129-136` 在 `target_env="ohos"` 下把 data dirs 定为 `$HERDR_OHOS_ROOT/{state,config}`，默认 `/data/storage/el2/base/files/herdr-core`；`config.rs:32` 注释写明 `HC_SOCKET` 可覆盖。
- 设备侧 SSH 也已在（`machines/ohos_ssh.rs`，`cfg(target_env="ohos")` 分支走它），G3 已验证 `russh 0.65.1 + ring` 能为该 target 编译。

所以 herdr-app 要做的是：`src/hc.rs` 的 `Core::connect()`（现在 `crate::spawn::command(...).arg("connect").stdin/stdout` 起子进程，`src/hc.rs:325-332`）抽象成「拿一对 Reader/Writer」；OHOS 上改为连内嵌 core 的 socket 并自己发一次 `hello{framed:true}`（约 50 行），桌面仍走 spawn。

**当前唯一硬阻塞：`herdr-core` 自己还不能为 ohos 构建。** 我实测：
```
error: no build.zig file found          # vendor/ghostty 子模块未初始化（git submodule status 显示 -1e5cdb8…）
thread 'main' panicked at crates/ghostty-vt/build.rs:56:5: zig build of libghostty-vt failed
```
外加 `crates/ghostty-vt/build.rs` 的 `zig_target()` 会把 `aarch64-unknown-linux-ohos` 映射成 `aarch64-linux`（glibc），且没有 libc 注入 —— 这正是 herdr-app 侧 `crates/ghostty-sys/build.rs` 已经解决并被真机验证过的问题，可整段照搬（含 `scripts/patch-zig-stdlib.sh`、`scripts/patch-vendor-ghostty-ohos.sh`）。

**拆成了四个子任务**：`1.3.1` core 能为 ohos 构建（进行中）→ `1.3.2` herdr-app 传输层抽象 + 内嵌 core socket → `1.3.3` 真机连 Mac（machine/space/tab/terminal + framed 收发，AC1/AC2）→ `1.3.4` Ability 重建与断线恢复（AC3）。

`1.3.2` 的两个预设决定（等 1.3.1 落地后可调整）：
- 内嵌 core 跑在**应用进程内的线程**（`ohos.rs` 的 C ABI 本来就是 `std::thread::spawn`），不另起进程。
- 应用私有目录要靠 ArkTS 传进来：在 app 的 cdylib 里加一个 napi 导出（如 `herdr_ohos_root(path: String)`），`EntryAbility.onCreate` 里用 `this.context.filesDir` 调它，Rust 侧存进静态量后再 `set_var("HERDR_OHOS_ROOT")` 并启动服务。

<!-- SECTION:NOTES:END -->

## Spec

<!-- SECTION:SPEC:BEGIN -->
鸿蒙本地不运行 PTY、fork、exec 或 child process，复用 herdr-core OHOS transport。
<!-- SECTION:SPEC:END -->
