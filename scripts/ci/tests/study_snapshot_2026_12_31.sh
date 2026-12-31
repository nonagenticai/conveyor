#!/usr/bin/env bash
# Offline contract for the 2026-12-31 study re-measure (conveyor#1750, verified on the
# snapshot refresh of bundle d93d77a9e1, 2,716 documents, 435 contracts).
#
# @verify=R1750.P1 the newest study snapshot carries the schema, bundle manifest, four source hashes and 2,716 documents
# @verify=R1750.P2 the study page §5 states the newest snapshot's figures and names every unlinked project
# @verify=R1750.P3 the freshness instrument fixture reads and compares the three re-measured sections
#
# Offline: reads committed evidence and the page; the freshness fixture is a loopback fixture.
# Usage: bash scripts/ci/tests/study_snapshot_2026_12_31.sh [R1750.P1|R1750.P2|R1750.P3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1750.P1|R1750.P2|R1750.P3) ;;
  *) echo "study_snapshot_2026_12_31.sh: unknown scenario $only (want R1750.P1|R1750.P2|R1750.P3)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

NEWEST="docs/evidence/study-snapshot-2026-12-31"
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
    and d.get("manifest", {}).get("generated_at") == "2026-12-30T07:19:56.067332+00:00"
    and d.get("manifest", {}).get("git_sha") == "8d5494d8dd919e56a472a8fb45180325251dfb4c"
    and d.get("manifest", {}).get("migration", {}).get("version") == 332
    and len(sources) == 4
    and set(sources) == {"programme.json", "msp.json", "architecture.json", "artefacts.json"}
    and all(re.fullmatch(r"[0-9a-f]{64}", str(v)) for v in sources.values())
    and pin.get("bundle_commit") == "d93d77a9e1c328090da903cdc2de3097879631e2"
    and pin.get("outputs") == 2716
    and pin.get("generated_at") == d["manifest"]["generated_at"]
    and f["artefacts"]["documents"] == 2716
    and f["artefacts"]["documents_published"] == 2716
    and f["artefacts"]["governed_assets"] == 371
    and f["projects"]["total"] == 87
    and f["projects"]["status"]["active"] == 76
    and f["projects"]["status"].get("closed", 0) == 5
    and f["contracts"]["projects_without_live_contract"] == 9
    and f["streams"]["unassigned"] == 26
    and f["iterations"]["total"] == 165
    and f["benefit_dependencies"]["total"] == 4
    and f["plan_bindings"]["total"] == 9
)
sys.exit(0 if ok else 1)
PY
  then
    ok "R1750.P1 the newest study snapshot carries the 2026-12-30T07:19Z live figures (bundle d93d77a9e1, 2,716 documents, 435 contracts)"
  else
    bad "R1750.P1 the newest study snapshot is missing a required field or figure"
  fi
fi

if wants R1750.P2; then
  missing=""
  for needle in \
    "measured 2026-12-31" \
    "bundle **d93d77a9e1**" \
    "2,716 of 2,716 documents" \
    "87 projects" \
    "5 closed, 76 active" \
    "26 unassigned projects" \
    "435 architecture contracts: 180 live and 174 superseded" \
    "study-snapshot-2026-12-31/figures.json" \
    "M8"; do
    grep -qF "$needle" "$PAGE" || missing="$missing '$needle'"
  done
  if grep -qF "411 architecture contracts: 159 live and 171 superseded" "$PAGE"; then
    missing="$missing 'stale 411/159/171 contracts'"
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
