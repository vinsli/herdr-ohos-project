---
id: TASK-1.2
title: 移植 herdr-app 的 OHOS platform 与 Ability/HAP 启动层
status: Done
assignee: []
created_date: '2026-11-19T03:38:00Z'
updated_date: '2026-11-21T03:28:00Z'
labels:
  - ohos
  - gpui
  - herdr-app
dependencies: []
parent_task_id: TASK-1
priority: high
type: task
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
在 herdr-app 增加 OHOS 平台层：平台入口分派、依赖/cfg 分叉、HAP 工程与 Ability 启动、字体与权限、平台补丁进入构建。桌面行为必须不变。

本任务不是探路：`TASK-1.1` 与 `TASK-1.7` 已在真机验证过图形栈、成形策略、IME 模式、网络后端与 Zig 产物，结论见 `backlog/docs/README.md` 索引。剩下的是按清单接线并把 herdr-app 真正跑起来。

关键约束：OHOS target 的 `rustc --print cfg` 是 `target_arch="aarch64"`、`target_os="linux"`、`target_env="ohos"`。**`target_os="linux"` 在鸿蒙上为真**，所以既有的 Linux 专有代码（50 处 `cfg(target_os = "linux")`，跨 12 个文件）会全部编译进来，必须按 `target_env` 排除，不能按 `target_os`。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 OHOS 平台层集中在 `src/platform/` 与 build 层；业务文件（model/terminal/command）不新增平台分支，Linux 专有路径改用 `target_env != "ohos"` 判定
- [x] #2 默认桌面构建与测试不退化（`cargo test --workspace --no-fail-fast` = 535 passed / 0 failed / 3 ignored），`cargo check --target aarch64-unknown-linux-ohos -p herdr-app` = 0 error（实测 2026-11-21）
- [x] #3 HAP 可安装并启动 herdr-app 原生窗口（真机截图 + `aa start` 日志），窗口内容为 herdr 自身 UI 而非静态文字
- [x] #4 平台补丁进入构建的方式已定并可复现（clone 侧 `scripts/gpui-ohos-fixes.sh check` = all 5 patch(es) present in 9030774；仓库侧 `scripts/check-vendored-gpui-ohos.sh` = all 6 fixes present —— 0005 是 S2/S3 才发现要的 trait 方法，原写的「4 个」已过期）
- [x] #5 字体：Noto Emoji 已进 `BUNDLED_FONTS`，`licenses/inventory.json` 与 `THIRD-PARTY-NOTICES` 同步（`cargo test --test notices` 绿）
- [x] #6 权限最小化：`module.json5` 只含必要权限（新增 INTERNET，去掉 READ_PASTEBOARD）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 实现步骤（2026-11-21 重写，按最小可验证单元切）

每一步都要有可复跑的证据；S1–S3 在主机侧可验，S4 之后必须真机。

### S0 基线（已完成 2026-11-21）
- 实际做法改为**不动 `ohos-port`**：`git checkout -b 1.2/ohos-platform a1/gpui-pre-0.3.11`（a1 领先 ohos-port 5 个提交、落后 0，内容等价且避免本地分支偏离 origin）。
- 分支 HEAD = `7d09a11`；回归基线沿用 a1 分支上已验证的 **535 passed / 0 failed / 3 ignored**。
- 顺带确认：`vendor/ghostty` 子模块**已初始化**（`291fd050b9e9c293c8adb6a140742649b7e42d3a`，`build.zig`/`src/main.zig` 均在），S1 不需要再 `submodule update`；zig 0.16.0 在 `~/.local/zig-0.16.0/zig`。

### S1 Zig / ghostty 前置（✅ 已完成 2026-11-21，编排者冷构建复核通过）

