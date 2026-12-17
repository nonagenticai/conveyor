#!/usr/bin/env bash
# Scenario harness for #3002 P3 (REM.3) — the S5 proof gate policy is live and visible.
#
#   Scenario REM.3 — a seeded project carrying required proof_policy refuses the unit close
#   without a valid certificate, and the proof surfaces show the gap. The scenario's
#   `@verify` tag for REM.3 lives in `crates/actions/tests/proof_policy_s5.rs` (the compiled test).
#
# The compiled proof is the Rust integration test `crates/actions/tests/proof_policy_s5.rs`
# (run by CI). This harness stays offline and non-compiling: it runs the Python proof controls,
# and checks the committed Rust scenario, the S5 definition, the canonical link-grade
# vocabulary (`assumed < traced < extracted`) and the policy-gap surface wiring are present.
#
# Prerequisite: bash script requires a checkout at any commit with P3 applied. Exits 0 and
# prints `ok: REM.3` when every check passes; exits 1 naming the missing piece otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

fail=0
run_check() {
  local name="$1"
  shift
  local out rc=0
  out=$("$@" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ]; then
    printf 'FAIL: %s (exit %s)\n' "$name" "$rc" >&2
    printf '%s\n' "$out" | tail -50 >&2
    fail=1
  fi
}

run_check "certificate checks" python3 -I scripts/proof/tests/test_certificate.py
run_check "proof policy S5 checks" python3 -I scripts/proof/tests/test_proof_policy.py

structural() {
  python3 -I - <<'PY'
import pathlib
import sys

root = pathlib.Path(".")
errors = []


def need(text: str, needle: str, where: str) -> None:
    if needle not in text:
        errors.append(f"{where} is missing {needle!r}")


rust = root / "crates/actions/tests/proof_policy_s5.rs"
if not rust.is_file():
    errors.append("crates/actions/tests/proof_policy_s5.rs is missing")
else:
    text = rust.read_text(encoding="utf-8")
    need(text, "@verify=" + "REM.3", "crates/actions/tests/proof_policy_s5.rs")
    need(text, "charter_unit(&pg, &seeded, 3002, true)", "crates/actions/tests/proof_policy_s5.rs")
    need(text, "SELECT required FROM proof_policy", "crates/actions/tests/proof_policy_s5.rs")
    need(text, '"development_projects.close"', "crates/actions/tests/proof_policy_s5.rs")
    need(text, '"gate_evidence_missing"', "crates/actions/tests/proof_policy_s5.rs")
    need(
        text,
        'refused.detail.contains("lean_proof") && refused.detail.contains("proof_policy")',
        "crates/actions/tests/proof_policy_s5.rs",
    )
    need(text, '"proofs.catalogue"', "crates/actions/tests/proof_policy_s5.rs")
    need(text, '"policy_gap"', "crates/actions/tests/proof_policy_s5.rs")
    need(text, '"PROOF-POLICY"', "crates/actions/tests/proof_policy_s5.rs")
    need(text, "proof::record_unit", "crates/actions/tests/proof_policy_s5.rs")
    need(text, 'dod["lean_proof"]', "crates/actions/tests/proof_policy_s5.rs")

doc = (root / "docs/plans/proof-bridge.md").read_text(encoding="utf-8")
need(doc, "## S5", "docs/plans/proof-bridge.md")
need(doc, "assumed < traced < extracted", "docs/plans/proof-bridge.md")
if "assumed < traced < refined" in doc:
    errors.append(
        "docs/plans/proof-bridge.md still carries the stale grade order "
        "`assumed < traced < refined`"
    )
need(doc, "development_projects.charter", "docs/plans/proof-bridge.md")
need(doc, "proof_link_grade_not_produced", "docs/plans/proof-bridge.md")
need(doc, "PROOF-POLICY", "docs/plans/proof-bridge.md")
need(doc, "policy_gap", "docs/plans/proof-bridge.md")

action = (root / "crates/actions/src/proof/mod.rs").read_text(encoding="utf-8")
need(action, "fn facts_claim_extracted", "crates/actions/src/proof/mod.rs")
need(action, '"proof_link_grade_not_produced"', "crates/actions/src/proof/mod.rs")
need(action, "fn policy_gap_entries", "crates/actions/src/proof/mod.rs")
need(action, '"classification": "policy_gap"', "crates/actions/src/proof/mod.rs")
need(action, "evaluate_unit_policy", "crates/actions/src/proof/mod.rs")
if "fn derived_link_grade" not in action:
    errors.append("crates/actions/src/proof/mod.rs is missing derived_link_grade")
else:
    start = action.index("fn derived_link_grade")
    end = action.index("\n}\n", start) + 3
    body = action[start:end]
    need(body, "LinkGrade::Traced", "derived_link_grade")
    need(body, "LinkGrade::Assumed", "derived_link_grade")
    if "LinkGrade::Extracted" in body:
        errors.append("derived_link_grade emits `extracted` on this action plane")

store = (root / "crates/store/src/development.rs").read_text(encoding="utf-8")
need(
    store,
    "pub async fn list_required_proof_policies_tx",
    "crates/store/src/development.rs",
)
need(store, "required = true", "crates/store/src/development.rs")

facts = (root / "crates/actions/src/proof/facts.rs").read_text(encoding="utf-8")
need(facts, "pub async fn evaluate_unit_policy", "crates/actions/src/proof/facts.rs")
need(facts, "resolve_lean_proof", "crates/actions/src/proof/facts.rs")

dev = (root / "crates/actions/src/development.rs").read_text(encoding="utf-8")
need(dev, "requires a proven", "crates/actions/src/development.rs")
need(
    dev,
    "lean_proof certificate over the current facts; none exists",
    "crates/actions/src/development.rs",
)

if errors:
    print("\n".join(errors))
    sys.exit(1)
PY
}

run_check "S5 structural assertions" structural

if [ "$fail" -ne 0 ]; then
  printf 'FAIL: REM.3\n' >&2
  exit 1
fi
printf 'ok: REM.3\n'
