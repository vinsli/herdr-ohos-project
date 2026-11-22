#!/usr/bin/env bash
# build-probe-hap.sh — build, sign, install and launch OUR OWN minimal GPUI UI
# (probe/) on the HarmonyOS PC (2in1) device, then drive it with injected input
# and capture evidence (screenshot + hilog).
#
# This is the b2/b3 counterpart of scripts/build-example-hap.sh: same toolchain,
# same SDK shim, same signing flow — but the sources are ours (probe/), not the
# upstream example. gpui-ohos/ is *not* edited in place: our fixes live on the
# `herdr/fixes` branch of that clone and are mirrored as patches under
# patches/gpui-ohos/ (see scripts/gpui-ohos-fixes.sh — this script refuses to
# build the native module when a patch is missing from the checked-out tree).
#
# Three evidence sets exist, selected with --sets (default: b4).
#   b2  window plumbing: content rect, click/key echo, screenshot+hilog
#   b3  fixed-cell grid: alignment, colours, scroll, emoji (needs the debug
#       layer toggled and several consecutive frames)
#   b4  input chain: keyboard matrix, IME commit, mouse buttons/wheel, resize
# Each set writes its own files and never touches another set's evidence, so a
# re-run of b4 cannot silently overwrite the accepted b2/b3 screenshots.
#
# ---------------------------------------------------------------------------
# PRECONDITIONS  (see backlog/docs/device/setup.md)
# ---------------------------------------------------------------------------
#  * DevEco Studio 6.1.1 at /Applications/DevEco-Studio.app
#  * rustup toolchain nightly-2026-11-12 + target aarch64-unknown-linux-ohos
#  * ohrs 1.5.0, devecocli logged in (signing material generation)
#  * an UNLOCKED device (`hdc list targets`)
#
# API LEVEL: this machine has only the API-24 SDK while the device runs API-26.
# Same workaround as b1: a *type-shim* SDK root (/tmp/ohos-sdk-shim) adds the
# single missing `zLevelAboveParentLoosened` property to @ohos.window.d.ts.
# Set GPUI_HAP_SDK_26=1 with DEVECO_SDK_HOME pointing at a real API-26 SDK to
# skip the shim.
#
# Usage:
#   scripts/build-probe-hap.sh [options]
#     --skip-native   reuse probe/dist/arm64-v8a artifacts
#     --skip-build    reuse the existing signed HAP (install + launch only)
#     --no-launch     stop after install
#     --debug         build in debug mode (default: release — a debug .so is ~450 MB)
#     --out <dir>     evidence dir (default backlog/docs/device)
#     --plumbing-prefix <name>   evidence prefix for the window/event set (default: probe)
#     --capability    short for --sets cap: build, install, launch, toggle the
#                     capability page (`c`), screenshot it and dump the per-row
#                     hilog lines to <out>/capability-{page.jpeg,hilog.log}
#     --sets <list>   comma-separated evidence sets to run: cap,b2,b3,b4 or all
#                     (default: b4 — earlier sets are historical evidence and
#                     are only regenerated when asked for explicitly)
#
# Everything is idempotent: re-running rebuilds, reinstalls (-r), relaunches,
# re-injects the click/key events and overwrites the evidence files.

set -euo pipefail

# ---------------------------------------------------------------- configuration
DEVECO_HOME="${DEVECO_HOME:-/Applications/DevEco-Studio.app/Contents}"
SDK_ROOT_DEFAULT="$DEVECO_HOME/sdk"
HDC="${HDC:-$DEVECO_HOME/sdk/default/openharmony/toolchains/hdc}"
NODE_HOME="$DEVECO_HOME/tools/node"
HVIGORW="$DEVECO_HOME/tools/hvigor/bin/hvigorw"
OHPM_BIN="$DEVECO_HOME/tools/ohpm/bin"
JAVA_HOME_DEFAULT="$DEVECO_HOME/jbr/Contents/Home"

REPO_DIR="${REPO_DIR:-/Users/zhongyuan.li/Documents/github/herdr-ohos-project}"
PROBE_DIR="$REPO_DIR/probe"
OHOS_DIR="$PROBE_DIR/ohos"
LIB_NAME="herdr_probe"
OUT_DIR="$REPO_DIR/backlog/docs/device"
# Prefix for the window/event evidence set. Was hardcoded "b2", so every later
# probe run silently overwrote the b2 screenshots with the current build's UI.
PLUMBING_PREFIX="${PLUMBING_PREFIX:-probe}"
RUST_TOOLCHAIN="${RUST_TOOLCHAIN:-nightly-2026-11-12}"
SHIM_SDK="${SHIM_SDK:-/tmp/ohos-sdk-shim}"
BUNDLE="com.herdr.probe"

OHOS_VERSION_26="7.0.0(26)"
OHOS_VERSION_FALLBACK="6.1.1(24)"

SKIP_NATIVE=0
SKIP_BUILD=0
DO_LAUNCH=1
BUILD_MODE="release"
SETS="${SETS:-b4}"

while [ $# -gt 0 ]; do
  case "$1" in
    --skip-native) SKIP_NATIVE=1 ;;
    --skip-build)  SKIP_BUILD=1 ;;
    --no-launch)   DO_LAUNCH=0 ;;
    --debug)       BUILD_MODE="debug" ;;
    --out)         OUT_DIR="$2"; shift ;;
    --plumbing-prefix) PLUMBING_PREFIX="$2"; shift ;;
    --sets)        SETS="$2"; shift ;;
    --capability)  SETS="cap" ;;
    -h|--help)     sed -n '1,64p' "$0"; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
  shift
done

log()  { printf '\n\033[1;36m==> %s\033[0m\n' "$*"; }
fail() { printf '\n\033[1;31mFAILED: %s\033[0m\n' "$*" >&2; exit 1; }

set_enabled() { # set_enabled <b2|b3|b4>
  [ "$SETS" = "all" ] && return 0
  case ",$SETS," in *",$1,"*) return 0 ;; esac
  return 1
}

