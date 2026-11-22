# TASK-1.1 Spike 结论报告：GPUI / gpui-ohos 能否作为 herdr-app 在 2in1 上的基础

- 日期：2026-11-20
- 设备：`45N0225614000270`（HPR-W72，2in1，HarmonyOS `7.0.0.115(SP11C00E100R12P5)`，API 26，`scale_factor=1.8`）
- 覆盖：B1（上游 example 起窗）、B2（自有最小 UI + 事件）、B3（80x24 固定格子渲染）、B4（键盘/IME/鼠标/resize）
- **A 阶段（0.3.8→0.3.11 升级）尚未执行**。本报告关于升级只给「风险预判 + 已知证据」，没有任何升级结果。

---

## 0. 一句话结论

**conditional-go**：GPUI 可以作为 herdr-app 在 2in1 上的渲染与输入基础（真机四项能力全部拿到证据），
但**放行 1.2 之前必须先满足 §2 的 7 条可判定条件**，其中 2 条是硬前置（`ghostty-sys` 缺 OHOS target、A1 补丁重放）；
1.4 可以现在就开始设计，但**不得在 C2/C3 落地前进入实现**。

## 1. 三分结论表

| 维度 | 判定 | 一句话依据 |
| --- | --- | --- |
| 窗口 / Ability / HAP 交付（支撑 1.2） | **go** | 未修改上游 example 与**自有** bundle + 自有 Ability 都在真机起窗、收事件（B1/B2）；脚本一键复现 |
| 固定格子渲染（支撑 1.4） | **conditional-go** | 80x24 每列 21.000 物理 px、`frac=0.0000`、`layout_grid` 位置误差 `0.0000`（B3）；**emoji 零墨迹**是唯一真坏点 |
| 输入链路（支撑 1.4） | **conditional-go** | 键盘 28 键 × 2 遍全 ok、resize 流式重排（B4）；**G1 双投递必须适配**，预编辑/真滚轮未验证 |
| 版本升级（A1/A2/A3） | **未执行** | 只有工具链与依赖解析的实测坑，见 §5 |

**不会变成 no-go 的理由**：所有已发现的缺口都有「不改上游」的绕法（§4.1 末列），
且唯一无法绕开的两项（`ghostty-sys` 的 Zig target、`key_name()` 缺 219 键）都有明确的
「改哪一行 / 不用它」判据，不是架构性否定。

---

## 2. 条件清单（7 条，全部可验证、可判定）

| # | 条件 | 判定方法（命令 / 观测） | 阻塞谁 |
| --- | --- | --- | --- |
| **C1** | `herdr-app/crates/ghostty-sys/build.rs` 能给 `aarch64-unknown-linux-ohos` 供 Zig target | 在 `build.rs:8` 的 `zig_target()` 里加分支后，`cargo build --target aarch64-unknown-linux-ohos` 通过；若 Zig 本身不认该 target 则降级为 C1'（改用 `herdr-app/src/vt.rs` 的纯 Rust 网格，弃 `ghostty-sys`） | **1.2 硬前置** → ✅ **2026-11-20 已解**：Zig 0.16 原生认 `aarch64-linux-ohos` ABI，`libghostty-vt.a`（19.2 MB / 205 导出）可产出并被 NDK clang 链成 musl PIE（`nm -u` 无残余 ghostty 符号）。代价 3 处 vendor 补丁(5 行)+ zig stdlib 1 行 + `ZIG`/`OHOS_NDK_SYSROOT`/patched-ziglib 三个环境变量；C1' 作废（数据留作退路）。证据 `backlog/docs/device/c1-ghostty-ohos.md`。**残留未验**：Rust 侧 std 仍需 ohrs，`cargo build --target aarch64-unknown-linux-ohos` 未跑，属 1.2 待办 |
| **C2** | 网格对齐在「合并同色 run 再成形」策略下仍为 0 误差 | 设备上 80 列 × 2 个字号：逐列 `x_dev` 的 `frac=0.0000` 且相邻列差恒为整数物理 px；等价判据 `max_pos_err_dev = 0.0000`。B3 已证原始 `shape_line` 有 −0.48 px/列漂移、`layout_grid` 为 0 | **1.4 硬前置** |
| **C3** | emoji 有墨迹（任意一种合法路径） | 设备截图里 emoji 区域非背景墨迹像素 > 0；走图片化时同屏 ≥ 5 个不同 emoji 且位置落在 2 格盒内 | **1.4 硬前置（可延后到 1.4 首个 PR）** |
| **C4** | G1 双投递被消掉：一个物理键只产生一次字符 | 注册文本输入客户端后注入一次 `herdr`，提交缓冲区必须**恰好**是 `herdr`（B4 现在是 `"aAAherrdrr--iime-abbc…"`） | 1.4 输入模块 |
| **C5** | 预编辑与真滚轮有人工实测结论（通过或显式接受风险） | 照 `task-1.1.9` 的两步操作，把结果写进 `input-matrix.md` 的 G1/G2/G3 行 | 不阻塞 1.2，阻塞 1.4 的 IME/滚动收尾 |
| **C6** | A1 完成且补丁有处置记录 | `cargo build` + `cargo test` 在 macOS 全绿；`backlog/docs/upstream/patch-replay.md` 逐条列出保留/上游已修/不适用 | **1.2 硬前置**（原因见 §4.3） |
| **C7** | 构建可复现：工具链与锁文件被钉死 | 干净 worktree 上从零 `ohrs build` 成功；`RUSTUP_TOOLCHAIN=nightly-2026-11-12` 与 `Cargo.lock`（抄 `gpui-ohos/example/Cargo.lock`）都在脚本里 | 1.2 交付质量 |

