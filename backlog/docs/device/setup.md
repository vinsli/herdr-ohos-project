# 把未修改的 gpui-ohos example 装到真机 HarmonyOS PC — 环境与步骤实录

> 任务：把**未修改**的 gpui-ohos example 打包安装到真机 HarmonyOS PC，看到窗口。
> 这是移植工作的全局 go/no-go——`ohrs` 工具链能不能用、HAP 能不能装、signing 会不会卡死、
> 2in1 设备上窗口能不能真的起来。
>
> 约束（本文件遵守）：不修改 `gpui-ohos/src` 与 `gpui-ohos/example/src` 的任何 Rust 代码；
> 只改被 gitignore 的本地模板文件（`example/ohos/AppScope/app.json5`、`example/ohos/build-profile.json5`）、
> 签名配置，以及新增脚本。

- 日期：2026-11-19
- 设备：`45N0225614000270`（HPR-W72，2in1）
- 结论：见文末「结果」

---

## 1. 环境清单（实测）

| 项 | 值 | 怎么得到的 |
| --- | --- | --- |
| 设备型号 / 类型 | HPR-W72 / **2in1** | `hdc shell param get const.product.name`; `const.build.characteristics` |
| 系统 / 运行时 API | HarmonyOS `7.0.0.115(SP11C00E100R12P5)`，**API 26** | `param get const.ohos.fullname` / `const.ohos.apiversion` |
| UDID | `F6CB0BF3931F007A1F5E8C5FEA1D72366A78AB39F4380E6CA7948E6B520607F8` | `hdc shell bm get -u` |
| hdc | `/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/toolchains/hdc` | `find` |
| DevEco Studio | 6.1.1.280 | `Contents/Resources/product-info.json` |
| DevEco 自带 **SDK** | **API 24**（HarmonyOS 6.1.1，`6.1.1.125`） | `Contents/sdk/default/sdk-pkg.json` |
| hap 构建 | `Contents/tools/hvigor/bin/hvigorw` | — |
| node / ohpm | `Contents/tools/node`（v18.20.1）/ `Contents/tools/ohpm/bin` | — |
| JRE（打包必需） | `Contents/jbr/Contents/Home`（java 21.0.8） | `java -version` |
| Rust | rustup 1.29.3，工具链 **nightly-2026-11-12**，target `aarch64-unknown-linux-ohos` | `rustup toolchain list` |
| `ohrs` | **1.5.0**（`cargo install ohrs`，crates.io 可达） | `ohrs --version` |
| `devecocli` | 1.3.0-stable（`/opt/homebrew/bin/devecocli`，已 `auth login`） | `devecocli --version` |
| 签名材料 | `~/.ohos/config/default_smoke_*.{p12,cer,p7b}`，bundleName `com.example.smoke`，绑定本机 device-id | `ls ~/.ohos/config` |

> **关键差异**：真机跑 API 26，本机 IDE 只带 **API 24** SDK。这一条决定了下面第 4 节的全部麻烦。

`OHOS_NDK_HOME` 是 `ohrs doctor` 硬要求的：

```bash
export OHOS_NDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony
```

---

## 2. 原生模块（`ohrs`）构建

```bash
# 只装一次
curl https://sh.rustup.rs -sSf | sh -s -- -y --default-toolchain nightly --profile minimal --no-modify-path
~/.cargo/bin/rustup toolchain install nightly-2026-11-12 --profile minimal
~/.cargo/bin/rustup target add aarch64-unknown-linux-ohos --toolchain nightly-2026-11-12
~/.cargo/bin/cargo install ohrs      # -> ohrs 1.5.0

# 每次构建
cd /Users/zhongyuan.li/Documents/github/gpui-ohos/example
export PATH="$HOME/.cargo/bin:$PATH"
export OHOS_NDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony
export RUSTUP_TOOLCHAIN=nightly-2026-11-12
OHOS_DEVICE_TYPE=desktop sh scripts/build-native.sh --release
```

