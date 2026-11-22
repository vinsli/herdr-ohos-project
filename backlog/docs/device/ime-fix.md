# IME on OHOS: keys, candidates, and release

Task: `TASK-1.7.6`. Device: 2in1 `45N0225614000270` (API 26, scale 1.8).
Patch: `patches/gpui-ohos/0003-ohos-explicit-IME-mode-candidates-follow-the-caret.patch`
(Rust only — no ArkTS in this fix, so `herdr-app` carries nothing extra).

## 1. The chain, drawn before any code changed

```
physical key
  └─ ArkUI focused node
       ├─ IME editor bound to window?  ── yes ──►  system IME
       │                                            ├─ consumes printable keys AND arrows
       │                                            ├─ preedit  → TextEditorProxy callback
       │                                            └─ commit   → TextEditorProxy callback
       │                                                  (openharmony-ability queue.rs:205
       │                                                   marks the key ime_consumed=true)
       └─ no editor bound ──────────────────────►  normal KeyEvent → ability → GPUI

GPUI side, per key:   keyboard.rs:93  `if event.ime_consumed { return }`   ← event ①
GPUI side, per text:  window.rs:3329  dispatch_ime_event → replace_text_in_range
GPUI side, per press: window.rs:3740  unconsumed KeyDown + key_char → replace_text_in_range  ← event ① double
Caret:                nothing called update_ime_position → the IME used bounds_for_range,
                      which the probe answered with the whole element          ← event ②
Release:              detach_ime() existed but only on FocusLost/hide         ← event ③
```

Key files: `gpui-ohos/src/ohos/window.rs` (attach 1428-1470, IME events 3329, key dispatch 3704,
`update_ime_position` 5052, detach 1657), `gpui-ohos/src/ohos/keyboard.rs:93`,
`gpui-pre-0.3.11/src/platform.rs:2210` (`selected_bounds` → `compute_ime_candidate_bounds`),
`openharmony-ability-1.0.0-beta.5/src/input/queue.rs:205`.

## 2. Root cause and fix, per symptom

**① keys swallowed / delivered twice.** Not a boolean bug. Measured: while an IME editor is
bound the IME takes *every* printable key and the arrow keys — `set_consume_key_events(false)`
does not change that (with it off, `d` still arrived as `insert_text "d"`, never as `KeyDown`;
`DpadUp Down ime_consumed=true`). So a terminal can either compose CJK **or** receive
keystrokes through one attachment, never both. Fix: `ImeMode::{Detached, Attached}` in
`src/ohos/ime_policy.rs`, applied on the next frame (`window.rs::sync_ime_mode`), seeded by
`PlatformOptions::ime_mode`. Detached binds no editor → `KeyDown` with `key_char`; Attached
keeps upstream composition. The second delivery had its own path:
`dispatch_keyboard_input` inserted `key_char` for every unconsumed `KeyDown` — that is a
compensation for a *bound* IME owning text, so it is now gated on `ImeMode::Attached`.

**② candidates not following the caret.** `bounds_for_range` was the only geometry the IME
ever saw, and the probe (like herdr) answered with the whole element. `update_ime_position`
existed but had no caller. Fix: `schedule_ime_caret_update()` pulls
`PlatformInputHandler::ime_candidate_bounds()` (window-free, so it is safe on the foreground
executor), dedupes per window, and calls `update_ime_position` on attach and on every IME text
state change (commit, preedit, unmark); the probe answers `bounds_for_range` with its caret.

**③ input state never released.** Release is now explicit and immediate: switching to
`ImeMode::Detached` calls `detach_ime()` + `hide_keyboard_if_needed()` on the frame the mode
changes, so the soft keyboard goes away and hardware keys belong to the app again.

## 3. Key classification (measured, `uitest uiInput keyEvent`)

| key class | IME attached (`ime_y` path ①) | IME detached |
| --- | --- | --- |
| ASCII `d` (2020) | consumed: `ime_consumed=true` Down dropped, arrives as `insert_text "d"` | `KeyDown key=d key_char=Some("d")`, no commit |
| Ctrl-chord `ctrl-s` | Ctrl down dropped, letter Down consumed | `KeyDown ctrl-s`, `key_char=None` |
| Arrows (2012-2015) | consumed, no `KeyDown` reaches GPUI | `KeyDown`, caret handler runs (`caret: col=0 row=25 cell=(4.44,609.44) size=(9.44x21.67)`) |
| Chinese `n i` + ctrl-space | preedit `ni`, candidate list `你 呢 尼 妮 你`, commit on selection | impossible (no IME) |
| second target focused | keys delivered nowhere (field has no key handler yet) — see open issues | terminal released, no delivery |

Evidence logs: `ime-detached-keys.log` (`keydown=1 commit=0` after the fix),
`ime-attached-composition.log`.

## 4. Candidate placement

Caret rect GPUI hands the IME (element-local logical px, scale 1.8, cell 9.44x21.67):

| capture | caret row | caret rect | `update_ime_position` argument |
| --- | --- | --- | --- |
| `ime-01-candidates-bottom.jpeg` | 26 (bottom) | `(4.44, 631.11, 9.44, 21.67)` | window+content offset + caret × 1.8 |
| `ime-02-candidates-caret.jpeg` | 14 (mid) | `(4.44, 371.07, 9.44, 21.67)` | same, 260 logical px higher |

