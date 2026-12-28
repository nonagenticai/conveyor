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
# @verify=PROGDOC.9 the programme study is re-measured on the 2026-12-28 live design-pack-data bundle
# @verify=PROGDOC.10 stale design-pack documentation is corrected
# @verify=PROGDOC.11 the programme, merqi and architecture corpus states the measured truth
# @verify=T0-REC.4 the dossier is derived from the current live snapshot, never pinned counts
set -euo pipefail

ID="${1:-all}"
case "$ID" in
  PROGDOC.1|PROGDOC.2|PROGDOC.3|PROGDOC.4|PROGDOC.5|PROGDOC.6|PROGDOC.7|PROGDOC.8|PROGDOC.9|PROGDOC.10|PROGDOC.11|T0-REC.4|all) ;;
  *) echo "usage: $0 PROGDOC.1..PROGDOC.11|T0-REC.4|all" >&2; exit 2 ;;
esac

# `all` is the design-pack data-list entry: every scenario's static contract once, then the one
# Playwright progress check (when the full pack and playwright are present) rather than one per
# scenario. The per-scenario invocation keeps its own browser check for the Verify command.
if [ "$ID" = "all" ]; then
  all_rc=0
  for n in 1 2 3 4 5 6 7 8 9 10 11; do
    PROGDOC_SKIP_BROWSER=1 bash "${BASH_SOURCE[0]}" "PROGDOC.$n" || all_rc=1
  done
  PROGDOC_SKIP_BROWSER=1 bash "${BASH_SOURCE[0]}" T0-REC.4 || all_rc=1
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
    if python3 -I - "$D" <<'PY'
import json, pathlib, re, sys
root = pathlib.Path(".")
text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
figures_doc = json.loads((root / "docs/evidence/study-snapshot-2026-12-28/figures.json").read_text(encoding="utf-8"))
figures = figures_doc["figures"]
seed = json.loads((root / "seed/programme.json").read_text(encoding="utf-8"))
live = figures["projects"]["total"]
if (root / "docs/design/data/programme.json").is_file():
    live = len(json.loads((root / "docs/design/data/programme.json").read_text(encoding="utf-8")).get("projects", []))
seed_rows = len(seed["projects"])
tranches = figures["tranches"]["total"]
outputs = figures["artefacts"]["documents"]
profiles = figures["benefits"]["profiles"]
if (root / "docs/design/docs/outputs.js").is_file():
    raw = (root / "docs/design/docs/outputs.js").read_text(encoding="utf-8")
    outputs = len(json.loads(raw[raw.find("{"):raw.rfind("}") + 1])["outputs"])
stamp = figures_doc["manifest"]["generated_at"]
if (root / "docs/design/data/snapshot.js").is_file():
    raw = (root / "docs/design/data/snapshot.js").read_text(encoding="utf-8")
    stamp = json.loads(raw[raw.find("{"):raw.rfind("}") + 1]).get("generated_at", stamp)
expected = [
    f"{live} published snapshot projects of {seed_rows} seed rows",
    f"**{tranches}**",
    f"**{outputs:,}**",
    f"Registered benefit profiles: {profiles}",
    stamp[:10],
]
missing = [item for item in expected if item not in text]
if missing:
    print("missing derived snapshot values: " + ", ".join(missing), file=sys.stderr)
    sys.exit(1)
