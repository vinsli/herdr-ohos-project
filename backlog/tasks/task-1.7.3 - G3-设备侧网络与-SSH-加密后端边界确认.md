---
id: TASK-1.7.3
title: G3 设备侧网络与 SSH 加密后端边界确认
status: Done
assignee: []
created_date: '2026-11-20T14:23:00Z'
updated_date: '2026-11-20T14:29:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.7
priority: high
type: spike
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 问题

`herdr-core-ohos` 的 `ohos-port` 分支已经带 russh SSH 与 framed terminal stream。但**设备侧究竟需不需要跑 SSH 客户端**，以及如果需要，`russh` 的 crypto provider 能不能编到 `aarch64-unknown-linux-ohos`，目前**零证据**。这类"编不出来就得换加密库"的问题属于死路型风险，必须在正式移植前给结论。

## 要做的事

1. **先定边界**（读代码，不猜）：`herdr-app` 在远端客户端架构下，与 host 之间用什么传输（见 `backlog/docs/doc-1`、`TASK-1.3`、`herdr-core-ohos` 的 transport 层）；SSH 是在**设备侧**建立还是**主机侧**建立。把结论画成一张两端的调用图。
2. 若判定"设备侧需要 SSH/crypto"：
   - 用 `cargo check/build --target aarch64-unknown-linux-ohos` 实际编译 `russh` 及其 crypto provider（ring、aws-lc-rs、或纯 Rust 选项），记录原始报错；
   - 检查 `ring` 是否有 OHOS target 的汇编/C 支持（`build.rs` 的 target 白名单）、aws-lc-rs 的 cmake/nasm 依赖、以及 musl-based OHOS 下的链接可行性；
   - 给出候选替换方案与工作量估计（例如 pure-rust crypto、或把 SSH 留在主机侧）。
3. 若判定"设备侧不需要"：给出证据（调用图 + 关键源码行号），并明确说明未来若要直连远端会在哪一层破。
4. 顺带覆盖同一层的其它网络未知：设备侧 TCP/TLS（`rustls` + `webpki-roots`）、DNS 解析、`INTERNET` 权限与明文 HTTP 策略、长连接保活与省电策略（OHOS 后台限制）、以及 app sandbox 里配置文件读写路径。

## 验收

1. `backlog/docs/device/network-feasibility.md`：两端调用图 + 结论 + 原始编译日志（若编译过）+ 结论对应的源码行号
2. 明确回答："1.2 能不能不开 spike 直接开工"（能/不能 + 理由）
3. 若需要替换 crypto：列出选项、各自风险、粗略工时
4. 不留"应该可以"这类措辞：每条结论要么有编译输出、要么有源码行号
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 两端调用图 + 明确结论：设备侧是否需要 SSH/crypto
- [x] #2 若需要：原始编译日志 + 候选替换方案与工时；若不需要：源码行号级证据与未来破点
- [x] #3 覆盖 TCP/TLS/DNS/INTERNET 权限/长连接保活/沙箱配置路径
- [x] #4 明确回答 1.2 能否不开 spike 直接开工（能/不能 + 理由）
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
created: 2026-11-20T14:29:00Z

---

结论（证据见 backlog/docs/device/network-feasibility.md）：
1) 边界：设备侧**要**跑 SSH 客户端。herdr-app 只 spawn `hc connect` 走 stdio（src/hc.rs:325-332），自身无 socket、无 russh（Cargo.lock 命中 0）；SSH 在 herdr-core 的 machines.rs:337-360 `open_transport()` 分叉——桌面起系统 ssh（:194-209），ohos 走 `ohos_ssh::open`（:343-353，russh client::connect 于 ohos_ssh.rs:72），远端只 exec `herdr-core connect`。
2) crypto：**能编能链**。russh 0.65.1 + features=["ring"] 对 aarch64-unknown-linux-ohos `cargo check` 13.5s 通过，`cargo build` 产出 ELF aarch64 .so（42MB），ring 的 aesv8/gcm/chacha/p256 汇编 .o 全部真编出（target_os="linux" 命中 LINUX_ABI 白名单，target_env="ohos"）。仓库真实 ohos_ssh.rs 原样编译 0 error。**不用换加密库（0 人日）**。
3) aws-lc-rs（russh 默认 provider）本机失败：缺失 cmake，aws-lc-sys builder/main.rs:794 panic —— 但 herdr-core Cargo.toml:31-32 已 default-features=false 只留 ring，绕开了 cmake/nasm。
4) 同层其它项：无 TLS 需求（update/telemetry/feedback/setup 全走外部 curl，设备上应编译掉）；DNS 编译级 OK（NDK libc 有 getaddrinfo），运行期未验证；HAP 清单缺 ohos.permission.INTERNET（gpui-ohos example module.json5:48-56），1.2 需加；keepalive 15s/max 3、inactivity 30s（ohos_ssh.rs:64-70）与后台省电冲突时表现为 Stream::Lost 重连；沙箱路径 HERDR_OHOS_ROOT/{state,config}（platform/unix.rs:129-136）。
5) **1.2 能不开 spike 直接开工**。真前置是 C1/C6（ghostty zig），不是网络。另记 1.3 缺口：herdr-core-ohos 的 vendor/ghostty 子模块未初始化，crates/ghostty-vt/build.rs:73-84 zig_target 对 ohos 返回 aarch64-linux（glibc）。
未验证（不动真机）：设备实连、DNS 运行期、省电冻结影响、权限生效、aws-lc-rs 可行性。

---
<!-- COMMENTS:END -->
