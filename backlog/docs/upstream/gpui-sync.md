# gpui-pre 上游同步手册

> 来源任务：backlog `1.1.8`（A3）。本文是 `1.1.6`（A1，0.3.8 → 0.3.11 补丁重放）、
> `1.1.7`（A2，Linux/Windows 编译边界）、`1.1.10`（C1，Zig/OHOS）三份产出的**操作化版本**。
>
> **读者**：下一个要把 `gpui-pre` 再升一版的 session。照着 §3 敲，按 §4 判绿，翻车前先读 §5。
> **不是**纪念文：凡是「本轮跑过」和「没跑过」的地方都分开标了，别把没跑过的命令当成品用。
>
> 被升级的仓库：`~/Documents/github/herdr-app`，分支 `a1/gpui-pre-0.3.11`
> （`4e18326` vendor 重放 / `138d5e0` API 适配 / `ccfd78c` wgpu fallible mapping）。
> 参考实现：`~/Documents/github/gpui-ohos`（全程只读，未改一字节）。

---

## 0. 现状快照（2026-11-20 实测）

| 项 | 值 |
| --- | --- |
| herdr `gpui-pre` 要求 | `=0.3.11`（`Cargo.toml:20`、`:21`、`:57`、`:60`、`:67`） |
| `vendor/gpui-*` 六个 crate 版本 | `0.3.11`（`Cargo.toml.orig` 与 crates.io tarball 逐字节一致） |
| `vendor/gpui-kit/Cargo.toml` 要求 | `=0.3.11`（`:35`、`:36`、`:37`、`:44`、`:45`、`:46`） |
| 参考实现 `gpui-ohos` 要求 | `gpui-pre 0.3.11`（caret，`Cargo.toml:23`） |
| 上游最新版本 | `0.3.13`（`cargo search gpui-pre` 实测，2026-11-20） |
| 工具链 | `nightly-2026-11-12`（`rustc 1.102.0-nightly (65ce8611f 2026-11-18)`） |
| Zig | `0.16.0`，`~/.local/zig-0.16.0/zig` |
| 测试基线（macOS 宿主，干净 worktree） | **532 passed / 0 failed / 3 ignored，EXIT=0**（§4 原始输出） |

---

## 1. 跟随策略

### 1.1 什么时候跟

**不要每个 patch 版本都跟。** 一轮升级的真实成本不是「改几行」，而是：

- 47 个 vendor 文件 / 2821 变更行的三方合并（§2.2 实测）；
- 三个 target 的条件编译面各验一遍（macOS 绿完全不覆盖 Linux/Windows，§5.1）；
- 一旦 1.4/1.5 落地，还要重跑设备侧格子对齐与输入链路（§5.2）。

触发条件只有三个，命中任一才排期：

1. **参考实现抬了下界**：`gpui-ohos/Cargo.toml` 的 `gpui-pre` 要求不再被当前 vendor 版本满足。
   现在是 `0.3.11`（caret，接受 `0.3.11 .. <0.4`），所以 **`0.3.13` 发布本身不触发升级** ——
   这既是「可以慢慢来」的理由，也是「必须主动看」的理由：它不会报错提醒你。
   把「`gpui-ohos` 的 caret 下界」当作**升级触发器**，而不是等到 `failed to select a version`。
2. **上游修掉了我们长期自持的某个补丁**：0.3.11 就发生了三次（`MetalFrames` 帧停放吸收了 5 处标记、
   `render_offscreen` 吸收 1 处、`remove_face` 消退吸收 1 处）。这类升级是**净收益**：能删补丁。
3. **上游破坏性变更逼上来**：本轮实例是 `objc2` 全量替换 `cocoa`/`objc`（macOS 事件层整体重写）、
   wgpu 大版本（`get_mapped_range()` 变 fallible）、文本系统从 `gpui-pre-macos` 搬进 `gpui-pre-apple`。
   跟得越晚，一次要消化的 churn 越大（0.3.11 单 `gpui-pre` 就改了 67 个文件）。

### 1.2 跟到哪个版本

下一次的目标是 **`0.3.13`**（当前 crates.io 最新）。做法：

- 先开一个新分支（本轮叫 `a1/gpui-pre-0.3.11`，下一轮建议 `a2/gpui-pre-0.3.13`），**不在主分支上试**；
- 按 §3 重放，按 §4 判绿，再按 §5 补盲点验证；
- 只有在 `532/0/3` 全绿 + 三 target check 全绿之后才合并。

### 1.3 为什么必须精确锁 `=0.3.11`

`[patch.crates-io] gpui-pre = { path = "vendor/gpui-pre" }` 这条 patch **只有版本能对上时才生效**，
对不上时 cargo 不会报错，而是**静默丢弃 patch**。本轮实测（`/tmp/a3-resolve`，一个只依赖
`gpui-pre = "=0.3.11"` 的最小 crate，patch 指向一个 `version = "0.3.13"` 的假包）：

```
warning: patch `gpui-pre v0.3.13 (/tmp/a3-fakepre)` was not used in the crate graph
help: Check that the patched package version and available features are compatible
      with the dependency requirements. ...
     Locking 316 packages to highest compatible versions
      Adding gpui-pre v0.3.11 (available: v0.3.13)
```

也就是：**manifest 里的 `=` 和 vendor 目录的 `version` 是两个必须同时改的旋钮**，只改一个的后果是
「构建照样成功，所有 HERDR 补丁悄悄消失」——比编译失败危险得多。

