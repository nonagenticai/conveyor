#!/usr/bin/env bash
# conveyor#4349 — second ready-batch closure evidence and the RUP-RECORD.2 relation fix.
#
# One scenario per id. Run from anywhere in the repository:
#   bash scripts/ci/tests/ready_batch_2026_12_28.sh READYBATCH.1
#   bash scripts/ci/tests/ready_batch_2026_12_28.sh READYBATCH.2
#   bash scripts/ci/tests/ready_batch_2026_12_28.sh READYBATCH.3
#
# Reads committed files only: no network, no clock, no database, no cargo compile.
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=READYBATCH.1 the closure manifest names the 26 delivered units, each with at least one
#                 evidence record whose source path exists at HEAD and a non-empty result, and no
#                 unit appears in both the delivered and the left-open sets.
# @verify=READYBATCH.2 the T17 live-act split matches s30-p-series-results.json (12 updated
#                 delivered, 6 live-pending left open), the standing set is #2997 #3064 #3066
#                 #3067 #3068 #3069 and every left-open entry carries a non-empty reason.
# @verify=READYBATCH.3 the RUP-RECORD.2 check_rows source carries no hard-coded active-project
#                 count; its extracted check accepts a three-active-project fixture with named
#                 receipts and HONEST-EMPTY rows, and refuses a green receipt carrying failures.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|READYBATCH.1|READYBATCH.2|READYBATCH.3) ;;
  *) echo "ready_batch_2026_12_28: unknown scenario: $only" >&2; exit 2 ;;
esac

fail=0
runs() { [ -z "$only" ] || [ "$only" = "$1" ]; }
step() {
  local id="$1"; shift
  if ! runs "$id"; then return 0; fi
  if "$@"; then echo "ok: $id"; else echo "FAIL: $id"; fail=1; fi
}

check_manifest() {
  python3 -I - <<'PY'
import json
import pathlib
import sys

root = pathlib.Path(".")
manifest_path = root / "docs" / "evidence" / "ready-batch-2026-12-28" / "closure-evidence.json"
if not manifest_path.is_file():
    print("FAIL: closure-evidence.json is missing")
    sys.exit(1)
doc = json.loads(manifest_path.read_text(encoding="utf-8"))
problems = []
if doc.get("schema") != "ready-batch-closure/v1":
    problems.append(f"schema is {doc.get('schema')!r}")
if doc.get("issue") != 4349:
    problems.append(f"issue is {doc.get('issue')!r}")
base = doc.get("base") or {}
if base.get("sha") != "42b90472eede4a5f18344fdb8b444dd255d162db":
    problems.append(f"base.sha is {base.get('sha')!r}")
delivered = doc.get("delivered") or []
if len(delivered) != 26:
    problems.append(f"expected 26 delivered units, found {len(delivered)}")
delivered_issues = [row.get("issue") for row in delivered]
if len(delivered_issues) != len(set(delivered_issues)):
    problems.append("duplicate delivered issue")
for row in delivered:
    issue = row.get("issue")
    evidence = row.get("evidence") or []
    if not evidence:
        problems.append(f"#{issue} has no evidence record")
        continue
    for item in evidence:
        source = str(item.get("source") or "")
        result = str(item.get("result") or "").strip()
        if not source or not (root / source).is_file():
            problems.append(f"#{issue}: evidence source missing: {source!r}")
        if not result:
            problems.append(f"#{issue}: evidence result is empty for {source!r}")
left_open = doc.get("left_open") or {}
left_issues = []
for group in ("standing", "live_pending", "needs_work"):
    for row in left_open.get(group) or []:
        left_issues.append(row.get("issue"))
if len(left_issues) != len(set(left_issues)):
    problems.append("duplicate left-open issue")
overlap = sorted(set(delivered_issues) & set(left_issues))
if overlap:
    problems.append(f"issues in both delivered and left-open: {overlap}")
if problems:
    for problem in problems:
        print("FAIL:", problem)
    sys.exit(1)
print(f"closure manifest: {len(delivered)} delivered, {len(left_issues)} left open; sources exist at HEAD")
PY
}

