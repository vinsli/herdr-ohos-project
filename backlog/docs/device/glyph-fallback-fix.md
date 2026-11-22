# 字形 fallback 修复报告（TASK-1.7.5）

真机：`45N0225614000270`（HarmonyOS PC，Maleoon 916，scale 1.8）。
平台侧改动：`~/Documents/github/gpui-ohos` 分支 `herdr/fixes`，commit `1525048`
`ohos: honour VS15/VS16 when shaping and painting`，导出为
`patches/gpui-ohos/0002-ohos-honour-VS15-VS16-when-shaping-and-painting.patch`
（基线是 `29e51b8` / patch 0001）。

## 一、结论速览

| # | 任务描述的现象 | 真实根因 | 归属 | 状态 |
| --- | --- | --- | --- | --- |
| A | `emoji=` 全空、`VS16 emoji:` 只剩顶端残片 | 0001（polychrome 图集 `Bgra8Unorm` 上传被驱动静默丢弃）已修好；本次像素测量确认 sprite 完整落在行盒内，无纵向裁切 | 平台（已完成） | **已修** |
| B | `astral=` 显示成 `□X` | ① `□` 来自 swash 的 `.notdef` 方框：无任何已装字体覆盖 U+1D11E，fallback 选到 notdef 就画出一个空心方框；② `X` **不是错字**：源码里的码位是 U+1D54F，字形就是 `𝕏`（见第四节码位更正） | 平台 | **已修**（`.notdef` 不再上墨） |
| C | `VS15 text:` 后面全空、VS15/VS16 表现一致 | 变体选择符在 shaping 里被拆成**第二个 glyph（gid 3）**，与基字符共享同一字节区间；它没有墨迹 → `raster_bounds` 返回 `Err` → gpui 的绘制循环用 `?` 直接终止**整行**，第一个变体选择符之后的字符全部不画。另外 font 选择完全无视 U+FE0E/U+FE0F 与码位默认呈现 | 平台 | **已修** |
| D | capability 页 `06 svg` 空白 | 探针缺陷：`Svg` 元素没有 `style.text.color` 时 `paint_svg` 根本不会被调用（单色图集是"用文字颜色着色的遮罩"）。给它 `text_color` 后立刻画出实心方块，直连 `window.paint_svg` 的对照组同样有墨 | 探针（herdr 侧） | **已修**（探针） |

## 二、`astral=`：`.notdef` 方框 + 码位更正

**假设**：星平面字符被替换成别的字，可能是字体 fallback 选错，也可能是字形 id 映射错。

**实验**（instrumented build，`OHOSDBG line glyph=… cluster=… family=…` 逐 glyph 打印）：

```
U+1D11E  glyph=0    family="Noto Sans Mono"  font_id=0  emoji=false
U+1D54F  glyph=2598 family="DejaVu Math TeX Gyre"       emoji=false
```

`glyph=0` 就是 `.notdef`。设备 `/system/fonts` 全量 cmap 检查（fontTools，见第五节）证明**没有任何已装字体包含 U+1D11E**（无音乐字体），而 `HarmonyOS_Sans.ttf` 的 `.notdef` 轮廓为空、`NotoSansMath`/`DejaVu`/`HarmonyOS_Sans_Notdef` 的 `.notdef` 是方框轮廓——所以屏幕上那个 `□` 是 `.notdef` 的墨迹，不是"别的字符"。

**码位更正（重要）**：任务描述写的是 `𝄞𝕌`，但 `probe/src/lib.rs` 里 `astral=` 的源码是 `\u{1d11e}\u{1d54f}`；U+1D54F 是 **MATHEMATICAL DOUBLE-STRUCK CAPITAL X（𝕏）**，`𝕌` 是 U+1D54C。设备上 `DejaVu Math TeX Gyre` 的 `u1D54F` 就是双线体 X，PIL 直渲染同样结果。所以"渲染成拉丁 X"并非错字替换，**判据本身写错了码位**；`□` 才是真缺陷。