> C1 与 C6 之所以是「硬前置」而不是「顺手做」：herdr-app 的 `[patch.crates-io] gpui-pre = vendor/gpui-pre`
> 会把 **0.3.8** 强行塞给 `gpui-ohos`（其 `Cargo.toml:23` 要求 `gpui-pre 0.3.11`），
> 而 `ghostty-sys` 的 `zig_target()` 遇到未列出的 target 直接 `panic!`（`crates/ghostty-sys/build.rs:8-17`）。
> 两条都会让 1.2 连「编译通过」都做不到，与探针无关。

---

## 3. 证据矩阵（每条结论 → 文件 → 关键数字）

### 3.1 窗口 / Ability / HAP（B1、B2）

| 结论 | 证据文件 | 关键数字 |
| --- | --- | --- |
| 未修改的上游 example 在真机起窗 | `backlog/docs/device/b1-example-window.jpeg`、`b1-hilog.log`、`setup.md` §7 | HAP `18,772,165 B`；`.so 24,078,768 B`；截图 `3296x2472` |
| 自有 bundle + 自有 Ability + 自有 `.so` 同样起窗 | `backlog/docs/device/b2-probe-window.jpeg`、`b2-hilog.log`、`b2-notes.md` §7 | `content rect: x=0 y=67 width=2002 height=1268`；`count=2`；`key=a key_char=Some("a")` |
| HAP 壳的改名面很小、可脚本化 | `b2-notes.md` §2 | **8 处** diff（bundleName / moduleName / `.so` 名 / URL scheme / 签名重生成） |
| 构建成本 | `b2-notes.md` §8 | release 冷编译 ≈ 4 min；增量 1.4–3.1 s；打包+签名 ≈ 40 s；`--skip-native` 一键复现 ≈ 1 min |
| 无人值守可跑（无锁屏密码） | `setup.md` §9 | 熄屏 25s / 30s 后 `aa start` 均直接可见窗口，无人工 |

### 3.2 固定格子渲染（B3）

