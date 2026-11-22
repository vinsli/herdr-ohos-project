# B4 — 输入链路（键盘 / IME / 鼠标 / resize）真机验证

> 任务：验证 HarmonyOS 上的**输入链路**能否满足终端应用 **herdr** 的需要，
> 并把映射表与缺口写成文档。五条 AC 逐条给结论，**不允许「基本可用」这种说法**。
>
> 约束（本文件遵守）：不修改 `/Users/zhongyuan.li/Documents/github/gpui-ohos` 的任何文件
> （`git status --porcelain` 为空，已核对）；新代码只在 `probe/` + `scripts/build-probe-hap.sh`。

- 日期：2026-11-20
- 设备：`45N0225614000270`（HPR-W72，2in1，API 26，`scale_factor = 1.8`，无锁屏密码）
- 构建：`ohrs build --arch arm64 --release`（`RUSTUP_TOOLCHAIN=nightly-2026-11-12`）
- **总结论：键盘 ✅、IME ⚠️（上屏可用 / 预编辑无法自动验证）、鼠标点击 ✅、滚轮 ❌（本机注入不到，触摸滚动 ✅）、resize ✅、映射表 ✅**
- 需要 herdr 侧写的适配代码：**约 180–220 行 / 3 个文件**（第 8 节量化）

---

## 0. 交付物

| 文件 | 内容 |
| --- | --- |
| `backlog/docs/device/input-matrix.md` | **核心交付**：OHOS KeyCode → gpui `Keystroke` → herdr 需要的换算，逐项 ✅/⚠️/❌ |
| `backlog/docs/device/b4-hilog.log` | 过滤后的应用侧日志（69 条 `key event`、6 条 `click event`、107 条 `scroll event`、546 条 `ime:`、reflow、启动基线），每条 key event 后面跟着 `^ injected as key label=… ohos_keycodes=…` 配对行 |
| `backlog/docs/device/b4-keymap.txt` | 注入 ↔ 应用事件的**配对验证表**（58/62 `ok`，4 条 `MISSING` 是故意的 IME 对照组） |
| `backlog/docs/device/b4-hilog.raw.log` | 未过滤原始日志（700 KB） |
| `backlog/docs/device/b4-startup.log` | hilog 清空前抓的启动基线（`content rect` / `fit:` / `metrics:`） |
| `backlog/docs/device/b4-injection.log` | 注入侧记录：每条 `uitest`/`uinput` 命令、坐标、窗口矩形 |
| `backlog/docs/device/b4-keyboard.jpeg` | 键盘矩阵跑完后的画面（116x27 网格 + 最近按键） |
| `backlog/docs/device/b4-resize-before.jpeg` | resize 前（116x27） |
| `backlog/docs/device/b4-resize-programmatic.jpeg` | `ctrl-g` 程序内 resize 后（83x19） |
| `backlog/docs/device/b4-resize-drag.jpeg` | 拖窗口右下角后（连续重排，79x17 一类） |
| `backlog/docs/device/b4-mouse.jpeg` | 点击 / 滚轮 / 触摸滚动阶段之后 |
| `backlog/docs/device/b4-ime.jpeg` | **IME 上屏**：IME 带里 `中文输入测试` 已提交，软键盘可见（ZH/EN + 候选栏） |
| `probe/src/lib.rs`、`probe/src/vt.rs` | 固定字号 + 行列自适应网格、按键/点击/滚动打点、`EntityInputHandler` 实现 |
| `scripts/build-probe-hap.sh` | 新增 `--sets`（默认只跑 b4）；b2/b3 证据不重跑；b4 全流程幂等 |

---

## 1. 判定方法（为什么这些结论可信）

三条互相独立的证据链，缺一条就不下结论：

1. **注入侧已知**：`uitest uiInput keyEvent <OHOS KeyCode…>` 的数值来自
   `ohos-xcomponent-sys 0.1.7` 的常量表（`OHOS_NativeXComponent_KeyCode_KEY_A = 2017` 等）；
   注入什么键码，脚本自己记在 `b4-injection.log`。
2. **应用侧自述**：probe 在 `on_key_down` 打出
   `key event: seq=… key=… key_char=… modifiers=… keystroke=…`（`probe/src/lib.rs`）。
   注意 `keystroke` 是 `Keystroke::unparse(OperatingSystem::Linux)` 的结果，不是拼字符串。
