# HERDR 补丁重放：gpui-pre 0.3.8 → 0.3.11

对应 backlog 任务 `1.1.6`（A1）。基线仓库 `herdr-app`（`ohos-port`，HEAD `4deb605`，version 0.1.16），
工作分支 `a1/gpui-pre-0.3.11`。范围：**仅 macOS 原生构建**，不含 OHOS 目标（1.2 另行处理）。

参考实现 `gpui-ohos` 依赖 `gpui-pre =0.3.11`（上游 pristine），本轮全程只读，未修改一个字节。

---

## 1. 结论摘要

| 项 | 结论 |
| --- | --- |
| `HERDR:` 标记总数（全仓） | 111 处 / 50 文件 |
| 其中 `vendor/gpui-kit/` | 74 处 / 27 文件，**自家 crate，不在升级范围** |
| 非 gpui-kit 合计 | 37 处 / 30 文件 |
| 其中本轮需升级的 `gpui-pre` 六件套 | **37 处 / 20 文件** |
| 其余 patch crate（taffy / zed-xim / xim-ctext / quickjs-jit-runtime） | 8 处 / 10 文件，**本轮不动**（见 §5） |
| 37 处判定 | **30 处保留重放**，**7 处不适用**（6 处被上游 0.3.11 完整覆盖、1 处语义被上游重构吸收） |
| 真实补丁面 | **不是 37 处**：0.3.8 的 vendor 里有约 1266 行无标记的 HERDR 改动，跨 **42 个源文件 / 6 个 crate**（见 §2） |

> **最重要的发现**：`HERDR:` 标记只覆盖了补丁面的一小部分。herdr 的 `vendor/gpui-pre` 是
> crates.io 0.3.8 的 `cargo vendor` 产物（`Cargo.toml.orig` 与上游 tarball 逐字节一致），
> 但 `src/` 有大量**没有 `HERDR:` 标记**的功能改动（`image_resource()`、`RenderImage::with_animation()`、
> `App::with_activation_policy()`、`OptionAsAlt` 整套、`render-to-image` feature 等）。
> 只按标记重放会丢功能，因此本轮按**文件级三方合并**重放，标记只是校验点。

---

## 2. 真实补丁面（按文件）

三方合并口径：以 crates.io 上的 pristine 0.3.8 为 base、pristine 0.3.11 为 dst、
herdr 的 vendor 为 ours，`git merge-file` 逐文件重放。

| crate | 上游 0.3.8→0.3.11 变更文件数 | 被 herdr 改过的文件数 | 说明 |
| --- | --- | --- | --- |
| gpui-pre | 67 | 11 + Cargo.toml | 核心 crate，改动最大 |
| gpui-pre-wgpu | 10 | 4 + `colr.rs`(新) + `test-assets/`(新) + Cargo.toml | COLR 子集字体支持 |
| gpui-pre-apple | 16 | 2 + Cargo.toml | 0.3.11 起接管了 macOS 文本系统 |
| gpui-pre-macos | 14 | 6 + Cargo.toml | 窗口/事件/激活策略 |
| gpui-pre-linux | 15 | 7 + `x11/xkb.rs`(新) + Cargo.toml | Wayland/X11 |
| gpui-pre-windows | 12 | 9 + build.rs + `shaders.hlsl` + Cargo.toml | DirectX |

合计 **42 源文件 + 6 个 Cargo.toml**。清单（相对 `vendor/`）：

