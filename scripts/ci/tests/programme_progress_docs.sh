#!/usr/bin/env bash
# programme_progress_docs.sh — acceptance for conveyor#2841 (PROGDOC.1–PROGDOC.11).
#
# Usage: bash scripts/ci/tests/programme_progress_docs.sh PROGDOC.N
#
# Runs in a clean checkout without the design-pack-data bundle: every scenario asserts the
# tracked documentation/source contract. When the installed bundle data exists (snapshot.js,
# msp.json, programme.json, artefacts.json, coverage.js, docs/outputs.js) the stronger checks run
# too: check-study-freshness.py over the snapshot, study_remeasure.sh, check-data-architecture.py,
# and the Playwright studio surface check when playwright-core is resolvable and Chrome exists.
# Generated docs/design/docs pages are never required in a clean checkout.
#
# @verify=PROGDOC.1 the progress dossier exists with the measured programme record
# @verify=PROGDOC.2 the definition set lists P0 definition documents with working links
# @verify=PROGDOC.3 benefit profiles and realisation read as text and measured values
# @verify=PROGDOC.4 tranche states, authorisation and reconciliation are truthful
# @verify=PROGDOC.5 the Progress tab summarises programme health, provenance and documentation
# @verify=PROGDOC.6 output titles, project keys and dependency edges link or state their bounds
# @verify=PROGDOC.7 current operational docs say Postgres 19 and link the progress record
# @verify=PROGDOC.8 the benefits and programme corpus names its true profiles and live record
# @verify=PROGDOC.9 the programme study is re-measured on the 2026-12-15 bundle
# @verify=PROGDOC.10 stale design-pack documentation is corrected
# @verify=PROGDOC.11 the programme, merqi and architecture corpus states the measured truth
set -euo pipefail

ID="${1:-}"
case "$ID" in
  PROGDOC.1|PROGDOC.2|PROGDOC.3|PROGDOC.4|PROGDOC.5|PROGDOC.6|PROGDOC.7|PROGDOC.8|PROGDOC.9|PROGDOC.10|PROGDOC.11|all) ;;
  *) echo "usage: $0 PROGDOC.1..PROGDOC.11|all" >&2; exit 2 ;;
esac

# `all` is the design-pack data-list entry: every scenario's static contract once, then the one
# Playwright progress check (when the full pack and playwright are present) rather than one per
# scenario. The per-scenario invocation keeps its own browser check for the Verify command.
if [ "$ID" = "all" ]; then
  all_rc=0
  for n in 1 2 3 4 5 6 7 8 9 10 11; do
    PROGDOC_SKIP_BROWSER=1 bash "${BASH_SOURCE[0]}" "PROGDOC.$n" || all_rc=1
  done
  if [ "$all_rc" -eq 0 ]; then
    PROGDOC_BROWSER_ONLY=1 bash "${BASH_SOURCE[0]}" PROGDOC.5 || all_rc=1
  fi
  exit "$all_rc"
fi

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$ROOT" ]; then
  ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
fi
cd "$ROOT"

fail=0
ok() { echo "ok: $ID $1"; }
bad() { echo "FAIL: $ID $1" >&2; fail=1; }

has() {
  local file="$1" text="$2" label="$3"
  if [ -f "$file" ] && grep -qF -- "$text" "$file"; then ok "$label"; else bad "$label (missing '$text' in $file)"; fi
}
has_re() {
  local file="$1" pattern="$2" label="$3"
  if [ -f "$file" ] && grep -qE -- "$pattern" "$file"; then ok "$label"; else bad "$label (missing pattern '$pattern' in $file)"; fi
}
lacks() {
  local file="$1" text="$2" label="$3"
  if [ ! -f "$file" ]; then bad "$label (missing file $file)"; return; fi
  if grep -qF -- "$text" "$file"; then bad "$label ('$text' present in $file)"; else ok "$label"; fi
}
need() {
  local file="$1" label="$2"
  if [ -f "$file" ]; then ok "$label"; else bad "$label (missing $file)"; fi
}
at_least() {
  local count="$1" min="$2" label="$3"
  if [ "$count" -ge "$min" ]; then ok "$label ($count >= $min)"; else bad "$label (got $count, expected >= $min)"; fi
}

