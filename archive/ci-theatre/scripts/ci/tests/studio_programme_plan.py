#!/usr/bin/env python3
"""Fixtures for conveyor#4170 — the studio A3 programme plan view.

Scenarios, literal @verify ids:
  STUDIOPLAN.1  a work package is Ready only when it has no unaccepted needs prerequisite; the
                summary counts and the retired tranches 14-17 follow the plan
  STUDIOPLAN.2  the generator is deterministic, --check agrees with its own output and refuses a
                stale file, and build-design-pack.sh runs it
  STUDIOPLAN.3  the studio loads programme-plan.js before v2.js and renders the A3 plan panel
                (Ready list, tranches 0-13 + retired 14-17, decisions, board link, honest
                absent note)
  STUDIOPLAN.4  the harnesses and STUDIO-SPEC assert the programme-plan fields and the harness
                is wired into design-pack.sh
"""

from __future__ import annotations

import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GENERATOR = ROOT / "scripts" / "build-programme-plan.py"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
OUT = ROOT / "docs" / "design" / "programme-plan.js"
V2 = ROOT / "docs" / "design" / "v2.js"
STUDIO = ROOT / "docs" / "design" / "studio.html"
SPEC = ROOT / "docs" / "design" / "STUDIO-SPEC.md"


def check(condition, message: str) -> None:
    if not condition:
        raise AssertionError(message)


def read_js_json(path: Path) -> dict:
    raw = path.read_text(encoding="utf-8")
    return json.loads(raw[raw.index("{") : raw.rindex("}") + 1])


def fixture_plan() -> dict:
    return {
        "schema": "conveyor-remediation-plan/v1",
        "measured_at": "2026-12-26",
        "tranches": [
            {"number": 0, "name": "Foundations", "state": "planned", "depends_on_tranches": []},
            {"number": 1, "name": "Portfolio", "state": "planned", "depends_on_tranches": [0]},
        ],
        "projects": [
            {
                "id": "proj-a",
                "key": "P-A",
                "name": "P-A — Alpha",
                "tranche": 0,
                "capability": "C-01",
                "capability_name": "Test",
                "disposition": "re-baselined",
                "status": "open",
            },
            {
                "id": "proj-b",
                "key": "P-B",
                "name": "P-B — Beta",
                "tranche": 1,
                "capability": "C-02",
                "capability_name": "Test two",
                "disposition": "re-baselined",
                "status": "open",
            },
        ],
        "wbs_nodes": [
            {"id": "ph-a", "kind": "phase", "project_id": "proj-a", "project_key": "P-A", "position": 0},
            {"id": "ph-b", "kind": "phase", "project_id": "proj-b", "project_key": "P-B", "position": 0},
            {"id": "dl-a", "kind": "deliverable", "project_id": "proj-a", "project_key": "P-A", "position": 0},
            {
                "id": "00000000-0000-5000-8000-000000000000",
                "kind": "work_package",
                "project_id": "proj-a",
                "project_key": "P-A",
                "parent_id": "ph-a",
                "position": 0,
                "status": "accepted",
                "title": "P-A — accepted prerequisite",
            },
            {
                "id": "aaaaaaaa-aaaa-5aaa-8aaa-aaaaaaaaaaaa",
                "kind": "work_package",
                "project_id": "proj-a",
                "project_key": "P-A",
                "parent_id": "ph-a",
                "position": 1,
                "status": "open",
                "title": "P-A — alpha",
            },
            {
                "id": "bbbbbbbb-bbbb-5bbb-8bbb-bbbbbbbbbbbb",
                "kind": "work_package",
                "project_id": "proj-a",
                "project_key": "P-A",
                "parent_id": "ph-a",
                "position": 2,
                "status": "open",
                "title": "P-A — beta",
            },
            {
                "id": "cccccccc-cccc-5ccc-8ccc-cccccccccccc",
                "kind": "work_package",
                "project_id": "proj-b",
                "project_key": "P-B",
                "parent_id": "ph-b",
                "position": 0,
                "status": "open",
                "title": "P-B — gamma",
            },
        ],
        "wbs_dependencies": [
            # beta needs the accepted prerequisite -> Ready
            {"from": "bbbbbbbb-bbbb-5bbb-8bbb-bbbbbbbbbbbb", "to": "00000000-0000-5000-8000-000000000000", "kind": "needs"},
            # gamma needs alpha (open) -> Blocked
            {"from": "cccccccc-cccc-5ccc-8ccc-cccccccccccc", "to": "aaaaaaaa-aaaa-5aaa-8aaa-aaaaaaaaaaaa", "kind": "needs"},
            # an informs edge is not a needs prerequisite and must not block
            {"from": "aaaaaaaa-aaaa-5aaa-8aaa-aaaaaaaaaaaa", "to": "00000000-0000-5000-8000-000000000000", "kind": "informs"},
        ],
        "owner_decisions": [
            {
                "id": "OD-01",
                "topic": "GEMBA-WALK",
                "question": "whether the Gemba Walk stays in scope",
                "status": "decided",
                "answer": "Keep GEMBA-WALK in scope, tranche 0",
                "decided_at": "2026-12-27",
                "source": "register",
                "blocks": {"summary": "blocks GEMBA-WALK", "projects": ["GEMBA-WALK"], "tranches": [0]},
            },
            {
                "id": "OD-02",
                "topic": "M6",
                "question": "whether M6 stays paused",
                "status": "pending-owner",
                "answer": None,
                "decided_at": None,
                "source": "register",
                "blocks": {"summary": "blocks M6", "projects": ["M6"], "tranches": [3]},
            },
        ],
    }


