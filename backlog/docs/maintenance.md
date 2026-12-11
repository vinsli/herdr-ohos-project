# 维护手册：upstream 同步方式与 OHOS 补丁边界

给半年后的自己：换一台机器、升级 `gpui-pre` 或 `gpui-ohos` 之后，照这份文档把 15 个 vendored 目录和 12 个补丁重新对齐。

## 1. 四个仓库，各自能改什么

| 仓库 | 路径 | 能改吗 |
| --- | --- | --- |
| `herdr-app` | `~/Documents/github/herdr-app` | 能，产品代码；分支 `1.4/scroll`、`1.5/shell` 都在这里 |
| `gpui-ohos`（上游 clone） | `~/Documents/github/gpui-ohos` | **`main` 必须 pristine**；改动只在 `herdr/fixes` 分支上提交，然后导出补丁 |
| `herdr-ohos-project` | `~/Documents/github/herdr-ohos-project` | 能，放 `patches/gpui-ohos/`、`scripts/`、`backlog/` |
| `herdr-core-ohos` | `~/Documents/github/herdr-core-ohos` | **只读**。要改就先和上游提 issue（见 §7） |

`assets/ohos-e2e/` 也是只读（设备私钥，`ohos-e2e` feature 用它落凭据）。

## 2. 依赖面：15 个 vendored 目录

`herdr-app/vendor/` 下：

| 目录 | 为什么在本地 |
| --- | --- |
| `gpui-pre` `gpui-pre-wgpu` `gpui-pre-apple` `gpui-pre-macos` `gpui-pre-linux` `gpui-pre-windows` | 随上游升级到 `=0.3.14`；当前直接跟随 `upstream/master` 取用（0 个 OHOS 本地补丁） |
| `gpui-pre-platform` | 随 `0.3.14` 已自带 `not(target_env = "ohos")`，仅在 `current_platform` 补 3 行 `target_env = "ohos"` 分支 |
| `gpui-ohos` | 鸿蒙 platform backend；**13 个补丁**（含 0013 适配 `gpui-pre 0.3.14` 的 `path_tiles` 渲染与通知接口） |
| `gpui-kit` | herdr 自家 crate（77 处 `HERDR:` 标记），不受上游影响 |
| `ghostty` | libghostty（终端核心），`1.3/core-ohos-build` 里改过 zig 构建 |
| `quickjs-jit-sys` | 缺 `bindings/aarch64-unknown-linux-ohos.rs`，target 段加不了文件 |
| `quickjs-jit-runtime` | OHOS 无 `libgcc_s`/`__register_frame`，JIT 注册要空操作 |
| `cap-primitives` | OHOS 无 `openat2`，会 SIGSYS（`SYS_SECCOMP`）；vendored 里加一条 `Errno::NOSYS` 回退 |
| `zed-xim` `xim-ctext` | Linux XIM 输入法，`cfg(not(ohos))` 用 |

## 3. OHOS 补丁边界：三层，先看在哪一层再动手

### 3.1 第一层：`src/platform/ohos*.rs`（整文件 ohos-only）

- `src/platform/ohos.rs`：`IME_MODE`、`start_core()`（设 `HERDR_OHOS_ROOT` 与 `HOME`）、`open_link`、`set_ime_detached`、`PasteButton` 桥接
- `src/platform/ohos_lifecycle.rs`：内嵌 core 的 start/ready/reconnect 状态机、`Exit::{LockHeld,BindFailed,Ended}` 判别、`clear_stale_socket`
- `src/platform/ohos_hc.rs`：设备上嵌核心 Socket 连接、`terminal.put`/`machine.exec` 翻译、`run_hc`/`run_exec`（从 `src/hc.rs` 抽离）
- `src/platform/ohos_e2e.rs`：`--features ohos-e2e` 的探针（装 `.ssh`、`machine add`、读环境）；设备上 `kill_and_recover` 直接早退，因为 `server.stop` 会让进程 abort
- `src/window/touch_bar.rs`：移动端快捷键栏、`safe_area_insets`、`responsive_sidebar_plan` 与安全区视口包装（从 `src/window.rs` 抽离）

这些文件桌面根本不编译（或桌面测试独立运行），改它们不影响任何上游代码。

### 3.2 第二层：`cfg(ohos)` / `cfg(target_env = "ohos")` 门控

经可移植性重构后，`cfg(ohos)` 与桌面能力差异集中在 `src/platform/mod.rs`（`LOCAL_TERMINALS`、`LINK_MODIFIER_OPTIONAL`、`IME_HANDLES_TEXT_ON_ATTACH`、`USE_DEVICE_SCROLL_PROFILE`、`PLAIN_CTRL_V_PASTES`、`VIEWPORT_EXCLUDES_KEYBOARD`、`write_primary`/`read_primary`、`ime_detached`、`app_config_dir`、`run_blocked_command`）；业务热门文件只保留极薄的一行委托：

