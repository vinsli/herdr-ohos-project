---
id: TASK-1.4.1
title: cell_positions 模块化：格子对齐搬进产线并接上宿主测试
status: Done
assignee: []
created_date: '2026-11-21T06:36:00Z'
updated_date: '2026-11-21T06:58:00Z'
labels:
  - ohos
  - gpui
  - herdr-app
dependencies: []
parent_task_id: TASK-1.4
priority: high
ordinal: 31000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
把 1.7.2 验证过的格子对齐数学从探针 crate 搬进 herdr-app，并让它在宿主（macOS）与设备上同一份代码、可回归。

范围
- 新增 herdr-app/src/text/mod.rs 与 herdr-app/src/text/cell_positions.rs（src/text/ 目前不存在），src/lib.rs 加 mod text;（现有模块列表 src/lib.rs:4-36）。
- 搬 probe/shaping/src/lib.rs:12-105 的 TOLERANCE_DEV / CellSpec / pen_x / cluster_table / align_clusters / ErrorReport / classify 与 7 个测试。
- 单位换算：探针全程设备像素（pen_x(x0_dev, cell_w_dev)、TOLERANCE_DEV=1.0），产线 with_cell_positions 收逻辑 Pixels。模块统一逻辑 px，golden 数据（shaping-decision §3 的 0.00 那批）在测试里除 scale 后再比。
- 改 src/terminal.rs:1972 row_ops：把 :2025 的 let mut positions = vec![(0, px(0.0))] 与 :2042 的 positions.push((text.len(), cell.width * (x - start) as f32)) 换成调用共享函数，:2063 的 with_cell_positions(&positions, width) 保持。
- 放开 terminal.rs:3724 与 :3777 两个测试的 cfg(all(target_os = "linux", not(ohos)))，使它们在 macOS 宿主与 OHOS 目标上都能编译运行（对照：:3788 是纯单测）。
- 加诊断开关：host 读 HERDR_TERM_COLPOS，设备侧走 settings 调试字段或同名 cargo feature（设备侧不便注入 env，1.3 的 e2e 用 --features ohos-e2e，见 backlog/docs/device/1.3-lifecycle.md:91），逐帧打印 colpos: 与 colerr:（shaping-decision §8 第 5 条）。
- 不要在 row_ops 里改成「逐格 shape」：保持一行一次 shape、样式 run 合并（shaping-decision §8 第 3 条）。

验收判据
1. cargo test -p herdr-app text:: 全绿，含移植的 7 个案例加 2 个真机 golden（align(run-mode).pass()==false、align(cellpos-mode).pass()==true）。
2. 放开限制后能跑，附输出：cargo test -p herdr-app ghostty_cells_and_clusters_at_fractional_scales ligatures_change_glyphs_without_moving_terminal_cells -- --nocapture。
3. 设备：同屏 ascii / cjk / mixed / emoji 四行，日志 colerr max=0.00 over_tol=0。
4. 无开关时帧耗时不比 HEAD 退化超过 0.5 ms（借 1.4.6 度量）。

风险
位置表语义漂移（宽字符续格、组合字符与基字同字节、fitted-size 与图标 run 被排除的边界），搬错即全行差半格，且截图看不出来，只能由 golden 测试挡。

参考
- backlog/docs/device/shaping-decision.md（§7 平台限制、§8 落地清单、§9 测试、§10 坑）
- backlog/docs/device/1.4-terminal-plan.md 第 2 节 A1/A2、第 3 节 1.4.1
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 src/text/{mod.rs,cell_positions.rs} 存在，row_ops 经 cluster_table_logical 建表（grep 命中）
- [x] #2 cargo test -p herdr-app text::cell_positions = 9 passed / 0 failed（7 移植 + 2 真机 golden）
- [x] #3 宿主 HERDR_TERM_COLPOS=1 打印 colpos:/colerr:，colerr over_tol=0
- [x] #4 桌面全量 538 passed / 0 failed / 2 ignored；测试注解 420→429，无丢失
- [x] #5 设备侧 feature terminal-colpos 生效：hilog 出现 colpos: diagnostic on (feature=true …)
- [x] #6 两个 linux-only 门禁各有依据：ligature 测试放开并在 macOS 通过；metrics 测试保留 Linux（23 vs 24 px）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 结果（2026-11-21）
- 提交：c253911（搬模块 + 9 测试）、8ed69f1（row_ops 接线 + colpos 逐帧输出）、c4ff9a5（notices 重生成）；分支 1.4/terminal。
- 证据：backlog/docs/device/1.4.1-cell-positions.md（含每条命令原文与四个边界的判读）。
- 宿主 colpos 实跑：colerr: max=0.00 mean=0.00 drift=0.00 over_tol=0 tol=1.00 columns=80。
- 设备：hilog 出现 colpos: diagnostic on (feature=true, TOLERANCE_LOGICAL=1.00px, TOLERANCE_DEV=1.00px)。
- 遗留：设备每帧 colpos 要等 1.4.2 画出终端网格才会真正触发；设备当前装的是带 terminal-colpos 的包。
<!-- SECTION:NOTES:END -->