3. **配对验证**：`b4-keymap.txt` 不是按行号硬贴，而是**按「这条注入应当产出哪个 Keystroke」**
   去找。所以「被 IME 吞掉的键」会显示 `MISSING` 而不是让后面全部错位。

**稳定性判据（AC1 的判据）**：同一个物理键注入两遍，两遍的
`key` / `modifiers` / `key_char` 三元组必须完全一致。`b4-keymap.txt` 前 56 行就是
28 个键 × 2 遍，**全部 `ok`**。

### 1.1 环境坑（这一节能省下后来者几小时）

| 坑 | 现象 | 解法 |
| --- | --- | --- |
| hilog 丢 INFO | 应用一行日志都没有 | `hdc shell hilog -b I -T herdr_probe`（脚本已做） |
| **hilog 缓冲区只有 512 K** | 一轮 B4 有 546 条 `ime:`，**最早的键盘矩阵被静默覆盖**——某一轮只捞到 22/68 条 key event，看起来像「按键丢失」，其实是日志被冲掉 | `hdc shell hilog -G 16M`（平台上限）；脚本已做并把 `hilog buffer: Log type app buffer size is 16.0M` 记进 `b4-injection.log` |
| `uitest` 退出码不可信 | 平台拒绝注入照样返回 `No Error` | 判据必须是「日志里有没有对应事件」 |
| `content rect` 是**窗口相对**坐标 | 直接拿去当屏幕坐标点，会点到桌面 | 从 `hidumper -s WindowManagerService -a '-a'` 读外层窗口矩形（第一个方括号四元组），点击点 = 窗口中心 |
| 窗口被恢复成**near-maximised** | 拖右下角完全没反应（最大化窗口没有 grip） | 先在程序内 `ctrl-g` 缩小，再拖 |
| 文本输入客户端注册后的**双投递** | 同一个字符既进 `on_key_down` 又进 IME，缓冲区里字符成对出现 | 见 AC2 / 缺口 G1 |
| 软键盘抢焦点 | 上屏后窗口被 `virtual_keyboard_win` 盖住，后续点击/拖动落空 | IME 段放在最后；每段前重新读窗口矩形并点击取焦（脚本 `refresh_aim` / `ensure_focus`） |
| 无鼠标设备 | `uinput -M -q` → `Query failed, maybe no mouse device.` | 绝对坐标点击用 `uitest uiInput click`；相对移动不可瞄准 |

---

## 2. AC1 键盘 — **✅ 通过**

**结论**：普通字符、修饰组合（Ctrl/Alt/Shift/Ctrl-Shift/Ctrl-Alt）、方向键、F1–F12、
Home/End/PageUp/PageDown/Delete/Backspace/Tab/Esc 全部到达 gpui 层，**并且已经是
`Keystroke`**（`ctrl-a` 这种形态直接可用）。平台层**不需要再写映射**。

证据（`b4-hilog.log` 行号）：

```
53:  seq=4  key=a  key_char=Some("a")  modifiers=none            keystroke=a
75:  seq=9  key=a  key_char=None       modifiers=control         keystroke=ctrl-a
80:  seq=10 key=a  key_char=None       modifiers=alt             keystroke=alt-a
84:  seq=11 key=a  key_char=Some("A")  modifiers=shift           keystroke=shift-a
88:  seq=12 key=a  key_char=None       modifiers=control+shift   keystroke=ctrl-shift-a
92:  seq=13 key=a  key_char=None       modifiers=control+alt     keystroke=ctrl-alt-a
96:  seq=14 key=up key_char=None       modifiers=none            keystroke=up
156: seq=27 key=m  key_char=None       modifiers=control         keystroke=ctrl-m
169: seq=30 key=f12 key_char=None      modifiers=none            keystroke=f12
```

（完整 62 行配对见 `b4-keymap.txt`；截图 `b4-keyboard.jpeg`。）

**两遍一致性**：`b4-keymap.txt` 第 2–57 行，同一个 label 出现两次，两次的
`app keystroke` 列完全一样（`seq` 不同而已）。

**这一条 AC 的判据「同一个物理键每次注入得到的键码与修饰位稳定、可区分」→ 满足。**
可区分性举例：`enter`(2054) 与 `ctrl-m`(2072+2029) 是两种不同 Keystroke；
`tab`(2049) 与 `ctrl-i`(2072+2025) 也是。