`example/scripts/build-native.sh` 做三件事：`ohrs build --arch arm64`、
把 `dist/arm64-v8a/{libgpui_demo.so,libc++_shared.so}` 拷进 `ohos/entry/libs/arm64-v8a/`、
把 `dist/index.d.ts` 写进 `ohos/entry/src/main/ets/types/libgpui_demo/Index.d.ts`。

**结果（成功）**：`Finished in 1m52s`，产出
`example/dist/arm64-v8a/libgpui_demo.so`（24,078,768 B，`ELF 64-bit LSB shared object, ARM aarch64`）
+ `libc++_shared.so`。原样拷贝进了 HAP 工程，没有改一行 Rust。

### 2.1 工具链选型：试了 4 个版本，只有 1 个能过

gpui-ohos 仓库**没有** `rust-toolchain` 固定版本、也没有 CI 配置，所以版本得自己撞：

| 工具链 | 结果 |
| --- | --- |
| nightly 1.102.0 (2026-11-18) | ❌ ICE：`rustc_monomorphize/src/mono_checks/abi_check.rs:302:21: llvm.* function must use extern "llvm-intrinsic"`（编 `pathfinder_geometry`）；`rustc -Z help` 里没有关掉 abi-check 的开关 |
| stable 1.94.0 | ❌ `error[E0658]: use of unstable library feature cold_path`（编 `gpui-pre`，gpui-pre 0.3.11 来自 crates.io） |
| nightly-2026-11-01 (1.101.0) | ❌ `error[E0391]: cycle detected when computing when scheduler::executor::TaskState needs async drop` |
| **nightly-2026-11-12** | ✅ 通过 |

结论：`RUSTUP_TOOLCHAIN=nightly-2026-11-12` 是这台机器上可复现的组合，已写进脚本。

---

## 3. HAP 工程前置：`example/ohos/` 的模板文件

`example/ohos/AppScope/app.json5` 与 `example/ohos/build-profile.json5` 是 **gitignore 的本地文件**，
仓库里只有 `*.template.json5`。模板里写死 API 26：

```json5
// build-profile.template.json5
"targetSdkVersion": "7.0.0(26)",
"compatibleSdkVersion": "7.0.0(26)",
```

先复制模板（不改仓库文件）：

```bash
cd example/ohos && cp -n AppScope/app.template.json5 AppScope/app.json5 && cp -n build-profile.template.json5 build-profile.json5
```

### 3.1 官方 CLI 直接否决

```bash
$ devecocli check compat versions
Error: ... detected DevEco Studio version is 6.1.1.280. The minimum required version is 26.0.0.810
```

`devecocli build`（带 `7.0.0(26)`）：

```
ERROR: 00303082 Configuration Error
Unable to find the compatibleSdkVersion 7.0.0(26) in SDK Manager.
At file: /Users/zhongyuan.li/Documents/github/gpui-ohos/example/ohos/build-profile.json5
BUILD FAILED in 765 ms
```

即：**没有 API 26 SDK 就没有官方路径**。

---

## 4. 阻塞点：API 24 SDK 编不过 API 26 的插件（以及绕法）

把版本降到 `6.1.1(24)`（本机唯一可用的 SDK）后，`devecocli build` 给出真正的拦路虎：

```
ERROR: 10505001 ArkTS Compiler Error
Property 'zLevelAboveParentLoosened' does not exist on type 'SubWindowOptions'.
At File: .../oh_modules/@ohos-rs+ability@1.0.0-beta.5/oh_modules/@ohos-rs/ability/src/main/ets/window/WindowManager.ets:1798:25
COMPILE RESULT:FAIL {ERROR:2 WARN:67}
```

看插件源码，这段是**有运行时版本守卫**的：

```ts
if (deviceInfo.sdkApiVersion >= 26 && opts.independent === true) {
  windowOptions.zLevelAboveParentLoosened = true;   // WindowManager.ets:1798
}
```

也就是说：真机（API 26）运行时这个字段真实存在，插件也只在 API≥26 才用它；
**缺的仅仅是 API 24 的 `@ohos.window.d.ts` 里没有这个属性**。`SubWindowOptions` 全 SDK 只出现在
`ets/api/@ohos.window.d.ts`。

