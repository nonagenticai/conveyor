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
    either. Every listed scenario runs and passes at the PR head. The scenarios of a package are those of
    its anchor issue, word for word (`source_gaps`), and each names a check in this repository that the
    project touched, or says why not (`check_gaps`).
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
import hashlib
import io
import json
import re
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

import branch_model  # noqa: E402
import issue_contract as contract  # noqa: E402
import live_record  # noqa: E402
import pr_contract  # noqa: E402
import pr_facts  # noqa: E402
import pr_route  # noqa: E402
import sync_main  # noqa: E402
import work_package_lineage as lineage  # noqa: E402
from scenario_attest import log_line  # noqa: E402

LEVELS = ("project/", "tranche/")
# How the engine reads a merged PR body: it wants a receipt for each of these, in prose or not
# (`verify_scenario_ids`, crates/actions/src/spine/mod.rs).
UNCHANGED_RE = re.compile(r"^[ \t]*Unchanged-check:[ \t]*`?(?P<id>[A-Za-z0-9._:/-]+?)`?:?[ \t]+(?:[—–-]+[ \t]+)?(?P<why>\S.*?)[ \t]*$", re.M)
# A script outside the test folders is a check when its name says so.
CHECK_NAME_RE = re.compile(r"^(?:check|verify|audit)[-_]", re.I)
ENGINE_ID_RE = re.compile(r"@verify=([A-Za-z0-9._:-]+)")


def list_digest(repo: str, pull: dict) -> str:
    """What the text of a PR decides about its attestation: the packages, their scenarios, the closed issues.

    `prove` writes it into the record and `pr_checks_verdict.py` compares it with the live text, so a list
    that is edited after the tests ran does not merge on them. The list of a tranche is the published
    record, not its text; `pr-contract` judges the issues that it closes after every edit.
    """
    body = (pull.get("body") or "").replace("\r\n", "\n")
    decides: Any = "tranche"
    if not pull["head"]["ref"].startswith("tranche/"):
        closes = pr_facts.body_keywords(body, repo) + pr_facts.closing_keywords(pull.get("title") or "", repo)
        section = lineage.scenario_section(body) or ""
        decides = {
            "packages": [[entry["id"], [line.rstrip() for line in entry["text"].splitlines()]]
                         for entry in lineage.package_list(body)[0]],
            "scenarios": [line.rstrip() for line in section.splitlines()],
            "ids": sorted(set(ENGINE_ID_RE.findall(body))),
            "closes": sorted({f"{where.lower()}#{issue}" for where, issue in closes}),
        }
    return hashlib.sha256(json.dumps(decides).encode()).hexdigest()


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


def scenario_facts(text: str) -> dict[str, dict]:
    """What each scenario claims and which command proves it, without the layout around it."""
    commands = contract.scenario_verify_commands(text)
    reasons = {match["id"]: " ".join(match["why"].split()) for match in UNCHANGED_RE.finditer(text)}
    return {
        row["key"]: {
            "name": " ".join(row["name"].split()),
            **{part: [" ".join(line.split()) for line in row[part]] for part in ("given", "when", "then")},
            "command": commands.get(row["key"], ""), "reason": reasons.get(row["key"], "")}
        for row in contract._scenario_detail(text)  # noqa: SLF001 — the one parser of a scenario
    }


