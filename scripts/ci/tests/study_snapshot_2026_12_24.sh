#!/usr/bin/env bash
# Offline contract for the 2026-12-24 study re-measure (conveyor#1750, verified on the
# second same-day snapshot refresh landed by #3610: bundle 2513384d, 2,220 documents).
#
# @verify=R1750.P1 the newest study snapshot carries the schema, bundle manifest, four source hashes and 2,220 documents
# @verify=R1750.P2 the study page §5 states the newest snapshot's figures and names every unlinked project
# @verify=R1750.P3 the freshness instrument fixture reads and compares the three re-measured sections
#
# Offline: reads committed evidence and the page; the freshness fixture is a loopback fixture.
# Usage: bash scripts/ci/tests/study_snapshot_2026_12_24.sh [R1750.P1|R1750.P2|R1750.P3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1750.P1|R1750.P2|R1750.P3) ;;
  *) echo "study_snapshot_2026_12_24.sh: unknown scenario $only (want R1750.P1|R1750.P2|R1750.P3)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

NEWEST="docs/evidence/study-snapshot-2026-12-24"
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
    and d.get("manifest", {}).get("generated_at") == "2026-12-24T15:24:35.500425+00:00"
    and d.get("manifest", {}).get("git_sha") == "e1da7b1dc88cd7b2c6e84eeb8de45d9ab1655bee"
    and d.get("manifest", {}).get("migration", {}).get("version") == 289
    and len(sources) == 4
    and set(sources) == {"programme.json", "msp.json", "architecture.json", "artefacts.json"}
    and all(re.fullmatch(r"[0-9a-f]{64}", str(v)) for v in sources.values())
    and pin.get("bundle_commit") == "2513384d524594ac3be7e640cbfb46c92e853b51"
    and pin.get("outputs") == 2220
    and pin.get("generated_at") == d["manifest"]["generated_at"]
    and f["artefacts"]["documents"] == 2220
    and f["artefacts"]["documents_published"] == 2220
    and f["artefacts"]["governed_assets"] == 315
    and f["projects"]["total"] == 82
    and f["projects"]["status"]["active"] == 67
    and f["projects"]["status"]["closed"] == 10
    and f["contracts"]["projects_without_live_contract"] == 28
    and f["contracts"]["total"] == 321
    and f["contracts"]["live"] == 153
    and f["streams"]["unassigned"] == 21
    and f["iterations"]["total"] == 165
    and f["benefit_dependencies"]["total"] == 4
    and f["plan_bindings"]["total"] == 9
)
sys.exit(0 if ok else 1)
PY
  then
    ok "R1750.P1 the newest study snapshot carries the 2026-12-24T15:24Z live figures (bundle 2513384d, 2,220 documents)"
  else
    bad "R1750.P1 the newest study snapshot is missing a required field or figure"
  fi
fi

if wants R1750.P2; then
  missing=""
  for needle in \
    "measured 2026-12-25" \
    "bundle **2513384d**" \
    "2,220 of 2,220 documents" \
    "82 projects" \
    "10 closed, 67 active" \
    "21 unassigned projects" \
    "321 architecture contracts: 153 live and 167 superseded" \
    "study-snapshot-2026-12-24/figures.json" \
    "PROCESS-FLOW-PROBE-2026-12-24"; do
    grep -qF "$needle" "$PAGE" || missing="$missing '$needle'"
  done
  if grep -qF "2,219 of 2,219 documents" "$PAGE"; then
    missing="$missing 'stale 2,219 of 2,219 documents'"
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
