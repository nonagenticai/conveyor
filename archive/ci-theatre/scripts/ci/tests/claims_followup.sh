#!/usr/bin/env bash
# claims_followup.sh — the executed per-scenario proof for the #3353–#3356 follow-ups (#3461).
#
# Usage:
#   bash scripts/ci/tests/claims_followup.sh          # all three scenarios
#   bash scripts/ci/tests/claims_followup.sh FOLLOW.1.1
#
# Offline only: no gh, no network, no cargo. Every scenario reads the committed claims ledger,
# write bindings and residual set. Each id prints `ok: <ID> ...` on pass and `FAIL: <ID> ...` on
# fail; the exit is 0 only when every requested scenario passed.
#
# @verify=FOLLOW.1.1
# @verify=FOLLOW.1.2
# @verify=FOLLOW.1.3
set -uo pipefail

ROOT="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT" || exit 1

follow11() {
  python3 -I - "$ROOT" <<'PY'
import json, pathlib, sys

root = pathlib.Path(sys.argv[1])
rows = {
    row["subject"]: row
    for row in json.loads((root / "docs/evidence/claims.json").read_text())["rows"]
    if row.get("kind") == "action"
}
bindings = json.loads((root / "scripts/claims/write-bindings.json").read_text())
bound = [
    "authoring.ask", "authoring.proposal_accept", "authoring.retire", "authoring.waive",
    "erp.commitment_cancel", "erp.commitment_create", "erp.commitment_settle",
    "erp.commitment_update", "erp.contract_create", "erp.contract_update",
    "erp.party_create", "erp.party_update", "erp.payment_capture", "erp.payment_create",
    "erp.payment_refund", "erp.payment_update", "job_releases.withdraw",
    "portfolio.recommendation_set_status",
]
residual_writes = [
    "authoring.answer", "erp.contract_activate", "erp.contract_cancel", "erp.contract_close",
    "erp.delivery_accept", "erp.delivery_create", "erp.delivery_problem", "erp.delivery_reject",
    "erp.delivery_update", "erp.invoice_create", "erp.invoice_issue", "erp.invoice_pay",
    "erp.invoice_update", "erp.invoice_void", "erp.payment_cancel", "runs.abandon",
]
problems = []
for name in bound:
    row = rows.get(name)
    if row is None:
        problems.append(f"{name}: no action row in claims.json")
        continue
    evidence = row.get("evidence") or {}
    if row.get("verdict") != "PROVEN" or evidence.get("probe_id") != "write-run":
        problems.append(
            f"{name}: verdict {row.get('verdict')} probe {evidence.get('probe_id')}, expected PROVEN write-run"
        )
        continue
    if evidence.get("run_id") != "51213572169":
        problems.append(f"{name}: run_id {evidence.get('run_id')}, expected 51213572169")
    if evidence.get("revision") != "c4e32e9a20ab3ae23cd6094f93a79b73e335f3d6":
        problems.append(f"{name}: revision {evidence.get('revision')}, expected c4e32e9a20")
    if row.get("remediation_issue") is not None:
        problems.append(f"{name}: a PROVEN row still names remediation {row.get('remediation_issue')}")
for name in residual_writes:
    entry = (bindings.get("residuals") or {}).get(name)
    if not isinstance(entry, dict) or entry.get("class") not in {"write", "destructive", "spend", "send"}:
        problems.append(f"{name}: no named write-class residual in write-bindings.json")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print(f"{len(bound)} bound write/spend actions PROVEN from run 51213572169; {len(residual_writes)} write residuals named")
PY
}

follow12() {
  python3 -I - "$ROOT" <<'PY'
import json, pathlib, sys

root = pathlib.Path(sys.argv[1])
rows = {
    row["subject"]: row
    for row in json.loads((root / "docs/evidence/claims.json").read_text())["rows"]
    if row.get("kind") == "action"
}
residuals = json.loads((root / "scripts/claims/action-residuals.json").read_text())["residuals"]
reads = [
    "authoring.asset_get", "authoring.classify", "authoring.questions",
    "erp.commitment_get", "erp.commitment_list", "erp.contract_get", "erp.contract_list",
    "erp.delivery_get", "erp.delivery_list", "erp.invoice_get", "erp.invoice_list",
    "erp.party_get", "erp.party_list", "erp.payment_get", "erp.payment_list",
    "job_releases.preview_conflicts", "portfolio.recommend", "portfolio.recommendations",
]
problems = []
proven = 0
residual = 0
for name in reads:
    row = rows.get(name)
    if row is None:
        problems.append(f"{name}: no action row in claims.json")
        continue
    reason = str(row.get("reason") or "")
    if "intake sweep" in reason or "probe on next deploy" in reason:
        problems.append(f"{name}: still carries the pre-deploy intake reason: {reason[:80]}")
        continue
    if row.get("verdict") == "PROVEN":
        evidence = row.get("evidence") or {}
        if evidence.get("probe_id") != "read-proof" or not evidence.get("receipt"):
            problems.append(f"{name}: PROVEN without a read-proof receipt")
        else:
            proven += 1
        continue
    entry = residuals.get(name)
    if not isinstance(entry, dict):
        problems.append(f"{name}: UNPROVEN and not in the residual set")
        continue
    if entry.get("class") == "intake":
        problems.append(f"{name}: residual still classed intake: {entry.get('reason')}")
        continue
    if row.get("remediation_issue") != "#2997":
        problems.append(f"{name}: residual row names remediation {row.get('remediation_issue')}, expected #2997")
        continue
    measured = entry.get("class") in {"fixture", "rejected", "schema", "missing", "upstream", "broker"}
    if not measured:
        problems.append(f"{name}: residual class {entry.get('class')} is not a measured probe outcome")
        continue
    residual += 1
if problems:
    print("; ".join(problems))
    sys.exit(1)
print(f"{len(reads)} read actions measured: {proven} PROVEN with receipts, {residual} residual with measured reasons")
PY
}

follow13() {
  python3 -I scripts/claims/action-residuals.py --check || return 1
  python3 -I scripts/verify-claims.py --check || return 1
  python3 -I scripts/verify-claims.py --writes --bindings scripts/claims/write-bindings.json || return 1
  echo "residual set, claims ledger and write bindings agree; no unowned non-PROVEN action row"
}

run_id() {
  local id="$1" rc=0 log
  log="$(mktemp "${TMPDIR:-/tmp}/claims-followup.XXXXXX")"
  case "$id" in
    FOLLOW.1.1) follow11 >"$log" 2>&1 || rc=$? ;;
    FOLLOW.1.2) follow12 >"$log" 2>&1 || rc=$? ;;
    FOLLOW.1.3) follow13 >"$log" 2>&1 || rc=$? ;;
  esac
  if [ "$rc" -eq 0 ]; then
    echo "ok: $id $(head -1 "$log")"
  else
    echo "FAIL: $id — $(tail -3 "$log" | tr '\n' ' ')"
  fi
  rm -f "$log"
  return "$rc"
}

if [ -n "${1:-}" ]; then
  case "$1" in
    FOLLOW.1.1|FOLLOW.1.2|FOLLOW.1.3) run_id "$1"; exit $? ;;
    *) echo "FAIL: $1 — unknown scenario (expected FOLLOW.1.1..FOLLOW.1.3)"; exit 1 ;;
  esac
fi

overall=0
for id in FOLLOW.1.1 FOLLOW.1.2 FOLLOW.1.3; do
  run_id "$id" || overall=1
done
exit "$overall"
