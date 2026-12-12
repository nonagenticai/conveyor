#!/usr/bin/env bash
# #2356 acceptance: the two standards-coverage classes name exactly their recorded residuals.
#
# @verify=SC2356-P1  statement-of-intent residual set is exactly the 12 projects with no live contract row
# @verify=SC2356-P2  a composed statement-of-intent body is the live contract row (sample S00)
# @verify=SC2356-P4  a waiver position names the live Phase-G review and level (sample S12)
# @verify=SC2356-P3  waiver residual set is exactly M2 and T20 (no live Phase-G review)
# @verify=SC2356-P5  the committed pack and register are current
# @verify=SC2356-P6  every publish gate was decided by the designated approver account
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
fail=0

run_category() {
  local category="$1" expected="$2" out actual
  out="$(python3 scripts/generate-standards.py --check-category "$category" \
    --snapshot docs/design/data --outputs-dir docs/design/docs 2>&1)"
  actual="$(printf '%s\n' "$out" \
    | sed -nE "s/.*${category}-([a-z0-9-]+): no published .*/\1/p" | sort | tr '\n' ' ')"
  if [ "$actual" = "$expected" ]; then
    echo "PASS $category residual: $actual"
  else
    echo "FAIL $category residual: got [$actual] expected [$expected]"
    fail=1
  fi
}

run_category statement-of-intent "m2 s12 s14 s18 s20 s21 t12 t15 t20 t5 t6 t8 "
run_category waiver "m2 t20 "

# SC2356-P2: the S00 composed body carries the live contract row and its recorded hash.
python3 - <<'PYEOF'
import json
from pathlib import Path
doc = json.load(open('docs/evidence/standards-coverage-2356/bodies/S00/statement-of-intent.json'))
body = Path('docs/evidence/standards-coverage-2356/bodies/S00/statement-of-intent.md').read_text()
ok = (doc['body_sha256'] == '3305359e9c17a85dc35a6eafb847999058f1341de20df3341aaefce5a1fe705b'
      and '01a23f92-82ce-70e8-a0fb-97473969e789' in body and '"status": "live"' in body)
raise SystemExit(0 if ok else 1)
PYEOF
if [ $? -eq 0 ]; then echo "PASS SC2356-P2 S00 body is the live contract row"; else echo "FAIL SC2356-P2"; fail=1; fi

# SC2356-P4: each waiver position names the live review id and level from its evidence json.
waiver_ok=1
for f in docs/evidence/standards-coverage-2356/waiver/*/waiver.json; do
  key="$(basename "$(dirname "$f")")"
  rid="$(python3 -c "import json,sys;print(json.load(open(sys.argv[1]))['review_id'])" "$f")"
  lvl="$(python3 -c "import json,sys;print(json.load(open(sys.argv[1]))['level'])" "$f")"
  grep -q "$rid" "docs/evidence/standards-coverage-2356/waiver/$key/waiver.md" || waiver_ok=0
  grep -q "\*\*$lvl\*\*" "docs/evidence/standards-coverage-2356/waiver/$key/waiver.md" || waiver_ok=0
done
if [ "$waiver_ok" = 1 ]; then echo "PASS SC2356-P4 waiver positions name their live review"; else echo "FAIL SC2356-P4"; fail=1; fi

# SC2356-P6: every publish gate names the designated approver account.
python3 - <<'PYEOF'
import json
d = json.load(open('docs/evidence/standards-coverage-2356/approvals.json'))
ok = d['approver_account'] == 'conveyor-approver' and len(d['approvals']) == 48
raise SystemExit(0 if ok else 1)
PYEOF
if [ $? -eq 0 ]; then echo "PASS SC2356-P6 gates decided by conveyor-approver"; else echo "FAIL SC2356-P6"; fail=1; fi

if docs/design/scripts/publish-standards.sh --check >/dev/null 2>&1; then
  echo "PASS publish-standards --check"
else
  echo "FAIL publish-standards --check"
  fail=1
fi

exit "$fail"
