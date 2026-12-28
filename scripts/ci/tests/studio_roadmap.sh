#!/usr/bin/env bash
# studio_roadmap.sh — the studio roadmap and M8 strategy capability acceptance scenarios.
# Issue #2779: part P1 (the roadmap document, the M8 plan and the extended-row harness) and
# the four live post-deploy scenarios (deployment-gated; never run before the merged image is
# deployed).
#
#   @verify=ROADMAP-DOC        the roadmap document carries the whole roadmap and the index links it
#   @verify=M8-PLAN            the M8 plan states the strategy + brand capability and the index links it
#   @verify=ROADMAP-ROWS       the extended seed rows, the M8 row and M8 in the programme definition
#   @verify=ROADMAP-COVERAGE   the studio coverage gates pass with the extended rows and the M8 row
#   @verify=ROADMAP-LIVE-ROWS  programmes.refresh twice installs the seed-only rows + M8 idempotently
#   @verify=ROADMAP-WBS        each roadmap wave is a WBS milestone on its owning project
#   @verify=ROADMAP-STUDIO     the public studio shows the extended rows and the roadmap output
#   @verify=M8-LIVE-DOCS       conveyor's approved strategy + brand set is readable live
#   @verify=REM.2              studio roadmap truth: every seed project in scope.js, M8 shipped
#                              not planned, M5T/M5V evidence rows, deferred M3 marked, roadmap
#                              waves render, and the roadmap queue matches the live record
#
# Usage: bash scripts/ci/tests/studio_roadmap.sh [subcommand]
#   subcommands: REM.2 (default) | ROADMAP-DOC | M8-PLAN | ROADMAP-ROWS |
#                ROADMAP-LIVE-ROWS | ROADMAP-WBS | ROADMAP-STUDIO | M8-LIVE-DOCS
# Exits 2 on a missing or unknown subcommand or missing required environment; exits 1 if any
# assertion fails.
#
# Live environment:
#   CONVEYOR_URL     API base (default https://conveyor.nonagentic.ai)
#   CONVEYOR_TOKEN   bearer token; when unset, read `.token` from
#                    ${HOME}/.conveyor/nonagentic.token (JSON {"token": "..."}).
#                    Never printed. Missing for a token subcommand -> exit 2.
#   STUDIO_URL       public studio base (default https://conveyor.nonagentic.ai/design/)
#   STUDIO_DATA_FILE optional local path override for ROADMAP-STUDIO (offline):
#                    a directory holding snapshot.js + outputs.js + documents.json (or the pack
#                    layout data/snapshot.js, docs/outputs.js, docs/documents.json), or a path
#                    directly to snapshot.js with outputs.js and documents.json as siblings or
#                    under ../docs/. When set, no network is used.
#   STRATEGY_SET_ID  required for M8-LIVE-DOCS: the id returned by strategy.set_create live.
#
# Wave owners asserted by ROADMAP-WBS follow docs/plans/merqi/V2-ROADMAP.md's wave milestone
# owning rows (the primary owning row named for each wave):
#   Wave A foundation                -> M6 (autonomy substrate and console)
#   Wave M8 strategy capability      -> M8 (the strategy project row)
#   Wave B content & web publishing  -> W1 (web presence)
#   Wave D pull demand generation    -> M4 (lead capture, qualification and handover)
#   Wave E deferred                  -> M7 (w2v retirement)
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

ROADMAP="docs/plans/merqi/V2-ROADMAP.md"
M8PLAN="docs/plans/merqi/M8/strategy-capability.md"
INDEX="docs/plans/merqi/00-INDEX.md"

usage() {
  echo "usage: $0 [REM.2|ROADMAP-DOC|M8-PLAN|ROADMAP-ROWS|ROADMAP-LIVE-ROWS|ROADMAP-WBS|ROADMAP-STUDIO|M8-LIVE-DOCS]" >&2
  exit 2
}

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok: %s — %s\n' "$1" "$2"; }
no() { fail=$((fail + 1)); printf 'FAIL: %s — %s\n' "$1" "$2"; }
note() { printf 'note - %s: %s\n' "$1" "$2"; }

TOKEN=""
load_token() {
  if [ -n "${CONVEYOR_TOKEN:-}" ]; then
    TOKEN="$CONVEYOR_TOKEN"
    return 0
  fi
  local tf="${HOME}/.conveyor/nonagentic.token"
  if [ ! -f "$tf" ]; then
    echo "FAIL: no bearer token: set CONVEYOR_TOKEN or create $tf (JSON {\"token\": \"...\"})" >&2
    return 2
  fi
  TOKEN="$(python3 -I - "$tf" <<'PY'
import json
import sys

path = sys.argv[1]
try:
    with open(path, encoding="utf-8") as handle:
        data = json.load(handle)
except Exception as error:
    print(f"FAIL: cannot read token file {path}: {error}", file=sys.stderr)
    sys.exit(2)
token = data.get("token") if isinstance(data, dict) else None
if not isinstance(token, str) or not token.strip():
    print(f"FAIL: token file {path} carries no token", file=sys.stderr)
    sys.exit(2)
sys.stdout.write(token.strip())
PY
)" || return 2
  if [ -z "$TOKEN" ]; then
    echo "FAIL: token file $tf carries no token" >&2
    return 2
  fi
  return 0
}

