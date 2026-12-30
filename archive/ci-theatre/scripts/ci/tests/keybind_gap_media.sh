#!/usr/bin/env bash
# #3411 (gap unit media) — dedicated Rust tests bind every unbound closed-unit key of
# #2744, #2958, #2959 and #2960.
#
# @verify=KBR.MEDIA.2744 — #2744 IMG-PREP.3.1 tagged on a dedicated registry-mirror proof test
# @verify=KBR.MEDIA.2958 — #2958 MED.REC.1, MED.REC.2, MED.REC.3, MED.REC.4 tagged on dedicated
#                           recording duration-ceiling tests
# @verify=KBR.MEDIA.2959 — #2959 MED.MUX.1, MED.MUX.2, MED.MUX.3 tagged on dedicated
#                           media.mux_video loudness-mastering and subtitle-only tests
# @verify=KBR.MEDIA.2960 — #2960 MED.REC.5, MED.REC.6, MED.REC.7 tagged on dedicated
#                           virtual-frame hide/CSP and remote-refusal tests
#
# Usage: bash scripts/ci/tests/keybind_gap_media.sh [KBR.MEDIA.2744|KBR.MEDIA.2958|KBR.MEDIA.2959|KBR.MEDIA.2960]
#
# Runs the dedicated Rust tests through the cargo test runner, bash-greps that every listed
# unbound key carries a literal @verify=<KEY> tag in the dedicated Rust test files, and runs the
# offline verify_id_audit on this harness. The `ok: <id>` verdict lines are printed only after
# all three succeed.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|KBR.MEDIA.2744|KBR.MEDIA.2958|KBR.MEDIA.2959|KBR.MEDIA.2960) ;;
  *) echo "keybind_gap_media: unknown scenario: $only" >&2; exit 2 ;;
esac

MEDIA_LIB_TEST="apps/media/src/browser/record/keybind_gap_media.rs"
MEDIA_IT_TEST="apps/media/tests/keybind_gap_media.rs"
ACTIONS_LIB_TEST="crates/actions/src/produce/walkthrough/keybind_gap_media.rs"
ACTIONS_IT_TEST="crates/actions/tests/keybind_gap_media.rs"
TEST_FILES=("$MEDIA_LIB_TEST" "$MEDIA_IT_TEST" "$ACTIONS_LIB_TEST" "$ACTIONS_IT_TEST")

fail=0
for file in "${TEST_FILES[@]}"; do
  if [ ! -f "$file" ]; then
    echo "FAIL: $file is missing" >&2
    fail=1
  fi
done
if [ "$fail" -ne 0 ]; then
  exit 1
fi

# The scenario behaviour is executed by the Rust test binaries (modules and integration).
cargo test -p conveyor-media --lib keybind_gap_media
rc=$?
if [ "$rc" -ne 0 ]; then
  echo "FAIL: cargo test -p conveyor-media --lib keybind_gap_media exited $rc" >&2
  fail=1
fi
if [ "$fail" -eq 0 ]; then
  cargo test -p conveyor-media --test integration keybind_gap_media
  rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: cargo test -p conveyor-media --test integration keybind_gap_media exited $rc" >&2
    fail=1
  fi
fi
if [ "$fail" -eq 0 ]; then
  cargo test -p conveyor-actions --lib keybind_gap_media
  rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: cargo test -p conveyor-actions --lib keybind_gap_media exited $rc" >&2
    fail=1
  fi
fi
if [ "$fail" -eq 0 ]; then
  cargo test -p conveyor-actions --test integration keybind_gap_media
  rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: cargo test -p conveyor-actions --test integration keybind_gap_media exited $rc" >&2
    fail=1
  fi
fi

check_keys() { # scenario-id key...
  local id="$1"
  shift
  local missing=0 key file found
  for key in "$@"; do
    found=0
    for file in "${TEST_FILES[@]}"; do
      if grep -qF "@verify=$key" "$file"; then
        found=1
        break
      fi
    done
    if [ "$found" -ne 1 ]; then
      echo "FAIL: $id — missing literal @verify=$key tag in the dedicated Rust test files" >&2
      missing=1
    fi
  done
  [ "$missing" -eq 0 ]
}

if [ "$fail" -eq 0 ]; then
  check_keys KBR.MEDIA.2744 IMG-PREP.3.1 || fail=1
fi
if [ "$fail" -eq 0 ]; then
  check_keys KBR.MEDIA.2958 MED.REC.1 MED.REC.2 MED.REC.3 MED.REC.4 || fail=1
fi
if [ "$fail" -eq 0 ]; then
  check_keys KBR.MEDIA.2959 MED.MUX.1 MED.MUX.2 MED.MUX.3 || fail=1
fi
if [ "$fail" -eq 0 ]; then
  check_keys KBR.MEDIA.2960 MED.REC.5 MED.REC.6 MED.REC.7 || fail=1
fi

if [ "$fail" -eq 0 ]; then
  python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id --json "$0" >/dev/null
  if [ "$?" -ne 0 ]; then
    echo "FAIL: verify_id_audit --fail-on missing-id reported a missing-id" >&2
    fail=1
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi

emits() {
  [ -z "$only" ] || [ "$1" = "$only" ]
}

if emits KBR.MEDIA.2744; then echo "ok: KBR.MEDIA.2744"; fi
if emits KBR.MEDIA.2958; then echo "ok: KBR.MEDIA.2958"; fi
if emits KBR.MEDIA.2959; then echo "ok: KBR.MEDIA.2959"; fi
if emits KBR.MEDIA.2960; then echo "ok: KBR.MEDIA.2960"; fi
exit 0
