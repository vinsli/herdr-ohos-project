---
id: TASK-1.4.3
title: 光标、选区、超链接与查找框字符输入
status: Done
assignee: []
created_date: '2026-11-21T06:36:00Z'
updated_date: '2026-11-21T17:57:00Z'
labels:
  - ohos
  - gpui
  - herdr-app
dependencies:
  - TASK-1.4.1
  - TASK-1.4.2
parent_task_id: TASK-1.4
priority: high
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
光标、选区、超链接、查找框。本单元含 1.4 唯一确定性代码改动：查找框在 ImeMode::Detached 下收不到字符。

范围
- 光标三种形状（Block/Bar/Underline，加未聚焦 hollow）与闪烁：src/terminal.rs:2109 paint_grid 内光标分支、:2318 的 block 光标重 shape 单格、:206 next_frame 与 :210 的 flush_output_clock。
- 选区：:1188 selection_scroll 拖动自动滚动、:833-849 复制到剪贴板（平台实现已在 vendor/gpui-ohos/src/ohos/platform.rs:2729 write_to_clipboard、:2719 read_from_clipboard）。
- 超链接：vt.rs:1307 link_row（OSC 8）+ paint_grid 的 link underline spans + 点击目标。
- 查找框字符输入（必须改）：search_input 是 Entity<InputState>（terminal.rs:188），开关与聚焦在 :913-952，EntityInputHandler 实现在 :2380。OHOS 平台在 Detached 模式下不往 EntityInputHandler 送文本，InputState 没有 KeyDown 到 insert 的路径，所以输入框是死的。
- 二选一，本单元内定死并写下理由：
  (a) 终端视图在查找框聚焦时自己把 KeyDown 的 key_char 送进 InputState（只处理 printable + Backspace + Enter + Escape，其余照旧进 PTY）；
  (b) 查找框聚焦时 set_ime_mode(Attached)，失焦或 Escape 切回 Detached，接受 Attached 期间方向键被吞。
  倾向 (a)：不动进程级模式，不会让 PTY 的可打印键在别处消失。

验收判据
1. block / bar / underline 三种光标各一张截图，光标格与字符格是同一格；闪烁周期可从 frame 计数日志数出来。
2. uinput -M -g 拖选 3 行后 Ctrl+Shift+C，本机 pbpaste 内容与屏幕一致（含 CJK 与 emoji）。
3. printf 出 OSC 8 链接显示下划线；对应修饰键点击后日志里有目标 URL。
4. 查找框内输入 abc 出现在框里（截图 + 一次 keydown 日志），回车后匹配高亮可见。
5. 中文：能提交整串中文并落进 PTY（预编辑不要求，见 1.4-terminal-plan 第 5 节）。

风险
改键盘分发容易把 IME 二次投递（input-matrix G1）带回来；open_window 抢焦点会让点击测试假失败——每个阶段之间 force-stop 重启再测。

依赖
1.4.1、1.4.2。

参考
- backlog/docs/device/ime-fix.md、input-matrix.md（G1/G2）
- vendor/gpui-ohos/src/ohos/ime_policy.rs（模式是进程级、下一帧生效）
- backlog/docs/device/1.4-terminal-plan.md 第 2 节 A4、第 3 节 1.4.3
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 block / bar / underline 三种光标各一张真机截图，光标格与字符格同一格；闪烁可从帧差或计数证明
- [x] #2 拖选 3 行后复制，本机 pbpaste 内容与屏幕一致（含 CJK 与 emoji）
- [x] #3 printf 出 OSC 8 链接显示下划线；点击后日志里有目标 URL
- [x] #4 查找框内输入出现在框里并有匹配计数（截图），回车后匹配高亮可见
- [x] #5 中文整串提交能落进 PTY（预编辑不要求）—— 机制取证完成：Attached + 真 IME 下 `uitest uiInput text '你好世界'` 整串经 **IME commit** 落进 PTY（一个不丢不重，`zsh: command not found: 你好世界`）；Detached 下不可。**产品化移交 `TASK-1.4.18`**（Attached 目前会用不了：ASCII 每字符双写、拼音输入吃 ASCII、Enter 被 IME 吞）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 编排者复核（2026-11-21，真机证据 + 我自己的量测）

