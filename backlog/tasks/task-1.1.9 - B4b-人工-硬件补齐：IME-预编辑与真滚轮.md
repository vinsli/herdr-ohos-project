---
id: TASK-1.1.9
title: B4b 人工/硬件补齐：IME 预编辑与真滚轮
status: Done
assignee: []
created_date: '2026-11-19T17:47:00Z'
updated_date: '2026-11-20T16:34:00Z'
labels:
  - ohos
  - gpui
  - device
dependencies:
  - TASK-1.1.4
parent_task_id: TASK-1.1
priority: high
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
1.1.4 两条自动化验不了的 AC，需人工 5 分钟：

## 1. IME 预编辑（组合态）
设备上已装好 com.herdr.probe（GPUI 网格终端探针），已注册文本输入客户端。
步骤：打开 'herdr-ohos probe' → 点一下网格底部文本区 → 软键盘切中文 → 敲 'nihao'
观察：拼音串是否显示在**网格内光标位置**（而不是只在系统候选条）；上屏后汉字位置是否正确、有无重复字符。
判定：预编辑可见且跟随光标 = ✅；只在候选条 = ⚠️（set_marked_text 未接线）；字符重复 = ❌（G1 双投递未处理）。

## 2. 真滚轮（鼠标/触摸板）
本机 uinput 注入不到滚轮。接 USB 鼠标或用触摸板双指滑动，看 hilog 里 scroll event：
方向（上滑 delta 正负是否符合终端习惯）、速率（一格滚轮 vs 触摸累计）、是否逐事件 0.9–5px 抖动（herdr 需累加取整）。

## 证据
把观察结果写进 backlog/docs/device/input-matrix.md 的 G1/G2/G3 三行。
<!-- SECTION:DESCRIPTION:END -->

## 人工补测结果（2026-11-20）

两项都做完，证据 `backlog/docs/device/b4b-real-input.log` + `input-matrix.md` 第 7 节。

### 1. IME 预编辑：**平台不推送，已定案**
软键盘拼音敲 `nihao` 后选词，窗口底部从 `...中文输入测试` 变成 `...中文输入测试你好`——**上屏成功**，但 IME 回调统计是：

| 回调 | 次数 |
| --- | --- |
| `selected_text_range` / `text_for_range` | 235 / 235（IME 在轮询光标与文本） |
| `unmark_text` | 2 |
| `replace_text_in_range` | **1**（一次性提交「你好」） |
| `replace_and_mark_text_in_range` | **0** |
| `marked_text_range -> Some` | **0** |

→ 该 IME 把组合态完全留在自己的候选窗里，只把最终字符串交给应用。**herdr 不需要、也不应该做内联预编辑**；拼音串出现在系统候选条是平台正常行为。
（`gpui-ohos/src/ohos/window.rs:3329` 的 marked-text 通路仍在，遇到会推送组合态的 IME 也能用——但不要为它写 UI。）

### 2. 真滚轮：能到，且与触摸板形态不同
- 鼠标一档 = `Started(0)` → `Moved(Lines dy=-3.00 上 / +3.00 下)` → `Ended(0)`，约 100 ms，共 9 档全部记录到。
- 触摸板 = `Pixels`，逐事件 4.66→7.40 递增后惯性衰减，均值 5.53 px，累计 624.4 px。
- **两者 `source` 都是 `Pointer`** → herdr 必须按 `delta_kind` 分派（`Lines` 直接算行；`Pixels` 累加后取整）。
- 点击：`ClickEvent::Mouse`、`button=Left`、窗口内逻辑坐标，双击不被折叠。

### 顺带纠正一个观察
probe 的 `calls` / `frame` 计数是**每秒定时器**在自增，与滚轮无关；点击和滚动**只写 hilog、不改界面**，所以"屏幕上没反应"不代表事件没到。

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-11-21 编排者补：鼠标单击/双击/拖拽/右键已可用 uinput -M 自动化（实测产生 click event kind=mouse），见 input-matrix.md §8；滚轮 uinput -M -s 不产生 ScrollEvent，仍属人工项。
<!-- SECTION:NOTES:END -->
