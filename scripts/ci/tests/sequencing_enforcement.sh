#!/usr/bin/env bash
# Red-before / green-after harness for the Phase C sequencing enforcement (2026-12-25
# remediation R2): the claim gate refuses an out-of-sequence unit and accepts an in-sequence
# one, a listed gate-repair unit may be of another tranche, the PR contract refuses a linked work package
# outside the authorised active tranche's accepted scope baseline, the conformance audit's
# drift detectors fire red and pass green, the harness is wired into CI and the early gate, the
# gate stays not-in-force until an active tranche is set, and no mass freeze/triage is applied.
#
# Offline and deterministic: temporary bodies, the committed sequencing fixtures under
# scripts/ci/tests/fixtures/sequencing/ and a throwaway @verify tree. No network, no git writes,
# no clock.
#
# @verify=SEQ.1 an out-of-sequence claim is refused
# @verify=SEQ.2 an in-sequence claim is accepted
# @verify=SEQ.3 a listed gate-repair unit is exempt from the active-tranche condition
# @verify=SEQ.4 an unsequenced PR is refused
# @verify=SEQ.5 an in-sequence PR is accepted
# @verify=SEQ.6 the sequencing drift rules are declared in the conformance standard and its coverage register
# @verify=SEQ.7 the harness is wired into CI and no freeze is applied
# @verify=SEQ.8 the gate fails closed (unprovable gap) when no unique authorised active tranche is set
# @verify=B6A.3 fail-closed sequencing: the claim contract reports an unprovable tranche state and the Phase R allowlist exempts #4290
# @verify=SEQEX.1 for a listed unit (#4593, #4628, #4630 and #4633 among them) the readiness and PR checks drop the tranche condition, and for those four also open prerequisites; every other refusal stays
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
# Hermetic fixture: the PR checker reads the Actions event payload (GITHUB_EVENT_PATH) in CI for
# the live PR metadata and the open-PR list; a fixture run must not inherit the runner's event.
unset GITHUB_EVENT_PATH

only="${1:-}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

B="python3 scripts/ci/board.py"
P="python3 scripts/ci/pr_contract.py"
FIX="scripts/ci/tests/fixtures/sequencing"
SEQ_JSON="$FIX/in_sequence.json"
MULTI_JSON="$FIX/multi_authorised.json"
NONE_JSON="$FIX/no_authorised.json"
POST_JSON="$FIX/post_reset_freeze.json"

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

