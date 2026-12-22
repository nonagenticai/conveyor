#!/usr/bin/env bash
# Fixture matrix for the readiness gates (#2472): the contract verdict is one machine-readable
# record; an unfilled DoD evidence cell is a gap; `--claim-check` refuses an unready unit before it
# consults the cap; `--not-ready` leads with the cheapest repair; and the standard names the gates.
# Offline: the issue/lane/queue payloads are pinned through board.py's documented env seams.
#
# @verify=DORGATE.1 the readiness verdict is unit-contract/v1; the evidence rule fires
#   where the PR body is judged
# @verify=DORGATE.2 the claim check refuses an unready unit before it consults the cap
# @verify=DORGATE.8 the not-ready queue leads with the fewest gaps
# @verify=DORGATE.9 the spec and the contract name both refusal codes
# @verify=DORGATE.10 the studio panel renders the verdict and the registry publishes it
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# The online readiness modes resolve the Programme Tranche against the rendered snapshot
# (conveyor#3328); pin a closed, authorised, reviewed tranche 1 table so the fixture does not
# depend on a materialised design pack.
tranche_table="$tmp/tranche-table.json"
cat >"$tranche_table" <<'JSON'
{
  "tranches": [
    {"id": "t1", "number": 1, "state": "closed", "authorised_at": "2026-11-21T00:00:00+00:00"}
  ],
  "tranche_reviews": [
    {"id": "r1", "tranche_id": "t1", "decision": "continue"}
  ],
  "tranche_reconciliation": []
}
JSON

# DORGATE.3 — the branch-creation guard denies a not-ready unit, audits a reasoned override and
# fails open on an unreadable verdict. Its subject is the repo hook suite, so the case runs it
# whole; the scenario's three promises are that suite's unready-claim cases.
if out=$(python3 .claude/hooks/tests/test-guards.py 2>&1); then
  ok "DORGATE.3 the branch guard denies, audits the override and fails open"
else
  bad "DORGATE.3 the guard suite failed: $out"
fi

# A contract-complete unit body; EVIDENCE is substituted per case.
complete="$tmp/complete.md"
python3 - "$complete" <<'PY'
import sys

EVIDENCE = "EVIDENCE_CELL"
body = f"""## Goal
The gate refuses an unready claim.

## Plan / audit source
- `docs/plans/03-DELIVERY.md` § Issue content contract.

## Programme

| Field | Value |
|---|---|
| Tranche | 1 |
| Brief | `docs/plans/03-DELIVERY.md` |
| ADM phase/plateau | G (implementation), no architecture change |
| Benefits | enabling — the gate is the control the queue lacks |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Contract | `docs/plans/03-DELIVERY.md` | main@abc1234 |

## Baseline
- Code: `main@abc1234`, measured 2026-12-13.

## User story

As a conveyor maintainer, I want the gate to refuse, so that no unit starts before it is ready.

## Parts and acceptance criteria

### P1 — one part

@verify=FIX.1
Scenario: the gate refuses
  Given an unready unit
  When the contract runs
  Then it exits 1

Verify: `bash scripts/ci/tests/dor_gates.sh FIX.1`

## Dependencies

| Relation | Target | Source | State |
|---|---|---|---|
| related | #1 | this unit | open |

## Definition of ready

- [ ] **Independent** — no `blocked-by`; one file.
- [ ] **Negotiable** — outcome fixed; the shape is settled at delivery.
- [ ] **Valuable** — the gate closes the measured gap of unrefused claims.
- [ ] **Estimable** — `main@abc1234`, one file named.
- [ ] **Small** — one issue, one PR.
- [ ] **Testable** — one scenario with `@verify=FIX.1`.

## Definition of done

| Scenario | Evidence | Verify |
|---|---|---|
| FIX.1 | {EVIDENCE} | `bash scripts/ci/tests/dor_gates.sh FIX.1` |
"""
open(sys.argv[1], "w", encoding="utf-8").write(body)
PY

filled="$tmp/filled.md"
sed 's/EVIDENCE_CELL/`bash x` exit 0 at abc1234/' "$complete" >"$filled"
unfilled="$tmp/unfilled.md"
sed 's/EVIDENCE_CELL/to fill/' "$complete" >"$unfilled"

# DORGATE.1 — the DoD evidence is judged where it can be: an issue body may carry the placeholder
# (the evidence exists only at the PR head), and the same table with a filled cell raises no gap.
rc=0
out=$(python3 scripts/ci/board.py --contract-body "$unfilled" --tranche-table "$tranche_table" --json 2>&1) || rc=$?
if [ "$rc" -eq 0 ] && [[ "$out" == *'"ready": true'* ]] && [[ "$out" == *'"schema": "unit-contract/v1"'* ]]; then
  ok "DORGATE.1a the issue-time contract accepts the DoD placeholder and emits unit-contract/v1"
else
  bad "DORGATE.1a expected exit 0 with ready true, got exit $rc: $out"
fi
if python3 - "$unfilled" "$filled" <<'PY'
import sys
sys.path.insert(0, "scripts/ci")
import issue_contract as contract

unfilled = contract.dod_evidence_gaps(open(sys.argv[1], encoding="utf-8").read())
filled = contract.dod_evidence_gaps(open(sys.argv[2], encoding="utf-8").read())
assert unfilled == ["the DoD row for `FIX.1` has no evidence"], unfilled
assert filled == [], filled
PY
then
  ok "DORGATE.1b an unfilled evidence cell is a gap where it is judged, a filled one is not"
else
  bad "DORGATE.1b the evidence rule is wrong"
