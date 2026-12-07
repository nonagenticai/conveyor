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
# @verify=REMEASURE3.1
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

# 2b. the design page states the newest evidence's documents and contracts figures (#1829). The
# expected strings are derived from figures.json, so a re-measure that updates the evidence without
# the page reds here — the page↔evidence consistency the freshness checker does not read.
# @verify=REMEASURE3.2
PAGE="docs/design/Program_Architecture_and_Benefits_Realization.md"
if [ -n "$LATEST" ] && [ -f "$PAGE" ]; then
  documents="$(jq -r '.figures.artefacts.documents' "$figures")"
  published="$(jq -r '.figures.artefacts.documents_published' "$figures")"
  total="$(jq -r '.figures.contracts.total' "$figures")"
  live="$(jq -r '.figures.contracts.live' "$figures")"
  superseded="$(jq -r '.figures.contracts.superseded' "$figures")"
  documents_fmt="$(python3 -c 'import sys; print(f"{int(sys.argv[1]):,}")' "$documents")"
  published_fmt="$(python3 -c 'import sys; print(f"{int(sys.argv[1]):,}")' "$published")"
  contracts_block="$(grep -A2 -F "architecture contracts:" "$PAGE")"
  missing_keys=""
  key_count="$(jq -r '.figures.contracts.projects_without_live_contract_keys | length' "$figures")"
  while IFS= read -r key; do
    [ -n "$key" ] || continue
    printf '%s' "$contracts_block" | grep -qF "$key" || missing_keys="$missing_keys $key"
  done < <(jq -r '.figures.contracts.projects_without_live_contract_keys[]' "$figures" 2>/dev/null)
  if [ "${key_count:-0}" -ge 1 ] \
      && grep -qF "$published_fmt of $documents_fmt documents" "$PAGE" \
      && grep -qF "$total architecture contracts: $live live and $superseded superseded" "$PAGE" \
      && [ -z "$missing_keys" ]; then
    ok "the design page states the newest evidence's documents ($published_fmt of $documents_fmt) and contracts ($total/$live/$superseded), naming every project without a live contract"
  else
    bad "the design page must state $published_fmt of $documents_fmt documents, $total architecture contracts ($live live, $superseded superseded) and name the projects without a live contract:$missing_keys"
  fi
else
  bad "the newest evidence or the design page is missing for the page-figure check"
fi

# 3. the design page no longer declares that the public snapshot carries no iteration section.
# @verify=study-gap-removed
if [ -f "$PAGE" ] && ! grep -qF 'The public snapshot carries no iteration section' "$PAGE"; then
  ok "the design page no longer declares the iteration gap"
else
  bad "the design page must exist and must not carry 'The public snapshot carries no iteration section'"
fi

exit "$fail"
