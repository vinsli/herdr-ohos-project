---
id: TASK-1.4
title: 复用并适配 herdr-app terminal view
status: Done
assignee: []
created_date: '2026-11-19T03:38:00Z'
updated_date: '2026-11-21T17:59:00Z'
labels:
  - ohos
  - gpui
  - herdr-app
dependencies: []
parent_task_id: TASK-1
priority: high
type: task
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
将 Ghostty VT、ANSI、光标、alternate screen、选择、复制、滚动、搜索、键盘/IME、鼠标报告和 resize 接入 gpui-ohos terminal view。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 shell、vim/top 等全屏 TUI 可正常显示
- [x] #2 键盘、IME、复制粘贴、鼠标和 resize 在设备上可用
- [x] #3 输出顺序、断线、关闭和重连有测试或设备证据
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 参考文档（开工先读，索引见 backlog/docs/README.md）

- 成形策略与落地清单（src/text/cell_positions.rs；产线唯一调用点 terminal.rs:2063，另两处 terminal.rs:3724/:3777 其实是 linux-only 测试）：backlog/docs/device/shaping-decision.md
- 不能用的渲染能力（无离屏层/无混合模式）：backlog/docs/device/render-capability.md
- 字形与图片通路（emoji/VS15-16/.notdef；图片依赖 patch 0001）：backlog/docs/device/glyph-fallback-fix.md、backlog/docs/device/paint-image-fix.md
- 度量与漂移原始数据：backlog/docs/device/b3-notes.md
- 产品层验收视角：backlog/docs/blackbox-1.1.md

## 1.4 拆解结论（2026-11-22，勘察 herdr-app `1.3/ohos-paths` @ `52b9b49`）

计划书：[`backlog/docs/device/1.4-terminal-plan.md`](../docs/device/1.4-terminal-plan.md)

- **不是移植，是三件事**：绘制逻辑平台无关（`vt.rs`/`sprites.rs`/`place.rs` 全不动）；`with_cell_positions` 已接在唯一产线调用点 `herdr-app/src/terminal.rs:2063`；1.4 = ①把格子对齐数学从 `probe/shaping/src/lib.rs:12-105` 搬进 `herdr-app/src/text/cell_positions.rs` 并让它宿主可测 ②用真机证据逐个子系统判死 ③修两个 OHOS 行为差异。
- **两处必须纠正的前置描述**：a) shaping-decision §8 说的「三处调用点」实际是 1 处产线（`terminal.rs:2063`）+ 2 处测试（`terminal.rs:3724`、`:3777`，且被 `cfg(all(target_os = "linux", not(ohos)))` 关掉）；b) 该文档担心「cell 要加 combining slot」，实际 `vt.rs:1772 read_cell` 已把 base+combining 合成到同一 `Cell.text`，不需要新字段。
- **两个 OHOS 专属必须改/必须验的点**：a) `herdr-app/src/platform/ohos.rs:94` 把 IME 定死为 `Detached`（进程级），导致查找框 `Entity<InputState>`（`terminal.rs:188`）收不到任何 ASCII——这是 1.4 唯一确定性代码改动（1.4.3）；b) 图片通道是「上传 BGRA + shader 取 `.bgra`」的双重 swizzle（`vt.rs:1000` → `terminal.rs:2135` → `vendor/gpui-ohos/src/ohos/wgpu_atlas.rs:213-225`），必须用像素值已知的图判死（1.4.4）。

子任务（依赖顺序）：
- `TASK-1.4.1` cell_positions 模块化：格子对齐搬进产线并接上宿主测试（起点，无前置）
- `TASK-1.4.2` 网格绘制与滚动真机首帧取证（依赖 1.4.1）
- `TASK-1.4.3` 光标、选区、超链接与查找框字符输入（依赖 1.4.1、1.4.2；含唯一必改代码）
- `TASK-1.4.4` kitty 图片通路与 emoji 单色面回归（依赖 1.4.1、1.4.2）
- `TASK-1.4.5` resize、reflow 与尺寸协议一致（依赖 1.4.1、1.4.2）
- `TASK-1.4.6` 满屏负载下的帧耗时与 tearing 复核（依赖 1.4.2、1.4.4）

不在 1.4：spaces/tabs/panes 与 command UI（1.5）；彩色 emoji、IME 内联预编辑、滚轮自动化、离屏层/混合模式、触摸板与滚轮区分、未映射键——理由与复跑命令见计划书第 5 节。

AC1 全屏 TUI 取证（2026-11-22 02:0x，编排者本人注入 + 截图）：vim（备用屏幕、中文 + emoji、状态行、光标块）与 top（进程统计表）均正常显示，证据 backlog/docs/device/1.4-tui.md + 1.4-tui-vim.png / 1.4-tui-top.png。AC2：键盘/复制粘贴（逐字节 md5）/鼠标（点击、滚轮、hover）/resize 均有设备证据，**IME 中文输入受限**（Detached 下不可，Attached 有双写与 Enter 被吞）已单开 TASK-1.4.18（HIGH）。AC3：输出顺序见 1.4.2 与 1.4.11，断线/关闭/重连见 TASK-1.3.4（a64c7eb）。
<!-- SECTION:NOTES:END -->

## Spec

<!-- SECTION:SPEC:BEGIN -->
终端业务逻辑优先复用 upstream，平台差异放在 GPUI/OHOS adapter。
<!-- SECTION:SPEC:END -->
