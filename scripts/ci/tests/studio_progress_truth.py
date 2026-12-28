#!/usr/bin/env python3
"""Fixtures for conveyor#3735 — the studio / programme-progress completion truth.

Vertical slices, literal @verify ids:
  STUDIO.COMPLETE.1  evidence-based completion (verified scenario runs, accepted WPs with
                     verified DoD, green receipts at the snapshot sha; no-evidence not-done)
  STUDIO.COMPLETE.2  agreement with the 2026-12-25 audit classes (0 of 54 WPs proven on the
                     live payload, no green receipt binds the accepted baseline sha after the
                     2026-12-26 reset, 5 of 83 done on the installed accepted-baseline snapshot
                     (T1, T2, T3, T10, T15), 1 of 83 on the faithful receipt fixture) on /tmp
                     when present, else fixtures
  STUDIO.PROVENANCE.1  outputs-with-a-source-commit reads provenance.commit (positive/negative)
  STUDIO.TIMELINE.1  tranche timeline shows declared states, never all in-progress
  STUDIO.CLOSURE.1   latest closure review wins; superseded reviews do not count
"""

from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
# The /tmp audit payload is optional. `AUDIT=/nonexistent` (or STUDIO_PROGRESS_AUDIT_DIR)
# exercises the clean-checkout path where the tracked fixtures alone must carry every scenario.
AUDIT = Path(
    os.environ.get("AUDIT")
    or os.environ.get("STUDIO_PROGRESS_AUDIT_DIR")
    or "/tmp/programme-status-2026-12-25"
)


def load_build_progress():
    path = ROOT / "scripts" / "build-programme-progress.py"
    spec = importlib.util.spec_from_file_location("build_programme_progress", path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def fail(message: str) -> None:
    raise AssertionError(message)


def check(condition, message: str) -> None:
    if not condition:
        fail(message)


def read_js_json(path: Path) -> dict:
    raw = path.read_text(encoding="utf-8")
    return json.loads(raw[raw.find("{"): raw.rfind("}") + 1])


def fixture_positive():
    projects = [
        {"id": "proj-p1", "key": "P1"},
        {"id": "proj-p2", "key": "P2"},
    ]
    msp = {
        "wbs_nodes": [
            {
                "id": "wp-1",
                "kind": "work_package",
                "status": "accepted",
                "project_id": "proj-p1",
                "card_id": "card-1",
            }
        ]
    }
    work = {
        "boards": [{"id": "board-1", "project_id": "proj-p1"}],
        "cards": [
            {
                "id": "card-1",
                "board_id": "board-1",
                "spec": {
                    "version": 2,
                    "scenarios": [
                        {"key": "first-scenario", "verify": "P1.1"},
                        {"key": "second-scenario", "verify": "P1.2"},
                    ],
                    "dod": [
                        {"scenario": "first-scenario", "verified": True},
                        {"scenario": "second-scenario", "verified": False},
                    ],
                },
            }
        ],
        "runs": [
            {
                "id": "run-1",
                "card_id": "card-1",
                "status": "succeeded",
                "scenario_keys": ["P1.2"],
                "work_package_spec_version": 2,
            },
            {
                "id": "run-stale",
                "card_id": "card-1",
                "status": "succeeded",
                "scenario_keys": ["first-scenario"],
                "work_package_spec_version": 1,
            },
            {
                "id": "run-failed",
                "card_id": "card-1",
                "status": "failed",
                "scenario_keys": ["first-scenario"],
                "work_package_spec_version": 2,
            },
            {
                # Legacy run with no spec pin: must never verify a scenario.
                "id": "run-legacy",
                "card_id": "card-1",
                "status": "succeeded",
                "scenario_keys": ["first-scenario", "P1.2"],
            },
        ],
    }
    outputs = [{"id": "o1", "category": "closure-review", "project_key": "P1"}]
    receipts = {
        "P1": {
            "project": "P1",
            "verdict": "green",
            "green": True,
            "failures": 0,
            "snapshot_sha": "sha-live",
            "generated_at": "2026-12-25T00:00:00Z",
            "path": "P1.json",
        }
    }
    return projects, msp, work, outputs, receipts


NODE_COUNTS = r"""
const fs = require("fs");
const path = require("path");
global.window = {};
require(path.resolve(process.argv[1]));
const D = global.window.CONVEYOR_DELIVERY;
if (!D || typeof D.evidenceCompletion !== "function" || typeof D.programmeTruth !== "function") {
  console.error("FAIL: delivery.js truth helpers missing");
  process.exit(1);
}
const payload = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const evidence = D.evidenceCompletion(payload.work, payload.msp.wbs_nodes);
const truth = D.programmeTruth(
  payload.projects,
  payload.msp,
  payload.work,
  payload.ledger || null,
  payload.snapshot_sha,
);
console.log(JSON.stringify({ evidence, truth: truth.summary }));
"""


def run_node_counts(payload: dict) -> dict:
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False, encoding="utf-8") as handle:
        json.dump(payload, handle)
        path = handle.name
    try:
        result = subprocess.run(
            ["node", "-e", NODE_COUNTS, str(ROOT / "docs" / "design" / "delivery.js"), path],
            capture_output=True,
            text=True,
            cwd=ROOT,
        )
    finally:
        Path(path).unlink(missing_ok=True)
    check(
        result.returncode == 0,
        f"JS counts fixture failed: {result.stdout.strip()} {result.stderr.strip()}",
    )
    try:
        return json.loads(result.stdout.strip())
    except ValueError as exc:
        fail(f"JS counts fixture returned non-JSON: {result.stdout!r} ({exc})")


def baseline_receipt_fixture():
    keys = ["T13", "T14", "T15", "T16", "T6", "T7"]
    projects = [{"id": f"p-{key}", "key": key} for key in keys]
    projects += [{"id": f"p-x{i:02d}", "key": f"X{i:02d}"} for i in range(77)]
    boards = []
    cards = []
    runs = []
    nodes = []
    for key in keys:
        nodes.append(
            {
                "id": f"d-{key}",
                "kind": "deliverable",
                "status": "accepted",
                "project_id": f"p-{key}",
                "evidence": (
                    [{"kind": "document", "path": f"/tmp/u5a/evidence/{key}.md"}]
                    if key in ("T16", "T7")
                    else [f"docs/evidence/rework/{key}.json"]
                ),
            }
        )
    # T13 has an open deliverable; T14 has open cards and runs; T6 has an open card; T7 has an
    # open card plus /tmp evidence; T16 has /tmp evidence. Only T15 is fully evidenced.
    nodes.append(
        {
            "id": "d-T13-open",
            "kind": "deliverable",
            "status": "open",
            "project_id": "p-T13",
            "evidence": [],
        }
    )
    for key in ("T14", "T6", "T7"):
        boards.append({"id": f"b-{key}", "project_id": f"p-{key}"})
        cards.append(
            {"id": f"c-{key}", "board_id": f"b-{key}", "list_id": "l-active"}
        )
    runs.append(
        {"id": "r-T14", "project_id": "p-T14", "status": "running"}
    )
    work = {
        "boards": boards,
        "lists": [{"id": "l-active", "kind": "active"}],
        "cards": cards,
        "runs": runs,
    }
    receipts = {
        key: {
            "project": key,
            "verdict": "green",
            "green": True,
            "failures": 0,
            "snapshot_sha": "sha-baseline",
            "generated_at": "2026-12-24T15:24:35Z",
            "path": f"{key}.json",
        }
        for key in keys
    }
    return projects, {"wbs_nodes": nodes}, work, receipts