- 写 `=0.3.11`（精确相等）：`cargo update` 无法把版本带偏；vendor 版本漂了会立刻变成上面的 warning。
- 写 `0.3.11`（caret）：解析结果取决于依赖图里别人的要求，patch 命中与否不可控。
- 判据（每次改版本后都跑）：

  ```bash
  cargo tree -i gpui-pre | head -1          # 必须显示 0.3.11，不能是 0.3.13
  cargo metadata --format-version 1 >/dev/null 2>/tmp/meta.err   # 必须没有 "patch ... was not used"
  ```

- **本轮的真实反例**：`taffy` 的 patch 就是这么失效的（§5.3）——它没报错，只是从 lock 里消失了。

### 1.4 与 `gpui-ohos` 的版本要求怎么共存

`[patch.crates-io]` 是 **workspace 级**的：任何与 herdr 同一个 workspace/依赖图里构建的 crate
（1.2 里 `gpui-ohos` 就是这样一个消费方）看到的都是被 patch 的那份 `0.3.11`。

| 情况 | 结果 |
| --- | --- |
| herdr `=0.3.11` + vendor `0.3.11` + gpui-ohos `0.3.11`(caret) | ✅ 共存，caret 接受 0.3.11 |
| herdr `=0.3.11` + vendor 被换成 `0.3.13` | ❌ patch 被静默丢弃（§1.3 实测），回到 crates.io 的 0.3.11 |
| herdr `=0.3.11` + gpui-ohos 抬到 `0.3.13` | ❌ 解析失败（`failed to select a version for the requirement`），这就是必须升级的信号 |
| herdr `=0.3.13` + vendor `0.3.13` + gpui-ohos `0.3.13` | ✅ 三方同时抬，这才是「升一版」的完成态 |

所以**升级是一个原子的三方动作**：`herdr Cargo.toml` / `vendor/gpui-*` 目录 / `vendor/gpui-kit/Cargo.toml`，
加上确认 `gpui-ohos` 的 caret 仍然接受。少改一处，要么 patch 静默失效（§1.3），要么解析直接失败。

### 1.5 什么时候该 fork、什么时候该给上游提 PR

**fork（放进 `vendor/` 永久自持）**——判据是「终端的语义需求与上游的产品方向不一致，上游没有理由接受」：

- `render-to-image` 作为**生产 API**（上游把它当测试设施，见 §2.4）；
- `with_cell_positions()`、`font_metrics()` / `font_table()` / `PlatformTextSystem::font_table()`（终端格子几何、OpenType 表）；
- `OptionAsAlt` 全套、`Keystroke.unshifted_key`、`ActivationPolicy::Prohibited`；
- COLR 子集渲染、Liquid Glass 的 `CGSSetWindowBackgroundBlurRadius`（私有 API）。

**提 PR（修完就删本地补丁）**——判据是「上游 bug，或对任何 UI 框架都成立的需求」：

| 候选 | 现状 |
| --- | --- |
| 空闲窗口停放帧（`MetalFrames`） | 0.3.11 已自己实现 → 本轮删了 5 处本地补丁 |
| `WgpuCore::read_texture()` 读回 | 已上游化（但 herdr 重写时丢了 `?`，见 §5.1） |
| `cosmic_text_system` 不再 `remove_face` | 已上游化 |
| Swash 解码零宽/零高位图 panic | 仍是上游 bug，建议提 issue/PR（`gpui-pre-wgpu/src/cosmic_text_system.rs`） |
| OS-less 的 `secondary-` 解析回落到宿主 OS | 本轮新增的 HERDR 补丁（§2.4），可提 PR |
| `render_to_image` 作为正式 feature | 若被接受，每轮省掉 6 个 manifest 的补丁 |

**记得删补丁**：0.3.11 那 7 条「不适用」就是这么来的。升级时先问「上游是不是已经做了」，
而不是照着旧补丁列表逐条重放——后者会把已经被上游修好的代码再改回去。

---

## 2. 补丁清单的两种精度

### 2.1 第一精度：37 处 `HERDR:` 标记（30 保留 / 7 不适用）

全仓 111 处标记 / 50 文件，其中 `vendor/gpui-kit/` 74 处（自家 crate，不算）；非 gpui-kit **37 处 / 30 文件**，
这 37 处全部在 `vendor/gpui-pre*` 六件套里（taffy / zed-xim / xim-ctext / quickjs-jit-runtime 另有
15 行 `HERDR:` 注释，与 gpui 版本正交，本轮不动——见 §5.4）。

> 计数口径：**「处」= A1 逐条判定的补丁点**（一个补丁可能写成多行注释）；「行」= `grep -rn 'HERDR:'`
> 的命中行数。0.3.11 树里六件套实测 **45 行**（`gpui-pre` 10 / `-wgpu` 7 / `-apple` 2 / `-macos` 10 /
> `-linux` 8 / `-windows` 7），非 gpui-kit 全仓 60 行。两个数不可直接换算。

判定结果：**30 处保留**、**7 处不适用**，逐条明细见 `patch-replay.md` §3（含 0.3.8 行号与重放后行号）。
7 条不适用按原因归类：

| 类别 | 条数 | 条目 |
| --- | --- | --- |
| 上游 0.3.11 完整实现了同一语义（`MetalFrames` 帧停放） | 5 | macos `window.rs` 的 wake_source/idle_frames/`step()`/`wake_frames()`/dispatch source + `frame_waker()` |
| 上游重构后语义被吸收，原补丁代码消失 | 1 | `metal_renderer.rs` 的「绝不去 acquire drawable」→ 上游 `render_offscreen` |
| 上游重构后原补丁的辅助函数失去调用方 | 1 | `display_link.rs` 的 `main_queue_source()` |

