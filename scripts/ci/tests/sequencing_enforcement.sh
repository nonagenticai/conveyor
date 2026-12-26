#!/usr/bin/env bash
# Red-before / green-after harness for the Phase C sequencing enforcement (2026-12-25
# remediation R2): the claim gate refuses an out-of-sequence unit and accepts an in-sequence
# one, a Phase R gate-repair unit is exempt, the PR contract refuses a linked work package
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
# @verify=SEQ.3 a Phase R gate-repair unit is exempt
# @verify=SEQ.4 an unsequenced PR is refused
# @verify=SEQ.5 an in-sequence PR is accepted
# @verify=SEQ.6 the drift detectors fire red and pass green
# @verify=SEQ.7 the harness is wired into CI and no freeze is applied
# @verify=SEQ.8 the gate activates only when an active tranche is set
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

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
  check_refused T0 wp:wp-other 'not the authorised active tranche 2'
  check_refused T1 wp:wp-unlisted "not in project T1's accepted scope baseline"
  check_refused T1 wp:wp-blocked 'not accepted'
  check_refused T1 '' 'no `wp:<uuid>` work-package label'
  if [ "$ok1" -eq 1 ]; then
    ok "SEQ.1 out-of-sequence claims (wrong tranche, absent baseline, unaccepted prerequisite, no WP label) are refused"
  fi
fi

# ---------------------------------------------------------------- SEQ.2
if runs SEQ.2; then
  body="$tmp/claim.md"
  write_claim_body 2 "$body"
  labels_file "$tmp/labels.json" unit T1 wp:wp-ok
  rc=0
  out=$($B --contract-body "$body" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/labels.json" --json 2>&1) || rc=$?
  rc2=0
  labels_file "$tmp/labels2.json" unit T1 wp:wp-dep
  out2=$($B --contract-body "$body" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/labels2.json" --json 2>&1) || rc2=$?
  if [ "$rc" -eq 0 ] && [ "$rc2" -eq 0 ] \
    && [[ "$out" == *'"ready": true'* ]] && [[ "$out2" == *'"ready": true'* ]]; then
    ok "SEQ.2 an in-sequence claim (WP in the active tranche baseline, and a dependent with an accepted prerequisite) is accepted"
  else
    bad "SEQ.2 an in-sequence claim was refused (rc=$rc/$rc2): $out $out2"
  fi
fi

# ---------------------------------------------------------------- SEQ.3
if runs SEQ.3; then
  body="$tmp/claim-exempt.md"
  write_claim_body 2 "$body" "- 2026-12-25 remediation decision (R2 gate-repair unit)."
  labels_file "$tmp/labels.json" unit T0 wp:wp-other
  rc=0
  out=$($B --contract-body "$body" --tranche-table "$SEQ_JSON" \
    --sequencing-table "$SEQ_JSON" --labels "$tmp/labels.json" --json 2>&1) || rc=$?
  if [ "$rc" -eq 0 ] && [[ "$out" == *'"ready": true'* ]]; then
    ok "SEQ.3 a Phase R gate-repair unit citing the 2026-12-25 remediation is exempt from sequencing"
  else
    bad "SEQ.3 the Phase R gate-repair unit was refused (rc=$rc): $out"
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
  labels_file "$tmp/pr-labels.json" unit T1 wp:wp-other
  rc=0
  out=$($P --pr-body "$tmp/pr-body.md" --issue-body "$tmp/pr-issue.md" \
    --issue-number 1233 --issue-created 2026-12-27 --tree "$tmp/pr-tree" \
    --head-sha abc1234 --issue-labels "$tmp/pr-labels.json" \
    --tranche-table "$SEQ_JSON" --sequencing-table "$SEQ_JSON" 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && [[ "$out" == *"unit_unsequenced"* ]] \
    && [[ "$out" == *"not the authorised active tranche 2"* ]]; then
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
  rc=0
  out1=$(python3 -I scripts/audit-programme-conformance.py --self-test 2>&1) || rc=$?
  rc2=0
  out2=$(python3 -I scripts/audit-programme-conformance.py --check-standard 2>&1) || rc2=$?
  ok6=1
  if [ "$rc" -ne 0 ] || [[ "$out1" != *"self-test OK"* ]]; then
    ok6=0
    bad "SEQ.6 the audit self-test failed (rc=$rc): $out1"
  fi
  if [ "$rc2" -ne 0 ] || [[ "$out2" != *"standard OK"* ]]; then
    ok6=0
    bad "SEQ.6 the audit standard check failed (rc=$rc2): $out2"
  fi
  if ! python3 -I - <<'PY'
import json
import sys

rules = json.load(open("governance/conformance.json", encoding="utf-8"))["rules"]
coverage = json.load(open("governance/standards-coverage.json", encoding="utf-8"))["entries"]
audit = open("scripts/audit-programme-conformance.py", encoding="utf-8").read()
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
    assert f'"{rule}"' in audit, f"audit does not implement {rule}"
for rule in ("tranche_closed_with_open_projects", "task_before_prerequisite_done",
             "wbs_accepted_without_verified_dod", "unsequenced_pr"):
    assert f'expect(open_project_in_closed_tranche, "{rule}"' in audit or \
           f'expect(accepted_task_before_prerequisite, "{rule}"' in audit or \
           f'expect(unsequenced_pr_without_baseline, "{rule}"' in audit or \
           f'expect(accepted_wp_without_dod, "{rule}"' in audit, f"no red fixture for {rule}"
    assert f'expect_absent(compliant_accepted_wp, "wbs_accepted_without_verified_dod")' in audit or \
           f'expect_absent(in_sequence_pr, "unsequenced_pr")' in audit, \
           f"no green fixture for {rule}"
sys.exit(0)
PY
  then
    ok6=0
    bad "SEQ.6 a sequencing drift detector rule, coverage entry or red/green fixture is missing"
  fi
  if [ "$ok6" -eq 1 ]; then
    ok "SEQ.6 the six drift detectors are in conformance.json with coverage and fire red/green in the audit self-test"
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
    scripts/ci/pr_contract.py scripts/audit-programme-conformance.py >/dev/null 2>&1; then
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
  for table in "$MULTI_JSON" "$NONE_JSON"; do
    rc=0
    out=$($B --contract-body "$body" --tranche-table "$table" \
      --sequencing-table "$table" --labels "$tmp/labels.json" --json 2>&1) || rc=$?
    if [ "$rc" -ne 0 ] || [[ "$out" != *'"ready": true'* ]]; then
      ok8=0
      bad "SEQ.8 a record without a unique active tranche ($table) froze the claim gate (rc=$rc): $out"
    fi
  done
  if ! python3 -I - "$SEQ_JSON" "$MULTI_JSON" "$NONE_JSON" <<'PY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract
import sequencing

for path in sys.argv[1:]:
    table, error = sequencing.load_sequencing_table(path)
    assert error is None, (path, error)
    state = issue_contract.sequencing_state(table)
    expect_in_force = path.endswith("in_sequence.json")
    assert state["in_force"] is expect_in_force, (path, state)
    if expect_in_force:
        assert state["active_tranche"] == 2, state
sys.exit(0)
PY
  then
    ok8=0
    bad "SEQ.8 sequencing_state did not report in-force only for the unique-active-tranche record"
  fi
  if [ "$ok8" -eq 1 ]; then
    ok "SEQ.8 the sequencing gate is in force only with one authorised active tranche and does not freeze the queue when none or several are set"
  fi
fi

exit "$fail"