| 结论 | 证据文件 | 关键数字 |
| --- | --- | --- |
| 单元格尺寸精确、落在整物理像素 | `b3-hilog.log`、`b3-notes.md` §4 | `cell_w=11.6667`(逻辑) = **21 物理 px**；`cell_h=26.1111` = 47；`em_dev=34.0` |
| 无小数累积 | `b3-notes.md` §5.1 | `col=0 x_dev=154.00`、`col=1 175.00`、`col=79 1813.00`、`col=80 1834.00`，`frac=0.0000` |
| **整行合并 run 一次成形会串位** | `b3-notes.md` §5.2 | `shaped80_dev=1641.60` vs `expected80_dev=1680.00` → `drift_dev=-38.40`，`drift_per_col=-0.48`（fs19）；**fs16 复跑为 `+2.9384`（正）** → 符号随字号翻转，不可依赖 |
| 平台自带 `layout_grid` 无误差 | `b3-notes.md` §10.2 | 80 格：`width_dev=1680.00`、`max_pos_err_dev=0.0000`；`"A你B🙂C"` 同样 `0.0000` |
| 16 色 / 反显 / 粗体 / 下划线 / 块光标正确 | `b3-grid.jpeg`、`b3-grid-debug.jpeg` | 每格 1px 边框 + 每 10 列加重线对齐；行号 `#0033→#0055` 连续 |
| 无撕裂、脏行重绘有效 | `b3-scroll-01..05.jpeg`、`b3-notes.md` §9 | 56 条 frame；滚动帧仅 `shaped_rows=2` / `cached_rows=22`；`prepaint 0.49–5.84 ms`、`paint 1.44–7.00 ms`；每帧 838–973 text op + 324–404 quad |
| 宽字符占 2 格不串列，但墨迹偏窄 | `b3-notes.md` §7 | `cjk_adv_dev=34.20` vs 格宽 42 → `cjk_over_cell=1.6286`，右留空约 7.8 px |
| **emoji 零墨迹（唯一真坏）** | `b3-notes.md` §8.2 | `glyph_id=923`、`is_emoji=true`、`notdef=false`、`fallback_font=Some(FontId(2))`，`advance_dev=42.58` → 字形有、定位有、**不画** |

### 3.3 输入链路（B4）

| 结论 | 证据文件 | 关键数字 |
| --- | --- | --- |
| 键盘全量可用，且平台已产出 `Keystroke` | `b4-keymap.txt`、`b4-hilog.log`、`input-matrix.md` §2 | 矩阵 28 键 × 2 遍 = **56/56 ok**；配对 **58/62**（复跑 57/62）；`key events 69` |
| 修饰组合稳定可区分 | `b4-hilog.log:75,80,84,88,92` | `ctrl-a`/`alt-a`/`shift-a`(`key_char=Some("A")`)/`ctrl-shift-a`/`ctrl-alt-a` |
| 点击坐标可换算 | `b4-hilog.log:27`、`b4-injection.log` | 屏幕 `(1666,1028)`、窗口 `x=665 y=361 w=2002 h=1335`、标题栏 67 → 事件 `(556.11, 333.33)` |
| 触摸滚动通路可用，但增量是亚像素 | `b4-hilog.log:590`、`b4-notes.md` §4.3 | `107` 条 `scroll event`；300 px 滑动 → 累计 `dy=−238.9 px`；单事件 0.9–5 px；`source=Touch` |
| resize 是「重排」不是「缩放」 | `b4-hilog.log:409,450,473`、`b4-resize-*.jpeg` | `116x27 → 83x19 → 82x18 → 79x17`；`cell=9.4444x21.6667` **每行不变** |
| 中文上屏可用 | `b4-ime.jpeg`、`b4-hilog.log:1205` | `replace_text_in_range range=Some(21..21)`；`ime callbacks 546` |
| **预编辑 / 真滚轮未验证** | `b4-notes.md` §3.2、§4.3 | `replace_and_mark_text_in_range` **0 次**、`marked_text_range->Some` **0 次**；`uinput -M -q` → `maybe no mouse device` |

### 3.4 版本 / 许可证 / 构建依赖差异（AC#1）

| 项 | herdr-app | gpui-ohos | 证据 |
| --- | --- | --- | --- |
| 包版本 | `herdr-app 0.1.16` | `gpui-ohos 0.0.1-beta.0` | 两边 `Cargo.toml` |
| GPUI 版本 | `gpui-pre =0.3.8`（`Cargo.toml:20`），走 `[patch.crates-io] → vendor/gpui-pre` | 要求 `gpui-pre 0.3.11`（`Cargo.toml:23`），无 patch | 同上；`example/Cargo.lock:1453-1454` |
| 许可证 | `Apache-2.0`（+ `licenses/` 目录） | `MIT OR Apache-2.0`（`LICENSE-MIT` / `LICENSE-APACHE`） | 仓库根 |
| 结论 | 许可兼容（Apache-2.0 可被 MIT OR Apache-2.0 覆盖）；**版本不兼容**（`=0.3.8` vs `0.3.11`，且 `[patch.crates-io]` 会强制降级 gpui-ohos 的依赖） | | |

构建依赖差异（决定性部分）：

