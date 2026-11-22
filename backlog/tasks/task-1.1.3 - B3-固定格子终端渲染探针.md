---
id: TASK-1.1.3
title: B3 固定格子终端渲染探针
status: Done
assignee: []
created_date: '2026-11-19T15:14:00Z'
updated_date: '2026-11-19T16:42:00Z'
labels:
  - ohos
  - gpui
  - device
dependencies:
  - TASK-1.1.2
parent_task_id: TASK-1.1
priority: high
type: spike
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
在最小 UI 里渲染 80x24 固定格子网格：等宽字体、ANSI 颜色、反显、光标、局部重绘、滚动。用与 herdr-app 同源的 ghostty-vt 产生屏幕内容（或等价的纯网格数据结构），检查 gpui-ohos 的 grid/font shaping 能否满足终端需求。判据不是好看，而是单元格对齐与颜色正确。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 80x24 网格在真机上单元格对齐、列宽一致，附截图
- [x] #2 ANSI 16 色 + 反显 + 光标位置正确
- [x] #3 滚动与局部重绘不产生可见撕裂或错位，附录屏或帧序列
- [x] #4 给出 gpui-ohos 文本/shaping 能力结论：可直接用、需要自绘 atlas、还是不满足
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
编排者复核（2026-11-20 00:41）：
- 工具汇报 exit 0；我核对了它没有自证的四个数据点，全部与 hilog 原始行一致：col=0/1/79/80 的 x_dev=154.00/175.00/1813.00/1834.00、frac 全 0.0000（相邻列恒 21 物理 px）；shaped80_dev=1641.60 vs expected80_dev=1680.00、drift_dev=-38.40（整行一次成形会 -0.48px/列累积，这是 herdr 现有『合并同色 run 再成形』策略在 OHOS 上会串位的硬证据）；layout_grid 实测 grid "0123…"=80 glyphs、width_dev=1680.00、expected_dev=1680.00、max_pos_err_dev=0.0000；55 条 frame 记录。
- 看 b3-grid-debug.jpeg：每格 1px 边框 + 每 10 列加重，ASCII 标尺行与加重列线对齐，行号 #0033→#0055 连续，反显/粗体/下划线/16 色/块光标都在；emoji 行只有底色、零墨迹（与结论一致，非伪造）。
- 上游 pristine：git -C ~/Documents/github/gpui-ohos status --porcelain 为空。
- 结论采纳『①可直接用』，附 3 个前置缺口：emoji 彩色分支坏、必须按格或 layout_grid 成形、宽字符居中。emoji 我倾向选修法 B（当 RenderImage 画，150-250 行，绕开坏掉的 RGBA 图集，且 herdr 已有 RenderImage 通路），不阻塞 1.2。
- 发现并修掉它脚本的一个缺陷：窗口/事件那组证据文件名写死 b2-*，导致 B3 的复跑把 b2 截图覆盖成网格界面（b2 已在我验收时看过并留证，但文件本身已失真）。已加 --plumbing-prefix（默认 probe），本次复跑产出 probe-*，b2/b3 文件不再被互相覆盖。
<!-- SECTION:NOTES:END -->