```
gpui-pre:          src/app/visual_test_context.rs src/app.rs src/asset_cache.rs src/assets.rs
                   src/elements/img.rs src/platform/keystroke.rs src/platform.rs
                   src/text_system/line.rs src/text_system/line_layout.rs src/text_system.rs src/window.rs
gpui-pre-wgpu:     src/cosmic_text_system.rs src/gpui_wgpu.rs src/wgpu_atlas.rs src/wgpu_renderer.rs
                   src/colr.rs(NEW) test-assets/*(NEW)
gpui-pre-apple:    src/metal_atlas.rs src/metal_renderer.rs
gpui-pre-macos:    src/display_link.rs src/events.rs src/gpui_macos.rs src/platform.rs
                   src/text_system.rs src/window.rs
gpui-pre-linux:    src/linux/{platform,wayland/client,wayland/window,x11/client,x11/window,
                   x11/xim_handler,x11,xdg_desktop_portal}.rs src/linux/x11/xkb.rs(NEW)
gpui-pre-windows:  build.rs src/{direct_write,directx_atlas,directx_renderer,events,gpui_windows,
                   keyboard,platform,window}.rs src/shaders.hlsl
```

六个 manifest 的差异极小：每个 crate 加一个 `render-to-image` feature（0.3.11 已发布版本没有它），
必须随升级重新加回，否则 herdr 的窗口捕获 API 会被 `#[cfg]` 掉。

---

## 3. 37 处 `HERDR:` 标记逐条判定

行号为 **0.3.8 vendor 中的位置**；「重放后」为 0.3.11 树中的位置。

### 3.1 gpui-pre（7 处，全部保留）

| # | 位置 | 意图 | 判定 | 重放后 / 依据 |
| --- | --- | --- | --- | --- |
| 1 | `gpui-pre/Cargo.toml:53` | `render-to-image` 是生产 API，不依赖 test 设施 | 保留 | `Cargo.toml:54` |
| 2 | `gpui-pre/src/text_system.rs:532` | `font_metrics()`：终端单元格几何要**未缩放**度量 | 保留 | `text_system.rs:502`，干净合并 |
| 3 | `gpui-pre/src/text_system.rs:537` | `font_table()`：终端要读 OpenType 表，但不改 UI 度量 | 保留 | `text_system.rs:507`，干净合并 |
| 4 | `gpui-pre/src/window.rs:1204` | 区分「空场景」与「还没画过的窗口」 | 保留 | `window.rs:1256` |
| 5 | `gpui-pre/src/window.rs:7582` | 分离的 update 闭包在阶段之间 flush App effects | 保留 | `window.rs:7989` |
| 6 | `gpui-pre/src/text_system/line.rs:53` | `with_cell_positions()`：把终端 cluster 落到显式格边界（**1.4 的关键依赖**） | 保留 | `line.rs:53`，干净合并；结构未变，见 §6 |
| 7 | `gpui-pre/src/platform.rs:1453` | `PlatformTextSystem::font_table()` trait 方法 | 保留 | `platform.rs:1560`（带默认实现 `None`） |

### 3.2 gpui-pre-apple（2 处，1 保留 / 1 不适用）

| # | 位置 | 意图 | 判定 | 依据 |
| --- | --- | --- | --- | --- |
| 8 | `gpui-pre-apple/Cargo.toml:35` | `render-to-image` 生产 API | 保留 | `Cargo.toml:35` |
| 9 | `gpui-pre-apple/src/metal_renderer.rs:580` | 「绝不去 acquire drawable：被遮挡/最小化时会阻塞」 | **不适用（上游已覆盖）** | 0.3.11 新增 `render_offscreen(scene, viewport_size)`，注释原文即 "CAMetalDisplayLink owns the drawable, so render into a texture we own"，语义与 HERDR 补丁一致 |

### 3.3 gpui-pre-macos（8 处，3 保留 / 5 不适用）

