#!/usr/bin/env bash
# build-example-hap.sh — build, sign, install and launch the UNMODIFIED
# gpui-ohos example on a HarmonyOS PC (2in1) device, then capture a screenshot.
#
# This is step 2→6 of the b1 device probe, fixed into one reproducible command.
#
# ---------------------------------------------------------------------------
# PRECONDITIONS
# ---------------------------------------------------------------------------
# 1. DevEco Studio 6.1.1 installed at /Applications/DevEco-Studio.app
#      - SDK  : Contents/sdk/default/openharmony   (this machine: API 24 / 6.1.1.125)
#      - tools: Contents/tools/{hvigor,ohpm,node}
#      - JRE  : Contents/jbr/Contents/Home        (needed by hap packaging tools)
# 2. rustup + a toolchain that can build gpui-pre:
#      rustup toolchain install nightly-2026-11-12 --profile minimal
#      rustup target add aarch64-unknown-linux-ohos --toolchain nightly-2026-11-12
#      cargo install ohrs            # v1.5.0 tested
#    NOTE: stable 1.94 fails (gpui-pre uses unstable std::hint::cold_path) and
#          nightly-2026-11-18 ICEs (abi_check on pathfinder_geometry). Pin it.
# 3. gpui-ohos cloned; example/ohos templates not yet materialised is FINE,
#    this script copies them (they are gitignored).
# 4. A device connected (`hdc list targets`) and UNLOCKED.
# 5. Huawei developer login for `devecocli` (only needed the first time, to
#    generate signing material):  devecocli auth login
#
# ---------------------------------------------------------------------------
# API LEVEL CAVEAT (see backlog/docs/device/setup.md)
# ---------------------------------------------------------------------------
# The example README wants an API-26 SDK. This machine only has API 24
# (HarmonyOS 6.1.1). hvigor refuses "7.0.0(26)", and with the real API-24 SDK
# the ArkTS compiler rejects `window.SubWindowOptions.zLevelAboveParentLoosened`
# (used by @ohos-rs/ability 1.0.0-beta.5 behind a runtime `sdkApiVersion >= 26`
# guard). When no API-26 SDK is present the script therefore builds against a
# *shim SDK root* (/tmp/ohos-sdk-shim): a symlink farm over the real SDK whose
# only change is that one missing property added to the typings, and it declares
# compatible/target 6.1.1(24). Set GPUI_HAP_SDK_26=1 (and DEVECO_SDK_HOME to a
# real API-26 SDK) to build the README-faithful configuration instead.
#
# Usage:
#   scripts/build-example-hap.sh [options]
#     --skip-native     reuse existing dist/arm64-v8a artifacts
#     --skip-build      reuse the existing signed HAP (install + launch only)
#     --no-launch       stop after install
#     --release         build the HAP in release mode (default: debug)
#     --out <dir>       evidence dir (default backlog/docs/device)
#     --bundle <name>   override bundleName (default: from AppScope/app.json5)
#
# Everything is idempotent: re-running rebuilds, reinstalls (-r) and relaunches.

set -euo pipefail

# ---------------------------------------------------------------- configuration
DEVECO_HOME="${DEVECO_HOME:-/Applications/DevEco-Studio.app/Contents}"
SDK_ROOT_DEFAULT="$DEVECO_HOME/sdk"
HDC="${HDC:-$DEVECO_HOME/sdk/default/openharmony/toolchains/hdc}"
NODE_HOME="$DEVECO_HOME/tools/node"
HVIGORW="$DEVECO_HOME/tools/hvigor/bin/hvigorw"
OHPM_BIN="$DEVECO_HOME/tools/ohpm/bin"
JAVA_HOME_DEFAULT="$DEVECO_HOME/jbr/Contents/Home"

GPUI_DIR="${GPUI_DIR:-/Users/zhongyuan.li/Documents/github/gpui-ohos}"
REPO_DIR="${REPO_DIR:-/Users/zhongyuan.li/Documents/github/herdr-ohos-project}"
OUT_DIR="$REPO_DIR/backlog/docs/device"
RUST_TOOLCHAIN="${RUST_TOOLCHAIN:-nightly-2026-11-12}"
SHIM_SDK="${SHIM_SDK:-/tmp/ohos-sdk-shim}"

OHOS_VERSION_26="7.0.0(26)"
OHOS_VERSION_FALLBACK="6.1.1(24)"

SKIP_NATIVE=0
SKIP_BUILD=0
DO_LAUNCH=1
BUILD_MODE="debug"
BUNDLE_OVERRIDE=""

while [ $# -gt 0 ]; do
  case "$1" in
    --skip-native) SKIP_NATIVE=1 ;;
    --skip-build)  SKIP_BUILD=1 ;;
    --no-launch)   DO_LAUNCH=0 ;;
    --release)     BUILD_MODE="release" ;;
    --out)         OUT_DIR="$2"; shift ;;
    --bundle)      BUNDLE_OVERRIDE="$2"; shift ;;
    -h|--help)     sed -n '1,80p' "$0"; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
  shift
done

EXAMPLE_DIR="$GPUI_DIR/example"
OHOS_DIR="$EXAMPLE_DIR/ohos"