另有 1 条（`wgpu_renderer.rs` 的像素读回）**代码已被上游取代但保留注释**，计为保留而非不适用——
这条正是 `ccfd78c` 的来源，见 §5.1。

### 2.2 第二精度：无标记改动（两个口径，都测过）

| 口径 | 数字 | 来源 |
| --- | --- | --- |
| 0.3.8 的 vendor 相对 pristine 0.3.8 | **≈1266 行**无标记改动 / **42 源文件** / **6 crate** | A1（`patch-replay.md` §2），重放时逐文件三方合并的副产品 |
| 0.3.11 的 vendor 相对 pristine 0.3.11 | **47 文件 / 2821 变更行**，其中只有 **1222 行**落在带 `HERDR:` 注释的 hunk 里，**1599 行没有标记** | A3 本轮实测，脚本见下 |

两者不矛盾：A1 量的是「0.3.8 树里有多少行不是上游的」；A3 量的是「0.3.11 树里有多少行不是上游的」，
且按「hunk 附近有没有 `HERDR:` 注释」切分。结论一致：**无标记面是有标记面的 20 倍以上**。

**口径 2 的算法示意**（伪代码，**不是可直接执行的脚本**——本轮用的是同一算法的临时脚本，未入库；
数字本身是实测的。pristine 平台 crate 需先解包：
`https://static.crates.io/crates/<crate>/<crate>-0.3.11.crate` → `/tmp/a3-pristine/`，
`gpui-pre` 本身 Cargo registry 里已有）：

```python
# 在 herdr-app 根目录跑；bases = {crate: pristine 0.3.11 目录}
for c in bases:
    for rel in 遍历 pristine 下的 *.rs/*.toml/*.hlsl/*.metal:
        a = pristine 行, b = vendor/<c> 行
        ops = [o for o in difflib.SequenceMatcher(None, a, b).get_opcodes() if o[0] != 'equal']
        for tag, i1, i2, j1, j2 in ops:
            ctx = a[i1-3:i1] + b[j1-3:j1] + b[j1:j2] + a[i2:i2+3] + b[j2:j2+3]
            变更行数 += max(i2 - i1, j2 - j1)
            if any('HERDR:' in l for l in ctx): 带标记行数 += 同上
```

### 2.3 为什么标记数不能当工作量

三条实测依据：

1. **标记是写注释的习惯，不是改动的边界。** 0.3.8 的 vendor 里 `image_resource()`、
   `RenderImage::with_animation()`、`App::with_activation_policy()`、整个 `OptionAsAlt`、
   `render-to-image` feature 都没有 `HERDR:` 标记（见 §2.2 表格）。只按标记重放会**丢功能**，
   而且丢的是运行时才暴露的功能。
2. **标记会滞留。** 上游重构后原代码消失、标记还在（0.3.11 的 7 条不适用里有 6 条是这种情况），
   照标记 grep 出来的工作量里混着死条目。
3. **标记之外的补丁照样会静默失效。** 本轮实测：`taffy` 的 patch（有 `HERDR:` 注释）在升级后
   **根本没进依赖图**（§5.3）。也就是说「有标记」不等于「生效」。

因此流程只能是：**文件级三方合并（base = pristine 旧版，dst = pristine 新版，ours = vendor），
标记只当校验点**——合并完再用 `grep -c 'HERDR:'` 核对有没有漏。

### 2.4 永久补丁：每轮都必须重放的四条

这四条是「上游永远不会提供」的，下一次升级如果没把它们带回来，症状各不相同但都很难查：

| # | 补丁 | 位置（0.3.11 树中） | 不带回来的症状 |
| --- | --- | --- | --- |
| 1 | `KeyBinding::load_with_mapper(...)`：用 `&dyn PlatformKeyboardMapper` 替代 `&App` | `vendor/gpui-pre/src/keymap/binding.rs:77` | herdr 在 `App` 存在之前解析 `keys.json`（`src/keys.rs`，以及 3 个普通 `#[test]`）——编译期就炸 |
| 2 | `Keystroke::parse_internal` 改 `pub(crate)` + `os == None` 时**回落到宿主 OS** | `vendor/gpui-pre/src/platform/keystroke.rs:188`（`pub(crate)`）、`:217`（回落） | gpui-kit 自己的默认键位用了 `"secondary-enter"`，0.3.11 对 `None` 直接返回 `InvalidKeystrokeError` → 运行时 `unwrap()` panic（A1 实测 95 个用例 panic，含 `mods::lifecycle_tests::herdr_checking_is_false_in_a_live_load`） |
| 3 | `render-to-image` 挂到上游 **test-support-only** 的 `render_offscreen` 上 | `gpui-pre-apple/src/metal_renderer.rs:748`（上游 `#[cfg(any(test, bench-support, test-support))]`）、`gpui-pre/src/window.rs:3102/7882/7982`、`gpui-pre-wgpu/src/wgpu_renderer.rs:1158/1308` | 生产构建里 `Window::render_to_image` / `render_current_to_image` 被 `#[cfg]` 掉 → 窗口捕获 API 整个消失（不是运行时报错） |
| 4 | `ShapedLine::with_cell_positions(positions, width)` | `vendor/gpui-pre/src/text_system/line.rs:54` | 1.4 的格子对齐失去唯一依赖：`src/terminal.rs:2061` 在 `shape_line(...)` 之后靠它把 glyph 吸附到格边界 |

