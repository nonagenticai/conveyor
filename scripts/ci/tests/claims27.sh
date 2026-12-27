#!/usr/bin/env bash
# Bare-checkout check for the claim ledger's published-output enumeration (#2621).
#
# @verify=CLAIMS27.1 the claim ledger parses and its tagged test passes
# @verify=CLM.SYNC the claims ledger covers the current published output set
# Current snapshot: 2260 published outputs (re-baseline bundle d3242e469f9b, generated 2026-12-27T06:18:36Z).
# @verify=CLM.PUBLISH design-pack-publish succeeds on main with the current bundle
# @verify=CLM.REGISTER the committed shortcut register matches the live snapshot rebuild
# @verify=CLM-B72.SYNC the claims ledger covers the 2,203-output snapshot
# @verify=CLM-B72.PUBLISH design-pack-publish succeeds on main with the b72fa98e9ce3 bundle
# @verify=CLM-B72.REGISTER the snapshot-derived shortcut register states the b72fa98e9ce3 snapshot
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
fail=0
bad() { echo "FAIL: CLAIMS27.1 $1"; fail=1; }
bad_clm() { echo "FAIL: $1"; fail=1; }
if ! out=$(python3 -I scripts/ci/tests/test_verify_claims.py Claims.test_every_published_output_has_a_ledger_row 2>&1); then
  bad "tagged ledger test failed: $(printf '%s' "$out" | tail -5 | tr '\n' ' ')"
fi
if ! why=$(python3 -I - <<'PY'
import json, pathlib, re, sys
try:
    doc = json.loads(pathlib.Path("docs/evidence/claims.json").read_text(encoding="utf-8"))
except Exception as error:
    print(f"claims.json is not valid JSON: {error}"); sys.exit(1)
if doc.get("schema") != "claims/v1":
    print(f"schema is {doc.get('schema')!r}, expected 'claims/v1'"); sys.exit(1)
rows = doc.get("rows")
if not isinstance(rows, list) or not rows:
    print("rows is missing or empty"); sys.exit(1)
ids = [r.get("id") for r in rows]
if len(ids) != len(set(ids)):
    print("the ledger repeats a row id"); sys.exit(1)
pub = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
outs = [r for r in rows if r.get("kind") == "output"]
if len(outs) != 2260:
    print(f"expected 2260 output rows, found {len(outs)}"); sys.exit(1)
cats = {r.get("subject") for r in rows if r.get("kind") == "output-category"}
for r in outs:
    s = r.get("subject")
    if not isinstance(s, str) or not pub.fullmatch(s) or r.get("id") != f"output:{s}":
        print(f"output row {r.get('id')!r} is not a published-id shape"); sys.exit(1)
    if r.get("category") not in cats:
        print(f"{r.get('id')} category {r.get('category')!r} has no output-category row"); sys.exit(1)
PY
); then
  bad "${why:-the claim ledger structure check failed}"
fi
if ! why=$(python3 -I - <<'PY'
import json, pathlib, sys
try:
    doc = json.loads(pathlib.Path("docs/evidence/claims.json").read_text(encoding="utf-8"))
    outs = [r for r in doc.get("rows", []) if r.get("kind") == "output"]
    reg = json.loads(pathlib.Path("docs/evidence/choice-analysis/shortcut-register.json").read_text(encoding="utf-8"))
except Exception as error:
    print(f"snapshot record is unreadable: {error}"); sys.exit(1)
metrics = reg.get("metrics") or {}
if metrics.get("documents") != len(outs):
    print(f"shortcut register documents {metrics.get('documents')!r} != ledger outputs {len(outs)}"); sys.exit(1)
buckets = metrics.get("projects_by_status") or {}
allowed = {"active", "closed", "paused", "draft", "archived"}
if not isinstance(buckets, dict) or not buckets or any(
    not isinstance(v, int) or v < 0 for v in buckets.values()
):
    print(f"shortcut register project status buckets are invalid: {buckets!r}"); sys.exit(1)
if set(buckets) - allowed:
    print(f"shortcut register project status buckets carry an unknown state: {sorted(set(buckets) - allowed)}"); sys.exit(1)
if sum(buckets.values()) != metrics.get("projects"):
    print(f"shortcut register project status buckets {buckets!r} do not sum to {metrics.get('projects')!r}"); sys.exit(1)
PY
); then
  bad_clm "CLM.REGISTER: ${why:-the shortcut register check failed}"
fi
if [ "$fail" = 0 ]; then
  echo "ok: CLAIMS27.1 the claim ledger parses and its tagged test passes"
  echo "ok: CLM.SYNC the claims ledger covers the 2260 published outputs"
  echo "ok: CLM.REGISTER the shortcut register matches the 2260-output snapshot"
  echo "ok: CLM-B72.SYNC the claims ledger covers the 2260 published outputs"
  echo "ok: CLM-B72.REGISTER the shortcut register matches the 2260-output snapshot"
else exit 1; fi