| 文件 | 门控形态 | 改了什么 |
| --- | --- | --- |
| `src/hc.rs` | 仅 4 处单行 `platform::ohos_hc` 委托 | 设备 `open_connection`/`put`/`exec`/`run_hc` 委托给 `src/platform/ohos_hc.rs` |
| `src/terminal.rs` | `platform::*` 能力常量/辅助 + `touch_bar` 钩子 | Attached 下的可打印键与 `commit_text` 去重、选区与滚动档案 |
| `src/mods.rs` | `platform::app_config_dir` / `log_paths_extra` / `run_blocked_command` | `pickFiles`、`capabilities()` 宿主函数 |
| `src/window.rs` | 2 行 `prepare_mobile_viewport` / `wrap_mobile_chrome` + 能力守卫 | 读 `platform::LOCAL_TERMINALS` 的「无本地终端」守卫 |

**判据**：新增代码如果读不到平台差异，就不该进这一层；要读平台差异就走 `src/platform/mod.rs` 里的常量或能力函数。

### 3.3 第三层：`vendor/gpui-ohos` 的 14 个补丁

| 编号 | 解决什么 |
| --- | --- |
| 0001 | 彩色/子像素图集用 `Rgba8Unorm`（否则图片与 emoji 全透明） |
| 0002 | 尊重 VS15/VS16（emoji 宽度） |
| 0003 | 显式 IME 模式 + 候选框跟随光标 |
| 0004 | 先找单色 emoji face |
| 0005 | 实现 `PlatformAtlas::remove_svg`（0.3.11 新 trait 方法） |
| 0006 | 粘贴手势当下读剪贴板（平台只给 2 秒窗口） |
| 0007 | Detached 时插入键入字符 |
| 0008 | `cjkface:` 诊断：报每个 CJK cluster 用的 face |
| 0009 | IME 声称 consumed 的 Ctrl/Alt/Super 组合仍派发 |
| 0010 | 丢掉鸿蒙为一次点击模拟出来的重复触摸 |
| 0011 | 滚轮连发时不要误判按键丢失 |
| 0012 | IME 未消费的键两边都插一次，去重靠 `IME_COMMIT_WINDOW` |
| 0013 | 适配 `gpui-pre 0.3.14`：`dismiss_system_notification` 签名与 `Scene::paths`（`PaintedPath` + `path_tiles` texel shader） |
| 0014 | API 26+ 保持 `consumeKeyEvents = false`（否则 `ImsaKit` 不回调 `SendEnterKey`，导致回车完全失效） |

**改这一层必须走五步，少一步就会让 vendor 与补丁集合脱节：**

```bash
# 1) 在 clone 的 herdr/fixes 上改并提交
cd ~/Documents/github/gpui-ohos && git checkout herdr/fixes && git commit -am "ohos: ..."

# 2) 导出补丁（脚本在项目仓库，不在 herdr-app）
cd ~/Documents/github/herdr-ohos-project && bash scripts/gpui-ohos-fixes.sh export
#    → patches/gpui-ohos/0013-...patch

# 3) 把改过的文件拷回 vendor
cp ~/Documents/github/gpui-ohos/src/ohos/<file>.rs \
   ~/Documents/github/herdr-app/vendor/gpui-ohos/src/ohos/<file>.rs

# 4) 门禁：项数 +1，且全绿
cd ~/Documents/github/herdr-app && bash scripts/check-vendored-gpui-ohos.sh
#    → 要把 usage / 末尾文案里的数字一起改（thirteen → fourteen）

# 5) 更新 vendor/gpui-ohos/VENDORED.md（HEAD sha、表格行、列表项）
```

## 4. 三种升级场景

### 4.1 升级 `gpui-pre`（0.3.11 → 之后）

1. 改 `Cargo.toml` 的 7 处 `=0.3.11`（`:20 :21 :48 :49 :59 :62 :69`）
2. `[patch.crates-io]` 指向新的 `vendor/gpui-pre*`
3. 重放 40 处 `HERDR:`（`grep -rn "HERDR:" vendor/gpui-pre*/src` 逐条对照）
4. 编译门禁（必须带 target，桌面 `cargo check` 通过不代表 ohos 通过）：
   ```bash
   . scripts/ohos-env.sh
   cargo check --locked --target aarch64-unknown-linux-ohos -p herdr-app
   ```
5. `cargo test --locked --workspace --no-fail-fast` 恢复到基线（当前 **583 passed / 0 failed / 3 ignored**）

### 4.2 升级 `gpui-ohos` 上游

1. clone 里 `git fetch origin && git checkout main && git pull`（`main` 保持 pristine）
2. `git checkout herdr/fixes && git rebase main`（12 个提交，冲突通常只在 `src/ohos/window.rs`）
3. `bash scripts/gpui-ohos-fixes.sh export` 重新导出 12 个补丁（序号会重排，正文应当不变）
4. `diff -r -x .git -x target -x VENDORED.md -x example ~/Documents/github/gpui-ohos/src vendor/gpui-ohos/src` **必须为空**
5. 门禁 + `VENDORED.md` 的 HEAD sha 一起更新

