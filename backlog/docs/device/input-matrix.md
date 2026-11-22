# B4 — 输入链路映射表：OHOS KeyCode → gpui `Keystroke` → herdr

> 任务：验证 HarmonyOS 上的键盘 / IME / 鼠标滚轮 / 窗口 resize 能否满足终端应用
> **herdr** 的需要，并把「OHOS KeyCode → gpui KeyCode/Keystroke → herdr 快捷键系统」
> 的映射与缺口固化成文档。
>
> 约束（本文件遵守）：不修改 `/Users/zhongyuan.li/Documents/github/gpui-ohos` 的任何
> 文件（`git status --porcelain` 为空）；所有新代码落在本仓库 `probe/` +
> `scripts/build-probe-hap.sh`。

- 日期：2026-11-20
- 设备：`45N0225614000270`（HPR-W72，2in1，API 26，`scale_factor = 1.8`，无锁屏密码）
- 关键版本：`gpui-pre 0.3.11`、`openharmony-ability 1.0.0-beta.5`、
  `ohos-xcomponent-binding 0.6.1`（`KeyCode` 常量来自 `ohos-xcomponent-sys 0.1.7`）
- 结论：**键盘 ✅ 已可用（无需改上游）**；**IME ⚠️ 上屏可用、预编辑不可自动化验证**；
  **滚轮 ❌ 该设备无法注入（触摸滚动可用）**；**resize ✅ 网格按新行列数重排**。
  逐条判定见 `b4-notes.md`，本文只谈映射。

---

## 1. 三条证据链（为什么这样取数）

`gpui-ohos` **已经有完整的键盘映射层**：`src/ohos/keyboard.rs` 里的 `OhosKeyState`
把 OHOS 的 `KeyEventData` 直接翻译成 gpui 的 `Keystroke`（不是半成品）：

```rust
// gpui-ohos/src/ohos/keyboard.rs:122
let keystroke = Keystroke { modifiers: self.modifiers, key: key.to_owned(), key_char };
...
Action::Down => output.push(PlatformInput::KeyDown(KeyDownEvent {
    keystroke, is_held: held, prefer_character_input: false,
})),
```

但**原始 OHOS KeyCode 无法从应用侧观测**，这不是懒，是三条路都堵死：

| 想走的路 | 结论 |
| --- | --- |
| `App::input_callback(owner)` | `pub(crate)`（`openharmony-ability-1.0.0-beta.5/src/input/ime.rs:179`） |
| `OhosKeyState` 自己打点 | `pub(crate) struct`，模块 `mod keyboard;` 在 `src/ohos.rs`，`src/gpui_ohos.rs` 不导出 |
| 在 `Index.ets` 上加 `onKeyEvent` 读原始键 | 会与 XComponent 的按键投递抢事件（gpui 靠 `response.consume()` 决定是否吞键），风险大于收益 |

所以采用**两条独立证据 + 一次配对**：

1. **注入侧**（`b4-injection.log`）：我们注入的 `uitest uiInput keyEvent <code…>`，
   其中 `<code…>` 就是 OHOS KeyCode 的数值，天然已知；
2. **应用侧**（`b4-hilog.log`）：probe 在 `on_key_down` 打出
   `key event: seq=… key=… key_char=… modifiers=… keystroke=…`；
3. **配对验证**（`b4-keymap.txt`）：脚本按「这一条注入应当产出哪个 Keystroke」去对，
   而不是按行号顺序硬贴（按顺序会在有键被 IME 吞掉后整体错位）。

最终一轮的配对结果：

```
verified 58/62 keys; missing: ime-on-a, ime-on-semicolon, ime-on-backspace, ime-on-delete
```

矩阵部分 **28 个键 × 2 遍 = 56 条注入，全部 `ok`**（`b4-keymap.txt` 前 56 行）；
没配上的 4 条是**故意的对照组**——它们在「文本输入客户端已注册」状态下被 IME 吃掉，
这正是缺口 G1 的证据，见第 6 节。

---

## 2. 键盘映射总表

图例 — **实测**列：`✅` 本次真机逐键验证（`b4-keymap.txt` 有 `ok` 行）；
`⚠️` 映射代码存在、同一条 `match` 分支已被采样验证，但未逐键注入；
`❌` 完全缺失（`key_name()` 返回 `None` → 不产生任何 `PlatformInput`）。