### 4.1 排查过、确认不可行的路径（别再试）

- DevEco 目录里没有可脚本化的 sdkmanager/GUI 下载器；`~/Downloads/devecostudio-mac-arm-6.1.1.280.zip` 就是当前版本。
- 社区打包的官方 command-line-tools 26.0.0.201（<https://github.com/oheco/command-line-tools>）里
  SDK 26 的 platform 是 **`ohos-arm64`（HarmonyOS ELF）**，macOS 跑不了；Huawei 下载页是 JS 壳，mac 直链要登录授权。
- `devecocli` 没有 SDK 下载子命令。

### 4.2 采用的方案：类型 shim SDK（只补一行类型声明）

`/tmp/ohos-sdk-shim/default/openharmony/` = 真 SDK 的**符号链接农场** + 唯一差值：
`ets/api/@ohos.window.d.ts` 在 `interface SubWindowOptions {` 后插入一行

```ts
/** Local shim: present on API-26 runtime, missing from API-24 typings. */
zLevelAboveParentLoosened?: boolean;
```

三个必须注意的点（都踩过）：

1. `ets/build-tools` 必须**真拷贝**（`cp -a`，约 300 MB）。ets-loader 按自身 realpath 反推 api 目录，
   如果 `build-tools` 是符号链接，它会回到未被改动的那份 SDK，报错一模一样。
2. `default/sdk-pkg.json` 与 `ets/oh-uni-package.json` 必须拷贝（hvigor 读它们判版本）。
3. 改过 SDK 后要 `rm -rf example/ohos/.hvigor/cache`（`project-config.json` 缓存了 `sdkPath`）。

然后用 **hvigorw 直跑**（`devecocli build` 会覆盖 `DEVECO_SDK_HOME`，绕不过去）：

```bash
cd example/ohos
export NODE_HOME=/Applications/DevEco-Studio.app/Contents/tools/node
export PATH="$NODE_HOME/bin:$PATH"
export DEVECO_SDK_HOME=/tmp/ohos-sdk-shim
export JAVA_HOME=/Applications/DevEco-Studio.app/Contents/jbr/Contents/Home   # 不设会报 00308018 "Unable to locate a Java Runtime"
/Applications/DevEco-Studio.app/Contents/tools/hvigor/bin/hvigorw \
  assembleHap --mode module -p product=default --no-daemon
```

→ `BUILD SUCCESSFUL`，产出 `entry/build/default/outputs/default/entry-default-signed.hap`（18,772,165 B）。

> 真实 API 26 SDK 到手后，`GPUI_HAP_SDK_26=1 DEVECO_SDK_HOME=<真 SDK> scripts/build-example-hap.sh` 走原始配置，
> shim 不再需要。shim 只影响**编译期类型**，不改任何运行期代码。

---

## 5. 签名、bundleName、权限

### 5.1 签名材料是现成的

`~/.ohos/config/` 已有 `default_smoke_*.{p12,cer,p7b}`（bundleName `com.example.smoke`，
绑定 device-id `45N0225614000270`，有效期 2026-11-19 ~ 2027-11-19）。
口令被 devecocli 加密过（`storePassword`/`keyPassword` 为 `0000001b...2fc9…` 形式），直接抄进
`build-profile.json5` 的 `signingConfigs` 即可被 hvigor 解出来，**不需要**明文口令。

### 5.2 bundleName / versionCode

`AppScope/app.json5` 改成 `bundleName: "com.example.smoke"`（与 p7b 绑定一致），
`versionCode: 1 → 1000001`。否则安装报：

```
code:9568263 error: install version downgrade
```

### 5.3 权限 ACL（真踩）

```
code:9568289 error: install failed due to grant request permissions failed.
PermissionName: ohos.permission.READ_PASTEBOARD
```

`example/entry/src/main/module.json5` 申请了受限权限 `READ_PASTEBOARD`，而 smoke 的 p7b 里 `acls: {}`。
**不能删权限**（那是仓库文件），正确做法是让签名材料带上 ACL：

```bash
cd example/ohos && devecocli signature generate --force --product default
# Note: You are applying for restricted ACL permissions: READ_PASTEBOARD ...
# Signature generation completed successfully.
```

