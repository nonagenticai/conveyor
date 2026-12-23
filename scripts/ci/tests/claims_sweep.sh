#!/usr/bin/env bash
# claims_sweep.sh — the executed per-scenario proof for the live claims sweep (#3062).
#
# Usage:
#   bash scripts/ci/tests/claims_sweep.sh CLAIMSWEEP.1
#   bash scripts/ci/tests/claims_sweep.sh CLAIMSWEEP.2
#   bash scripts/ci/tests/claims_sweep.sh CLAIMSWEEP.3
#
# scenario_attest.py runs this harness for the Verify: lines in the issue body and reads its
# `ok: <ID>` / `FAIL: <ID>` lines. Each id runs the real offline check and exits non-zero unless
# it passed.
#
# @verify=CLAIMSWEEP.1
# @verify=CLAIMSWEEP.2
# @verify=CLAIMSWEEP.3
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
  log="$(mktemp "${TMPDIR:-/tmp}/claims-sweep.XXXXXX")"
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
  CLAIMSWEEP.1)
    # The deployed action manifest was swept: rows carry a live-sweep receipt against a manifest
    # newer than the 2026-12-17 sweep, no action row is FALSE, and the previously unprobed
    # compliance/governance reads are measured.
    python3 -I scripts/verify-claims.py --check >/dev/null 2>&1 \
      || fail "verify-claims.py --check refused the ledger"
    python3 - <<'PY' || fail "the live sweep receipt is not in the ledger"
import json
import pathlib
ledger = json.loads(pathlib.Path("docs/evidence/claims.json").read_text(encoding="utf-8"))
actions = {row["subject"]: row for row in ledger["rows"] if row.get("kind") == "action"}
assert actions, "the ledger has no action rows"
false_rows = sorted(name for name, row in actions.items() if row.get("verdict") == "FALSE")
assert not false_rows, f"FALSE action rows: {false_rows}"
PRIOR = "2026-12-17T16:13:27"
swept = []
for row in actions.values():
    receipt = (row.get("evidence") or {}).get("receipt") or {}
    revision = str(receipt.get("revision") or "")
    if "manifest:" in revision and revision.split("manifest:", 1)[1] > PRIOR:
        swept.append(row)
assert len(swept) >= 300, f"only {len(swept)} action rows carry a live-sweep receipt after {PRIOR}"
for row in swept:
    assert row.get("verified_by") == "verify-claims --actions (read proof)", row["subject"]
    receipt = row["evidence"]["receipt"]
    assert receipt.get("output_sha256") == row["evidence"].get("sha256"), row["subject"]
    if row.get("verdict") == "PROVEN":
        assert 200 <= int(receipt.get("exit", 0)) < 300, row["subject"]
expected_proven = (
    "compliance.assessments_list",
    "compliance.capa_list",
    "compliance.controls_list",
    "compliance.dashboard",
    "compliance.exceptions_list",
    "compliance.findings_list",
    "compliance.obligations_list",
    "governance.dashboard",
    "governance.policies_list",
)
for name in expected_proven:
    row = actions.get(name)
    assert row is not None, f"{name}: absent from the ledger"
    assert row["verdict"] == "PROVEN", f"{name}: expected PROVEN, got {row['verdict']} ({row.get('reason')})"
    receipt = (row.get("evidence") or {}).get("receipt") or {}
    assert 200 <= int(receipt.get("exit", 0)) < 300, f"{name}: no 2xx receipt"
PY
    run true
    ;;
  CLAIMSWEEP.2)
    # The residual set and write-binding map regenerate from the re-swept ledger and every
    # non-PROVEN action and screen row names the standing owner #2997; the claims feed checks.
    python3 -I scripts/claims/action-residuals.py --check >/dev/null 2>&1 \
      || fail "action-residuals.py --check refused the residual set"
    python3 -I scripts/claims/action-residuals.py --self-test >/dev/null 2>&1 \
      || fail "action-residuals.py --self-test failed"
    python3 -I scripts/claims/generate-write-bindings.py --check >/dev/null 2>&1 \
      || fail "generate-write-bindings.py --check did not reproduce"
    writes_out="$(python3 -I scripts/verify-claims.py --writes --bindings scripts/claims/write-bindings.json 2>&1)" \
      || fail "verify-claims.py --writes failed"
    printf '%s\n' "$writes_out" | grep -q "unbound 0" \
      || fail "verify-claims.py --writes did not report unbound 0: $writes_out"
    python3 scripts/build-coverage.py >/dev/null 2>&1 \
      || fail "build-coverage.py failed"
    python3 -I scripts/ci/check-claims-feed.py >/dev/null 2>&1 \
      || fail "check-claims-feed.py refused the claims feed"
    python3 - <<'PY' || fail "residual ownership or class after the sweep is not exact"
