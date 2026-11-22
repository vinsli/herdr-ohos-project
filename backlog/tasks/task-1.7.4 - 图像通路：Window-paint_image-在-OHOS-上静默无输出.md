---
id: TASK-1.7.4
title: 图像通路：Window::paint_image 在 OHOS 上静默无输出
status: Done
assignee: []
created_date: '2026-11-20T14:12:00Z'
updated_date: '2026-11-20T17:47:00Z'
labels: []
dependencies: []
references:
  - backlog/docs/device/finding-image-missing.png
  - probe/src/lib.rs:1220
parent_task_id: TASK-1.7
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 现象（真机黑盒，2026-11-20 用户实测 + 编排者复现）

`com.herdr.probe` 顶部状态行右侧应绘制一个 40×40、带 1 像素白边的色块（`probe/src/lib.rs:1113-1122`，`layout.image_size = 40.0` 见 `:707`）。屏幕上**完全空白**。

## 已排除

- 不是没调用：每帧日志都写 `images=1`，即 `probe/src/lib.rs:1220` 的 `window.paint_image(bounds, bounds, Corners::default(), data, 0, false)` 返回 `Ok`。
- 不是数据问题：`swatch_image()`（`:1270-1298`）逐像素写 `alpha=0xff`，四边还有 1px 纯白边框，40px 见方不可能被忽略。
- 不是位置问题：`image_left = bounds.right() - 40 - 12`，换算到真机即窗口右边缘内 12 逻辑像素（21 物理像素），落在截图范围内；已按 `backlog/docs/device/finding-image-missing.png` 逐像素确认该区域为纯黑。

## 影响

1. B3 结论里「emoji 改成 RenderImage 图片化」的方案**基础不成立**（见 `backlog/docs/device/spike-report.md` C3），必须先修通图像通路或改用别的画法。
2. herdr 终端里的 kitty 图形协议（`herdr-app/src/terminal.rs` 的 `RenderImage` 绘制分支 / `paint_grid`）在 OHOS 上不可用。
3. 任何以 `paint_image` 为基础的能力（缩略图、图标位图）都不可信。

## 待查方向

- `gpui-ohos/src/ohos/wgpu_atlas.rs:87`（polychrome sprite 准备）与 `gpui-ohos/src/ohos/image_alpha.rs:162`（`encode_sprite_flags`）是否真的把 RenderImage 上传进 atlas，还是只处理了 monochrome。
- `paint_image` 的 `clip_bounds` 与 `Corners::default()` 在 OHOS 后端是否被解释成退化矩形。
- OHOS 后端实际走的是 wgpu 还是自绘路径（B1 的 hilog 有 `libEGL.so.1` 加载失败记录，见 `backlog/docs/device/setup.md`）。
- 与 `TASK-1.1.13` 可能是**同一根因**（彩色 sprite 整条链路不落笔），先做共用判定再分头修。

## 约束

- 排查阶段**不要**修改 `~/Documents/github/gpui-ohos`（上游保持 pristine）；需要验证改动的，用 `vendor/` 或补丁形式记录。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 定位到具体失败点（文件:行 + 原始日志/dump 证据），证明是上传、atlas、还是合成阶段丢的
- [x] #2 给出最小复现（可复用 probe 的 swatch 或更小用例），一条命令能跑出来
- [x] #3 明确修法归属（gpui-ohos 上游 / herdr 侧 patch / probe 侧绕过）与工作量估算
- [x] #4 若存在 probe 侧可用的替代画法，验证其在真机上可见并附截图
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
根因（设备实测，非推断）：GLES 后端的 `Bgra8Unorm` 图集上传被本机 Maleoon 916 驱动静默丢弃——1×1 不透明红纹理 `write_texture` 后回读全 0，无 wgpu validation 错误；`Rgba8Unorm` 同流程四步全对。修法归属：gpui-ohos 上游缺陷（herdr 侧 patch）——`src/ohos/wgpu_atlas.rs:181-193` 图集改 `Rgba8Unorm`，`src/ohos/shaders.wgsl:1558` 用 `sample.bgra` 反 swizzle；工作量约 2 行配置 + 1 行着色器，但定位花了完整的设备端四阶段探针（上传回读 + 采样 + textureLoad + 格式能力查询）。AC#4 说明：失败点在图集纹理格式层，不存在需要保留的 probe 侧替代画法，设备截图与像素表（`backlog/docs/device/paint-image-fix-capability.jpeg`，脚本 `scripts/check-paint-image-pixels.py`）已证明图像路径可见。
证据与复现：`backlog/docs/device/paint-image-fix.md`（含前后对比、像素比对表、文字回归、paint_ms）；patch `patches/gpui-ohos/0001-fix-polychrome-atlas-texture-format.patch`（分支 `herdr/fixes`，main 已 pristine）。未覆盖：SVG（06 行仍空白）、emoji 垂直裁切/VS15-VS16/平宽度 -> TASK-1.7.5。
<!-- SECTION:NOTES:END -->
