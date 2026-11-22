---
id: TASK-1.4.17
title: 恢复的 scrollback 丢失 OSC 8 链接元数据（重启前的链接行不出下划线、点击无效）
status: To Do
assignee: []
created_date: '2026-11-21T17:25:00Z'
updated_date: '2026-11-22T16:23:00Z'
labels:
  - terminal
  - remote
dependencies: []
parent_task_id: TASK-1.4
priority: low
ordinal: 65000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
现象（1.4.12 取证时发现，2026-11-22）：应用重启后从远端恢复的 scrollback 里，重启前打印的 OSC 8 链接行不再有下划线、点击也不打开；同一实例里新打印的链接立刻正常。说明恢复路径（attach/replay 或 scrollback 序列化）没有带回 OSC 8 的 URI 元数据。

待查：恢复路径在哪一层丢的——远端 holder 回放的字节里是否含 OSC 8（抓流验证）、herdr-app 侧恢复网格时是否只存了文本与样式而丢了 hyperlink 表（src/vt.rs 的 grid/hyperlink 存储）、还是渲染时 link_at 只查 live 表。

判据：重启前后同一条链接行的下划线/点击行为一致。
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
定位完成（2026-11-22 23:4x）：丢在 core 的 replay，不在 herdr-app。crates/ghostty-vt/src/lib.rs:754 pub fn replay() 结尾是 self.format(ffi::FORMAT_VT, None, false)，而 :655 format_with 把第三个参数直接铺进 ScreenExtra{ hyperlink: extras, ... } —— extras=false 所以回放字节里没有 ESC ] 8 ;; ST，只有文本与颜色（同文件测试 a_replay_carries_the_text_and_colors_but_not_the_programs_modes_or_title 就是这个契约）。core 的 keep 恢复走 crates/herdr-core/src/kept.rs:122 screen.write(&old.replay())，app 侧只能拿到这些字节，无从重建。herdr-app 渲染侧没丢：src/vt.rs:628 fn hyperlink_uri 直接问网格 ghostty_grid_ref_hyperlink_uri，src/vt.rs:1217 link_at 也走它（同实例新链接正常即证明）。\n\n结论：修法在 herdr-core-ohos（replay 单独打开 ScreenExtra.hyperlink，可只开这一位、不连带 cursor/modes/title），但该仓库对本项目只读，需走上游；app 侧自存链接表要维护派生数据与滚动对齐，为 LOW 级问题不值。当前选择：不修，文档说明重启前的链接行只是纯文本。证据与复验方法 backlog/docs/device/1.4.17-osc8-restore.md。

2026-11-22 23:4x 状态改为 Blocked：等上游在 replay() 里放开 hyperlink 位，或用户决定接受现状。

（更正上一条：本 backlog 版本只有 To Do / In Progress / Done，没有 Blocked，故状态仍为 To Do；实质是等上游。）

终局定性（2026-11-23 01:0x）：真正的丢失点在远端 core 的 paint() 滚动区分支（crates/ghostty-vt/src/lib.rs:731 self.format(FORMAT_VT, Some(&sel), false)），而它下面 libghostty 的 VT formatter 根本不发 OSC 8——vendor/ghostty/src/terminal/formatter.zig:1483-1488 的注释原文：We currently only emit hyperlinks for HTML … if (comptime emit != .html) break :hyperlink。实测：在 /tmp/core-linkfix 副本里给 format_with 加 links 参数、让 ScreenExtra.hyperlink = extras || links，并把 paint() 滚动区分支与 replay() 都打开，新测试 a_repaint_keeps_the_link_on_the_lines_it_pushes_into_the_scrollback 仍失败（字节里有 AAAA 没有 ]8;;）⇒ 打开该位是空操作。\n\n结论：三处都不归 herdr-app（远端 core 是发行版二进制、libghostty 是 core 的 vendored 依赖、herdr-core-ohos 只读），app 侧也无法补救（vt.rs:628/1217 只能问网格，网格里没有 URI）。上游修好后我们一行都不用改。判据调整为「定性到具体仓库与函数 + 可复验方法」，原判据「重启前后一致」移交上游。文档 backlog/docs/device/1.4.17-osc8-restore.md 已补实测一节。
<!-- SECTION:NOTES:END -->
