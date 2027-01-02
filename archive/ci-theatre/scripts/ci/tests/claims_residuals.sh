#!/usr/bin/env bash
# claims_residuals.sh — the executed per-scenario proof for the residual-synthesis unit (#3011).
#
# Usage:
#   bash scripts/ci/tests/claims_residuals.sh RESID.1
#   bash scripts/ci/tests/claims_residuals.sh RESID.2
#
# scenario_attest.py runs this harness for the Verify: lines in the issue body and reads its
# `ok: <ID>` / `FAIL: <ID>` lines. Each id runs the real offline check and exits non-zero unless
# it passed.
#
# @verify=RESID.1
# @verify=RESID.2
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT" || exit 1

id="${1:-}"

fail() {
  echo "FAIL: $id — $1"
  exit 1
}

run() {
  local log rc=0
  log="$(mktemp "${TMPDIR:-/tmp}/claims-residuals.XXXXXX")"
  "$@" >"$log" 2>&1 || rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "ok: $id"
  else
    echo "FAIL: $id — exit $rc: $(tail -1 "$log" 2>/dev/null)"
  fi
  rm -f "$log"
  return "$rc"
}

case "$id" in
  RESID.1)
    # Every measured non-read action row is owned by the write-binding map (bound or named
    # residual), the residual set is exact with an owner and review date per row, and the
    # reviewed write-binding map reproduces from the tree.
    python3 -I scripts/claims/action-residuals.py --check >/dev/null 2>&1 \
      || fail "action-residuals.py --check refused the residual set"
    python3 -I scripts/claims/generate-write-bindings.py --check >/dev/null 2>&1 \
      || fail "generate-write-bindings.py --check did not reproduce"
    writes_out="$(python3 -I scripts/verify-claims.py --writes --bindings scripts/claims/write-bindings.json 2>&1)" \
      || fail "verify-claims.py --writes failed"
    printf '%s\n' "$writes_out" | grep -q "unbound 0" \
      || fail "verify-claims.py --writes did not report unbound 0: $writes_out"
    python3 -I - <<'PY' || fail "residual/write-binding ownership inspection failed"
import json
import pathlib
residuals = json.loads(pathlib.Path("scripts/claims/action-residuals.json").read_text(encoding="utf-8"))
rows = residuals.get("residuals") or {}
assert rows, "the residual set is empty"
write_classes = {"write", "publish", "destructive", "spend", "send"}
for name, entry in rows.items():
    assert entry.get("class") not in write_classes, f"{name}: write-class row left in the residual set"
    assert entry.get("reason"), f"{name}: residual has no reason"
    assert entry.get("owner"), f"{name}: residual has no owner"
    assert entry.get("review_at"), f"{name}: residual has no review date"
bindings = json.loads(pathlib.Path("scripts/claims/write-bindings.json").read_text(encoding="utf-8"))
assert bindings.get("bindings"), "no write binding is recorded"
for name, entry in (bindings.get("residuals") or {}).items():
    assert entry.get("class") in write_classes, f"{name}: write residual class is not a write class"
    assert entry.get("reason") and entry.get("owner") and entry.get("review_at"), f"{name}: incomplete write residual"
PY
    run true
    ;;
  RESID.2)
    # The deterministic synthesis rules (const, anyOf parent/branch merge, nested required
    # objects, RESOLVE without uuid format) pass their tests; the live sweep receipt is in the
    # ledger; the actions this unit turned PROVEN are proven by a 2xx read receipt; no action
    # row is FALSE; and the residual count in the pre-sweep action corpus (the 1,140 actions at
    # commit 2abc09d919, before the #3011 sweep) is below the pre-sweep baseline of 237. Later
    # registrations add residuals of their own; action-residuals.py --check keeps the full set exact.
    python3 -I scripts/verify-claims.py --self-test >/dev/null 2>&1 \
      || fail "verify-claims.py --self-test failed"
    python3 -I scripts/claims/action-residuals.py --self-test >/dev/null 2>&1 \
      || fail "action-residuals.py --self-test failed"
    python3 -I scripts/ci/tests/test_verify_claims.py \
      ReadProof.test_synthesis_handles_const_anyof_parent_and_nested_objects \
      ReadProof.test_a_discovered_field_without_uuid_format_resolves >/dev/null 2>&1 \
      || fail "the synthesis tests failed"
    python3 -I scripts/verify-claims.py --check >/dev/null 2>&1 \
      || fail "verify-claims.py --check failed"
    python3 -I - <<'PY' || fail "the live sweep receipt is not in the ledger"
import json
import pathlib
ledger = json.loads(pathlib.Path("docs/evidence/claims.json").read_text(encoding="utf-8"))
actions = {row["subject"]: row for row in ledger["rows"] if row.get("kind") == "action"}
assert actions, "the ledger has no action rows"
false_rows = [name for name, row in actions.items() if row.get("verdict") == "FALSE"]
assert not false_rows, f"FALSE action rows: {false_rows}"
swept = [
    row for row in actions.values()
    if row.get("verdict") == "PROVEN"
    and str(row.get("verified_by", "")).startswith("verify-claims --actions")
    and "manifest:" in str((row.get("evidence") or {}).get("receipt", {}).get("revision", ""))
]
assert swept, "no action row carries a live-sweep receipt against the deployed manifest"
for subject in (
    "capabilities.get",
    "procedures.get",
    "process_maps.get",
    "processes.get",
    "runs.checkpoints_get",
    "trace_links.view",
    "proofs.render",
):
    row = actions.get(subject)
    assert row is not None, f"{subject}: absent from the ledger"
    assert row["verdict"] == "PROVEN", f"{subject}: expected PROVEN, got {row['verdict']} ({row.get('reason')})"
    receipt = (row.get("evidence") or {}).get("receipt") or {}
    assert 200 <= int(receipt.get("exit", 0)) < 300, f"{subject}: no 2xx receipt"
    assert receipt.get("output_sha256") == (row.get("evidence") or {}).get("sha256"), subject
residuals = json.loads(pathlib.Path("scripts/claims/action-residuals.json").read_text(encoding="utf-8"))
baseline = json.loads(pathlib.Path("scripts/claims/pre-sweep-actions.json").read_text(encoding="utf-8"))
baseline_actions = set(baseline["actions"])
rows = residuals.get("residuals") or {}
count = sum(1 for name in rows if name in baseline_actions)
assert count < 237, (
    f"the residual set restricted to the pre-sweep corpus is {count}, not below the 237 baseline"
)
PY
    run true
    ;;
  *)
    echo "FAIL: ${id:-<none>} — unknown scenario (expected RESID.1 or RESID.2)"
    exit 1
    ;;
esac
