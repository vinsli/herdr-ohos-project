# gpui-ohos 平台缺陷与修法归属

本文件记录移植 gate（TASK-1.7）期间对 `gpui-ohos` 平台层缺陷的判定：哪些必须改平台、哪些 herdr 侧能绕、各自的补丁与验证方式。

## 工作方式（写在最前面，任何 agent 照此执行）

1. `~/Documents/github/gpui-ohos` 的 `main` 永远保持 pristine（上游默认分支是 `main`，可随时 `git checkout main` 做对照）。
2. 所有平台修复在分支 `herdr/fixes` 上做，一个修复一个 commit（`fix(<模块>): <一句话>`）。
3. 每个 commit 用 `git format-patch` 导出到本项目 `patches/gpui-ohos/NNNN-<slug>.patch`，并在下方表格登记。
4. patch 说明必须包含：**现象**（黑盒可见）→ **根因**（文件:行 + 机制）→ **修法** → **验证命令与结果**。
5. 判定为"必须上游修"的，额外写：影响面、是否破坏其它 OHOS 应用、能否提 PR 到 `ohos-rs/gpui-ohos`。

## 已确认的缺陷

| # | 现象 | 归属 task | 根因位置 | 修法 | 状态 |
| --- | --- | --- | --- | --- | --- |
| 1 | `Window::paint_image` 静默无输出（返回 Ok、帧日志 `images=1`、屏幕纯黑）；彩色 emoji 同样无墨 | TASK-1.7.4 | `gpui-ohos/src/ohos/wgpu_atlas.rs:181-184`：Polychrome/Subpixel 图集申请 `Bgra8Unorm`；wgpu-hal GLES 用 `glTexSubImage2D(..., GL_BGRA, GL_UNSIGNED_BYTE)` 上传（`wgpu-hal-30.0.1/src/gles/conv.rs:35`），Maleoon 916 驱动静默丢弃该上传 → 纹理读到全 0 → `fs_poly_sprite` 采样得 (0,0,0,0) | 图集改为 `Rgba8Unorm`，字节串保持 BGRA 顺序，在 `fs_poly_sprite`（`shaders.wgsl:1558`）用 `sample.bgra` 反 swizzle | `scripts/check-paint-image-pixels.py backlog/docs/device/paint-image-fix-capability.jpeg`；`patches/gpui-ohos/0001-fix-polychrome-atlas-texture-format.patch` |
| 2 | emoji 行整段消失、`☀` 本该单色却画成彩色、`☀︎` 与 `☀️` 无差别、星平面字符画出 `□` | TASK-1.7.5 | `gpui-ohos/src/ohos/text_system.rs`：`raster_bounds`（`:1077`）对无墨迹 glyph 返回 `Err`，而 `gpui-pre-0.3.11/src/text_system/line.rs` 的绘制循环用 `?` 终止整行 —— cosmic-text 给每个变体选择符额外产出一个 gid 3（与基字符共享字节区间），第一个选择符就杀掉整行；`font_for_cluster` 只挑"第一个覆盖该簇的字体"，完全无视 U+FE0E/U+FE0F 与码位默认呈现；`glyph_id == 0` 会把 swash 的 `.notdef` 方框画出来 | ① `raster_bounds` 对零尺寸 placement 返回 `Bounds::default()`；② `layout_line` 用 `previous_cluster` 丢掉同簇的第二个 glyph、并对 `glyph_id == 0` 且无字体覆盖的簇跳过；③ `font_for_cluster` 按 `cluster_presentation`（VS15/VS16/UTS #51 默认）选单色或彩色字体；④ `resolve_font` 链尾追加 `Noto Sans Symbols 2 / Noto Sans Symbols / HMOS Color Emoji / Noto Color Emoji`（详见 `backlog/docs/device/glyph-fallback-fix.md`） | `patches/gpui-ohos/0002-ohos-honour-VS15-VS16-when-shaping-and-painting.patch`；证据 `backlog/docs/device/glyph-{before,after}-{ink,row}.png`；`paint_ms` 中位数 5.86→4.94 ms |
| 3 | IME 绑上后吞掉所有可打印键与方向键（终端收不到 `d`）；候选框贴元素而非光标；IME 状态无法释放 | TASK-1.7.6 | ① 只要绑了 IME 编辑器，键就归 IME：实测 `set_consume_key_events(false)` 无效（`d` 仍以 `insert_text` 到达，从不是 `KeyDown`），`keyboard.rs:93` 又把 `ime_consumed` 键整体丢弃；② `update_ime_position` 无调用者，IME 只能拿 `bounds_for_range`，探针/终端回的是整个元素矩形；③ `detach_ime` 只在 FocusLost 触发；④ `dispatch_keyboard_input`（`window.rs:3740`）对未消费的 `KeyDown` 再插一次 `key_char` → 同字符两次 | ① `ImeMode::{Detached,Attached}`（`src/ohos/ime_policy.rs`，`sync_ime_mode` 按帧生效，`PlatformOptions::ime_mode` 播种）：Detached 不绑编辑器 → 键以 `KeyDown` 到达；② `schedule_ime_caret_update()` 拉 `ime_candidate_bounds()` 去重后 `update_ime_position`；③ Detached 即 `detach_ime()`+`hide_keyboard_if_needed()`；④ 补插只在 `Attached` 下进行 | `patches/gpui-ohos/0003-ohos-explicit-IME-mode-candidates-follow-the-caret.patch`；证据 `backlog/docs/device/ime-fix.md` + `ime-0{1,2,3}-*.jpeg` |