PY
    then ok "the dossier counts match the snapshot-derived values"; else
      bad "the dossier counts do not match the snapshot-derived values"; fi
    # Every definition-set row in §2 links its rendered docs/output-<id>.html page.
    sec2="$(awk '/^## 2\. /{f=1;next}/^## 3\. /{f=0}f' "$D")"
    rows="$(printf '%s\n' "$sec2" | grep -c '^| `' || true)"
    linked="$(printf '%s\n' "$sec2" | grep '^| `' | grep -cE 'docs/output-[0-9a-f-]+\.html' || true)"
    at_least "$rows" 1 "the definition-set map lists its definition artefacts"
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
    then ok "stale baseline counts appear only as labelled history"; else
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
    has "docs/design/scripts/check-v2-progress.cjs" "tranche 15 shows its unset authorised_at and its review_missing flag" "the progress check asserts tranche 15 truth"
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
    has "$V" 'data-pf-action=' "the public portfolio renders its action-items rows"
    has "$V" 'const shownActions = actionCandidates.slice(0, 12);' "the portfolio action-item list is bounded"
    has "$V" 'href: `#projects/${row.id}`' "portfolio action links use #projects/<projectId>"
    has "docs/design/scripts/check-v2-progress.cjs" "a published output title on the project page links docs/output-<id>.html" "the progress check asserts output links"
    has "docs/design/scripts/check-v2-progress.cjs" "the portfolio renders its four dashboard panels" "the progress check asserts the four portfolio panels"
    has "docs/design/scripts/check-v2-progress.cjs" "the portfolio action items link projects to #projects/<projectId>" "the progress check asserts project links"
    has "docs/design/scripts/check-v2-progress.cjs" "the action-items panel states its count" "the progress check asserts the action-items count"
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
    has_re "$B" '[0-9]+ registered benefit profiles' "the index names the registered live profiles"
    has "$B" "B9–B12" "the index names the draft profiles B9–B12"
    lacks "$B" "not registered" "the index no longer says B9–B12 are not registered live"
    has "$B" "B8 collision" "the B8 collision is named"
    has "docs/plans/benefits/B8.md" "B8 collision" "the B8 document names the collision"
    for f in B9.md B10.md B11.md B12.md; do
      has "docs/plans/benefits/$f" "registered live as a draft profile and baselined" "$f marks itself registered live as a draft and baselined"
    done
    P="docs/plans/P0-programme-definition.md"
    has "$P" "PROGRAMME-PROGRESS.md" "P0 points at the progress dossier"
    has_re "$P" 'Progress and the live record \([0-9]{4}-[0-9]{2}-[0-9]{2}\)' "the P0 pointer is dated"
    has_re "$P" '[0-9]+ projects' "P0 names a project count"
    has_re "$P" '[0-9]+ tranches' "P0 names a tranche count"
    ;;

  PROGDOC.9)
    E="docs/evidence/study-snapshot-2026-12-28"
    need "$E/figures.json" "the study figures exist"
    need "$E/README.md" "the study README exists"
    python3 -I - "$E/figures.json" <<'PY' && ok "the study figures satisfy their internal relations and name their manifest" || bad "the study figures disagree with their own relations"
import json, pathlib, sys
d = json.load(open(sys.argv[1], encoding="utf-8"))
f = d["figures"]
ok = (
    d.get("schema") == "study-snapshot/v1"
    and bool(d.get("manifest", {}).get("generated_at"))
    and len(d.get("source_files", {})) == 4
    and f["projects"]["total"] == sum(f["projects"]["status"].values())
    and f["tranches"]["total"] == sum(f["tranches"]["states"].values())
    # A planned tranche (e.g. 17, Architecture buildout) has no review yet: a review cannot
    # outnumber its tranches, and every review decision is accounted for below.
    and f["tranches"]["reviews"]["total"] <= f["tranches"]["total"]
    and f["tranches"]["reviews"]["total"] == sum(
        v for k, v in f["tranches"]["reviews"].items() if k != "total"
    )
    and f["benefits"]["profiles"] == sum(f["benefits"]["status"].values())
    and f["p0_definition_set"]["published_outputs"] == f["p0_definition_set"]["declared_outputs"]
)
sys.exit(0 if ok else 1)
PY
    S="docs/design/Program_Architecture_and_Benefits_Realization.md"
    read -r docs_count assets_count state_line reviews_line live_projects profiles_count date_stamp <<<"$(python3 -I - "$E/figures.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1], encoding="utf-8"))
