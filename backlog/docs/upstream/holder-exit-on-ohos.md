# 上游建议：OHOS 上 holder 不要 `process::exit(0)`

## 现象

设备上对嵌入的 core 发 `server.stop`，应用进程以 **SIGABRT** 死掉，
faultlog（`cppcrash-*.log`）里：

```
Reason:Signal:SIGABRT(SI_TKILL)
LastFatalMessage:[appspawn_server.c:69]Unexpected call: exit(0)
Fault thread info: Tid:20484, Name:herdr-holder
#02 libappspawn_helper.z.so(exit+144)
```

## 根因

`crates/herdr-core/src/holder.rs:136`：

```rust
fn exit(&self) -> ! {
    platform::remove_endpoint(&self.socket);
    std::process::exit(0);
}
```

调用链 `server.stop` → `proto::DRAIN`（`:278` 置 `draining`）→ `exit_if_drained()`（`:140`）→ `exit()`。

桌面版没错：holder 是独立进程（`hc hold`），退出就是退出。
但 OHOS 版 holder 是**应用进程里的一个线程**
（`crates/herdr-core/src/runtime.rs:297`，`#[cfg(target_env = "ohos")]` 分支
`std::thread::Builder::new().name("herdr-holder")`），于是这个 `exit(0)` 把宿主应用带走，
OHOS 的 `libappspawn_helper` 把「应用调用 exit」当成致命错误直接 `abort()`。

## 建议

`Holder::exit` 在 `cfg(target_env = "ohos")` 下不要 `process::exit`，改为结束 holder 线程
（保存状态后正常 `return`，或等价的线程退出），并让 `server_stop` 的实现区分
「in-process 持有端」：停止 serve 循环即可，不必连带结束进程。

临时规避（已在我们这一侧落地，不影响上游）：herdr-app 的诊断构建不再发 `server.stop`，
`hc` 桥只放行 `machine` 子命令并用单测钉住。
