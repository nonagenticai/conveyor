#!/usr/bin/env bash
# conveyor — the ARCH governance reopen unit (#4455, 2026-12-29).
#
# The five reopened architecture-governance units (#3153, #3155, #3137, #3154, #3111) were
# completed at the live record on 2026-12-29 (evidence under
# docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/). This fixture proves
# the committed evidence carries each live act and its read-back, that the docs and harnesses
# were brought to the live state, and that the five affected harnesses pass at HEAD.
#
# @verify=ARCHGOV.1 — #3153: the committed evidence records the Design Board active, the waiver cycle completed and PR-ARCH-11..14 published; the governance harness passes
# @verify=ARCHGOV.2 — #3155: the committed evidence records PR-ARCH-09/10 published and the runway feature, artefact, NFR and trace link; the RCDA harness passes
# @verify=ARCHGOV.3 — #3137: the committed evidence records the stub board retired and the two principles-catalogue board decisions; the ADM phase-gate harness passes
# @verify=ARCHGOV.4 — #3154: the committed evidence records the duplicate maturity assessment removed and the dated plan nodes; the maturity harness passes
# @verify=ARCHGOV.5 — #3111 (Refs only; the issue stays open): the committed evidence records the published strategy model revision seq 4 with its board decision and validation, names the RACI blocker honestly and does not count the unit as done; the business-layer harness passes
# @verify=ARCHGOV.6 — the reopen harness is wired into ci_wiring.sh and the five affected harnesses exit 0 at HEAD
#
# Offline: reads committed files only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/arch_governance_reopen.sh [ARCHGOV.1|…|ARCHGOV.6]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|ARCHGOV.1|ARCHGOV.2|ARCHGOV.3|ARCHGOV.4|ARCHGOV.5|ARCHGOV.6) ;;
  *) echo "arch_governance_reopen: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
EVID = ROOT / "docs" / "evidence" / "architecture-buildout" / "arch-governance-reopen-2026-12-29"


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    raise SystemExit(1)


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def read(rel: str) -> str:
    path = ROOT / rel
    if not path.is_file():
        fail(f"missing file {rel}")
    return path.read_text(encoding="utf-8")


def ev(rel: str) -> str:
    path = EVID / rel
    if not path.is_file():
        fail(f"missing evidence {path.relative_to(ROOT)}")
    return path.read_text(encoding="utf-8")


def run_harness(rel: str) -> None:
    result = subprocess.run(["bash", rel], cwd=ROOT, capture_output=True, text=True)
    if result.returncode != 0:
        tail = (result.stdout + result.stderr).strip()[-600:]
        fail(f"{rel} exited {result.returncode}: {tail}")


def scenario_1() -> None:
    summary = json.loads(ev("SUMMARY.json"))["issues"]["3153"]["acts"]
    if summary["board_open"]["governance_body"] not in ev("3153/board-open.output.json"):
        fail("ARCHGOV.1 the board-open evidence does not carry the governance_body id")
    if "01a2c1cb-4350-773f-b223-89b50c097eff" not in ev("3153/board-decide.output.json"):
        fail("ARCHGOV.1 the board-decide evidence does not carry the approval id")
    board = json.loads(ev("3153/board-get.output.json"))
    body = board.get("body", board)
    if body.get("status") != "active":
        fail(f"ARCHGOV.1 the board read-back status is {body.get('status')!r}, not active")
    for name in ("waivers-renew.output.json", "waivers-close.output.json"):
        text = ev(f"3153/{name}")
        if "01a2c1cb-9f0e-74bb-8364-75ab8fa9caad" not in text:
            fail(f"ARCHGOV.1 {name} does not carry the waiver id")
    if "closed" not in ev("3153/waivers-close.output.json"):
        fail("ARCHGOV.1 the waiver close evidence does not record closed")
    for n in ("09", "10", "11", "12", "13", "14"):
        folder = "3153" if n in ("11", "12", "13", "14") else "3155"
        if '"published"' not in ev(f"{folder}/read-procedures-get-{n}.json"):
            fail(f"ARCHGOV.1/2 PR-ARCH-{n} read-back is not published")
    charter = read("docs/plans/architecture/preliminary/design-board-charter.md")
    if "01a2c1cb-3132-7949-aac4-8533df2058cc" not in charter:
        fail("ARCHGOV.1 the charter doc does not record the live Design Board id")
    run_harness("scripts/ci/tests/governance_followup.sh")
    ok("ARCHGOV.1", "#3153: the committed evidence records the Design Board active, the waiver cycle completed and PR-ARCH-11..14 published; the governance harness passes")


