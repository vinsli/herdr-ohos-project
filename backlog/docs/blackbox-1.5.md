# 黑盒验收 1.5：外壳（machine / space / tab / pane / 窗口）

对象：设备 `45N0225614000270`（2in1，DPR 1.8，181×67 格）上装的 `com.herdr.app`。
前置：1.4 的终端能力已经验过（见 `blackbox-1.4.md`），这份只验"外壳"——机器、space、tab、分屏、窗口、侧栏、命令面板。
总时长约 40–50 分钟。每段都能独立做，失败不影响后面。

## 0. 准备（3 分钟）

1. **开跑前先点一下终端区或标题栏**。鸿蒙窗口不聚焦时会静默吞掉键鼠（我在注入时踩过很多次）。
2. 确认底部状态栏有机器名（例如 `mac · 0 agents`）和 `Ctrl+Shift+P commands`。
3. 造一份"能看出内容差异"的素材，在终端里粘：
   ```sh
   for i in $(seq 1 200); do echo "line-$i"; done
   ```
4. 记下三件东西：分屏前 `stty size` 的输出、当前窗口大致尺寸、侧栏有几个 space。
5. 失败取证三件套（任一段都能用）：
   ```sh
   hdc shell "snapshot_display -f /data/local/tmp/x.jpeg" && hdc file recv /data/local/tmp/x.jpeg /tmp/x.jpeg
   hdc shell "hilog -r"            # 先清
   hdc shell "hilog -x" > /tmp/dump.log   # 事后一次性 dump（别后台流式录）
   ```

## A. 机器与连接（5 分钟）

| # | 操作 | 期望 |
| --- | --- | --- |
| A1 | 看侧栏机器分组头 | 有 `mac`（或你自己的机器名）+ 状态圆点，展开还有 `This computer` |
| A2 | 点侧栏底部 `Add machine` | 弹 `Add a machine` 对话框；标题下写着 `From your ssh config`（导入过）或 `Your ssh config lists no hosts` |
| A3 | 点对话框里的 `Import files` | 弹系统「选择文件」；选 `文档` 里的 `config` + `id_ed25519` → 确定；对话框头部变成 `From your ssh config` 并列出主机 |
| A4 | 点某个主机右侧 `Add` | 变 `✔ Added`；若同名已存在会给出 core 的原话（例如 `that core is already added as mac (rename it: …)`） |
| A5 | 在 `Or type how ssh reaches it` 里打 `user@host:端口` | 输入框能正常输入（含数字与冒号），`Add` 变亮 |
| A6 | 打开 `Ctrl+,` → `Machines` 页 | 列出机器与状态，不再出现 `cannot run hc: Permission denied` |

**已知**：`This computer` 下面不会出现 `+`，也不能建本地 space —— 设备没有 PTY，这是产品决定（见 J 段）。

## B. space 全链路（6 分钟）

| # | 操作 | 期望 |
| --- | --- | --- |
| B1 | `Ctrl+Shift+N` | 新建一个 space，出现在侧栏最上面并被选中；终端是干净的提示符 |
| B2 | 再按两次 | 三个 space，一次只有一个高亮 |
| B3 | `Alt-1` / `Alt-2` / `Alt-3` | 高亮在三个 space 之间跳动，终端内容跟着换 |
| B4 | `Ctrl+Shift+PageDown` / `PageUp` | 顺序切下一个/上一个 space |
| B5 | `Shift+F2` | space 进入改名状态，打字后 Enter 生效 |
| B6 | 按住某个 space 行上下拖 20–30 px | 顺序改变（不是仅仅被选中） |
| B7 | 在侧栏 space 上右键 | 期望出现浮层（关闭/改名等）；`Esc` 关掉 |

**已知**：关掉某台机器上**最后一个** space 后，机器分组和它的记录都还在（1.4.22 修好了），分组里显示"这里还没有 space"的入口。

## C. tab 全链路（6 分钟）