have_bundle=0
if [ -f docs/design/data/snapshot.js ] && [ -f docs/design/data/msp.json ] \
   && [ -f docs/design/data/programme.json ] && [ -f docs/design/data/artefacts.json ] \
   && [ -f docs/design/data/coverage.js ] && [ -f docs/design/docs/outputs.js ]; then
  have_bundle=1
fi

browser_progress_check() {
  [ "${PROGDOC_SKIP_BROWSER:-0}" = "1" ] && return 0
  local script="docs/design/scripts/check-v2-progress.cjs"
  [ -f "$script" ] || { echo "note: $script absent; static assertions only"; return 0; }
  [ "$have_bundle" = 1 ] || { echo "note: design-pack bundle absent; Playwright progress check skipped"; return 0; }
  if node -e 'require.resolve("playwright-core")' >/dev/null 2>&1; then
    if node "$script"; then ok "the Playwright studio progress check passes"; else
      bad "the Playwright studio progress check failed"; return 1
    fi
  elif NODE_PATH=/Users/georgedekker/node_modules node -e 'require.resolve("playwright-core")' >/dev/null 2>&1; then
    if NODE_PATH=/Users/georgedekker/node_modules node "$script"; then ok "the Playwright studio progress check passes"; else
      bad "the Playwright studio progress check failed"; return 1
    fi
  else
    echo "note: playwright-core is not resolvable; static assertions only"
  fi
  return 0
}

if [ "${PROGDOC_BROWSER_ONLY:-0}" = "1" ]; then
  browser_progress_check
  exit "$?"
fi

case "$ID" in
  PROGDOC.1)
    D="docs/plans/PROGRAMME-PROGRESS.md"
    need "$D" "the programme progress dossier exists"
    for heading in \
      "## 1. Programme at a glance" \
      "## 2. Definition set map" \
      "## 3. Tranches" \
      "## 4. Projects" \
      "## 5. Benefits" \
      "## 6. Standards and architecture" \
      "## 7. Evidence, claims and provenance" \
      "## 8. Documentation map"; do
      has "$D" "$heading" "the dossier carries $heading"
    done
    has "$D" "58 published snapshot projects of 70 seed rows" "the dossier states 58 live projects of 70 seed"
    has "$D" "17 tranches" "the dossier states 17 tranches"
    has "$D" "2,164" "the dossier states 2,164 published outputs"
    has "$D" "9 benefit profiles" "the dossier states 9 benefit profiles"
    has "$D" "176 typed dependencies" "the dossier states 176 typed dependencies"
    has "$D" "2,289" "the dossier states 2,289 standards artefacts"
    # Every definition-set row in §2 links its rendered docs/output-<id>.html page.
    sec2="$(awk '/^## 2\. /{f=1;next}/^## 3\. /{f=0}f' "$D")"
    rows="$(printf '%s\n' "$sec2" | grep -c '^| `' || true)"
    linked="$(printf '%s\n' "$sec2" | grep '^| `' | grep -cE 'docs/output-[0-9a-f-]+\.html' || true)"
    at_least "$rows" 75 "the definition-set map lists its definition artefacts"
    if [ "$rows" -gt 0 ] && [ "$rows" = "$linked" ]; then
      ok "every definition artefact links its rendered docs/output-<id>.html page ($rows/$rows)"
    else
      bad "every definition artefact links its rendered page ($linked of $rows)"
    fi
    # Stale baseline counts may appear only as labelled history, never as current.
    if python3 -I - "$D" <<'PY'
import sys
text = open(sys.argv[1], encoding="utf-8").read()
bad = []
for number, line in enumerate(text.splitlines(), 1):
    if "48 projects" in line or "14 tranches" in line:
        low = line.lower()
        if not any(word in low for word in ("historical", "baseline", "not current", "stale", "published")):
            bad.append(f"{number}: {line}")
