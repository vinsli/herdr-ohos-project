# B3 — 固定单元格网格（80x24 终端渲染）真机验证

> 任务：在真机 HarmonyOS PC 上，用 `gpui-ohos` 自写一个 80x24 固定单元格网格，
> 判据是**「单元格对齐 + 颜色正确」**，不是「看起来像个终端」。
>
> 约束（本文件遵守）：不修改 `/Users/zhongyuan.li/Documents/github/gpui-ohos` 的任何文件；
> 所有新代码落在本仓库的 `probe/` + `scripts/build-probe-hap.sh`。

- 日期：2026-11-20
- 设备：`45N0225614000270`（HPR-W72，2in1，API 26，scale_factor 1.8）
- 结论：**通过（有条件）** → 见第 11 节三选一：**「可直接用」**，附 3 个已定位的缺口与量化修法

---

## 1. 交付物

| 文件 | 内容 |
| --- | --- |
| `probe/src/vt.rs` | 自写 VT 网格模型（80x24、SGR、宽字符、滚动、脏行），非 ghostty-vt，理由见第 3 节 |
| `probe/src/lib.rs` | 度量 → 布局 → 绘制全链路：单元格测量、行缓存、两种文字模式、debug 网格层、块光标、hilog 打点、平台 `layout_grid` 对照 |
| `probe/Cargo.toml` | 新增 `image` / `smallvec`（`RenderImage` 需要），新增 `grid` feature（`gpui-ohos/grid`） |
| `scripts/build-probe-hap.sh` | B2 流程不变，新增 B3 证据流：关/开 debug 层各截一张 + 5 张连续滚动帧 + 过滤后的 hilog |
| `backlog/docs/device/b3-grid.jpeg` | 真机截图，debug 层关闭（纯渲染结果） |
| `backlog/docs/device/b3-grid-debug.jpeg` | 真机截图，debug 层开启（每格 1 物理像素边框 + 每 10 列/每 5 行加重） |
| `backlog/docs/device/b3-scroll-01..05.jpeg` | 连续 5 帧（间隔 1 s），用于判断撕裂 |
| `backlog/docs/device/b3-hilog.log` | 过滤后的 hilog（56 条 frame、度量、逐列坐标、glyph 探测、layout_grid 对照） |

---

## 2. 判定方法

「对齐」不靠肉眼说「看着挺齐」，用三条互相独立的证据：

1. **逐列坐标的小数部分**：每列 x 的 *device px* 是否有小数累积。终端里常见病是
   「每列差 0.3 px，第 40 列就串位」。日志逐列打印 `col=N x=… x_dev=… frac=…`。
2. **单 run vs 单格成形的对照**：把 `"0123456789"×8` 当成**一个** shaped run 量一次宽度，
   与 `80 × cell_w` 对比。`drift_dev` 就是「整行一次成形」的累积误差。
3. **物理像素网格层**：每格画 1 物理像素边框（`1.0/scale` 逻辑像素），每 10 列/每 5 行加重。
   字形的边缘必须落在边框上，`|` 这类参照字符必须压在加重的列线上。

---

## 3. VT 模型：为什么不是 ghostty-vt

任务允许「优先 ghostty-vt（`herdr-core-ohos`），否则等价的纯网格模型，但必须在笔记里说明选型与原因」。

选了**手写纯网格模型**（`probe/src/vt.rs`，约 500 行），原因：

- `ghostty-vt` 目前需要 **Zig** 工具链构建，而 `herdr-core-ohos` 里 `vendor/ghostty` 子模块是**空目录**；
  在「不改 gpui-ohos、不引外部工具链」的前提下，直接把 ghostty-vt 塞进探针会引入一个与本次判据无关的构建风险。
- B3 要验证的是 **GPUI/OpenHarmony 的渲染侧能力**（对齐、颜色、宽字符、撕裂），
  与 VT 解析器是两件事。手写模型只要能产出「每格一个字符 + 一个 SGR 状态」就足够，
  而且能保证语义受控（不会有隐藏的换行策略干扰对齐判定）。

手写模型具备：`Cell{ch,width,fg,bg,bold,reverse,underline}`、`Row{cells,version}`、
`Grid{rows: Vec<Rc<Row>>, top, cx, cy, pen}`、`scroll_up()`（环形 `top`，只让底部一行新建 Rc）、
`feed(&str)`（CR/LF + `CSI m/H/J/K`，SGR 支持 0/1/4/7/22/24/27/30-37/39/40-47/49/90-97/100-107）、
`char_width()`（EAW + emoji 区间 = 2，制表符框线 = 1）。
每一行都带 `#NNNN` 行号标签 —— **撕裂/丢帧一眼可见**（行号不连续就是证据）。