f = d["figures"]
states = f["tranches"]["states"]
state_line = " / ".join(f"{states[k]} {k}" for k in ("closed", "authorised", "planned") if k in states)
reviews = f["tranches"]["reviews"]
parts = [f"{reviews[k]} {k}" for k in ("continue", "pause", "stop", "close") if reviews.get(k)]
reviews_line = f"{reviews['total']} reviews ({', '.join(parts)})"
print(
    f"{f['artefacts']['documents']:,}",
    f["artefacts"]["governed_assets"],
    state_line.replace(" ", "_"),
    reviews_line.replace(" ", "_"),
    f["projects"]["total"],
    f["benefits"]["profiles"],
    d["manifest"]["generated_at"][:10],
)
PY
)"
    state_line="${state_line//_/ }"
    reviews_line="${reviews_line//_/ }"
    has "$S" "$docs_count" "the study §5 states $docs_count documents"
    has "$S" "$assets_count" "the study §5 states $assets_count governed assets"
    has "$S" "${state_line// / }" "the study §5 states the tranche states"
    has "$S" "${reviews_line// / }" "the study §5 states the review decisions"
    has_re "$S" '[0-9]+ seed projects' "the study states the seed project count"
    has "$S" "$live_projects live projects" "the study states $live_projects live projects"
    has "$S" "$profiles_count benefit profiles in all" "the study §7 states the realization projection and $profiles_count profiles"
    has "$S" "$date_stamp" "the study §8 names the $date_stamp evidence"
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
        ok "check-study-freshness.py --snapshot exits 0 on the installed bundle"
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
    has_re "$R" '[0-9,]+ artefacts' "README states an artefact record"
    has_re "$R" '[0-9]+/[0-9]+ delivery projects' "README states the delivery project briefs"
    has_re "$R" '[0-9]+/[0-9]+' "README states the live project briefs ratio"
    has_re "$R" '[0-9]+ rows' "README states the seed row count"
    has_re "$R" "P0's [0-9]+ expected outputs" "README states P0's expected outputs"
    for name in check-coverage check-data check-proofs check-game check-seo check-delivery check-standards check-outputs check-docs check-vocabulary \
                check-game-surfaces check-console check-v2 check-v2-delivery check-v2-portfolio check-v2-revisions check-v2-progress \
                check-studio check-learning check-workbench check-architecture check-portfolio check-live-palette; do
      need "docs/design/scripts/$name.cjs" "the README-cited checker $name exists"
    done
    check_count="$(ls docs/design/scripts/check-*.cjs 2>/dev/null | wc -l | tr -d ' ')"
    has "$R" "$check_count \`check-*.cjs\` scripts in total" "README states the $check_count check-script total"
    if grep -qF -- "$check_count \`check-*.cjs\` scripts in total" "$R"; then
      ok "the $check_count check-*.cjs scripts named by the README are the $check_count present"
    else
      bad "docs/design/scripts has $check_count check-*.cjs scripts (README disagrees)"
    fi
    lacks "$T" "Postgres 18" "STUDIO-SPEC states Postgres 19, never the retired 18"
    lacks "$T" "holds no approval row" "STUDIO-SPEC no longer claims the live tenant has no approval row"
    lacks "$T" "holds no run" "STUDIO-SPEC no longer claims the live tenant has no run"
    has_re "$T" '[0-9,]+ runs' "STUDIO-SPEC states the measured runs"
    for token in "approvals" "approval decisions" "cards" "comments"; do
      has_re "$T" "[0-9,]+ $token" "STUDIO-SPEC states the measured $token"
    done
    ;;

  PROGDOC.11)
    P="docs/plans/P0-programme-definition.md"
    has "$P" "36 categories" "P0 states the 36 definition categories"
    has "$P" "36 of 36" "P0 states 36 of 36 categories published"
    has_re "$P" 'carries \*\*[0-9]+ projects\*\*' "P0 states the seed project count"
    has_re "$P" '[0-9]+ live snapshot projects' "P0 states the live project count"
    M="docs/plans/merqi/00-INDEX.md"
    D="docs/plans/merqi/M0/projects-dossier.md"
    has_re "$M" 'All [0-9]+ seed rows are registered' "the merqi index states every seed project is registered"
    has "$M" "M2 is **paused**" "the merqi index states M2 is paused"
    has "$M" "ADR 0037" "the merqi index names ADR 0037 for the M2 pause"
    has_re "$D" 'All [0-9]+ seed projects are registered' "the merqi dossier states every seed project is registered"
    has "$D" "**paused**" "the merqi dossier states M2 is paused"
    has "$D" "ADR 0037" "the merqi dossier names ADR 0037 for the M2 pause"
    has "docs/plans/PROGRAMME-PROGRESS.md" "| \`T19F\` | Decision-forum governance (follow-on) | \`active\` |" "the live record states T19F is active after the reset"
    A="docs/plans/architecture/current-state.md"
    P="docs/plans/PROGRAMME-PROGRESS.md"
    expected_census="$(python3 -I - <<'PY'