sys.exit(1 if bad else 0)
PY
    then ok "stale baseline counts (48 projects, 14 tranches) appear only as labelled history"; else
      bad "a stale baseline count appears as current"; fi
    ;;

  PROGDOC.2)
    V="docs/design/v2.js"
    has "$V" "definitionCategories" "v2.js defines the P0 programme definition-set category filter"
    has "$V" 'showing ${definitionDocs.length} definition documents of ${p0Total} P0 documents' "v2.js renders the shown-of-total definition count"
    has "$V" 'data-progress="definition-doc"' "every definition row links its rendered output page"
    has "$V" "docs/output-" "definition links target the docs/output-<id>.html pages"
    has "$V" "No definition-set document is published for this project." "the definition empty state is preserved"
    lacks "$V" '"Public"' "the placeholder Public column is gone"
    has "docs/design/scripts/check-v2-delivery.cjs" "the programme definition set renders" "the existing delivery check keeps its definition assertion"
    has "docs/design/scripts/check-v2-progress.cjs" "the definition set lists definition documents" "the progress check asserts the definition set"
    browser_progress_check || true
    ;;

  PROGDOC.3)
    V="docs/design/v2.js"
    has "$V" "const mspValueText" "v2.js has the structured-value formatter"
    has "$V" "mspValueText(chosen.objectives)" "profile objectives use the formatter"
    has "$V" "mspValueText(chosen.baseline)" "profile baseline uses the formatter"
    has "$V" "mspValueText(chosen.cost)" "profile cost uses the formatter"
    has "$V" "mspValueText(chosen.risks)" "profile risks use the formatter"
    has "$V" 'data-progress="realisation-row"' "realisation rows render from source.realisation"
    has "$V" 'data-progress="measurement-row"' "measurement rows render from source.measurements"
    has "$V" "data-progress=\"benefit-profile-doc\"" "a profile with a published output links its page"
    has "$V" "benefit-profile" "the profile document match requires a benefit-profile output"
    has "$V" "not measured" "a missing baseline keeps the honest not-measured wording"
    has "$V" "realisation: list(M.benefit_realisation)" "the snapshot source carries the realisation rows"
    has "$V" "measurements: list(M.benefit_measurements)" "the snapshot source carries the measurement rows"
    has "docs/design/scripts/check-v2-progress.cjs" "benefit profiles render no [object Object]" "the progress check asserts no [object Object]"
    browser_progress_check || true
    ;;

  PROGDOC.4)
    V="docs/design/v2.js"
    has "$V" "const mspTrancheTone" "v2.js has the truthful tranche tone helper"
    has "$V" "const mspTrancheBadge" "tranche states render through the tone helper"
    has "$V" "review_missing" "review_missing flags are rendered"
    has "$V" "authorised_at" "authorised_at is rendered"
    has "$V" "Project counts" "project counts are shown in the tranche detail"
    has "$V" "Reconciliation flags" "reconciliation flags are shown in the tranche detail"
    has "$V" "tranche_reconciliation" "the reconciliation rows are read"
    has "$V" "Review · tranche " "the existing tranche review heading stays"
    has "docs/design/scripts/check-v2-delivery.cjs" "Review · tranche 0" "the existing delivery check keeps its tranche assertion"
    has "docs/design/scripts/check-v2-progress.cjs" "tranche 15 shows its authorised_at and its review_missing flag" "the progress check asserts tranche 15 truth"
    browser_progress_check || true
    ;;

  PROGDOC.5)
    V="docs/design/v2.js"
    has "$V" '"Progress"' "MSP_TABS includes the Progress tab"
    has "$V" "function mspProgress" "the Progress renderer exists"
    has "$V" "Programme status" "the Progress tab renders the programme status panel"
    has "$V" "Documentation links" "the Progress tab renders the documentation links panel"
    for href in \
      "docs/plans/PROGRAMME-PROGRESS.html" \
      "docs/plans/P0-programme-definition.html" \
      "docs/plans/CAPABILITY-PROGRAMME-DOSSIER.html" \
      "docs/plans/benefits/BENEFITS-STRATEGY.html" \
      "docs/plans/benefits/REALIZATION-PLAN.html" \
      "docs/design/Program_Architecture_and_Benefits_Realization.html" \
      "docs/plans/architecture/current-state.html" \
      "docs/plans/architecture/future-state.html" \
      "docs/plans/architecture/capability-model.html" \
      "docs/plans/architecture/plateau-plan.html" \
      "docs/plans/architecture/service-catalogue.html" \
      "docs/plans/architecture/resource-gap-analysis.html" \
      "docs/plans/architecture/programme-architecture.html" \
      "docs/plans/architecture/state-by-tranche.html"; do
      has "$V" "$href" "Progress links $href"
    done
    has "$V" "programme_health" "Progress reads programme_health"
    has "$V" "with_source_commit" "Progress reports provenance with_source_commit"
    has "$V" "CONVEYOR_STANDARDS" "Progress reads the standards record when present"
    has "$V" "claims ledger not in this pack" "Progress states an absent claims ledger honestly"
    has "docs/design/scripts/check-v2-progress.cjs" "Progress has no horizontal overflow at" "the progress check asserts no overflow at 390/1024/1440"
    has "docs/design/scripts/check-v2-progress.cjs" "for (const width of [1440, 1024, 390])" "the progress check exercises 1440, 1024 and 390 px"
    has "docs/design/scripts/check-v2-progress.cjs" "signed-in Progress shows" "the progress check asserts signed-in mode"
    has "docs/design/scripts/check-v2-progress.cjs" "design-study Progress" "the progress check asserts design-study mode"
    browser_progress_check || true
    ;;

  PROGDOC.6)
    V="docs/design/v2.js"
    has "$V" 'data-progress="output-doc"' "public expected outputs link the output title"
    has "$V" 'data-progress="portfolio-project"' "public portfolio project rows link the project"
    has "$V" 'href="#projects/${E(p.id)}"' "portfolio project links use #projects/<projectId>"
    has "$V" 'showing ${shownDependencies.length} of ${dependencies.length} dependency edges' "the dependency panel states its shown-of-total count"
    has "docs/design/scripts/check-v2-progress.cjs" "a published output title on the project page links docs/output-<id>.html" "the progress check asserts output links"
    has "docs/design/scripts/check-v2-progress.cjs" "every portfolio project row links #projects/<projectId>" "the progress check asserts project links"
    has "docs/design/scripts/check-v2-progress.cjs" "the dependency panel states its truncation honestly" "the progress check asserts the dependency count note"
    browser_progress_check || true
    ;;

  PROGDOC.7)
    for doc in README.md CONTRIBUTING.md docs/runbooks/walk-local-suite.md; do
      need "$doc" "$doc exists"
      lacks "$doc" "Postgres 18" "$doc makes no current Postgres 18 claim"
      has_re "$doc" 'Postgre(s|SQL)? 19' "$doc states Postgres 19"
    done
    has "README.md" "studio.html" "README links the studio"
    has "README.md" "PROGRAMME-PROGRESS" "README links the programme progress record"
    has "README.md" "P0-programme-definition.md" "README links the programme definition"
    if [ -f docs/design/docs/README.html ] && [ -f docs/design/docs/plans/PROGRAMME-PROGRESS.html ]; then
      if python3 docs/design/scripts/build-docs.py --check >/dev/null 2>&1; then
        ok "build-docs --check passes with the rendered README and progress page"
      else
        bad "build-docs --check failed"
      fi
      if node docs/design/scripts/check-docs.cjs >/dev/null 2>&1; then
        ok "check-docs passes with the rendered README and progress page"
      else
        bad "check-docs failed"
      fi
      has "docs/design/docs/documents.json" "README.md" "the document index includes README"
      has "docs/design/docs/documents.json" "P0-programme-definition" "the document index includes the programme definition"
    else
      echo "note: rendered docs/design/docs pages are absent in this checkout; build-docs/check-docs are not required here"
    fi
    ;;

  PROGDOC.8)
    B="docs/plans/benefits/README.md"
    need "$B" "the benefits index exists"
    has "$B" "B1–B12 and B-LOOP" "the benefits index names B1–B12 and B-LOOP"
    has "$B" "B1–B8, B-LOOP" "the index names the registered live profiles"
    has "$B" "B9–B12" "the index names the proposed profiles"
    has "$B" "not registered" "the index names B9–B12 as not registered live"
    has "$B" "B8 collision" "the B8 collision is named"
    has "docs/plans/benefits/B8.md" "B8 collision" "the B8 document names the collision"
    for f in B9.md B10.md B11.md B12.md; do
      has "docs/plans/benefits/$f" "proposed, not registered live" "$f marks itself proposed and unregistered"
    done
    P="docs/plans/P0-programme-definition.md"
    has "$P" "PROGRAMME-PROGRESS.md" "P0 points at the progress dossier"
    has "$P" "Progress and the live record (2026-12-16)" "the P0 pointer is dated"
    has "$P" "48 projects" "P0 names the stale 48 projects baseline"
    has "$P" "14 tranches" "P0 names the stale 14 tranches baseline"
    has "$P" "58 projects" "P0 names the live 58 projects"
    has "$P" "17 tranches" "P0 names the live 17 tranches"
    lacks "$P" "20 are published" "P0 no longer says 20 are published"
    ;;

  PROGDOC.9)
    E="docs/evidence/study-snapshot-2026-12-15"
    need "$E/figures.json" "the 2026-12-15 study figures exist"
    need "$E/README.md" "the 2026-12-15 study README exists"
    python3 -I - "$E/figures.json" <<'PY' && ok "the figures record 2,164 documents, 303 assets, 15/1/1 tranches, 17 reviews and 58 projects" || bad "the study figures disagree with the measured bundle"