**副作用（重要）**：`keystroke` 能拿到，但**终端要的字节序列还没有**——那是 herdr 的活，
换算表在 `input-matrix.md` 第 3 节，约 100–130 行。

---

## 3. AC2 IME — **⚠️ 部分通过**（上屏 ✅，预编辑不可自动验证）

### 3.1 能自动验证的部分：**中文上屏是通的**

注入 `uitest uiInput inputText <屏幕坐标> '中文输入测试'`（走 pasteBoard 后端）后：

```
b4-hilog.log:1205
ime: replace_text_in_range range=Some(21..21) text="中文输入测试"
     now="aAAherrdrr--iime-abbc中文输入测试" at=21..27
```

也就是说：应用侧的 `EntityInputHandler` 收到了提交、`text_for_range` 回头能读到这段中文，
IME 带（屏幕上方那条）也把它显示出来了 —— 见截图 `b4-ime.jpeg`（软键盘 ZH/EN + 候选栏都在）。

IME 回调的分发统计（这一轮 546 条）：

| 回调 | 次数 | 说明 |
| --- | --- | --- |
| `text_for_range` | 248 | 平台反复来问「当前全文」，正常的 IME 轮询 |
| `selected_text_range` | 246 | 问光标位置 |
| `replace_text_in_range` | 25 | 真正提交/删除 |
| `unmark_text` | 26 | 提交后清预编辑 |
| `replace_and_mark_text_in_range` | **0** | **预编辑一次都没发生** |
| `marked_text_range → Some` | **0** | 同上 |
| `text_length_utf16` | 1 | — |

### 3.2 **自动化不到的边界（明确写死）**

`uitest` 只有两种文本注入：`text <text>`（键码后端，等价于敲键）和
`inputText <x> <y> <text>`（pasteBoard 后端，一次性粘贴）。**两者都不建立组合会话**，
所以：

- 预编辑（拼音串在候选栏里、还没上屏）**无法自动注入**；
- 因此 `replace_and_mark_text_in_range` / `marked_text_range` 在本轮**零调用**是
  **注入能力的边界，不是平台缺陷**——不能据此说「预编辑坏了」。

想验证预编辑只能**手工**：真机上点软键盘，切中文，敲 `nihao`，看候选栏与网格里的
下划线预编辑串是否出现、上屏后是否 `unmark`。这条**本文件没有做**，我不声称它通过。

### 3.3 代码层证据（补足「通路存在与否」）

gpui-ohos 的 IME 通路是完整的（这不是猜，是读代码）：

```rust
// gpui-ohos/src/ohos/window.rs:3329  fn dispatch_ime_event
ImeEvent::TextInputEvent(data)        => …           // 提交文本
ImeEvent::PreviewTextEvent { text, start, end } => … // 预编辑（marked text）
ImeEvent::FinishPreviewEvent          => handler.unmark_text()
ImeEvent::EnterEvent / MoveCursorEvent / ExtendActionEvent / SelectionEvent
ImeEvent::BackspaceEvent(len) / DeleteForwardEvent(len) / ImeStatusEvent(status)
```

```rust
// gpui-ohos/src/ohos/window.rs:1428
ime.set_consume_key_events(true)   // IME 认为该吃的键，键盘层就只更新按下状态、不出 Keystroke
```

应用侧（probe）注册方式：`frame.paint()` 里
`window.handle_input(&focus_handle, ElementInputHandler::new(self.ime, view), cx)`。
必须放在 **paint** 阶段（`handle_input` 里 `debug_assert_paint`）。

### 3.4 缺口 G1：**双投递（必须适配，否则终端每个字符打两遍）**

同一个物理键，在「文本输入客户端已注册」时，可能同时产生 `KeyDown(key_char)` 和一次
IME 提交。证据是提交缓冲本身：

```
注入 herdr-ime-abc → 缓冲区实际内容 "aAAherrdrr--iime-abbc"
（h=2 次、e=2 次、r=2 次、d=2 次…，且 h/e/r/d 有些是 3 次）
```

对照组（`b4-keymap.txt` 尾部，客户端注册状态下注入）：

