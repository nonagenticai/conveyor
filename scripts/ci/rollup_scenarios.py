#!/usr/bin/env python3
"""Which scenarios a project PR, a tranche PR or an old package PR must prove (#4626).

  rollup_scenarios.py plan  --repo OWNER/NAME --pr N --record PATH --out DIR
  rollup_scenarios.py prove --plan DIR/plan.json --attested unit-verification.json
  rollup_scenarios.py receipt --repo OWNER/NAME --pr N --out receipt.json

The `scenario-attest` job runs `plan`, then `scenario_attest.py` with the arguments `plan` wrote, then
`prove`. It does so for every PR whose head or base is a `project/` or `tranche/` branch (ADR 0044).
Every other PR keeps the rule of the job itself.

  * A project PR (head `project/<KEY>`) lists every package of the project by full id with its
    scenarios. The published record says which packages belong there, so none can be left out. A
    scenario that the record, a merged package PR or an issue this PR closes gives may not be left out
    either. Every listed scenario runs and passes at the PR head.
  * A tranche PR (head `tranche/<n>-<slug>`) takes its scenarios from the programme record: each
    package names the merged PR it was accepted on and its scenarios.
  * A package PR (head `wp/`) exists only from before `branch_model.PACKAGE_PR_UNTIL`. It is judged on
    the issues it closes, read by `pr_facts.py`. GitHub keeps no list of closed issues for a base other
    than main (measured on #4287), so an empty list is no answer.
  * The base branch and the `Rolls-up:` line are judged here too, because `checks` needs this job and
    does not need `branch-model`.

`receipt` runs after the merge of a project PR. No workflow runs on that merge commit. The tranche
branch takes a squash merge of an up-to-date head only, so the commit holds the very tree that CI
tested; `receipt` checks that on GitHub and then writes the acceptance evidence for the packages.

Exit 0 planned or proven, 1 refused (each reason named), 2 an unreadable fact or file.
"""

from __future__ import annotations

import argparse
import io
import json
import re
import subprocess
import sys
import zipfile
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

import branch_model  # noqa: E402
import issue_contract as contract  # noqa: E402
import live_record  # noqa: E402
import pr_facts  # noqa: E402
import sync_main  # noqa: E402
import work_package_lineage as lineage  # noqa: E402
from scenario_attest import log_line  # noqa: E402

LEVELS = ("project/", "tranche/")
# How the engine reads a merged PR body: it wants a receipt for each of these, in prose or not
# (`verify_scenario_ids`, crates/actions/src/spine/mod.rs).
ENGINE_ID_RE = re.compile(r"@verify=([A-Za-z0-9._:-]+)")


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


def changed_since(repo: str, pull: dict, key: str, made: str) -> str:
    """What changed in the project after the record was made, by GitHub's own clock; empty when nothing did.

    An author sets the date of a commit, so the push log of the branch counts. A change of the scope in the
    database itself leaves no trace on GitHub, unless the new package has an anchor issue.
    """
    ref, sha = pull["head"]["ref"], pull["head"]["sha"]
    log = pr_facts.gh_object("the push log of the project", f"repos/{repo}/activity?ref=refs/heads/{ref}&per_page=1",
                             "--jq", "{pushes: .}")["pushes"]
    if not log or log[0]["after"] != sha:
        return f"GitHub's push log does not say when {sha[:12]} reached {ref}"
    if pr_facts.when(made) < pr_facts.when(log[0]["timestamp"]):
        return f"{ref} changed at {log[0]['timestamp']}"
    newest = pr_facts.gh_object(
        "the anchors of the project", f"repos/{repo}/issues?labels={contract.WORK_PACKAGE_LABEL},{key}"
        "&state=all&sort=created&direction=desc&per_page=1", "--jq", "{issues: .}")["issues"]
    if newest and pr_facts.when(made) < pr_facts.when(newest[0]["created_at"]):
        return f"the package anchor #{newest[0]['number']} is of {newest[0]['created_at']}"
    return ""