- 提交：`8cf181b`（build.rs 支持 OHOS）、`ac5db28`（zig std 与 vendor 补丁脚本化），分支 `1.2/ohos-platform`。
- 新增 `scripts/patch-zig-stdlib.sh` 与 `scripts/patch-vendor-ghostty-ohos.sh`，都支持 `--check`，后者还支持 `--revert`（还原后子模块 pristine）。
- 复核数据（我亲自跑）：`cargo clean -p ghostty-sys --target aarch64-unknown-linux-ohos` 后冷构建 **59.39s 成功**；产物 `target/aarch64-unknown-linux-ohos/debug/build/ghostty-sys/9e5a5ad6a9425fbf/out/zig-out/lib/libghostty-vt.a` = **19,241,574 B**、`llvm-nm -g | grep -c ' T ghostty_'` = **205**；host 构建仍成功（51.57s）。
- 遗留：vendor 补丁在**子模块工作树**里（`git status` 有 ` M vendor/ghostty`），不在提交里 → CI/新机器必须先跑脚本；`--check` 就是门禁。文档 `backlog/docs/device/1.2-s1-ghostty-zig.md`。
- 原始版本任务说明（供追溯）：必须先做，否则 `panic!`
> 更正：这不是「herdr-core 侧」，`ghostty-sys` 是 herdr-app 自己的 workspace member（`Cargo.toml:2` `members = ["crates/ghostty-sys"]`、`:19` 直接依赖），所以它的 Zig 目标必须由本任务解决。

- `crates/ghostty-sys/build.rs` 的 `zig_target()` 加 `aarch64-unknown-linux-ohos`（现状未知 target 直接 `panic!`）。
- `git submodule update --init vendor/ghostty`（当前空目录）；zig `std/c.zig` 的 `.ohos` 分支补丁脚本化（步骤见 `backlog/docs/device/c1-ghostty-ohos.md`）。
- 交付：`bash scripts/patch-zig-stdlib.sh`（幂等）+ build.rs 改动 + 一次成功构建的 `.a` 路径与字节数（参考值 19,234,316 B / 205 个 `ghostty_*` 符号）。
- 验证：`cargo build -p ghostty-sys --target aarch64-unknown-linux-ohos` 产出 `libghostty-vt.a`。

### S2+S3 依赖与 cfg 分叉（✅ 已完成 2026-11-21，合并执行）

提交：`65b275f`（ohos target 依赖 + 三份 vendored crate）、`84e4985`（50 处 cfg 分派）、`0b45dec`（入口分派 + cdylib 导出）、`0ea70af`（notices 重生成）、`331bad4`（`scripts/ohos-env.sh` + vendor 出处对齐）。

**我复核的数字**：`cargo check --target aarch64-unknown-linux-ohos -p herdr-app` = 0 error（本仓库源码仅 2 条 `ScrollWheelEvent`/`on_scroll_wheel` 弃用告警，是 0.3.11 改名所致，非回归）；桌面 `cargo test --workspace --no-fail-fast` = **535 passed / 0 failed / 3 ignored**（与改动前同一组）；OHOS target 下 `x11` = nothing to print、`wayland` = 不存在该包；`scripts/check-vendored-gpui-ohos.sh` = all 6 fixes present。

**额外 vendored 的两份**（worker 论证，我接受）：`vendor/gpui-pre-platform`（`current_platform(headless)` 是 `cfg_select!`，**函数体编译不过**，target-specific 依赖表达不了；`gpui-shell`/`gpui-base` 对它是硬依赖）、`vendor/quickjs-jit-sys`（缺 `src/bindings/aarch64-unknown-linux-ohos.rs`，绑定是包内 `include!`，target 段加不了文件；替代路 `features=["bindgen"]` 需构建机装 libclang，未选）。两者都应提上游 PR，合并后删除本地副本。

**第 5 个平台修复**：`PlatformAtlas::remove_svg`（gpui-pre 0.3.11 加的 trait 方法，OHOS atlas 没实现 → `E0046`）。已补到 clone 的 `herdr/fixes`（commit `9030774`）并导出 `patches/gpui-ohos/0005-*.patch`；`git archive herdr/fixes` 与 `vendor/gpui-ohos` 现在**逐字节一致**（`diff -r -x VENDORED.md` 空）。这条同时解掉了「vendor 与 patch 集合脱节」的隐患。

**环境坑（已固化）**：`quickjs-jit-sys`/`freetype-sys` 用 `cc`，缺 `CC_/CXX_/AR_/LINKER_aarch64_unknown_linux_ohos` 会退回 host 工具链并报 `'stdlib.h' file not found`（且可能只表现为 build-script warning）；`napi-build-ohos` 缺 `OHOS_NDK_HOME` 直接 panic。现在统一 `. scripts/ohos-env.sh`。

