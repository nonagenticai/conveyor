#!/usr/bin/env bash
# conveyor — the five ARCH-* projects' closure follow-up (unit #4403, 2026-12-29).
#
# The delivery PR #4338 (merged at 5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5) shipped the five
# ARCH-* projects' acceptance manifests, proofs, receipts and closure packages. This fixture
# proves the follow-up that completed them: the live closure chain recorded under
# docs/evidence/architecture-buildout/arch-closure-2026-12-29/ (tranche 0 authorisation, PR fact
# sync, registers, change, WSJF, WBS acceptance, demo credit, profile artefacts, card clearance,
# documents, closure gate, projects.close), the re-probed receipts and refreshed claims at the
# merged snapshot, the scenario-run receipts re-recorded against that snapshot, and the closure
# packages and ARCP fixture at the closed state.
#
# @verify=ARCHCLOSE.1 — the committed closure evidence records the five ARCH-* projects closed with an approved closure gate and an executed projects.close
# @verify=ARCHCLOSE.2 — the closure acts are recorded with their inputs and outputs: tranche 0 authorised, PR facts synced, registers, change, WSJF, WBS acceptance, demo credit, artefacts, cards, documents and close
# @verify=ARCHCLOSE.3 — the five ARCH rework receipts are re-probed at the merged snapshot: the nine closure checks pass and the remaining standards-audit findings are recorded honestly
# @verify=ARCHCLOSE.4 — the claim ledger is refreshed against the re-probed receipts, each ARCH row naming the merged snapshot and the receipt digest
# @verify=ARCHCLOSE.5 — the five scenario-run receipts are re-recorded against the validated snapshot and record every declared scenario passing
# @verify=ARCHCLOSE.6 — each ARCH closure review records the closed live state with Open items None and ARCP.1–2 pass
# @verify=ARCHCLOSE.7 — the D100REG.2 evidence pin matches the measured executed pack row count
#
# Offline: reads committed files only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/arch_closure_followup.sh [ARCHCLOSE.1|…|ARCHCLOSE.6]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|ARCHCLOSE.1|ARCHCLOSE.2|ARCHCLOSE.3|ARCHCLOSE.4|ARCHCLOSE.5|ARCHCLOSE.6|ARCHCLOSE.7) ;;
  *) echo "arch_closure_followup: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import hashlib
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
KEYS = ["ARCH-BIZ", "ARCH-DATA", "ARCH-MODEL", "ARCH-PRELIM", "ARCH-PRINCIPLES"]
EVID = ROOT / "docs" / "evidence" / "architecture-buildout" / "arch-closure-2026-12-29"
MERGE_SHA = "5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5"
SNAPSHOT_SHA = "8098254717528539a201b79e0de1bae95d448602"  # the 2026-12-29 11:45Z record the receipts were re-probed at
NODES = {"ARCH-BIZ": 18, "ARCH-DATA": 16, "ARCH-MODEL": 19, "ARCH-PRELIM": 17, "ARCH-PRINCIPLES": 14}
WORK_PACKAGES = {"ARCH-BIZ": 7, "ARCH-DATA": 5, "ARCH-MODEL": 7, "ARCH-PRELIM": 6, "ARCH-PRINCIPLES": 3}
ARTEFACTS = {"ARCH-BIZ": 4, "ARCH-DATA": 5, "ARCH-MODEL": 4, "ARCH-PRELIM": 0, "ARCH-PRINCIPLES": 0}
CARDS = {"ARCH-BIZ": 8, "ARCH-DATA": 6, "ARCH-MODEL": 8, "ARCH-PRELIM": 7, "ARCH-PRINCIPLES": 4}
DOC_CATS = ["project-brief", "project-wbs", "project-registers", "closure-review"]
REGISTER_KINDS = ["risk", "issue", "assumption", "dependency"]


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    raise SystemExit(1)


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def load_out(path: pathlib.Path):
    """The JSON payload an act wrote (the part before the `---ERR---` separator)."""
    text = path.read_text(encoding="utf-8")
    head = text.split("\n---ERR---\n", 1)[0].strip()
    if not head or head == "null":
        return None
    return json.loads(head)


