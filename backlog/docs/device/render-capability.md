# G1 渲染能力对账：gpui-ohos 渲染面三态表

> 任务：TASK-1.7.1。在真机（`45N0225614000270` / HPR-W72 / 2in1 / API 26 / scale_factor 1.8）上，把
> herdr-app 实际会用到的渲染面逐个判定成**可用 / 静默失败 / 崩溃 / 不支持（无 API）/ 未判定**，
> 给 1.4（终端核心）与 1.5（UI 外壳）一张可信能力表。
>
> 约束（本文件遵守）：`/Users/zhongyuan.li/Documents/github/gpui-ohos` 与 `herdr-app` 都**一个字节没改**，
> 所有新代码落在本仓库 `probe/` 与 `scripts/build-probe-hap.sh`；诊断用的 gpui-ohos 副本放在 `/tmp` 下。

- 日期：2026-11-20 / 2026-11-21
- 结论：**11 项可用，2 类静默失败（共 3 个面），2 项 API 层面不支持，2 项未判定**。
  静默失败不是散发现象：`paint_image` 与彩色 emoji 共用**同一个根因**（一行可修），SVG 是**另一个**独立缺口。

---

## 1. 交付物

| 文件 | 内容 |
| --- | --- |
| `backlog/docs/device/capability-page.jpeg` | 能力清单页（**上游原样**的 gpui-ohos 构建）：一次截图读出所有三态 |
| `backlog/docs/device/capability-hilog.log` | 同上，13 行逐行判定日志 |
| `backlog/docs/device/capability-page-fixed.jpeg` | 同一张页，**只改一行格式**（`Rgba8Unorm`）后的对照：行 05 立刻出现彩色格子 |
| `backlog/docs/device/capability-multiwindow-fixed.jpeg` | 同上构建，点击行 11 打开的第二窗口（附彩色 emoji 对照） |
| `probe/src/capability.rs` | 能力清单页实现（12 行，每行一个 API + 一个只有它能画出来的特征） |
| `scripts/build-probe-hap.sh --capability` | 一条命令：构建 → 安装 → 唤起 → Ctrl-I → `c` → 截图 → 拉 hilog |

### 怎么读这张页

窗口打开后按 `c`（IME 开时先按 `Ctrl-I` 关掉，否则可打印键会被 IME 客户端吞掉）切到清单页，
再按一次 `c` 回到 147×37 网格页。每行左边是 API 名，右边是**只有该 API 能画出来的特征**：

| 行 | 特征（应该看到什么） |
| --- | --- |
| 01 quad fill | 一块实心青色矩形 |
| 02 quad rounded + border | 同色系绿块，四角有圆角、外圈有 1px 边框 |
| 03 shadow | 紫块四周/下方有柔光晕（不是实边） |
| 04 text (mono sprite) | `Hermes 中文 A你B 0123456789` 一行可读文字 |
| 05 image (`paint_image`) | 16×16 的 ANSI 16 色棋盘格，带 1px 白边 |
| 06 svg | 一个黄色三角（`<svg>` 内联字节，`svg().data()`） |
| 07 clip (`overflow_hidden`) | 48px 盒子里只有左上 30×30 的红色块，其余被裁掉 |
| 08 opacity (group 0.35) | 与行 02 同色但明显变暗的绿块 |
| 09 hit-test (`on_click`) | 青色块，中间的计数器点一次 +1 |
| 10 cursor (`cursor_pointer`) | 蓝色块，悬停时系统指针变手型 |
| 11 multi-window (`open_window`) | 黄色块，点一次弹出一个 360×240 第二窗口 |
| 12 offscreen (clipped child) | 48px 盒子里**什么都没有**（子块被推到盒外） |

### 复跑

```bash
cd ~/Documents/github/herdr-ohos-project
export PATH="$HOME/.cargo/bin:$HOME/.local/zig-0.16.0:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-11-12
./scripts/build-probe-hap.sh --capability        # 产物覆盖 backlog/docs/device/capability-*
```

坑（都会让你拿到假证据，务必遵守）：

- **锁屏**：设备闲置约 60s 就锁屏，`snapshot_display` 会拍到锁屏壁纸。脚本已内置 `power-shell wakeup`，
  手动复跑时也要先 wakeup 再 `aa start` 再截图，并用 `pidof com.herdr.probe` 确认进程活着。