原始步骤说明：

**50 处 `cfg(target_os = "linux")` 的处置语义（编排者已逐处判读，worker 按表执行）**

| 规则 | 位置 | 理由 |
| --- | --- | --- |
| OHOS 像 Linux：`any(target_os="linux", ohos)` | `place.rs:65`、`process_cwd.rs:3` | 合成器决定窗口位置，不能自己 place；`/proc/<pid>/cwd` 读失败自然 `.ok()` 为 `None` |
| OHOS 不走 Linux：`all(target_os="linux", not(ohos))` | `vt.rs:426`、`terminal.rs:574/:839/:2589`（primary selection）、`settings.rs:798`（gsettings）、`files.rs:159/:229/:292/:304/:391`（inotify） | 鸿蒙没有 primary selection、没有 GNOME gsettings、inotify 走通用分支更稳 |
| 纯测试门：同上 | `keys.rs:350`、`links.rs:587`、`vt.rs:2463/:2890/:2914`、`window.rs:5722/5810/5903/5970/6050/6074/6147`、`sprites.rs:372/441`、`files.rs:698/720/873/888/900/923`、`terminal.rs:3155/3689/3733/3848/4093/4097/4101/4114`、`mods.rs:1647/1688`、`programs.rs:478`、`process_cwd.rs:36` | 断言的是 Linux 行为（primary、inotify、`/var/tmp`、evdev），OHOS 上不该编也不该跑 |

原始步骤说明：
- `Cargo.toml` 增加 `[target.'cfg(target_env = "ohos")'.dependencies]` 的 `gpui-ohos = { path = "vendor/gpui-ohos" }`（路径见 S6 决定）。
- `gpui_platform = { …, features = ["font-kit", "x11", "wayland", …] }`（`Cargo.toml:21`）在 OHOS 上必须去掉 `x11`/`wayland`，否则会去编 X11/Wayland 栈。
- `build.rs` 加别名与检查：`println!("cargo::rustc-check-cfg=cfg(ohos)")` + `println!("cargo::rustc-cfg=ohos")`（当 `CARGO_CFG_TARGET_ENV == "ohos"`）。
- 把 50 处 `cfg(target_os = "linux")` 逐处改为 `cfg(all(target_os = "linux", not(target_env = "ohos")))`；`src/process_cwd.rs`、`src/files.rs`、`src/links.rs` 这类读 `/proc` 的路径要明确「OHOS 上返回什么」，不能只是排除。
- 验证：`cargo check --target aarch64-unknown-linux-ohos -p herdr-app` 通过；`cargo check`（桌面）不退化；`rg -c 'target_os = "linux"' src` 的新增处都为 `all(..., not(target_env = "ohos"))`。

### S3 平台入口（1 天）
- 新增 `src/platform/mod.rs`：`pub fn application() -> Application`（桌面返回既有 `gpui_platform::application()`；OHOS 返回 `Application::with_platform(gpui_ohos::current_platform(inner, false))`）。
- **`run` vs `run_embedded`**：OHOS 的窗口生命周期由 ArkTS Ability 驱动，探针的做法是 `Application::with_platform(platform).run_embedded(cx)`（`probe/src/lib.rs:2727-2729`），而 herdr-app 现在是 `.run(...)`（`src/main.rs:184`）。入口函数需要能同时表达两种驱动方式，别把 `run_embedded` 硬塞进桌面路径。
- `PlatformOptions { ime_mode: ImeMode::Detached }` 必须在创建平台时传入（终端默认拿原始键；`Attached` 下系统只给提交文本、没有 KeyDown）。
- 验证：桌面 `cargo test --workspace` 不退化；OHOS 端日志出现 `window created` 与 `ime mode: Detached`。

