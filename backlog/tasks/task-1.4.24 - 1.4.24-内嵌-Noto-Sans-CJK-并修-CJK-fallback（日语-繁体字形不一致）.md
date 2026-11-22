---
id: TASK-1.4.24
title: 1.4.24 内嵌 Noto Sans CJK 并修 CJK fallback（日语/繁体字形不一致）
status: Done
assignee: []
created_date: '2026-11-22T06:04:00Z'
updated_date: '2026-11-22T06:44:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.4
ordinal: 72000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
用户反馈 2：日文里的「语」与其它日文字形不一致；简繁混排字体不一致。现况：中文走系统 HarmonyOS_Sans_SC，日语假名/CJK 统一表意字被逐字 fallback 到不同字面（SC/JP/TC 混用），所以同一个词里出现两种字形。目标：HAP 内打包 Noto Sans CJK（至少 SC + JP，考虑 TC），在 fallback 链里按语言/区域优先排列，同段混排时不再串字体；同时保证等宽格子度量不变（cell 宽由 JetBrains Mono 决定，CJK 占 2 格）。许可：Noto Sans CJK 为 OFL，需更新 licenses/inventory.json 与 bun scripts/notices.ts。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 「語/语/語」等字在简繁日混排下取同一个预期字面（逐字截图对比给出结论）
- [x] #2 CJK 仍占整两格，不出现半格错位（colerr over_tol=0）
- [x] #3 notices 与 licenses 更新，cargo test --test notices 通过
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
验收（编排者独立复核）：① 客观证据 = cjkface: 17 个 cluster 全部 family="Noto Sans CJK SC" post_script="NotoSansCJKsc-Regular" face_index=0 color=false（一行一个 family/face），见 1.4.24-cjk-font.md:65-81；② 我跑 cargo test --locked --workspace --no-fail-fast = 564 passed / 0 failed / 3 ignored（557+3+2+1+1）；③ scripts/check-vendored-gpui-ohos.sh → all 9 gpui-ohos fixes present；④ 提交 a0b7018 含 2 个 CJK face（16.4MB+17.0MB）、OFL 文本、licenses/inventory.json、THIRD-PARTY-NOTICES 重生成、patches/gpui-ohos/0008、检查脚本 9 项。代价（待优化，另立任务）：HAP 73.8MB→107.5MB（+33.7MB），冷启动 +0.28s。
<!-- SECTION:NOTES:END -->
