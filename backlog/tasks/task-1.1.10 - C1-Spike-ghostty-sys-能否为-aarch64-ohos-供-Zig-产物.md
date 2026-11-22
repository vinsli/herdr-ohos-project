---
id: TASK-1.1.10
title: 'C1 Spike: ghostty-sys 能否为 aarch64-ohos 供 Zig 产物'
status: Done
assignee: []
created_date: '2026-11-19T18:50:00Z'
updated_date: '2026-11-19T19:05:00Z'
labels:
  - ohos
  - gpui
  - zig
dependencies: []
parent_task_id: TASK-1.1
priority: high
type: spike
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
来源：backlog/docs/device/spike-report.md 条件 C1（1.2 硬前置）。

## 问题
herdr-app 的终端网格来自 vendor/ghostty（Zig）+ crates/ghostty-sys。crates/ghostty-sys/build.rs:8-17 的 zig_target() 只认 6 个桌面三元组，未知 target 直接 panic!。OHOS 需要 aarch64-unknown-linux-ohos。

## 判定
- 通过：build.rs 加分支后 cargo build --target aarch64-unknown-linux-ohos 能过（或 zig 能以 sysroot 方式产出 aarch64 ohos 可链接的静态库）。
- 降级 C1'：zig 根本不支持 OHOS ABI → 改用纯 Rust 网格（src/vt.rs），弃 ghostty-sys，并量化工作量。

## 已知环境
zig 在 ~/.local/zig-0.16.0/zig（不在 PATH）；vendor/ghostty submodule 已 init（291fd05）；OHOS NDK 在 /Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/native。
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
编排者复核（2026-11-20 03:06）：结论『有条件可』成立，我独立验过四个承重物：
1. zig 0.16 的目标表里确实有 ohos ABI（zig targets | tr ',' '\n' | grep '"ohos"' 命中）。
2. /tmp/c1/out-pic/lib/libghostty-vt.a = 19,234,316 字节（19.2 MB），nm -g 里 T ghostty_* 恰好 **205** 个 —— 与汇报数字一致。
3. 链接产物是真的：/tmp/c1/link/c1probe = ELF 64-bit LSB **pie** executable, ARM aarch64, interpreter /lib/ld-musl-aarch64.so.1, NEEDED libc.so，且 nm -u 里未解析的 ghostty 符号 **0 个**；probe.so（shared object）也产出。不是『编出来但链不上』。
4. backlog/docs/device/c1-ghostty-ohos.md 459 行，含原始报错留档（--sysroot 无效 → strings.h not found；全局 --libc 砸 host 工具 → unable to find libSystem；CPATH 被 libc++ 头截胡；缺 PIC → R_AARCH64_ABS64；std/c.zig:7914 unsupported ABI）。
5. herdr-app 工作区干净（git status --porcelain 为空）；worker 自述过程中 patch 按补丁头的绝对路径误改过 vendor/ghostty/src/build/SharedDeps.zig 5 行、已 checkout 还原 —— 我复核为空，确认已还原。
代价确认：3 处 vendor 补丁（5 行）+ zig 标准库 std/c.zig 1 行 + 环境变量 ZIG / OHOS_NDK_SYSROOT / patched zig lib；vendor/ghostty/build.zig 不用改。
重要边界：Rust 侧 std 仍未验证（本机 rustup target list 无 ohos、~/.ohrs 不存在），cargo build --target aarch64-unknown-linux-ohos 没跑，已标为 1.2 待办 —— 这条我认可，C1 只判 Zig/C 半边。
<!-- SECTION:NOTES:END -->
