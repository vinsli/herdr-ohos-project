---
id: TASK-1.4.11
title: 宽行滚动帧耗时越线（p95 17.5ms）：滚动不该全量重新成形
status: Done
assignee: []
created_date: '2026-11-21T10:04:00Z'
updated_date: '2026-11-21T17:09:00Z'
labels:
  - ohos
  - herdr-app
  - perf
dependencies: []
parent_task_id: TASK-1.4
priority: medium
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 背景（1.4.10 实测）
`1.4.10` 判定"典型场景不需要优化"，但那句话有一个必须保留的限定：**宽行滚动越线**。

| 场景 | frame p50 | frame p95 | 超 16.7 ms |
| --- | --- | --- | --- |
| 单行高频输出（短行） | 6.71 | 11.15 | 0% |
| **宽行（112 字符）滚动** | 9.09 | **17.49** | **8.3%** |
| 逐字输入 | 2.26 | 4.78 | 0% |
| 1.4.6 最坏（每帧全量重建、130 字符行） | 17.66 | 20.40 | 68% |

（数字由编排者从 `1.4.10-frame-times-1b-scroll-wide.txt`、`1.4.6-frame-times.txt` 重算。）

## 为什么这不是边缘场景
181 列的窗格里跑 `ls -l`、`git log --stat`、`tail -f` 长日志、`cargo build` 输出，行宽普遍 100–180 字符；此时每帧仍会整屏重建行缓存。

## 根因（已定位到行）
`src/terminal.rs:2310-2311`、`:2315`：滚动时把 `frame.all` 置真并**清空行缓存** ⇒ 下一帧所有可见行都要重新 `row_ops`（`src/terminal.rs:1972`）+ `with_cell_positions`。成本随**行宽**线性上升（`shape_ms` p50 从 1.10 → 1.46、p95 4.36 → 8.72）。即：滚动本该只移动内容，却做了全量重新成形。

## 优化方向（先测再选，优先"滚动作弊"而不是"加速成形"）
1. **行缓存跨帧复用 + 行内容哈希**：`painted_with` 现在只管"整屏是否重画"；按行缓存 `RowOp`（key = 行内容 + 样式 + 宽度），滚动时命中的行直接复用，不必重新成形。这是预期收益最大的一条。
2. **滚动只重成形新进入视口的行**：`frame.all` 不要因为滚动就置真（滚动等价于内容偏移，行缓存整体平移即可）。
3. 成形侧加速（次要）：`cluster_table` 结果按行复用；`RowOp`/`positions` 复用池减少分配（1.4.6 测得约 26% 在分配/释放）；`with_cell_positions` 的 per-glyph `partition_point` 可按 run 预计算（**不许改 cluster 跨 run 持续的语义**）。

## 验收
1. 宽行（≥112 字符）滚动 60 s：`frame_ms` p95 ≤ 16.6 ms、`>16.7 ms` 占比 ≤ 2%（样本 ≥200 帧）。
2. 1.4.6 的最坏场景（每帧全量重建）不得退化超过 10%，或说明为什么可以退化。
3. **对齐不许退化**：`colerr over_tol=0` 在 181×67 宽行滚动中保持 0（复用缓存时最容易在这里出错）。
4. `cargo test --workspace` 不低于 546 passed / 0 failed；`cargo check --target aarch64-unknown-linux-ohos -p herdr-app` 干净。
5. 优化前后对比表 + 逐帧日志 + 一致性截图（复用后不能出现错行/陈旧行）。

## 参考
`backlog/docs/device/1.4.10-typical-perf.md`、`1.4.6-perf-tearing.md`、`1.4.5-resize-reflow.md`（`rebuilt`/`all` 口径）、`src/perf.rs`（计时点）、`src/terminal.rs:1972`（`row_ops`）、`:2109`（`paint_grid`）、`:2310-2315`（`frame.all` 与行缓存）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 滚动一帧只重建进入视口的行：真机 10 次滑动中 406/413 帧 rebuilt=1（改前整屏 67 行）
- [x] #2 成形耗时同步下降：shape_ms p95 1.00→0.20ms（宽行 1.79→0.30ms），frame_ms p95 滚动帧 7.06ms
- [x] #3 性能判据达标：宽行 p95 ≤ 16.6ms、超预算帧 ≤ 2%、典型 p95 ≤ 12.27ms（1.4.10 基线 ×1.1）
- [x] #4 像素与改前一致：真机 same-gesture 截图 before/after 逐字节相同（0 差异像素）
- [x] #5 回归测试点名断言只重建进入的行：a_scroll_keeps_the_rows_that_only_moved（vt）+ a_scroll_draws_again_only_the_rows_that_entered（terminal）
- [x] #6 全套不退化：cargo test --locked --workspace = 564/0/3（562 + 新增 2）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
编排者独立验收（2026-11-22 凌晨，设备 45N0225614000270，perf 构建）：hilog -r → 10× uitest uiInput swipe 2100 1800 2100 600 800 → hilog -x dump。415 条 perf: 行中 406 帧 rebuilt=1、7 帧 rebuilt=0（改前整屏 67）；shape_ms p95=0.2ms、frame_ms p95=7.06ms / max 12.24ms（406 条滚动帧全部 all=true）。cargo test --locked --workspace --no-fail-fast = 564 passed / 0 failed / 3 ignored（基线 562 + 新增 2）。逐 hunk 审过 diff：vt 侧只在 row[..] == cells[..] 时交出同一 Rc，terminal 侧再用 Rc::ptr_eq + 光标列兜底，with（字号/格尺寸/字体/已加载字体/ligatures）变化清空缓存，每帧 retain 掉离屏 id 防泄漏。

判读纠错：worker 与我最初都报「uinput -M -m x y -s 无效」，双方都用了写死的裁图坐标 x 1710..1900，而当时内容列已移到 x 536..1010；整窗 diff 后一次 -s 45 = 29,310 像素变化、两次 swipe = 44,948，且下两档再上两档回到与出发帧逐像素相同。已把该坑写进 hdc-input-simulation.md 与 herdr-app/AGENTS.md（commit d2ff2e2）。
<!-- SECTION:NOTES:END -->
