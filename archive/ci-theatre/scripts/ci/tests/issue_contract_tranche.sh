#!/usr/bin/env bash
# Fixture matrix for the issue-content contract's Programme | Tranche resolution (conveyor#3328,
# ARMP3.2): a numeric Programme Tranche resolves against the programme's tranche rows, refuses a
# missing/planned/retired/review-missing row, and fails closed when the configured tranche source
# is absent or unreadable. Offline and deterministic: every input is a temporary body plus the
# committed tranche-table fixture; no network, no git writes, no clock.
#
# @verify=TRANCHE.1 an authorised, reviewed tranche is accepted, including a review_missing flag
#   resolved by its linked authorisation review (a continue review of this or the previous tranche,
#   the store's engine rule)
# @verify=TRANCHE.2 a missing, planned, retired, review-missing (unlinked) or
#   authorised-without-authorised_at tranche is refused with its number and state
# @verify=TRANCHE.3 an unreadable tranche source fails closed
# @verify=TRANCHE.4 a tranche table with no accepted tranche at all (the post-reset freeze,
#   every tranche planned) leaves the tranche-authorisation rule not in force, like the
#   sequencing gate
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

  # The live tranche 17 shape (conveyor#3067): the row is authorised with authorised_at set and
  # the reconciliation still flags review_missing (its own review is absent), but
  # authorisation_review_id names a `continue` review of the previous tranche (16). The store's
  # engine rule accepts that link (`assert_project_tranche_authorised_tx`), so the contract
  # accepts it too; a genuinely unlinked review_missing flag still refuses (TRANCHE.2).
  linked="$tmp/tranche-17-linked.md"
  write_body 17 "$linked"
  if python3 - "$FIXTURE" <<'PY'
import json
import sys

table = json.load(open(sys.argv[1], encoding="utf-8"))
row = next(t for t in table["tranches"] if t["number"] == 17)
recon = next(r for r in table["tranche_reconciliation"] if r["number"] == 17)
assert "review_missing" in (recon.get("flags") or []), recon
review = next(
    r for r in table["tranche_reviews"] if r["id"] == row["authorisation_review_id"]
)
prev = next(t for t in table["tranches"] if t["number"] == 16)
assert review["decision"] == "continue", review
assert review["tranche_id"] == prev["id"], (review, prev)
PY
  then
    linked_fixture_ok=0
  else
    linked_fixture_ok=1
  fi
  rc17=0
  out17=$($B --contract-body "$linked" --tranche-table "$FIXTURE" --json 2>&1) || rc17=$?
  if [ "$linked_fixture_ok" -eq 0 ] && [ "$rc17" -eq 0 ] \
    && [[ "$out17" == *'"ready": true'* ]] && [[ "$out17" != *"review-missing"* ]]; then
    ok "TRANCHE.1 an authorised tranche 17 whose review_missing flag is resolved by the previous tranche's continue review is accepted"
  else
    bad "TRANCHE.1 the linked authorisation review of the previous tranche was refused (fixture=$linked_fixture_ok, rc=$rc17): $out17"
  fi

  # When the projection carries tenant_id on the tranche row, the previous tranche and the
  # review, all three must agree with the row (the store join `r.tenant_id = t.tenant_id`).
  tenant_fixture="$tmp/tranches-tenant-match.json"
  python3 -I - "$FIXTURE" "$tenant_fixture" <<'PY'
import json
import sys

table = json.load(open(sys.argv[1], encoding="utf-8"))
for number in (16, 17):
    next(t for t in table["tranches"] if t["number"] == number)["tenant_id"] = "tenant-main"
next(r for r in table["tranche_reviews"] if r["id"] == "review-16")["tenant_id"] = "tenant-main"
json.dump(table, open(sys.argv[2], "w", encoding="utf-8"))
PY
  rc17t=0
  out17t=$($B --contract-body "$linked" --tranche-table "$tenant_fixture" --json 2>&1) || rc17t=$?
  if [ "$rc17t" -eq 0 ] && [[ "$out17t" == *'"ready": true'* ]]; then
    ok "TRANCHE.1 a previous-tranche continue review with a matching tenant_id on all rows is accepted"
  else
    bad "TRANCHE.1 a matching tenant_id on the tranche, previous tranche and review was refused (rc=$rc17t): $out17t"
  fi

  # A genesis tranche reopened to authorised under an approved tranche.reopen gate has no
  # review row; its authorisation_approval_id + snapshot-derived authorisation_approval_approved
  # stand in for the review, so the contract accepts it without a review_missing gap. Without
  # the approved flag the same row fails closed as review-missing.
  approval_fixture="$tmp/tranches-reopen-approval.json"
  cat >"$approval_fixture" <<'JSON'
{
  "tranches": [
    {"id": "tranche-genesis", "number": 0, "programme_id": "programme-main", "name": "Tranche 0",
     "state": "authorised", "authorised_at": "2026-12-25T00:00:00+00:00", "review_at": null,
     "authorisation_review_id": null, "authorisation_approval_id": "approval-reopen",
     "authorisation_approval_approved": true}
  ],
  "tranche_reviews": [],
  "tranche_reconciliation": [
    {"number": 0, "flags": [], "authorised": true, "authorisation_approval_id": "approval-reopen",
     "authorisation_approval_approved": true, "review": null}
  ]
}
JSON
  reopened="$tmp/tranche-0-reopen-approval.md"
  write_body 0 "$reopened"
  rc_ra=0
  out_ra=$($B --contract-body "$reopened" --tranche-table "$approval_fixture" --json 2>&1) || rc_ra=$?
  if [ "$rc_ra" -eq 0 ] && [[ "$out_ra" == *'"ready": true'* ]] && [[ "$out_ra" != *"review-missing"* ]]; then
    ok "TRANCHE.1 an approved tranche.reopen authorisation approval authorises a reopened genesis tranche without a review row"
  else
    bad "TRANCHE.1 a reopened genesis tranche authorised by an approved tranche.reopen gate was refused (rc=$rc_ra): $out_ra"
  fi

  unapproved_fixture="$tmp/tranches-reopen-unapproved.json"
  python3 -I - "$approval_fixture" "$unapproved_fixture" <<'PY'
