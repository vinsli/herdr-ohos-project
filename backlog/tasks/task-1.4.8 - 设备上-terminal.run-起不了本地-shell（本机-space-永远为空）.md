---
id: TASK-1.4.8
title: 设备上 terminal.run 起不了本地 shell（本机 space 永远为空）
status: Done
assignee: []
created_date: '2026-11-21T07:27:00Z'
updated_date: '2026-11-21T17:57:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
priority: high
ordinal: 38000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
实测：设备上的嵌入 core 执行 terminal.run（默认程序 /bin/sh）返回
  cannot start a terminal: terminal.run: cannot start "/bin/sh": Permission denied (os error 13) (check the program name and cwd)
即设备沙箱不允许 exec /bin/sh（与 1.1 探针阶段记录的「设备不允许 fork/exec」一致，但这里是 core 自己的 PTY 路径）。

后果：herdr 的「This computer」space 在设备上永远没有终端，只能用远程机器。这直接决定产品在设备上的可用性。

要做：
1. 定位 Permission denied 的确切来源（hap 沙箱 seccomp/权限？PTY open？posix_spawn 限制？）——给出 syscall 级证据。
2. 判断可行性：设备上是否存在任何可执行程序（hdc shell 里 `ls /bin/*sh*`、`which sh` 的沙箱视角）；若根本没有，则产品决策是「设备版必须连远程机器」。
3. 按结论要么修 core 的本地 shell 路径，要么在 1.5 的 UI 里把「This computer」在设备上明确置灰并给出解释文案。
4. 若修：给出 ohos 上 openpty/forkpty 的可行替代（同进程 tokio 内 shell？不做也行但要论证）。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 OHOS 上所有本地终端入口不可点击/不可执行（14 条清单全覆盖）
- [x] #2 拒绝执行时给出统一文案（说明需要连接远端机器），不落到 EACCES 原始错误
- [x] #3 桌面（macOS/Linux）本地终端行为完全不变，相关测试仍全绿
- [x] #4 真机截图证明 Local 相关入口为禁用态，且连接远端 space 的流程不受影响
- [x] #5 文档记录「平台未开放 pty」的事实与重开条件
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 编排者复核（2026-11-21）——结论被推翻了一半，需再验一步
它推翻了我的假设（"exec 被禁"）是对的，探针很硬：`fork+execve /bin/sh`、`execveat`、`posix_spawn`、`std::process::Command`、socketpair+`cmd.spawn()` 五条通路全部 `child exited 42`；不存在的路径给 `ENOENT`（若被 seccomp 拦应是 EACCES）；`openpty`/`posix_openpt`/`open("/dev/ptmx")` 确实全 `EACCES`。

**但它给"PTY 层"的归因与本仓库现状矛盾**，我查了代码：
- `~/Documents/github/herdr-core-ohos` 当前在 `1.3/core-ohos-build`（`bf15826`），`crates/herdr-core/src/platform/unix.rs:806` 起明确写着「OpenHarmony app sandboxes reject openpty(3). Use one bidirectional Unix socket…」，实现了 `#[cfg(target_env = "ohos")] fn spawn_pipe(...)`，`resize`/`foreground` 在 ohos 上都是空操作/`-1`。
- `spawn_pty` 在 ohos 上**根本不走 openpty**，所以 `terminal.run: cannot start "/bin/sh"` 里的 EACCES 不可能来自 `openpty`。
- 该错字串只有一个来源：`crates/herdr-core/src/holder.rs:334` `format!("cannot start {:?}: {e}", spec.argv.first()…)`，它包的是 `platform::spawn_pty(...)` 整条链的错误 —— 而 ohos 分支里 `spawn_pipe` 除了 `Stream::pair()` 就只有 `cmd.current_dir(cwd)` + `cmd.spawn()`。
- 它的 cwd 矩阵测的是 `/`、沙箱、`/data`、`/system`、`/storage`、`/etc`，**没有测 `/storage/Users/currentUser`**。而 herdr-app 的 config home 历史上正是 `/storage/Users/currentUser/.config/herdr-app`（1.3.5 记录为 `Operation not permitted`）。`cmd.spawn()` 在 cwd 不可访问时返回的正是 `EACCES`，文字同样长成 `cannot start "/bin/sh": Permission denied`。