| # | 位置 | 意图 | 判定 | 依据 |
| --- | --- | --- | --- | --- |
| 10 | `gpui-pre-macos/Cargo.toml:35` | `render-to-image` 生产 API | 保留 | `Cargo.toml:35` |
| 11 | `gpui-pre-macos/src/window.rs:668` | 空闲窗口停掉 display link（`step`）+ 唤醒用字段 | **不适用（上游已覆盖）** | 0.3.11 `display_link.rs:305 pub struct MetalFrames { source: RefCell<Option<MetalFrameSource>>, woken: Cell<bool> }`，`begin_frame()` / `end_frame(used_drawable) -> bool` 在「GPUI 既没画也没要新帧」时暂停 link |
| 12 | `gpui-pre-macos/src/window.rs:1399` | dispatch source 的 context 就是 native view，随窗口走 | **不适用（上游已覆盖）** | `MetalFrames::replace()` 接管 context 生命周期 |
| 13 | `gpui-pre-macos/src/window.rs:2044` | `frame_waker()`：GPUI 需要新帧时调用，可能在任意线程 | **不适用（上游已覆盖）** | 0.3.11 `window.rs:2159 frame_waker()` 直接 `metal_frames.wake()`；herdr 版本是同一 impl 内的重复定义 |
| 14 | `gpui-pre-macos/src/window.rs:3366` | `step()`：连续几个 vsync 无唤醒就不画 | **不适用（上游已覆盖）** | `MetalFrames::end_frame(used_drawable)`（`window.rs:3461`） |
| 15 | `gpui-pre-macos/src/window.rs:3381` | `wake_frames()`：窗口又需要帧了 | **不适用（上游已覆盖）** | `MetalFrames::wake()`（`window.rs:2158 schedule_frame()` / `:2159 frame_waker()`） |
| 16 | `gpui-pre-macos/src/gpui_macos.rs:2` | 逐字 vendored 的 AppKit 绑定，用上游自己的 lint 设置 | 保留 | `gpui_macos.rs:2` |
| 17 | `gpui-pre-macos/src/display_link.rs:342` | `main_queue_source()` 辅助函数，给上面的唤醒机制用 | **不适用（无消费者）** | 0.3.11 在 `WindowFrameSource::new` 里内联同样的 `DispatchSource::new + set_context + set_event_handler_f + resume`，语义等价；herdr 版本已无调用方 |

### 3.4 gpui-pre-wgpu（6 处，5 保留 + 1 上游已覆盖但保留注释）

| # | 位置 | 意图 | 判定 | 依据 |
| --- | --- | --- | --- | --- |
| 18 | `gpui-pre-wgpu/Cargo.toml:35` | `render-to-image` 生产 API | 保留 | `Cargo.toml:35` |
| 19 | `gpui-pre-wgpu/src/wgpu_renderer.rs:265` | atlas 有效性必须活得比一次性的 redraw 请求久 | 保留 | `wgpu_renderer.rs:266` |
| 20 | `gpui-pre-wgpu/src/wgpu_renderer.rs:270` | 请求重绘不能把旧的 atlas-backed 场景变成可捕获 | 保留 | `wgpu_renderer.rs:271` |
| 21 | `gpui-pre-wgpu/src/wgpu_renderer.rs:1132` | `render_to_image()`：重放上一帧，不碰 presentation surface | 保留 | `wgpu_renderer.rs:1157` |
| 22 | `gpui-pre-wgpu/src/wgpu_renderer.rs:1276` | 窗口与 headless 测试的 readback 逐字节一致（padding strip + BGRA swap + mapped range） | **不适用（上游已覆盖）** | 0.3.11 把整段读回逻辑抽成 `WgpuCore::read_texture()`，herdr 现只 `Ok(image)`；注释保留作说明。**⚠ 2026-11-20 A2 复核**：herdr 重构成 `read_texture()` 时丢掉了 `.get_mapped_range()` 的 `?`（wgpu 30 起返回 `Result<BufferView, MapRangeError>`，见 `wgpu-30.0.1/src/api/buffer.rs:421`），只在 Linux/Windows 目标下报 `E0599`，**macOS 走 Metal 看不到**。已在 `ccfd78c` 补回 `map_err(...)?`；下次 `cargo vendor` 重放这一行必须重新验 |
| 23 | `gpui-pre-wgpu/src/cosmic_text_system.rs:624` | Swash 解码零宽/零高 alpha 位图会 panic，需守卫 | 保留 | `cosmic_text_system.rs:634` |

### 3.5 gpui-pre-linux（8 处，全部保留；macOS 不编译，仅为一致性重放）

