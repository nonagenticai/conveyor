#!/usr/bin/env bash
# studio_roadmap.sh — the studio roadmap and M8 strategy capability acceptance scenarios.
# Issue #2779, part P1 (the roadmap document, the M8 plan and the extended-row harness).
#
#   @verify=ROADMAP-DOC   the roadmap document carries the whole roadmap and the index links it
#   @verify=M8-PLAN       the M8 plan states the strategy + brand capability and the index links it
#   @verify=ROADMAP-ROWS  the extended seed rows, the M8 row and M8 in the programme definition
#
# Usage: bash scripts/ci/tests/studio_roadmap.sh ROADMAP-DOC|M8-PLAN|ROADMAP-ROWS
# Exits 2 on a missing or unknown subcommand; exits 1 if any assertion fails.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

ROADMAP="docs/plans/merqi/V2-ROADMAP.md"
M8PLAN="docs/plans/merqi/M8/strategy-capability.md"
INDEX="docs/plans/merqi/00-INDEX.md"

usage() {
  echo "usage: $0 ROADMAP-DOC|M8-PLAN|ROADMAP-ROWS" >&2
  exit 2
}

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok - %s: %s\n' "$1" "$2"; }
no() { fail=$((fail + 1)); printf 'FAIL - %s: %s\n' "$1" "$2"; }

has() { # id description file fixed-string
  local id="$1" desc="$2" file="$3" needle="$4"
  if grep -qF -- "$needle" "$file"; then ok "$id" "$desc"; else no "$id" "$desc (missing: $needle)"; fi
}

has_i() { # id description file fixed-string (case-insensitive)
  local id="$1" desc="$2" file="$3" needle="$4"
  if grep -qiF -- "$needle" "$file"; then ok "$id" "$desc"; else no "$id" "$desc (missing: $needle)"; fi
}

all_has() { # id description file needle...
  local id="$1" desc="$2" file="$3"
  shift 3
  local needle
  for needle in "$@"; do
    if ! grep -qF -- "$needle" "$file"; then
      no "$id" "$desc (missing: $needle)"
      return 0
    fi
  done
  ok "$id" "$desc"
}

mode="${1:-}"
case "$mode" in
  ROADMAP-DOC)
    if [ -f "$ROADMAP" ]; then
      ok ROADMAP-DOC "the roadmap document exists at $ROADMAP"
    else
      no ROADMAP-DOC "the roadmap document exists at $ROADMAP"
    fi

    if [ -f "$INDEX" ] && grep -qF "[V2 roadmap](V2-ROADMAP.md)" "$INDEX"; then
      ok ROADMAP-DOC "the merqi index links the roadmap document"
    else
      no ROADMAP-DOC "the merqi index links the roadmap document"
    fi

    if grep -qE '^## Vision' "$ROADMAP" && grep -qiF "vision" "$ROADMAP"; then
      ok ROADMAP-DOC "the roadmap names the vision"
    else
      no ROADMAP-DOC "the roadmap names the vision"
    fi

    if grep -qF "lead capture" "$ROADMAP" && grep -qF "qualification" "$ROADMAP" &&
       grep -qF "handover" "$ROADMAP" &&
       grep -qiE "sales (is )?deferred" "$ROADMAP"; then
      ok ROADMAP-DOC "the roadmap states the sales boundary (lead capture + qualification + handover)"
    else
      no ROADMAP-DOC "the roadmap states the sales boundary (lead capture + qualification + handover)"
    fi

    if grep -qF "tenant A" "$ROADMAP" && grep -qF "tenant C" "$ROADMAP" &&
       grep -qF "conveyor" "$ROADMAP" && grep -qF "commonpractice" "$ROADMAP"; then
      ok ROADMAP-DOC "the roadmap names conveyor (tenant A) first, then commonpractice"
    else
      no ROADMAP-DOC "the roadmap names conveyor (tenant A) first, then commonpractice"
    fi

    if grep -qiF "combined lane" "$ROADMAP" && grep -qF "M8" "$ROADMAP"; then
      ok ROADMAP-DOC "the roadmap states the combined roadmap + M8 lane"
    else
      no ROADMAP-DOC "the roadmap states the combined roadmap + M8 lane"
    fi

    if grep -qF "Wave A" "$ROADMAP" && grep -qF "Wave B" "$ROADMAP" &&
       grep -qF "Wave D" "$ROADMAP" && grep -qF "Wave E" "$ROADMAP" &&
       grep -qF "Wave M8" "$ROADMAP"; then
      ok ROADMAP-DOC "the roadmap carries waves A–E with the M8 milestone"
    else
      no ROADMAP-DOC "the roadmap carries waves A–E with the M8 milestone"
    fi

    if python3 -I - "$ROADMAP" <<'PY'