行缓存用 `Rc<Row>` + `row.version`（`row_mut` 自增）做键，滚动时 24 行里只有 2 行需要重新成形。

---

## 4. 单元格度量（真实日志）

```
fit: ratio_w=0.6000 line_ratio=1.3620 by_width=23.00 by_height=19.23 font_size=19 available=1104.2x628.4
metrics: font="Noto Sans Mono" font_id=FontId(0) font_size=19.00 scale=1.8000 em_dev=34.0
         cell_w=11.6667 cell_h=26.1111 cell_w_dev=21.0 cell_h_dev=47.0 asc_dev=36.56 desc_dev=-10.02
font resolved: family="Noto Sans Mono" font_id=FontId(0)
         advances=[('i',9.6),('M',9.6),('W',9.6),('.',9.6),('0',9.6)] monospace=true
metrics: grid_w=933.33 grid_h=626.67 window_w=1112.22 window_h=704.44
         80cell_minus_window=-178.89 shaped80_dev=1641.60 expected80_dev=1680.00
         drift_dev=-38.40 drift_per_col=-0.4800 cjk_adv_dev=34.20 cjk_over_cell=1.6286 emoji_adv_dev=42.58
```

| 量 | 值 | 说明 |
| --- | --- | --- |
| `cell_w` | 11.6667 逻辑 = **21 物理 px** | `advance(' ')`×字号，四舍五入到整物理像素 |
| `cell_h` | 26.1111 逻辑 = **47 物理 px** | `(ascent − descent)×1.0`，`descent` 为负，不能相加 |
| `em` | 34 物理 px（`em_dev`） | 字号 × scale |
| 80 列 | 1680 物理 px | 窗口 2002 物理 px 宽 → 余 322 px（=178.89 逻辑），居中 |
| 24 行 | 1128 物理 px | 可用高 1268 − 头部 68 逻辑 |
| 字体 | Noto Sans Mono，`i/M/W/./0` 前进宽度全为 9.6 px @16 → **真等宽** ✓ | 若不是等宽，后面所有格子全部作废 |

**踩过的坑**：gpui 的 `descent()` 返回**负值**（`desc_dev=-10.02`）。一开始写 `cell_h=(asc+desc)`
得到 38 物理 px < `ascent` 40.41，字形溢出到下一行（截图上看像「行数多了」）。改成 `asc − desc` 才正确。

窗口尺寸：`WindowBounds` 在这一层被当作**物理像素**解释 —— 传 `px(content_rect.width)=2002`
得到的窗口正好是 2002/1.8 = 1112.22 逻辑宽，即铺满。若按逻辑像素传会只有一半大。

---

## 5. 对齐证据

### 5.1 逐列坐标（无小数累积）

```
col=0  x=85.556  x_dev=154.00  frac=0.0000
col=1  x=97.222  x_dev=175.00  frac=0.0000
col=79 x=1006.667 x_dev=1813.00 frac=0.0000
col=80 x=1018.333 x_dev=1834.00 frac=0.0000
```

相邻列恒为 **21.00 物理 px**，`frac` 全为 0 —— 每列边界都落在整物理像素上，
不存在「0.3 px 漂移、越往右越歪」。原因是每格的 x 由**模型**算（`col × cell_w`），
不是由字形前进宽度累加。

### 5.2 整行一次成形 vs 单格成形（关键对照）

`shaped80_dev=1641.60` vs `expected80_dev=1680.00`：把 80 个字符当**一个 run** 成形，
整行比格子总宽**短 38.40 物理 px**（`-0.48 px/列`）。若 herdr 照搬现在的「合并同色 run 再成形」，
第 80 列会串位 38 px（约 2 格）—— **必须按格成形，或改用第 10 节的 `layout_grid`**。

### 5.3 物理像素网格（`b3-grid-debug.jpeg`）

- 每格 1 物理 px 细边框 + 每 10 列/每 5 行加重线；
- ASCII 折磨行（`|` 在第 10/20/…/70 列）：`|` **压在**加重的列线上，不左不右；
- `#NNNN` 行号在整幅网格上连续（#0032→#0034→…→#0048），既无重复也无断号。

