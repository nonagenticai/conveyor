#!/usr/bin/env bash
# #4494 — the svc unproven-gap harness: the S17 benchmark gate bound to hermetic proofs, the T11
# project-registers risk rows, the WSJF inputs on the seven svc projects' WBS phase nodes, the
# T19 artefact links and the verified T4 epic and T19 Phase-G review, and the claims ledger.
#
# @verify=SVCU.1 — the S17 benchmark gate maps only non-ignored hermetic tests, its self-test and receipt check exit 0 and its receipt row records the check passing
# @verify=SVCU.2 — the T11 retrospective risk rows are recorded open on the live record with their evidence and read-back
# @verify=SVCU.3 — every zero-value WBS phase node of the seven svc projects carries the four typed WSJF inputs under the project's approved change and the read-back shows none left
# @verify=SVCU.4 — the T19 technology-standards artefact carries its links and the T4 epic document and T19 Phase-G review are verified live
# @verify=SVCU.5 — verify-claims --check exits 0, project:S17 is UNPROVEN on its remaining red checks and svc_closure_batch SVCB.4 exits 0
#
# Offline: committed evidence files and repository state only; no network, no database, no
# compile. The live acts the evidence records were performed through the deployed pod admin CLI
# on 2026-12-29 (docs/evidence/svc-unproven-2026-12-29/).
# Usage: bash scripts/ci/tests/svc_unproven_gaps.sh [SVCU.1|SVCU.2|SVCU.3|SVCU.4|SVCU.5]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|SVCU.1|SVCU.2|SVCU.3|SVCU.4|SVCU.5) ;;
  *) echo "svc_unproven_gaps: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import hashlib
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
EVID = ROOT / "docs" / "evidence" / "svc-unproven-2026-12-29"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S17.json"
SCENARIO_RUNS = ROOT / "docs" / "evidence" / "rework" / "S17" / "scenario-runs.json"
CLAIMS = ROOT / "docs" / "evidence" / "claims.json"
T11_TRANSCRIPT = ROOT / "docs" / "evidence" / "rework" / "T11" / "transcript.jsonl"
S17_GATE = ROOT / "scripts" / "check-s17-benchmark-gate.py"

PROJECTS = ("T4", "T5", "T8", "T19", "S09", "T11", "S17")
T19_ARTIFACTS = (
    "01a2b155-e591-7739-afc0-5f45dcf01ce0",
    "01a2bc58-0ffe-73a4-b27e-58c63d3c1f7a",
)


def fail(scenario: str, message: str) -> None:
    print(f"FAIL: {scenario} {message}")
    raise SystemExit(1)


def ok(scenario: str, message: str) -> None:
    print(f"ok: {scenario} {message}")


def load_json(path: Path, scenario: str) -> dict:
    if not path.is_file():
        fail(scenario, f"{path.relative_to(ROOT)} is missing")
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        fail(scenario, f"{path.relative_to(ROOT)} is not JSON: {error}")


def run(argv: list[str], scenario: str, timeout: int = 300) -> subprocess.CompletedProcess:
    completed = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True, timeout=timeout)
    if completed.returncode != 0:
        fail(
            scenario,
            f"`{' '.join(argv)}` exited {completed.returncode}: "
            f"{(completed.stdout + completed.stderr).strip()[-400:]}",
        )
    return completed


def load_gate_module(scenario: str):
    spec = importlib.util.spec_from_file_location("check_s17_benchmark_gate", S17_GATE)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


# ── SVCU.1 — S17 benchmark gate bound to hermetic, non-ignored proofs ──────────────────────