**修法**（`gpui-ohos/src/ohos/text_system.rs`，`fn layout_line`）：

```rust
if glyph.glyph_id == 0 && !font_covers(&self.loaded_font(font_id).font, cluster) {
    continue;
}
```

没有字体覆盖的簇直接跳过——**不画比画错好**，符合"宁可不显形也不能显示成不相干的字符"。

**证据**：`glyph-before-row.png`（`astral=□𝕏`）→ `glyph-after-row.png`（`astral= 𝕏`，方框消失，`𝕏` 保留）。

## 三、`VS15`/`VS16`：一行被一个选择符杀死

**假设**：VC 被忽略，或 fallback 选错字体。

**实验一（行截断）**：基线构建（`git stash` 掉本次改动，同一份探针）里 `VS15 text:` 之后**全部空白**，hilog 出现

```
E A00000/com.herdr.probe/: no image for RenderGlyphParams { font_id: FontId(13),
  glyph_id: GlyphId(3), font_size: 16px, subpixel_variant: ... }
```

`glyph_is_emoji`/`raster_bounds` 用 `?` 传播错误，而 `gpui-pre-0.3.11/src/text_system/line.rs` 的绘制循环是
`if glyph.is_emoji { window.paint_emoji(...)? } else { window.paint_glyph(...)? }` —— **第一个失败的 glyph 终止整行**。
逐 glyph 打印证明 cosmic-text 给每个变体选择符额外产出一个 gid 3，且与基字符**共享字节区间**：

```
⛅️  gid=122 start=31 end=37   +   gid=3 start=31 end=37
☀︎  gid=271 start=4  end=10   +   gid=3 start=4  end=10
```

**实验二（呈现选择）**：修好截断后再看字体选择，`OHOSDBG pick` 显示请求的字体链里**根本没有彩色 emoji 字体**——`☀`/`🙂` 能走到 `HMOS Color Emoji` 全靠 cosmic-text 内部的 per-glyph fallback（`FontMatchKey.not_emoji = !post_script_name.contains("Emoji")`），而它同样不懂变体选择符。所以：

- `☀`（U+2600，默认文本呈现）被画成彩色 emoji（错）；
- `☀︎` 与 `☀️` 完全一样（错）。

**修法**（同文件）：

1. `fn raster_bounds`：`placement.width == 0 || placement.height == 0` → `Ok(Bounds::default())`，无墨迹不报错；
2. `fn layout_line`：`previous_cluster: Option<(usize, usize)>` 记住上一个 `(glyph.start, glyph.end)`，同一簇的第二个 glyph（变体选择符）跳过；
3. `fn font_for_cluster`：先算 `cluster_presentation(cluster)`（U+FE0F→Emoji、U+FE0E→Text，否则按码位 `Emoji_Presentation` 默认值），再在字体链里挑"覆盖该簇且色彩属性匹配"的第一个字体；都没有时退回"恰好覆盖"的那个，宁可显示也不丢字符；
4. `fn resolve_font`：字体链尾部追加 `["Noto Sans Symbols 2", "Noto Sans Symbols", "HMOS Color Emoji", "Noto Color Emoji"]`（去重），让呈现选择有得选；
5. 辅助：`fn is_variation_selector`、`enum ClusterPresentation`、`fn cluster_presentation`、`fn default_emoji_presentation`（UTS #51 的 `Emoji_Presentation=Yes` 区间 + `0x1f000..=0x1faff`）。

## 四、`emoji=` 纵向偏移：已被 0001 修好

`fn raster_bounds` 打印（font_size=15、scale=1.8）：`placement(left=0 top=25 w=33 h=31)`，即屏幕上 31 设备像素高；行盒 18 逻辑像素 = 32.4 设备像素，**sprite 完整落在行盒内**。像素测量（同一行）：emoji 墨迹 y 658–688（31px），文本 `𝕏` 墨迹 y 662–682（21px），**中心差 1 设备像素**，不存在"向上偏 40px 被裁"。

