#!/usr/bin/env bash
# evidence_honesty.sh — evidence and harness honesty in both directions (session 5 closure).
#
# @verify=HONEST.1 a source-seam harness cannot prove a UI scenario (refused even with
#   --run-exec); a script-route helper cannot prove a UI scenario; an executed web JUnit case
#   carrying the tag at the head still proves it (a Rust JUnit case tagged with the id does not);
#   and a legitimate offline-behavioural harness gate still attests a plain scenario.
# @verify=HONEST.2 a receipt-read harness cannot prove a live scenario; a script-route helper
#   cannot prove a live scenario; a produced unit-verification record at the head still attests
#   it; and a receipt-read harness may still prove a plain (non-UI, non-live) record scenario.
# @verify=HONEST.3 a GATED receipt fails the closure live-receipts harness unless waived to an
#   OPEN issue; exempt receipts pass; a waiver or registry whose provenance/freshness fails is
#   refused; and receipt lines with negation/failure/pending/marker-neutral states block.
# @verify=HONEST.4 the no-fixture detector refuses a lowercase fixture const, a static dataset,
#   a json! row literal and a struct-literal `let rows` dataset, while `fn demo_*` names, a
#   live-style screen with a query json! and all 101 current screens pass.
# @verify=HONEST.5 docs/plans/03-DELIVERY.md § Enforcement rows name every honesty rule
#   (attestation kinds, ignored-test rule, GATED waiver, no-fixture detector) and this harness
#   declares and emits HONEST.1-HONEST.5.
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
  cat > "$TMP/h1-rust.xml" <<'EOF'
<testsuites><testsuite name="conveyor-actions::integration">
<testcase classname="conveyor-actions::integration" name="@verify=DEVUIP1.1 rust nextest case"/>
</testsuite></testsuites>
EOF
  out="$(python3 -I scripts/ci/scenario_attest.py --issue-body "$issue" \
    --head-sha abc1234 --junit "$TMP/h1-rust.xml" --json 2>&1)"
  rc=$?
  printf '%s\n' "$out" > "$TMP/h1-rust-out.json"
  rust_ok=0
  if [ "$rc" -eq 1 ] && python3 -I - "$TMP/h1-rust-out.json" <<'PY'
import json
import sys

row = json.load(open(sys.argv[1], encoding="utf-8"))["scenarios"][0]
assert row["passed"] is False, row
assert "cannot alone prove" in row["detail"], row
PY
  then
    rust_ok=1
  fi
  script_ui="$TMP/h1-script-ui.md"
  cat > "$script_ui" <<'EOF'
## Parts and acceptance criteria

### P1 — script route

@verify=UI.99
Scenario: a script route UI scenario
  Given a helper script
  When attested
  Then it is refused

Verify: `python3 scripts/ci/board.py --self-test`
EOF
  out="$(python3 -I scripts/ci/scenario_attest.py --issue-body "$script_ui" \
    --head-sha abc1234 --run-exec --json 2>&1)"
  rc=$?
  printf '%s\n' "$out" > "$TMP/h1-script-ui-out.json"
  script_ui_ok=0
  if [ "$rc" -eq 1 ] && python3 -I - "$TMP/h1-script-ui-out.json" <<'PY'
import json
import sys

row = json.load(open(sys.argv[1], encoding="utf-8"))["scenarios"][0]
assert row["route"] == "script", row
assert row["scenario_kind"] == "ui", row
assert row["passed"] is False, row
assert "cannot alone prove" in row["detail"], row
PY
  then
    script_ui_ok=1
  fi
  if [ "$refused_ok" -eq 1 ] && [ "$executed_ok" -eq 1 ] && [ "$behavioural_ok" -eq 1 ] \
     && [ "$rust_ok" -eq 1 ] && [ "$script_ui_ok" -eq 1 ]; then
    ok "HONEST.1 a source-seam harness is refused for a UI scenario even with --run-exec; a script-route helper is refused too; an executed web JUnit case proves it while a Rust JUnit case does not; an offline-behavioural gate still attests a plain scenario"
  else
    bad "HONEST.1 refused=$refused_ok executed=$executed_ok behavioural=$behavioural_ok rust=$rust_ok script_ui=$script_ui_ok: $(printf '%s' "$out" | tail -2)"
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
  script_live="$TMP/h2-script-live.md"
  cat > "$script_live" <<'EOF'
