#!/usr/bin/env bash
# tranche_review_order.sh — out-of-order tranche review acceptance harness (#3398 D1 follow-up).
#
# @verify=TREV.1 — an earlier tranche's `continue` review records and closes it when the
#   successor tranche was already reviewed and closed by its own governed continue review.
# @verify=TREV.2 — a `continue` review whose next tranche is authorised but not reviewed is
#   still refused with no review row written.
#
# Usage: bash scripts/ci/tests/tranche_review_order.sh [TREV.1|TREV.2]
#
# Offline binding witness only: no compiling `cargo` runs here. The dedicated Rust tests in
# crates/store/tests/tranche_review.rs carry the behaviour and the literal verify tags; the
# store nextest suite compiles and runs them in preflight.yml and the ci-public checks-shard
# suites. This harness checks the literal tags, the delivered seams the tests exercise, and
# runs verify_id_audit on its own verdict lines; the `ok:` lines print only on success.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|TREV.1|TREV.2) ;;
  *)
    echo "tranche_review_order: unknown scenario: $only" >&2
    exit 2
    ;;
esac

TEST_FILE="crates/store/tests/tranche_review.rs"
STORE_FILE="crates/store/src/spine.rs"
fail=0
bad() { echo "FAIL: $1" >&2; fail=1; }

if [ ! -f "$ROOT/$TEST_FILE" ]; then
  echo "FAIL: $TEST_FILE is missing" >&2
  exit 1
fi
if grep -q '#\[ignore' "$ROOT/$TEST_FILE"; then
  echo "FAIL: a dedicated test in $TEST_FILE is #[ignore]d" >&2
  exit 1
fi

check_key() { # scenario-id key
  local id="$1" key="$2"
  if ! grep -qF "@verify=${key}" "$ROOT/$TEST_FILE"; then
    bad "$id: literal @verify=${key} is missing from $TEST_FILE"
  fi
}

check_seam() { # label needle file
  local label="$1" needle="$2" file="$3"
  if ! grep -qF "$needle" "$ROOT/$file"; then
    bad "$label: the seam '$needle' is missing from $file"
  fi
}

if [ -z "$only" ] || [ "$only" = "TREV.1" ]; then
  check_key TREV.1 TREV.1
  check_seam TREV.1 "continue_records_an_earlier_tranche_review_after_the_successor_closed" "$TEST_FILE"
  check_seam TREV.1 'row.state == "closed"' "$STORE_FILE"
  check_seam TREV.1 "decision = 'continue'" "$STORE_FILE"
fi

if [ -z "$only" ] || [ "$only" = "TREV.2" ]; then
  check_key TREV.2 TREV.2
  check_seam TREV.2 "continue_refuses_a_next_tranche_not_planned" "$TEST_FILE"
  check_seam TREV.2 "NextTrancheNotPlanned" "$STORE_FILE"
fi

if ! python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id \
  --json "$ROOT/scripts/ci/tests/tranche_review_order.sh" >/dev/null; then
  bad "verify_id_audit refused the harness verdict lines"
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi

emits() {
  [ -z "$only" ] || [ "$1" = "$only" ]
}

if emits TREV.1; then echo "ok: TREV.1 an earlier tranche's continue review records after its successor closed"; fi
if emits TREV.2; then echo "ok: TREV.2 a continue review with a not-planned successor is refused with no review row"; fi
exit 0
