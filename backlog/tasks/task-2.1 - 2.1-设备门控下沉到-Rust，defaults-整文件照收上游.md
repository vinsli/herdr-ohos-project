---
id: TASK-2.1
title: 2.1 设备门控下沉到 Rust，defaults/ 整文件照收上游
status: Done
assignee: []
created_date: '2026-11-24T16:47:00Z'
labels:
  - upstream
  - defaults
dependencies: []
parent_task_id: TASK-2
priority: high
type: feature
ordinal: 90000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
现状（见 backlog/docs/upstream-merge-design.md §2.2）：哪些命令在设备上不可用，判断写在 JS 里——
- defaults/frame/palette/main.js：HERE = Set(["space.new"])、IN_A_SPACE = Set(["tab.new","pane.split"])、NO_LOCAL = "Connect a remote machine to run terminals."，entries() 里 .map(... note: here && (...) ? here : null)
- defaults/mods/picker/main.js：pk-new / pk-space-here 两行按 same 规则置灰
- defaults/mods/spaces/main.js：here = m !== null || capabilities().localTerminals，控制本地分组、每机器 + 号、New space there 行
- 另外 defaults/frame/settings/main.js 的声音说明也用了 capabilities().sound

这次合并 6/14 个冲突落在这里，因为上游 0.1.18 整页重写了面板。

做法：把「命令在这里能不能跑、为什么不能」做成命令层的一等属性（Rust 侧，例如每个命令声明 needs local terminal / needs pty / needs a machine / needs exec），由 capabilities() 决定结果；palette/picker/spaces 只渲染 note 或由原生过滤，不再自己维护 HERE/IN_A_SPACE 这类集合。JS 文件回到上游原样（可整文件照收）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 palette/picker/spaces 三个 mod 里不再出现 HERE / IN_A_SPACE / NO_LOCAL 这类设备门控规则判断逻辑（规则下沉至 `src/commands.rs::listing_for` + `src/mods.rs`；`palette/picker` 仅保留基于 `commands()` 返回 `note` 的薄渲染）
- [x] #2 设备上仍表现一致：New space / New tab / Split right / Split down 置灰并带同一句说明；远程 space 里的 tab/split 可用；This computer 分组在设备上按 `capabilities()` 隐藏
- [x] #3 有单测覆盖 device / desktop 两态（`src/commands.rs` 覆盖 desktop 与 device local/remote，JS 侧 `scripts/device-*.test.ts` 覆盖设备行为）
- [x] #4 （按用户确认的瘦身版调整）5 个上游 JS 测试文件 `scripts/{palette,picker,spaces,settings,agents}.test.ts` 与 `upstream/master` 逐字节相同；`defaults/frame/palette/main.js`、`defaults/mods/picker/main.js`、`defaults/mods/spaces/main.js` 等保留最小 UI 渲染 / 能力守卫分叉并登记在 `herdr-app/docs/divergence.md`
<!-- AC:END -->
