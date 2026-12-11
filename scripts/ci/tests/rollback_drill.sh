#!/usr/bin/env bash
# The applier, migration and budget boundaries (#2094 REL.8).
#
# @verify=REL.8 — the rollback runs through conveyor's applier, the destructive boundary is
# exercised live, and the budget binding is decided; each records a receipt and the budget binding
# names its scope and defaults.
#
# Two arms:
#   * a tree arm (always enforced): the budget binding decision exists and names its scope and
#     defaults — docs/evidence/v4-budget-binding.md;
#   * a live arm: the applier rollback + destructive drill receipt
#     (docs/evidence/rel8-rollback-drill.json). Absent => NEEDS-LIVE (exit 3).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
# ── main's merged standalone receipts gate (#2094) ──
( cd "$(git rev-parse --show-toplevel)" && python3 -I scripts/ci/receipts_check.py rollback )
DECISION="$ROOT/docs/evidence/v4-budget-binding.md"
RECEIPT="$ROOT/docs/evidence/rel8-rollback-drill.json"

fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }
ok() { printf 'ok: %s\n' "$*"; }

# ── tree arm: the budget binding is decided, with scope and defaults named ───────────────────
[ -f "$DECISION" ] || fail "missing the budget binding decision: $DECISION"
grep -Fq 'tenant-default' "$DECISION" || fail "the budget binding does not name the tenant-default scope"
grep -Fq 'programme' "$DECISION" || fail "the budget binding does not name the programme override"
grep -Fq 'job' "$DECISION" || fail "the budget binding does not name the job override"
grep -Eq 'default value|Default value' "$DECISION" || fail "the budget binding does not name its default"
ok "budget binding decided: tenant-default with programme and job overrides"

# ── live arm: the applier rollback + destructive drill, recorded ─────────────────────────────
if [ ! -f "$RECEIPT" ]; then
  cat >&2 <<'EOF'
NEEDS-LIVE: no rollback drill receipt recorded (docs/evidence/rel8-rollback-drill.json).
Exercise, against conveyor's applier at a disposable tenant with a destructive migration card:
  * the rollback through conveyor's applier (suspended image update; measured duration <= 15 min)
  * the destructive-migration boundary, live
  * the budget binding resolving at tenant, programme and job scopes
Then record docs/evidence/rel8-rollback-drill.json with the measured rollback duration and each
receipt, and re-run this script.
EOF
  exit 3
fi

# @verify=REL.7 — the drill's measured duration is asserted against the fifteen-minute ceiling.
python3 - "$RECEIPT" <<'PY' || { echo "FAIL: the rollback drill receipt does not satisfy REL.8" >&2; exit 1; }
import json, sys
r = json.load(open(sys.argv[1]))
secs = r.get("rollback_seconds")
assert isinstance(secs, int) and 0 < secs <= 900, f"rollback not measured <= 15 min: {secs!r}"
assert r.get("applier_rollback_receipt"), "no applier rollback receipt"
assert r.get("destructive_boundary_exercised") is True, "the destructive boundary was not exercised"
budget = r.get("budget_binding", {})
for key in ("scope", "defaults"):
    assert budget.get(key), f"budget binding receipt lacks {key}"
PY
echo "rollback drill: applier rollback, destructive boundary and budget binding hold"