---

## 6. 颜色 / 反显 / 粗体 / 下划线 / 块光标

全部由真实 SGR 驱动（`\x1b[3Xm` / `\x1b[4Xm` / `\x1b[7m` / `\x1b[1m` / `\x1b[4m`），
不是画死色块：

- 16 种前景、16 种背景逐个渲染，亮/暗可区分；
- 反显（`REVERSE VIDEO` / `REVERSE RED` / `REV-BG`）正确交换 fg/bg；
- 粗体 + 下划线同时出现正确；
- 块光标 = 用 `default_fg` 画一格方块 + 用 `default_bg` 画其中的字形（右下角可见白色方块）。

---

## 7. 中日韩宽字符

- `你好世界` 正好占 **8 格**（截图可数），emoji/日文/汉字段落都在预期列上；
- 宽字符前进宽度 `34.20` 物理 px = **1.6286 格**（格子跨度 42 px）；
- 因此**列不会错位**（位置由模型给），但**字形墨迹比它的 2 格盒子窄 7.8 px**，
  右侧留下可见空隙，整行看起来「字距偏松」。

修法（不需要自绘）：宽字符在某 2 格内的水平偏移取 `(2×cell_w − advance)/2`，约 10 行代码。
是否值得取决于排版审美 —— 现在的位置是「对齐正确、观感偏松」。

---

## 8. Emoji：**唯一真正坏掉的能力**

### 8.1 症状

- emoji 行（`🙂🙂 | 🚀 | 🙂😀🙃 | 😀 | 🙂`）只有**彩色背景**，**没有任何墨迹**；
- 状态行 `emoji=` 后面是空白（本该显示 🙂）；
- 头部字形测试行里 `★ ✓ → 𝕏` 能画，但 `☀`、`𝄞` 和所有 emoji 都画不出来；

### 8.2 定位数据（说明「不是 fallback 没命中、也不是没字形」）

```
glyph '🙂' u+1f642: advance_dev=42.58 cells=2.0278 shaped_glyphs=1
                    glyph_ids=[923] is_emoji=[true] notdef=false runs=1 fallback_font=Some(FontId(2))
glyph '你' u+4f60: advance_dev=34.20 cells=1.6286 shaped_glyphs=1
                    glyph_ids=[7824] is_emoji=[false] notdef=false runs=1 fallback_font=Some(FontId(1))
```

- 字形**存在**（`glyph_id=923`、`notdef=false`），fallback 字体命中了（`FontId(2)`）；
- 成形层已经把它标成 `is_emoji=true`，也就是说渲染侧会走 **RGBA 图集**分支；
- 结果却是零墨迹 → 问题在**彩色字形栅格化/图集/混合**这条路径，不在整形或字体匹配。

相关代码（只读检查，未修改 gpui-ohos）：

- `gpui-ohos/src/ohos/text_system.rs:1118` `glyph_is_emoji()` —— 只有 `loaded.has_color_glyphs`
  为真、且 raster 出来的 `SwashContent::Color` 才返回 true；
- `gpui-ohos/src/ohos/text_system.rs:1075` `rasterize_glyph()` 里 `if params.is_emoji { pixel.swap(0,2) }`（BGRA 交换）；
- `gpui-ohos/src/ohos/text_system/grid.rs:180` `layout_grid` 用自己的 `run.font_id` 再判一次。

### 8.3 三个修法（量化）

| 修法 | 工作量 | 风险 | 说明 |
| --- | --- | --- | --- |
| A. 修 gpui-ohos 彩色分支 | 0.5–2 人日（需先定位） | 中，要动上游仓库 | 先验证「设备字体是否真被识别为彩色字体」：`TextSystem::add_fonts()` 注册一份 NotoColorEmoji，若 emoji 正常则问题在设备字体探测；若仍空白则问题在图集/混合，可对照 `rasterize_glyph` 与 mask 路径的图集尺寸 |
| B. 自己把 emoji 当图片画 | **150–250 行** | 低 | 探针已证明 `RenderImage` 能正常显示（右上角色板图）。每个 emoji rasterize 一次成 40×40 RGBA，缓存后按 `Op::Image` 贴到格子里；完全绕开坏掉的 RGBA 图集 |
| C. 画占位方框 | 10 行 | 极低 | 老式终端的做法，功能上「不闪不串格」，但没有视觉信息 |