import json
import pathlib
ledger = json.loads(pathlib.Path("docs/evidence/claims.json").read_text(encoding="utf-8"))
for row in ledger["rows"]:
    if row.get("kind") not in ("action", "screen"):
        continue
    if row.get("verdict") == "PROVEN" or (
        row.get("kind") == "action" and row.get("verdict") == "HONEST-EMPTY"
    ):
        continue
    assert row.get("remediation_issue") == "#2997", (row["id"], row.get("remediation_issue"))
residuals = json.loads(pathlib.Path("scripts/claims/action-residuals.json").read_text(encoding="utf-8"))
entries = residuals.get("residuals") or {}
assert entries, "the residual set is empty"
assert not any(entry.get("class") == "intake" for entry in entries.values()), "deploy-lag intake rows remain"
assert len(entries) <= 172, f"the residual set grew to {len(entries)} (baseline 172: 154 + the 18 actions the agent-platform adoption lane added on 2026-12-22)"
for name, entry in entries.items():
    assert entry.get("class") and entry.get("reason") and entry.get("owner") and entry.get("review_at"), name
PY
    run true
    ;;
  CLAIMSWEEP.3)
    # The signed-in screen probe covers every destination the page map declares, the evidence
    # and ledger rows agree, and every non-PROVEN screen row names #2997.
    python3 -I scripts/ci/tests/claim_screens_inventory.py --controls >/dev/null 2>&1 \
      || fail "claim_screens_inventory.py --controls failed"
    python3 -I scripts/ci/tests/claim_screens_inventory.py --self-test >/dev/null 2>&1 \
      || fail "claim_screens_inventory.py --self-test failed"
    python3 - <<'PY' || fail "screen evidence and ledger rows disagree"
import json
import pathlib
evidence = json.loads(pathlib.Path("docs/evidence/claim-screens/screens.json").read_text(encoding="utf-8"))
assert evidence.get("signed_in") is True, "the probe did not reach a signed-in console"
probed = {item["key"]: item for item in evidence.get("screens", [])}
ledger = json.loads(pathlib.Path("docs/evidence/claims.json").read_text(encoding="utf-8"))
rows = [row for row in ledger["rows"] if row.get("kind") == "screen"]
assert len(probed) == len(rows) and rows, (len(probed), len(rows))
for row in rows:
    screen = probed.get(row["subject"])
    assert screen is not None, f"{row['id']} has no probe record"
    detail = (row.get("evidence") or {}).get("detail") or {}
    assert detail.get("signed_in") is True, f"{row['id']} evidence is not signed in"
    if row.get("verdict") == "PROVEN":
        controls = detail.get("controls_exercised") or {}
        exercised = [c for c in controls.get("exercised") or [] if c.get("api_ok")]
        snapshot = bool(
            detail.get("snapshot_declared")
            and detail.get("snapshot_revision")
            and detail.get("served_revision")
            and detail.get("snapshot_revision") == detail.get("served_revision")
        )
        assert exercised or snapshot, f"{row['id']} is PROVEN without 2xx control or matched revision"
    else:
        assert row.get("remediation_issue") == "#2997", row["id"]
for key in ("governance", "proofs", "risk"):
    row = next((item for item in rows if item["subject"] == key), None)
    assert row is not None, f"screen:{key} has no ledger row"
    assert row["verdict"] == "PROVEN", f"screen:{key} is {row['verdict']} ({row.get('reason')})"
PY
    run true
    ;;
  *)
    echo "FAIL: ${id:-<none>} — unknown scenario (expected CLAIMSWEEP.1, CLAIMSWEEP.2 or CLAIMSWEEP.3)"
    exit 1
    ;;
esac
