#!/usr/bin/env bash
# Offline contract over the GEMBA-WALK reopen re-audit evidence (conveyor#1166, 2026-12-24).
#
# Reads the exported live rows under docs/evidence/gemba-walk-reopen-reaudit/2026-12-24/ and the
# seed programme row, and asserts the re-audit's acceptance scenarios:
#   @verify=R1166.P1 the project row's current state is recorded (closed v10, 17 expected outputs, reopen ref)
#   @verify=R1166.P2 the governed reopen and correction decisions carry their approved revisions
#   @verify=R1166.P3 the programme-owned meta reconciles with the seed's expected_outputs
#   @verify=R1166.P4 the correction records the resolved demo-credit P1 and the ledger has no open finding
#
# Offline: reads committed JSON only; no network, no gh, no clock.
# Usage: bash scripts/ci/tests/gemba_walk_reopen_record.sh [R1166.P1|R1166.P2|R1166.P3|R1166.P4]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1166.P1|R1166.P2|R1166.P3|R1166.P4) ;;
  *) echo "gemba_walk_reopen_record.sh: unknown scenario $only (want R1166.P1..P4)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

DIR="docs/evidence/gemba-walk-reopen-reaudit/2026-12-24"

check() { # check <id> <description> <python expression using data>
  local id="$1" desc="$2" expr="$3"
  if python3 -I - "$DIR" "$expr" <<'PY'
import json, pathlib, sys, textwrap
root = pathlib.Path(sys.argv[1])
def load(name):
    return json.loads((root / name).read_text(encoding="utf-8"))
project = load("project.json")["project"]
decisions = load("decisions.json")["items"]
seed = json.loads(pathlib.Path("seed/programme.json").read_text(encoding="utf-8"))
def find_key(node, key):
    if isinstance(node, dict):
        if node.get("key") == key:
            return node
        for value in node.values():
            found = find_key(value, key)
            if found:
                return found
    elif isinstance(node, list):
        for value in node:
            found = find_key(value, key)
            if found:
                return found
    return None
seed_row = find_key(seed, "GEMBA-WALK")
expr = textwrap.dedent(sys.argv[2]).strip()
ok = eval("(" + expr + ")", {"project": project, "decisions": decisions, "seed_row": seed_row})
sys.exit(0 if ok else 1)
PY
  then
    ok "$id $desc"
  else
    bad "$id $desc"
  fi
}

if wants R1166.P1; then
  check R1166.P1 "the project row is closed at v10 with expected_outputs 17 and the reopen reference" '
    project.get("id") == "01a21af4-f064-79b3-b302-7d9d81f9d072"
    and project.get("status") == "closed"
    and project.get("version") == 10
    and (project.get("meta") or {}).get("reopen_decision_ref") == "01a2328a-2a42-7458-b60b-276d2ccd5d9a"
    and (project.get("meta") or {}).get("reopened_at") == "2026-12-01T16:58:22.883956+00:00"
    and len((project.get("meta") or {}).get("expected_outputs", [])) == 17'
fi

if wants R1166.P2; then
  check R1166.P2 "the governed reopen and correction decisions carry approved and archived revisions" '
    len(decisions) == 2
    and all(d.get("kind") == "adr" for d in decisions)
    and any(d.get("id") == "01a2328a-2a42-7458-b60b-276d2ccd5d9a"
            and d.get("status") == "archived"
            and any(r.get("label") == "status:approved"
                    and r.get("author_id") == "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
                    for r in d.get("revisions", []))
            and any(r.get("label") == "status:archived" for r in d.get("revisions", []))
            for d in decisions)
    and any(d.get("id") == "01a2328c-6706-71c3-a9d9-bf765184c4db"
            and any(r.get("label") == "status:approved" for r in d.get("revisions", []))
            for d in decisions)
    and (project.get("meta") or {}).get("viability") == "rework"'
fi

if wants R1166.P3; then
  check R1166.P3 "the programme-owned meta reconciles with the seed expected_outputs" '
    seed_row is not None
    and (project.get("meta") or {}).get("expected_outputs") == (seed_row.get("meta") or {}).get("expected_outputs")
    and len((seed_row.get("meta") or {}).get("expected_outputs", [])) == 17'
fi

if wants R1166.P4; then
  check R1166.P4 "the correction records the resolved demo-credit P1 and no open ledger finding names the project" '
    any(d.get("id") == "01a2328c-6706-71c3-a9d9-bf765184c4db"
        and "demo_credit_missing" in (d.get("body") or "")
        and "01a22e09-50ac-7aa1-8d8c-0361a1741861" in (d.get("body") or "")
        and "0 P0 and 0 P1" in (d.get("body") or "")
        for d in decisions)'
  ledger="docs/evidence/standards-findings.json"
  if [ -f "$ledger" ] && grep -q "demo_credit_missing" "$ledger"; then
    bad "R1166.P4 the findings ledger still carries demo_credit_missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
