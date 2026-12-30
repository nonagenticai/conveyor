#!/usr/bin/env python3
"""Which scenarios a pull request below main, or a roll-up, must prove (#4626).

  rollup_scenarios.py plan  --repo OWNER/NAME --pr N --record PATH --out DIR
  rollup_scenarios.py prove --plan DIR/plan.json --attested unit-verification.json

The `scenario-attest` job runs `plan`, then `scenario_attest.py` with the arguments `plan` wrote, then
`prove`. It does so for every PR whose head or base is a `project/` or `tranche/` branch (ADR 0044).
Every other PR keeps the rule of the job itself.

  * A roll-up (head `project/<KEY>` or `tranche/<n>-<slug>`) closes no issue. Its scenarios come from
    the programme record: each package in scope names the merged PR it was accepted on and its
    scenarios. The author lists nothing, so nothing can be left out. The base branch, the
    completeness of the project or tranche and the `Rolls-up:` line are judged here too, because
    `checks` needs this job and does not need `branch-model`.
  * Any other PR is judged on the issues it closes, read by `pr_facts.py`. GitHub keeps no list of
    closed issues for a base other than main (measured on #4287), so an empty list is no answer.

Exit 0 planned or proven, 1 refused (each reason named), 2 an unreadable fact or file.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

import branch_model  # noqa: E402
import issue_contract as contract  # noqa: E402
import live_record  # noqa: E402
import pr_facts  # noqa: E402
from scenario_attest import log_line  # noqa: E402

LEVELS = ("project/", "tranche/")


def accepted_on(package: dict) -> tuple[int, str, list[str]] | None:
    """(PR, merge SHA, scenario ids) of a package's `work_package_acceptance/v1` evidence."""
    evidence = package.get("evidence")
    evidence = evidence.get("evidence") if isinstance(evidence, dict) else None
    if package.get("status") != "accepted" or not isinstance(evidence, dict):
        return None
    number, sha, scenarios = (evidence.get(key) for key in ("pr_number", "merge_sha", "scenarios"))
    if not str(number or "").isdigit() or not sha or not isinstance(scenarios, dict) or not scenarios:
        return None
    return int(number), str(sha), sorted(scenarios)


def packages_of(record: Any, head: dict) -> list[dict]:
    keys = [head.get("project_key")]
    if head["kind"] == "tranche":
        keys = [project["key"] for project in branch_model.tranche_projects(record, head["number"])]
    return [package for key in keys for package in branch_model.project_work_packages(record, key)]


def package_sources(repo: str, number: int, sha: str, wanted: set[str], made: str) -> tuple[dict[str, str], str]:
    """The bodies that declare the wanted scenarios: the issues the package's PR closed, or the PR."""
    pull = pr_facts.gh_object(f"PR #{number}", f"repos/{repo}/pulls/{number}")
    if not pull.get("merged") or str(pull.get("merge_commit_sha")).lower() != sha.lower():
        return {}, f"PR #{number} is not merged as {sha[:12]}"
    if pr_facts.when(made) < pr_facts.when(pull["merged_at"]):
        return {}, f"the record of {made} is older than the merge of PR #{number} at {pull['merged_at']}"
    body = pull.get("body") or ""
    closed = dict.fromkeys(pr_facts.body_keywords(body, repo) + pr_facts.github_closing(repo, number))
    found: dict[str, str] = {}
    for where, issue in closed:
        if where.lower() != repo.lower():
            continue
        row = pr_facts.gh_object(f"issue #{issue}", f"repos/{repo}/issues/{issue}")
        text = row.get("body") or ""
        if "pull_request" not in row and wanted & set(contract.scenario_verify_ids(text)):
            found[f"issue-{issue}"] = text
    declared = {name for text in found.values() for name in contract.scenario_verify_ids(text)}
    # A work-package anchor carries no scenarios; then its PR does (ADR 0043).
    if (wanted - declared) & set(contract.scenario_verify_ids(body)):
        found[f"pr-{number}"] = body
    return found, ""


def plan_rollup(repo: str, pull: dict, head: dict, record: Any, made: str) -> tuple[dict[str, str], dict, list[str]]:
    base, body = pull["base"]["ref"], pr_facts.live_text(pull.get("body"))
    verdict = branch_model.rollup_verdict(record, pull["head"]["ref"], base, body=body)
    gaps = [f"`{gap['code']}`: {gap['message']}" for gap in verdict["gaps"]]
    if gaps:
        return {}, {}, gaps
    sources: dict[str, str] = {}
    required: dict[str, list[str]] = {}
    seen: dict[tuple[int, str], set[str]] = {}
    for package in packages_of(record, head):
        name = f"{package['id']} ({package.get('title') or 'untitled'})"
        proof = accepted_on(package)
        if proof is None:
            gaps.append(f"`rollup_package_unproven`: package {name} has no accepted PR with scenarios")
            continue
        number, sha, ids = proof
        required[name] = ids
        seen.setdefault((number, sha), set()).update(ids)
    for (number, sha), ids in seen.items():
        found, problem = package_sources(repo, number, sha, ids, made)
        missing = ids - {name for text in found.values() for name in contract.scenario_verify_ids(text)}
        if not problem and missing:
            problem = f"no issue or text of PR #{number} declares {', '.join(sorted(missing))}"
        if problem:
            names = ", ".join(name for name, own in required.items() if ids & set(own))
            gaps.append(f"`rollup_package_unproven`: {problem}; needed by {names}")
        sources.update(found)
    return sources, required, gaps