def case_complete_1(mod) -> str:
    projects, msp, work, outputs, receipts = fixture_positive()
    done = mod.compute_completion(
        projects, msp, work, outputs, receipts, "sha-live", "sha-baseline"
    )
    check(done["work_packages_total"] == 1, "one work package declared")
    check(done["work_packages_proven"] == 1, f"accepted WP with verified DoD proven: {done}")
    check(
        done["accepted_work_packages_dod_verified"] == 0,
        "a WP verified by a run whose DoD row is false is not counted as DoD-verified",
    )
    check(
        done["verified_scenario_runs"] == 1,
        f"only the pinned succeeded run counts (legacy unpinned/failed/stale ignored): {done}",
    )
    check(done["scenarios_verified"] == 2, "DoD row + pinned run verify both scenarios")
    check(done["green_receipts_at_snapshot"] == 1, "green receipt at snapshot sha counted")
    p1 = done["projects"]["P1"]
    check(p1["done"] is True, f"positive project reads done: {p1}")
    check(p1["evidence_count"] == 3, f"positive evidence count is real: {p1}")
    p2 = done["projects"]["P2"]
    check(p2["done"] is False and p2["evidence_count"] == 0, "no-evidence project reads not-done")
    # Negative fixture: a receipt at a different sha is stale, no run/DoD evidence verifies, and
    # a legacy run without the spec-version pin never verifies.
    negative = mod.compute_completion(
        [{"id": "proj-p2", "key": "P2"}],
        {
            "wbs_nodes": [
                {
                    "id": "wp-2",
                    "kind": "work_package",
                    "status": "accepted",
                    "project_id": "proj-p2",
                    "card_id": "card-2",
                }
            ]
        },
        {
            "boards": [{"id": "b2", "project_id": "proj-p2"}],
            "cards": [
                {
                    "id": "card-2",
                    "board_id": "b2",
                    "spec": {
                        "version": 1,
                        "scenarios": [{"key": "no-evidence", "verify": "P2.1"}],
                        "dod": [{"scenario": "no-evidence", "verified": False}],
                    },
                }
            ],
            "runs": [
                {
                    "id": "legacy-unpinned",
                    "card_id": "card-2",
                    "status": "succeeded",
                    "scenario_keys": ["P2.1"],
                }
            ],
        },
        [],
        {
            "P2": {
                "project": "P2",
                "verdict": "green",
                "green": True,
                "failures": 0,
                "snapshot_sha": "sha-old",
                "generated_at": "",
                "path": "P2.json",
            }
        },
        "sha-live",
        "sha-baseline",
    )
    check(negative["work_packages_proven"] == 0, "unverified DoD is not proven")
    check(negative["verified_scenario_runs"] == 0, "legacy run without spec pin never verifies")
    check(negative["green_receipts_at_snapshot"] == 0, "stale receipt is not green at sha")
    check(negative["projects"]["P2"]["done"] is False, "negative fixture reads not-done")
    check(negative["projects"]["P2"]["evidence_count"] == 0, "negative fixture has zero evidence")
    # A receipt-only project (no WP, no accepted node) must never read done.
    receipt_only = mod.compute_completion(
        [{"id": "proj-p3", "key": "P3"}],
        {"wbs_nodes": []},
        {"boards": [], "cards": [], "runs": [], "lists": []},
        [],
        {
            "P3": {
                "project": "P3",
                "verdict": "green",
                "green": True,
                "failures": 0,
                "snapshot_sha": "sha-live",
                "generated_at": "",
                "path": "P3.json",
            }
        },
        "sha-live",
        "sha-baseline",
    )
    check(
        receipt_only["projects"]["P3"]["done"] is False,
        "receipt-only project is never done (no work package rule needs accepted in-tree evidence)",
    )
    check(receipt_only["projects_done"] == 0, "receipt-only completes 0 projects")
    # Explicit no-WP rule: an accepted in-tree deliverable with non-empty evidence and no open
    # WBS/card/run is done; empty or missing evidence, external (/tmp) evidence or an open
    # card/run blocks it.
    no_wp_work = {
        "boards": [
            {"id": "b4", "project_id": "proj-p4"},
            {"id": "b5", "project_id": "proj-p5"},
            {"id": "b6", "project_id": "proj-p6"},
        ],
        "lists": [{"id": "l-active", "kind": "active"}],
        "cards": [
            {"id": "c6", "board_id": "b6", "list_id": "l-active"}
        ],
        "runs": [],
    }
    no_wp_receipts = {
        key: {
            "project": key,
            "verdict": "green",
            "green": True,
            "failures": 0,
            "snapshot_sha": "sha-live",
            "generated_at": "",
            "path": f"{key}.json",
        }
        for key in ("P4", "P5", "P6", "P7", "P8")
    }
    no_wp = mod.compute_completion(
        [
            {"id": "proj-p4", "key": "P4"},
            {"id": "proj-p5", "key": "P5"},
            {"id": "proj-p6", "key": "P6"},
            {"id": "proj-p7", "key": "P7"},
            {"id": "proj-p8", "key": "P8"},
        ],
        {
            "wbs_nodes": [
                {
                    "id": "d4",
                    "kind": "deliverable",
                    "status": "accepted",
                    "project_id": "proj-p4",
                    "evidence": ["docs/evidence/rework/P4.json"],
                },
                {
                    "id": "d5",
                    "kind": "deliverable",
                    "status": "accepted",
                    "project_id": "proj-p5",
                    "evidence": [{"kind": "document", "path": "/tmp/p5/evidence.md"}],
                },
                {
                    "id": "d6",
                    "kind": "deliverable",
                    "status": "accepted",
                    "project_id": "proj-p6",
                    "evidence": ["docs/evidence/rework/P6.json"],
                },
                {
                    "id": "d7",
                    "kind": "deliverable",
                    "status": "accepted",
                    "project_id": "proj-p7",
                    "evidence": [],
                },
                {
                    "id": "d8",
                    "kind": "deliverable",
                    "status": "accepted",
                    "project_id": "proj-p8",
                },
            ]
        },
        no_wp_work,
        [],
        no_wp_receipts,
        "sha-live",
        "sha-baseline",
    )
    check(no_wp["projects"]["P4"]["done"] is True, "accepted in-tree no-WP project is done")
    check(no_wp["projects"]["P5"]["done"] is False, "/tmp evidence blocks a no-WP project")
    check(no_wp["projects"]["P6"]["done"] is False, "an open card blocks a no-WP project")
    check(
        no_wp["projects"]["P7"]["done"] is False,
        "empty deliverable evidence blocks a no-WP project",
    )
    check(
        no_wp["projects"]["P8"]["done"] is False,
        "missing deliverable evidence blocks a no-WP project",
    )
    check(no_wp["projects_done"] == 1 and no_wp["projects_done_keys"] == ["P4"],
          f"only P4 is done (empty/missing/external evidence excluded): {no_wp['projects_done_keys']}")
    js = run_node_counts(
        {
            "projects": projects + [{"id": "proj-p3", "key": "P3"}],
            "msp": msp,
            "work": work,
            "snapshot_sha": "sha-live",
        }
    )
    check(
        js["evidence"]["verified_scenario_runs"] == done["verified_scenario_runs"]
        and js["truth"]["verifiedScenarioRuns"] == done["verified_scenario_runs"],
        f"JS and Python agree on verified scenario runs: {js} vs {done['verified_scenario_runs']}",
    )
    check(
        js["evidence"]["scenarios_total"] == done["scenarios_total"]
        and js["evidence"]["scenarios_verified"] == done["scenarios_verified"]
        and js["evidence"]["work_packages_proven"] == done["work_packages_proven"],
        f"JS and Python agree on scenario/WP counts: {js} vs {done}",
    )
    return (
        "completion: 1 of 1 WP proven, 1 verified pinned run, receipt at sha; "
        "no-evidence/stale/receipt-only/legacy-unpinned/external/empty/missing-evidence fixtures not-done; "
        "JS and Python counts agree"
    )


