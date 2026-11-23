---
id: TASK-1.6.3
title: 1.6.3 - 维护文档：upstream 同步方式与 OHOS 补丁边界
status: To Do
assignee: []
created_date: '2026-11-23T15:29:00Z'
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
- [ ] #1 写明 upstream 同步流程：herdr-app 业务代码、vendored gpui-pre 0.3.11、gpui-ohos 12 个补丁各自的升级路径与验证命令
- [ ] #2 写明 OHOS 补丁边界：哪些改动在 src/platform/ohos*.rs，哪些在 cfg(ohos) 门控内，哪些必须走 patches/gpui-ohos（含门禁脚本与 VENDORED.md 的更新方式）
- [ ] #3 写明平台限制清单：无 PTY、无进程创建、文件选择器是唯一外部文件入口、粘贴板 2 秒窗口、IME 只有 Attached/Detached 两种模式
- [ ] #4 一次照文档从零走通的验证记录（命令 + 输出）
<!-- AC:END -->
