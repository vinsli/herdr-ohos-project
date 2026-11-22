# G2 成形策略定案：`layout_grid` vs `with_cell_positions` vs 逐格 shape

任务：TASK-1.7.2（gate 第 2 项）。目标是把"herdr 的终端网格在 HarmonyOS 上怎么成形"钉死，
不留"先跑起来再说"的模糊地带。原始逐列数据见同目录 `shaping-probe.log`。

- 设备：45N0225614000270，3296x2472，density scale 1.8
- 探针：`probe/`（`com.herdr.probe`），本轮新增四条成形路线与度量矩阵，可重复跑
- 判据（任务书）：|实测列位置 − (`x0 + col*cell_w`)| ≤ **1 物理像素**，147 列逐列检查；
  出现累计漂移即 fail。判定由探针自己算，不靠肉眼看截图。

---

## 0. 结论

**选路线 b：保留 `shape_line` + `with_cell_positions` 逐格对齐（herdr 现有 fork 的路子），
1.4 里把"每格 x 表"补严。**

一句话理由：它在真机上和平台内建的 `layout_grid` 拿到**完全同等**的精度（12 行 × 147 列
max_dev=0.00、drift=0.0000），但增量只是 herdr 树内已有的补丁加一张 byte→x 表，不需要
herdr-app 去构造平台内部的 `FontCatalog`，帧成本也和路线 a 同量级（6.45 vs 6.06 ms）。

| 路线 | 精度（147 列） | 矩阵内容帧耗时 | 结论 |
| --- | --- | --- | --- |
| 基线：整行一次 `shape_line`，不对齐（**现状**） | 8/12 行超差，最差 −5.19 px/列，累计 −374 px | 3.83 ms | **否**（就是当前 bug） |
| a：`gpui-ohos` grid feature（`layout_grid`） | 12/12 行 0.00 | 6.06 ms | 备选 |
| b：`shape_line` + `with_cell_positions` | 12/12 行 0.00 | 6.45 ms | **选它** |
| c：逐格 shape（每格一个 `ShapedLine`） | 12/12 行 0.00 | 7.71 ms（满屏 29.5 ms） | 否（性价比） |

---

## 1. 怎么测的

探针每帧把每个单元格"实际被摆到哪个物理像素"打出来，一行 16 列，然后对该行做判定：

```
colpos: mode=grid row=0 chunk=0/10 0=7.00 1=24.00 2=41.00 ...
colerr: mode=grid row=0 cols=147 x0_dev=7.00 cell_w_dev=17.00 max_dev=0.0000
        mean_dev=0.0000 last_dev=+0.00 drift_per_col=0.0000
        monotonic=false over_tol=0 tol=1.0 pass=true
colrow: row=0 cells=147 text="++++++++++++++++++++++++++++++++..."
```

- `x0_dev / cell_w_dev` 都是由平台 `measure_text` 实测的物理量（`x0_dev=7.00`、
  `cell_w_dev=17.00`、`cell_h_dev=39.00`、`scale=1.8`、`em_dev=29`）。
- 判定用的是**放置坐标**（pen 位置），不是截图里的墨迹：墨迹 = pen + 该字形固定的
  left side bearing，bearing 是常量、不影响逐列对齐，而漂移会被 pen 完整刻画。
  （截图法试过：JPEG + 连通域在 147 列上无法干净切出一行——窗口在右下角、底部有全宽
  亮条、相邻行渗色；见 §9。这正是任务书要求"打坐标而不是看图"的原因。）
- `monotonic=false` 且 `max_dev=0` 表示列位置严格等于格线、没有单调增量，不是异常。
- 模式 c（逐格 shape）只对**非空格子**上报（空格没有 piece），所以它的 `cols` 数比其他
  路线小；这是度量口径差异，不是漏测。

## 2. 度量矩阵（12 行，`probe/src/vt.rs` 的 `matrix_line`）