**注意**：`layout_grid` 的返回里 emoji 的 `is_emoji` 全是 `false`（见 10.3），所以修 emoji 不能依赖平台 shaper 的这个标志。

### 8.4 待确认

`ts.all_fonts()` 在本设备返回**空列表**（`total_fonts=0`），所以「设备到底装了哪些字体、
哪个是彩色 emoji 字体」目前只能靠族名解析间接确认（`Noto Sans Mono` → `FontId(0)` 成功、真等宽）。
要彻底定位 8.2，需要注册自带字体做 A/B（`TextSystem::add_fonts`）。

---

## 9. 撕裂与脏行重绘

`b3-scroll-01..05.jpeg` 是连续 5 帧（每 tick 滚 1 行；`snapshot_display` 自身耗时 
使两张截图的实际间隔约 1.5 s）。实测：在标签列附近，scroll-01 与 scroll-05 的同一块内容
（`0123…`数字行 → 标尺 → `#0058` → `16 bg`）整体**上移了约 285 物理 px = 6 行**，
而块内的行序完全不变 —— 即**整块位移**，不是「上半帧新、下半帧旧」。

诚实说明：`snapshot_display` 抓的是合成器输出的**一帧**，所以这组截图能证明
「一帧内部网格自洽（`#NNNN` 行号连续、无重影）」，但不能单独证明扫描输出级的 tearing。
能证明的是：每 tick 只重画脏行、缓存命中 22/24 行、帧间位移整行对齐、无半帧混排。

```
frame 0  dirty_rows=0..=23  shaped_rows=24 cached_rows=0  bg_quads=324 texts=909 prepaint_ms=19.00 paint_ms=7.08
frame 1  dirty_rows=0..=23  shaped_rows=0  cached_rows=24 bg_quads=324 texts=909 prepaint_ms=0.52  paint_ms=1.40
frame 2  dirty_rows=23..=23 shaped_rows=2  cached_rows=22 bg_quads=324 texts=854 prepaint_ms=2.89  paint_ms=1.67
frame 55 dirty_rows=23..=23 shaped_rows=2  cached_rows=22 bg_quads=355 texts=940 prepaint_ms=2.92  paint_ms=5.14
```

- 滚动一帧只重成形 **2 行**（新写入行 + 光标所在行），其余 22 行命中缓存；
- 空闲帧 `shaped_rows=0`（全部命中），`prepaint 0.49–5.84 ms`、`paint 1.44–7.00 ms`；
- 每帧约 **838–973 个 text op + 324–404 个 quad**（`mode=cell`，每格一次成形）。

没有观察到撕裂或半帧混排。判断依据是行号标签的连续性与块的整体位移，不是「看着不闪」。

---

## 10. 平台自带的固定网格 shaper（`grid` feature）对照

gpui-ohos 有一个非默认 feature：`grid = ["dep:harfrust"]`，提供 `FontCatalog::layout_grid()`
（`src/ohos/text_system/grid.rs:124`），输入是「文本 + 每格 byte/column/width + runs + 可选 VT 断点」，
输出 `LineLayout`。它是**为终端网格写的 shaper**，值得量一下而不是假设。

### 10.1 接入方式（不改 gpui-ohos）

```rust
// 只能从 PlatformServices 拿到 catalog，WindowTextSystem 上没有
let services = gpui_ohos::PlatformServices::try_new(app, PlatformOptions::default())?; // { platform, fonts }
FONT_CATALOG.with(|s| s.replace(Some(services.fonts.clone())));
let request = gpui_ohos::GridLayoutRequest {
    text, cells: &[GridTextCell { byte_index, column, width }], runs: &[run],
    shape_breaks: None, line_metrics: Some((ascent, descent)),
    base_font: &font, font_size, cell_width, scale_factor: 1.8,
};
let layout = catalog.layout_grid(&request)?; // LineLayout：runs[].glyphs[].position
```

### 10.2 实测（真机日志）

```
grid "0123…": runs=1 glyphs=80 width=933.3334 width_dev=1680.00 expected_dev=1680.00 max_pos_err_dev=0.0000
grid "A你B🙂C": runs=1 glyphs=5  width=81.6667  width_dev=147.00  expected_dev=147.00  max_pos_err_dev=0.0000
```

**整行一次成形，位置误差 0.0000 物理 px**，宽度精确等于 `格子数 × cell_w`。
这比探针现在「每格一个 ShapedLine」便宜得多：一帧 24 次成形而不是 900 次 text op。