| 维度 | herdr-app 现在 | gpui-ohos / OHOS 需要 |
| --- | --- | --- |
| 平台 backend | `gpui-pre-platform` + `x11`/`wayland`/`font-kit`/`runtime_shaders` | `gpui_ohos::current_platform`；wgpu `30.0.1` + `gles`、`openharmony-ability 1.0.0-beta.5`、`ohos-xcomponent-binding 0.6.1`、`accesskit_ohos_pre 0.0.2` |
| VT 后端 | `ghostty-sys`（**Zig 0.16** build，target 白名单 6 个桌面三元组） | 需补 `aarch64-unknown-linux-ohos`，否则 `build.rs:17` `panic!` |
| 工具链 | 任意 stable | **`nightly-2026-11-12`** + target `aarch64-unknown-linux-ohos`（`setup.md` §2.1，另 3 个版本实测失败） |
| 打包 | 原生二进制 | `ohrs 1.5.0` + DevEco `hvigorw` + `devecocli`（API 24 SDK + API 26 类型 shim，`setup.md` §4.2） |

### 3.5 上游 / 本仓库代码事实（本次复核，只读）

| 事实 | 位置 |
| --- | --- |
| 终端网格绘制入口 | `herdr-app/src/terminal.rs:2107` `paint_grid` |
| 格子度量 | `herdr-app/src/terminal.rs:1812` `cell_metrics()`、`:1829` `font_cell_metrics()`（`em=(fs*scale).round()`，非 macOS 走整 ppem；高度 `height.round()`） |
| 应用入口 | `herdr-app/src/main.rs:184` `gpui_platform::application()`（x11/wayland，**必须换成 gpui_ohos 入口**） |
| 依赖钉版 | `herdr-app/Cargo.toml:20` `gpui = { package="gpui-pre", version="=0.3.8" }`；`gpui-ohos/Cargo.toml:23` `gpui-pre = "0.3.11"` |
| 网格按 run 成形（B3 警告的对象） | `herdr-app/src/terminal.rs:1953`、`:2060` `shape_line(..., &[run], None)`；`:1967-1968` 注释「按色合并 run，宽字符/精灵/图标独占 run」 |
| **herdr 已有「按格定位」补丁** | `herdr-app/vendor/gpui-pre/src/text_system/line.rs:53-67` `with_cell_positions()`（`// HERDR:` 注释），在 `src/terminal.rs:2061` 生效 |
| 平台固定网格 shaper | `gpui-ohos` feature `grid = ["dep:harfrust"]` → `src/ohos/text_system/grid.rs:124` `layout_grid()` |
| `ghostty-sys` 的 Zig target 白名单 | `herdr-app/crates/ghostty-sys/build.rs:8-17`（`other => panic!("ghostty-sys: no Zig target for {other}")`） |

---

## 4. 不兼容项与补丁边界

### 4.1 必须改 gpui-ohos 上游（或明确 fork 维护）的项

| 项 | 证据（行号） | 最小改动 | 能否不改上游绕开 |
| --- | --- | --- | --- |
| **emoji 彩色图集分支** | `gpui-ohos/src/ohos/text_system.rs:1118` `glyph_is_emoji()`、`:1075` `rasterize_glyph()` 的 `if params.is_emoji { pixel.swap(0,2) }`、`text_system/grid.rs:180` | 0.5–2 人日（需先做字体 A/B 定位） | ✅ **能**：当 `RenderImage` 画（150–250 行），B3 已证 `Op::Image` 通路正常 |
| **`key_name()` 缺 219 个 KeyCode** | `input-matrix.md` §5 G4（`keyboard.rs:89` 的 `else { return output }`，对 `key.rs` 与 `keyboard.rs` 取差集得 219） | 每个 ~1 行；F13–F24 + Menu 约 15 行 | ⚠️ **半能**：终端主力键（字母/数字/标点/导航/F1–F12）全在映射内；只有 `f13`–`f24`/媒体键收不到。不用这些键即可不改上游 |
| **G1 双投递** | `b4-notes.md` §3.4；提交缓冲 `"aAAherrdrr--iime-abbc"`；`b4-keymap.txt` 4 条 `MISSING`；上游根因是 `keyboard.rs:129` 固定 `prefer_character_input: false` | 上游 1 处（改传真实语义）；herdr 侧 25–35 行 | ✅ **能**：herdr 侧判 `key_char.is_none()` 决定走不走 IME |
| **`layout_grid` 的 `is_emoji` 全 false** | `b3-notes.md` §10.3、`grid.rs:180` 用 run 的 `font_id` 再判一次 | 1 处 | ✅ **能**：布局用 `layout_grid`，emoji 判定另走 `shape_line` 或自有表 |
| **EGL 初始化失败但窗口仍渲染** | `b1-hilog.log:180-182`（`load libEGL.so.1 failed … errno=2`）、`:192`/`:196`（`EglWrapperLayer Init Failed.`） | 未知 | ❓ **未验证**：B3 没复核实际绘制后端。不阻塞画格子（已画出），但**阻塞「性能与 60 fps 能否承诺」** |

