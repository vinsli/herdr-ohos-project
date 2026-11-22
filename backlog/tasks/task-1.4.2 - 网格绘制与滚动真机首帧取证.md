---
id: TASK-1.4.2
title: 网格绘制与滚动真机首帧取证
status: Done
assignee: []
created_date: '2026-11-21T06:36:00Z'
updated_date: '2026-11-21T07:27:00Z'
labels:
  - ohos
  - gpui
  - herdr-app
dependencies:
  - TASK-1.4.1
parent_task_id: TASK-1.4
priority: high
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
网格绘制与滚动在真机上的首帧取证。预期零代码改动，本单元产出判据与证据（截图 + 日志），若出现偏差再回来改。

范围
- paint_grid 的底色/前景/装饰/裁剪在 scale=1.8 分数缩放下是否对齐到设备像素：src/terminal.rs:2109 paint_grid，:2610-2616 的 canvas prepaint(grid_size) 与 paint 闭包，:2443 render。
- 滚动三条来源：滚轮（ScrollDelta::Lines，非 macOS 分支直接取 ±3，:1511）、触摸板（Pixels 先除格子再经 :1544 scroll_steps 累加取整）、scrollback（:1075 scroll_history）。
- alternate screen（vim/top 全屏）与普通屏切换。

验收判据
1. 截图：ls --color 加 seq 1 200 加中文/emoji 混排，147×35 满屏；判定 = 最后一行第 147 列有字、行间无 1px 亮缝、无半截行。
2. 远端 stty size（或 tput cols lines）报 35 147，与截图一致。
3. 滚轮一档 = 3 行：滚前把光标停在已知行，滚后截图比行号（人工一次性；uinput -M -s 不产生 ScrollEvent，见 input-matrix.md §8）。
4. 触摸板连续小幅滚动累加到整行才动，一屏内能滚回原点。
5. terminal.scroll 的 to=top/bottom 与 lines=N 三条路径结果与滚轮一致（可脚本化，替代滚轮验收）。
6. 输出溢出 1000 行后视口仍贴底；用户滚动后不再自动贴底。

风险
分数缩放加 snap_box 造成行间亮缝；painted 缓存键漏掉 scale 导致旋转/缩放后整屏错位；alternate screen 切回残影。

依赖
1.4.1（列位置未判死前，截图无法区分渲染错与坐标错）。

参考
- backlog/docs/device/input-matrix.md（G3 滚轮 vs 触摸板）
- backlog/docs/device/1.4-terminal-plan.md 第 3 节 1.4.2
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 满屏网格（按窗口真实尺寸 181×67）贴边，末行末列有字、无半行
- [x] #2 远端 stty size 报 67 181，与截图列数/行数一致
- [x] #3 行间无 1px 亮缝（无字区 2150 行像素均值恒为 26.0；3x 放大目视无亮线）
- [x] #4 terminal.scroll 三条路径等价（lines=-1000 等价 to=top、lines=+1000 等价 to=bottom），一档=3 行的等价验证成立
- [x] #5 溢出 1000 行后视口钉底；上滚后不再自动钉底（间隔 5s 三张截图相同）
- [x] #6 设备端 colerr: max=0.00 mean=0.00 drift=0.00 over_tol=0 tol=1.00 columns=11950（181 列满屏帧）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 结果（2026-11-21）
- 零代码改动（分支 `1.4/grid` 无 commit）。证据：`backlog/docs/device/1.4.2-grid-first-frame.md` + 10 张 `1.4.2-*.jpeg`。
- 终端上屏路径：本机 space 在设备上起不来（`terminal.run` 起 `/bin/sh` → `Permission denied (os error 13)`），只能用 `keys.json` 的对象绑定 `{"space.new":{"machine":"mac"}}` 建远程 space，再 dismiss Welcome（`shared.json` 的 `frame.welcomed:"skipped"`）+ `window.json` 最大化。
- 147×35 判据改为按窗口实际尺寸（本屏 181×67，DPR 1.8，格 15×33 设备 px）；建议计划书改以 `stty size` 为唯一真值来源。
- 顺手记：应用被 `memmgrservice` 杀掉一次，系统重启后 space/tab/远端内容原样回来（第 67 行仍贴底）→ 重启后网格重建也是对的。
- 未验项：判据 3（真滚轮一档 3 行）与判据 4（触控板累计）在设备上无法注入（`uinput -M -s` 与 `uitest uiInput click` 都到不了 gpui 视图），只做了等价验证，真人手测单独立项（1.4.7）。
- 配置副作用（设备态，非代码）：`keys.json` 已还原成出厂文件；`shared.json` 仍带 `frame.welcomed:"skipped"`、`window.json` 仍 `maximized`。
<!-- SECTION:NOTES:END -->
