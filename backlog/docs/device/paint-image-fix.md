# `Window::paint_image` 静默无输出：根因、修复与设备证据（TASK-1.7.4）

设备：HarmonyOS NEXT（`45N0225614000270`），GPU 适配器 `Maleoon 916`，后端 `Gl`，
驱动 `OpenGL ES 3.2 B312`；`gpui-ohos` 走 wgpu 30.0.1 + GLES。

结论先行：**`Bgra8Unorm` 图集纹理在本机 GLES 驱动上收不到 `queue.write_texture`
的数据**（上传被静默丢弃，纹理读回全 0），所以 `fs_poly_sprite` 采样恒为
`(0,0,0,0)`，`blend_color` 得到 alpha=0，图像/彩色 emoji 什么都没画。
修复＝把 Polychrome/Subpixel 图集换成 `Rgba8Unorm`，并在片元着色器里把
BGRA 字节反 swizzle 成 RGB。

## 1. 怎么把原因钉死的

任务里给了三个候选：(i) GLES 后端把 `Bgra8Unorm` 采样成 0，(ii) 通道顺序让
alpha 读成 0，(iii) 其它。判定方法是**在设备上跑两种格式的 1×1 纹理端到端探针**，
把"写入 → 上传后回读 → 采样 → textureLoad"四步分别打出来，而不是看画面猜。

探针临时加在 `gpui-ohos/src/ohos/atlas_diag_tmp.rs`（**已删除，不进 patch**），
在 `src/ohos/wgpu_context.rs` 建好 device 之后调用一次：对 `Bgra8Unorm` 和
`Rgba8Unorm` 各建一张 1×1 纹理，`queue.write_texture` 一个不透明红点，
再用 `copy_texture_to_buffer` 回读，然后把同一张纹理用
`textureSample`（Linear sampler）和 `textureLoad` 各采样一次，渲染进一个 1×1 的
`Rgba8Unorm` 目标并回读。

设备输出（`herdr_probe` 标签，原始行在 `paint-image-fix-hilog.log` 之前的调试构建里）：

```
ATLASDIAG fmt=Bgra8Unorm want="red" wrote=[0,0,255,255] uploaded=[0,0,0,0]   sampled=[0,0,0,0]   loaded=[0,0,0,0]
ATLASDIAG fmt=Rgba8Unorm want="red" wrote=[255,0,0,255] uploaded=[255,0,0,255] sampled=[255,0,0,255] loaded=[255,0,0,255]
```

同时记录 `adapter.get_texture_format_features()`：`Bgra8Unorm` 与 `Rgba8Unorm`
都是 `FILTERABLE | MULTISAMPLE_* | BLENDABLE`，也就是说 wgpu **不会**因此报
validation 错误——这正是它"静默"的原因。

判定结果：

- **(i) 成立，但失败点在"上传"而不是"采样"**：`uploaded` 已经是全 0，说明数据
  在 `queue.write_texture` 就没进去。机制是 wgpu-hal 的 GLES 映射
  `Tf::Bgra8Unorm => (glow::RGBA8, glow::BGRA, glow::UNSIGNED_BYTE)`
  （`wgpu-hal-30.0.1/src/gles/conv.rs:35`），上传走
  `glTexSubImage2D(..., GL_BGRA, GL_UNSIGNED_BYTE)`，本机驱动对这条组合是 no-op。
- **(ii) 不成立**：不是"alpha 通道被读成 0"，而是四个通道全为 0。
- 交换链的 `Bgra8Unorm` 不受影响（呈现不走 `glTexSubImage2D`），单色图集的
  `R8Unorm`（`GL_RED`）也不受影响——所以坏掉的恰好只有"图像 / 彩色 emoji /
  subpixel"这三条走 4 字节纹理的路径。

## 2. 改了哪些行（patch）

`patches/gpui-ohos/0001-fix-polychrome-atlas-texture-format.patch`（分支
`herdr/fixes`，commit `29e51b8`，`main` 已恢复 pristine）：

- `src/ohos/wgpu_atlas.rs:181-193`：`Subpixel` / `Polychrome` 的
  `wgpu::TextureFormat::Bgra8Unorm` → `Rgba8Unorm`，并把上面这段设备证据写进注释。
