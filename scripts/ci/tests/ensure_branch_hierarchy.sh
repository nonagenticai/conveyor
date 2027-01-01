#!/usr/bin/env bash
# ensure_branch_hierarchy.sh — offline matrix for scripts/ci/ensure_branch_hierarchy.py
#
#   @verify=EBH.1 every tranche and every project of the record has a desired branch; a missing
#                  branch is named and --check exits 1; a project with no tranche is a gap
#   @verify=EBH.2 with every desired branch present --check exits 0 and the JSON names no
#                  missing branch and the project_no_tranche gap
#   @verify=EBH.3 a project branch is cut from its tranche branch and a tranche branch from
#                  main; the tranche slug comes from the tranche name
#
# Offline: the record and the remote refs are fixtures under a temp directory; no git call.
# Usage: bash scripts/ci/tests/ensure_branch_hierarchy.sh [EBH.1|EBH.2|EBH.3|all]
set -euo pipefail

ID="${1:-all}"
case "$ID" in
  EBH.1|EBH.2|EBH.3|all) ;;
  *) echo "usage: $0 [EBH.1|EBH.2|EBH.3|all]" >&2; exit 2 ;;
esac
want() { [ "$ID" = "all" ] || [ "$ID" = "$1" ]; }

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
TOOL="$ROOT/scripts/ci/ensure_branch_hierarchy.py"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/ensure-branch-hierarchy.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

mkdir -p "$tmp/snap"
cat > "$tmp/snap/msp.json" <<'JSON'
{"tranches": [
  {"number": 0, "name": "Tranche 0", "state": "planned"},
  {"number": 17, "name": "Tranche 17 — Architecture buildout", "state": "retired"}
]}
JSON
cat > "$tmp/snap/programme.json" <<'JSON'
{"projects": [
  {"key": "P0", "name": "zero", "meta": {"tranche": 0}},
  {"key": "ARCH-PRELIM", "name": "prelim", "meta": {"tranche": 17}},
  {"key": "ORPHAN", "name": "no tranche", "meta": {"tranche": null}}
]}
JSON
cat > "$tmp/plan.json" <<'JSON'
{"tranches": [{"number": 0, "name": "Tranche 0"}],
 "projects": [
   {"key": "P0", "tranche": 0},
   {"key": "P1", "tranche": 0},
   {"key": "ORPHAN", "tranche": null}
 ]}
JSON

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# ── EBH.1: missing branches are named; a no-tranche project is a gap ─────────────────────────
if want EBH.1; then
  printf '%s\n' "1111111111111111111111111111111111111111	refs/heads/main" > "$tmp/refs-empty.txt"
  rc=0
  out="$(python3 -I "$TOOL" --record "$tmp/snap" --plan "$tmp/plan.json" --refs "$tmp/refs-empty.txt" --check --json 2>&1)" || rc=$?
  if [ "$rc" -ne 1 ]; then
    bad "EBH.1 --check exited $rc (want 1): $out"
  elif ! printf '%s' "$out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
want = {"tranche/0-tranche-0", "tranche/17-tranche-17-architecture-buildout",
        "project/P0", "project/P1", "project/ARCH-PRELIM"}
missing = set(d["missing"])
assert want <= missing, (want, missing)
assert "project/ORPHAN" not in missing, missing
assert any(g["code"] == "project_no_tranche" and g["project"] == "ORPHAN" for g in d["gaps"]), d["gaps"]
assert d["applied"] == [] and d["failed"] == [], d
'; then
    bad "EBH.1 missing set or gap is wrong: $out"
  else
    ok "EBH.1 missing branches are named and the no-tranche project is a gap"
  fi
fi

# ── EBH.2: all present -> exit 0 ─────────────────────────────────────────────────────────────
if want EBH.2; then
  cat > "$tmp/refs-full.txt" <<'REFS'
1111111111111111111111111111111111111111	refs/heads/main
1111111111111111111111111111111111111111	refs/heads/tranche/0-tranche-0
1111111111111111111111111111111111111111	refs/heads/tranche/17-tranche-17-architecture-buildout
1111111111111111111111111111111111111111	refs/heads/project/P0
1111111111111111111111111111111111111111	refs/heads/project/P1
1111111111111111111111111111111111111111	refs/heads/project/ARCH-PRELIM
REFS
  rc=0
  out="$(python3 -I "$TOOL" --record "$tmp/snap" --plan "$tmp/plan.json" --refs "$tmp/refs-full.txt" --check --json 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "EBH.2 --check exited $rc (want 0): $out"
  elif ! printf '%s' "$out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
assert d["missing"] == [], d["missing"]
assert any(g["code"] == "project_no_tranche" and g["project"] == "ORPHAN" for g in d["gaps"]), d["gaps"]
'; then
    bad "EBH.2 JSON wrong: $out"
  else
    ok "EBH.2 every desired branch present, --check exits 0"
  fi
fi

# ── EBH.3: base refs (project <- tranche, tranche <- main) and the slug ──────────────────────
if want EBH.3; then
  rc=0
  out="$(python3 -I "$TOOL" --record "$tmp/snap" --plan "$tmp/plan.json" --refs "$tmp/refs-empty.txt" --json 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "EBH.3 dry-run exited $rc: $out"
  elif ! printf '%s' "$out" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
by = {b["ref"]: b for b in d["branches"]}
assert by["tranche/17-tranche-17-architecture-buildout"]["base_ref"] == "main", by["tranche/17-tranche-17-architecture-buildout"]
assert by["project/P1"]["base_ref"] == "tranche/0-tranche-0", by["project/P1"]
assert by["project/ARCH-PRELIM"]["base_ref"] == "tranche/17-tranche-17-architecture-buildout", by["project/ARCH-PRELIM"]
assert by["project/P1"]["tranche"] == 0 and by["project/P1"]["kind"] == "project", by["project/P1"]
'; then
    bad "EBH.3 base refs wrong: $out"
  else
    ok "EBH.3 project branches are cut from their tranche branch and tranche branches from main"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "ensure_branch_hierarchy: FAIL"
  exit 1
fi
echo "ensure_branch_hierarchy: OK"