- **旧 `.so`**：改了 Rust 代码一定要先 `rm -rf probe/ohos/entry/build`，否则 hvigor 会打包上一次的库。
- **hilog 等级**：探针自身 `log::info!` 在探针进程里能出，但**在绘制路径（render/paint）里调用时丢失**；
  `log::warn!` 稳定可见，清单页的逐行日志就是 warn 级。gpui-ohos 内部的 `log::info!` 从不出现在 hilog。
- **坐标**：截图是 3296×2472 的**物理像素**，逻辑坐标 = 物理 / 1.8；`uitest uiInput click` 用逻辑坐标。

---

## 2. 三态表

"静默"一列 = 失败时是否有任何日志/返回值可察觉。"修复方/工时"是**本仓库自修**的估算，不是上游排期。

| # | API / 面 | 三态 | 现象（真机） | 证据 | herdr 依赖 | 静默 | 修复方 / 工时 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `Window::paint_quad` 纯色 | **可用** | 实心色块颜色精确 | `capability-page.jpeg` 行 01 | 终端背景/前景/光标块/选中 | — | — |
| 2 | `paint_quad` + 圆角 + 边框 | **可用** | 圆角、1px 边框、`border_color` 均正确 | 行 02 | 圆角卡片、焦点框、标签页 | — | — |
| 3 | 阴影 `BoxShadow`（Shadows batch，path 光栅化） | **可用** | 紫块外可见柔光晕（非实边） | 行 03 | 浮层/菜单/提示阴影 | — | — |
| 4 | 文字 mono sprite（`ShapedLine::paint`） | **可用** | 中英数混排逐字对齐（147×37 网格整屏无错位） | 行 04、`b3-grid.jpeg` | 终端主体 | — | — |
| 5 | 下划线 / 删除线（Underlines batch） | **可用** | 网格页 `BOLD UNDERLINE` 行下划线可见、颜色随字色 | `b3-grid-debug.jpeg` | SGR 4/9 | — | — |
| 6 | 彩色 emoji / 彩色字形（polychrome glyph） | **静默失败** | 形状排好了（`glyph '🙂' u+1f642 advance_dev=42.58 cells=2.03 notdef=false`）但像素全无；状态行 `glyphs: emoji=` 后面是空的 | `capability-page.jpeg`（对比 `capability-multiwindow-fixed.jpeg` 里的 `emoji=🙂`） | 图标字号、状态符号、emoji 提示 | **是** | 上游/自修 0.5h（与 #7 同一行） |
| 7 | `paint_image`（含 alpha / 缩放 / tiling） | **静默失败** | 每帧 `images=1`、`paint_image` 返回 `Ok`，屏幕右上 40×40 色块**完全不存在**；页上行 05 空白 | `capability-page.jpeg` 行 05、`finding-image-missing.png` | 图片预览、图标位图、截图展示 | **是** | 上游/自修 0.5h（见 §3；修后需复测 alpha/tiling） |
| 8 | SVG（`svg().data()` → `Window::paint_svg`） | **静默失败** | 行 06 空白 | `capability-page.jpeg` 行 06（`capability-page-fixed.jpeg` 里同样空白） | 图标、logo、矢量 UI | **是** | 上游/自修 4–8h（需接 `SvgRenderer`，见 §4） |
| 9 | 矩形 clip（`.overflow_hidden()`） | **可用** | 200×200 子块只露出盒内 30×30 角落（实测物理 bbox `(106,126)-(158,180)`） | 行 07 | 终端滚动区、固定表头、列表裁切 | — | — |
| 10 | 组 opacity（`.opacity()`） | **可用** | 同色块 0.35 后明显变暗且不串色 | 行 08 | 禁用态、淡入淡出、拖拽半透明 | — | — |
| 11 | 命中测试 `on_click` / `on_hover`（clip 内外） | **可用** | 行 09 计数器点击 +1；`click event: count=1 x=… kind=…` 逐条打印 | 行 09、`b2-hilog.log` | 鼠标选区、点击定位、菜单命中 | — | — |
| 12 | 光标形状 `cursor_pointer()` | **可用**（形状不可截图） | 悬停无 panic、无错误返回；平台侧 `cursor_style: Rc<Cell<Option<(i64, CursorStyle)>>>` 已接线（`src/ohos/window.rs:80`） | 行 10 | 链接/可点区提示 | — | 复测需录屏，1h |
| 13 | 多窗口 `cx.open_window` | **可用** | 点击行 11 打开第二个窗口，自身日志 `B4 input probe window=360x203`，两个窗口各自渲染完整网格 | `capability-multiwindow-fixed.jpeg` | 设置窗口、多标签独立窗口、脱离式面板 | — | — |
| 14 | popover / `WindowKind::AnchoredPopup` | **未判定** | 平台侧有分支（`src/ohos/platform.rs:2149`、`:2207`、`:2210`）但未做探针行 | — | 补全下拉、右键菜单、tooltip | — | 判定证据见 §5（0.5h 加一行 + 1 次截图） |
| 15 | 离屏层 / 混合模式 | **不支持（无 API）** | gpui-pre 0.3.11 没有 render-to-texture、没有 blend-mode 设置项（只有 premultiplied alpha 与 group opacity） | `gpui-pre-0.3.11/src/window.rs` 全量 `paint_*` 清单 | 淡出合成、模糊、正片叠底高亮 | 不适用 | 不修：用 group opacity + 颜色预乘绕开（1.4 设计约束） |
| 16 | 滚动 offset 与 clip | **可用** | 5 帧滚动证据：内容随 offset 平移、超界被裁、`on_scroll` 收到 `delta_kind/dy/modifiers/source/phase` 全字段 | `b3-scroll-01..05.jpeg`、`b3-hilog.log` | 终端回滚 | — | — |
| 17 | 窗口 resize 后资源重建 | **可用** | 程序化 `window.resize` 与拖拽两路都触发重新布局、字号/单元格尺寸重算、无残留脏区 | `b4-resize-before.jpeg`、`b4-resize-drag.jpeg`、`b4-resize-programmatic.jpeg` | 分屏、拖拽改窗 | — | — |
| 18 | subpixel 文字 AA | **不支持（自动降级）** | 设备无 dual-source blending，gpui-ohos 自己打日志降级为灰度 AA；文字 #4 因此仍清晰可用 | hilog `W …/gpui_ohos::ohos::wgpu_context: Dual-source blending not available on this GPU. Subpixel text antialiasing will be disabled.` | 无（只影响字形锐度） | — | 不修 |
| 19 | IME 组字带（`ElementInputHandler`） | **可用**（有坑） | 提交/预编辑文本能进窗口（`b4-ime.jpeg`），但 IME 客户端会吞掉可打印键 → 所有快捷键前必须 `Ctrl-I` 或走 IME off 分支 | `b4-ime.jpeg`、`b4-hilog.log` | 拼音输入 | — | 1.5 需在应用层接管：输入态与非输入态分离（2h） |

