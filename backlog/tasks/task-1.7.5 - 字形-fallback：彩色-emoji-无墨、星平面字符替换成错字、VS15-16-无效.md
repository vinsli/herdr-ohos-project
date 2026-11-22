---
id: TASK-1.7.5
title: 字形 fallback：彩色 emoji 无墨、星平面字符替换成错字、VS15/16 无效
status: Done
assignee: []
created_date: '2026-11-20T14:12:00Z'
updated_date: '2026-11-20T18:28:00Z'
labels: []
dependencies: []
references:
  - backlog/docs/device/f11-glyph-ink.png
  - gpui-ohos/src/ohos/text_system.rs:1118
parent_task_id: TASK-1.7
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 现象（真机黑盒，2026-11-20 用户实测，编排者 1.15x 放大确认）

证据：`backlog/docs/device/f11-glyph-ink.png`。探针第三行 `glyphs:`（`probe/src/lib.rs:1085-1098`）按设计能同时看到五组字符，实测：

| 组 | 源码 | 屏幕表现 |
| --- | --- | --- |
| `emoji=` | 🙂🚀😀 (U+1F642/1F680/1F600) | **完全空白** |
| `pictograph=` | ☀★✓→ (U+2600/2605/2713/2192) | ☀ 空白；★ ✓ → **有墨** |
| `astral=` | 𝄞𝕌 (U+1D11E/1D54F) | 渲染成 **□X**，即豆腐块 + 一个拉丁 X |
| `VS15 text:` | 🙂︎🚀︎😀︎ | 后面**全空** |
| `VS16 emoji:` | 🙂️ | 只有零星横向残片（字符顶端几像素），说明**栅格化了但纵向错位被裁掉** |

对比：网格里 CJK `你好世界|中文字宽|漢` 正常显示（占 2 格、有底色），说明等宽/CJK 路径没问题，坏的只是彩色图形符号与星平面字符的 fallback。

## 已知线索

- `gpui-ohos/src/ohos/text_system.rs:1118` `glyph_is_emoji()`、`:1075` `rasterize_glyph()` 里的 `if params.is_emoji { pixel.swap(0, 2) }`（RGBA 通道顺序处理）。
- `gpui-ohos/src/ohos/text_system/grid.rs:180` 用 run 的 font_id 再判一次 emoji，可能与真实字形不符。
- B3 的 `emoji_adv_dev=35.86 (2.1094 cells)`、`cjk_adv_dev=28.80 (1.6941 cells)` 说明 adv 正常，只是**墨迹**缺失 → 问题在栅格化/图集，不在定位。
- `astral` 显示成 `□X` 是**错误字形替换**，比空白更危险：终端里会把符号渲染成毫不相干的字符。

## 与其它任务的关系

可能与 `TASK-1.1.12`（`paint_image` 静默失败）**同源**：彩色 sprite / polychrome atlas 整条链在 OHOS 上不落笔。先做共用判定（同一个最小用例能不能同时解释两者），再决定是否合并修。

## 交付要求

- 每条子问题（emoji 空白 / ☀ 空白但 ★✓→ 有墨 / 星平面错字 / emoji 纵向偏移）都要有**独立的证据**（glyph id、fallback font id、图集坐标或 dump），不能一句"字集缺失"打发。
- 明确区分：字体 fallback 选错 vs 图集上传失败 vs 合成器不落笔。
- 给出修法归属（gpui-ohos 上游 / herdr 侧 patch / 换字形源）与工作量估算。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 四条子问题（emoji 空白 / ☀ 空但 ★✓→ 有墨 / 星平面错字 / emoji 纵向偏移）各有独立证据，不许用「字集缺失」笼统解释
- [x] #2 明确区分字体 fallback 选错、图集上传失败、合成器不落笔三者
- [x] #3 与 TASK-1.1.12 做同源判定：同一个最小用例能否同时解释图片与 emoji 不落笔
- [x] #4 给出修法归属与工作量估算，并说明 acceptance 判据（哪几类字符必须正确显形）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 结论（2026-11-21，真机 45N0225614000270）

完整报告：`backlog/docs/device/glyph-fallback-fix.md`；平台补丁 `patches/gpui-ohos/0002-ohos-honour-VS15-VS16-when-shaping-and-painting.patch`（commit `1525048`，基线 `29e51b8`/0001）。

- **A emoji 空白/纵向偏移**：0001（polychrome 图集 `Bgra8Unorm` 上传被驱动丢弃）已修；像素测量 emoji sprite 31 设备px 落在 32.4 设备px 行盒内，与文本中心差 1px，无裁切。本次不再改。
- **B 星平面**：`□` = swash `.notdef`（设备无任何字体含 U+1D11E），改为不上墨；**码位更正**：源码是 `U+1D54F`，其字形就是 `𝕏`（`𝕌` 是 U+1D54C），所以"渲染成拉丁 X"不是错字替换，是任务判据写错码位。
- **C VS15/VS16**：cosmic-text 为每个变体选择符额外产出 gid 3 且与基字符共享字节区间，无墨迹 → `raster_bounds` 返回 `Err` → gpui 绘制循环 `?` 终止整行（基线整行只剩两个彩色太阳）。修：零尺寸 placement 返回 `Bounds::default()`；同簇第二个 glyph 跳过；`glyph_id==0` 且无覆盖时跳过；`font_for_cluster` 按 U+FE0E/U+FE0F/UTS #51 默认呈现选单色或彩色字体；`resolve_font` 链尾追加 Symbols/Emoji 字体。
- **D SVG 空白**：探针缺陷（`Svg` 无 `style.text.color` 时 `paint_svg` 不被调用），平台 SVG 链路正常，不需要补丁。
- 未修：`🙂︎/🚀︎/😀︎` 仍彩色（设备无单色 emoji 字体）；无字体覆盖的字符只能空白；默认呈现表为硬编码。
- 性能：稳态 `paint_ms` 中位数 5.86 → 4.94 ms。
## 追加（2026-11-21）：VS15 单色 emoji 已可解，不再是接受项

用户提议测字体级联（JetBrains Mono + PingFang SC）。核实：设备无 PingFang SC（中文走 `HarmonyOS_Sans_SC.ttf`），等宽只有 `NotoSansMono[wdth,wght].ttf`，emoji **只有彩色面**——这就是 `🙂︎` 一直彩色的原因。

做法：`probe/fonts/` 捆绑 JetBrains Mono（273,900 B）+ Noto Emoji（885,544 B，均 OFL），窗口创建时 `TextSystem::add_fonts()` 增量加载；平台侧 patch 0004（`3ad2df0`，1359 B）在 fallback 链最前面点名 `"Noto Emoji"`。

结果：`🙂` 彩色 / `🙂︎` **单色轮廓** / `🙂️` 彩色；`⛅` 同；`☀` 三态 = 单色/单色/彩色。证据 `backlog/docs/device/glyph-mono-emoji-bundled.png`，详见 `glyph-fallback-fix.md` 第十节。

JetBrains Mono 度量：`cell_w_dev=17.0`（0.6 em）、`cell_h_dev=38.0`、`asc_dev=29.38`、`desc_dev=-8.64`，中文仍 fallback 到系统面（`FontId(5)`）。
<!-- SECTION:NOTES:END -->
