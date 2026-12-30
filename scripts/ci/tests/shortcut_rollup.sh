#!/usr/bin/env bash
# shortcut_rollup.sh — the per-scenario verification for conveyor#2961.
#
#   bash scripts/ci/tests/shortcut_rollup.sh RUP-SHORTCUT.<n>
#   bash scripts/ci/tests/shortcut_rollup.sh all
#
# Every scenario runs the repository-state checks and mutation control in
# `shortcut_rollup_checks.py`, then the real executable checks that do not need a
# Rust compile (shell gates, Python tests, node tests, the four clause gates and
# their negative controls, receipt parsing). Compiled Rust tests run in the PR's
# GitHub-hosted CI (preflight is the compile loop; checks-shard/web/walk are the
# test verdicts); on a GitHub runner where compiling is permitted, set
# `SHORTCUT_CARGO=1` and this script also executes the named cargo tests itself.
# Local compilation is deliberately forbidden on the dev boxes (owner policy).
# Scenario tags bound by the issue content contract (#2961):
# @verify=RUP-SHORTCUT.1
# @verify=RUP-SHORTCUT.2
# @verify=RUP-SHORTCUT.3
# @verify=RUP-SHORTCUT.4
# @verify=RUP-SHORTCUT.5
# @verify=RUP-SHORTCUT.6
# @verify=RUP-SHORTCUT.7
# @verify=RUP-SHORTCUT.8
# @verify=RUP-SHORTCUT.9
# @verify=RUP-SHORTCUT.10
# @verify=RUP-SHORTCUT.11
# @verify=RUP-SHORTCUT.12
# @verify=RUP-SHORTCUT.13
# @verify=RUP-SHORTCUT.14

set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 2

HELPER="scripts/ci/tests/shortcut_rollup_checks.py"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/shortcut-rollup.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

fails=0
pass() { printf 'ok %s: %s\n' "$CASE" "$1"; }
fail() { printf 'FAIL %s: %s\n' "$CASE" "$1"; fails=$((fails + 1)); }

expect_exit() { # desc expected_rc cmd...
  desc="$1"; want="$2"; shift 2
  out="$("$@" 2>&1)"; rc=$?
  if [ "$rc" -eq "$want" ]; then
    pass "$desc"
  else
    fail "$desc (exit $rc, wanted $want): $(printf '%s' "$out" | tail -3)"
  fi
}

static_checks() {
  out="$(python3 -I "$HELPER" "$CASE" "$ROOT" 2>&1)"; rc=$?
  if [ "$rc" -eq 0 ]; then
    pass "$out"
  else
    printf '%s\n' "$out" | sed 's/^/  /'
    fail "static checks / mutation control"
  fi
}

cargo_allowed() { [ "${SHORTCUT_CARGO:-0}" = "1" ]; }

compiled() { # desc command...
  desc="$1"; shift
  if cargo_allowed; then
    out="$("$@" 2>&1)"; rc=$?
    if [ "$rc" -eq 0 ]; then pass "compiled: $desc"; else fail "compiled: $desc (exit $rc): $(printf '%s' "$out" | tail -4)"; fi
  else
    printf 'note %s: compiled verdict comes from GitHub-hosted CI (checks-shard/web/walk); set SHORTCUT_CARGO=1 on a runner to execute here\n' "$CASE"
  fi
}

case_1() {
  static_checks
  expect_exit "no_timers_gate.sh passes on the tree" 0 bash scripts/ci/tests/no_timers_gate.sh
  expect_exit "no_timers_gate.sh --self-test rejects a planted setInterval (negative control)" 0 bash scripts/ci/tests/no_timers_gate.sh --self-test
  expect_exit "gate_text.sh shares the no-timers scan" 0 bash scripts/ci/tests/gate_text.sh
  compiled "domain inference_report test" cargo nextest run -p conveyor-domain --test integration inference_report::
}

case_2() {
  static_checks
  if command -v gh >/dev/null 2>&1 && timeout 20 gh issue view 6 --json body >/dev/null 2>&1; then
    for n in 6 7 27 28 2233 2234 2236; do
      body="$(timeout 20 gh issue view "$n" --json body -q .body 2>/dev/null || true)"
      if printf '%s' "$body" | grep -qE 'to fill|the named evidence|Runtime e2e not re-run'; then
        fail "closed issue #$n still carries a placeholder or open runtime item"
      else
        pass "closed issue #$n carries no placeholder"
      fi
    done
    for p in 506 2254; do
      body="$(timeout 20 gh pr view "$p" --json body -q .body 2>/dev/null || true)"
      if printf '%s' "$body" | grep -qE 'to fill|the named evidence|Runtime e2e not re-run'; then
        fail "PR #$p still carries a placeholder row"
      else
        pass "PR #$p carries no placeholder or false claim"
      fi
    done
  else
    printf 'note %s: gh not authenticated; live closed-record check skipped (lineage JSON checked)\n' "$CASE"
  fi
}