| # | 位置 | 意图 | 判定 | 重放后 |
| --- | --- | --- | --- | --- |
| 24 | `gpui-pre-linux/Cargo.toml:38` | `render-to-image` 生产 API | 保留 | `Cargo.toml:38` |
| 25 | `gpui-pre-linux/src/linux/xdg_desktop_portal.rs:14` | 事件循环启动前先 seed 第一个窗口 | 保留 | `:14` |
| 26 | `gpui-pre-linux/src/linux/wayland/client.rs:2120` | dead key 的物理 US 键不能进 Kitty 输入 | 保留 | `:2218` |
| 27 | `gpui-pre-linux/src/linux/wayland/window.rs:1115` | 只有合成器真的退回窗口化才恢复尺寸 | 保留 | `:1131` |
| 28 | `gpui-pre-linux/src/linux/wayland/window.rs:1963` | 捕获用窗口自己的 atlas，不 acquire display surface | 保留 | `:2026` |
| 29 | `gpui-pre-linux/src/linux/x11/client.rs:1209` | 同上（Kitty 输入） | 保留 | `:1209` |
| 30 | `gpui-pre-linux/src/linux/x11/window.rs:1747` | 同上（atlas 捕获） | 保留 | `:1751` |
| 31 | `gpui-pre-linux/src/linux/platform.rs:135` | portal 报 dark 之前不要先画浅色兜底 | 保留 | `:140` |

### 3.6 gpui-pre-windows（6 处，全部保留；macOS 不编译）

| # | 位置 | 意图 | 判定 | 重放后 |
| --- | --- | --- | --- | --- |
| 32 | `gpui-pre-windows/Cargo.toml:38` | `render-to-image` 生产 API | 保留 | `Cargo.toml:38` |
| 33 | `gpui-pre-windows/src/keyboard.rs:20` | 原生 dead-key 状态属于 UI 线程，跨窗口共享 | 保留 | `keyboard.rs:20` |
| 34 | `gpui-pre-windows/src/directx_renderer.rs:89` | plain quad 的 shader，复用 `quad_pipeline` 的 buffer | 保留 | `:89` |
| 35 | `gpui-pre-windows/src/directx_renderer.rs:1684` | 无边框无圆角的纯色背景（`render-to-image` 的 cfg 放宽） | 保留 | `:1684`，配置改成 `#[cfg(any(test, feature="test-support", feature="render-to-image"))]` |
| 36 | `gpui-pre-windows/src/directx_renderer.rs:1707` | 混合批次拆成 plain / 非 plain 两段画 | 保留 | `:1707` |
| 37 | `gpui-pre-windows/src/directx_renderer.rs:2173` | plain quad 必须与 `quad_fragment` 画得一致 | 保留 | `:2173` |

### 3.7 「不适用」7 条的原因归类

| 类别 | 条数 | 条目 |
| --- | --- | --- |
| 上游 0.3.11 完整实现了同一语义（`MetalFrames` 帧停放） | 5 | #11 #12 #13 #14 #15 |
| 上游重构后语义被吸收、原补丁代码消失 | 1 | #9（`render_offscreen`） |
| 上游重构后原补丁的辅助函数失去调用方 | 1 | #17（`main_queue_source`） |

另有 **#22** 属「代码已被上游 `WgpuCore::read_texture()` 取代」，但保留了注释作为语义说明，
计为保留而非不适用。

---

## 4. 0.3.8 → 0.3.11 API 差异清单（影响 herdr 的部分）

### 4.1 macOS

