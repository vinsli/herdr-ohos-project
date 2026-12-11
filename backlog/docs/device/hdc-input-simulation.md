# hdc 模拟用户输入（实测速查）

设备：`45N0225614000270`（2in1，API 26，DPR 1.8，屏幕 3296×2472 物理像素）
hdc：`/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/toolchains/hdc`
被验证的应用：`com.herdr.app`（herdr 鸿蒙版），终端 pane 里跑远端 zsh（`seq 1 300` 做刻度尺）
验证时间：2026-11-21 23:5x–2026-11-22 00:0x

结论先行：**滚动可以完全自动化**——鼠标滚轮用 `uinput -M -m <x> <y> -s <刻度>`（必须和 `-m` 同一条命令），触摸滑动用 `uitest uiInput swipe`。触控板那套 `-P` 选项在本设备上要么只服务图片缩放，要么被系统手势吃掉，**不能**用于应用内滚动。

## 1. 文档来源

- 官方仓库原文：`https://gitee.com/openharmony/docs/blob/master/zh-cn/application-dev/dfx/uinput.md`
  （本次改从 GitHub 镜像取到全文：`https://raw.githubusercontent.com/openharmony/docs/master/zh-cn/application-dev/dfx/uinput.md`，24,498 B）
- 设备自带 usage：`hdc shell "uinput"`（**不要用 `uinput -h`，它报 `unrecognized option: h`**）、`hdc shell "uitest uiInput help"`。
- 本文所有命令都在本机 + 本设备上复跑过，像素/行号证据见 `hdc-wheel-injection.png` 与 `hdc-wheel-*.jpeg`。

## 2. 鼠标：`uinput -M`（本机实测可用）

| 目的 | 命令 | 实测结果 |
| --- | --- | --- |
| 移动 | `uinput -M -m <dx> <dy>` | 光标移到屏幕相对坐标（以屏幕左上角为原点） |
| **滚轮** | `uinput -M -m <x> <y> -s <n>` | ✅ **可用**，见 §3 |
| 按住拖动（也是点击） | `uinput -M -g <x1> <y1> <x2> <y2> [总时长ms]` | ✅ 起点=终点即单击；probe 收到 `click event: … button=Left kind=mouse` |
| 单击 | `uinput -M -c <button>` | 产出 `click N`，**对 gpui 终端窗口无效**（button 4/5 亦无效） |
| 按下 / 抬起 | `uinput -M -d <button>` / `-u <button>` | 0 左、1 右、2 中 |
| 双击 | `uinput -M -b <x> <y> <id> [按压ms] [间隔ms]` | 未测 |

要点：

1. **`-s` 必须与 `-m` 写在同一条命令里**（官方文档：「需与鼠标移动事件搭配使用」）。单独 `uinput -M -s 45` 返回 `scroll wheel 45` 但**什么也不会发生**——我照着字面单独调用过 `-s 1 / -s 3 / -s 120`，三次都零事件，误判了很久。
2. 刻度单位：`一个刻度是 15`，正数=向后滚（内容往更新处/屏幕下方走），负数=向前滚。
3. `uinput -M -q` 在无物理 HID 鼠标的设备上返回 `Mouse is invisible`，属正常。
4. 鼠标注入**会**让窗口获得焦点（probe 里 `click` 计数递增），因此「先 `-M -g` 单击一下再注入按键」是可靠的前置动作。

## 3. 滚轮刻度的实测标定（重要）

命令与结果（终端回滚区里 `seq 1 300` 的行号当刻度尺，`hdc-wheel-injection.png` 四格依次是 `h0..h3`）：

| 步骤 | 命令 | 顶部可见行号 | 位移 |
| --- | --- | --- | --- |
| 基准（贴底） | — | 251 | — |
| 3 刻度 | `uinput -M -m 2200 900 -s 45` | 257 | **+6 行** |
| 再 3 刻度 | 同上 | 263 | **+6 行** |
| 反向 3 刻度 | `uinput -M -m 2200 900 -s -45` | 257 | **−6 行**（完全对称） |
| 单刻度 | `uinput -M -m 2200 900 -s 15` | +2 行 | **2 行/刻度，线性** |