is_2xx() { [[ "${1:-}" =~ ^2[0-9][0-9]$ ]]; }

http_request() { # method url token payload out_body out_status
  local method="$1" url="$2" token="$3" payload="$4" out_body="$5" out_status="$6"
  local -a args=(-sS --max-time 120 -X "$method" -o "$out_body" -w '%{http_code}')
  if [ -n "$token" ]; then
    args+=(-H "Authorization: Bearer $token")
  fi
  if [ -n "$payload" ]; then
    args+=(-H "Content-Type: application/json" --data "$payload")
  fi
  args+=("$url")
  if ! curl "${args[@]}" > "$out_status"; then
    echo "FAIL: request failed: $method $url" >&2
    return 1
  fi
}

first_existing() {
  local f
  for f in "$@"; do
    if [ -f "$f" ]; then
      printf '%s' "$f"
      return 0
    fi
  done
  return 0
}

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

mode="${1:-REM.2}"
case "$mode" in
  REM.2)
    # Offline scenario: the seed programme, coverage builder, scope record, roadmap renderer and
    # roadmap document on this branch must tell the measured truth.
    if python3 scripts/build-coverage.py >/dev/null &&
       python3 scripts/build-coverage.py --check >/dev/null; then
      ok REM.2 "the coverage record rebuilds and --check is current"
    else
      no REM.2 "the coverage record rebuilds and --check is current"
    fi

    if node docs/design/scripts/check-coverage.cjs >/dev/null; then
      ok REM.2 "check-coverage accepts the rebuilt record"
    else
      no REM.2 "check-coverage accepts the rebuilt record"
    fi

    if python3 -I scripts/ci/check-claims-feed.py >/dev/null; then
      ok REM.2 "the claims feed is current against the ledger and registry"
    else
      no REM.2 "the claims feed is current against the ledger and registry"
    fi

    if python3 -I scripts/verify-claims.py --check >/dev/null; then
      ok REM.2 "the claim ledger passes verify-claims --check"
    else
      no REM.2 "the claim ledger passes verify-claims --check"
    fi

    if node scripts/build-scope-json.cjs --check >/dev/null &&
       python3 -I - <<'PY'
import json
import pathlib
import sys

seed = json.loads(pathlib.Path("seed/programme.json").read_text(encoding="utf-8"))
keys = {p["key"] for p in seed["projects"]}
scope = json.loads(pathlib.Path("apps/web/public/scope.json").read_text(encoding="utf-8"))
represented = set()
for section in ("layers", "domains"):
    for group in scope.get(section, []):
        represented.update(group.get("projects", []))
missing = sorted(keys - represented)
assert not missing, f"seed projects missing from scope: {missing}"
text = pathlib.Path("docs/design/scope.js").read_text(encoding="utf-8")
assert "Video and render production stay deferred (D84)" not in text, "scope keeps the stale D84 non-goal"
assert "M5V" in text and "D10" in text and "D11" in text, "scope names M5V/D10/D11"
PY
    then
      ok REM.2 "every seed project is represented in scope.js and scope.json is current"
    else
      no REM.2 "every seed project is represented in scope.js and scope.json is current"
    fi

    if python3 -I - <<'PY'
import json
import pathlib

seed = json.loads(pathlib.Path("seed/programme.json").read_text(encoding="utf-8"))
rows = {p["key"]: p for p in seed["projects"]}
cov = json.loads(pathlib.Path("docs/design/data/coverage.json").read_text(encoding="utf-8"))
project = {p["key"]: p for p in cov["projects"]}

# M8 shipped: seed no longer says proposed/planned and coverage is not planned.
m8_meta = rows["M8"]["meta"]
assert m8_meta.get("measured_status") != "proposed", m8_meta.get("measured_status")
assert m8_meta.get("plan_status") != "planned", m8_meta.get("plan_status")
m8 = project["M8"]
assert m8["status"] != "planned", m8["status"]
assert m8["measured"]["actions"][0] > 0 and m8["measured"]["tables"][0] > 0, m8["measured"]
assert any("0200_strategy_capability.sql" in p for p in m8["evidence"]), m8["evidence"]
assert any("strategy.rs" in p for p in m8["evidence"]), m8["evidence"]

# M5T / M5V: evidence rows exist, measure their shipped artefacts, and never read as an
# unknown project shape.
for key in ("M5T", "M5V"):
    row = project[key]
    assert row["status"] != "planned", (key, row["status"])
    assert any(row["measured"].values()), (key, row["measured"])
    assert "unknown project shape" not in (row.get("gap") or ""), (key, row.get("gap"))
    assert row["evidence"], (key, row["evidence"])

