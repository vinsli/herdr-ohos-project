# 上游建议：VT formatter 也发 OSC 8（恢复 scrollback 时链接丢失）

## 现象

herdr 的终端重开视图（远端 attach、或 core 重启后恢复本地终端）时，滚出去的旧行里
原本可点、带下划线的 OSC 8 链接变成纯文本。同一屏里新打印的链接正常。

## 根因（两处，都在 `paint()` 之下）

1. `crates/ghostty-vt/src/lib.rs::paint(history)` 把滚动区用
   `self.format(ffi::FORMAT_VT, Some(&sel), false)` 输出，第三个参数是 extras，
   也就是 `ScreenExtra.hyperlink` 关；活动屏幕那一半用的是 `true`。
2. 即使把这一位打开也没用 —— libghostty 的 VT formatter 明确不发 OSC 8
   （`src/terminal/formatter.zig`）：

```zig
// Hyperlink state
hyperlink: {
    // We currently only emit hyperlinks for HTML. In the
    // future we can support emitting OSC 8 hyperlinks for
    // VT output as well.
    if (comptime emit != .html) break :hyperlink;
```

实测：给 `format_with` 加 `links` 参数、`ScreenExtra.hyperlink = extras || links`，
`paint()` 滚动区分支传 `true`，回放字节里仍然只有 `AAAA\r\nline-0…`，没有 `]8;;`。
（测试 `a_repaint_keeps_the_link_on_the_lines_it_pushes_into_the_scrollback` 失败即证。）

## 建议

- libghostty：在 VT 输出里按 `self.extra.hyperlink` 发 OSC 8（`hyperlink.zig` 已有
  `lookupHyperlink` 与 `id`，HTML 那条分支可以照搬，只差 `break :hyperlink` 的条件）。
- herdr-core：`paint()` 的滚动区分支把 extras 换成「只要 hyperlink 的那一档」
  （现在 extras 一词同时控制 cursor/style/modes/title，不能直接置真）。

两边都到位后，herdr-app 侧一行都不用改：`vt.rs` 的 `hyperlink_uri`/`link_at` 直接问网格。