def scenario_2() -> None:
    for n in ("09", "10"):
        if '"published"' not in ev(f"3155/read-procedures-get-{n}.json"):
            fail(f"ARCHGOV.2 PR-ARCH-{n} read-back is not published")
    for rel, needle in (
        ("3155/features-create.output.json", "01a2c1cc-239d-79d0-a109-975638e8a28b"),
        ("3155/artifacts-create.output.json", "01a2c1cc-38c8-7fdf-b830-013635a1cc3d"),
        ("3155/nfr-create.output.json", "01a2c1cc-4eb6-7282-b42c-6ecea02d7fbc"),
        ("3155/trace-create.output.json", "01a2c1cc-5619-71bf-90d3-05a59535662c"),
    ):
        if needle not in ev(rel):
            fail(f"ARCHGOV.2 {rel} does not carry {needle}")
    if "RUNWAY-ART16" not in ev("3155/read-features-get.json"):
        fail("ARCHGOV.2 the runway feature read-back does not name RUNWAY-ART16")
    doc = read("docs/evidence/architecture-preliminary/rcda-procedures-publication-prepared.md")
    if "published" not in doc.lower():
        fail("ARCHGOV.2 the RCDA procedures doc does not record the published state")
    run_harness("scripts/ci/tests/rcda_procedure_publication.sh")
    ok("ARCHGOV.2", "#3155: the committed evidence records PR-ARCH-09/10 published and the runway feature, artefact, NFR and trace link; the RCDA harness passes")


def scenario_3() -> None:
    retired = ev("3137/01-governance-bodies-update-retire.output.json")
    if "retired" not in retired:
        fail("ARCHGOV.3 the stub board retire evidence does not record retired")
    for rel, approval in (
        ("3137/02-board-decide-pf1.output.json", "01a2c1cc-9aa6-7f1b-bc33-c363ab22e7f1"),
        ("3137/03-board-decide-gemba.output.json", "01a2c1cc-b137-7d8f-b328-eed8a548ae64"),
    ):
        if approval not in ev(rel):
            fail(f"ARCHGOV.3 {rel} does not carry approval {approval}")
    check = ev("3137/07-after-snapshot-check.txt") + ev("after-snapshot-check.txt")
    if "board_problems" not in check:
        fail("ARCHGOV.3 the after-snapshot check does not record board_problems")
    doc = read("docs/evidence/architecture-preliminary/t9-phase-gate/stub-board-repair-retire-prepared.md")
    if "retired" not in doc.lower():
        fail("ARCHGOV.3 the stub-board doc does not record the retirement")
    run_harness("scripts/ci/tests/t9_adm_phase_gate.sh")
    ok("ARCHGOV.3", "#3137: the committed evidence records the stub board retired and the two principles-catalogue board decisions; the ADM phase-gate harness passes")


def scenario_4() -> None:
    removed = ev("3154/02-assessments-remove.output.json")
    if "removed" not in removed.lower():
        fail("ARCHGOV.4 the assessments-remove evidence does not record the removal")
    plan = ev("3154/03-maturity-plan.output.json")
    for node in ("01a2c1cd-5fb1-79f6-8e1d-254358b42f0e", "01a2c1cd-5fcc-7ffe-926d-357548aef7ad",
                 "01a2c1cd-5fe7-7880-8172-631a6b7ce4d1", "01a2c1cd-6001-7097-9c36-1768b4e61e17"):
        if node not in plan:
            fail(f"ARCHGOV.4 the maturity plan evidence does not carry node {node}")
    doc = read("docs/evidence/architecture-preliminary/maturity-target-plan-prepared.md")
    if "01a2c1cd-5fb1-79f6-8e1d-254358b42f0e" not in doc:
        fail("ARCHGOV.4 the maturity plan doc does not record the live plan nodes")
    run_harness("scripts/ci/tests/maturity_skills_hardening.sh")
    ok("ARCHGOV.4", "#3154: the committed evidence records the duplicate maturity assessment removed and the dated plan nodes; the maturity harness passes")