| 变更 | 0.3.8 | 0.3.11 | herdr 侧处理 |
| --- | --- | --- | --- |
| AppKit 绑定层 | `cocoa` / `objc`（`msg_send!` + `id`） | `objc2` / `objc2_app_kit`（`&NSEvent`、`Retained<T>`、`NSEventModifierFlags::{Control,Option,Shift,Command,Function,AlphaShift}`） | 整个 `events.rs` 由 herdr 手工移植；OptionAsAlt / dead-key / caps-lock / posted-text 四组行为逐条搬过去 |
| 文本系统所在 crate | `gpui-pre-macos/src/{text_system,open_type}.rs` | `gpui-pre-apple/src/{text_system,open_type}.rs`，`MacTextSystem` → `AppleTextSystem` | herdr 的 `font_table()` 重放到 `gpui-pre-apple/src/text_system.rs:182` |
| 帧驱动 | `CVDisplayLink` + herdr 自建 dispatch source | `FrameSource::Metal(MetalFrames)` / `FrameSource::DisplayLink`，`MetalFrames::{begin_frame,end_frame,wake,replace,is_attached}` | 删掉 herdr 的 wake_source/woken/idle_frames/step/wake_frames，改用上游 |
| renderer 构造 | `new_renderer(ctx, a, b, c, d)`（5 参） | `new_renderer(renderer_context, false, use_display_p3)`（3 参，`gpui-pre-macos/src/window.rs:1010`） | 直接跟随 |
| Metal 纹理接口 | `&Texture` | `&ProtocolObject<dyn MTLTexture>` | `read_texture_to_image` 跟随 |
| `WindowTextSystem` 所有权 | `Arc<WindowTextSystem>` | `Rc<WindowTextSystem>` | `gpui-pre/src/window.rs` 字段类型跟随 |
| `render-to-image` 的 cfg | 0.3.8 上游无 `render_offscreen`；herdr 自己写捕获 | 上游把 `render_offscreen`/`read_texture_to_image` 放在 `test`/`bench-support`/`test-support` 之后 | 三处 cfg 追加 `feature = "render-to-image"`，否则生产构建没有捕获 |
| 激活策略 | — | 上游只有 `Regular`/`Accessory` | herdr 的 `ActivationPolicy::Prohibited` 分支保留 |

### 4.2 其他平台（不参与 macOS 构建，但需保持一致）

| 变更 | 处理 |
| --- | --- |
| `gpui-pre-windows`：自由函数 `translate_accelerator(msg: &MSG) -> Option<()>` 被删除，改成方法 `fn translate_accelerator(&self, msg: &MSG) -> bool`（`platform.rs:1242`） | herdr 的 `DEAD_KEYS.with(|state| state.observe(msg))` 移到方法首行 |
| `gpui-pre-windows`：`test-support` cfg 收紧 | 恢复成 `any(test, test-support, render-to-image)` |
| `gpui-pre-wgpu`：`cosmic_text_system` 不再 `remove_face(font.id())` | 上游已修，herdr 补丁删除 |
| `gpui-pre-wgpu`：像素读回抽进 `WgpuCore::read_texture()` | 跟随上游 |
| 上游新增两个分隔符相关测试（`*_separators_preserve_shaped_line_cursor`） | 与 herdr 的 `missing_characters_have_no_glyph()` 并存 |

---

## 5. 其他 patch crate 是否需要跟版本

`[patch.crates-io]` 里另外四个 crate **本轮不动**，理由如下：

| crate | 版本 | 是否跟随 | 理由 |
| --- | --- | --- | --- |
| `taffy` | ~~0.13.0~~ **已于 1.1.11 删除 vendored 拷贝** | — | 只被 gpui 内部使用，0.3.11 的依赖声明未变；升级属独立任务。herdr 在此有 1 处补丁（`compute/flexbox.rs:833` `unwrap_or_else` 避免显式 min size 被覆盖） |
| `zed-xim` | 0.4.0-zed | 否 | 仅 Linux/X11 输入法路径，macOS 不编译。2 处补丁（`client.rs:52` 坏输入不杀进程、`x11rb.rs:587` 按字节读单条消息） |
| `xim-ctext` | 0.3.0 | 否 | 同上，1 处补丁（`lib.rs:90` COMPOUND_TEXT 编码起点） |
| `quickjs-jit-runtime` | 0.12.11（源 pinned rev `96593cd` + longbridge/quickjs-jit#38） | 否 | 与 gpui 无关；4 处补丁（`lib.rs:2807` 复制全局 call feedback、`lib.rs:3539` 完整 poll 一遍 pending job） |

