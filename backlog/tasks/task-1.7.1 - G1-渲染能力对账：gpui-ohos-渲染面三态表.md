---
id: TASK-1.7.1
title: G1 渲染能力对账：gpui-ohos 渲染面三态表
status: Done
assignee: []
created_date: '2026-11-20T14:23:00Z'
updated_date: '2026-11-20T16:30:00Z'
labels: []
dependencies: []
references:
  - backlog/docs/device/finding-image-missing.png
  - probe/src/lib.rs:1220
parent_task_id: TASK-1.7
priority: high
type: spike
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 现象

`com.herdr.probe`（`probe/`）每帧都在窗口右上角画一个 40×40、带 1 像素白边的色块，屏幕上**完全没有**。这不是孤例：它说明 gpui-ohos 对未实现的渲染 API 是**安静地什么都不做**（返回 `Ok`），不报错、不 panic。

## 目标

把 herdr-app 实际用到的渲染面全部列出来，在真机上一个一个判定三态：**可用 / 静默失败 / 崩溃/panic**。产出物是后续 1.4/1.5 开发的"可信能力表"，而不是等 bug 报上来才一个个踩。

## 至少覆盖的面

`paint_image`（含 alpha、缩放、tiling）、`paint_quad`（边框/圆角/边框色/阴影）、SVG/图标（`paint_svg` 或 path 光栅化）、文字 subpixel 与 gamma、clip（矩形/路径）、全局 opacity/group opacity、混合模式、离屏层（`Element::opacity` 之外的分层）、命中测试（`on_click`/`on_hover` 在 clip 内外的行为）、窗口 resize 后资源重建、多窗口（第二窗口创建）、popover/子窗口（`WindowPromptRequest` 类似物）、光标形状设置（`set_cursor_style`）、滚动（`scroll` 的 offset 语义与 clip）。

## 方法

在 `probe/` 里做一个"能力清单页"：每个面占一个格子，画一个**只有它能画出来的特征**（例如阴影=边缘渐变、SVG=特定图形、opacity=半透明叠加），旁边标出 API 名；同时给每条打一行 hilog（`probe_<feature>=ok|err`）。一次截图即可读出三态表。判定不靠肉眼猜的，要有"应该看到什么"的对照。

## 验收

1. `backlog/docs/device/render-capability.md`：三态表，每行有 API 名、现象、证据截图/日志、影响（herdr 哪个功能依赖它）
2. 探针可重跑：`scripts/build-probe-hap.sh` 加一个 `--capability` 模式（或新建独立 example 页），一条命令出截图
3. 至少给出"静默失败"项的共性原因（是 wgpu 后端缺、还是平台层没接、还是 OHOS 渲染管线限制），并指出 1.7.4 属于哪一类
4. 未决项写清"要什么证据才能判定"，不留"大概可以"
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 三态表落盘 backlog/docs/device/render-capability.md，覆盖 paint_image/quad+阴影/SVG/文字/clip/opacity/离屏/命中测试/多窗口/光标形状
- [x] #2 探针可一条命令复跑（--capability 模式），截图与日志自动落到 backlog/docs/device/
- [x] #3 静默失败项给出共性根因，并指出 1.7.4 属于哪一类
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
三态表已成文：backlog/docs/device/render-capability.md（19 行，覆盖 paint_image/quad+阴影/SVG/文字/clip/opacity/离屏/命中测试/多窗口/光标/滚动/resize/IME/混合模式/popover）。
- 结论：可用 11 项、静默失败 3 面（image / 彩色 emoji / SVG）、崩溃 0 项、API 层面不支持 2 项（离屏层与混合模式）、未判定 2 项（popover、图片 alpha/tiling 待修后复测）。
- paint_image 根因（file:line）：gpui-ohos src/ohos/wgpu_atlas.rs:183 把 polychrome 图集建成 Bgra8Unorm，本机 GLES 后端该格式「能建能写能绑、采样恒为 0」；改成 Rgba8Unorm 后 40x40 色块连同 1px 白边立刻出现（capability-page-fixed.jpeg 对照）。gpui-pre 交的是 RGBA 字节，通道序本来也错；:182 的 Subpixel 同类问题一并修（当前是死代码）。
- SVG 是另一个根因：gpui-ohos 没接 SvgRenderer（全仓无 resvg/usvg），Window::paint_svg 中 render_alpha_mask 返回 None 即静默 Ok(())，元素不产生 primitive。
- 静默失败共性：gpui-pre 的 paint_* 恒返回 Ok，gpui-ohos 对未实现 batch 静默跳过（wgpu_renderer.rs:1477 PrimitiveBatch::Surfaces），失败唯一表现是「该有的像素没有」。判定套路：把该 batch 的 shader 首行改成常量返回——看得见⇒素材侧（纹理格式/上传/光栅器），看不见⇒插入/裁剪/批次侧。
- 1.7.4 归类：平台实现缺口被 Ok(()) 语义掩埋，非应用层 bug、非 wgpu 报错。
- 复跑：./scripts/build-probe-hap.sh --capability → backlog/docs/device/capability-page.jpeg + capability-hilog.log（页内按 c 切换，IME 开着先 Ctrl-I）。
<!-- SECTION:NOTES:END -->
