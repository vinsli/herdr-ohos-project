# 反复合并上游的可持续性：现状诊断与改造方案

写于 2026-11-25，紧接 `upstream-merge-2026-11-25.md`（把 core 合到 0.1.22、app 合到 0.1.18）之后。
那次合并的实测代价，就是本文的证据。

## 0. 一句话结论

我们的分叉点大多落在**上游最活跃的文件**里（`src/window.rs`、`src/terminal.rs`、
`defaults/frame/palette/main.js`、`platform/unix.rs`），而且同一件事在 JS 与 Rust 两层各实现了一遍。
每次合并的主要工作量不是「理解上游改了什么」，而是「把我们散落的分叉重新缝回去」。

## 1. 证据（2026-11-25 那次合并的实测）

- 落后量：core 落后 70 提交、app 落后 72 提交；上游版本 core 0.1.22、app 0.1.18。
- 冲突数：core **13** 个文件、app **14** 个文件。
- app 的 14 个冲突里，**9 个是我们改过的文件被上游重写**：

  | 文件 | 我们的改动 | 上游这次做了什么 |
  | --- | --- | --- |
  | `src/window.rs` | `spawn` 的 pty 守卫、`launch_failure` 调用 | 删掉 `stay` 参数、重写 split 包装 |
  | `src/terminal.rs` | 按行 id 的绘制缓存 `Drawings` | 重写同一段缓存（位置键 + 粗体权重） |
  | `defaults/frame/palette/main.js` | 设备置灰 `note:` | 整页重写（主题、设置、mod 面板） |
  | `scripts/palette.test.ts`、`scripts/picker.test.ts`、`scripts/spaces.test.ts` | 拷一份 + 加设备夹具 | 三个文件全重写 |
  | `defaults/AGENTS.md`、`defaults/herdr.d.ts`、`src/mods.rs` | 同一处改两次（pickFiles） | 上游自己加了 `pickFiles` |
  | `crates/herdr-core/src/platform/unix.rs` | ohos 的 `signal`/`hang_up` 分支 | 重写信号处理（前台进程组升级） |

- 分叉体量：`src/` 相对上游 **28 文件 +4320/−526**；`defaults/` + `scripts/` 相对上游 **24 文件 +1432/−61**。
- `cfg(ohos)` 摊在业务文件里：`src/terminal.rs` 27 处、`src/hc.rs` 15、`src/files.rs` 12、`src/mods.rs` 9、
  `src/window.rs` 5、`src/keys.rs` 5、`src/core_bin.rs` 5、`src/vt.rs` 4、`src/links.rs` 3
  （`src/platform/*` 里的属于合理接缝，不算）。

## 2. 七个不合理之处

### 2.1 平台差异用 `cfg` 散落在业务文件（最贵）

`terminal.rs` 27 处、`hc.rs` 15 处……每一处都是一个未来的冲突点。
对照：`src/platform/ohos*.rs` 是纯加法，上游永远不碰，这次**零冲突**。
→ 方向：把 `cfg(ohos)` 从业务文件里挪到 `platform` 接缝（trait + ohos 实现）。

### 2.2 同一件事做了两层：设备门控既在 JS 又在 Rust

原生已有 `capabilities()`（`localTerminals`），但「哪些命令在设备上要置灰」的判断写在
`defaults/frame/palette/main.js`（`HERE` / `IN_A_SPACE` / `NO_LOCAL`）、`defaults/mods/picker/main.js`、
`defaults/mods/spaces/main.js` 里。这次 **6/14 冲突在 `defaults/`+`scripts/`**。
→ 方向：门控下沉到命令层（Rust 给每个命令一个「为什么在这里不能跑」），JS 只渲染 `note`。
   这样 `defaults/` 就能整文件照收上游。

### 2.3 我们的 JS 测试是上游测试文件的副本

三个测试文件我们都是「拷上游 + 末尾追加设备用例 + 补夹具」，上游一重写就要人工重缝。
→ 方向：设备用例单独成文件（`scripts/device-*.test.ts`），自己构造夹具、只 import mod 源码；
   上游的三个文件整文件照收，一个字符都不改。

### 2.4 生成物和人工解冲突混在一起

`Cargo.lock`、`THIRD-PARTY-NOTICES`、`crates/herdr-core/schema/*.json`、`vendor/ghostty` 的 ` M`
都是**确定性产物**，却每次都要人判断。这次的教训：`bun scripts/notices.ts` 在 lock 未刷新时
报 `cargo-about failed: cannot update the lock file because --locked was passed`。
→ 方向：写成规则 + 脚本（取上游 → 重新生成 → 校验）。

