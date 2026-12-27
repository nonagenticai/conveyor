#!/usr/bin/env bash
# route_pr_bases.sh — offline matrix for scripts/ci/route_pr_bases.py
#
#   @verify=RPB.1 a wp/ PR is routed to project/<KEY>, a project/ PR to its tranche branch, a
#                  tranche/ or legacy issue/ PR to main, and a PR already on its expected base is ok
#   @verify=RPB.2 an expected base branch absent from the remote refs is refused, never routed
#   @verify=RPB.3 a project with no tranche is skipped with a named reason; an unknown head shape
#                  is skipped
#
# Offline: fixture PRs, record and refs under a temp directory; no gh or git call.
# Usage: bash scripts/ci/tests/route_pr_bases.sh [RPB.1|RPB.2|RPB.3|all]
set -euo pipefail

ID="${1:-all}"
case "$ID" in
  RPB.1|RPB.2|RPB.3|all) ;;
  *) echo "usage: $0 [RPB.1|RPB.2|RPB.3|all]" >&2; exit 2 ;;
esac
want() { [ "$ID" = "all" ] || [ "$ID" = "$1" ]; }

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
TOOL="$ROOT/scripts/ci/route_pr_bases.py"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/route-pr-bases.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

mkdir -p "$tmp/snap"
cat > "$tmp/snap/msp.json" <<'JSON'
{"tranches": [{"number": 0, "name": "Tranche 0", "state": "planned"}]}
JSON
cat > "$tmp/snap/programme.json" <<'JSON'
{"projects": [
  {"key": "P0", "name": "zero", "meta": {"tranche": 0}},
  {"key": "ORPHAN", "name": "no tranche", "meta": {"tranche": null}}
]}
JSON
cat > "$tmp/plan.json" <<'JSON'
{"tranches": [{"number": 0, "name": "Tranche 0"}], "projects": []}
JSON
cat > "$tmp/prs.json" <<'JSON'
[
 {"number": 1, "headRefName": "wp/P0-abcdef12-fix-thing", "baseRefName": "main"},
 {"number": 2, "headRefName": "project/P0", "baseRefName": "main"},
 {"number": 3, "headRefName": "tranche/0-tranche-0", "baseRefName": "main"},
 {"number": 4, "headRefName": "issue/3338-fix", "baseRefName": "main"},
 {"number": 5, "headRefName": "wp/P0-abcdef12-other", "baseRefName": "project/P0"}
]
JSON
cat > "$tmp/refs-full.txt" <<'REFS'
1111111111111111111111111111111111111111	refs/heads/main
1111111111111111111111111111111111111111	refs/heads/tranche/0-tranche-0
1111111111111111111111111111111111111111	refs/heads/project/P0
REFS
printf '%s\n' "1111111111111111111111111111111111111111	refs/heads/main" > "$tmp/refs-main-only.txt"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# ── RPB.1: expected bases ────────────────────────────────────────────────────────────────────
if want RPB.1; then
  rc=0
  out="$(python3 -I "$TOOL" --record "$tmp/snap" --plan "$tmp/plan.json" --prs "$tmp/prs.json" --refs "$tmp/refs-full.txt" --json 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "RPB.1 exited $rc: $out"
  elif ! printf '%s' "$out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
by = {r["number"]: r for r in d["rows"]}
assert by[1]["expected"] == "project/P0" and by[1]["action"] == "route", by[1]
assert by[2]["expected"] == "tranche/0-tranche-0" and by[2]["action"] == "route", by[2]
assert by[3]["expected"] == "main" and by[3]["action"] == "ok", by[3]
assert by[4]["expected"] == "main" and by[4]["action"] == "ok", by[4]
assert by[5]["expected"] == "project/P0" and by[5]["action"] == "ok", by[5]
assert {r["number"] for r in d["route"]} == {1, 2}, d["route"]
'; then
    bad "RPB.1 wrong plan: $out"
  else
    ok "RPB.1 each PR head shape routes to its expected base"
  fi
fi

# ── RPB.2: absent expected base is refused ───────────────────────────────────────────────────
if want RPB.2; then
  rc=0
  out="$(python3 -I "$TOOL" --record "$tmp/snap" --plan "$tmp/plan.json" --prs "$tmp/prs.json" --refs "$tmp/refs-main-only.txt" --json 2>&1)" || rc=$?
  if [ "$rc" -ne 1 ]; then
    bad "RPB.2 exited $rc (want 1): $out"
  elif ! printf '%s' "$out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
by = {r["number"]: r for r in d["rows"]}
assert by[1]["action"] == "refused" and "does not exist" in by[1]["reason"], by[1]
assert by[2]["action"] == "refused", by[2]
assert d["route"] == [], d["route"]
'; then
    bad "RPB.2 wrong refusal: $out"
  else
    ok "RPB.2 an expected base branch absent from the remote is refused"
  fi
fi

# ── RPB.3: no-tranche project and unknown head are skipped ───────────────────────────────────
if want RPB.3; then
  cat > "$tmp/prs-skip.json" <<'JSON'
[
 {"number": 10, "headRefName": "project/ORPHAN", "baseRefName": "main"},
 {"number": 11, "headRefName": "lane/architecture-buildout", "baseRefName": "main"}
]
JSON
  rc=0
  out="$(python3 -I "$TOOL" --record "$tmp/snap" --plan "$tmp/plan.json" --prs "$tmp/prs-skip.json" --refs "$tmp/refs-full.txt" --json 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "RPB.3 exited $rc: $out"
  elif ! printf '%s' "$out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
by = {r["number"]: r for r in d["rows"]}
assert by[10]["action"] == "skip" and "no tranche" in by[10].get("reason", ""), by[10]
assert by[11]["action"] == "skip" and "reason" not in by[11], by[11]
'; then
    bad "RPB.3 wrong skips: $out"
  else
    ok "RPB.3 a no-tranche project and an unknown head shape are skipped"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "route_pr_bases: FAIL"
  exit 1
fi
echo "route_pr_bases: OK"