def live_payload_case(mod) -> str:
    snapshot = read_js_json(AUDIT / "live" / "snapshot.js")
    outputs = read_js_json(AUDIT / "live" / "outputs.js")["outputs"]
    ledger_path = AUDIT / "final-ledger.json"
    ledger = json.loads(ledger_path.read_text(encoding="utf-8"))
    receipts = mod.load_receipts(ROOT / "docs" / "evidence" / "rework")
    baseline_sha = "3d38a377cf71c0afb8c06846e83e67f083e7143f"
    completion = mod.compute_completion(
        snapshot["programme"]["projects"],
        snapshot["msp"],
        snapshot["work"],
        outputs,
        receipts,
        snapshot["git_sha"],
        baseline_sha,
    )
    check(
        completion["work_packages_total"] == 54,
        f"audit snapshot declares 54 WBS work packages: {completion['work_packages_total']}",
    )
    check(
        completion["work_packages_proven"] == 0,
        f"audit snapshot proves 0 of 54 work packages: {completion['work_packages_proven']}",
    )
    # After the 2026-12-26 programme record reset every tranche is planned and the receipts
    # re-run at the post-reset snapshot are honestly red: no green receipt binds the accepted
    # baseline sha any more (T15 included).
    check(
        completion["baseline_receipt_projects"] == [],
        "no green receipt binds the accepted baseline sha after the reset: "
        f"{completion['baseline_receipt_projects']}",
    )
    check(
        completion["projects_done"] == 0 and completion["projects_done_keys"] == [],
        f"live snapshot sha has no receipt-pinned done project: {completion['projects_done_keys']}",
    )
    lines = "\n".join(
        mod.completion_section_lines(
            completion,
            ledger,
            baseline_sha,
            snapshot["git_sha"],
            "2026-12-07T13:44:11.252110+00:00",
        )
    )
    check("**0 of 54**" in lines, "page states 0 of 54 work packages proven")
    check("**1 of 83 fully done**" in lines, "page states 1 of 83 fully done")
    check("(T15)" in lines, "page names T15 as the fully done project")
    check(
        completion["green_receipts_at_snapshot"] == 0
        and "Baseline record pin" in lines
        and "stale pin" in lines
        and baseline_sha in lines
        and snapshot["git_sha"] in lines
        and "green receipts at this snapshot sha: 0" in lines,
        f"page names the stale baseline pin against the snapshot and its 0 green receipts: {lines}",
    )
    check(
        mod.provenance_commit_count(outputs) == len(outputs) == 2225,
        "all 2225 outputs carry provenance.commit",
    )
    js = run_node_counts(
        {
            "projects": snapshot["programme"]["projects"],
            "msp": snapshot["msp"],
            "work": snapshot["work"],
            "snapshot_sha": snapshot["git_sha"],
        }
    )
    check(
        completion["verified_scenario_runs"] == 10,
        f"live snapshot has exactly 10 verified scenario runs: {completion['verified_scenario_runs']}",
    )
    check(
        js["evidence"]["work_packages_total"] == completion["work_packages_total"] == 54
        and js["evidence"]["work_packages_proven"] == completion["work_packages_proven"] == 0
        and js["evidence"]["scenarios_total"] == completion["scenarios_total"] == 18
        and js["evidence"]["scenarios_verified"] == completion["scenarios_verified"] == 2
        and js["evidence"]["verified_scenario_runs"] == completion["verified_scenario_runs"] == 10
        and js["truth"]["verifiedScenarioRuns"] == completion["verified_scenario_runs"] == 10,
        f"JS and Python agree on live counts: js={js} python={ {k: completion[k] for k in ('work_packages_total','work_packages_proven','scenarios_total','scenarios_verified','verified_scenario_runs')} }",
    )
    check(
        js["truth"]["workPackagesProven"] == 0
        and js["truth"]["workPackagesTotal"] == 54
        and js["truth"]["scenariosDodVerified"] == 0,  # audit ledger: 18 scenario DoD rows all false
        f"studio truth summary agrees on live counts: {js['truth']}",
    )
    return (
        "live 2026-12-25 payload: 0 of 54 work packages proven, no green receipt binds the "
        "accepted baseline sha after the reset (ledger 1 of 83 fully done), "
        "2225/2225 outputs carry provenance.commit, 10 verified scenario runs, JS=Python counts"
    )


def accepted_baseline_snapshot_case(mod) -> str:
    """Run the real accepted-baseline snapshot fixture from installed docs/design/data.

    Independent of /tmp: the design pack installs docs/design/data, so CI and a local checkout
    both exercise the real snapshot when it is present. When it is absent (or is a different
    snapshot), the skip is stated truthfully instead of claiming the check passed.
    """
    import os

    snapshot_dir = Path(
        os.environ.get("STUDIO_PROGRESS_SNAPSHOT_DIR") or (ROOT / "docs" / "design" / "data")
    )
    required = [
        snapshot_dir / "manifest.json",
        snapshot_dir / "programme.json",
        snapshot_dir / "msp.json",
        snapshot_dir / "work.json",
    ]
    if not all(path.is_file() for path in required):
        return (
            "accepted-baseline snapshot check SKIPPED (no installed docs/design/data snapshot "
            f"at {snapshot_dir})"
        )
    manifest = json.loads((snapshot_dir / "manifest.json").read_text(encoding="utf-8"))
    actual_sha = str(manifest.get("git_sha") or "")
    if not actual_sha.startswith("3d38a377cf"):
        return (
            "accepted-baseline snapshot check SKIPPED (installed snapshot is "
            f"{actual_sha[:12] or 'unknown'}, not accepted baseline 3d38a377cf)"
        )
    receipts = mod.load_receipts(ROOT / "docs" / "evidence" / "rework")
    base_programme = json.loads((snapshot_dir / "programme.json").read_text(encoding="utf-8"))
    base_msp = json.loads((snapshot_dir / "msp.json").read_text(encoding="utf-8"))
    base_work = json.loads((snapshot_dir / "work.json").read_text(encoding="utf-8"))
    base_completion = mod.compute_completion(
        base_programme.get("projects") or [],
        base_msp,
        base_work,
        [],
        receipts,
        actual_sha,
        actual_sha,
    )
    check(
        base_completion["projects_total"] == 83,
        f"accepted-baseline snapshot has 83 projects: {base_completion['projects_total']}",
    )
    check(
        base_completion["projects_done"] == 5
        and base_completion["projects_done_keys"] == ["T1", "T10", "T15", "T2", "T3"],
        f"accepted-baseline snapshot projects_done is 5 of 83 (T1, T2, T3, T10, T15): {base_completion['projects_done_keys']}",
    )
    check(
        base_completion["work_packages_proven"] == 0,
        f"accepted-baseline snapshot proves 0 WPs: {base_completion['work_packages_proven']}",
    )
    return (
        f"accepted-baseline snapshot {actual_sha[:10]} ({base_completion['projects_total']} "
        "projects): 5 of 83 done (T1, T2, T3, T10, T15), 0 WPs proven"
    )