# Deferred M3 is marked in the seed, the definition and the coverage record.
assert rows["M3"]["meta"].get("deferred") is True, rows["M3"]["meta"]
definition = json.loads(pathlib.Path("seed/programme-definition.json").read_text(encoding="utf-8"))
assert definition["projects"]["M3"].get("deferred") is True, definition["projects"]["M3"]
m3 = project["M3"]
assert m3.get("deferred") is True and m3.get("deferred_to_tranche") == 15, m3

# Every seed project is represented; extra coverage rows are the live snapshot's projects
# that never entered the frozen seed (build-coverage.py programme_projects marks them
# live_only with evidence; build-programme-progress.py reports the same snapshot-only keys).
assert set(rows) <= set(project), sorted(set(rows) - set(project))
for key in sorted(set(project) - set(rows)):
    row = project[key]
    assert row.get("live_only") is True, (key, row.get("live_only"))
    assert row.get("evidence"), (key, row.get("evidence"))

# The 12 seed rows carrying meta.roadmap carry it into the coverage record, and the wave set
# includes every roadmap wave.
carriers = sorted(k for k, row in rows.items() if (row.get("meta") or {}).get("roadmap"))
assert len(carriers) >= 12, carriers
waves = set()
for key in carriers:
    meta_roadmap = rows[key]["meta"]["roadmap"]
    assert project[key].get("roadmap") == meta_roadmap, (key, project[key].get("roadmap"))
    waves.update(meta_roadmap.get("waves", []))
assert {"A", "M8", "B", "D", "E"} <= waves, sorted(waves)
PY
    then
      ok REM.2 "M8/M5T/M5V/M3/scope/waves fixtures hold in the seed and coverage record"
    else
      no REM.2 "M8/M5T/M5V/M3/scope/waves fixtures hold in the seed and coverage record"
    fi

    if node docs/design/scripts/check-roadmap.cjs >/dev/null; then
      ok REM.2 "the roadmap renderer marks deferred M3 and renders meta.roadmap waves"
    else
      no REM.2 "the roadmap renderer marks deferred M3 and renders meta.roadmap waves"
    fi

    if python3 -I - <<'PY'
import json
import pathlib

roadmap = pathlib.Path("docs/plans/merqi/V2-ROADMAP.md").read_text(encoding="utf-8")
assert "## Standing queue (measured 2026-12-17)" in roadmap, "standing queue not refreshed"
assert "shipped — #2779 CLOSED, PR #2849 MERGED" in roadmap, "M8 shipped state missing"
assert "this lane, NEXT" not in roadmap, "roadmap still calls the M8 lane NEXT"
assert "measured state 2026-12-15" not in roadmap, "standing queue still dated 2026-12-15"

# The claims ledger's honest status for a test-authored roadmap output stays FALSE (never
# hand-promoted); every FALSE output row names its remediation issue.
claims = json.loads(pathlib.Path("docs/evidence/claims.json").read_text(encoding="utf-8"))
roadmap_rows = [
    row
    for row in claims["rows"]
    if row.get("kind") == "output" and "studio roadmap" in str(row.get("title", "")).lower()
]
assert roadmap_rows, "no roadmap output claim row"
for row in roadmap_rows:
    author = ((row.get("evidence") or {}).get("detail") or {}).get("author")
    if author in {"FR Test", "conveyor-e2e"}:
        assert row.get("verdict") == "FALSE", (row["id"], row.get("verdict"))
for row in claims["rows"]:
    if row.get("kind") == "output" and row.get("verdict") == "FALSE":
        assert row.get("remediation_issue"), row["id"]
PY
    then
      ok REM.2 "the roadmap queue is refreshed and the FALSE roadmap claim stays honest"
    else
      no REM.2 "the roadmap queue is refreshed and the FALSE roadmap claim stays honest"
    fi
    ;;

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
    print(f"ok: ROADMAP-ROWS — {name}")


def no(name, detail=""):
    global failures
    failures += 1
    print(f"FAIL: ROADMAP-ROWS — {name}" + (f" ({detail})" if detail else ""))


root = os.getcwd()

with open("seed/programme.json", encoding="utf-8") as handle:
    seed = json.load(handle)
rows = seed["projects"] if isinstance(seed, dict) else seed
by_key = {}
for row in rows:
    by_key.setdefault(row.get("key"), []).append(row)