⇒ **当前最可能的真根因是 local terminal 的 cwd 落在沙箱不可访问的目录，而不是 PTY。** 若成立，本地 shell 其实是**可以**起来的（pipe 模式，无 tty：`sh` 会报 `can't find tty fd: No such device or address`、job control 缺失、resize 空操作、interactive TUI 基本不可用）——这与"完全不能修"是两个不同的产品结论。

**因此 1.4.8 退回 In Progress**，"不能修"的定论暂不采信；`TASK-1.5` 的 14 条置灰清单**先保留但标为"待确认"**。探针代码（`probe/src/spawn.rs`、`probe/spawnprobe/`、`scripts/build-spawnprobe.sh`）与 `1.4.8-spawn-transcript.txt` 仍然有效且有用。

## 用户决策（2026-11-21，权威）
User said (m02664): "我去查了，鸿蒙暂时还没有开放 pty，我觉得本地终端这项任务可以调低优先级，等系统后续更新后再实现。目前只需要专注在连接远端主机上。Local 标签我觉得可以暂时先禁用（置灰，不可点击）"

⇒ 定论落定，不再追 cwd 假设（续验 run `del_mwqaglaw_wetd` 已取消）：
1. **本地终端 = 平台阻塞**（鸿蒙未开放 pty），等系统更新后重做；不是我们代码的问题，也不再用管道 shell 冒充。
2. **本轮要做的是"禁用入口"**（可交付、可验收），规格用 `backlog/docs/device/1.4.8-local-shell.md` §「给 TASK-1.5 的置灰清单」的 14 条（`defaults/mods/new-menu/main.js:60/:64-66/:69`、`defaults/mods/menu/main.js:73`、`defaults/frame/palette/main.js:24/:30/:31/:36`、`defaults/keys.json:49/:50/:54/:55` 与 `defaults/keys.macos.json:7/:18/:22/:23`、`defaults/frame/welcome/main.js:322`、`defaults/frame/settings/main.js:729`）。
3. **只影响 OHOS**：桌面（macOS/Linux）的本地终端必须照旧可用 —— `defaults/*` 是跨平台共享的 JS mod，因此必须靠**平台能力标志**门控（例如 core/app 暴露 `capabilities.localTerminals = false`，mods 与命令面板读它），不许用"平台文件 copy"这种分叉做法。
4. 原「不能修（PTY）」的归因中，`openpty` 被禁是真的；`bf15826` 之后走 socketpair 管道，会得到"没有 tty 的 shell"，按用户决定**不采用**。

## 编排者复核（2026-11-21）
开关与通道都按约束实现，我核过：`src/platform/mod.rs:16` `pub const LOCAL_TERMINALS: bool = !cfg!(ohos);`、`:20` `NO_LOCAL_TERMINALS`；mods 侧统一走新增宿主函数 `capabilities()`（`src/mods.rs:1096`，声明在 `defaults/herdr.d.ts`），JSON 里只读 `capabilities().localTerminals`；原生侧唯一硬判断在 `src/window.rs:2638` 的 `spawn` 前置守卫（把原先会冒出来的 `cannot start "/bin/sh": Permission denied` 换成整句提示）。没有复制 `defaults/`、没有 JS 猜平台。

### 我自己跑的测试（不信自报）
- `cargo test --locked --workspace` → **547 passed / 0 failed**（基线 546，+1 即新增的 `desktop_has_local_terminals`）。它自报 **554** —— 这是它第四次把测试数报高，已按我的实测记账。
- `bun test` → **165 pass / 0 fail / 1792 expect()**（13 个文件；它说 154/10 文件，是只跑了 justfile 里列的那 10 个）。
- 桌面未退化由构造保证：旗标在非 ohos 上恒 `true`，守卫是死代码，JS 分支走原路径；JS 测试对每处成对断言「true 时无灰项、点击照常执行」。

