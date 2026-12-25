#!/usr/bin/env bash
# Offline contract over the GEMBA-WALK live-record re-audit evidence (conveyor#1061, 2026-12-24).
#
# Reads the exported live rows under docs/evidence/gemba-walk-reaudit/2026-12-24/ and asserts the
# re-audit's acceptance scenarios:
#   @verify=R1061.P1 the charter gate is approved by a distinct seat under the delegation
#   @verify=R1061.P2 the three baselines carry an approver and the older scope row does not
#   @verify=R1061.P3 the register rows are on the live record
#   @verify=R1061.P4 the delivery contract is live and its review is compliant
#   @verify=R1061.P5 the project row reads closed at v10 with the 17 expected outputs restored
#
# Offline: reads committed JSON only; no network, no gh, no clock.
# Usage: bash scripts/ci/tests/gemba_walk_record.sh [R1061.P1|R1061.P2|R1061.P3|R1061.P4|R1061.P5]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1061.P1|R1061.P2|R1061.P3|R1061.P4|R1061.P5) ;;
  *) echo "gemba_walk_record.sh: unknown scenario $only (want R1061.P1..P5)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

DIR="docs/evidence/gemba-walk-reaudit/2026-12-24"
PROJECT="01a21af4-f064-79b3-b302-7d9d81f9d072"

check() { # check <id> <description> <python expression using data>
  local id="$1" desc="$2" expr="$3"
  if python3 -I - "$DIR" "$expr" <<'PY'
import json, pathlib, sys, textwrap
root = pathlib.Path(sys.argv[1])
def load(name):
    return json.loads((root / name).read_text(encoding="utf-8"))
project = load("project.json")["project"]
baselines = load("baselines.json")["items"]
registers = load("registers.json")["items"]
contracts = load("contracts.json")["items"]
reviews = load("reviews.json")["items"]
approvals = load("approvals.json")["items"]
expr = textwrap.dedent(sys.argv[2]).strip()
ok = eval("(" + expr + ")", {"project": project, "baselines": baselines, "registers": registers,
                        "contracts": contracts, "reviews": reviews, "approvals": approvals})
sys.exit(0 if ok else 1)
PY
  then
    ok "$id $desc"
  else
    bad "$id $desc"
  fi
}

if wants R1061.P1; then
  check R1061.P1 "the charter gate is approved by conveyor-approver under the standing delegation" '
    any(a.get("id") == "01a227ca-257b-743f-8cba-1bcffd99f9a5" and a.get("gate") == "charter"
        and a.get("status") == "approved"
        and any(d.get("approver_id") == "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
                and d.get("decision") == "approve"
                and (d.get("via") or {}).get("delegation_ref") == "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
                for d in a.get("decisions", []))
        for a in approvals)
    and any(a.get("id") == "01a227b7-5900-7170-bbf6-7d63d409c4f0" and a.get("gate") == "closure"
            and a.get("status") == "approved" for a in approvals)'
fi

if wants R1061.P2; then
  check R1061.P2 "the three baselines carry the approver and the older scope row is unapproved" '
    {(b["id"], b["kind"]) for b in baselines
     if b.get("approved_by") == "01a1e8a7-8b23-76a9-9114-aafb95f7a545"} == {
        ("01a227ca-b75c-7d35-b283-d29cc845de6d", "scope"),
        ("01a227ca-d1cf-7e9b-8b07-33a6820b6d0d", "schedule"),
        ("01a227ca-d609-71e2-bcf4-6af8a0532fb3", "cost"),
    }
    and any(b.get("id") == "01a21bf7-b7b2-7480-99ea-438e630f4a9c" and b.get("approved_by") is None
            for b in baselines)'
fi

if wants R1061.P3; then
  check R1061.P3 "the register rows carry both changes, issues, risks, assumption, dependency and benefit" '
    len(registers) == 11
    and sorted(r["kind"] for r in registers) ==
        ["assumption", "benefit", "change", "change", "dependency", "issue", "issue", "issue", "issue", "risk", "risk"]
    and any(r.get("id") == "01a21bf7-d0a1-7a30-a17b-bd0e4809b9df" and r.get("status") == "approved" for r in registers)
    and any(r.get("id") == "01a227cb-749b-7f45-ad9e-9bf5316d7fef" and r.get("status") == "approved" for r in registers)
    and all(r.get("project_id") == "01a21af4-f064-79b3-b302-7d9d81f9d072" for r in registers)'
fi

if wants R1061.P4; then
  check R1061.P4 "the delivery contract is live and its review is compliant" '
    any(c.get("id") == "01a21bfb-1241-7db1-9874-eacca12914b4" and c.get("status") == "live"
        and c.get("kind") == "delivery_contract" for c in contracts)
    and any(r.get("id") == "01a227b6-2944-7dbd-9934-8b9cbf0b34f9"
            and r.get("contract_id") == "01a21bfb-1241-7db1-9874-eacca12914b4"
            and r.get("level") == "compliant" for r in reviews)'
fi

if wants R1061.P5; then
  check R1061.P5 "the project row is closed at v10 with the 17 expected outputs restored" '
    project.get("id") == "01a21af4-f064-79b3-b302-7d9d81f9d072"
    and project.get("status") == "closed"
    and project.get("version") == 10
    and len((project.get("meta") or {}).get("expected_outputs", [])) == 17
    and (project.get("meta") or {}).get("reopen_decision_ref") == "01a2328a-2a42-7458-b60b-276d2ccd5d9a"'
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
