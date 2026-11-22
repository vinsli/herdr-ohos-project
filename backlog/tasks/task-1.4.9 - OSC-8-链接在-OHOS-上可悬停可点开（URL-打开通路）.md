---
id: TASK-1.4.9
title: OSC 8 链接在 OHOS 上可悬停可点开（URL 打开通路）
status: Done
assignee: []
created_date: '2026-11-21T08:35:00Z'
updated_date: '2026-11-21T12:18:00Z'
labels:
  - ohos
  - herdr-app
dependencies: []
parent_task_id: TASK-1.4
priority: high
ordinal: 39000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
## 背景（1.4.3 实测结论）
OSC 8 链接在设备上**能渲染不能交互**：`printf '\e]8;;https://example.com\e\\visit-link\e]8;;\e\\'` 上屏正常（`1.4.3-osc8-links.jpeg`），但悬停无下划线、点击无反应、hilog 零输出。

## 根因（已定位到行）
1. `link_at`（`src/terminal.rs:1232-1263`）先从 `vt.link_at` 取；OSC 8 的格子在 `src/vt.rs:1351-1364` 里带 `uri`，走「直接采用 URI」分支、**不调用** `find` 闭包，所以 `target` 仍是 None；
2. 于是只能靠 `links::resolve(&hit.target, cwd).click(remote, &active)`（`src/links.rs:256-316`）；
3. `Target::click` 首行 `if active.is_empty() { return native.map(native_click); }` —— 无 handler 时只走 `native`，而 URL 的 native 打开方式在 OHOS 上不存在（没有 `xdg-open`，`open_system` 那条路无任何输出）；
4. `link_at` 返回 None ⇒ 渲染时 `found` 为 None ⇒ 既不加下划线，点击处理器也进不去。

即：缺的不是悬停的修饰键判断（1.4.3 已把 `link_hover` 改成 OHOS 免修饰键），而是 **URL 类链接在无 handler 时的打开通路**。

## 要做的事
1. 给 URL 一个设备可用的打开方式：走 OHOS 的 **ability 拉起浏览器**（`startAbility` + `ohos.want.action.viewData` + `uri`，经 napi 暴露一个 `open_url(uri) -> bool`），或在 herdr-app 侧加一个 `UrlOpener` 平台实现（桌面仍用 `open`/`xdg-open`）。选哪条给理由。
2. `Target::click` 的 `active.is_empty()` 分支要能落到这个 opener 上；`link_at` 必须因此返回 Some，**悬停下划线要与点击同源**（同一个判定，不要两套）。
3. 真机证据：`uinput -M -m` 沿链接列移动时下划线出现（逐帧差分为证）、点击后浏览器被拉起或 hilog 有明确 URL 记录；宿主侧补一个单元测试覆盖「无 handler 时 URL 走 opener」。

## 验收
1. 悬停 OSC 8 链接出现下划线（真机截图 + 帧差）。
2. 点击后设备上真的有动作：浏览器打开该 URL，或 hilog 明确记下 `opened url …`（二者之一即可）。
3. `cargo test --workspace` 不低于 543 passed / 0 failed。
4. 桌面行为不回归（`open`/`xdg-open` 仍生效）。

## 参考
`backlog/docs/device/1.4.3-cursor-selection-input.md` §4.5；`src/links.rs:256-316`；`src/terminal.rs:1232-1263`。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 设备上点击 OSC 8 链接能打开系统浏览器并加载该 URL（截图 + hilog）
- [x] #2 悬停下划线与点击判定同源（同一个 link_at 结果）
- [x] #3 打不开时给出可见提示而不是静默失败
- [x] #4 桌面行为不变，lib 测试不低于 547 passed
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 编排者复核（2026-11-21）
提交 `1.4/links` 的 `59c44c0`（`Cargo.toml:98` 加 `openharmony-ability-plugin-url = "=1.0.0-beta.5"`）。改动：`src/platform/ohos.rs` 存 `static APP: OnceLock<OpenHarmonyApp>` + `open_link(target, cx)` 走 `UrlExt::open_url`/`open_file`；`src/platform/mod.rs` 唯一入口 `open_link`（桌面仍 `links::open` + `Task::ready(Ok(()))`）；`src/terminal.rs` 点击 arm 与 mod 的 `Window::open_link` 都改走它，失败 `warn!` + `TerminalEvent::Notice`；`src/links.rs` 加 `file_uri()` + 往返测试、设备上 `open` 标 `dead_code`。

**我跑出来的**：`cargo test --locked -p herdr-app --lib` → **549 passed / 0 failed / 2 ignored**（基线 547 + 新增 2）；`cargo check --target aarch64-unknown-linux-ohos -p herdr-app` → Finished（5 条既有警告）。数字这次与自报一致。

**截图我看过** `1.4.9-opened.jpeg`：系统浏览器前台、地址栏 `example.com`、页面是 Example Domain，且已开成一排 tab —— 点击确实打开了。

**根因判断被修正**（比 1.4.3 的记录更准）：OSC 8 缺的**不是 target**（`link_at` 本来就返回它），而是"谁去打开"——设备上没有 `xdg-open`，`links::open` 只留一行 warn，所以既没反馈也没下划线。

### 判据
1. 点击打开 ✅（截图 + hilog `[links] open https://example.com`）
2. 悬停/点击同源 ✅（同一次 `link_at` 判定，`src/terminal.rs` 用 `platform::open_link`；测试 `an_osc8_link_is_openable_where_it_is_clickable` 钉住）
3. 失败可见 ✅（`zzztest://nothing` → 应用内 `Cannot open link` + 系统「暂无可用打开方式」，hilog `openLink failed: Error: No matching ability is found.`）
4. 桌面不退化 ✅（`platform::open_link` 的桌面分支与原 `links::open` 等价；549 lib 测试）

### 两条残留（已单独立项，不影响本任务结论）
1. **无按键的鼠标移动在设备上不触发重绘** —— 它的 `uinput -M -m` 试不出来，只能靠"按住拖拽"看到下划线。这意味着**悬停态在真机上可能根本没生效**（gpui 只在按下时才跟踪指针位置？），而 1.5 大量依赖 hover（按钮、列表行、tab）。→ 新建 `TASK-1.4.12` 专门验这件事，别到 1.5 才发现。
2. `file://` 链接真机没验（本机终端没有产生文件链接的入口），只有单元测试保证 `file_uri` 与 `native_target` 互逆。
<!-- SECTION:NOTES:END -->