def plan_project(repo: str, pull: dict, head: dict, record: Any, made: str) -> tuple[dict[str, str], dict, list[str]]:
    """The scenarios of the packages that the one PR of a project lists."""
    body, base = pull.get("body") or "", pull["base"]["ref"]
    verdict = branch_model.rollup_verdict(record, pull["head"]["ref"], base, body=body)
    gaps = [f"`{gap['code']}`: {gap['message']}" for gap in verdict["gaps"]]
    if gaps:
        return {}, {}, gaps
    # The list was compared with the scope in this record, so an older scope proves nothing.
    late = changed_since(repo, pull, head["project_key"], made)
    if late:
        return {}, {}, [f"`record_out_of_date`: the record is of {made}, but {late}; refresh its data, let "
                        "publish-pack.yml publish it from main, then run this check again"]
    entries = lineage.package_list(body)[0]
    listed = {name for entry in entries for name in entry["scenarios"]}
    stray = set(ENGINE_ID_RE.findall(body)) - listed
    if stray:
        gaps.append(f"`package_scenario_unlisted`: the body also names {', '.join(sorted(stray))} outside the list; "
                    "no package could be accepted on this PR, because the engine wants a result for each id")
    declared: dict[str, set[str]] = {}
    for row in pr_facts.gh_rows(
        "the merged package PRs", f"repos/{repo}/pulls?state=closed&base=project/{head['project_key']}&per_page=100",
        "--jq", ".[] | {number, merged_at, body} | tojson"):
        if row["merged_at"]:
            text = row["body"] or ""
            specs = {spec["id"] for spec in lineage.scenario_specs(text) if spec["id"]}
            declared[f"PR #{row['number']}, merged into this project,"] = specs | set(contract.scenario_verify_ids(text))
    for row in pr_facts.collect(repo, pull["number"])["closing_issues"]:
        declared[f"issue #{row['number']}, which this PR closes,"] = set(contract.scenario_verify_ids(row.get("body") or ""))
    for where, names in declared.items():
        if names - listed:
            gaps.append(f"`package_scenario_missing`: {where} has {', '.join(sorted(names - listed))}; "
                        "list it under its package")
    return ({f"package-{entry['id']}": entry["text"] for entry in entries},
            {entry["id"]: entry["scenarios"] for entry in entries}, gaps)


def plan_rollup(repo: str, pull: dict, head: dict, record: Any, made: str) -> tuple[dict[str, str], dict, list[str]]:
    if head["kind"] == "project":
        return plan_project(repo, pull, head, record, made)
    verdict = branch_model.rollup_verdict(record, pull["head"]["ref"], pull["base"]["ref"], body=pull.get("body") or "")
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
    late = branch_model.package_pr_gaps(pull["head"]["ref"], pull.get("created_at"))
    gaps = [f"`{gap['code']}`: {gap['message']}" for gap in verdict["gaps"] + [one.as_dict() for one in late]]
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
    elif head["kind"] == "sync":
        # It lists nothing. What it must prove is that all of it comes from main (`branch-model` too).
        sources, gaps = {}, [f"`{gap.code}`: {gap.message}" for gap in branch_model.pr_target_gaps(head_ref, base_ref)]
        gaps = gaps or sync_main.judge(f"refs/remotes/origin/{base_ref}", pull["head"]["sha"], "refs/remotes/origin/main")[0]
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
    synced = head is not None and head["kind"] == "sync"
    if not rollup and not synced:
        # A unit's PR carries a DoD row per scenario; a roll-up has no such table.
        (out / "pr.md").write_text(pull.get("body") or "", encoding="utf-8")
        arguments += ["--pr-body", str(out / "pr.md")]
    (out / "attest-args.txt").write_text("\n".join(arguments) + "\n", encoding="utf-8")
    (out / "plan.json").write_text(json.dumps({"required": required, "sync": synced}), encoding="utf-8")
    print(log_line(f"{head_ref} -> {base_ref}: {len(required)} package(s), scenarios from {', '.join(sources) or 'none, only main'}"))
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