write_claim_body() { # tranche out [remediation]
  local tranche="$1" out="$2" remediation="${3:-}"
  cat >"$out" <<BODY
### Goal
A sequencing fixture unit for the claim gate.

### Plan / audit source
\`docs/plans/03-DELIVERY.md\` § Issue content contract.
${remediation}

### Programme

| Field | Value |
|---|---|
| Tranche | ${tranche} |
| Brief | docs/plans/03-DELIVERY.md |
| ADM phase/plateau | none (no architecture change) |
| Benefits | enabling — no direct benefit |
| Package | #3721 |

### References
| Kind | Reference | Resolves at |
|---|---|---|
| Spec | \`docs/plans/03-DELIVERY.md\` § Issue content contract | main@2546fb7273 |

### Baseline
- Code: \`main@2546fb7273\`, measured 2026-12-26

### User story
As a delivery session, I want the sequencing claim gate enforced, so that out-of-sequence work is refused before a branch exists.

### Parts and acceptance criteria

### P1 — the claim gate
- **SEQHG.1** Given a sequencing record, when the claim contract runs, then it refuses or accepts.
  @verify=SEQHG.1
  Scenario: the claim gate decides the unit
    Given a programme sequencing record
    When the claim contract check runs
    Then it refuses an out-of-sequence unit and accepts an in-sequence one
  Verify: \`bash scripts/ci/tests/sequencing_enforcement.sh SEQHG.1\`

### Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #3721 | remediation decision record | open |

### Definition of ready
- [x] **Independent** — a fixture body only; no shared files
- [x] **Negotiable** — the outcome is fixed; the wording is settled at delivery
- [x] **Valuable** — removes the sequencing gap at claim time
- [x] **Estimable** — baseline main@2546fb7273 and the sequencing fixtures named
- [x] **Small** — one fixture body and one check
- [x] **Testable** — SEQHG.1 runs the sequencing harness

### Definition of done

| Acceptance scenario | Evidence at completion | Verify: |
|---|---|---|
| SEQHG.1 | to fill | \`bash scripts/ci/tests/sequencing_enforcement.sh SEQHG.1\` |
BODY
}

labels_file() { # out label...
  local out="$1"; shift
  python3 - "$out" "$@" <<'PY'
import json
import sys

out = sys.argv[1]
json.dump(list(sys.argv[2:]), open(out, "w", encoding="utf-8"))
PY
}

write_snapshot_dir() { # source-combined-json dir
  python3 - "$1" "$2" <<'PY'
import json
import sys
from pathlib import Path

data = json.load(open(sys.argv[1], encoding="utf-8"))
out = Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
msp = {key: value for key, value in data.items() if key != "projects"}
json.dump(msp, open(out / "msp.json", "w", encoding="utf-8"))
json.dump({"projects": data.get("projects", [])},
          open(out / "programme.json", "w", encoding="utf-8"))
PY
}

write_pinned_issue() { # body labels out number
  python3 - "$1" "$2" "$3" "$4" <<'PY'
import json
import sys

body = open(sys.argv[1], encoding="utf-8").read()
labels = json.load(open(sys.argv[2], encoding="utf-8"))
json.dump(
    {
        "number": int(sys.argv[4]),
        "labels": [{"name": name} for name in labels],
        "createdAt": "2026-12-27T00:00:00Z",
        "body": body,
    },
    open(sys.argv[3], "w", encoding="utf-8"),
)
PY
}

ONLINE_ENV_OPEN='[{"number":3721,"title":"remediation","body":"","labels":[{"name":"unit"}]}]'

# ---------------------------------------------------------------- SEQ.1
if runs SEQ.1; then
  body="$tmp/claim.md"
  write_claim_body 2 "$body"
  ok1=1
  check_refused() { # label wp needle
    local label="$1" wp="$2" needle="$3"
    if [ -n "$wp" ]; then
      labels_file "$tmp/labels.json" unit "$label" "$wp"
    else
      labels_file "$tmp/labels.json" unit "$label"
    fi
    local rc=0 out
    out=$($B --contract-body "$body" --tranche-table "$SEQ_JSON" \
      --sequencing-table "$SEQ_JSON" --labels "$tmp/labels.json" --json 2>&1) || rc=$?
    if [ "$rc" -ne 1 ] || [[ "$out" != *'"ready": false'* ]] || [[ "$out" != *"$needle"* ]]; then
      ok1=0
      bad "SEQ.1 out-of-sequence claim was not refused naming '$needle' (rc=$rc): $out"
    fi
  }
  # #4677: every non-retired tranche (tranche 0 is closed, tranche 2 authorised) is
  # work-authorised automatically — T0's work in its accepted baseline is admitted.
  check_accepted() { # label wp
    local label="$1" wp="$2"
    labels_file "$tmp/labels.json" unit "$label" "$wp"
    local rc=0 out
    out=$($B --contract-body "$body" --tranche-table "$SEQ_JSON" \
      --sequencing-table "$SEQ_JSON" --labels "$tmp/labels.json" --json 2>&1) || rc=$?
    if [ "$rc" -ne 0 ] || [[ "$out" != *'"ready": true'* ]]; then
      ok1=0
      bad "SEQ.1 work in live tranche $label ($wp) was not admitted (rc=$rc): $out"
    fi
  }
  check_accepted T0 wp:wp-other
  check_refused T1 wp:wp-unlisted "not in project T1's accepted scope baseline"
  check_refused T1 wp:wp-blocked 'not accepted'
  check_refused T1 wp:wp-needs-open 'of prerequisite project OPENPRE'
  check_refused T1 '' 'no `wp:<uuid>` work-package label'

  # The Programme-Tranche equality block (`issue_contract.sequencing_gaps`): a body tranche that
  # resolves via the tranche table but is NOT the authorised active tranche, or a value that
  # does not resolve to one, is refused even when the WP is in the active baseline.
  labels_file "$tmp/labels.json" unit T1 wp:wp-ok
  for spec in "5:Tranche 5 is not a work-authorised (non-retired) tranche (0, 2)" \
              "pending #3721:Tranche 'pending #3721' does not resolve to a work-authorised (non-retired) tranche (0, 2)"; do
    tr_value="${spec%%:*}"; needle="${spec#*:}"
    tb="$tmp/tranche-mismatch.md"
    write_claim_body "$tr_value" "$tb"
    rc=0
    out=$($B --contract-body "$tb" --tranche-table "$SEQ_JSON" \
      --sequencing-table "$SEQ_JSON" --labels "$tmp/labels.json" \
      --issue-number 9001 --json 2>&1) || rc=$?
    if [ "$rc" -ne 1 ] || [[ "$out" != *'"ready": false'* ]] || [[ "$out" != *"$needle"* ]]; then
      ok1=0
      bad "SEQ.1 wrong Programme Tranche '$tr_value' was not refused naming '$needle' (rc=$rc): $out"
    fi
  done

  # The online claim path: `--tranche-table` naming the real snapshot shape (.../msp.json)
  # loads its sibling programme.json and applies sequencing, including on the issue-dor path.
  snap="$tmp/snap"
  write_snapshot_dir "$SEQ_JSON" "$snap"
  labels_file "$tmp/labels.json" unit T1 wp:wp-unlisted
  rc=0
  out=$($B --contract-body "$body" --tranche-table "$snap/msp.json" \
    --labels "$tmp/labels.json" --issue-number 9001 --json 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *'"ready": false'* ]] \
    || [[ "$out" != *"not in project T1's accepted scope baseline"* ]]; then
    ok1=0
    bad "SEQ.1 --contract-body with the real snapshot --tranche-table did not apply sequencing (rc=$rc): $out"
  fi
  write_pinned_issue "$body" "$tmp/labels.json" "$tmp/claim-red.json" 9101
  rc=0
  out=$(BOARD_CLAIM_ISSUE_JSON="$(cat "$tmp/claim-red.json")" \
    BOARD_LANE_COUNT_JSON='{"count":0,"cap":50,"lanes":[]}' \
    BOARD_OPEN_UNITS_JSON="$ONLINE_ENV_OPEN" \
    $B --repo nonagenticai/conveyor --claim-check 9101 \
    --tranche-table "$snap/msp.json" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *"not ready"* ]] \
    || [[ "$out" != *"not in project T1's accepted scope baseline"* ]]; then
    ok1=0
    bad "SEQ.1 the online claim-check with --tranche-table msp.json did not refuse the out-of-sequence unit (rc=$rc): $out"
  fi
  # Direct readiness_verdict guard: dropping the sequencing kwargs from the claim path fails.
  if ! python3 -I - "$snap/msp.json" "$tmp/claim-red.json" <<'PY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import board
import sequencing

path = sys.argv[1]
raw = json.load(open(sys.argv[2], encoding="utf-8"))
table, error = sequencing.load_sequencing_table(path.rsplit("/", 1)[0])
assert error is None, error
tranche = board.tranche_context(path)
code, gaps, _message = board.readiness_verdict(
    "fixture/repo",
    raw,
    tranche=tranche,
    open_issues=[{"number": 3721, "title": "remediation", "body": "", "labels": [{"name": "unit"}]}],
    sequencing={
        "sequencing_table": table,
        "sequencing_source": path.rsplit("/", 1)[0],
        "sequencing_error": None,
    },
)
assert code == 1, (code, gaps)
assert any("not in project T1's accepted scope baseline" in gap for gap in gaps), gaps
PY
  then
    ok1=0
    bad "SEQ.1 readiness_verdict with a sequencing context did not refuse the out-of-sequence unit"
  fi
  if [ "$ok1" -eq 1 ]; then
    ok "SEQ.1 out-of-sequence claims (wrong tranche, absent baseline, unaccepted direct and project prerequisite, no WP label) are refused on the offline and online claim paths"
  fi
fi

# ---------------------------------------------------------------- SEQ.2
if runs SEQ.2; then
  body="$tmp/claim.md"
  write_claim_body 2 "$body"
  ok2=1
  for wp in wp:wp-ok wp:wp-dep wp:wp-needs-done; do
    labels_file "$tmp/labels.json" unit T1 "$wp"
    rc=0
    out=$($B --contract-body "$body" --tranche-table "$SEQ_JSON" \
      --sequencing-table "$SEQ_JSON" --labels "$tmp/labels.json" --json 2>&1) || rc=$?
    if [ "$rc" -ne 0 ] || [[ "$out" != *'"ready": true'* ]]; then
      ok2=0
      bad "SEQ.2 in-sequence offline claim ($wp) was refused (rc=$rc): $out"
    fi
  done
  snap="$tmp/snap"
  write_snapshot_dir "$SEQ_JSON" "$snap"
  labels_file "$tmp/labels.json" unit T1 wp:wp-dep
  rc=0
  out=$($B --contract-body "$body" --tranche-table "$snap/msp.json" \
    --labels "$tmp/labels.json" --issue-number 9001 --json 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || [[ "$out" != *'"ready": true'* ]]; then
    ok2=0
    bad "SEQ.2 --contract-body with the real snapshot --tranche-table refused the in-sequence unit (rc=$rc): $out"
  fi
  write_pinned_issue "$body" "$tmp/labels.json" "$tmp/claim-green.json" 9102
  rc=0
  out=$(BOARD_CLAIM_ISSUE_JSON="$(cat "$tmp/claim-green.json")" \
    BOARD_LANE_COUNT_JSON='{"count":0,"cap":50,"lanes":[]}' \
    BOARD_OPEN_UNITS_JSON="$ONLINE_ENV_OPEN" \
    $B --repo nonagenticai/conveyor --claim-check 9102 \
    --tranche-table "$snap/msp.json" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || [[ "$out" != *"claim #9102 allowed"* ]]; then
    ok2=0
    bad "SEQ.2 the online claim-check with --tranche-table msp.json refused the in-sequence unit (rc=$rc): $out"
  fi
  if ! python3 -I - "$snap/msp.json" "$tmp/claim-green.json" <<'PY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import board
import sequencing

path = sys.argv[1]
raw = json.load(open(sys.argv[2], encoding="utf-8"))
table, error = sequencing.load_sequencing_table(path.rsplit("/", 1)[0])
assert error is None, error
tranche = board.tranche_context(path)
code, gaps, _message = board.readiness_verdict(
    "fixture/repo",
    raw,
    tranche=tranche,
    open_issues=[{"number": 3721, "title": "remediation", "body": "", "labels": [{"name": "unit"}]}],
    sequencing={
        "sequencing_table": table,
        "sequencing_source": path.rsplit("/", 1)[0],
        "sequencing_error": None,
    },
)
assert code == 0, (code, gaps)
PY
  then
    ok2=0
    bad "SEQ.2 readiness_verdict with a sequencing context refused the in-sequence unit"
  fi
  if [ "$ok2" -eq 1 ]; then
    ok "SEQ.2 in-sequence claims (in-baseline WP, accepted direct prerequisite, accepted prerequisite project) are accepted on the offline and online claim paths"
  fi
fi

# ---------------------------------------------------------------- SEQ.3
if runs SEQ.3; then
  body="$tmp/claim.md"
  write_claim_body 2 "$body"
  labels_file "$tmp/labels.json" unit T0 wp:wp-other
  ok3=1
  # The allowlisted Phase R gate-repair unit issue may be of another tranche.
  rc=0
  out=$($B --contract-body "$body" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/labels.json" \
    --issue-number 3788 --json 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || [[ "$out" != *'"ready": true'* ]]; then
    ok3=0
    bad "SEQ.3 the allowlisted Phase R gate-repair unit #3788 was not exempt (rc=$rc): $out"
  fi
  # A non-allowlisted brief merely mentioning the remediation plan or "remediation A4" does not bypass.
  mention="$tmp/claim-mention.md"
  write_claim_body 5 "$mention" "- Fixes remediation A4; cites docs/plans/programme-remediation-2026-12-25.md and the 2026-12-25 remediation decision."
  rc=0
  out=$($B --contract-body "$mention" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/labels.json" \
    --issue-number 9001 --json 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *'"ready": false'* ]] \
    || [[ "$out" != *"Tranche 5 is not a work-authorised (non-retired) tranche (0, 2)"* ]]; then
    ok3=0
    bad "SEQ.3 a non-allowlisted brief mentioning the remediation plan bypassed sequencing (rc=$rc): $out"
  fi
  if [ "$ok3" -eq 1 ]; then
    ok "SEQ.3 only the allowlisted Phase R gate-repair unit is exempt from the active-tranche condition; a brief merely mentioning the remediation plan does not bypass"
  fi
fi

# ---------------------------------------------------------------- SEQ.4 / SEQ.5
write_pr_issue() { # out
  cat >"$1" <<'EOF'
## Goal
A sequencing fixture unit for the PR contract.

## Plan / audit source
`docs/plans/03-DELIVERY.md` § Issue content contract.

## Programme

| Field | Value |
|---|---|
| Tranche | 2 |
| Brief | docs/plans/03-DELIVERY.md |
| ADM phase/plateau | none (no architecture change) |
| Benefits | enabling — no direct benefit |

## References
| Kind | Reference | Resolves at |
|---|---|---|
| Spec | `docs/plans/03-DELIVERY.md` § Issue content contract | main@2546fb7273 |

## Baseline
- Code: `main@2546fb7273`, measured 2026-12-26

## User story
As a delivery session, I want the PR sequencing contract enforced, so that work outside the active tranche baseline cannot merge.

## Parts and acceptance criteria

### P1 — the PR sequencing contract

@verify=SEQPR.1
Scenario: the PR contract decides the linked work package
  Given a pull request whose linked issue carries a work package label
  When the PR contract runs with the sequencing record
  Then it refuses a work package outside the active tranche baseline and accepts an in-baseline one

Verify: `bash scripts/ci/tests/sequencing_enforcement.sh SEQPR.1`

## Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #3721 | remediation decision record | open |

## Definition of ready
- [x] **Independent** — a fixture issue body only
- [x] **Negotiable** — the outcome is fixed; wording settled at delivery
- [x] **Valuable** — removes the sequencing gap at PR time
- [x] **Estimable** — baseline main@2546fb7273 and one fixture tree
- [x] **Small** — one fixture body and one check
- [x] **Testable** — SEQPR.1 runs the sequencing harness

## Definition of done
| Scenario | Evidence at completion | Verify: |
|---|---|---|
| SEQPR.1 | to fill | `bash scripts/ci/tests/sequencing_enforcement.sh SEQPR.1` |
EOF
}

write_pr_body() { # out
  cat >"$1" <<'EOF'
Closes #1233

## What
The PR sequencing contract check.

## User story
As a delivery session, I want the PR sequencing contract enforced, so that work outside the active tranche baseline cannot merge.

## Acceptance criteria

@verify=SEQPR.1
Scenario: the PR contract decides the linked work package
  Given a pull request whose linked issue carries a work package label
  When the PR contract runs with the sequencing record
  Then it refuses a work package outside the active tranche baseline and accepts an in-baseline one

## Definition of ready
- [x] **Independent** — one fixture file, no blocked-by
- [x] **Negotiable** — the outcome is fixed; wording settled at delivery
- [x] **Valuable** — the sequencing gate is enforced at PR time
- [x] **Estimable** — baseline main@2546fb7273 and one fixture tree
- [x] **Small** — one issue, one PR
- [x] **Testable** — SEQPR.1 runs the sequencing harness

## Definition of done
| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| SEQPR.1 | `bash scripts/ci/tests/sequencing_enforcement.sh SEQPR.1` | pass | abc1234 |
EOF
}

pr_tree() {
  mkdir -p "$1/scripts/ci/tests"
  cat >"$1/scripts/ci/tests/fixture_ids.sh" <<'EOF'
#!/usr/bin/env bash
# @verify=SEQPR.1
EOF
}

if runs SEQ.4; then
  write_pr_issue "$tmp/pr-issue.md"
  write_pr_body "$tmp/pr-body.md"
  pr_tree "$tmp/pr-tree"
  labels_file "$tmp/pr-labels.json" unit T1 wp:wp-unlisted
  rc=0
  out=$($P --pr-body "$tmp/pr-body.md" --issue-body "$tmp/pr-issue.md" \
    --issue-number 1233 --issue-created 2026-12-27 --tree "$tmp/pr-tree" \
    --head-sha abc1234 --issue-labels "$tmp/pr-labels.json" \
    --tranche-table "$SEQ_JSON" --sequencing-table "$SEQ_JSON" 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && [[ "$out" == *"unit_unsequenced"* ]] \
    && [[ "$out" == *"not in project T1's accepted scope baseline"* ]]; then
    ok "SEQ.4 the PR contract refuses a PR whose linked work package is outside the active tranche baseline"
  else
    bad "SEQ.4 an unsequenced PR was not refused (rc=$rc): $out"
  fi
fi

if runs SEQ.5; then
  write_pr_issue "$tmp/pr-issue.md"
  write_pr_body "$tmp/pr-body.md"
  pr_tree "$tmp/pr-tree"
  labels_file "$tmp/pr-labels.json" unit T1 wp:wp-dep
  rc=0
  out=$($P --pr-body "$tmp/pr-body.md" --issue-body "$tmp/pr-issue.md" \
    --issue-number 1233 --issue-created 2026-12-27 --tree "$tmp/pr-tree" \
    --head-sha abc1234 --issue-labels "$tmp/pr-labels.json" \
    --tranche-table "$SEQ_JSON" --sequencing-table "$SEQ_JSON" 2>&1) || rc=$?
  if [ "$rc" -eq 0 ] && [[ "$out" == *"the PR carries the delivery contract"* ]]; then
    ok "SEQ.5 the PR contract accepts a PR whose linked work package is in the active tranche baseline with accepted prerequisites"
  else
    bad "SEQ.5 an in-sequence PR was refused (rc=$rc): $out"
  fi
fi

# ---------------------------------------------------------------- SEQ.6
if runs SEQ.6; then
  ok6=1
  if ! python3 -I - <<'PY'
import json
import sys

rules = json.load(open("governance/conformance.json", encoding="utf-8"))["rules"]
coverage = json.load(open("governance/standards-coverage.json", encoding="utf-8"))["entries"]
required = (
    "project_in_unauthorised_tranche",
    "tranche_closed_with_open_projects",
    "task_before_prerequisite_done",
    "wbs_accepted_without_verified_dod",
    "contract_missing",
    "unsequenced_pr",
)
for rule in required:
    assert rule in rules, f"missing conformance rule {rule}"
    assert rule in coverage, f"missing standards coverage entry {rule}"
sys.exit(0)
PY
  then
    ok6=0
    bad "SEQ.6 a sequencing drift rule or coverage entry is missing"
  fi
  if [ "$ok6" -eq 1 ]; then
    ok "SEQ.6 the six drift rules are in conformance.json with coverage entries"
  fi
fi

# ---------------------------------------------------------------- SEQ.7
if runs SEQ.7; then
  ok7=1
  if ! grep -q "bash scripts/ci/tests/sequencing_enforcement.sh" .github/workflows/ci-public.yml; then
    ok7=0
    bad "SEQ.7 checks-fast does not run scripts/ci/tests/sequencing_enforcement.sh"
  fi
  if ! grep -q "sequencing_enforcement" scripts/ci/early-gate.sh; then
    ok7=0
    bad "SEQ.7 the early gate does not run scripts/ci/tests/sequencing_enforcement.sh"
  fi
  if grep -RInE -- "deferred-by-remediation|gh issue (edit|close)|gh label" \
    scripts/ci/sequencing.py scripts/ci/issue_contract.py \
    scripts/ci/pr_contract.py >/dev/null 2>&1; then
    ok7=0
    bad "SEQ.7 the mechanism writes a freeze/triage label or closes issues"
  fi
  if [ "$ok7" -eq 1 ]; then
    ok "SEQ.7 the harness is wired into checks-fast and the early gate and no mass freeze/triage is applied"
  fi
fi

# ---------------------------------------------------------------- SEQ.8
if runs SEQ.8; then
  body="$tmp/claim.md"
  write_claim_body 0 "$body"
  labels_file "$tmp/labels.json" unit T0
  ok8=1
  # #4677: every non-retired tranche is work-authorised — several live tranches, a planned
  # tranche and the post-reset plan are all in force; a retired tranche is refused and a plan
  # with no tranche row at all fails closed as unprovable. The claim below carries no wp label,
  # so when the gate is in force it is refused on the missing label, never as unprovable.
  for table in "$SEQ_JSON" "$MULTI_JSON" "$NONE_JSON" "$POST_JSON"; do
    rc=0
    out=$($B --contract-body "$body" --tranche-table "$table" \
      --sequencing-table "$table" --labels "$tmp/labels.json" --json 2>&1) || rc=$?
    if [[ "$out" == *"unprovable"* ]]; then
      ok8=0
      bad "SEQ.8 a live-tranche record ($table) was refused as unprovable (rc=$rc): $out"
    fi
  done
  write_claim_body 14 "$tmp/claim-retired.md"
  rc=0
  out=$($B --contract-body "$tmp/claim-retired.md" --tranche-table "$POST_JSON" \
    --sequencing-table "$POST_JSON" --labels "$tmp/labels.json" --json 2>&1) || rc=$?
  if [ "$rc" -ne 1 ] || [[ "$out" != *'"ready": false'* ]] \
    || [[ "$out" != *"not a work-authorised (non-retired) tranche"* ]]; then
    ok8=0
    bad "SEQ.8 a retired Programme Tranche was not refused (rc=$rc): $out"
  fi
  if ! python3 -I - "$SEQ_JSON" "$MULTI_JSON" "$NONE_JSON" "$POST_JSON" <<'SEQPY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract
import sequencing

expected = {
    "in_sequence.json": [0, 2],
    "multi_authorised.json": [0, 15, 17],
    "no_authorised.json": [0, 2],
    "post_reset_freeze.json": list(range(0, 14)),
}
for path in sys.argv[1:]:
    table, error = sequencing.load_sequencing_table(path)
    assert error is None, (path, error)
    state = issue_contract.sequencing_state(table)
    name = path.rsplit("/", 1)[-1]
    assert state["in_force"] is True, (path, state)
    assert state["work_tranches"] == expected[name], (path, state)
    assert state["active_tranche"] == (
        expected[name][0] if len(expected[name]) == 1 else None
    ), (path, state)
    assert issue_contract.sequencing_gaps("| Tranche | 14 |", [], table), (path, "retired/undeclared tranche admitted")

# An all-retired plan has no work-authorised tranche and fails closed; paused/stopped rows are
# not work-authorised either (planned/authorised/in_review/closed remain workable).
all_retired = {"tranches": [{"number": n, "state": "retired"} for n in range(0, 4)]}
state = issue_contract.sequencing_state(all_retired)
assert state["in_force"] is False and state["work_tranches"] == [], state
retired_gaps = issue_contract.sequencing_gaps("| Tranche | 0 |", [], all_retired)
assert retired_gaps and "unprovable" in retired_gaps[0], retired_gaps
paused_stopped = {
    "tranches": [
        {"number": 0, "state": "paused"},
        {"number": 1, "state": "stopped"},
        {"number": 2, "state": "planned"},
    ]
}
state = issue_contract.sequencing_state(paused_stopped)
assert state["work_tranches"] == [2], state
assert issue_contract.sequencing_gaps("## Programme\n| Tranche | 0 |", [], paused_stopped), "paused tranche admitted"
assert issue_contract.sequencing_gaps("## Programme\n| Tranche | 1 |", [], paused_stopped), "stopped tranche admitted"
planned_gaps = issue_contract.sequencing_gaps("## Programme\n| Tranche | 2 |", [], paused_stopped)
assert not any("Tranche 2" in gap for gap in planned_gaps), ("planned tranche refused", planned_gaps)
empty = {
    "tranches": [],
    "projects": [],
    "wbs_nodes": [],
    "project_baselines": [],
    "wbs_dependencies": [],
    "dependencies": {},
}
gaps = issue_contract.sequencing_gaps("| Tranche | 0 |", [], empty)
assert gaps and "unprovable" in gaps[0], gaps

# Untyped `needs`-less edge objects are ignored, never defaulted to `needs`.
loose = {
    "projects": [],
    "wbs_nodes": [
        {
            "id": "n1",
            "meta": {
                "depends_on": [{"to": "x"}, {"to": "y", "kind": "needs"}],
                "needs": [{"to": "z"}, {"to": "w", "kind": "needs"}, "s"],
            },
        }
    ],
    "wbs_dependencies": [
        {"from": "a", "to": "b"},
        {"from": "c", "to": "d", "kind": None},
        {"from": "e", "to": "f", "kind": "blocks"},
        {"from": "g", "to": "h", "kind": "needs"},
    ],
    "dependencies": {"edges": [{"from": "P", "to": "Q"}, {"from": "P", "to": "R", "kind": None}]},
}
wp_edges = {key: sorted(value) for key, value in issue_contract.wp_needs_edges(loose).items()}
assert wp_edges == {"n1": ["s", "w", "y"], "g": ["h"]}, wp_edges
assert issue_contract.project_needs_edges(loose) == {}, issue_contract.project_needs_edges(loose)
sys.exit(0)
SEQPY
  then
    ok8=0
    bad "SEQ.8 sequencing_state did not report work-authorised tranches, paused/stopped refusal and fail closed on all-retired/empty plans"
  fi
  if [ "$ok8" -eq 1 ]; then
    ok "SEQ.8 planned/authorised/in_review/closed are work-authorised in parallel; paused/stopped/retired are refused; all-retired and empty fail closed"
  fi
fi

# ---------------------------------------------------------------- B6A.3
if runs B6A.3; then
  body="$tmp/claim-b6a3.md"
  write_claim_body 0 "$body"
  labels_file "$tmp/labels.json" unit T0
  ok3=1
  # #4677: several live tranches are work-authorised in parallel (no longer unprovable); the
  # fail-closed state is a plan with no tranche row at all.
  printf '{"tranches": [], "projects": [], "wbs_nodes": [], "project_baselines": [], "wbs_dependencies": [], "dependencies": {}}\n' > "$tmp/empty-tranches.json"
  for table in "$tmp/empty-tranches.json"; do
    rc=0
    out=$($B --contract-body "$body" --tranche-table "$MULTI_JSON" \
      --sequencing-table "$table" --labels "$tmp/labels.json" --issue-number 5000 --json 2>&1) || rc=$?
    if [ "$rc" -ne 1 ] || [[ "$out" != *"the programme sequencing state is unprovable"* ]]; then
      ok3=0
      bad "B6A.3 sequencing_gaps did not report the unprovable tranche state for $table (rc=$rc): $out"
    fi
    # The Phase R gate-repair allowlist includes this unit (#4290): exempt from the fail-closed gate.
    rc=0
    out=$($B --contract-body "$body" --tranche-table "$MULTI_JSON" \
      --sequencing-table "$table" --labels "$tmp/labels.json" --issue-number 4290 --json 2>&1) || rc=$?
    if [ "$rc" -ne 0 ] || [[ "$out" != *'"ready": true'* ]]; then
      ok3=0
      bad "B6A.3 the Phase R gate-repair allowlist did not exempt #4290 for $table (rc=$rc): $out"
    fi
  done
  if ! python3 -I - <<'PY'
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract

assert issue_contract.phase_r_exempt(4290), "4290 is not in PHASE_R_GATE_REPAIR_UNITS"
assert issue_contract.phase_r_exempt(3736), "3736 is not in PHASE_R_GATE_REPAIR_UNITS"
assert not issue_contract.phase_r_exempt(5000), "a non-allowlisted issue is exempt"
sys.exit(0)
PY
  then
    ok3=0
    bad "B6A.3 the Phase R allowlist check failed"
  fi
  if [ "$ok3" -eq 1 ]; then
    ok "B6A.3 fail-closed sequencing: the claim contract names the unprovable tranche state and the Phase R allowlist exempts #4290"
  fi
fi

# ---------------------------------------------------------------- SEQEX.1
if runs SEQEX.1; then
  okx=1
  later="$tmp/later.json"
  later_wp="33333333-3333-4333-8333-333333333333"
  # The in-sequence record (tranches 0 and 2 are work-authorised) plus projects of tranche 3,
  # which is paused and so not work-authorised (#4677): LATER is complete, and each other project
  # or node lacks exactly one thing.
  python3 - "$SEQ_JSON" "$later" "$later_wp" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
main_wp = sys.argv[3]
data["tranches"].append({"id": "tr3", "number": 3, "state": "paused"})


def add(key, wps, *, tranche=3, baseline=True, listed=None, needs=()):
    meta = {} if tranche is None else {"tranche": tranche}
    data["projects"].append({"id": f"p-{key}", "key": key, "status": "active", "meta": meta})
    for wp, extra in wps.items():
        data["wbs_nodes"].append(
            {"id": wp, "project_id": f"p-{key}", "kind": "work_package", "title": wp,
             "status": "open", **extra}
        )
    if baseline:
        data["project_baselines"].append(
            {"id": f"b-{key}", "project_id": f"p-{key}", "kind": "scope",
             "approved_by": "u-approver", "taken_by": "u-taker",
             "taken_at": "2026-12-21T00:00:00+00:00",
             "snapshot": {"frozen": True,
                          "wbs": [{"id": wp} for wp in (wps if listed is None else listed)]}}
        )
    for target in needs:
        data["dependencies"]["edges"].append(
            {"from": key, "to": target, "kind": "needs", "typed": True}
        )


add("LATER", {main_wp: {}, "l-phase": {"kind": "phase"}, "l-unlisted": {},
              "l-needs-open": {"meta": {"needs": [main_wp]}},
              "l-needs-absent": {"meta": {"needs": ["gone"]}},
              "l-cancelled": {"status": "cancelled"}, "l-nostatus": {"status": None},
              "l-needs-cancelled": {"meta": {"needs": ["l-cancelled"]}},
              "l-needs-nostatus": {"meta": {"needs": ["l-nostatus"]}}},
    listed=[main_wp, "l-needs-open", "l-needs-absent", "l-needs-cancelled", "l-needs-nostatus"],
    needs=["PRE"])
add("NOTRANCHE", {"l-notranche": {}}, tranche=None)
add("NOBASE", {"l-nobase": {}}, baseline=False)
add("EDGEOPEN", {"l-edge-open": {}}, needs=["OPENPRE"])
add("CANCELLED", {"l-dropped": {"status": "cancelled"}})
add("EDGECANCELLED", {"l-edge-cancelled": {}}, needs=["CANCELLED"])
add("EDGEGONE", {"l-edge-gone": {}}, needs=["GONE"])
add("EMPTY", {})
add("EDGEEMPTY", {"l-edge-empty": {}}, needs=["EMPTY"])
data["wbs_nodes"].append(
    {"id": "l-orphan", "project_id": "p-gone", "kind": "work_package", "title": "x", "status": "open"}
)
json.dump(data, open(sys.argv[2], "w", encoding="utf-8"))
PY
  order_gap="in tranche 3, not a work-authorised (non-retired) tranche (0, 2)"
  write_claim_body 2 "$tmp/ex-claim.md"
  labels_file "$tmp/ex-labels.json" unit "wp:$later_wp"
  labels_file "$tmp/ex-labels-task.json" unit task "wp:$later_wp"
  labels_file "$tmp/ex-labels-unlisted.json" unit wp:l-unlisted
  pr_tree "$tmp/ex-tree"
  write_pr_issue "$tmp/ex-issue.md"
  write_pr_body "$tmp/ex-pr-1233.md"
  echo '[]' >"$tmp/ex-prs-none.json"

  ex_claim() { # number body labels record -> $out $rc
    rc=0
    out=$($B --contract-body "$2" --tranche-table "$later" \
      --sequencing-table "$4" --labels "$3" --issue-number "$1" --json 2>&1) || rc=$?
  }
  ex_pr() { # number body head base labels prs -> $out $rc
    printf '{"number": 9900, "head_ref": "%s", "created_at": "2026-12-31T15:00:00Z", "labels": [], "state": "OPEN"}\n' \
      "$3" >"$tmp/ex-pr.json"
    rc=0
    out=$($P --pr-body "$2" --issue-body "$tmp/ex-issue.md" --issue-number "$1" \
      --issue-created 2026-12-30 --tree "$tmp/ex-tree" --head-sha abc1234 \
      --issue-labels "$5" --tranche-table "$later" --sequencing-table "$later" \
      --record "$later" --head-ref "$3" --base-ref "$4" \
      --pr-file "$tmp/ex-pr.json" --prs "$6" 2>&1) || rc=$?
  }
  ex_pr_plain() { # number
    sed "s/#1233/#$1/" "$tmp/ex-pr-1233.md" >"$tmp/ex-pr-$1.md"
    ex_pr "$1" "$tmp/ex-pr-$1.md" "issue/$1-fixture" main "$tmp/ex-labels.json" "$tmp/ex-prs-none.json"
  }

  for n in 4593 4628 4630 4633; do
    ex_claim "$n" "$tmp/ex-claim.md" "$tmp/ex-labels.json" "$later"
    if [ "$rc" -ne 0 ] || [[ "$out" != *'"ready": true'* ]]; then
      okx=0
      bad "SEQEX.1 board.py refused the listed unit #$n (rc=$rc): $out"
    fi
    ex_pr_plain "$n"
    if [ "$rc" -ne 0 ] || [[ "$out" != *"the PR carries the delivery contract for issue #$n"* ]]; then
      okx=0
      bad "SEQEX.1 pr_contract.py refused the listed unit #$n (rc=$rc): $out"
    fi
  done
  # #9001 is any unlisted unit; the other three are open units that stay off the list.
  for n in 9001 4607 4622 4735; do
    ex_claim "$n" "$tmp/ex-claim.md" "$tmp/ex-labels.json" "$later"
    if [ "$rc" -ne 1 ] || [[ "$out" != *"$order_gap"* ]]; then
      okx=0
      bad "SEQEX.1 board.py did not refuse the unlisted unit #$n (rc=$rc): $out"
    fi
    ex_pr_plain "$n"
    if [ "$rc" -ne 1 ] || [[ "$out" != *"unit_unsequenced"* ]] || [[ "$out" != *"$order_gap"* ]]; then
      okx=0
      bad "SEQEX.1 pr_contract.py did not refuse the unlisted unit #$n (rc=$rc): $out"
    fi
  done
  # The brief's own Tranche row: a tranche that is not work-authorised passes for a listed unit
  # only. The tranche-table check refuses such a row on its own, so this rule is read directly.
  if ! python3 - "$later" "$later_wp" <<'PY'; then
import json
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract as c

table = json.load(open(sys.argv[1], encoding="utf-8"))
brief = "## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | 3 |\n"
labels = ["unit", f"wp:{sys.argv[2]}"]
refusal = "`Programme` Tranche 3 is not a work-authorised (non-retired) tranche (0, 2)"
listed = c.sequencing_gaps(brief, labels, table, issue_number=4630)
unlisted = c.sequencing_gaps(brief, labels, table, issue_number=9001)
if listed or refusal not in unlisted:
    sys.exit(f"listed: {listed}; unlisted: {unlisted}")
PY
    okx=0
    bad "SEQEX.1 a brief in a tranche that is not work-authorised did not pass for the listed unit only"
  fi
  write_claim_body 5 "$tmp/ex-claim-t5.md"
  ex_claim 9001 "$tmp/ex-claim-t5.md" "$tmp/ex-labels.json" "$later"
  if [ "$rc" -ne 1 ] || [[ "$out" != *"Tranche 5 is not a work-authorised (non-retired) tranche (0, 2)"* ]]; then
    okx=0
    bad "SEQEX.1 an unlisted unit with another Tranche was not refused (rc=$rc): $out"
  fi

  # The rest of the sequence check still refuses a listed unit, without the lapsed condition.
  ex_kept() { # what needle
    if [ "$rc" -ne 1 ] || [[ "$out" != *"$2"* ]] || [[ "$out" == *"not a work-authorised"* ]]; then
      okx=0
      bad "SEQEX.1 listed unit #4630 with $1 was not refused for '$2' (rc=$rc): $out"
    fi
  }
  while IFS='|' read -r wp needle; do
    labels_file "$tmp/ex-labels-one.json" unit ${wp:+"wp:$wp"}
    ex_claim 4630 "$tmp/ex-claim.md" "$tmp/ex-labels-one.json" "$later"
    ex_kept "work package '$wp'" "$needle"
  done <<'EOF'
|no `wp:<uuid>` work-package label
l-unknown|names no WBS node in the sequencing record
l-phase|names a WBS phase node, not a work_package
l-orphan|which is not in the programme record
l-notranche|whose tranche is not recorded
l-nobase|project NOBASE has no accepted scope baseline
l-unlisted|is not in project LATER's accepted scope baseline
l-needs-absent|prerequisite work package gone for
l-needs-cancelled|is cancelled, not accepted
l-needs-nostatus|is unknown, not accepted
l-edge-cancelled|of prerequisite project CANCELLED
l-edge-gone|prerequisite project GONE for
l-edge-empty|prerequisite project EMPTY for
EOF
  ex_claim 4630 "$tmp/ex-claim.md" "$tmp/ex-labels.json" "$tmp/ex-absent.json"
  ex_kept "an unreadable record" "is unreadable"
  write_claim_body "pending #3721" "$tmp/ex-claim-pending.md"
  ex_claim 4630 "$tmp/ex-claim-pending.md" "$tmp/ex-labels.json" "$later"
  ex_kept "an unresolved Tranche" "does not resolve to a work-authorised (non-retired) tranche (0, 2)"
  write_claim_body 3 "$tmp/ex-claim-paused.md"
  ex_claim 4630 "$tmp/ex-claim-paused.md" "$tmp/ex-labels.json" "$later"
  ex_kept "a paused Tranche" "paused"
  body="$tmp/ex-pr-4630.md"
  lane="issue/4630-fixture"
  ex_pr 4630 "$body" "$lane" main "$tmp/ex-labels-unlisted.json" "$tmp/ex-prs-none.json"
  ex_kept "a PR for a package outside its baseline" "unit_unsequenced"

  if ! python3 - <<'PY'; then
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract as c

four = {4593, 4628, 4630, 4633}
earlier = {3733, 3734, 3735, 3736, 3737, 3788, 4290, 4675}
sys.exit(0 if c.OPEN_PREREQUISITE_UNITS == four and c.PHASE_R_GATE_REPAIR_UNITS == four | earlier else 1)
PY
    okx=0
    bad "SEQEX.1 a unit was added to or removed from the two lists: open prerequisites are for #4593, #4628, #4630 and #4633 only"
  fi
  # An unlisted unit in a work-authorised tranche is refused for its open prerequisite and nothing else.
  while IFS='|' read -r wp needle; do
    labels_file "$tmp/ex-labels-open.json" unit "wp:$wp"
    for n in 9001 4607 4622 4735; do
      ex_claim "$n" "$tmp/ex-claim.md" "$tmp/ex-labels-open.json" "$later"
      if [ "$rc" -ne 1 ] || [[ "$out" != *"$needle"* ]] || [[ "$out" == *"not a work-authorised"* ]]; then
        okx=0
        bad "SEQEX.1 board.py did not refuse the unlisted unit #$n for the open prerequisite of $wp (rc=$rc): $out"
      fi
      ex_pr "$n" "$tmp/ex-pr-$n.md" "issue/$n-fixture" main "$tmp/ex-labels-open.json" "$tmp/ex-prs-none.json"
      if [ "$rc" -ne 1 ] || [[ "$out" != *"unit_unsequenced"* ]] || [[ "$out" != *"$needle"* ]] \
        || [[ "$out" == *"not a work-authorised"* ]]; then
        okx=0
        bad "SEQEX.1 pr_contract.py did not refuse the unlisted unit #$n for the open prerequisite of $wp (rc=$rc): $out"
      fi
    done
  done <<'EOF'
wp-blocked|not accepted
wp-needs-open|of prerequisite project OPENPRE
EOF
  # Open prerequisites, direct and through a project: passed for the four units, on both checks;
  # refused for #3788, which is on the tranche list only.
  while IFS='|' read -r wp needle; do
    labels_file "$tmp/ex-labels-open.json" unit "wp:$wp"
    for n in 4593 4628 4630 4633; do
      ex_claim "$n" "$tmp/ex-claim.md" "$tmp/ex-labels-open.json" "$later"
      if [ "$rc" -ne 0 ] || [[ "$out" != *'"ready": true'* ]]; then
        okx=0
        bad "SEQEX.1 board.py refused #$n for the open prerequisite of $wp (rc=$rc): $out"
      fi
      ex_pr "$n" "$tmp/ex-pr-$n.md" "issue/$n-fixture" main "$tmp/ex-labels-open.json" "$tmp/ex-prs-none.json"
      if [ "$rc" -ne 0 ]; then
        okx=0
        bad "SEQEX.1 pr_contract.py refused #$n for the open prerequisite of $wp (rc=$rc): $out"
      fi
    done
    n=3788
    ex_claim "$n" "$tmp/ex-claim.md" "$tmp/ex-labels-open.json" "$later"
    if [ "$rc" -ne 1 ] || [[ "$out" != *"$needle"* ]]; then
      okx=0
      bad "SEQEX.1 board.py did not refuse #$n for the open prerequisite of $wp (rc=$rc): $out"
    fi
    ex_pr_plain "$n" # writes the unit's PR body
    ex_pr "$n" "$tmp/ex-pr-$n.md" "issue/$n-fixture" main "$tmp/ex-labels-open.json" "$tmp/ex-prs-none.json"
    if [ "$rc" -ne 1 ] || [[ "$out" != *"unit_unsequenced"* ]] || [[ "$out" != *"$needle"* ]]; then
      okx=0
      bad "SEQEX.1 pr_contract.py did not refuse #$n for the open prerequisite of $wp (rc=$rc): $out"
    fi
  done <<'EOF'
l-needs-open|is open, not accepted
l-edge-open|of prerequisite project OPENPRE
EOF

  # Every other rule of the PR contract still refuses a listed unit, and not as a sequence gap.
  ex_refused() { # what needle
    if [ "$rc" -ne 1 ] || [[ "$out" != *"$2"* ]] || [[ "$out" == *"unit_unsequenced"* ]]; then
      okx=0
      bad "SEQEX.1 listed unit #4630 with $1 was not refused for '$2' alone (rc=$rc): $out"
    fi
  }
  ex_pr 4630 "$tmp/ex-pr-1233.md" "$lane" main "$tmp/ex-labels.json" "$tmp/ex-prs-none.json"
  ex_refused "a closing line for another issue" "closes #1233, not #4630"
  # A body without any closing line is refused by the next step of the same CI job.
  grep -v '^Closes ' "$body" >"$tmp/ex-pr-noclose.md"
  python3 - "$tmp/ex-pr-noclose.md" "$tmp/ex-admission.json" "$lane" <<'PY'
import json
import sys

body = open(sys.argv[1], encoding="utf-8").read()
json.dump({"body": body, "draft": False, "head": {"ref": sys.argv[3]}, "base": {"ref": "main"}}, open(sys.argv[2], "w", encoding="utf-8"))
PY
  rc=0
  out=$(python3 scripts/ci/pr_admission.py --pr "$tmp/ex-admission.json" --commits "$tmp/ex-prs-none.json" 2>&1) || rc=$?
  ex_refused "no closing line" "unit_reference_missing"
  sed 's/| pass | abc1234 |/|  | abc1234 |/' "$body" >"$tmp/ex-pr-noresult.md"
  ex_pr 4630 "$tmp/ex-pr-noresult.md" "$lane" main "$tmp/ex-labels.json" "$tmp/ex-prs-none.json"
  ex_refused "no result in the definition of done" "SEQPR.1"
  sed 's/| pass | abc1234 |/| to fill | abc1234 |/' "$body" >"$tmp/ex-pr-placeholder.md"
  ex_pr 4630 "$tmp/ex-pr-placeholder.md" "$lane" main "$tmp/ex-labels.json" "$tmp/ex-prs-none.json"
  ex_refused "a placeholder result in the definition of done" "SEQPR.1"
  printf '[{"number": 9901, "head_ref": "wp/LATER-33333333-second", "state": "OPEN", "labels": ["wp:%s"], "body": ""}]\n' \
    "$later_wp" >"$tmp/ex-prs-package.json"
  ex_pr 4630 "$body" "$lane" main "$tmp/ex-labels.json" "$tmp/ex-prs-package.json"
  ex_refused "a second open work-package PR for the package" "duplicate_work_package_pr"
  echo '[{"number": 9902, "head_ref": "project/LATER", "state": "OPEN", "labels": [], "body": ""}]' \
    >"$tmp/ex-prs-project.json"
  ex_pr 4630 "$body" "$lane" main "$tmp/ex-labels.json" "$tmp/ex-prs-project.json"
  ex_refused "a second open PR for the project" "duplicate_work_package_pr"
  ex_pr 4630 "$body" wp/LATER-33333333-fixture main "$tmp/ex-labels.json" "$tmp/ex-prs-none.json"
  ex_refused "a wp/ branch on main" "wrong_base"
  ex_pr 4630 "$body" "$lane" main "$tmp/ex-labels-task.json" "$tmp/ex-prs-none.json"
  ex_refused "a task label" "task_pr_forbidden"

  if [ "$okx" -eq 1 ]; then
    ok "SEQEX.1 for a listed unit the tranche condition lapses, for the four named units open prerequisites too; unlisted units (#4607, #4622, #4735 too) and every other refusal stay"
  fi
fi

exit "$fail"
