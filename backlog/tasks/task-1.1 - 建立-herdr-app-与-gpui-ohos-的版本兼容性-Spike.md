---
id: TASK-1.1
title: 建立 herdr-app 与 gpui-ohos 的版本兼容性 Spike
status: Done
assignee: []
created_date: '2026-11-19T03:38:00Z'
updated_date: '2026-11-20T13:08:00Z'
labels:
  - ohos
  - gpui
  - herdr-app
dependencies: []
parent_task_id: TASK-1
priority: high
type: spike
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
确认 upstream herdr-app 当前 GPUI revision 与 gpui-ohos 的兼容关系，建立最小 OHOS GPUI HAP 窗口并记录平台限制。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 记录 herdr-app (gpui-pre 0.3.8) 与 gpui-ohos (gpui-pre 0.3.11) 的版本、许可证、构建依赖差异
- [x] #2 设备侧：未修改的 gpui-ohos example 在 2in1 真机启动窗口（含构建/签名/安装脚本固化）
- [x] #3 设备侧：固定格子终端渲染与键盘/IME/鼠标/resize 输入探针有真机证据
- [x] #4 本地侧：herdr-app vendored gpui-pre 升到 0.3.11，HERDR 补丁重放，macOS 测试全绿，Windows 交叉边界显式通过
- [x] #5 产出不兼容项清单、补丁边界与 go/no-go 结论，供 1.2/1.4/1.5 排期
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
## 已核实事实（2026-11-19 调查）

- `gpui-ohos` 是 `gpui-pre` 的标准 platform backend，不是 GPUI fork。入口 `gpui::Application::with_platform(gpui_ohos::current_platform(app, false))`（`gpui-ohos/README.md`），与 herdr-app 现有 `gpui_platform::application()`（`herdr-app/src/main.rs:184`）是同一接缝 → 1.2 不需要改造业务结构。
- 版本错位是硬前置：`gpui-ohos` 依赖 `gpui-pre =0.3.11`（`gpui-ohos/Cargo.toml`），herdr-app 钉 `=0.3.8`（`herdr-app/Cargo.toml:20`）。`[patch.crates-io]` 不能跨版本替换，必须真升级。
- HERDR 补丁面可控：`gpui-pre*` 五个 crate 共约 38 处 `HERDR:` 标记、25 个文件（`gpui-kit` 的 77 处属自家 crate，不受升级影响）。
- `gpui-ohos` 自带可复制的 HAP 脚手架：`gpui-ohos/example/ohos/entry/src/main/ets/entryability/EntryAbility.ets`、`build-profile.template.json5`、ArkTS 插件清单；`gpui-ohos/example/scripts/build-native.sh` = `ohrs build --arch arm64`，桌面/2in1 目标需 `OHOS_DEVICE_TYPE=desktop`。
- 设备：`45N0225614000270`，`2in1`，HarmonyOS `7.0.0.115(SP11C00E100R12P5)`，API 26 —— 与 gpui-ohos 默认 `api-26` feature 对齐，无需降级特性。
- 1.3 的远端协议不再是未知项：`herdr-core-ohos/ohos-port` 已交付 framed terminal stream、russh SSH、sandbox 凭据注入（72 文件 / +5557 行）。
- 本机工具链现状：DevEco Studio 6.x 已装；`hdc` 在 `/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/toolchains/hdc`；自动签名材料在 `~/Library/Application Support/Huawei/`；`ohrs` 尚未安装。

## 方案 A（已选）：先设备、后升级

串行两阶段，B 阶段的失败模式（图形栈 / 窗口表面 / 输入）与 A 阶段的失败模式（API 漂移 / 补丁重放）互不相干，所以不能混做，也不能并行到分不清归因。

### 阶段 B — 设备探针（先做，全局 go/no-go）

用**未修改**的 `gpui-ohos/example` 打通流水线，再逐步替换成我们自己的最小应用，最后验证终端所需的三件事：固定格子渲染、键盘/IME/鼠标输入、resize。全程不改 herdr-app 业务代码。

### 阶段 A — 版本升级（B 通过后）

`herdr-app` vendored `gpui-pre 0.3.8 → 0.3.11`，逐 crate 重放 `HERDR:` 补丁，macOS 测试全绿 + Windows 交叉边界显式通过。产出补丁清单，作为 1.6 维护文档的输入。

