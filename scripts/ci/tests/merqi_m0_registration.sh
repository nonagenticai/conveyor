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
    docs/plans/merqi/M0/session-playbook.md \
    docs/plans/merqi/M0/reuse-and-dependency-map.md \
    docs/plans/merqi/M0/stakeholders.md \
    docs/plans/merqi/M0/as-is-evidence-register.md \
    docs/plans/merqi/M0/analysis-plan.md \
    docs/plans/merqi/M0/briefs/M1-as-is-analysis.md \
    docs/plans/merqi/M0/briefs/M2-target-architecture.md \
    docs/plans/merqi/M0/briefs/M3-sales-capability.md \
    docs/plans/merqi/M0/briefs/M4-marketing-capability.md \
    docs/plans/merqi/M0/briefs/M5A-content-creation.md \
    docs/plans/merqi/M0/briefs/M5B-content-analysis.md \
    docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md \
    docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md \
    docs/plans/merqi/M5T/tool-estate-spec.md \
    docs/plans/merqi/M0/briefs/M5V-video-editing-studio.md \
    docs/plans/merqi/M5V/video-editor-design.md \
    docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md \
    docs/plans/merqi/M0/briefs/M7-cutover-decommission.md; do
    test -f "$f" || exit 1
  done
  test ! -e docs/plans/merqi/M0/briefs/M5-w2v-toolset.md
  grep -q "^Programme project:" docs/plans/merqi/M0-programme-registration.md
'

run merqi-m0-doctrine "the standards and evidence rules are written down" bash -c '
  grep -q "ArchiMate" docs/plans/merqi/M0/governance.md &&
  grep -q "check-modelling-skills" docs/plans/merqi/M0/governance.md &&
  grep -q "unverified" docs/plans/merqi/M0/as-is-evidence-register.md &&
  grep -q "Start gate" docs/plans/merqi/M0/session-playbook.md &&
  grep -q "First-unit recipe" docs/plans/merqi/M0/session-playbook.md &&
  grep -q "issue-create" docs/plans/merqi/M0/session-playbook.md &&
  grep -q "validator-deep" docs/plans/merqi/M0/session-playbook.md &&
  test -f docs/plans/merqi/M0/decisions/D1-gemba-marketing-sales-placement.md &&
  test -f docs/plans/merqi/M0/decisions/D2-w2v-scope.md &&
  test -f docs/plans/merqi/M0/decisions/D3-twenty-and-growth.md &&
  test -f docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md &&
  test -f docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md &&
  test -f docs/plans/merqi/M0/decisions/D6-design-first-delivery.md &&
  test -f docs/plans/merqi/M0/decisions/D7-content-capability-scope.md &&
  test -f docs/plans/merqi/M0/decisions/D8-three-content-projects.md &&
  test -f docs/plans/merqi/M0/decisions/D9-autonomous-content-and-budget.md &&
  test -f docs/plans/merqi/M0/decisions/D10-m5t-content-tool-estate.md &&
  test -f docs/plans/merqi/M0/decisions/D11-video-editing-studio.md &&
  test -f docs/plans/merqi/M0/decisions/DECISION-REGISTER.md &&
  test -f docs/plans/merqi/M0/owner-vision-coverage.md &&
  test -f docs/plans/merqi/M0/autonomy-governance-coverage.md &&
  grep -q "D1 — Gemba placement: decided 2026-12-04, amended in part by D5" docs/plans/merqi/M0/decisions/DECISION-REGISTER.md &&
  grep -q "D4 — Fresh-build posture: decided 2026-12-04" docs/plans/merqi/M0/decisions/DECISION-REGISTER.md &&
  grep -q "D6 — Design-first delivery: decided 2026-12-04" docs/plans/merqi/M0/decisions/DECISION-REGISTER.md &&
  grep -q "D7 — Content capability scope: decided 2026-12-04" docs/plans/merqi/M0/decisions/DECISION-REGISTER.md &&
  grep -q "D8 — Three content projects: decided 2026-12-04" docs/plans/merqi/M0/decisions/DECISION-REGISTER.md &&
  grep -q "D9 — Autonomous content and the per-programme budget: decided 2026-12-04" docs/plans/merqi/M0/decisions/DECISION-REGISTER.md &&
  grep -q "D10 — M5T content tool estate: decided 2026-12-06" docs/plans/merqi/M0/decisions/DECISION-REGISTER.md &&
  grep -q "D11" docs/plans/merqi/M0/decisions/DECISION-REGISTER.md &&
  grep -q "decided 2026-12-04" docs/plans/merqi/M0/decisions/DECISION-REGISTER.md &&
  grep -q "Fresh-agent validation" docs/plans/merqi/M0/decisions/D6-design-first-delivery.md &&
  grep -q "read-only inputs" docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md &&
  for m in M1 M2 M3 M4 M5A M5B M5C M5T M5V M6 M7; do
    grep -q "^### $m " docs/plans/merqi/M0/session-playbook.md || exit 1
  done
'

run merqi-m0-produce-evidence "the w2v produce state is recorded as measured" bash -c '
  test -f crates/produce/src/manifest.rs &&
  test -d crates/produce/blueprints &&
  grep -q "crates/produce/src/manifest.rs" docs/plans/merqi/M0/as-is-evidence-register.md &&
  grep -q "produce.still" docs/plans/merqi/M0/as-is-evidence-register.md
'