| # | label | 内容 | 要压住的点 |
| --- | --- | --- | --- |
| 0 | ascii-1run | 147 个 `+`，单 run | 最纯粹的等宽漂移 |
| 1 | ascii-3col-runs | 同样 `+`，每 3 格换色 → 多个 run | run 边界是否重置锚点 |
| 2 | cjk-wide | 73 个 `你` | 宽字符 2 格 vs 实际 advance |
| 3 | digits | 0-9 循环 | 与 0 号对照 |
| 4 | mixed | `A你B中C文D汉\|x` | ASCII/宽字符交替、byte offset 跳变 |
| 5 | combining | `e` + U+0301 + 空格 | 组合符不吃格，但占 byte |
| 6 | emoji | `🙂 ` 重复 | emoji 走 fallback 字体 |
| 7 | tabs | `c{n}\t` | tab 到 8 列停靠 |
| 8 | r-align-num | 右对齐数字 | 前导空格 + 数字 |
| 9 | herdr-hl | `let x = foo(42); ` 带高亮 | 模拟 herdr 语法着色（7 run / 17 列） |
| 10 | letters | A-Z 循环 | 与 0 号对照 |
| 11 | ruler | 数字 + 每 10 列 `|`，反显 | 标尺行，肉眼辅助 |

`colrow` 行会把它从探针自己的 vt 模型里读回来，确认行号与内容对应（见 §9 的踩坑）。

## 3. 逐列结果

147 列全量坐标在 `shaping-probe.log`；下表是每行判定（物理像素）：

| 行 | label | 基线 run | cellpos | grid | cell |
| --- | --- | --- | --- | --- | --- |
| 0 | ascii-1run | **+41.00 / +0.2808/列 / 141 列超差 ✗** | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |
| 1 | ascii-3col-runs | +1.00 / +0.0068 / 0 ✓ | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |
| 2 | cjk-wide | **−374.00 / −5.1944/列 / 72 列超差 ✗** | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |
| 3 | digits | **+41.00 / +0.2808 / 141 ✗** | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |
| 4 | mixed | **−201.00 / −1.9327 / 103 ✗** | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |
| 5 | combining | **+41.00 / +0.2808 / 141 ✗** | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |
| 6 | emoji | **+105.00 / +1.0825 / 97 ✗** | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |
| 7 | tabs | +1.00 / +0.0068 / 0 ✓ | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |
| 8 | r-align-num | +1.00 / +0.0068 / 0 ✓ | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |
| 9 | herdr-hl | +1.00 / +0.0068 / 0 ✓ | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |
| 10 | letters | **+41.00 / +0.2808 / 141 ✗** | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |
| 11 | ruler | **+2.00 / +0.0137 / 43 ✗** | 0.00 ✓ | 0.00 ✓ | 0.00 ✓ |

（格式：`末列偏差 / 每列漂移 / 超差列数`。基线列的 +0.28 与 B3 记录的 fs16 +2.9384 同号同量级，
B3 的 fs19 −0.48 是另一个字号的符号相反例子——漂移随字号变号，说明它来自 shaper advance
与 `cell_w` 的差，不能靠调常量修掉。）

## 4. 机制：为什么差这么多

- **基线（现在 herdr 的做法）**：整行一次 `shape_line`，然后 `ShapedLine::paint()`。x 由 shaper
  的 advance 累加得到，和 `cell_w` 无关。Noto Sans Mono 的 advance 与 `round(9.4444*1.8)=17`
  每列差 0.28 px，147 列累计 41 px；CJK 的 advance 是 28.80 而两格是 34，每列差 5.19 px，
  73 个宽字符累计 −374 px。这正是 herdr 在 OHOS 上"越往右越歪、中文更歪"的根因。
- **b `with_cell_positions`**：把每格起始 byte offset 映射成 `col*cell_w`，用
  `partition_point(|(index,_)| *index <= glyph.index)` 找到该 glyph 所属的格，把该格**首个**
  glyph 拉到格线、同簇其余 glyph 保持相对偏移（`cluster` 状态跨 run 保留）。于是每列都是
  精确格线，簇内 glyph 相对关系不破。
- **a `layout_grid`**：平台侧 harfrust 逐 run 成形，但每个 glyph 的 x 用
  `cell_width*(anchor_column + origin) + px(x - anchor_x + rounded(offset))` 重算，同样是
  "按列锚定"，且 `LineLayout::width` 直接等于 `columns * cell_width`。因此精度与 b 相同。
- **c 逐格 shape**：每格单独 `shape_line`，天然落在格线，但一帧的文本项 = 非空格数
  （满屏 35 行密排时实测 3478 个，而按样式合并 run 只有几百个），代价最高。

