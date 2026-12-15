#!/usr/bin/env bash
# Fixture matrix for the produced-acceptance proof tier (conveyor#2539).
#
# @verify=PROD.1 a produced scenario without its acceptance gate is refused at claim, with no route gap
# @verify=PROD.2 a produced scenario with an open acceptance gate is ready
# @verify=PROD.3 a web scenario is proven by the web JUnit at the head; its absence defers it
# @verify=PROD.4 the attestation writes and uploads its own unit-verification/v1 record at the head
# @verify=PROD.5 the acceptance gate closes the deferred row and names a stale deferral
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
    out=$(python3 scripts/ci/board.py --contract-body "$tmp/no-gate.md" 2>&1) || rc=$?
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
PY
  then
    ok "PROD.2 a produced scenario with an open acceptance gate is ready; a closed one is named"
  else
    bad "PROD.2 the produced gate rule is wrong"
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
  cat >"$tmp/web-junit.xml" <<'EOF'
<testsuites><testsuite name="a.spec.ts">
<testcase classname="a.spec.ts" name="@verify=WEB.1 the screen proves itself"/>
</testsuite></testsuites>
EOF
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/web-issue.md" \
    --head-sha abc1234 --web-junit "$tmp/web-junit.xml" --web-head-sha abc1234 --json 2>&1) || rc=$?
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
    ok "PROD.3a a passing web JUnit at the head proves the test:web scenario"
  else
    bad "PROD.3a the web JUnit did not attest the scenario: exit $rc: $out"
  fi
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/web-issue.md" \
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
    ok "PROD.3b no web JUnit for the head defers the row, never passes it"
  else
    bad "PROD.3b the absent web run did not defer the row: exit $rc: $out"
  fi
  rc=0
  out=$(python3 scripts/ci/scenario_attest.py --issue-body "$tmp/web-issue.md" \
    --head-sha abc1234 --web-junit "$tmp/web-junit.xml" --web-head-sha deadbee --json 2>&1) || rc=$?
  if [ "$rc" -eq 0 ] && [[ "$out" == *'"deferred": 1'* ]] && [[ "$out" == *'"passed": 0'* ]]; then
    ok "PROD.3c a web JUnit from another head defers the row"
  else
    bad "PROD.3c a web JUnit from another head was used: exit $rc: $out"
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
import sys

sys.path.insert(0, "scripts/ci")
import acceptance_producer as producer

body = "\n".join(
    [
        "## Parts and acceptance criteria",
        "### P1 — one",
        "@verify=LIVE.1",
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
records = producer.produce(units, "S123456", lambda number: "closed")
assert records and records[0]["producer"] == "acceptance", records
assert records[0]["head_sha"] == "S123456", records
row = records[0]["scenarios"][0]
assert row["kind"] == "acceptance" and row["passed"] is True, row
assert producer.stale_deferrals(units, records, lambda number: "closed") == []
open_records = producer.produce(units, "S123456", lambda number: "open")
stale = producer.stale_deferrals(units, open_records, lambda number: "closed")
assert len(stale) == 1 and "#9999" in stale[0] and "LIVE.1" in stale[0], stale
PY
  then
    ok "PROD.5a the acceptance producer writes the acceptance row at the head and names a stale deferral"
  else
    bad "PROD.5a the acceptance producer did not close the deferred row"
  fi
  if grep -q 'acceptance_producer.py' .github/workflows/acceptance.yml &&
     grep -q 'acceptance-records-' .github/workflows/acceptance.yml &&
     python3 scripts/ci/acceptance_producer.py --self-test >/dev/null; then
    ok "PROD.5b the acceptance workflow runs the producer and uploads its record"
  else
    bad "PROD.5b the acceptance workflow does not wire the producer"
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