- `src/ohos/shaders.wgsl:1558`（`fs_poly_sprite`）：`var color = sample;` →
  `var color = sample.bgra;`。

为什么不是"在 CPU 侧把 BGRA 换成 RGBA"：BGRA 字节序是**上游契约**——
`gpui-pre-0.3.11/src/assets.rs:42` 的 `RenderImage` 文档明确写 "in BGRA format"，
我们自己的 emoji 路径 `src/ohos/text_system.rs:1075-1080` 也对 emoji 像素做
`pixel.swap(0, 2)`。改字节序等于同时改上游和自家两条产出，而着色器里一个
`.bgra` 是零成本的，且覆盖目前所有走 4 字节图集的路径（`Subpixel` 的
`fs_subpixel_sprite` 在当前 `shaders.wgsl` 里并不存在，见
`src/ohos/wgpu_renderer.rs:1150`：该管线只在 `dual_source_blending` 可用时构建，
本机不可用，subpixel sprite 会退回单色管线）。

上传侧的对齐一并核对过，**不需要改**：`flush_uploads`
（`src/ohos/wgpu_atlas.rs:246-272`）用
`bytes_per_row: Some(bounds.size.width.0 as u32 * bytes_per_pixel)`,
`bytes_per_pixel()`（`:352-362`）对 `Bgra8Unorm`/`Rgba8Unorm`/`_` 都是 4，
默认图集 1024 px 宽 → `1024 * 4 = 4096`，正好是
`COPY_BYTES_PER_ROW_ALIGNMENT`（256）的整数倍，本来就合法。

图集容量/换页：两种格式都是 4 字节/像素，`push_texture` 里
`min_size.max(&DEFAULT_ATLAS_SIZE)`、tile 淘汰策略、每帧重传范围全部不变，
所以**容量与 eviction 行为与修复前完全一致**（1024×1024、4 bpp）。淘汰本身
没有改动，风险照旧记录在这里，不在本任务范围内修。

## 3. 修复前后

| | |
| --- | --- |
| 修复前（`capability-page.jpeg`，05 行空白） | 修复后（`paint-image-fix-capability.jpeg`，05 行有色块） |
| ![before](capability-page.jpeg) | ![after](paint-image-fix-capability.jpeg) |

05 行现在是 40×40 的测试图：左上红、右上绿、左下蓝、右下白、1px 白边，
外加两个 alpha 探针（见下节）。06 行 SVG 仍然空白——那是 TASK-1.7.5 的独立
根因（rasterised image 路径），不是本次修复的失败。

## 4. 像素比对（设备截图 vs 期望值）

测试图由 probe 的 `swatch_image()`（`probe/src/lib.rs`）生成，40×40、字节序
**BGRA**（和真实调用方一致），布局固定：

- 四个 20×20 象限：TL 红 / TR 绿 / BL 蓝 / BR 白；
- `(30,30)..(38,38)` 半透明红（`a=0x80`）：期望 `0.5*红 + 0.5*页面背景`；
- `(4,26)..(12,34)` 全透明洞：期望**页面背景本身**（证明 dst 没被覆盖）。

由于一个 sprite 无法与自己的 texel 混合，alpha 探针的背板只能来自帧缓冲，
所以期望值以同一张截图里量到的页面背景为准（脚本会自动取样，而不是写死）。
capability 页同时打一行 `capability image: x= y= w= h= scale=` 便于定位。

采样脚本：`scripts/check-paint-image-pixels.py`
（用绿色象限做色彩锚点，不依赖窗口几何）：

```
python3 scripts/check-paint-image-pixels.py backlog/docs/device/paint-image-fix-capability.jpeg --markdown
```