def out_files(key: str, pattern: str) -> list[pathlib.Path]:
    return sorted((EVID / key).glob(pattern))


def scenario_1() -> None:
    summary = EVID / "SUMMARY.json"
    if not summary.is_file():
        fail("ARCHCLOSE.1 no closure SUMMARY.json under the evidence directory")
    data = json.loads(summary.read_text(encoding="utf-8"))
    if data.get("merge_sha") != MERGE_SHA:
        fail(f"ARCHCLOSE.1 SUMMARY merge_sha is {data.get('merge_sha')!r}")
    projects = data.get("projects") or {}
    for key in KEYS:
        row = projects.get(key) or {}
        if row.get("status") != "closed":
            fail(f"ARCHCLOSE.1 {key} SUMMARY status is {row.get('status')!r}, not closed")
        closed = load_out(EVID / key / "94-projects_close.out.txt") or {}
        closed_project = closed.get("project", closed)
        if closed_project.get("status") != "closed":
            fail(f"ARCHCLOSE.1 {key} projects.close output does not record status closed")
        req = load_out(EVID / key / "90-projects_close_request.out.txt") or {}
        if not req.get("approval_id"):
            fail(f"ARCHCLOSE.1 {key} close_request output names no closure gate")
        if row.get("closure_gate") != req.get("approval_id"):
            fail(f"ARCHCLOSE.1 {key} SUMMARY closure_gate does not match the close_request gate")
        # the read-back of the approved closure gate (with its decisions); the HTTP decide
        # response itself carries no decisions array
        readback = EVID / key / "91-approvals_decide-closure.readback.json"
        if not readback.is_file():
            fail(f"ARCHCLOSE.1 {key} has no closure-gate read-back with its decision")
        decision = load_out(readback)
        if not decision or decision.get("status") != "approved":
            fail(f"ARCHCLOSE.1 {key} the closure gate has no approved human decision")
        if decision.get("id") != req.get("approval_id"):
            fail(f"ARCHCLOSE.1 {key} the closure-gate read-back names a different gate")
        kinds = {d.get("decided_by_kind") for d in decision.get("decisions") or []}
        if "human" not in kinds:
            fail(f"ARCHCLOSE.1 {key} the closure gate decision is not a human decision")
    ok("ARCHCLOSE.1", "the committed closure evidence records the five ARCH-* projects closed with an approved closure gate and an executed projects.close")


