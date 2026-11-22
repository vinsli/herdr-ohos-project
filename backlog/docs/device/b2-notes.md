# B2 — 自写最小 GPUI 窗口替换 example UI

> 任务：在真机 HarmonyOS PC 上跑一个**我们自己写的**最小 GPUI 应用（不是 example 的 demo），
> 验证「自写 element 树 + 自写点击/键盘回调」这条路走得通。
>
> 约束（本文件遵守）：不修改 `/Users/zhongyuan.li/Documents/github/gpui-ohos` 的任何文件；
> 新代码全部落在本仓库的 `probe/` + `scripts/build-probe-hap.sh`。

- 日期：2026-11-20
- 设备：`45N0225614000270`（HPR-W72，2in1，API 26）
- 结论：**通过**（见第 7 节证据）

---

## 1. 交付物

| 文件 | 内容 |
| --- | --- |
| `probe/src/lib.rs` | 188 行，自写 UI：标题 + 计数器 + 全宽按钮 + 最后按键行 |
| `probe/Cargo.toml` / `probe/build.rs` | cdylib，依赖 `gpui-ohos`（path `../../gpui-ohos`，`default-features = false`） |
| `probe/ohos/` | 从 `gpui-ohos/example/ohos` 复制并改名的 HAP 工程（bundleName `com.herdr.probe`） |
| `probe/.gitignore` | 排除 `target/`、`dist/`、`ohos/**/build`、`ohos/oh_modules` 等构建产物 |
| `scripts/build-probe-hap.sh` | 325 行，构建→签名→安装→启动→注入点击/按键→抓证据，幂等 |
| `backlog/docs/device/b2-probe-window.jpeg` | 真机截图（count = 2，Last key: a [none]） |
| `backlog/docs/device/b2-hilog.log` | hilog 抓取（含 7 条 `herdr-probe ...` 行） |

---

## 2. 与自己（example）的差异清单

`probe/ohos/` 与 `gpui-ohos/example/ohos/` 的逐文件 diff（排除 build/oh_modules/libs）：

| 文件 | 改动 |
| --- | --- |
| `AppScope/app.json5` | `bundleName: com.example.smoke → com.herdr.probe`，`vendor: ohos-rs → herdr-ohos` |
| `AppScope/resources/base/element/string.json` | `app_name: "GPUI OHOS Example" → "herdr-ohos probe"` |
| `build-profile.json5` | 删掉 example 的 bundle 绑定 `signingConfigs`（旧 material 对 `com.herdr.probe` 无效），改由脚本用 `devecocli signature generate` 重新生成 |
| `entry/oh-package.json5` | 依赖键 `libgpui_demo.so → libherdr_probe.so`（`file:./src/main/ets/types/libherdr_probe`） |
| `entry/src/main/ets/entryability/EntryAbility.ets` | `import * as nativeModule from "libherdr_probe.so"`，`moduleName = "herdr_probe"`，错误文案改为 "herdr probe native module is unavailable" |
| `entry/src/main/ets/pages/Index.ets` | `DefaultXComponent({ moduleName: "herdr_probe" })` |
| `entry/src/main/module.json5` | URL scheme `gpui-demo → herdr-probe`（权限/插件与 example 完全一致，含 READ_PASTEBOARD） |
| `entry/src/main/ets/types/libgpui_demo/ → libherdr_probe/` | 目录改名，`oh-package.json5` 里 name 改为 `libherdr_probe.so`；`Index.d.ts` 由 `ohrs build` 生成 |

另外删除了 `entry/oh-package-lock.json5` 与 `oh_modules/.ohpm/lock.json5`（锁文件里带着旧包名，会挡住改名后的 od/pm 解析）。

> 说明：`ohos-hilog-binding` 的 `log::set_max_level` 只影响 log crate 的全局过滤，真正决定
> 日志能不能落盘的还有 hilog 系统策略，见第 6 节第 5 条。

---

## 3. `probe/src/lib.rs` 结构

```
TAG = "herdr-probe"
ProbeView { count: i32, last_key: Option<String>, focus_handle: FocusHandle, _task: Task<()> }
  render():
    div#probe-root  .size_full().flex().flex_col().gap_4().p_8()
      .bg(rgb(0xf6f7fb)).text_color(rgb(0x18181b))
      .track_focus(&self.focus_handle)
      .on_click(cx.listener(|this, _ev, _window, cx| { this.count += 1; log::info!("{TAG} click event: count={}", this.count); cx.notify(); }))
      .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _window, cx| {
          this.last_key = Some(format!("{} [{}]", ev.keystroke.key, modifiers));
          log::info!("{TAG} key event: key={} key_char={:?} modifiers={} held={}", ...);
          cx.notify(); }))
      ├── "herdr-ohos probe"     (text_size 34, 粗体)
      ├── "{count}"              (text_size 96)
      ├── "Click me (count +1)"  (h 96px, bg 0x2563eb, 白字)
      └── "Last key: ..."        (text_color 0x52525b)
```

