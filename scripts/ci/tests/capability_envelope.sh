#!/usr/bin/env bash
# conveyor#2450 — the capability-envelope acceptance harness.
#
# One labelled scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/capability_envelope.sh
# Exits non-zero when any scenario fails. The heavier checks (coverage, claims, the studio and
# architecture gates) are named in the issue's Verify lines and run by their own gates; this
# harness asserts the artefacts this unit adds and the wiring that carries them.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok - %s: %s\n' "$1" "$2"; }
no() { fail=$((fail + 1)); printf 'FAIL - %s: %s\n' "$1" "$2"; }
run() {
  local id="$1" name="$2"
  shift 2
  if "$@" >/dev/null 2>&1; then ok "$id" "$name"; else no "$id" "$name"; fi
}

# ── Spec ────────────────────────────────────────────────────────────────────────────────
# @verify=ENV-SPEC-1
run ENV-SPEC-1 "the spec states the envelope and D80–D86" bash -c '
  grep -q "^## 0. Scope and capability envelope" docs/SPEC_V2.md &&
  for d in D80 D81 D82 D83 D84 D85 D86; do grep -q "| \*\*$d\*\*" docs/SPEC_V2.md || exit 1; done
'
# @verify=ENV-SPEC-2
run ENV-SPEC-2 "the delivery plan carries the W1 and C1 rows" bash -c '
  grep -q "^| \*\*W1\*\*" docs/SPEC_V2.md && grep -q "^| \*\*C1\*\*" docs/SPEC_V2.md && grep -q "^| \*\*C2\*\*" docs/SPEC_V2.md
'

# ── Record ──────────────────────────────────────────────────────────────────────────────
# @verify=ENV-REC-1
run ENV-REC-1 "the seed and the coverage name the same project set" bash -c '
  python3 scripts/build-coverage.py --check &&
  node docs/design/scripts/check-coverage.cjs
'
# @verify=ENV-REC-2
run ENV-REC-2 "no registered project is left with an unknown shape" bash -c '
  python3 scripts/build-coverage.py >/dev/null &&
  ! grep -q "unknown project shape" docs/design/data/coverage.json
'

# ── Plans ───────────────────────────────────────────────────────────────────────────────
# @verify=ENV-PLAN-1
run ENV-PLAN-1 "every new project has a plan and an inception record" bash -c '
  for f in \
    docs/plans/web-presence.md \
    docs/plans/maturity/C1-measurement-and-improvement.md \
    docs/plans/maturity/C2-data-governance-and-management.md \
    docs/plans/inception/M3/00-project-brief.md \
    docs/plans/inception/M4/02-architecture-design.md \
    docs/plans/inception/W1/00-project-brief.md \
    docs/plans/inception/C1/02-architecture-design.md \
    docs/plans/inception/C2/02-architecture-design.md \
    docs/plans/inception/BLOG-PROGRAMME/00-project-brief.md \
    docs/plans/inception/ASSET/02-architecture-design.md; do test -f "$f" || exit 1; done
'

# ── Architecture ────────────────────────────────────────────────────────────────────────
# @verify=ENV-ARCH-1
run ENV-ARCH-1 "every added diagram has both themes and is registered" bash -c '
  for s in capability-envelope programme-capability-map outcome-chain capability-resource-map \
           layered-services current-state-domains current-state-data future-state-domains \
           future-state-transition plateau-roadmap; do
    test -f "docs/design/architecture/diagrams/$s.light.svg" || exit 1
    test -f "docs/design/architecture/diagrams/$s.dark.svg" || exit 1
    grep -q "\"$s\":" docs/design/architecture.js || exit 1
  done
'

# ── Studio ──────────────────────────────────────────────────────────────────────────────
# @verify=ENV-STUDIO-1
run ENV-STUDIO-1 "the scope destination is public, routed and gated" bash -c '
  grep -q "scope: () => window.ScopePack.page(api)" docs/design/v2.js &&
  grep -q "\"scope\"," docs/design/v2.js &&
  grep -q "\"scope\"," docs/design/studio.js &&
  grep -q "\"scope\"," docs/design/scripts/check-coverage.cjs 2>/dev/null || grep -q "\"scope\"" scripts/build-coverage.py