### 2.1 字母（`KeyCode::A` = 2017 … `KeyCode::Z` = 2042）

| OHOS KeyCode | 数值 | gpui `key` | 实测 keystroke | `key_char` | herdr 需要 | 实测 |
| --- | --- | --- | --- | --- | --- | --- |
| `KeyCode::A` | 2017 | `a` | `a` / `ctrl-a` / `alt-a` / `shift-a` / `ctrl-shift-a` / `ctrl-alt-a` | `Some("a")`，带 Ctrl/Alt 时 `None` | 终端唯一真正的主力：`ctrl-<letter>` = 0x01–0x1A，`alt-<letter>` = ESC 前缀 | ✅ |
| `KeyCode::B`…`Z` | 2018–2042 | `b`…`z` | 同构（`b`、`c`、`e`、`g`、`i`、`m`、`v` 已在 IME 段落实测） | 同上 | 同上 | ⚠️ |
| `KeyCode::M` | 2029 | `m` | `ctrl-m` | `None` | **必须与 `Enter` 分开**：`ctrl-m` = `Alt`-无关的 0x0D，`Enter` 也是 0x0D，herdr 侧要归一 | ✅ |
| `KeyCode::I` | 2025 | `i` | `ctrl-i` | `None` | `ctrl-i` = 0x09（与 `Tab` 同码）；herdr 要按字节发，不能按 keystroke 名判断 | ✅ |

### 2.2 数字与标点

| OHOS KeyCode | 数值 | gpui `key` | 实测 keystroke | `key_char` | herdr 需要 | 实测 |
| --- | --- | --- | --- | --- | --- | --- |
| `KeyCode::Key0`…`Key9` | 2000–2009 | `0`…`9` | `1`（实测） | `Some("1")`；`shift-<digit>` 走 `printable_key_pair` 给符号（`Key1`→`!`） | 直接发字符；`ctrl-2`…在 xterm 里等于 `ctrl-@`/`ctrl-[` 等，按需换算 | ✅ (`1`) |
| `KeyCode::Semicolon` | 2062 | `;` | `;` | `Some(";")` | 直接发 | ✅ |
| `KeyCode::Slash` | 2064 | `/` | `/` | `Some("/")` | 直接发 | ✅ |
| `KeyCode::Minus` | 2057 | `-` | `-` | `Some("-")` | 直接发 | ✅ |
| `KeyCode::Comma` | 2043 | `,` | — | `Some(",")` | 直接发 | ⚠️ |
| `KeyCode::Period` | 2044 | `.` | — | `Some(".")` | 直接发 | ⚠️ |
| `KeyCode::Grave` | 2056 | `` ` `` | — | `Some("`")` | 直接发 | ⚠️ |
| `KeyCode::Equals` | 2058 | `=` | — | `Some("=")` | 直接发 | ⚠️ |
| `KeyCode::LeftBracket` / `RightBracket` | 2059 / 2060 | `[` / `]` | — | `Some("[")` / `Some("]")` | 直接发 | ⚠️ |
| `KeyCode::Backslash` | 2061 | `\` | — | `Some("\\")` | 直接发 | ⚠️ |
| `KeyCode::Apostrophe` | 2063 | `'` | — | `Some("'")` | 直接发 | ⚠️ |
| `KeyCode::Space` | 2050 | `space` | — | `Some(" ")` | 0x20 | ⚠️ |

> `key_char` 的来源是平台给的 `KeyboardEventData::unicode`（文档：无法翻译时为 0），
> 并且 gpui-ohos 会按 shift/capslock 归一（`keyboard.rs:100-120`）。
> **不是**查表得来的——所以不同键盘布局下 `key_char` 会跟着布局变，这对终端是好事，
> 但它意味着「一个 KeyCode → 一个字符」并不成立，映射表只能列默认 US 布局。

### 2.3 控制 / 编辑 / 空白