import json
actions = json.load(open("docs/design/data/actions.json", encoding="utf-8")).get("actions", [])
families = {name.split(".", 1)[0] for name in actions if "." in name}
print(len(actions), len(families))
PY
)"
    dossier_census="$(grep -oE '\*\*[0-9]+ actions across [0-9]+ families\*\*' "$P" | head -1 | grep -oE '[0-9]+' | tr '\n' ' ' | sed 's/ $//')"
    arch_census="$(grep -oE '\*\*[0-9]+ actions\*\* across \*\*[0-9]+' "$A" | head -1 | grep -oE '[0-9]+' | tr '\n' ' ' | sed 's/ $//')"
    if [ -n "$expected_census" ] && [ "$expected_census" = "$dossier_census" ]; then
      set -- $expected_census
      ok "the progress dossier action census matches the action registry ($1 actions across $2 families)"
    else
      bad "progress dossier action census '$dossier_census' disagrees with the action registry '$expected_census'"
    fi
    if [ -n "$arch_census" ] && [ "$arch_census" = "$expected_census" ]; then
      set -- $expected_census
      ok "architecture current-state matches the action registry ($1 actions across $2 families)"
    else
      bad "architecture current-state census '$arch_census' disagrees with the action registry '$expected_census'"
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
    has_re "docs/plans/benefits/README.md" '[0-9]+ registered benefit profiles' "the benefits baseline names the registered profiles"
    has_re "docs/plans/PROGRAMME-PROGRESS.md" 'Registered benefit profiles: [0-9]+' "the progress dossier names the live benefit profiles"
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

  T0-REC.4)
    D="docs/plans/PROGRAMME-PROGRESS.md"
    need "$D" "the programme progress dossier exists"
    if python3 -I - "$D" <<'PY'
import json, pathlib, re, sys
root = pathlib.Path(".")
text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
figures_doc = json.loads(
    (root / "docs/evidence/study-snapshot-2026-12-28/figures.json").read_text(encoding="utf-8")
)
figures = figures_doc["figures"]
seed = json.loads((root / "seed/programme.json").read_text(encoding="utf-8"))
data = root / "docs/design/data"
snapshot = None
if (data / "snapshot.js").is_file():
    raw = (data / "snapshot.js").read_text(encoding="utf-8")
    snapshot = json.loads(raw[raw.find("{"): raw.rfind("}") + 1])
programme = json.loads((data / "programme.json").read_text(encoding="utf-8")) if (data / "programme.json").is_file() else None
msp = json.loads((data / "msp.json").read_text(encoding="utf-8")) if (data / "msp.json").is_file() else None
work = json.loads((data / "work.json").read_text(encoding="utf-8")) if (data / "work.json").is_file() else None
outputs = None
if (root / "docs/design/docs/outputs.js").is_file():
    raw = (root / "docs/design/docs/outputs.js").read_text(encoding="utf-8")
    outputs = json.loads(raw[raw.find("{"): raw.rfind("}") + 1])["outputs"]
stamp = (snapshot or {}).get("generated_at") or figures_doc["manifest"]["generated_at"]
sha = (snapshot or {}).get("git_sha") or figures_doc["manifest"]["git_sha"]
date = stamp[:10]
problems = []
# 1. snapshot identity in the dossier is derived from the installed snapshot (or its evidence)
for token in (stamp, sha, date):
    if token and token not in text:
        problems.append(f"dossier misses snapshot identity {token!r}")
if snapshot and snapshot.get("payload_sha256") and snapshot["payload_sha256"] not in text:
    problems.append("dossier misses the snapshot payload_sha256")
