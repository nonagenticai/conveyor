#!/usr/bin/env python3
"""Assemble a programme project's closure package — the release flow's evidence half (#1155).

The package is the exact payload `governed_assets.compose` accepts for kind "closure": a title,
a Markdown body and the evidence rows. This flow deliberately does NOT call the application:
composing and submitting the asset is the approver's act (`governed_assets.compose`, then
`governed_assets.submit`), because a session must not write a decision (skill `project-manager`,
SPEC_V2 §5.4). The package is written to --out and printed to the job summary in the workflow.

Usage:
  python3 scripts/release.py verify --project S14 --repo O/R --sha <sha> --run-url <url> \
      --commands run --out /tmp/closure.json
  python3 scripts/release.py --self-test
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys
from datetime import datetime, timezone

ROOT = pathlib.Path(__file__).resolve().parent.parent
REGISTER = ROOT / "seed" / "programme.json"


def fail(message: str) -> "NoReturn":  # noqa: F821 - NoReturn is typing-only
    print(f"release: {message}", file=sys.stderr)
    raise SystemExit(1)


def load_register(path: pathlib.Path = REGISTER) -> dict:
    try:
        return json.loads(path.read_text())
    except (OSError, json.JSONDecodeError) as error:
        fail(f"cannot read the programme register {path}: {error}")


def find_project(projects: list[dict], key: str) -> dict | None:
    for project in projects:
        if str(project.get("key", "")).upper() == key.upper():
            return project
    return None


def gh_json(args: list[str]) -> dict:
    result = subprocess.run(["gh", *args], capture_output=True, text=True)
    if result.returncode != 0:
        fail(f"gh {' '.join(args)} failed: {result.stderr.strip() or result.stdout.strip()}")
    try:
        return json.loads(result.stdout)
    except json.JSONDecodeError as error:
        fail(f"gh {' '.join(args)} returned unparseable JSON: {error}")


def scenario_ids(body: str) -> list[str]:
    return sorted(set(re.findall(r"@verify=([A-Za-z0-9._-]+)", body or "")))


def collect_issues(project: dict, repo: str) -> list[dict]:
    rows = []
    for number in project.get("meta", {}).get("issues") or []:
        issue = gh_json(["api", f"repos/{repo}/issues/{number}"])
        rows.append(
            {
                "number": int(number),
                "state": issue.get("state"),
                "title": issue.get("title"),
                "scenarios": scenario_ids(issue.get("body") or ""),
            }
        )
    return rows


def render_body(package: dict) -> str:
    meta = package["meta"]
    lines = [
        f"# Closure package — {meta['project_name']} ({meta['project_key']})",
        "",
        f"- project key: `{meta['project_key']}`",
        f"- register status: {meta['project_status']}",
        f"- tranche: {meta['tranche']}",
        f"- plan: `{meta['plan']}`",
        f"- release run: {meta['run_url']}",
        f"- commit: `{meta['sha']}`",
        f"- executable checks: {meta['executable_checks']}",
        f"- captured at: {meta['captured_at']}",
        "",
        "## Issues and scenarios",
        "",
        "| issue | state | @verify scenarios |",
        "|---|---|---|",
    ]
    for row in meta["issues"]:
        ids = ", ".join(f"`{value}`" for value in row["scenarios"]) or "none declared"
        lines.append(f"| #{row['number']} {row['title']} | {row['state']} | {ids} |")
    lines += [
        "",
        "## Decision",
        "",
        "This package carries evidence, not a decision. The approver records the decision with",
        "`governed_assets.compose` (this payload) and `governed_assets.submit`; the approval is a",
        "separate, human act.",
        "",
    ]
    return "\n".join(lines)


def build_package(
    project: dict,
    issues: list[dict],
    sha: str,
    run_url: str,
    commands: str,
    now: str | None = None,
) -> dict:
    key = str(project["key"])
    meta = project.get("meta") or {}
    package = {
        "kind": "closure",
        "title": f"Closure — {project['name']} ({key})",
        "meta": {
            "project_key": key,
            "project_name": project["name"],
            "project_status": project.get("status"),
            "tranche": meta.get("tranche"),
            "plan": meta.get("plan"),
            "sha": sha,
            "run_url": run_url,
            "executable_checks": commands,
            "captured_at": now or datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
            "issues": issues,
        },
    }
    package["body"] = render_body(package)
    return package


def verify(args: argparse.Namespace) -> int:
    register = load_register()
    projects = register.get("projects") or []
    project = find_project(projects, args.project)
    if project is None:
        fail(f"unknown project '{args.project}' — not in seed/programme.json ({len(projects)} entries)")
    issues = collect_issues(project, args.repo)
    package = build_package(project, issues, args.sha, args.run_url, args.commands)
    pathlib.Path(args.out).write_text(json.dumps(package, indent=2) + "\n")
    print(f"release: {package['meta']['project_key']} — {len(issues)} issue(s), package at {args.out}")
    return 0


def self_test() -> int:
    projects = [
        {"key": "S14", "name": "Independent deployment", "status": "closed", "meta": {"tranche": 5, "issues": [1]}}
    ]
    assert find_project(projects, "s14") is not None, "case-insensitive lookup"
    package = build_package(
        find_project(projects, "S14"),
        [{"number": 1, "state": "closed", "title": "unit", "scenarios": ["P1.1"]}],
        "abc123",
        "https://example.invalid/run/1",
        "run",
        now="2026-12-01T00:00:00Z",
    )
    assert package["kind"] == "closure", "kind"
    assert "S14" in package["title"], "title names the key"
    assert package["meta"]["issues"][0]["scenarios"] == ["P1.1"], "scenario rows"
    assert "governed_assets.submit" in package["body"], "the decision statement is present"
    assert "approver" in package["body"], "the decision stays the approver's"
    source = pathlib.Path(__file__).read_text()
    # The needle is built at runtime so the literal does not appear in this file and make the
    # assertion pass on its own line.
    approve_action = ".".join(["governed_assets", "approve"])
    assert approve_action not in source, "the flow never calls approve"
    invocations = "/" + "invocations"
    assert invocations not in source, "the flow never calls the application"
    try:
        find_project(projects, "nope") or fail("unknown project 'nope' — not in the register")
    except SystemExit as error:
        assert error.code == 1, "unknown project refuses"
    else:
        raise AssertionError("an unknown project must refuse")
    print("self-test: ok")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Assemble a project's closure package")
    parser.add_argument("--self-test", action="store_true", help="run the fixtures and exit")
    parser.add_argument("command", nargs="?", choices=["verify"])
    parser.add_argument("--project")
    parser.add_argument("--repo")
    parser.add_argument("--sha")
    parser.add_argument("--run-url")
    parser.add_argument("--commands", choices=["run", "skipped"], default="run")
    parser.add_argument("--out")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.command != "verify" or not all([args.project, args.repo, args.sha, args.run_url, args.out]):
        parser.error("verify needs --project --repo --sha --run-url --out, or use --self-test")
    return verify(args)


if __name__ == "__main__":
    raise SystemExit(main())
