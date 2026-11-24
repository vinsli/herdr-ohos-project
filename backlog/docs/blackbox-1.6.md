# 1.6 黑盒验收流程（给用户，约 35 分钟）

这一轮验收的是**移植后整体是否像 herdr**：装得上、打得开、键鼠/输入法/剪贴板/resize 都对、
断线能回来、两台远端（Mac + Windows）都能用。不测内部实现，只测你眼睛能看到、手能摸到的行为。

设备 `45N0225614000270`（2in1，181×67 格）；构建 = `1.5/shell` @ `4bbbc83` 之后那版 HAP。

## 0. 准备（2 分钟）

```sh
HDC=/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/toolchains/hdc
$HDC shell "power-shell wakeup"
$HDC shell "power-shell timeout -o 7200000"       # 2 小时内不熄屏（防止测到一半黑屏）
$HDC shell "aa force-stop com.herdr.app; sleep 1; aa start -a EntryAbility -b com.herdr.app"
```

Windows 那台要经本机中转，先确认转发在（不在就在 Mac mini 上重开）：

```sh
lsof -nP -iTCP:2222 -sTCP:LISTEN                                   # 应该有 *:2222
ssh -f -N -L 0.0.0.0:2222:127.0.0.1:22 pc                          # 没有就重开
```

**通用取证三件套**（任何一段判不了都用它）：

```sh
$HDC shell "snapshot_display -f /data/local/tmp/x.jpeg"; $HDC file recv /data/local/tmp/x.jpeg /tmp/x.jpeg
$HDC shell "hilog -r"            # 清空缓冲，然后复现问题，再：
$HDC shell "hilog -x" > /tmp/dump.log
```

| 物品 | 期望 |
| --- | --- |
| 侧栏 | `Spaces` + `+`，两台机器（`192.168.3.143`、`mac`）各带绿点，`zhong` space 在 `192.168.3.143` 下 |
| 底栏 | `192.168.3.143`（或 `mac`）`· N agents`，右侧 `Ctrl+Shift+P commands` |

---

## A. 启动、布局与退出（4 分钟）

1. 上面那条 `aa force-stop` + `aa start` 之后**马上**看：窗口是否自己回到上次的大小与位置？
2. 数一下侧栏的 space、tab 条上的 tab、pane 的左右/上下分屏是否都还在。
3. 点窗格里的终端，输入 `whoami`，回车。

| 期望 | 失败时 |
| --- | --- |
| 冷启动到能打字 ≤ 1.5 s；布局（space/tab/分屏）与上次一样；终端里回显用户名 | 截图 + `hilog -x`，搜 `[lifecycle]` |

已知正常：刚起来的头几秒侧栏机器可能写 `connecting`，space 会晚一拍出现（远端连上就恢复）。

## B. 键盘与中文（6 分钟）

1. 终端里打 `echo ABC123`，回车 → 期望回显 `ABC123`（字母数字都不丢、不双写）。
2. 打 `echo 中文测试`，回车 → 期望输出 `中文测试`；输入法候选条在系统层，herdr 不自己弹。
3. 控制键：`Esc` 按一次（vim 里能退出插入态）、`Ctrl+C`（能中断 `sleep 100`）、`Ctrl+D`、`Tab`（能补全）、方向键（能走历史）。
4. 全屏 TUI：`vim` 里 `i` 打几行中文 → `Esc` → `:wq`；`top` 起一次再 `q` 退出。
5. 面板：`Ctrl+Shift+P` 打开，打 `abc123` → 期望**完整显示**（不是 `abc`）。`Esc` 关掉。

| 期望 | 失败时 |
| --- | --- |
| 每个字符一次；中文整串落进终端；控制键都到远端；面板里能打数字 | 截图 + `hilog -x`（搜 `WARN`） |

## C. 鼠标与触控板（5 分钟）

1. 单击终端里某个词 → 只出现光标（不应选词）。
2. 双击同一个词 → 选中整个词；三击 → 选中整行。
3. 在 `ls -la` 输出上按住拖过 3 行 → 选区高亮。
4. 滚轮一档：`seq 1 400` 之后向上拨一档 → 视图应该移动 **3 行**（不是 2、不是 6）。
5. 触控板两指滑动 → 攒够一行才跳、半屏能回原位；把系统「自然滚动」开/关各试一次，方向应一致（都是「手指带着内容走」）。
6. 鼠标移到 pane 头部的按钮、侧栏某一行、tab 条右侧 `+` → 0.2 s 内出现高亮。

| 期望 | 失败时 |
| --- | --- |
| 1/2/3 击 = 定位/词/行；滚轮 3 行；触控板不跳变；悬停有反馈 | 截图（裁到会变的那块）+ 说明你用的是鼠标还是触控板 |