历史现象（只剩顶端残片）的原因是 0001 之前的 polychrome 图集上传被驱动丢弃，纹理全 0；0001 修好后该现象消失。本次不重复修改。

## 五、`paint_ms` 与性能

同一脚本两次构建（`stash → build → capture → pop → build → capture`），稳态帧（frame ≥ 5，n=11）：

| 指标 | 基线 `29e51b8` | 本次 `1525048` |
| --- | --- | --- |
| `paint_ms` 中位数 | 5.86 ms | **4.94 ms** |
| `paint_ms` 最大值 | 6.62 ms | 6.36 ms |
| `prepaint_ms` 中位数（全帧 n=32） | 5.80 ms | 6.40 ms |

paint 没有退化（少画了 `.notdef` 和选择符 glyph，反而略快）；prepaint 每簇多一次 `font_covers` 扫描，属于一次性 shaping 成本，可接受。

## 六、像素判定（同一份探针、同一行）

探针新增 `00 glyph variants` 行（`probe/src/capability.rs`）：

`☀ ☀︎ ☀️ | ⛅ ⛅︎ ⛅️ | 🙂 🙂︎ 🙂️ | 𝄞 𝕏`

判据：色彩度 = 有墨像素的 `mean(|R−G|) + mean(|G−B|)`，单色 ≈ 6，彩色 > 25。JPEG（4:2:0）只影响色度细节，不影响"有无色相"。

| 字符 | 基线 | 本次 | 期望 | 判定 |
| --- | --- | --- | --- | --- |
| `☀` U+2600（默认文本） | 未画出（行已截断） | mono 6.6 | mono | ✅ |
| `☀︎` VS15 | 未画出 | mono 6.6 | mono | ✅ |
| `☀️` VS16 | COLOR | COLOR 123.3 | color | ✅ |
| `⛅` U+26C5（默认 emoji） | 未画出 | COLOR 30.6 | color | ✅ |
| `⛅︎` VS15 | 未画出 | mono 6.0 | mono | ✅ |
| `⛅️` VS16 | 未画出 | COLOR 30.3 | color | ✅ |
| `🙂`/`🙂︎`/`🙂️` | 未画出 | COLOR 132.5 / 131.9 / 132.1 | color / mono / color | ⚠️ VS15 无效（无单色 emoji 字体，见第七节） |
| `𝄞` U+1D11E | `□`（notdef） | **空白** | 空白（无字体） | ✅ |
| `𝕏` U+1D54F | `𝕏` | `𝕏` mono 6.0 | `𝕏` | ✅ |

基线整行只画出两个彩色太阳就中断（`glyph-before-row.png`），本次 14 个字形全部上墨（`glyph-after-row.png`）。

## 七、没修的部分（明确清单）

1. ~~**`🙂︎`/`🚀︎`/`😀︎` 仍是彩色**：设备上没有任何字体提供这些 emoji 的单色字形（`HMSymbolVF` 不含 U+1F642/1F680/1F600），平台层无法在不换字体源的前提下做到真"文本呈现"。需要引入单色 emoji 字体（如 Noto Emoji monochrome）才可解。~~
   **2026-11-21 已解**：捆绑 Noto Emoji（单色，OFL）并在 fallback 链里点名后，VS15 正确走单色面，见第十节。
2. **无字体覆盖的字符只能空白**：不做"自动下载/替换字形源"。
3. **`☀` 这类"文本默认"字符的默认呈现是本报告按 UTS #51 表硬编码的**；上游更正确的做法是从 emoji data 表生成（映射表约 250 个区间），未提 PR。
4. **SVG 空白是探针缺陷**，平台 SVG 路径本身正常（`svg_renderer::render_alpha_mask` → Monochrome 图集 → `paint_svg` 全链路有墨）。若 herdr-app 里出现"SVG 不显示"，先查是否给了文字颜色。**不属于平台缺陷，不需要 gpui-ohos 补丁**，工作量 0。
5. `cosmic-text 0.19` 自身不做变体选择符处理；本次修复只在 gpui-ohos 侧生效，未提交上游。