check_split() {
  python3 -I - <<'PY'
import json
import pathlib
import sys

root = pathlib.Path(".")
s30 = json.loads((root / "docs" / "evidence" / "architecture-buildout" / "session-30-live-acts-2026-12-25" / "s30-p-series-results.json").read_text(encoding="utf-8"))
results = s30.get("results") or []
updated = {int(row["issue"]) for row in results if row.get("status") == "updated"}
pending = {int(row["issue"]) for row in results if row.get("status") == "live-pending"}
problems = []
if len(updated) != 12:
    problems.append(f"expected 12 updated refactors in s30 results, found {len(updated)}")
if len(pending) != 6:
    problems.append(f"expected 6 live-pending refactors in s30 results, found {len(pending)}")
doc = json.loads((root / "docs" / "evidence" / "ready-batch-2026-12-28" / "closure-evidence.json").read_text(encoding="utf-8"))
delivered = {int(row["issue"]) for row in doc.get("delivered") or []}
if not updated <= delivered:
    problems.append(f"updated refactors not delivered: {sorted(updated - delivered)}")
if (delivered & (updated | pending)) != updated:
    problems.append("delivered set does not carry exactly the updated T17 refactors")
left_open = doc.get("left_open") or {}
pending_left = {int(row["issue"]) for row in left_open.get("live_pending") or []}
if pending_left != pending:
    problems.append(f"live_pending left-open set differs from s30: {sorted(pending_left ^ pending)}")
standing = {int(row["issue"]) for row in left_open.get("standing") or []}
expected_standing = {2997, 3064, 3066, 3067, 3068, 3069}
if standing != expected_standing:
    problems.append(f"standing set is {sorted(standing)}, expected {sorted(expected_standing)}")
for group in ("standing", "live_pending", "needs_work"):
    for row in left_open.get(group) or []:
        if not str(row.get("reason") or "").strip():
            problems.append(f"#{row.get('issue')} has no left-open reason")
if problems:
    for problem in problems:
        print("FAIL:", problem)
    sys.exit(1)
print(f"T17 split: {len(updated)} delivered, {len(pending)} live-pending; standing carriers: {len(standing)}")
PY
}

check_rollup_fix() {
  local script="scripts/ci/tests/record_rollup.sh"
  if grep -qE 'expected [0-9]+ active|len\(active\) != [0-9]+|len\(honest\) > [0-9]+' "$script"; then
    echo "FAIL: $script still carries a hard-coded active-project count" >&2
    return 1
  fi
  local tmp snippet
  tmp="$(mktemp -d)" || return 1
  snippet="$tmp/check_rows.py"
  awk '
    /^check_rows\(\) \{/ { in_fn = 1 }
    in_fn && /<<.PY.$/ { in_py = 1; next }
    in_fn && in_py && /^PY$/ { in_py = 0; in_fn = 0 }
    in_fn && in_py { print }
  ' "$script" > "$snippet"
  if [ ! -s "$snippet" ]; then
    echo "FAIL: could not extract the check_rows python block from $script" >&2
    rm -rf "$tmp"
    return 1
  fi
  mkdir -p "$tmp/good/docs/design/data" "$tmp/good/docs/evidence/rework" \
           "$tmp/bad/docs/design/data" "$tmp/bad/docs/evidence/rework"
  for dir in good bad; do
    printf '{"projects":[{"key":"A","status":"active"},{"key":"B","status":"active"},{"key":"C","status":"active"}]}\n' \
      > "$tmp/$dir/docs/design/data/programme.json"
    printf '{"verdict":"red","failures":["probe failed"]}\n' \
      > "$tmp/$dir/docs/evidence/rework/B.json"
  done
  printf '{"verdict":"green","failures":[]}\n' > "$tmp/good/docs/evidence/rework/A.json"
  printf '{"verdict":"green","failures":["broken"]}\n' > "$tmp/bad/docs/evidence/rework/A.json"
  local out rc
  out="$(cd "$tmp/good" && python3 -I "$snippet" 2>&1)"; rc=$?
  if [ "$rc" -ne 0 ] || ! printf '%s' "$out" | grep -q 'HONEST-EMPTY: C'; then
    echo "FAIL: good fixture refused (rc=$rc): $out" >&2
    rm -rf "$tmp"
    return 1
  fi
  out="$(cd "$tmp/bad" && python3 -I "$snippet" 2>&1)"; rc=$?
  if [ "$rc" -eq 0 ] || ! printf '%s' "$out" | grep -q 'falsely marked proven with failures'; then
    echo "FAIL: false-proven fixture accepted (rc=$rc): $out" >&2
    rm -rf "$tmp"
    return 1
  fi
  rm -rf "$tmp"
  return 0
}

step READYBATCH.1 check_manifest
step READYBATCH.2 check_split
step READYBATCH.3 check_rollup_fix

exit "$fail"