issue_numbers = None
if os.path.exists("docs/design/data/programme.json"):
    with open("docs/design/data/programme.json", encoding="utf-8") as handle:
        programme_doc = json.load(handle)
    registry = programme_doc.get("issue_registry") if isinstance(programme_doc, dict) else {}
    entries = registry.get("issues", []) if isinstance(registry, dict) else []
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
        if issue_numbers is not None:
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

  ROADMAP-LIVE-ROWS)
    load_token || exit 2
    api="${CONVEYOR_URL:-https://conveyor.nonagentic.ai}"
    api="${api%/}"
    tmp="$(mktemp -d "${TMPDIR:-/tmp}/studio-roadmap.XXXXXX")"
    trap 'rm -rf "$tmp"' EXIT

    http_request POST "$api/api/actions/programmes.refresh/invocations" "$TOKEN" '{"input":{}}' \
      "$tmp/refresh1.json" "$tmp/refresh1.status" || exit 1
    st1="$(cat "$tmp/refresh1.status")"
    if is_2xx "$st1"; then
      ok ROADMAP-LIVE-ROWS "first programmes.refresh returned HTTP $st1"
    else
      no ROADMAP-LIVE-ROWS "first programmes.refresh returned HTTP $st1"
    fi

    http_request POST "$api/api/actions/programmes.refresh/invocations" "$TOKEN" '{"input":{}}' \
      "$tmp/refresh2.json" "$tmp/refresh2.status" || exit 1
    st2="$(cat "$tmp/refresh2.status")"
    if is_2xx "$st2"; then
      ok ROADMAP-LIVE-ROWS "second programmes.refresh returned HTTP $st2"
    else
      no ROADMAP-LIVE-ROWS "second programmes.refresh returned HTTP $st2"
    fi
    if is_2xx "$st2" && python3 -I - "$tmp/refresh2.json" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as handle:
    body = json.load(handle)
out = body.get("output", body) if isinstance(body, dict) else body
if not isinstance(out, dict):
    print("output is not an object", file=sys.stderr)
    sys.exit(1)
created = out.get("created")
updated = out.get("updated")
if (
    not isinstance(created, int)
    or isinstance(created, bool)
    or not isinstance(updated, int)
    or isinstance(updated, bool)
    or created != 0
    or updated != 0
):
    print(f"expected created == 0 and updated == 0, got created={created!r} updated={updated!r}", file=sys.stderr)
    sys.exit(1)
PY
    then
      ok ROADMAP-LIVE-ROWS "second programmes.refresh output has created == 0 and updated == 0"
    else
      no ROADMAP-LIVE-ROWS "second programmes.refresh output has created == 0 and updated == 0"
    fi

    http_request GET "$api/api/projects?limit=200" "$TOKEN" "" "$tmp/projects.json" "$tmp/projects.status" || exit 1
    stp="$(cat "$tmp/projects.status")"
    if is_2xx "$stp"; then
      ok ROADMAP-LIVE-ROWS "GET /api/projects?limit=200 returned HTTP $stp"
    else
      no ROADMAP-LIVE-ROWS "GET /api/projects?limit=200 returned HTTP $stp"
    fi
    if is_2xx "$stp" && python3 -I - "$tmp/projects.json" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as handle:
    body = json.load(handle)
if isinstance(body, list):
    items = body
elif isinstance(body, dict):
    items = body.get("items")
    if items is None:
        items = body.get("projects")
else:
    items = None
if not isinstance(items, list):
    print("response carries no project list", file=sys.stderr)
    sys.exit(1)
keys = {
    str(row.get("key"))
    for row in items
    if isinstance(row, dict) and row.get("key") is not None
}
required = {
    "A1", "ASSET", "C1", "M1", "M3", "M4", "M5A", "M5B", "M5C",
    "M5T", "M5V", "M6", "M7", "W1", "M8",
}
missing = sorted(required - keys)
if missing:
    print("missing project keys: " + ", ".join(missing), file=sys.stderr)
    sys.exit(1)
if "MERQI-V2" in keys:
    print("MERQI-V2 is present", file=sys.stderr)
    sys.exit(1)
PY
    then
      ok ROADMAP-LIVE-ROWS "live project keys include the 14 seed-only rows plus M8 and no MERQI-V2"
    else
      no ROADMAP-LIVE-ROWS "live project keys include the 14 seed-only rows plus M8 and no MERQI-V2"
    fi
    ;;

  ROADMAP-WBS)
    load_token || exit 2
    api="${CONVEYOR_URL:-https://conveyor.nonagentic.ai}"
    api="${api%/}"
    tmp="$(mktemp -d "${TMPDIR:-/tmp}/studio-roadmap.XXXXXX")"
    trap 'rm -rf "$tmp"' EXIT

    http_request GET "$api/api/projects?limit=200" "$TOKEN" "" "$tmp/projects.json" "$tmp/projects.status" || exit 1
    stp="$(cat "$tmp/projects.status")"
    if is_2xx "$stp" && python3 -I - "$tmp/projects.json" "$tmp/project_ids.json" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as handle:
    body = json.load(handle)
if isinstance(body, list):
    items = body
elif isinstance(body, dict):
    items = body.get("items")
    if items is None:
        items = body.get("projects")
else:
    items = None
if not isinstance(items, list):
    print("response carries no project list", file=sys.stderr)
    sys.exit(1)
ids = {}
for row in items:
    if isinstance(row, dict) and row.get("key") and row.get("id"):
        ids[str(row["key"])] = str(row["id"])