def tested_record(repo: str, head_sha: str) -> dict | None:
    """What the `scenario-attest` job of a finished, successful CI run recorded at this PR head."""
    name = f"unit-verification-{head_sha}"
    listed = pr_facts.gh_object("the artifacts", f"repos/{repo}/actions/artifacts?name={name}&per_page=100")["artifacts"]
    for row in sorted(listed, key=lambda one: one["created_at"], reverse=True):
        if row["name"] != name or row["expired"]:
            continue
        run = pr_facts.gh_object("its run", f"repos/{repo}/actions/runs/{row['workflow_run']['id']}")
        if (run["path"].split("@")[0], run["event"], run["conclusion"], run["head_sha"]) != (
                ".github/workflows/ci-public.yml", "pull_request", "success", head_sha):
            continue
        done = subprocess.run(["gh", "api", f"repos/{repo}/actions/artifacts/{row['id']}/zip"],
                              capture_output=True, timeout=60)
        if done.returncode:
            raise pr_facts.Unreadable(f"artifact {row['id']}: {done.stderr.decode(errors='replace')[-200:]}")
        with zipfile.ZipFile(io.BytesIO(done.stdout)) as box:
            record = json.loads(box.read("unit-verification.json"))
        if record.get("producer") == "scenario-attest" and record.get("head_sha") == head_sha:
            return record
    return None


def receipt(args: argparse.Namespace) -> int:
    """The acceptance evidence of a merged PR: what passed on the tree its merge commit holds."""
    pull = pr_facts.gh_object("the pull request", f"repos/{args.repo}/pulls/{args.pr}")
    merge, head = pull.get("merge_commit_sha"), pull["head"]["sha"]
    if not pull.get("merged") or not merge:
        print(f"refused: `receipt_pr_not_merged`: PR #{args.pr} has no merge commit yet")
        return 1
    trees = [pr_facts.gh_object(f"commit {sha[:12]}", f"repos/{args.repo}/git/commits/{sha}")["tree"]["sha"]
             for sha in (merge, head)]
    if trees[0] != trees[1]:
        print(f"refused: `receipt_tree_differs`: merge commit {merge[:12]} does not hold the tree tested at {head[:12]}")
        return 1
    record = tested_record(args.repo, head)
    if record is None:
        print(f"refused: `receipt_record_missing`: no successful CI run left a scenario record at {head[:12]}")
        return 1
    rows = {row["id"]: row for row in record["scenarios"]}
    wanted = ENGINE_ID_RE.findall(pull.get("body") or "")
    left = [name for name in wanted if rows.get(name, {}).get("passed") is not True or rows[name].get("deferred")]
    if left or not wanted:
        print(log_line(f"refused: `receipt_scenario_unproven`: {', '.join(left) or 'the PR names no scenario'}"))
        return 1
    proof = {"result": "pass", "sha": merge, "proven_at": head, "tree": trees[0]}
    Path(args.out).write_text(json.dumps({
        "pr_number": args.pr, "merge_sha": merge, "scenarios": dict.fromkeys(wanted, proof)}, indent=2) + "\n", encoding="utf-8")
    print(f"receipt: {len(set(wanted))} scenario(s) of PR #{args.pr} at merge commit {merge}")
    return 0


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
    three = commands.add_parser("receipt")
    three.add_argument("--repo", required=True)
    three.add_argument("--pr", required=True, type=int)
    three.add_argument("--out", required=True)
    args = parser.parse_args(argv)
    try:
        return {"plan": plan, "prove": prove, "receipt": receipt}[args.command](args)
    except (pr_facts.Unreadable, OSError, subprocess.SubprocessError, zipfile.BadZipFile, ValueError, KeyError, TypeError) as error:
        print(log_line(f"rollup-scenarios: unreadable: {type(error).__name__}: {error}"), file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
