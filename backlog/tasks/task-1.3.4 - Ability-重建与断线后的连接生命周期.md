---
id: TASK-1.3.4
title: Ability 重建与断线后的连接生命周期
status: Done
assignee: []
created_date: '2026-11-21T03:35:00Z'
updated_date: '2026-11-21T05:58:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.3
priority: medium
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
目标（对应 TASK-1.3 AC3）：Ability 重建（切后台/系统回收/重建窗口）后能恢复连接，或给出可恢复错误提示；core 重启后能 reattach。

验收：真机操作序列（切后台、强制重建、kill core）+ hilog/截图证据；文档写清恢复判据。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 force-stop 后重启能恢复：残留 socket 被清掉并 Ready ≤1s
- [x] #2 socket 路径被目录占住时也能恢复（remove_dir_all + WARN，不再 EISDIR 卡死）
- [x] #3 serve 的三种退出（Ended / LockHeld / BindFailed）在日志里可区分，LockHeld 不触发重启
- [x] #4 Ready 后连续稳定 ≥30 秒（打 Ready has held for 30 s），期间无 restart
- [x] #5 连续多次 force-stop/start 幂等成功，ps 只有一个应用进程，无 panic
<!-- AC:END -->

## 编排者复核（2026-11-21 13:30）：不通过，恢复路径有真缺陷

我按 worker 同样的方式复跑，`aa force-stop` 后 `aa start`，得到：

```
[lifecycle] the core's serve loop returned
[lifecycle] Ready -> Reconnecting (attempt 0/3) (the core thread ended)
[lifecycle] the embedded core went away (restart #1); starting it again
[lifecycle] Reconnecting (attempt 0/3) -> Ready (the core answers)
[lifecycle] Ready: …/state/herdr-core/default/run/default.sock after 11 ms
[lifecycle] the core's serve loop returned                      ← 1.3s 后又死
[lifecycle] Ready -> Reconnecting (attempt 0/3) (the core thread ended)
[lifecycle] the embedded core went away (restart #2); starting it again
[lifecycle] cannot clear the leftover socket: …/run/default.sock: Is a directory (os error 21)
[lifecycle] … retrying in 300ms (attempt 1/3)
[lifecycle] cannot clear the leftover socket: … Is a directory (os error 21)
[lifecycle] … retrying in 1s (attempt 2/3)
```

两个缺陷：
1. **socket 路径变成了目录**，`remove_file` 报 `EISDIR`，恢复链卡死在 Reconnecting → 3 次后 Failed。代码里没人 `mkdir` 这个路径（`clear_stale_socket` 只 `remove_file`），需要先取证：`Paths::from_env()` 出来的 `paths.socket` 的 `symlink_metadata().file_type()` 是哪一类、父目录里都有什么、以及 `serve()` 里 `AsyncListener::bind` 到底返回了什么错误（现在 bind 失败与「lock 被占」都表现为 serve 静默返回 Ok）。
2. **serve 返回 Ok 被当作「core 死了」**。`server::serve()` 在 lock 被别人持有时 `return Ok(())`（`crates/herdr-core/src/server.rs:45-52`），supervisor 分不清「正常停」「lock 被占」「bind 失败」，于是每 1.4s 重启一次，把恢复次数耗尽。

修法方向：supervisor 要区分三种退出原因并在日志里写明；`clear_stale_socket` 遇到目录要能处理（`remove_dir_all` + WARN，带类型诊断）；恢复后要稳定存活 ≥30 秒才算 Ready。


## 编排者复验通过（2026-11-21 13:5x）

我按自己的脚本复跑，四条证据：

1. **目录占位缺陷已修**（这正是我上一轮报的 EISDIR）。我在 e2e 构建下把 `failure_ladder` 的 8 秒窗口卡住并 `force-stop`，新进程启动后打出：
   `socket probe after create_dirs: … default.sock is a directory (3440 bytes)` → `holds default.sock (directory)` → `cleared the directory sitting on the socket path … (with everything in it; unlink would be EISDIR)`，随后 `Starting -> Ready (the core answers)`。共出现两次（两次独立尝试）。
2. **残留 socket**（force-stop 后进程已死、socket 文件仍在）：`removed the leftover socket at … (nobody answered)` → `Ready after 12 ms`。
3. **三种退出可区分**：日志里能读到 `the core's serve loop returned (Ended)`、`Ready -> Reconnecting (attempt 0/3) (the core thread ended (Ended))`；`LockHeld` 与 `BindFailed` 各有独立文案。
4. **稳定性判据**：`Ready has held for 30 s: the core is stable`，35 秒窗口内无第二条 restart；连续两次 force-stop/start 均 Ready（12/13 ms）；`ps` 只有一个 `com.herdr.app` 进程。

桌面门禁（我跑）：`cargo test --workspace --no-fail-fast` = **535 passed / 0 failed / 3 ignored**；两种 ohos check 均 Finished。提交 `a64c7eb`（只动 `src/platform/ohos_lifecycle.rs`，+360/−43）。

遗留已记在 `backlog/docs/device/1.3-lifecycle.md`：`failure_ladder` 靠「路径是目录」制造失败的前提被这次修复削弱（现在目录活不过 100 ms），e2e 的失败路径用例需要换手法；`Ready` 之后系统级回收进程时 ArkTS 侧钩子是否被调用仍未验证（需 `AbilityStage`/`onSaveState`）。