### S4 HAP 工程与 Ability（2–3 天）
- 从 `probe/ohos/` 复制为 `herdr-app/ohos/`（已验证可编译的结构：`entry/src/main/ets/entryability/EntryAbility.ets`、`build-profile.template.json5`、`hvigor/hvigor-config.json5`），改 `bundleName`（建议 `com.herdr.app`）、应用名、图标、版本号。
- `module.json5` 权限集：加 `ohos.permission.INTERNET`，**去掉** `ohos.permission.READ_PASTEBOARD`（它在 API 24 上会触发 ACL，导致 `install failed due to grant request permissions failed`）。
- Ability 加载 `libherdr_app.so`；`scripts/build-herdr-hap.sh` 照 probe 脚本走「SDK shim → ohrs build → 签名 → 安装 → 启动 → 截图」，并复用 `restart_app()`（`open_window` 类操作会抢输入焦点）。
- 验证：`aa start` 成功、进程存活、截图能看到 herdr 自身 UI。

### S5 字体与许可（0.5 天，改动很小）
> 更正：herdr-app **已有**完整字体打包机制，不需要新 API。

现状（已核实）：
- `src/settings.rs:885` `BUNDLED_FONTS` 已含 `Geist.ttf`、`GeistMono-Variable.ttf`、`JetBrainsMono-Variable.ttf`、`SymbolsNerdFont-Regular.ttf`，由 `src/main.rs` 的 `cx.text_system().add_fonts(fonts)` 加载。
- `assets/fonts/` 已有 `OFL-JetBrainsMono.txt`（4399 B）与 `OFL.txt`（4382 B）。
- `licenses/inventory.json` 已有组件条目 `{"name": "JetBrains Mono fonts", "source": "https://github.com/JetBrains/JetBrainsMono", "files": ["assets/fonts/OFL-JetBrainsMono.txt"]}`（`components[15]`）——**新条目照这个形状写**。

要做：
1. 复制 `probe/fonts/NotoEmoji.ttf`（885,544 B）与 `probe/fonts/OFL-NotoEmoji.txt`（4330 B）到 `assets/fonts/`。
2. `BUNDLED_FONTS` 加 `include_bytes!("../assets/fonts/NotoEmoji.ttf")`。
3. `licenses/inventory.json` 加 `{"name": "Noto Emoji font", "source": "https://github.com/googlefonts/noto-emoji", "files": ["assets/fonts/OFL-NotoEmoji.txt"]}`。
4. `bun scripts/notices.ts` 重生成 `THIRD-PARTY-NOTICES`（机器无 `just`）。
5. 真机确认 `all_font_names` 里出现 `Noto Emoji`，且 `🙂︎`（VS15）渲染为单色轮廓。
- 验证：`cargo test --test notices` 绿；`grep -c "Noto Emoji" THIRD-PARTY-NOTICES` ≥1。

### S6 平台补丁进入构建（✅ 已完成 2026-11-21）

- 决定并落地 **(a) vendor 化**：`git archive herdr/fixes` 导进 `herdr-app/vendor/gpui-ohos`（106 文件 / 1.6 MB，无 `.git`/`target`），`Cargo.toml:3` 的 `exclude` 已登记。
- 提交 `13dc944`；`vendor/gpui-ohos/VENDORED.md` 记录上游 `main` 基线 `324abb3`、`herdr/fixes` HEAD `3ad2df0`、四个修复与 `patches/gpui-ohos/000N` 的对应表、更新流程。
- 新门禁 `scripts/check-vendored-gpui-ohos.sh`（支持 `--path`）：我复核 —— vendor 上 `all 5 gpui-ohos fixes present`；对未打补丁的 `main` 导出**报 6 条 `[MISSING]` 并 exit 1**（证明不是永远绿）。
- 原始决策说明（保留）：推荐 (a) `vendor/gpui-ohos`（与 `vendor/gpui-pre` 同策略），备选 (b) 外部 clone + CI `apply`。
- 定下并落地：推荐 (a) `vendor/gpui-ohos`（与 `vendor/gpui-pre` 同策略，clone 到 `vendor/`，4 个补丁作为 commit 存在），备选 (b) 外部 clone + CI `apply`。
- `scripts/build-herdr-hap.sh` 开头调用 `scripts/gpui-ohos-fixes.sh check`（它已修掉 format-patch 折行导致的假 `[MISSING]`）。
- 验证：故意把 clone 切回未打补丁状态时脚本必须失败；`status` 输出 `all 4 patch(es) present`。