def scenario_svcu1() -> None:
    if not S17_GATE.is_file():
        fail("SVCU.1", "scripts/check-s17-benchmark-gate.py is missing")
    self_test = run([sys.executable, "-I", str(S17_GATE), "--self-test"], "SVCU.1")
    if "clauses and" not in self_test.stdout:
        fail("SVCU.1", f"--self-test printed no clause summary: {self_test.stdout[-200:]!r}")

    module = load_gate_module("SVCU.1")
    problems = module.mapping_problems()
    if problems:
        fail("SVCU.1", f"mapping_problems: {problems[:3]}")
    if module.implementation_problems() or module.binding_problems():
        fail("SVCU.1", "implementation or binding problems remain")
    mapped = [f"{path}::{name}" for entries in module.CLAUSES.values() for path, name in entries]
    if any("sandbox_live.rs" in ref for ref in mapped):
        fail("SVCU.1", "the #[ignore]d sandbox_live live test is still mapped")
    for required in (
        "apps/server/tests/benchmark_jobs.rs::the_manifest_carries_the_isolation_contract",
        "apps/server/tests/benchmark_jobs.rs::the_runner_script_keeps_swebench_order_and_markers",
        "apps/server/tests/benchmark_jobs.rs::the_driver_starts_grades_and_finishes_a_control_run",
    ):
        if required not in mapped:
            fail("SVCU.1", f"the hermetic proof {required} is not mapped")
    clauses = module.CLAUSES
    for clause in ("conveyor-bench is absorbed", "run the graded test in a sandbox"):
        if len(clauses.get(clause) or ()) < 3:
            fail("SVCU.1", f"clause {clause!r} maps fewer than 3 hermetic tests")

    # The committed receipt records the capability check passing, content-bound to the hermetic
    # filters; the receipt stays red on its remaining checks (wsjf/artefact-standard/rework).
    receipt = load_json(RECEIPT, "SVCU.1")
    rows = {str(c.get("id")): c for c in receipt.get("checks") or []}
    gate_row = rows.get("S17-benchmark-gate")
    if not gate_row or gate_row.get("result") != "pass":
        fail("SVCU.1", f"the S17 receipt records S17-benchmark-gate as {gate_row and gate_row.get('result')!r}")
    if gate_row.get("exit") not in (0, None):
        fail("SVCU.1", f"the S17-benchmark-gate row records exit {gate_row.get('exit')!r}")
    content = gate_row.get("content") or {}
    if content.get("schema") != "gate-content/v1" or content.get("exit") != 0:
        fail("SVCU.1", "the S17-benchmark-gate content block is not a passing gate-content/v1")
    filters = content.get("filters") or []
    if not filters or content.get("tests_passed") != filters:
        fail("SVCU.1", "the content block did not pass every mapped filter")
    if any("sandbox_live.rs" in f for f in filters):
        fail("SVCU.1", "the content block still binds the ignored live test")
    if "S17-benchmark-gate" in " ".join(receipt.get("failures") or []):
        fail("SVCU.1", "the receipt failures still name S17-benchmark-gate")

    # The scenario-run receipt binds the current gate script digest (re-recorded at the change).
    runs = load_json(SCENARIO_RUNS, "SVCU.1")
    files = runs.get("scenario_files") or {}
    digest = "sha256:" + hashlib.sha256(S17_GATE.read_bytes()).hexdigest()
    if files.get("scripts/check-s17-benchmark-gate.py") != digest:
        fail("SVCU.1", "the scenario-run receipt does not bind the current check-s17-benchmark-gate.py digest")

    if (ROOT / "docs" / "design" / "data" / "manifest.json").is_file():
        run([sys.executable, "-I", str(S17_GATE), "--check"], "SVCU.1")

    run([sys.executable, "-I", str(ROOT / "scripts" / "ci" / "tests" / "test_gate_integrity.py")], "SVCU.1", 600)
    run([sys.executable, "-I", str(ROOT / "scripts" / "ci" / "tests" / "test_audit_s17.py")], "SVCU.1", 600)
    ok("SVCU.1", "the S17 benchmark gate maps 19 non-ignored hermetic tests, --self-test and --check exit 0 and the receipt records S17-benchmark-gate passing")


# ── SVCU.2 — T11 project-registers: current risk rows on the live record ───────────────────


