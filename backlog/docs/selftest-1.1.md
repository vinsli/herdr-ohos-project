# TASK-1.1 自测清单（编排者验收项，可逐条重跑）

前置：设备 `45N0225614000270` 在线；`export HDC=/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/toolchains/hdc`。
主机侧一律先：

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/zig-0.16.0:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-11-12
cd /Users/zhongyuan.li/Documents/github/herdr-app
```

`RUSTUP_TOOLCHAIN` 对 `/opt/homebrew/bin/cargo` 静默无效（brew 版），必须让 `$HOME/.cargo/bin` 优先，否则报 8 处 `E0658 cold_path` / `cfg_select`。

---

## A. 设备侧（约 10–15 分钟）

### A1 · 零改动 example 能起窗口 → 对应 1.1.1

```bash
cd /Users/zhongyuan.li/Documents/github/herdr-ohos-project
./scripts/build-example-hap.sh          # 构建 → SDK shim → 签名 → 安装 → 启动 → 截图
```

**通过**：末尾 `start ability successfully`；截图里窗口有标题 `Demo`、正文 `Hello, GPUI on OpenHarmony!`、`Frame source: XComponent`、`Native capabilities: ready`。

**注意**
- `--skip-native` 只是复用已编译的 `.so`；改了 Rust 代码别加。
- 缺 API 26 SDK 时脚本会用 `/tmp/ohos-sdk-shim` 重建 shim，**不需要手工干预**（函数 `build_shim_sdk()`，`scripts/build-example-hap.sh:120`）。
- 设备必须是**已解锁或未设密码**：`aa start` 报 `Error Code:10106102` 就是锁屏。

### A2 · 自建 probe 工程能起 → 对应 1.1.2

```bash
./scripts/build-probe-hap.sh --skip-native
$HDC shell aa start -a EntryAbility -b com.herdr.probe
```

**通过**：窗口出现，正文含 `herdr-ohos probe` / `B4 input probe`，底部有一行 `IME committed="…" marked=… calls=…`。

**注意**：probe 的点击/滚轮**只写 hilog、不改界面**，点它没反应是正常的；`calls`、`frame` 是每秒定时器在自增，跟输入无关。

### A3 · 固定格子渲染 → 对应 1.1.3

看窗口里的网格（不用跑命令，肉眼看 + 抽查日志）：

```bash
$HDC shell hilog -x | grep herdr_probe | grep -E "metrics:|grid .*layout_grid" | tail -3
```

**通过**
- 每列字符严格等宽对齐（80 列不错位）；`frac=0.0000`（每列恒 21 物理 px）
- `layout_grid` 那行 `max_pos_err_dev=0.0000`
- `REVERSE VIDEO` / `BOLD UNDERLINE` / 彩色块行都正确
- CJK 占 2 格不错列

**已知缺陷（不是回归）**：emoji 在网格里**是空白的**（`glyph_id=923 / fallback FontId(2)` 有字形有位置但不画，坏在 `gpui-ohos/src/ohos/text_system.rs:1118` 的彩色图集分支）。修法已写在 1.1.3 的结论里，属 1.4 必修项。

### A4 · 输入链路 → 对应 1.1.4 + 1.1.9

```bash
$HDC shell hilog -r          # 清缓冲（很重要，否则会读到几小时前的旧日志）
# ---- 动手做下面 5 件事 ----
# 1. 物理键盘：a、ctrl-a、shift-a、F1
# 2. 软键盘中文：键盘图标 → 切中文 → 敲 nihao → 选词
# 3. 点击网格 3 下
# 4. 鼠标滚轮：向上 3 档、向下 3 档
# 5. 触摸板双指滑一段；再拖窗口角改大小
# ---------------------------
$HDC shell hilog -x > /tmp/t.log
grep herdr_probe /tmp/t.log | grep -E "key event|click event|scroll event|reflow" | tail -30
```

**通过判据**

| 项 | 期望 |
| --- | --- |
| 键盘 | `key event key=a key_char=Some("a")`；`ctrl-a` 的 `key_char=None`；`shift-a` 给 `key_char=Some("A")`；`f1` 有独立 keystroke |
| IME 上屏 | 底部 band 的 `committed=` 增加中文；`marked=none` 从头到尾不变（**平台行为**，`replace_and_mark_text_in_range` 恒 0） |
| 点击 | `click event: count=… x=… y=… button=Left kind=mouse`，坐标是窗口内逻辑坐标 |
| 鼠标滚轮 | `delta_kind=lines dy=-3.00`（向上）/ `+3.00`（向下），每档自成 `Started→Moved→Ended` |
| 触摸板 | `delta_kind=pixels`，逐事件 4.66→7.40 递增后衰减到 0 |
| resize | `reflow: window_w=… cols=… rows=…`，行列数随窗口变化，`cell` 尺寸不变 |

**易错点**
- `event.source` **永远是 `Pointer`**（真鼠标与触摸板都一样），别指望用它区分；只有 `uitest` 注入的触摸才报 `Touch`。
- `hdc shell hilog -T herdr_probe` 这种 tag 过滤**会把正常日志一起滤掉**（实测返回 0 行），不要用。
- 别用后台流式录日志（`nohup … hilog -x > f &` 会被回收；macOS 也没有 `timeout`）。一律"清缓冲 → 动手 → 一次性 dump"。

---

## B. 主机侧（约 5 分钟，首次编译除外）

| # | 检查 | 命令 | 通过标准 |
| --- | --- | --- | --- |
| B1 | 分支与提交存在 | `git log --oneline -5` | 依次看到 `7d09a11` `b81d316` `ccfd78c` `138d5e0` `4e18326`，分支 `a1/gpui-pre-0.3.11` |
| B2 | 版本真的生效 | `cargo tree -p herdr-app -i gpui-pre --depth 0` | `gpui-pre v0.3.11 (…/vendor/gpui-pre)` |
| B3 | 钉住的版本声明 | `grep -n "=0.3.11" Cargo.toml` | 7 处（`:20 :21 :48 :49 :59 :62 :69`） |
| B4 | C2 依赖的关键补丁活着 | `grep -c with_cell_positions vendor/gpui-pre/src/text_system/line.rs`；`grep -n with_cell_positions src/terminal.rs` | 前者 ≥1；后者 3 处（`:2061` `:3722` `:3775`） |
| B5 | 没有静默失效的 patch | `cargo check -p herdr-app 2>&1 \| grep -c "was not used"` | `0` |
| B6 | 全套测试 | `cargo test --workspace --no-fail-fast` | `535 passed / 0 failed / 3 ignored`，EXIT=0 |
| B7 | taffy 行为钉住 | `cargo test --test taffy_flex_min_size` | 3 passed |
| B8 | 许可证哈希一致 | `cargo test --test notices` | pass（校验 `Cargo.lock` 哈希 + `THIRD-PARTY-NOTICES`） |
| B9 | Windows 边界 | `cargo check -p gpui-pre-windows --target x86_64-pc-windows-gnu` | 通过 |
| B10 | Linux 边界 | `cargo check -p gpui-pre-wgpu --target x86_64-unknown-linux-gnu` | **本机跑不全**：缺 `x86_64-linux-gnu-g++`，`pkg-config` 又拒绝交叉 → 只能看 A2 的日志（`backlog/docs/upstream/cross-platform-boundary.md`） |
| B11 | 工作区干净 | `git status --porcelain` | 空 |

**失败怎么读**
- B6 不是 535 → 有人动过 `vendor/`，先 `git status` + `git diff --stat vendor/`。
- B5 出现 `patch ... was not used` → 版本错位（就是 taffy 那次的形式），**不要放过**。
- B4 的 `with_cell_positions` 消失 → C2 的前提没了，1.4 的格子对齐要重做评估。

---

## C. 文档与结论核对（挑刺用，10 分钟）

| 文档 | 核对点 |
| --- | --- |
| `backlog/docs/upstream/gpui-sync.md` | §3 的七步重放能否照着做；worktree 那步必须 `--detach`、清理必须 `--force` |
| `backlog/docs/upstream/patch-replay.md` | 37 处标记重放 + **1266 行未标记改动**的分档是否站得住；`grep -rc "HERDR:" vendor/` 合计 129 行（taffy 已删） |
| `backlog/docs/device/spike-report.md` | C1–C7 每条是否都挂得上证据路径 |
| `backlog/docs/device/setup.md` | 从零装机（SDK shim、`READ_PASTEBOARD` ACL 重签）是否可复现 |
| `backlog/docs/device/c1-ghostty-ohos.md` | 照它重建能否再得 19,234,316 字节 `libghostty-vt.a` + `ARM aarch64` ELF |
| `backlog/docs/device/input-matrix.md` | 第 7 节（真机补测）与第 6 节 G1–G6 的结论是否自洽 |

---

## D. 这次不复核的（成本高，已有记录）

- **A1 的"从零 609 crate / 401 s"**：要在干净 worktree 重跑约 7 分钟（`git worktree add /tmp/x --detach`）。
- **B3 的 tearing 度量**：要重跑脚本 + 人工滑动并抓 55 帧快照。
- **A2 的 Linux 交叉编译**：本机环境缺交叉 g++/pkg-config 配置，未闭环。
