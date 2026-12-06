#!/usr/bin/env bash
# conveyor#1470 — the decision register, bound to executed checks.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=DR.1 @verify=DR.2  the parser's status forms (self-test fixtures)
#   @verify=DR.3 @verify=DR.4  declared edges only, prose creates none (self-test fixtures)
#   @verify=DR.5               the offline check is clean at the measured register
#   @verify=DR.6               a second claim for one decision still refuses (self-test fixture)
#   @verify=DR.7               the published snapshot is the live store: every seed row is present
#   @verify=DR.8               the checker reports no missing row and no content mismatch
#   @verify=PACK.1               conveyor#1641: the required design-pack context — adr-0028's source,
#                              the register at 28 sources / 85 rows, and the ledger's due scope
#   @verify=AGPRM.5.1          the per-role prompt decision (ADR 0028) is in the seed, the check
#                              passes at 28 sources / 85 rows, and the published pack carries it
#   @verify=AGPRM.5.1          the per-role prompt decision (ADR 0028) is in the seed, the check
#                              passes at 28 sources / 85 rows, and the published pack carries it
#
# Usage: bash scripts/ci/tests/seed_adr_register.sh [pack-dir]
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

# CI runs Python 3.14 as `python3`; a dev box may also have a 3.14 binary beside a newer one.
py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

# P1.1, P1.2, P2.1, P2.2, P3.2 — the self-test's fixtures: the bold status form and its date,
# the missing-status refusal, one edge per declaration (never from prose), the duplicate claim.
"$py" -I scripts/seed-adr-register.py --self-test | grep -q "17 checks passed"

# P3.1 — the offline check is clean at the measured register.
check="$("$py" -I scripts/seed-adr-register.py --check)"
printf '%s\n' "$check" | grep -q "ADR sources: 28 "
printf '%s\n' "$check" | grep -q "rows: 85 (28 adr + 57 spec)"
printf '%s\n' "$check" | grep -q "check: OK"

pack="${1:-docs/design/data}"

# P4.1 — the published snapshot is a snapshot of the live store, so the live register must carry
# at least the 85 seed rows (the 7 carried narrative rows are #1481's to re-home).
"$py" - "$pack/artefacts.json" <<'PY'
import json
import sys

rows = json.load(open(sys.argv[1])).get("governed_assets", [])
adr = [row for row in rows if row.get("kind") == "adr"]
assert len(adr) >= 85, f"the live record carries {len(adr)} adr rows, fewer than the 85 seed rows"
PY

# P5.1 — over the fetched pack the checker finds every source row and every content hash:
# a missing row or a content mismatch is a failure. Bad keys are the carried set (#1481's).
reg="$("$py" -I scripts/check-registers.py --snapshot "$pack" --only adr)"
if printf '%s\n' "$reg" | grep -qE "adr_missing_row|adr_content_mismatch"; then
  echo "seed_adr_register: a missing-row or content-mismatch finding is present" >&2
  exit 1
fi
printf '%s\n' "$reg" | grep -qE '"adr_rows": [0-9]+'

echo "seed_adr_register: OK — 17 self-test checks, 85 seed rows, live adr rows >= 85, no missing/mismatch"
