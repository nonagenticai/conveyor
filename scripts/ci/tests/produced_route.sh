#!/usr/bin/env bash
# Fixture matrix for the produced-acceptance proof tier (conveyor#2539).
#
# @verify=PROD.1 a produced scenario without its acceptance gate is refused at claim, with no route gap
# @verify=PROD.2 a produced scenario with an open acceptance gate is ready (date wiring and issue_state lookup) (board/pr_contract wiring)
# @verify=PROD.3 a web scenario is proven by the web JUnit at the head; only a declared open gate may defer it
# @verify=PROD.4 the attestation writes and uploads its own unit-verification/v1 record at the head
# @verify=PROD.5 the acceptance producer closes rows only on recorded gate evidence and reports stale deferrals across a lookback window
# @verify=PROD.6 the standard and the studio panel render the producer, sha and deferred age
#
# No network, no compile: every fixture is a temporary body, JUnit file or record.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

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

body_with() { # target command dependencies-row
  python3 - "$1" "$2" "$3" <<'PY'
import sys

target, command, dep = sys.argv[1], sys.argv[2], sys.argv[3]
dependencies = dep or "| related | #1 | this unit | open |"
body = f"""## Goal
Every produced DoD row is produced by the pipeline at a named commit and closed by a named gate.

## Plan / audit source
- `docs/plans/03-DELIVERY.md` § Enforcement.

## Programme

| Field | Value |
|---|---|
| Tranche | 1 |
| Brief | `docs/plans/07-BDD-DELIVERY.md` |
| ADM phase/plateau | G (implementation), no architecture change |
| Benefits | enabling — a deferred proof closes at its gate |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Contract | `docs/plans/03-DELIVERY.md` | main@fa3f6da2fb |

## Baseline
- Code: `main@fa3f6da2fb`, measured 2026-12-15.

## User story

As a delivery reviewer, I want every produced DoD row produced by the pipeline at a named commit
and closed by a named gate, so that a proof is evidence rather than a typed claim.

## Parts and acceptance criteria

### P1 — one part

@verify=FIX.1
Scenario: the produced acceptance has its gate
  Given a produced scenario
  When the claim is checked
  Then the gate that will prove it is recorded

Verify: `{command}`

## Dependencies

| Relation | Issue | Why | State |
|---|---|---|---|
{dependencies}

## Definition of ready

- [ ] **Independent** — no `blocked-by`; one file.
- [ ] **Negotiable** — outcome fixed; the shape is settled at delivery.
- [ ] **Valuable** — the produced gate closes the measured deferral gap.
- [ ] **Estimable** — `main@fa3f6da2fb`, one file named.
- [ ] **Small** — one issue, one PR.
- [ ] **Testable** — one scenario with `@verify=FIX.1` and its `Verify:`.

## Definition of done

| Scenario | Evidence | Verify |
|---|---|---|
| FIX.1 | to fill | `{command}` |
"""
open(target, "w", encoding="utf-8").write(body)
PY
}

# ---------------------------------------------------------------- PROD.1
if runs PROD.1; then
  body_with "$tmp/no-gate.md" "live: the deployed endpoint answers" ""
  if python3 - "$tmp/no-gate.md" <<'PY'
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract as contract

body = open(sys.argv[1], encoding="utf-8").read()
gaps = contract.contract_gaps(
    body,
    require_invest=True,
    require_story=True,
    require_routes=True,
    require_produced_gates=True,
)
assert any(
    "FIX.1" in gap and "acceptance-blocked-by #N" in gap for gap in gaps
), gaps
assert not any("no provable acceptance" in gap for gap in gaps), gaps
assert contract.acceptance_blocker(body) is None
PY
  then
    rc=0
    out=$(python3 scripts/ci/board.py --contract-body "$tmp/no-gate.md" --tranche-table scripts/ci/tests/fixtures/tranches.json 2>&1) || rc=$?
    # The offline contract-body preview carries the produced-gate rule too (issue_state absent →
    # the declaration is checked).
    if [ "$rc" -eq 1 ] && [[ "$out" == *"acceptance-blocked-by #N"* ]] && [[ "$out" != *"no provable acceptance"* ]]; then
      ok "PROD.1 a produced scenario with no gate is refused, naming the repair and no route gap"
    else
      bad "PROD.1 expected a produced-gate refusal naming acceptance-blocked-by #N, got exit $rc: $out"
    fi
  else
    bad "PROD.1 the produced scenario without its gate was not refused"
  fi