| OHOS KeyCode | 数值 | gpui `key` | 实测 keystroke | `key_char` | herdr 需要 | 实测 |
| --- | --- | --- | --- | --- | --- | --- |
| `KeyCode::Escape` | 2070 | `escape` | `escape` | `None` | 0x1B；同时是 vi 模式的根 | ✅ |
| `KeyCode::Tab` | 2049 | `tab` | `tab` | `None` | 0x09（与 `ctrl-i` 同码，这两个 keystroke 要映射到同一个字节） | ✅ |
| `KeyCode::Enter` | 2054 | `enter` | `enter` | `None` | 0x0D（与 `ctrl-m` 同码） | ✅ |
| `KeyCode::NumpadEnter` | 2119 | `enter` | — | `None` | 同 0x0D | ⚠️ |
| `KeyCode::Del` | 2055 | `backspace` | `backspace` | `None` | 0x7F，**注意 OHOS 的 `Del` 是退格** | ✅ |
| `KeyCode::ForwardDel` | 2071 | `delete` | `delete` | `None` | `CSI 3 ~` | ✅ |
| `KeyCode::Insert` | 2083 | `insert` | — | `None` | `CSI 2 ~` | ⚠️ |

### 2.4 方向键与导航

| OHOS KeyCode | 数值 | gpui `key` | 实测 keystroke | herdr 需要（xterm 序列） | 实测 |
| --- | --- | --- | --- | --- | --- |
| `KeyCode::DpadUp` | 2012 | `up` | `up` | `CSI A`（应用光标模式 `SS3 A`） | ✅ |
| `KeyCode::DpadDown` | 2013 | `down` | `down` | `CSI B` | ✅ |
| `KeyCode::DpadRight` | 2015 | `right` | `right` | `CSI C` | ✅ |
| `KeyCode::DpadLeft` | 2014 | `left` | `left` | `CSI D` | ✅ |
| `KeyCode::MoveHome` | 2081 | `home` | `home` | `CSI H` | ✅ |
| `KeyCode::MoveEnd` | 2082 | `end` | `end` | `CSI F` | ✅ |
| `KeyCode::PageUp` | 2068 | `pageup` | `pageup` | `CSI 5 ~` | ✅ |
| `KeyCode::PageDown` | 2069 | `pagedown` | `pagedown` | `CSI 6 ~` | ✅ |
| `KeyCode::DpadCenter` | 2016 | `enter` | — | 0x0D | ⚠️ |
| `KeyCode::Home` | （系统 Home 键） | — | — | 不映射**是正确的**（不是 `MoveHome`） | ❌（有意） |

### 2.5 F1–F12

| OHOS KeyCode | 数值 | gpui `key` | 实测 keystroke | herdr 需要 | 实测 |
| --- | --- | --- | --- | --- | --- |
| `KeyCode::F1` | 2090 | `f1` | `f1`、`ctrl-f1` | `SS3 P`（或 `CSI 1;5P` 带修饰） | ✅ |
| `KeyCode::F2`–`F4` | 2091–2093 | `f2`–`f4` | 同构 | `SS3 Q/R/S` | ⚠️ |
| `KeyCode::F5` | 2094 | `f5` | `f5` | `CSI 15 ~` | ✅ |
| `KeyCode::F6`–`F12` | 2095–2101 | `f6`–`f12` | `f12`（实测） | `CSI 17~ / 18~ / 19~ / 20~ / 21~ / 23~ / 24~` | ✅ (`f12`) |
| `KeyCode::F13`–`F24` | — | — | — | 不在 `key_name()` 里 → **静默丢弃**（见 6.4） | ❌ |

### 2.6 小键盘（NumLock 语义）

`keypad_navigation()`（`keyboard.rs` 内）在 **NumLock 关 或 Shift 按下** 时把小键盘
翻译成导航键（`Numpad4`→`left`、`Numpad5`→`clear`…），否则走 `key_name()` 的数字。
这正是终端要的行为，herdr 侧**不需要**自己再判断 NumLock。

### 2.7 修饰键

| OHOS KeyCode | 数值 | 进入 `Modifiers` 的字段 | 备注 |
| --- | --- | --- | --- |
| `KeyCode::CtrlLeft` / `CtrlRight` | 2072 / 2073 | `control` | 两侧等价 |
| `KeyCode::ShiftLeft` / `ShiftRight` | 2047 / 2048 | `shift` | 决定 `key_char` 大小写 |
| `KeyCode::AltLeft` / `AltRight` | 2045 / 2046 | `alt` | 终端里 = ESC 前缀 |
| `KeyCode::MetaLeft` / `MetaRight` | 2076 / 2077 | `platform` | 键盘上通常是 Win 键 |
| `KeyCode::Fn` / `Function` | 0 / — | `function` | 解析了，但没有设备事件能触发 |
| `KeyCode::CapsLock` | 2074 | `ModifiersChangedEvent::capslock` | 会翻转状态并广播 |
| `KeyCode::NumLock` | 2102 | 内部 `numlock` | 只影响小键盘翻译 |