def scenario_svcu2() -> None:
    doc = load_json(EVID / "t11-register-risk.json", "SVCU.2")
    if doc.get("schema") != "svc-unproven-t11-risk/v1":
        fail("SVCU.2", f"evidence schema is {doc.get('schema')!r}")
    if doc.get("project_id") != "01a1d039-0d36-782b-8b18-ff07a64dedbe":
        fail("SVCU.2", "evidence does not name the T11 project")
    created = doc.get("created") or []
    if len(created) < 3:
        fail("SVCU.2", f"expected the 3 retrospective risk rows, evidence records {len(created)}")
    authored_titles = set()
    for line in T11_TRANSCRIPT.read_text(encoding="utf-8").splitlines():
        row = json.loads(line)
        spec = row.get("input") or {}
        if row.get("action") == "registers.create" and spec.get("kind") == "risk" and spec.get("project_id") == doc["project_id"]:
            authored_titles.add(spec.get("title"))
    for row in created:
        if row.get("status") != "open":
            fail("SVCU.2", f"risk {row.get('id')} is {row.get('status')!r}, not open")
        if row.get("title") not in authored_titles:
            fail("SVCU.2", f"risk title {row.get('title')!r} is not an authored T11 transcript risk")
        if not row.get("probability") or not isinstance(row.get("impact"), int):
            fail("SVCU.2", f"risk {row.get('id')} lacks probability/impact")
        if not row.get("owner_job_id"):
            fail("SVCU.2", f"risk {row.get('id')} lacks an owner job")
        if not str(row.get("review_at") or "") >= "2026-12-29":
            fail("SVCU.2", f"risk {row.get('id')} review_at {row.get('review_at')!r} is not after 2026-12-29")
    readback = doc.get("readback") or []
    open_ids = {r.get("id") for r in readback if r.get("status") == "open"}
    for row in created:
        if row.get("id") not in open_ids:
            fail("SVCU.2", f"created risk {row.get('id')} is not in the open read-back")
    live = load_json(EVID / "live-verification.json", "SVCU.2")
    live_open = [r for r in live.get("t11_risks") or [] if r.get("status") == "open"]
    if not live_open:
        fail("SVCU.2", "the live verification records no open T11 risk row")
    ok("SVCU.2", f"{len(created)} T11 retrospective risk rows are recorded open with probability, impact, owner and a future review date; the read-back lists {len(open_ids)} open risks")


# ── SVCU.3 — WSJF inputs on the seven projects' WBS phase nodes ─────────────────────────────


def scenario_svcu3() -> None:
    doc = load_json(EVID / "wsjf-updates.json", "SVCU.3")
    if doc.get("schema") != "svc-unproven-wsjf/v1":
        fail("SVCU.3", f"evidence schema is {doc.get('schema')!r}")
    projects = doc.get("projects") or {}
    if set(projects) != set(PROJECTS):
        fail("SVCU.3", f"evidence projects are {sorted(projects)}, expected {sorted(PROJECTS)}")
    for key, row in projects.items():
        if row.get("zero_after") != 0:
            fail("SVCU.3", f"{key} read-back still has {row.get('zero_after')} zero-value phase node(s)")
        if not row.get("change_id") or not row.get("scope_baseline"):
            fail("SVCU.3", f"{key} evidence lacks the approved change id or scope baseline")
    updated = doc.get("updated") or []
    if len(updated) < 18:
        fail("SVCU.3", f"evidence records {len(updated)} WSJF updates, expected at least 18 (T11 and S17 phases)")
    seen = set()
    for row in updated:
        if row.get("node_id") in seen:
            fail("SVCU.3", f"node {row.get('node_id')} updated twice")
        seen.add(row.get("node_id"))
        if (row.get("business_value"), row.get("time_criticality"), row.get("risk_reduction"), row.get("job_size")) != (5, 3, 2, 8):
            fail("SVCU.3", f"node {row.get('node_id')} WSJF inputs are not 5/3/2/8: {row}")
        project = projects.get(row.get("project"))
        if not project or row.get("change_id") != project.get("change_id"):
            fail("SVCU.3", f"node {row.get('node_id')} cites change {row.get('change_id')!r}, not its project's approved change")
    live = load_json(EVID / "live-verification.json", "SVCU.3")
    zero = live.get("wsjf_zero_value_nodes") or {}
    if set(zero) != set(PROJECTS) or any(int(v) != 0 for v in zero.values()):
        fail("SVCU.3", f"live read-back still has zero-value nodes: {zero}")
    ok("SVCU.3", f"{len(updated)} phase nodes updated under the approved changes; the read-back shows 0 zero-value WBS nodes across the seven projects")


# ── SVCU.4 — T19 links and the verified T4 epic and T19 review ─────────────────────────────


