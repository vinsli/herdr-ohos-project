---
id: TASK-1.1.2
title: B2 最小自定义 GPUI 窗口替换 example UI
status: Done
assignee: []
created_date: '2026-11-19T15:14:00Z'
updated_date: '2026-11-19T16:09:00Z'
labels:
  - ohos
  - gpui
  - device
dependencies:
  - TASK-1.1.1
parent_task_id: TASK-1.1
priority: high
type: spike
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
在 example 基础上删掉 demo UI，只保留：一个 GPUI 窗口、一段自定义文本、一个响应点击的按钮或可交互控件。目的是证明我们能自己写 UI 与事件处理，而不是只会跑上游 demo。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 example 的 demo 代码被替换为我们的最小 UI，仍能在真机启动
- [x] #2 真机点击/键盘触发至少一个自定义事件，并在 hilog 或界面回显中可见
- [x] #3 改动文件清单与最小改动原则记录在任务里，便于后续 1.2 复用
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
编排决定：探针代码不放在 gpui-ohos/example（保持上游 pristine，便于后续跟版本），改为在 herdr-ohos-project 下新建 probe/ 工程，复用 gpui-ohos 的 HAP 脚手架与 B1 的脚本。

编排者复核（2026-11-20 00:09）：
- 我自己跑 scripts/build-probe-hap.sh --skip-native --skip-build：装→起→注入→截图 exit=0；hilog 依次出现 ability created / content rect 2002x1268 / window created / app activated / click count=1 / click count=2 / key event key=a。
- 截图确认：窗口显示 'herdr-ohos probe'、大字计数 '2'、蓝色按钮 'Click me (count +1)'、'Last key: a [none]' —— 计数与按键是真的被 GPUI 事件处理，非静态文案。
- 上游 pristine：git -C ~/Documents/github/gpui-ohos status --porcelain 为空（探针未污染上游）。
- 交付物：probe/src/lib.rs(188 行) + probe/Cargo.toml + probe/build.rs + probe/ohos/（复制 example HAP 壳，bundleName com.herdr.probe）+ scripts/build-probe-hap.sh(325 行) + backlog/docs/device/b2-{notes.md,hilog.log,probe-window.jpeg}。
- 对 B3 致命的两条副产物：(a) hilog 默认丢 INFO，需 hdc shell hilog -b I -T <tag>，否则观测型探针是瞎的；(b) 新 crate 重新解析会把 gpui-pre 拉到 0.3.13 导致 gpui-ohos 编译失败（E0599 clipped_bounds / E0560 WindowPromptRequest.level），必须抄 example/Cargo.lock 锁 0.3.11。
<!-- SECTION:NOTES:END -->