| # | 操作 | 期望 |
| --- | --- | --- |
| C1 | `Ctrl+Shift+T` | 新 tab，标题是 shell 名，焦点在新 tab |
| C2 | 在第二个 tab 里 `echo TAB-2` | 内容只在第二个 tab 可见 |
| C3 | `Ctrl-1` / `Ctrl-2` | 两个 tab 间切换，内容各自独立 |
| C4 | `Ctrl+Tab` / `Ctrl+Shift+Tab` | 下一个/上一个 tab |
| C5 | 对 tab 标题按 `F2` | 出现输入框，打 `work` + Enter → 标题变 `work` |
| C6 | 拖一个 tab 到另一个 tab 右边 | 顺序改变 |
| C7 | 点 tab 上的 `×` | tab 关闭，**不弹任何错误提示**，焦点落到相邻 tab（1.4.30 修过） |
| C8 | 关到只剩一个 tab，再按 `Ctrl+Shift+W` | 整个 space 关闭（这是设计：最后一个 tab 关掉等于关 space） |
| C9 | tab 上右键 | 期望浮层；`Esc` 关闭 |

## D. pane：分屏 / 焦点 / zoom / 关闭 / 分隔条（10 分钟）

| # | 操作 | 期望 |
| --- | --- | --- |
| D1 | 记下 `stty size`（例如 `67 181`） | — |
| D2 | `Ctrl+Shift+O` | 左右分屏；两半各自一个提示符 |
| D3 | 两个 pane 里各跑 `stty size` | 两半列数相等（181 → 各 88）；**加起来比原来少 4–5 列是正常的**（分隔条 8 px + pane 内边距 + 两次取整，见 §14 of `1.5-shell-interactions.md`） |
| D4 | `Ctrl+Shift+E` | 在当前 pane 上再切一刀，变成上下分屏（行数减半，例如 67 → 各 31） |
| D5 | `Alt-H` / `Alt-L` / `Alt-J` / `Alt-K` | 焦点在 pane 之间移动；聚焦的 pane 边框/标题高亮 |
| D6 | `Alt-Shift-H/L/J/K` | 两个 pane 交换位置，内容跟着走 |
| D7 | `Ctrl+Shift+Z` 再按一次 | 当前 pane 铺满窗口（列数变回接近满宽），再按恢复 |
| D8 | `Ctrl+Shift+X` | 关掉当前 pane，焦点落到留下的那个，不报错 |
| D9 | 把鼠标放在两个 pane 之间的分隔线上，左右拖 | 两边列数同时变（PTY 侧 `stty size` 跟着变）；**抓取带只有约 6 个逻辑像素**，对准那条线 |
| D10 | 分屏状态下在两边各粘中文/emoji | 文字不越界、不被裁切 |

## E. 命令面板（4 分钟）

| # | 操作 | 期望 |
| --- | --- | --- |
| E1 | `Ctrl+Shift+P` | 面板弹出 |
| E2 | 打 `split` | 列表过滤到 `Split right` / `Split down` |
| E3 | Enter | 执行第一项（真的分屏） |
| E4 | 再开面板打 `space` / `tab` / `zoom` | 都能过滤到对应命令 |
| E5 | `Esc` | 面板关闭，不执行任何东西 |
| E6 | 打一个不存在的词 | 显示"没有匹配"，不崩 |

**已知**：面板里搜不到 `Add machine` —— 它是按钮动作，不是命令（桌面版一样）。

## F. 侧栏与布局（4 分钟）

| # | 操作 | 期望 |
| --- | --- | --- |
| F1 | `Ctrl+Shift+B` | 侧栏折叠成窄条（图标态），终端变宽（列数变大） |
| F2 | 再按一次 | 展开回默认宽度；终端变窄 |
| F3 | 拖侧栏右边缘 | 宽度可调；**窄于 160 px 会自动变成图标态** |
| F4 | `Ctrl+Shift+L` | 切换布局（如果有第二个布局） |
| F5 | `Ctrl+?` 或 `Ctrl+Shift+/` | 打开帮助，列出快捷键 |