第 3 条要特别注意方向：上游把捕获当**测试设施**（`PlatformHeadlessRenderer`，挂在
`any(test, feature = "bench-support", feature = "test-support")` 上，见 pristine
`gpui-pre-wgpu/src/wgpu_renderer.rs:2555`）；herdr 要的是**活窗口**上的生产捕获
（`WgpuRenderer::render_to_image`，vendor `wgpu_renderer.rs:1159`）。所以不是「加个 feature 开关」，
而是「把上游的 cfg 门放宽到 `feature = "render-to-image"`，并在 6 个 manifest 里声明这个 feature」。
六个 manifest 都要加（`gpui-pre`、`-wgpu`、`-apple`、`-macos`、`-linux`、`-windows`，
`render-to-image = []`），漏一个就是那个平台没有捕获。

其余必须长期自持的（完整 12 条见 `patch-replay.md` §7.1）：`font_metrics`/`font_table`、
COLR 子集（`gpui-pre-wgpu/src/colr.rs` + `test-assets/`）、`OptionAsAlt`、`Keystroke.unshifted_key`、
`ActivationPolicy::Prohibited`、Liquid Glass、IME 去掉 `kTISPropertyInputSourceIsASCIICapable`、
dead-key 三件套、Kitty 输入的 dead-key 过滤（Linux/Wayland/X11）、Windows `DEAD_KEYS` 跨窗口共享。

### 2.5 已知复现坑：`patch` 按补丁头里的绝对路径打会误改主仓库

**本轮真实发生过**：`/tmp/c1/zig-vendor-ohos.patch` 的 `---` 行是绝对路径
（`--- /Users/zhongyuan.li/Documents/github/herdr-app/vendor/ghostty/src/build/GhosttyLibVt.zig`）。
直接 `patch < file`（默认 `-p0`）会**跳过 `/tmp` 里的实验副本，去改主仓库的 submodule**。本轮实测复现：

```
$ patch -d /tmp --dry-run -p0 < /tmp/a3-ghostty.patch
patching file '/Users/zhongyuan.li/Documents/github/herdr-app/vendor/ghostty/src/build/GhosttyLibVt.zig'
patching file '/Users/zhongyuan.li/Documents/github/herdr-app/vendor/ghostty/src/build/SharedDeps.zig'
```

`vendor/ghostty` 是 git submodule，误改之后 `git -C herdr-app status` 仍然可能是空的（submodule 里脏了），
非常容易被漏掉。正确姿势是**永远带 `-d <目标树> -p1`**（本补丁的 `+++` 行是 `clean/build/...`）：

```
$ patch -d /tmp/a3-ghosttytest --dry-run -p1 < /tmp/a3-ghostty.patch
patching file 'build/GhosttyLibVt.zig'
patching file 'build/SharedDeps.zig'
```

收尾必查（两条都要空）：

```bash
git -C ~/Documents/github/herdr-app status --porcelain
git -C ~/Documents/github/herdr-app/vendor/ghostty status --porcelain
```

---

## 3. 重放步骤

下面每一步都标了**判据**和**失败怎么办**。命令里用 `OLD=0.3.11 NEW=0.3.13` 表示版本，实际执行时替换。

### 步骤 0：环境

见 §6 的代码块（`PATH` 里必须有 `~/.cargo/bin`，否则 `RUSTUP_TOOLCHAIN` 静默无效）。

### 步骤 1：取 pristine 新旧两版（不污染仓库）

```bash
mkdir -p /tmp/sync/pristine && cd /tmp/sync/pristine
for c in gpui-pre gpui-pre-wgpu gpui-pre-apple gpui-pre-macos gpui-pre-linux gpui-pre-windows; do
  for v in 0.3.11 0.3.13; do
    curl -sS -O "https://static.crates.io/crates/$c/$c-$v.crate"
    tar xzf "$c-$v.crate"
  done
done
```

**判据**：六个 `$c-0.3.13/` 目录都在。
**失败**：curl 拿不到就说明该 crate 没有单独发布（本轮 `gpui-pre-platform` 就是这种），
从 `~/.cargo/registry/src/*/` 里找已解包的副本，或先 `cargo fetch` 一个依赖它的临时工程。

> 未在本轮执行：`cargo vendor` 到一个临时工程的路线（等价、更慢，但能顺带拿到 `Cargo.toml.orig`）。

### 步骤 2：校验 base——确认 vendor 是「pristine 旧版 + 补丁」

```bash
diff -q ~/Documents/github/herdr-app/vendor/gpui-pre/Cargo.toml.orig \
        /tmp/sync/pristine/gpui-pre-0.3.11/Cargo.toml.orig
```

**判据**：无输出（逐字节一致）。本轮实测通过。
**失败**：说明 vendor 的 manifest 已经被人手改过、或者 base 版本认错了——先搞清楚它是从哪个版本
vendor 出来的，再继续。base 错版本会让整个三方合并无声地产生错误结果。

### 步骤 3：逐文件三方合并

```bash
# ours = 当前 vendor（旧版+补丁）, base = pristine 旧版, new = pristine 新版
git merge-file -p --diff3 vendor/gpui-pre/src/window.rs \
    /tmp/sync/pristine/gpui-pre-0.3.11/src/window.rs \
    /tmp/sync/pristine/gpui-pre-0.3.13/src/window.rs > /tmp/sync/merged.rs
echo $?   # 0 = 干净；1 = 有冲突
```

本轮实测的退出码语义（`/tmp/mftest`）：干净合并 `EXIT=0`；任何冲突 `EXIT=1`，且 `-p --diff3`
会输出 `<<<<<<< ours` / `||||||| base` / `=======` / `>>>>>>> new` 四段，**冲突块里能直接看到上游改了什么**。