### 4.2 herdr 侧自己补（不动上游）

| 工作项 | 依据 | 行数 |
| --- | --- | --- |
| `Keystroke → 终端字节`（`input_map.rs`） | `input-matrix.md` §3 | 100–130 |
| G1 投递策略（开关 + `key_char.is_none()` 判定） | `b4-notes.md` §3.4 | 25–35 |
| `EntityInputHandler` 接到终端视图 | `b4-notes.md` §8（probe 有可抄实现） | 80–110 |
| 滚动 px→行 累加（余数留状态） | `b4-notes.md` §4.3（0.9–5 px/事件） | 35–45 |
| resize 后重排（vt 侧 `Grid::resize`） | `b4-notes.md` §5 | 60–120 |
| SGR 1006 鼠标编码 | `input-matrix.md` §3 | 50–70 |
| 宽字符居中 `(2×cell_w − advance)/2` | `b3-notes.md` §7 | ~10 |
| emoji 图片化（若选修法 B） | `b3-notes.md` §8.3 | 150–250 |
| **合计** | `b4-notes.md` §8 | 360–510（「快捷键+字符输入」最小集 180–220 / 3 文件） |

### 4.3 补丁边界量化（本次实测，非沿用计划里的估计）

`[patch.crates-io]` 有 **10 个** path 覆盖项（`herdr-app/Cargo.toml`）。`HERDR:` 标记实测：

| 范围 | 标记数 | 文件数 | 说明 |
| --- | --- | --- | --- |
| `vendor/` 全量 | **111** | **50** | `grep -rn "HERDR:" --include=*.rs vendor/` |
| └ `vendor/gpui-kit/` | 74 | 27 | 自家 crate，**不受** gpui-pre 升级影响 |
| └ `vendor/gpui-pre/` | 6 | 4 | 受升级影响 |
| └ `gpui-pre-{apple,linux,macos,windows,wgpu}/` | 1 / 7 / 7 / 5 / 5 = 25 | 1/6/3/2/2 = 14 | 受升级影响 |
| └ `taffy` / `zed-xim` / `xim-ctext` / `quickjs-jit-runtime` | 1 / 2 / 1 / 2 | 1/2/1/1 | 与 gpui-pre 版本无关 |
| **非 gpui-kit 合计** | **37** | **23** | 与 `task-1.1.6` 描述的「约 38 处 / 25 文件」一致（差异是标记粒度） |

**两条必须写进维护边界的判断**：

1. **`Cargo.toml:20` 的 `=0.3.8` + `[patch.crates-io] gpui-pre = vendor/gpui-pre` 与 1.2 直接冲突。**
   `gpui-ohos` 要求 `gpui-pre 0.3.11`，patch 会把 0.3.8 塞进去 → 编译错（B2 实测同类错误
   `E0599 clipped_bounds`、`E0560 WindowPromptRequest.level`，起因是反向差异：新 crate 解析到 0.3.13）。
   所以 **A1 不是「卫生工作」，是 1.2 的前置**。
2. **B3 的「绝不可整行合并 run」结论，在 herdr 里已经被一个自有补丁挡了一半**：
   `vendor/gpui-pre/src/text_system/line.rs:53-67` 的 `with_cell_positions()` 把 cluster 强制放到显式格边界，
   `src/terminal.rs:2061` 在网格路径上调用它。因此 1.4 的真实风险不是「会不会串位」，
   而是**这个补丁能不能在 0.3.11 上重放，以及在 OHOS 上是否真的把误差压到 0**
   （B3 量的是裸 `shape_line` 与 `layout_grid`，**没有量过这个补丁**）→ 这就是 C2。

---

## 5. A 阶段（0.3.8 → 0.3.11）风险预判

**状态：未执行。以下全部是已知证据，不是升级结果。**