def run_generator(plan: Path, out: Path, *extra: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, "-I", str(GENERATOR), "--plan", str(plan), "--out", str(out), *extra],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )


def case_plan_1() -> str:
    with tempfile.TemporaryDirectory() as tmp:
        plan_path = Path(tmp) / "plan.json"
        out_path = Path(tmp) / "programme-plan.js"
        plan_path.write_text(json.dumps(fixture_plan()), encoding="utf-8")
        result = run_generator(plan_path, out_path)
        check(result.returncode == 0, f"generator failed: {result.stdout} {result.stderr}")
        data = read_js_json(out_path)
        check(data["schema"] == "programme-plan/v1", "schema is programme-plan/v1")
        states = {wp["wp8"]: wp["state"] for wp in data["work_packages"]}
        check(states["00000000"] == "Accepted", f"accepted node is Accepted: {states}")
        check(states["aaaaaaaa"] == "Ready", f"no needs edge is Ready: {states}")
        check(states["bbbbbbbb"] == "Ready", f"accepted prerequisite is Ready: {states}")
        check(states["cccccccc"] == "Blocked", f"open prerequisite is Blocked: {states}")
        gamma = next(wp for wp in data["work_packages"] if wp["wp8"] == "cccccccc")
        check(gamma["blocked_by"] == ["aaaaaaaa-aaaa-5aaa-8aaa-aaaaaaaaaaaa"], f"blocked_by names alpha: {gamma['blocked_by']}")
        summary = data["summary"]
        check(summary["work_packages"] == 4, f"4 work packages: {summary}")
        check(summary["ready"] == 2 and summary["blocked"] == 1, f"2 Ready / 1 Blocked: {summary}")
        check(summary["needs_edges"] == 2, f"only kind=needs edges counted: {summary}")
        check(summary["owner_decisions"] == 2 and summary["owner_decisions_decided"] == 1, f"decision counts: {summary}")
        check(summary["tranches"] == 2 and summary["retired_tranches"] == 4, f"tranche counts: {summary}")
        numbers = [t["number"] for t in data["tranches"]]
        check(numbers == [0, 1, 14, 15, 16, 17], f"tranches 0,1 + retired 14-17: {numbers}")
        check(all(t["state"] == "retired" and t["retired"] for t in data["tranches"][2:]), "retired tranches marked retired")
        alpha = next(wp for wp in data["work_packages"] if wp["wp8"] == "aaaaaaaa")
        check(
            alpha["anchor_title"] == "T0 - Foundations - P-A - Alpha - WP1 - alpha - aaaaaaaa",
            f"anchor title follows the readable convention: {alpha['anchor_title']}",
        )
        check(alpha["anchor_label"] == "wp:aaaaaaaa-aaaa-5aaa-8aaa-aaaaaaaaaaaa", "anchor label names wp:<uuid>")
        check(
            alpha["anchor_url"].endswith("label%3A%22wp%3Aaaaaaaaa-aaaa-5aaa-8aaa-aaaaaaaaaaaa%22"),
            f"anchor url searches the wp label: {alpha['anchor_url']}",
        )
        check(data["board"]["url"] == "https://github.com/orgs/nonagenticai/projects/2", "board url")
        check(
            data["source"]["sha256"] == hashlib.sha256(plan_path.read_bytes()).hexdigest(),
            "source sha256 binds the plan bytes",
        )
        check(
            data["owner_decisions"][0]["status"] == "decided"
            and data["owner_decisions"][0]["answer"] == "Keep GEMBA-WALK in scope, tranche 0",
            "owner decision answer is carried",
        )
    return "fixture: accepted/ready/blocked states, needs-only edge count, retired tranches, anchor title and decisions"