if not ids:
    print("no project ids in response", file=sys.stderr)
    sys.exit(1)
with open(sys.argv[2], "w", encoding="utf-8") as out:
    json.dump(ids, out)
PY
    then
      ok ROADMAP-WBS "live projects map keys to project ids"
    else
      no ROADMAP-WBS "live projects map keys to project ids (GET /api/projects HTTP $stp)"
      echo "studio_roadmap (ROADMAP-WBS): $pass passed, $fail failed"
      exit 1
    fi

    # Wave owners per docs/plans/merqi/V2-ROADMAP.md (the primary owning row named for each wave):
    # Wave A foundation -> M6; Wave M8 strategy -> M8; Wave B content & web publishing -> W1;
    # Wave D pull demand generation -> M4; Wave E deferred -> M7.
    wave_keys=("M6" "M8" "W1" "M4" "M7")
    wave_labels=("Wave A" "Wave M8" "Wave B" "Wave D" "Wave E")
    wave_desc=("foundation" "strategy capability + studio roadmap" "content & web publishing" "pull demand generation" "deferred")
    for i in 0 1 2 3 4; do
      key="${wave_keys[$i]}"
      label="${wave_labels[$i]}"
      desc="${wave_desc[$i]}"
      pid="$(python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1], encoding="utf-8")); print(d.get(sys.argv[2], ""))' "$tmp/project_ids.json" "$key")"
      if [ -z "$pid" ]; then
        no ROADMAP-WBS "$label ($desc) owning project $key exists live"
        continue
      fi
      payload="$(python3 -I -c 'import json,sys; print(json.dumps({"input": {"project_id": sys.argv[1]}}))' "$pid")"
      http_request POST "$api/api/actions/wbs.list/invocations" "$TOKEN" "$payload" \
        "$tmp/wbs-$key.json" "$tmp/wbs-$key.status" || exit 1
      stw="$(cat "$tmp/wbs-$key.status")"
      if is_2xx "$stw" && python3 -I - "$tmp/wbs-$key.json" "$label" "$key" <<'PY'
import json
import sys

path, label, key = sys.argv[1], sys.argv[2], sys.argv[3]
with open(path, encoding="utf-8") as handle:
    body = json.load(handle)
out = body.get("output", body) if isinstance(body, dict) else body
nodes = None
if isinstance(out, list):
    nodes = out
elif isinstance(out, dict):
    for name in ("items", "nodes", "wbs"):
        if isinstance(out.get(name), list):
            nodes = out[name]
            break
if not isinstance(nodes, list):
    print("wbs.list output carries no node list", file=sys.stderr)
    sys.exit(1)
needle = label.lower()
found = False
for node in nodes:
    if not isinstance(node, dict):
        continue
    kind = str(node.get("kind", "")).lower()
    title = str(node.get("title", "")).lower()
    if kind not in ("milestone", "deliverable"):
        continue
    if needle in title:
        found = True
        break
    if key == "M8" and "m8" in title and "strategy" in title:
        found = True
        break
if not found:
    print(f"no milestone/deliverable titled for {label} on project {key}", file=sys.stderr)
    sys.exit(1)
PY
      then
        ok ROADMAP-WBS "$label ($desc) milestone exists on project $key"
      else
        no ROADMAP-WBS "$label ($desc) milestone exists on project $key (wbs.list HTTP $stw)"
      fi
    done
    ;;

  ROADMAP-STUDIO)
    studio="${STUDIO_URL:-https://conveyor.nonagentic.ai/design/}"
    studio="${studio%/}/"
    tmp="$(mktemp -d "${TMPDIR:-/tmp}/studio-roadmap.XXXXXX")"
    trap 'rm -rf "$tmp"' EXIT
    snapshot_file=""
    outputs_file=""
    documents_file=""
    if [ -n "${STUDIO_DATA_FILE:-}" ]; then
      if [ -d "$STUDIO_DATA_FILE" ]; then
        snapshot_file="$(first_existing "$STUDIO_DATA_FILE/snapshot.js" "$STUDIO_DATA_FILE/data/snapshot.js")"
        outputs_file="$(first_existing "$STUDIO_DATA_FILE/outputs.js" "$STUDIO_DATA_FILE/docs/outputs.js")"
        documents_file="$(first_existing "$STUDIO_DATA_FILE/documents.json" "$STUDIO_DATA_FILE/docs/documents.json")"
      elif [ -f "$STUDIO_DATA_FILE" ]; then
        snapshot_file="$STUDIO_DATA_FILE"
        local_dir="$(dirname "$STUDIO_DATA_FILE")"
        outputs_file="$(first_existing "$local_dir/outputs.js" "$local_dir/../docs/outputs.js" "$local_dir/docs/outputs.js")"
        documents_file="$(first_existing "$local_dir/documents.json" "$local_dir/../docs/documents.json" "$local_dir/docs/documents.json")"
      else
        echo "FAIL: ROADMAP-STUDIO — STUDIO_DATA_FILE does not exist: $STUDIO_DATA_FILE" >&2
        exit 1
      fi
    else
      http_request GET "${studio}data/snapshot.js" "" "" "$tmp/snapshot.js" "$tmp/snapshot.status" || exit 1
      st_s="$(cat "$tmp/snapshot.status")"
      if is_2xx "$st_s"; then
        snapshot_file="$tmp/snapshot.js"
        ok ROADMAP-STUDIO "public snapshot is reachable (${studio}data/snapshot.js, HTTP $st_s)"
      else
        no ROADMAP-STUDIO "public snapshot is reachable (${studio}data/snapshot.js, HTTP $st_s)"
      fi
      http_request GET "${studio}docs/outputs.js" "" "" "$tmp/outputs.js" "$tmp/outputs.status" || exit 1
      st_o="$(cat "$tmp/outputs.status")"
      if is_2xx "$st_o"; then
        outputs_file="$tmp/outputs.js"
        ok ROADMAP-STUDIO "public outputs index is reachable (${studio}docs/outputs.js, HTTP $st_o)"
      else
        no ROADMAP-STUDIO "public outputs index is reachable (${studio}docs/outputs.js, HTTP $st_o)"
      fi
      http_request GET "${studio}docs/documents.json" "" "" "$tmp/documents.json" "$tmp/documents.status" || exit 1
      st_d="$(cat "$tmp/documents.status")"
      if is_2xx "$st_d"; then
        documents_file="$tmp/documents.json"
        ok ROADMAP-STUDIO "public documents index is reachable (${studio}docs/documents.json, HTTP $st_d)"
      else
        no ROADMAP-STUDIO "public documents index is reachable (${studio}docs/documents.json, HTTP $st_d)"
      fi
    fi

    if [ -n "$snapshot_file" ] && python3 -I - "$snapshot_file" <<'PY'
