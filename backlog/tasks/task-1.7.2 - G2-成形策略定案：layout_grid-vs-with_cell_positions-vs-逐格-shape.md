---
id: TASK-1.7.2
title: G2 成形策略定案：layout_grid vs with_cell_positions vs 逐格 shape
status: Done
assignee: []
created_date: '2026-11-20T14:23:00Z'
updated_date: '2026-11-20T17:07:00Z'
labels: []
dependencies: []
references:
  - herdr-app/src/terminal.rs:2061
  - herdr-app/vendor/gpui-pre/src/text_system/line.rs:54
  - gpui-ohos/src/ohos/text_system/grid.rs:124
parent_task_id: TASK-1.7
priority: high
type: spike
ordinal: 24000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 目标

定案：herdr 的终端网格到底用哪种成形方式。这个决定一旦写进 1.4，返工成本极高，所以必须在开写之前用数据定。

## 已知事实

- gpui 的 `shape_line(text, size, &[run], None)` 在**合并同色 run** 时有逐列漂移：B3 实测 fs19 时 `drift_per_col=-0.48px`（80 列累计 −38.4px），fs16 复跑 `+2.9384px/列`（符号翻正）→ 单调合并成 run 的方案不可用。
- `gpui-ohos` 有 `grid` feature（`src/ohos/text_system/grid.rs:124` `FontCatalog::layout_grid`），B3 实测 `glyphs=80 width_dev=1680.00 expected_dev=1680.00 max_pos_err_dev=0.0000`，但其 `is_emoji` 判定为全 false（`grid.rs:180` 用 run 的 font_id 再判一次），且与 herdr 的补丁栈有交集。
- herdr 自家补丁 `vendor/gpui-pre/src/text_system/line.rs:54 with_cell_positions(mut self, positions: &[(usize, Pixels)], width: Pixels)` 在 `herdr-app/src/terminal.rs:2061` 于 `shape_line(...)` 之后把 `glyph.position.x` 对齐到显式格边界 → 漂移在真实路径上已被挡一半，但**未在 0.3.11 + OHOS 上验证**。调用点还有 `:3722`、`:3775`。

## 要求

1. 在 `probe/` 上做一个混合内容矩阵（等宽 ASCII、CJK 宽字符、组合字符 e+U+0301、零宽连接、emoji、tab、右对齐数字），并排跑 cell 模式与 run 模式，**输出每列左边缘物理像素坐标**到日志（不要靠肉眼看截图）。
2. 判定标准：任何字形墨迹中心与格中心的偏差 > 1 物理像素即判不合格；跨 80 列不得有累计漂移（单调或非单调都算）。
3. 对比三条路线并给结论：(a) 全量走 `layout_grid`（需要处理 `is_emoji` 误判与 herdr 补丁叠加）；(b) 保留 `shape_line` + `with_cell_positions`（需在 0.3.11 上证明 0 误差，且非 ASCII 多字节 slice 的 `positions` 索引正确）；(c) 逐格单独 `shape`（性能代价，测出 147×37 下的帧时间）。
4. 给出 1.4 的实现建议：选哪条、需要改哪些文件、性能数字（prepaint/paint 毫秒）、以及"如果 0.3.12 又漂了怎么发现"的回归测试（要能被 `cargo test` 抓住）。

## 验收

1. `backlog/docs/device/shaping-decision.md`：三条路线的实测数据 + 结论 + 1.4 落地清单
2. 逐列坐标日志留档（`backlog/docs/device/shaping-probe.log`）
3. 若结论需要改 gpui-ohos 或 herdr 补丁，给出 patch 草案（先不合并）
4. 一条能在 host 侧跑的回归测试（不依赖真机的部分）
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 三条路线在真机上实测逐列坐标，偏差 >1 物理像素即不合格
- [x] #2 shaping-decision.md 给出结论 + 1.4 落地清单（要改的文件与性能数字）
- [x] #3 逐列坐标日志留档，并有一条 host 侧可跑的回归测试
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
147 列实测结论：选路线 b（shape_line + with_cell_positions）。

- 真机 147 列 x 12 行度量矩阵（ascii 单 run / 3 格色块 / 全 CJK 宽字符 / 数字 / ASCII+CJK 混排 / 组合符 e+U+0301 / emoji / tab / 右对齐数字 / 类 herdr 高亮多 run / 字母 / 标尺），判据 |实测 pen x - (x0+col*cell_w)| <= 1 物理像素：
  - 基线（整行 shape_line 不对齐）：8/12 行超差，ascii +0.2808 px/列（147 列累计 +41），CJK -5.1944 px/列（累计 -374）；
  - 路线 a（gpui-ohos grid feature / layout_grid）：12/12 行 max_dev=0.00；
  - 路线 b（with_cell_positions）：12/12 行 max_dev=0.00；
  - 路线 c（逐格 shape）：12/12 行 max_dev=0.00，但满屏 35 行时 3478 个文本项、29.5 ms/帧。
- 帧耗时（147x35，矩阵内容）：a 6.06 ms、b 6.45 ms、c 7.71 ms、基线 3.83 ms（cached）。
- 选 b 的理由：精度与 a 同等，增量最小（herdr 树内已有补丁 + 三处调用点已成形），不引入对平台 FontCatalog/PlatformServices 的耦合，成本与 a 同量级。a 作为逃生口保留（若 fork 维护不下去）。
- 平台限制：ShapedLine 无公共构造（layout_grid 只能逐 glyph 走 Window::paint_glyph）；grid.rs:180 的 is_emoji 真机恒 false（emoji_flags=0）；paint_emoji_with_color 仅存在于 herdr fork；CJK advance 28.80 dev < 2x17 格（bearing 问题，非漂移）；147x37 在本分辨率不可达（测到 147x35，合成器高度上限约 896 logical）。
- 1.4 落地：新增 herdr-app/src/text/cell_positions.rs（从 probe/shaping 搬纯函数）、terminal.rs:2061/3722/3775 接 with_cell_positions + 每格 byte->x 表、cell 模型补 combining 槽、HERDR_TERM_COLPOS 调试开关、用本次 colpos 作黄金数据。
- 回归测试：probe/shaping（herdr-shaping，零依赖）7 个用例全绿，覆盖 monospace 无漂移、-0.48/列 漂移必须判 fail、多字节 byte 索引、组合符同簇同步、宽字符续格去重、首条目前夹取、跨 run cluster 状态。
- 探针改动：probe/src/vt.rs（combining 槽、tab 8 列停靠、12 行矩阵、load_matrix 只写 min(MATRIX_ROWS,rows) 行以避开满屏滚动）、probe/src/lib.rs（4 种 TextMode、逐 glyph 绘制 Op::Glyph、colpos/colerr/colrow 上报、t 自校正到 147x37、m 矩阵、f force_full、p 上报）、probe/shaping 新 crate。
- 证据：backlog/docs/device/shaping-decision.md 与 shaping-probe.log（413 行逐列坐标 + 49 条 colerr + 帧耗时原始行）。gpui-ohos 未改动（git status 干净）。
<!-- SECTION:NOTES:END -->