def tracked_fixture_case(mod) -> str:
    projects = [{"id": f"p{i:03d}", "key": f"P{i:03d}"} for i in range(1, 84)]
    projects[14]["key"] = "T15"  # 15th project becomes the fully done row
    msp = {
        "wbs_nodes": [
            {
                "id": f"wp-{i}",
                "kind": "work_package",
                "status": "open",
                "project_id": projects[i % 12]["id"],
                "card_id": None,
            }
            for i in range(54)
        ]
        + [
            {
                "id": "deliverable-t15",
                "kind": "deliverable",
                "status": "accepted",
                "project_id": projects[14]["id"],
                "evidence": ["docs/evidence/rework/T15.json"],
            }
        ]
    }
    outputs = [
        {
            "id": f"out-{i}",
            "category": "project-brief",
            "provenance": {"commit": "a" * 40},
        }
        for i in range(5)
    ]
    receipts = {
        "T15": {
            "project": "T15",
            "verdict": "green",
            "green": True,
            "failures": 0,
            "snapshot_sha": "sha-live",
            "generated_at": "2026-12-24T15:24:35Z",
            "path": "T15.json",
        }
    }
    completion = mod.compute_completion(
        projects, msp, {"cards": [], "runs": [], "boards": [], "lists": []}, outputs, receipts,
        "sha-live", "sha-baseline",
    )
    check(completion["work_packages_total"] == 54, "fixture declares 54 work packages")
    check(completion["work_packages_proven"] == 0, "fixture proves 0 work packages")
    check(
        completion["projects_done"] == 1 and completion["projects_done_keys"] == ["T15"],
        f"fixture projects_done is 1 (T15 only): {completion['projects_done_keys']}",
    )
    ledger = [
        {"key": row["key"], "class": "FULLY_DONE" if row["key"] == "T15" else "CLAIMED_DONE_UNPROVEN"}
        for row in projects
    ]
    lines = "\n".join(mod.completion_section_lines(completion, ledger, "sha-baseline"))
    check("**0 of 54**" in lines, "page states 0 of 54 work packages proven")
    check("**1 of 83 fully done**" in lines, "page states 1 of 83 fully done")
    check("(T15)" in lines, "page names T15 as fully done")
    check(mod.provenance_commit_count(outputs) == 5, "fixture outputs carry provenance.commit")
    return "tracked fixture: 0 of 54 work packages proven, 1 of 83 fully done (T15)"


def case_complete_2(mod) -> str:
    import os

    # The faithful accepted-baseline fixture always runs: six receipt-green projects must reduce
    # to T15 alone (1 of 83), proving the receipt-only vacuous-done defect is closed.
    projects, msp, work, receipts = baseline_receipt_fixture()
    baseline = mod.compute_completion(
        projects, msp, work, [], receipts, "sha-baseline", "sha-baseline"
    )
    check(
        baseline["projects_total"] == 83,
        f"baseline fixture has 83 projects: {baseline['projects_total']}",
    )
    check(
        baseline["projects_done"] == 1 and baseline["projects_done_keys"] == ["T15"],
        f"baseline fixture: 6 receipt-green projects reduce to T15 only: {baseline['projects_done_keys']}",
    )
    detail = "faithful accepted-baseline fixture: 1 of 83 done (T15 only), 6 receipt-only projects excluded"
    snapshot_detail = accepted_baseline_snapshot_case(mod)
    if (
        not os.environ.get("STUDIO_PROGRESS_FIXTURE")
        and (AUDIT / "live" / "snapshot.js").is_file()
        and (AUDIT / "live" / "outputs.js").is_file()
        and (AUDIT / "final-ledger.json").is_file()
    ):
        return detail + "; " + snapshot_detail + "; " + live_payload_case(mod)
    return detail + "; " + snapshot_detail + "; " + tracked_fixture_case(mod)


def case_provenance_1(mod) -> str:
    outputs = [
        {"id": "a", "provenance": {"commit": "abc123"}},
        {"id": "b", "provenance": {"commit": "abc123"}},
        {"id": "c", "provenance": {"commit": "abc123"}},
    ]
    check(mod.provenance_commit_count(outputs) == 3, "all three rows carry provenance.commit")
    summary = mod.provenance_summary(outputs)
    check(
        summary == "3 of 3 outputs carry `provenance.commit` (0 unrecorded)",
        f"positive provenance summary: {summary}",
    )
    missing = outputs[:2] + [{"id": "d", "provenance": {"commit": ""}}]
    check(mod.provenance_commit_count(missing) == 2, "blank commit is unrecorded")
    negative = mod.provenance_summary(missing)
    check(
        negative == "2 of 3 outputs carry `provenance.commit` (1 unrecorded)",
        f"negative provenance summary: {negative}",
    )
    v2 = (ROOT / "docs" / "design" / "v2.js").read_text(encoding="utf-8")
    check(
        "outputs-with-a-source-commit line reads provenance.commit" in v2
        and "row.provenance.commit" in v2,
        "v2.js mspProgress reads provenance.commit from the output rows",
    )
    check(
        "programme_health.provenance.with_source_commit" in v2,
        "v2.js keeps the health.provenance fallback wording",
    )
    check(
        "outputsHaveProvenanceCommit" in (
            ROOT / "docs" / "design" / "scripts" / "check-v2-progress.cjs"
        ).read_text(encoding="utf-8"),
        "check-v2-progress expects the provenance.commit line",
    )
    return "provenance line reads provenance.commit; positive 3/3, negative 2/3"


