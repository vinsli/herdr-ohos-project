---
id: TASK-2.2
title: 2.2 设备 JS 测试独立成文件，上游测试整文件照收
status: Done
assignee: []
created_date: '2026-11-24T16:47:00Z'
labels:
  - upstream
  - tests
dependencies: []
parent_task_id: TASK-2
priority: high
type: chore
ordinal: 91000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
现状（见 backlog/docs/upstream-merge-design.md §2.3）：scripts/palette.test.ts / picker.test.ts / spaces.test.ts 都是「拷一份上游文件 + 末尾追加我们的设备用例 + 往夹具里补 capabilities/localTerminals/spaceRows/ran/localStorage/closeOverlay」。上游 0.1.18 把三个文件全重写，我们只能人工重缝（本次冲突 3 个文件，且缝的过程中踩了 localStorage is not defined、closeOverlay is not defined、new Function 形参列表没同步 三个坑）。

做法：把设备用例搬到独立文件（推荐 scripts/device-*.test.ts，一个 mod 一个文件），自己用同一套 mod 源码构造夹具（可用一个共享的 scripts/fixtures/device-harness.ts），只断言设备行为；上游的 palette.test.ts / picker.test.ts / spaces.test.ts 恢复成上游原样，永不修改。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 scripts/device-*.test.ts 存在（`scripts/fixtures/device-harness.ts` + `device-{palette,picker,spaces,new-menu}.test.ts`）且覆盖：palette 置灰、picker 置灰、spaces 无本地分组等设备行为
- [x] #2 scripts/palette.test.ts、scripts/picker.test.ts、scripts/spaces.test.ts（及 settings.test.ts、agents.test.ts）与上游逐字节相同（git diff upstream/master -- 这几个文件 为空）
- [x] #3 bun test 全绿：211 pass / 0 fail / 1968 expect() calls（18 文件）
<!-- AC:END -->