import json, sys
d = json.load(open(sys.argv[1], encoding="utf-8"))
f = d["figures"]
ok = (
    f["artefacts"]["documents"] == 2164
    and f["artefacts"]["governed_assets"] == 303
    and f["tranches"]["total"] == 17
    and f["tranches"]["states"] == {"closed": 15, "authorised": 1, "planned": 1}
    and f["tranches"]["reviews"] == {"total": 17, "continue": 14, "pause": 1, "stop": 1, "close": 1}
    and f["projects"]["total"] == 58
    and f["benefits"]["profiles"] == 9
    and f["benefits"]["measurements"] == 27
    and f["benefits"]["transitions"] == 9
    and f["p0_definition_set"]["published_outputs"] == 36
)
sys.exit(0 if ok else 1)
PY
    S="docs/design/Program_Architecture_and_Benefits_Realization.md"
    has "$S" "2,164" "the study §5 states 2,164 documents"
    has "$S" "303" "the study §5 states 303 governed assets"
    has "$S" "15 closed / 1 authorised / 1 planned" "the study §5 states the tranche states"
    has "$S" "17 reviews (14 continue, 1 pause, 1 stop, 1 close)" "the study §5 states the review decisions"
    has "$S" "70 seed projects" "the study states 70 seed projects"
    has "$S" "58 live projects" "the study states 58 live projects"
    has "$S" "9 benefit profiles in all" "the study §7 states the realization projection and 9 profiles"
    has "$S" "2026-12-15" "the study §8 names the 2026-12-15 evidence"
    if [ "$have_bundle" = 1 ]; then
      if python3 -I - "$E/figures.json" <<'PY'