def source_gaps(repo: str, entries: list[dict], key: str = "", record: Any = None) -> list[str]:
    """Where the list differs from the anchor issue of each package. The record holds ids and no commands,
    so the anchor is the source. Who may write the PR may also write the issue: this makes a change of the
    scenarios visible in the history of that issue, and does not make it independent. Ids are compared in
    full: anchors of this project whose id the record does not know are named, never guessed."""
    found = pr_contract.package_anchors(repo)
    known = {str(node.get("id")).lower() for node in (record or {}).get("wbs_nodes") or []}
    old = [f"#{row['number']} carries `wp:{wp_id}`" for wp_id, rows in sorted(found.items()) if known and wp_id not in known
           for row in rows if key and key in row["labels"]]
    stale = f" The record does not know the id on these anchors of {key}: {', '.join(old)}; give the right one the id of the record." if old else ""
    write = ("write them there under `## Parts and acceptance criteria`, with a `Verify:` line each, and copy them into this list "
             "(example: docs/plans/03-DELIVERY.md § One pull request per project)")
    gaps: list[str] = []
    for entry in entries:
        wp_id, rows = entry["id"], found.get(entry["id"], [])
        if not rows:
            gaps.append(f"`package_anchor_missing`: work package {wp_id} has no anchor issue. Make one with the labels "
                        f"`{contract.WORK_PACKAGE_LABEL}` and `wp:{wp_id}`; its scenarios come from there: {write}.{stale}")
            continue
        if len(rows) > 1:
            several = ", ".join(f"#{row['number']}" for row in rows)
            gaps.append(f"`package_anchor_ambiguous`: {several} all carry `wp:{wp_id}`; one issue is the anchor of a package")
            continue
        number, source, listed = rows[0]["number"], scenario_facts(rows[0]["body"] or ""), scenario_facts(entry["text"])
        if not source:
            gaps.append(f"`package_anchor_empty`: anchor #{number} of work package {wp_id} has no scenarios; {write}")
            continue
        if source.keys() - listed.keys():
            gaps.append(f"`package_scenario_missing`: anchor #{number} also has {', '.join(sorted(source.keys() - listed.keys()))}; "
                        f"list it under work package {wp_id}")
        if listed.keys() - source.keys():
            gaps.append(f"`package_scenario_unsourced`: {', '.join(sorted(listed.keys() - source.keys()))} of work package {wp_id} "
                        f"is not in anchor #{number}; {write}")
        for name in sorted(source.keys() & listed.keys()):
            other = [part for part, said in source[name].items() if listed[name][part] != said]
            if other:
                gaps.append(f"`package_scenario_differs`: {name} of work package {wp_id} is not what anchor #{number} says "
                            f"({', '.join(other)}); the anchor decides")
    return gaps


def rust_test_files(command: str) -> list[str]:
    """The test files behind `-p <package> --test <target> [<module>::<test>]`."""
    package = re.search(r"(?<=\s)(?:-p|--package)[\s=]+([\w-]+)", command)
    manifests = subprocess.run(["git", "ls-files", "--", "*Cargo.toml"], capture_output=True, text=True, check=True).stdout.split()
    files: list[str] = []
    for manifest in manifests if package else ():
        cargo = tomllib.loads(Path(manifest).read_text(encoding="utf-8"))
        if cargo.get("package", {}).get("name") != package[1]:
            continue
        declared = {row.get("name"): row.get("path") for row in cargo.get("test", [])}
        for target in re.findall(r"--test[\s=]+([\w-]+)", command):
            root = Path(manifest).parent / (declared.get(target) or f"tests/{target}.rs")
            # Many crates group their tests in one target; there the test is in the file of its module.
            modules = re.findall(r"(?<=\s)(\w+)::", command) if root.name == "all.rs" else []
            files += [str(path) for path in ([root.with_name(f"{name}.rs") for name in modules] or [root]) if path.is_file()]
    return files


def check_files(command: str) -> list[str]:
    """The tests or checks in this repository that a `Verify:` command names."""
    route = contract.verify_route(command)[0]
    if route == "test:rust" and "--test" in command:
        return rust_test_files(command)
    names = [word.split("::", 1)[0].removeprefix("./") for word in command.split()]
    return [name for name in names if Path(name).is_file() and (
        route.startswith("test:") or pr_contract.is_test_path(name) or CHECK_NAME_RE.match(Path(name).name))]