import json
import sys

text = open(sys.argv[1], encoding="utf-8").read()
if "CONVEYOR_SNAPSHOT" not in text:
    print("not a CONVEYOR_SNAPSHOT assignment", file=sys.stderr)
    sys.exit(1)
payload = text.split("=", 1)[1].strip()
if payload.endswith(";"):
    payload = payload[:-1].strip()
data = json.loads(payload)
programme = data.get("programme") if isinstance(data, dict) else None
projects = None
if isinstance(programme, dict):
    projects = programme.get("projects")
elif isinstance(programme, list):
    projects = programme
if projects is None and isinstance(data, dict):
    projects = data.get("projects")
if not isinstance(projects, list):
    print("snapshot carries no project list", file=sys.stderr)
    sys.exit(1)
keys = {
    str(row.get("key"))
    for row in projects
    if isinstance(row, dict) and row.get("key") is not None
}
required = {
    "M4", "W1", "BLOG-PROGRAMME", "M5A", "M5B", "M5C", "M5T",
    "M5V", "M6", "M7", "C1", "M8",
}
missing = sorted(required - keys)
if missing:
    print("missing published projects: " + ", ".join(missing), file=sys.stderr)
    sys.exit(1)
if "MERQI-V2" in keys:
    print("MERQI-V2 row is present", file=sys.stderr)
    sys.exit(1)
PY
    then
      ok ROADMAP-STUDIO "published studio projects include the 11 extended rows + M8 and no MERQI-V2"
    else
      no ROADMAP-STUDIO "published studio projects include the 11 extended rows + M8 and no MERQI-V2"
    fi

    if [ -n "$outputs_file" ] && python3 -I - "$outputs_file" <<'PY'
import json
import sys

text = open(sys.argv[1], encoding="utf-8").read()
if "CONVEYOR_OUTPUTS" not in text:
    print("not a CONVEYOR_OUTPUTS assignment", file=sys.stderr)
    sys.exit(1)
payload = text.split("=", 1)[1].strip()
if payload.endswith(";"):
    payload = payload[:-1].strip()
data = json.loads(payload)
entries = data.get("outputs") if isinstance(data, dict) else None
if not isinstance(entries, list):
    print("outputs index carries no outputs list", file=sys.stderr)
    sys.exit(1)


def roadmap_title(title):
    lower = str(title or "").lower()
    if any(token in lower for token in ("v2 roadmap", "v2-roadmap", "v2_roadmap", "studio roadmap")):
        return True
    return "roadmap" in lower and "merqi" in lower


def category_of(entry):
    category = entry.get("category")
    if not category and isinstance(entry.get("meta"), dict):
        category = entry["meta"].get("category")
    return str(category or "").strip().lower()


hits = [entry for entry in entries if isinstance(entry, dict) and roadmap_title(entry.get("title"))]
if not hits:
    print("no published output titled for the roadmap", file=sys.stderr)
    sys.exit(1)
planned = [entry for entry in hits if category_of(entry) == "programme-plan"]
if not planned:
    seen = sorted({category_of(entry) for entry in hits})
    print(f"roadmap output(s) found but category is not programme-plan (seen: {seen})", file=sys.stderr)
    sys.exit(1)
