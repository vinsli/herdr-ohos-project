---
id: TASK-1.4.23
title: 1.4.23 中文输入必须跟随系统输入法（取消 Detached/Attached 双模式）
status: To Do
assignee: []
created_date: '2026-11-22T06:04:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 71000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户判定（黑盒反馈 1 与 4）：现在的做法（默认 Detached，用 Ctrl+Shift+I 切 Attached 才有中文）是错的——Win/macOS/鸿蒙上没有任何应用要求用户手动进「中文模式」，都是跟随系统输入法。现象：vim 里切系统中文输入法不弹候选框（因为 app 仍 Detached）；而 Attached 下 Tab/Ctrl+Shift 被吞、且切不回去（TASK-1.4.19）。根因层：gpui-ohos keyboard.rs 固定 prefer_character_input=false，平台因此既给 KeyDown+key_char 又让 IME 提交，导致要么双写要么无文字，只能靠应用侧挑一个。目标：始终 attach IME，跟随系统输入法；终端仍然拿到 Enter/Tab/Esc/方向键/Ctrl 组合；不发生双写。需要 gpui-ohos 侧修（候选框跟随光标 + 只在组合态抑制 key_char 插入），导出新补丁并同步 clone；herdr 侧删除 IME_MODE 开关与 app.ime_mode 命令。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 设备上默认即跟随系统输入法：装搜狗/系统拼音后直接可打中文，无需任何快捷键
- [ ] #2 vim 中切中文输入法出现候选框，且候选框跟随光标
- [ ] #3 ASCII 逐字符单写（不双写、不丢字）
- [ ] #4 Enter/Tab/Esc/方向键/Ctrl-* 在终端正常
- [ ] #5 删除平台的 IME 模式开关与相关文档/命令，1.4.19 关闭
<!-- AC:END -->