def case_plan_2() -> str:
    check(PLAN.is_file(), f"live plan exists: {PLAN}")
    with tempfile.TemporaryDirectory() as tmp:
        first = Path(tmp) / "a.js"
        second = Path(tmp) / "b.js"
        check(run_generator(PLAN, first).returncode == 0, "generator run 1")
        check(run_generator(PLAN, second).returncode == 0, "generator run 2")
        check(first.read_bytes() == second.read_bytes(), "two runs are byte-identical")
        check(run_generator(PLAN, first, "--check").returncode == 0, "--check accepts its own output")
        first.write_text(first.read_text(encoding="utf-8").replace('"ready"', '"ready-stale"', 1), encoding="utf-8")
        stale = run_generator(PLAN, first, "--check")
        check(stale.returncode == 1, f"--check refuses a stale file (exit {stale.returncode})")
        check("stale" in stale.stderr.lower(), f"--check names the drift: {stale.stderr}")
    build = (ROOT / "scripts" / "ci" / "build-design-pack.sh").read_text(encoding="utf-8")
    check("scripts/build-programme-plan.py" in build, "build-design-pack.sh runs the generator")

    check(OUT.is_file(), f"committed projection exists: {OUT}")
    data = read_js_json(OUT)
    check(data["schema"] == "programme-plan/v1", "committed schema")
    s = data["summary"]
    check(s["projects"] == len(data["projects"]), "summary.projects equals the project list")
    check(s["work_packages"] == len(data["work_packages"]), "summary.work_packages equals the work-package list")
    check(s["ready"] == sum(1 for w in data["work_packages"] if w["state"] == "Ready"), "summary.ready equals the list")
    check(s["blocked"] == sum(1 for w in data["work_packages"] if w["state"] == "Blocked"), "summary.blocked equals the list")
    check(s["needs_edges"] == sum(w["needs_count"] for w in data["work_packages"]), "summary.needs_edges equals the needs lists")
    check(s["owner_decisions"] == len(data["owner_decisions"]), "summary.owner_decisions equals the list")
    check(len(data["tranches"]) == s["tranches"] + s["retired_tranches"], "tranche rows equal planned + retired")
    check(
        [t["number"] for t in data["tranches"] if t["retired"]] == [14, 15, 16, 17],
        "committed projection carries retired tranches 14-17",
    )
    for wp in data["work_packages"]:
        check(
            (wp["state"] == "Blocked") == bool(wp["blocked_by"])
            or wp["state"] in ("Accepted", "Cancelled"),
            f"state matches blocked_by for {wp['wp8']}",
        )
        check(wp["anchor_title"].endswith(wp["wp8"]), f"anchor title ends in wp8 for {wp['wp8']}")
        check(wp["anchor_label"] == f"wp:{wp['id']}", f"anchor label is wp:<uuid> for {wp['wp8']}")
    return "deterministic, --check refuses drift, build-design-pack wired, committed projection self-consistent"