import hashlib, json, pathlib, sys
fig = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
bad = []
for name, expected in fig["source_files"].items():
    p = pathlib.Path("docs/design/data") / name
    if not p.exists():
        bad.append(f"{name} missing")
        continue
    doc = json.loads(p.read_text(encoding="utf-8"))
    canon = json.dumps(doc, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()
    got = hashlib.sha256(canon).hexdigest()
    if got != expected:
        bad.append(f"{name}: {got} != {expected}")
if bad:
    print("; ".join(bad), file=sys.stderr)
sys.exit(1 if bad else 0)
PY
      then ok "figures.json source hashes bind the four installed projection files"; else
        bad "figures.json source hashes do not bind the installed projection files"; fi
      if python3 -I scripts/ci/check-study-freshness.py --snapshot docs/design/data/snapshot.js >/dev/null 2>&1; then
        ok "check-study-freshness.py --snapshot exits 0 on the 2026-12-15 bundle"
      else
        bad "check-study-freshness.py --snapshot failed"
      fi
      if bash scripts/ci/tests/study_remeasure.sh >/dev/null 2>&1; then
        ok "study_remeasure.sh passes"
      else
        bad "study_remeasure.sh failed"
      fi
    else
      echo "note: design-pack bundle absent; live study freshness check skipped"
    fi
    ;;

  PROGDOC.10)
    R="docs/design/README.md"
    T="docs/design/STUDIO-SPEC.md"
    need "$R" "the design README exists"
    need "$T" "the studio spec exists"
    has "$R" "2,289 artefacts — 2,246 evidenced, 17 partial, 26 absent" "README states the 2,289 artefact record"
    has "$R" "54/54" "README states the 54/54 delivery briefs"
    has "$R" "56/58" "README states the 56/58 live project briefs"
    has "$R" "70 rows" "README states the 70-row seed"
    has "$R" "P0's 36 expected outputs" "README states P0's 36 expected outputs"
    lacks "$R" "505 artefacts" "README no longer says 505 artefacts"
    lacks "$R" "75 evidenced" "README no longer says 75 evidenced"
    for name in check-coverage check-data check-game check-seo check-delivery check-standards check-outputs check-docs check-vocabulary \
                check-game-surfaces check-console check-v2 check-v2-delivery check-v2-portfolio check-v2-revisions check-v2-progress \
                check-studio check-learning check-workbench check-architecture check-portfolio check-live-palette; do
      need "docs/design/scripts/$name.cjs" "the README-cited checker $name exists"
    done
    check_count="$(ls docs/design/scripts/check-*.cjs 2>/dev/null | wc -l | tr -d ' ')"
    has "$R" "22 \`check-*.cjs\` scripts in total" "README states the 22 check-script total"
    if [ "$check_count" = "22" ]; then
      ok "the 22 check-*.cjs scripts named by the README are the 22 present"
    else
      bad "docs/design/scripts has $check_count check-*.cjs scripts (README says 22)"
    fi
    lacks "$T" "Postgres 18" "STUDIO-SPEC states Postgres 19, never the retired 18"
    lacks "$T" "holds no approval row" "STUDIO-SPEC no longer claims the live tenant has no approval row"
    lacks "$T" "holds no run" "STUDIO-SPEC no longer claims the live tenant has no run"
    has "$T" "417 runs" "STUDIO-SPEC states the measured 417 runs"
    for token in "1,014 approvals" "900 approval decisions" "562 cards" "715 comments"; do
      has "$T" "$token" "STUDIO-SPEC states the measured $token"
    done
    ;;

  PROGDOC.11)
    P="docs/plans/P0-programme-definition.md"
    has "$P" "36 categories" "P0 states the 36 definition categories"
    has "$P" "36 of 36" "P0 states 36 of 36 categories published"
    has "$P" "70 projects" "P0 states the 70-project seed"
    has "$P" "58" "P0 states the 58 live projects"
    lacks "$P" "20 are published" "P0 states no stale 20-are-published count"
    M="docs/plans/merqi/00-INDEX.md"
    D="docs/plans/merqi/M0/projects-dossier.md"
    has "$M" "All 70 seed rows are registered" "the merqi index states every seed project is registered"
    has "$M" "M2 is **paused**" "the merqi index states M2 is paused"
    has "$M" "ADR 0037" "the merqi index names ADR 0037 for the M2 pause"
    has "$D" "All 70 seed projects are registered" "the merqi dossier states every seed project is registered"
    has "$D" "**paused**" "the merqi dossier states M2 is paused"
    has "$D" "ADR 0037" "the merqi dossier names ADR 0037 for the M2 pause"
    has "docs/plans/PROGRAMME-PROGRESS.md" "| \`T19F\` | Decision-forum governance (follow-on) | \`closed\` |" "the live record states T19F is closed"
    A="docs/plans/architecture/current-state.md"
    census="$(python3 -I - <<'PY'
