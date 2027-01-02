#!/usr/bin/env python3
"""Prove that every commit a tranche brings to `main` is accepted work or `main` itself (#4626).

  tranche_commits.py --repo OWNER/NAME --tranche tranche/<n>-<slug> --head REV --main REV --record DIR

The record says that every package of a tranche is accepted. It does not say what is on the branch. A
commit that somebody pushed there would reach main with it, tested but judged by nobody. So each commit
that main lacks must have one of these origins:

  a merged pull request of a project of this tranche into this tranche
  a merged `sync/<n>-main` into this tranche: the merge itself, and the merges on its side. `sync_main.py`
  proved on that pull request that the rest is main

  tranche_stray_commit     a commit without such an origin; it is named
  tranche_foreign_project  a commit of a project that the record has in another tranche, or not at all

A pull request that was merged by rebase leaves commits that GitHub ties to no pull request: they are
refused. Squash a project PR and merge a sync PR with a merge commit.

Exit 0 proven, 1 refused, 2 unreadable input.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import branch_model  # noqa: E402
import pr_facts  # noqa: E402
import sync_main  # noqa: E402

PULL_ROW = ".[] | {number, merged_at, merge_commit_sha, head_ref: .head.ref, head_repo: .head.repo.full_name, base_ref: .base.ref} | tojson"


def merged_into(repo: str, tranche: str) -> dict[str, dict]:
    """The merged pull requests into the tranche, by the commit that each one left there."""
    rows = pr_facts.gh_rows("the pull requests into the tranche", f"repos/{repo}/pulls?state=closed&base={tranche}&per_page=100", "--jq", PULL_ROW)
    return {row["merge_commit_sha"]: row for row in rows if row["merged_at"] and row["base_ref"] == tranche}


def judge(repo: str, tranche: str, head: str, main: str, projects: set[str], pulls: dict[str, dict]) -> tuple[list[str], int]:
    """The refusals, and how many commits were judged."""
    number = branch_model.parse_branch(tranche)["number"]
    parents = {}
    for line in sync_main.git("rev-list", "--parents", head, f"^{main}").stdout.decode().splitlines():
        sha, *rest = line.split()
        parents[sha] = rest
    known, foreign = set(), {}
    for sha, up in parents.items():
        pull = pulls.get(sha)
        source = branch_model.parse_branch(pull["head_ref"]) if pull and pull["head_repo"] == repo else None
        if source is None or source["kind"] not in ("project", "sync"):
            continue
        side = sync_main.lines("rev-list", *up[1:], f"^{up[0]}", f"^{main}") if len(up) > 1 else []
        if source["kind"] == "project" and source["project_key"] not in projects:
            foreign.update(dict.fromkeys([sha, *side], pull))
        elif source["kind"] == "project":
            known.update([sha, *side])
        elif source["number"] == number:
            known.add(sha)
            known.update(one for one in side if len(parents[one]) > 1)
    gaps = []
    for sha in parents:
        if sha in known:
            continue
        said = sync_main.git("log", "-1", "--format=%h %an: %s", sha).stdout.decode(errors="replace").strip()
        if sha in foreign:
            pull = foreign[sha]
            gaps.append(f"`tranche_foreign_project`: {sha} ({said}) comes from PR #{pull['number']} of {pull['head_ref']}, which the record does not have in tranche {number}")
        else:
            gaps.append(f"`tranche_stray_commit`: {sha} ({said}) is not on main, and comes from no merged project PR and no merged sync/{number}-main into {tranche}")
    return gaps, len(parents)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    for name in ("--repo", "--tranche", "--head", "--main", "--record"):
        parser.add_argument(name, required=True)
    args = parser.parse_args(argv)
    try:
        record = branch_model.load_record(args.record)
        number = branch_model.parse_branch(args.tranche)["number"]
        projects = {str(row["key"]) for row in branch_model.tranche_projects(record, number)}
        gaps, count = judge(args.repo, args.tranche, args.head, args.main, projects, merged_into(args.repo, args.tranche))
    except (pr_facts.Unreadable, sync_main.Unreadable, OSError, subprocess.SubprocessError, ValueError, KeyError, TypeError) as error:
        print(f"tranche-commits: unreadable: {type(error).__name__}: {error}", file=sys.stderr)
        return 2
    for gap in gaps:
        sync_main.annotate("error", gap, "tranche-commits")
    if gaps:
        return 1
    print(f"tranche-commits: all {count} commit(s) that main lacks come from a project PR or a sync PR")
    return 0


if __name__ == "__main__":
    sys.exit(main())