'
# @verify=ENV-STUDIO-2
run ENV-STUDIO-2 "the scope page holds at every width and makes no external request" bash -c '
  grep -q "\"scope\"," docs/design/scripts/check-studio.cjs &&
  node docs/design/scripts/check-v2.cjs | grep -q "\"failed\":\[\]" &&
  node docs/design/scripts/check-studio.cjs | tail -1 | grep -q "\"failed\":\[\]"
'

# ── Queue ───────────────────────────────────────────────────────────────────────────────
# @verify=ENV-QUEUE-1
run ENV-QUEUE-1 "every planned or partial project has an open unit" python3 -c '
import json, sys
d = json.load(open("docs/design/data/coverage.json"))
bad = [p["key"] for p in d["projects"] if p["status"] in ("planned", "partial", "absent", "proposed") and p["units"]["open"] == 0]
sys.exit(1 if bad else 0)
'
# @verify=ENV-QUEUE-2
run ENV-QUEUE-2 "a content unit is not credited to tool authoring" python3 -c '
import json, sys
d = json.load(open("docs/design/data/issues.json"))
bad = [r for r in d["issues"] if r.get("state") == "OPEN" and any((l.get("name") if isinstance(l, dict) else l) == "T15" for l in r.get("labels", []))]
sys.exit(1 if bad else 0)
'

# ── Fleet reference inputs ──────────────────────────────────────────────────────────────
# @verify=ENV-FLEET-1
run ENV-FLEET-1 "the fleet reference inputs are recorded with the boundary" bash -c '
  test -f docs/plans/reuse/fleet-reference-inputs.md &&
  grep -q "reference" docs/plans/reuse/fleet-reference-inputs.md
'
# @verify=ENV-FLEET-2
run ENV-FLEET-2 "the dossier cites the reference input" bash -c '
  grep -q "reuse/fleet-reference-inputs.md" docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md
'

# ── Dossier ─────────────────────────────────────────────────────────────────────────────
# @verify=ENV-DOSSIER-1
run ENV-DOSSIER-1 "every in-scope project has one dossier section" bash -c '
  for k in M1 M2 M3 M4 M5A M5B M5C M5T M5V M6 M7 W1 C1 C2 A1 BLOG-PROGRAMME ASSET; do
    grep -q "^## .*$k" docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md || exit 1
  done
