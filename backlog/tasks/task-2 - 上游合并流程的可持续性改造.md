---
id: TASK-2
title: 上游合并流程的可持续性改造
status: Done
assignee: []
created_date: '2026-11-24T16:47:00Z'
labels:
  - maintenance
  - upstream
dependencies: []
priority: high
type: chore
ordinal: 89000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
背景见 backlog/docs/upstream-merge-design.md（2026-11-25 合并 core 0.1.22 / app 0.1.18 时实测：core 13 个冲突、app 14 个冲突，其中 9 个是「我们改过的文件被上游重写」；src/ 相对上游 28 文件 +4320/−526，defaults/+scripts/ 24 文件 +1432/−61；cfg(ohos) 摊在 terminal.rs 27 处、hc.rs 15 处……）。

目标：把「每次合并都要人工重缝分叉」变成「上游文件整文件照收 + 少量声明在案的接缝」。

三项优先改造（各自子任务）：
1. 设备能力门控从 JS 下沉到 Rust（命令层给 why_not_here，JS 只渲染 note）——可省 6 个冲突文件/次；
2. 设备相关的 JS 测试独立成 scripts/device-*.test.ts，上游三个测试文件整文件照收——可省 3 个冲突文件/次；
3. 合并演习脚本 + 生成物处置规则（Cargo.lock / THIRD-PARTY-NOTICES / schema/*.json / vendor-ghostty 常驻 M）+ 分叉台账 docs/divergence.md。

不做（本次范围外，已记录在文档里）：cfg(ohos) 全面收进 platform 接缝、mods 运行时加载、gpui-ohos 补丁上游化。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 defaults/ 与 scripts/*.test.ts 不再有我们的分叉：对最新上游执行 git merge-tree 时这些文件不出现在冲突清单里（注：用户确认采纳 TASK-2.1 瘦身版：`scripts/{palette,picker,spaces,settings,agents}.test.ts` 与 `upstream/master` 逐字节一致；`defaults/frame/palette/main.js`、`defaults/mods/picker/main.js`、`defaults/mods/spaces/main.js`、`defaults/frame/settings/main.js`、`defaults/mods/new-menu/main.js` 保留薄渲染 / 能力守卫并登记在 `docs/divergence.md`）
- [x] #2 设备能力门控只在 Rust 一层实现（JS 侧不再判断哪些命令在设备上不可用），且有单测覆盖 device/desktop 两态
- [x] #3 scripts/upstream-merge-rehearsal.sh 能一键 fetch + 预演合并，并把冲突按 vendor / src / defaults / 生成物 分类打印
- [x] #4 AGENTS.md 写明生成物处置规则，docs/divergence.md 台账覆盖所有分叉点（每条：为什么分叉、合并时怎么处理、用什么判据验证）
- [x] #5 改造后 cargo test --workspace 与 bun test 全绿（实测：`herdr-app --lib` 619 passed / 0 failed / 2 ignored，其余 workspace 测试 0 failures；`bun test` 211 pass / 0 fail / 1968 expect() calls，18 文件）
<!-- AC:END -->