### 2.5 没有合并演习，没有分叉台账

这次是手动 `git merge-tree --write-tree --name-only` 预演 + 逐个文件解 + 反复 `cargo check`。
`docs/` 里只有 `vendor/gpui-ohos/VENDORED.md` 记着 12 个补丁，
`src/` 那 28 个文件的改动、`defaults/` 那 24 个文件的改动，**没有任何台账**说明「为什么分叉、合并时怎么处理」。

### 2.6 版本三轴耦合

`herdr-app` 钉 `gpui-pre =0.3.11` ↔ `vendor/gpui-ohos` 也锁 0.3.11 ↔ 我们打在它上面的 12 个补丁。
上游动一次 gpui 版本，三者同时要动，而中间那个是**别人的仓库**。
→ 这次没撞上，但是迟早的硬仗。次优策略：把补丁数量压到最少，且每个补丁都不碰上游正在重写的函数。

### 2.7 mods 编译进 `.so`

`build.rs` 把 `defaults/mods/**` embed 进二进制 ⇒ 改一行 JS 要 ~4 分钟原生重建，
而且用 `--skip-native` 会**静默装旧 JS**（这次被骗过一次），JS 合并冲突还会阻塞原生构建。
→ 方向：embed 只作兜底，运行时优先从 `~/.config/herdr-app/mods` 加载（机制本来就有）。

## 3. 顺手该修的两个小坑

- `origin` 指向 vinsli 的 fork（`origin/master` 是过期镜像），`git pull` 语义反了。
  建议 `origin` = 上游、`fork` = vinsli，与「上游优先」的工作流一致。
- `vendor/ghostty` 常驻 ` M`：我们改的是它的构建文件（`OHOS-PATCH-BEGIN` 标记，由
  `scripts/patch-vendor-ghostty-ohos.sh` 打上），但从未提交 ⇒ 工作区永远不干净，
  设备 Changes 面板里也一直显示 `M vendor/ghostty`。
  → 要么提交 vendored 树，要么构建期把补丁打到 gitignored 副本。

## 4. 不是问题的地方（别乱动）

- `src/platform/ohos*.rs`：纯加法，上游不碰，这次零冲突。
- `vendor/gpui-kit/**` 里 77 处 `HERDR:`：那是我们自己的 crate（fork），不跟上游合并。
- 真正需要跟随上游的 vendored crate 只有 `gpui-pre*` 那 5 个。

## 5. 建议顺序（性价比）

1. **设备门控下沉到 Rust** —— 每次合并省 6 个冲突文件。
2. **JS 设备测试独立成文件** —— 省 3 个冲突文件，且上游测试文件可以「整取」。
3. **合并演习脚本 + 生成物规则进 `AGENTS.md` + 分叉台账** —— 把「靠记性」变成「靠流程」。
4. （中期）`cfg(ohos)` 收进 `platform` 接缝；`vendor/ghostty` 的常驻脏状态。
5. （长期）mods 运行时加载；gpui-ohos 补丁上游化（用户已说 PR 暂不做）。

## 6. 怎么验收「改造真的有效」

不用等到下一次上游发版。合到最新之后，可以这样空跑：

```sh
cd ~/Documents/github/herdr-app
git checkout -b tmp/rehearsal 1.6/upstream      # 已合到 0.1.18
git merge --no-commit --no-ff upstream/master   # 应输出 "Already up to date."
```

真正的复验要等上游再动：`git fetch upstream` 之后跑
`scripts/upstream-merge-rehearsal.sh`，看冲突清单是否只剩「声明允许的极少数」，
并且 `defaults/`、`scripts/*.test.ts`、`schema/*`、`Cargo.lock` 都不在清单里。

当前可立刻做的验收：改造后跑一次
`git merge-tree --write-tree --name-only 1.6/upstream upstream/master | tail -n +2`
应当**为空**（因为已经合到最新），说明改造没有引入新的分叉；真正的收益在下一个上游版本体现。

## 7. 相关文档

- `upstream-merge-2026-11-25.md`：这次合并的冲突取舍明细与设备冒烟结果。
- `vendor/gpui-ohos/VENDORED.md`（在 `herdr-app` 里）：12 个 gpui-ohos 补丁的清单。
- `maintenance.md`：分层模型（上游 / vendored / herdr 自己的代码）、12 个补丁一句话说明、三条升级路径。