### S7 真机验收（1 天）
- 冒烟四项：窗口起来、等宽字体生效（`cell_w_dev=17.0` 量级）、IME Detached 下原始键直达（`key event … keydown=1 commit=0`）、滚轮 `delta_kind=lines` 与触摸板 `pixels` 都能到。
- 证据落 `backlog/docs/device/1.2-*.jpeg` 与 `1.2-*.log`；取证用 `hdc shell hilog -r` → 操作 → `hilog -x` dump（不要后台流式录）。

### S8 桌面回归（0.5 天）
- `cargo test --workspace --no-fail-fast` = 535/0/3；`cargo check -p gpui-pre-windows --target x86_64-pc-windows-gnu`；`git status --porcelain` 干净。

## 已知事实（照做，不要再验）

**版本与补丁**
- `gpui-pre` 六件套 = `0.3.11`，`vendor/` 已重放（30/37 处标记保留）。
- gpui-ohos 有 **4 个**必须应用的补丁（此前写的「3 个」已过期）：`0001` 图集 `Rgba8Unorm` + `fs_poly_sprite` 取 `.bgra`；`0002` VS15/VS16 + 无墨迹不中断行；`0003` 显式 `ImeMode` + 候选框跟随光标；`0004` fallback 链最前插 `"Noto Emoji"`（单色 emoji 必需）。
- 工具链：`RUSTUP_TOOLCHAIN=nightly-2026-11-12`、`ohrs 1.5.0`、zig 0.16 在 `~/.local/zig-0.16.0`；`/opt/homebrew/bin/cargo` **会静默忽略** `RUSTUP_TOOLCHAIN`（用 `~/.cargo/bin/cargo`）。

**渲染**
- 网格走 `with_cell_positions`（路线 b）；不做则 CJK 累计 −374 px / 80 列。
- 图像/彩色 emoji/kitty 图形依赖 0001；SVG 不显示先查 `text_color`（`gpui-pre` 的 `paint_svg` 不调用）。
- 无离屏层、无混合模式，只有组级 opacity；`popover` 未判定，先别排期。满屏约 **147×35**（37 行需 911.7 逻辑高，合成器上限约 896）。

**输入**
- 终端默认 `Detached`；`Attached` 下 HarmonyOS 只给提交文本、无 KeyDown。
- 滚轮 `delta_kind=lines`（一档 ±3 行），触摸板 `pixels`（均值 5.53 px/事件）→ 必须累加取整；`source` 恒为 `Pointer`，无法区分二者。

**网络**
- `russh 0.65.1 + ring` 对 OHOS 可编（ring 走 armv8 汇编）；`aws-lc-sys` 缺 cmake 不可用。

**字体**
- 中文只能走系统 `HarmonyOS_Sans_SC`（设备无 PingFang SC）；等宽系统面是 `NotoSansMono[wdth,wght].ttf`；设备**只有彩色 emoji 面**，故 `🙂︎` 必须靠捆绑 Noto Emoji + 0004。

## 相对上一版的更正（2026-11-21）

1. 「ghostty 是 herdr-core 侧前置」→ 错：`ghostty-sys` 是 herdr-app 的 workspace member，本任务必须自己解决。
2. 「3 个补丁」→ 4 个（新增 0004 单色 emoji 链）。
3. 「字体加载方式二选一（`load_fonts`/`add_fonts`）」→ 过度设计：`BUNDLED_FONTS` + `add_fonts` 已存在，只需加条目。
4. 新增两条此前完全没提的硬约束：**(a)** OHOS 上 `target_os="linux"` 为真 → 50 处 Linux 专有代码会误编进来；**(b)** OHOS 用 `run_embedded` 而非 `run`，平台入口必须能表达两种驱动方式。
5. AC 从 4 条泛化描述改成 6 条可判定项（补丁可复现、字体与许可、权限最小化、桌面回归数字）。

## 参考文档（开工先读，索引见 `backlog/docs/README.md`）

