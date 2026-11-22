---
id: TASK-1.4.31
title: 1.4.31 This computer 仍可点、可建本地 workspace，关掉后整项消失
status: Done
assignee: []
created_date: '2026-11-22T06:04:00Z'
updated_date: '2026-11-22T14:57:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 79000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户反馈 11（并含 3）：侧栏 This computer 依然可以点，点开有个默认 ~ 工作区（本地无 pty，实际起不了真终端）；把那个工作区关掉，整个 This computer 就消失了。这与 1.4.8 的置灰口径不一致——1.4.8 只禁了「新建本地终端」的入口，没有处理已存在的本地 space 与本地机器行本身。目标：设备上 This computer 要么不可点（整体置灰 + 统一文案），要么点开时明确说明「本机不提供终端」，且不产生默认工作区。另：F2 被 tab.rename 占用（上游默认），需要在文档里写明，并考虑设备上是否改绑（待用户决定）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 设备上无法创建任何本地 space/terminal（入口全灰或不可点）
- [x] #2 不存在关闭后残留/消失的 This computer 条目
- [x] #3 F2 的行为要么写进文档，要么按决定改绑
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-11-22 深夜，代码在 herdr-app（未提交前先跑门禁：workspace 577/0/3）。AC#1：设备上所有创建本地 space 的入口都已收口——侧栏本机分组在没有本机 space 时整块不渲染（defaults/mods/spaces/main.js:362 here = m !== null || capabilities().localTerminals，:364 if (!here && !mine.length && !this.reconnecting[m]) return []），本机分组的 + 与 New space there 只在 here 为真时出现（:396 connected && here、:402 empty 行），命令面板的 New space 在 1.4.8 已置灰（defaults/frame/palette/main.js:25 HERE 集合），new-menu 用 NO_HERE 文案；再加上这次新加的 native 兜底：src/window.rs 的 space.new 在 machine 解析为空且 LOCAL_TERMINALS 为假时直接返回 'This computer starts no terminals here. Add a machine, then make the space on it.'（local_space_has_no_terminal 纯函数 + 单测 a_computer_without_a_pty_refuses_a_space_that_would_run_here，覆盖 None/空串/有机器名/桌面四种）。Ctrl+Shift+N（keys.json:49）与侧栏头部 +（spaces/main.js:548）都走 space.new，因此也一并被拦。AC#2：设备当前侧栏只有 mac 分组与其 zhongyuan.li space，没有 This computer 行；无法再产生本地 space，也就不会出现关掉最后一个本地 space 后整项消失的现象（该行为在 !here 且无 space 时不渲染分组，属预期）。AC#3：F2 = 上游默认 tab.rename 已写进 backlog/docs/blackbox-1.4.md:121 的 C9 行（用户已定：保留上游默认，只写文档）。顺带清掉 src/window.rs:5262 fn home() 里 1.4.8 遗留的 'TEMP … revert before commit' 分支（/Users/zhongyuan.li 现在由 src/platform/ohos.rs 的 start_core 设成 filesDir，二者等价）。
<!-- SECTION:NOTES:END -->
