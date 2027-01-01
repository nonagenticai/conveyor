#!/usr/bin/env bash
# closure_t10_governance_gates.sh — the five T10 governance-gate P1 findings are delivered and
# carried by ONE OPEN T10 unit (#3064).
#
#   bash scripts/ci/tests/closure_t10_governance_gates.sh
#   bash scripts/ci/tests/closure_t10_governance_gates.sh CLOWN.T10.1
#   bash scripts/ci/tests/closure_t10_governance_gates.sh CLOWN.T10.2
#   bash scripts/ci/tests/closure_t10_governance_gates.sh CLOWN.T10.3
#   bash scripts/ci/tests/closure_t10_governance_gates.sh CLOWN.T10.4
#   bash scripts/ci/tests/closure_t10_governance_gates.sh CLOWN.T10.5
#
# Offline: the carrier ledger (`docs/evidence/closure-open-items.json`) is resolved against the
# issue registry first and the owners supplement
# (`docs/evidence/closure-open-owners.json`) second; the finding's delivery is witnessed
# statically in the tree (file + symbol/marker greps; the Rust compile/test verdict is preflight,
# never run here). A carrier that is absent, not OPEN, not T10, or points at a former carrier is
# refused.
#
# @verify=CLOWN.T10.1 — v1-p83-1 (tranche authorisation/review evidence) is carried by OPEN T10
#                        #3064 and delivered: store/actions tranche-review tests (work is
#                        authorised in every non-retired tranche; a retired tranche is refused)
#                        + typed evidence test + the `closure_tranche_not_authorised` refusal
#                        exist in the tree.
# @verify=CLOWN.T10.2 — v1-p83-2 (benefit measurement typed baseline/post) is carried by OPEN T10
#                        #3064 and delivered: the benefit_lifecycle tests (realized needs evidence,
#                        timestamps alone refused, placeholder refused, typed baseline/post) and
#                        LIFE.2 exist in the tree.
# @verify=CLOWN.T10.3 — v1-p83-3 (BCM/benefit ownership typed) is carried by OPEN T10 #3064 and
#                        delivered: every seeded benefit resolves both job owners, the typed
#                        owner/tranche-baseline test and LIFE.3 exist in the tree.
# @verify=CLOWN.T10.4 — v1-p83-4 (tranche baseline approved and in its programme) is carried by
#                        OPEN T10 #3064 and delivered: the store tranche-baseline test exists.
# @verify=CLOWN.T10.5 — v1-p83-5 (`programmes.update` closure gate) is carried by OPEN T10 #3064
#                        and delivered: the closure-gate test, review+plan close test (LIFE.5),
#                        `assert_programme_can_close_tx` and the spine closure-gate refusals exist.
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

ledger="docs/evidence/closure-open-items.json"
registry=""
owners="docs/evidence/closure-open-owners.json"
unit="3064"
former="2090"

want="${1:-all}"
case "$want" in
  all|CLOWN.T10.1|CLOWN.T10.2|CLOWN.T10.3|CLOWN.T10.4|CLOWN.T10.5) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_t10_governance_gates.sh [all|CLOWN.T10.1|CLOWN.T10.2|CLOWN.T10.3|CLOWN.T10.4|CLOWN.T10.5]" >&2
    exit 2
    ;;
esac

fail=0

# carrier_open FINDING — the ledger records a row containing `FINDING` whose carrier is
# issue:3064, #3064 resolves OPEN with the T10 label (registry first, owners supplement second),
# the former carrier #2090 is not OPEN, and closure-open-items.py --check exits 0.
carrier_open() {
  local finding="$1" rc out
  for f in "$ledger" "$owners"; do
    if [ ! -s "$f" ]; then
      echo "$f is missing or empty" >&2
      return 1
    fi
  done
  python3 -I - "$ledger" "$registry" "$owners" "$finding" "$unit" "$former" <<'PY' || return 1
import json
import os
import sys

ledger = json.load(open(sys.argv[1], encoding="utf-8"))
registry = json.load(open(sys.argv[2], encoding="utf-8")) if os.path.exists(sys.argv[2]) else {"issues": []}
owners = json.load(open(sys.argv[3], encoding="utf-8"))
finding, unit, former = sys.argv[4], int(sys.argv[5]), int(sys.argv[6])

rows = {row["number"]: row for row in registry.get("issues", [])}
for row in owners.get("issues", []):
    rows.setdefault(row["number"], row)

def state_of(number):
    row = rows.get(number)
    if row is None:
        return None
    value = row.get("state")
    return str(value).strip().upper() if value is not None else None

def label_names(number):
    row = rows.get(number) or {}
    names = set()
    for label in row.get("labels", []) or []:
        if isinstance(label, str):
            names.add(label)
        elif isinstance(label, dict) and label.get("name"):
            names.add(label["name"])
    return names

problems = []
matches = []
for review in ledger.get("reviews", []):
    for item in review.get("items", []):
        text = item.get("text") or ""
        if "`" + finding + "`" in text:
            matches.append((review.get("review"), item.get("carrier")))
if not matches:
    problems.append(f"{finding} is not recorded in the ledger")
for review, carrier in matches:
    if carrier != f"issue:{unit}":
        problems.append(f"{review} :: {finding} carrier is {carrier!r}, not issue:{unit}")
if state_of(unit) != "OPEN":
    problems.append(f"#{unit} is {state_of(unit)}, not OPEN")
if "T10" not in label_names(unit):
    problems.append(f"#{unit} does not carry the T10 label")
if state_of(former) == "OPEN":
    problems.append(f"former carrier #{former} is unexpectedly OPEN")
if problems:
    print("\n".join(problems[:20]))
    raise SystemExit(1)
print(f"{finding}: {len(matches)} ledger row(s) carried by OPEN T10 #{unit} (former #{former} not OPEN)")
PY
  rc=0
  out="$(python3 -I scripts/closure-open-items.py --check 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    printf '%s\n' "$out" >&2
    echo "closure-open-items.py --check exited $rc" >&2
    return 1
  fi
  return 0
}

