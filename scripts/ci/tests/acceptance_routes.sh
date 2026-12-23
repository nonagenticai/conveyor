#!/usr/bin/env bash
# Fixture matrix for the acceptance routes (#2512): a scenario's `Verify:` names a repository
# artifact the pipeline executes at the head, or it is refused where the author can still fix it.
# No network, no compile: every fixture is a temporary body, JUnit file or record.
#
# @verify=AROUTE.1 every declared command style maps to a route or a named refusal
# @verify=AROUTE.2 a duplicate @verify id is a gap
# @verify=AROUTE.3 the claim refuses an unprovable acceptance and admits a routable one
# @verify=AROUTE.4 the repair report states each scenario's route
# @verify=AROUTE.5 a harness that prints ok and exits non-zero fails
# @verify=AROUTE.6 a repository script is executed and a non-repository path is refused
# @verify=AROUTE.7 a produced record needs the head and an allow-listed producer
# @verify=AROUTE.8 a cargo test target and filter resolve to the JUnit node
# @verify=AROUTE.9 the PR cannot rewrite the accepted command
# @verify=AROUTE.10 the attestation job carries the execution flags
# @verify=AROUTE.11 the standard names the routes and the refusal code
# @verify=AROUTE.12 the unit panel renders the route and the proof state
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"; rm -f scripts/ci/tests/_aroute_tmp_fail.sh' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  # Would this scenario run under the attestation's per-id invocation? `AROUTE.1` matches its
  # lettered sub-cases, never `AROUTE.10`.
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  case "$1" in
    "$only"[a-z]) return 0 ;;
  esac
  return 1
}

py() { python3 -I - "$@"; }