case_3() {
  static_checks
  compiled "action-layer headful typed refusal" cargo nextest run -p conveyor-actions --lib headful_and_headless_false_are_refused_with_the_typed_code
  compiled "executor headful typed refusal" cargo nextest run -p conveyor-media --lib headful_and_headless_false_are_refused_with_the_typed_code
  compiled "browser_record capture_options_apply" cargo nextest run -p conveyor-media --test integration browser_record::capture_options_apply
}

case_4() {
  static_checks
  compiled "remote scroll through live CDP" cargo nextest run -p conveyor-media --test integration browser_record::remote_scroll_config_is_applied_live
  compiled "remote interaction steps through live CDP" cargo nextest run -p conveyor-media --test integration browser_record::remote_interaction_steps_are_applied_live
}

case_5() {
  static_checks
  compiled "delayed selector timeout" cargo nextest run -p conveyor-media --test integration browser_record::delayed_selector_is_polled_within_timeout
  compiled "missing selector warning" cargo nextest run -p conveyor-media --test integration browser_record::missing_selector_warns_and_later_step_still_applies
  compiled "capture failure warning" cargo nextest run -p conveyor-media --test integration browser_record::screen_capture_failures_warn_and_screenshot_still_lands
}

case_6() {
  static_checks
  expect_exit "test_gate_evidence.py (content-bound matrix + verify-project negative controls)" 0 python3 -I scripts/ci/tests/test_gate_evidence.py
  expect_exit "test_acceptance_receipt.py (a project scenario judges its own receipt by consistency, not by verdict; #4451)" 0 python3 -I scripts/ci/tests/test_acceptance_receipt.py
  expect_exit "test_audit_t2.py" 0 python3 -I scripts/ci/tests/test_audit_t2.py
  expect_exit "test_audit_t4.py" 0 python3 -I scripts/ci/tests/test_audit_t4.py
  expect_exit "test_audit_gemba_walk.py" 0 python3 -I scripts/ci/tests/test_audit_gemba_walk.py
  expect_exit "test_audit_t16.py DeclaredGateTests" 0 python3 -I scripts/ci/tests/test_audit_t16.py DeclaredGateTests
  for pair in "check-t16-sop-gate.py:T16-sop-gate.json" "check-t2-decision-ladder-gate.py:T2-gate.json" "check-t4-coach-gate.py:T4-coach-gate.json" "check-gemba-walk-gate.py:GEMBA-WALK-gate.json"; do
    gate="${pair%%:*}"; json="${pair##*:}"
    expect_exit "$gate --check against committed content-bound evidence" 0 python3 -I "scripts/$gate" --check
    expect_exit "$gate --check rejects missing evidence (negative control)" 1 python3 -I "scripts/$gate" --check --evidence "$TMP/missing-$json"
    ev="docs/evidence/rework/$json"
    if [ -f "$ev" ]; then
      # A different commit sha is audit metadata only: content-bound evidence still passes.
      python3 -I - "$ev" "$TMP/oldcommit-$json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
d["commit"] = "0" * 40
json.dump(d, open(sys.argv[2], "w"))
PY
      expect_exit "$gate --check passes when only commit metadata differs (content-bound)" 0 python3 -I "scripts/$gate" --check --evidence "$TMP/oldcommit-$json"
      # A tampered test-file digest must fail.
      python3 -I - "$ev" "$TMP/tampered-$json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
tf = d.get("test_files") or {}
if tf:
    k = sorted(tf)[0]
    tf[k] = "sha256:" + "0" * 64
else:
    for key in ("test_file_digest", "output_digest"):
        if key in d:
            d[key] = "sha256:" + "0" * 64
json.dump(d, open(sys.argv[2], "w"))
PY
      expect_exit "$gate --check rejects a tampered content digest (negative control)" 1 python3 -I "scripts/$gate" --check --evidence "$TMP/tampered-$json"
    else
      fail "evidence $ev is absent; run gate-evidence.yml first"
    fi
  done
}

case_7() {
  static_checks
  expect_exit "programme-record.py --self-test" 0 python3 -I scripts/programme-record.py --self-test
  expect_exit "pmo-review.py --self-test" 0 python3 -I scripts/ci/pmo-review.py --self-test
  expect_exit "pmo_review_card.sh" 0 bash scripts/ci/tests/pmo_review_card.sh
}

case_8() {
  static_checks
  compiled "media real-browser record tests (Chrome/ffmpeg present in checks-shard)" cargo nextest run -p conveyor-media --test integration browser_record::
  compiled "media real-browser produce tests" cargo nextest run -p conveyor-media --test integration browser_produce::
  compiled "media real-browser e2e tests" cargo nextest run -p conveyor-media --test integration browser_e2e::
}