fi

# ---------------------------------------------------------------- PROD.2
if runs PROD.2; then
  body_with "$tmp/with-gate.md" "live: the deployed endpoint answers" \
    "| acceptance-blocked-by | #77 | the acceptance gate | open |"
  body_with "$tmp/no-gate.md" "live: the deployed endpoint answers" ""
  if python3 - "$tmp/with-gate.md" <<'PY'
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract as contract

body = open(sys.argv[1], encoding="utf-8").read()
assert contract.acceptance_blocker(body) == 77, contract.acceptance_blocker(body)
gaps = contract.contract_gaps(
    body,
    require_invest=True,
    require_story=True,
    require_routes=True,
    require_produced_gates=True,
    issue_state=lambda number: "open" if number == 77 else "unknown",
)
assert gaps == [], gaps
closed = contract.contract_gaps(
    body,
    require_invest=True,
    require_story=True,
    require_routes=True,
    require_produced_gates=True,
    issue_state=lambda number: "closed",
)
assert any("FIX.1" in gap and "#77" in gap and "closed" in gap for gap in closed), closed
assert not any("no provable acceptance" in gap for gap in closed), closed
# A test:web scenario may pass without a gate, but a declared gate must be open.
web_gate_body = "\n".join([
    "## Parts and acceptance criteria", "### P1 — one", "@verify=WG.1",
    "Scenario: web", "  Given s", "  When w", "  Then t",
    "Verify: `apps/web/e2e/a.spec.ts::@verify=WG.1`",
    "## Dependencies", "| Relation | Issue | Why | State |", "|---|---|---|---|",
    "| acceptance-blocked-by | #77 | the gate | open |",
])
assert contract.produced_gate_gaps(web_gate_body, issue_state=lambda n: "open") == []
web_closed = contract.produced_gate_gaps(web_gate_body, issue_state=lambda n: "closed")
assert any("WG.1" in g and "#77" in g and "closed" in g for g in web_closed), web_closed
no_gate_web = "\n".join([
    "## Parts and acceptance criteria", "### P1 — one", "@verify=WG.2",
    "Scenario: web", "  Given s", "  When w", "  Then t",
    "Verify: `apps/web/e2e/a.spec.ts::@verify=WG.2`",
])
assert contract.produced_gate_gaps(no_gate_web) == []
PY
  then
    ok "PROD.2a a produced scenario with an open acceptance gate is ready; a closed one is named"
  else
    bad "PROD.2a the produced gate rule is wrong"
  fi
  if python3 - "$tmp/with-gate.md" "$tmp/no-gate.md" <<'PY'
import datetime as dt
import sys

sys.path.insert(0, "scripts/ci")
import board
import issue_contract as contract
import pr_contract

contract_path = sys.argv[1]
no_gate_path = sys.argv[2]
assert contract.PRODUCED_GATE_SINCE == dt.date(2026, 12, 16), contract.PRODUCED_GATE_SINCE

with open(contract_path, encoding="utf-8") as handle:
    gated_body = handle.read()
with open(no_gate_path, encoding="utf-8") as handle:
    no_gate_body = handle.read()

# board.readiness_verdict date wiring: 2026-12-15 is exempt (the rule merged after), 2026-12-16
# requires the gate and consults issue_state.
lookup_calls = []
board_state = {"77": "open"}
board.blocker_states = lambda repo: (
    lambda number: lookup_calls.append(number) or board_state.get(str(number), "unknown")
)