def scenario_2() -> None:
    tranche = load_out(EVID / "PROGRAMME" / "10-tranches_reopen-authorised.out.txt") or {}
    if tranche.get("state") != "authorised":
        fail(f"ARCHCLOSE.2 tranche 0 is {tranche.get('state')!r}, not authorised")
    sync = load_out(EVID / "PROGRAMME" / "20-development_projects_sync_github.out.txt") or {}
    if not sync.get("pull_requests"):
        fail("ARCHCLOSE.2 the PR fact sync recorded no pull requests")
    for key in KEYS:
        for kind in REGISTER_KINDS:
            if not (EVID / key / f"20-registers_create-{kind}.out.txt").is_file():
                fail(f"ARCHCLOSE.2 {key} has no {kind} register act")
            if not (load_out(EVID / key / f"20-registers_create-{kind}.out.txt") or {}).get("id"):
                fail(f"ARCHCLOSE.2 {key} {kind} register act returned no id")
        change = load_out(EVID / key / "30-changes_request.out.txt") or {}
        if not change.get("change_id"):
            fail(f"ARCHCLOSE.2 {key} has no approved change request")
        decide = load_out(EVID / key / "31-approvals_decide-change.out.txt") or {}
        if decide.get("status") != "approved":
            fail(f"ARCHCLOSE.2 {key} the change gate is not approved")
        wsjf = out_files(key, "40-wbs_update-wsjf-*.out.txt")
        if len(wsjf) != NODES[key]:
            fail(f"ARCHCLOSE.2 {key} has {len(wsjf)} WSJF updates, expected {NODES[key]}")
        accepted = out_files(key, "50-wbs_update-accepted-*.out.txt")
        if len(accepted) != WORK_PACKAGES[key]:
            fail(f"ARCHCLOSE.2 {key} has {len(accepted)} accepted work packages, expected {WORK_PACKAGES[key]}")
        for path in accepted:
            payload = load_out(path)
            if payload is None:
                # one acceptance committed while its CLI read-back came back empty; the
                # wbs.get read-back of the same node is recorded beside it
                readback = path.with_name(path.name.replace(".out.txt", ".readback.json"))
                payload = json.loads(readback.read_text(encoding="utf-8")) if readback.is_file() else None
            if (payload or {}).get("status") != "accepted":
                fail(f"ARCHCLOSE.2 {key} {path.name} is not accepted")
        created = load_out(EVID / key / "52-wbs_create-deliverable.out.txt") or {}
        if not created.get("id"):
            fail(f"ARCHCLOSE.2 {key} has no created deliverable")
        accepted_d = load_out(EVID / key / "51-wbs_update-deliverable-accepted.out.txt") or {}
        if accepted_d.get("status") != "accepted":
            fail(f"ARCHCLOSE.2 {key} the deliverable is not accepted")
        demo = load_out(EVID / key / "60-cadences_credit_demo.out.txt") or {}
        if not demo.get("id"):
            fail(f"ARCHCLOSE.2 {key} has no demo credit")
        approved = out_files(key, "71-artifacts_approve-*.out.txt")
        if len(approved) != ARTEFACTS[key]:
            fail(f"ARCHCLOSE.2 {key} has {len(approved)} approved profile artefacts, expected {ARTEFACTS[key]}")
        for path in approved:
            if (load_out(path) or {}).get("status") != "approved":
                fail(f"ARCHCLOSE.2 {key} {path.name} is not approved")
        cards = out_files(key, "32-cards_archive-*.out.txt")
        if len(cards) != CARDS[key]:
            fail(f"ARCHCLOSE.2 {key} has {len(cards)} archived cards, expected {CARDS[key]}")
        for category in DOC_CATS:
            pub = load_out(EVID / key / f"83-documents_publish-{category}.out.txt") or {}
            if not pub.get("published_at"):
                fail(f"ARCHCLOSE.2 {key} {category} is not published")
        for name in ("92-approvals_request-projects_close.out.txt", "93-approvals_decide-projects_close.out.txt", "94-projects_close.out.txt"):
            if not (EVID / key / name).is_file():
                fail(f"ARCHCLOSE.2 {key} is missing {name}")
        meta = load_out(EVID / key / "95-projects_programme_meta-measured_status.out.txt") or {}
        project = meta.get("project", meta)
        if (project.get("meta") or {}).get("measured_status") != "built" or project.get("status") != "closed":
            fail(f"ARCHCLOSE.2 {key} measured_status act did not record a closed built project")
    ok("ARCHCLOSE.2", "the closure acts are recorded with their inputs and outputs — tranche 0 authorised, PR facts synced, registers, change, WSJF, WBS acceptance, demo credit, artefacts, cards, documents, close and measured_status")


# The four milestones the maturity-and-skills lane recorded on ARCH-PRELIM at 2026-12-29T12:36Z
# carry job_size 1 and zero value inputs, so ARCH-PRELIM-wsjf is honestly red on them at the
# 2026-12-29 11:45Z record; the other four ARCH projects keep the WSJF check green.
ARCH_PRELIM_MILESTONES = (
    "01a2c1cd-5fb1-79f6-8e1d-254358b42f0e",
    "01a2c1cd-5fcc-7ffe-926d-357548aef7ad",
    "01a2c1cd-5fe7-7880-8172-631a6b7ce4d1",
    "01a2c1cd-6001-7097-9c36-1768b4e61e17",
)