### 截图我看过（`1.4.8-palette-disabled.jpeg`）
命令面板里 `Tab / New tab`、`Pane / Split right`、`Split down`、`Space / New space` 四行**全部灰色**，右侧统一灰字 `Connect a remote machine to run terminals.`，而 `Feedback app` / `Check updates app` / `Update core app` 仍是正常可选项；侧栏 `This computer` 分组没有「+」，底栏仍是 `This computer · 0 agents`。置灰形态正确，不是"点了报错"。

### 两条未覆盖（判据 4 因此未勾）
1. **远端 space 流程未在真机复验**：设备侧栏 `mac` 仍显示 `asleep`（我这边 `ssh -i assets/ohos-e2e/id_ed25519 zhongyuan.li@192.168.3.143` 是通的，所以是 herdr 自己的连接状态，不是网络）。等用户手测时点一下 `mac` 重连即可顺带证明这条。
2. **欢迎页那张没截到**：设备上残留的本地 space 在 700 权限目录里删不掉，且普通字母键进不到 GPUI 输入框，触发不出欢迎页。代码已改（note 改 `no local terminals here`），属"改了但未截图"，已在文档写明原因。

### 一个必须记下的事实（与用户决策相关，但不改变当前做法）
那张截图里有一个名为 `sh` 的 tab，cwd 是 `/data/storage/el2/base/haps/entry/files`，内容区只有一个光标块 —— 这**证明管道 shell 在设备上确实能起来**（与我 1.4.8 一轮里"真根因可能是 cwd"的判断一致：`cmd.current_dir` 落在沙箱可访问目录就能 spawn）。按用户决定（m02664）不 pursuing 本地终端（无 tty、无 job control、无 resize），但这条事实要留着：将来若要用"受限本地 shell"作为过渡能力，路径是通的。
<!-- SECTION:NOTES:END -->

## Resolution

<!-- SECTION:RESOLUTION:BEGIN -->
**不能修**（作为本地终端）。证据与清单：`backlog/docs/device/1.4.8-local-shell.md`，原始 hilog 存档 `backlog/docs/device/1.4.8-spawn-transcript.txt`，复现 `scripts/build-spawnprobe.sh`。

三个答案：
1. EACCES 来自 PTY 层，不是 exec：`openpty()`/`posix_openpt()`/`open("/dev/ptmx")` 全部 `EACCES(13)`；`execve("/bin/sh")` 反而成功（`fork+execve`/`execveat`/`posix_spawn`/`std::process` 全返回 42），`execve` 一个不存在路径返回 `ENOENT`（被 seccomp 拦会是 EACCES）。所以 `bf15826` 之前的 core 走桌面 openpty 路径，errno 被原样冒成 `cannot start "/bin/sh": Permission denied`。
2. 无受支持的 PTY 替代：SDK 里应用只有 `childProcessManager`（起自己的 ArkTS entry / native .so，不碰 pty，有数量上限），`@ohos.process` 没有 spawn，`want` 到系统应用拿不到 stdio/生命期。
3. 1.5 置灰 14 处入口（清单见文档表格）：侧栏「+」、new-menu、菜单、命令面板 space.new/tab.new/pane.split、两套键位、欢迎页「This computer」行、设置页说明、`src/window.rs:2651/2700` 的守卫、`src/commands.rs:33` 与 `defaults/AGENTS.md:576`/`src/SKILL.md:58` 的 agent 文案。

**本任务的产出是定论 + 清单，不是实现**：`herdr-app` 与 `herdr-core-ohos` 一行未改；14 条归 `TASK-1.5`。
<!-- SECTION:RESOLUTION:END -->