结论：**只需升级 gpui-pre 六件套**；另外四个保持原版本，升级它们会引入与本任务无关的风险。

---

## 6. `with_cell_positions` —— 1.4 的关键依赖

```rust
// vendor/gpui-pre/src/text_system/line.rs:53（0.3.11 树中位置未变）
pub fn with_cell_positions(mut self, positions: &[(usize, Pixels)], width: Pixels) -> Self
```

被 `herdr-app/src/terminal.rs:2061` 在 `shape_line(...)` 之后调用，把 `glyph.position.x`
吸附到显式格边界。

**结论：0.3.11 的结构没有变，语义也没有变。**

- `ShapedLine { layout: Arc<LineLayout>, text: SharedString, decoration_runs }`（`line.rs:43`）——一致
- `LineLayout.runs: Vec<ShapedRun>`（`line_layout.rs:30`）、`ShapedRun.glyphs: Vec<ShapedGlyph>`（`:41`）——一致
- 实现体仍是 `Arc::make_mut(&mut self.layout)` 后按 `positions.partition_point(|(index, _)| *index <= glyph.index).saturating_sub(1)` 逐 cluster 偏移，最后 `layout.width = width`

该函数是**逐字节干净合并**进 0.3.11 的，不需要任何适配。

---

## 7. 需要长期维护的补丁边界

### 7.1 上游永远不会有的（herdr 必须永久自持）

1. **`render-to-image` feature（6 个 crate）** —— 上游把帧捕获当测试设施，herdr 当生产 API。
   每次升级都要把 feature 和对应 `#[cfg]` 加回去（`metal_renderer`、`wgpu_renderer`、`window`、`directx_renderer`）。
2. **`with_cell_positions()`** —— 终端语义，上游没有终端。
3. **`font_metrics()` / `font_table()` / `PlatformTextSystem::font_table()`** —— 终端单元格几何与 OpenType 表读取（连字、Powerline 宽度）。
4. **COLR 子集支持**（`gpui-pre-wgpu/src/{colr.rs,test-assets/}`）—— 上游没有 COLRv1 渲染。
5. **`OptionAsAlt` 全套**（macOS events + `Keystroke.option_side`）—— 终端里 Option 必须能当 Alt。
6. **`Keystroke.unshifted_key`** —— `cmd-shift-x` 也要匹配 `cmd-x`。
7. **`ActivationPolicy::Prohibited`** —— CLI 检查不能以前台 app 启动。
8. **Liquid Glass（macOS 26）模糊半径走 `CGSSetWindowBackgroundBlurRadius`** —— 私有 API，上游不会用。
9. **IME 判定去掉 `kTISPropertyInputSourceIsASCIICapable`** —— ASCII-capable 的输入法（越南语 Telex）也能组字。
10. **dead-key 不提前吐 spacing accent**、**输入法 posted text 交给 NSTextInputClient**、**Caps Lock 参与文本生成**。
11. **Kitty 输入里过滤 dead key 的物理 US 键**（Linux X11/Wayland）。
12. **Windows dead-key 状态跨窗口共享**（`DEAD_KEYS` thread_local）。

### 7.2 可以向上游提议的

1. **空闲窗口停放帧（`MetalFrames`）** —— 0.3.11 已自己做了，说明上游认可该需求；herdr 已删除自有实现，
   后续只需跟进上游。
2. **像素读回逐字节一致** —— 已上游化（`WgpuCore::read_texture()`）。
3. **`cosmic_text_system` 不再 `remove_face`** —— 已上游化。
4. **Swash 零尺寸位图 panic 守卫** —— 是上游 bug，建议提 issue/PR（`gpui-pre-wgpu/src/cosmic_text_system.rs`）。
5. **`render_to_image` 作为正式 feature** —— 若上游愿意接受，可省掉每轮 6 个 manifest 的补丁。