log()  { printf '\n\033[1;36m==> %s\033[0m\n' "$*"; }
fail() { printf '\n\033[1;31mFAILED: %s\033[0m\n' "$*" >&2; exit 1; }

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
# Prefer a real API-26 SDK; otherwise build the type-shim over the installed SDK.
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
if [ "$SKIP_NATIVE" -eq 0 ]; then
  log "2/6 building native module (OHOS_DEVICE_TYPE=desktop, $BUILD_MODE)"
  ( cd "$EXAMPLE_DIR" && OHOS_DEVICE_TYPE=desktop sh scripts/build-native.sh --"$BUILD_MODE" )
else
  log "2/6 skipped (--skip-native)"
fi
[ -f "$EXAMPLE_DIR/dist/arm64-v8a/libgpui_demo.so" ] || fail "native build output missing"
file "$EXAMPLE_DIR/dist/arm64-v8a/libgpui_demo.so" | grep -q aarch64 || fail "native module is not aarch64"

# ------------------------------------------------------- 3. project templates
log "3/6 preparing HAP project templates (gitignored local files)"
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
open(path, 'w').write(s)
print("build-profile.json5: targetSdk/compatibleSdk =", version)
PY

if [ -n "$BUNDLE_OVERRIDE" ]; then
  python3 - "$OHOS_DIR/AppScope/app.json5" "$BUNDLE_OVERRIDE" <<'PY'
import re, sys
path, bundle = sys.argv[1], sys.argv[2]
s = open(path).read()
s = re.sub(r'"bundleName":\s*"[^"]*"', f'"bundleName": "{bundle}"', s)
open(path, 'w').write(s)
PY
fi

BUNDLE=$(python3 -c "import re,sys;print(re.search(r'\"bundleName\":\s*\"([^\"]+)\"', open('$OHOS_DIR/AppScope/app.json5').read()).group(1))")
echo "bundleName=$BUNDLE"

# ---------------------------------------------------------------- 4. signing
log "4/6 ensuring signing configuration"
if grep -q 'signingConfigs' "$OHOS_DIR/build-profile.json5"; then
  echo "signingConfigs already present in build-profile.json5"
else
  echo "no signingConfigs — asking devecocli to generate material (needs: devecocli auth login)"
  ( cd "$OHOS_DIR" && devecocli signature generate --force --product default )
fi
grep -q '"signingConfig": *"default"' "$OHOS_DIR/build-profile.json5" ||
python3 - "$OHOS_DIR/build-profile.json5" <<'PY'
import sys
p = sys.argv[1]; s = open(p).read()
if '"signingConfig"' not in s:
    s = s.replace('"name": "default",\n        "targetSdkVersion"',
                  '"name": "default",\n        "signingConfig": "default",\n        "targetSdkVersion"', 1)
    s = s.replace("name: 'default',\n        targetSdkVersion",
                  "name: 'default',\n        signingConfig: 'default',\n        targetSdkVersion", 1)
    open(p, 'w').write(s)
PY

# ------------------------------------------------------------- 5. build + install
if [ "$SKIP_BUILD" -eq 0 ]; then
  log "5/6 building HAP (hvigor assembleHap, product=default, $BUILD_MODE)"
  ( cd "$OHOS_DIR"
    "$HVIGORW" assembleHap --mode module -p product=default -p buildMode="$BUILD_MODE" --no-daemon
  )
else
  log "5/6 skipped (--skip-build)"
fi
HAP="$OHOS_DIR/entry/build/default/outputs/default/entry-default-signed.hap"
[ -f "$HAP" ] || fail "signed HAP not produced at $HAP"
ls -l "$HAP"

log "installing $HAP"
"$HDC" install -r "$HAP"

# --------------------------------------------------------- 6. launch + capture
if [ "$DO_LAUNCH" -eq 1 ]; then
  log "6/6 launching EntryAbility and capturing evidence"
  "$HDC" shell hilog -r >/dev/null 2>&1 || true
  set +e
  START_OUT=$("$HDC" shell "aa start -a EntryAbility -b $BUNDLE" 2>&1)
  START_RC=$?
  set -e
  echo "$START_OUT"
  if echo "$START_OUT" | grep -q "10106102"; then
    # Lock screen blocks launch. Wake the display and swipe the lock screen away.
    # This only succeeds when the device has no passcode (a code cannot be entered by hdc).
    log "device is locked; attempting wakeup + swipe unlock"
    "$HDC" shell "power-shell wakeup" >/dev/null 2>&1 || true
    sleep 2
    # dircFling 2 = up; resolution-independent (unlike raw swipe coordinates)
    "$HDC" shell "uitest uiInput dircFling 2 1000" >/dev/null 2>&1 || true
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
  "$HDC" shell "snapshot_display -f /data/local/tmp/b1.jpeg" 2>&1 | tail -1
  "$HDC" file recv /data/local/tmp/b1.jpeg "$OUT_DIR/b1-example-window.jpeg" 2>&1 | tail -1
  "$HDC" shell hilog -x 2>/dev/null | grep -iE "$BUNDLE|gpui|EGL|wgpu|graphics|render|napi" \
    | tail -400 > "$OUT_DIR/b1-hilog.log" || true
  echo "evidence:"
  ls -l "$OUT_DIR/b1-example-window.jpeg" "$OUT_DIR/b1-hilog.log" 2>/dev/null
fi

log "done"