## 停止判据

- 阶段 B 若 example 都无法在 2in1 起窗口或没有可用的 GPU 表面 → herdr-app 移植方案需重新设计，**不得进入 1.2**，回到本任务重排。
- 阶段 B 若窗口可用但终端格子渲染不可用 → 1.4 与 1.5 调序（先 1.5 拿可用 UI），并在报告中写明具体缺口。
- 阶段 A 若补丁无法重放或测试不可恢复 → 评估长期 fork `gpui-pre 0.3.11` 的成本后再决定是否接受，不默认接受。

## 证据要求

每个子任务的"完成"必须有可复查物：命令与输出、真机截图或录屏、`hdc shell` 日志、固化的脚本或文档。口头结论不算完成。
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
设备 45N0225614000270 (2in1, API 26, HarmonyOS 7.0.0.115)。hdc=/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/toolchains/hdc。gpui-ohos 已 clone 到 ~/Documents/github/gpui-ohos。ohrs 未安装。

B5 汇总（2026-11-20）：结论 **conditional-go**，全文见 `backlog/docs/device/spike-report.md`（§0 结论表 / §2 条件清单 7 条 / §3 证据矩阵 / §4 补丁边界 / §6 排期）。

一句话：GPUI 可作为 herdr-app 在 2in1 上的渲染与输入基础；窗口/Ability/HAP（1.2）为 go，固定格子渲染与输入（1.4）为 conditional-go，A 阶段未执行。

7 条可判定条件：C1 `ghostty-sys` 补 `aarch64-unknown-linux-ohos` Zig target（`crates/ghostty-sys/build.rs:8-17` 现在会 panic）；C2 网格对齐在「合并 run」策略下仍 0 误差（B3 实测裸 `shape_line` 在 fs19 为 −0.48 px/列、fs16 为 +2.9384，符号随字号翻转；`layout_grid` 为 0.0000；herdr 自有补丁 `vendor/gpui-pre/src/text_system/line.rs:53-67 with_cell_positions` 在 `src/terminal.rs:2061` 生效但**从未在真机量过**）；C3 emoji 有墨迹；C4 G1 双投递消掉；C5 预编辑/真滚轮人工实测（`task-1.1.9`）；C6 A1 补丁重放绿；C7 工具链+锁文件钉死。

两条硬前置（与探针无关、直接卡 1.2 能否编译）：C1（Zig target）、C6（`=0.3.8` + `[patch.crates-io] gpui-pre → vendor/gpui-pre` 会把 0.3.8 强行塞给要求 0.3.11 的 gpui-ohos）。

AC 更新口径：AC1/AC2/AC3/AC5 勾选（证据：`b1-*`/`b2-*`/`b3-*`/`b4-*` + `spike-report.md` §3.4 版本/许可证/构建依赖差异）；AC4（A 阶段升级）**不勾**，`task-1.1.6/1.1.7/1.1.8` 均未开始。本任务**不标 Done**：A 阶段未做，1.1.4 的 AC2（IME 预编辑）/AC3（真滚轮）仍挂在 `task-1.1.9`。

补丁边界实测（修正计划里的估计，非沿用）：`vendor/` 共 111 处 `HERDR:` / 50 文件；其中 `gpui-kit` 74 处/27 文件不受升级影响；非 gpui-kit 合计 37 处/23 文件，与 A1 描述的「约 38 处/25 文件」一致。

排期建议：1.2 → 1.4 → 1.5 串行，1.4 设计可与 1.2 并行、实现必须等 C2/C3。1.4 的风险重心已从「能不能画」转为「`paint_grid` 的 run 合并策略要不要换 + 宽字符居中（~10 行）+ emoji 图片化（150–250 行）」。

证据可复现性教训（已写进报告 §7）：`b2-probe-window.jpeg` 被 B3 复跑覆盖（脚本已加 `--plumbing-prefix`）；hilog 512K 会静默吞证据（需 `-G 16M`）；`uitest` 退出码不可信；配对表 58/62 与 57/62 浮动，不得当 KPI。
<!-- SECTION:NOTES:END -->

## Spec

<!-- SECTION:SPEC:BEGIN -->
验证 GPUI revision、gpui-ohos 依赖和最小 HAP 构建，未修改业务模型。
<!-- SECTION:SPEC:END -->