PY
    then
      ok ROADMAP-STUDIO "published outputs index carries a roadmap output with category programme-plan"
    else
      no ROADMAP-STUDIO "published outputs index carries a roadmap output with category programme-plan"
    fi

    if [ -n "$documents_file" ] && python3 -I - "$documents_file" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as handle:
    data = json.load(handle)
documents = data.get("documents") if isinstance(data, dict) else data
if not isinstance(documents, list):
    print("documents index carries no documents list", file=sys.stderr)
    sys.exit(1)
found = False
for doc in documents:
    if not isinstance(doc, dict):
        continue
    source = str(doc.get("source") or "")
    path = str(doc.get("path") or "")
    title = str(doc.get("title") or "").lower()
    if "V2-ROADMAP" in source.upper() or "v2-roadmap" in path.lower():
        found = True
        break
    if "studio roadmap" in title or "v2 roadmap" in title or ("roadmap" in title and "merqi" in title):
        found = True
        break
if not found:
    print("no V2 roadmap document in the published documents index", file=sys.stderr)
    sys.exit(1)
PY
    then
      ok ROADMAP-STUDIO "published documents index carries the V2 roadmap document"
    else
      no ROADMAP-STUDIO "published documents index carries the V2 roadmap document"
    fi
    ;;

  M8-LIVE-DOCS)
    load_token || exit 2
    if [ -z "${STRATEGY_SET_ID:-}" ]; then
      echo "FAIL: M8-LIVE-DOCS needs STRATEGY_SET_ID (the id returned by strategy.set_create live)" >&2
      exit 2
    fi
    api="${CONVEYOR_URL:-https://conveyor.nonagentic.ai}"
    api="${api%/}"
    tmp="$(mktemp -d "${TMPDIR:-/tmp}/studio-roadmap.XXXXXX")"
    trap 'rm -rf "$tmp"' EXIT
    payload="$(python3 -I -c 'import json,sys; print(json.dumps({"input": {"strategy_set_id": sys.argv[1]}}))' "$STRATEGY_SET_ID")"
    http_request POST "$api/api/actions/strategy.set_get/invocations" "$TOKEN" "$payload" \
      "$tmp/set.json" "$tmp/set.status" || exit 1
    st="$(cat "$tmp/set.status")"
    if is_2xx "$st"; then
      ok M8-LIVE-DOCS "strategy.set_get returned HTTP $st"
    else
      no M8-LIVE-DOCS "strategy.set_get returned HTTP $st"
    fi

    if is_2xx "$st" && python3 -I - "$tmp/set.json" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as handle:
    body = json.load(handle)
out = body.get("output", body) if isinstance(body, dict) else body
if not isinstance(out, dict):
    print("output is not an object", file=sys.stderr)
    sys.exit(1)


def find_element(out, key):
    aliases = {
        "icp": ("icp", "ideal_customer_profile", "ideal-customer-profile"),
    }.get(key, (key,))
    containers = [out]
    for sub in ("set", "elements", "strategy", "strategy_set"):
        value = out.get(sub)
        if isinstance(value, dict):
            containers.append(value)
        elif isinstance(value, list):
            for item in value:
                if isinstance(item, dict):
                    containers.append(item)
    for container in containers:
        for name in aliases:
            if name in container and container[name] not in (None, "", [], {}):
                return True
    for value in out.values():
        if isinstance(value, list):
            for item in value:
                if isinstance(item, dict):
                    kind = str(item.get("kind") or item.get("element") or item.get("name") or item.get("type") or "").lower()
                    if kind in aliases:
                        return True
    return False


missing = [key for key in ("positioning", "icp", "personas", "messaging") if not find_element(out, key)]
if missing:
    print("missing strategy elements: " + ", ".join(missing), file=sys.stderr)
    sys.exit(1)
PY
    then
      ok M8-LIVE-DOCS "strategy set carries positioning, ICP, personas and messaging"
    else
      no M8-LIVE-DOCS "strategy set carries positioning, ICP, personas and messaging"
    fi

    if is_2xx "$st" && python3 -I - "$tmp/set.json" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as handle:
    body = json.load(handle)
out = body.get("output", body) if isinstance(body, dict) else body
if not isinstance(out, dict):
    print("output is not an object", file=sys.stderr)
    sys.exit(1)
claims = out.get("claims")
if not isinstance(claims, list) or not claims:
    print("claims missing or empty", file=sys.stderr)
    sys.exit(1)