```
ime-on-a         MISSING      ← KeyDown 完全没来，只有 IME 提交
ime-on-semicolon MISSING
ime-on-backspace MISSING
ime-on-delete    MISSING
ime-on-shift-a   ok  keystroke=shift-a   ← 带修饰的仍然到达
ime-on-ctrl-a    ok  keystroke=ctrl-a
```

**读法**：纯可打印字符会被 IME 接管（对终端是好事，中文上屏靠它），但**同一轮里也观察到
字符既进 KeyDown 又进 IME**。所以 herdr 必须**显式二选一**：

- 推荐：**字符只认 `KeyDown.key_char`，忽略 `TextInputEvent` 里的可打印字符**，
  只在「预编辑/组合输入」时才吃 IME 文本（即判断 `key_char.is_none()` 的提交才采用）；
- 或者反过来：完全信 IME，键盘层只处理带修饰的键与编辑键。

两种都能工作，但**不能都不做**——现在的 probe 就是「都不做」，于是重复。约 20 行 + 一个开关。

> 平台侧的关键开关是 `KeyDownEvent.prefer_character_input`，gpui-ohos 现在固定传
> `false`（`keyboard.rs:129`）。它的语义正是「这次按键是要字符还是要快捷键」，
> 是 G1 的上游级修法；不改上游就在 herdr 侧判。

---

## 4. AC3 鼠标 — 点击 **✅** / 按钮 **⚠️** / 滚轮 **❌（自动化不到）**、触摸滚动 **✅**

### 4.1 点击坐标：**可换算，且已核对到位** ✅

- 注入屏幕坐标 `(1666,1028)`，窗口外层矩形 `x=665 y=361 w=2002 h=1335`（`hidumper`），
  标题栏 `67` 物理像素（`content rect: x=0 y=67 …`）。
- 应用侧收到：`click event: count=1 x=556.11 y=333.33 button=Left kind=mouse`
  （`b4-hilog.log:27`）。
- 核对：`(1666−665)/1.8 = 556.1` ✅，`(1028−361−67)/1.8 = 333.3` ✅。

**结论：事件坐标是「content 相对、逻辑像素」**；屏幕坐标 → 事件坐标 =
`(screen − window_origin − 标题栏) / scale`。窗口移动后必须重新读窗口矩形
（脚本 `refresh_aim` 就是干这个的，否则 resize 后的第二次点击会打到桌面上）。

### 4.2 按钮区分：**⚠️ 注入侧不可靠**

`uitest uiInput click` 只有左键；右键/中键只能 `uinput -M -d 1 / -d 2`，而本机
`uinput -M -q` 答 `Query failed, maybe no mouse device`，指针位置不可查询，
所以右键/中键**没有可靠的实测证据**（日志里 3 条 `button=Left kind=mouse` 都是左键；
另有 `kind=keyboard` 的 click 是 Space/Enter 触发的键盘激活，不是鼠标）。
gpui 侧 `MouseButton::{Left,Right,Middle}` 是齐全的，缺的只是注入手段。

### 4.3 滚轮：**❌ 自动化不了；触摸滚动 ✅ 已证明 ScrollEvent 通路是通的**

- `uinput -M -s ±1`（滚轮）注入后 `scroll event` 计数 **0**——没有鼠标设备可挂滚轮。
- 改用单指滑屏 `uitest uiInput swipe`：**107 条** `scroll event`，例如
  （`b4-hilog.log:590`）：

```
scroll event: x=316.67 y=272.22 delta_kind=pixels dx=0.00 dy=-5.00 modifiers=none source=Touch phase=Started
scroll event: …                                            dy=-0.94 … phase=Moved
```

- **速率数据**：300 px 的向上滑动 → 累计 `dy = −238.9 px`（≈0.80 倍），
  107 个事件，单事件 0.9–5 px（**大量亚像素增量**）。

**对终端的影响**：herdr 必须把 `ScrollDelta::Pixels` **累加后按 cell_h 取整**再发
`CSI n A/B`（或滚轮序列），逐事件 `as i32` 会得到 0 —— 一节都滚不动。约 40 行。
`ScrollDelta::Lines` 在这台设备上没观察到（gpui-ohos 全按 Pixels 给）。

---

## 5. AC4 resize — **✅ 通过（两条路径都实测）**

判据：窗口变化后**网格按新行列数重排**，单元格尺寸不变（不是拉伸）。