组合语义（`modifiers_for_keys()`，`keyboard.rs:149`）：
修饰位来自**当前按住的键集合**，不是事件自带的 flags；`uitest uiInput keyEvent <a> <b>`
会依次按下，所以能稳定产出组合。实测四种组合全部正确：

```
ctrl-a        modifiers=control              keystroke=ctrl-a
alt-a         modifiers=alt                  keystroke=alt-a
shift-a       modifiers=shift                keystroke=shift-a          (key_char=Some("A"))
ctrl-shift-a  modifiers=control+shift        keystroke=ctrl-shift-a
ctrl-alt-a    modifiers=control+alt          keystroke=ctrl-alt-a
```

`modifiers` 字符串化顺序固定为 `control` → `alt` → `shift` → `platform` → `function`，
`Keystroke::unparse(OperatingSystem::Linux)` 输出的就是对 herdr 友好的 `ctrl-shift-a` 形式。

---

## 3. herdr 侧还需要写什么（Keystroke → 字节）

平台层到 `Keystroke` 为止，**再往下没有任何东西**——这是 herdr 自己的活。下表是终端
必须要的最小换算集，以及每行的「谁来做」：

| Keystroke | 发什么字节 | 谁做 | 工作量 |
| --- | --- | --- | --- |
| `ctrl-a`…`ctrl-z` | 0x01–0x1A | herdr（`(c as u8) & 0x1f`） | ~5 行 |
| `ctrl-@`/`ctrl-[`/`ctrl-\`/`ctrl-]`/`ctrl-^`/`ctrl-_` | 0x00/0x1B/0x1C/0x1D/0x1E/0x1F | herdr | ~10 行（含非 ASCII 键名到这些码的别名） |
| `alt-<char>` | `ESC` + char | herdr | ~5 行 |
| `alt-<arrow>` / `ctrl-<arrow>` / `shift-<arrow>` | `CSI 1;<mod>A`（mod = 1+shift+2·alt+4·ctrl） | herdr | ~30 行（含修饰位编码表） |
| `up/down/left/right`、`home/end` | `CSI A/B/C/D`、`CSI H/F` | herdr | ~15 行 |
| `insert`/`delete`/`pageup`/`pagedown` | `CSI 2~/3~/5~/6~` | herdr | ~8 行 |
| `f1`–`f4` | `SS3 P/Q/R/S` | herdr | ~6 行 |
| `f5`–`f12` | `CSI 15~/17~/18~/19~/20~/21~/23~/24~` | herdr | ~10 行 |
| `enter` 与 `ctrl-m` 归一、`tab` 与 `ctrl-i` 归一 | 0x0D / 0x09（两个 keystroke → 同一字节） | herdr | ~4 行 |
| 纯字符（`key_char` 有值且无 ctrl/alt） | 直接把 `key_char` 交给 PTY | herdr | ~10 行（含 UTF-8 与宽字符） |

合计约 **100–130 行**，一个 `input_map.rs` 就够；**不需要改 gpui-ohos**。

---

## 4. 键盘布局与 `key_char` 的边界

`key_char` 不是查表得来的，而是平台给的 `unicode` 经 shift/caps 归一：

```rust
// gpui-ohos/src/ohos/keyboard.rs:103
snapshot.and_then(|event| char::from_u32(event.unicode))
    .filter(|character| !character.is_control())
