# 上游建议：OpenHarmony 上 holder 不要 `process::exit`

**仓库**：herdr-core（`crates/herdr-core/src/holder.rs`、`crates/herdr-core/src/runtime.rs`）
**影响**：在 OpenHarmony 应用里，`server.stop` 会让**整个应用进程** SIGABRT，而不是只结束 core。

## 现象（设备实测）

设备 `45N0225614000270`（HarmonyOS 7.0.0.115，2in1）上，通过 RPC 发 `server.stop`：

```
Reason:Signal:SIGABRT(SI_TKILL)
LastFatalMessage:[appspawn_server.c:69]Unexpected call: exit(0)
Fault thread info:
Tid:20484, Name:herdr-holder
#02 libappspawn_helper.z.so(exit+144)
#03 … libherdr_app.so
```

faultlog 完整文件：`cppcrash-com.herdr.app-20020207-20261122123146522.log`
（取法：`hdc file recv /data/log/faultlog/faultlogger <本地目录>`，shell 里 `ls` 是 Permission denied，但 recv 可以）。

## 根因

`crates/herdr-core/src/holder.rs:136`：

```rust
fn exit(&self) -> ! {
    platform::remove_endpoint(&self.socket);
    std::process::exit(0);
}
```

调用链：`server.stop` → holder 收到 `proto::DRAIN`（`:278` 置 `draining`）→ `exit_if_drained()`（`:140`）→ `Holder::exit()`。

桌面版这是对的：holder 是独立进程（`client::spawn_detached(&paths, &["hold", …])`）。
OpenHarmony 版 holder 是**应用进程里的一个线程**（`runtime.rs:295-305`，`#[cfg(target_env = "ohos")]` 分支
`std::thread::Builder::new().name("herdr-holder".into()).spawn(...holder::run...)`），
而 appspawn 的 `libappspawn_helper` 把应用调用 `exit()` 当成致命错误，直接 `abort()`。

## 建议改法

1. `Holder::exit` 不要无条件 `process::exit`，按平台分派：

```rust
fn exit(&self) -> ! {
    platform::remove_endpoint(&self.socket);
    #[cfg(target_env = "ohos")]
    {
        // The holder is a thread of the application here: ending it must end
        // this thread only. The caller (`holder::run`) returns and its accept
        // loop falls out with it.
        std::thread::exit(0)      // 或把 exit() 改成返回 Result，让 run() 收尾
    }
    #[cfg(not(target_env = "ohos"))]
    std::process::exit(0)
}
```

2. 更彻底的做法是把 `exit()` 的返回类型从 `!` 改成 `Result<(), …>`，让 `holder::run` 自然收尾
   （`exit_if_drained` 的调用点只有三处：`RELEASE`、`DRAIN`、`supervise` 的收尾），
   这样 in-process 与独立进程两种宿主都能正确处理。

3. `server_stop` 的语义建议在文档里写明：它结束的是 **serve loop**，
   而不是承载它的宿主（桌面宿主的 holder 会跟着退出，OHOS 宿主不该）。

## 测试建议

在 `holder` 的单元测试里加一条平台无关的断言：`draining` 且 `terms` 为空时，
holder 的收尾**不得**调用 `std::process::exit`（可以注入一个 `exit_fn: Box<dyn Fn()>` 或用一个返回值表示），
这样 CI 上就能捕获「在 in-process 宿主里退出整个进程」的回归。