**崩溃 / panic：0 项**。整个清单页、147×37 网格、滚动、resize、多窗口、IME 全程无 abort；
唯一见过的 `exit with signal:6` 都出自我自己往里塞 GPU readback 的重度插桩构建，与上游原样构建无关。

---

## 3. `paint_image` 根因（file:line）

**一处代码，一行修：**

```
/Users/zhongyuan.li/Documents/github/gpui-ohos/src/ohos/wgpu_atlas.rs:183
    AtlasTextureKind::Polychrome => wgpu::TextureFormat::Bgra8Unorm,   // ← 应为 Rgba8Unorm
```

机制链条（每一环都在真机上单独验证过，不是推断）：

1. `gpui-pre-0.3.11/src/window.rs:5280 Window::paint_image` 把图变成 `PolychromeSprite` 压进 `Scene`，
   并在**任何情况下**返回 `Ok(())`（`debug_assert` 之外没有失败分支）。
2. `Scene::insert_primitive`（`gpui-pre-0.3.11/src/scene.rs:84`）只在裁剪后为空时丢弃；我们的 sprite 被插入
   （往该分支塞 `panic!` 能复现 abort ⇒ 确实插入了）。
3. `Scene::batches()` 按 `tile.texture_id` 分组出 `PrimitiveBatch::PolychromeSprites{texture_id, range}`。
4. `~/Documents/github/gpui-ohos/src/ohos/wgpu_renderer.rs:1546 draw_polychrome_sprites` 用
   `WgpuAtlas::get_texture_info(texture_id)` 拿 bind group，然后 `draw(0..4, 0..n)`。
   插桩计数证明它每帧都在跑：`draws=11 poly_batch=124 poly_inst=312 poly_up=322 poly_up_bytes=114520`。