固定字号 `16.0`、`cell = 9.4444 x 21.6667`（逻辑像素）下：

| 阶段 | 窗口（逻辑） | cols × rows | 日志 |
| --- | --- | --- | --- |
| 启动（`b4-startup.log`） | 1112.22 × 704.44 | **116 × 27** | `fit: mode=fixed-font … cols=116 rows=27` |
| (a) `ctrl-g` 程序内 `Window::resize` | 800.56 × 526.11 | **83 × 19** | `resize request: from=1112.22x704.44 to=800.80x563.56 scale=1.8000`；`reflow: window_w=800.56 window_h=526.11 cols=83 rows=19 cell=9.4444x21.6667`（`b4-hilog.log:409`） |
| (b) 拖窗口右下角（连续） | 790.56 → 761.67 | 82×18 → 79×17 | `b4-hilog.log:450`、`:473` … |

- `cell=9.4444x21.6667` **在每一行 reflow 里都不变** → 是重排，不是缩放。
- 拖动一圈产生**流式** reflow（不是最后一跳），说明 resize 事件在拖拽过程中连续送达，
  布局跟得上。
- 校验 `cols`：`floor(1104.2 / 9.4444) = 116` ✅；`rows`：`floor(594.4 / 21.6667) = 27` ✅。

**坐标单位注意事项**：`WindowBounds` 在 OHOS 这层按**物理像素**解释（B3 已确认），
而 `Window::resize` 收**逻辑像素**并在 `request_resize` 里自己乘 `scale_factor`
（`gpui-ohos/src/ohos/window.rs:2402`）——两者别混。

---

## 6. AC5 映射表 — **✅ 见 `input-matrix.md`**

覆盖任务点名要求的全部键：`ctrl-<letter>`、`alt-<letter>`、方向键、
`ctrl-shift-<letter>`、F1–F12、`Escape`/`Tab`/`Enter`（并区分 `Ctrl-M`），
外加终端常用的小键盘 NumLock 语义、`Insert/Delete/Home/End/PageUp/PageDown`。

表里逐项标了 ✅/⚠️/❌，并且**把「herdr 侧要写什么」单独列了一张表**
（`input-matrix.md` 第 3 节），因为平台只送到 `Keystroke`，字节序列没人做。

---

## 7. 缺口清单（按「是否必须修」排序）

| # | 缺口 | 必须修？ | 影响 | 证据 |
| --- | --- | --- | --- | --- |
| G1 | **双投递**：字符既进 `on_key_down` 又进 IME | **必须** | 每个字符打两遍 | `now="aAAherrdrr--iime-abbc…"`；`b4-keymap.txt` 4 条 `MISSING` |
| G2 | 预编辑无法自动验证 | 不阻塞 | 只有「中文组合输入的中间态」缺实测 | `ime preedit calls 0` |
| G3 | 滚轮注入不到（本机无鼠标设备） | 不阻塞 | 触摸滚动可替代；但**必须**做 px→行 累加 | `scroll events 0` → swipe 后 107 条 |
| G4 | 330 个 KeyCode 只有 111 个有映射；其余静默丢弃 | 视需求 | `F13`–`F24`、媒体键、`Menu` 全部收不到 | 枚举与 `key_name()` 差集 219 个 |
| G5 | `map_key_equivalent` 恒等、无 `get_key_equivalents` | 不阻塞 | 配置里写 `cmd-x` 这类跨平台别名不生效 | `keyboard.rs` 末尾 |
| G6 | 无「未映射键」日志 | 不阻塞 | 诊断困难 | 同上 |
| G7 | 右键/中键无可靠注入 | 不阻塞 | 只影响验证手段，不影响 gpui 能力 | `uinput -M -q` 报错 |

---

## 8. 让 herdr 的快捷键与终端输入在 OHOS 上正常工作 — 量化估计

前提：**不需要改 `gpui-ohos`**（键盘已是 `Keystroke`、IME 事件已分发、`Window::resize`
已实现）。工作量全在 herdr 侧：

