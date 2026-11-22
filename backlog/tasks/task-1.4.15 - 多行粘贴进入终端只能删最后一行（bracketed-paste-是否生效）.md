---
id: TASK-1.4.15
title: 多行粘贴进入终端只能删最后一行（bracketed paste 是否生效）
status: Done
assignee: []
created_date: '2026-11-21T15:02:00Z'
updated_date: '2026-11-21T15:57:00Z'
labels:
  - ohos
  - herdr-app
  - terminal
dependencies: []
parent_task_id: TASK-1.4
priority: medium
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 现象（用户 2026-11-22 真机）
在设备上把多行文本粘进终端后，**只能删除最后一行**，前面的行删不掉。

## 两种可能（先定性再动手）
1. **远端没开 bracketed paste**：`herdr-app/src/vt.rs:1645 paste_bytes()` 只在 `self.mode(BRACKETED_PASTE)` 为真时才包 `ESC[200~`…`ESC[201~`，否则把 `\n` 全部换成 `\r` 逐行发 ⇒ 每行被 shell 立即执行，前面的行变成"已执行输出"，删不掉是正常终端行为。真实终端里 zsh/bash 默认开 bracketed paste，粘贴是**整块可编辑**。
2. **开了但没被跟踪**：`BRACKETED_PASTE` 是 ghostty 的模式位，经 `hc`/内嵌 core 的 framed 传输后是否仍被正确置位要实测（`printf '\e[?2004h'` 后读模式位）。

## 要做
1. 在设备终端里跑 `printf '\e[?2004h'; cat` 观察；或用 `1.4.6` 的 `terminal-perf` 思路加一条诊断，把 `mode(BRACKETED_PASTE)` 打到 hilog。
2. 复现三组：单行粘贴、多行粘贴（以 `\n` 分隔）、从 Mac 复制带 `\r\n` 的文本粘贴。记录"是执行了还是停在缓冲区"。
3. 若属 2，修 `vt.rs` 的模式跟踪或 `paste_bytes` 的判定；若属 1，判断是远端 shell 配置问题（那就在文档里写清"多行粘贴 = 逐行执行，与真终端一致地依赖 bracketed paste"），必要时给 `terminal.paste` 加"逐行确认"策略（谨慎，别改默认行为）。

