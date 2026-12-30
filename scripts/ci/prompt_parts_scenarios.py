#!/usr/bin/env python3
"""PROMPT-PARTS scenarios PMP.1-PMP.8, judged from a real CI run at one exact commit.

The proofs are Rust integration tests and one Playwright spec. Neither runs on a developer machine
(owner direction 2026-11-20: no local Rust compile), so a scenario is judged from the GitHub Actions
log of the `ci` and `web` workflows at the commit being verified. A pass at another commit never
counts, a test that is only defined never counts, and a missing log is a failure.

    prompt_parts_scenarios.py --fetch [--sha SHA]        read the runs through `gh`, keep the log lines
    prompt_parts_scenarios.py --check PMP.3 [--sha SHA]  judge one scenario offline (default HEAD)

`--fetch` writes target/scenario-ci/PROMPT-PARTS/<sha>.json, which git ignores. `web` runs its suite
only when apps/web changed; elsewhere dispatch it (`gh workflow run web.yml --ref <branch>`) or PMP.8
stays unproven.

Exit: 0 proven; 1 not proven; 2 usage or an unreadable source.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import re
import subprocess
import sys
from pathlib import Path

REPO = "nonagenticai/conveyor"
HEX40 = re.compile(r"^[0-9a-f]{40}$")
WEB_SPEC = "e2e/recipes.spec.ts"
WEB_PASS = re.compile(r"✓\s+\d+\s+(?:\[[^\]]+\]\s+›\s+)?(\S+?):\d+:\d+\s+›\s+(.+?)\s+\([\d.]+m?s\)\s*$")

# Every named test must pass: the tagged one and those that prove the scenario's other clauses.
SCENARIOS: dict[str, tuple[str, tuple[str, ...]]] = {
    "PMP.1": ("ci", (
        "prompt_prepare::every_source_maps_to_exactly_one_part",
        "prompt_prepare::knowledge_hits_prune_from_the_end_under_the_knowledge_cap",
        "prompt_prepare::prepare_facts_is_deterministic_and_the_same_prepare_renders_identically",
        "prompt_prepare::non_prunable_text_over_cap_is_reported_over_budget_and_never_edited",
    )),
    "PMP.2": ("ci", (
        "prompt_prepare_policy::create_prompt_round_trips_an_explicit_prepare_policy",
        "prompt_prepare_policy::seeded_recipes_default_to_auto_and_prompt_compact_compiles",
        "prompt_prepare_policy::invalid_prepare_policy_is_refused_typed_and_writes_nothing",
    )),
    "PMP.3": ("ci", (
        "prompt_prepare::a_deterministic_recipe_records_parts_preparation_and_prunes_knowledge",
        "prompt_prepare::an_over_budget_prompt_compacts_a_part_with_the_agent_and_records_the_call",
        "prompt_prepare::a_laya_refuse_decision_refuses_the_compile_with_prompt_prepare_refused",
    )),
    "PMP.4": ("ci", (
        "prompt_improvement::update_creates_the_next_draft_from_an_active_source_and_copies_absent_fields",
        "prompt_improvement::update_copies_a_retired_source_and_refuses_an_existing_draft_and_stale_expected_version",
        "prompt_audits::apply_moves_accepted_to_applied_and_creates_a_draft_version",
        "prompt_apply_sections::a_non_system_finding_recorded_with_the_audit_descriptor_sha_applies",
    )),
    "PMP.5": ("ci", (
        "prompt_audit_identity::recipe_audit_inventories_parts_and_flags_a_large_selection_medium",
    )),
    "PMP.6": ("ci", (
        "prompt_eval_candidate::evals_create_accepts_a_draft_prompt_ref_and_refuses_a_retired_one",
        "prompt_eval_candidate::compile_for_eval_with_manifest_compiles_a_fact_bearing_draft_recipe",
        "eval_climb_gate::a_prompt_climb_round_accepts_a_draft_candidate_target_of_the_same_key",
    )),
    "PMP.7": ("ci", (
        "prompt_improvement::activation_requires_evidence_when_the_tenant_setting_is_on_and_validates_it",
    )),
    "PMP.8": ("web", (
        "the detail shows the preparation policy and activate sends trimmed eval identifiers",
        "the detail creates the next draft from the selected version",
    )),
}


def _pin_module():
    path = Path(__file__).resolve().parent / "ci_evidence_pin.py"
    spec = importlib.util.spec_from_file_location("conveyor_ci_evidence_pin", path)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def passed_tests(workflow: str, log: str) -> set[str]:
    """The tests one workflow's log shows as passed."""
    if workflow == "ci":
        return set(_pin_module().nextest_passed_paths(log))
    found = (WEB_PASS.search(line) for line in log.splitlines())
    return {match.group(2) for match in found if match and match.group(1) == WEB_SPEC}


