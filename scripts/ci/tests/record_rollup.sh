#!/usr/bin/env bash
# conveyor#2497 — RECORD-CLAIMS chunk acceptance harness.
#
# One scenario per RUP-RECORD id:
#   RUP-RECORD.1 project acceptance receipts      -> every manifest has a receipt verdict or HONEST-EMPTY
#   RUP-RECORD.2 re-derived rows and feeds        -> every active projection has a receipt or is named HONEST-EMPTY, coverage agrees, no false proven
#   RUP-RECORD.3 residual action claims           -> action-residuals check + self-test + fixture suite
#   RUP-RECORD.4 governed re-authoring path       -> reauthor_outputs + decide/publish reauth suites
#   RUP-RECORD.5 claims ledger + snapshot         -> test_verify_claims.py (existing suite; also the DoD command)
#   RUP-RECORD.6 record surfaces after rebase     -> claims feed + claims-feed fixtures
#
# Usage: bash scripts/ci/tests/record_rollup.sh [RUP-RECORD.1|...|RUP-RECORD.6]
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|RUP-RECORD.1|RUP-RECORD.2|RUP-RECORD.3|RUP-RECORD.4|RUP-RECORD.5|RUP-RECORD.6) ;;
  *) echo "record_rollup: unknown scenario $only" >&2; exit 2 ;;
esac

fail=0
runs() { [ -z "$only" ] || [ "$only" = "$1" ]; }
step() {
  local id="$1"; shift
  if ! runs "$id"; then return 0; fi
  if "$@"; then echo "ok: $id"; else echo "FAIL: $id"; fail=1; fi
}

check_receipts() {
  python3 -I - <<'PY'
import json
import pathlib
import sys

root = pathlib.Path(".")
keys = sorted(p.stem for p in (root / "acceptance" / "programme").glob("*.toml"))
problems = []
for key in keys:
    receipt_path = root / "docs" / "evidence" / "rework" / f"{key}.json"
    if not receipt_path.is_file():
        problems.append(f"{key}: HONEST-EMPTY (no receipt; manifest cannot run)")
        continue
    try:
        receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001
        problems.append(f"{key}: unreadable receipt ({exc})")
        continue
    if receipt.get("verdict") not in {"green", "red"}:
        problems.append(f"{key}: receipt lacks a verdict")
    if receipt.get("verdict") == "green" and receipt.get("failures"):
        problems.append(f"{key}: green receipt carries failures")
if problems:
    for problem in problems:
        print("FAIL:", problem)
    sys.exit(1)
if len(keys) < 56:
    print(f"only {len(keys)} acceptance manifests found")
    sys.exit(1)
PY
}
step RUP-RECORD.1 check_receipts

check_rows() {
  python3 -I - <<'PY'
import json
import pathlib
import sys

root = pathlib.Path(".")
snapshot = json.loads((root / "docs" / "design" / "data" / "programme.json").read_text(encoding="utf-8"))
rows = snapshot.get("projects", [])
active = [row for row in rows if row.get("status") == "active"]
problems = []
honest = []
if not active:
    problems.append("no active project rows found")
keys = [row.get("key") for row in active]
if len(keys) != len(set(keys)):
    problems.append("duplicate active project key")
for row in active:
    key = row.get("key")
    receipt_path = root / "docs" / "evidence" / "rework" / f"{key}.json"
    if not receipt_path.is_file():
        honest.append(key)
        continue
    receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    if receipt.get("verdict") == "green" and receipt.get("failures"):
        problems.append(f"{key}: falsely marked proven with failures")
if honest and len(honest) * 2 > len(active):
    problems.append(
        f"too many HONEST-EMPTY rows: {len(honest)} of {len(active)} active"
    )
for key in honest:
    print(f"HONEST-EMPTY: {key} has no manifest receipt (named, not proven)")
if problems:
    for problem in problems:
        print("FAIL:", problem)
    sys.exit(1)
PY
  [ $? -eq 0 ] || return 1
  python3 scripts/build-coverage.py --check >/dev/null
}
step RUP-RECORD.2 check_rows

check_residuals() {
  python3 -I scripts/claims/action-residuals.py --self-test >/dev/null \
    && python3 -I scripts/claims/action-residuals.py --check >/dev/null \
    && python3 -I scripts/ci/tests/test_action_residuals.py >/dev/null
}
step RUP-RECORD.3 check_residuals

check_reauthor() {
  bash scripts/ci/tests/reauthor_outputs.sh >/dev/null \
    && python3 -I scripts/ci/tests/test_reauthor_outputs.py >/dev/null \
    && python3 -I scripts/ci/tests/test_decide_gates.py >/dev/null \
    && python3 -I scripts/ci/tests/test_publish_reauth.py >/dev/null
}
step RUP-RECORD.4 check_reauthor

check_ledger() {
  python3 -I scripts/ci/tests/test_verify_claims.py >/dev/null
}
step RUP-RECORD.5 check_ledger

check_surfaces() {
  python3 -I scripts/ci/check-claims-feed.py >/dev/null \
    && python3 -I scripts/ci/tests/test_claims_feed.py >/dev/null
}
step RUP-RECORD.6 check_surfaces

[ "$fail" -eq 0 ] || exit 1
echo "record_rollup: OK"
