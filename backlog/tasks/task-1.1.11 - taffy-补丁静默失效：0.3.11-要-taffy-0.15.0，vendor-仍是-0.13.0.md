---
id: TASK-1.1.11
title: taffy 补丁静默失效：0.3.11 要 taffy 0.15.0，vendor 仍是 0.13.0
status: Done
assignee: []
created_date: '2026-11-19T19:47:00Z'
updated_date: '2026-11-19T20:03:00Z'
labels:
  - herdr-app
  - build
  - regression
dependencies: []
parent_task_id: TASK-1.1
priority: high
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
发现于 A3（`1.1.8`）的构建日志：

```
warning: patch `taffy v0.13.0 (/Users/zhongyuan.li/Documents/github/herdr-app/vendor/taffy)` was not used in the crate graph
```

## 事实（已核）
- `vendor/gpui-pre/Cargo.toml:529` 要求 `taffy = 0.15.0`
- `Cargo.lock` 解析到 **taffy 0.15.0**（来自 crates.io）
- `vendor/taffy/Cargo.toml` 仍是 **0.13.0** → `[patch.crates-io]` 的 path 覆盖失效
- 失效的补丁只有 1 处：`vendor/taffy/src/compute/flexbox.rs:833` ——「HERDR: unwrap_or_else, not unwrap_or：显式 min size 遇到 overflow 时的行为」

## 后果（**已被证伪，见「结果」**）
最初判断是「布局回落到上游默认、可能产生与升级前不一致的 flex 结果」。实际不是：这处补丁是**纯性能修复**，几何结果完全相同。
真正的后果是——**静默、无报错、测试全绿也看不出来**，这本身才是问题：vendor 里的 path patch 只要版本对不上就会哑掉，没有任何机制会拦住它。

## 做法
1. `vendor/taffy` 换成 0.15.0，重放那 1 行补丁。
2. 验证：`cargo check` 不再出现该 warning；`cargo test --workspace` 仍是 532/0/3。
3. 对比 flexbox min-size 行为与 0.3.8（herdr 升级前）是否一致 —— 只靠测试绿不够，要看这处语义。

关联：`TASK-1.1` 的 AC4（HERDR 补丁重放）在本条解决前不勾。
<!-- SECTION:DESCRIPTION:END -->

## 结果

### 上游已经修了，所以没有重放
- `vendor/taffy` 换成 crates.io `taffy-0.15.0` 原样拷贝后，`grep -rn HERDR vendor/taffy/src/` = **0**。
- 原因：0.15.0 的 `vendor/taffy/src/compute/flexbox.rs:1124` 本身就是 `child.resolved_minimum_main_size = style_min_main_size.unwrap_or_else(|| { … })`，即 0.13 时代那处补丁进了上游（`0.14.0 → Flexbox: skip unnecessary automatic min-content measurements (#1119)`；PR 号在本地副本里无法核实，vendor 与 registry 都不含 `CHANGELOG.md`，但代码本身已核）。

### 语义纠正：它是性能修复，不是布局修复
旧写法 `unwrap_or(evaluate_min_content())` 会**先测量整棵子树的 min-content，然后把结果丢掉**（只有 `style_min_main_size` 为 `None` 时 `unwrap_or` 才会用到它）。把 1124 行临时改回 eager 形式跑新测试：

```
test explicit_min_size_...  FAILED  left: (200.0, 1)  right: (200.0, 0)
test overflow_hidden_...    FAILED  left: (100.0, 1)  right: (100.0, 0)
test overflow_visible_...   ok
```

宽度一致、只有测量计数差 1 → 0.13→0.15 这次「补丁静默失效」**没有改变任何几何结果**，损失的是每个 flex item 每次布局多测一遍子树的性能。

### 最终做法（比原计划更彻底）
零补丁还留一份 vendored 拷贝，等于留了下一次静默失效的种子（它必须在 gpui-pre 改 taffy 版本时同步骤挪，而没有任何东西提醒）。所以最终删掉了补丁本身：
- 删 `[patch.crates-io] taffy = { path = "vendor/taffy" }`、`vendor/taffy/` 目录、`Cargo.toml:3` workspace `exclude` 里的 `vendor/taffy`
- taffy 直取 crates.io，`Cargo.lock` 里 `source = "registry+https://github.com/rust-lang/crates.io-index"`
- 许可证条目从手工维护的 `licenses/inventory.json` 移交给 `cargo-about` 生成的段落（顺带修掉了原来指向 `v0.13.0` 的过期 URL）
- 新增 `tests/taffy_flex_min_size.rs`（3 个 case，用 `AvailableSpace::MinContent` 计数器断言「跳过测量」，因为几何断言区分不了两种实现），防止未来 taffy 升级把优化弄丢

### 提交与验证
- `b81d316` vendor 0.13→0.15（本条的原始修法）
- `7d09a11` 删补丁与 vendored 拷贝（最终形态）
- `cargo check -p herdr-app | grep -c "was not used"` = **0**
- `cargo test --workspace --no-fail-fast` → **EXIT=0，535 passed / 0 failed / 3 ignored**（532 + 新增 3）
- `THIRD-PARTY-NOTICES` 用 `bun scripts/notices.ts` 重生成（机器上没有 `just`）
- 收尾 `git status --porcelain` 为空、未 push

### 教训
`cargo check` 的 `warning: patch ... was not used in the crate graph` 必须当错误看待：它只出现一次、混在 600+ crate 的编译噪音里，而后果是补丁静默失效。已写进 `Cargo.toml` 注释与 `backlog/docs/upstream/gpui-sync.md` 的盲点章节。
