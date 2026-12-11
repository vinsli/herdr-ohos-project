#!/bin/sh
# Cross-linker wrapper for aarch64-unknown-linux-ohos with the DevEco native SDK.
# The SDK's clang needs an explicit --target/--sysroot, otherwise it fall back to
# the host linker (ld64) and rejects the ELF flags Rust emits.
SDK="${OHOS_NATIVE_SDK:-/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony/native}"
exec "$SDK/llvm/bin/clang" --target=aarch64-linux-ohos --sysroot="$SDK/sysroot" "$@"
