#!/usr/bin/env bash
# #3412 (gap unit content-estate) — dedicated Rust tests bind every unbound closed-unit key of
# #1725 (M5T content tool estate) and #1802 (the authenticated walkthrough → video → YouTube
# chain).
#
# @verify=KBR.ESTATE.1725 — #1725 M5T.P1.1–M5T.P9.2 tagged on executed dedicated Rust tests
# @verify=KBR.ESTATE.1802 — #1802 W1802.P1.1–W1802.P5.2 tagged on executed dedicated Rust tests
#
# Usage: bash scripts/ci/tests/keybind_gap_content-estate.sh [KBR.ESTATE.1725|KBR.ESTATE.1802]
#        (no argument checks every scenario)
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "$0")/../../.." && pwd))"
cd "$ROOT"

only="${1:-}"
case "$only" in
  ""|KBR.ESTATE.1725|KBR.ESTATE.1802) ;;
  *) echo "keybind_gap_content-estate: unknown scenario: $only" >&2; exit 2 ;;
esac

TEST_FILE="crates/actions/tests/keybind_gap_content_estate.rs"
if [ ! -f "$TEST_FILE" ]; then
  echo "keybind_gap_content-estate: $TEST_FILE is missing" >&2
  exit 1
fi

# Every listed unbound key must carry a literal verify tag in the dedicated Rust test file.
for key in \
  M5T.P1.1 M5T.P1.2 M5T.P2.1 M5T.P2.2 M5T.P3.1 M5T.P3.2 M5T.P4.1 M5T.P4.2 \
  M5T.P5.1 M5T.P5.2 M5T.P6.1 M5T.P6.2 M5T.P7.1 M5T.P7.2 M5T.P8.1 M5T.P8.2 \
  M5T.P9.1 M5T.P9.2 \
  W1802.P1.1 W1802.P1.2 W1802.P2.1 W1802.P2.2 W1802.P3.1 W1802.P3.2 W1802.P3.3 \
  W1802.P4.1 W1802.P4.2 W1802.P5.1 W1802.P5.2
do
  if ! grep -qF "@verify=${key}" "$TEST_FILE"; then
    echo "keybind_gap_content-estate: literal verify tag for ${key} is missing from $TEST_FILE" >&2
    exit 1
  fi
done

# The dedicated Rust tests must actually run and pass before any verdict is emitted.
cargo test -p conveyor-actions --test integration keybind_gap_content_estate

# The harness must be able to emit every scenario id it declares (no missing-id verdict).
python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id --json "$0" >/dev/null

if [ "$only" = "" ] || [ "$only" = "KBR.ESTATE.1725" ]; then
  echo "ok: KBR.ESTATE.1725 M5T keys M5T.P1.1–M5T.P9.2 are tagged on executed dedicated Rust tests"
fi
if [ "$only" = "" ] || [ "$only" = "KBR.ESTATE.1802" ]; then
  echo "ok: KBR.ESTATE.1802 W1802 keys W1802.P1.1–W1802.P5.2 are tagged on executed dedicated Rust tests"
fi
