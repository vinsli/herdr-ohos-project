---
id: TASK-1.3.3
title: 真机连 Mac：machine/space/tab/terminal 与 framed stream 收发
status: Done
assignee: []
created_date: '2026-11-21T03:35:00Z'
updated_date: '2026-11-21T04:59:00Z'
labels: []
dependencies: []
parent_task_id: TASK-1.3
priority: high
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
目标（对应 TASK-1.3 AC1/AC2）：设备上的 Herdr 通过 SSH 连到本机 Mac 上运行的 herdr-core，创建 machine/space/tab/terminal，并在终端里收发数据（framed stream）。

前置：1.3.1、1.3.2 完成；Mac 开启远程登录并在应用里配置该 machine（core 的 ohos_ssh 从应用私有目录读凭据）。
验收：截图（终端里 echo 出内容）+ hilog 里的 framed 帧证据 + 创建对象的 JSON-RPC 记录。
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 1. 设备内嵌 core 启动后完成 machine.add，machine.list 见 name="mac" target="ssh://zhongyuan.li@192.168.3.143:22" host="zhongyuans-mac-mini" version="0.1.21"
- [x] #2 2. terminal.run 在 Mac 上执行并 read 回 herdr-e2e-ok / Darwin arm64 / zhongyuans-Mac-mini.local
- [x] #3 3. terminal.send 的按键在 Mac 上真的被执行（Mac 侧 /tmp/sent-by-device-ok 内容为 sent-by-device）
- [x] #4 4. 对已结束的 terminal.send 被拒时自动降级到新 shell，不 panic
- [x] #5 5. e2e 私钥不入库（git ls-files assets/ohos-e2e 为空）、ohos-e2e feature 默认关闭（default = []）
- [x] #6 6. 设备 hilog 全量 dump 中 panic/abort 计数 0
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
## 结果（2026-11-21，编排者复核）
分支 1.3/ohos-e2e，四个提交：1047b9c（私钥出 git）、4a4c22b（feature 门控的 ssh 探针）、a6072a9（钉住目标机 host key）、093dca9（已存在的 machine 也算 e2e 成功）。

设备侧 hilog（[e2e] 前缀）实证：
- key installed (0600, .ssh 0700, known_hosts pinned)
- machine.add ok name="mac" host="zhongyuans-mac-mini" version="0.1.21"
- terminal.run id=mac/t1 state="live" → read ⇒ herdr-e2e-ok / Darwin arm64 / zhongyuans-Mac-mini.local
- terminal.send 到一个已结束的 terminal 被拒（"t1 has finished"）→ 自动开 shell → terminal.run id=mac/t2 → send ok turn=0 → read ⇒ sent-by-device
- 第二次启动：machine.add already added（machine 配置在 $HERDR_OHOS_ROOT 持久化）

编排者独立复核：
- Mac 侧 `/tmp/sent-by-device-ok` 存在，内容 `sent-by-device`，时间 12:57 —— 设备按键真的在 Mac 上执行了
- `git ls-files assets/ohos-e2e` = 0；`.gitignore:4` = `/assets/ohos-e2e/`；`[features] default = []`、`ohos-e2e = []`
- 文档 backlog/docs/device/1.3-e2e-remote.md（166 行）

## 注意
当前设备上装的那个 HAP 是带 --features ohos-e2e 构建的，因此 **这个 HAP 里嵌着 e2e 私钥**（仅开发机、开发模式设备）。任何要发给别人的包必须不带该 feature；1.2 的正式构建路径（不带 feature）不受影响。

## 遗留
- AC1/AC2 的 UI 层（space/tab 在界面里出现）仍要等 1.5；本任务只证 OS 层链路。
- terminal.send 到已结束的 terminal 会「自动开新 shell」，这是 core 的行为，1.4/1.5 的 UI 需要处理这种隐式替换（否则用户以为接着用旧终端）。
<!-- SECTION:NOTES:END -->
