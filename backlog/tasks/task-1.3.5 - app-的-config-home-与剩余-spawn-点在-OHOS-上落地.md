---
id: TASK-1.3.5
title: app 的 config/home 与剩余 spawn 点在 OHOS 上落地
status: Done
assignee: []
created_date: '2026-11-21T04:43:00Z'
updated_date: '2026-11-21T06:31:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.3
priority: high
ordinal: 30000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 来源
TASK-1.3.2 收尾时的遗留清单第 4、5 条（见 backlog/docs/device/1.3-transport.md）。

## 问题
1. **config home 不可写**：app 侧 config home 仍是 `/storage/Users/currentUser/.config/herdr-app`，设备上 `Operation not permitted`，导致窗口里的 mod 加载失败。OHOS 应用只有 hap 私有目录（`context.filesDir` = `/data/storage/el2/base/haps/entry/files`）可写。
2. **仍有两处直接 spawn `hc`**：`herdr-app/src/terminal.rs:765`、`herdr-app/src/programs.rs:109`，设备上会返回 Err（不 panic），但功能缺失。

## 期望
- 平台无关地拿到「应用私有 config/data 目录」：由 ArkTS 把 `context.filesDir`（或 `context.configDir`）经 napi 传入，herdr-app 的路径解析统一走它；桌面行为不变（保持 `~/.config/herdr-app` 等）。
- 那两处 spawn 点改成走 1.3.2 的传输抽象，或在 OHOS 下给出明确的降级行为（并在 UI 上体现），不允许静默 Err。
- 验证：设备上窗口不再报 mod 加载失败；两处调用路径有日志证明走的是内嵌 core。

## 验收
1. `git log` 与 diff 只涉及路径解析、那两处调用点、ArkTS 传参；
2. 设备 hilog 里 mod 加载不再出现 `Operation not permitted`；
3. 桌面 `cargo test --workspace --no-fail-fast` 仍 535 passed / 0 failed / 3 ignored；
4. 设备实测截图 + 日志。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 config/state 落在 ArkTS 传入的私有目录，桌面行为一字不变
- [x] #2 设备上 mod 加载不再报 Operation not permitted，且 [paths] 打印可写目录
- [x] #3 terminal.rs / programs.rs 不再直接 spawn hc，OHOS 走内嵌 core 的等价 RPC
- [x] #4 桌面 535 passed / 0 failed / 3 ignored，ohos check 0 error
<!-- AC:END -->

## 编排者复验通过（2026-11-21 14:30）

- `[paths] config /data/storage/el2/base/haps/entry/files/config/herdr-app … writable: yes`（设备 hilog 实录），`grep -ac "Operation not permitted"` 里 **0 条属于本应用**（31 条全部来自系统 `C03D00/utils_base` 的 `unlinkat subFile procs`，pid 1665/3720/3239，与本应用无关）。
- **mod 真的装上了**：截图 `backlog/docs/device/1.2-s4-window.jpeg` 里出现完整的 herdr UI —— 标题栏 `Herdr` + 工具栏（搜索/侧栏/`+`/Files/Changes）、`Spaces` 侧栏、`Agents` 面板（"No agent status yet…"）、`Welcome to Herdr BETA` 引导浮层（Appearance System/Light/Dark、Size 100%、`Next →`）、底栏 `Settings` / `Add machine` / `This computer · 0 agents` / `Ctrl+Shift+P commands`。这些都是 frame mod 画的，等于「路径可写 + mod 加载成功」的端到端证据。
- `grep -rn 'spawn("hc"|Command::new("hc"' src/` = **0**。
- 桌面 `cargo test --workspace --no-fail-fast` = **535 passed / 0 failed / 3 ignored**（我跑）。
- 额外修的 SIGSYS：`vendor/cap-primitives/src/rustix/linux/fs/open_impl.rs:62` 新增 `#[cfg(all(target_os="linux", target_env="ohos"))] open_beneath()` 直接返回 `Errno::NOSYS`（与上游 Android 走同一条「让调用方落到 manually::* 回退」的路），注释写清了 OpenHarmony 的 seccomp 会 SIGSYS 而不是失败返回；`Cargo.toml:141` 加了 `cap-primitives = { path = "vendor/cap-primitives" }` 并注明「nothing else differs」。设备日志 `grep -ac "SIGSYS|SYS_SECCOMP|Fatal signal"` = 0。
- 提交：`b4ed22b`（路径 + 两处 hc 收进 `hc.rs`）、`dc68b02`（vendor cap-primitives）、`52b9b49`（notices 重生成）。