## D. 复制粘贴（4 分钟）

1. 在终端里拖选几行（含中文和 emoji），`Ctrl+Shift+C`。
2. `Ctrl+Shift+F` 打开查找框，`Ctrl+V` 粘进去 → 多行都保留、显示 `N matches`。`Esc` 关掉。
3. 回到终端 `Ctrl+V` → 内容应被粘贴（设备上 `ctrl-v` 直接就是粘贴）。
4. 多行粘贴：复制两行 `echo m1` / `echo m2`，粘到远端 shell 提示符（**先别回车**）→ 两行都进输入行。

| 期望 | 失败时 |
| --- | --- |
| 复制内容逐字节一致；查找框保留多行；`Ctrl+V` 冷缓存也能粘 | 截图 + 记录你的操作顺序（先复制还是先切窗口） |

## E. resize 与 reflow（4 分钟）

1. 拖窗口右下角变小，再拖大 → 终端里的行数/列数跟着变（`stty size` 查一次，大小各查一次）。
2. `Ctrl+Shift+O` 左右分屏 → 两个 pane 各一个 shell；再 `Ctrl+Shift+E` 上下分屏。
3. `Ctrl+Shift+Z` 放大当前 pane，再按一次取消。
4. `Ctrl+Shift+B` 收起/展开侧栏 → 终端列数跟着重排。

| 期望 | 失败时 |
| --- | --- |
| 尺寸变化后终端不残留旧宽度的画面、不越界；分屏/zoom/侧栏都立刻重排 | 截图（变更前后各一张）+ `stty size` 两次输出 |

## F. 恢复场景（6 分钟，这一段是 1.6 的核心）

1. **切后台再回来**：把 another 应用（浏览器）切到前台，等 5 s，再切回 herdr → 终端内容与光标还在，能继续打字。
2. **断网重连**：关 Wi-Fi（设置里关，或 `hdc shell "svc wifi disable"`），等 15 s → 侧栏那台机器出现状态标签（`unreachable`/`asleep`）；开回 Wi-Fi，等 ≤ 30 s → 标签消失、点一下终端能敲字。
3. **应用重启**：`aa force-stop` + `aa start` → 布局与终端会话都回来（远端 shell 不重启，`ps` 里还是原来那个）。
4. **远端 core 重启**（可选，需要你允许）：在 Mac 上 `herdr-core kill` 之类的动作后，设备端应在 30 s 内自己恢复。

| 期望 | 失败时 |
| --- | --- |
| 每次都回到「能继续用」的状态，不需要重开 space | 截图（前后）+ `hilog -x`，搜 `[lifecycle]` 与机器状态 |

## G. 第二台远端：Windows（5 分钟）