⇒ **注入的滚轮一「刻度」= 2 行**，而用户在真实鼠标上量到的是**一档 3 行**。所以：

- 拿注入做**功能**验证（能不能滚、往哪滚、滚动时帧耗时、缓存命中）→ 可以，完全够用；
- 拿注入做**「真滚轮一档是否恰好 3 行」这类验收** → **不行**，那一条仍必须真人手感（`TASK-1.4.7` 保留的原因）。

## 4. 触摸与触控板：哪些能用

| 目的 | 命令 | 实测结果 |
| --- | --- | --- |
| **单指滑动（可滚动终端）** | `uitest uiInput swipe <x1> <y1> <x2> <y2> [velocity]` | ✅ pane 内 `swipe 2100 1400 2100 900 800`（上滑 400 px）→ 视图**回到更新的内容 14 行**（行号 167→153）。方向跟手指，与「自然滚动」一致 |
| 拖动 | `uitest uiInput drag <x1> <y1> <x2> <y2> [velocity]` | 可用于窗口拖动、选区拖动 |
| 甩动 | `uitest uiInput dircFling <0-3> [velocity] [stepLength]` | ⚠️ 它按整屏手势下发：从桌面区域起手会**把焦点从应用抢走**（窗口焦点框消失、后续注入全部无效）。判读像素差异时会被误当成「滚动了」 |
| 触摸（底层） | `uinput -T -d/-u/-m/-c/-g` | `-m` 需要 `[-k keep time] [smooth time]` 两个时间参数，缺了报 `invalid keep times` |
| 触控板捏合 | `uinput -P -p <dx> <dy> <百分比>` | ❌ 只服务图片缩放（文档原文：确保桌面上有一张图片），无法当滚动用 |
| 触控板滑动 | `uinput -P -s <x1> <y1> <x2> <y2>` | ❌ **是系统三指手势**：本设备上直接把 herdr 窗口最小化/显示桌面（证据 `hdc-touchpad-gesture.jpeg`），不能用于应用内滚动 |
| 触控板旋转 | `uinput -P -r` | 文档明示「当前执行无效果」 |

## 5. 键盘：`uitest uiInput keyEvent`（本工程常用码表）

```
hdc shell "uitest uiInput keyEvent 2072 2019"   # Ctrl+C
hdc shell "uitest uiInput keyEvent 2072 2028"   # Ctrl+L
hdc shell "uitest uiInput keyEvent 2072 2038"   # Ctrl+V
hdc shell "uitest uiInput keyEvent 2054"        # Enter
hdc shell "uitest uiInput keyEvent 2017"        # a
hdc shell "uitest uiInput text 'seq 1 300'"     # 往当前焦点处打字（比逐键注入快）
```

`uitest uiInput text <text>` 与 `inputText <x> <y> <text>` 都比逐键 `keyEvent` 快得多，做「先铺满输出」这类准备动作时首选。

**但带点的地址/URL 不要用它们**（2026-11-26 实测，gpui 文本框）：

| 方式 | `.` 是否落进输入框 | 说明 |
| --- | --- | --- |
| `uitest uiInput text 'zhongyuan.li@10.126.126.3'` | ❌ 静默丢掉所有点 | 结果 `zhongyuanli@101261261`，不报错 |
| `uitest uiInput inputText <x> <y> '…'` | ❌ 对 gpui 文本框无效 | 文字没进去 |
| `uitest uiInput keyEvent 2044`（PERIOD） | ⚠️ 时灵时不灵 | 单发偶尔能出一个 `.`，紧跟 `text` 时又被吃掉 |
| `hdc shell "uinput -K -t 'zhongyuan.li@10.126.126.3'"` | ✅ | **首选**：整串一次性注入，点、`@`、`:` 全部保留 |