def raw_issue(body, created):
    return {
        "number": 2539,
        "labels": [{"name": "unit"}],
        "createdAt": created + "T09:00:00Z",
        "body": body,
    }

_, gaps_before, _ = board.readiness_verdict("o/r", raw_issue(no_gate_body, "2026-12-15"))
assert not any("acceptance-blocked-by" in gap for gap in gaps_before), gaps_before
_, gaps_after, _ = board.readiness_verdict("o/r", raw_issue(no_gate_body, "2026-12-16"))
assert any("acceptance-blocked-by #N" in gap for gap in gaps_after), gaps_after
lookup_calls.clear()
_, gaps_open, _ = board.readiness_verdict("o/r", raw_issue(gated_body, "2026-12-16"))
assert not any("acceptance-blocked-by" in gap for gap in gaps_open), gaps_open
assert 77 in lookup_calls, lookup_calls
board_state["77"] = "closed"
_, gaps_closed, _ = board.readiness_verdict("o/r", raw_issue(gated_body, "2026-12-16"))
assert any("#77" in gap and "closed" in gap for gap in gaps_closed), gaps_closed

# pr_contract date wiring and issue_state lookup: the lookup is constructed/used only from
# PRODUCED_GATE_SINCE, and its state closes or admits the gate.
lookup_calls = []
state_box = {"77": "closed"}
original_lookup = pr_contract._issue_state_lookup

def fake_lookup(repo):
    def state(number):
        lookup_calls.append(number)
        return state_box.get(str(number), "unknown")
    return state

pr_contract._issue_state_lookup = fake_lookup
def run_pr_contract(issue_body_path, created, pr_path):
    lookup_calls.clear()
    code = pr_contract.main([
        "--pr-body", pr_path,
        "--issue-body", issue_body_path,
        "--issue-number", "2539",
        "--issue-created", created,
        "--changed-files", pr_path,
        "--head-sha", "abc1234",
        "--tree", pr_path,
    ])
    return code

pr_path = contract_path + ".pr"
open(pr_path, "w", encoding="utf-8").write("Closes #2539\n")
code_15 = run_pr_contract(contract_path, "2026-12-15", pr_path)
assert lookup_calls == [], lookup_calls
code_16_closed = run_pr_contract(contract_path, "2026-12-16", pr_path)
assert 77 in lookup_calls, lookup_calls
assert code_16_closed == 1 and code_15 == 1
# Capture the printed gap by running once more while capturing stdout.
import contextlib
import io

state_box["77"] = "closed"
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    pr_contract.main([
        "--pr-body", pr_path, "--issue-body", contract_path, "--issue-number", "2539",
        "--issue-created", "2026-12-16", "--changed-files", pr_path,
        "--head-sha", "abc1234", "--tree", pr_path,
    ])
out_closed = buf.getvalue()
assert "#77" in out_closed and "closed" in out_closed, out_closed
state_box["77"] = "open"
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    pr_contract.main([
        "--pr-body", pr_path, "--issue-body", contract_path, "--issue-number", "2539",
        "--issue-created", "2026-12-16", "--changed-files", pr_path,
        "--head-sha", "abc1234", "--tree", pr_path,
    ])
out_open = buf.getvalue()
assert "acceptance-blocked-by" not in out_open, out_open
# The live lookup helper memoises and maps failure to unknown.
class Proc:
    def __init__(self, code, out):
        self.returncode = code
        self.stdout = out
        self.stderr = ""

calls = []
def fake_run(args, **kwargs):
    calls.append(args)
    return Proc(0, "closed\n") if len(calls) == 1 else Proc(1, "")

pr_contract.subprocess.run = fake_run
lookup = original_lookup("o/r")
assert lookup(77) == "closed" and lookup(77) == "closed" and len(calls) == 1, calls
assert lookup(78) == "unknown", lookup(78)
PY
  then
    ok "PROD.2b board.py readiness_verdict and pr_contract.py date wiring consult issue_state for the gate"
  else
    bad "PROD.2b the date wiring / issue_state lookup is not exercised"
  fi