# One contract-complete body, with VERIFY_CMD substituted. Shared by AROUTE.3/4.
body_with() {
  local target="$1" command="$2"
  python3 - "$target" "$command" <<'PY'
import sys

target, command = sys.argv[1], sys.argv[2]
body = f"""## Goal
The gate refuses an unprovable acceptance.

## Plan / audit source
- `docs/plans/03-DELIVERY.md` § Issue content contract.

## Programme

| Field | Value |
|---|---|
| Tranche | 1 |
| Brief | `docs/plans/03-DELIVERY.md` |
| ADM phase/plateau | G (implementation), no architecture change |
| Benefits | enabling — the route gate closes the measured gap |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Contract | `docs/plans/03-DELIVERY.md` | main@abc1234 |

## Baseline
- Code: `main@abc1234`, measured 2026-12-13.

## User story

As a conveyor maintainer, I want an unprovable acceptance refused, so that no unit starts on a
promise it cannot honour.

## Parts and acceptance criteria

### P1 — one part

@verify=FIX.1
Scenario: the acceptance can be executed
  Given a declared acceptance
  When the claim is checked
  Then the acceptance routes to a proof the pipeline runs

Verify: `{command}`

## Dependencies

| Relation | Target | Source | State |
|---|---|---|---|
| related | #1 | this unit | open |

## Definition of ready

- [ ] **Independent** — no `blocked-by`; one file.
- [ ] **Negotiable** — outcome fixed; the shape is settled at delivery.
- [ ] **Valuable** — the route rule closes the measured unprovable acceptances.
- [ ] **Estimable** — `main@abc1234`, one file named.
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

# ---------------------------------------------------------------- AROUTE.1
if runs AROUTE.1; then
  if py <<'PY'
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract as contract

cases = {
    "crates/x/tests/a.rs::t": "test:rust",
    "apps/web/e2e/a.spec.ts::t": "test:web",
    "cargo test -p x --test usage_ledger a_tool": "test:rust",
    "cargo-guard.py test -p x --test usage_ledger": "test:rust",
    "bash scripts/ci/tests/dor_gates.sh DORGATE.1": "harness",
    "python3 -I scripts/ci/verify-claims.py --check": "script",
    "node docs/design/scripts/check-v2.cjs": "script",
    "bash scripts/ci/gate-affected.sh": "script",
    "live: service_endpoint.test": "produced",
}
for command, expected in cases.items():
    route, detail = contract.verify_route(command)
    assert route == expected, (command, route, detail)
refused = [
    "",
    "python3 -c 'print(1)'",
    "test \"$(grep -c x y)\" -ge 2",
    "grep -q needle docs/x.md",
    "curl -X POST https://example.test/api",
    "/tmp/probe.sh",
    # A crate-wide `cargo test` names no target, so no executed node can prove the scenario (the
    # attestation cannot bind it): the DoR must refuse it, not defer the failure to the merge.
    "cargo test -p conveyor-actions",
    "cargo-guard.py test -p conveyor-actions",
]
for command in refused:
    route, detail = contract.verify_route(command)
    assert route == "refused", (command, route)
    assert (
        "scripts/ci/tests" in detail
        or "no `Verify:` command" in detail
        or "path::test" in detail
    ), (command, detail)
PY
  then
    ok "AROUTE.1a every declared style routes, inline shell and prose are refused"
  else
    bad "AROUTE.1a the classifier's route table is wrong"
  fi
  if py <<'PY'
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract as contract

route, detail = contract.verify_route("python3 -c 'print(1)'")
assert "move the acceptance into a `scripts/ci/tests/*.sh` harness" in detail, detail
PY
  then
    ok "AROUTE.1b a refusal names the move into a repository harness"
  else
    bad "AROUTE.1b the refusal does not name its repair"
  fi
  # The template's own shape: every tag above the part's scenarios, every `Verify:` line after
  # the block. Both commands must bind to their own id — the pre-#2512 rule bound both to the
  # last tag and left the first scenario unprovable (measured 2026-12-13).
  if py <<'PY'
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract as contract

body = "\n".join(
    [
        "## Parts and acceptance criteria",
        "### P1 — two scenarios",
        "@verify=TPL.1",
        "Scenario: one",
        "  Given a",
        "  When b",
        "  Then c",
        "@verify=TPL.2",
        "Scenario: two",
        "  Given a",
        "  When b",
        "  Then c",
        "Verify: `bash scripts/ci/tests/dor_gates.sh TPL.1`",
        "Verify: `bash scripts/ci/tests/dor_gates.sh TPL.2`",
    ]
)
commands = contract.scenario_verify_commands(body)
assert commands == {
    "TPL.1": "bash scripts/ci/tests/dor_gates.sh TPL.1",
    "TPL.2": "bash scripts/ci/tests/dor_gates.sh TPL.2",
}, commands
assert contract.acceptance_gaps(body) == [], contract.acceptance_gaps(body)
swapped = body.replace(
    "Verify: `bash scripts/ci/tests/dor_gates.sh TPL.1`\n"
    "Verify: `bash scripts/ci/tests/dor_gates.sh TPL.2`",
    "Verify: `bash scripts/ci/tests/dor_gates.sh TPL.2`\n"
    "Verify: `bash scripts/ci/tests/dor_gates.sh TPL.1`",
)
assert contract.scenario_verify_commands(swapped) == {
    "TPL.1": "bash scripts/ci/tests/dor_gates.sh TPL.1",
    "TPL.2": "bash scripts/ci/tests/dor_gates.sh TPL.2",
}, contract.scenario_verify_commands(swapped)
# A `Verify:` line whose command embeds the id (`path::@verify=ID`, the shape #2381 uses) is a
# command, not a second tag: the line must bind, not be swallowed.
embedded = "\n".join(
    [
        "## Parts and acceptance criteria",
        "### P1 — embedded id",
        "@verify=E.1",
        "Scenario: one",
        "  Given a",
        "  When b",
        "  Then c",
        "Verify: `crates/x/e2e/y.spec.ts::@verify=E.1` (to create) — E.1",
        "@verify=E.2",
        "Scenario: two",
        "  Given a",
        "  When b",
        "  Then c",
        "Verify: `crates/x/e2e/y.spec.ts::@verify=E.2` (to create) — E.2",
        "Tests carrying `@verify=E.1` stay green.",
    ]
)
assert contract.scenario_verify_commands(embedded) == {
    "E.1": "crates/x/e2e/y.spec.ts::@verify=E.1",
    "E.2": "crates/x/e2e/y.spec.ts::@verify=E.2",
}, contract.scenario_verify_commands(embedded)
assert contract.scenario_verify_ids(embedded) == ["E.1", "E.2"], contract.scenario_verify_ids(embedded)
assert contract.duplicate_verify_ids(embedded) == [], contract.duplicate_verify_ids(embedded)
PY
  then
    ok "AROUTE.1c the template's tag-then-Verify shape binds each command to its own id"
  else
    bad "AROUTE.1c a two-scenario part misbinds its Verify lines"
  fi
fi

# ---------------------------------------------------------------- AROUTE.2
if runs AROUTE.2; then
  if py <<'PY'
import sys

sys.path.insert(0, "scripts/ci")
import issue_contract as contract

body = "\n".join(
    [
        "## Parts and acceptance criteria",
        "### P1 — one",
        "@verify=DUP.1",
        "Scenario: one",
        "  Given a",
        "  When b",
        "  Then c",
        "Verify: `bash scripts/ci/tests/dor_gates.sh DUP.1`",
        "@verify=DUP.1",
        "Scenario: two",
        "  Given a",
        "  When b",
        "  Then c",
        "Verify: `bash scripts/ci/tests/dor_gates.sh DUP.1`",
    ]
)
assert contract.duplicate_verify_ids(body) == ["DUP.1"], contract.duplicate_verify_ids(body)
gaps = contract.acceptance_gaps(body)
assert any("DUP.1" in gap and "shared" in gap for gap in gaps), gaps
clean = body.replace("@verify=DUP.1\nScenario: two", "@verify=DUP.2\nScenario: two")
assert contract.duplicate_verify_ids(clean) == [], contract.duplicate_verify_ids(clean)
PY
  then
    ok "AROUTE.2a a shared id is named as a gap and a distinct one is not"
  else
    bad "AROUTE.2a duplicate ids are still silently collapsed"
  fi
fi

# ---------------------------------------------------------------- AROUTE.3
if runs AROUTE.3; then
  body_with "$tmp/inline.md" "python3 -c 'print(1)'"
  rc=0
  out=$(python3 scripts/ci/board.py --contract-body "$tmp/inline.md" --tranche-table scripts/ci/tests/fixtures/tranches.json 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && [[ "$out" == *"no provable acceptance"* ]] && [[ "$out" == *"scripts/ci/tests"* ]]; then
    ok "AROUTE.3a the claim check refuses an inline acceptance and names the move"
  else
    bad "AROUTE.3a expected a route refusal, got exit $rc: $out"
  fi
  body_with "$tmp/routed.md" "bash scripts/ci/tests/dor_gates.sh FIX.1"
  rc=0
  out=$(python3 scripts/ci/board.py --contract-body "$tmp/routed.md" --tranche-table scripts/ci/tests/fixtures/tranches.json 2>&1) || rc=$?
  if [ "$rc" -eq 0 ]; then
    ok "AROUTE.3b the same unit with a harness acceptance is admitted"
  else
    bad "AROUTE.3b a routable acceptance was refused: exit $rc: $out"
  fi
fi

# ---------------------------------------------------------------- AROUTE.4
if runs AROUTE.4; then
  body_with "$tmp/mixed.md" "python3 -I scripts/ci/tests/route_probe.py --fixture"
  if py "$tmp/mixed.md" <<'PY'
import sys

sys.path.insert(0, "scripts/ci")
import ready_repair

report = ready_repair.repair_report(open(sys.argv[1], encoding="utf-8").read())
routes = report["derived"].get("Proof routes", "")
assert "FIX.1 → script" in routes, report["derived"]
PY
  then
    ok "AROUTE.4a the repair report states each scenario's route"
  else
    bad "AROUTE.4a the repair report does not carry the route"
  fi
  body_with "$tmp/bad.md" "python3 -c 'print(1)'"
  if py "$tmp/bad.md" <<'PY'
import sys

sys.path.insert(0, "scripts/ci")
import ready_repair

report = ready_repair.repair_report(open(sys.argv[1], encoding="utf-8").read())
assert any("no provable acceptance" in item for item in report["human"]), report["human"]
assert "refused" in report["derived"].get("Proof routes", ""), report["derived"]
PY
  then
    ok "AROUTE.4b a refused route is named with its repair in the report"
  else
    bad "AROUTE.4b the refused route is not reported"
  fi
fi

# ---------------------------------------------------------------- AROUTE.5
if runs AROUTE.5; then
  cat >scripts/ci/tests/_aroute_tmp_fail.sh <<'EOF'
#!/usr/bin/env bash
echo "ok: AR.1 a case that passed"
exit 1
EOF
  cat >"$tmp/harness-issue.md" <<'EOF'
## Parts and acceptance criteria
### P1 — one
@verify=AR.1
Scenario: the harness passes
  Given a harness
  When it is executed
  Then its exit code is the verdict
Verify: `bash scripts/ci/tests/_aroute_tmp_fail.sh AR.1`
EOF
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/harness-issue.md" \
    --head-sha abc1234 --run-exec --json 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && [[ "$out" == *'"passed": false'* ]] && [[ "$out" == *"exited 1"* ]]; then
    ok "AROUTE.5a a harness that fails after an ok line is refused with its exit code"
  else
    bad "AROUTE.5a the harness exit code was ignored: exit $rc: $out"
  fi
fi

# ---------------------------------------------------------------- AROUTE.6
if runs AROUTE.6; then
  cat >"$tmp/script-issue.md" <<'EOF'
## Parts and acceptance criteria
### P1 — one
@verify=AR.2
Scenario: the script passes
  Given a repository script
  When it is executed
  Then exit 0 attests it
Verify: `python3 -I scripts/ci/tests/route_probe.py --fixture`
EOF
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/script-issue.md" \
    --head-sha abc1234 --run-exec --json 2>&1) || rc=$?
  if [ "$rc" -eq 0 ] && [[ "$out" == *'"route": "script"'* ]]; then
    ok "AROUTE.6a a repository script is executed and its exit 0 attests"
  else
    bad "AROUTE.6a the script route did not execute: exit $rc: $out"
  fi
  sed 's#python3 -I scripts/ci/tests/route_probe.py --fixture#bash /tmp/probe.sh#' \
    "$tmp/script-issue.md" >"$tmp/outside.md"
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/outside.md" \
    --head-sha abc1234 --run-exec --json 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && [[ "$out" == *"not a repository artifact"* ]]; then
    ok "AROUTE.6b a non-repository path is refused, never executed"
  else
    bad "AROUTE.6b a path outside the repository was not refused: exit $rc: $out"
  fi
fi

# ---------------------------------------------------------------- AROUTE.7
if runs AROUTE.7; then
  cat >"$tmp/live-issue.md" <<'EOF'
## Parts and acceptance criteria
### P1 — one
@verify=AR.3
Scenario: the live outcome
  Given the deployed service
  When the live probe runs
  Then it answers
Verify: `live: service_endpoint.test`
EOF
  cat >"$tmp/wrong-head.json" <<'EOF'
{"schema":"unit-verification/v1","head_sha":"deadbee","producer":"lean-model",
 "scenarios":[{"id":"AR.3","kind":"live","passed":true,"detail":"the probe answered"}]}
EOF
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/live-issue.md" \
    --head-sha abc1234 --result "$tmp/wrong-head.json" --json 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && [[ "$out" == *"not at the head"* ]]; then
    ok "AROUTE.7a a record produced at another commit is refused"
  else
    bad "AROUTE.7a a stale produced record was accepted: exit $rc: $out"
  fi
  cat >"$tmp/no-producer.json" <<'EOF'
{"schema":"unit-verification/v1","head_sha":"abc1234",
 "scenarios":[{"id":"AR.3","kind":"live","passed":true}]}
EOF
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/live-issue.md" \
    --head-sha abc1234 --result "$tmp/no-producer.json" --json 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && [[ "$out" == *"not allow-listed"* ]]; then
    ok "AROUTE.7b a record with no allow-listed producer is refused"
  else
    bad "AROUTE.7b an unowned produced record was accepted: exit $rc: $out"
  fi
  # A unit that declares its acceptance gate carries the row as deferred, never as a pass.
  cat >"$tmp/deferred-issue.md" <<'EOF'
## Parts and acceptance criteria
### P1 — one
@verify=AR.4
Scenario: the live outcome
  Given the deployed service
  When the live probe runs
  Then it answers
Verify: `live: service_endpoint.test`

## Dependencies
| Relation | Issue | Why | State |
|---|---|---|---|
| acceptance-blocked-by | #18 | the live proof runs after the merge | open |
EOF
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/deferred-issue.md" \
    --head-sha abc1234 --json 2>&1) || rc=$?
  if [ "$rc" -eq 0 ] && [[ "$out" == *'"deferred": 1'* ]] && [[ "$out" == *'"passed": 0'* ]]; then
    ok "AROUTE.7c a declared acceptance gate defers the live row instead of passing it"
  else
    bad "AROUTE.7c the deferred row was not reported: exit $rc: $out"
  fi
fi

# ---------------------------------------------------------------- AROUTE.8
if runs AROUTE.8; then
  cat >"$tmp/cargo-issue.md" <<'EOF'
## Parts and acceptance criteria
### P1 — one
@verify=AR.5
Scenario: the cargo target
  Given a test target in the shard run
  When the attestation reads the JUnit
  Then the node attests it
Verify: `cargo test -p conveyor-actions --test usage_ledger a_tool_call_and_a_turn`
EOF
  cat >"$tmp/junit.xml" <<'EOF'
<testsuites><testsuite name="usage_ledger">
<testcase classname="conveyor_actions::usage_ledger::usage_ledger" name="a_tool_call_and_a_turn_writes_one_usage_row"/>
<testcase classname="conveyor_actions::usage_ledger::usage_ledger" name="another_case"/>
</testsuite></testsuites>
EOF
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/cargo-issue.md" \
    --head-sha abc1234 --junit "$tmp/junit.xml" --json 2>&1) || rc=$?
  if [ "$rc" -eq 0 ] && [[ "$out" == *'"route": "test:rust"'* ]] && [[ "$out" == *'"passed": 1'* ]]; then
    ok "AROUTE.8a a cargo target and filter resolve to their JUnit node"
  else
    bad "AROUTE.8a the cargo target did not resolve: exit $rc: $out"
  fi
  sed 's/a_tool_call_and_a_turn/absent_case/' "$tmp/cargo-issue.md" >"$tmp/cargo-absent.md"
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/cargo-absent.md" \
    --head-sha abc1234 --junit "$tmp/junit.xml" --json 2>&1) || rc=$?
  if [ "$rc" -eq 1 ] && [[ "$out" == *"no \`usage_ledger\` node"* ]]; then
    ok "AROUTE.8b a filter naming an absent node fails"
  else
    bad "AROUTE.8b an absent node was attested: exit $rc: $out"
  fi
fi

# ---------------------------------------------------------------- AROUTE.9
if runs AROUTE.9; then
  cat >"$tmp/pr-issue.md" <<'EOF'
## Parts and acceptance criteria
### P1 — one
@verify=AR.6
Scenario: the accepted command
  Given an issue command
  When the PR restates it
  Then it may not differ
Verify: `bash scripts/ci/tests/acceptance_routes.sh AROUTE.9`
EOF
  cat >"$tmp/pr.md" <<'EOF'
Closes #1

## Definition of done
| Scenario | Evidence | Verify |
|---|---|---|
| AR.6 | passed at abc1234 | `true` |
EOF
  if py "$tmp/pr-issue.md" "$tmp/pr.md" <<'PY'
import sys

sys.path.insert(0, "scripts/ci")
import pr_contract

issue = open(sys.argv[1], encoding="utf-8").read()
swapped = pr_contract.verify_consistency_gaps(issue, open(sys.argv[2], encoding="utf-8").read())
assert len(swapped) == 1, swapped
assert "unit_scenario_rewritten" in swapped[0], swapped
assert "`true`" in swapped[0], swapped
same = pr_contract.verify_consistency_gaps(
    issue,
    "#\n## Definition of done\n| Scenario | Evidence | Verify |\n|---|---|---|\n"
    "| AR.6 | passed | `bash scripts/ci/tests/acceptance_routes.sh AROUTE.9` |\n",
)
assert same == [], same
PY
  then
    ok "AROUTE.9a a swapped Verify is refused and the identical one passes"
  else
    bad "AROUTE.9a the merge gate does not compare the accepted command"
  fi
fi

# ---------------------------------------------------------------- AROUTE.10
if runs AROUTE.10; then
  if grep -q -- '--run-exec' .github/workflows/ci-public.yml &&
     grep -q 'expected skipped' .github/workflows/ci-public.yml; then
    ok "AROUTE.10a the attestation job executes the routes and the queue expects it skipped"
  else
    bad "AROUTE.10a the workflow does not pass --run-exec or lost the queue expectation"
  fi
fi

# ---------------------------------------------------------------- AROUTE.11
if runs AROUTE.11; then
  if grep -q 'unit_scenario_rewritten' docs/plans/03-DELIVERY.md &&
     grep -q 'test:rust' docs/SPEC_V2.md &&
     grep -qi 'route' docs/plans/07-BDD-DELIVERY.md; then
    ok "AROUTE.11a the standard names the routes and unit_scenario_rewritten"
  else
    bad "AROUTE.11a the standard does not state the route rule"
  fi
fi

# ---------------------------------------------------------------- AROUTE.12
if runs AROUTE.12; then
  # The rendered row, not its source: load the panel's renderer with the typed record and assert
  # the route and the proof state it publishes. A grep for the word "route" cannot fail on a panel
  # that renders neither (measured 2026-12-13: it did not).
  if node -e '
global.window = {};
require("./docs/design/v2.js");
const assert = require("node:assert/strict");
const scene = { name: "one", key: "X.1", given: ["g"], when: ["w"], then: ["t"] };
const row = (route, dod) => window.v2ScenarioRow(scene, route, dod);
const routed = row({ id: "X.1", route: "harness" }, { scenario: "X.1", evidenced: true });
assert.match(routed, /data-route="harness"/);
assert.match(routed, /data-proof="evidenced"/);
assert.match(routed, /route<\/span> harness/);
const refused = row({ id: "X.1", route: "refused", reason: "inline code" }, { scenario: "X.1", evidenced: false });
assert.match(refused, /data-proof="unprovable"/);
assert.match(refused, /inline code/);
const open = row({ id: "X.1", route: "test:rust" }, { scenario: "X.1", evidenced: false });
assert.match(open, /data-proof="open"/);
assert.doesNotMatch(open, /evidenced/);
' && grep -q 'window.v2ScenarioRow' docs/design/v2.js &&
     grep -q 'readiness_detail' scripts/fetch-issues.sh; then
    ok "AROUTE.12a the unit panel renders the route and the proof state"
  else
    bad "AROUTE.12a the panel does not render the route and the proof state"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "acceptance_routes: FAILED" >&2
  exit 1
fi
[ -n "$only" ] || echo "acceptance_routes: all fixtures passed"
exit 0
