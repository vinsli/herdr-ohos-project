---
id: TASK-1.3.1
title: 让 herdr-core 可面向 aarch64-unknown-linux-ohos 构建
status: Done
assignee: []
created_date: '2026-11-21T03:35:00Z'
updated_date: '2026-11-21T04:03:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.3
priority: high
ordinal: 26000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
目标：在 /Users/zhongyuan.li/Documents/github/herdr-core-ohos（分支 ohos-port）上让 `cargo check --target aarch64-unknown-linux-ohos -p herdr-core` 通过（0 error），并确认 cdylib/静态链接面可用。

当前失败点：vendor/ghostty 子模块未初始化（`git submodule status` = `-1e5cdb8…`），且 crates/ghostty-vt/build.rs 的 zig_target() 会把 ohos 三元组映射成 aarch64-linux（glibc），报 `zig build of libghostty-vt failed`。

参考实现（同一问题在 herdr-app 已解）：crates/ghostty-sys/build.rs 的 zig target 分支 + libc 文件注入（GHOSTTY_LIBC_FILE）、scripts/patch-zig-stdlib.sh、scripts/patch-vendor-ghostty-ohos.sh。

验收：cargo check 0 error（贴输出）；桌面 `cargo test -p herdr-core` 不退化（贴数字）；commit 列表；遗留清单。
<!-- SECTION:DESCRIPTION:END -->
