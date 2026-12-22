#!/usr/bin/env bash
# evidence_honesty.sh — evidence and harness honesty in both directions (session 5 closure).
#
# @verify=HONEST.1 a source-seam harness cannot prove a UI scenario (refused even with
#   --run-exec); an executed web JUnit case carrying the tag at the head still proves it; and a
#   legitimate offline-behavioural harness gate still attests a plain scenario.
# @verify=HONEST.2 a receipt-read harness cannot prove a live scenario; a produced
#   unit-verification record at the head still attests it; and a receipt-read harness may still
#   prove a plain (non-UI, non-live) record scenario.
# @verify=HONEST.3 a GATED receipt fails the closure live-receipts harness and an exercised
#   receipt passes it (both directions on a throwaway fixture tree).
# @verify=HONEST.4 the ignored-test gate reports the current 41 occurrences in 14 files with
#   owners and explicit proof_bridge_witnesses.rs/search_eval.rs, fails a new unreferenced
#   ignore, and passes a referenced ignore.
# @verify=HONEST.5 the no-fixture detector refuses a lowercase fixture const, a static dataset
#   and a json! row literal, while a live-style screen with a query json! passes.
#
# Offline and static: no network, no database, no Docker, no compile; every fixture is a temp
# file removed on exit.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

want="${1:-all}"
case "$want" in
  all|HONEST.1|HONEST.2|HONEST.3|HONEST.4|HONEST.5) ;;
  *)
    echo "usage: evidence_honesty.sh [HONEST.1|HONEST.2|HONEST.3|HONEST.4|HONEST.5]" >&2
    exit 2
    ;;