mkdir -p "$OUT_DIR"

# ------------------------------------------------------------------ environment
log "toolchain environment"
export PATH="$HOME/.cargo/bin:$NODE_HOME/bin:$OHPM_BIN:$PATH"
export JAVA_HOME="${JAVA_HOME:-$JAVA_HOME_DEFAULT}"
export DEVECO_SDK_HOME="${DEVECO_SDK_HOME:-$SDK_ROOT_DEFAULT}"
export OHOS_NDK_HOME="${OHOS_NDK_HOME:-$SDK_ROOT_DEFAULT/default/openharmony}"
export RUSTUP_TOOLCHAIN="$RUST_TOOLCHAIN"

command -v ohrs >/dev/null 2>&1 || fail "ohrs not found (cargo install ohrs)"
[ -x "$HDC" ]     || fail "hdc not found at $HDC"
[ -x "$HVIGORW" ] || fail "hvigorw not found at $HVIGORW"
[ -x "$JAVA_HOME/bin/java" ] || fail "no JRE at $JAVA_HOME (hap packaging needs it)"
"$HDC" list targets | grep -q . || fail "no device: hdc list targets is empty"

# ------------------------------------------------------------- SDK selection
sdk_is_26() {
  local root="$1"
  [ -f "$root/default/sdk-pkg.json" ] || return 1
  grep -q '"apiVersion": *"26"' "$root/default/sdk-pkg.json" 2>/dev/null
}

