---
id: TASK-1.4.22
title: 1.4.22 机器没了就回不来：关掉最后一个 tab 删掉机器记录 + 无凭据导入入口 + 设置页跑不了 hc
status: To Do
assignee: []
created_date: '2026-11-22T04:39:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 70000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
黑盒第一轮实测：把 zhongyuan.li 的所有 tab 关掉后，整台机器从侧栏消失，space.new {machine:zhongyuan.li} 报 'Herdr has no machine called zhongyuan.li' ⇒ 关掉最后一个 space/tab 会连同 core 里的机器记录一起删。重新添加的三条路都不通：① Settings → Machines 页整页 'Error: herdr.hc: cannot run hc: Permission denied (os error 13)'（spawn hc 二进制，沙箱禁止）；② 侧栏 + Add machine 对话框在 1.4.20 修好后可以输入，但 machine add 需要回答 ssh 私钥/known_hosts（设备上没有任何导入入口），只会提示 'Run hc machine add … in a terminal'；③ machine-add mod 的 ssh config 列举依赖 exec('sh')，设备上恒为空。目前只有 --features ohos-e2e 的探针能把凭据写进 <root>/.ssh/。需要产品级方案：机器记录不该随最后一个 space 消失（或至少侧栏保留可重开的机器行）；设备上要有凭据导入/信任主机密钥的入口；Settings → Machines 走 core RPC 而不是 spawn。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 关掉一台机器的最后一个 space 后机器仍可见/可一键重开（或明确产品决定并写进文档）
- [ ] #2 设备上有凭据导入路径（私钥 + 主机密钥信任），不依赖 ohos-e2e
- [ ] #3 Settings → Machines 在设备上不再 'cannot run hc'
<!-- AC:END -->