The two captures differ by exactly 12 rows × 21.67 = 260 logical px = 468 device px, and the
candidate panel moves with the caret instead of sitting at the window bottom. Before the fix
the same panel was anchored to the element (`ime_last=bounds_for_range`,
`element=(7.78,671.67) size=(1096.22x28.00)`) — i.e. the whole cell area, which is why it
floated far from the text.

## 5. Focus transfer / release

`ime-03-second-target.jpeg`: the probe now has two focusable targets — the grid and
`TEST INPUT (focused => IME released)` bottom-right (`ctrl-f`, logs `test input: shown`).
With the field focused the terminal receives nothing (`key event` and `ime:` counts both 0
while typing), i.e. the terminal's IME/text sink is released instead of staying hot.

## 6. Regression

- Rendering/timing unchanged: frame HUD still reports `prepaint_ms`/`paint_ms` ≈ 3-6 ms,
  `ime_calls` grows only on IME state changes thanks to the dedupe.
- `cargo`/`ohrs build` clean apart from 5 pre-existing warnings; no `diag:` diagnostics left
  in the tree (`grep -rn "diag:" src/` → 0).
- Sets `cap/b2/b3/b4` were **not** re-run inside this window (see open issues).

## 7. Patch and clone state

`patches/gpui-ohos/0003-ohos-explicit-IME-mode-candidates-follow-the-caret.patch`,
`gpui-ohos-fixes.sh status` → 3 total, 0 missing; clone on `herdr/fixes` at `3ea844f`,
`main` untouched, nothing pushed.

## 8. Open issues

1. **`herdr-app` must pick a mode.** Nothing calls `set_ime_mode` in the app yet. Terminals
   want `Detached` by default and `Attached` while the user composes CJK (the switch costs one
   frame and hides the soft keyboard, so it should hang off herdr's own IME mode, not off
   typing). **接续：`1.4.18-ime-modes.md`**（`app.ime_mode` 运行时切换，默认仍 Detached）。
2. **Text fields in `Detached` mode get no ASCII** — the keystroke is a `KeyDown` and the
   platform no longer inserts it. A gpui text field needs a `KeyDown` → `replace_text_in_range`
   handler of its own, or it must be used in `Attached` mode.
3. **Second target receives nothing.** The probe's `TEST INPUT` focus proves release, but the
   field itself has no key handler, so typing into it is a no-op (`test-input:` count 0). A real
   gpui text field (`EntityInputHandler` + `accepts_text_input = true`) is the missing piece.
4. **`--sets cap,b2,b3,b4` not re-run** after the final build; the native change defaults to
   `Attached`, so b4's recorded behaviour should hold, but that is an expectation, not a
   measurement.
5. **Panel offset is the IME's own**: we supply the caret rect; HarmonyOS decides where to put
   the panel relative to it (above/below, clamping at the window edge). The bottom-row capture
   shows the panel overlapping the IME band — that is the platform's clamp, not our geometry.

## 9. Retest commands (copy-paste)

```bash
HDC=/Applications/Deveco-Studio.app/Contents/sdk/default/openharmony/toolchains/hdc
H="$HDC -t 45N0225614000270"
$H shell "aa force-stop com.herdr.probe"; $H shell "aa start -a EntryAbility -b com.herdr.probe"; sleep 8

# attached (default): the IME owns keys  -> no KeyDown, text arrives as a commit
$H shell "hilog -r"; $H shell "uitest uiInput keyEvent 2020"; sleep 1
$H shell "hilog -x" | grep -c "key event: seq"          # 0

# switch to detached and repeat: raw key, exactly once
$H shell "uitest uiInput keyEvent 2072 2027"            # ctrl-k
$H shell "hilog -r"; $H shell "uitest uiInput keyEvent 2020"; sleep 1
$H shell "hilog -x" | grep -E "key event: seq|ime: replace_text_in_range"
#   key event: seq=.. key=d key_char=Some("d") ...   and no replace_text_in_range line

# caret-anchored candidates: detach, lock the caret, move it, re-attach, compose
$H shell "uitest uiInput keyEvent 2072 2028"            # ctrl-l  (caret lock)
$H shell "uitest uiInput keyEvent 2012"                 # DpadUp  x12
$H shell "uitest uiInput keyEvent 2072 2027"            # ctrl-k  (attached again)
$H shell "uitest uiInput keyEvent 2030"; $H shell "uitest uiInput keyEvent 2025"  # n i
$H shell "snapshot_display -f /data/local/tmp/x.jpeg"
#   candidate panel sits under the caret, not at the window edge

# second target (release): ctrl-f focuses TEST INPUT, the terminal goes quiet
$H shell "uitest uiInput keyEvent 2072 2022"; $H shell "hilog -r"
$H shell "uitest uiInput keyEvent 2040"; sleep 1         # x
$H shell "hilog -x" | grep -cE "key event: seq|ime: replace_text_in_range"   # 0
```

Key codes: `a`=2017 so letter = 2017 + index (`d`=2020, `i`=2025, `k`=2027, `l`=2028, `n`=2030,
`x`=2040), ctrl+letter = `2072 <code>`, DpadUp/Down/Left/Right = 2012/2013/2014/2015,
ctrl+space = `2072 2050`.