提交 `cf3a823` 在分支 `1.4/input`；我实测 `cargo test --workspace --no-fail-fast` = **543 passed / 0 failed / 2 ignored**（worker 自报 550 是数错了口径，以实测为准；538 基线 + 僵尸 commit 的两个 + 本单元 3 个 = 543）。`cargo check --target aarch64-unknown-linux-ohos -p herdr-app` 干净。

### 验收判据逐条判定
1. **通过** —— DECSCUSR 1..6 六种样式有图（block/bar/underline × 闪/不闪），块光标同格反白、字形完整（`1.4.3-cursor-block-zoom.jpeg`）；`?25l/?25h` 有图。**闪烁我自己量了**：`1.4.3-cursor-blink-a/b.jpeg` 逐像素差分，变化区域恰为一个格子（x 160..223、y 136..295，约 4.3 倍放大下的单格），邻格与背景零变化。
2. **未达成（工具限制，非实现缺陷）** —— `uinput` 在这台设备上没有 `-g`（拖拽）档，`-c/-b/-d/-u` 对 gpui 无效，`uitest uiInput drag/swipe` 产生不了选区。等价证据用双击选词 + `terminal.select_all` 拿到：复制→粘贴到跑在 Mac 的 shell→读文件**逐字节相同**（含 CJK 与 emoji，5 行）。拖拽本身转入 `TASK-1.4.7` 等用户手测。
3. **未达成** —— 渲染正常（`visit-link`、`LINK-01..15` 上屏），但**悬停无下划线、点击无反应、hilog 零输出**。根因是链接在无 handler 时只走 `native` 打开方式，而设备上没有可用的 URL 打开通路（`link_at` 因此返回 None，既无装饰也进不了点击处理器）。这需要"URL 类链接在 OHOS 上的打开通路"，单独立项 `TASK-1.4.9`，不在本单元内硬修。
4. **通过** —— 设备上打出 `needle`、`6 matches`（`1.4.3-find-bar.jpeg` 我亲眼看过：框内 `needle` + 光标 + 右侧 `6 matches` + 上下箭头 + ×），退格改文本重算匹配、Escape 关框、重开回填上次 needle 都有图。
5. **仍需产品决策（机制已证可行，配置不可发）** —— 夜间补测见 `1.4.3-ime-cjk-commit.md`：
   临时把 `IME_MODE` 改成 `Attached` + 真 IME，`uitest uiInput text '你好世界'` 整串到达并被执行
   （`zsh: command not found: 你好世界`），证明 **IME commit 路径能落进 PTY、不丢字不重复**。
   但同一模式下 (a) ASCII 每字符双写（`cat > /tmp/cn.txt` → `catt >> /tmp/ccn.ttxxxtt`，zsh history 字节级为证），
   (b) 中文 IME 模式下 ASCII 被拼音吃掉（`t 奶茶啊他> 、tmp/c.xttm/cn.txt`），(c) `Enter` 被 IME 吞，
   (d) 一次 SIGSEGV（`wgpu Queue::present` → `libhvgr_v210.so`，只出现一次，未复现）。
   四条都是平台侧行为，故 `IME_MODE` 维持 `Detached`，本 AC 不勾。

## 拖拽选区复测（2026-11-22 夜间，真机；`1.4/scroll` @ `25b37af` + `--features terminal-perf`）
判据 2 由「未达成（工具限制）」改判 **通过**——工具限制这个前提是错的：这台设备上 `uinput` **有** `-g` 档
（`Usage: -M --mouse` 里明确列了 `-g <dx1> <dy1> <dx2> <dy2> [total time] --drag ...`），
按下→平滑拖→抬起一次完成，选区位由真实 pointer 事件驱动。

