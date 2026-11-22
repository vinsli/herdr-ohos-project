---
id: TASK-1.4.30
title: 1.4.30 关 tab 时误报 tab.select failed
status: Done
assignee: []
created_date: '2026-11-22T06:04:00Z'
updated_date: '2026-11-22T14:51:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 78000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户反馈 10：关闭 tab 时弹出 tab.select failed 提示，但 tab 确实关掉了。说明关闭后仍按旧索引去 select 一个已经不存在的 tab，错误被当成用户可见失败抛出。修法：关闭后重选目标用「新的活动 tab」句柄而不是旧索引；select 失败在关闭路径上应当忽略（或降级为 debug 日志）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 关 tab 不再出现任何错误提示（真机连关 5 个 tab）
- [x] #2 关掉活动 tab 后焦点落到相邻 tab，行为不变
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
真机 2026-11-22 22:5x，代码修复在 herdr-app 的 defaults/mods/tabs/main.js（一条 guard）。根因：按 × 时子元素的 on_mouse_down 调了 stop_propagation，this.pressed 保持 null，但抬起事件仍然到达 tab 项的 on_mouse_up，走到 else 分支对已被 tab.close 删掉的 tab 发 tab.select → core 回 no such tab → toast 'tab.select failed'。修法：on_mouse_up 里 if (from === null) return;（null 只可能来自关闭按钮的按下）。回归测试 scripts/tabs.test.ts 三条（关按钮按下+抬起不选、同 tab 按下抬起仍选、跨 tab 按下抬起仍移动），删掉 guard 时恰好第一条失败（14/1），恢复后 15 通过。真机：连点 5 次活动 tab 的 × 把 strip 从 5 个关到 1 个，hilog -x | grep 'no such tab' = 0；阳性对照证明日志通路有效——临时绑定 ctrl-shift-4 → tab.select {id:nope} 注入后确实打出 'WARN herdr_app::window: no such tab'（用完后 keys.json 已恢复 60 条并重启）。AC#2 用两 tab 实验：新 tab 里 echo SECOND-TAB，点 × 后剩的那个 tab 显示的是邻居的内容（dual-done 那段），焦点确实回到相邻 tab。证据 backlog/docs/device/1.4.30-close-tab.png。顺带修好 JS 测试基线：machine-add 的 fixtures 缺 capabilities 导致 4 条测试 ReferenceError，现在 bun test 全量 169/0（13 文件），另加 'adding a machine on a device never runs exec'。
<!-- SECTION:NOTES:END -->
