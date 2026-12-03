#!/usr/bin/env bash
# #1318: the v2 gap-ledger check is group-safe.
#
# A merge group combines several PRs, so the committed ledger's source pins can describe no
# single tree the group builds. This test proves the three acceptance scenarios without a
# 104 MB pack copy:
#   P1.1  a merge group whose committed ledger drifted passes against the built ledger
#   P1.2  the same drift on a pull_request still reds and names the changed input
#   P2.1  the push to main after the group passes with no new commit
# plus the local (no event) strict behaviour.
#
# Run: bash scripts/ci/tests/gap_ledger_group_test.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1"; }

# The pack is a build output (#1273). design-pack.sh --data builds it before this test; a
# standalone run on a fresh checkout materialises it here.
if [ ! -f docs/design/data/manifest.json ]; then
  bash scripts/ci/build-design-pack.sh
fi

# One real ledger against the materialised pack; every replay uses this file.
if python3 -I scripts/check-v2-gap-ledger.py --build --ledger "$tmp/live.json" >"$tmp/build.log" 2>&1; then
  ok "the committed pack builds a ledger"
else
  bad "the committed pack could not build a ledger"
  cat "$tmp/build.log"
  exit 1
fi

# Mutate the committed ledger the way a two-writer group leaves it: the output tree's pin
# moves and one row that no single writer authored disappears.
python3 - "$tmp/live.json" <<'PY'
import json
import sys

path = sys.argv[1]
with open(path, encoding="utf-8") as handle:
    ledger = json.load(handle)
sources = (ledger.get("generated_from") or {}).get("sources") or []
target = next(
    (entry for entry in sources if str(entry.get("path", "")).endswith("docs/design/docs")),
    None,
)
if target is None:
    raise SystemExit("the ledger records no docs/design/docs source")
sha = str(target.get("sha256") or "")
if len(sha) != 64:
    raise SystemExit(f"the recorded docs/design/docs sha is not sha256: {sha!r}")
target["sha256"] = ("0" if sha[:1] != "0" else "1") + sha[1:]
rows = ledger.get("rows") or []
drop = next((i for i, row in enumerate(rows) if row.get("kind") == "ledger"), None)
if drop is None:
    print("note: the ledger carries no ledger row to drop", file=sys.stderr)
else:
    rows.pop(drop)
ledger["rows"] = rows
with open(path, "w", encoding="utf-8") as handle:
    json.dump(ledger, handle, indent=2, ensure_ascii=False)
    handle.write("\n")
PY
ok "the committed ledger is made stale in the shape a two-writer group leaves"

run_case() {
  name="$1"; want="$2"; want_text="$3"; shift 3
  set +e
  out=$(env "$@" python3 -I scripts/check-v2-gap-ledger.py --ledger "$tmp/live.json" 2>&1)
  rc=$?
  set -e
  if [ "$rc" != "$want" ]; then
    bad "$name: exit $rc, expected $want"
    printf '%s\n' "$out" | tail -5
    return
  fi
  if ! printf '%s' "$out" | grep -qF "$want_text"; then
    bad "$name: output does not contain '$want_text'"
    printf '%s\n' "$out" | tail -5
    return
  fi
  ok "$name: exit $rc and the drift is named"
}

run_case "P1.1 merge_group" 0 "NOTE group-tolerant" GITHUB_EVENT_NAME=merge_group
run_case "P1.2 pull_request" 1 "input changed since the ledger was built: " GITHUB_EVENT_NAME=pull_request
run_case "P2.1 push" 0 "NOTE group-tolerant" GITHUB_EVENT_NAME=push

# Local runs carry no event and stay strict.
set +e
out=$(env -u GITHUB_EVENT_NAME -u GITHUB_REF python3 -I scripts/check-v2-gap-ledger.py --ledger "$tmp/live.json" 2>&1)
rc=$?
set -e
if [ "$rc" = 1 ] && printf '%s' "$out" | grep -qF "input changed since the ledger was built: "; then
  ok "local (no event): exit 1 and the drift is named"
else
  bad "local (no event): exit $rc, expected the strict drift"
  printf '%s\n' "$out" | tail -5
fi

echo "gap_ledger_group_test: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
