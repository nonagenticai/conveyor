#!/usr/bin/env bash
# Fixture matrix for the issue-content contract's Programme | Tranche resolution (conveyor#3328,
# ARMP3.2): a numeric Programme Tranche resolves against the programme's tranche rows, refuses a
# missing/planned/retired/review-missing row, and fails closed when the configured tranche source
# is absent or unreadable. Offline and deterministic: every input is a temporary body plus the
# committed tranche-table fixture; no network, no git writes, no clock.
#
# @verify=TRANCHE.1 an authorised, reviewed tranche is accepted
# @verify=TRANCHE.2 a missing, planned, retired, review-missing or authorised-without-authorised_at
#   tranche is refused with its number and state
# @verify=TRANCHE.3 an unreadable tranche source fails closed
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

B="python3 scripts/ci/board.py"
FIXTURE="scripts/ci/tests/fixtures/tranches.json"

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  case "$1" in
    "$only"[a-z]) return 0 ;;
  esac
  return 1
}

write_body() { # tranche out
  local tranche="$1" out="$2"
  cat >"$out" <<BODY
### Goal
A unit resolves its Programme Tranche against the programme tranche rows.

### Plan / audit source
\`docs/plans/03-DELIVERY.md\` § "Issue content contract".

### Programme

| Field | Value |
|---|---|
| Tranche | ${tranche} |
| Brief | project-brief-p0 |
| ADM phase/plateau | none (no architecture change) |
| Benefits | enabling — no direct benefit |

### References
| Kind | Reference | Resolves at |
|---|---|---|
| Spec | \`docs/SPEC.md\` §5.8 | main@abc1234 |

### Baseline
- Code: \`main@abc1234\`, measured 2026-12-22

### User story
As a delivery session, I want the unit contract enforced, so that a unit is ready before it is claimed.

### Parts and acceptance criteria

### P1 — the part
- **TRANCHEFIX.1** Given a state, when an act, then an outcome.
  @verify=TRANCHEFIX.1
  Scenario: the part does its job
    Given a state
    When an act
    Then an outcome
  Verify: \`bash scripts/ci/tests/issue_dor.sh TRANCHEFIX.1\`

### Dependencies
| Relation | Issue | Why | State |
|---|---|---|---|
| blocks | #782 | the site reads the register | open |

### Definition of ready
- [x] **Independent** — no \`blocked-by\`; one new file
- [x] **Negotiable** — the checker's shape is fixed by #934
- [x] **Valuable** — removes gap F2 in 07-BDD-DELIVERY.md
- [x] **Estimable** — four files; baseline main@a037cd90
- [x] **Small** — four files and one PR
- [x] **Testable** — TRANCHEFIX.1 runs board.py --self-test

### Definition of done

| Acceptance scenario | Evidence at completion | Verify: |
|---|---|---|
| TRANCHEFIX.1 | to fill | \`bash scripts/ci/tests/issue_dor.sh TRANCHEFIX.1\` |
BODY
}

# ---------------------------------------------------------------- TRANCHE.1
if runs TRANCHE.1; then
  body="$tmp/tranche-0.md"
  write_body 0 "$body"
  direct=0
  if python3 - "$body" "$FIXTURE" <<'PY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract as contract

body = open(sys.argv[1], encoding="utf-8").read()
table = json.load(open(sys.argv[2], encoding="utf-8"))
gaps = contract.programme_gaps(
    body, strict_values=True, tranche_table=table, tranche_source=sys.argv[2]
)
assert gaps == [], gaps
PY
  then
    direct=0
  else
    direct=1
  fi
  rc=0
  out=$($B --contract-body "$body" --tranche-table "$FIXTURE" 2>&1) || rc=$?
  jrc=0
  jout=$($B --contract-body "$body" --tranche-table "$FIXTURE" --json 2>&1) || jrc=$?
  if [ "$direct" -eq 0 ] && [ "$rc" -eq 0 ] && [ "$jrc" -eq 0 ] \
    && [[ "$out" == *"complete"* && "$out" != *"not ready"* ]] \
    && [[ "$jout" == *'"ready": true'* ]]; then
    ok "TRANCHE.1 a closed, authorised, reviewed tranche 0 is accepted with no Programme gap"
  else
    bad "TRANCHE.1 an authorised reviewed tranche 0 was refused (direct=$direct, rc=$rc, json=$jrc): $out $jout"
  fi

  # The closed legacy shape (live tranches 0 and 14): authorised_at is absent and the snapshot
  # reconciliation carries the explicit authorisation with a recorded review. It is accepted
  # without fabricating an authorised_at timestamp.
  legacy="$tmp/tranche-14-legacy.md"
  write_body 14 "$legacy"
  if python3 - "$FIXTURE" <<'PY'
import json
import sys

table = json.load(open(sys.argv[1], encoding="utf-8"))
row = next(t for t in table["tranches"] if t["number"] == 14)
assert row["authorised_at"] is None, row
recon = next(r for r in table["tranche_reconciliation"] if r["number"] == 14)
assert recon.get("authorised") is True, recon
PY
  then
    fixture_ok=0
  else
    fixture_ok=1
  fi
  rc14=0
  out14=$($B --contract-body "$legacy" --tranche-table "$FIXTURE" --json 2>&1) || rc14=$?
  if [ "$fixture_ok" -eq 0 ] && [ "$rc14" -eq 0 ] \
    && [[ "$out14" == *'"ready": true'* ]]; then
    ok "TRANCHE.1 a closed legacy tranche 14 with authorised_at null and reconciliation authorised true is accepted"
  else
    bad "TRANCHE.1 the reconciliation-authorised legacy tranche 14 was refused (fixture=$fixture_ok, rc=$rc14): $out14"
  fi
fi

# ---------------------------------------------------------------- TRANCHE.2
if runs TRANCHE.2; then
  body20="$tmp/tranche-20.md"
  body16="$tmp/tranche-16.md"
  body18="$tmp/tranche-18.md"
  body15="$tmp/tranche-15.md"
  body21="$tmp/tranche-21.md"
  write_body 20 "$body20"
  write_body 16 "$body16"
  write_body 18 "$body18"
  write_body 15 "$body15"
  write_body 21 "$body21"

  rc20=0
  out20=$($B --contract-body "$body20" --tranche-table "$FIXTURE" --json 2>&1) || rc20=$?
  rc16=0
  out16=$($B --contract-body "$body16" --tranche-table "$FIXTURE" --json 2>&1) || rc16=$?
  rc18=0
  out18=$($B --contract-body "$body18" --tranche-table "$FIXTURE" --json 2>&1) || rc18=$?
  rc15=0
  out15=$($B --contract-body "$body15" --tranche-table "$FIXTURE" --json 2>&1) || rc15=$?
  rc21=0
  out21=$($B --contract-body "$body21" --tranche-table "$FIXTURE" --json 2>&1) || rc21=$?

  if [ "$rc20" -eq 1 ] && [[ "$out20" == *'"ready": false'* ]] \
    && [[ "$out20" == *"Tranche 20"* ]] && [[ "$out20" == *"missing"* ]]; then
    :
  else
    bad "TRANCHE.2 tranche 20 was not refused as missing (rc=$rc20): $out20"
  fi
  if [ "$rc16" -eq 1 ] && [[ "$out16" == *'"ready": false'* ]] \
    && [[ "$out16" == *"Tranche 16"* ]] && [[ "$out16" == *"planned"* ]]; then
    :
  else
    bad "TRANCHE.2 tranche 16 was not refused as planned (rc=$rc16): $out16"
  fi
  if [ "$rc18" -eq 1 ] && [[ "$out18" == *'"ready": false'* ]] \
    && [[ "$out18" == *"Tranche 18"* ]] && [[ "$out18" == *"retired"* ]]; then
    :
  else
    bad "TRANCHE.2 tranche 18 was not refused as retired (rc=$rc18): $out18"
  fi
  if [ "$rc15" -eq 1 ] && [[ "$out15" == *'"ready": false'* ]] \
    && [[ "$out15" == *"Tranche 15"* ]] && [[ "$out15" == *"review-missing"* ]]; then
    :
  else
    bad "TRANCHE.2 tranche 15 was not refused as review-missing (rc=$rc15): $out15"
  fi
  # Tranche 21 is `authorised` with authorised_at null, a recorded review, and both the row's
  # `authorised: true` flag and the reconciliation's `authorised: true` set: the fallback is
  # restricted to closed legacy tranches, so an authorised state still requires its own
  # authorised_at and is refused naming it.
  if [ "$rc21" -eq 1 ] && [[ "$out21" == *'"ready": false'* ]] \
    && [[ "$out21" == *"Tranche 21"* ]] && [[ "$out21" == *"authorised"* ]] \
    && [[ "$out21" == *"no authorised_at"* ]] && [[ "$out21" != *"review-missing"* ]]; then
    :
  else
    bad "TRANCHE.2 authorised tranche 21 with authorised_at null was not refused naming no authorised_at (rc=$rc21): $out21"
  fi
  if [ "$fail" -eq 0 ]; then
    ok "TRANCHE.2 missing 20, planned 16, retired 18, review-missing 15 and authorised-no-authorised_at 21 are refused and not ready"
  fi
fi

# ---------------------------------------------------------------- TRANCHE.3
if runs TRANCHE.3; then
  body="$tmp/tranche-0-unreadable.md"
  write_body 0 "$body"
  absent="$tmp/absent-tranches.json"
  malformed="$tmp/malformed-tranches.json"
  noarray="$tmp/no-tranches-array.json"
  printf '{not json\n' >"$malformed"
  printf '{"other": []}\n' >"$noarray"

  rc_abs=0
  out_abs=$($B --contract-body "$body" --tranche-table "$absent" --json 2>&1) || rc_abs=$?
  rc_bad=0
  out_bad=$($B --contract-body "$body" --tranche-table "$malformed" --json 2>&1) || rc_bad=$?
  rc_shape=0
  out_shape=$($B --contract-body "$body" --tranche-table "$noarray" --json 2>&1) || rc_shape=$?
  # The offline preview with no --tranche-table at all has no configured source and must fail
  # closed naming the missing source rather than skipping tranche resolution.
  rc_missing=0
  out_missing=$($B --contract-body "$body" --json 2>&1) || rc_missing=$?

  ok3=1
  if [ "$rc_abs" -eq 1 ] && [[ "$out_abs" == *"$absent"* ]] \
    && [[ "$out_abs" == *"unreadable"* ]] && [[ "$out_abs" == *'"ready": false'* ]] \
    && [[ "$out_abs" != *'"ready": true'* ]]; then
    :
  else
    ok3=0
    bad "TRANCHE.3 an absent tranche source did not fail closed naming the source (rc=$rc_abs): $out_abs"
  fi
  if [ "$rc_bad" -eq 1 ] && [[ "$out_bad" == *"$malformed"* ]] \
    && [[ "$out_bad" == *"unreadable"* ]] && [[ "$out_bad" == *'"ready": false'* ]] \
    && [[ "$out_bad" != *'"ready": true'* ]]; then
    :
  else
    ok3=0
    bad "TRANCHE.3 a malformed tranche source did not fail closed naming the source (rc=$rc_bad): $out_bad"
  fi
  if [ "$rc_shape" -eq 1 ] && [[ "$out_shape" == *"$noarray"* ]] \
    && [[ "$out_shape" == *"unreadable"* ]] && [[ "$out_shape" == *'"ready": false'* ]] \
    && [[ "$out_shape" != *'"ready": true'* ]]; then
    :
  else
    ok3=0
    bad "TRANCHE.3 a tranche source with no tranches array did not fail closed naming the source (rc=$rc_shape): $out_shape"
  fi
  if [ "$rc_missing" -eq 1 ] && [[ "$out_missing" == *"Tranche 0"* ]] \
    && [[ "$out_missing" == *"--tranche-table"* ]] \
    && [[ "$out_missing" == *"unreadable"* ]] \
    && [[ "$out_missing" == *'"ready": false'* ]] \
    && [[ "$out_missing" != *'"ready": true'* ]]; then
    :
  else
    ok3=0
    bad "TRANCHE.3 the offline preview with no tranche source did not fail closed naming the missing source (rc=$rc_missing): $out_missing"
  fi
  if [ "$ok3" -eq 1 ]; then
    ok "TRANCHE.3 an absent or unreadable tranche source fails closed naming the source and is never ready"
  fi
fi

exit "$fail"
