---
id: TASK-1.7
title: 移植前置 gate：清零正式移植前的五个阻塞项
status: Done
assignee: []
created_date: '2026-11-20T14:23:00Z'
updated_date: '2026-11-21T00:22:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1
priority: high
type: feature
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 目标

把 B1–B5 + A1–A3 暴露出的、**必须在正式移植（TASK-1.2 起）之前清零**的五个阻塞项收进一个 gate：做完这个 task，herdr-app 的移植前置准备即视为完成。

## 判据（为什么这五项"必须"）

1. 不解决它就不能叫终端（数据保真、主输入路径）
2. 不解决它无法判断可行性（可能是死路）
3. 不解决它 1.4 的渲染代码要重写

## 五个阻塞项

| # | 阻塞项 | backlog |
|---|---|---|
| 1 | 渲染能力对账：gpui-ohos 未实现的 API 是**静默 no-op**，必须把 herdr 用到的渲染面逐个在真机打勾 | 1.7.1 |
| 2 | 成形策略定案：合并同色 run 的 shape_line 有逐列漂移（fs19 −0.48px/列、fs16 符号翻正），决定用单元格栅格化还是 with_cell_positions | 1.7.2 |
| 3 | 设备侧网络 / SSH 加密后端边界：russh 的 crypto provider 能否编到 aarch64-unknown-linux-ohos，完全未验证 | 1.7.3 |
| 4 | 图像通路 `Window::paint_image` 静默无输出（kitty 图形与 emoji 图片化方案的基础） | 1.7.4 |
| 5 | 字形 fallback：星平面字符被替换成**错误的字**、彩色 emoji 无墨、VS15/16 无效 | 1.7.5 |
| 6 | IME：文本输入客户端常驻吞掉所有可打印键、候选框不贴光标 | 1.7.6 |

## 修改 gpui-ohos 的策略（本次 gate 首次需要改 platform）

前六个子任务（B1–B4）的硬约束是**不得修改** `~/Documents/github/gpui-ohos`，以证明上游 pristine 可用。本 gate 的 1.7.4/1.7.5/1.7.6 需要修平台缺陷，改为：

- 在 `~/Documents/github/gpui-ohos` 上开分支 `herdr/fixes`（master 保持 pristine、可随时 `git checkout master` 对照）；
- 每个修复导出成 `herdr-ohos-project/patches/gpui-ohos/NNNN-*.patch`，patch 说明里写清现象、根因、验证命令；
- 文档 `backlog/docs/upstream/gpui-ohos-fixes.md` 汇总：哪些是"必须上游修"、哪些"我们自己能绕"、各自能否提 PR。

## 证据要求

每个子任务完成时必须有：真机截图（`backlog/docs/device/`）、原始日志片段或命令输出、可重跑脚本、以及"修复前/后"对照。口头结论不算完成。

## 完成定义

五个阻塞项清零（三个修复项真机复测通过，两个判定项给出可执行结论），文档同步（`spike-report.md` 的 C1–C7 与本文档结论一致、`input-matrix.md`、`selftest`），并在 `TASK-1.1` 里写明 TASK-1.2 的开工条件。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 渲染能力三态对账表完成，每类 API 在真机归类为可用/静默失败/崩溃，探针可一条命令复跑
- [x] #2 成形策略定案并在真机上证明 0 漂移（含 CJK/组合字符/emoji），给出 1.4 落地清单
- [x] #3 设备侧网络与 SSH 加密后端边界确认，给出能/不能开工 1.2 的明确结论
- [x] #4 图像通路修复或判定为不可修，并给出 herdr 侧的替代方案
- [x] #5 字形不再显示错误字符（星平面/VS15/VS16 要么正确要么明确不显示）
- [x] #6 IME 不再吞掉可打印键，候选框贴光标，真机复测通过
- [x] #7 文档同步：spike-report C1-C7、input-matrix、gpui-ohos-fixes、TASK-1.2 开工条件
<!-- AC:END -->