def scenario_5() -> None:
    pub = ev("3111/46-models_publish-seq4.out.txt")
    if "01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b" not in pub:
        fail("ARCHGOV.5 the seq 4 publish evidence does not carry the published revision id")
    if "d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8" not in pub:
        fail("ARCHGOV.5 the seq 4 publish evidence does not carry the content hash")
    decide = ev("3111/52-board_decide-seq4.out.txt")
    if "01a2c1d3-5330-7088-b654-dd660e51e942" not in decide:
        fail("ARCHGOV.5 the board decision evidence does not carry the approval id")
    final = ev("3111/62-readback-models_get-FINAL.out.txt")
    if "latest_validation_run" not in final or '"status": "ok"' not in final:
        fail("ARCHGOV.5 the final read-back does not record the validation status ok")
    if "d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8" not in final:
        fail("ARCHGOV.5 the final read-back does not carry the published content hash")
    readme = read("docs/architecture/conveyor-strategy/README.md")
    if "d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8" not in readme:
        fail("ARCHGOV.5 the strategy README does not record the published content hash")
    if "01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b" not in readme:
        fail("ARCHGOV.5 the strategy README does not record the published revision id")
    raci = json.loads(read("docs/architecture/programme/models/business_layer_raci.json"))
    if ((raci.get("live") or {}).get("raci_assignment_rows")) != "live-pending":
        fail("ARCHGOV.5 the RACI model doc no longer records the live-pending RACI blocker honestly")
    if "dual_control" not in ev("3111/raci-blocker.txt"):
        fail("ARCHGOV.5 the RACI blocker evidence does not name the dual-control blocker")
    summary = json.loads(ev("SUMMARY.json"))
    i3111 = (summary.get("issues") or {}).get("3111") or {}
    if not str(i3111.get("status", "")).startswith("open") or i3111.get("closed_by_pr_4455") is not False:
        fail("ARCHGOV.5 SUMMARY.json must record #3111 as open (Refs #3111) — its BA1.2 RACI rows are not written")
    er = ev("README.md")
    if "stays open" not in er:
        fail("ARCHGOV.5 the evidence README does not state that #3111 stays open")
    idj = json.loads(ev("identities.json"))
    same = [d for d in idj.get("board_decisions", []) if d.get("same_identity") is True and d.get("independent_approval") is False]
    if len(same) != 4:
        fail("ARCHGOV.5 identities.json must record the four board decisions as same-identity rule decisions, not independent approvals")
    er_flat = " ".join(er.split())
    if "SAME identity" not in er_flat or "not an independent approval" not in er_flat:
        fail("ARCHGOV.5 the evidence README does not name the requester/decider identities and the same-identity rule decisions")
    if "01a2757d-f10c-78ad-8f1e-9844331f94cd" not in ev("identities.txt"):
        fail("ARCHGOV.5 identities.txt does not carry the delegation publish-gate read-back")
    run_harness("scripts/ci/tests/business_layer_extension.sh")
    ok("ARCHGOV.5", "#3111 stays open (Refs only, BA1.2 RACI rows not written): the committed evidence records the published strategy model revision seq 4 with its board decision and validation, names the requester/decider identities (four board decisions same-identity rule, not independent approval) and the RACI blocker honestly; the business-layer harness passes")


def scenario_6() -> None:
    wiring = read("scripts/ci/tests/ci_wiring.sh")
    if "scripts/ci/tests/arch_governance_reopen.sh" not in wiring:
        fail("ARCHGOV.6 ci_wiring.sh does not call scripts/ci/tests/arch_governance_reopen.sh")
    for rel in ("scripts/ci/tests/governance_followup.sh", "scripts/ci/tests/rcda_procedure_publication.sh",
                "scripts/ci/tests/t9_adm_phase_gate.sh", "scripts/ci/tests/maturity_skills_hardening.sh",
                "scripts/ci/tests/business_layer_extension.sh"):
        run_harness(rel)
    ok("ARCHGOV.6", "the reopen harness is wired into ci_wiring.sh and the five affected harnesses exit 0 at HEAD")


SCENARIOS = {
    "ARCHGOV.1": scenario_1,
    "ARCHGOV.2": scenario_2,
    "ARCHGOV.3": scenario_3,
    "ARCHGOV.4": scenario_4,
    "ARCHGOV.5": scenario_5,
    "ARCHGOV.6": scenario_6,
}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
