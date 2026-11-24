---
id: TASK-2.1
title: 2.1 设备门控下沉到 Rust，defaults/ 整文件照收上游
status: To Do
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
- [ ] #1 palette/picker/spaces 三个 mod 里不再出现 HERE / IN_A_SPACE / NO_LOCAL / note 这类设备门控逻辑
- [ ] #2 设备上仍表现一致：New space / New tab / Split right / Split down 置灰并带同一句说明；远程 space 里的 tab/split 可用；This computer 分组在设备上不显示（或显示为不可选的说明）
- [ ] #3 有单测覆盖 device / desktop 两态（MODE=ohos 与桌面各一组断言）
- [ ] #4 改造后 defaults/frame/palette/main.js、defaults/mods/picker/main.js、defaults/mods/spaces/main.js 与上游逐字节相同（git diff upstream/master -- 这三个文件 为空）
<!-- AC:END -->