esac

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
runs() { [ "$want" = "all" ] || [ "$want" = "$1" ]; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/evidence-honesty.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

if runs HONEST.1; then
  issue="$TMP/h1-ui.md"
  cat > "$issue" <<'EOF'
## Parts and acceptance criteria

### P1 — repository connect

@verify=DEVUIP1.1
Scenario: connecting and linking a repository from the app
  Given a signed-in tenant
  When the user submits the connect form
  Then the repository is linked

Verify: `bash scripts/ci/tests/t18_development_surfaces.sh DEVUIP1.1`
EOF
  out="$(python3 -I scripts/ci/scenario_attest.py --issue-body "$issue" \
    --head-sha abc1234 --run-exec --json 2>&1)"
  rc=$?
  printf '%s\n' "$out" > "$TMP/h1-refused.json"
  refused_ok=0
  if [ "$rc" -eq 1 ] && python3 -I - "$TMP/h1-refused.json" <<'PY'
import json
import sys

row = json.load(open(sys.argv[1], encoding="utf-8"))["scenarios"][0]
assert row["harness_kind"] == "source-seam", row
assert row["scenario_kind"] == "ui", row
assert row["passed"] is False, row
assert "cannot alone prove" in row["detail"], row
PY
  then
    refused_ok=1
  fi
  cat > "$TMP/h1-web.xml" <<'EOF'
<testsuites><testsuite name="repositories.spec.ts">
<testcase classname="e2e/repositories.spec.ts" name="connecting and linking a repository from the app @verify=DEVUIP1.1"/>
</testsuite></testsuites>
EOF
  out="$(python3 -I scripts/ci/scenario_attest.py --issue-body "$issue" \
    --head-sha abc1234 --web-junit "$TMP/h1-web.xml" --json 2>&1)"
  rc=$?
  printf '%s\n' "$out" > "$TMP/h1-executed.json"
  executed_ok=0
  if [ "$rc" -eq 0 ] && python3 -I - "$TMP/h1-executed.json" <<'PY'
import json
import sys

row = json.load(open(sys.argv[1], encoding="utf-8"))["scenarios"][0]
assert row["passed"] is True, row
assert "executed web JUnit" in row["detail"], row
PY
  then
    executed_ok=1
  fi
  beh="$TMP/h1-behavioural.md"
  cat > "$beh" <<'EOF'
## Parts and acceptance criteria

### P1 — fixture gate

@verify=DORGATE.5
Scenario: an offline behavioural gate
  Given a fixture matrix
  When attested
  Then it passes

Verify: `bash scripts/ci/tests/scenario_attest.sh`
EOF
  out="$(python3 -I scripts/ci/scenario_attest.py --issue-body "$beh" \
    --head-sha abc1234 --run-exec --json 2>&1)"
  rc=$?
  printf '%s\n' "$out" > "$TMP/h1-behavioural.json"
  behavioural_ok=0
  if [ "$rc" -eq 0 ] && python3 -I - "$TMP/h1-behavioural.json" <<'PY'
import json
import sys

row = json.load(open(sys.argv[1], encoding="utf-8"))["scenarios"][0]
assert row["harness_kind"] == "offline-behavioural", row
assert row["passed"] is True, row
PY
  then
    behavioural_ok=1
  fi
  if [ "$refused_ok" -eq 1 ] && [ "$executed_ok" -eq 1 ] && [ "$behavioural_ok" -eq 1 ]; then
    ok "HONEST.1 a source-seam harness is refused for a UI scenario even with --run-exec; an executed web JUnit case proves it; an offline-behavioural gate still attests a plain scenario"
  else
    bad "HONEST.1 refused=$refused_ok executed=$executed_ok behavioural=$behavioural_ok: $(printf '%s' "$out" | tail -2)"
  fi
fi

if runs HONEST.2; then
  issue="$TMP/h2-live.md"
  cat > "$issue" <<'EOF'
## Parts and acceptance criteria

### P1 — programme acceptance

@verify=REL.5
Scenario: S07 acceptance runs and is recorded
  Given a clean environment
  When programme acceptance runs
  Then its receipt records the run

Verify: `bash scripts/ci/tests/test_closure_live_receipts.sh REL.5`
EOF
  out="$(python3 -I scripts/ci/scenario_attest.py --issue-body "$issue" \
    --head-sha abc1234 --run-exec --json 2>&1)"
  rc=$?
  printf '%s\n' "$out" > "$TMP/h2-refused.json"
  refused_ok=0
  if [ "$rc" -eq 1 ] && python3 -I - "$TMP/h2-refused.json" <<'PY'
import json
import sys

row = json.load(open(sys.argv[1], encoding="utf-8"))["scenarios"][0]
assert row["harness_kind"] == "receipt-read", row
assert row["scenario_kind"] == "live", row
assert row["passed"] is False, row
assert "cannot alone prove" in row["detail"], row
PY
  then
    refused_ok=1
  fi
  cat > "$TMP/h2-produced.json" <<'JSON'
{"schema":"unit-verification/v1","head_sha":"abc1234","producer":"acceptance","scenarios":[{"id":"REL.5","kind":"live","passed":true,"detail":"the acceptance gate ran"}]}
JSON
  out="$(python3 -I scripts/ci/scenario_attest.py --issue-body "$issue" \
    --head-sha abc1234 --result "$TMP/h2-produced.json" --json 2>&1)"
  rc=$?
  printf '%s\n' "$out" > "$TMP/h2-produced-out.json"
  produced_ok=0
  if [ "$rc" -eq 0 ] && python3 -I - "$TMP/h2-produced-out.json" <<'PY'
import json
import sys

row = json.load(open(sys.argv[1], encoding="utf-8"))["scenarios"][0]
assert row["passed"] is True, row
PY
  then
    produced_ok=1
  fi
  plain="$TMP/h2-plain.md"
  cat > "$plain" <<'EOF'
## Parts and acceptance criteria

### P1 — recorded reconciliation

@verify=T20REC.1
Scenario: the record reconciles
  Given the committed record
  When the harness reads it
  Then the reconciliation holds

Verify: `bash scripts/ci/tests/t20_record_reconcile.sh T20REC.1`
EOF
  out="$(python3 -I scripts/ci/scenario_attest.py --issue-body "$plain" \
    --head-sha abc1234 --json 2>&1)"
  rc=$?
  printf '%s\n' "$out" > "$TMP/h2-plain-out.json"
  plain_ok=0
  if [ "$rc" -eq 1 ] && python3 -I - "$TMP/h2-plain-out.json" <<'PY'
import json
import sys

row = json.load(open(sys.argv[1], encoding="utf-8"))["scenarios"][0]
assert row["harness_kind"] == "receipt-read", row
assert row["scenario_kind"] == "plain", row
assert "cannot alone prove" not in row["detail"], row
PY
  then
    plain_ok=1
  fi
  if [ "$refused_ok" -eq 1 ] && [ "$produced_ok" -eq 1 ] && [ "$plain_ok" -eq 1 ]; then
    ok "HONEST.2 a receipt-read harness is refused for a live scenario; a produced record at the head proves it; a plain record scenario is not refused"
  else
    bad "HONEST.2 refused=$refused_ok produced=$produced_ok plain=$plain_ok: $(printf '%s' "$out" | tail -2)"
  fi
fi

if runs HONEST.3; then
  base="$TMP/h3-pass"
  mkdir -p "$base/scripts/ci/tests" "$base/docs/evidence/receipts/2237"
  cp scripts/ci/tests/test_closure_live_receipts.sh "$base/scripts/ci/tests/"
  cp scripts/ci/receipt_status.py "$base/scripts/ci/"
  cat > "$base/scripts/release-receipt.py" <<'PY'
print("release receipt fixture: ok")
PY
  printf '{"schema":"v4-release-receipt/v1"}\n' > "$base/docs/evidence/v4-release-receipt.json"
  printf '{"result":"passed"}\n' > "$base/docs/evidence/rel3-model-leg.json"
  printf '{"result":"passed"}\n' > "$base/docs/evidence/rel3-router-laya-leg.json"
  printf 'minutes: 3\n' > "$base/docs/evidence/S14-rollback-2026-11-27.md"
  cat > "$base/docs/evidence/receipts/2237/S21-live-legs.md" <<'MD'
# S21 fixture receipt
Measured 2026-12-15 — 2 passed; 0 failed
Recorded laya response: answers.accept.score 0.8159 MEASURED
MD
  cat > "$base/docs/evidence/receipts/2237/RESL.md" <<'MD'
# RESL fixture receipt
- t19_live_gate_web — MEASURED (superseded read-back)
- homepage — NOT OWED
- S07 — PASS on every snapshot check
- andon 01a277f9-1b6a-7260-8cce-def0592d8cc5 — MEASURED
- PASS — contexts, probes all proved
- RESL.6 — MEASURED: T12 prerequisites recorded
- lifecycle mitigated — MEASURED
- postmortem 01a27804-5490-738e-8cc9-889f63f47609 — MEASURED
- REL.5 — MEASURED: programme acceptance recorded
- REL.6 — MEASURED: S09 acceptance recorded
- REL.7 — MEASURED: ops live proof recorded
- UI.16 — MEASURED: load receipt recorded
- STRATA.1 — MEASURED: pinned version passed
- STRATA.2 — MEASURED: two cards passed
- STRATA.5 — MEASURED: ingest passed
- STRATA.6 — MEASURED: deployed registry passed
MD

  write_registry() { # tree state
    mkdir -p "$1/docs/design/data"
    printf '{"schema":"issue-registry/v1","issues":[{"number":2094,"state":"%s"}]}\n' "$2" \
      > "$1/docs/design/data/issues.json"
  }
  write_unknown_registry() { # tree — #2094 absent from the offline registry
    mkdir -p "$1/docs/design/data"
    printf '{"schema":"issue-registry/v1","issues":[]}\n' \
      > "$1/docs/design/data/issues.json"
  }
  write_waivers() { # tree — the five GATED ids waived to #2094
    cat > "$1/docs/evidence/gated-receipt-waivers.json" <<'JSON'
{
  "schema": "gated-receipt-waivers/v1",
  "waivers": [
    {"id": "RESL.6", "issue": 2094},
    {"id": "REL.5", "issue": 2094},
    {"id": "REL.6", "issue": 2094},
    {"id": "REL.7", "issue": 2094},
    {"id": "UI.16", "issue": 2094}
  ]
}
JSON
  }
  write_gated_resl() { # tree
    cat > "$1/docs/evidence/receipts/2237/RESL.md" <<'MD'
# RESL fixture receipt
- t19_live_gate_web — MEASURED (superseded read-back)
- homepage — NOT OWED
- S07 — PASS on every snapshot check
- andon 01a277f9-1b6a-7260-8cce-def0592d8cc5 — MEASURED
- PASS — contexts, probes all proved
- RESL.6 — Status: DECISION-REQUIRED / GATED
- lifecycle mitigated — MEASURED
- postmortem 01a27804-5490-738e-8cc9-889f63f47609 — MEASURED
- `REL.5`, `REL.6`: GATED — a clean conveyor-e2e environment and the deployed MinIO
- `REL.7`: GATED — same as RESL.7.
- `UI.16`: GATED — the release acceptance harness's 1k-card fixture
- STRATA.1 — MEASURED: pinned version passed
- STRATA.2 — MEASURED: two cards passed
- STRATA.5 — MEASURED: ingest passed
- STRATA.6 — MEASURED: deployed registry passed
MD
  }

  out="$TMP/h3-pass.out"
  bash "$base/scripts/ci/tests/test_closure_live_receipts.sh" >"$out" 2>&1
  pass_rc=$?
  pass_ok=0
  if [ "$pass_rc" -eq 0 ] \
     && grep -q '^ok: REL\.5' "$out" \
     && grep -q 'closure live receipts: pass' "$out"; then
    pass_ok=1
  fi

  gated="$TMP/h3-gated"
  cp -R "$base" "$gated"
  write_gated_resl "$gated"
  out_gated="$TMP/h3-gated.out"
  bash "$gated/scripts/ci/tests/test_closure_live_receipts.sh" >"$out_gated" 2>&1
  gated_rc=$?
  unwaived_ok=0
  if [ "$gated_rc" -ne 0 ] \
     && grep -q '^FAIL:.*RESL\.6' "$out_gated" \
     && grep -q 'no waiver' "$out_gated"; then
    unwaived_ok=1
  fi

  open_tree="$TMP/h3-open"
  cp -R "$gated" "$open_tree"
  write_registry "$open_tree" OPEN
  write_waivers "$open_tree"
  out_open="$TMP/h3-open.out"
  bash "$open_tree/scripts/ci/tests/test_closure_live_receipts.sh" >"$out_open" 2>&1
  open_rc=$?
  open_ok=0
  if [ "$open_rc" -eq 0 ] \
     && grep -q '^ok: RESL\.6' "$out_open" \
     && grep -q '^ok: REL\.5' "$out_open" \
     && grep -q '^ok: REL\.6' "$out_open" \
     && grep -q '^ok: REL\.7' "$out_open" \
     && grep -q '^ok: UI\.16' "$out_open" \
     && grep -q 'closure live receipts: pass' "$out_open"; then
    open_ok=1
  fi

  closed_tree="$TMP/h3-closed"
  cp -R "$gated" "$closed_tree"
  write_registry "$closed_tree" CLOSED
  write_waivers "$closed_tree"
  out_closed="$TMP/h3-closed.out"
  bash "$closed_tree/scripts/ci/tests/test_closure_live_receipts.sh" >"$out_closed" 2>&1
  closed_rc=$?
  closed_ok=0
  if [ "$closed_rc" -ne 0 ] \
     && grep -q '^FAIL:.*RESL\.6' "$out_closed" \
     && grep -q 'CLOSED' "$out_closed"; then
    closed_ok=1
  fi

  unknown_tree="$TMP/h3-unknown"
  cp -R "$gated" "$unknown_tree"
  write_unknown_registry "$unknown_tree"
  write_waivers "$unknown_tree"
  out_unknown="$TMP/h3-unknown.out"
  bash "$unknown_tree/scripts/ci/tests/test_closure_live_receipts.sh" >"$out_unknown" 2>&1
  unknown_rc=$?
  unknown_ok=0
  if [ "$unknown_rc" -ne 0 ] \
     && grep -q '^FAIL:.*RESL\.6' "$out_unknown" \
     && grep -q 'unknown to the offline issue registry' "$out_unknown"; then
    unknown_ok=1
  fi

  if [ "$pass_ok" -eq 1 ] && [ "$unwaived_ok" -eq 1 ] && [ "$open_ok" -eq 1 ] \
     && [ "$closed_ok" -eq 1 ] && [ "$unknown_ok" -eq 1 ]; then
    ok "HONEST.3 exercised receipt passes; GATED with no waiver fails; GATED waived to OPEN #2094 passes; GATED waived to CLOSED or unknown issue fails closed"
  else
    bad "HONEST.3 exercised=$pass_ok unwaived=$unwaived_ok open=$open_ok closed=$closed_ok unknown=$unknown_ok: pass=$(tail -1 "$out") unwaived=$(tail -1 "$out_gated") open=$(tail -1 "$out_open") closed=$(tail -1 "$out_closed") unknown=$(tail -1 "$out_unknown")"
  fi
fi

if runs HONEST.4; then
  out="$(bash scripts/ci/tests/ignored_tests_honesty.sh 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ] \
     && printf '%s' "$out" | grep -q '^ok: IGNOREDTESTS\.1' \
     && printf '%s' "$out" | grep -q '^ok: IGNOREDTESTS\.2'; then
    ok "HONEST.4 the ignored-test gate reports the 41 occurrences / 14 files with explicit proof_bridge_witnesses.rs and search_eval.rs, fails a new unreferenced ignore and passes a referenced one"
  else
    bad "HONEST.4 the ignored-test gate failed (rc=$rc): $(printf '%s' "$out" | tail -3)"
  fi
fi

if runs HONEST.5; then
  cat > "$TMP/h5-good.rs" <<'RS'
use serde_json::json;
fn load(client: &Client) -> Vec<Row> {
    let page = json!({ "limit": 50, "status": "pending" });
    read_rows(client, "rows.list", page).await
}
RS
  printf 'const fixture_rows: [(&str, &str); 1] = [("a", "one")];\n' > "$TMP/h5-lower.rs"
  printf 'static ROWS: [(&str, &str); 1] = [("a", "one")];\n' > "$TMP/h5-static.rs"
  cat > "$TMP/h5-json.rs" <<'RS'
use serde_json::json;
fn rows() -> Value { json!([{"id": "1", "name": "Alice"}, {"id": "2", "name": "Bob"}]) }
RS
  bash scripts/ci/tests/web_no_fixture.sh "$TMP/h5-good.rs" >"$TMP/h5-good.out" 2>&1
  good_rc=$?
  bash scripts/ci/tests/web_no_fixture.sh "$TMP/h5-lower.rs" >"$TMP/h5-lower.out" 2>&1
  lower_rc=$?
  bash scripts/ci/tests/web_no_fixture.sh "$TMP/h5-static.rs" >"$TMP/h5-static.out" 2>&1
  static_rc=$?
  bash scripts/ci/tests/web_no_fixture.sh "$TMP/h5-json.rs" >"$TMP/h5-json.out" 2>&1
  json_rc=$?
  bash scripts/ci/tests/web_no_fixture.sh >"$TMP/h5-screens.out" 2>&1
  screens_rc=$?
  if [ "$good_rc" -eq 0 ] \
     && [ "$lower_rc" -eq 1 ] && grep -q 'fixture-like' "$TMP/h5-lower.out" \
     && [ "$static_rc" -eq 1 ] && grep -q 'static dataset' "$TMP/h5-static.out" \
     && [ "$json_rc" -eq 1 ] && grep -q 'json! array of literal rows' "$TMP/h5-json.out" \
     && [ "$screens_rc" -eq 0 ]; then
    ok "HONEST.5 the no-fixture detector refuses a lowercase fixture const, a static dataset and a json! row literal, while the live-style fixture and the current screens pass"
  else
    bad "HONEST.5 good=$good_rc lower=$lower_rc static=$static_rc json=$json_rc screens=$screens_rc: $(tail -2 "$TMP/h5-screens.out") $(tail -1 "$TMP/h5-json.out")"
  fi
fi

exit "$fail"