## 八、复现与验证命令

```bash
# 构建（native 改动必须整包）
cd ~/Documents/github/herdr-ohos-project
./scripts/build-probe-hap.sh --capability --out /tmp/glyphdbg

# capability 页：按 c 打开，看 00 glyph variants 行
# 网格页：同一份探针的 glyphs: 行（emoji/pictograph/astral/VS15/VS16）

# 帧耗时
hdc shell "hilog -x" | grep -o "paint_ms=[0-9.]*"
```

证据文件（`backlog/docs/device/`）：

- `glyph-before-ink.png` / `glyph-after-ink.png`：网格页 `glyphs:` 行，基线（`astral=□𝕏`，`VS15 text:` 之后截断）vs 本次（`astral= 𝕏`，全行完整）
- `glyph-before-row.png` / `glyph-after-row.png`：capability 页 `00 glyph variants` 行，基线只有两个彩色太阳 vs 本次全部上墨且呈现正确

## 九、与 TASK-1.1.12 的同源判定

`paint_image` 与彩色 emoji **确实同源**：都是 polychrome/subpixel 图集 `Bgra8Unorm` 上传在 Maleoon 916 上被静默丢弃（0001 已修，`scripts/check-paint-image-pixels.py` 与 emoji 像素同时好转）。本次的 0002 是**另一层独立缺陷**（字体选择 + 变体选择符），与图集无关——0001 之后 emoji 已有墨，但 `☀`/`☀︎`/`☀️` 仍全彩色、`□` 仍在，说明二者可以独立存在。


## 十、追加修复：捆绑单色 emoji 字体（2026-11-21，字体级联实验）

起因：用户提出「JetBrains Mono（英文）+ PingFang SC（中文），Ghostty 支持字体级联，怀疑是系统字体问题」。核实后确认**怀疑成立**，但两个具体字体名只有一半可用。

**设备字体清单（263 个文件）实测**
- 没有 `PingFang SC`（Apple 专有）；中文由 `HarmonyOS_Sans_SC.ttf` 承担。
- 等宽只有 `NotoSansMono[wdth,wght].ttf` 一个可变面。
- emoji 只有 `HMOSColorEmojiCompat.ttf` / `HMOSColorEmojiFlags.ttf`——**没有任何单色 emoji 面**，这正是第七节第 1 条的根因。

**可用的平台接口**：`PlatformAssets::load_fonts()`（`gpui-ohos/src/ohos/raw_file_assets.rs:170`）→ `TextSystem::add_fonts()`（`gpui-ohos/src/ohos/text_system.rs:827`），实现是 `db.load_font_data()` 的**增量**加载，不会重建字体库。

**做法**
1. 两个 OFL 字体编进探针（`probe/fonts/` + `include_bytes!`，不依赖 rawfile 路径）：`JetBrainsMono-Regular.ttf`（273,900 B）、`NotoEmoji.ttf`（885,544 B；Google Fonts 需用旧 UA 才返回 TrueType，否则拿到 woff2/EOT）。
2. `probe/src/lib.rs` 在窗口创建时 `window.text_system().add_fonts(vec![Cow::Borrowed(include_bytes!(...)), …])`，打印 `bundled fonts loaded: …`。
3. 新增 `j` 热键循环 `Noto Sans Mono → JetBrains Mono → HarmonyOS Sans SC`，打印 `font family: <name>`。
4. 平台侧 patch 0004（`patches/gpui-ohos/0004-ohos-look-for-a-monochrome-emoji-face-before-the-col.patch`，1359 B，commit `3ad2df0`）：在 `src/ohos/text_system.rs` 的 fallback 链最前面加 `"Noto Emoji"`。`font_for_cluster` 的呈现过滤本来就按 U+FE0E/U+FE0F 选 mono/color，缺的只是"链里没有单色面"。