`openharmony_app(app)` 入口：`ohos_hilog_binding::log::init_once(Config::default().with_max_level(LevelFilter::Info))`
→ `log::set_max_level(LevelFilter::Info)`（见第 6 节第 5 条）→ 注册 `PermissionBridgePlugin`
→ `Application::with_platform(gpui_ohos::current_platform(app, false))` → `run_embedded`：
记录 `inner_app.content_rect()`（作为点击注入坐标的来源）、`cx.open_window(...)`、`cx.activate(true)`，
并把 `ApplicationHandle` 存进 `thread_local!`，防止被 drop。

用到的 API（全部来自 `gpui-ohos` 公开接口，无需改 upstream）：
`WindowBounds::Windowed` / `Bounds::centered` / `WindowOptions.default`、`div`、`px`、`rgb`、`size`、
`track_focus` + `FocusHandle::focus(window, cx)`、`on_click`、`on_key_down` + `KeyDownEvent`。

---

## 4. `scripts/build-probe-hap.sh` 流程

| 步 | 做什么 |
| --- | --- |
| 1/7 | 环境自检：`hdc list targets`、`ohrs`、`devecocli`、rust target、SDK 版本 |
| 2/7 | `ohrs build --arch arm64 --release`（默认 release：debug 的 .so 是 451 MB，release 23 MB），把 `dist/arm64-v8a/{libherdr_probe.so,libc++_shared.so}` 拷进 `probe/ohos/entry/libs/arm64-v8a/`，`dist/index.d.ts` 拷成 `types/libherdr_probe/Index.d.ts` |
| 3/7 | 校验 `build-profile.json5` 的 targetSdk/compatibleSdk 与 bundleName |
| 4/7 | 没有 `signingConfigs` 就跑 `devecocli signature generate --force --product default`（按 `com.herdr.probe` 生成 material） |
| 5/7 | `hvigorw assembleHap --mode module -p product=default -p buildMode=<mode> --no-daemon` |
| 6/7 | `hdc install -r`；`hilog -b I -T herdr_probe`（临时抬高本 tag 的可记录级别）；`hilog -r` 清缓冲；`aa start -a EntryAbility -b com.herdr.probe`（带 10106102 锁屏重试） |
| 7/7 | 从 hilog 解析 `herdr-probe content rect:` → 算出窗口中心 → `uitest uiInput click` 两次 → `uitest uiInput keyEvent 2017`（KEYCODE_A）→ `snapshot_display` 截图 → `hilog -x` 抓日志 |

选项：`--skip-native`（复用 `probe/dist`）、`--skip-build`（复用已签名 HAP）、`--debug`、`--no-launch`、`--out <dir>`。
`--debug` 而不是 `--release`，因为 `ohrs build` 默认就是 debug（传 `--debug` 会报
`Error: `--debug` is not expected in this context`）。

点击坐标不是猜的：脚本从应用自己打印的 `content rect`（`x=0 y=67 width=2002 height=1268`，
其中 y=67 是 2in1 顶部标题栏）算出中心，再调 `uitest`。

---

## 5. 真机表现

* 窗口正常打开、可点击、可聚焦、能收到键盘事件，**没有动 upstream 一行代码**。
* `content_rect` 是 `2002×1268`，而屏幕是 `3296×2472`（缩放比 ≈ 0.607），说明窗口内容是逻辑像素。
* 键盘：`uitest uiInput keyEvent 2017` 注入的 `A` 被 GPUI 还原成
  `key=a key_char=Some("a") modifiers=none held=false`，`key_char` 有值 → 文本输入路径可用。

---

## 6. 踩过的坑（都会在重新开始时浪费同样时间）

1. **`gpui-pre` 必须锁 0.3.11**。新建 crate 重新解析依赖会拿到 0.3.13，`gpui-ohos` 编译直接失败：
   `E0599 no method named clipped_bounds`、`E0560 struct WindowPromptRequest has no field named level/anchor/appearance`。
   解决办法：`cp gpui-ohos/example/Cargo.lock probe/Cargo.lock`（example 的锁文件才是被验证过的组合）。
2. **debug 构建产物 451 MB**，装一次要几分钟且占存储；脚本默认 release（23 MB）。
3. **`ohrs build --debug` 非法**（默认即 debug），要 release 用 `--release`。
4. **`set -e` 会静默杀死脚本**：`echo "$x" | grep -q "Error Code" && fail ...` 在 grep 找不到时
   返回 1，整脚本退出且无输出；`read -r A B C D < <(...)` 读到空输入同样返回 1。都改成 `if ...; then fail; fi` / `|| true`。