import sys

path = sys.argv[1]
stages = [
    "Strategy",
    "Brand",
    "Prospecting",
    "Reconnaissance",
    "Creative & content plan",
    "Placement",
    "Demand generation",
    "Lead qualification + handover",
    "Conversational SDR",
    "Sales",
    "Diagnostics & optimization",
]
rows = []
with open(path, encoding="utf-8") as handle:
    for line in handle:
        stripped = line.strip()
        if not stripped.startswith("|"):
            continue
        cells = [c.strip() for c in stripped.strip("|").split("|")]
        if len(cells) >= 4:
            rows.append(cells)

missing = []
for stage in stages:
    found = False
    for cells in rows:
        if stage in cells[0] and cells[2] and cells[3]:
            found = True
            break
    if not found:
        missing.append(stage)

if missing:
    print("missing motion stages with owning row:", ", ".join(missing), file=sys.stderr)
    sys.exit(1)
PY
    then
      ok ROADMAP-DOC "the motion map carries all ten merqi.nl stages plus lead qualification/handover, each with measured state and an owning row"
    else
      no ROADMAP-DOC "the motion map carries all ten merqi.nl stages plus lead qualification/handover, each with measured state and an owning row"
    fi

    if grep -qF "2026-12-15" "$ROADMAP" &&
       grep -qF "58 projects" "$ROADMAP" &&
       grep -qF "70 projects" "$ROADMAP" &&
       grep -qF "14 seed-only rows" "$ROADMAP" &&
       grep -qF "A1, ASSET, C1, M1, M3, M4, M5A, M5B, M5C, M5T, M5V, M6, M7, W1" "$ROADMAP"; then
      ok ROADMAP-DOC "the motion map header records the measured live pack 58 vs seed 70 and the 14 seed-only rows"
    else
      no ROADMAP-DOC "the motion map header records the measured live pack 58 vs seed 70 and the 14 seed-only rows"
    fi

    if grep -qF "usable for strategy and marketing" "$ROADMAP" &&
       grep -qF "strategy + brand set" "$ROADMAP" &&
       grep -qF "Wave D" "$ROADMAP"; then
      ok ROADMAP-DOC "the roadmap carries the split definition (M8 strategy + brand set; wave D)"
    else
      no ROADMAP-DOC "the roadmap carries the split definition (M8 strategy + brand set; wave D)"
    fi

    if grep -qF "[M8 strategy capability](M8/strategy-capability.md)" "$ROADMAP"; then
      ok ROADMAP-DOC "the roadmap links the M8 strategy capability plan"
    else
      no ROADMAP-DOC "the roadmap links the M8 strategy capability plan"
    fi

    if grep -qF "Standing queue" "$ROADMAP" &&
       grep -qF "#2652" "$ROADMAP" &&
       grep -qF "#2574" "$ROADMAP" &&
       grep -qF "#2458" "$ROADMAP"; then
      ok ROADMAP-DOC "the roadmap carries the standing queue"
    else
      no ROADMAP-DOC "the roadmap carries the standing queue"
    fi
    ;;

  M8-PLAN)
    if [ -f "$M8PLAN" ]; then
      ok M8-PLAN "the M8 plan exists at $M8PLAN"
    else
      no M8-PLAN "the M8 plan exists at $M8PLAN"
    fi

    if [ -f "$INDEX" ] && grep -qF "[M8 strategy capability](M8/strategy-capability.md)" "$INDEX"; then
      ok M8-PLAN "the merqi index links the M8 plan"
    else
      no M8-PLAN "the merqi index links the M8 plan"
    fi

    all_has M8-PLAN "the M8 plan names positioning, ICP, personas, evidence-backed claims and messaging" "$M8PLAN" \
      "positioning" "ICP" "personas" "evidence-backed claims" "messaging"

    all_has M8-PLAN "the M8 plan names brand identity (name, voice, visuals, narrative, Perceived Value Index candidate identity)" "$M8PLAN" \
      "brand identity" "name" "voice" "visuals" "narrative" "Perceived Value Index candidate identity"

    if grep -qF "person approves every claim and the identity" "$M8PLAN" &&
       grep -qiF "agent cannot self-approve" "$M8PLAN"; then
      ok M8-PLAN "the M8 plan states that a person approves every claim and the identity and an agent cannot self-approve"
    else
      no M8-PLAN "the M8 plan states that a person approves every claim and the identity and an agent cannot self-approve"
    fi

    if grep -qiF "an unapproved claim cannot be used or published" "$M8PLAN"; then
      ok M8-PLAN "the M8 plan states an unapproved claim cannot be used or published"
    else
      no M8-PLAN "the M8 plan states an unapproved claim cannot be used or published"
    fi

    if python3 -I - "$M8PLAN" <<'PY'