def plan_unit(repo: str, number: int, pull: dict, record: Any) -> tuple[dict[str, str], list[str]]:
    verdict = branch_model.target_verdict(pull["head"]["ref"], pull["base"]["ref"], record)
    gaps = [f"`{gap['code']}`: {gap['message']}" for gap in verdict["gaps"]]
    if gaps:
        return {}, gaps
    facts = pr_facts.collect(repo, number)
    issues = facts["closing_issues"]
    if not issues:
        return {}, ["`hierarchy_pr_without_issue`: this PR closes no issue, so nothing would be tested"]
    sources = {
        f"issue-{row['number']}": row.get("body") or ""
        for row in issues
        # An anchor may declare nothing itself; any other issue without a scenario is refused later.
        if contract.WORK_PACKAGE_LABEL not in [label["name"] for label in row["labels"]]
        or contract.scenario_verify_ids(row.get("body") or "")
    }
    declared = {name for text in sources.values() for name in contract.scenario_verify_ids(text)}
    body = pull.get("body") or ""
    if set(contract.scenario_verify_ids(body)) - declared:
        sources[f"pr-{number}"] = body
    if not sources or not all(contract.scenario_verify_ids(text) for text in sources.values()):
        gaps.append("`hierarchy_pr_without_scenario`: an issue this PR closes declares no scenario")
    return sources, gaps


def plan(args: argparse.Namespace) -> int:
    # A tranche reads the PR and the issues of every package, one after the other.
    pr_facts.BUDGET = 600
    pull = pr_facts.gh_object("the pull request", f"repos/{args.repo}/pulls/{args.pr}")
    head_ref, base_ref = pull["head"]["ref"], pull["base"]["ref"]
    if not (head_ref.startswith(LEVELS) or base_ref.startswith(LEVELS)):
        print(f"rollup-scenarios: {head_ref} -> {base_ref} is outside the hierarchy", file=sys.stderr)
        return 2
    record = branch_model.load_record(args.record)
    head = branch_model.parse_branch(head_ref)
    rollup = head_ref.startswith(LEVELS)
    required: dict[str, list[str]] = {}
    if head is None:
        sources, gaps = {}, [f"`unknown_branch_shape`: {head_ref} is no branch of the hierarchy"]
    elif rollup:
        # Only live_record.py writes this file: a pinned snapshot cannot stand in for the published one.
        made = json.loads((Path(args.record) / live_record.STAMP).read_text(encoding="utf-8"))["generated_at"]
        sources, required, gaps = plan_rollup(args.repo, pull, head, record, made)
    else:
        sources, gaps = plan_unit(args.repo, args.pr, pull, record)
    if gaps:
        for gap in gaps:
            print(log_line(f"refused: {gap}"))
        return 1
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    arguments: list[str] = []
    for name, text in sources.items():
        path = out / f"{name}.md"
        path.write_text(text, encoding="utf-8")
        arguments += ["--issue-body", str(path)]
    if not rollup:
        # A unit's PR carries a DoD row per scenario; a roll-up has no such table.
        (out / "pr.md").write_text(pull.get("body") or "", encoding="utf-8")
        arguments += ["--pr-body", str(out / "pr.md")]
    (out / "attest-args.txt").write_text("\n".join(arguments) + "\n", encoding="utf-8")
    (out / "plan.json").write_text(json.dumps({"required": required}), encoding="utf-8")
    print(log_line(f"{head_ref} -> {base_ref}: {len(required)} package(s), scenarios from {', '.join(sources)}"))
    return 0


def prove(args: argparse.Namespace) -> int:
    """Every scenario on record ran and passed. Postponed is not passed."""
    required = json.loads(Path(args.plan).read_text(encoding="utf-8"))["required"]
    rows = {row["id"]: row for row in json.loads(Path(args.attested).read_text(encoding="utf-8"))["scenarios"]}
    gaps = [] if rows else ["no scenario was judged"]
    for package, ids in required.items():
        for name in ids:
            row = rows.get(name)
            if row is None or row.get("deferred") or row.get("passed") is not True:
                said = "was not run" if row is None else row.get("detail") or "did not pass"
                gaps.append(f"package {package}: scenario {name} {said}")
    for gap in gaps:
        print(log_line(f"refused: `rollup_scenario_unproven`: {gap}"))
    if not gaps:
        print(f"every scenario of {len(required)} package(s) passed; {len(rows)} judged in all")
    return 1 if gaps else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    one = commands.add_parser("plan")
    one.add_argument("--repo", required=True)
    one.add_argument("--pr", required=True, type=int)
    one.add_argument("--record", required=True)
    one.add_argument("--out", required=True)
    two = commands.add_parser("prove")
    two.add_argument("--plan", required=True)
    two.add_argument("--attested", required=True)
    args = parser.parse_args(argv)
    try:
        return plan(args) if args.command == "plan" else prove(args)
    except (pr_facts.Unreadable, OSError, ValueError, KeyError, TypeError) as error:
        print(log_line(f"rollup-scenarios: unreadable: {type(error).__name__}: {error}"), file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