NODE_TIMELINE = r"""
const path = require("node:path");
global.window = {};
require(path.resolve(process.argv[1]));
const D = global.window.CONVEYOR_DELIVERY;
if (!D || typeof D.trancheTimelineRows !== "function") {
  console.error("FAIL: CONVEYOR_DELIVERY.trancheTimelineRows missing");
  process.exit(1);
}
const clock = Date.parse("2026-12-25T12:00:00Z");
const msp = {
  tranches: [
    { id: "tr-0", number: 0, state: "closed", authorised_at: "2026-11-01T00:00:00Z", review_at: "2026-12-20T00:00:00Z" },
    { id: "tr-1", number: 1, state: "authorised", authorised_at: "2026-12-20T00:00:00Z" },
    { id: "tr-2", number: 2, state: "planned" },
  ],
  tranche_reconciliation: [
    { number: 0, declared_state: "closed", projects: { total: 1, closed: 0, active: 1 }, flags: [] },
    { number: 1, declared_state: "authorised", projects: { total: 0, closed: 0, active: 0 }, flags: [] },
    { number: 2, declared_state: "planned", projects: { total: 0, closed: 0, active: 0 }, flags: [] },
  ],
};
const index = new Map([
  ["p0", { id: "p0", key: "P0", tranche: 0, state: "in_progress", status: "active", start: Date.parse("2026-11-02T00:00:00Z"), end: clock }],
]);
const rows = D.trancheTimelineRows(null, msp, index, clock);
const byId = Object.fromEntries(rows.map((row) => [row.id, row]));
if (!byId["tranche-0"] || byId["tranche-0"].state !== "completed") {
  console.error("FAIL: closed tranche state is " + JSON.stringify(byId["tranche-0"] && byId["tranche-0"].state));
  process.exit(1);
}
if (!(byId["tranche-0"].warnings || []).some((warning) => /active project.*declared closed/.test(warning))) {
  console.error("FAIL: closed tranche lost its active-project warning");
  process.exit(1);
}
if (!byId["tranche-1"] || byId["tranche-1"].state !== "authorised") {
  console.error("FAIL: authorised tranche state is " + JSON.stringify(byId["tranche-1"] && byId["tranche-1"].state));
  process.exit(1);
}
if (!byId["tranche-2"] || byId["tranche-2"].state !== "planned") {
  console.error("FAIL: planned tranche state is " + JSON.stringify(byId["tranche-2"] && byId["tranche-2"].state));
  process.exit(1);
}
const declared = rows.filter((row) => row.kind === "tranche" && !row.id.includes("unassigned"));
if (declared.every((row) => row.state === "in_progress")) {
  console.error("FAIL: all tranches collapsed to in_progress");
  process.exit(1);
}
// Real negative input fixture: every member project is active, so the old member-derived
// algorithm returned all-in_progress for every row; the declared state must still win.
const allActiveMsp = {
  tranches: [
    { id: "tr-a", number: 0, state: "closed" },
    { id: "tr-b", number: 1, state: "authorised" },
    { id: "tr-c", number: 2, state: "planned" },
  ],
  tranche_reconciliation: [
    { number: 0, declared_state: "closed", projects: { total: 1, closed: 0, active: 1 }, flags: [] },
    { number: 1, declared_state: "authorised", projects: { total: 1, closed: 0, active: 1 }, flags: [] },
    { number: 2, declared_state: "planned", projects: { total: 1, closed: 0, active: 1 }, flags: [] },
  ],
};
const allActiveIndex = new Map([
  ["pa", { id: "pa", key: "PA", tranche: 0, state: "in_progress", status: "active", start: Date.parse("2026-11-02T00:00:00Z"), end: clock }],
  ["pb", { id: "pb", key: "PB", tranche: 1, state: "in_progress", status: "active", start: Date.parse("2026-11-02T00:00:00Z"), end: clock }],
  ["pc", { id: "pc", key: "PC", tranche: 2, state: "in_progress", status: "active", start: Date.parse("2026-11-02T00:00:00Z"), end: clock }],
]);
const allActiveRows = D.trancheTimelineRows(null, allActiveMsp, allActiveIndex, clock).filter(
  (row) => row.kind === "tranche" && !row.id.includes("unassigned"),
);
const allActiveExpected = ["completed", "authorised", "planned"];
if (allActiveRows.every((row) => row.state === "in_progress")) {
  console.error("FAIL: negative all-active fixture was not corrected (all in_progress)");
  process.exit(1);
}
if (allActiveRows.map((row) => row.state).join(",") !== allActiveExpected.join(",")) {
  console.error("FAIL: negative fixture states " + JSON.stringify(allActiveRows.map((row) => row.state)));
  process.exit(1);
}
const evidence = D.evidenceCompletion(
  {
    boards: [
      { id: "b1", project_id: "pj1" },
      { id: "b2", project_id: "pj2" },
    ],
    cards: [
      {
        id: "c1",
        board_id: "b1",
        spec: {
          version: 1,
          scenarios: [
            { key: "s1", verify: "V.1" },
            { key: "s2", verify: "V.2" },
          ],
          dod: [
            { scenario: "s1", verified: true },
            { scenario: "s2", verified: false },
          ],
        },
      },
      {
        id: "c2",
        board_id: "b2",
        spec: {
          version: 1,
          scenarios: [{ key: "s3", verify: "V.3" }],
          dod: [{ scenario: "s3", verified: false }],
        },
      },
    ],
    runs: [
      { id: "run-x", card_id: "c1", status: "succeeded", scenario_keys: ["V.2"], work_package_spec_version: 1 },
      { id: "run-y", card_id: "c2", status: "failed", scenario_keys: ["V.3"], work_package_spec_version: 1 },
      { id: "run-legacy", card_id: "c2", status: "succeeded", scenario_keys: ["V.3"] },
    ],
  },
  [
    { kind: "work_package", status: "accepted", card_id: "c1", project_id: "pj1" },
    { kind: "work_package", status: "accepted", card_id: "c2", project_id: "pj2" },
  ],
);
if (evidence.work_packages_proven !== 1 || evidence.verified_scenario_runs !== 1 || evidence.scenarios_total !== 3) {
  console.error("FAIL: evidenceCompletion positive fixture: " + JSON.stringify(evidence));
  process.exit(1);
}
const empty = D.evidenceCompletion({ cards: [], runs: [] }, [{ kind: "work_package", status: "accepted", card_id: "none" }]);
if (empty.work_packages_proven !== 0 || empty.verified_scenario_runs !== 0) {
  console.error("FAIL: evidenceCompletion negative fixture: " + JSON.stringify(empty));
  process.exit(1);
}
console.log("ok");
"""


def case_timeline_1(mod) -> str:
    result = subprocess.run(
        ["node", "-e", NODE_TIMELINE, str(ROOT / "docs" / "design" / "delivery.js")],
        capture_output=True,
        text=True,
        cwd=ROOT,
    )
    check(
        result.returncode == 0 and result.stdout.strip() == "ok",
        f"timeline/evidence node fixture failed: {result.stdout.strip()} {result.stderr.strip()}",
    )
    delivery = (ROOT / "docs" / "design" / "delivery.js").read_text(encoding="utf-8")
    check(
        'declared === "closed" ? "completed"' in delivery,
        "delivery.js maps closed to completed from the declared state",
    )
    check(
        "function evidenceCompletion" in delivery,
        "delivery.js exposes the evidence-based completion helper",
    )
    return "timeline closed→completed / authorised / planned with warning; evidence helper 1/2 vs 0/1"


def case_closure_1(mod) -> str:
    outputs = [
        {
            "id": "old",
            "category": "closure-review",
            "project_key": "T14",
            "published_at": "2026-12-14T17:00:00Z",
        },
        {
            "id": "new",
            "category": "closure-review",
            "project_key": "T14",
            "published_at": "2026-12-24T09:00:00Z",
        },
    ]
    rows = [
        {
            "review": "output-old",
            "title": "Closure review — T14 (retrospective)",
            "items": [{"text": "old item one", "carrier": "issue:3069"}, {"text": "old item two", "carrier": "issue:3069"}],
        },
        {"review": "output-new", "title": "Closure review — T14 (reconciliation)", "items": []},
    ]
    result = mod.latest_closure_reviews(rows, outputs)
    check(result["latest_reviews"] == 1, f"one latest review per project: {result}")
    check(result["latest_items"] == 0, "latest review with no open items wins")
    check(result["superseded_reviews"] == 1 and result["superseded_items"] == 2, "older review is history")
    positive = result["latest"]["T14"]
    check(positive["review"] == "output-new" and positive["items"] == 0, "latest review is output-new")
    # Negative: a newer review carrying an open item must count it.
    rows_negative = rows[:1] + [
        {
            "review": "output-new",
            "title": "Closure review — T14 (reconciliation)",
            "items": [{"text": "new open item", "carrier": "issue:3069"}],
        }
    ]
    negative = mod.latest_closure_reviews(rows_negative, outputs)
    check(negative["latest_items"] == 1, f"newer item counted: {negative}")
    check(negative["superseded_items"] == 2, "superseded items still excluded")
    # Without outputs metadata each review is its own group (no false supersession).
    without_meta = mod.latest_closure_reviews(rows, [])
    check(without_meta["latest_reviews"] == 2 and without_meta["latest_items"] == 2, "fallback counts both")
    # A latest review with no carried ledger row and no built page is UNKNOWN, never zero.
    outputs_unknown = outputs + [
        {
            "id": "missing-new",
            "category": "closure-review",
            "project_key": "T12",
            "published_at": "2026-12-25T10:00:00Z",
        }
    ]
    unknown = mod.latest_closure_reviews(rows, outputs_unknown)
    check(
        unknown["latest_unknown"] == ["T12"]
        and unknown["latest_unknown_count"] == 1
        and unknown["latest_items_complete"] is False,
        f"uncarried latest review is named unknown: {unknown}",
    )
    t12 = unknown["latest"].get("T12") or {}
    check(
        t12.get("items") is None and t12.get("carried") is False,
        f"uncarried latest review is not silently zero: {t12}",
    )
    check(unknown["latest_items"] == 0, "known carried items only in latest_items")
    return (
        "latest review wins: old 2 items superseded by newer 0; reverse newer 1 counted; "
        "uncarried latest named unknown (None), not zero"
    )