### 10.3 但它的 emoji 标志不可靠

同一批 glyph，`layout_grid` 返回 `is_emoji=[false,false,false,false,false]`，
而普通 `shape_line` 对同一个 🙂 返回 `is_emoji=[true]`。
原因：`grid.rs:180` 用 **run 解析出的 `font_id`** 再调一次 `glyph_is_emoji`，与整形时的 fallback 选择不一致。
所以：**布局可以用 `layout_grid`，emoji 判定不要用它**。

---

## 11. 三选一结论

> 选项：① 可直接用 ② 需自绘 glyph atlas ③ 不满足

**选 ①「可直接用」**，理由与前置条件：

| 判据 | 结果 | 证据 |
| --- | --- | --- |
| 80x24 固定单元格 | ✅ 精确 | 每列 21 物理 px、`frac=0`、`#NNNN` 连续（§5.1/§5.3） |
| ANSI 16 色 / 反显 / 粗体 / 下划线 / 块光标 | ✅ | §6 截图 |
| 宽字符占 2 格且不串列 | ✅（墨迹偏窄） | §7，`cjk_adv_dev=34.20` vs 42 px |
| 撕裂 | ✅ 无 | §9，5 帧行号连续 |
| emoji | ❌ | §8，`is_emoji=true` 但零墨迹 |

必须先做的三件小事（合计约 **1.5–3 人日**）：

1. **emoji**：优先「当图片画」（150–250 行，绕过坏掉的彩色图集）；同时向上游报 bug（§8.2 有精确行号）。
   如果要彻底修根因，先做 §8.4 的字体 A/B 实验定位。
2. **按格/按行成形策略**：不要整行合并 run 后一次成形（会累积 −0.48 px/列）；
   要么按格成形（探针现状），要么开 `grid` feature 用 `layout_grid`（0 误差、24 次成形/帧）。
3. **宽字符居中**：`(2×cell_w − advance)/2` 偏移，约 10 行（观感问题，非对齐问题）。

**为什么不是 ②「需自绘 glyph atlas」**：自绘图集要 800–1200 行（atlas 分配/上传/批量 quad/clip/缓存/调试），
而且**仍然**要自己解决彩色 emoji 的栅格化（再 +200–300 行）——而 gpui 的文字路径本来就把普通字形栅格化好了，
唯一坏的是彩色那一条分支。②的收益（性能/像素级控制）可以用 `layout_grid` + 行缓存拿到，不需要重写文字渲染。

**什么情况下会变成 ③**：如果产品要求「彩色 emoji 必须由文字渲染路径直接输出，且不接受图片化、
也不接受上游修复」，那时才不得不自绘。

---

## 12. 复现

```bash
cd /Users/zhongyuan.li/Documents/github/herdr-ohos-project

# 1. native（必须指定 nightly-2026-11-12，默认 nightly 会在 pathfinder_simd 触发 ICE）
export PATH="$HOME/.cargo/bin:$PATH"
export RUSTUP_TOOLCHAIN=nightly-2026-11-12
export OHOS_NDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony
(cd probe && ohrs build --arch arm64 --release)

# 2. HAP + 装机 + 启动 + 全部证据（幂等；B2/B3 证据一次抓完）
./scripts/build-probe-hap.sh --skip-native

# 只看 B3 证据并重抓 hilog
./scripts/build-probe-hap.sh --skip-native --skip-build
```

探针内快捷键：`d` 切 debug 网格层，`r` 切「按格成形 / 按 run 成形」，`空格`/`回车` 手动滚一行，点击也滚一行。
hilog 标签：`herdr_probe`（`hdc shell hilog -b I -T herdr_probe`）。

---

## 13. 遗留问题

1. emoji 根因未定（§8.2 已缩到「彩色栅格化/图集」这条分支）；需要 `add_fonts` 注册自带彩色字体做 A/B。
2. `ts.all_fonts()` 在本设备返回空 → 无法枚举字体；族名解析可用（`font resolved` 一行证明了等宽）。
3. `layout_grid` 只在「测位置」层面验证过，还没接成绘制路径（要做的话是 mode=grid：一次成形 + 按 run 画）。
4. 一帧 900+ text op 是「按格成形」的代价；真实终端（herdr lg）应改用 `layout_grid` + 行缓存。
5. 未测：60 fps 连续滚动、滚动区域之外的局部位图更新（图片/选中高亮）。