| 风险 | 证据 | 处置 |
| --- | --- | --- |
| 0.3.11 需要 nightly：`std::hint::cold_path` 在 stable 是 unstable | `setup.md` §2.1：stable 1.94.0 → `error[E0658]: use of unstable library feature cold_path`（编 `gpui-pre`） | 钉 nightly |
| 最新 nightly 会在 `pathfinder_geometry` ICE | `setup.md` §2.1：nightly 1.102.0 (2026-11-18) → `rustc_monomorphize/src/mono_checks/abi_check.rs:302:21: llvm.* function must use extern "llvm-intrinsic"` | 不用该版本 |
| 次新 nightly 也不可用 | 同上：nightly-2026-11-01 → `error[E0391]: cycle detected … scheduler::executor::TaskState needs async drop` | 不用该版本 |
| 唯一可用组合 | 同上：**`RUSTUP_TOOLCHAIN=nightly-2026-11-12`** 通过 | 写进脚本（C7） |
| 新 crate 会解析到 0.3.13，直接编译失败 | `b2-notes.md` §6 第 1 条：`E0599 no method named clipped_bounds`、`E0560 … no field named level/anchor/appearance` | 抄 `gpui-ohos/example/Cargo.lock` |
| 0.3.8→0.3.11 的 API 变更是否触碰 37 处补丁 | **未验证**——需要在 A1 里逐条跑 | A1 的 AC2（`patch-replay.md`） |
| `with_cell_positions` 补丁在新版 `line.rs` 的落点 | **未验证**——只在 0.3.8 上存在；0.3.11 的 `ShapedLine` 结构可能已变 | A1 + C2 |

**可以现在就说的**：A 阶段的最大不确定性不在「补丁多」（37 处、23 文件，且 gpui-kit 的 74 处不受影响），
而在「**0.3.11 的 `ShapedLine`/`LineLayout` 是否还容得下 `with_cell_positions`**」——
这一处若被上游改掉，1.4 就得改用 `layout_grid`（C2 的另一条腿），而那正是 gpui-ohos 自带的 feature。

---

## 6. 1.2 / 1.4 / 1.5 排期建议

**顺序：1.2 → 1.4 → 1.5（串行），1.4 的设计工作可与 1.2 并行，但实现必须等 C2/C3。**

理由（不是「先易后难」这种套话，是从证据推出来的）：

- **1.2 的不确定性已被 B2 清零**：自有 bundle + 自有 Ability + 自有 `.so` 已跑通，
  入口接缝就是 `gpui_ohos::current_platform(app, false)` 替掉 `gpui_platform::application()`
  （`b2-notes.md` §3 vs `herdr-app/src/main.rs:184`，同一个 `with_platform` 接缝）。
  它剩下的全是**机械但硬**的工作（C1、C6、C7），而且它是**唯一能让 herdr 在设备上跑起来**的路径——
  1.4 的所有验证都要在这条路径上做，倒过来做会得到一堆无法复现的结论。
- **1.4 的风险重心已经从「能不能画」转到三件具体事**（B3 已把「能画」证掉一大半：
  对齐 `frac=0`、色/反显/光标正确、56 帧无撕裂）：
  1. `paint_grid` 的 run 合并策略要不要换（`src/terminal.rs:1967-1968` + `with_cell_positions` 重放 → C2）；
  2. 宽字符居中（~10 行，观感问题，非对齐问题：`cjk_adv_dev=34.20` vs 42）；
  3. emoji 图片化（150–250 行，B3 §8.3 修法 B）——这条**恰好也是唯一能绕开上游的那条**。
- **1.5 依赖 1.4 的绘制路径**：tabs/panes 只是同一套 `paint_grid` 的多实例 + 布局，
  在 1.4 的 paint 策略定下来之前做，会做两遍。此外本报告**没有**任何 1.5 的设备侧证据，
  不要凭 1.2 的窗口证据推断它无风险。

### 6.1 1.2 的前置改造点（按依赖顺序）

