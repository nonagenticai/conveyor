#!/usr/bin/env bash
# S07's properties (a)–(g) proven on a recorded run (#2094 REL.5).
#
# @verify=REL.5 — S07's properties (a)–(g) are proven on a recorded run, the §5.6 decision is
# written, and the §10.3 reference is corrected.
#
# This is the executable check over S07's acceptance receipt. The run itself needs a clean
# conveyor-e2e environment at the S07 baseline and the three `search_eval` invocations — a live leg
# the CI gate does not hold. When the receipt is present the script asserts every property; when it
# is absent it reports NEEDS-LIVE and exits 3 (not 1: nothing is broken, the run is owed).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
# ── main's merged standalone receipts gate (#2094) ──
( cd "$(git rev-parse --show-toplevel)" && python3 -I scripts/ci/receipts_check.py programme )
RECEIPT="$ROOT/docs/evidence/rel5-s07-acceptance.json"

if [ ! -f "$RECEIPT" ]; then
  cat >&2 <<'EOF'
NEEDS-LIVE: no S07 acceptance receipt recorded (docs/evidence/rel5-s07-acceptance.json).
Produce it on a clean conveyor-e2e environment at the S07 baseline:
  * cargo test -p conveyor-api --test integration search_eval:: -- --ignored --nocapture   (three invocations)
  * the S07 acceptance run over acceptance/programme (properties a–g)
  * write the §5.6 search-and-eval decision and correct the §10.3 reference
Then record docs/evidence/rel5-s07-acceptance.json with properties a–g, the decision and the
corrected reference, and re-run this script.
EOF
  exit 3
fi

python3 - "$RECEIPT" <<'PY' || { echo "FAIL: the S07 receipt does not satisfy REL.5" >&2; exit 1; }
import json, sys
r = json.load(open(sys.argv[1]))
assert r.get("project") == "S07", r.get("project")
props = r.get("properties", {})
missing = [p for p in "abcdefg" if props.get(p) is not True]
assert not missing, f"properties not proven: {missing}"
assert r.get("decision_5_6"), "the §5.6 decision is not written"
assert r.get("reference_10_3_corrected") is True, "the §10.3 reference is not corrected"
PY
echo "S07 acceptance: properties (a)-(g), the §5.6 decision and the §10.3 correction hold"