def check_gaps(entries: list[dict], changed: set[str]) -> list[str]:
    """A scenario names a check that exists and that the project adds or changes, or says why it does not.

    A command that proves nothing cannot be recognised in general, and GitHub does not say which package a
    commit of the project belongs to. Whether the check proves the scenario of this package rests on the
    reviewer, who sees every `Unchanged-check:` reason in the PR and in the log.
    """
    gaps: list[str] = []
    for entry in entries:
        for name, said in scenario_facts(entry["text"]).items():
            where = f"{name} of work package {entry['id']}"
            if contract.verify_route(said["command"])[0] == "produced":
                gaps.append(f"`package_scenario_after_merge`: {where} is proven on live, and this work is live only after its "
                            "tranche has merged. Put it in the acceptance issue of the tranche; give the package a scenario "
                            "that a test proves here (docs/plans/03-DELIVERY.md)")
                continue
            files = check_files(said["command"])
            if not files:
                gaps.append(f"`package_check_unnamed`: `{said['command']}` of {where} names no test or check that exists in this repository")
            elif not changed & set(files):
                if len(said["reason"]) < pr_route.MIN_REASON or said["reason"].startswith("<"):
                    gaps.append(f"`package_check_untouched`: this PR does not change {', '.join(files)}, which proves {where}. Add or extend "
                                f"a test, or state `Unchanged-check: {name} — <why this existing check proves it>` below its `Verify:` line, "
                                "in the anchor and in this list")
                else:
                    pr_route.annotate("notice", f"for the reviewer: {where} rests on {', '.join(files)}, which this PR does not change: {said['reason']}")
    return gaps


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
    facts = pr_facts.collect(repo, pull["number"])
    gaps += source_gaps(repo, entries, head["project_key"], record) + check_gaps(entries, set(facts["changed_files"]))
    for row in facts["closing_issues"]:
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
    (out / "plan.json").write_text(json.dumps({
        "required": required, "sync": synced, "list_digest": list_digest(args.repo, pull)}), encoding="utf-8")
    print(log_line(f"{head_ref} -> {base_ref}: {len(required)} package(s), scenarios from {', '.join(sources) or 'none, only main'}"))
    return 0


def prove(args: argparse.Namespace) -> int:
    """Every scenario on record ran and passed. Postponed is not passed."""
    planned = json.loads(Path(args.plan).read_text(encoding="utf-8"))
    record = json.loads(Path(args.attested).read_text(encoding="utf-8"))
    required, rows = planned["required"], {row["id"]: row for row in record["scenarios"]}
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
        # Only a proven list gets its digest: without one the record lets no text pass.
        Path(args.attested).write_text(json.dumps({**record, "list_digest": planned["list_digest"]}, indent=2) + "\n", encoding="utf-8")
        print(f"every scenario of {len(required)} package(s) passed; {len(rows)} judged in all")
    return 1 if gaps else 0


def read_record(repo: str, artifact: int) -> dict:
    done = subprocess.run(["gh", "api", f"repos/{repo}/actions/artifacts/{artifact}/zip"], capture_output=True, timeout=60)
    if done.returncode:
        raise pr_facts.Unreadable(f"artifact {artifact}: {done.stderr.decode(errors='replace')[-200:]}")
    with zipfile.ZipFile(io.BytesIO(done.stdout)) as box:
        return json.loads(box.read("unit-verification.json"))


def attested_digest(repo: str, run: int, head_sha: str) -> str | None:
    """The list that the newest `scenario-attest` job of this CI run proved at this head, or None."""
    name = f"unit-verification-{head_sha}"
    rows = pr_facts.gh_object("the artifacts of the suite", f"repos/{repo}/actions/runs/{run}/artifacts?name={name}&per_page=100")["artifacts"]
    rows = sorted((row for row in rows if row["name"] == name and not row["expired"]), key=lambda row: row["created_at"])
    record = read_record(repo, rows[-1]["id"]) if rows else {}
    mine = record.get("producer") == "scenario-attest" and record.get("head_sha") == head_sha
    return record.get("list_digest") if mine else None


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
        record = read_record(repo, row["id"])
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
    if record.get("list_digest") != list_digest(args.repo, pull):
        print("refused: `receipt_list_changed`: the merged PR lists other packages, scenarios or issues than the ones that were tested")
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
