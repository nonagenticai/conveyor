#!/usr/bin/env bash
# claims_owner.sh — the executed per-scenario proof for the claims record fix (#2998).
#
# Usage:
#   bash scripts/ci/tests/claims_owner.sh DRIFT.1
#   bash scripts/ci/tests/claims_owner.sh DRIFT.2
#
# scenario_attest.py runs this harness for the Verify: lines in the issue body and reads its
# `ok: <ID>` / `FAIL: <ID>` lines. Each id runs the real offline check and exits non-zero unless
# it passed.
#
# @verify=DRIFT.1
# @verify=DRIFT.2
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT" || exit 1

id="${1:-}"

run() {
  local log rc=0
  log="$(mktemp "${TMPDIR:-/tmp}/claims-owner.XXXXXX")"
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
  DRIFT.1)
    # Build the claims feed from the ledger, check every non-PROVEN row resolves to an OPEN unit,
    # and prove the remediation map and the ledger name the standing owner #2997.
    python3 scripts/build-coverage.py >/dev/null 2>&1 || {
      echo "FAIL: DRIFT.1 — build-coverage.py failed"
      exit 1
    }
    python3 -I scripts/ci/check-claims-feed.py >/dev/null 2>&1 || {
      echo "FAIL: DRIFT.1 — check-claims-feed.py failed"
      exit 1
    }
    python3 -I scripts/claims/action-residuals.py --check >/dev/null 2>&1 || {
      echo "FAIL: DRIFT.1 — action-residuals.py --check failed"
      exit 1
    }
    python3 - "$ROOT" >/dev/null 2>&1 <<'PY' || {
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
mapping = json.loads((root / "scripts/claims/remediation-map.json").read_text())
assert mapping["by_kind"]["action"] == "#2997", mapping["by_kind"]
assert mapping["by_kind"]["screen"] == "#2997", mapping["by_kind"]
ledger = json.loads((root / "docs/evidence/claims.json").read_text())
for row in ledger["rows"]:
    if row.get("kind") not in ("action", "screen"):
        continue
    if row.get("verdict") == "PROVEN" or (
        row.get("kind") == "action" and row.get("verdict") == "HONEST-EMPTY"
    ):
        continue
    assert row.get("remediation_issue") == "#2997", (row["id"], row.get("remediation_issue"))
PY
      echo "FAIL: DRIFT.1 — remediation map or ledger row does not name #2997"
      exit 1
    }
    run true
    ;;
  DRIFT.2)
    # Prove the recorded live screen evidence is shape-valid and every screen row carries its
    # probe record; the claims ledger remains internally consistent.
    for script in \
      "scripts/ci/tests/claim_screens_inventory.py --controls" \
      "scripts/ci/tests/claim_screens_inventory.py --self-test" \
      "scripts/verify-claims.py --check"; do
      # shellcheck disable=SC2086
      python3 -I $script >/dev/null 2>&1 || {
        echo "FAIL: DRIFT.2 — $script failed"
        exit 1
      }
    done
    python3 - "$ROOT" >/dev/null 2>&1 <<'PY' || {
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
evidence = json.loads((root / "docs/evidence/claim-screens/screens.json").read_text())
assert evidence.get("signed_in") is True, "the probe did not reach a signed-in console"
screens = {item["key"]: item for item in evidence.get("screens", [])}
ledger = json.loads((root / "docs/evidence/claims.json").read_text())
rows = [row for row in ledger["rows"] if row.get("kind") == "screen"]
assert len(screens) == len(rows) and rows, (len(screens), len(rows))
for row in rows:
    assert row["subject"] in screens, f"{row['id']} has no probe record"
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
PY
      echo "FAIL: DRIFT.2 — screen evidence incomplete or a PROVEN row lacks 2xx/matched revision"
      exit 1
    }
    run true
    ;;
  *)
    echo "FAIL: ${id:-<none>} — unknown scenario (expected DRIFT.1 or DRIFT.2)"
    exit 1
    ;;
esac