## 验收
三组场景在真机各一段录屏/截图 + `mode` 诊断值；文档 `backlog/docs/device/1.4.15-multiline-paste.md`。桌面 `cargo test --workspace` 不低于 556 passed。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 真机取证：远端 zsh pane 的 mode(2004) 为 true（含刚 attach 完），粘出的字节被 ESC[200~/ESC[201~ 包裹
- [x] #2 证伪 attach 丢模式：force-stop 重启后不按任何键直接粘，bracketed 仍为 true
- [x] #3 定位失败场景：本地 pipe shell（无 pty 的 sh）从不发 ?2004h，逐行执行属平台语义，已在文档说明
- [x] #4 替换自证测试：新增硬断言 pasting_wraps_only_when_the_terminal_asked_for_bracketed_paste（含未包裹时 \n→\r 的语义）
- [x] #5 证据落盘：backlog/docs/device/1.4.15-paste-wrapped.png（粘贴文字停在高亮块内、未执行）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 定性（2026-11-22，用户实测）
复制 `echo multi-line-1` / `echo multi-line-2` 两行粘进终端、**没按回车**，屏幕直接出现 `multi-line-1` / `multi-line-2` 两行输出 ⇒ **逐行执行了**，bracketed paste 没生效；因此"只能删最后一行"是终端语义（前面的行已成为已执行输出），不是删除功能坏了。

## 但我先排除了"我们自己的实现坏了"
在 macOS 上用临时单测验证（跑完已还原 `src/vt.rs`）：
```
mode after ?2004h = true
paste_bytes = "\u{1b}[200~a\nb\u{1b}[201~"
1 passed
```
⇒ `Vt::mode(BRACKETED_PASTE)`（`src/vt.rs:1432`，走 `ghostty_terminal_get(GHOSTTY_TERMINAL_DATA_MODE)`）与 `paste_bytes`（`:1645`）本身是**对的**：远端一发 `ESC[?2004h`，粘贴就会整块包裹。

顺带发现一个真问题：`src/terminal.rs:4953` 的 `ctrl_v_clipboard_text_follows_platform_paste_convention` 用 `vt.paste_bytes(...)` 自己算期望值，**是自证的**（非 Windows 分支根本不检查包裹），所以它给不了任何保障 —— 应替换为「`?2004h` 后 `paste_bytes("a\nb")` 必须等于 `\e[200~a\nb\e[201~`」这种硬断言。

## 下一步（待用户一条命令）
在出问题的那一个 tab 里跑：
```sh
echo $0 $TERM; printf '\e[?2004h'; echo turned-on
```
然后再粘那两行 `echo multi-line-*`：
- 若这次**停在输入行不执行** → 机制通了，问题是**远端 shell 没开 bracketed paste**（zsh 的 `zle_bracketed_paste` 被配置关掉，或那个 tab 跑的不是 zsh，例如之前本地管道 `sh`）；
- 若仍然逐行执行 → 我们的模式位在设备上没被置位，需要在 `paste()` 前把 `mode(2004)` 打进 hilog 做设备侧取证。

## 编排者自查（无需设备）：zsh 侧确实会开 bracketed paste
用 `pty.fork()` 起 `zsh -i`（`TERM=xterm-256color`、`COLORTERM=truecolor`、`TERM_PROGRAM=herdr`，与 `src/hc.rs:629` 给远端的环境一致），捕获到首屏输出即含 `\x1b[?2004h`，且执行命令后仍在；`echo $0 $TERM` 回 `zsh xterm-256color`。

⇒ 结论收窄为**"粘在哪个 tab"**：
- 远端 tab（`mac` / `zhongyuan.li`，真 zsh + pty）→ 有 `?2004h`，粘贴应整块可编辑；
- 本地 tab（`This computer` / `~`，1.3 的**管道 shell**，无 pty、无 ZLE）→ 永远不会有 `?2004h`，逐行执行是**平台限制**，不是缺陷。

⇒ 待用户确认粘贴发生在哪个 tab。若确认是在远端 tab 仍逐行执行，则需设备侧取证（在 `paste()` 前把 `mode(2004)` 与最近 200 字节流打 hilog）。

## 静态排查第二轮（用户确认粘在 `mac`/`zhongyuan.li` 远端 tab）
已逐个排除的前两层：
- **远端 shell 侧**：以 `pty.fork()` 起 `zsh -il`（`TERM=xterm-256color`、`COLORTERM=truecolor`、`TERM_PROGRAM=herdr`，与 `herdr-core/src/api/run.rs:236` 给终端注入的一致），首屏即含 `\x1b[?2004h`，`~/.zshrc`/`.zprofile` 里没有被关掉的痕迹；Mac 上真实存在的 holder 子进程（`herdr-core hold` → `/bin/zsh -l`）挂在 `ttys007` 上，确实是 pty。
- **herdr 侧解析与包裹**：把上面那次真实 zsh 会话的 768 字节流整体喂给 `Vt::new(181, 67)`，`mode(2004)` = **true**、`paste_bytes("a\nb")` = `\x1b[200~a\nb\x1b[201~`。⇒ 解析器、模式位、包裹逻辑都正确，`?2004h` 只要**到达** app 就会生效。

⇒ 剩下的唯一嫌疑：**`?2004h` 没有到达 app**，最可能是 **attach/replay 语义**——设备上的 herdr 每次启动是"重新 attach 到一个已在运行的远端终端"（1.3 的 holder 持久化），而 `?2004h` 是在更早的某个提示符画出来时发过的；若 attach 时只回放了屏幕内容（scrollback）而不回放终端模式，app 里 `mode(2004)` 就一直是 false，直到下一条命令重新画提示符。

### 两条互斥的验证（都不需要改代码）
1. **Enter 一次再粘**：在 `mac` tab 先按一次 `Enter`（让 zsh 重新画提示符 → 重发 `?2004h`），再粘两行 `echo multi-line-*`。若这次**整块不执行** → 证实 attach/replay 丢模式，修法归 herdr（attach 时回放模式快照，或在 `paste()` 前用一次 `DA`/`DECRQM` 查询）。
2. **刚启动就粘 vs 敲过命令再粘**：对比同一会话里"attach 后第一下就粘"与"先执行过一条命令再粘"。若后者正常，1 即成立。

### 若要设备侧取证（下一轮，需先等 1.4.14 让出设备）
在 `terminal.rs::paste()` 里临时加 `tracing::info!("[paste] bracketed={} len={} head={:?}", vt.mode(2004), text.len(), &bytes[..bytes.len().min(24)])`，重装后按 Ctrl+V，看 hilog 里 `bracketed=false/true` 与包裹与否。

## 真机取证（编排者亲自跑，2026-11-21 23:45–23:50）
临时在 `src/terminal.rs::paste()` 加一行 `tracing::info!("[paste] bracketed={} …")` 并重装 HAP（取证后已删除该行，只留 `vt::bracketed_paste()` 访问器 + 硬断言测试）。逐次记录：

| 时间 | 方法 | 结果 |
| --- | --- | --- |
| 23:45:40 | `~ .zsh` 之外的 `mail` tab，Ctrl+V | `[paste] bracketed=false` |
| 23:46:58 | force-stop + 启动后立刻粘（未按键） | `false`（当时前台是备忘录窗口，按键未必进 app） |
| 23:47:36 | 点 `~ .zsh` tab（zhongyuan.li 上的远端 zsh）后粘 | **`bracketed=true`** |
| 23:49:5x | 再次 force-stop → 启动 → 点 `~ .zsh` → **不按任何键直接粘** | **`bracketed=true`** ⇒ attach 时模式没丢 |
| 23:50:0x | 切到 `mail` tab，粘 → 按 Enter → 再粘 | `false` / `false`（Enter 确实进了 shell，屏幕出现空行） |

**结论：herdr 侧无缺陷。** 远端 zsh 的 pane 里 `mode(2004)` 恒为 true（含刚 attach 完），粘贴会被 `ESC[200~…ESC[201~` 包裹；那个 `mail` tab 的 vt 从头到尾 false —— 它不是远端 zsh：没有 PS1、`^C` 打出 `(Interrupt -- one more to kill letter)`、Enter 只换行不重画提示符，符合 **1.4.8 之前遗留的本地 pipe shell（无 pty 的 `sh`）**。`sh`/dash 从不发 `?2004h`，所以在它里面多行粘贴必然是逐行执行 —— 与平台一致，属**已知限制**，不是缺陷。

### 另一条实锤（顺手发现）
`vt.paste_bytes()` 在**未开启包裹**时会把 `\n` 换成 `\r`（`paste_bytes` 的既有语义），所以未包裹的多行粘贴是「每行一条命令」；这也解释了为什么第二次粘贴会接在上一行尾巴上（剪贴板文本末尾没有换行）。

### 已改代码
- `src/vt.rs` 新增 `pub fn bracketed_paste(&self) -> bool`（避免 `paste()` 里复制 `BRACKETED_PASTE` 常量）。
- 新增硬断言测试 `pasting_wraps_only_when_the_terminal_asked_for_bracketed_paste`：未开启 → `echo one\recho two`；`\x1b[?2004h` 后 → `\x1b[200~echo one\necho two\x1b[201~`；`\x1b[?2004l` 后回到 `\r` 版本。
- 提交 `paste: assert the bracketed wrapper on the vt, and expose the mode`。

### 遗留
1.4.8 只禁了"新建"本地终端；**升级前就存在的本地 `sh` tab 仍活着**（那个 `mail` tab 就是），建议在 1.5 里对既有本地 pane 也做提示/关闭。
<!-- SECTION:NOTES:END -->
