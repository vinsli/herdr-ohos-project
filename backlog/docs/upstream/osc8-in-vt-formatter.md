# 上游建议：VT formatter 也发 OSC 8

**仓库**：ghostty（libghostty）/ herdr-core 的 vendored copy
**影响**：herdr 在「远端终端重新 attach」「core 重启后恢复屏幕」这些需要**重绘字节**的路径上，链接行全部退化成纯文本。

## 现象

终端里 `printf '\033]8;;https://x\033\\LINK\033]8;;\033\\\n'` 出来的行：
当前会话正常（下划线、可点），但 `aa force-stop` + 重启（或任何触发重绘的场景）之后，
滚动区里的那一行不再有下划线、点击无反应，活动屏幕里新打印的一行仍然正常。

## 根因

`src/terminal/formatter.zig:1483-1488`：

```zig
// Hyperlink state
hyperlink: {
    // We currently only emit hyperlinks for HTML. In the
    // future we can support emitting OSC 8 hyperlinks for
    // VT output as well.
    if (comptime emit != .html) break :hyperlink;
```

而 `ScreenExtra.hyperlink`（`formatter.zig:626-628`，注释 "Emit current hyperlink state using OSC 8 sequences"）
因此只对 HTML 生效。于是任何走 `FORMAT_VT` 的重绘路径都拿不到 `ESC ] 8 ;;`。

herdr 侧的具体调用点（`herdr-core/crates/ghostty-vt/src/lib.rs`）：

- `paint(history)` 的滚动区分支：`self.format(ffi::FORMAT_VT, Some(&sel), false)` —— 这一支把历史行推给新 viewer，
  链接就是在这里丢的；
- `replay()`（core 重启后恢复 kept screen）：`self.format(ffi::FORMAT_VT, None, false)` —— 同样丢。

实测（把第三参数 extras 改成 true 也无用）：在 `crrates/ghostty-vt` 里给 `ScreenExtra.hyperlink` 传 true 后，
`paint(20)` 的字节是 `…\x1b[H\x1b[2JAAAA\r\nline-0\r\n…`，`AAAA` 在、`]8;;` 不在。

## 建议改法

在 formatter 的 VT 分支里补 hyperlink 状态机（HTML 已有的那段逻辑可以复用，只是输出目标换成 OSC 8）：

- 单元格 hyperlink id 变化时：先 `ESC ] 8 ;; ST`（结束旧的），再 `ESC ] 8 ; <params> ; <uri> ST`（开始新的）；
- 行尾/选择区结束时收尾，避免跨行泄漏；
- `id=` 参数仅在内部 id 需要跨重绘稳定时输出（OSC 8 允许省略，接收端按 uri 归并）。

## 测试建议

在 `ghostty-vt` 里加一条与 `a_replay_carries_the_text_and_colors_but_not_the_programs_modes_or_title`
平行的用例：

```rust
let mut t = Terminal::new(40, 6, 1 << 20);
t.write(b"\x1b]8;;https://example.com/lnk\x1b\\AAAA\x1b]8;;\x1b\\\r\n");
for i in 0..8 { t.write(format!("line-{i}\r\n").as_bytes()); }
let text = String::from_utf8_lossy(&t.paint(20)).into_owned();
assert!(text.contains("]8;;https://example.com/lnk"), "{text:?}");
```

（这条用例在我方分支上是**失败**的，正是本建议要修的点。）