NODE_TRUTH = r"""
const fs = require("fs");
const path = require("path");
global.window = {};
require(path.resolve(process.argv[1]));
const D = global.window.CONVEYOR_DELIVERY;
if (!D || typeof D.programmeTruth !== "function" || typeof D.programmeTruthSummaryHtml !== "function") {
  console.error("FAIL: CONVEYOR_DELIVERY programmeTruth / programmeTruthSummaryHtml missing");
  process.exit(1);
}
const payload = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const mode = process.argv[3];
const truth = D.programmeTruth(
  payload.projects,
  payload.msp,
  payload.work,
  payload.ledger,
  payload.snapshot_sha,
);
const fail = (message) => {
  console.error("FAIL: " + message);
  process.exit(1);
};
if (mode === "summary") {
  if (truth.summary.projectsTotal !== 83) fail("projectsTotal " + truth.summary.projectsTotal);
  if (truth.summary.fullyDone !== 1) fail("fullyDone " + truth.summary.fullyDone);
  if (truth.summary.workPackagesTotal !== 54) fail("wpTotal " + truth.summary.workPackagesTotal);
  if (truth.summary.workPackagesProven !== 0) fail("wpProven " + truth.summary.workPackagesProven);
  if (truth.summary.projectsWithoutWorkPackages !== 71) fail("withoutWP " + truth.summary.projectsWithoutWorkPackages);
  if (truth.summary.projectsWithWorkPackages !== 12) fail("withWP " + truth.summary.projectsWithWorkPackages);
  if (truth.summary.scenariosTotal !== 18) fail("scenariosTotal " + truth.summary.scenariosTotal);
  if (truth.summary.scenariosDodVerified !== 0) fail("scenariosDod " + truth.summary.scenariosDodVerified);
  for (const [key, value] of Object.entries(payload.expected_classes || {})) {
    if (truth.classes[key] !== value) fail("class " + key + " " + truth.classes[key] + " != " + value);
  }
  if (!truth.ledgerMatches) fail("ledger snapshot mismatch");
  if (payload.expected_fully_done_key) {
    const doneRow = truth.projects.find((item) => item.key === payload.expected_fully_done_key);
    if (!doneRow || doneRow.auditClass !== "FULLY_DONE") {
      fail("fully-done project " + payload.expected_fully_done_key + " not FULLY_DONE: " + JSON.stringify(doneRow));
    }
  }
  for (const key of payload.expected_no_wp || []) {
    const row = truth.projects.find((item) => item.key === key);
    if (!row || !row.noWorkPackages || row.evidenceComplete || !row.incompleteReasons.includes("no work package")) {
      fail("no-wp project " + key + " not incomplete: " + JSON.stringify(row));
    }
  }
  console.log("ok");
} else if (mode === "todo") {
  const by = Object.fromEntries(truth.projects.map((row) => [row.key, row]));
  const noWp = by["NO-WP"];
  if (!noWp || !noWp.noWorkPackages || noWp.evidenceComplete !== false || !noWp.incompleteReasons.includes("no work package")) {
    fail("NO-WP row " + JSON.stringify(noWp));
  }
  const open = by["OPEN"];
  if (!open || open.workPackagesTotal !== 2 || open.workPackagesAccepted !== 0 || open.workPackagesProven !== 0 || open.evidenceComplete !== false) {
    fail("OPEN row " + JSON.stringify(open));
  }
  if (!open.incompleteReasons.some((r) => r.includes("not accepted")) ||
      !open.incompleteReasons.some((r) => r.includes("not proven"))) {
    fail("OPEN reasons " + JSON.stringify(open.incompleteReasons));
  }
  const done = by["DONE"];
  if (!done || done.workPackagesTotal !== 1 || done.workPackagesAccepted !== 1 ||
      done.workPackagesDodVerified !== 1 || done.workPackagesScenarioVerified !== 1 ||
      done.workPackagesProven !== 1 || !done.evidenceComplete || done.incompleteReasons.length !== 0) {
    fail("DONE row " + JSON.stringify(done));
  }
  const scen = by["SCEN"];
  if (!scen || scen.workPackagesProven !== 1 || scen.scenariosRunVerified < 1 ||
      scen.workPackagesDodVerified !== 0 || scen.evidenceComplete !== false ||
      !scen.incompleteReasons.some((r) => r.includes("verified DoD"))) {
    fail("SCEN row " + JSON.stringify(scen));
  }
  console.log("ok");
} else if (mode === "mismatch") {
  if (truth.ledgerMatches !== false) fail("mismatch not flagged: ledgerMatches=" + truth.ledgerMatches);
  if (truth.classes.HONEST_EMPTY !== payload.expected_honest_empty)
    fail("HONEST_EMPTY changed under stale snapshot: " + truth.classes.HONEST_EMPTY + " != " + payload.expected_honest_empty);
  if (truth.summary.fullyDone !== 1) fail("fullyDone " + truth.summary.fullyDone);
  if (truth.summary.projectsTotal !== payload.projects.length)
    fail("projectsTotal " + truth.summary.projectsTotal);
  if (truth.ledgerProjectsTotal !== payload.ledger.summary.projects_total)
    fail("ledgerProjectsTotal " + truth.ledgerProjectsTotal);
  const html = D.programmeTruthSummaryHtml(truth, payload.snapshot_sha);
  if (!html.includes('data-truth-ledger-mismatch="true"')) fail("render missing mismatch flag: " + html);
  if (!html.includes("HISTORICAL")) fail("render missing HISTORICAL: " + html);
  if (payload.expected_ledger_date && !html.includes(payload.expected_ledger_date))
    fail("render missing projection date " + payload.expected_ledger_date + ": " + html);
  if (html.includes("2026-12-25"))
    fail("render hardcodes the ledger date 2026-12-25: " + html);
  if (!html.includes("Class totals are the ledger's own historical counts; evidence counts are current."))
    fail("render missing historical class-basis note: " + html);
  if (!html.includes('data-truth-class-chip="HONEST_EMPTY" data-truth-class-basis="historical"'))
    fail("render missing historical HONEST_EMPTY chip: " + html);
  if (!html.includes(String(payload.expected_honest_empty) + " honest empty"))
    fail("render missing unchanged HONEST_EMPTY count: " + html);
  if (html.includes("1 of 2 fully done (audit ledger") || html.includes("1 of 5 fully done (audit ledger"))
    fail("stale render claims a current fully-done count: " + html);
  if (!html.includes(`current snapshot ${payload.snapshot_sha} has ${payload.projects.length} projects`))
    fail("render missing current snapshot project count: " + html);
  // The same ledger at the matching snapshot renders without the historical flag.
  const matchedLedger = Object.assign({}, payload.ledger, { snapshot_git_sha: payload.snapshot_sha });
  const matchedTruth = D.programmeTruth(
    payload.projects,
    payload.msp,
    payload.work,
    matchedLedger,
    payload.snapshot_sha,
  );
  if (!matchedTruth.ledgerMatches) fail("matched ledger not matched");
  if (matchedTruth.classes.HONEST_EMPTY !== payload.expected_honest_empty)
    fail("matched HONEST_EMPTY " + matchedTruth.classes.HONEST_EMPTY);
  const matchedHtml = D.programmeTruthSummaryHtml(matchedTruth, payload.snapshot_sha);
  if (!matchedHtml.includes('data-truth-ledger-mismatch="false"'))
    fail("matched render flags mismatch: " + matchedHtml);
  if (matchedHtml.includes("HISTORICAL")) fail("matched render says HISTORICAL: " + matchedHtml);
  if (!matchedHtml.includes("Audit ledger 2026-12-24 (snapshot sha-live) matches this snapshot."))
    fail("matched render date missing projection date: " + matchedHtml);
  if (matchedHtml.includes("fully done (audit ledger ("))
    fail("matched render has nested parentheses: " + matchedHtml);
  if (!matchedHtml.includes("fully done (audit ledger: X1)"))
    fail("matched render fully-done wording: " + matchedHtml);
  if (!matchedHtml.includes('data-truth-class-chip="HONEST_EMPTY" data-truth-class-basis="current"'))
    fail("matched render missing current class basis: " + matchedHtml);
  console.log("ok");
} else {
  fail("unknown mode " + mode);
}
"""


