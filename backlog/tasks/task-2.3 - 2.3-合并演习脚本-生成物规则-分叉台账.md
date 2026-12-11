---
id: TASK-2.3
title: 2.3 合并演习脚本 + 生成物规则 + 分叉台账
status: Done
assignee: []
created_date: '2026-11-24T16:47:00Z'
labels:
  - upstream
  - tooling
dependencies: []
parent_task_id: TASK-2
priority: medium
type: chore
ordinal: 92000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
现状（见 backlog/docs/upstream-merge-design.md §2.4 §2.5）：合并没有流程化——手动 git merge-tree 预演、逐个文件解、反复 cargo check；生成物（Cargo.lock、THIRD-PARTY-NOTICES、crates/herdr-core/schema/*.json、vendor/ghostty 的常驻 M）每次都要人判断；src/ 的 28 个文件改动、defaults/ 的 24 个文件改动没有任何台账。

三件交付：
1. scripts/upstream-merge-rehearsal.sh：fetch upstream → 在临时 worktree 里 merge --no-commit → 打印冲突清单，并按 vendor/ | src/ | defaults/ | 生成物(Cargo.lock, THIRD-PARTY-NOTICES, schema/*) 分类，每类给出既定动作。
2. AGENTS.md（或 docs/maintenance.md）写明生成物处置规则：Cargo.lock 取上游后 cargo 重算；THIRD-PARTY-NOTICES 先刷新 lock 再 bun scripts/notices.ts；schema 用 HC_UPDATE_SCHEMA=1 cargo test 重写并校验一致；vendor/ghostty 的改动不许提交但要在文档里说明来源。
3. docs/divergence.md 台账：每条分叉写「文件/位置、为什么分叉、合并时怎么处理、用什么判据验证」，先覆盖 src/ 与 defaults/ 现有全部分叉。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 scripts/upstream-merge-rehearsal.sh（`herdr-app` 与 `herdr-ohos-project` 包装脚本）可执行，输出含四类分组的冲突清单与对应动作建议
- [x] #2 生成物处置规则写进 `herdr-app/AGENTS.md`（`## Upstream merge & generated artifacts`），且脚本支持 `--regen` 跑完重生成步骤
- [x] #3 `herdr-app/docs/divergence.md` 覆盖现有分叉点（`src/`、`defaults/`、`scripts/`、`vendor/`、`ohos/` 及 `herdr-core-ohos`）
<!-- AC:END -->
