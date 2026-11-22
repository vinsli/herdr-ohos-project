#!/usr/bin/env bash
# gpui-ohos-fixes.sh — keep the vendored-by-path upstream clone
# (~/Documents/github/gpui-ohos) in the state our HAP builds need.
#
# WHY THIS EXISTS
# ---------------
# `probe/` and (later) `herdr-app` build against gpui-ohos *by path*, so whatever
# is checked out there is what gets compiled. Upstream `main` must stay pristine
# (it is our sync base for future rebases), which means our fixes live on the
# `herdr/fixes` branch AND are mirrored as patches under
# `patches/gpui-ohos/NNNN-*.patch`.
#
# The failure mode this script prevents: after a fix is exported and the clone is
# returned to `main`, the next build silently compiles the BUGGY tree and every
# symptom comes back with no obvious cause. `build-probe-hap.sh` calls
# `gpui-ohos-fixes.sh check` before compiling and refuses to build in that state.
#
# Usage:
#   scripts/gpui-ohos-fixes.sh status    # list patches and whether they are applied
#   scripts/gpui-ohos-fixes.sh check     # exit 1 unless every patch is applied (used by builds)
#   scripts/gpui-ohos-fixes.sh apply     # checkout herdr/fixes and apply missing patches
#   scripts/gpui-ohos-fixes.sh export    # format-patch herdr/fixes vs main into patches/
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
GPUI="${GPUI_OHOS_DIR:-$HOME/Documents/github/gpui-ohos}"
PATCH_DIR="$ROOT/patches/gpui-ohos"
BRANCH="herdr/fixes"
BASE="main"

die() { echo "gpui-ohos-fixes: $*" >&2; exit 1; }
[ -d "$GPUI/.git" ] || die "no git clone at $GPUI (set GPUI_OHOS_DIR)"

# `git format-patch` wraps a Subject longer than 78 columns onto a continuation
# line, so `head -1` truncates it ("...before the color" vs "...before the color
# ones") and every comparison against `git log --format=%s` silently misses.
subject_of() { # $1 = patch file
    awk '
        /^Subject:/ {
            line = $0
            while ((getline next_line) > 0) {
                if (next_line ~ /^[ \t]/) { sub(/^[ \t]+/, "", next_line); line = line " " next_line } else { break }
            }
            sub(/^Subject:[ \t]*(\[PATCH[^]]*\][ \t]*)?/, "", line)
            print line
            exit
        }
    ' "$1"
}

subjects() { # subjects of every patch we own, in filename order
    local p
    for p in "$PATCH_DIR"/[0-9][0-9][0-9][0-9]-*.patch; do
        [ -e "$p" ] || continue
        subject_of "$p"
    done
}

applied() { # $1 = subject -> 0 if some commit in HEAD has it
    # Capture the log first: `grep -q` exits as soon as it matches, which makes
    # git die of SIGPIPE, and `set -o pipefail` turns that into a false miss.
    local log
    log="$(git -C "$GPUI" log --format=%s)"
    grep -qxF "$1" <<<"$log"
}

cmd_status() {
    local branch dirty missing=0 total=0 s
    branch="$(git -C "$GPUI" rev-parse --abbrev-ref HEAD)"
    dirty="$(git -C "$GPUI" status --porcelain | wc -l | tr -d ' ')"
    echo "clone:   $GPUI"
    echo "branch:  $branch  (base: $BASE)"
    echo "dirty:   $dirty file(s)"
    while read -r s; do
        [ -n "$s" ] || continue
        total=$((total + 1))
        if applied "$s"; then
            echo "  [applied]  $s"
        else
            echo "  [MISSING]  $s"
            missing=$((missing + 1))
        fi
    done < <(subjects)
    echo "patches: $total total, $missing missing"
    return 0
}

cmd_check() {
    local s missing=()
    while read -r s; do
        [ -n "$s" ] || continue
        applied "$s" || missing+=("$s")
    done < <(subjects)
    if [ "${#missing[@]}" -gt 0 ]; then
        {
            echo "gpui-ohos-fixes: the clone is missing $((${#missing[@]})) of our patches:"
            printf '  - %s\n' "${missing[@]}"
            echo "Building now would compile the BUGGY upstream tree."
            echo "Fix: scripts/gpui-ohos-fixes.sh apply"
        } >&2
        exit 1
    fi
    echo "gpui-ohos-fixes: all $(subjects | grep -c . || true) patch(es) present in $(git -C "$GPUI" rev-parse --short HEAD) ($(git -C "$GPUI" rev-parse --abbrev-ref HEAD))"
}

cmd_apply() {
    if git -C "$GPUI" rev-parse --verify --quiet "$BRANCH" >/dev/null; then
        git -C "$GPUI" checkout -q "$BRANCH"
    else
        git -C "$GPUI" checkout -q -b "$BRANCH" "$BASE"
    fi
    local p added=0
    for p in "$PATCH_DIR"/[0-9][0-9][0-9][0-9]-*.patch; do
        [ -e "$p" ] || continue
        local s; s="$(subject_of "$p")"
        if applied "$s"; then continue; fi
        echo "applying $(basename "$p")"
        git -C "$GPUI" am --3way "$p" >/dev/null || die "git am failed on $p — resolve and re-run"
        added=$((added + 1))
    done
    echo "gpui-ohos-fixes: $added patch(es) applied, on $(git -C "$GPUI" rev-parse --abbrev-ref HEAD)"
    cmd_status
}

cmd_export() {
    local out
    mkdir -p "$PATCH_DIR"
    rm -f "$PATCH_DIR"/[0-9][0-9][0-9][0-9]-*.patch
    git -C "$GPUI" format-patch -o "$PATCH_DIR" "$BASE..$BRANCH" >/dev/null
    echo "gpui-ohos-fixes: exported $(ls "$PATCH_DIR"/*.patch 2>/dev/null | wc -l | tr -d ' ') patch(es) to $PATCH_DIR"
    ls -l "$PATCH_DIR"/*.patch 2>/dev/null | awk '{print "  " $5 " B  " $9}'
    cmd_status
}

case "${1:-status}" in
    status) cmd_status ;;
    check)  cmd_check ;;
    apply)  cmd_apply ;;
    export) cmd_export ;;
    *) die "unknown action '$1' (use status|check|apply|export)" ;;
esac