配套：`uitest uiInput keyEvent 2072 2017` = Ctrl+A，`uitest uiInput keyEvent 2055` = DEL（清空输入框）；两者配合 `uinput -K -t` 可以重写任意字段。

锁屏（无密码）直接 `uitest uiInput keyEvent 2054`（Enter）即可解锁。

## 6. 截图与取证

```bash
hdc shell "snapshot_display -f /data/local/tmp/s.jpeg"   # 3296x2472
hdc file recv /data/local/tmp/s.jpeg /tmp/s.jpeg
hdc shell "hilog -r"        # 清空
hdc shell "hilog -x" > /tmp/dump.log   # 一次性 dump（不要后台流式录，进程会被回收/只回放缓冲）
```

判读建议：**别靠肉眼，也别写死裁图坐标**。两步走：
1. 先对**整窗**算一次 `diff > 8` 的像素数与 bbox（`numpy` + `PIL.ImageChops`）。bbox 只覆盖顶栏/pane 头 → 是焦点框或重绘，不是滚动；bbox 覆盖终端文字区 → 再看幅度。
2. 要判方向时再裁一个**当次截图算出来的**窄条（本次实测行号列在 `x 536..1010`，但窗口位置/大小一变就完全失效），或用 `f3-column-alignment.png` 的方法现量格宽。

⚠️ **踩过的坑（2026-11-22 凌晨两次误判）**：`1.4.11` 的 worker 和我本人都用写死的 `x 1710..1900, y 260..1500` 裁剪，而当时的窗口内容列已经移到 `x 536..1010`，于是「滚轮注入无效」「swipe 也没反应」两个结论**都是假的**——换成整窗 diff 后同一个手势 `-s 45` 立刻显示 29,310 像素变化、两次 swipe 44,948 像素变化，且「下两档再上两档」回到与出发帧**逐像素相同**（`x0 vs x3 = 0`）。结论仍然是：**`uinput -M -m <x> <y> -s <n>` 可用**，`-s` 单独用无效。

一个反面教训：窗口焦点框变化也会造成数万像素差异（约 62k px 且 bbox 覆盖整窗），容易被误判为「页面滚动了」。判断滚动是否发生，**只看内容本身**（行号列、文本列），不看全屏 diff。

## 7. 复跑这段验证的最小脚本

```bash
H=/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/toolchains/hdc
shot() { $H shell "snapshot_display -f /data/local/tmp/$1.jpeg" >/dev/null; $H file recv /data/local/tmp/$1.jpeg /tmp/$1.jpeg >/dev/null; }
$H shell "uinput -M -g 2200 1200 2200 1200 20"; sleep 1        # 聚焦终端
$H shell "uitest uiInput text 'seq 1 300'"; $H shell "uitest uiInput keyEvent 2054"; sleep 1
shot a0
$H shell "uinput -M -m 2200 900 -s 45"; sleep 1; shot a1       # 3 刻度 = 6 行
$H shell "uinput -M -m 2200 900 -s 45"; sleep 1; shot a2       # 再 6 行
$H shell "uinput -M -m 2200 900 -s -45"; sleep 1; shot a3      # 反向 −6 行
$H shell "uitest uiInput swipe 2100 1400 2100 900 800"; sleep 1; shot a4
```

判据：`a1` 比 `a0` 顶部行号大 6，`a2` 再大 6，`a3` 回到 `a1`；`a4` 与 `a3` 不同（触摸滚动生效）。

## 8. 对既有任务的影响

- `TASK-1.4.7`（LOW，真机手势补测）：其中「滚轮一档 3 行」仍属人工；「触控板累计取整」可用 `uitest uiInput swipe` 部分覆盖（像素级触摸滚动）。
- `TASK-1.4.10` / `1.4.11`（滚动性能）：**不再需要等人**，用 §7 的脚本即可压出滚动帧。
- `TASK-1.4.3`（拖拽选区）：可用 `uinput -M -g` 或 `uitest uiInput drag` 自动化。
- `TASK-1.4.12`（hover）：可用 `uinput -M -m` 移动光标（不带按键）验证。