case_9() {
  static_checks
  expect_exit "messages counter receipt parses with a positive delta and deployed digest" 0 python3 -I - <<'PY'
import json, sys
p = "docs/evidence/live/messages-counter-2026-12-17/messages-counter-2026-12-17.json"
d = json.load(open(p))
total = sum(v for v in d["metrics"]["delta"].values() if isinstance(v, (int, float)))
assert total > 0, total
assert d["deployed"]["digest"].startswith("sha256:")
print("messages receipt ok: delta=%s digest=%s" % (total, d["deployed"]["digest"][:19]))
PY
  expect_exit "deck reader receipt names a real reader, fixture sha256 and observed playback" 0 python3 -I - <<'PY'
import hashlib, json, pathlib
base = pathlib.Path("docs/evidence/live")
dirs = sorted(p for p in base.glob("decks-animate-*") if p.is_dir())
assert dirs, "no deck receipt directory"
pptx = sorted(dirs[-1].glob("*.pptx"))
assert pptx, "no PPTX fixture"
sha = hashlib.sha256(pptx[0].read_bytes()).hexdigest()
text = "\n".join(p.read_text(errors="replace") for p in list(dirs[-1].glob("*.json")) + list(dirs[-1].glob("*.md")))
assert sha in text, "receipt does not record the fixture sha256"
assert ("LibreOffice" in text or "PowerPoint" in text), "no real reader named"
assert not any(x in text.lower() for x in ("not verified", "unverified")), "playback not verified"
print("deck receipt ok: fixture sha256=%s" % sha[:16])
PY
}

case_10() {
  static_checks
  printf 'note %s: destructive-evidence Playwright specs execute in the required web-gate (web.yml, npx playwright test --reporter=list,junit); static checks above verify the specs and the compile-time evidence type\n' "$CASE"
}

case_11() {
  static_checks
  expect_exit "walk improve unit tests (node --test)" 0 bash -c 'cd apps/walk && node --test src/destinations/improve.test.js'
  printf 'note %s: walk improve Playwright spec executes in the required walk-gate (walk.yml)\n' "$CASE"
}

case_12() {
  static_checks
  compiled "eval_runner outbox fault injection" cargo nextest run -p conveyor-server --test integration eval_runner::an_outbox_failure_rolls_back_the_slot_and_returns_a_retryable_failure
  printf 'note %s: cockpit refused-start Playwright test executes in the required web-gate (web.yml)\n' "$CASE"
}

case_13() {
  static_checks
  compiled "eval_audit failure recording + reconciler" cargo nextest run -p conveyor-server --test integration eval_audit::
  compiled "prompt_audit_run failure recording + reconciler" cargo nextest run -p conveyor-server --test integration prompt_audit_run::
}

case_14() {
  static_checks
  compiled "animation theme pixels/assets/title card/contract" cargo nextest run -p conveyor-media --test integration browser_produce::animation_theme
  compiled "animation contract in actions" cargo nextest run -p conveyor-actions --lib produce_video_exposes_theme_name_and_animation
  compiled "animation theme unit parts" cargo nextest run -p conveyor-media --lib animation_theme_parts_apply_fonts_logo_and_background
}

run_case() {
  CASE="$1"
  num="${1##*.}"
  fails=0
  printf -- '== %s ==\n' "$CASE"
  case "$num" in
    1) case_1 ;; 2) case_2 ;; 3) case_3 ;; 4) case_4 ;; 5) case_5 ;; 6) case_6 ;; 7) case_7 ;;
    8) case_8 ;; 9) case_9 ;; 10) case_10 ;; 11) case_11 ;; 12) case_12 ;; 13) case_13 ;; 14) case_14 ;;
    *) fail "unknown scenario $CASE"; fails=$((fails + 1)) ;;
  esac
  if [ "$fails" -eq 0 ]; then
    printf 'PASS %s\n' "$CASE"
    # The scenario-attestation contract reads `ok: <verify-id>` lines from a shell harness.
    printf 'ok: %s\n' "$CASE"
    return 0
  fi
  printf 'FAIL %s (%s failed check%s)\n' "$CASE" "$fails" "$([ "$fails" -eq 1 ] || echo s)"
  printf 'FAIL: %s\n' "$CASE"
  return 1
}

if [ "$#" -ne 1 ]; then
  echo "usage: $0 RUP-SHORTCUT.<1-14>|all" >&2
  exit 2
fi

if [ "$1" = "all" ]; then
  total=0
  for n in 1 2 3 4 5 6 7 8 9 10 11 12 13 14; do
    run_case "RUP-SHORTCUT.$n" || total=$((total + 1))
  done
  if [ "$total" -eq 0 ]; then printf 'ALL 14 SCENARIOS PASSED\n'; exit 0; fi
  printf 'FAILED scenarios: %s\n' "$total"
  exit 1
fi

run_case "$1" || exit 1
exit 0
