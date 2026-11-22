#!/usr/bin/env bash
# build-spawnprobe.sh — reproduce the TASK-1.4.8 evidence (exec vs PTY).
#
# Builds the small `probe/spawnprobe` napi module (probe/src/spawn.rs compiled
# into a .so that the probe HAP's EntryAbility.onCreate calls), installs the
# probe HAP and dumps the `herdr-probe spawn:` lines.
#
#   scripts/build-spawnprobe.sh          # native + HAP + install + launch + dump
#   scripts/build-spawnprobe.sh --log    # just dump the last launch's lines
#
# Why not build-spawn-probe.sh: that one builds the whole gpui probe, which
# needs the gpui-ohos clone to match the pinned gpui-pre rev; that clone is
# read-only here and currently mismatches (PlatformAtlas::remove_svg). This
# script needs neither gpui nor wgpu — just the napi module and the HAP shell.
#
# DEVECO_SDK_HOME must point at an API-24 SDK whose @ohos.window.d.ts has
# zLevelAboveParentLoosened (a plain copy of the installed SDK plus that
# property works); hvigor stops with "Property 'zLevelAboveParentLoosened'
# does not exist on type 'SubWindowOptions'" otherwise.

set -euo pipefail

DEVECO_HOME="${DEVECO_HOME:-/Applications/Deveco-Studio.app/Contents}"
HDC="${HDC:-$DEVECO_HOME/sdk/default/openharmony/toolchains/hdc}"
HVIGORW="$DEVECO_HOME/tools/hvigor/bin/hvigorw"

REPO_DIR="${REPO_DIR:-/Users/zhongyuan.li/Documents/github/herdr-ohos-project}"
PROBE_DIR="$REPO_DIR/probe"
OHOS_DIR="$PROBE_DIR/ohos"
TARGET="aarch64-unknown-linux-ohos"
BUNDLE="com.herdr.probe"
ABILITY="EntryAbility"

log() { printf '\n\033[1;36m==> %s\033[0m\n' "$*"; }
fail() { printf '\n\033[1;31mFAILED: %s\033[0m\n' "$*" >&2; exit 1; }

dump_log() {
  "$HDC" shell "hilog -x" 2>/dev/null | grep -a 'herdr-probe spawn: ' |
    sed -e 's/^.*herdr-probe spawn: //'
}

if [ "${1:-}" = "--log" ]; then
  dump_log
  exit 0
fi

OHOS_NDK_HOME="${OHOS_NDK_HOME:-$DEVECO_HOME/sdk/default/openharmony}"
TC="$OHOS_NDK_HOME/native/llvm/bin"
export PATH="$HOME/.cargo/bin:$DEVECO_HOME/tools/node/bin:$DEVECO_HOME/tools/ohpm/bin:$PATH"
export JAVA_HOME="${JAVA_HOME:-$DEVECO_HOME/jbr/Contents/Home}"
export DEVECO_SDK_HOME="${DEVECO_SDK_HOME:-/tmp/ohos-sdk-shim}"
export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-nightly-2026-11-12}"
export CC_aarch64_unknown_linux_ohos="$TC/aarch64-unknown-linux-ohos-clang"
export CXX_aarch64_unknown_linux_ohos="$TC/aarch64-unknown-linux-ohos-clang++"
export AR_aarch64_unknown_linux_ohos="$TC/llvm-ar"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER="$TC/aarch64-unknown-linux-ohos-clang"

[ -x "$HDC" ] || fail "hdc not found at $HDC"
"$HDC" list targets | grep -q . || fail "no device"
[ -d "$DEVECO_SDK_HOME" ] || fail "DEVECO_SDK_HOME ($DEVECO_SDK_HOME) is missing (see the note at the top)"

log "1/4 native module (cargo, $TARGET)"
( cd "$PROBE_DIR/spawnprobe" && cargo build --release --target "$TARGET" )

log "2/4 HAP (hvigor assembleHap)"
cp "$PROBE_DIR/spawnprobe/target/$TARGET/release/libherdr_spawnprobe.so" "$OHOS_DIR/entry/libs/arm64-v8a/"
( cd "$OHOS_DIR" && "$HVIGORW" assembleHap --mode module -p product=default -p buildMode=release --no-daemon )

HAP="$OHOS_DIR/entry/build/default/outputs/default/entry-default-signed.hap"
[ -f "$HAP" ] || fail "no signed HAP at $HAP"

log "3/4 install + launch"
"$HDC" install -r "$HAP"
"$HDC" shell "aa force-stop $BUNDLE" >/dev/null 2>&1 || true
"$HDC" shell "hilog -r" >/dev/null 2>&1 || true
"$HDC" shell "aa start -a $ABILITY -b $BUNDLE" >/dev/null 2>&1
sleep 15

log "4/4 evidence"
dump_log