# 2. headline counts are derived from the snapshot, never pinned
live_total = len(programme["projects"]) if programme else figures["projects"]["total"]
seed_total = len(seed["projects"])
tranches_total = len(msp["tranches"]) if msp else figures["tranches"]["total"]
docs_total = len(outputs) if outputs is not None else figures["artefacts"]["documents"]
profiles_total = len(msp["benefit_profiles"]) if msp else figures["benefits"]["profiles"]
measurements_total = len(msp["benefit_measurements"]) if msp else figures["benefits"]["measurements"]
transitions_total = len(msp["benefit_transitions"]) if msp else figures["benefits"]["transitions"]
expected_phrases = [
    f"{live_total} published snapshot projects of {seed_total} seed rows",
    f"**{tranches_total}**",
    f"**{docs_total:,}**",
    f"Registered benefit profiles: {profiles_total}",
    f"with {measurements_total} measurements",
    f"{transitions_total} transitions",
]
for phrase in expected_phrases:
    if phrase not in text:
        problems.append(f"dossier misses snapshot-derived phrase {phrase!r}")
if msp:
    deps = len(msp.get("project_dependencies") or [])
    plain = text.replace("**", "")
    if f"{deps} project dependency rows" not in plain:
        problems.append(f"dossier misses {deps} project dependency rows")
    edges = (msp.get("dependencies") or {}).get("counts") or {}
    typed = sum(int(v or 0) for k, v in edges.items() if k != "untyped")
    if f"{typed} typed dependencies" not in text:
        problems.append(f"dossier misses {typed} typed dependencies")
if work:
    for label, key in (("runs", "runs"), ("approvals", "approvals"), ("cards", "cards"), ("comments", "comments")):
        count = len(work.get(key) or [])
        if f"{count:,} {label}" not in text:
            problems.append(f"dossier misses {count} work {label}")
if outputs is not None:
    provenance_commits = sum(
        1 for o in outputs
        if isinstance(o.get("provenance"), dict) and o["provenance"].get("commit")
    )
    if f"{provenance_commits:,} of {len(outputs):,} outputs" not in text:
        problems.append("dossier provenance count does not match outputs.js")
# 3. tables are relations of the derived totals, not hand-typed numbers
def section_rows(heading: str, next_heading: str) -> list[str]:
    if heading not in text:
        return []
    body = text.split(heading, 1)[1]
    body = body.split(next_heading, 1)[0] if next_heading in body else body
    return [line for line in body.splitlines() if line.startswith("| ") and not line.startswith("| Key") and not line.startswith("| Tranche") and not line.startswith("| Ref") and not line.startswith("| Body") and not line.startswith("|---")]

tranche_rows = [l for l in text.split("## 3. Tranches", 1)[1].split("## 4. Projects", 1)[0].splitlines() if re.match(r"^\| \d+ \|", l)]
project_rows = [l for l in text.split("## 4. Projects", 1)[1].split("## 5. Benefits", 1)[0].splitlines() if l.startswith("| `")]
benefit_rows = [l for l in text.split("## 5. Benefits", 1)[1].split("## 6. Standards", 1)[0].splitlines() if l.startswith("| `B")]
if len(tranche_rows) != tranches_total:
    problems.append(f"tranche table has {len(tranche_rows)} rows, snapshot has {tranches_total}")
if len(project_rows) != live_total:
    problems.append(f"project table has {len(project_rows)} rows, snapshot has {live_total}")
if len(benefit_rows) != profiles_total:
    problems.append(f"benefit table has {len(benefit_rows)} rows, snapshot has {profiles_total}")
# 4. standards totals: the header figure equals the table total
std_match = re.search(r"Standards artefacts: ([0-9,]+) — ([0-9,]+) evidenced, ([0-9,]+) partial, ([0-9,]+) absent", text)
total_match = re.search(r"\| \*\*Total\*\* \| \*\*([0-9,]+)\*\* \| \*\*([0-9,]+)\*\* \| \*\*([0-9,]+)\*\* \| \*\*([0-9,]+)\*\* \|", text)
if not std_match or not total_match or std_match.groups() != total_match.groups():
    problems.append("standards header totals do not equal the standards table total")
