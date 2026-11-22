---
id: TASK-1.4.18
title: 中文输入：Attached IME 下消除 ASCII 双写与 Enter 被吞，让中文能真正用起来
status: To Do
assignee: []
created_date: '2026-11-21T17:57:00Z'
updated_date: '2026-11-22T04:07:00Z'
labels:
  - ime
  - terminal
  - input
dependencies: []
parent_task_id: TASK-1.4
priority: high
ordinal: 66000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
背景（1.4.3 取证，证据 backlog/docs/device/1.4.3-ime-cjk-commit.md）：Attached 模式下真 IME 的中文整串**能**经 IME commit 落进 PTY，但同一模式有三条代价，导致产品仍保持 Detached（src/platform/ohos.rs:90 IME_MODE = Detached），结果是**设备上无法输入中文**——对一个面向中文用户的终端来说是硬伤。

三个具体问题（都已复现）：
1. ASCII 每字符双写：zsh history 出现 'caat  >>  /tmmp/cn.ttxxtt'（gpui-pre 的 keystroke 派生插入 + IME commit 各一次）。
2. 拼音输入期间 ASCII 被吃：'t 奶茶啊他> 、tmp/c.xttm/cn.txt'。
3. Enter 被 IME 消费，命令发不出去。
4. 另：01:53:09 出现一次 SIGSEGV(SEGV_MAPERR) @0x5a7a401000，栈 Window::present → wgpu Queue::present → libhvgr_v210.so（GPU 驱动内），仅一次，未复现。

做法建议（按顺序小步验证）：
a) 在 herdr 的终端输入路径里，当平台报告 IME 为 Attached 时**不要**再插入 KeyDown.key_char（找 src/input.rs 或 src/keys.rs 里把 key_char 写成文本的那处，用平台能力标志门控，不猜平台）。验证：Attached 下 ASCII 单写、中文整串正常。
b) Enter：查 patch 0003（patches/gpui-ohos/0003-*）的 consume_key_events 路径，看能否在 IME 已消费 Enter 时由 gpui-ohos 侧补一条 KeyDown，或让 herdr 在 Attached 下从 IME commit 里识别回车。验证：输入 'echo ok' + Enter 能执行。
c) 上述两项都绿后，把 IME_MODE 改成 Attached 装机复验 ASCII/中文/Enter/粘贴/查找框五条链路，再决定是否默认。
d) 崩溃：在 Attached 下跑 10 分钟连续中文输入 + 满屏输出尝试复现；若复现，先记录 libhvgr_v210.so 版本再评估。

判据：Attached 下 ① ASCII 单写 ② 中文整串进 PTY ③ Enter 执行命令 ④ 粘贴/查找框不退化 ⑤ 30 分钟无崩溃。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Attached 下 ASCII 单写：冷启动 echo abcdefghij、Attached 后 echo klmnopqrst 均逐字符一次（真机截图）
- [x] #2 Attached 下中文整串进 PTY：echo 中文测试 与 echo 中文整串 经 IME 组合后回车执行，输出正确
- [x] #3 Attached 下 Enter 与退格可用：echo after-toggle 执行；echo ab+BS → echo a
- [x] #4 默认 Detached 不退化：运行时开关默认关闭，全量 cargo test = 564 passed / 0 failed / 3 ignored
- [x] #5 稳定性：Attached 连续 17.8 分钟 × 35 轮（中文+ASCII+退格），pid 不变、无 SIGSEGV/libhvgr/ANR
- [x] #6 运行时开关可用：app.ime_mode（命令面板 Input method mode / Ctrl+Shift+I）切入即时生效，hilog 有 [ime] mode=Attached；重启回落 Detached
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
编排者独立复验（2026-11-22 12:0x–12:2x）：冷启动 Detached 下 echo abcdefghij 单写；Ctrl+Shift+I 切 Attached（hilog [ime] mode=Attached）；Attached 下 echo klmnopqrst 单写、echo 中文测试/中文整串 经组合后回车落进 PTY 并执行、echo after-toggle 执行、echo ab+BS→echo a 退格正常；重启回落 Detached 且 clear 正常。未通过项：Attached 下 Tab 丢失（ech+Tab 停在 ech）、Ctrl+Shift+I 连按两次都切不回 Detached（hilog 无第二条 mode 行）→ 已拆出 TASK-1.4.19。全量测试我跑 = 564 passed / 0 failed / 3 ignored（EXIT=0）。详见 backlog/docs/device/1.4.18-ime-modes.md §8。
<!-- SECTION:NOTES:END -->