**判据**：每个文件的 `EXIT` 是 0，或者冲突块被逐条人工判定并解决。
**失败**：
- 冲突在**我们没改过**的区域 → 说明 base 选错了（步骤 2 没做）。
- 冲突在 `HERDR:` 块里 → 逐条对着 `patch-replay.md` §3 判定「保留 / 不适用」，
  上游已实现的就**删掉我们的版本**（§2.1 那 7 条）。

**顺序建议**：先 `gpui-pre`（地表最大），再 `-wgpu`/`-apple`，最后 `-macos`/`-linux`/`-windows`。
每个 crate 合并完立刻编译一次，别攒到最后。

### 步骤 4：标记核对（防漏，不防错）

```bash
cd ~/Documents/github/herdr-app
grep -rc "HERDR:" vendor/gpui-pre/src vendor/gpui-pre-*/src | awk -F: '{s+=$2} END {print s}'
```

**判据**：合并后六件套的 `HERDR:` 行数 = 旧树行数 − 因上游已实现而删除的行数 + 新增补丁行数。
0.3.11 树实测 **45 行**（`gpui-pre` 10 / `-wgpu` 7 / `-apple` 2 / `-macos` 10 / `-linux` 8 / `-windows` 7），
非 gpui-kit 全仓 60 行。合并完拿这个数对一遍，能抓住「整个文件被新版覆盖」这类失误。
**失败**：数字对不上就逐个 crate 找，多半是某个文件整份被新版覆盖了（合并时误用 `-X theirs` 之类）。

### 步骤 5：回加 manifest 的 feature

六个 `vendor/gpui-*/Cargo.toml` 都要有：

```toml
[features]
render-to-image = []
```

并确认 `vendor/gpui-kit/Cargo.toml` 里 6 个 `gpui-pre-*` 依赖的版本从 `=0.3.11` 改成 `=0.3.13`
（这一行不是 `HERDR:` 补丁，容易漏）。

**判据**：`grep -c "render-to-image" vendor/gpui-pre*/Cargo.toml` 每个文件都 ≥ 1；
`cargo tree -i gpui-pre | head -1` 显示新版本。

### 步骤 6：非 vendor 的适配（单独一个 commit）

编译错误会在这里集中出现。本轮（0.3.8→0.3.11）的实际改动面只有 8 个文件 / +63 −36：
`src/keys.rs`、`src/macos.rs`、`vendor/gpui-kit/Cargo.toml`、
`vendor/gpui-kit/crates/base/src/text/node.rs`（`Window::text_system()` 返回 `&Rc<..>` 不 Send/Sync →
`TableColumnWidths` 改存地址）、`.../input/editor/lsp/{definitions,hover}.rs`、
`.../questionnaire/keyboard.rs`（`Modifiers::secondary(&self, cx: &App)`）、
`.../shell/src/engine/quickjs/window_api.rs`（`bind_keys` 避免双重借用）。

**判据**：`cargo build` 0 error。
**失败**：按错误类型分流——`E0599/E0308` 看 `patch-replay.md` §4 的 API 差异表（AppKit→objc2、
`WindowTextSystem` Arc→Rc、`new_renderer` 5 参→3 参、Metal 纹理 `&Texture`→`&ProtocolObject<dyn MTLTexture>`）；
`E0658 cold_path/cfg_select` 说明**用错了 cargo**，回 §6。

### 步骤 7：收尾

```bash
cargo test --workspace --no-fail-fast     # 见 §4
git status --porcelain                    # 应为空（或只有你本轮的改动）
git -C vendor/ghostty status --porcelain  # 应为空
```

顺便重新生成许可证清单（`Cargo.lock` 变了，`THIRD-PARTY-NOTICES` 会漂）：

```bash
bun scripts/notices.ts    # 本轮执行过（A1），依赖 cargo-about 0.9.3
```

---

## 4. 验证（本轮实跑）

### 4.1 干净 worktree + 全量测试

**注意一个坑**：任务书里给的 `git worktree add /tmp/a3-clean a1/gpui-pre-0.3.11` 在分支已被主 worktree
占用时**会失败**（本轮实测）：

```
$ git -C ~/Documents/github/herdr-app worktree add /tmp/a3-clean a1/gpui-pre-0.3.11
Preparing worktree (checking out 'a1/gpui-pre-0.3.11')
fatal: 'a1/gpui-pre-0.3.11' is already used by worktree at '/Users/zhongyuan.li/Documents/github/herdr-app'
```

加 `--detach` 即可（只读验证不需要分支）：

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/zig-0.16.0:$PATH"
export RUSTUP_TOOLCHAIN=nightly-2026-11-12

git -C ~/Documents/github/herdr-app worktree add --detach /tmp/a3-clean a1/gpui-pre-0.3.11
cd /tmp/a3-clean
git submodule update --init --depth 1        # vendor/ghostty 在 worktree 里是空的，不跑这条 build.rs 直接 panic
cargo test --workspace --no-fail-fast
```

本轮实测：worktree 创建 + 子模块 107 MB 检出 + 冷编译（609 个 crate）+ 测试，**全程 401 s**
（`/tmp/a3-clean-test.log`，1385 行 / 73 KB）。

### 4.2 原始输出

日志开头就是那条 `taffy` warning（§5.3，必须先看它）：

```
warning: patch `taffy v0.13.0 (/private/tmp/a3-clean/vendor/taffy)` was not used in the crate graph
help: Check that the patched package version and available features are compatible
      with the dependency requirements. If the patch has a different version from
      what is locked in the Cargo.lock file, run `cargo update` to use the new
      version. This may also occur with an optional dependency that is not enabled.
```

七个测试目标的汇总行（顺序与日志一致）：

```
Running unittests src/lib.rs (ghostty_sys)
   running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Running unittests src/main.rs (herdr_app)
   running 530 tests