## 5. 帧耗时（147×35，105 ms 帧预算）

矩阵内容（12 行度量行，glyphs=1599）：

| 模式 | cached prepaint/paint/total | force_full prepaint/paint/total | 一帧 draw 项 |
| --- | --- | --- | --- |
| cell (c) | 3.70 / 4.01 / **7.71** | — | texts=1257 |
| run（基线） | 2.08 / 1.75 / **3.83** | 4.35 / 2.34 / 6.69 | texts=252 |
| cellpos (b) | 2.54 / 3.91 / **6.45** | 6.51 / 4.21 / 10.72 | glyphs=1786* |
| grid (a) | 3.24 / 2.82 / **6.06** | 7.06 / 4.12 / 11.18 | glyphs=1786* |

演示内容（35 行滚动，glyphs=1786）：

| 模式 | cached total | force_full total |
| --- | --- | --- |
| cell | 9.82 | 15.83 |
| run | 3.72 | 7.54 |
| cellpos | 7.21 | 11.93 |
| grid | 7.66 | 13.30 |

\* b/a 两条路线的逐 glyph 绘制数包含空格的 glyph（空格也有 glyph id），所以比 c 的文本项数略多。

补充：矩阵 35 行全填满时（`load_matrix` 修复前的一轮，texts=3478）cell 模式
prepaint 中位 19.99 ms、paint 9.52 ms，**≈29.5 ms/帧**——即路线 c 的成本随"非空格数"线性上涨，
滚动重绘场景会吃掉 30% 帧预算；b/a 在同样内容下不到它的一半。

## 6. 决定与理由

**采用路线 b（`with_cell_positions`），理由按权重排序：**

1. **精度已达标且是"每格精确"而不是"平均对"**：12 行 × 147 列 max_dev=0.00，包含组合符、
   宽字符、emoji、多 run、tab。任务书要求的 1 物理像素判据满足，且没有累计漂移。
2. **增量最小**：`herdr-app/vendor/gpui-pre` 里补丁已存在，三处调用点
   （`herdr-app/src/terminal.rs:2061`、`:3722`、`:3775`）已经成形，1.4 只需把每格 x 表补严。
   路线 a 则要在 herdr-app 里换成"逐 glyph 画"的新绘制路径（见 §7 的 `ShapedLine` 限制）。
3. **不引入新的平台耦合**：`layout_grid` 挂在平台侧的 `FontCatalog` 上，herdr-app 要拿到它
   得走 `PlatformServices::try_new(...)`（B3 §10.1 记录的取法）；b 只依赖 gpui 自己的
   `LineLayout`/`ShapedLine` 公共 API 加一个自有补丁。
4. **帧成本同量级**：6.45 vs 6.06 ms（矩阵内容）、7.21 vs 7.66 ms（演示内容），互有胜负，
   不构成选择依据。

**保留路线 a 作为逃生口**：如果 1.4 之后 `gpui-pre` 上游升级让 fork 补丁维护不下去，
就改走 a（平台内建、无补丁），此时必须接受 §7 的三条限制（自绘 glyph、`is_emoji` 恒假、
`paint_emoji_with_color` 只在 fork 里有——而 fork 都放弃了就没得用）。

**否掉路线 c**：精度一样但成本 1.2×（矩阵）到 3×（满屏 29.5 ms），且每格一个 `ShapedLine`
意味着每格一次字形缓存查询，滚动场景无收益。

**否掉基线（不对齐）**：8/12 行超差，就是当前 bug 本身，必须继续对齐。

## 7. 本次实测到的平台限制（写进 1.4 的风险清单）

1. **`ShapedLine` 没有公共构造入口**：`ShapedLine.layout: LineLayout` 是 `pub(crate)`，
   `impl ShapedLine` 里没有从 `LineLayout` 造的例子。所以任何"用 `layout_grid` 拿
   `LineLayout` 再交给 `ShapedLine::paint`"的设想都走不通，只能自己拿
   `Window::paint_glyph(origin, font_id, glyph_id, font_size, color)`（`window.rs:5128`，pub）
   逐 glyph 画，基线由调用方加 `origin + ascent`。
