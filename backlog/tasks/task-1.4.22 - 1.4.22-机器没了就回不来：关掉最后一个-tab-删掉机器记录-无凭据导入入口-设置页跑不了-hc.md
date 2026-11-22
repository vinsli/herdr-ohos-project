---
id: TASK-1.4.22
title: 1.4.22 机器没了就回不来：关掉最后一个 tab 删掉机器记录 + 无凭据导入入口 + 设置页跑不了 hc
status: Done
assignee: []
created_date: '2026-11-22T04:39:00Z'
updated_date: '2026-11-22T14:39:00Z'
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
- [x] #1 关掉一台机器的最后一个 space 后机器仍可见/可一键重开（或明确产品决定并写进文档）
- [x] #2 设备上有凭据导入路径（私钥 + 主机密钥信任），不依赖 ohos-e2e
- [x] #3 Settings → Machines 在设备上不再 'cannot run hc'
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AC#3 达成（herdr-app 3719d43）：mod 的 hc 调用在 ohos 上改由内嵌 core 的 machine.* RPC 回答（src/hc.rs 的 machine_call/run_hc + src/mods.rs::run_blocking 门控），设备实测 Settings → Machines 列出 mac（ssh://zhongyuan.li@192.168.3.143:22 · connected · hc 0.1.21）且无红字报错，侧栏 mac 变绿点；证据 backlog/docs/device/1.4.22-machine-management.md + 1.4.22-settings-machines.png + 1.4.22-sidebar-state.png。machine-add 去掉 exec('sh') 依赖（capabilities().localTerminals 门控）。宿主 574/0/3、ohos cargo check 0 error。AC#1（机器记录随最后一个 space 消失）与 AC#2（凭据导入入口）仍未做。

AC#2 达成（herdr-app dd539f3 + 479081b + 9c0e148）：设备上凭据导入入口 = machine-add 对话框里的 Import files（capabilities().localTerminals 为假时出现），走 pickFiles（vendor/gpui-ohos/src/ohos/platform.rs:2439 prompt_for_paths）选文件，写进 ~/.ssh/<原文件名>；$HOME 原先没设 → 写盘报 Operation not permitted，现启动时 $HOME=filesDir，与控制面读 key 的目录（ohos_ssh.rs key_path）一致。真机全链已验：hdc 把 config/id_ed25519 放进 /storage/media/100/local/files/Docs/Documents（文件管理可见），Import 后对话框读出 mac2（HostName+User 展开成 zhongyuan.li@192.168.3.143）、bare1，Add mac2 → core 回 "that core is already added as mac"，输入 zzprobe → core 回需要交互回答（Mac 同一句）。证据 backlog/docs/device/1.4.22-machine-management.md 的 "Importing the files, run for real" 段。另修：Import 按钮原先被挤到对话框外（文字不换行），现已改为独占一行。宿主 576/0/3。

AC#1 达成（真机 2026-11-22 22:4x，无代码改动，属 1.4.22 已有修复的后果）：侧栏的机器分组来自 machine ls（defaults/mods/spaces/main.js:157），桥修好之前这条 RPC 恒失败 → 机器列表塌成空，所以关掉最后一个 space 时分组标题跟着消失，而 add 也没有任何可用路径，看起来就像"机器被删了、加不回来"。桥修好后机器记录与 space 无关：用命令面板 Close space（对话框文案 Close space? / "<space> — N tabs, M terminals" / Cancel / Confirm）把两台 space 依次关掉，侧栏 mac 分组（绿点 + 展开箭头 + 分组内 +）始终在；再用临时绑定 ctrl-shift-3 → mod.open machine-add 打开 Add a machine，mac 仍列在 "Added"（ssh://zhongyuan.li@192.168.3.143:22），同时 mac2 / bare1 两个 ssh config 主机带 Add 按钮 ⇒ core 里记录在、能加新机器、不需要重加。证据 backlog/docs/device/1.4.22-machine-survives.png（含侧栏与对话框）。旁证记入 1.4.29：对话框里 mac 行显示 connecting，而 bottom bar 写 mac · 0 agents，状态文案确实不同步。
<!-- SECTION:NOTES:END -->