fi

# ---------------------------------------------------------------- PROD.3
if runs PROD.3; then
  cat >"$tmp/web-issue.md" <<'EOF'
## Parts and acceptance criteria
### P1 — one
@verify=WEB.1
Scenario: a web screen proves itself
  Given a Playwright test
  When the web run's JUnit is read
  Then the scenario is attested

Verify: `apps/web/e2e/a.spec.ts::@verify=WEB.1`
EOF
  cat >"$tmp/web-issue-gated.md" <<'EOF'
## Parts and acceptance criteria
### P1 — one
@verify=WEB.1
Scenario: a web screen proves itself
  Given a Playwright test
  When the web run's JUnit is read
  Then the scenario is attested

Verify: `apps/web/e2e/a.spec.ts::@verify=WEB.1`

## Dependencies
| Relation | Issue | Why | State |
|---|---|---|---|
| acceptance-blocked-by | #77 | the closing gate | open |
EOF
  cat >"$tmp/web-junit.xml" <<'EOF'
<testsuites><testsuite name="a.spec.ts">
<testcase classname="a.spec.ts" name="@verify=WEB.1 the screen proves itself"/>
</testsuite></testsuites>
EOF
  cat >"$tmp/web-other-spec.xml" <<'EOF'
<testsuites><testsuite name="b.spec.ts">
<testcase classname="b.spec.ts" name="@verify=WEB.1 the screen proves itself"/>
</testsuite></testsuites>
EOF
  # The workflow passes --web-junit only; --web-head-sha defaults to --head-sha.
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/web-issue.md" \
    --head-sha abc1234 --web-junit "$tmp/web-junit.xml" --json 2>&1) || rc=$?
  if [ "$rc" -eq 0 ] && python3 - "$out" <<'PY'
import json
import sys