run merqi-m0-seed-row "the M0, M5T and M5V proposal rows carry plan, track, tranche and their units" python3 -c '
import json
d = json.load(open("seed/programme.json"))
rows = [p for p in d["projects"] if p["key"] == "M0"]
assert len(rows) == 1, rows
row = rows[0]
meta = row["meta"]
assert meta["track"] == "merqi"
assert meta["plan"].startswith("docs/plans/merqi/")
assert meta["tranche"] == 0
assert meta["measured_status"] == "built"
assert meta["issues"] == [1513]
assert isinstance(meta["depends_on"], list)
m5t = [p for p in d["projects"] if p["key"] == "M5T"]
assert len(m5t) == 1, m5t
m5t_row = m5t[0]
m5t_meta = m5t_row["meta"]
assert m5t_row["status"] == "active"
assert m5t_meta["track"] == "merqi"
assert m5t_meta["plan"] == "docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md"
assert m5t_meta["tranche"] == 1
assert m5t_meta["measured_status"] == "proposed"
assert m5t_meta["issues"] == [1725]
assert m5t_meta["depends_on"] == [{"kind": "needs", "to": "M0"}]
assert m5t_row["programme_stage"] == "delivery"
m5v = [p for p in d["projects"] if p["key"] == "M5V"]
assert len(m5v) == 1, m5v
m5v_row = m5v[0]
m5v_meta = m5v_row["meta"]
assert m5v_row["status"] == "active"
assert m5v_meta["track"] == "merqi"
assert m5v_meta["plan"] == "docs/plans/merqi/M0/briefs/M5V-video-editing-studio.md"
assert m5v_meta["tranche"] == 1
assert m5v_meta["measured_status"] == "proposed"
assert m5v_meta["issues"] == [1749, 2418]
assert m5v_meta["depends_on"] == [{"kind": "needs", "to": "M0"}]
assert m5v_row["programme_stage"] == "delivery"
assert {p["key"] for p in d["projects"] if p["key"].startswith("M")} >= {"M0","M1","M2","M3","M4","M5A","M5B","M5C","M6","M7"}
'

run merqi-m0-tranches "the tranche plan exists and no benefit is claimed early" python3 -c '
import json
d = json.load(open("seed/programme-definition.json"))
numbers = {t["number"] for t in d["tranches"]}
assert numbers == set(range(14)), numbers
assert "M0" in d["projects"]
assert d["projects"]["M5T"] == {"adm_phase": "G", "programme_stage": "delivery"}
assert d["projects"]["M5V"] == {"adm_phase": "G", "programme_stage": "delivery"}
t1 = next(t for t in d["tranches"] if t["number"] == 1)
for key in ("M5T", "M5V"):
    assert key in t1["projects"], t1["projects"]
t2 = next(t for t in d["tranches"] if t["number"] == 2)
for key in ("M5A", "M5B", "M5C"):
    assert key in t2["projects"], t2["projects"]
assert {k for k in d["projects"] if k.startswith("M")} >= {"M0","M1","M2","M3","M4","M5A","M5B","M5C","M6","M7"}
'

run merqi-m0-seed-counts "the frozen seed counts follow the registration" python3 -c '
import json
n = len(json.load(open("seed/programme.json"))["projects"])
sp = open("crates/store/tests/seed_programme.rs").read()
sr = open("crates/store/tests/seed_runnability.rs").read()
assert f"the programme and its {n} projects" in sp, n
assert f"assert_eq!(projects, {n});" in sp, n
assert f"the programme and its {n} projects" in sr, n
assert f"assert_eq!(first[0].1.created, {n+1}, \"the programme and its {n} projects\");" in sr, n
assert f"first[0].1.boards_created, {n-1}," in sr, n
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
m5t = next(p for p in seed["projects"] if p["key"] == "M5T")
assert m5t["meta"]["expected_outputs"] == classes["merqi-proposed"]["now"]
assert m5t["meta"]["closure_outputs"] == classes["merqi-proposed"]["closure"]
m5v = next(p for p in seed["projects"] if p["key"] == "M5V")
assert m5v["meta"]["expected_outputs"] == classes["merqi-proposed"]["now"]
assert m5v["meta"]["closure_outputs"] == classes["merqi-proposed"]["closure"]
assert {"merqi-proposed", "merqi-built"} <= set(classes)
'

run merqi-m0-index "the programme index lists the merqi pack" bash -c '
  grep -q "docs/plans/merqi/" docs/plans/00-INDEX.md &&
  grep -q "M0 — Programme registration" docs/plans/00-INDEX.md &&
  grep -q "M5T — Content tool estate" docs/plans/00-INDEX.md &&
  grep -q "docs/plans/merqi/M5T/" docs/plans/00-INDEX.md &&
  grep -q "M5V — Video editing studio" docs/plans/00-INDEX.md &&
  grep -q "docs/plans/merqi/M5V/" docs/plans/00-INDEX.md
'

# The design pack is a build output (scripts/ci/fetch-design-pack.sh): a fresh checkout
# carries source only, so CI runs build-design-pack.sh — whose step 2 is this generator —
# before design-pack.sh runs the `--check` gate. A bare `--check` here could never pass in
# a clean checkout; the scenario regenerates the pages when the gate is not already green
# (a clean checkout or stale build) and then applies the same gate. Regenerating always is
# a serial pandoc render of every tracked document (~3.5 min for 2,451 pages) and is why
# the step used to time out; when the pack is already current the check is sub-second.
run merqi-m0-build "the design-pack document build stays green" \
  bash -c '(python3 docs/design/scripts/build-docs.py --check >/dev/null 2>&1 || python3 docs/design/scripts/build-docs.py) && python3 docs/design/scripts/build-docs.py --check'

echo "merqi-m0-registration: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