5. 图集写入侧一切正常：`WgpuAtlasState::upload_texture`（`src/ohos/wgpu_atlas.rs:249`）入队，
   `flush_uploads`（`:257`）在 `before_frame()` 里 `queue.write_texture`，
   日志逐字对得上：`up inst=0 k=1 i=0 b=(768,48,16,16) bytes=1024 head=[255,255,255,255,...]`（正是色块的白边）。
6. 但采样侧拿到的是 0：把 `fs_poly_sprite`（`src/ohos/shaders.wgsl:1531`）里
   `textureSample(t_sprite, s_sprite, input.tile_position)` 的结果直接输出，色块区域像素是 `(0,0,4)`；
   把整张 1024² 图集**全部填成紫色**再采样，依然是 0；而 `textureDimensions(t_sprite)` 明确报 1024×1024
   （shader 输出 `(71,72,102)` ⇒ r=g=0.25 ⇒ 1024/4096），`textureLoad(t_sprite,(0,0),0)` 又能读到非零值
   （~102/255）。⇒ **纹理存在、UV 正确、绑定组正确，只有"这张 Bgra8Unorm 纹理的内容"在采样时读成 0。**
7. 把格式改成 `Rgba8Unorm`（其余一个字节不动），同一份 shader 立刻读到正确颜色
   （`(255,246,255)/(103,127,111)/(226,195,210)`），色块连同白边完整出现
   （`capability-page-fixed.jpeg`、`capability-multiwindow-fixed.jpeg`）。

为什么"只有图片和 emoji 坏，文字却好"：文字走 `AtlasTextureKind::Monochrome` = `R8Unorm`（`src/ohos/wgpu_atlas.rs:181`），
彩色字形和图片走 `Polychrome` = `Bgra8Unorm`（`:183`）。在这台机器的 GLES 后端上，Bgra8Unorm 纹理**能建、能写、
能绑、能报尺寸，唯独采样为 0**，于是所有 polychrome sprite 静默消失。
顺带两点：`gpui-pre` 交给平台的是**RGBA**顺序的 `RenderImage::as_bytes`，所以 `Bgra8Unorm` 连通道顺序也是错的；
`AtlasTextureKind::Subpixel`（`:182`）同样写成 `Bgra8Unorm`，只是因为本机没有 dual-source blending、subpixel 管线
根本没建（`wgpu_renderer.rs:1133` 条件创建），目前是死代码——修的时候一并改掉，免得将来换后端再踩一次。

**给上游的修法**：`wgpu_atlas.rs:182-183` 两行改成 `Rgba8Unorm`；顺手把
`flush_uploads` 的 `bytes_per_row`（`:276`）按 `COPY_BYTES_PER_ROW_ALIGNMENT=256` 对齐（当前 16 宽的 tile 是 64 字节，
wgpu 会容忍但属于踩线用法，我们在副本里验证过对齐版本行为一致）。
**本仓库自修成本**：0.5h（改两行 + 重跑 `--capability` 取证 + 复测 alpha/tiling 两行）。

---

## 4. SVG 为什么也静默失败（另一个根因）

不是图集格式问题：SVG 光栅化后走的是**单色**图集，那条路是好的。真正原因是**没有光栅器**：

- `gpui-pre-0.3.11/src/elements/svg.rs`：`.data(&[u8])` 会把字节和一个合成路径 `__binary_svg__<hash>` 一起塞进元素，
  `paint` 因此调用 `window.paint_svg(bounds, path, Some(bytes), …)`。
- `gpui-pre-0.3.11/src/window.rs:5210-5252 Window::paint_svg`：`let Some((size, bytes)) = cx.svg_renderer.render_alpha_mask(&params, data)? else { return Ok(()) };`
  —— `PlatformServices` 里的 `SvgRenderer` 返回 `None` 就直接 `Ok(())`，一个 primitive 都不产生。