def run_node_truth(payload: dict, mode: str) -> None:
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False, encoding="utf-8") as handle:
        json.dump(payload, handle)
        path = handle.name
    try:
        result = subprocess.run(
            [
                "node",
                "-e",
                NODE_TRUTH,
                str(ROOT / "docs" / "design" / "delivery.js"),
                path,
                mode,
            ],
            capture_output=True,
            text=True,
            cwd=ROOT,
        )
    finally:
        Path(path).unlink(missing_ok=True)
    check(
        result.returncode == 0 and result.stdout.strip() == "ok",
        f"programmeTruth node fixture ({mode}) failed: {result.stdout.strip()} {result.stderr.strip()}",
    )


def case_truth_1(mod) -> str:
    v2 = (ROOT / "docs" / "design" / "v2.js").read_text(encoding="utf-8")
    delivery = (ROOT / "docs" / "design" / "delivery.js").read_text(encoding="utf-8")
    studio = (ROOT / "docs" / "design" / "studio.html").read_text(encoding="utf-8")
    ledger_js = ROOT / "docs" / "design" / "programme-truth.js"
    check(ledger_js.is_file(), "docs/design/programme-truth.js projection exists")
    check(
        "Programme truth — what is done and what is still todo" in v2
        and "data-truth-project" in v2
        and "programmeTruthSummaryHtml" in v2,
        "v2.js renders the programme-truth summary and per-project table",
    )
    check(
        "data-truth-summary" in delivery
        and "data-truth-ledger-mismatch" in delivery
        and "data-truth-class-basis" in delivery,
        "delivery.js renders the shared truth summary with mismatch and class-basis markers",
    )
    check(
        'src="programme-truth.js"' in studio
        and studio.index('src="programme-truth.js"') < studio.index('src="v2.js"'),
        "studio.html loads programme-truth.js before v2.js",
    )
    ledger_text = ledger_js.read_text(encoding="utf-8")
    ledger = json.loads(ledger_text[ledger_text.index("{"): ledger_text.rindex("}") + 1])
    classes = {}
    for row in ledger["projects"]:
        classes[row["class"]] = classes.get(row["class"], 0) + 1
    summary = ledger["summary"]
    check(summary["projects_total"] == 83, "ledger projection has 83 projects")
    check(summary["fully_done"] == 1, "ledger projection has 1 fully done")
    check(summary["work_packages_total"] == 54, "ledger projection has 54 work packages")
    check(summary["work_packages_proven"] == 0, "ledger projection has 0 work packages proven")
    check(summary["projects_without_work_packages"] == 71, "ledger projection has 71 projects without a work package")
    live = AUDIT / "live" / "snapshot.js"
    if live.is_file() and (AUDIT / "final-ledger.json").is_file():
        snap = read_js_json(live)
        final_ledger = json.loads((AUDIT / "final-ledger.json").read_text(encoding="utf-8"))
        expected_classes = {}
        for row in final_ledger:
            expected_classes[row["class"]] = expected_classes.get(row["class"], 0) + 1
        check(classes == expected_classes, "projection counts equal the 2026-12-25 audit ledger")
        check(
            ledger["snapshot_git_sha"] == snap["git_sha"],
            "projection binds the live snapshot git_sha",
        )
        payload = {
            "projects": snap["programme"]["projects"],
            "msp": snap["msp"],
            "work": snap["work"],
            "ledger": ledger,
            "snapshot_sha": snap["git_sha"],
            "expected_classes": expected_classes,
            "expected_no_wp": ["A1", "M1"],
            "expected_fully_done_key": "T15",
        }
        run_node_truth(payload, "summary")
        detail = "live payload: 1/83 fully done, 0/54 WP proven, 71/83 without WP, class counts equal ledger"
    else:
        projects = [{"id": f"p{i:03d}", "key": f"P{i:03d}", "name": f"Project {i}"} for i in range(1, 84)]
        projects[14]["key"] = "T15"
        wp_projects = projects[:12]
        nodes = []
        for index in range(54):
            project = wp_projects[index % 12]
            nodes.append(
                {
                    "id": f"wp-{index}",
                    "kind": "work_package",
                    "status": "open",
                    "project_id": project["id"],
                    "card_id": None,
                }
            )
        cards = []
        for card_index in range(8):
            project = wp_projects[card_index % 12]
            scenario_count = 3 if card_index < 2 else 2
            scenario_keys = [
                chr(ord("a") + offset) for offset in range(scenario_count)
            ]
            cards.append(
                {
                    "id": f"card-{card_index}",
                    "board_id": f"board-{card_index}",
                    "spec": {
                        "version": 1,
                        "scenarios": [
                            {
                                "key": f"s{card_index}-{suffix}",
                                "verify": f"V.{card_index}.{suffix.upper()}",
                            }
                            for suffix in scenario_keys
                        ],
                        "dod": [
                            {"scenario": f"s{card_index}-{suffix}", "verified": False}
                            for suffix in scenario_keys
                        ],
                    },
                }
            )
        work = {
            "cards": cards,
            "boards": [
                {"id": f"board-{i}", "project_id": wp_projects[i % 12]["id"]}
                for i in range(8)
            ],
            "runs": [],
        }
        class_cycle = (
            ["FULLY_DONE"]
            + ["CLAIMED_DONE_UNPROVEN"] * 43
            + ["IN_FLIGHT"] * 29
            + ["BLOCKED"] * 5
            + ["NOT_STARTED"]
            + ["ABANDONED_SUPERSEDED"]
            + ["HONEST_EMPTY"] * 3
        )
        # T15 is the single FULLY_DONE project; swap the FULLY_DONE slot onto projects[14]
        # (T15) and leave P001 in T15's previous CLAIMED_DONE_UNPROVEN slot so the class totals
        # are unchanged.
        class_cycle[0], class_cycle[14] = class_cycle[14], class_cycle[0]
        ledger_rows = [
            {"key": project["key"], "class": class_cycle[i]}
            for i, project in enumerate(projects)
        ]
        fixture_classes = {}
        for row in ledger_rows:
            fixture_classes[row["class"]] = fixture_classes.get(row["class"], 0) + 1
        expected_classes = {
            "FULLY_DONE": 1,
            "CLAIMED_DONE_UNPROVEN": 43,
            "IN_FLIGHT": 29,
            "BLOCKED": 5,
            "NOT_STARTED": 1,
            "ABANDONED_SUPERSEDED": 1,
            "HONEST_EMPTY": 3,
        }
        check(
            fixture_classes == expected_classes,
            f"tracked fixture class counts equal the ledger: {fixture_classes}",
        )
        check(
            any(row["key"] == "T15" and row["class"] == "FULLY_DONE" for row in ledger_rows)
            and not any(row["key"] == "P001" and row["class"] == "FULLY_DONE" for row in ledger_rows),
            "tracked fixture makes T15 (not P001) the fully-done project",
        )
        fixture_summary = {
            "projects_total": len(projects),
            "fully_done": fixture_classes["FULLY_DONE"],
            "work_packages_total": len(nodes),
            "work_packages_proven": 0,
            "projects_with_work_packages": len(wp_projects),
            "projects_without_work_packages": len(projects) - len(wp_projects),
            "scenarios_total": sum(len(card["spec"]["scenarios"]) for card in cards),
            "scenarios_verified": 0,
        }
        fixture_ledger = {
            "schema": "programme-truth/v1",
            "snapshot_git_sha": "sha-live",
            "snapshot_generated_at": "2026-12-25T11:08:50Z",
            "classes": fixture_classes,
            "summary": fixture_summary,
            "projects": ledger_rows,
        }
        payload = {
            "projects": projects,
            "msp": {"wbs_nodes": nodes},
            "work": work,
            "ledger": fixture_ledger,
            "snapshot_sha": "sha-live",
            "expected_classes": expected_classes,
            "expected_no_wp": [project["key"] for project in projects[12:]],
            "expected_fully_done_key": "T15",
        }
        run_node_truth(payload, "summary")
        # An older/partial projection that carries an empty `classes` object must derive the
        # class totals from its own rows instead of reading zero.
        empty_classes_ledger = dict(fixture_ledger, classes={}, summary={})
        run_node_truth(dict(payload, ledger=empty_classes_ledger), "summary")
        detail = (
            "tracked fixture: 1/83 fully done (T15), 0/54 WP proven, 71/83 without WP, "
            "class counts populated and empty-classes fallback"
        )
    # Runtime mismatch fixture: a ledger of 5 projects (HONEST_EMPTY 3) over a current snapshot
    # of 2 projects must render HISTORICAL with the ledger's own class totals, never a current
    # "1 of 2 fully done" and never 3 -> 2 for HONEST_EMPTY.
    mismatch_projects = [
        {"id": "px1", "key": "X1", "name": "Project X1"},
        {"id": "px2", "key": "X2", "name": "Project X2"},
    ]
    mismatch_ledger = {
        "schema": "programme-truth/v1",
        "snapshot_git_sha": "sha-ledger-old",
        "snapshot_generated_at": "2026-12-24T18:30:00Z",
        "classes": {"FULLY_DONE": 1, "CLAIMED_DONE_UNPROVEN": 1, "HONEST_EMPTY": 3},
        "summary": {"projects_total": 5},
        "projects": [
            {"key": "X1", "class": "FULLY_DONE"},
            {"key": "X2", "class": "CLAIMED_DONE_UNPROVEN"},
            {"key": "T15", "class": "HONEST_EMPTY"},
            {"key": "A1", "class": "HONEST_EMPTY"},
            {"key": "M1", "class": "HONEST_EMPTY"},
        ],
    }
    run_node_truth(
        {
            "projects": mismatch_projects,
            "msp": {"wbs_nodes": []},
            "work": {"cards": [], "boards": [], "runs": []},
            "ledger": mismatch_ledger,
            "snapshot_sha": "sha-live",
            "expected_honest_empty": 3,
            "expected_ledger_date": "Audit ledger 2026-12-24",
        },
        "mismatch",
    )
    return (
        detail
        + "; no-work-package projects read incomplete; mismatched ledger renders HISTORICAL with "
        "mismatch flag and unchanged HONEST_EMPTY=3 (runtime render)"
    )