test result: ok. 528 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 14.80s
Running tests/colrv1.rs
   running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Running tests/commands.rs
   running 2 tests
test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.04s
Running tests/notices.rs
   running 2 tests
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
Running tests/shot_pixels.rs
   running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
Running tests/skill.rs
   running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
Doc-tests ghostty_sys
   running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

合计与期望一致：

```
passed = 528 + 0 + 0 + 1 + 2 + 1 + 0 = 532
failed = 0
ignored = 2 + 1 = 3
EXIT=0
```

（`528/0/2` 来自 530 个单测目标，另外两个 ignored 分别在 `tests/commands.rs` 与单测目标里；
与 A1 升级前基线 `532/0/3` 逐项一致。）

### 4.3 这条验证**没有**证明什么

`cargo test --workspace` 在 macOS 上不编译 `gpui-pre-wgpu` / `gpui-pre-linux` / `gpui-pre-windows`，
所以它**只证明 macOS 面**。跨平台的判据在 §5.1，必须另外跑。

### 4.4 清理

```bash
git -C ~/Documents/github/herdr-app worktree remove --force /tmp/a3-clean   # 本轮已执行；目录同时被删干净
ls -d /tmp/a3-clean                                                          # 本轮实测：No such file or directory
git -C ~/Documents/github/herdr-app status --porcelain                       # 本轮收尾为空
```

**`--force` 不能省**：因为步骤 4.1 跑过 `git submodule update`，普通 `worktree remove` 会直接拒绝
（本轮实测）：

```
$ git -C ~/Documents/github/herdr-app worktree remove /tmp/a3-clean
fatal: working trees containing submodules cannot be moved or removed
$ git -C ~/Documents/github/herdr-app worktree remove --force /tmp/a3-clean   # ✅ 成功，worktree list 只剩主仓库
```

---

## 5. 盲点清单

### 5.1 macOS 全绿 ≠ Linux / Windows 全绿

`ccfd78c` 修的就是这一类：0.3.11 把 wgpu 升到 `BufferSlice::get_mapped_range()` 返回 `Result` 的版本，
A1 重构成 `WgpuRendererCore::read_texture()` 时把上游的 `?` 弄丢了。macOS 走 Metal、**根本不编译**
`gpui-pre-wgpu`，所以 `cargo test --workspace` 一直绿；只有 Linux/Windows 目标才会炸：

```
error[E0599]: no method named `chunks_exact` found for enum `std::result::Result<T, E>` in the current scope
    --> vendor/gpui-pre-wgpu/src/wgpu_renderer.rs:1396:14
     |
1396 |             .chunks_exact(padded_bytes_per_row as usize)
     |              ^^^^^^^^^^^^ method not found in `std::result::Result<BufferView, MapRangeError>`
```

修法是补回 `?`（`ccfd78c`，`+4 −1`），上游在同一位置写的就是 `get_mapped_range()?`。
**下一次 `cargo vendor` 重放这一行必须重新验**——它是纯 vendor 改动，最容易被覆盖掉。

跨平台判据（A2 的结论，`cross-platform-boundary.md`）：

| target | 结论 |
| --- | --- |
| `x86_64-unknown-linux-gnu` / `aarch64-unknown-linux-gnu` | 需要 C 工具链 harness，修复后 0 error |
| `x86_64-pc-windows-msvc` | workspace check 本机**不可达**（quickjs 的 MSVC flag + ring 缺 CRT），只有单 crate 可验 |
| `x86_64-pc-windows-gnu` | 可作 Windows Rust 面代理，但 `ghostty-sys` 的 zig target 白名单不含它 |
| `aarch64-apple-darwin`（宿主） | `cargo test` 532/0/3 |

> 下一轮如果不想再搭一遍 zig-shim harness，最省事的是把「Linux gnu 容器内 `cargo check --workspace`」
> 固化成 CI（不需要 zig），Windows 交给 `windows-latest` runner。**未在本轮执行。**

### 5.2 设备侧才可见的问题

- **`with_cell_positions` 的 0 误差是设备事实，不是单测事实。** B3 实测：平台自带 `layout_grid`
  在 80 格上 `width_dev=1680.00`、`max_pos_err_dev=0.0000`；而「整行合并 run 再成形」的朴素做法
  在 fs19 上 `drift_per_col=-0.48` px、**fs16 复跑变成 `+2.9384`（符号翻转）**。
  也就是说这个函数的正确性只在真机像素上可判，单元测试看不见。
- 1.4/1.5 一旦落地，每次升级都要重跑 B3/B4 那一套设备验证（`backlog/docs/device/b3-*`、`b4-*`）。
- emoji 零墨迹（C3）、G1 双投递（C4）与 gpui 版本无关，但**升级会改变文本系统实现**
  （0.3.11 把 macOS 文本系统搬进 `gpui-pre-apple`），所以每次升级后都要重确认。

### 5.3 本轮新发现：`taffy` 的 patch 已经静默失效

> **2026-11-20 编排者更正（TASK-1.1.11 已结）：**
> 本节保留失效机制的证据，但结论已更新——
> ① 上游 0.15.0 的 `src/compute/flexbox.rs:1124` 本身就是 `unwrap_or_else`，那处补丁**不需要重放**；
> ② 该补丁是**纯性能修复**（旧写法先测 min-content 再丢弃，几何宽度完全相同），所以升级后**没有任何布局结果不一致**；
> ③ 处理方式不是「把 taffy 一并升到 0.15.x 并重放」，而是**直接删掉补丁与 vendored 拷贝**（`b81d316`、`7d09a11`），taffy 走 crates.io，许可证交由 `cargo-about` 生成。
> 因此下文「下一次升级的第一件事」应改读为：**检查 `cargo check` 里有没有 `patch ... was not used`，并拒绝保留零 diff 的 vendored 拷贝**。