record = json.loads(sys.argv[1])
row = record["scenarios"][0]
assert row["route"] == "test:web", row
assert row["passed"] is True and row["deferred"] is False, row
assert "web run" in row["detail"] and row["evidence"], row
assert record["passed"] == 1 and record["deferred"] == 0, record
PY
  then
    ok "PROD.3a a passing web JUnit at the head proves the test:web scenario (workflow default head sha)"
  else
    bad "PROD.3a the web JUnit did not attest the scenario: exit $rc: $out"
  fi
  if grep -q 'args+=(--web-junit "$file")' .github/workflows/ci-public.yml; then
    ok "PROD.3a2 the scenario-attest workflow passes --web-junit and relies on the default head sha"
  else
    bad "PROD.3a2 the workflow does not exercise the --web-head-sha default path"
  fi
  scenario_job=$(awk '
    /^  scenario-attest:$/ { inside = 1; next }
    inside && /^  [a-zA-Z0-9_-]+:$/ { exit }
    inside { print }
  ' .github/workflows/ci-public.yml)
  if printf '%s\n' "$scenario_job" | grep -q 'gh run list --repo "$REPO" --workflow web.yml' &&
    printf '%s\n' "$scenario_job" | grep -q -- '--event pull_request --commit "$HEAD_SHA"' &&
    printf '%s\n' "$scenario_job" | grep -q 'gh run view "$run_id" --repo "$REPO"' &&
    ! printf '%s\n' "$scenario_job" | grep -q 'seq 1 12'; then
    ok "PROD.3a3 the scenario-attest workflow resolves the web run for the head and waits for completion, not a fixed artifact poll"
  else
    bad "PROD.3a3 the scenario-attest workflow does not wait on the web run for the head"
  fi
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/web-issue-gated.md" \
    --head-sha abc1234 --json 2>&1) || rc=$?
  if [ "$rc" -eq 0 ] && python3 - "$out" <<'PY'
import json
import sys

record = json.loads(sys.argv[1])
row = record["scenarios"][0]
assert row["passed"] is False and row["deferred"] is True, row
assert "missing web run" in row["detail"] and "abc1234" in row["detail"], row
assert record["passed"] == 0 and record["deferred"] == 1, record
PY
  then
    ok "PROD.3b no web JUnit for the head with a declared gate defers the row, never passes it"
  else
    bad "PROD.3b the absent web run did not defer the row: exit $rc: $out"
  fi
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/web-issue-gated.md" \
    --head-sha abc1234 --web-junit "$tmp/web-junit.xml" --web-head-sha deadbee --json 2>&1) || rc=$?
  if [ "$rc" -eq 0 ] && python3 - "$out" <<'PY'
import json
import sys

record = json.loads(sys.argv[1])
row = record["scenarios"][0]
assert row["passed"] is False and row["deferred"] is True, row
assert "deadbee" in row["detail"] and "abc1234" in row["detail"], row
assert record["passed"] == 0 and record["deferred"] == 1, record
PY
  then
    ok "PROD.3c a web JUnit from another head defers the row"
  else
    bad "PROD.3c a web JUnit from another head was used: exit $rc: $out"
  fi
  # No gate declared: an absent web run is an ordinary refusal, never a silent deferral.
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/web-issue.md" \
    --head-sha abc1234 --json 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && python3 - "$out" <<'PY'
import json
import sys

record = json.loads(sys.argv[1])
row = record["scenarios"][0]
assert row["passed"] is False and row["deferred"] is False, row
assert "acceptance-blocked-by" in row["detail"], row
assert any("unit_scenario_unverified" in gap and "WEB.1" in gap for gap in record["gaps"]), record["gaps"]
PY
  then
    ok "PROD.3d a test:web deferral without a declared gate is refused unit_scenario_unverified"
  else
    bad "PROD.3d a test:web row deferred without a gate: exit $rc: $out"
  fi
  # A tag in a different web spec cannot prove the scenario.
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/web-issue.md" \
    --head-sha abc1234 --web-junit "$tmp/web-other-spec.xml" --json 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && python3 - "$out" <<'PY'
import json
import sys

record = json.loads(sys.argv[1])
row = record["scenarios"][0]
assert row["passed"] is False and row["deferred"] is False, row
assert "absent" in row["detail"] and "a.spec.ts" in row["detail"], row
assert any("unit_scenario_unverified" in gap for gap in record["gaps"]), record["gaps"]
PY
  then
    ok "PROD.3e a tag in another web spec does not prove the scenario"
  else
    bad "PROD.3e a tag from another web spec proved the scenario: exit $rc: $out"
  fi
fi

# ---------------------------------------------------------------- PROD.4
if runs PROD.4; then
  cat >"$tmp/attest-issue.md" <<'EOF'
## Parts and acceptance criteria
### P1 — one
@verify=ATT.1
Scenario: a passed node
  Given a passing test
  When the attestation runs
  Then it writes its own record

Verify: `crates/x/tests/a.rs::test_passes`
EOF
  cat >"$tmp/attest-junit.xml" <<'EOF'
<testsuites><testsuite name="x">
<testcase classname="x::a" name="test_passes"/>
</testsuite></testsuites>
EOF
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/attest-issue.md" \
    --head-sha abc1234 --junit "$tmp/attest-junit.xml" --out "$tmp/unit-verification.json" --json 2>&1) || rc=$?
  if [ "$rc" -eq 0 ] && python3 - "$tmp/unit-verification.json" <<'PY'
import json
import sys

record = json.load(open(sys.argv[1], encoding="utf-8"))
assert record["schema"] == "unit-verification/v1", record
assert record["producer"] == "scenario-attest", record
assert record["head_sha"] == "abc1234", record
for row in record["scenarios"]:
    assert row.get("evidence"), row
    assert row["passed"] is True, row
PY
  then
    ok "PROD.4a the attestation writes its own unit-verification/v1 record at the head"
  else
    bad "PROD.4a the record was not written correctly: exit $rc: $out"
  fi
  if grep -q -- '--out "$WORK/unit-verification.json"' .github/workflows/ci-public.yml &&
     grep -q 'unit-verification-${{ github.event.pull_request.head.sha }}' .github/workflows/ci-public.yml &&
     grep -q 'producer' scripts/ci/scenario_attest.py; then
    ok "PROD.4b the scenario-attest job uploads the record named with the head sha"
  else
    bad "PROD.4b the workflow does not upload the unit-verification record at the head sha"
  fi
fi

# ---------------------------------------------------------------- PROD.5
if runs PROD.5; then
  if python3 - <<'PY'
import datetime as dt
import json
import pathlib
import sys
import tempfile

sys.path.insert(0, "scripts/ci")
import acceptance_producer as producer

body = "\n".join(
    [
        "## Parts and acceptance criteria",
        "### P1 — one",
        "@verify=ACC.LIVE",
        "Scenario: a live outcome",
        "  Given a deployed service",
        "  When the acceptance gate runs",
        "  Then the row closes",
        "Verify: `live: service_endpoint.test`",
        "## Dependencies",
        "| Relation | Issue | Why | State |",
        "|---|---|---|---|",
        "| acceptance-blocked-by | #18 | the live proof runs after the merge | open |",
    ]
)
units = [{"number": 9999, "body": body}]
# Closure alone is not evidence the gate ran (#2539): the row stays deferred and is stale.
closed_records = producer.produce(units, "S123456", lambda number: "closed")
assert closed_records and closed_records[0]["producer"] == "acceptance", closed_records
assert closed_records[0]["head_sha"] == "S123456", closed_records
closed_row = closed_records[0]["scenarios"][0]
assert closed_row["kind"] == "acceptance", closed_row
assert closed_row["passed"] is False and closed_row["deferred"] is True, closed_row
assert "closure alone" in closed_row["detail"], closed_row
closed_stale = producer.stale_deferrals(units, closed_records, lambda number: "closed")
assert len(closed_stale) == 1 and "#9999" in closed_stale[0] and "ACC.LIVE" in closed_stale[0], closed_stale
# Merged closing PR but no successful acceptance result is still not proof.
merged_only = {
    "state": "closed", "merged_pr": 77, "merge_sha": "cafebabe",
    "merged_at": "2026-12-15T02:00:00Z", "acceptance_conclusion": None,
}
assert producer.produce(units, "S123456", lambda n: merged_only)[0]["scenarios"][0]["passed"] is False
assert len(producer.stale_deferrals(
    units, producer.produce(units, "S123456", lambda n: merged_only), lambda n: merged_only
)) == 1
# Only a merged closing PR with a recorded successful acceptance result closes the row.
ran = {
    "state": "closed", "merged_pr": 77, "merge_sha": "cafebabe",
    "merged_at": "2026-12-15T02:00:00Z", "acceptance_conclusion": "success",
    "acceptance_run": "https://example.invalid/run/77",
}
ran_records = producer.produce(units, "S123456", lambda number: ran)
assert ran_records[0]["scenarios"][0]["passed"] is True, ran_records
assert producer.stale_deferrals(units, ran_records, lambda number: ran) == []
open_records = producer.produce(units, "S123456", lambda number: "open")
assert open_records[0]["scenarios"][0]["deferred"] is True, open_records
assert producer.stale_deferrals(units, open_records, lambda number: "open") == []

# The live pathway: a scheduled run at main's tip processes every unit merged in the lookback
# window (an earlier-in-the-day merge is included; an old merge is not), and a closed gate
# without recorded evidence returns a non-empty stale list in the machine-readable report.
base = dt.datetime(2026, 12, 15, 12, 0, tzinfo=dt.timezone.utc)
earlier = {"number": 501, "merged_at": "2026-12-15T01:00:00Z",
           "updated_at": "2026-12-15T01:00:00Z", "body": "Closes #1001"}
old = {"number": 502, "merged_at": "2026-12-01T01:00:00Z",
       "updated_at": "2026-12-01T01:00:00Z", "body": "Closes #1002"}
unmerged = {"number": 503, "merged_at": None,
            "updated_at": "2026-12-15T11:00:00Z", "body": "Closes #1003"}
original = producer._gh_json

def make_gh(acceptance_ok):
    def fake(path):
        if path.startswith("repos/o/r/pulls?"):
            return [earlier, old, unmerged]
        if path == "repos/o/r/issues/1001":
            return {"body": body}
        if path == "repos/o/r/issues/1002":
            raise AssertionError("an out-of-window unit was fetched")
        if path == "repos/o/r/issues/18":
            return {"state": "closed"}
        if path == "repos/o/r/issues/18/events?per_page=100":
            return [{"event": "closed", "commit_id": "cafebabe"}]
        if path == "repos/o/r/commits/cafebabe/pulls":
            return [{"number": 77, "merged_at": "2026-12-15T02:00:00Z",
                     "merge_commit_sha": "cafebabe"}]
        if path.startswith("repos/o/r/actions/workflows/acceptance.yml/runs"):
            if acceptance_ok:
                return {"workflow_runs": [{
                    "conclusion": "success", "head_sha": "cafebabe",
                    "html_url": "https://example.invalid/run/9",
                    "created_at": "2026-12-15T06:20:00Z",
                }]}
            return {"workflow_runs": []}
        raise AssertionError(f"unexpected gh api path: {path}")
    return fake

out_stale = pathlib.Path(tempfile.mkdtemp(prefix="producer-stale-"))
producer._gh_json = make_gh(False)
try:
    report = producer.run("o/r", "tipsha", out_stale, lookback_hours=24, now=base)
finally:
    producer._gh_json = original
assert report["units"] == 1, report
assert report["passed"] == 0 and report["deferred"] == 1, report
assert len(report["stale_deferrals"]) == 1 and "#1001" in report["stale_deferrals"][0], report
saved = json.loads((out_stale / "acceptance-report-tipsha.json").read_text(encoding="utf-8"))
assert saved["stale_deferrals"] == report["stale_deferrals"], saved
assert "Stale deferrals" in (out_stale / "acceptance-summary-tipsha.md").read_text(encoding="utf-8")
record_file = json.loads(
    (out_stale / "unit-verification-1001-tipsha.json").read_text(encoding="utf-8")
)
assert record_file["passed"] == 0 and record_file["deferred"] == 1, record_file

out_ok = pathlib.Path(tempfile.mkdtemp(prefix="producer-ok-"))
producer._gh_json = make_gh(True)
try:
    report_ok = producer.run("o/r", "tipsha", out_ok, lookback_hours=24, now=base)
finally:
    producer._gh_json = original
assert report_ok["passed"] == 1 and report_ok["deferred"] == 0, report_ok
assert report_ok["stale_deferrals"] == [], report_ok
record_ok = json.loads(
    (out_ok / "unit-verification-1001-tipsha.json").read_text(encoding="utf-8")
)
assert record_ok["scenarios"][0]["passed"] is True, record_ok

# A gated test:web row is included by the producer and keeps its route.
web_body = body.replace("ACC.LIVE", "WEB.7").replace(
    "Verify: `live: service_endpoint.test`",
    "Verify: `apps/web/e2e/a.spec.ts::@verify=WEB.7`",
)
assert producer.produced_ids(web_body) == ["WEB.7"], producer.produced_ids(web_body)
web_records = producer.produce(
    [{"number": 2541, "body": web_body}], "S123456", lambda number: ran
)
assert web_records[0]["scenarios"][0]["route"] == "test:web", web_records
assert web_records[0]["scenarios"][0]["passed"] is True, web_records
PY
  then
    ok "PROD.5a closure alone keeps the row deferred and stale; only recorded gate evidence closes it; lookback covers earlier merges"
  else
    bad "PROD.5a the acceptance producer semantics are wrong"
  fi
  if grep -q 'acceptance_producer.py' .github/workflows/acceptance.yml &&
     grep -q 'acceptance-records-' .github/workflows/acceptance.yml &&
     grep -q -- '--lookback-hours' .github/workflows/acceptance.yml &&
     grep -q 'GITHUB_STEP_SUMMARY' .github/workflows/acceptance.yml &&
     grep -q 'acceptance-summary-' .github/workflows/acceptance.yml &&
     python3 scripts/ci/acceptance_producer.py --self-test >/dev/null; then
    ok "PROD.5b the acceptance workflow runs the producer over a lookback window and publishes its report, artifact and summary"
  else
    bad "PROD.5b the acceptance workflow does not wire the producer/report"
  fi
fi

# ---------------------------------------------------------------- PROD.6
if runs PROD.6; then
  cat >"$tmp/produced-panel.md" <<'EOF'
## Parts and acceptance criteria
### P1 — one
@verify=PANEL.1
Scenario: the produced row shows its producer
  Given a produced acceptance row
  When the unit panel renders
  Then producer, sha and deferred age are shown
Verify: `live: service_endpoint.test`

## Dependencies
| Relation | Issue | Why | State |
|---|---|---|---|
| acceptance-blocked-by | #18 | the gate | open |

## Definition of done
| Scenario | Evidence | Verify |
|---|---|---|
| PANEL.1 | unit-verification/v1 producer=web head=abc1234 deferred-since=2026-12-13 | `live: service_endpoint.test` |
EOF
  if python3 - "$tmp/produced-panel.md" >"$tmp/route.json" <<'PY'
import json
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract as contract

detail = contract.readiness_detail(open(sys.argv[1], encoding="utf-8").read())
route = detail["routes"][0]
assert route["route"] == "produced", route
assert route["producer"] == "web", route
assert route["produced_at"] == "abc1234", route
assert route["deferred_since"] == "2026-12-13", route
print(json.dumps(route))
PY
  then
    if node -e '
const route = JSON.parse(require("node:fs").readFileSync(process.argv[1], "utf8"));
global.window = {};
require("./docs/design/v2.js");
const assert = require("node:assert/strict");
const scene = { name: "one", key: "PANEL.1", given: ["g"], when: ["w"], then: ["t"] };
const html = window.v2ScenarioRow(scene, route, { scenario: "PANEL.1", evidenced: true }, "2026-12-15T00:00:00Z");
assert.match(html, /producer<\/span> web/);
assert.match(html, /produced at<\/span> abc1234/);
assert.match(html, /deferred<\/span> 2d since 2026-12-13/);
' "$tmp/route.json"; then
      if grep -q 'scenario-attest`, `lean-model`, `web`, `acceptance`, `release' docs/SPEC_V2.md &&
         grep -q 'bounded lookback window' docs/SPEC_V2.md &&
         grep -q 'never because the issue merely closed' docs/SPEC_V2.md &&
         grep -q 'scenario-attest`, `lean-model`, `web`, `acceptance`, `release' docs/plans/03-DELIVERY.md &&
         grep -q 'acceptance_producer.py' docs/plans/03-DELIVERY.md &&
         grep -q 'A produced/live scenario is ready only with an open' docs/plans/07-BDD-DELIVERY.md; then
        ok "PROD.6 the standard names the allow-list and closing gate and the panel renders producer, sha and age"
      else
        bad "PROD.6 the standard does not name the allow-list and the closing gate"
      fi
    else
      bad "PROD.6 the studio panel does not render the produced row's producer, sha and age"
    fi
  else
    bad "PROD.6 readiness_detail does not carry the produced row's producer metadata"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "produced_route: FAILED" >&2
  exit 1
fi
[ -n "$only" ] || echo "produced_route: all fixtures passed"
exit 0