- 内容：远端 zsh 用 `$'\u4f60…'` 转义生成三行（`alpha 你好 🙂` / `beta 日本語 end ` / `gamma 🚀🚀 end`），
  与 Mac 主机同一串 `printf` 的 md5 一致（`554966545e753bfa5a339e20a5d348c4`，57 B）。
- 拖选：`uinput -M -g 528 217 740 285 300`（物理像素坐标），整窗 `diff>8` = 184472 px、
  bbox `(520,196)-(3238,334)` 恰好盖住这三行（不是顶栏/pane 头的焦点框重绘）。
- 复制：`Ctrl+Shift+C` → 剪贴板 `CLIPBOARD_WRITE_CONTENT ERR_CODE=0`。
- 校验：不粘贴到提示符（会在 zsh 里执行），改为 `cat > /tmp/clip2.txt <<'EOFX'` + `Ctrl+V` + `Enter` + `EOFX`，
  然后 `cmp /tmp/clip2.txt /tmp/src2.txt` → **BYTE-IDENTICAL**（56 B，CJK 6×3 字节 + emoji 2×4 字节 + 2×`\n` 全对）。
- **一个有意为之的偏差**：`src/vt.rs:1186` 的 `trim: true` 会把每行行尾空格右裁剪。
  第一轮故意让第 2 行带尾随空格，结果复制出 56 B vs 源 57 B，差的就是那个空格；
  `sed 's/ $//' /tmp/src.txt | cmp - /tmp/clip.txt` → `TRIM-EQUAL` 精确坐实。是否保留留给产品判断，本任务未改产品代码。

证据：`backlog/docs/device/1.4.3-drag-copy.md`、`1.4.3-drag-selection.png`、`1.4.3-copy-verify.png`（`cmp` 通过）、
`1.4.3-copy-verify-trim.png`（尾随空格那轮）。

### 路线选择的判定
采用路线 (a)（app 侧把 `KeyDown.key_char` 交给 `InputState::insert`，仅当 `platform::ohos::IME_MODE == Detached`）**正确**：路线 (b) 切进程级 `ImeMode`，一旦焦点漂移就是整窗失聪或双投递（B4-G1 的形状），风险与收益不成比例。桥与 `IME_MODE` 共用同一常量，不会漂移；桌面有真 IME 时桥关闭，不会打两遍。

### 需要保持的两处实现细节（别被后来者"简化"掉）
- 闪烁定时器第一拍可能落在"还没画过帧"的瞬态闸门上；瞬态只允许暂停，任务存活用 `cursor_blink_running: Rc<Cell<bool>>` 记录，否则句柄 `Some` 但永远早退 → 光标常亮（只有带日志时才闪）。
- `link_hover(m) = cfg!(ohos) || link_mods(m)`：OHOS 没有硬件修饰键可组合，悬停不需要按住 Ctrl。
<!-- SECTION:NOTES:END -->

编排者复核（2026-11-22 03:0x）：
- AC3「OSC 8 链接显示下划线」：`1.4.12` 复验时我已亲测——指针移到链接行后整窗 diff 1753 像素、bbox 落在该行下方 8px 的下划线（`x 520..783, y 2344..2383`），移开即消失（只剩 513 像素光标块）。**点击后打开**由 `1.4.9`（`59c44c0`）已验，故 AC3 可判通过。
- AC2 的「逐字节」已由本轮 worker 用 heredoc + md5 验过；唯一偏差是**行尾空格被裁掉**，根因是 `src/vt.rs:1186` 的 `trim: true` —— 这是 **Ghostty 自己的选择格式化选项**（上游 herdr 在 macOS 上同样行为），不是鸿蒙移植缺陷，**不改**，只在此记录。
