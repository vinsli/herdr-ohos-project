# backlog/docs 索引

这里是 `TASK-1.1`（兼容性 spike）与 `TASK-1.7`（移植前置 gate）产出的全部证据与结论。
**后续任务（1.2–1.6）开工前先读本索引，再读表里点名的文档**；每个结论都写了「哪台设备、哪个 commit、怎么复跑」。

- 路线与总判断：[`device/spike-report.md`](device/spike-report.md)（go/no-go，C1–C7 条件与当前状态）
- 设备与环境：[`device/setup.md`](device/setup.md)（hdc、签名、SDK shim、锁屏/休眠行为）
- 平台能力边界：[`device/render-capability.md`](device/render-capability.md)（19 项渲染面三态表）
- 平台侧补丁：[`upstream/gpui-ohos-fixes.md`](upstream/gpui-ohos-fixes.md)（4 个补丁与构建前校验）

## 按「我要做什么」找文档

| 我要… | 读这个 | 一句话结论 |
| --- | --- | --- |
| 在真机上把 HAP 跑起来 | [`device/setup.md`](device/setup.md) | API 24 SDK + 真机 API 26 需 shim；签名要 `devecocli signature generate --force` 重签；无密码锁屏下 `aa start` 能自己越过熄屏 |
| 判断某个 UI 能力能不能用 | [`device/render-capability.md`](device/render-capability.md) | 11 可用 / 3 静默失败 / 0 崩溃 / 2 无 API / 2 未判定；静默失败共性 = gpui-pre 恒返回 `Ok(())` |
| 画图片、彩色 emoji、kitty 图形 | [`device/paint-image-fix.md`](device/paint-image-fix.md) | 根因是 `wgpu-hal` 把 `Bgra8Unorm` 用 `GL_BGRA` 上传且不查 `glGetError`；修法 = 图集改 `Rgba8Unorm` + shader 取 `.bgra`（patch 0001） |
| 排版、格子对齐、CJK 宽字符 | [`device/shaping-decision.md`](device/shaping-decision.md) | 路线 b：`shape_line` + `with_cell_positions` 逐格对齐，12/12 行 0 误差；不做则 CJK 累计 −374 px / 80 列 |
| 字形不显示 / 显示成方块 / VS15-16 | [`device/glyph-fallback-fix.md`](device/glyph-fallback-fix.md) | 变体选择符会产生无墨迹的第二 glyph，导致**整行后续不画**（patch 0002）；单色 emoji 需捆绑 Noto Emoji（patch 0004，§10） |
| 处理键盘、IME、候选框、焦点 | [`device/ime-fix.md`](device/ime-fix.md) | 显式 `ImeMode`；Attached 下系统只给提交文本、**没有 KeyDown**（patch 0003）；候选框要主动上报光标矩形 |
| 动手做 1.4（terminal view） | [`device/1.4-terminal-plan.md`](device/1.4-terminal-plan.md) | 产线唯一 shape 调用点 `terminal.rs:2063` 已接 `with_cell_positions`；1.4 = 搬运格子数学到 `src/text/cell_positions.rs` + 逐面真机取证 + 修「查找框在 Detached 下收不到字符」；彩色 emoji/预编辑列已知不可修 |
| 1.4.1 格子成形接入产线（cell_positions、colpos 诊断） | `backlog/docs/device/1.4.1-cell-positions.md` |
| 1.4.2 终端网格首帧与滚动（真机 181×67、无行缝、colerr=0） | `backlog/docs/device/1.4.2-grid-first-frame.md` |
| 1.4.26/27 指针输入（单击选词、拖动被滚轮打断） | `backlog/docs/device/1.4.26-27-pointer.md` | 两个缺陷都在平台层：鼠标按下被投递两遍（`Unknown` 触点被 gpui 合成第二次 MouseDown）⇒ 单击选词；滚轮让 ArkUI 报约 10 ms 的 `Some(false)` ⇒ gpui 取消按住 ⇒ 拖动被 `finish_selection(-1,-1)` 打断（patch 0010 / 0011） |
| 1.4.28 滚动方向（滚轮 vs 触控板） | [`device/1.4.28-scroll-direction.md`](device/1.4.28-scroll-direction.md) | 触控板不再二次翻转（ArkUI 已按系统「自然滚动」处理，`:1217/:1239`），滚轮用应用内默认 `WHEEL_SIGN_ON_DEVICE = -1.0`（平台无开关可读）；真机符号取证待做 |
| 1.4.22 设备上的机器管理 | [`device/1.4.22-machine-management.md`](device/1.4.22-machine-management.md) | mod 的 `hc machine ls/add/rm/rename` 在设备上改由内嵌 core 的 RPC 回答（沙箱禁止起进程），设置页与侧栏机器状态随之一并可用；`add-machine` 去掉对 `sh` 的依赖 |
| 1.4.25 查找框忠实还原多行输入 | `backlog/docs/device/1.4.25-find-multiline.md` | 粘贴两行被折成一行（单行输入折行）+ 多行 needle 搜不到（libghostty 扫的流用**裸 `\n`** 分行，不是 `\r\n`）；改成 `TextareaState` + needle 规范化 + 高度随行数（上限 4 行） |
| 1.4.32 内嵌 CJK 字体瘦身（subset） | `backlog/docs/device/1.4.32-cjk-font-size.md` | 完整 Noto Sans CJK 两面共 33.4 MB（HAP +33.7 MB）；改成 GB2312+JIS 一级+KS X 1001+假名+标点的子集后 9.28 MB，HAP ≈83.3 MB；生僻字回落平台字体（取舍与防回归用例已记录） |
| 处理滚轮 / 触摸板 / 点击注入 | [`device/input-matrix.md`](device/input-matrix.md) | 滚轮 `delta_kind=lines`（±3 行/档）、触摸板 `pixels`（均值 5.53 px）；`source` 恒为 `Pointer`；`uinput -M` 可注入点击、不能注入滚轮 |
| 从 Mac 交叉验证 | [`upstream/cross-platform-boundary.md`](upstream/cross-platform-boundary.md) | `gpui-pre-wgpu` 只被 Linux/Windows 编译，macOS 的绿是假安全；wgpu 30 的 `get_mapped_range` 已变可失败 |
| 升级 vendored `gpui-pre` | [`upstream/patch-replay.md`](upstream/patch-replay.md) + [`upstream/gpui-sync.md`](upstream/gpui-sync.md) | 0.3.11 已落地：37 处标记 → 30 重放 / 7 不适用，另有 ~1266 行无标记改动；七步重放流程与六个盲点 |
| 设备侧网络与 SSH | [`device/network-feasibility.md`](device/network-feasibility.md) | `russh 0.65.1 + ring` 可编（ring 走 armv8 汇编），HAP 需加 `ohos.permission.INTERNET`；DNS 只到编译级 |
| ghostty ZT / Zig 产物 | [`device/c1-ghostty-ohos.md`](device/c1-ghostty-ohos.md) | Zig 0.16 原生支持 `aarch64-linux-ohos`；`libghostty-vt.a` 19,234,316 B / 205 符号；需 3 处 vendor + std 1 行 + 环境变量 |
| 产品层黑盒看现象 | [`blackbox-1.1.md`](blackbox-1.1.md) | 探针有哪些功能、怎么操作、期望看到什么（F1–F14） |
| 自己复核 spike 结论 | [`selftest-1.1.md`](selftest-1.1.md) | A 设备侧 / B 主机侧 / C 文档核对 / D 本次不复核，逐条命令与期望值 |
| 维护手册（upstream 同步 + 补丁边界） | [`maintenance.md`](maintenance.md) | 15 个 vendored 目录、12 个补丁、三层边界、三种升级场景、验证清单、7 条平台限制 |
| 1.6 端到端验收汇总 | [`1.6-acceptance.md`](1.6-acceptance.md) | 七类能力逐条：判据 / 本轮结果 / 证据文件 |
| 1.6 恢复场景实测 | [`1.6-recovery.md`](1.6-recovery.md) | 断连 3 秒自愈、断网 12 秒状态出现、Ability 重建还原 |
| 自己黑盒验收 1.5 外壳 | [`blackbox-1.5.md`](blackbox-1.5.md) | A 机器 / B space / C tab / D 分屏 / E 面板 / F 侧栏 / G 窗口 / H 悬停 / I 性能，9 段约 45 分钟，每段有可判定的期望值与 10 条「已知不算缺陷」 |
| 自己黑盒验收 1.6 整体 | [`blackbox-1.6.md`](blackbox-1.6.md) | A 启动布局 / B 键盘中文 / C 鼠标触控板 / D 复制粘贴 / E resize / F 恢复场景 / G Windows 远端 / H 渲染字体 / I 收尾，9 段约 35 分钟；每段给期望值与通用取证三件套 |
| 1.6.4 Windows 远端怎么连的 | [`1.6.4-windows-remote.md`](1.6.4-windows-remote.md) | 设备经 Mac mini 的 `ssh -L 2222` 转发到 Tailscale 上的 PC；账号 `zhong`、设备钥匙、`known_hosts` 导入、`known_hosts` 整体覆盖的坑 |
| 1.6.5 黑盒 I 段查出的两处静默失败 | [`device/1.6.5-files-changes-and-sound.md`](device/1.6.5-files-changes-and-sound.md) | Files/Changes 面板在设备上 `Permission denied`（`hc exec` 改走 core 的 `machine.exec`）与声音永远不响（beta.5 无音频插件，界面改为明说） |
| 自己黑盒验收 1.4 终端 | [`blackbox-1.4.md`](blackbox-1.4.md) | A 启动布局 / B 渲染保真 / C 键盘 / D 中文 / E 粘贴查找 / F 鼠标手势 / G resize / H 滚动 / I 断线恢复 / J 置灰，10 段共约 50 分钟 |
| 看 1.2 的构建层进展 | [`device/1.2-s1-ghostty-zig.md`](device/1.2-s1-ghostty-zig.md) | `ghostty-sys` 已能为 `aarch64-linux-ohos` 出 `libghostty-vt.a`（19,241,574 B / 205 符号），含 zig std 与 vendor 两个幂等补丁脚本 |
| 查某个中间过程 | [`device/b2-notes.md`](device/b2-notes.md)、[`device/b3-notes.md`](device/b3-notes.md)、[`device/b4-notes.md`](device/b4-notes.md) | B2 窗口/脚本、B3 格子度量、B4 输入链路的原始记录 |
| 从 shell 驱动设备（滚动/点击/按键注入） | [`device/hdc-input-simulation.md`](device/hdc-input-simulation.md) | `uinput -M -m x y -s n`（1 刻度 = 2 行，真鼠标 3 行）；`uitest uiInput swipe` 可用；触控板 `-P` 是系统手势不是滚动 |
| 中文输入为什么必须跟随系统输入法 | [`device/1.4.23-ime-origin.md`](device/1.4.23-ime-origin.md) | 三层成因（平台模型 / ability 的 attach-detach 与 `onKeyPreIme` / gpui-ohos 的 `KeyboardInputDelivery::ArkUi`）+ 四跳计数实测 + 补丁 0009 + 代价与应急构建 |
| 设备上对话框/设置页打不进字 | [`device/1.4.20-text-input.md`](device/1.4.20-text-input.md) | 根因一行：gpui-ohos 的按键字符兜底插入只在 IME `Attached` 下跑，而设备是 `Detached`；补丁 0007 |
| 1.5 的 space/tab/pane/窗口交互怎么验的 | [`device/1.5-shell-interactions.md`](device/1.5-shell-interactions.md) | 五种交互全部数字取证（`[fit]`/`[cmd]`/`[focus]`/`[drag]` 临时日志 + Mac 侧 `stty size` + `hidumper` 矩形）；分隔条抓取带 6 逻辑 px 的坑；注入做不了的三件事 |
| 查 hover / 指针形状为什么不生效 | [`device/1.4.12-hover-recon.md`](device/1.4.12-hover-recon.md) | herdr 已订阅 `MouseMove`；可疑点是 gpui-ohos 的 ArkUI `onMouse` 分支不派发 |
| 1.5 那一夜交付了什么 | [`night-2026-11-23.md`](night-2026-11-23.md) | 11/17 子任务 Done、5 处待裁决（列数 ±2 / 侧栏 268 / 打字与拖拽注入做不到）、我自主改判的两处与理由 |
| 夜间任务交付了什么 | [`night-2026-11-22.md`](night-2026-11-22.md) | 计划表 + 已交付单元（含 commit）+ 自主决定与理由 |
| 看鸿蒙远端客户端的产品约束 | [`architecture/doc-1 …`](architecture/doc-1%20-%20HarmonyOS-手机与-PC-远端客户端多设备适配矩阵.md)、[`research/openharmony-core-port/doc-2 …`](research/openharmony-core-port/doc-2%20-%20鸿蒙-PC-本地-TUI-与-herdr-core-host-评估.md) | 手机 vs PC 适配矩阵；不交付本地 TUI，只做远端客户端 |