import sys

text = open(sys.argv[1], encoding="utf-8").read()
a = text.lower().find("conveyor (tenant a)")
c = text.lower().find("commonpractice (tenant c)")
if a < 0:
    print("missing: conveyor (tenant A)", file=sys.stderr)
    sys.exit(1)
if c < 0:
    print("missing: commonpractice (tenant C)", file=sys.stderr)
    sys.exit(1)
if a > c:
    print("subjects out of order: commonpractice before conveyor", file=sys.stderr)
    sys.exit(1)
PY
    then
      ok M8-PLAN "the M8 plan names the subjects conveyor (tenant A) then commonpractice (tenant C)"
    else
      no M8-PLAN "the M8 plan names the subjects conveyor (tenant A) then commonpractice (tenant C)"
    fi

    all_has M8-PLAN "the M8 plan states the evidence-citation and approval rules" "$M8PLAN" \
      "approved source" "422" "RLS" "autonomy" "analyse.brand"

    all_has M8-PLAN "the M8 plan carries its five acceptance scenarios" "$M8PLAN" \
      "M8-SET" "M8-CLAIM-EVIDENCE" "M8-CLAIM-APPROVAL" "M8-BRAND-IDENTITY" "M8-TENANT"
    ;;

  ROADMAP-ROWS)
    python3 -I - <<'PY'
import json
import os
import sys

failures = 0


def ok(name):
    print(f"ok - ROADMAP-ROWS: {name}")


def no(name, detail=""):
    global failures
    failures += 1
    print(f"FAIL - ROADMAP-ROWS: {name}" + (f" ({detail})" if detail else ""))


root = os.getcwd()

with open("seed/programme.json", encoding="utf-8") as handle:
    seed = json.load(handle)
rows = seed["projects"] if isinstance(seed, dict) else seed
by_key = {}
for row in rows:
    by_key.setdefault(row.get("key"), []).append(row)

with open("docs/design/data/issues.json", encoding="utf-8") as handle:
    registry = json.load(handle)
entries = registry.get("issues", [])
if isinstance(entries, dict):
    entries = list(entries.values())
issue_numbers = set()
for entry in entries:
    if isinstance(entry, dict) and "number" in entry:
        try:
            issue_numbers.add(int(entry["number"]))
        except (TypeError, ValueError):
            pass

