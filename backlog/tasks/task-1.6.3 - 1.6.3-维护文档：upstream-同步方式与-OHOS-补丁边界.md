---
id: TASK-1.6.3
title: 1.6.3 - 维护文档：upstream 同步方式与 OHOS 补丁边界
status: Done
assignee: []
created_date: '2026-11-23T15:29:00Z'
updated_date: '2026-11-23T16:13:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.6
priority: high
ordinal: 86000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
目标读者是半年后的自己：换一台机器、升级 gpui-pre 或 gpui-ohos 之后，照这份文档能把 12 个补丁和 vendored 目录重新对齐。已有素材：backlog/docs/upstream/{gpui-sync,patch-replay,gpui-ohos-fixes,cross-platform-boundary}.md。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 写明 upstream 同步流程：herdr-app 业务代码、vendored gpui-pre 0.3.11、gpui-ohos 12 个补丁各自的升级路径与验证命令
- [x] #2 写明 OHOS 补丁边界：哪些改动在 src/platform/ohos*.rs，哪些在 cfg(ohos) 门控内，哪些必须走 patches/gpui-ohos（含门禁脚本与 VENDORED.md 的更新方式）
- [x] #3 写明平台限制清单：无 PTY、无进程创建、文件选择器是唯一外部文件入口、粘贴板 2 秒窗口、IME 只有 Attached/Detached 两种模式
- [x] #4 一次照文档从零走通的验证记录（命令 + 输出）
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
见 backlog/docs/maintenance.md：§2 十五个 vendored 目录逐个说明为什么在本地（含 gpui-pre 40 处 HERDR 补丁 / 23 文件）；§3 三层边界（ohos-only 文件 / cfg 门控 7 文件 +378 行 / vendor 的 12 个补丁与五步流程）；§4 三种升级场景；§5 六条验证命令；§6 本轮从零走通的原始输出（all 13 / all 12 in 6d6162c / 583-0-3 / HAP 81,742,817 B / 冷启动 115 ms）；§7 七条平台限制；§8 三个上游候选。
<!-- SECTION:NOTES:END -->
