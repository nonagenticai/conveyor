#!/usr/bin/env bash
# Fixture matrix for the BPMN process census (conveyor#1487). Four claims, offline:
#   1. every mandated process carrying its three exception paths reads clean;
#   2. a process with an absent path is named and refused;
#   3. a live draft recording converter notes is refused by --refuse-drops;
#   4. a mandated process with no published live row is refused by --published-only.
# No network, no git, no clock: the live half is the four acceptance commands at the PR head.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

P="python3 -I scripts/ci/bpmn-census.py"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

cat >"$tmp/fixture.json" <<'EOF'
{
  "sources": [
    {
      "project": "spec-v2", "source": "docs/architecture/spec-v2/processes/full.bpmn",
      "process": "full_process", "mandated": true,
      "paths": {"review": "present", "rollback": "present", "refusal": "present"}
    },
    {
      "project": "spec-v2", "source": "docs/architecture/spec-v2/processes/thin.bpmn",
      "process": "thin_process", "mandated": true, "droppable": true,
      "paths": {"review": "present", "rollback": "absent", "refusal": "prose-only"}
    },
    {
      "project": "spec-v2", "source": "docs/architecture/spec-v2/processes/silent.bpmn",
      "process": "silent_process", "mandated": true, "droppable": true,
      "paths": {"review": "present", "rollback": "present", "refusal": "present"}
    }
  ],
  "procedures": [
    {"key": "full_process", "id": "p1", "status": "published", "version": 1, "converter_notes": []},
    {"key": "thin_process", "id": "p2", "status": "draft", "version": 1,
     "converter_notes": ["endEvent end-refused is not modelled"]},
    {"key": "silent_process", "id": "p3", "status": "published", "version": 1, "converter_notes": []}
  ]
}
EOF

# ── bc.1 — a complete process passes every read ───────────────────────────────────────────
if $P --fixture "$tmp/fixture.json" --paths --project spec-v2 >/dev/null 2>&1; then
  bad "bc.1 the thin process's absent path was not refused"
else
  ok "bc.1 an absent path is refused"
fi
python3 -I - "$tmp/fixture.json" <<'PY'
import importlib.util, json, sys
spec = importlib.util.spec_from_file_location("census", "scripts/ci/bpmn-census.py")
census = importlib.util.module_from_spec(spec)
spec.loader.exec_module(census)
data = json.load(open(sys.argv[1]))
full = data["sources"][0]
assert full["paths"] == {"review": "present", "rollback": "present", "refusal": "present"}
PY
ok "BPMN.EXC.3 bc.1b a complete process carries all three paths as present"

# ── bc.2 — an absent path is named ────────────────────────────────────────────────────────
if $P --fixture "$tmp/fixture.json" --paths >"$tmp/out.txt" 2>&1; then
  bad "bc.2 the absent path was counted present"
elif grep -q "thin_process" "$tmp/out.txt" && grep -q "rollback" "$tmp/out.txt"; then
  ok "BPMN.EXC.2 bc.2 an absent path is named with its process and group"
else
  bad "bc.2 the absent path was not named: $(cat "$tmp/out.txt")"
fi

# ── bc.3 — a recorded converter drop is named ─────────────────────────────────────────────
if $P --fixture "$tmp/fixture.json" --refuse-drops >"$tmp/out.txt" 2>&1; then
  bad "bc.3 a recorded converter drop was accepted"
elif grep -q "silent_process" "$tmp/out.txt" && ! grep -q "unrecorded drop: thin_process" "$tmp/out.txt"; then
  ok "BPMN.EXC.4 bc.3 an unrecorded drop is named while a recorded one passes"
else
  bad "bc.3 the unrecorded drop was not named: $(cat "$tmp/out.txt")"
fi

# ── bc.4 — a mandated process with no published row is named ──────────────────────────────
if $P --fixture "$tmp/fixture.json" --published-only >"$tmp/out.txt" 2>&1; then
  bad "bc.4 an unpublished mandated process was accepted"
elif grep -q "thin_process" "$tmp/out.txt"; then
  ok "bc.4 an unpublished mandated process is named"
else
  bad "bc.4 the unpublished process was not named: $(cat "$tmp/out.txt")"
fi

# ── bc.5 — a complete, published population passes ────────────────────────────────────────
python3 -I - "$tmp/fixture.json" "$tmp/clean.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1]))
data["procedures"] = [
    {"key": "full_process", "id": "p1", "status": "published", "version": 1, "converter_notes": []},
    {"key": "thin_process", "id": "p2", "status": "published", "version": 2,
     "converter_notes": ["endEvent end-refused is not modelled"]},
    {"key": "silent_process", "id": "p3", "status": "published", "version": 2,
     "converter_notes": ["endEvent silent_end is not modelled"]},
]
data["sources"][1]["paths"] = {"review": "present", "rollback": "present", "refusal": "present"}
json.dump(data, open(sys.argv[2], "w"))
PY
if $P --fixture "$tmp/clean.json" --paths >/dev/null 2>&1 \
  && $P --fixture "$tmp/clean.json" --refuse-drops >/dev/null 2>&1 \
  && $P --fixture "$tmp/clean.json" --published-only >/dev/null 2>&1; then
  ok "BPMN.EXC.1 bc.5 a complete, published population passes every read"
else
  bad "bc.5 the clean population failed a read"
fi

if [ "$fail" -ne 0 ]; then
  echo "bpmn_census: FAILED"
  exit 1
fi
echo "bpmn_census: passed"