t10_1() {
  local missing=""
  if ! carrier_open "v1-p83-1"; then
    echo "FAIL: CLOWN.T10.1 v1-p83-1 is not carried by OPEN T10 unit #$unit" >&2; fail=1
    return
  fi
  # #4677 witness equivalence: the pre-unlock witness
  # a_project_cannot_start_on_a_tranche_without_an_authorisation_review asserted that a bare
  # authorised state without a review link was refused. The owner's unlock ruling removed that
  # link requirement (planned/live tranches are work-authorised), so the equivalent present
  # witness is the planned/live work-authorisation pair below, which now also asserts the
  # paused/stopped/retired refusal (closure_tranche_not_authorised remains in programme.rs).
  grep -qF -- "fn a_project_in_a_planned_tranche_is_work_authorised(" crates/store/tests/tranche_review.rs 2>/dev/null || missing="$missing crates/store/tests/tranche_review.rs:a_project_in_a_planned_tranche_is_work_authorised"
  grep -qF -- "fn a_project_in_a_live_tranche_starts_without_an_authorisation_review(" crates/store/tests/tranche_review.rs 2>/dev/null || missing="$missing crates/store/tests/tranche_review.rs:a_project_in_a_live_tranche_starts_without_an_authorisation_review"
  grep -qF -- "fn a_review_refuses_an_unapproved_or_wrong_kind_baseline(" crates/store/tests/tranche_review.rs 2>/dev/null || missing="$missing crates/store/tests/tranche_review.rs:a_review_refuses_an_unapproved_or_wrong_kind_baseline"
  grep -qF -- "fn authorisation_and_review_evidence_are_typed(" crates/actions/tests/tranche_review_evidence.rs 2>/dev/null || missing="$missing crates/actions/tests/tranche_review_evidence.rs:authorisation_and_review_evidence_are_typed"
  grep -qF -- "@verify=LIFE.6" crates/actions/tests/tranche_review_evidence.rs 2>/dev/null || missing="$missing crates/actions/tests/tranche_review_evidence.rs:@verify=LIFE.6"
  grep -qF -- "closure_tranche_not_authorised" crates/actions/src/programme.rs 2>/dev/null || missing="$missing crates/actions/src/programme.rs:closure_tranche_not_authorised"
  if [ -n "$missing" ]; then
    echo "FAIL: CLOWN.T10.1 v1-p83-1 delivery witness missing:$missing" >&2; fail=1
    return
  fi
  echo "ok: CLOWN.T10.1 v1-p83-1 carried by OPEN T10 #$unit and delivered (tranche authorisation/review witnesses present)"
}

t10_2() {
  local missing=""
  if ! carrier_open "v1-p83-2"; then
    echo "FAIL: CLOWN.T10.2 v1-p83-2 is not carried by OPEN T10 unit #$unit" >&2; fail=1
    return
  fi
  grep -qF -- "fn a_realized_status_needs_evidence_behind_the_readings(" crates/actions/tests/benefit_lifecycle.rs 2>/dev/null || missing="$missing crates/actions/tests/benefit_lifecycle.rs:a_realized_status_needs_evidence_behind_the_readings"
  grep -qF -- "fn a_realized_status_is_refused_on_timestamps_alone(" crates/actions/tests/benefit_lifecycle.rs 2>/dev/null || missing="$missing crates/actions/tests/benefit_lifecycle.rs:a_realized_status_is_refused_on_timestamps_alone"
  grep -qF -- "fn a_placeholder_measurement_is_refused(" crates/actions/tests/benefit_lifecycle.rs 2>/dev/null || missing="$missing crates/actions/tests/benefit_lifecycle.rs:a_placeholder_measurement_is_refused"
  grep -qF -- "fn a_measurement_requires_typed_baseline_and_post(" crates/actions/tests/benefit_lifecycle.rs 2>/dev/null || missing="$missing crates/actions/tests/benefit_lifecycle.rs:a_measurement_requires_typed_baseline_and_post"
  grep -qF -- "@verify=LIFE.2" crates/actions/tests/benefit_lifecycle.rs 2>/dev/null || missing="$missing crates/actions/tests/benefit_lifecycle.rs:@verify=LIFE.2"
  if [ -n "$missing" ]; then
    echo "FAIL: CLOWN.T10.2 v1-p83-2 delivery witness missing:$missing" >&2; fail=1
    return
  fi
  echo "ok: CLOWN.T10.2 v1-p83-2 carried by OPEN T10 #$unit and delivered (typed benefit measurement witnesses present)"
}