## 代码与脚本（结论的可执行部分）

| 路径 | 作用 |
| --- | --- |
| `probe/` | 真机探针（`com.herdr.probe`）：网格 / 能力页 / 成形矩阵 / 输入证据；`probe/fonts/` 存 JetBrains Mono + Noto Emoji（均 OFL，附许可证） |
| `probe/shaping/` | `herdr-shaping` 回归 crate（7 个测试，`cargo test --all-targets`） |
| `patches/gpui-ohos/` | 4 个平台补丁（0001 图集格式 / 0002 VS15-16 / 0003 IME / 0004 单色 emoji 链） |
| `scripts/build-probe-hap.sh` | 一条命令：`--sets cap,b2,b3,b4` 复跑全部证据；`--capability` 跑能力页 |
| `scripts/build-example-hap.sh` | 上游 example 的零改动冒烟（B1） |
| `scripts/gpui-ohos-fixes.sh` | `status/check/apply/export`；构建前 `check` 保证编译的是修好的树 |
| `scripts/check-paint-image-pixels.py` | 图片通路像素对账（四象限 + alpha + 透明洞） |

## 维护约定

1. **新结论优先写进上表已有的文档**（追加带日期的章节），不要另起一份平行文档；确实需要新文档时同时更新本索引。
2. 任何「已接受不修」的项都要写明**为什么不可修**（平台缺字体 / 合成器上限 / 驱动缺陷）与**复现命令**，否则下一轮会重新怀疑一遍。
3. 结论要带设备型号、`git rev-parse --short HEAD`、复跑命令；截图放 `backlog/docs/device/*.png|jpeg`。
4. 过期结论不要删，用「~~删除线~~ + 更正」保留痕迹（例如 `spike-report.md` 里 `astral` 的误读、`c1` 的 std 误判）。
| [`upstream/osc8-in-vt-formatter.md`](upstream/osc8-in-vt-formatter.md) | 上游建议：VT formatter 发 OSC 8（恢复 scrollback 丢链接的根因） |
| [`upstream/holder-exit-on-ohos.md`](upstream/holder-exit-on-ohos.md) | 上游建议：OHOS 上 holder 不要 process::exit（server.stop 崩溃根因） |
| 合并上游 0.1.18 / 0.1.22 的取舍与冒烟 | `upstream-merge-2026-11-25.md` |
| 上游合并怎么做到可持续（诊断 + 三步改造） | `backlog/docs/upstream-merge-design.md` |