### 4.3 同步 `herdr-app` 上游业务代码

业务代码零改动，冲突面只在 §3.1 与 §3.2 两层。同步后先跑 §5 的清单，再上设备。

## 5. 一条一条的验证清单（照抄）

```bash
# 补丁门禁
cd ~/Documents/github/herdr-app && bash scripts/check-vendored-gpui-ohos.sh
#   → all 13 gpui-ohos fixes present in .../vendor/gpui-ohos
cd ~/Documents/github/herdr-ohos-project && bash scripts/gpui-ohos-fixes.sh check
#   → gpui-ohos-fixes: all 12 patch(es) present in 6d6162c (herdr/fixes)

# 编译（必须带 target）
cd ~/Documents/github/herdr-app && . scripts/ohos-env.sh
cargo check --locked --target aarch64-unknown-linux-ohos -p herdr-app

# 测试
cargo test --locked --workspace --no-fail-fast      # 583 / 0 / 3
bun test                                            # 169 pass / 0 fail / 1798 expects

# 装机 + 冒烟
bash scripts/build-herdr-hap.sh                     # build + install + start + 截图
```

## 6. 本次（2026-11-24 00:2x）从零走通的记录

```
$ bash scripts/check-vendored-gpui-ohos.sh
all 13 gpui-ohos fixes present in /Users/zhongyuan.li/Documents/github/herdr-app/vendor/gpui-ohos

$ bash scripts/gpui-ohos-fixes.sh check
gpui-ohos-fixes: all 12 patch(es) present in 6d6162c (herdr/fixes)

$ cargo test --locked --workspace --no-fail-fast
583 passed / 0 failed / 3 ignored

$ ls entry-default-signed.hap → 81,742,817 B
设备冷启动：onCreate 00:11:54.936 → NotifyAfterUIContentReady 00:11:55.051（115 ms）
```

## 7. 平台限制清单（写在产品行为里的，不是待修 bug）

1. **无 PTY**：`/dev/ptmx` 打不开 ⇒ 本地终端全部置灰，文案 `This computer starts no terminals here. Add a machine, then make the space on it.`
2. **无进程创建**：应用沙箱禁 `fork/exec` ⇒ 一切"跑个命令"都必须走 core RPC（`machine.exec`、`terminal.put`）
3. **文件选择器是唯一外部文件入口**：`hdc file send` 进不了沙箱（`.ssh` 是 `drwx------ 2020207`），只能把文件放进 `文档`，再由应用自己拷进 `~/.ssh`
4. **粘贴板 2 秒窗口**：平台只对"刚按过一次干净 Ctrl+V"的应用开放读窗口 ⇒ `ctrl-v` 在设备上改绑 `terminal.paste`，`Ctrl+Shift+V` 冷缓存时读不到
5. **IME 只有 Attached / Detached 两种模式**：没有"原始按键 + 组字并存"的模型 ⇒ 默认 Attached（跟随系统输入法），`--features ime-detached` 只作应急构建
6. **触摸板方向不受系统设置影响**：头文件说受，实测开/关读数一致 ⇒ 固定按"自然滚动"语义处理（`TOUCHPAD_SIGN_ON_DEVICE = -1.0`）
7. **`window().platform` 在设备上报 `"linux"`**：平台名映射没有 ohos 分支 ⇒ 一律用能力标志判断，不要判平台字符串

## 8. 已记录的上游问题（等移植完成后集中提）

| 目标仓库 | 文档 | 一句话 |
| --- | --- | --- |
| `ohos-rs/gpui-ohos` | `upstream/gpui-ohos-fixes.md` | `keyboard.rs` 对 `ime_consumed` 的粒度（补丁 0009）值得上游吸收 |
| libghostty / ghostty | `upstream/osc8-in-vt-formatter.md` | VT 格式不发 OSC 8（`formatter.zig:1483-1488` 明说只给 HTML），导致恢复的 scrollback 丢链接 |
| `herdr-core` | `upstream/holder-exit-on-ohos.md` | holder 在进程内 host 里调 `process::exit(0)`，被 appspawn 判为违规 → SIGABRT |

## 9. 上游合并演习与分叉台账（TASK-2）

- 生成物（`Cargo.lock`、`THIRD-PARTY-NOTICES`、`crates/herdr-core/schema/*.json`、`vendor/ghostty`）处理规则见 `~/Documents/github/herdr-app/AGENTS.md`（`Upstream merge & generated artifacts` 节）。
- 全量分叉清单与合并策略/验证判据见 `~/Documents/github/herdr-app/docs/divergence.md`。
- 合并前预演脚本：`~/Documents/github/herdr-app/scripts/upstream-merge-rehearsal.sh`（以及本仓库包装脚本 `scripts/upstream-merge-rehearsal.sh`）。
