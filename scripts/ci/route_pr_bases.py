#!/usr/bin/env python3
"""Route every open pull request to its ADR 0044 base branch.

    main  <-  tranche/<n>-<slug>  <-  project/<KEY>  <-  wp/<project-key>-<wp8>-<slug>

A pull request's base is fixed by its head shape (ADR 0044, `docs/plans/hierarchical-branch-
merge-ci.md` §2):

  * `wp/<project-key>-<wp8>-<slug>` -> `project/<project-key>` (never `main`)
  * `project/<KEY>`                 -> the tranche branch of the project's tranche in the record
  * `tranche/<n>-<slug>`            -> `main`
  * legacy `issue/<n>-<slug>`       -> `main`

The hooks and the PR contract refuse a wrong base at creation; this sweep is the routing net
for a PR that already exists with a wrong base (created through the API, or before the hook was
installed) and for a PR whose project/tranche branch was created after the PR. It reads the open
PR list (`gh pr list --json number,headRefName,baseRefName` or a `--prs` fixture) and, with
`--apply`, re-targets each mis-based PR with `gh api -X PATCH repos/<repo>/pulls/<n> -f
base=<expected>`. Without `--apply` it prints the plan and changes nothing.

CLI:
    route_pr_bases.py --prs FILE [--record DIR] [--plan PATH] [--refs FILE] [--json]
    route_pr_bases.py --apply [--repo OWNER/NAME] [--json]

Exit codes: 0 nothing to route (or routed), 1 a route was refused (base branch absent) or a
PATCH failed, 2 unreadable input.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ensure_branch_hierarchy as hierarchy  # noqa: E402 — one record reader and slug rule

SCHEMA = "branch-route/v1"
DEFAULT_REPO = "nonagenticai/conveyor"
WP_HEAD_RE = re.compile(
    r"^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-(?P<slug>[a-z0-9][a-z0-9-]*)$"
)
PROJECT_HEAD_RE = re.compile(r"^project/(?P<key>[A-Za-z0-9][A-Za-z0-9._-]*)$")
TRANCHE_HEAD_RE = re.compile(r"^tranche/(?P<number>\d+)-(?P<slug>[a-z0-9][a-z0-9-]*)$")
LEGACY_HEAD_RE = re.compile(r"^issue/(?P<number>\d+)-.+$")


def expected_base(
    head: str, record: dict[str, Any], tranche_refs: dict[int, str]
) -> tuple[str | None, str | None]:
    """(expected base branch, reason-when-none). None means the head is not a routed shape."""
    match = WP_HEAD_RE.match(head)
    if match:
        return f"project/{match.group('project')}", None
    match = PROJECT_HEAD_RE.match(head)
    if match:
        key = match.group("key")
        tranche = record["projects"].get(key)
        if tranche is None:
            return None, f"project {key} has no tranche in the record"
        ref = tranche_refs.get(int(tranche))
        if ref is None:
            return None, f"project {key} names tranche {tranche}, which has no branch"
        return ref, None
    match = TRANCHE_HEAD_RE.match(head)
    if match:
        return "main", None
    if LEGACY_HEAD_RE.match(head):
        return "main", None
    return None, None


def route_plan(
    prs: list[dict[str, Any]],
    record: dict[str, Any],
    tranche_refs: dict[int, str],
    remote_refs: set[str] | None = None,
) -> dict[str, Any]:
    """The routing plan: each PR with its expected base, and the mis-based ones to re-target."""
    rows: list[dict[str, Any]] = []
    for pr in prs:
        head = str(pr.get("headRefName") or pr.get("head_ref") or "")
        base = str(pr.get("baseRefName") or pr.get("base_ref") or "")
        expected, reason = expected_base(head, record, tranche_refs)
        row: dict[str, Any] = {
            "number": pr.get("number"),
            "head": head,
            "base": base,
            "expected": expected,
        }
        if expected is None:
            row["action"] = "skip"
            if reason:
                row["reason"] = reason
        elif expected == base:
            row["action"] = "ok"
        elif remote_refs is not None and expected not in remote_refs:
            row["action"] = "refused"
            row["reason"] = f"expected base branch {expected} does not exist on the remote"
        else:
            row["action"] = "route"
        rows.append(row)
    return {
        "schema": SCHEMA,
        "rows": rows,
        "route": [row for row in rows if row["action"] == "route"],
        "refused": [row for row in rows if row["action"] == "refused"],
    }


def apply_routes(plan: dict[str, Any], repo: str) -> list[str]:
    """Re-target each planned PR base via the GitHub API. Returns the failed descriptions."""
    failed: list[str] = []
    for row in plan["route"]:
        number = row["number"]
        if number is None:
            failed.append(f"head {row['head']}: no PR number")
            continue
        proc = subprocess.run(
            [
                "gh",
                "api",
                "-X",
                "PATCH",
                f"repos/{repo}/pulls/{number}",
                "-f",
                f"base={row['expected']}",
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        if proc.returncode != 0:
            failed.append(
                f"#{number}: {(proc.stderr or proc.stdout).strip()[-200:]}"
            )
            continue
        row["routed"] = True
    return failed


def _print(payload: dict[str, Any], as_json: bool) -> None:
    if as_json:
        print(json.dumps(payload, indent=1, sort_keys=True))
        return
    for row in payload["rows"]:
        line = f"#{row['number']} {row['head']} base={row['base']} expected={row['expected']} [{row['action']}]"
        if row.get("reason"):
            line += f" {row['reason']}"
        print(line)
    print(
        f"branch-route: {len(payload['rows'])} open PR(s), {len(payload['route'])} to route, "
        f"{len(payload['refused'])} refused"
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--prs", metavar="FILE", help="open PRs JSON (default: gh pr list)")
    parser.add_argument("--record", default=str(hierarchy.DEFAULT_SNAPSHOT))
    parser.add_argument("--plan", default=str(hierarchy.DEFAULT_PLAN))
    parser.add_argument("--refs", metavar="FILE", help="ls-remote listing instead of git")
    parser.add_argument("--repo", default=DEFAULT_REPO)
    parser.add_argument("--apply", action="store_true", help="PATCH the mis-based PR bases")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)
    try:
        record = hierarchy.load_record(Path(args.record), Path(args.plan))
        if args.prs:
            prs = json.loads(Path(args.prs).read_text(encoding="utf-8"))
        else:
            proc = subprocess.run(
                [
                    "gh",
                    "pr",
                    "list",
                    "--repo",
                    args.repo,
                    "--state",
                    "open",
                    "--limit",
                    "200",
                    "--json",
                    "number,headRefName,baseRefName",
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            if proc.returncode != 0:
                raise ValueError(f"gh pr list failed: {proc.stderr.strip()}")
            prs = json.loads(proc.stdout or "[]")
        refs = hierarchy.list_refs("origin", Path(args.refs) if args.refs else None)
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"route_pr_bases: {error}", file=sys.stderr)
        return 2
    tranche_refs = {
        number: hierarchy.tranche_ref(number, name)
        for number, name in record["tranches"].items()
    }
    remote_refs = set(refs) if (args.refs or args.apply) else None
    plan = route_plan(prs, record, tranche_refs, remote_refs=remote_refs)
    failed: list[str] = []
    if args.apply and plan["route"]:
        failed = apply_routes(plan, args.repo)
    plan["failed"] = failed
    _print(plan, args.json)
    if failed:
        for line in failed:
            print(f"route_pr_bases: route failed: {line}", file=sys.stderr)
        return 1
    if plan["refused"]:
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