with open("seed/programme-definition.json", encoding="utf-8") as handle:
    definition = json.load(handle)
definition_projects = definition.get("projects", {})

extended = ["M4", "W1", "BLOG-PROGRAMME", "M5A", "M5B", "M5C", "M5T", "M5V", "M6", "M7", "C1"]

for key in extended:
    found = by_key.get(key, [])
    if len(found) != 1:
        no(f"{key} row exists exactly once", f"found {len(found)}")
        continue
    meta = found[0].get("meta") or {}

    roadmap = meta.get("roadmap")
    if roadmap:
        ok(f"{key} carries meta.roadmap")
    else:
        no(f"{key} carries meta.roadmap")

    plan = meta.get("plan")
    if isinstance(plan, str) and plan and os.path.exists(os.path.join(root, plan)):
        ok(f"{key} meta.plan resolves on disk ({plan})")
    else:
        no(f"{key} meta.plan resolves on disk", f"plan={plan!r}")

    issues = meta.get("issues")
    if isinstance(issues, list):
        unknown = []
        for n in issues:
            try:
                num = int(n)
            except (TypeError, ValueError):
                unknown.append(n)
                continue
            if num not in issue_numbers:
                unknown.append(n)
        if unknown:
            no(f"{key} meta.issues all resolve in the issue registry", f"unknown={unknown}")
        else:
            ok(f"{key} meta.issues all resolve in the issue registry ({len(issues)} issues)")
    else:
        no(f"{key} meta.issues is a list", f"issues={issues!r}")

m8 = by_key.get("M8", [])
if len(m8) == 1:
    m8_meta = m8[0].get("meta") or {}
    if m8_meta.get("track") == "merqi":
        ok("M8 row carries track merqi")
    else:
        no("M8 row carries track merqi", f"track={m8_meta.get('track')!r}")
    if m8_meta.get("tranche") == 15:
        ok("M8 row carries tranche 15")
    else:
        no("M8 row carries tranche 15", f"tranche={m8_meta.get('tranche')!r}")
    m8_plan = m8_meta.get("plan")
    if isinstance(m8_plan, str) and m8_plan and os.path.exists(os.path.join(root, m8_plan)):
        ok(f"M8 meta.plan resolves on disk ({m8_plan})")
    else:
        no("M8 meta.plan resolves on disk", f"plan={m8_plan!r}")
else:
    no("M8 row exists exactly once", f"found {len(m8)}")

if isinstance(definition_projects, dict) and "M8" in definition_projects:
    ok("seed/programme-definition.json projects carries key M8")
else:
    no("seed/programme-definition.json projects carries key M8")

if "MERQI-V2" not in by_key and not (
    isinstance(definition_projects, dict) and "MERQI-V2" in definition_projects
):
    ok("no MERQI-V2 project row exists")
else:
    no("no MERQI-V2 project row exists")

m3 = by_key.get("M3", [])
if len(m3) == 1:
    m3_meta = m3[0].get("meta") or {}
    deferred = (
        bool(m3_meta.get("deferred"))
        or "deferred" in str(m3_meta.get("plan_status", "")).lower()
        or bool(m3_meta.get("closure_deferred_to_tranche"))
        or bool(m3_meta.get("deferred_to_tranche"))
        or "deferred" in str(m3_meta.get("status", "")).lower()
        or "deferred" in str(m3_meta.get("measured_status", "")).lower()
    )
    if deferred:
        ok("M3 carries the deferred marker")
    else:
        no("M3 carries the deferred marker", f"meta keys={sorted(m3_meta)}")
else:
    no("M3 row exists exactly once", f"found {len(m3)}")

sys.exit(1 if failures else 0)
PY
    ;;

  *)
    usage
    ;;
esac

if [ "$mode" = "ROADMAP-DOC" ] || [ "$mode" = "M8-PLAN" ]; then
  echo "studio_roadmap ($mode): $pass passed, $fail failed"
  [ "$fail" -eq 0 ]
fi