import json, sys
table = json.load(open(sys.argv[1], encoding="utf-8"))
row = table["tranches"][0]
recon = table["tranche_reconciliation"][0]
row["authorisation_approval_approved"] = False
row["authorisation_approval_id"] = None
recon["authorisation_approval_approved"] = False
recon["authorisation_approval_id"] = None
recon["authorised"] = False
recon["flags"] = ["review_missing"]
json.dump(table, open(sys.argv[2], "w", encoding="utf-8"))
PY
  rc_ru=0
  out_ru=$($B --contract-body "$reopened" --tranche-table "$unapproved_fixture" --json 2>&1) || rc_ru=$?
  if [ "$rc_ru" -eq 1 ] && [[ "$out_ru" == *'"ready": false'* ]] && [[ "$out_ru" == *"review-missing"* ]]; then
    ok "TRANCHE.1 an unapproved reopen approval does not authorise the tranche (review-missing refused)"
  else
    bad "TRANCHE.1 a tranche without an approved reopen approval was not refused as review-missing (rc=$rc_ru): $out_ru"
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

  # Negative variants of the tranche-17 link: the store rule compares programme_id by SQL
  # equality (NULL fails closed) and tenant_id across the tranche, previous tranche and review.
  # Each mutation of the valid fixture must refuse the review_missing flag as unresolved.
  body17="$tmp/tranche-17-neg.md"
  write_body 17 "$body17"
  python3 -I - "$FIXTURE" "$tmp" <<'PY'
import json
import sys
from pathlib import Path

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
out = Path(sys.argv[2])


def write(name: str, mutate) -> None:
    table = json.loads(json.dumps(fixture))
    mutate(table)
    (out / name).write_text(json.dumps(table), encoding="utf-8")


def prev_other_programme(table):
    next(t for t in table["tranches"] if t["number"] == 16)["programme_id"] = "programme-other"


def non_continue(table):
    next(r for r in table["tranche_reviews"] if r["id"] == "review-16")["decision"] = "stop"


def prev_no_programme(table):
    del next(t for t in table["tranches"] if t["number"] == 16)["programme_id"]


def review_foreign_tenant(table):
    next(t for t in table["tranches"] if t["number"] in (16, 17))["tenant_id"] = "tenant-main"
    next(r for r in table["tranche_reviews"] if r["id"] == "review-16")["tenant_id"] = "tenant-other"


write("tranches-other-programme.json", prev_other_programme)
write("tranches-non-continue.json", non_continue)
write("tranches-prev-no-programme.json", prev_no_programme)
write("tranches-foreign-tenant.json", review_foreign_tenant)
PY
  neg_ok=1
  for variant in other-programme non-continue prev-no-programme foreign-tenant; do
    rc_neg=0
    out_neg=$($B --contract-body "$body17" --tranche-table "$tmp/tranches-$variant.json" --json 2>&1) || rc_neg=$?
    if [ "$rc_neg" -eq 1 ] && [[ "$out_neg" == *'"ready": false'* ]] \
      && [[ "$out_neg" == *"Tranche 17"* ]] && [[ "$out_neg" == *"review-missing"* ]]; then
      :
    else
      neg_ok=0
      bad "TRANCHE.2 the $variant variant of the tranche-17 link was not refused as review-missing (rc=$rc_neg): $out_neg"
    fi
  done
  if [ "$neg_ok" -eq 1 ]; then
    ok "TRANCHE.2 unrelated-programme, non-continue, missing-programme_id and foreign-tenant review links are refused"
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


# ---------------------------------------------------------------- TRANCHE.4
if runs TRANCHE.4; then
  body="$tmp/tranche-0-planned-table.md"
  write_body 0 "$body"
  planned="$tmp/tranches-all-planned.json"
  python3 -I - "$FIXTURE" "$planned" <<'PYT4'
import json
import sys

table = json.load(open(sys.argv[1], encoding="utf-8"))
for row in table.get("tranches") or []:
    row["state"] = "planned"
    row["authorised_at"] = None
for recon in table.get("tranche_reconciliation") or []:
    recon["authorised"] = False
open(sys.argv[2], "w", encoding="utf-8").write(json.dumps(table))
PYT4
  rc4=0
  out4=$($B --contract-body "$body" --tranche-table "$planned" --json 2>&1) || rc4=$?
  if [ "$rc4" -eq 0 ] && [[ "$out4" == *'"ready": true'* ]] \
    && [[ "$out4" != *"not an authorised or closed tranche"* ]]; then
    ok "TRANCHE.4 an all-planned tranche table (the post-reset freeze) is not in force and accepts the declared tranche"
  else
    bad "TRANCHE.4 the all-planned post-reset tranche table refused the declared tranche (rc=$rc4): $out4"
  fi
fi

exit "$fail"