1. **C6 / C7 先做**：A1 把 `vendor/gpui-pre*` 升到 0.3.11 并重放 37 处补丁；锁文件用 `gpui-ohos/example/Cargo.lock` 的解析结果。
2. **入口替换**：`src/main.rs:184` 的 `gpui_platform::application()` → `Application::with_platform(gpui_ohos::current_platform(app, false))` + `run_embedded`（`b2-notes.md` §3 有可抄的 60 行）。
3. **Cargo 依赖重排**：去掉 `gpui_platform` 的 `x11`/`wayland`/`font-kit`/`runtime_shaders`（OHOS 不用），加 `gpui-ohos`（`default-features=false` + `gles`）。
4. **C1**：`crates/ghostty-sys/build.rs:8` 加 `aarch64-unknown-linux-ohos`；这一步若 Zig 不支持，就走 C1' 换纯 Rust 网格。
5. **HAP 壳**：照 `probe/ohos/` 复制改名（8 处，`b2-notes.md` §2）；`devecocli signature generate` 必须按新 bundleName 重跑（`b2-notes.md` §6 第 8 条）。
6. **可观测性**：`hilog -b I -T <tag>` + `hilog -G 16M` 写进构建脚本（否则默认丢 INFO、512K 溢出静默吞证据）。

### 6.2 1.4 的前置改造点

1. **C2**：在设备上量 `with_cell_positions` 路径（两个字号）；达不到 0 误差就切 `layout_grid`（`max_pos_err_dev=0.0000` 已实测）。
2. **C3**：emoji 图片化（`RenderImage`，150–250 行），或先画占位框（10 行）解锁其余工作。
3. **C4 + 输入模块**：`input_map.rs`（100–130）+ G1（25–35）+ `EntityInputHandler`（80–110）+ 滚动累加（35–45）+ SGR 鼠标（50–70）。
4. **C5**：`task-1.1.9` 的两条人工验证（预编辑、真滚轮），30 秒/条。

---

## 7. 证据可复现性：这次踩到的坑（教训，不是流水账）

| 教训 | 事实 | 已经怎么处理 |
| --- | --- | --- |
| **证据文件会被后续探针覆盖** | `b2-probe-window.jpeg` 被 B3 的复跑覆盖成网格界面——脚本把窗口/事件证据文件名写死 `b2-*`，而 B2/B3 共用同一段 plumbing | 脚本加 `--plumbing-prefix`（默认 `probe`），复跑不再互相覆盖（`b3-notes.md` §11 备注、`task-1.1.3` 复核）。**结论**：证据文件名必须带探针集前缀，且首跑即存档 |
| **hilog 缓冲默认 512 K，会静默吞证据** | B4 一轮 546 条 `ime:`，某轮只捞到 22/68 条 key event，看起来像「按键丢失」 | 脚本 `hilog -G 16M` + 记录 `Log type app buffer size is 16.0M` |
| **注入工具的退出码不可信** | `uitest` 对平台拒绝的注入照样返回 `No Error` | 判据改成「日志里有没有对应事件」 |
| **配对表不是稳定输出** | 同一套注入两次：58/62 与 57/62，`MISSING` 集合随 IME 吞键时序浮动 | 报告只把 56/56（矩阵×2 遍）当硬指标；**不要**把 58/62 当 KPI |
| **单点字号会给出错误结论** | `drift_per_col=-0.48`(fs19) 与 `+2.9384`(fs16) **符号相反** | 任何「对齐」结论必须 ≥2 个字号；这也是 C2 的判据要求 |
| **截图只能证「一帧自洽」，不能证扫描级撕裂** | `snapshot_display` 抓的是合成器输出的一帧 | 报告里只说「56 帧、行号连续、块整体位移」，不说「无撕裂输出」 |

---

## 8. 未验证清单（写不出证据的一律列在这里，不并入结论）

| 项 | 为什么没验 | 影响 |
| --- | --- | --- |
| EGL 初始化失败后到底走的哪条绘制后端 | `b1-hilog.log:180-196` 有失败，但 B3 未复核后端 | 不影响画格子；影响能否承诺 60 fps |
| IME 预编辑（`marked text`） | 注入侧无法建立组合会话（0 次 `replace_and_mark_text_in_range`） | 中文组合中间态无实测（`task-1.1.9`） |
| 真滚轮方向/速率 | 本机 `uinput -M -q` 报 `maybe no mouse device` | 只有触摸滚动数据（`task-1.1.9`） |
| 右键 / 中键 | 同上，注入手段缺失 | gpui 侧枚举齐全，缺的只是注入 |
| 60 fps 连续滚动、滚动区外局部位图更新 | B3 未测 | 性能模型仍是推断 |
| `TextSystem::all_fonts()` 返回 0 | 设备侧空列表 | ~~emoji 根因无法用字体枚举定位~~ **已更正（2026-11-21）**：`all_font_names()` 枚举 `font_system.db().faces()`，系统字体懒加载，`add_fonts` 先于此 → 设备侧字体不全不等于空；emoji 真根因是**设备只有彩色 emoji 面**，见 `glyph-fallback-fix.md` 第十节 |
| Zig 是否有 `aarch64-linux-ohos` target | 未做实验 | 决定 C1 还是 C1' |
| 0.3.11 对 37 处补丁的影响 | A1 未执行 | 见 §5 |