1. 侧栏 `192.168.3.143` 下如果没有 space，点 `+ New space there` → 出现 `pwsh` pane。
2. 打 `dir`、`cd \`、`mode con` → 输出正常，中文不乱码。
3. `Ctrl+Shift+O` 分屏 → 新 pane 里 `mode con` 的 `Columns` 应比原来小一半左右。

| 期望 | 失败时 |
| --- | --- |
| `pwsh` 提示符 `PS C:\Users\zhong>`；命令有输出；分屏后列数变小 | 截图 + 检查中转 `lsof -nP -iTCP:2222 -sTCP:LISTEN` |

## H. 渲染与字体（3 分钟）

1. `echo 繁體 體說麼龍 日本語 한국어 你好 こんにちは` → 中日韩字形风格一致（不出现「一半像另一个字体」）。
2. emoji：`echo 🎉🚀😀` → 有颜色、不被裁掉半个。
3. 图片：在远端 `ls` 一个目录，若有图片用 herdr 的预览/`Files` 面板打开 → 图能显示（不是空白）。

| 期望 | 失败时 |
| --- | --- |
| CJK 同一字面；emoji 有颜色；图片有内容 | 截图（放大到能看到字形的程度） |

## I. 收尾（2 分钟）

1. 连敲 10 分钟乱操作（切 space、分屏、zoom、开关侧栏、打字）→ 不崩、不卡死。
2. `hdc shell "pidof com.herdr.app"` 前后两次一致（没重启）。
3. 崩过的话：`hdc file recv /data/log/faultlog/faultlogger ~/tmpfl` 取崩溃日志。

---

### I 段查出并已修的缺陷（2026-11-24）

| 现象 | 原因 | 处置 |
| --- | --- | --- |
| 点右上角 `Files` 报 `cannot run sh: Permission denied (os error 13)`；`Changes` 同样 | 面板经 `exec(…, { on })` 拼成 `hc exec` 行，设备上 `hc` 只答 `machine.*` | `hc exec` 改走 core 的 `machine.exec`（`src/hc.rs` 的 `exec_call`/`run_exec`）；重装后 Files 列出远端目录、Changes 在 git 仓库里列出改动与 diff |
| Settings → Alerts 点 `Play` 没有声音，也没有任何提示 | `src/sound.rs` 靠 spawn PATH 上的播放器；设备不能启动程序，失败只写一行 `warn` | 新增 `capabilities().sound`（设备为假），Alerts 两行改成 `no sound player here` + 一句说明；真播放列为 `TASK-1.6.5`（等上游带 `plugin-audio` 的版本） |

详见 [`device/1.6.5-files-changes-and-sound.md`](device/1.6.5-files-changes-and-sound.md)。

## 结果表（跑完填一下）

| 段 | 结论 | 备注 |
| --- | --- | --- |
| A 启动布局 | 通过（用户确认）｜冷启动 `aa start`→窗口聚焦 0.65 s；布局、两台机器、两个 space、分屏与滚动历史都在 | |
| B 键盘中文 | 通过（用户确认）｜ASCII 不丢不双写、中文整串、Tab/Esc/方向/Ctrl-C/Ctrl-D 到远端、vim 中文写读、top、面板打数字 | |
| C 鼠标触控板 | 通过（用户确认）｜单击只定位、双击选词、三击选行、拖选多行、四处悬停；滚轮一档 3 行与触控板两态由用户手测 | |
| D 复制粘贴 | 通过（用户确认）｜终端↔剪贴板↔终端、输入框→终端、多行括号粘贴不逐行执行 | |
| E resize | 通过（用户确认）｜最大化 67×178 ↔ 还原 32×91，分屏 32×43 + 32×43 对称；Mac 侧 `stty -f` 交叉一致 | |
| F 恢复场景 | 通过（用户确认）｜断网 ~25 s 变 unreachable 且两窗格提示、恢复 ~27 s、杀 connect ~19 s 自愈、Ability 重启布局与滚动历史都在、远端 30 个 zsh 前后不变 | |
| G Windows 远端 | | |
| H 渲染字体 | | |
| I 收尾 | | |

## 编排者实演记录（2026-11-24，A–F 段）

用户逐段确认「通过」。数字与证据文件：

| 段 | 关键数字 | 证据 |
| --- | --- | --- |
| A | `onCreate` 20:24:49.68 → 窗口 `isFocused 1` 20:24:49.738 | `1.6-ability-rebuild.jpeg` |
| B | `^I` `^[` `^[[A/B/D/C`、`^C`、Ctrl-D EOF、`vim` 写读 `中文测试abc123`、`top` 674 进程 | `blackbox-1.6-B-keys.jpeg`、`-B-palette.jpeg` |
| C | 单击无选区；双击 `beta` 带框；三击整行（x 594–866）；拖选 5–8 行 86,447 px；悬停 侧栏 23,809 / Add machine 23,777 / 窗格头 848 / 标签栏 2,016 px | `-C-clicks.png`、`-C-drag.png` |
| D | `echo`+粘贴→`alpha beta gamma delta`；`CLIP-FROM-FIELD` 从输入框到终端；多行留在编辑缓冲 | `-D-terminal-copy.png`、`-D-field-copy.png`、`-D-multiline.png` |
| E | 67×178 ↔ 32×91 ↔ 32×43+32×43；`stty -f /dev/ttys032` 与窗格内 `stty size` 一致 | `-E-maximized.png`、`-E-restored.png`、`-E-split.png` |
| F | 断网 25 s、恢复 27 s、杀 connect 19 s、远端 zsh 计数 30→30 | `-F-unreachable.png`、`-F-notice.png`、`-F-recovered.png`、`-F-restart.png` |

两条操作备注（不是缺陷）：注入拖窗口角改尺寸不稳定，改用最大化/还原按钮验证 resize；`uitest uiInput text` 偶尔吞首字符，关键证据用逐键 `keyEvent` 或当场截图确认。

## 已知不算缺陷

1. 刚启动几秒 sidebar 显示 `connecting`/`asleep`，space 晚一拍出现 —— 等远端连上即恢复。
2. 面板里搜不到 `Add machine`（它只是侧栏/设置里的按钮，不是命令）。
3. 中文输入法模式下 `ls` 会变成拼音组字、`|` `~` 变全角 —— 跟随系统输入法的代价，所有应用一致。
4. 触控板方向不跟系统「自然滚动」开关变（平台只给原始像素增量，且不暴露该设置）。
5. 恢复来的 scrollback 里超链接不可点（链接状态在 core 的 VT replay 里，属远端 core 侧限制）。
6. Windows 那台经本机中转，Mac 重启后要先重开 `ssh -L` 才通。