for index, claim in enumerate(claims):
    if not isinstance(claim, dict):
        print(f"claim[{index}] is not an object", file=sys.stderr)
        sys.exit(1)
    if claim.get("status") != "approved":
        print(f"claim[{index}] status={claim.get('status')!r}", file=sys.stderr)
        sys.exit(1)
    for field in ("approval_id", "approved_by", "approved_at"):
        if not claim.get(field):
            print(f"claim[{index}] missing {field}", file=sys.stderr)
            sys.exit(1)
    source = claim.get("source")
    resolved = False
    if isinstance(source, dict):
        if source.get("published_at"):
            resolved = True
    elif isinstance(source, str) and source:
        if claim.get("source_published_at"):
            resolved = True
        elif isinstance(claim.get("source_document"), dict) and claim["source_document"].get("published_at"):
            resolved = True
    if not resolved:
        print(f"claim[{index}] has no resolved source with published_at", file=sys.stderr)
        sys.exit(1)
PY
    then
      ok M8-LIVE-DOCS "every claim is approved with approval_id, approved_by, approved_at and a resolved source with published_at"
    else
      no M8-LIVE-DOCS "every claim is approved with approval_id, approved_by, approved_at and a resolved source with published_at"
    fi

    if is_2xx "$st" && python3 -I - "$tmp/set.json" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as handle:
    body = json.load(handle)
out = body.get("output", body) if isinstance(body, dict) else body
if not isinstance(out, dict):
    print("output is not an object", file=sys.stderr)
    sys.exit(1)
identity = out.get("brand_identity")
if not isinstance(identity, dict):
    print("brand_identity is null or not an object", file=sys.stderr)
    sys.exit(1)
approval = identity.get("approval") if isinstance(identity.get("approval"), dict) else {}


def field(name):
    value = identity.get(name)
    if value not in (None, ""):
        return value
    return approval.get(name)


if identity.get("status") != "approved":
    print(f"brand_identity status={identity.get('status')!r}", file=sys.stderr)
    sys.exit(1)
for name in ("approved_by", "approved_version", "approved_at"):
    if field(name) in (None, ""):
        print(f"brand_identity missing {name}", file=sys.stderr)
        sys.exit(1)
for name in ("brand_facts", "brand_facts_provenance"):
    if name not in identity or identity.get(name) is None:
        print(f"brand_identity missing {name}", file=sys.stderr)
        sys.exit(1)
PY
    then
      ok M8-LIVE-DOCS "brand_identity is approved (approved_by, approved_version, approved_at) with brand_facts and brand_facts_provenance"
    else
      no M8-LIVE-DOCS "brand_identity is approved (approved_by, approved_version, approved_at) with brand_facts and brand_facts_provenance"
    fi

    # Best-effort: the published studio outputs index is public and may carry the approved set.
    # When it is not reachable or carries no strategy/brand entry, note it instead of failing;
    # the published studio data itself is asserted by ROADMAP-STUDIO.
    studio="${STUDIO_URL:-https://conveyor.nonagentic.ai/design/}"
    studio="${studio%/}/"
    insp=""
    if [ -n "${STUDIO_DATA_FILE:-}" ]; then
      if [ -d "$STUDIO_DATA_FILE" ]; then
        insp="$(first_existing "$STUDIO_DATA_FILE/docs/outputs.js" "$STUDIO_DATA_FILE/outputs.js")"
      elif [ -f "$STUDIO_DATA_FILE" ]; then
        local_dir="$(dirname "$STUDIO_DATA_FILE")"
        insp="$(first_existing "$local_dir/../docs/outputs.js" "$local_dir/outputs.js" "$local_dir/docs/outputs.js")"
      fi
    else
      if http_request GET "${studio}docs/outputs.js" "" "" "$tmp/studio-outputs.js" "$tmp/studio-outputs.status" 2>/dev/null; then
        if is_2xx "$(cat "$tmp/studio-outputs.status")"; then
          insp="$tmp/studio-outputs.js"
        fi
      fi
    fi
    if [ -n "$insp" ] && python3 -I - "$insp" <<'PY'
import json
import sys

try:
    text = open(sys.argv[1], encoding="utf-8").read()
    payload = text.split("=", 1)[1].strip()
    if payload.endswith(";"):
        payload = payload[:-1].strip()
    data = json.loads(payload)
    entries = data.get("outputs", []) if isinstance(data, dict) else []
except Exception:
    sys.exit(1)
for entry in entries:
    if not isinstance(entry, dict):
        continue
    fields = " ".join(str(entry.get(key) or "") for key in ("title", "category", "unit", "project_key")).lower()
    if "strategy" in fields or "brand" in fields:
        sys.exit(0)
sys.exit(1)
PY
    then
      ok M8-LIVE-DOCS "approved strategy/brand documents are readable in the published studio outputs"
    else
      note M8-LIVE-DOCS "published studio Documents match not determinable from outputs.js; published studio data is asserted by ROADMAP-STUDIO"
    fi
    ;;

  *)
    usage
    ;;
esac

case "$mode" in
  REM.2 | ROADMAP-DOC | M8-PLAN | ROADMAP-LIVE-ROWS | ROADMAP-WBS | ROADMAP-STUDIO | M8-LIVE-DOCS)
    echo "studio_roadmap ($mode): $pass passed, $fail failed"
    [ "$fail" -eq 0 ]
    ;;
  ROADMAP-ROWS)
    ;;
esac