## 已知的平台事实（不是缺陷，但会反复踩）

- 未实现的渲染 API 多数是**安静 no-op**，返回 `Ok` 什么都不画——这是 gate 要对账的根因。
- `OHOS WGPU backends configured: Backends(GL)`，日志里同时有 `load libEGL.so.1 failed` 与 `EglWrapperLayer Init Failed`，但窗口正常渲染：**不要凭这两条日志判失败**。
- `ScrollEvent.source` 恒为 `Pointer`，无法区分真滚轮与触摸板；平台内部算过 `wheel` 但没传出来（`src/ohos/window.rs:3245`）。
- `shape_line` 合并同色 run 有逐列漂移；`grid` feature 的 `layout_grid` 在真机上 `max_pos_err_dev=0.0000`，但 `is_emoji` 判定全 false。
- hilog 默认丢 INFO（`OH_LOG_IsLoggable` 默认 WARN），验证前需 `hdc shell hilog -b I -T <tag>`。

### 编排者独立证据（2026-11-21，wgpu-hal 30.0.1 源码）

`Window::paint_image` 无输出的机制链条已可从 wgpu 侧确认，不需要真机也能成立：

- `wgpu-hal-30.0.1/src/gles/conv.rs:35`：`Tf::Bgra8Unorm => (glow::RGBA8, glow::BGRA, glow::UNSIGNED_BYTE), //TODO?`
  → 纹理内部格式是 `RGBA8`，但**上传格式用 `GL_BGRA`**。
- `conv.rs:33`：`Tf::Bgra8UnormSrgb => (glow::SRGB8_ALPHA8, glow::BGRA, ...) //TODO?` —— 同一个 TODO 标记，作者自己标了可疑。
- GLES 3.0 core 的 `glTexSubImage2D` **不接受 `GL_BGRA`**（那是 `EXT_texture_format_BGRA8888`，属于扩展；OHOS 的 GLES 实现是否暴露未验证）。
- `wgpu-hal` 的 GLES 后端**完全不检查 `glGetError`**（`grep -rn "fn check_error\|gl.get_error" src/gles/` 无命中）→ 上传失败是静默的，纹理保持零初始化 → `textureSample` 恒返回 `(0,0,0,0)` → 屏幕上什么都没有，而 `textureDimensions`、绑定、绘制全都"成功"。
- `Tf::Rgba8Unorm => (glow::RGBA8, glow::RGBA, glow::UNSIGNED_BYTE)` —— 上传格式 `GL_RGBA`，ES 3.0 核心必支持；且 gpui-pre 交上来的字节本来就是 RGBA 序，通道序也正确。

**结论**：改 `Polychrome`/`Subpixel` 为 `Rgba8Unorm` 是正解（不是"绕过平台 bug"）；同时说明 `atlas.rs:181-184` 原来的 `Bgra8Unorm` 是照抄桌面（Vulkan/Metal 支持 BGRA）而没考虑 GLES 上传格式限制。若要更严谨，可在创建纹理后用一次 `glGetError` 风格的自检（wgpu 层面可用 `on_uncaptured_error`）作为回归护栏。

## 工作流（2026-11-21 起强制执行）