def case_plan_3() -> str:
    studio = STUDIO.read_text(encoding="utf-8")
    check('src="programme-plan.js"' in studio, "studio.html loads programme-plan.js")
    check(
        studio.index('src="programme-plan.js"') < studio.index('src="v2.js"'),
        "programme-plan.js loads before v2.js",
    )
    v2 = V2.read_text(encoding="utf-8")
    for token in (
        "function programmePlanPanel()",
        'data-pf="programme-plan"',
        'data-plan-schema="programme-plan/v1"',
        "data-plan-tranche",
        "data-plan-ready-wp",
        "data-plan-wp",
        "data-plan-decision",
        "data-plan-board",
        "window.CONVEYOR_PROGRAMME_PLAN",
        "No A3 plan projection is loaded",
        "A3 remediation plan — work packages, Ready and Blocked",
    ):
        check(token in v2, f"v2.js carries {token!r}")
    check(v2.count("programmePlanPanel()") >= 3, "programmePlanPanel is defined and composed in both programme views")
    data = read_js_json(OUT)
    for key in ("projects", "tranches", "retired_tranches", "work_packages", "ready", "blocked", "needs_edges", "owner_decisions"):
        check(key in data["summary"], f"summary carries {key}")
    check(all(t.get("number") is not None and "state" in t and "retired" in t for t in data["tranches"]), "tranche fields")
    check(
        all(
            all(k in wp for k in ("id", "wp8", "project", "tranche", "index", "title", "anchor_title", "anchor_label", "anchor_url", "state", "needs_count", "blocked_by"))
            for wp in data["work_packages"]
        ),
        "work-package fields the panel reads",
    )
    check(
        all(all(k in d for k in ("id", "topic", "question", "status", "answer")) for d in data["owner_decisions"]),
        "owner-decision fields the panel reads",
    )
    portfolio = (ROOT / "docs" / "design" / "scripts" / "check-v2-portfolio.cjs").read_text(encoding="utf-8")
    for token in ("PORTFOLIO.PLAN.1", "PORTFOLIO.PLAN.2", "PORTFOLIO.PLAN.3", "PORTFOLIO.PLAN.4", "PORTFOLIO.PLAN.5", 'data-pf="programme-plan"'):
        check(token in portfolio, f"check-v2-portfolio.cjs asserts {token}")
    progress = (ROOT / "docs" / "design" / "scripts" / "check-v2-progress.cjs").read_text(encoding="utf-8")
    check("programme-plan" in progress and "CONVEYOR_PROGRAMME_PLAN" in progress, "check-v2-progress.cjs asserts the plan panel")
    check_studio = (ROOT / "docs" / "design" / "scripts" / "check-studio.cjs").read_text(encoding="utf-8")
    check("STUDIOPLAN.3" in check_studio and "CONVEYOR_PROGRAMME_PLAN" in check_studio, "check-studio.cjs asserts the projection")
    return "studio loads the projection before v2.js; the panel, fields and browser assertions are present"


def case_plan_4() -> str:
    pack = (ROOT / "scripts" / "ci" / "design-pack.sh").read_text(encoding="utf-8")
    for scenario in ("STUDIOPLAN.1", "STUDIOPLAN.2", "STUDIOPLAN.3", "STUDIOPLAN.4"):
        check(
            f"bash scripts/ci/tests/studio_programme_plan.sh {scenario}" in pack,
            f"design-pack.sh runs {scenario}",
        )
    spec = SPEC.read_text(encoding="utf-8")
    for token in (
        "programme-plan.js",
        "build-programme-plan.py",
        "A3 remediation plan",
        "retired 14–17",
        "https://github.com/orgs/nonagenticai/projects/2",
    ):
        check(token in spec, f"STUDIO-SPEC.md documents {token!r}")
    for harness in ("check-studio.cjs", "check-v2-portfolio.cjs", "check-v2-progress.cjs"):
        path = ROOT / "docs" / "design" / "scripts" / harness
        check(path.is_file(), f"{harness} exists")
        syntax = subprocess.run(["node", "--check", str(path)], capture_output=True, text=True)
        check(syntax.returncode == 0, f"{harness} parses: {syntax.stderr}")
    return "harness wired into design-pack.sh, STUDIO-SPEC documents the plan view, browser harnesses parse"


CASES = {
    "STUDIOPLAN.1": case_plan_1,
    "STUDIOPLAN.2": case_plan_2,
    "STUDIOPLAN.3": case_plan_3,
    "STUDIOPLAN.4": case_plan_4,
}


def main() -> int:
    wanted = sys.argv[1] if len(sys.argv) > 1 else "all"
    ids = list(CASES) if wanted == "all" else [wanted]
    failed = False
    for scenario_id in ids:
        try:
            detail = CASES[scenario_id]()
            print(f"ok: {scenario_id} {detail}")
        except Exception as exc:  # noqa: BLE001 - harness reports the failure as FAIL
            failed = True
            print(f"FAIL: {scenario_id} {exc}", file=sys.stderr)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