它会按 module.json5 的申请重新签发 p7b（ACL 自动加入）并回写 `build-profile.json5` 的 `signingConfigs`。
重新 build + `hdc install -r` → **`msg:install bundle successfully.`**

---

## 6. 安装成功之后

```bash
hdc install -r entry/build/default/outputs/default/entry-default-signed.hap
# msg:install bundle successfully.

hdc shell "aa start -a EntryAbility -b com.example.smoke"
```

第一次尝试被设备锁屏挡住（不是构建问题）：

```
Error Code:10106102  Error Message:The device screen is locked during the application launch, unlock screen failed.
Error cause: The current mode is developer mode, and the screen cannot be unlocked automatically
```

解锁后重跑即可（脚本支持 `--skip-native --skip-build` 只做安装/启动/取证）。

取证命令：

```bash
hdc shell hilog -r
hdc shell "aa start -a EntryAbility -b com.example.smoke"
hdc shell "snapshot_display -f /data/local/tmp/b1.jpeg" && hdc file recv /data/local/tmp/b1.jpeg backlog/docs/device/b1-example-window.jpeg
hdc shell hilog -x | grep -iE "com.example.smoke|gpui|EGL|wgpu|render|napi" | tail -400 > backlog/docs/device/b1-hilog.log
```

---

## 7. 一条命令复现（`scripts/build-example-hap.sh`）

把上面 2→6 全部固化：

```bash
scripts/build-example-hap.sh                # 全流程：原生 → HAP → 安装 → 启动 → 截图 + hilog
scripts/build-example-hap.sh --skip-native   # 复用 dist/ 里的 .so
scripts/build-example-hap.sh --skip-native --skip-build --no-launch

# 可选
--release            构建 release HAP
--out <dir>          证据目录（默认 backlog/docs/device）
--bundle <name>      覆盖 bundleName
GPUI_HAP_SDK_26=1    使用真实 API-26 SDK（DEVECO_SDK_HOME 指向它），不建 shim
```

脚本内含：环境变量、原生构建（含 `RUSTUP_TOOLCHAIN` 固定）、模板拷贝与版本改写、shim SDK 构建
（幂等）、签名材料检查（缺失则 `devecocli signature generate`）、hvigor 构建、安装、启动、截图、hilog 过滤。

---

## 8. 结果

（见下节「设备上实际看到什么」）

---

## 9. 无人值守：熄屏 / 锁屏 实测（2026-11-19，去掉锁屏密码后）

在设备**有**锁屏密码时：`aa start` 直接失败
```
Error Code:10106102 The device screen is locked during the application launch
The current mode is developer mode, and the screen cannot be unlocked automatically
```
`power-shell wakeup` 只能亮屏，解锁必须人输入密码 —— 自动化走不通。

去掉锁屏密码后（设置 → 生物识别和密码 → 关闭锁屏密码），实测结论：

| 场景 | 命令 | 结果 |
| --- | --- | --- |
| 熄屏 25s（出现锁屏壁纸+时钟，无密码框） | `aa start -a EntryAbility -b com.example.smoke` | `start ability successfully` → **窗口直接可见**（锁屏被自动带过） |
| 熄屏 30s + 完整脚本 `--skip-native --skip-build` | `scripts/build-example-hap.sh` | 装→起→截图，截图里就是我们的窗口，全程无人工 |
| `power-shell suspend` + `power-shell wakeup` | — | 只影响亮/灭屏，不乱序 |

结论：**不需要手动 wakeup，也不需要 swipe**；`aa start` 自身会把设备唤醒并越过无密码锁屏。
脚本里仍保留 `10106102` 的兜底分支（`power-shell wakeup` + `uitest uiInput dircFling 2 1000` 上滑 + 重试一次），
用于哪天设备又设了密码时给出明确失败信息而不是静默拍一张桌面。
注意：`uitest uiInput swipe/drag` 用**物理像素**坐标，写死坐标会随分辨率失效，兜底改用 `dircFling <direction>`（0左1右2上3下）。