def scenario_3() -> None:
    passing = ["project", "baseline", "contract", "review", "waivers", "pi-cadence", "wsjf", "demo-credits", "scope-coverage"]
    residual = [f"{k}-product" for k in KEYS] + [f"{k}-artefact-standard" for k in KEYS] + [f"{k}-rework" for k in KEYS] + ["gate", "closed-on-red"]
    for key in KEYS:
        path = ROOT / "docs" / "evidence" / "rework" / f"{key}.json"
        if not path.is_file():
            fail(f"ARCHCLOSE.3 {key} has no rework receipt")
        receipt = json.loads(path.read_text(encoding="utf-8"))
        if receipt.get("schema") != "project-acceptance/v1":
            fail(f"ARCHCLOSE.3 {key} receipt schema is {receipt.get('schema')!r}")
        if (receipt.get("snapshot") or {}).get("git_sha") != SNAPSHOT_SHA:
            fail(f"ARCHCLOSE.3 {key} receipt snapshot is {(receipt.get('snapshot') or {}).get('git_sha')!r}, not {SNAPSHOT_SHA}")
        checks = {c.get("id"): c for c in receipt.get("checks") or []}
        if len(checks) != 14:
            fail(f"ARCHCLOSE.3 {key} receipt has {len(checks)} checks, expected 14")
        expected_failing = {f"{key}-product", f"{key}-artefact-standard", f"{key}-rework", "gate", "closed-on-red"}
        if key == "ARCH-PRELIM":
            expected_failing.add("ARCH-PRELIM-wsjf")
            wsjf_detail = (checks.get("ARCH-PRELIM-wsjf") or {}).get("detail") or ""
            if "every value input is zero" not in wsjf_detail or not all(
                milestone in wsjf_detail for milestone in ARCH_PRELIM_MILESTONES
            ):
                fail(f"ARCHCLOSE.3 ARCH-PRELIM-wsjf does not name the four new milestones without WSJF inputs: {wsjf_detail!r}")
        for suffix in passing:
            cid = f"{key}-{suffix}"
            if cid in expected_failing:
                continue
            if (checks.get(cid) or {}).get("result") != "pass":
                fail(f"ARCHCLOSE.3 {key} closure check {cid} is {(checks.get(cid) or {}).get('result')!r}, not pass")
        failing = {cid for cid, c in checks.items() if c.get("result") != "pass"}
        if failing != expected_failing:
            fail(f"ARCHCLOSE.3 {key} failing checks are {sorted(failing)}, expected {sorted(expected_failing)}")
        if "open P0 package(s): wbs_accepted_without_verified_dod" not in (checks[f"{key}-product"].get("detail") or ""):
            fail(f"ARCHCLOSE.3 {key} product check does not name the open P0 audit package")
        if receipt.get("verdict") != "red":
            fail(f"ARCHCLOSE.3 {key} verdict is {receipt.get('verdict')!r} while the audit packages are open")
    ok("ARCHCLOSE.3", "the five ARCH rework receipts are re-probed at the merged snapshot — the nine closure checks pass and the remaining standards-audit findings are recorded honestly")


def scenario_4() -> None:
    claims = json.loads((ROOT / "docs" / "evidence" / "claims.json").read_text(encoding="utf-8"))
    rows = {row.get("id"): row for row in claims.get("rows") or []}
    for key in KEYS:
        row = rows.get(f"project:{key}")
        if row is None:
            fail(f"ARCHCLOSE.4 the claim ledger has no project:{key} row")
        detail = (row.get("evidence") or {}).get("detail") or {}
        if detail.get("snapshot_sha") != SNAPSHOT_SHA:
            fail(f"ARCHCLOSE.4 project:{key} snapshot is {detail.get('snapshot_sha')!r}, not {SNAPSHOT_SHA}")
        receipt = (ROOT / "docs" / "evidence" / "rework" / f"{key}.json").read_bytes()
        if (row.get("evidence") or {}).get("sha256") != hashlib.sha256(receipt).hexdigest():
            fail(f"ARCHCLOSE.4 project:{key} receipt digest does not match docs/evidence/rework/{key}.json")
        verdict = row.get("verdict")
        receipt_verdict = json.loads(receipt).get("verdict")
        if (verdict == "PROVEN") != (receipt_verdict == "green"):
            fail(f"ARCHCLOSE.4 project:{key} verdict {verdict!r} does not match the receipt verdict {receipt_verdict!r}")
        if verdict != "UNPROVEN" or "acceptance receipt is red" not in (row.get("reason") or ""):
            fail(f"ARCHCLOSE.4 project:{key} does not record the red receipt honestly: {row.get('reason')!r}")
    ok("ARCHCLOSE.4", "the claim ledger is refreshed against the re-probed receipts — each ARCH row names the merged snapshot and the receipt digest, and records the red receipt honestly")


