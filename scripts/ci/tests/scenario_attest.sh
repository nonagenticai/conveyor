#!/usr/bin/env bash
# Fixture matrix for the scenario attestation (#2472): a DoD row is proven by an executed test at
# the head SHA, never by prose. A passed node attests; a skipped, failed or absent node is refused
# with `unit_scenario_unverified`; a produced `unit-verification/v1` row attests the lean/live
# kinds; and the workflow shape cannot deadlock the merge queue.
# No network, no compile: the JUnit files are fixtures.
#
# @verify=DORGATE.5 an absent, skipped or failed node is refused; a passed one is attested
# @verify=DORGATE.6 the attestation job is a need of `checks` and skipped on the queue
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

issue="$tmp/issue.md"
cat >"$issue" <<'EOF'
## Parts and acceptance criteria

### P1 — the attested part

@verify=SA.1
Scenario: a passing test
  Given a node that passed
  When the attestation runs
  Then it attests

Verify: `crates/x/tests/a.rs::test_passes`

@verify=SA.2
Scenario: a skipped test
  Given a node that was skipped
  When the attestation runs
  Then it refuses

Verify: `crates/x/tests/a.rs::test_skipped`

@verify=SA.3
Scenario: an absent test
  Given no node
  When the attestation runs
  Then it refuses

Verify: `crates/x/tests/a.rs::test_absent`
EOF

junit="$tmp/junit.xml"
cat >"$junit" <<'EOF'
<testsuites><testsuite name="x">
<testcase classname="x::a" name="test_passes"/>
<testcase classname="x::a" name="test_skipped"><skipped/></testcase>
<testcase classname="x::a" name="test_failed"><failure/></testcase>
</testsuite></testsuites>
EOF

pr="$tmp/pr.md"
cat >"$pr" <<'EOF'
Closes #1

## Definition of done
| Scenario | Evidence | Verify |
|---|---|---|
| SA.1 | passed | `true` |
EOF

rc=0
out=$(python3 scripts/ci/scenario_attest.py --issue-body "$issue" --pr-body "$pr" \
  --head-sha abc1234 --junit "$junit" --json 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"unit_scenario_unverified"*SA.2* ]] && [[ "$out" == *"unit_scenario_unverified"*SA.3* ]]; then
  ok "DORGATE.5a a skipped and an absent node are refused, the passed one attested"
else
  bad "DORGATE.5a expected exit 1 naming SA.2 and SA.3, got exit $rc: $out"
fi
if [[ "$out" == *'"passed": 1'* ]]; then
  ok "DORGATE.5b the record counts exactly one attested scenario"
else
  bad "DORGATE.5b the record does not count one attested scenario: $out"
fi

# A produced result attests a lean/live row by id, and cannot overrule a skipped test or attest
# the absent one.
issue_live="$tmp/issue-live.md"
cat "$issue" >"$issue_live"
cat >>"$issue_live" <<'EOF'

@verify=SA.4
Scenario: a live outcome
  Given a live receipt
  When the attestation runs
  Then a produced record at the head attests it