| 工作项 | 文件 | 行数 | 说明 |
| --- | --- | --- | --- |
| `Keystroke → 终端字节` 换算（ctrl/alt 组合、CSI/SS3 序列、F1–F12、导航键、`ctrl-m`↔`enter`、`ctrl-i`↔`tab` 归一） | 新 `input_map.rs` | **110–130** | 唯一必须新增的模块；表驱动，一条 `match` 一屏 |
| 字符投递策略（G1：`key_char` 与 IME 提交二选一 + 组合输入时走 IME） | `input_map.rs` + 终端视图 | **25–35** | 一个开关 + 判 `key_char.is_none()` |
| `EntityInputHandler` 接到终端视图（`text_for_range`/`selected_text_range`/`replace_text_in_range`/`unmark_text`/`bounds_for_range`） | 终端视图 | **80–110** | probe 已有一份可抄的实现（`probe/src/lib.rs` 的 `impl EntityInputHandler for ProbeView`） |
| 滚轮/触摸滚动 px→行 累加（G3） | `input_map.rs` + 视图 | **35–45** | 余数要留在状态里，不能丢 |
| resize 后重排（vt 侧已有 `Grid::resize`，herdr 的 vt 需同样能力） | herdr vt | **60–120** | 取决于 herdr 现有 vt 是否支持 resize；本仓库 `probe/src/vt.rs` 的实现（`resize()` 保左上角 + 光标钳制）可直接搬 |
| 鼠标事件编码（SGR 1006：点击/拖拽/滚轮） | `input_map.rs` | **50–70** | 只是格式化 `CSI <b;x;y M/m` |
| **合计** | **3 个文件** | **约 360–510 行**（其中「让快捷键+字符输入跑通」的最小集是 **约 180–220 行 / 3 个文件**） | |

对照：本次为了让平台侧证据可见，probe 侧改了 `probe/src/lib.rs`（1739 行，其中新增的
输入打点 + `EntityInputHandler` + 重排逻辑约 300 行）与 `probe/src/vt.rs`（494 行，
参数化网格约 120 行改动）。

---

## 9. 本次改动

| 文件 | 改了什么 |
| --- | --- |
| `probe/src/vt.rs` | `Grid` 参数化：`new(cols, rows)` / `cols()` / `rows()` / `resize(cols, rows)`（保左上角、钳制光标、清 `top`），`Row.cells: Vec<Cell>`，`demo_line(index, cols)` |
| `probe/src/lib.rs` | 固定字号 16 → `cols/rows` 由窗口推导；`build_frame` 里按需 `grid.resize()` 并打 `reflow:`；按键打点（`seq`/`key`/`key_char`/`modifiers`/`keystroke`）；点击打点（坐标/按钮/kind）；`on_scroll` 打点；`impl EntityInputHandler`（全部回调打 `ime:` 日志）+ `window.handle_input(...)`（paint 阶段）；`ctrl-g` 触发 `Window::resize`；`ctrl-i` 切换文本输入客户端（对照组用） |
| `scripts/build-probe-hap.sh` | `--sets`（默认 `b4`，b2/b3 必须显式点名）；b4 阶段：放大 hilog 缓冲、保基线、`ensure_focus`、键盘矩阵×2、IME 对照组、resize（程序内 + 拖角）、鼠标（点击/滚轮/触摸滚动/右键中键）、IME 上屏（ASCII+中文）；`b4-keymap.txt` 配对验证 + 覆盖率汇总 |
| `backlog/docs/device/input-matrix.md` / `b4-notes.md` | 本次新增文档 |

**没动的**：`~/Documents/github/gpui-ohos`（`git status --porcelain` 空）、
`b1-*` / `b2-*` / `b3-*` / `probe-*` 证据文件。

---

## 10. 复现

```bash
cd /Users/zhongyuan.li/Documents/github/herdr-ohos-project
./scripts/build-probe-hap.sh --sets b4 --skip-native   # 约 4 分钟，幂等
```

看结果：

```bash
sed -n '/coverage ---/,$p' /tmp/b4run.log     # 或直接看脚本输出
column -t backlog/docs/device/b4-keymap.txt   # 58/62 ok
```

最后一轮的覆盖率（脚本自己打的，不修饰）：

```
key events            69 (injected 62)
ime callbacks         546
click events          6
scroll events         107
scroll pixels swept   -238.9
ime preedit calls     0 (0 = no composition reachable by injection)
reflow lines          5
resize requests       1
```

`key events 69 > injected 62` 是因为 `ensure_focus` 的 Escape 与 `ctrl-i` 切换也各算一次，
不是重复计数；`keymap.txt` 的 58/62 才是逐键核对的口径。