2. **`is_emoji` 在真机恒 false**：`gpui-ohos/src/ohos/text_system/grid.rs:180` 用
   `glyph_is_emoji()` 二次判定，实测 `gridshaper: ... emoji_flags=0`（B3 同一现象）。
   走路线 a 必须自己按单元格模型判 emoji，否则 emoji 会按普通字形画。
3. **`paint_emoji_with_color` 只在 herdr 的 fork 里有**（`vendor/gpui-pre/src/window.rs:5245`），
   0.3.11 只有 `paint_emoji(origin, font_id, glyph_id, font_size)`。
4. **emoji 在本机完全不出墨**（B3 已记录，本机只出 fallback 字形 id 但无 ink）——归 TASK-1.7.5，
   不在本任务范围；对齐数据仍然有效（位置与墨迹无关）。
5. **CJK advance ≠ 2×cell_w**：fs16 下 advance 28.80 dev，两格 34 dev（1.6941 格）。1.4 若想让
   中文在格内居中，需要额外 `(2*cell_w - advance)/2 ≈ 2.6 dev px` 位移；这是 bearing 层面的
   美观问题，不影响对齐判据。
6. **147×37 在本分辨率下不可达**：37 行需 911.7 logical 高，合成器把窗口吃到 ≈896 就停
   （见 `resize reached: cols=147 rows=35`）。测到 147×35=5145 格；147×37 是 5439 格（+5.7%），
   按格数线性外推。窗口本身 1401.00×870.00 logical。

## 8. 1.4 落地清单（herdr-app）

1. **新增 `herdr-app/src/text/cell_positions.rs`**：把 `probe/shaping/src/lib.rs` 里的
   `CellSpec`、`pen_x`、`cluster_table`、`align_clusters`、`ErrorReport`、`classify`、
   `TOLERANCE_DEV` 原样搬过去（零依赖，纯函数，可直接 host 测试）。
2. **三处调用点接上对齐**：`herdr-app/src/terminal.rs:2061`、`:3722`、`:3775` 的
   `shape_line(...)` 结果统一改成
   `line = line.with_cell_positions(&positions, width)`，其中
   - `positions`：遍历该 run 覆盖的单元格，产出 `(run 文本内的 byte offset, px(col as f32 * cell_w))`；
     宽字符的续格、组合符所在的第二个 byte **不额外产条目**（`cluster_table` 已按 byte 去重）；
   - `width`：该 run 的 `columns * cell_w`，**必须显式传**——`with_cell_positions` 会用它覆写
     `layout.width`。
3. **保持"每行一次 shape、按样式合并 run"**：不要为了对齐把 run 切成每格一个，否则直接退回
   路线 c（满屏 29.5 ms）。
4. **单元模型补 `combining` 槽**：herdr 的 cell 模型需记一个格子里"基字符 + 组合符"（参考
   `probe/src/vt.rs` 的 `Cell.combining`），否则 `e`+U+0301 会占 2 格、byte→col 表整体错位。
5. **调试开关 `HERDR_TERM_COLPOS=1`**：每帧按 `colpos:`/`colerr:` 同一格式打印（复用
   `classify`），真机回归时一条日志就能判，不用截图。
6. **回归基线**：把本文件 §3 的实测值 + `shaping-probe.log` 的 `colpos` 行当黄金数据存档，
   1.4 合入后对比。

## 9. 回归测试方案（host，无需设备）

`probe/shaping/`（package `herdr-shaping`，零依赖）已经建好并 7/7 通过，
`RUSTUP_TOOLCHAIN=nightly-2026-11-12 cargo test -p herdr-shaping`：

| 用例 | 断言 |
| --- | --- |
| `monospace_run_is_exact` | 每列短 0.48 px 的 shaper 输出，对齐后 max_dev = 0 |
| `detects_b3_shortfall` | 不对齐时 last_dev=−37.92、drift=−0.48/列、monotonic、77 列超差 → `pass()==false` |
| `multibyte_byte_indices_are_respected` | `A你B`：byte 0/1/4 → x 0/21/63（多字节索引不串位） |
| `combining_mark_stays_on_its_base` | 基字符位移 0、组合符保持 0.42 相对偏移、下一格 21.0 |
| `wide_continuation_cell_is_deduplicated` | 宽字符续格不产生第二个表项 |
| `glyph_before_first_entry_is_clamped` | 首条目之前的 glyph 夹到 0，不 panic |
| `cluster_state_does_not_leak_across_runs` | 跨 run 的 cluster 状态按 run 重置语义正确 |