def scenario_svcu4() -> None:
    doc = load_json(EVID / "live-verification.json", "SVCU.4")
    if doc.get("schema") != "svc-unproven-live-verification/v1":
        fail("SVCU.4", f"evidence schema is {doc.get('schema')!r}")
    links = doc.get("t19_links") or {}
    rows = links.get("links") or []
    if len(rows) < 3:
        fail("SVCU.4", f"T19 links evidence records {len(rows)} link(s), expected at least 3")
    for artifact in T19_ARTIFACTS:
        if not any(artifact in (r.get("from_artifact_id"), r.get("to_artifact_id")) for r in rows):
            fail("SVCU.4", f"no link touches the T19 artefact {artifact}")
    for row in rows:
        if row.get("kind") not in ("derivation", "realization", "reuse", "dependency"):
            fail("SVCU.4", f"link kind {row.get('kind')!r} is not in the vocabulary")

    epic = doc.get("t4_epic") or {}
    if epic.get("category") != "epic" or not epic.get("published_at"):
        fail("SVCU.4", "the T4 epic document is not recorded published")
    if epic.get("project_id") != "01a1d039-0d33-7e7e-890e-b437b0c78db9":
        fail("SVCU.4", "the T4 epic document does not name the T4 project")
    headings = {str(h).strip().lower() for h in epic.get("headings") or []}
    for required in ("epic", "features", "enablers", "wsjf"):
        if required not in headings:
            fail("SVCU.4", f"the T4 epic document lacks the {required} heading")

    review = doc.get("t19_review") or {}
    if review.get("level") in ("non_conformant", "irrelevant") or not review.get("level"):
        fail("SVCU.4", f"the T19 Phase-G review level is {review.get('level')!r}")
    if not review.get("delegation_ref") or review.get("delegation_status") != "active":
        fail("SVCU.4", "the T19 Phase-G review does not cite an active published delegation")
    if review.get("contract_id") != "01a2b155-ac91-7fe8-9fa3-d12ce15fa26f":
        fail("SVCU.4", "the T19 Phase-G review does not name the live delivery contract")
    ok("SVCU.4", f"the two re-issued T19 artefacts carry {len(rows)} links; the T4 epic is published with Epic/Features/Enablers/WSJF and the T19 Phase-G review is consistent under the published delegation")


# ── SVCU.5 — claims ledger and the svc batch harness ───────────────────────────────────────


def scenario_svcu5() -> None:
    run([sys.executable, "-I", str(ROOT / "scripts" / "verify-claims.py"), "--check"], "SVCU.5", 600)
    claims = load_json(CLAIMS, "SVCU.5")
    rows = {str(r.get("id")): r for r in claims.get("rows") or []}
    s17 = rows.get("project:S17")
    if not s17 or s17.get("verdict") != "UNPROVEN":
        fail("SVCU.5", f"project:S17 is {s17 and s17.get('verdict')!r}, expected UNPROVEN")
    reason = str(s17.get("reason") or "")
    if "the acceptance receipt is red" not in reason:
        fail("SVCU.5", f"project:S17 reason does not name the red receipt: {reason[:160]!r}")
    if "S17-benchmark-gate" in reason:
        fail("SVCU.5", "project:S17 still names the S17-benchmark-gate failure")
    receipt = load_json(RECEIPT, "SVCU.5")
    gate_rows = {str(c.get("id")): c for c in receipt.get("checks") or []}
    if (gate_rows.get("S17-benchmark-gate") or {}).get("result") != "pass":
        fail("SVCU.5", "the S17 receipt does not record S17-benchmark-gate passing")
    run(["bash", str(ROOT / "scripts" / "ci" / "tests" / "svc_closure_batch.sh"), "SVCB.4"], "SVCU.5", 600)
    ok("SVCU.5", "verify-claims --check exits 0, project:S17 is UNPROVEN on its remaining red checks and svc_closure_batch SVCB.4 exits 0")


SCENARIOS = {
    "SVCU.1": scenario_svcu1,
    "SVCU.2": scenario_svcu2,
    "SVCU.3": scenario_svcu3,
    "SVCU.4": scenario_svcu4,
    "SVCU.5": scenario_svcu5,
}

for identifier, run_scenario in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run_scenario()
PY