---

## 8. 会让 1.2（OHOS 目标）变难的点

1. **`objc2` 全量替换 `cocoa`/`objc`**：macOS 事件层现在是 `objc2_app_kit` 类型。OHOS 侧若要复用
   任何 macOS 事件/窗口逻辑，只能按 `Platform`/`PlatformWindow` trait 走，不能复用 `events.rs` 的实现体。
2. **macOS 文本系统搬进 `gpui-pre-apple`，且与 Metal 渲染同 crate**：OHOS 无法只依赖
   `gpui-pre` + 自己的渲染后端，必须确认 `gpui-pre-apple` 的 `text_system` 是否可独立使用（它现在
   与 `metal_renderer.rs`、`shaders.metal` 同 crate，build 会拉 Metal）。
3. **`WindowTextSystem` 由 `Arc` 改为 `Rc`**：任何跨线程持有文本系统的假设（包括 OHOS 侧的
   renderer 线程）都不再成立。
4. **`FrameSource`/`MetalFrames` 是 Apple 专属抽象**：OHOS 需要实现自己的 `PlatformWindow::
   schedule_frame()`/`frame_waker()`，不能再照抄 herdr 之前那套 dispatch-source 方案（已删除）。
5. **`render-to-image` 的 cfg 面更宽**：若 OHOS 侧也想做窗口捕获，需要在 `gpui-pre-wgpu`
   的 `render_to_image` 路径上再加一个后端分支。
6. **上游 churn 很大**（gpui-pre 67 个文件变更，herdr vendor 对比 0.3.11 有 1.5 万行 diff）：
   下一次升级（0.3.11 → 0.3.13）应复用本文的三方合并流程，不要再靠 `HERDR:` 标记定位。

---

## 9. 复现步骤

```bash
export PATH="$HOME/.cargo/bin:$PATH"          # rustup 不在此机器 PATH 上
export RUSTUP_TOOLCHAIN=nightly-2026-11-12    # 0.3.8 与 0.3.11 都需要 nightly（std::hint::cold_path）
cargo build
cargo test
```

前置条件（本机原本缺失，已补）：

- `zig 0.16.0`：`crates/ghostty-sys/build.rs` 需要它，装在 `~/.local/zig-0.16.0`
- `vendor/ghostty` 子模块：`git submodule update --init --depth 1 vendor/ghostty`

构建日志与测试结果见回报与 `/tmp/a1-*.log`。

---

## 10. 实施结果（2026-11-20，分支 `a1/gpui-pre-0.3.11`）

### 10.1 结果

| 项目 | 升级前（0.3.8） | 升级后（0.3.11） |
| --- | --- | --- |
| `cargo build`（nightly-2026-11-12） | `Finished dev profile ... in 2m 19s`，EXIT=0 | `Finished dev profile ... in 33.00s`，EXIT=0 |
| `cargo test` | 532 passed / 0 failed / 3 ignored，EXIT=0 | 532 passed / 0 failed / 3 ignored，EXIT=0 |
| 测试轮次 | 5 个 target（528 / 0 / 1+1 ignored / 2 / 1） | 同左，逐项一致 |

日志：`/tmp/a1-baseline-build-nightly.log`、`/tmp/a1-baseline-test.log`、`/tmp/a1-after-build.log`、`/tmp/a1-after-test.log`。
（`/tmp/a1-baseline-build.log` 是 stable 1.94.0 的失败记录：6 × `E0658 cold_path`，见 §9。）

### 10.2 37 处标记的最终处置

- 保留并重放：30
- 不适用（上游已覆盖 / 目标代码消失）：7（明细见 §3.7）

### 10.3 重放中新发现、必须长期自持的 3 个 gpui-pre 补丁

这三处是 0.3.11 才出现的，不在最初 37 处标记里，已写入 vendor 并带 `HERDR:` 注释：

