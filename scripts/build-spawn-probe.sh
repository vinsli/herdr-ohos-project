#!/usr/bin/env bash
# build-spawn-probe.sh — reproduce the TASK-1.4.8 exec/sandbox evidence.
#
# Builds the *existing* probe HAP (probe/) with the `spawn::run()` evidence pass
# compiled in, installs it and launches it. That pass runs inside the real HAP
# process, i.e. the sandbox + uid + seccomp filter herdr-app gets, and logs one
# `herdr-probe spawn: …` line per test.
#
#   scripts/build-spawn-probe.sh            # build + install + launch + dump log
#   scripts/build-spawn-probe.sh --log      # just dump the last launch's lines
#
# Unlike build-probe-hap.sh this never injects input and never writes to
# backlog/docs/device/*.jpeg, so the b2/b3/b4 evidence sets are untouched.

set -euo pipefail

DEVECO_HOME="${DEVECO_HOME:-/Applications/Deveco-Studio.app/Contents}"
HDC="${HDC:-$DEVECO_HOME/sdk/default/openharmony/toolchains/hdc}"
NODE_HOME="$DEVECO_HOME/tools/node"
HVIGORW="$DEVECO_HOME/tools/hvigor/bin/hvigorw"
OHPM_BIN="$DEVECO_HOME/tools/ohpm/bin"

REPO_DIR="${REPO_DIR:-/Users/zhongyuan.li/Documents/github/herdr-ohos-project}"
PROBE_DIR="$REPO_DIR/probe"
OHOS_DIR="$PROBE_DIR/ohos"
BUNDLE="com.herdr.probe"
ABILITY="EntryAbility"

log() { printf '\n\033[1;36m==> %s\033[0m\n' "$*"; }
fail() { printf '\n\033[1;31mFAILED: %s\033[0m\n' "$*" >&2; exit 1; }

dump_log() {
  "$HDC" shell "hilog -x" 2>/dev/null | grep -a 'spawn:' || true
}

if [ "${1:-}" = "--log" ]; then
  dump_log
  exit 0
fi

export PATH="$HOME/.cargo/bin:$NODE_HOME/bin:$OHPM_BIN:$PATH"
export JAVA_HOME="${JAVA_HOME:-$DEVECO_HOME/jbr/Contents/Home}"
export DEVECO_SDK_HOME="${DEVECO_SDK_HOME:-$DEVECO_HOME/sdk}"
export OHOS_NDK_HOME="${OHOS_NDK_HOME:-$DEVECO_HOME/sdk/default/openharmony}"
export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-nightly-2026-11-12}"
export CC_aarch64_unknown_linux_ohos="$OHOS_NDK_HOME/native/llvm/bin/aarch64-unknown-linux-ohos-clang"
export CXX_aarch64_unknown_linux_ohos="$OHOS_NDK_HOME/native/llvm/bin/aarch64-unknown-linux-ohos-clang++"
export AR_aarch64_unknown_linux_ohos="$OHOS_NDK_HOME/native/llvm/bin/llvm-ar"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER="$OHOS_NDK_HOME/native/llvm/bin/aarch64-unknown-linux-ohos-clang"

[ -x "$HDC" ] || fail "hdc not found at $HDC"
"$HDC" list targets | grep -q . || fail "no device"

if [ "${SKIP_NATIVE:-0}" != "1" ]; then
  log "1/4 native module (ohrs build --release)"
  ( cd "$PROBE_DIR" && ohrs build --arch arm64 --release )
fi

log "2/4 HAP (hvigor assembleHap)"
( cd "$OHOS_DIR" && "$HVIGORW" assembleHap --mode module -p product=default -p buildMode=release --no-daemon )

HAP="$OHOS_DIR/entry/build/default/outputs/default/entry-default-signed.hap"
[ -f "$HAP" ] || fail "no signed HAP at $HAP"

log "3/4 install + launch"
"$HDC" install -r "$HAP"
"$HDC" shell "hilog -r" >/dev/null 2>&1 || true
"$HDC" shell "aa force-stop $BUNDLE" >/dev/null 2>&1 || true
"$HDC" shell "aa start -a $ABILITY -b $BUNDLE"
sleep 6

log "4/4 evidence"
dump_log