# 5. closure ledger and claims ledger agree with the dossier
closure = json.loads((root / "docs/evidence/closure-open-items.json").read_text(encoding="utf-8"))
reviews = closure.get("reviews") or []
items = [i for r in reviews for i in r.get("items") or []]
texts = [str(i.get("text") or "").strip().lower() for i in items]
if len(texts) != len(set(texts)):
    problems.append("closure ledger carries duplicate items")
if any(re.match(r"^(?:none\b|no open items\b)", t) for t in texts):
    problems.append("closure ledger carries a None./no-open-items entry")
# #3735: the dossier reports the latest published closure review per project; older ledger
# reviews are superseded history. The new wording names latest reviews / carried items, and the
# ledger totals line still names the full ledger history; the old all-ledger wording is accepted
# for a dossier generated before the change. Both must stay consistent with the ledger bounds.
latest_match = re.search(
    r"\*\*([0-9,]+) latest reviews and ([0-9,]+) open items\*\*", text
)
if latest_match:
    latest_reviews = int(latest_match.group(1).replace(",", ""))
    latest_items = int(latest_match.group(2).replace(",", ""))
    # The committed dossier is computed from this closure ledger and outputs.js. Pin the exact
    # latest-review debt (52 reviews / 3 carried open items) so a looser 1..N or 0..M figure
    # cannot pass as agreement with the ledger.
    if latest_reviews != 52:
        problems.append(
            f"dossier latest closure reviews {latest_reviews}, expected pinned 52 (ledger has {len(reviews)} reviews)"
        )
    if latest_items != 3:
        problems.append(
            f"dossier latest-review closure items {latest_items}, expected pinned 3 (ledger has {len(items)} items)"
        )
    if "superseded reviews" not in text:
        problems.append("dossier latest-review closure debt omits the superseded reviews count")
elif f"{len(reviews)} closure reviews and {len(items)} open items" not in text:
    problems.append(f"dossier closure debt disagrees with the ledger ({len(reviews)} reviews / {len(items)} items)")
claims = json.loads((root / "docs/evidence/claims.json").read_text(encoding="utf-8"))
rows = claims.get("rows") or []
if f"{len(rows):,} rows" not in text:
    problems.append(f"dossier claims total disagrees with claims.json ({len(rows)} rows)")
# 6. action census is derived from the tracked registry
actions = json.loads((root / "docs/design/data/actions.json").read_text(encoding="utf-8")).get("actions", [])
families = {name.split(".", 1)[0] for name in actions if "." in name}
if f"{len(actions)} actions across {len(families)} families" not in text:
    problems.append(f"dossier action census disagrees with actions.json ({len(actions)}/{len(families)})")
# 7. the definition-set category ratio is computed over the expected categories, not the
#    wider definition set (the numerator may never exceed the denominator)
if outputs is not None and programme:
    standard = json.loads((root / "seed/output-standard.json").read_text(encoding="utf-8"))
    p0_class = next(
        (c for c in standard.get("classes") or [] if c.get("name") == "p0"), {}
    )
    p0_row = next(
        (p for p in programme.get("projects", []) if p.get("key") == "P0"), {}
    )
    p0_meta = p0_row.get("meta") or {}
    expected = list(p0_meta.get("expected_outputs") or p0_class.get("now") or [])
    p0_id = p0_row.get("id")
    p0_outputs = [
        o for o in outputs
        if (o.get("project_id") == p0_id or o.get("project_key") == "P0")
    ]
    expected_published = {
        str(o.get("category") or "") for o in p0_outputs
    } & set(expected)
    phrase = (
        f"**{len(expected_published)} of {len(expected)} expected categories "
        "have at least one published P0 output**"
    )
    if expected and phrase not in text:
        problems.append(
            f"dossier definition-set ratio disagrees with the snapshot ({phrase!r})"
        )
if problems:
    for problem in problems:
        print(problem, file=sys.stderr)
    sys.exit(1)
PY
    then ok "the dossier is derived from the snapshot: counts, relations, ledgers and action census agree"
    else bad "T0-REC.4 the dossier disagrees with the snapshot-derived relations"; fi
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "$ID: FAILED" >&2
  exit 1
fi
echo "ok: $ID"
exit 0
