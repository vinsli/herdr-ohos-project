---
id: TASK-1.4.12
title: 悬停态在设备上是否生效（无按键鼠标移动不触发重绘）
status: Done
assignee: []
created_date: '2026-11-21T12:18:00Z'
updated_date: '2026-11-21T17:25:00Z'
labels:
  - ohos
  - herdr-app
  - input
dependencies: []
parent_task_id: TASK-1.4
priority: medium
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 为什么单开
`1.4.9` 里发现：**无按键的鼠标移动在设备上不触发重绘**。worker 的 `uinput -M -m dx dy`（不动按钮）试不出悬停下划线，只有"按住拖拽"中段才能看到。若这真是平台/宿主的行为（而不是注入工具的假象），那 **1.5 的悬停态全部失效**：按钮 hover、列表行 highlight、tab hover、链接下划线、光标形状切换（`CursorStyle`）。

## 要查清的三层（每层给证据）
1. **设备是否真的产生 MouseMove**：`uinput -M -m 40 0`（相对移动）与 `uinput -M -g x y x y 1`（同点按下抬起）两种注入下，看 gpui-ohos 是否收到 pointer move（`gpui-ohos/src/ohos/*` 里的 pointer 事件处理，可临时加诊断日志到 hilog）。
2. **gpui 是否只在按键按下时跟踪指针**：查 gpui-pre 0.3.11 的 `on_mouse_move`/`hover` 实现与 gpui-ohos 的 `pointer_event` 分支（`action` 的 `Down/Up/Move/Cancel` 各走哪条路、`MouseButton::None` 时是否仍派发）。
3. **herdr 侧是否只在拖动时注册**：`src/terminal.rs` 的 `on_mouse_move`/`on_hover` 与 `link_at` 调用条件。

## 判定与产出
- 若设备本来就不产 move 事件（平台限制）→ 记录"悬停在本平台不可用"，给 1.5 的 UI 约束（不依赖 hover 表达状态，改用点击/选中态），并评估代价。
- 若是注入工具假象 → 用手写方式（或 `uitest uiInput mouseMove`，若存在）复核，给出可用的注入命令。
- 若是 gpui-ohos 的 gap（`MouseButton::None` 未派发）→ 给最小修法 + 是否需要 `patches/gpui-ohos/0006-*.patch`，估算工作量并归入 1.5 前置。

## 参考
`backlog/docs/device/1.4.9-osc8-open.md`（残留第 1 条）、`1.4.9-hover-underline.jpeg`、`gpui-ohos/src/ohos/window.rs` 的 pointer 处理、`herdr-app/src/terminal.rs:1232` `link_at`。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
- [x] 三层各有真机证据（事件来路、gpui 追踪、herdr 订阅）。
- [x] 给出可用的注入命令，判定「平台限制 / 注入假象 / gpui-ohos gap」三者中的哪一个。

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 结论（2026-11-22 01:2x，证据见 `backlog/docs/device/1.4.12-hover-no-button-move.md`）

**判定 = 注入假象。** 平台、gpui-ohos、herdr 三侧都没有缺口，**没有改任何产品代码**
（临时诊断日志加过、已回滚），因此**没有 `patches/gpui-ohos/0007-*.patch`**。

1. **设备确实送无按键 MouseMove，而且两条来路都有**。临时在 `vendor/gpui-ohos/src/ohos/window.rs`
   两处入口各加一行 `warn!`，`hilog -r` 后只做 `uinput -M -m 2000 1200` / `2200 1300` / `1600 900`：
   每次移动都**成对**打印 `[mouse] xcomponent move Point { x: 1111.1111px, ... }` 与
   `[mouse] arkui pointer action=Move type=Mouse source=Mouse 2000 1200`。
   即任务书的**结果 ①**：`vendor/gpui-ohos/src/ohos/window.rs:3286-3297` 的派发已经发生，
   来路 B（`window.rs:3310-3345`）不派发但也不缺事件。
2. **真机 hover 可用**：打一行 OSC 8 `HOVER-LINK-TARGET`，一次无按键移动移进链接行
   → 整窗 `diff > 8` 得 1294 px，bbox x 520–783 / y 2344–2351，正是链接行（y 2320–2338、x 498–778）
   下方 8px 高的下划线；移走 1302 px 同样 bbox，下划线消失。
   侧栏行 highlight 亦然（`mac`→`zhongyuan.li`，39,398 px，bbox x 14–468 y 139–232）。
3. **`1.4.9` 的误判原因**：`uinput -M -m <x> <y>` 是**绝对**移动（日志里 `-m 40 0` 得到 `x: 22.22px, y: 0px`），
   当时按 delta 用，指针被钉在标题栏左上角，重复 4 次只有光标块闪烁的 513 px。
   拖拽 (`-M -g`) 会让指针真的划过链接，所以「拖拽中段有下划线」也解释得通。
   已把这条写进 `herdr-app/AGENTS.md` 的设备段，避免再犯。

**残留（不属本条，已各自归口）**：① 声明式 hover 样式（tab/按钮/列表行）仍需别人 `cx.notify()` 才重绘 ——
gpui-pre 只在拖拽中因 MouseMove 重绘（`vendor/gpui-pre/src/window.rs:6359-6369`），归 `TASK-1.5.4`；
② 应用重启后恢复的 scrollback 丢了 OSC 8 元数据（同一实例里重启前的链接行不出下划线、新打印的立刻出），属恢复路径，建议单开一条。
<!-- SECTION:NOTES:END -->

编排者独立复验（2026-11-22 02:2x，设备 45N0225614000270，未改任何产品代码）：
- `uinput -M -m 2600 1500`（移开）→ 截图 n0；`uinput -M -m 638 2329`（移到 OSC 8 链接行上）→ 截图 n1。整窗 diff 差异 **1753 像素**，bbox `x 520..783, y 2344..2383`；按行直方图，`y 2340..2359` 占 1285+160 像素，其余 152+150 是光标块 —— 即下划线（8px 高、264px 宽）真的出现，移开后再测只剩光标块 513 像素。
- 复核截图（本次 bbox 现裁 3× 放大）：上图 `HOVER-LINK-TARGET` 下方无线，下图同位置出现整行下划线。
- `git -C herdr-app status --porcelain` 只剩 ` M vendor/ghostty`（既有）；`git -C vendor/gpui-ohos diff` 空 ⇒ 确无临时日志残留；`bash scripts/check-vendored-gpui-ohos.sh` = `all 7 gpui-ohos fixes present`；clone 仍在 `3394417`。
- 提交 `25b37af` 只改 `AGENTS.md`（补「`-M -m` 是绝对坐标，hover 取证必须给真实坐标」）。