---

## 9. 复现入口

```bash
cd /Users/zhongyuan.li/Documents/github/herdr-ohos-project

export RUSTUP_TOOLCHAIN=nightly-2026-11-12            # 唯一可用组合
export OHOS_NDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony

./scripts/build-example-hap.sh                        # B1：上游 example 全流程
./scripts/build-probe-hap.sh --sets b4 --skip-native  # B4 证据
./scripts/build-probe-hap.sh --sets b2,b3 --skip-native  # B2+B3 证据（默认 --sets 是 b4；前缀 probe-*）

hdc shell hilog -b I -T herdr_probe                    # 默认丢 INFO
hdc shell hilog -G 16M                                 # 默认 512K 会溢出
```

上游 pristine 核对：`git -C ~/Documents/github/gpui-ohos status --porcelain` 为空（B1/B2/B3/B4 全程成立）。

---

## C1–C7 判定更新（2026-11-21，gate TASK-1.7 收口）

| 条件 | 状态 | 证据 |
| --- | --- | --- |
| C1 ghostty 的 `aarch64-*-ohos` zig 目标 | **已解** | `TASK-1.1.10`：zig 0.16 原生支持 `aarch64-linux-ohos`；产出 `libghostty-vt.a` 19,234,316 字节 / 205 个 `ghostty_*` 符号；代价 3 处 vendor 补丁 + zig std 1 行 + 三个环境变量 |
| C2 网格零漂移 | **已解** | `TASK-1.7.2`：路线 b（`with_cell_positions`），12 行 × 147 列 `max_dev=0.00`；不做则 CJK **−5.19 px/列** |
| C3 彩色 emoji / 图像有墨 | **已解** | `TASK-1.7.4`+`1.7.5`：图集 `Rgba8Unorm` + shader `.bgra`；像素比对 ≤3；VS15/16 生效（`☀` 单色 / `☀️` 彩色）；`🙂︎` 无单色字体属平台限制 |
| C4 按键不双投递 | **已解** | `TASK-1.7.6`：显式 `ImeMode`；Detached 下 `keydown=1 / commit=0` |
| C5 预编辑与真滚轮 | **部分**（判定为平台事实） | 设备 IME 不推送组合态、只提交（回调计数 `replace_and_mark_text_in_range`=0）；真滚轮档位数据已有，但 `uinput -s` 不产生 `ScrollEvent`，无法脚本化 |
| C6 gpui-pre 0.3.11 升级 | **已解** | `TASK-1.1.6`：六件套 0.3.11，37 处标记 30 重放 + 7 不适用 |
| C7 构建可复现 | **已解** | 535 passed / 0 failed / 3 ignored；`scripts/gpui-ohos-fixes.sh check` 强制 patch 在位 |

### 两处过期表述的更正

1. 本文末尾「上游 pristine 核对：`git status --porcelain` 为空」**已过期**。gpui-ohos 现在检出在 **`herdr/fixes`**（3 个提交：`29e51b8` 图集格式、`1525048` VS15/VS16、`fe040ae` IME 策略），`main` 仍为 pristine `324abb3`。构建前必须 `scripts/gpui-ohos-fixes.sh check`，否则会编译出"修复全部消失"的树。
2. B3 记录的「astral 段渲染成 □X，属错误字形替换」**部分错误**：`𝕏`（U+1D54F）本来就是正确字形（任务书里被我写成了 `𝕌`=U+1D54C）。真实缺陷有两个：无字体覆盖的码位显示 `.notdef` 方框（现改为空白），以及**一个无墨迹字形会让整行后续全部不画**（cosmic-text 为变体选择符额外产出 gid 3 → `raster_bounds` 返回 Err → 绘制循环 `?` 中断），已在 `1525048` 修复。