1.4 里再补两条"设备黄金数据"测试（把本次 `colpos` 存成 fixture）：
- `align(run 模式实测) -> classify().pass() == false`（证明这条测试能抓住回退）
- `align(cellpos 模式实测) -> classify().pass() == true`
不需要设备的替代验证：`CellSpec[] → cluster_table` 的 x 表直接对 `col*cell_w` 断言。

## 10. 复现方式与踩过的坑

```bash
# 构建（必须走 ohrs，直接 cargo check --target aarch64-unknown-linux-ohos 会在
# freetype-sys 的 ftstdlib.h 处报 'string.h' file not found）
export DEVECO_SDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk
export OHOS_NDK_HOME=$DEVECO_SDK_HOME/default/openharmony
export PATH="$HOME/.cargo/bin:$HOME/.local/zig-0.16.0:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-11-12
(cd probe && ohrs build --arch arm64 --release)

# 只装 HAP、不跑证据集（重要：默认的 --sets b4 会自己注入点击/按键，把探针状态改掉）
./scripts/build-probe-hap.sh --skip-native --no-launch

# 驱动：click 聚焦 → 2072 2025 关输入法 → 2036(t) → 2029(m) → 2001..2004 切路线
hdc shell aa force-stop com.herdr.probe; hdc shell aa start -a EntryAbility -b com.herdr.probe
hdc shell uitest uiInput click 1001 701
hdc shell uitest uiInput keyEvent 2072 2025
hdc shell uitest uiInput keyEvent 2036
hdc shell uitest uiInput keyEvent 2029
hdc shell uitest uiInput keyEvent 2004     # 1=cell 2=run 3=cellpos 4=grid
hdc shell uitest uiInput keyEvent 2032     # p：补一次逐列上报
hdc shell hilog -x | grep herdr_probe
```

本轮在探针里踩到并修掉的两个坑（写在这里避免 1.4 重犯）：

1. **`load_matrix` 写满整屏会滚动**：把矩阵写满 `rows` 行时，最后一行的换行触发滚屏，
   整个网格上移一行，于是"第 1 行"实际显示的是第 2 行的内容（cjk 行冒充 color-run 行）。
   修法：只写 `MATRIX_ROWS.min(rows)` 行（`probe/src/vt.rs:388`）。任何"填满整屏"的探针
   都要留一行余量，并用 `colrow` 把内容读回来核对。
2. **截图判定不可靠**：JPEG 截图里窗口在右下角、底部有全宽亮条，147 个 `+` 的连通域会被
   相邻行渗色污染（实测"最佳"行带 149 个簇、跨度 +67 px）。结论：这类判据只能用
   "打坐标 + 机器判定"，截图只做人工兜底——与任务书的判断完全一致。

## 11. 本轮探针改动（可重跑）

- `probe/src/vt.rs`：`Cell.combining`、组合符并入前一格、tab 到 8 列停靠、
  12 行度量矩阵（`matrix_line`/`matrix_plain`/`matrix_label`/`Grid::load_matrix`）、
  `load_matrix` 只写 `MATRIX_ROWS.min(rows)` 行。
- `probe/src/lib.rs`：`TextMode::{Cell,Run,CellPos,Grid}`（键 `1..4`，`r` 循环）、
  `Piece::{Line,Glyphs}`、`Op::Glyph`（`paint_glyph` / `paint_emoji` 逐 glyph 绘制）、
  `colpos:`/`colerr:`/`colrow:` 上报、`gridshaper:` 汇总、`f` force_full、`p` 上报、
  `m` 矩阵、`t` 请求 147x37 并自校正、`FrameData` 增加 `font_size`/`force_full`。
- `probe/shaping/`：新 crate `herdr-shaping`（上面的纯函数 + 7 个测试）。
- `probe/Cargo.toml`：`herdr-shaping` 依赖、`[workspace] members = ["shaping"]`。
- `~/Documents/github/gpui-ohos` **未改动**（`git status --porcelain` 为空），本轮不需要平台侧补丁。
