---
id: TASK-1.4.20
title: 1.4.20 文本输入框在设备上收不到字符
status: Done
assignee: []
created_date: '2026-11-22T04:38:00Z'
updated_date: '2026-11-22T04:39:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 68000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
黑盒第一轮阻塞项：设备上任何 InputState（Add machine 对话框、设置页字段、命令面板搜索框）都打不进字，Add 永远灰。根因 vendor/gpui-ohos/src/ohos/window.rs 的兜底插入门控写反：条件为 ImeMode::Attached，而 herdr 在设备上是 Detached（终端必须），于是 Detached 下没有文字通路；Attached 下又双写。修法：门控改成 Detached（终端会先消费 KeyDown，不会双写）。见 backlog/docs/device/1.4.20-text-input.md。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 门控改为 Detached 且有注释说明两个模式各自由谁负责文字
- [x] #2 导出 patches/gpui-ohos/0007 并与克隆 herdr/fixes 逐字节一致
- [x] #3 check-vendored-gpui-ohos.sh 覆盖第 8 项且全绿
- [x] #4 真机：Add machine 输入框逐字符单写（改前 zhoongnyuuaann…）
- [x] #5 真机：终端键入仍单写（echo terminal-typing-once 回显一次）
- [x] #6 设备凭据落地后 space.new {machine:mac} 能起远端 zsh
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
提交 herdr-app 1194994（vendor/gpui-ohos/src/ohos/window.rs 门控 + scripts/check-vendored-gpui-ohos.sh 第 8 项）、克隆 bcba65f、补丁 0007（herdr-ohos-project f7afaaa）。证据：backlog/docs/device/1.4.20-text-input.md。顺手把设备凭据落地（ohos-e2e 探针装 <root>/.ssh/id_ed25519 + known_hosts，加 mac 机器），随后换回普通构建，space.new {machine:mac} 起远端 zsh 验证通过。临时 keys.json 绑定 ctrl-shift-1/2/3 已删除并重启。
<!-- SECTION:NOTES:END -->