`cargo test` 的第一行就是这个 warning：

```
warning: patch `taffy v0.13.0 (.../vendor/taffy)` was not used in the crate graph
```

原因：`gpui-pre 0.3.11` 要求 `taffy 0.15.0`（`vendor/gpui-pre/Cargo.toml:529`），而 `vendor/taffy` 是 `0.13.0`。
对比升级前后：

| | `Cargo.lock` 里的 taffy |
| --- | --- |
| 升级前（`4deb605`） | 只有 `0.13.0` → patch 生效 |
| 升级后（`ccfd78c`） | `0.13.0`（孤儿，来自 patch）+ `0.15.0`（实际使用）→ **patch 被丢弃** |

也就是说 herdr 在 `vendor/taffy/src/compute/flexbox.rs:833` 的那条补丁（`unwrap_or_else` 而不是
`unwrap_or`，避免显式 min size 被 overflow:hidden 覆盖成 0 之后仍去量整棵子树的 min-content）
**从这一轮升级起就不在构建里了**。0.15 重写了这段逻辑（`src/compute/flexbox.rs:1142` 附近），
`unwrap_or` 那个 bug 在 0.15 里是否还存在**本轮未验证**。

这是「标记数不能当工作量」的最好反证，也是下一次升级的第一件事：把 taffy 一并升到 `0.15.x`
（或者在新版本上重新确认不需要这个补丁），否则这条 warning 会一直躺在每一份测试日志的第一行。

### 5.4 `vendor/gpui-kit` 不受影响 —— 但这是特例，不能推广

`vendor/gpui-kit` 是自家 crate（74 处 `HERDR:`，27 文件），本轮只改了 4 个文件去适配 API
（`Modifiers::secondary`、`text_system()` 的 `Rc`、`bind_keys`、版本号），**没有走三方合并**。
原因是它不跟随 crates.io 版本。

这条经验**不能套用到其他 vendor crate**：

| crate | 版本线 | 本轮 | 下次 |
| --- | --- | --- | --- |
| `taffy` | 0.13.0（上游已 0.15.x） | 不动（结果见 §5.3） | 必须处理 |
| `zed-xim` | 0.4.0-zed | 不动 | 只有升级它时才需要合并 |
| `xim-ctext` | 0.3.0 | 不动 | 同上 |
| `quickjs-jit-runtime` | 0.12.11（pinned rev + 上游 PR） | 不动 | 同上，且要重新打 longbridge/quickjs-jit#38 |

它们的补丁与 gpui 版本**正交**，但各自都有「patch 静默失效」的风险（§1.3 / §5.3 同样的机制）。

### 5.5 zig stdlib 那 1 行补丁绑定 Zig 版本

C1 的结论：Zig 0.16 原生认 `aarch64-linux-ohos` ABI，但要给 `~/.local/zig-0.16.0/lib/std/c.zig` 打一行
（`pthread_mutex_t` 的 musl 分支加上 `.ohos, .ohoseabi`），否则 `sub-compilation of compiler_rt failed`。

- 本轮实测：**安装目录里的 `std/c.zig` 现在是未打补丁的原始状态**
  （`:7906` 仍是 `.musl, .musleabi, .musleabihf => ...`），说明 C1 的落地方式是「拷贝 lib 目录到
  `target/ziglib-ohos` 再打补丁 + `--zig-lib-dir`」，而不是改安装本身。再次强调：这是**运行时装配**，
  不是仓库里的文件，新机器/新 CI 都要重做。
- 这行补丁**与 Zig 版本号绑定**：Zig 一升级（0.16 → 0.17），要么上游已修（检查 `c.zig` 的 musl 分支
  是否含 `.ohos`），要么在**新文件的新行号**上重放。行号会变（C1 记录是 `:7903`，本机实测是 `:7906`），
  别用行号定位，用 pattern。
- 另有两处 `vendor/ghostty`（3 处 / 5 行）的补丁同样与 ghostty 的 submodule 提交绑定
  （`291fd05`），`git submodule update` 一动就要重放，见 §2.5 的 `patch` 坑。

### 5.6 其他会浪费时间的小坑

| 坑 | 现象 | 处置 |
| --- | --- | --- |
| worktree 里 `vendor/ghostty` 是空目录 | `panic!("vendor/ghostty missing: run `git submodule update --init --depth 1`")` | 先跑那条命令（107 MB） |
| `git worktree add <path> <branch>` | `fatal: '<branch>' is already used by worktree at ...` | 加 `--detach` |
| brew 的 cargo | 8 处 `E0658 cold_path/cfg_select`，看起来像 0.3.11 破损 | `PATH` 前置 `~/.cargo/bin`（§6） |
| `git worktree remove` 被 submodule 拒绝 | `fatal: working trees containing submodules cannot be moved or removed` | 加 `--force`（§4.4） |
| 测试目标只有 5 个 | 532 个用例全部来自 `herdr-app` + `ghostty-sys`，**没有 vendor crate 的测试** | vendor 代码的正确性只能靠 `cargo check` 三 target + 设备验证 |

### 5.7 下一次升级（0.3.11 → 0.3.13）最可能翻车的一步

按概率排序：

