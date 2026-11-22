---
id: TASK-1.5
title: 移植 spaces/tabs/panes 与 command UI
status: In Progress
assignee: []
created_date: '2026-11-19T03:38:00Z'
updated_date: '2026-11-22T16:31:00Z'
labels:
  - ohos
  - gpui
  - herdr-app
dependencies: []
parent_task_id: TASK-1
priority: high
type: task
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
复用 herdr-app model、layout tree 和 command/action 系统，建立鸿蒙 PC 的 machine、space、tab、split、focus、菜单和快捷键交互。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 支持多 machine、多个 tab 和左右/上下 split
- [ ] #2 关闭窗口或 Ability 重建不会错误销毁远端 terminal
- [ ] #3 业务 Rust 代码与 upstream 保持可同步
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 参考文档（开工先读，索引见 backlog/docs/README.md）

- 渲染能力边界（无离屏层/无混合模式/只有组级 opacity；popover 未判定；open_window 会抢输入焦点）：backlog/docs/device/render-capability.md
- 滚轮/触摸板/IME/注入能力：backlog/docs/device/input-matrix.md 第 8、9 节
- 输入链路原始数据：backlog/docs/device/b4-notes.md
- 产品层功能清单：backlog/docs/blackbox-1.1.md

## 设计稿与子任务（2026-11-22 夜间产出）

设计稿：`backlog/docs/device/1.5-ohos-adaptation-design.md`（317 行，planner `del_mwqmdvsr_sprl` 写，编排者复核）。

**一句话结论**：外壳（spaces/tabs/panes/侧栏/命令面板）在鸿蒙上能跑，**当前唯一系统性阻塞是"设备上不产生 `MouseMove`"** —— `vendor/gpui-ohos/src/ohos/window.rs:3286-3297` 的 XComponent 分支会派发，但 `:3310-3345` 的 ArkUI `onMouse` 分支只做按键对账、**永不派发 `MouseMove`**。后果：pane 头按钮（`defaults/mods/pane/main.js:87-91`）、pane grip（`src/window/pane_drag.rs:54-55`）、指针形状、声明式 `hover()` 全部不可达。这与 `TASK-1.4.12` 的取证结论一致（两份独立结论互相印证）。

已建子任务 `1.5.1`–`1.5.17`（`-p 1.5`），每个都带：改动面（file:line）/ 真机验收命令（design §3.2 的 S1–S9 片段库）/ 依赖。要点：
- `1.5.2` 修 ArkUI 派发（方案 A，需导 patch 并同步 clone）；`1.5.3` 是方案 B 退路（capabilities 门控 + 常显）。
- `1.5.5`–`1.5.8`、`1.5.10`、`1.5.11`、`1.5.13`–`1.5.15` 基本是**只取证**（不改代码），可以直接用 hdc 注入跑完。
- `1.5.16` 定外壳性能线 p95 ≤ 24.5 ms（= 1.4 基线 20.4 × 1.2）。
- `1.5.17` 补丁导出与 1.6 维护文档。
- 需要人工的项列在 design §4（真实右键/中键、真实触控板、软键盘中文、多窗口、悬停手感、拖窗手感）。

## 设计稿里两处需要注意的判断
- §2.8：`window().platform` 在鸿蒙上**上报 `"linux"`**（gpui-pre 的平台名映射未覆盖 ohos）⇒ 任何"按平台分支"的既有逻辑在设备上会走 Linux 分支，1.5 里要么改成能力标志、要么显式处理。
- §2.9：1.5 开工前要先清掉 1.4 期间的临时改动（取证日志/临时构建开关），否则结论不干净。
<!-- SECTION:NOTES:END -->

## Spec

<!-- SECTION:SPEC:BEGIN -->
客户端视图状态与远端 core 状态边界清晰，业务 Rust 代码保持可同步。
<!-- SECTION:SPEC:END -->

### 设备版：本地终端必须置灰（来自 TASK-1.4.8）

证据：`backlog/docs/device/1.4.8-local-shell.md`。结论：OHOS 应用能 exec `/bin/sh`，但拿不到 PTY（`openpty`/`/dev/ptmx` 全 `EACCES`），管道 shell 没有 tty（`can't find tty fd`），且沙箱内自带可执行文件 exec 也 `EACCES`。所以设备上不存在可用的本地终端。

统一文案：**Connect a remote machine to run terminals.**

要覆盖的 14 处（文件:行）：
1. `defaults/mods/spaces/main.js:399`、`:402` — 侧栏机器行「+」（`New space on this computer`）
2. `defaults/mods/new-menu/main.js:69` — `New space` 行
3. `defaults/mods/new-menu/main.js:60`（`Terminal` 行）、`:64-66`（agent 行） — `tab.new`，仅远端 space 可用
4. `defaults/mods/menu/main.js:73` — 菜单项 `space.new`
5. `defaults/frame/palette/main.js:36` — 命令面板 `space.new`
6. `defaults/frame/palette/main.js:24` — `tab.new`（仅远端 space 可用）
7. `defaults/frame/palette/main.js:30`、`:31` — `pane.split`
8. `defaults/keys.json:49`、`:50`、`:54`、`:55`；`defaults/keys.macos.json:18`、`:7`、`:22`、`:23` — 绑定保留，命中本地目标时拒绝并提示
9. `defaults/frame/welcome/main.js:322` — 欢迎页 `This computer / here` 行
10. `defaults/frame/settings/main.js:729` — 设置页 `This computer` 行（补一句说明）
11. `src/window.rs:2700`（`new_space`）、`:2710`、`:2731`、`:2777` — 加 `cfg!(ohos)` 守卫，别让 EACCES 冒到 `src/window.rs:2651`
12. `src/commands.rs:33` — `space` 命令文档（`--machine ''` 设备版不可用）
13. `defaults/AGENTS.md:576`（及 `:159`）、`src/SKILL.md:58` — 同步 agent 文案（`cargo test` 会校验覆盖）
14. 首次启动不要自动开本地 space（否则一进来就是报错页）

远程 space / SSH 到 Mac 的路径不动。