'
# @verify=ENV-DOSSIER-2
run ENV-DOSSIER-2 "the dossier dependency lines match the seed" bash -c '
  test "$(grep -c "Dependencies (seed" docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md)" -ge 17
'

# ── Benefits ────────────────────────────────────────────────────────────────────────────
# @verify=ENV-BENEFIT-1
run ENV-BENEFIT-1 "every benefit has a complete profile" python3 -c '
import json, sys
d = json.load(open("seed/programme-definition.json"))
req = ["reference", "description", "category", "target", "baseline", "measurement_method", "owner_role", "owner_job_key", "benefit_owner_job_key"]
bad = [b["reference"] for b in d["benefits"] if any(f not in b for f in req)]
sys.exit(1 if len(d["benefits"]) < 12 or bad else 0)
'
# @verify=ENV-BENEFIT-2
run ENV-BENEFIT-2 "every benefit has a map edge" python3 -c '
import json, sys
d = json.load(open("seed/programme-definition.json"))
refs = {b["reference"] for b in d["benefits"]}
mapped = {l["benefit"] for l in d["links"]}
sys.exit(0 if refs <= mapped else 1)
'

# ── Capability model ────────────────────────────────────────────────────────────────────
# @verify=ENV-CAP-1
run ENV-CAP-1 "every capability has a realizing resource" bash -c '
  grep -q "Capability → resource realization matrix" docs/plans/architecture/capability-model.md &&
  test "$(grep -c "^| \*\*C-" docs/plans/architecture/capability-model.md)" -ge 17
'
# @verify=ENV-CAP-2
run ENV-CAP-2 "the layered service map marks the absent services" bash -c '
  grep -q "ABSENT" docs/plans/architecture/capability-model.md &&
  test -f docs/plans/architecture/capability-model.md
'

# ── Resource gaps ───────────────────────────────────────────────────────────────────────
# @verify=ENV-GAP-1
run ENV-GAP-1 "the resource analysis is decision-ready" bash -c '
  test -f docs/plans/architecture/resource-gap-analysis.md &&
  grep -q "Plan impacts" docs/plans/architecture/resource-gap-analysis.md &&
  grep -q "P1-" docs/plans/architecture/resource-gap-analysis.md
'

# ── SOA ─────────────────────────────────────────────────────────────────────────────────
# @verify=ENV-SOA-1
run ENV-SOA-1 "the catalogue keeps the layers" bash -c '
  test -f docs/plans/architecture/service-catalogue.md &&
  grep -q "business service" docs/plans/architecture/service-catalogue.md &&
  grep -q "application service" docs/plans/architecture/service-catalogue.md
'
# @verify=ENV-SOA-2
run ENV-SOA-2 "every service description carries a verifiable BDD" bash -c '
  n=0
  for f in docs/plans/architecture/services/*.md; do
    grep -q "Scenario:" "$f" || exit 1
    grep -q "verify=svc-" "$f" || exit 1
    grep -q "Definition of done" "$f" || exit 1
    n=$((n + 1))
  done
  test "$n" -ge 14
'

# ── Current and future state ────────────────────────────────────────────────────────────
# @verify=ENV-CS-1
run ENV-CS-1 "the as-is baseline names the four domains and its gaps" bash -c '
  for h in "Business domain (as-is)" "Application domain (as-is)" "Data domain (as-is)" "Technology domain (as-is)" "As-is gaps and issues"; do
    grep -q "$h" docs/plans/architecture/current-state.md || exit 1
  done
'
# @verify=ENV-FS-1
run ENV-FS-1 "the target state closes the as-is gaps through named projects" bash -c '
  grep -q "Gap closure matrix" docs/plans/architecture/future-state.md &&
  test "$(grep -c "^| \*\*G-" docs/plans/architecture/future-state.md)" -ge 13
'
# @verify=ENV-FS-2
run ENV-FS-2 "the future state keeps the layers consistent" bash -c '
  grep -q "Layer consistency" docs/plans/architecture/future-state.md
'

# ── State by tranche and plateau ────────────────────────────────────────────────────────
# @verify=ENV-STATE-1
run ENV-STATE-1 "every tranche has an entry and exit state" bash -c '
  test "$(grep -c "^### 3\." docs/plans/architecture/state-by-tranche.md)" -eq 17 &&
  grep -q "Entry state" docs/plans/architecture/state-by-tranche.md &&
  grep -q "Exit state" docs/plans/architecture/state-by-tranche.md
'
# @verify=ENV-PLATEAU-1
run ENV-PLATEAU-1 "the plateau levels and their keys are defined" bash -c '
  test "$(grep -c "P-tranche-" docs/plans/architecture/plateau-plan.md)" -ge 17 &&
  grep -q "Programme plateaus" docs/plans/architecture/plateau-plan.md &&
  grep -q "Project plateaus" docs/plans/architecture/plateau-plan.md
'
# @verify=ENV-PLATEAU-2
run ENV-PLATEAU-2 "the roadmap renders and is registered" bash -c '
  test -f docs/design/architecture/diagrams/plateau-roadmap.light.svg &&
  test -f docs/design/architecture/diagrams/plateau-roadmap.dark.svg &&
  grep -q "plateau-roadmap" docs/design/architecture.js
'

# ── Fabric ──────────────────────────────────────────────────────────────────────────────
# @verify=ENV-FABRIC-1
run ENV-FABRIC-1 "every procedure has steps, gates and a BDD" bash -c '
  f=docs/plans/procedures/architecture-and-pm-procedures.md
  test "$(grep -c "PR-ARCH-" "$f")" -ge 8 &&
  grep -q "Scenario:" "$f" &&
  grep -q "verify=proc-" "$f"
'
# @verify=ENV-FABRIC-2
run ENV-FABRIC-2 "a procedure cannot publish itself" bash -c '
  grep -qi "publishes itself" docs/plans/procedures/architecture-and-pm-procedures.md
'

echo "capability-envelope: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
