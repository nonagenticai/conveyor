#!/usr/bin/env bash
# #3422 (gap unit superseded-fixes) — dedicated Rust tests bind every unbound closed-unit key of
# #1914, #1917, #1924, #1942, #1954 and #2042 (superseded readiness, turn, seed and gate fixes).
#
# @verify=KBR.SUPERSEDED.1914 — #1914 api-readiness-bounded, api-readiness-fails-on-a-dead-dependency, api-readiness-probe-headroom tagged on dedicated readiness tests
# @verify=KBR.SUPERSEDED.1917 — #1917 readiness-probe-budget, readiness-endpoints-live, readiness-cause-recorded tagged on dedicated readiness/incident tests
# @verify=KBR.SUPERSEDED.1924 — #1924 P3.1.1, P3.2.1 tagged on dedicated walk coverage instrument/publish-contract tests
# @verify=KBR.SUPERSEDED.1942 — #1942 SESSRETRY.2, TURNLEVER.1, TURNLEVER.2 tagged on dedicated S18 evidence proof tests
# @verify=KBR.SUPERSEDED.1954 — #1954 seed-status.1 tagged on a dedicated seed status test
# @verify=KBR.SUPERSEDED.2042 — #2042 TURNCEIL.4 tagged on a dedicated 32-turn probe evidence test
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "$0")/../../.." && pwd))"
cd "$ROOT"

only="${1:-}"
case "$only" in
  ""|KBR.SUPERSEDED.1914|KBR.SUPERSEDED.1917|KBR.SUPERSEDED.1924|KBR.SUPERSEDED.1942|KBR.SUPERSEDED.1954|KBR.SUPERSEDED.2042)
    ;;
  *)
    echo "keybind_gap_superseded-fixes: unknown scenario: $only" >&2
    exit 2
    ;;
esac

TEST_FILE="crates/actions/tests/keybind_gap_superseded_fixes.rs"
if [ ! -f "$TEST_FILE" ]; then
  echo "FAIL: $TEST_FILE is missing" >&2
  exit 1
fi

# Every listed unbound key carries a literal @verify tag in the dedicated Rust test file.
for key in \
  api-readiness-bounded \
  api-readiness-fails-on-a-dead-dependency \
  api-readiness-probe-headroom \
  readiness-cause-recorded \
  readiness-endpoints-live \
  readiness-probe-budget \
  P3.1.1 P3.2.1 \
  SESSRETRY.2 TURNLEVER.1 TURNLEVER.2 \
  seed-status.1 \
  TURNCEIL.4
do
  if ! grep -qF "@verify=${key}" "$TEST_FILE"; then
    echo "FAIL: literal @verify=${key} is missing from $TEST_FILE" >&2
    exit 1
  fi
done

# The dedicated Rust tests must actually run and pass before any verdict is emitted.
cargo test -p conveyor-actions --test integration keybind_gap_superseded_fixes

# The harness must be able to emit every scenario id it declares (no missing-id verdict).
python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id --json "$0" >/dev/null

if [ -z "$only" ] || [ "$only" = "KBR.SUPERSEDED.1914" ]; then
  echo "ok: KBR.SUPERSEDED.1914 api-readiness-bounded, api-readiness-fails-on-a-dead-dependency and api-readiness-probe-headroom are tagged on executed dedicated readiness tests"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SUPERSEDED.1917" ]; then
  echo "ok: KBR.SUPERSEDED.1917 readiness-probe-budget, readiness-endpoints-live and readiness-cause-recorded are tagged on executed dedicated readiness/incident tests"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SUPERSEDED.1924" ]; then
  echo "ok: KBR.SUPERSEDED.1924 P3.1.1 and P3.2.1 are tagged on executed dedicated walk coverage instrument tests"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SUPERSEDED.1942" ]; then
  echo "ok: KBR.SUPERSEDED.1942 SESSRETRY.2, TURNLEVER.1 and TURNLEVER.2 are tagged on executed dedicated S18 evidence proof tests"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SUPERSEDED.1954" ]; then
  echo "ok: KBR.SUPERSEDED.1954 seed-status.1 is tagged on an executed dedicated seed status test"
fi
if [ -z "$only" ] || [ "$only" = "KBR.SUPERSEDED.2042" ]; then
  echo "ok: KBR.SUPERSEDED.2042 TURNCEIL.4 is tagged on an executed dedicated 32-turn probe evidence test"
fi