**真机结果**（`backlog/docs/device/glyph-mono-emoji-bundled.png`，1:1 裁切后放大 3 倍）

| 组 | 默认 | VS15 `U+FE0E` | VS16 `U+FE0F` |
| --- | --- | --- | --- |
| `☀` 太阳 | 单色轮廓 | 单色轮廓 | 彩色 |
| `⛅` 云 | 彩色 | **单色轮廓** | 彩色 |
| `🙂` 笑面 | 彩色 | **单色轮廓**（本次修复） | 彩色 |
| `𝕏` U+1D54F | 单色轮廓 | — | — |

**JetBrains Mono 侧数据**：`cell_w=9.4444`（`cell_w_dev=17.0`，正好 0.6 em）、`cell_h=21.1111`（`cell_h_dev=38.0`）、`asc_dev=29.38`、`desc_dev=-8.64`；中文仍走系统面（`glyph '你' … fallback_font=Some(FontId(5))`、`cjk_adv_dev=28.80` 与之前一致）→ **级联正常工作**：英文 JetBrains Mono、中文 HarmonyOS Sans SC、emoji 单色/彩色分源。

**一个容易误判的日志**：`font choice: … mono_like=["JetBrains Mono"] total_fonts=2`。这不是"系统字体被清空"：`all_font_names()` 枚举 `font_system.db().faces()`，而系统字体是懒加载（`ensure_system_fonts_loaded`），`add_fonts` 发生在系统字体加载之前，此刻 db 里只有新加的两个面；CJK 正常 fallback 到 `FontId(5)` 即证据。

**副作用/限制**
- 探针的自动选族因此从 `Noto Sans Mono` 变成 `JetBrains Mono`（两者 `cell_w_dev` 都是 17），历史 b3 数字的字体来源需按时间区分。
- 设备仍**没有 PingFang SC**，中文只能用系统 `HarmonyOS Sans SC`；herdr 若想指定中文字体必须自带。
- 能力页 `open_window` 抢焦点的坑依旧：显示能力页后再按键无效，必须重启应用。

### 1.2 交付决定（2026-11-21，用户拍板）

- **打包进 `herdr-app`**：HAP 内携带 JetBrains Mono（英文等宽，OFL）+ Noto Emoji（单色，OFL）；中文不打包，走系统 `HarmonyOS_Sans_SC`（`glyph '你' … fallback_font=Some(FontId(5))`）。
- 字体与许可证源文件：`probe/fonts/JetBrainsMono-Regular.ttf`、`probe/fonts/NotoEmoji.ttf`、`probe/fonts/OFL-JetBrainsMono.txt`、`probe/fonts/OFL-NotoEmoji.txt`。
- 加载方式二选一：`PlatformAssets::load_fonts()`（`gpui-ohos/src/ohos/raw_file_assets.rs:170`，rawfile 路径，可热更新）或 `TextSystem::add_fonts()`（`include_bytes!` 编进 .so，探针用这条，加载即生效且不依赖运行时路径）。
- **必须同时做**：`licenses/inventory.json` 登记两个字体并重跑 `bun scripts/notices.ts`，否则 `tests/notices.rs` 会红（该测试校验 lock 哈希与清单一致性）。
- 平台补丁依赖：单色 emoji 需要 patch 0004（fallback 链最前插 `"Noto Emoji"`），因此 1.2 若不带 patch，VS15 会退回彩色。
- 不打包的后果：`🙂︎`（VS15）在只有彩色系统面时必然是彩色；`⛅︎` 同理。这是设备字体缺单色面导致的，与 gpui 无关。