- `/Users/zhongyuan.li/Documents/github/gpui-ohos` 全仓**没有** `resvg`/`usvg` 依赖，`src/ohos/platform.rs` 里
  连 `svg` 这个词都没出现过 ⇒ `SvgRenderer` 是未接线的空实现。

⇒ 任何 `svg()` 元素（图标、logo、矢量 UI）在鸿蒙上**永远不可见**，且无任何日志。
**修法**：给 `PlatformServices` 接一个 `SvgRenderer`（`resvg`/`usvg` 光栅化到 `RenderImage`，
或复用上游其它平台实现），并把结果当 `RenderImage` 走 #7 的路径（所以 #7 必须先修）。
**自修成本**：4–8h（含 resvg 交叉编译到 arm64 OHOS 与缓存策略）。

---

## 5. 静默失败的共同根因（给 1.7.4 的判定）

**共同机制**：gpui-pre 的 `paint_*` 家族一律返回 `Ok(())`，绘制物只是 `Scene` 里的一条 primitive；
平台侧要么把 batch 静默跳过（`PrimitiveBatch::Surfaces(_) => true`，`src/ohos/wgpu_renderer.rs:1477-1480`，
注释写着 "macOS-only for video playback; Not implemented for Linux/wgpu"），要么像 #7/#8 那样
"素材/纹理/光栅器"缺一半，于是**失败的唯一表现就是"该有的像素没有"**——没有日志、没有错误、没有 panic。

**因此 1.7.4 属于哪一类**：属于"平台实现缺口被 API 的 `Ok(())` 语义掩埋"，**不是**应用层 bug，
也不是 wgpu 报错。判定规则可以固化成一条：

> 三态表里任一"静默失败"项，先在平台副本上做一次 `A/B`：把该 batch 的 shader 首行改成常量返回。
> 若常量能看见 ⇒ 几何/流水线/绑定都对，问题在**素材侧**（纹理格式、上传、光栅器）；
> 若常量也看不见 ⇒ 问题在**插入/裁剪/批次**侧（`Scene` 或 `BatchIterator`）。

我们这次就是靠这条 A/B（常量 magenta 出现在色块位置）在两步内把范围从"整条链路"缩到"纹理内容"。

**给 1.4 / 1.5 的实操结论**：

1. 图片与 emoji 必须先落地 #7 的一行修（或 vendor 一份 gpui-ohos），否则终端里的图片预览、图标、
   状态 emoji 全丢——**而界面不会报错**，最容易被当成"设计如此"。
2. 图标体系在 #8 修好前**不要用 SVG**，改用 `paint_quad` 拼几何图标或位图（位图依赖 #7）。
3. 需要"淡出/半透明遮罩"时只有 group opacity（#10 可用），没有离屏层与混合模式（#15 不支持），
   设计上避免依赖那种效果。
4. 多窗口（#13）可用，设置窗口/独立面板可以直接做；但 popover（#14）未判定，别先排期。
5. IME（#19）可用但会吞键：输入态与非输入态必须显式分离，否则所有单键快捷键在输入法打开时失效。

---

## 6. 未判定项与判定它需要的证据

| 项 | 现状 | 判定方法（1 次构建 + 1 张截图） |
| --- | --- | --- |
| popover / `WindowKind::AnchoredPopup` | 平台侧有分支（`src/ohos/platform.rs:2149`），无探针行 | 在清单页加行 13：`cx.open_window(WindowOptions{kind: WindowKind::AnchoredPopup(...)}, …)`，检查是否出现贴着锚点的小窗 + 是否随锚点移动 |
| 图片 alpha / tiling | 与 #7 同根因，修好前无法单独判定 | #7 修好后加两行：50% alpha 棋盘格（看是否透出底色）、`tile` 重复的 8×8 图案（看 `sub_tile` 语义） |
| 光标形状 | API 调用成功，但 `snapshot_display` 拍不到指针 | `hdc shell uitest uiInput` 悬停 + 录屏（`screenrecord`）取帧 |
| 波浪下划线（`UnderlineStyle{wavy:true}`） | 未画过 | 清单页文字行加一段 `wavy` 下划线，看是否退化成直线 |
| 路径 clip（非矩形 mask） | 未画过 | 加行：圆角容器内放超出内容，看是否按圆角裁（`ContentMask` 是矩形，预期不裁） |
