#!/usr/bin/env bash
# Offline contract for the 2026-12-27 study re-measure (conveyor#1750, verified on the
# re-baseline snapshot bundle d3242e469f9b, 2,260 documents).
#
# @verify=R1750.P1 the newest study snapshot carries the schema, bundle manifest, four source hashes and 2,260 documents
# @verify=R1750.P2 the study page §5 states the newest snapshot's figures and names every unlinked project
# @verify=R1750.P3 the freshness instrument fixture reads and compares the three re-measured sections
#
# Offline: reads committed evidence and the page; the freshness fixture is a loopback fixture.
# Usage: bash scripts/ci/tests/study_snapshot_2026_12_26.sh [R1750.P1|R1750.P2|R1750.P3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1750.P1|R1750.P2|R1750.P3) ;;
  *) echo "study_snapshot_2026_12_26.sh: unknown scenario $only (want R1750.P1|R1750.P2|R1750.P3)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

NEWEST="docs/evidence/study-snapshot-2026-12-27"
PAGE="docs/design/Program_Architecture_and_Benefits_Realization.md"
PIN="docs/evidence/design-pack-snapshot-pin.json"

if wants R1750.P1; then
  if python3 -I - "$NEWEST/figures.json" "$PIN" <<'PY'
import json, re, sys
d = json.load(open(sys.argv[1], encoding="utf-8"))
pin = json.load(open(sys.argv[2], encoding="utf-8"))
f = d["figures"]
sources = d.get("source_files", {})
ok = (
    d.get("schema") == "study-snapshot/v1"
    and bool(d.get("measured_at"))
    and bool(d.get("command"))
    and bool(d.get("transport"))
    and d.get("supplementary_live_reads") is None
    and d.get("manifest", {}).get("generated_at") == "2026-12-27T06:18:36.529657+00:00"
    and d.get("manifest", {}).get("git_sha") == "4b68fda4a15a798e24dd338f5e65003be9a9d7b0"
    and d.get("manifest", {}).get("migration", {}).get("version") == 331
    and len(sources) == 4
    and set(sources) == {"programme.json", "msp.json", "architecture.json", "artefacts.json"}
    and all(re.fullmatch(r"[0-9a-f]{64}", str(v)) for v in sources.values())
    and pin.get("bundle_commit") == "d3242e469f9b7685d5511679654312e9398d9079"
    and pin.get("outputs") == 2260
    and pin.get("generated_at") == d["manifest"]["generated_at"]
    and f["artefacts"]["documents"] == 2260
    and f["artefacts"]["documents_published"] == 2260
    and f["artefacts"]["governed_assets"] == 318
    and f["projects"]["total"] == 84
    and f["projects"]["status"]["active"] == 79
    and f["projects"]["status"].get("closed", 0) == 0
    and f["contracts"]["projects_without_live_contract"] == 30
    and f["streams"]["unassigned"] == 23
    and f["iterations"]["total"] == 165
    and f["benefit_dependencies"]["total"] == 4
    and f["plan_bindings"]["total"] == 9
)
sys.exit(0 if ok else 1)
PY
  then
    ok "R1750.P1 the newest study snapshot carries the re-baseline 2026-12-27T06:18Z live figures (bundle d3242e469f9b, 2,260 documents)"
  else
    bad "R1750.P1 the newest study snapshot is missing a required field or figure"
  fi
fi

if wants R1750.P2; then
  missing=""
  for needle in \
    "measured 2026-12-27" \
    "bundle **d3242e469f9b**" \
    "2,260 of 2,260 documents" \
    "84 projects" \
    "0 closed, 79 active" \
    "23 unassigned projects" \
    "334 architecture contracts: 155 live and 170 superseded" \
    "study-snapshot-2026-12-27/figures.json" \
    "PROCESS-FLOW-PROBE-2026-12-24"; do
    grep -qF "$needle" "$PAGE" || missing="$missing '$needle'"
  done
  if grep -qF "2,227 of 2,227 documents" "$PAGE"; then
    missing="$missing 'stale 2,227 of 2,227 documents'"
  fi
  if [ -z "$missing" ]; then
    ok "R1750.P2 the study page states the newest snapshot's figures and names every unlinked project"
  else
    bad "R1750.P2 the study page lags the newest snapshot:$missing"
  fi
fi

if wants R1750.P3; then
  if bash scripts/ci/tests/check_study_freshness.sh >/dev/null 2>&1; then
    ok "R1750.P3 the freshness instrument fixture reads and compares the three re-measured sections"
  else
    bad "R1750.P3 the freshness instrument fixture failed"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