- 环境/签名/设备行为：`backlog/docs/device/setup.md`
- 平台补丁与构建前校验：`backlog/docs/upstream/gpui-ohos-fixes.md`
- 渲染能力边界：`backlog/docs/device/render-capability.md`
- 字体（含本次定下的打包决定）：`backlog/docs/device/glyph-fallback-fix.md` 第十节
- IME 策略：`backlog/docs/device/ime-fix.md`
- Zig/ghostty 产物（本任务编译会直接用）：`backlog/docs/device/c1-ghostty-ohos.md`
- 总判断与 C1–C7 现状：`backlog/docs/device/spike-report.md`


### 收口（2026-11-21，编排者复核）

六条 AC 全部满足，逐条证据：

1. **AC1**：平台层收敛在 `src/platform/mod.rs`（28 行）+ `src/platform/ohos.rs`（47 行）；业务文件的平台判定一律写成 `all(target_os = "linux", not(ohos))`（`files.rs` 12 处、`keys.rs`/`links.rs`/`mods.rs`/`place.rs`/`process_cwd.rs`/`programs.rs`/`settings.rs` 各 1–2 处），没有新增业务分支。
2. **AC2**：桌面 `cargo test --workspace --no-fail-fast` = **535 passed / 0 failed / 3 ignored**（S5 之后我重跑确认）；`cargo check --target aarch64-unknown-linux-ohos -p herdr-app` = **0 error**（源码侧只剩 2 条 `ScrollWheelEvent`/`on_scroll_wheel` 弃用告警，属 0.3.11 改名，非回归）。
3. **AC3**：HAP `ohos/entry/build/default/outputs/default/entry-default-signed.hap` = 66,910,542 B；`install bundle successfully` + `start ability successfully` + 进程存活；截图 `backlog/docs/device/1.2-s4-window.jpeg` 我亲自看过——标题栏 `Herdr`，窗口内是 herdr 自己的首启面板（Herdr 图标 + 「Herdr needs herdr-core」+ 两个按钮 + curl 安装命令），圆角/字体/图标都是 gpui 画的，后面是 probe 旧窗口与桌面。
4. **AC4**：`scripts/gpui-ohos-fixes.sh check` → `all 5 patch(es) present in 9030774 (herdr/fixes)`；`scripts/check-vendored-gpui-ohos.sh` → `all 6 gpui-ohos fixes present`；`git archive herdr/fixes` 与 `vendor/gpui-ohos` 逐字节一致。
5. **AC5**：`src/settings.rs:898` `pub const EMOJI_FONT_FILE: &[u8] = include_bytes!("../assets/fonts/NotoEmoji.ttf")` 进 `BUNDLED_FONTS`；`licenses/inventory.json:176` 登记 `assets/fonts/OFL-NotoEmoji.txt`；`THIRD-PARTY-NOTICES` 重生成；`tests/notices.rs` 2 passed。
6. **AC6**：`ohos/entry/src/main/module.json5:53` 只有 `ohos.permission.INTERNET`（注释写明 `READ_PASTEBOARD` 是被故意去掉的 user_grant 权限）。

**S7「真机冒烟四项」的实际边界（重要，留给 1.3）**：窗口、点击到达 gpui 层、无崩溃、无 panic 已验证——我用 `uinput -M -g 1343 1256 …` 点首启面板的按钮，hilog 里有 `Click try accept XComponent` / `CLK RACC, T: XComponent` / `Consumed id:29509`，说明鼠标事件确实进到 XComponent；但按钮本身在设备上是空操作（`Install it for me` 要 spawn 安装器，设备不允许 fork/exec）。

因此「等宽字体 cell_w_dev≈17 / IME Detached 原始键 / 滚轮 lines vs pixels」**三项无法在 1.2 观测**：app 停在首启面板，没有终端视图，也没有输入控件。这不是缺陷而是路径问题——herdr-app 连 core 的唯一通路是 spawn `hc connect`（`src/hc.rs:325-332`），设备上没有 spawn，所以必须走 1.3 的远端会话，届时才有终端可测。这三个数字在探针里已经量过（`1.1.3`/`1.1.9`），不缺证据。

<!-- SECTION:NOTES:END -->

## Spec

<!-- SECTION:SPEC:BEGIN -->
OHOS platform/backend 代码集中在独立模块，HAP 只承担启动、资源、权限和打包。
<!-- SECTION:SPEC:END -->
