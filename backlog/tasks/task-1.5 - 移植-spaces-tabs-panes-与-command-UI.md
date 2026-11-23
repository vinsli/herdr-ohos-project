---
id: TASK-1.5
title: 移植 spaces/tabs/panes 与 command UI
status: Done
assignee: []
created_date: '2026-11-19T03:38:00Z'
updated_date: '2026-11-23T15:28:00Z'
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
- [x] #1 支持多 machine、多个 tab 和左右/上下 split
- [x] #2 关闭窗口或 Ability 重建不会错误销毁远端 terminal
- [x] #3 业务 Rust 代码与 upstream 保持可同步
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
全部子任务 Done（1.5.1–1.5.17）。父 AC 证据：①多 machine/多 tab/左右+上下分屏 —— mac 与 This computer 并存，Alt-1/2/3 切 space，左右分屏 88+88、上下分屏 31+31（Mac 侧 stty 读到成对的 ttys，如 ttys032/ttys052 都是 31 92）；②关窗/Ability 重建不销毁远端 —— force-stop 前后远端 /bin/zsh 恒为 43 个，最长一个已跑 1 天 12 小时；③业务代码可同步 —— 1.4/1.5 期间 src/ 下共 7 个文件 +378 行，除 src/platform/ohos*.rs 两个本来就是 ohos-only 的文件外，其余改动都在 cfg(ohos) 门控内（hc.rs 11 处、terminal.rs 10 处、mods.rs 6 处），window.rs 的 26 行是读 platform::LOCAL_TERMINALS 的平台无关守卫；vendor 侧仍靠 12 个补丁表达，门禁 all 13 gpui-ohos fixes present。

用户 2026-11-23 23:28 按 backlog/docs/blackbox-1.5.md 亲手跑完 9 段（机器/space/tab/分屏/面板/侧栏/窗口/悬停/性能），未发现问题。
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