t10_3() {
  local missing=""
  if ! carrier_open "v1-p83-3"; then
    echo "FAIL: CLOWN.T10.3 v1-p83-3 is not carried by OPEN T10 unit #$unit" >&2; fail=1
    return
  fi
  grep -qF -- "fn every_seeded_benefit_resolves_both_job_owners(" crates/store/tests/seed_programme_definition.rs 2>/dev/null || missing="$missing crates/store/tests/seed_programme_definition.rs:every_seeded_benefit_resolves_both_job_owners"
  grep -qF -- "fn an_owner_is_typed_and_a_tranche_baseline_is_approved(" crates/actions/tests/benefits_accountability.rs 2>/dev/null || missing="$missing crates/actions/tests/benefits_accountability.rs:an_owner_is_typed_and_a_tranche_baseline_is_approved"
  grep -qF -- "@verify=LIFE.3" crates/actions/tests/benefits_accountability.rs 2>/dev/null || missing="$missing crates/actions/tests/benefits_accountability.rs:@verify=LIFE.3"
  if [ -n "$missing" ]; then
    echo "FAIL: CLOWN.T10.3 v1-p83-3 delivery witness missing:$missing" >&2; fail=1
    return
  fi
  echo "ok: CLOWN.T10.3 v1-p83-3 carried by OPEN T10 #$unit and delivered (typed ownership witnesses present)"
}

t10_4() {
  local missing=""
  if ! carrier_open "v1-p83-4"; then
    echo "FAIL: CLOWN.T10.4 v1-p83-4 is not carried by OPEN T10 unit #$unit" >&2; fail=1
    return
  fi
  grep -qF -- "fn a_tranche_baseline_must_be_approved_and_in_its_programme(" crates/store/tests/tranche_review.rs 2>/dev/null || missing="$missing crates/store/tests/tranche_review.rs:a_tranche_baseline_must_be_approved_and_in_its_programme"
  if [ -n "$missing" ]; then
    echo "FAIL: CLOWN.T10.4 v1-p83-4 delivery witness missing:$missing" >&2; fail=1
    return
  fi
  echo "ok: CLOWN.T10.4 v1-p83-4 carried by OPEN T10 #$unit and delivered (tranche-baseline approval witness present)"
}

t10_5() {
  local missing=""
  if ! carrier_open "v1-p83-5"; then
    echo "FAIL: CLOWN.T10.5 v1-p83-5 is not carried by OPEN T10 unit #$unit" >&2; fail=1
    return
  fi
  grep -qF -- "fn programmes_update_runs_the_closure_gate_before_closing(" crates/actions/tests/programme_close.rs 2>/dev/null || missing="$missing crates/actions/tests/programme_close.rs:programmes_update_runs_the_closure_gate_before_closing"
  grep -qF -- "fn a_programme_close_needs_a_review_and_a_plan(" crates/actions/tests/tranche_review_evidence.rs 2>/dev/null || missing="$missing crates/actions/tests/tranche_review_evidence.rs:a_programme_close_needs_a_review_and_a_plan"
  grep -qF -- "@verify=LIFE.5" crates/actions/tests/tranche_review_evidence.rs 2>/dev/null || missing="$missing crates/actions/tests/tranche_review_evidence.rs:@verify=LIFE.5"
  grep -qF -- "assert_programme_can_close_tx" crates/store/src/portfolio.rs 2>/dev/null || missing="$missing crates/store/src/portfolio.rs:assert_programme_can_close_tx"
  grep -qF -- "programme_closure_asset_missing" crates/actions/src/spine/mod.rs 2>/dev/null || missing="$missing crates/actions/src/spine/mod.rs:programme_closure_asset_missing"
  grep -qF -- "programme_realization_plan_missing" crates/actions/src/spine/mod.rs 2>/dev/null || missing="$missing crates/actions/src/spine/mod.rs:programme_realization_plan_missing"
  if [ -n "$missing" ]; then
    echo "FAIL: CLOWN.T10.5 v1-p83-5 delivery witness missing:$missing" >&2; fail=1
    return
  fi
  echo "ok: CLOWN.T10.5 v1-p83-5 carried by OPEN T10 #$unit and delivered (programmes.update closure-gate witnesses present)"
}

[ "$want" = "all" ] || [ "$want" = "CLOWN.T10.1" ] && t10_1
[ "$want" = "all" ] || [ "$want" = "CLOWN.T10.2" ] && t10_2
[ "$want" = "all" ] || [ "$want" = "CLOWN.T10.3" ] && t10_3
[ "$want" = "all" ] || [ "$want" = "CLOWN.T10.4" ] && t10_4
[ "$want" = "all" ] || [ "$want" = "CLOWN.T10.5" ] && t10_5

exit "$fail"