## G. 窗口（5 分钟）

| # | 操作 | 期望 |
| --- | --- | --- |
| G1 | 拖标题栏 | 窗口跟着走 |
| G2 | 拖右下角 | 窗口变大/变小，终端列数行数跟着重排，不越界 |
| G3 | 点右上角 `□` | 最大化；再点还原 |
| G4 | 双击标题栏 | **不会最大化**（这是已知行为，不是缺陷） |
| G5 | 点 `×` 关窗口 | 窗口消失；**远端终端还在跑** |
| G6 | 从桌面图标重新打开 | 回来时 space/tab/分屏都还原，终端里之前跑的东西还在（scrollback 保留，见 J 段） |

G5 的硬验证（可选）：关窗前在远端 `ps -Ao pid,tty,comm | grep -c zsh`，开着时再数一次，两个数字应该差不多（我实测前后都是 43 个）。

## H. 悬停与指针（3 分钟）

| # | 操作 | 期望 |
| --- | --- | --- |
| H1 | 鼠标划过 pane 头部的四个按钮（左右分屏/上下分屏/zoom/关闭） | 按钮高亮，指针形状合理 |
| H2 | 划过侧栏的 space 行 / `Add machine` / tab 的 `+` | 该行变色（0.2 秒内） |
| H3 | 移到分隔线 | 指针变成左右（或上下）调整箭头 |
| H4 | 划过终端里的一个超链接（`echo` 一段带 OSC 8 的文字，或用 `ls --hyperlink` 的目录） | 出现下划线，指针变手型 |

## I. 性能体感（可选，2 分钟）

- 分屏下滚轮连续滑 20 档、切 space、拖分隔线 —— 不应有可感知的卡顿（实测 p95：滚轮 3.3 ms、分屏滚轮 4.2 ms、切 space 11.0 ms，预算 24.5 ms）。
- 逐键打字（中文/英文混合）不应掉字。

## J. 已知不算缺陷（别记成 bug）

1. **`This computer` 没有终端**：设备无 PTY，所有本地入口有意置灰，文案 `This computer starts no terminals here. Add a machine, then make the space on it.`
2. **分屏后两半列数相加比原来少 4–5**：分隔条 8 px + pane 内边距 + 两次向下取整（§14）。
3. **双击标题栏不最大化**：当前实现不支持，属产品选择。
4. **分隔条抓取带很窄（约 6 逻辑 px）**：设计如此，对准那条线即可。
5. **`F2` 是 `tab.rename`**：上游默认绑定，不是移植决定。
6. **命令面板里没有 `Add machine`**：它是侧栏/设置里的按钮动作。
7. **关掉一台机器的最后一个 space 不会删掉机器**：1.4.22 已修，机器组仍在。
8. **中文输入走系统输入法**：切到中文时 `ls` 会变拼音组字、`|` `~` 会变全角，这是系统输入法行为，所有应用一致。
9. **恢复的 scrollback 里链接会变成普通文字**：远端 core 的 replay 用 libghostty 的 VT 格式，而 libghostty 目前不给 VT 输出 OSC 8（`backlog/docs/device/1.4.17-osc8-restore.md`）。新输出的链接正常。
10. **滚轮一档 3 行、触控板攒够一行才跳**：设计如此；触控板方向固定按"自然滚动"处理。

## 结果表

| 段 | 通过? | 备注 / 截图 |
| --- | --- | --- |
| A 机器 | | |
| B space | | |
| C tab | | |
| D pane | | |
| E 面板 | | |
| F 侧栏 | | |
| G 窗口 | | |
| H 悬停 | | |
| I 性能 | | |

失败的记录方式：**哪一段 + 你按了什么 + 屏幕上本来应该看到什么**，附截图与 `/tmp/dump.log`。