import json
a = json.load(open("docs/design/data/actions.json", encoding="utf-8"))["actions"]
print(len(a), len({name.split(".")[0] for name in a}))
PY
)" || census=""
    set -- $census
    if [ "$#" -eq 2 ]; then
      has "$A" "**$1 actions** across **$2" "the architecture current-state states $1 actions across $2 families"
      has "docs/plans/PROGRAMME-PROGRESS.md" "**$1 actions across $2 families**" "the progress dossier states $1 actions across $2 families"
    else
      bad "could not read the action census from docs/design/data/actions.json"
    fi
    if grep -rqE "925[- ]action|925 actions" docs/plans/architecture/*.md 2>/dev/null; then
      bad "an architecture document still states a current 925-action census"
    else
      ok "no architecture document states a current 925-action census"
    fi
    C="docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md"
    surfaces="$(grep -c '^\*\*Surfaces\.\*\*' "$C" || true)"
    if [ "$surfaces" = 1 ]; then ok "CAPABILITY-PROGRAMME-DOSSIER has one Surfaces paragraph"; else
      bad "CAPABILITY-PROGRAMME-DOSSIER has $surfaces Surfaces paragraphs (want 1)"; fi
    has "docs/plans/benefits/README.md" "9 registered live benefit profiles" "the benefits baseline names 9 registered profiles"
    has "docs/plans/PROGRAMME-PROGRESS.md" "Live registered set: 9 profiles" "the progress dossier names 9 live benefit profiles"
    if python3 -I scripts/check-data-architecture.py --check >/dev/null 2>&1; then
      ok "check-data-architecture.py --check passes"
    else
      bad "check-data-architecture.py --check failed"
    fi
    if [ -f docs/design/data/coverage.js ]; then
      if bash scripts/ci/tests/m0_coherence.sh >/dev/null 2>&1; then
        ok "m0_coherence.sh passes"
      else
        bad "m0_coherence.sh failed"
      fi
    else
      echo "note: coverage.js absent in this checkout; m0_coherence.sh skipped"
    fi
    if [ -f docs/design/data/standards.js ] && [ -f docs/design/docs/documents.js ] \
       && { node -e 'require.resolve("playwright-core")' >/dev/null 2>&1 || NODE_PATH=/Users/georgedekker/node_modules node -e 'require.resolve("playwright-core")' >/dev/null 2>&1; }; then
      if NODE_PATH="${NODE_PATH:-/Users/georgedekker/node_modules}" bash scripts/ci/tests/capability_envelope.sh >/dev/null 2>&1; then
        ok "capability_envelope.sh passes"
      else
        bad "capability_envelope.sh failed"
      fi
    else
      echo "note: full rendered design pack or playwright absent; capability_envelope.sh skipped"
    fi
    if python3 scripts/ci/record-freshness.py --check-plans >/dev/null 2>&1; then
      if bash scripts/ci/tests/test_record_truth.sh >/dev/null 2>&1; then
        ok "test_record_truth.sh passes"
      else
        bad "test_record_truth.sh failed"
      fi
    else
      echo "note: test_record_truth.sh skipped — record-freshness --check-plans reports the slice-plan frontmatter drift named as a measured gap in #2841 Out of scope"
    fi
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "$ID: FAILED" >&2
  exit 1
fi
echo "ok: $ID"
exit 0
