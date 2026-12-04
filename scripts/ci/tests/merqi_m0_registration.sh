#!/usr/bin/env bash
# M0 merqi programme-registration acceptance — issue #1513.
#
# One labelled scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_m0_registration.sh
# Exits non-zero when any scenario fails. P2.3 checks the frozen seed counts in the two
# seed tests statically; the tests themselves run in the PR suite (no local compiling cargo).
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

run merqi-m0-pack "the pack files exist with programme headers" bash -c '
  for f in \
    docs/plans/merqi/00-INDEX.md \
    docs/plans/merqi/M0-programme-registration.md \
    docs/plans/merqi/M0/mandate.md \
    docs/plans/merqi/M0/programme-brief.md \
    docs/plans/merqi/M0/blueprint-delta.md \
    docs/plans/merqi/M0/projects-dossier.md \
    docs/plans/merqi/M0/governance.md \
    docs/plans/merqi/M0/reuse-and-dependency-map.md \
    docs/plans/merqi/M0/stakeholders.md \
    docs/plans/merqi/M0/as-is-evidence-register.md \
    docs/plans/merqi/M0/analysis-plan.md \
    docs/plans/merqi/M0/briefs/M1-as-is-analysis.md \
    docs/plans/merqi/M0/briefs/M2-target-architecture.md \
    docs/plans/merqi/M0/briefs/M3-sales-capability.md \
    docs/plans/merqi/M0/briefs/M4-marketing-capability.md \
    docs/plans/merqi/M0/briefs/M5-w2v-toolset.md \
    docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md \
    docs/plans/merqi/M0/briefs/M7-cutover-decommission.md; do
    test -f "$f" || exit 1
  done
  grep -q "^Programme project:" docs/plans/merqi/M0-programme-registration.md
'

run merqi-m0-doctrine "the standards and evidence rules are written down" bash -c '
  grep -q "ArchiMate" docs/plans/merqi/M0/governance.md &&
  grep -q "check-modelling-skills" docs/plans/merqi/M0/governance.md &&
  grep -q "unverified" docs/plans/merqi/M0/as-is-evidence-register.md
'

run merqi-m0-produce-evidence "the w2v produce state is recorded as measured" bash -c '
  test -f crates/produce/src/manifest.rs &&
  test -d crates/produce/blueprints &&
  grep -q "crates/produce/src/manifest.rs" docs/plans/merqi/M0/as-is-evidence-register.md &&
  grep -q "produce.still" docs/plans/merqi/M0/as-is-evidence-register.md
'

run merqi-m0-seed-row "the M0 proposal row carries plan, track, tranche and its unit" python3 -c '
import json
d = json.load(open("seed/programme.json"))
rows = [p for p in d["projects"] if p["key"] == "M0"]
assert len(rows) == 1, rows
row = rows[0]
meta = row["meta"]
assert meta["track"] == "merqi"
assert meta["plan"].startswith("docs/plans/merqi/")
assert meta["tranche"] == 14
assert meta["measured_status"] == "proposed"
assert meta["issues"] == [1513]
assert isinstance(meta["depends_on"], list)
assert not [p for p in d["projects"] if p["key"].startswith("M") and p["key"] != "M0"]
'

run merqi-m0-tranches "the tranche plan exists and no benefit is claimed early" python3 -c '
import json
d = json.load(open("seed/programme-definition.json"))
numbers = {t["number"] for t in d["tranches"]}
assert {14, 15, 16} <= numbers, numbers
assert "M0" in d["projects"]
assert not [k for k in d["projects"] if k.startswith("M") and k != "M0"]
'

run merqi-m0-seed-counts "the frozen seed counts follow the registration" bash -c '
  grep -q "the programme and its 54 projects" crates/store/tests/seed_programme.rs &&
  grep -q "assert_eq!(projects, 54);" crates/store/tests/seed_programme.rs &&
  grep -q "the programme and its 54 projects" crates/store/tests/seed_runnability.rs &&
  grep -q "boards_created, 53," crates/store/tests/seed_runnability.rs
'

run merqi-m0-standard "the standard validates with the new classes" \
  python3 -I scripts/check-output-standard.py

run merqi-m0-outputs "the registered row carries its class exact output set" python3 -c '
import json
std = json.load(open("seed/output-standard.json"))
classes = {c["name"]: c for c in std["classes"]}
seed = json.load(open("seed/programme.json"))
row = next(p for p in seed["projects"] if p["key"] == "M0")
assert row["meta"]["expected_outputs"] == classes["merqi-definition"]["now"]
assert {"merqi-proposed", "merqi-built"} <= set(classes)
'

run merqi-m0-index "the programme index lists the merqi pack" bash -c '
  grep -q "docs/plans/merqi/" docs/plans/00-INDEX.md &&
  grep -q "M0 — Programme registration" docs/plans/00-INDEX.md
'

# The design pack is a build output (scripts/ci/fetch-design-pack.sh): a fresh checkout
# carries source only, so CI runs build-design-pack.sh — whose step 2 is this generator —
# before design-pack.sh runs the `--check` gate. A bare `--check` here could never pass in
# a clean checkout; the scenario regenerates the pages first, then applies the same gate.
run merqi-m0-build "the design-pack document build stays green" \
  bash -c 'python3 docs/design/scripts/build-docs.py && python3 docs/design/scripts/build-docs.py --check'

echo "merqi-m0-registration: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