```

后果（对 herdr 重要）：

- 切到非 US 布局（例如德语 `Z`/`Y` 互换）时，`key` 仍是物理键名 `z`，但 `key_char` 是
  `"y"`。**终端要发的是 `key_char`，不是 `key`**；用 `key` 发字符会在非 US 布局上输入错误。
- 带 `ctrl` / `alt` / `platform` / `function` 时 `key_char` 强制为 `None`
  （`keyboard.rs:96-102`），所以 `alt-x` 只能拿到 `key="x"`——这正是终端要的（ESC 前缀 + 字符），
  但在非 US 布局上 `alt-<物理键>` 与 `alt-<字符>` 会不一致，herdr 需明确选一种语义。

---

## 5. 缺口清单（映射层面）

| # | 缺口 | 证据 | 影响 | 修法 / 工作量 |
| --- | --- | --- | --- | --- |
| G1 | **文本输入客户端注册后，平台会「双投递」**：同一个物理键既产生 `KeyDown`（带 `key_char`），又产生一次 IME 文本提交，导致字符重复 | `b4-hilog.log` 里的提交缓冲 `"aAAherrdrr--iime-abbc中文输入测试"`（注入的是 `herdr-ime-abc`）；对照组 `ime-on-a/;/backspace/delete` 在 `b4-keymap.txt` 里是 `MISSING`（连 `KeyDown` 都没有），而 `ime-on-shift-a`、`ime-on-ctrl-a` 仍到达 | 终端会把每个字符打两遍 | herdr 侧二选一：只用 `KeyDown.key_char`，忽略 `TextInputEvent` 的字符（推荐，编辑键仍走 IME）；或反过来。~20 行 + 一个开关。**这是 B4 唯一必须做的适配** |
| G2 | **预编辑（preedit/marked text）：平台不推送组合态——已人工实测定案** | 2026-11-20 真机软键盘拼音实测（`b4b-real-input.log`）：IME 回调只有 `selected_text_range` 235 次、`text_for_range` 235 次、`unmark_text` 2 次、`replace_text_in_range` **1 次**（把「你好」一次性提交），而 `replace_and_mark_text_in_range` **0 次**、`marked_text_range -> Some` **0 次** | 拼音串只出现在系统候选窗，**窗口内不会出现预编辑**；herdr **不需要**做内联预编辑，也**不要**为它设计 UI。这是平台/IME 行为，不是 gpui-ohos 缺陷（`gpui-ohos/src/ohos/window.rs:3329` 的通路仍在，遇到会推送的 IME 也能工作） | 无需实现。herdr 侧只需处理最终 `replace_text_in_range` 提交的字符串 |
| G3 | **滚轮：真鼠标与触摸板都能到，但到达形式完全不同，且 `source` 无法区分二者** | 2026-11-20 真鼠标滚轮 9 档（`b4b-real-input.log`）：每档 = `Started(dy=0)` → `Moved(Lines dy=-3.00)` → `Ended(dy=0)`，向上滚 `-3.00`、向下滚 `+3.00`，一档约 100 ms。触摸板双指滑动：`Pixels`，逐事件 dy 4.66→6.08→7.40 递增后衰减到 0（惯性），113 个非零事件、均值 **5.53 px**、累计 624.4 px。**两种情况的 `source` 都是 `Pointer`**（不是 `Mouse`/`Touchpad`） | herdr 必须按 `delta_kind` 分派，不能按 `source`：`Lines` → 直接当真滚轮（一档 = 3 行滚动）；`Pixels` → **累加后除行高取整**，不能逐事件 `as i32`（否则 5 px 的碎片全被截成 0） | ~40 行：一个 `ScrollAccumulator { residual: f32 }` + `delta_kind` 分支 |
| G4 | **330 个 KeyCode 里只有 111 个有映射**，其余 219 个 `key_name()` 无分支 → 不产生任何 `PlatformInput`（连 `Unknown` 都不报） | `OhosKeyState::handle_key` 的 `let Some(key) = … else { return output; }`（`keyboard.rs:89`）；对 `key.rs` 枚举与 `keyboard.rs` 取差集得 219 个 | 媒体键、`F13`–`F24`、`Menu`、`ScrollLock` 等静默丢失 | 若 herdr 需要 `f13`–`f24`（vim 常用）或 `Menu` 键，需要上游补 `key_name()` 分支（每个 ~1 行），或在本仓库 fork 的映射层里补（不改上游的话只能不用） |
| G5 | `map_key_equivalent` 是恒等映射，`get_key_equivalents()` 返回 `None` | `OhosKeyboardMapper` 实现 | GPUI 的跨平台 `KeyBinding` 别名（如 mac 的 `cmd`↔`ctrl`）在 OHOS 不生效 | herdr 用 `Keystroke` 直接比较即可，不受影响；要支持「配置里写 cmd」才需要 ~30 行 |
| G6 | `Fn`（`function`）修饰位存在但无事件能产生 | `modifiers_for_keys` 里有 `KeyCode::Fn` / `Function` | 无实际影响（终端不用 Fn 位） | 无需处理 |
| G7 | 未映射键「静默丢弃」不可观测 | 同 G4 | 用户按了没反应，日志里也没有一行 | 若要做诊断，需上游加 `else { log::warn!(…) }`（1 行） |

---

## 6. 「已经够用」的部分（不要重造）

- **修饰键状态机**：按住/抬起的 `pressed: Vec<KeyCode>` 跟踪 + `ModifiersChanged` 广播，
  连 CapsLock/NumLock 的切换都在里面（`keyboard.rs:66-79`）。
- **`key_char` 归一**：shift/caps 的大小写、`printable_key_pair` 的符号对（`1`↔`!`）。
- **小键盘 NumLock 语义**：`keypad_navigation`。
- **IME 事件分发**：`window.rs:3329 dispatch_ime_event` 已处理
  `TextInputEvent`/`PreviewTextEvent`/`FinishPreviewEvent`/`EnterEvent`/`MoveCursorEvent`/
  `SelectionEvent`/`BackspaceEvent`/`DeleteForwardEvent`/`ImeStatusEvent`，
  编辑动作 `SelectAll/Cut/Copy/Paste` 映射成 `ctrl-a/x/c/v` 回到普通按键通路（`window.rs:3621`）。
- **`Window::resize`**：`src/ohos/window.rs:3906` → `request_resize` 自带 `× scale_factor`，
  传逻辑像素即可（B4 实测：`resize request: from=1112.22x704.44 to=800.80x563.56`）。

---

## 7. 复现

```bash
cd /Users/zhongyuan.li/Documents/github/herdr-ohos-project