def case_truth_2(mod) -> str:
    projects = [
        {"id": "p-nowp", "key": "NO-WP", "name": "No work package project", "status": "closed", "meta": {"tranche": 0}},
        {"id": "p-open", "key": "OPEN", "name": "Open work packages project", "status": "active", "meta": {"tranche": 0}},
        {"id": "p-done", "key": "DONE", "name": "Done work package project", "status": "active", "meta": {"tranche": 0}},
        {"id": "p-scen", "key": "SCEN", "name": "Run-verified scenario project", "status": "active", "meta": {"tranche": 0}},
    ]
    cards = [
        {
            "id": "c-done",
            "board_id": "b-done",
            "spec": {
                "version": 1,
                "scenarios": [{"key": "done-scenario", "verify": "D.1"}],
                "dod": [{"scenario": "done-scenario", "verified": True}],
            },
        },
        {
            "id": "c-scen",
            "board_id": "b-scen",
            "spec": {
                "version": 3,
                "scenarios": [{"key": "run-scenario", "verify": "R.1"}],
                "dod": [{"scenario": "run-scenario", "verified": False}],
            },
        },
    ]
    work = {
        "boards": [
            {"id": "b-done", "project_id": "p-done"},
            {"id": "b-scen", "project_id": "p-scen"},
        ],
        "cards": cards,
        "runs": [
            {
                "id": "run-1",
                "card_id": "c-scen",
                "status": "succeeded",
                "scenario_keys": ["R.1"],
                "work_package_spec_version": 3,
            }
        ],
    }
    msp = {
        "wbs_nodes": [
            {"id": "wp-o1", "kind": "work_package", "status": "open", "project_id": "p-open", "card_id": None},
            {"id": "wp-o2", "kind": "work_package", "status": "open", "project_id": "p-open", "card_id": None},
            {"id": "wp-d1", "kind": "work_package", "status": "accepted", "project_id": "p-done", "card_id": "c-done"},
            {"id": "wp-s1", "kind": "work_package", "status": "accepted", "project_id": "p-scen", "card_id": "c-scen"},
        ]
    }
    ledger = {
        "schema": "programme-truth/v1",
        "snapshot_git_sha": "sha-live",
        "snapshot_generated_at": "2026-12-25T11:08:50Z",
        "projects": [
            {"key": "NO-WP", "class": "CLAIMED_DONE_UNPROVEN", "claim_proven": 0, "claim_unproven": 1, "receipt": "red"},
            {"key": "OPEN", "class": "IN_FLIGHT", "claim_proven": 0, "claim_unproven": 1, "receipt": "green"},
            {"key": "DONE", "class": "FULLY_DONE", "claim_proven": 2, "claim_unproven": 0, "receipt": "green"},
            {"key": "SCEN", "class": "IN_FLIGHT", "claim_proven": 0, "claim_unproven": 1, "receipt": "green"},
        ],
    }
    run_node_truth(
        {
            "projects": projects,
            "msp": msp,
            "work": work,
            "ledger": ledger,
            "snapshot_sha": "sha-live",
        },
        "todo",
    )
    v2 = (ROOT / "docs" / "design" / "v2.js").read_text(encoding="utf-8")
    check(
        'data-truth-no-wp-cell="true">no work package' in v2,
        "v2.js renders the no-work-package reason as a cell",
    )
    check(
        "what is still todo" in v2,
        "v2.js carries the what-is-still-todo column",
    )
    return (
        "per-project todo: NO-WP incomplete with 'no work package'; OPEN 2 open WPs; "
        "DONE 1/1 DoD+scenario verified; SCEN run-verified @verify id without DoD reads not DoD-verified"
    )


CASES = {
    "STUDIO.COMPLETE.1": case_complete_1,
    "STUDIO.COMPLETE.2": case_complete_2,
    "STUDIO.PROVENANCE.1": case_provenance_1,
    "STUDIO.TIMELINE.1": case_timeline_1,
    "STUDIO.CLOSURE.1": case_closure_1,
    "STUDIO.TRUTH.1": case_truth_1,
    "STUDIO.TRUTH.2": case_truth_2,
}


def main() -> int:
    wanted = sys.argv[1] if len(sys.argv) > 1 else "all"
    mod = load_build_progress()
    ids = list(CASES) if wanted == "all" else [wanted]
    failed = False
    for scenario_id in ids:
        try:
            detail = CASES[scenario_id](mod)
            print(f"ok: {scenario_id} {detail}")
        except Exception as exc:  # noqa: BLE001 - harness reports the failure as FAIL
            failed = True
            print(f"FAIL: {scenario_id} {exc}", file=sys.stderr)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