Verify: `live: service_endpoint.test`
EOF
produced="$tmp/produced.json"
cat >"$produced" <<'EOF'
{"schema":"unit-verification/v1","head_sha":"abc1234","producer":"lean-model","scenarios":[{"id":"SA.2","kind":"lean","passed":true,"detail":"a produced row for a skipped test"},{"id":"SA.4","kind":"live","passed":true,"detail":"the proof built"}]}
EOF
rc=0
out=$(python3 scripts/ci/scenario_attest.py --issue-body "$issue_live" --head-sha abc1234 \
  --junit "$junit" --result "$produced" --json 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && python3 - "$out" <<'PY'
import json
import sys

record = json.loads(sys.argv[1])
rows = {row["id"]: row for row in record["scenarios"]}
assert rows["SA.2"]["passed"] is False, rows["SA.2"]
assert rows["SA.4"]["passed"] is True, rows["SA.4"]
assert record["passed"] == 2, record
PY
then
  ok "DORGATE.5c a produced result attests its live id and cannot overrule a skipped test or attest the absent one"
else
  bad "DORGATE.5c produced-result case: exit $rc: $out"
fi

cat >"$issue" <<'EOF'
## Parts and acceptance criteria

### P1 — one

@verify=SA.1
Scenario: a passing test
  Given a node that passed
  When the attestation runs
  Then it attests

Verify: `crates/x/tests/a.rs::test_passes`
EOF
if out=$(python3 scripts/ci/scenario_attest.py --issue-body "$issue" --head-sha abc1234 \
  --junit "$junit" 2>&1); then
  ok "DORGATE.5d an all-passed corpus exits 0"
else
  bad "DORGATE.5d an all-passed corpus was refused: $out"
fi

# DORGATE.5e — a Playwright JUnit case attests a `test:web` scenario only when its spec and
# `@verify` token match; another spec's case cannot attest it.
cat >"$issue" <<'EOF'
## Parts and acceptance criteria

### P1 — touch

@verify=WEB.1
Scenario: the touch tap opens the map
  Given a touch viewport
  When the test runs
  Then it attests

Verify: `crates/walk-game/e2e/touch.spec.ts::WEB.1`
EOF
cat >"$tmp/junit-web.xml" <<'EOF'
<testsuites><testsuite name="touch.spec.ts">
<testcase classname="touch.spec.ts" name="narrow touch play › @verify=WEB.1 tap opens the map"/>
</testsuite></testsuites>
EOF
if out=$(python3 scripts/ci/scenario_attest.py --issue-body "$issue" --head-sha abc1234 \
  --junit "$tmp/junit-web.xml" 2>&1); then
  ok "DORGATE.5e a tagged Playwright JUnit case attests test:web"
else
  bad "DORGATE.5e a passing Playwright JUnit case was refused: $out"
fi
cat >"$tmp/junit-web-other.xml" <<'EOF'
<testsuites><testsuite name="other.spec.ts">
<testcase classname="other.spec.ts" name="@verify=WEB.1 another spec"/>
</testsuite></testsuites>
EOF
rc=0
out=$(python3 scripts/ci/scenario_attest.py --issue-body "$issue" --head-sha abc1234 \
  --junit "$tmp/junit-web-other.xml" 2>&1) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"WEB.1"* ]] && [[ "$out" == *"absent"* ]]; then
  ok "DORGATE.5f a web case from another spec is refused"
else
  bad "DORGATE.5f expected exit 1 naming WEB.1 as absent, got exit $rc: $out"
fi

# DORGATE.6 — the workflow shape: a need of `checks`, skipped on the merge queue, and the
# aggregate tolerates that skip. Without all three the queue deadlocks (#2344).
python3 - .github/workflows/ci-public.yml <<'PY' && ok "DORGATE.6 the attestation cannot deadlock the queue" || bad "DORGATE.6 the workflow shape is wrong"
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
checks = re.search(r"(?ms)^  checks:\n(.*?)(?=^  \S)", text)
if checks is None:
    sys.exit("no checks job")
block = checks.group(1)
need = re.search(r"needs: \[(.*?)\]", block)
if need is None or "scenario-attest" not in need.group(1):
    sys.exit("scenario-attest is not a need of checks")
if "SCENARIO_RESULT" not in block:
    sys.exit("checks does not read the scenario result")
job = re.search(r"(?ms)^  scenario-attest:\n(.*?)(?=^  \S)", text)
if job is None:
    sys.exit("no scenario-attest job")
if "github.event_name == 'pull_request'" not in job.group(1):
    sys.exit("scenario-attest does not exclude the merge queue")
# #2548: `checks-shard` runs past a skipped `design-pack` via `always()`, but a job without a
# status function inherits GitHub's implicit `success()`, which skipped scenario-attest whenever
# an ancestor need was skipped (run 49275520252: all shards success, design-pack skipped,
# scenario-attest skipped, `checks` red on every PR). Require `always()` and explicit need results.
if "always()" not in job.group(1) or "needs.checks-shard.result == 'success'" not in job.group(1):
    sys.exit("scenario-attest relies on GitHub's implicit success() past a skipped ancestor need")
if "scenario-attest finished" not in block or "expected skipped" not in block:
    sys.exit("checks does not tolerate the merge-queue skip")
PY

if [ "$fail" -ne 0 ]; then
  echo "scenario_attest: FAILED"
  exit 1
fi
echo "scenario_attest: all fixtures passed"
