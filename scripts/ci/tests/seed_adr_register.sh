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
#   @verify=PACK.1             conveyor#1641: adr-0028's source resolves in this file's checks and
#                              the register is the 33-source / 96-row pack (ADR 0029–0033 landed
#                              with #2178's accepted set, #2190; D80–D86 added the 7 spec rows,
#                              conveyor#2450; D87 (C2, #2787) adds the 63rd spec row); the ledger's due filter is proved by its own
#                              --self-test under gate-affected
#   @verify=AGPRM.5.1          the per-role prompt decision (ADR 0028) is in the seed, the check
#                              passes at 33 sources / 96 rows; the live register carried 95 rows
#                              before D87 and carries 96 after the next live publish, so the live
#                              floor stays 95, and the published pack carries it
#
# #2190 — the estate repair's scenarios; the design-pack data list (which runs this file) witnesses
# all six, and this file runs the register/ADR checks they name:
#   @verify=REPAIR.1  model-artefacts --coverage --complete records M2's determination
#   @verify=REPAIR.2  check-registers reports no adr_orphan_row over the fetched pack
#   @verify=REPAIR.3  the ratchet and the register fixtures agree the gap did not grow
#   @verify=REPAIR.4  the choice-analysis pins follow the pack's 57 dossiers / 17 summaries
#   @verify=REPAIR.5  the pack guard's builder accepts the register it derived
#   @verify=REPAIR.6  the 140-command data list exits 0 with no FAILED check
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
printf '%s\n' "$check" | grep -q "ADR sources: 33 "
printf '%s\n' "$check" | grep -q "rows: 96 (33 adr + 63 spec)"
printf '%s\n' "$check" | grep -q "check: OK"

pack="${1:-docs/design/data}"

# P4.1 — the published snapshot is a snapshot of the live store, so the live register must carry
# at least the 95 rows it carried before D87 (the 96th seed row, D87, lands on the next live
# register publish; the 7 carried narrative rows are #1481's to re-home).
"$py" - "$pack/artefacts.json" <<'PY'
import json
import sys

rows = json.load(open(sys.argv[1])).get("governed_assets", [])
adr = [row for row in rows if row.get("kind") == "adr"]
assert len(adr) >= 95, f"the live record carries {len(adr)} adr rows, fewer than the 95 seed rows"
PY

# P5.1 — over the fetched pack the checker finds every source row and every content hash:
# a missing row or a content mismatch is a failure. Bad keys are the carried set (#1481's).
reg="$("$py" -I scripts/check-registers.py --snapshot "$pack" --only adr)"
if printf '%s\n' "$reg" | grep -qE "adr_missing_row|adr_content_mismatch"; then
  echo "seed_adr_register: a missing-row or content-mismatch finding is present" >&2
  exit 1
fi
printf '%s\n' "$reg" | grep -qE '"adr_rows": [0-9]+'

echo "seed_adr_register: OK — 17 self-test checks, 96 seed rows, live adr rows >= 95, no missing/mismatch"