build_shim_sdk() {
  local real="$1" shim="$SHIM_SDK"
  local ver="${2:-$SDK_ROOT_DEFAULT}"
  if [ -f "$shim/default/openharmony/ets/api/@ohos.window.d.ts" ] &&
     grep -q zLevelAboveParentLoosened "$shim/default/openharmony/ets/api/@ohos.window.d.ts"; then
    echo "$shim"; return 0
  fi
  log "building shim SDK root at $shim (API-24 SDK + API-26 SubWindowOptions typings)"
  rm -rf "$shim"
  mkdir -p "$shim/default/openharmony/ets/api"
  [ -d "$real/default/hms" ] && ln -s "$real/default/hms" "$shim/default/hms"
  cp "$real/default/sdk-pkg.json" "$shim/default/sdk-pkg.json"
  local d f b
  for d in js native previewer toolchains; do
    [ -e "$real/default/openharmony/$d" ] && ln -s "$real/default/openharmony/$d" "$shim/default/openharmony/$d"
  done
  for f in "$real"/default/openharmony/ets/*; do
    b="$(basename "$f")"
    case "$b" in api|oh-uni-package.json|build-tools) continue ;; esac
    ln -s "$f" "$shim/default/openharmony/ets/$b"
  done
  cp "$real/default/openharmony/ets/oh-uni-package.json" "$shim/default/openharmony/ets/oh-uni-package.json"
  # build-tools must be a real copy: ets-loader resolves the api dir relative to
  # its own realpath, so a symlink would send it back to the untouched SDK.
  cp -a "$real/default/openharmony/ets/build-tools" "$shim/default/openharmony/ets/build-tools"
  for f in "$real"/default/openharmony/ets/api/*; do
    b="$(basename "$f")"
    [ "$b" = "@ohos.window.d.ts" ] && continue
    ln -s "$f" "$shim/default/openharmony/ets/api/$b"
  done
  python3 - "$real/default/openharmony/ets/api/@ohos.window.d.ts" \
           "$shim/default/openharmony/ets/api/@ohos.window.d.ts" <<'PY'
import sys
src, dst = sys.argv[1], sys.argv[2]
s = open(src).read()
marker = '    interface SubWindowOptions {'
add = marker + """
        /** Local shim: present on API-26 runtime, missing from API-24 typings. */
        zLevelAboveParentLoosened?: boolean;"""
if 'zLevelAboveParentLoosened' not in s:
    s = s.replace(marker, add, 1)
open(dst, 'w').write(s)
PY
  echo "$shim"
}

if [ "${GPUI_HAP_SDK_26:-0}" = "1" ] && sdk_is_26 "$DEVECO_SDK_HOME"; then
  OHOS_SDK_VERSION="$OHOS_VERSION_26"
  export DEVECO_SDK_HOME
  log "using real API-26 SDK: $DEVECO_SDK_HOME ($OHOS_SDK_VERSION)"
else
  if sdk_is_26 "$DEVECO_SDK_HOME"; then
    log "API-26 SDK detected at $DEVECO_SDK_HOME — using it directly"
    OHOS_SDK_VERSION="$OHOS_VERSION_26"
    export DEVECO_SDK_HOME
  else
    echo "WARNING: no API-26 SDK found under ${DEVECO_SDK_HOME}; falling back to the"
    echo "         API-24 SDK + type-shim build ($OHOS_VERSION_FALLBACK)."
    export DEVECO_SDK_HOME="$(build_shim_sdk "$SDK_ROOT_DEFAULT")"
    OHOS_SDK_VERSION="$OHOS_VERSION_FALLBACK"
  fi
fi
echo "DEVECO_SDK_HOME=$DEVECO_SDK_HOME  sdkVersion=$OHOS_SDK_VERSION"

# ------------------------------------------------------- 2. native module build
# probe/ compiles gpui-ohos *by path*, so the clone must carry our patches
# (patches/gpui-ohos/*.patch on branch herdr/fixes). Upstream `main` is pristine
# by policy, and building against it silently reintroduces every fixed bug.
if [ "$SKIP_NATIVE" -eq 0 ]; then
  "$REPO_DIR/scripts/gpui-ohos-fixes.sh" check
  log "2/8 building native module with ohrs ($BUILD_MODE)"
  # ohrs defaults to a debug cargo build; `--release` is its own flag.
  if [ "$BUILD_MODE" = "release" ]; then
    ( cd "$PROBE_DIR" && ohrs build --arch arm64 --release )
  else
    ( cd "$PROBE_DIR" && ohrs build --arch arm64 )
  fi
else
  log "2/8 skipped (--skip-native)"
fi
SO="$PROBE_DIR/dist/arm64-v8a/lib${LIB_NAME}.so"
[ -f "$SO" ] || fail "native build output missing at $SO"
file "$SO" | grep -q aarch64 || fail "native module is not aarch64"

mkdir -p "$OHOS_DIR/entry/libs/arm64-v8a"
cp "$SO" "$PROBE_DIR/dist/arm64-v8a/libc++_shared.so" "$OHOS_DIR/entry/libs/arm64-v8a/"
cp "$PROBE_DIR/dist/arm64-v8a/lib${LIB_NAME}.so" \
   "$OHOS_DIR/entry/libs/arm64-v8a/lib${LIB_NAME}.so"
# strip the trailing blank line ohrs leaves in index.d.ts (sed -i portable form)
sed -e '${/^$/d;}' "$PROBE_DIR/dist/index.d.ts" \
  > "$OHOS_DIR/entry/src/main/ets/types/lib${LIB_NAME}/Index.d.ts"

# ------------------------------------------------------- 3. project configuration
log "3/8 checking HAP project configuration"
( cd "$OHOS_DIR"
  # BSD cp -n exits 1 when the destination exists, which kills `set -e` on re-runs.
  [ -f AppScope/app.json5 ] || cp AppScope/app.template.json5 AppScope/app.json5
  [ -f build-profile.json5 ] || cp build-profile.template.json5 build-profile.json5
)
python3 - "$OHOS_DIR/build-profile.json5" "$OHOS_SDK_VERSION" <<'PY'
import re, sys
path, version = sys.argv[1], sys.argv[2]
s = open(path).read()
s = re.sub(r'"targetSdkVersion":\s*"[^"]*"', f'"targetSdkVersion": "{version}"', s)
s = re.sub(r'"compatibleSdkVersion":\s*"[^"]*"', f'"compatibleSdkVersion": "{version}"', s)
s = re.sub(r"targetSdkVersion:\s*'[^']*'", f"targetSdkVersion: '{version}'", s)
s = re.sub(r"compatibleSdkVersion:\s*'[^']*'", f"compatibleSdkVersion: '{version}'", s)
open(path, 'w').write(s)
print("build-profile.json5: targetSdk/compatibleSdk =", version)
PY

BUNDLE=$(python3 -c "import re;print(re.search(r'\"bundleName\":\s*\"([^\"]+)\"', open('$OHOS_DIR/AppScope/app.json5').read()).group(1))")
[ "$BUNDLE" = "com.herdr.probe" ] || fail "unexpected bundleName: $BUNDLE"
echo "bundleName=$BUNDLE"

# ---------------------------------------------------------------- 4. signing
log "4/8 ensuring signing configuration (bundle-bound, regenerated for $BUNDLE)"
if grep -q 'signingConfigs' "$OHOS_DIR/build-profile.json5"; then
  echo "signingConfigs already present in build-profile.json5"
else
  echo "no signingConfigs — asking devecocli to generate material (needs: devecocli auth login)"
  ( cd "$OHOS_DIR" && devecocli signature generate --force --product default )
fi
grep -q '"signingConfig": *"default"' "$OHOS_DIR/build-profile.json5" ||
grep -q "signingConfig: *'default'" "$OHOS_DIR/build-profile.json5" ||
python3 - "$OHOS_DIR/build-profile.json5" <<'PY'
import sys
p = sys.argv[1]; s = open(p).read()
if '"signingConfig"' not in s and "signingConfig:" not in s:
    s = s.replace('"name": "default",\n        "targetSdkVersion"',
                  '"name": "default",\n        "signingConfig": "default",\n        "targetSdkVersion"', 1)
    s = s.replace("name: 'default',\n        targetSdkVersion",
                  "name: 'default',\n        signingConfig: 'default',\n        targetSdkVersion", 1)
    open(p, 'w').write(s)
PY

# ------------------------------------------------------------- 5. build + install
if [ "$SKIP_BUILD" -eq 0 ]; then
  log "5/8 building HAP (hvigor assembleHap, product=default, $BUILD_MODE)"
  ( cd "$OHOS_DIR"
    "$HVIGORW" assembleHap --mode module -p product=default -p buildMode="$BUILD_MODE" --no-daemon
  )
else
  log "5/8 skipped (--skip-build)"
fi
HAP="$OHOS_DIR/entry/build/default/outputs/default/entry-default-signed.hap"
[ -f "$HAP" ] || fail "signed HAP not produced at $HAP"
ls -l "$HAP"

log "installing $HAP"
"$HDC" install -r "$HAP"

if [ "$DO_LAUNCH" -eq 0 ]; then
  log "done (installed only)"
  exit 0
fi

# --------------------------------------------- 6. launch + injected interaction
log "6/8 launching EntryAbility"
# hilog's default loggable level drops INFO records, so the probe's own lines would never
# be written. Raise it for OUR tag only (temporary; hilog resets this on reboot). This has
# to happen BEFORE the launch, otherwise the early lifecycle lines are already lost.
"$HDC" shell "hilog -b I -T herdr_probe" >/dev/null 2>&1 ||
  echo "WARNING: could not raise hilog level for tag herdr_probe"
"$HDC" shell hilog -r >/dev/null 2>&1 || true
set +e
START_OUT=$("$HDC" shell "aa start -a EntryAbility -b $BUNDLE" 2>&1)
set -e
echo "$START_OUT"
if echo "$START_OUT" | grep -q "10106102"; then
  # Lock screen blocks launch. Wake the display and swipe the lock screen away.
  # This only succeeds when the device has no passcode (a code cannot be entered by hdc).
  log "device is locked; attempting wakeup + swipe unlock"
  "$HDC" shell "power-shell wakeup" >/dev/null 2>&1 || true
  sleep 2
  "$HDC" shell "uitest uiInput swipe 1600 2200 1600 600 300" >/dev/null 2>&1 || true
  sleep 2
  set +e
  START_OUT=$("$HDC" shell "aa start -a EntryAbility -b $BUNDLE" 2>&1)
  set -e
  echo "$START_OUT"
fi
if echo "$START_OUT" | grep -q "Error Code"; then
  fail "ability did not start (device locked or launch denied); unlock the device, then re-run with --skip-native --skip-build"
fi

sleep 8
"$HDC" shell ps -ef 2>/dev/null | grep -i "$BUNDLE" | grep -v grep | head -3 || echo "(process not found)"

# The app logs its own content rect, so every injection point is computed from
# the app rather than guessed from a screenshot. Physical pixels, as injected.
content_rect() {  # echoes "<x> <y> <w> <h>"
  local line
  line=$("$HDC" shell hilog -x 2>/dev/null | grep "herdr-probe content rect" | tail -1 || true)
  echo "content rect line: ${line:-<none>}" >&2
  printf '%s' "$line" | sed -n 's/.*x=\([0-9-]*\) y=\([0-9-]*\) width=\([0-9]*\) height=\([0-9]*\).*/\1 \2 \3 \4/p'
}

read_rect() {  # sets RX RY RW RH CLICK_X CLICK_Y
  read -r RX RY RW RH < <(content_rect) || true
  if [ -z "${RW:-}" ]; then
    echo "WARNING: could not parse content rect; falling back to the display size"
    RX=0; RY=0
    RW=$("$HDC" shell "hidumper -s RenderService -a screen" 2>/dev/null |
          sed -n 's/.*curMode: *\([0-9]*\)x\([0-9]*\).*/\1/p' | head -1)
    RH=1600
    [ -n "${RW:-}" ] || { RW=2560; RH=1600; }
  fi
  CLICK_X=$(( RX + RW / 2 ))
  CLICK_Y=$(( RY + RH / 2 ))
  echo "content rect: x=$RX y=$RY w=$RW h=$RH  click point=${CLICK_X},${CLICK_Y}"
}
read_rect

restart_app() { # clean slate: kills any extra window the previous stage opened
  "$HDC" shell "aa force-stop $BUNDLE" >/dev/null 2>&1 || true
  sleep 1
  "$HDC" shell "aa start -a EntryAbility -b $BUNDLE" >/dev/null 2>&1 || true
  sleep 4
  read_rect
}

# --------------------------------------- 6.5/9 capability page evidence
# One visual feature per render API on a single page, one hilog line per row.
# The page is a hotkey (`c`), so this phase reuses the same window as B2: click
# to focus, kill the IME client (Ctrl-I) so printable keys arrive as KeyDown,
# then press `c`.
if set_enabled cap; then
log "cap: capability page -> $OUT_DIR/capability-page.jpeg"
"$HDC" shell "power-shell wakeup" >/dev/null 2>&1 || true
"$HDC" shell "uitest uiInput click $CLICK_X $CLICK_Y" >/dev/null 2>&1 || true
sleep 1
"$HDC" shell "uitest uiInput keyEvent 2072 2025" >/dev/null 2>&1 || true   # ctrl-i: IME off
sleep 1
"$HDC" shell "uitest uiInput keyEvent 2019" >/dev/null 2>&1 ||           # KEYCODE_C
  fail "uitest keyEvent c failed"
sleep 2
"$HDC" shell "snapshot_display -f /data/local/tmp/cap.jpeg" >/dev/null 2>&1 ||
  fail "snapshot_display failed"
"$HDC" file recv /data/local/tmp/cap.jpeg "$OUT_DIR/capability-page.jpeg" >/dev/null 2>&1 ||
  fail "could not pull /data/local/tmp/cap.jpeg"
ls -l "$OUT_DIR/capability-page.jpeg" | sed 's/^/    /'
"$HDC" shell hilog -x 2>/dev/null |
  grep -E "herdr-probe capability|herdr-probe frame" | tail -300 \
  > "$OUT_DIR/capability-hilog.log" || true
echo "capability rows logged: $(grep -c 'capability' "$OUT_DIR/capability-hilog.log" || true)"
# The capability page exercises `open_window`, so from here on a *second* window
# owns the input focus and every later injected key/click would vanish with no
# error. Restart instead of trying to close it.
restart_app
else
  log "cap skipped (cap not in --sets $SETS)"
fi

# ------------------------------------------------- 7/9 b2 window plumbing
if set_enabled b2; then
log "7/9 injecting click + key events, then capturing $PLUMBING_PREFIX evidence"
"$HDC" shell "uitest uiInput click $CLICK_X $CLICK_Y" || fail "uitest click failed"
sleep 1
# A second click proves the counter really increments per event.
"$HDC" shell "uitest uiInput click $CLICK_X $CLICK_Y" || fail "uitest click failed"
sleep 1
# KEYCODE_A = 2017 in OpenHarmony's keycode table; a plain key with no modifiers.
"$HDC" shell "uitest uiInput keyEvent 2017" || fail "uitest keyEvent failed"
sleep 2

"$HDC" shell "snapshot_display -f /data/local/tmp/b2.jpeg" 2>&1 | tail -1
"$HDC" file recv /data/local/tmp/b2.jpeg "$OUT_DIR/$PLUMBING_PREFIX-window.jpeg" 2>&1 | tail -1
"$HDC" shell hilog -x 2>/dev/null | grep -iE "herdr-probe|herdr_probe|$BUNDLE" \
  | tail -400 > "$OUT_DIR/$PLUMBING_PREFIX-hilog.log" || true
else
  log "7/9 skipped (b2 not in --sets $SETS)"
fi

# -------------------------------------------------- 8/9 b3 fixed-cell evidence
# Everything below is about the grid, not the window: one still frame with the
# debug overlay off, one with it on (1 device px cell borders, heavy every ten
# columns), and five consecutive frames one second apart for the scroll/tearing
# judgement.
if set_enabled b3; then
log "8/9 capturing b3 grid evidence"

snap() { # snap <local name>
  local out="$1"
  "$HDC" shell "snapshot_display -f /data/local/tmp/b3.jpeg" >/dev/null 2>&1 ||
    fail "snapshot_display failed"
  "$HDC" file recv /data/local/tmp/b3.jpeg "$OUT_DIR/$out" >/dev/null 2>&1 ||
    fail "could not pull /data/local/tmp/b3.jpeg"
  ls -l "$OUT_DIR/$out" | sed 's/^/    /'
}

debug_state() { # prints true/false/unknown — the app logs every toggle
  "$HDC" shell hilog -x 2>/dev/null | grep -o "debug layer: \(true\|false\)" |
    tail -1 | awk '{print $3}'
}

# KEYCODE_D = 2020. `d` toggles the cell-border debug layer. The current state is
# read back from the log, so re-running this script does not flip it by accident.
set_debug() { # set_debug <true|false>
  local want="$1" i
  for i in 1 2 3; do
    [ "$(debug_state)" = "$want" ] && return 0
    "$HDC" shell "uitest uiInput keyEvent 2020" >/dev/null 2>&1 ||
      fail "uitest keyEvent 2020 failed"
    sleep 2
  done
  [ "$(debug_state)" = "$want" ] ||
    fail "could not set the debug layer to $want (last state: $(debug_state))"
}

set_debug false
sleep 2                       # one 1 s tick, so the frame on screen is fresh
snap b3-grid.jpeg

set_debug true
sleep 2
snap b3-grid-debug.jpeg

set_debug false
sleep 2
# Five consecutive frames: the app advances exactly one line per second, so these
# are five different scroll positions (each ~1 s of work apart).
for i in 01 02 03 04 05; do
  snap "b3-scroll-$i.jpeg"
  [ "$i" = 05 ] || sleep 1
done

"$HDC" shell hilog -x 2>/dev/null | grep -iE "herdr-probe|herdr_probe|$BUNDLE" \
  > "$OUT_DIR/b3-hilog.log" || true
# Keep only what the report cites, so the file stays reviewable.
grep -E "herdr-probe (metrics|fit|font choice|font resolved|glyph|grid|col=|frame |debug layer|key event|click event|content rect|window)" \
  "$OUT_DIR/b3-hilog.log" > "$OUT_DIR/b3-hilog.filtered.log" || true
mv "$OUT_DIR/b3-hilog.filtered.log" "$OUT_DIR/b3-hilog.log"
else
  log "8/9 skipped (b3 not in --sets $SETS)"
fi

# ------------------------------------------------------- 9/9 b4 input evidence
# Five things are exercised here, matching the B4 acceptance criteria:
#   AC1 keyboard — a matrix of printable keys, chords, arrows, F-keys and
#       navigation keys, each injected twice so stability is provable.
#   AC2 IME — text typed into the focused window; the probe implements
#       EntityInputHandler, so committed/preedit text must reach it.
#   AC3 mouse — left click (absolute), right/middle buttons and the wheel.
#   AC4 resize — a user drag on the window edge AND a programmatic
#       Window::resize (the `g` key), each followed by a screenshot.
#   AC5 is the written matrix in backlog/docs/device/input-matrix.md.
if set_enabled b4; then
log "9/9 capturing b4 input evidence (keyboard matrix, IME, mouse, resize)"
read_rect
B4_INJ="$OUT_DIR/b4-injection.log"
: > "$B4_INJ"
# The startup lines (content rect, chosen font, cell metrics) are the baseline
# every later reflow is compared against, so keep them before wiping the buffer.
"$HDC" shell hilog -x 2>/dev/null | grep -iE "herdr-probe" \
  | grep -E "(content rect|font choice|font resolved|fit:|metrics:|window )" \
  > "$OUT_DIR/b4-startup.log" || true
echo "baseline lines: $(wc -l < "$OUT_DIR/b4-startup.log")"

# The device ships a 512 K app log buffer, which is smaller than one B4 run
# (hundreds of ime: lines), so the keyboard matrix at the start of the stage was
# silently overwritten before collection. 16 M is the platform maximum.
"$HDC" shell "hilog -G 16M" >/dev/null 2>&1 ||
  echo "WARNING: could not grow the hilog buffer; early lines may be lost"
echo "hilog buffer: $("$HDC" shell hilog -g 2>/dev/null | head -1 | tr -d '\r')"
# Start from an empty log buffer so the transcript below belongs to this run.
"$HDC" shell hilog -r >/dev/null 2>&1 || true
sleep 1

# The app never sees the raw OpenHarmony keycode (gpui converts it to a
# Keystroke inside the platform), so the injected code is recorded here and
# annotated onto the matching log line by sequence number at the end.
note() { printf '%s\n' "$*" >> "$B4_INJ"; }

key() {  # key <label> <keycode...>
  local label="$1"; shift
  note "key label=$label ohos_keycodes=$*"
  "$HDC" shell "uitest uiInput keyEvent $*" >/dev/null 2>&1 ||
    fail "uitest keyEvent $label ($*) failed"
  sleep 1
}

b4_snap() {  # b4_snap <local name>
  local out="$1"
  "$HDC" shell "snapshot_display -f /data/local/tmp/b4.jpeg" >/dev/null 2>&1 ||
    fail "snapshot_display failed"
  "$HDC" file recv /data/local/tmp/b4.jpeg "$OUT_DIR/$out" >/dev/null 2>&1 ||
    fail "could not pull /data/local/tmp/b4.jpeg"
  ls -l "$OUT_DIR/$out" | sed 's/^/    /'
}

# The app's content rect is not the window: on 2in1 the window carries a title
# bar and a border, so the resize grip has to come from the window manager.
window_rect() {  # echoes "<x> <y> <w> <h>" of the probe window, physical px
  # The table row looks like:
  #   probe0 0 35263 130 1 102 0 113 0 [ 665 361 1441 1014 ] [ 0 0 ] [ 1 1 0.5 0.5 ]
  # The first bracketed quad is the window rect; a greedy sed would take the
  # last one (the scale/pivot quad), so the fields are walked instead.
  "$HDC" shell "hidumper -s WindowManagerService -a '-a'" 2>/dev/null |
    awk '$1 ~ /^probe/ { for (i = 1; i <= NF; i++) if ($i == "[") { print $(i+1), $(i+2), $(i+3), $(i+4); exit } }'
}

# Injection needs SCREEN coordinates, but the app's own content rect is
# window-relative (x=0, y=<title bar>), so the window manager's rect is the
# authority for where the window actually is.
read -r WX WY WW WH < <(window_rect) || true
if [ -n "${WW:-}" ]; then
  ACX=$(( WX + WW / 2 )); ACY=$(( WY + WH / 2 ))
else
  echo "WARNING: could not read the window rect; falling back to the content rect"
  WX=0; WY=0; WW=$RW; WH=$RH
  ACX=$CLICK_X; ACY=$CLICK_Y
fi
echo "probe window: x=$WX y=$WY w=$WW h=$WH  injection point=${ACX},${ACY}"
note "window rect x=$WX y=$WY w=$WW h=$WH (WindowManagerService)"

# Focus is taken, not assumed: a launch can land behind the soft keyboard of a
# previous run, and a window that is not focused silently drops every key. The
# check uses Escape because it is the one key nothing can consume.
ensure_focus() {
  local try
  for try in 1 2 3; do
    "$HDC" shell "uitest uiInput keyEvent 2070" >/dev/null 2>&1 || true
    sleep 1
    note "focus click x=$ACX y=$ACY (try $try)"
    "$HDC" shell "uitest uiInput click $ACX $ACY" >/dev/null 2>&1 || true
    sleep 1
    "$HDC" shell "uitest uiInput keyEvent 2070" >/dev/null 2>&1 || true
    sleep 1
    if "$HDC" shell hilog -x 2>/dev/null | grep -q "keystroke=escape"; then
      echo "focus confirmed by an escape key event (try $try)"
      return 0
    fi
  done
  echo "WARNING: the probe window never received a key event — the keyboard"
  echo "         matrix below will be empty; unlock the device and re-run."
  return 0
}
ensure_focus

# --- AC1 keyboard. Keycodes are OpenHarmony's (see input-matrix.md); every key
# is injected twice and both passes must log an identical key=/modifiers=/
# key_char= triple, which is the stability criterion for this AC.
# The text-input client is switched OFF first (Ctrl-I): while it is registered
# the platform may hand printable keys to the IME instead of the view, which is
# exactly the behaviour the control pass further down measures.
note "toggle: ctrl-i (2072 2025) -> text input client off for the matrix"
"$HDC" shell "uitest uiInput keyEvent 2072 2025" >/dev/null 2>&1 || true
sleep 2
for pass in 1 2; do
  note "--- keyboard pass $pass"
  key a 2017
  key digit-1 2001
  key semicolon 2062
  key slash 2064
  key minus 2057
  key ctrl-a 2072 2017
  key alt-a 2045 2017
  key shift-a 2047 2017
  key ctrl-shift-a 2072 2047 2017
  key ctrl-alt-a 2072 2045 2017
  key arrow-up 2012
  key arrow-down 2013
  key arrow-left 2014
  key arrow-right 2015
  key home 2081
  key end 2082
  key page-up 2068
  key page-down 2069
  key delete 2071
  key backspace 2055
  key tab 2049
  key escape 2070
  key enter 2054
  key ctrl-m 2072 2029
  key f1 2090
  key f5 2094
  key f12 2101
  key ctrl-f1 2072 2090
done
b4_snap b4-keyboard.jpeg

# --- The control case for the keyboard finding: once the text-input client is
# registered the platform hands printable keys to the IME, so the keys that
# logged a Keystroke in the matrix must now arrive as committed text and log no
# key event at all. Same injections, opposite state.
note "toggle: ctrl-i (2072 2025) -> text input client on"
"$HDC" shell "uitest uiInput keyEvent 2072 2025" >/dev/null 2>&1 || true
sleep 2
for state in ime-on; do
  note "--- control pass $state"
  key "$state-a" 2017
  key "$state-semicolon" 2062
  key "$state-backspace" 2055
  key "$state-delete" 2071
  key "$state-shift-a" 2047 2017
  key "$state-ctrl-a" 2072 2017
done



# --- AC4 resize, two independent paths.
b4_snap b4-resize-before.jpeg
# (b) a real user drag on the window on the window's bottom-right grip. The grip belongs to
# the window manager, not to the content rect, so it is read from hidumper.
# Dragging a corner produces a *stream* of reflows (one per pointer move), which
# is exactly the evidence that the grid re-derives cols/rows instead of the
# frame being stretched.
# A corner drag only grabs the grip when the press lands within a few pixels of
# it, and every successful drag moves the corner, so the rect is re-read per
# attempt. Success is judged from the log, not from uitest's exit code.
drag_resize() {
  local try sx sy
  for try in 1 2 3; do
    read -r WX WY WW WH < <(window_rect) || true
    if [ -z "${WW:-}" ]; then
      echo "WARNING: could not read the window rect; skipping the drag resize"
      return 0
    fi
    sx=$(( WX + WW - 3 )); sy=$(( WY + WH - 3 ))
    note "resize by drag (try $try): $sx,$sy -> $(( sx - 300 )),$(( sy - 200 ))"
    "$HDC" shell "uitest uiInput drag $sx $sy $(( sx - 300 )) $(( sy - 200 )) 600" >/dev/null 2>&1 ||
      echo "WARNING: uitest drag on the window corner failed"
    sleep 2
    if "$HDC" shell hilog -x 2>/dev/null | grep -q "reflow:"; then
      return 0
    fi
  done
  echo "WARNING: the corner drag never resized the window"
}
# Every stage that aims at the window must re-read its rect: the resize stage
# above shrinks it, and a click or swipe outside the window goes to the desktop.
refresh_aim() {
  local rect
  rect=$(window_rect)
  set -- $rect
  if [ -n "${4:-}" ]; then
    WX=$1; WY=$2; WW=$3; WH=$4
    ACX=$(( WX + WW / 2 )); ACY=$(( WY + WH / 2 ))
    note "window rect now: x=$WX y=$WY w=$WW h=$WH  aim=$ACX,$ACY"
  else
    echo "WARNING: cannot re-read the window rect; keeping the stale aim $ACX,$ACY"
  fi
}
# (a) programmatic first: ctrl-g calls Window::resize(0.72w x 0.80h). A chord is used
# and not the bare `g` because a printable key is consumed by the IME (see the
# control pass above) and would never reach the key handler.
# This also leaves the window smaller than its restored (near-maximised) size,
# which is a precondition for the drag below: a maximised window has no grip.
note "resize programmatic: ctrl-g (2072 2023)"
"$HDC" shell "uitest uiInput keyEvent 2072 2023" >/dev/null 2>&1 ||
  fail "ctrl-g resize injection failed"
sleep 3
b4_snap b4-resize-programmatic.jpeg
drag_resize
sleep 3
b4_snap b4-resize-drag.jpeg

# --- AC3 mouse, after the resize stage: a button press can steal focus, and
# absolute clicks have to be aimed with screen coordinates.
refresh_aim
note "click left x=$ACX y=$ACY"
"$HDC" shell "uitest uiInput click $ACX $ACY" >/dev/null 2>&1 || true
sleep 1
# `uinput -M -q` reports "Query failed, maybe no mouse device" on this 2in1, so
# the pointer position is unknown: park it top-left with a large negative
# relative move, then aim with a fixed positive offset into the window.
note "mouse park: uinput -M -m -4000 -4000, then -M -m $ACX $ACY"
"$HDC" shell "uinput -M -m -4000 -4000" >/dev/null 2>&1 || true
"$HDC" shell "uinput -M -m $ACX $ACY" >/dev/null 2>&1 || true
sleep 1
# Wheel: three notches each way. On this 2in1 there is no mouse device to attach
# the wheel to (`uinput -M -q` answers "Query failed, maybe no mouse device"), so
# these injections may well produce nothing; the count in the coverage summary
# says which happened, and the swipe below covers scrolling either way.
note "wheel forward x3: uinput -M -s -1"
for _ in 1 2 3; do
  "$HDC" shell "uinput -M -s -1" >/dev/null 2>&1 || true
  sleep 0.3
done
sleep 1
note "wheel backward x3: uinput -M -s 1"
for _ in 1 2 3; do
  "$HDC" shell "uinput -M -s 1" >/dev/null 2>&1 || true
  sleep 0.3
done
sleep 1
# A one-finger swipe over the grid is the scroll route this device does have: a
# 400 px upward swipe arrives as a stream of ScrollEvents with
# ScrollDelta::Pixels and source=Touch.
note "scroll by swipe: uitest uiInput swipe $ACX $(( ACY + 150 )) $ACX $(( ACY - 150 )) 600"
"$HDC" shell "uitest uiInput swipe $ACX $(( ACY + 150 )) $ACX $(( ACY - 150 )) 600" >/dev/null 2>&1 || true
sleep 2
note "click right: uinput -M -d 1 / -u 1"
"$HDC" shell "uinput -M -d 1" >/dev/null 2>&1 || true
"$HDC" shell "uinput -M -u 1" >/dev/null 2>&1 || true
sleep 1
note "click middle: uinput -M -d 2 / -u 2"
"$HDC" shell "uinput -M -d 2" >/dev/null 2>&1 || true
"$HDC" shell "uinput -M -u 2" >/dev/null 2>&1 || true
sleep 1
# A right click can raise a context menu that owns input from then on; dismiss
# it and give focus back to the probe before the next stage.
"$HDC" shell "uitest uiInput keyEvent 2070" >/dev/null 2>&1 || true
sleep 1
"$HDC" shell "uitest uiInput click $ACX $ACY" >/dev/null 2>&1 || true
sleep 1
b4_snap b4-mouse.jpeg

refresh_aim

# --- AC2 IME (deliberately last: typing text summons the soft keyboard, which
# then covers the window and swallows the clicks and drags of the stages above).
# `uitest uiInput text` types at whatever holds focus; the probe registers an
# ElementInputHandler, so the platform must route this through the IME callbacks
# (text_for_range / selected_text_range / replace_text_in_range / unmark_text),
# all of which are logged.
note "ime text: uitest uiInput text 'herdr-ime-abc'"
"$HDC" shell "uitest uiInput text 'herdr-ime-abc'" >/dev/null 2>&1 ||
  echo "WARNING: uitest uiInput text failed"
sleep 1
# CJK goes through the pasteboard backend of inputText and commits in one piece
# ("inputText by pasteBoard"), which is why it needs a screen coordinate here.
note "ime inputText x=$ACX y=$ACY text='中文输入测试'"
"$HDC" shell "uitest uiInput inputText $ACX $ACY '中文输入测试'" >/dev/null 2>&1 ||
  echo "WARNING: uitest uiInput inputText (CJK) failed"
sleep 2
# Preedit is the one thing no injection reaches: neither `text` nor `inputText`
# produces a composition session, so replace_and_mark_text_in_range and a marked
# range never fire (both are counted in the coverage summary).
b4_snap b4-ime.jpeg

# --- transcript
"$HDC" shell hilog -x 2>/dev/null | grep -iE "herdr-probe|herdr_probe|$BUNDLE" \
  > "$OUT_DIR/b4-hilog.raw.log" || true
grep -E "herdr-probe (content rect|window |fit:|resize|reflow|metrics|key event|click event|scroll event|ime:|ime handler|frame |debug layer|text mode|font )" \
  "$OUT_DIR/b4-hilog.raw.log" > "$OUT_DIR/b4-hilog.log" || true
# Prepend the startup baseline (cell metrics, chosen font) captured before the
# log buffer was cleared, so one file tells the whole story.
if [ -s "$OUT_DIR/b4-startup.log" ]; then
  cat "$OUT_DIR/b4-startup.log" "$OUT_DIR/b4-hilog.log" > "$OUT_DIR/b4-hilog.tmp" &&
    mv "$OUT_DIR/b4-hilog.tmp" "$OUT_DIR/b4-hilog.log"
fi

# Pair every injection with the key event it should have produced. Pairing by
# order alone is wrong (the focus check injects Escapes before the matrix, and a
# dropped key shifts everything after it), so each injection is matched to the
# next event with the Keystroke it should yield. Unmatched injections are
# reported, not hidden: they are the keys the IME swallowed.
python3 - "$OUT_DIR/b4-hilog.log" "$B4_INJ" "$OUT_DIR/b4-keymap.txt" <<'PY'
import re
import sys

log_path, inj_path, map_path = sys.argv[1], sys.argv[2], sys.argv[3]

# label -> the Keystroke the terminal must end up with
def expected(label):
    label = label.replace("ime-on-", "").replace("ime-off-", "")
    return {
        "arrow-up": "up", "arrow-down": "down", "arrow-left": "left",
        "arrow-right": "right", "digit-1": "1", "page-up": "pageup",
        "page-down": "pagedown", "semicolon": ";", "slash": "/",
        "minus": "-",
    }.get(label, label)

notes = []
for line in open(inj_path, encoding="utf-8"):
    m = re.search(r"key label=(\S+) ohos_keycodes=(.*)", line)
    if m:
        notes.append((m.group(1), m.group(2).split()))

lines = open(log_path, encoding="utf-8").read().splitlines(True)
events = []          # (line index, keystroke, rest of the event line)
for i, line in enumerate(lines):
    m = re.search(r"key event: seq=(\d+) key=(\S+) key_char=(\S+) modifiers=(\S+) keystroke=(\S+)", line)
    if m:
        events.append((i, m.group(5), m.group(0)))

annotations, verify, cursor = {}, [], 0
for label, codes in notes:
    want = expected(label)
    for j in range(cursor, len(events)):
        if events[j][1] == want:
            annotations[events[j][0]] = (
                f"    ^ injected as key label={label} ohos_keycodes={' '.join(codes)}\n")
            verify.append((label, " ".join(codes), want, "ok", events[j][2]))
            cursor = j + 1
            break
    else:
        verify.append((label, " ".join(codes), want, "MISSING", ""))

out = []
for i, line in enumerate(lines):
    out.append(line)
    if i in annotations:
        out.append(annotations[i])
open(log_path, "w", encoding="utf-8").writelines(out)

with open(map_path, "w", encoding="utf-8") as handle:
    handle.write(f"{'injected':<18}{'ohos keycode':<20}{'expected keystroke':<20}result  app keystroke\n")
    for label, codes, want, result, got in verify:
        app = got.split('key event: ')[1] if 'key event: ' in got else ''
        handle.write(f"{label:<18}{codes:<20}{want:<20}{result:<9}{app}\n")
print(f"verified {sum(1 for v in verify if v[3] == 'ok')}/{len(verify)} keys; "
      f"missing: {', '.join(v[0] for v in verify if v[3] != 'ok') or 'none'}")
PY

# Injection failures above are non-fatal by design (some keys are expected to be
# swallowed by the IME), so the run states its own coverage instead of claiming
# success: a stage that produced nothing is visible here.
b4_count() { local n; n=$(grep -c "$1" "$OUT_DIR/b4-hilog.log" 2>/dev/null || true); echo "${n:-0}"; }
echo
echo "--- coverage ------------------------------------------------"
printf 'key events            %s (injected %s)\n' "$(b4_count 'key event')" "$(grep -c 'key label=' "$B4_INJ" || true)"
printf 'ime callbacks         %s\n' "$(b4_count 'ime: ')"
printf 'click events          %s\n' "$(b4_count 'click event')"
printf 'scroll events         %s\n' "$(b4_count 'scroll event')"
printf 'scroll pixels swept   %s\n' "$(grep -oE 'dy=-?[0-9.]+' "$OUT_DIR/b4-hilog.log" 2>/dev/null |
  sed 's/dy=//' | awk '{ s += $1 } END { printf "%.1f", s + 0 }')"
printf 'ime preedit calls     %s (0 = no composition reachable by injection)\n' \
  "$(b4_count 'replace_and_mark_text_in_range')"
printf 'reflow lines          %s\n' "$(b4_count 'reflow:')"
printf 'resize requests       %s\n' "$(b4_count 'resize request')"

log "b4 evidence"
ls -l "$OUT_DIR"/b4-* 2>/dev/null || true
echo
echo "--- keyboard (first two passes) -----------------------------------"
grep -E "key event|injected as" "$OUT_DIR/b4-hilog.log" | head -40 || true
echo
echo "--- resize / reflow ----------------------------------------------"
grep -E "(resize request|reflow:|fit:|metrics:)" "$OUT_DIR/b4-hilog.log" | tail -20 || true
echo
echo "--- click / scroll / ime -----------------------------------------"
grep -E "(click event|scroll event|ime:)" "$OUT_DIR/b4-hilog.log" | tail -30 || true
else
  log "9/9 skipped (b4 not in --sets $SETS)"
fi

log "evidence"
for prefix in "$PLUMBING_PREFIX" b3 b4; do
  set_enabled "$prefix" || [ "$prefix" = "$PLUMBING_PREFIX" ] || continue
  ls -l "$OUT_DIR"/"$prefix"-* 2>/dev/null || true
done
echo
echo "--- window/grid metrics ------------------------------------------"
grep -hE "herdr-probe (metrics|fit|glyph|reflow)" \
  "$OUT_DIR"/*-hilog.log 2>/dev/null | tail -12 || true

log "done"
