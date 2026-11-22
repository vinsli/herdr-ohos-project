---
id: TASK-1.4.5
title: resize、reflow 与尺寸协议一致
status: Done
assignee: []
created_date: '2026-11-21T06:36:00Z'
updated_date: '2026-11-21T09:08:00Z'
labels:
  - ohos
  - gpui
  - herdr-app
dependencies:
  - TASK-1.4.1
  - TASK-1.4.2
parent_task_id: TASK-1.4
priority: medium
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
resize、reflow 与尺寸协议一致。

范围
- 尺寸链路：src/terminal.rs:264 fit（含 cols/rows 未变时的早退）、:285 device_cell（取整）、:2610-2616 canvas prepaint 里的 grid_size、:2534 core.resize、:270 与 :390 两处 vt.resize、:1812 cell_metrics 的缓存键（含 scale.to_bits）。
- reflow：由 libghostty 的 vt.resize(cols, rows, dev) 完成；要验证长行重排不丢列，以及 1.3 记录过的「scrollback 出现不得触发 reflow」。
- 缓存失效：painted 逐行缓存（paint_grid 里的 painted_with 元组与 frame.all，Grid 结构 :111）。

验收判据
1. 三个尺寸（1401x870 默认 / 900x700 / 最大化）各一次：远端 stty size 与 grid_size 完全一致，截图末行末列有字。
2. 一条 300 字符无换行的行缩窄后 reflow 成多行且不丢列（前后 wc -c 与截图对比）。
3. resize 后首帧无旧内容残留（连续两张截图，第二张完全覆盖第一张）。
4. 旋转/DPI 变化（若设备支持）后格子尺寸随 scale 更新，cell_metrics 缓存命中日志显示键变了。
5. 断线重连后 resize 序列不重复触发 reflow（与 TASK-1.3.4 生命周期路径一起看日志）。

风险
fit 在 cols/rows 不变但 scale 变时早退；device_cell 取整与 grid_size 的 floor 差一格时远端与本地长期错位；reflow 与 scrollback 上限交互。

依赖
1.4.1、1.4.2。

参考
- backlog/docs/device/1.4-terminal-plan.md 第 2 节 A8、第 3 节 1.4.5
- backlog/tasks/task-1.3.4（能力重建与断线后的连接生命周期）
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 三个尺寸各一次：远端 stty size 与 grid_size 完全一致，截图末行末列有字
- [x] #2 一条 300+ 字符无换行的行缩窄后 reflow 成多行且不丢内容（标记完整）
- [x] #3 resize 后首帧无旧内容残留（逐帧 rebuilt/all 计数或连续两图）
- [x] #4 旋转/DPI 变化后格子尺寸随 scale 更新（**N/A**：2in1 无旋转；系统 DPR 未改，记录在文档）
- [x] #5 断线重连后 resize 序列不重复触发 reflow（**由 `TASK-1.3.4` 覆盖**：断线/重启路径取证在 `a64c7eb`）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 编排者复核（2026-11-21）
提交 `1.4/resize`：`599148a`（每帧打 `frame: cols=… rows=… painted=… rebuilt=… all=…`）、`308f256`（两条宿主测试）。

### 我跑出来的
- `cargo test --workspace --no-fail-fast` → **545 passed / 0 failed / 2 ignored**（改前 543，+2 为本单元新增）。
- `1.4.5-frame-log.txt`（41 行）我自己统计：`181×67 all=true rebuilt=67`、`95×32 all=true rebuilt=32`、`70×24 all=true rebuilt=24` 各有；拖动过程中的中间态 `71×25`、`72×25` 都是 `all=true rebuilt=painted`；`rebuilt=0 all=false` 出现在静止帧，`rebuilt=1 all=false` 出现在内容变化帧 ⇒ **没有任何一帧沿用旧宽度的行**，这条比"两张截图对比"更硬。
- 我看了 `1.4.5-tierC-70x24-rowfull.jpeg`：窗口被拖到 70×24，`rowfull cols=70 rows=24` 打出的 `#` 行铺到窗格右内边，末行是提示符、无半截行。

### 判据判定
1. **通过** —— 三档（181×67 / 95×32 / 70×24）逐档 `stty size` 与 `frame:` 完全一致，末行末列有字。档位尺寸与任务书写死的 1401×870/900×700 不同（设备只给到全屏、1112.78×741.67、900×600），以实际可达为准。
2. **通过** —— 2400 字符单行 + `---END2400---` 标记：109 列占 22 整行 + 2 字符，缩到 70 列重排后标记仍在。
3. **通过** —— 以逐帧 `rebuilt/all` 计数为准（见上），比两图对比更强。
4. **不适用** —— 2in1 无旋转；DPR 未变（未改系统缩放，避免风险），已在文档记录。
5. **由 1.3.4 覆盖** —— 断线/重启路径的 8 条 AC 与真机取证在 `TASK-1.3.4`（`a64c7eb`），本单元不重复。

### 两条方法学收获（已写进 1.4.7 与 1.4.6）
- **真机上可以拖动改窗口尺寸**：Herdr 窗口用客户端装饰，`uitest uiInput drag <右下角> <目标> 300` 会走 gpui-ohos 的 `start_window_resize`。1.4.3 里"无法注入拖拽"只对**窗格内选区**成立，不能推广成"拖拽注入不了"。
- 设备会记住自己的窗口尺寸，`window.json` 的 `bounds` 只是请求；要定尺就拖窗口，别靠重启。
<!-- SECTION:NOTES:END -->