5. **hilog 默认丢掉 INFO（本次最大的坑）**。`ohos_hilog_binding::log::init_once(...with_max_level(Info))` 装好 logger 后，
   `log::info!` 依旧一行不落盘，`log_enabled!(Info)` 都是 `false`——因为该 logger 的 `enabled()`
   委托给系统 `OH_LOG_IsLoggable(domain, tag, prio)`，而设备默认的可记录级别是 WARN。
   解决办法：启动前 `hdc shell hilog -b I -T herdr_probe`（**只抬本 tag，临时配置，重启即失效**）。
   诊断方法：直接打一行 `log::warn!` 配合 `log::log_enabled!` 看是编译期还是运行期被过滤。
6. **`bm dump -n` 别用来判断有没有装上**：参数校验会报 `failed to get information and the parameters may be wrong`，
   不代表没装。用 `hdc shell ps -ef | grep <bundle>` 或直接 `aa start` 的输出判断。
7. **HAP 版本号**：`install -r` 不能降版本，`versionCode` 改动时要 +1（本工程用 1000001）。
8. **`devecocli signature generate` 是按 bundleName 生成 material 的**，换包名必须重跑，否则装上去签名校验失败。

---

## 7. 证据

`hdc shell hilog -x | grep herdr_probe`（完整文件见 `b2-hilog.log`）：

```
11-20 00:06:52.568 50903 50903 I A00000/com.herdr.probe/herdr_probe: herdr-probe ability created
11-20 00:06:52.718 50903 50903 I A00000/com.herdr.probe/herdr_probe: herdr-probe content rect: x=0 y=67 width=2002 height=1268
11-20 00:06:53.028 50903 50903 I A00000/com.herdr.probe/herdr_probe: herdr-probe window created
11-20 00:06:53.039 50903 50903 I A00000/com.herdr.probe/herdr_probe: herdr-probe app activated
11-20 00:07:03.052 50903 50903 I A00000/com.herdr.probe/herdr_probe: herdr-probe click event: count=1
11-20 00:07:04.421 50903 50903 I A00000/com.herdr.probe/herdr_probe: herdr-probe click event: count=2
11-20 00:07:05.746 50903 50903 I A00000/com.herdr.probe/herdr_probe: herdr-probe key event: key=a key_char=Some("a") modifiers=none held=false
```

截图 `b2-probe-window.jpeg`：标题 `herdr-ohos probe`、计数 `2`、蓝色按钮 `Click me (count +1)`、
`Last key: a [none]`。

依赖树（`cargo tree -p gpui-ohos --depth 1`，前 12 行）：

```
gpui-ohos v0.0.1-beta.0 (/Users/zhongyuan.li/Documents/github/gpui-ohos)
├── accesskit_ohos_pre v0.0.2
├── anyhow v1.0.104
├── bytemuck v1.25.2
├── cosmic-text v0.17.2
├── crossbeam-channel v0.5.17
├── etagere v0.2.15
├── futures v0.3.34
├── gpui-pre v0.3.11
├── image v0.25.10
├── itertools v0.14.0
└── log v0.4.34
```

`gpui-ohos` 仓库在 b2 全程保持 `git status` 干净（b1 遗留的
`example/ohos/entry/src/main/ets/types/libgpui_demo/Index.d.ts` 改动与 `oh-package-lock.json5`
已在收尾时还原/删除——它们只是 b1 构建 example 时的产物）。

---

## 8. 结果：通过

**通过。** 自写 GPUI UI 在 2in1 真机上:窗口正常、点击回调有效（count 1→2）、
键盘事件能拿到 `key`/`key_char`/`modifiers`、hilog 可观测、坐标可通过 `uitest` 注入。

对 herdr 的意义：**我们不需要 fork example**，只需要一个 `cdylib` + 一份 HAP 壳工程，
把 `moduleName` 换掉即可；后续 herdr 的 `gpui-pre` 版本一旦对齐，这条链可以原样复用。
唯一需要持续维护的是 `probe/ohos/` 里的那 8 处改名（可脚本化）。

### 成本评估（实测）

| 项 | 数值 |
| --- | --- |
| 手写/复制代码量 | Rust 188 行 + 脚本 325 行 + HAP 壳 8 处 diff |
| 首次原生构建 | release 冷编译 ≈ 4 分钟（含 `gpui-ohos` 全量依赖） |
| 增量构建（只改 `probe/src`） | 1.4–3.1 秒 |
| hvigor 打包 + 签名 | ≈ 40 秒 |
| 安装 + 启动 + 注入 + 抓证据 | ≈ 20 秒 |
| 通过脚本一键复现（`--skip-native`） | ≈ 1 分钟 |
| 本次会话（含踩坑、3 次重建 + 3 次打包） | ≈ 12 分钟（23:56 建 `probe/Cargo.toml` → 00:08 出证据） |
| 摸清后再做一次同类探针 | ≈ 10–15 分钟（其中主要时间在编译） |

token 成本主要在「读 example 的 HAP 工程 + 反复看构建报错」上；真正写代码只占很小一部分。
如果把 `probe/ohos` 作为一个模板固化下来（改名脚本化），下一个探针（b3/b4）的 token 成本可以再降一半以上。