fi

unready="$tmp/unready.md"
sed 's/^## Dependencies$/## Deps/' "$filled" >"$unready"

# DORGATE.2 — the claim check refuses an unready unit before it consults the cap.
issue_json=$(python3 - "$unready" <<'PY'
import json, sys
body = open(sys.argv[1], encoding="utf-8").read()
print(json.dumps({"number": 9101, "labels": [{"name": "unit"}, {"name": "status:ready"}],
                  "createdAt": "2026-12-14T00:00:00Z", "body": body}))
PY
)
rc=0
out=$(BOARD_CLAIM_ISSUE_JSON="$issue_json" BOARD_LANE_COUNT_JSON='{"count":0,"cap":24,"lanes":[]}' \
  python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check 9101 \
  --tranche-table "$tranche_table" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"not ready"* ]] && [[ "$out" != *"active lane"* ]]; then
  ok "DORGATE.2 the claim check refuses an unready unit before the cap"
else
  bad "DORGATE.2 expected a readiness refusal with no cap verdict, got exit $rc: $out"
fi
ready_json=$(python3 - "$filled" <<'PY'
import json, sys
body = open(sys.argv[1], encoding="utf-8").read()
print(json.dumps({"number": 9102, "labels": [{"name": "unit"}, {"name": "status:ready"}],
                  "createdAt": "2026-12-14T00:00:00Z", "body": body}))
PY
)
cap_json=$(python3 - <<'PY'
import json
import sys
sys.path.insert(0, "scripts/ci")
import wip
print(json.dumps({"count": wip.LANE_CAP, "cap": wip.LANE_CAP,
                  "lanes": [f"#{n}" for n in range(1, wip.LANE_CAP + 1)]}))
PY
)
rc=0
out=$(BOARD_CLAIM_ISSUE_JSON="$ready_json" BOARD_LANE_COUNT_JSON="$cap_json" \
  python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check 9102 \
  --tranche-table "$tranche_table" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"active lane"* ]]; then
  ok "DORGATE.2b a ready unit still meets the cap gate"
else
  bad "DORGATE.2b expected the cap refusal for a ready unit, got exit $rc: $out"
fi

# DORGATE.8 — the not-ready queue leads with the cheapest repair.
sparse="$tmp/sparse.md"
printf '## Goal\nno sections at all\n' >"$sparse"
near="$tmp/near.md"
sed 's/^## Dependencies$/## Deps/' "$filled" >"$near"
queue_json=$(python3 - "$sparse" "$near" <<'PY'
import json
import sys

rows = []
for number, path in ((9201, sys.argv[1]), (9202, sys.argv[2])):
    rows.append({
        "number": number,
        "title": "sparse" if number == 9201 else "one gap",
        "labels": [{"name": "unit"}],
        "createdAt": "2026-12-14T00:00:00Z",
        "body": open(path, encoding="utf-8").read(),
    })
print(json.dumps(rows))
PY
)
out=$(BOARD_OPEN_UNITS_JSON="$queue_json" python3 scripts/ci/board.py --repo nonagenticai/conveyor --not-ready \
  --tranche-table "$tranche_table" 2>&1)
first=$(printf '%s\n' "$out" | head -1)
if [[ "$first" == "#9202"* ]]; then
  ok "DORGATE.8 the not-ready queue leads with the fewest gaps"
else
  bad "DORGATE.8 expected #9202 first, got: $first"
fi

# DORGATE.9 — the standard states the gates and their refusal codes.
python3 - <<'PY' && ok "DORGATE.9 the spec and the contract name both refusal codes" || bad "DORGATE.9 the documents do not name the gates"
import sys

spec = open("docs/SPEC_V2.md", encoding="utf-8").read()
contract_doc = open("docs/plans/03-DELIVERY.md", encoding="utf-8").read()
bdd = open("docs/plans/07-BDD-DELIVERY.md", encoding="utf-8").read()
missing = []
for needle in ("unit_dor_unmet", "unit_scenario_unverified", "unit-verification/v1"):
    if needle not in spec:
        missing.append(f"SPEC_V2: {needle}")
for needle in ("unit_dor_unmet", "scenario_attest.py", "block-unready-claim.py"):
    if needle not in contract_doc:
        missing.append(f"03-DELIVERY: {needle}")
if "scenario_attest.py" not in bdd:
    missing.append("07-BDD-DELIVERY: scenario_attest.py")
if missing:
    sys.exit("; ".join(missing))
PY

# DORGATE.10 — the studio unit panel carries the verdict and its gaps, and the registry that
# feeds it publishes them. The rendered page needs the built design pack, which CI's design-pack
# job supplies; this case proves the panel code and its data source, which is what can be checked
# without one.
python3 - <<'PY' && ok "DORGATE.10 the studio panel renders the verdict and the registry publishes it" || bad "DORGATE.10 the panel or its data source is missing the verdict"
import sys

v2 = open("docs/design/v2.js", encoding="utf-8").read()
fetch = open("scripts/fetch-issues.sh", encoding="utf-8").read()
missing = []
if "verdictCell" not in v2:
    missing.append("v2.js does not render the verdict")
if "readiness-gaps" not in v2:
    missing.append("v2.js does not render the gap list")
if 'row["verdict"]' not in fetch:
    missing.append("fetch-issues.sh does not publish the verdict")
if missing:
    sys.exit("; ".join(missing))
PY

if [ "$fail" -ne 0 ]; then
  echo "dor_gates: FAILED"
  exit 1
fi
echo "dor_gates: all fixtures passed"
