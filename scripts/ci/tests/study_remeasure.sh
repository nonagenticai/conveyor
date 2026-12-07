#!/usr/bin/env bash
# Study re-measure acceptance (#1755): the checker fixture proves the three re-measured sections
# (iterations, benefit dependencies, plan bindings) are read and compared; the newest evidence
# snapshot carries their figures with no supplementary live reads and a README naming each
# section; and the design page no longer declares the iteration gap. Offline, no database.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# 1. the checker fixture reads and compares all three sections (parity and drift).
# @verify=study-snapshot-sections
if log="$(bash scripts/ci/tests/check_study_freshness.sh 2>&1)"; then
  ok "the freshness fixture reads and compares the three sections"
else
  bad "the freshness fixture must read and compare the three sections"
  printf '%s\n' "$log"
fi

# 2. the newest evidence snapshot carries the three figures and no supplementary live reads.
# @verify=study-remeasure-from-snapshot
LATEST=""
while IFS= read -r dir; do
  [ -n "$dir" ] || continue
  if [ -f "$dir/figures.json" ]; then LATEST="$dir"; break; fi
done < <(ls -d docs/evidence/study-snapshot-*/ 2>/dev/null | sed 's:/$::' | sort -r)
if [ -z "$LATEST" ]; then
  bad "no docs/evidence/study-snapshot-*/figures.json found"
else
  figures="$LATEST/figures.json"
  if jq -e '.supplementary_live_reads == null' "$figures" > /dev/null \
      && jq -e '.figures.iterations.total' "$figures" > /dev/null \
      && jq -e '.figures.benefit_dependencies.total' "$figures" > /dev/null \
      && jq -e '.figures.plan_bindings.total' "$figures" > /dev/null; then
    ok "the newest snapshot ($LATEST) carries the three figures with no supplementary live reads"
  else
    bad "the newest snapshot ($LATEST) must carry iterations/benefit_dependencies/plan_bindings totals with supplementary_live_reads null"
  fi
  readme="$LATEST/README.md"
  if [ -f "$readme" ] \
      && grep -qF 'architecture.iterations' "$readme" \
      && grep -qF 'msp.benefit_dependencies' "$readme" \
      && grep -qF 'msp.plan_bindings' "$readme"; then
    ok "the snapshot README names architecture.iterations, msp.benefit_dependencies and msp.plan_bindings"
  else
    bad "the snapshot README must name architecture.iterations, msp.benefit_dependencies and msp.plan_bindings"
  fi
fi

# 3. the design page no longer declares that the public snapshot carries no iteration section.
# @verify=study-gap-removed
PAGE="docs/design/Program_Architecture_and_Benefits_Realization.md"
if [ -f "$PAGE" ] && ! grep -qF 'The public snapshot carries no iteration section' "$PAGE"; then
  ok "the design page no longer declares the iteration gap"
else
  bad "the design page must exist and must not carry 'The public snapshot carries no iteration section'"
fi

exit "$fail"