def judge(scenario: str, sha: str, document: dict) -> list[str]:
    """Why the document does not prove the scenario at `sha`; empty when it does."""
    workflow, tests = SCENARIOS[scenario]
    problems: list[str] = []
    best: list[str] | None = None
    for run in document.get("runs") or []:
        if run.get("workflow") != workflow:
            continue
        label = f"{workflow} run {run.get('run_id')}"
        if run.get("head_sha") != sha:
            problems.append(f"{label} ran at {run.get('head_sha')}, not {sha}")
            continue
        if run.get("conclusion") != "success":
            problems.append(f"{label} concluded {run.get('conclusion')!r}")
            continue
        passed = passed_tests(workflow, str(run.get("log") or ""))
        missing = [test for test in tests if test not in passed]
        if not missing:
            return []
        if best is None or len(missing) < len(best):
            best = [f"{label} shows no pass for {test}" for test in missing]
    return problems + (best or []) or [f"no {workflow} run is recorded at {sha}"]


def _gh(*args: str) -> str:
    proc = subprocess.run(["gh", *args], capture_output=True, text=True, errors="replace", timeout=300)
    if proc.returncode != 0:
        raise RuntimeError(f"gh {args[0]} {args[1]} exited {proc.returncode}: {proc.stderr.strip()[:200]}")
    return proc.stdout


def fetch(sha: str, out: Path) -> None:
    listed = json.loads(_gh("run", "list", "-R", REPO, "--commit", sha, "--limit", "100", "--json",
                            "databaseId,workflowName,headSha,status,conclusion"))
    runs = []
    for run in listed:
        name = run["workflowName"]
        if name not in ("ci", "web") or run["status"] != "completed":
            continue
        log = _gh("run", "view", str(run["databaseId"]), "-R", REPO, "--log")
        keep = [line for line in log.splitlines()
                if (" PASS [" in line if name == "ci" else WEB_SPEC in line)]
        runs.append({"workflow": name, "run_id": str(run["databaseId"]), "head_sha": run["headSha"],
                     "conclusion": run["conclusion"], "log": "\n".join(keep)})
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"sha": sha, "runs": runs}, indent=1) + "\n", encoding="utf-8")
    print(f"prompt_parts_scenarios: {len(runs)} completed ci/web run(s) at {sha} -> {out}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--fetch", action="store_true")
    parser.add_argument("--check", choices=sorted(SCENARIOS))
    parser.add_argument("--sha", default="")
    parser.add_argument("--document", type=Path, default=None)
    args = parser.parse_args()
    if bool(args.fetch) == bool(args.check):
        parser.error("name exactly one of --fetch and --check")
    root = Path(__file__).resolve().parents[2]
    sha = args.sha or subprocess.run(["git", "-C", str(root), "rev-parse", "HEAD"],
                                     capture_output=True, text=True, check=True).stdout.strip()
    if not HEX40.fullmatch(sha):
        print(f"prompt_parts_scenarios: {sha!r} is not a 40-hex commit", file=sys.stderr)
        return 2
    path = args.document or root / "target/scenario-ci/PROMPT-PARTS" / f"{sha}.json"
    if args.fetch:
        try:
            fetch(sha, path)
        except (RuntimeError, OSError, ValueError, subprocess.SubprocessError) as error:
            print(f"prompt_parts_scenarios: {error}", file=sys.stderr)
            return 2
        return 0
    if not path.is_file():
        print(f"FAIL: {args.check} no CI log is recorded at {sha}; run --fetch first")
        return 1
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        print(f"prompt_parts_scenarios: {path}: {error}", file=sys.stderr)
        return 2
    problems = judge(args.check, sha, document)
    if problems:
        print(f"FAIL: {args.check} " + "; ".join(problems))
        return 1
    print(f"ok: {args.check} {len(SCENARIOS[args.check][1])} named test(s) passed in CI at {sha}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