1. `vendor/gpui-pre/src/keymap/binding.rs` —— 新增 `KeyBinding::load_with_mapper`，签名等同 0.3.8 的 `load`（收 `&dyn PlatformKeyboardMapper` 而非 `&App`）。原因：herdr 的 `src/keys.rs` 在 `App` 存在之前解析 `keys.json`（`src/macos.rs` 等 3 个普通 `#[test]` 里也在用），而 0.3.11 的 `load` 要 `&App` 才能解析 `secondary-`、`new` 要求 `&'static str`。上游不会提供这条路径，属永久补丁。
2. `vendor/gpui-pre/src/platform/keystroke.rs` —— `Keystroke::parse_internal` 改 `pub(crate)`，让上面那条能在不持 `App` 时按 0.3.8 语义解析（不解析 `secondary-`）。
3. `vendor/gpui-pre/src/platform/keystroke.rs` —— `parse_internal` 在 `os == None` 时回落到宿主 OS。原因：gpui-kit 自己的默认键位（`crates/base/src/{combobox,select,input/base/state}.rs`）在 `KeyBinding::new` 里就用了 `"secondary-enter"`，0.3.11 对 `None` 直接返回 `InvalidKeystrokeError`，会在运行时 `unwrap()` 崩溃（实测：`mods::lifecycle_tests::herdr_checking_is_false_in_a_live_load` 等 95 个用例 panic）。回落后行为与 0.3.8 一致，可以向上游提议（"OS-less parse should default to host OS"）。

### 10.4 非 vendor 的适配改动（单独一个 commit）

| 文件 | 原因 |
| --- | --- |
| `src/keys.rs` | 用 `KeyBinding::load_with_mapper`；测试里 `Keystroke::parse_with_os(.., OperatingSystem::Mac)`（`parse` 现在要 `&'static str`） |
| `src/macos.rs` | `keystrokes()[0].unparse(OperatingSystem::Mac)` |
| `vendor/gpui-kit/crates/base/src/text/node.rs` | `Window::text_system()` 返回 `&Rc<..>`（既不 `Send` 也不 `Sync`），`TableColumnWidths` 改成存分配地址 `usize`，恢复 `ParsedContent: Send`，`background_spawn` 才编译得过 |
| `vendor/gpui-kit/crates/base/src/input/editor/lsp/{definitions,hover}.rs`、`.../questionnaire/keyboard.rs` | `Modifiers::secondary(&self, cx: &App)` |
| `vendor/gpui-kit/crates/shell/src/engine/quickjs/window_api.rs` | `cx.bind_keys()`：先用 live `App` 解析每个 keystroke 并收集 `Vec<KeyBinding>`，再单独 `app.bind_keys(..)`（避免同一 `app` 双重借用） |
| `vendor/gpui-kit/Cargo.toml` | 6 个 gpui-pre 系依赖 `=0.3.8` → `=0.3.11`（否则 `gpui-base` 的 `=0.3.8` 要求无法解析；此行不是 `HERDR:` 补丁） |
| `THIRD-PARTY-NOTICES` | `Cargo.lock` 的许可证清单变了（少了 cocoa / core-graphics2 / bzip2，多了 criterion / ciborium / alloca），用 `bun scripts/notices.ts` + `cargo-about 0.9.3` 重新生成 |

### 10.5 1.4 关键依赖确认

`with_cell_positions(mut self, positions: &[(usize, Pixels)], width: Pixels) -> Self` 干净合并进 `vendor/gpui-pre/src/text_system/line.rs:54`，函数体逐字未变；0.3.11 的 `ShapedLine`（`line.rs:43`）、`LineLayout`（`line_layout.rs:20`，`runs`/`glyphs`）结构未变，**语义与结构均无变化**，`src/terminal.rs:2061` 的调用点不需要改。

---

## 11. 待办 / 已知风险

- [ ] `gpui-pre-apple` 的 `text_system` 是否与 Metal 渲染解耦（影响 1.2）
- [ ] 下一次升级（0.3.13）按本文流程重跑，验证流程可复用
- [ ] `Swash` 零尺寸守卫建议上游化
