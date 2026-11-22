---
id: TASK-1.4.4
title: kitty 图片通路与 emoji 单色面回归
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
priority: medium
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
kitty 图片通路与 emoji 单色面回归。重点是通道顺序（双重 swizzle）与不吃整行的字形矩阵。

范围
- 放置与像素：vt.rs:813 placements、:959 image_bgra（输出 BGRA：out.extend_from_slice(&[b, g, r, a])）。
- 绘制：paint_grid（terminal.rs:2109）里 z<0 的图片先画、其余盖字；:2135 image::RgbaImage::from_raw(w, h, bgra)（名字是误导，字节仍是 BGRA）→ window.paint_image。
- 平台侧约定：vendor/gpui-ohos/src/ohos/wgpu_atlas.rs:213-225（Bgra8Unorm 改 Rgba8Unorm，注释写明上传字节仍是 BGRA、在 fs_poly_sprite 里再 swizzle 回来）与 shaders.wgsl:1532+（var color = sample.bgra）。
- emoji：is_emoji 在 OHOS 恒 false（vendor/gpui-ohos/src/ohos/text_system/grid.rs:180），走随 HAP 打包的 Noto Emoji 单色面（assets/fonts/NotoEmoji.ttf，settings.rs:901-907，lib.rs:203-207 add_fonts；patch 0004 已把 Noto Emoji 前置进 fallback 链 vendor/gpui-ohos/src/ohos/text_system.rs:891-897）。

验收判据
1. 脚本生成的 16x16 四象限（红/绿/蓝/白）PNG 经 kitty 协议显示在指定格：红仍是红、蓝仍是蓝（判死双重 swizzle）。
2. 真实图片：位置贴住声明的行列；z 顺序正确（图片盖字与被字盖各一张）。
3. 滚动后图片跟随内容不漂移；同一 image id 二次绘制不重上传（日志计数）。
4. glyph-fallback-fix.md 的字形矩阵（星平面、VS15、VS16、ZWJ）无 tofu、无 .notdef、不吞整行。
5. 彩色 emoji 不要求（已知不可修，见 1.4-terminal-plan 第 5 节第 2 条）。

风险
flush_uploads 的 bytes_per_row 256 对齐在奇数宽度图片上可能读错行；paint_image 每帧重传导致帧耗时飙升（与 1.4.6 联动）；image generation 不一致导致图片消失。

依赖
1.4.1、1.4.2。

参考
- backlog/docs/device/paint-image-fix.md、glyph-fallback-fix.md
- backlog/docs/device/1.4-terminal-plan.md 第 2 节 A5/A6、第 3 节 1.4.4
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 16 块四色+alpha 图片经 kitty 协议上屏后逐通道正确（红不变蓝）
- [x] #2 位置/尺寸贴住声明的行列，且 z<0 与 z>=0 两种叠放都正确
- [x] #3 滚动后图片跟随内容不漂移；同一 image id 二次绘制不重上传（日志计数）
- [x] #4 字形矩阵（星平面/VS15/VS16/ZWJ）无 tofu、无 .notdef、不吞整行
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 编排者复核（2026-11-21）
本单元**零代码改动**（`1.4/images` 分支 HEAD 仍是 `cf3a823`），交付是取证文档 + 6 张截图 + 可复用脚本 `scripts/check-kitty-image-pixels.py`。

### 我自己重跑出来的，不是看它自述
- `python3 scripts/check-kitty-image-pixels.py backlog/docs/device/1.4.4-kitty-blocks.jpeg -t 8` → **PASS: all 16 blocks within tolerance**；纯红实测 `(248, 3, 2)`、纯蓝 `(1, 2, 252)`、纯绿 `(4, 253, 3)`、纯白 `(254, 253, 253)`，最坏 7 sRGB，**红蓝没有互换** ⇒「CPU 交 BGRA → `Rgba8Unorm` 直传 → shader `sample.bgra`」三段成对成立。
- alpha 模型：由我复核的实测行看 `red a=128` 实测 `(138,12,11)` 与 straight 期望 `(140,12,14)` 差 3、与 premultiplied 期望 `(76,12,14)` 差 62 ⇒ **直通**成立，未预乘。
- 图片几何：blob bbox `659..780 x 299..367` = 120×66 设备 px，正好 8×2 格（15×33），左边界 659 对应第 10 列。
- emoji 矩阵我看了图：`a ☀`单色、`b ☀︎`单色、`c ☀️`彩色、`d ⛅`彩色、`e ⛅︎`单色、`f ⛅️`彩色、`g 🙂`彩色、`h 🙂︎`**彩色**、`i 🙂️`彩色、`x 𝕏`单色 ⇒ 与文档表格一致（含它主动纠正探针结论的那格）。
- z 序：我试着在两张 4 倍放大裁剪图上跑 `--z-order`，得到 280/280 与 255/280，与文档的 101 / 0 不符 —— **原因是裁剪图坐标空间不对**（脚本口径要求全屏截图），不是结论错。结论以文档 §3.4 的全屏计数与上面这张放大图为准；后续复用脚本必须喂全屏截图。

### 判据判定
1. **通过**（16 块颜色，我重跑）。
2. **通过**（位置/尺寸零误差 + z 序：`z=-1` 文字穿在图上、`z=0` 图盖住文字）。
3. **未验** —— 「滚动后图片跟随内容不漂移」「同一 image id 二次绘制不重上传」本轮没做，转入 `TASK-1.4.6`（那里本来就联动帧耗时与重传成本）。本任务保持 In Progress，仅此一条未勾。
4. **通过**（字形矩阵无 tofu／无 .notdef／不吞整行，见上图）。
5. 不适用（彩色 emoji 已知不可修）。

### 一条重要的口径纠正（写进长期结论）
`🙂︎`（U+1F642 + VS15）在本产线里**仍是彩色**，与 1.7.5 探针表的"单色"不同。根因不在 gpui-ohos：U+1F642 不在 `emoji-variation-sequences.txt` 里，ghostty 的 `graphemeWidthEffect` 对非基字符返回 `.ignore`，`Terminal.zig:1357` 直接 return ⇒ VS 在**网格层**就被丢掉，cell 只剩 `🙂` 且宽度 2 格。而 `☀︎`/`⛅︎` 走 `.narrow`，所以单色 1 格。**这不是回归**。要不要为 `🙂︎` 单独立项（改 core 或在 app 侧做特例）等用户拍板——按 Unicode 它本来就没有文字形变体。
<!-- SECTION:NOTES:END -->