| sample | screenshot px | measured | expected | max diff | tolerance |
| --- | --- | --- | --- | --- | --- |
| top-left red | (1248, 1070) | (254, 0, 0) | (255, 0, 0) | 1 | 3 |
| top-right green | (1286, 1070) | (0, 255, 1) | (0, 255, 0) | 1 | 3 |
| bottom-left blue | (1259, 1123) | (0, 1, 252) | (0, 0, 255) | 3 | 3 |
| bottom-right white | (1277, 1100) | (255, 255, 255) | (255, 255, 255) | 0 | 3 |
| alpha 0.5 red over background | (1294, 1117) | (134, 6, 0) | (133, 5, 8) | 8 | 8 |
| transparent hole -> background | (1244, 1110) | (11, 10, 15) | (11, 10, 15) | 0 | 8 |

- 四个象限在 **±3 sRGB** 内，通道顺序正确（若 R/B 反了，红/蓝两行会互换）。
- alpha 行 R/G 命中模型值（134/6 vs 133/5），B 被压到 0：`snapshot_display`
  只能写 JPEG（`.png` 会被拒），4:2:0 色度下采样对只有 15 设备像素宽、紧邻纯白
  的小色块必然会丢色度，所以两个小探针的容差放宽到 8，象限仍是 ±3。
- 全透明洞**精确等于页面背景**（diff 0），说明 alpha=0 的区域没有被写成黑色，
  即 sprite 走的是真正的混合而不是覆盖。

## 5. 回归与性能

文字回归：同一份改动下重新跑 `cap`、`b3`、`b4` 三组证据（截图
`paint-image-fix-text-regression.jpeg`，日志同目录 `paint-image-fix-hilog.log`）：
单色文本、粗体+下划线（`BOLD UNDERLINE`）、反显（`REVERSE VIDEO`）、
中日文（`你好世界 日本語 中文`）、16 色底板、IME 行全部正常，没有新的空白。
**顺带修好了彩色 emoji**：`Polychrome` 图集同属这条路径，emoji 现在有彩色墨
（emoji 的垂直裁切/宽度问题仍归 TASK-1.7.5）。

`paint_ms`（同一台设备、同一组能力页/网格页帧）：

| 页面 | 修复前 median（n=38 / n=112） | 修复后 median（n=30 / n=28） |
| --- | --- | --- |
| capability 页 | 2.92 ms | 2.69 ms |
| 网格页（b3） | 3.53 ms | 3.59 ms |

差异在噪声范围内，没有可见变慢（格式切换不改变上传字节数或采样次数）。

## 6. 未解决 / 交给 TASK-1.7.5

- **SVG（06 行）仍空白**：`rasterised image` 走的是另一条路径，本次修复不动它。
- **emoji 的垂直裁切、VS15/VS16 变体选择、平宽度字符被补空格**：仍在本任务
  范围外（`gpui-ohos/src/ohos/text_system.rs:1118`、`:1075`，
  `src/ohos/text_system/grid.rs` 相关逻辑）。
- **图集 eviction 风险**：本次不改（见第 2 节"容量不变"的论证）。

## 7. 复现步骤

```bash
# 1. 应用修复（main 保持 pristine，改动只在 herdr/fixes 分支上）
cd ~/Documents/github/gpui-ohos
git checkout herdr/fixes      # 或 git am <本项目>/patches/gpui-ohos/0001-*.patch
cd ~/Documents/github/herdr-ohos-project

# 2. 全量构建 + 安装（改了 gpui-ohos 的 .rs/.wgsl 必须重新编译 native）
export PATH="$HOME/.cargo/bin:$HOME/.local/zig-0.16.0:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-11-12
./scripts/build-probe-hap.sh --no-launch

# 3. 打开能力页并截图（脚本 6.5/9 这一步做同样的事）
HDC=/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/toolchains/hdc
$HDC shell "aa start -a EntryAbility -b com.herdr.probe"; sleep 6
$HDC shell "uitest uiInput click 1001 701"
$HDC shell "uitest uiInput keyEvent 2072 2025"   # ctrl-i，关 IME
$HDC shell "uitest uiInput keyEvent 2019"        # c，能力页
$HDC shell "snapshot_display -f /data/local/tmp/cap.jpeg"
$HDC file recv /data/local/tmp/cap.jpeg /tmp/cap.jpeg

# 4. 像素判定
python3 scripts/check-paint-image-pixels.py /tmp/cap.jpeg --markdown
```