`probe/`（以及后续 `herdr-app`）按 **path** 编译 `~/Documents/github/gpui-ohos`，所以那里的工作树就是被编译的东西。`main` 保持 pristine（未来 rebase 的同步基线），我们的修复放在 `herdr/fixes` 分支上，并镜像成 `patches/gpui-ohos/NNNN-*.patch`。

新增 `scripts/gpui-ohos-fixes.sh`：

```bash
scripts/gpui-ohos-fixes.sh status   # 列出每个 patch 是否已应用
scripts/gpui-ohos-fixes.sh check    # 有 patch 没应用 → exit 1（build 脚本会调用）
scripts/gpui-ohos-fixes.sh apply    # 切到 herdr/fixes 并 git am 缺的 patch
scripts/gpui-ohos-fixes.sh export   # format-patch herdr/fixes..main 到 patches/
```

`scripts/build-probe-hap.sh` 在编译 native 前调用 `check`，**patch 没应用就直接失败**——否则会出现"修复明明做了、现象又回来了"的排查黑洞（导出 patch 后把 clone 切回 main 是最容易踩的一步）。

## vendor 化（2026-11-21）

上一节的工作方式有一个在 CI 和别的机器上会静默失效的前提：**被编译的东西在兄弟目录里**。`herdr-app` 按 path 指向 `~/Documents/github/gpui-ohos` 时，换一台机器、换一个 CI workspace，这个路径要么不存在，要么指到一个没打补丁的 pristine `main`——`scripts/gpui-ohos-fixes.sh check` 保护的是"那个目录里的工作树",而不是"这次真被编译的代码"。结果就是「修复明明做了、现象又回来了」的黑洞。

所以 `gpui-ohos` 改为 **vendor 进 `herdr-app/vendor/gpui-ohos`**：

```bash
cd ~/Documents/github/herdr-app
mkdir -p vendor/gpui-ohos
git -C ~/Documents/github/gpui-ohos archive herdr/fixes | tar -x -C vendor/gpui-ohos
```

只导 `git archive`（被跟踪的 105 个文件、约 1.3 MB），不带 `.git`、不带 `target/` 和 `example/ohos/*/build/`。`herdr-app/Cargo.toml` 的 workspace `exclude` 里加 `vendor/gpui-ohos`，因为该 crate 自带 `[workspace]`。来源、四个提交与 patch 的对应关系、更新流程写在 `vendor/gpui-ohos/VENDORED.md`。

兄弟 clone 仍然是**补丁的产地**（`herdr/fixes` 分支 + `patches/gpui-ohos/NNNN-*.patch`），只是不再是**编译输入**。两者必须同步：改 vendor 必须重导 patch，反之亦然。

### 门禁

`herdr-app/scripts/check-vendored-gpui-ohos.sh` 逐项断言产物真的是修好的树（默认查 `vendor/gpui-ohos`，`--path <dir>` 可指向任意 checkout）：

```bash
scripts/check-vendored-gpui-ohos.sh                       # all 5 gpui-ohos fixes present in ...
scripts/check-vendored-gpui-ohos.sh --path /tmp/gpui-main  # 未打补丁的上游 main：exit 1
```

五项断言对应四个提交：`Subpixel`/`Polychrome` 两个 atlas 分支取 `Rgba8Unorm`（0001）、`fs_poly_sprite` 用 `sample.bgra` 取色（0001）、`cluster_presentation` 处理 U+FE0E/U+FE0F（0002）、`ime_policy.rs` 有 `pub enum ImeMode`（0003）、fallback 链含 `"Noto Emoji"`（0004）。缺任意一项打印 `[MISSING] …（<文件>）` 并 exit 1；全绿打印 `all 5 gpui-ohos fixes present in <path>`。反向验证用未打补丁的 `main` 跑一遍，必须失败——否则这条门禁就是永远绿的摆设。

### 更新流程

1. 兄弟 clone 里 `git fetch origin && git checkout herdr/fixes && git rebase origin/main`；
2. `scripts/gpui-ohos-fixes.sh export` 重导 patch；
3. `rm -rf vendor/gpui-ohos` 后重新 `git archive herdr/fixes | tar -x`（注意会删掉 `VENDORED.md`，要恢复并更新 hash）；
4. 跑 `scripts/check-vendored-gpui-ohos.sh`，更新 `VENDORED.md` 里的基线与提交表。
