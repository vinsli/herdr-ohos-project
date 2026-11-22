---
id: TASK-1.1.8
title: A3 升级结论与 upstream 同步方式固化
status: Done
assignee: []
created_date: '2026-11-19T15:14:00Z'
updated_date: '2026-11-19T19:47:00Z'
labels:
  - ohos
  - herdr-app
  - docs
dependencies:
  - TASK-1.1.7
parent_task_id: TASK-1.1
priority: medium
type: docs
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
把升级结果整理成可复用的同步方式：gpui-pre 版本跟随策略、补丁边界、下一次 upstream 升级时的重放步骤与验证命令。这份文档是 1.6 维护文档的输入，必须能让新 session 照着做。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 backlog/docs/upstream/gpui-sync.md 记录跟随策略、补丁清单、重放步骤与验证命令
- [x] #2 文档中的命令在干净 worktree 上被实际执行过一次并留下输出
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
编排者复核（2026-11-20 03:47）：AC1/AC2 达成。文档 `backlog/docs/upstream/gpui-sync.md` 669 行 / 7 章。

## 我独立复跑的结果
在当前 HEAD（含 `ccfd78c`）上跑全量：`cargo test --workspace --no-fail-fast` → EXIT=0，**532 passed / 0 failed / 3 ignored**，与 A3 在 detached worktree 上报的数字一致（它那边冷编译 609 crate / 401s）。所以「macOS 全绿」现在是我自己跑出来的，不是转述。

## 任务书里我写错了一条命令，worker 纠正得对
`git worktree add /tmp/a3-clean a1/gpui-pre-0.3.11` 会 `fatal: 'a1/gpui-pre-0.3.11' is already used by worktree`（该分支已被主仓库 checkout），必须加 `--detach`；清理时 `worktree remove` 要带 `--force`，否则 submodule 会让它拒绝删除。两条都已写进文档。

## 它自己发现的、比我任务书更重要的东西 → 已建 TASK-1.1.11
构建日志第一行：`warning: patch 'taffy v0.13.0 (…/vendor/taffy)' was not used in the crate graph`。
我核过：`vendor/taffy/Cargo.toml` 是 0.13.0，`Cargo.lock` 是 **taffy 0.15.0**（`vendor/gpui-pre/Cargo.toml:529` 要求 0.15.0），我自己跑 `cargo check` 也复现了这条 warning（原样：`patch 'taffy v0.13.0 (...)' was not used in the crate graph`）。
→ herdr 的 taffy 补丁**从这一轮起静默失效**：`vendor/taffy/src/compute/flexbox.rs:833` 那条「`unwrap_or_else`, not `unwrap_or`：显式 min size 遇 overflow」的修法没生效，布局回落到上游 0.15.0 默认。
这正是「标记数不能当工作量」和「静默破损」的活样本，也是我把 TASK-1.1 的 AC4 继续压着不勾的原因。

## A3 对下一轮翻车点的判断，我认可
1. API 适配面：上游 0.3.8→0.3.11 改了 67 个文件，herdr 只有 8 文件 +63/−36，churn 全压在 vendor 三方合并与编译错误上。
2. `patch -p0` 按补丁头里的绝对路径打，会误改 `vendor/ghostty`（submodule 脏了主仓库 `git status` 都看不出来）。
3. patch 静默失效（taffy 就是现成例子）。
4. macOS 全绿掩盖 `gpui-pre-wgpu` 编译面（`ccfd78c` 的成因）。
<!-- SECTION:NOTES:END -->