## Parts and acceptance criteria

### P1 — script route

@verify=REL.99
Scenario: a script route live scenario
  Given a helper script
  When attested
  Then it is refused

Verify: `python3 scripts/ci/receipt_status.py --receipt docs/evidence/receipts/2237/RESL.md --id REL.5`
EOF
  out="$(python3 -I scripts/ci/scenario_attest.py --issue-body "$script_live" \
    --head-sha abc1234 --run-exec --json 2>&1)"
  rc=$?
  printf '%s\n' "$out" > "$TMP/h2-script-live-out.json"
  script_live_ok=0
  if [ "$rc" -eq 1 ] && python3 -I - "$TMP/h2-script-live-out.json" <<'PY'
import json
import sys

row = json.load(open(sys.argv[1], encoding="utf-8"))["scenarios"][0]
assert row["route"] == "script", row
assert row["scenario_kind"] == "live", row
assert row["passed"] is False, row
assert "cannot alone prove" in row["detail"], row
PY
  then
    script_live_ok=1
  fi
  if [ "$refused_ok" -eq 1 ] && [ "$produced_ok" -eq 1 ] && [ "$plain_ok" -eq 1 ] \
     && [ "$script_live_ok" -eq 1 ]; then
    ok "HONEST.2 a receipt-read harness is refused for a live scenario; a script-route helper is refused too; a produced record at the head proves it; a plain record scenario is not refused"
  else
    bad "HONEST.2 refused=$refused_ok produced=$produced_ok plain=$plain_ok script_live=$script_live_ok: $(printf '%s' "$out" | tail -2)"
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
    cat > "$1/docs/design/data/programme.json" <<JSON
{"issue_registry":{"schema":"issue-registry/v1","provenance":{"tenant":"nonagentic","source":"github:nonagenticai/conveyor","generated_at":"2026-12-22T12:00:00Z"},"issues":[{"number":2094,"state":"$2","updatedAt":"2026-12-22T10:00:00Z"}]}}
JSON
  }
  write_unknown_registry() { # tree — #2094 absent from the offline registry
    mkdir -p "$1/docs/design/data"
    cat > "$1/docs/design/data/programme.json" <<'JSON'
{"issue_registry":{"schema":"issue-registry/v1","provenance":{"tenant":"nonagentic","source":"github:nonagenticai/conveyor","generated_at":"2026-12-22T12:00:00Z"},"issues":[]}}
JSON
  }
  write_waivers() { # tree — the five GATED ids waived to #2094
    cat > "$1/docs/evidence/gated-receipt-waivers.json" <<'JSON'
{
  "schema": "gated-receipt-waivers/v1",
  "waivers": [
    {"id": "RESL.6", "issue": 2094, "reason": "fixture waiver", "added": "2026-12-22"},
    {"id": "REL.5", "issue": 2094, "reason": "fixture waiver", "added": "2026-12-22"},
    {"id": "REL.6", "issue": 2094, "reason": "fixture waiver", "added": "2026-12-22"},
    {"id": "REL.7", "issue": 2094, "reason": "fixture waiver", "added": "2026-12-22"},
    {"id": "UI.16", "issue": 2094, "reason": "fixture waiver", "added": "2026-12-22"}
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

  # Provenance/freshness negatives: a missing provenance, a stale snapshot and a waiver newer
  # than the snapshot all fail closed instead of trusting an editable committed registry.
  missing_prov="$TMP/h3-no-provenance"
  cp -R "$open_tree" "$missing_prov"
  printf '{"issue_registry":{"schema":"issue-registry/v1","issues":[{"number":2094,"state":"OPEN","updatedAt":"2026-12-22T10:00:00Z"}]}}\n' \
    > "$missing_prov/docs/design/data/programme.json"
  out_prov="$(bash "$missing_prov/scripts/ci/tests/test_closure_live_receipts.sh" 2>&1)"
  prov_rc=$?
  prov_ok=0
  if [ "$prov_rc" -ne 0 ] && printf '%s' "$out_prov" | grep -q 'no provenance'; then
    prov_ok=1
  fi
  stale_snap="$TMP/h3-stale-snapshot"
  cp -R "$open_tree" "$stale_snap"
  printf '{"issue_registry":{"schema":"issue-registry/v1","provenance":{"tenant":"nonagentic","source":"github:nonagenticai/conveyor","generated_at":"2026-12-21T00:00:00Z"},"issues":[{"number":2094,"state":"OPEN","updatedAt":"2026-12-22T10:00:00Z"}]}}\n' \
    > "$stale_snap/docs/design/data/programme.json"
  out_snap="$(bash "$stale_snap/scripts/ci/tests/test_closure_live_receipts.sh" 2>&1)"
  snap_rc=$?
  snap_ok=0
  if [ "$snap_rc" -ne 0 ] && printf '%s' "$out_snap" | grep -q 'stale'; then
    snap_ok=1
  fi
  stale_waiver="$TMP/h3-stale-waiver"
  cp -R "$open_tree" "$stale_waiver"
  printf '{"issue_registry":{"schema":"issue-registry/v1","provenance":{"tenant":"nonagentic","source":"github:nonagenticai/conveyor","generated_at":"2026-12-21T12:00:00Z"},"issues":[{"number":2094,"state":"OPEN","updatedAt":"2026-12-21T10:00:00Z"}]}}\n' \
    > "$stale_waiver/docs/design/data/programme.json"
  out_stalew="$(bash "$stale_waiver/scripts/ci/tests/test_closure_live_receipts.sh" 2>&1)"
  stalew_rc=$?
  stalew_ok=0
  if [ "$stalew_rc" -ne 0 ] && printf '%s' "$out_stalew" | grep -q 'waiver newer than the registry snapshot'; then
    stalew_ok=1
  fi
  # Negation/failure/pending vocabulary and later-failure supersession, plus marker mode:
  # a neutral mention is not proof.
  cat > "$TMP/h3-neg.md" <<'MD'
- REL.5 — NOT PASSED
- REL.6 — not executed yet
- REL.7 — FAIL: did not pass
- REL.8 — PENDING
- RESL.6 — TO FILL
- UI.16 — DECISION-REQUIRED
- SEED.3 — HANDED-OFF
- NT.1 — not yet measured
- NT.2 — NOT YET PASSED
- NT.3 — has not been measured
- NT.4 — not yet executed
- NT.5 — NOT YET APPROVED
- NT.6 — to be measured
- NT.7 — will be measured
- NT.8 — needs to be measured
- NT.9 — to be executed
- NT.10 — NOT YET MITIGATED
- RESL.1 — MEASURED: first
- RESL.1 — FAILED: rerun failed
MD
  neg_ok=0
  if python3 -I scripts/ci/receipt_status.py --receipt "$TMP/h3-neg.md" --id REL.5 >/dev/null 2>&1; then neg_ok=0; else
    ok_count=0
    for id in REL.6 REL.7 REL.8 RESL.6 UI.16 SEED.3 NT.1 NT.2 NT.3 NT.4 NT.5 NT.6 NT.7 NT.8 NT.9 NT.10 RESL.1; do
      if python3 -I scripts/ci/receipt_status.py --receipt "$TMP/h3-neg.md" --id "$id" >/dev/null 2>&1; then
        ok_count=$((ok_count + 1))
      fi
    done
    if [ "$ok_count" -eq 0 ]; then neg_ok=1; fi
  fi
  cat > "$TMP/h3-marker.md" <<'MD'
- a neutral mention of H3MARKER with no status word
MD
  printf -- '- H3MARKER — MEASURED: positive\n' >> "$TMP/h3-marker.md"
  marker_neutral_rc=0
  python3 -I scripts/ci/receipt_status.py --receipt "$TMP/h3-marker.md" --marker H3MARKER >/dev/null 2>&1 || marker_neutral_rc=$?
  # The last line is positive, so this marker passes; a neutral-only receipt must fail.
  printf -- '- a neutral mention of ONLYNEUTRAL here\n' > "$TMP/h3-neutral.md"
  marker_only_rc=0
  python3 -I scripts/ci/receipt_status.py --receipt "$TMP/h3-neutral.md" --marker ONLYNEUTRAL >/dev/null 2>&1 || marker_only_rc=$?
  marker_ok=0
  if [ "$marker_neutral_rc" -eq 0 ] && [ "$marker_only_rc" -eq 1 ]; then marker_ok=1; fi
  if [ "$pass_ok" -eq 1 ] && [ "$unwaived_ok" -eq 1 ] && [ "$open_ok" -eq 1 ] \
     && [ "$closed_ok" -eq 1 ] && [ "$unknown_ok" -eq 1 ] \
     && [ "$prov_ok" -eq 1 ] && [ "$snap_ok" -eq 1 ] && [ "$stalew_ok" -eq 1 ] \
     && [ "$neg_ok" -eq 1 ] && [ "$marker_ok" -eq 1 ]; then
    ok "HONEST.3 exercised passes; GATED fails unless waived to OPEN; CLOSED/unknown/no-provenance/stale-snapshot/stale-waiver fail closed; negated/failed/pending lines and neutral-only markers block"
  else
    bad "HONEST.3 exercised=$pass_ok unwaived=$unwaived_ok open=$open_ok closed=$closed_ok unknown=$unknown_ok prov=$prov_ok snap=$snap_ok stalew=$stalew_ok neg=$neg_ok marker=$marker_ok: pass=$(tail -1 "$out") unwaived=$(tail -1 "$out_gated") open=$(tail -1 "$out_open") closed=$(tail -1 "$out_closed") unknown=$(tail -1 "$out_unknown") prov=$(printf '%s' "$out_prov" | tail -1) snap=$(printf '%s' "$out_snap" | tail -1) stalew=$(printf '%s' "$out_stalew" | tail -1)"
  fi
fi

if runs HONEST.4; then
  cat > "$TMP/h4-good.rs" <<'RS'
use serde_json::json;
fn load(client: &Client) -> Vec<Row> {
    let page = json!({ "limit": 50, "status": "pending" });
    read_rows(client, "rows.list", page).await
}
RS
  cat > "$TMP/h4-demo-fn.rs" <<'RS'
fn demo_panel() {
    let x = 1;
}
RS
  printf 'const fixture_rows: [(&str, &str); 1] = [("a", "one")];\n' > "$TMP/h4-lower.rs"
  printf 'static ROWS: [(&str, &str); 1] = [("a", "one")];\n' > "$TMP/h4-static.rs"
  cat > "$TMP/h4-json.rs" <<'RS'
use serde_json::json;
fn rows() -> Value { json!([{"id": "1", "name": "Alice"}, {"id": "2", "name": "Bob"}]) }
RS
  cat > "$TMP/h4-struct-let.rs" <<'RS'
fn load_rows() -> Vec<Row> {
    let rows = vec![Row { id: "1".to_string(), name: "Alice".to_string() }];
    rows
}
RS
  bash scripts/ci/tests/web_no_fixture.sh "$TMP/h4-good.rs" >"$TMP/h4-good.out" 2>&1
  good_rc=$?
  bash scripts/ci/tests/web_no_fixture.sh "$TMP/h4-demo-fn.rs" >"$TMP/h4-demo-fn.out" 2>&1
  demo_fn_rc=$?
  bash scripts/ci/tests/web_no_fixture.sh "$TMP/h4-lower.rs" >"$TMP/h4-lower.out" 2>&1
  lower_rc=$?
  bash scripts/ci/tests/web_no_fixture.sh "$TMP/h4-static.rs" >"$TMP/h4-static.out" 2>&1
  static_rc=$?
  bash scripts/ci/tests/web_no_fixture.sh "$TMP/h4-json.rs" >"$TMP/h4-json.out" 2>&1
  json_rc=$?
  bash scripts/ci/tests/web_no_fixture.sh "$TMP/h4-struct-let.rs" >"$TMP/h4-struct-let.out" 2>&1
  struct_rc=$?
  bash scripts/ci/tests/web_no_fixture.sh >"$TMP/h4-screens.out" 2>&1
  screens_rc=$?
  if [ "$good_rc" -eq 0 ] && [ "$demo_fn_rc" -eq 0 ] \
     && [ "$lower_rc" -eq 1 ] && grep -q 'fixture-like' "$TMP/h4-lower.out" \
     && [ "$static_rc" -eq 1 ] && grep -q 'static dataset' "$TMP/h4-static.out" \
     && [ "$json_rc" -eq 1 ] && grep -q 'json! array of literal rows' "$TMP/h4-json.out" \
     && [ "$struct_rc" -eq 1 ] && grep -q 'let dataset' "$TMP/h4-struct-let.out" \
     && [ "$screens_rc" -eq 0 ]; then
    ok "HONEST.4 the no-fixture detector refuses a lowercase fixture const, a static dataset, a json! row literal and a struct-literal let dataset, while fn demo_* names, the live-style fixture and all 101 screens pass"
  else
    bad "HONEST.4 good=$good_rc demo_fn=$demo_fn_rc lower=$lower_rc static=$static_rc json=$json_rc struct=$struct_rc screens=$screens_rc: $(tail -2 "$TMP/h4-screens.out") $(tail -1 "$TMP/h4-json.out") $(tail -1 "$TMP/h4-struct-let.out")"
  fi
fi

if runs HONEST.5; then
  python3 -I - <<'PY'
from pathlib import Path
import re

text = Path("docs/plans/03-DELIVERY.md").read_text(encoding="utf-8")
match = re.search(r"(?ms)^## Enforcement\n(.*?)(?=^## )", text)
assert match, "03-DELIVERY.md has no ## Enforcement section"
section = match.group(1)
required = {
    "attestation kinds": [
        "scenario_attest.py", "harness_kinds.py", "harness-kinds.json",
        "source-seam", "receipt-read", "offline-behavioural", "executed",
    ],
    "ignored-test rule": [
        "check-ignored-tests.py", "ignored-tests.json", "ignored_tests_honesty.sh",
    ],
    "GATED waiver": [
        "test_closure_live_receipts.sh", "receipt_status.py", "GATED",
        "gated-receipt-waivers.json", "programme.json",
    ],
    "no-fixture rule": ["web_no_fixture.sh"],
}
missing = [
    (group, token)
    for group, tokens in required.items()
    for token in tokens
    if token not in section
]
assert not missing, f"03-DELIVERY Enforcement rows miss {missing}"
script = Path("scripts/ci/tests/evidence_honesty.sh").read_text(encoding="utf-8")
for number in range(1, 6):
    assert f"runs HONEST.{number}" in script, f"no HONEST.{number} block in evidence_honesty.sh"
    assert f'ok "HONEST.{number} ' in script, f"no HONEST.{number} emission in evidence_honesty.sh"
PY
  docs_rc=$?
  if [ "$docs_rc" -eq 0 ]; then
    ok "HONEST.5 docs/plans/03-DELIVERY.md Enforcement rows name the attestation kinds, ignored-test rule, GATED waiver and no-fixture detector, and the harness declares and emits HONEST.1-HONEST.5"
  else
    bad "HONEST.5 the 03-DELIVERY Enforcement rows or the HONEST.1-HONEST.5 declarations are incomplete"
  fi
fi

exit "$fail"