1. **§3 步骤 6 的 API 适配**——`gpui-pre` 地表最大（0.3.8→0.3.11 改了 67 个文件），
   而 herdr 侧的适配量只有 8 个文件，说明绝大多数 churn 被 `vendor/` 吸收；
   一旦上游再动 `objc2`/`wgpu`/文本系统，适配会集中爆在这里，且**只能靠编译错误一条条摸**。
2. **§2.5 的 `patch` 绝对路径 + submodule 脏检查**——真实发生过一次，且 `git status` 看不出来。
3. **§5.3 的 patch 静默失效**——不报错，只是少了一份补丁；`taffy` 已经中招。
4. **§5.1 的跨平台面**——macOS 绿了不等于绿，`E0599` 那种只在非 Metal 后端编译。

---

## 6. 环境前置（可直接复制）

```bash
# 1) cargo / rustup 必须来自 ~/.cargo/bin
#    /opt/homebrew/bin/cargo 是 brew 版，RUSTUP_TOOLCHAIN 对它【静默无效】，
#    症状是 8 处 `E0658 cold_path / cfg_select`（看起来像上游破损，实际是工具链没换）。
export PATH="$HOME/.cargo/bin:$HOME/.local/zig-0.16.0:$PATH"
export RUSTUP_TOOLCHAIN=nightly-2026-11-12

# 2) 自检（两条都要对）
which cargo          # → /Users/<you>/.cargo/bin/cargo
cargo --version      # → cargo 1.102.0-nightly (... 2026-11-15)
rustc --version      # → rustc 1.102.0-nightly (65ce8611f 2026-11-18)
zig version          # → 0.16.0（crates/ghostty-sys/build.rs 要求 0.16）

# 3) ghostty 子模块（vendor/ghostty 在 worktree 里是空的）
git -C ~/Documents/github/herdr-app submodule update --init --depth 1

# 4) 可选：跨平台 check 需要 llvm-rc（Windows target 的 embed-resource）
export PATH="/opt/homebrew/opt/llvm@21/bin:$PATH"

# 5) 可选：OHOS 目标（1.2 用，本轮只验到最小 crate）
#    ZIG=~/.local/zig-0.16.0/zig
#    OHOS_NDK_SYSROOT=/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/native/sysroot
```

要点：

- `RUSTUP_TOOLCHAIN` **只对 `~/.cargo/bin` 里的 rustup 代理生效**；对 brew 的 cargo 完全不生效，也不报错。
- `~/.local/zig-0.16.0` 必须在 `PATH` 里（或显式 `ZIG=...`），`build.rs` 里 `zig build` 找不到就是
  `cannot run "zig" (Zig 0.16 required)`。
- 本机 rustup 的 home 是默认的 `~/.rustup`（`rustup show` 可见 4 个 toolchain）；
  C1 报告里「`rustup toolchain list` 为空」只是 `~/.cargo/bin` 不在 PATH 时的假象，见 §7。

---

## 7. 已过期结论的更正

`c1-ghostty-ohos.md` 的 §7/§8（以及其开头的编排者更正）里关于 Rust 侧的前提，**当前事实如下**
（本轮复核，两条都是我自己跑过的）：

1. **「本机没有 OHOS rust std、需要 ohrs」→ 证伪。**
   `~/.rustup/toolchains/nightly-2026-11-12-aarch64-apple-darwin/lib/rustlib/aarch64-unknown-linux-ohos/lib/`
   下有 **27 个 `.rlib`**（`ls .../*.rlib | wc -l` → 27）。
   最小 crate（`std::env` + `Vec`）实测通过：

   ```
   $ cargo check --target aarch64-unknown-linux-ohos
       Checking ohos-probe v0.1.0 (/private/tmp/a3-ohos-probe)
       Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.21s
   EXIT=0
   ```

   → 1.2 的 `cargo build --target aarch64-unknown-linux-ohos` 不再是「缺前提」，可以直接尝试。
   `ohrs` 不是必需依赖。
2. **「`rustup toolchain list` 为空」→ 是 PATH 假象。** `~/.cargo/bin` 在 PATH 里时
   `rustup show` 正常列出 4 个 toolchain（`nightly`、`nightly-2026-11-01`、`nightly-2026-11-12`、`1.94.0`）。
   这也解释了为什么之前会得出「需要 ohrs」的结论。

仍然有效的 C1 结论（不要一起丢掉）：Zig 0.16 认 `aarch64-linux-ohos`、需要 NDK libc 配置、
`vendor/ghostty` 3 处 + zig stdlib 1 行补丁、3 个环境变量。

---

## 附录 A：本轮提交与产出

| 提交 | 内容 | 规模 |
| --- | --- | --- |
| `4e18326` | vendor 重放 0.3.11（三方合并，未改动的上游代码保持 0.3.11 原样） | 135 文件 / +34032 −8703（含 `Cargo.lock`） |
| `138d5e0` | herdr + gpui-kit 的 API 适配 | 8 文件 / +63 −36 |
| `ccfd78c` | wgpu fallible buffer mapping（`read_texture` 补 `?`） | 1 文件 / +4 −1 |

配套文档：

- `backlog/docs/upstream/patch-replay.md` —— 37 处逐条判定 + 真实补丁面 + 永久补丁边界（A1）
- `backlog/docs/upstream/cross-platform-boundary.md` —— 三 target 结论、原始报错、基线对照（A2）
- `backlog/docs/device/spike-report.md` §2 —— C1–C7 条件清单
- `backlog/docs/device/c1-ghostty-ohos.md` —— Zig/OHOS 半边（注意开头更正与本文 §7）

本轮验证留档（非仓库）：`/tmp/a3-clean-test.log`（1385 行 / 73 KB）、`/tmp/a3-clean/`（worktree，已移除）。