# 只跑 B4 证据（b2/b3 是历史证据，必须显式点名才会重跑）
./scripts/build-probe-hap.sh --sets b4 --skip-native

# 产物（都在 backlog/docs/device/）
#   b4-hilog.log        应用侧：key event / click event / scroll event / ime: / reflow:
#   b4-hilog.raw.log    未过滤原始日志
#   b4-startup.log      hilog 清空前抓的启动基线（content rect / fit / metrics）
#   b4-injection.log    注入侧：每一条 uitest/uinput 命令与坐标
#   b4-keymap.txt       注入 ↔ 应用事件的配对验证表（ok / MISSING）
#   b4-keyboard.jpeg    键盘矩阵之后的画面（网格 + 最近一次按键）
#   b4-resize-{before,programmatic,drag}.jpeg
#   b4-mouse.jpeg       点击/滚轮阶段之后
#   b4-ime.jpeg         IME 上屏（含中文）之后的画面
```

前置条件（不满足会静默丢日志，脚本已自动化）：

```bash
hdc shell hilog -b I -T herdr_probe     # 默认丢 INFO
hdc shell hilog -G 16M                  # 默认 512K，B4 一轮会溢出（脚本已做）
```

退出码**不能**用来判断注入是否成功：`uitest` 对平台拒绝的注入照样返回 `No Error`，
所以脚本用「日志里有没有对应事件」作为判据。

---

## 7. 2026-11-20 真机人工补测（软键盘 + 真鼠标）

命令与日志：`b4b-real-input.log`（138 行，从 `hilog -x` 缓冲里筛出的 `click event` / `scroll event`）。设备 `45N0225614000270`，probe `com.herdr.probe`。

### A. 点击
```
21:06:11.795 click event: count=41 x=243.89 y=287.78 button=Left kind=mouse
21:06:37.616 click event: count=42 x=196.67 y=450.56 button=Left kind=mouse
21:06:38.144 click event: count=43 x=196.67 y=451.67 button=Left kind=mouse
```
- 到达形式：`ClickEvent::Mouse`，`button=Left`，坐标是**窗口内逻辑坐标**（与窗口左上角相对）。
- 两次几乎同点（`y=450.56` / `451.67`）说明**没有拖动判定阈值**问题，双击也能区分（`count` 递增，未折叠成 `tap_count`）。

### B. 滚轮（真鼠标）
9 档，每档自成一组：
```
21:06:12.808 lines dy=0.00   Started
21:06:12.811 lines dy=-3.00  Moved     <- 向上滚一档
21:06:12.904 lines dy=0.00   Ended
...
21:06:14.857 lines dy=0.00   Started
21:06:14.859 lines dy=+3.00  Moved     <- 向下滚一档
21:06:14.955 lines dy=0.00   Ended
```
一档 ≈ 100 ms，`delta_kind=lines`，`dy=±3.00`，`dx=0`。**方向：向上滚 = 负 dy。**

### C. 触摸板（双指滑动）
`delta_kind=pixels`，单组从 `Started(dy=0)` 开始，`Moved` 段 dy 递增到峰值后衰减（惯性），最后 `Ended(dy=0)`：
```
4.66 5.27 6.08 6.18 5.88 5.58 5.37 5.37 5.78 6.39 7.00 7.40 ... -> 衰减到 0
```
113 个非零事件，均值 5.53 px，累计 624.4 px，全程 1.5 s 左右。

### D. 关键结论（影响 1.4/1.5 的实现）
1. **`event.source` 恒为 `Pointer`**，鼠标滚轮与触摸板**无法靠 source 区分**（`gpui-ohos/src/ohos/window.rs:3245` 内部算过 `wheel` 标志，但没有传出来）。herdr 只能按 `delta_kind` 分派。
2. 滚轮一档 = 3 行（`Lines`），触摸板是碎像素（`Pixels` + 惯性），**必须累加取整**。
3. 预编辑不出现（G2），拼音只在系统候选窗；herdr 不要做内联预编辑 UI。

## 8. 2026-11-21 编排者实测：uinput 鼠标注入（uitest 的替代）

`uitest uiInput click` 走无障碍树，对 gpui 的 XComponent 窗口完全无效（B4 三次注入 0 事件）。设备侧的 `/bin/uinput -M` 在输入子系统层注入，窗口视其为**真实鼠标**：

```bash
# 一次真实左键单击（起点=终点，20ms 按住）
hdc shell "uinput -M -g 1386 940 1386 940 20"
# 产出（hilog, tag herdr_probe）：
#   herdr-probe click event: count=1 x=410.56 y=201.67 button=Left kind=mouse
# 状态行 click=0 → click=1（backlog/docs/device/capability-page.jpeg 前后对照）
```

可用子命令：`-m dx dy`（相对移动）、`--trace`（平滑移动）、`-d/-u/-c`（按下/抬起/单击，0=左 1=右 2=中）、`-b`（双击）、`-g`（拖拽，零长度即单击）、`-s`（滚轮）、`-q`（查状态，只报 visible/pointerStyle，不报坐标）。另有 `-P`（触摸板）、`-S`（手写笔）。

**限制**：`uinput -M -s <N>` 不产生 `ScrollEvent`（试过 1、3、120 三种幅度，`hilog -x | grep 'scroll event'` 为空）。真滚轮事件在 OHOS 上是一组 `Started(dy=0) → Moved(lines, dy=±3.00) → Ended(dy=0)` 的相位事件，而 uinput 大概只发单条 axis 更新，被 gpui-ohos 丢弃 → **滚轮仍需人手或另找注入方式**，其余（单击、双击、拖拽、右键、按键）都能自动化。

**结论**：人工测试只剩两件真需要手工的事——真滚轮档位、以及需要"看动画/帧率"的观感判定。

## 9. 2026-11-21 IME 策略变更与其对证据脚本的影响

`TASK-1.7.6` 给 gpui-ohos 加了显式输入法模式（`gpui_ohos::ImeMode::{Detached, Attached}`，`src/ohos/ime_policy.rs`，可通过 `PlatformOptions::ime_mode` 或进程级 `set_ime_mode` 设定）。**实测关键差异**：

- `Attached`：HarmonyOS 只把「已提交文本」交给应用，**连 `d` 都不会产生 `KeyDown`**，方向键也被消费（`set_consume_key_events(false)` 无效）。
- `Detached`：按键正常到达（`keydown=1 / commit=0`，无双投递），IME 不参与。

因此探针（`probe/src/lib.rs`）的默认模式已改为 **`Detached`**（终端的第一公民是原始键）；`Ctrl+i` 切到 `Attached` 做 IME 实验。启动时会打一行 `herdr-probe ime mode: Detached`，脚本可用它断言。

**踩到的坑（证据脚本层面）**：能力页第 05/06 行会调用 `open_window` 演示多窗口，**之后窗口焦点归新窗口**，主窗口收不到任何键盘/鼠标注入且**不报错**——表现成 `could not set the debug layer to true`。`scripts/build-probe-hap.sh` 现在在 cap 阶段结束后强制 `aa force-stop` + `aa start` 重启应用再跑 b2/b3/b4。2026-11-21 全量复跑（`--sets cap,b2,b3,b4`）通过。