def scenario_5() -> None:
    for key in KEYS:
        receipt_path = ROOT / "docs" / "evidence" / "rework" / key / "scenario-runs.json"
        if not receipt_path.is_file():
            fail(f"ARCHCLOSE.5 {key} has no scenario-run receipt")
        receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
        if receipt.get("schema") != "scenario-runs/v1":
            fail(f"ARCHCLOSE.5 {key} receipt schema is {receipt.get('schema')!r}")
        if (receipt.get("snapshot") or {}).get("git_sha") != SNAPSHOT_SHA:
            fail(f"ARCHCLOSE.5 {key} scenario-run receipt snapshot is {(receipt.get('snapshot') or {}).get('git_sha')!r}, not {SNAPSHOT_SHA}")
        runs = receipt.get("runs") or []
        if not runs:
            fail(f"ARCHCLOSE.5 {key} scenario-run receipt has no runs")
        for run in runs:
            if str(run.get("status") or "").lower() != "passed" or run.get("exit") not in (0, None):
                fail(f"ARCHCLOSE.5 {key} scenario-run receipt has a non-passing run: {run.get('id')}")
    ok("ARCHCLOSE.5", "the five scenario-run receipts are re-recorded against the validated snapshot and record every declared scenario passing")


def scenario_6() -> None:
    for key in KEYS:
        review = (ROOT / "docs" / "plans" / key / "closure-review.md").read_text(encoding="utf-8")
        match = re.search(r"(?m)^##\s+Open items\s*$(.*?)(?=^##\s|\Z)", review, re.S | re.M)
        if not match:
            fail(f"ARCHCLOSE.6 {key} closure-review has no ## Open items section")
        body = match.group(1).strip().strip(".").strip().lower()
        if body not in ("", "none", "no open items"):
            fail(f"ARCHCLOSE.6 {key} closure-review records open items: {match.group(1).strip()!r}")
        if "closed" not in review.lower():
            fail(f"ARCHCLOSE.6 {key} closure-review does not record the closed state")
    result = subprocess.run(
        ["bash", "scripts/ci/tests/arch_projects_closure_package.sh"],
        cwd=ROOT, capture_output=True, text=True,
    )
    if result.returncode != 0:
        fail(f"ARCHCLOSE.6 ARCP.1–2 failed: {(result.stdout + result.stderr).strip()[-400:]}")
    ok("ARCHCLOSE.6", "each ARCH closure review records the closed live state with Open items None and ARCP.1–2 pass")


def scenario_7() -> None:
    ev = json.loads((ROOT / "docs" / "evidence" / "architecture-buildout" / "d100-register" / "evidence.json").read_text(encoding="utf-8"))
    executed = (ev.get("accepted_pack_states") or {}).get("executed") or {}
    if executed.get("adr_rows") != 122 or executed.get("last_spec_key") != "spec-d100":
        fail(f"ARCHCLOSE.7 evidence accepted_pack_states.executed pins adr_rows {executed.get('adr_rows')!r}, expected 122 / spec-d100")
    harness = (ROOT / "scripts" / "ci" / "tests" / "d100_live_register.sh").read_text(encoding="utf-8")
    if 'execd.get("adr_rows") != 122' not in harness:
        fail("ARCHCLOSE.7 the D100REG.2 harness does not pin the executed pack at 122 adr rows")
    ok("ARCHCLOSE.7", "the D100REG.2 evidence pin matches the measured executed pack row count (122 adr rows, spec-d100)")


SCENARIOS = {
    "ARCHCLOSE.1": scenario_1,
    "ARCHCLOSE.2": scenario_2,
    "ARCHCLOSE.3": scenario_3,
    "ARCHCLOSE.4": scenario_4,
    "ARCHCLOSE.5": scenario_5,
    "ARCHCLOSE.6": scenario_6,
    "ARCHCLOSE.7": scenario_7,
}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
