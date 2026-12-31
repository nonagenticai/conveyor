#!/usr/bin/env python3
"""lane_truth — offline local-worktree and issue-claim truth.

WHY THIS FILE EXISTS
--------------------
`board.py` reads GitHub labels, remote branches and open PRs. It cannot see work that lives only
in the long-lived shared worktrees, so on 2026-12-22 issues #3388, #3344 and #3350 still carried
`status:ready` while `lane/prompt-management-followup` already held their commits, and the
#3424/#3425 packages duplicated commits on `lane/self-development`. This script reads the local
worktrees, branch names, commit subjects and the committed issue registry (plus optional issue
bodies) and reports those contradictions read-only.

USAGE
    python3 scripts/ci/lane_truth.py [--repo .] [--gh | --prs-json PATH] [--json] [--check] [--reconcile]
    python3 scripts/ci/lane_truth.py --self-test

PR-aware local truth (#3548). A worktree whose branch has a MERGED PR that already carries its
head on main is *delivered* and contributes no local work; only non-merge commits are attributed
to issues, so merging `origin/main` cannot pin another issue's work on the branch. An open PR
branch is a live lane (claimed + in review), not a pushed-only or claimed-without-work
contradiction. `--gh` reads open and merged PRs from GitHub; `--prs-json PATH` supplies the same
records offline (the harness path). Without either, the pre-existing local-only reading applies.

`--reconcile` is a read-only report: for each contradiction it prints the one deterministic
repair (a `status:ready` → `status:claimed` edit, naming the worktree path, branch and commit
SHA) and the decisions a person must make (including a pushed-only claim as its own category).
It never runs `gh` and never changes any file or label.

EXIT CODES
    0  no contradiction (or --self-test passed)
    1  --check found a contradiction
    2  the instrument could not read the repository
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import subprocess
import sys
from pathlib import Path

SCHEMA = "lane-truth/v1"
CLAIM_BRANCH_RE = re.compile(r"^\s*\|\s*Branch\s*\|\s*([^|]+?)\s*\|\s*$", re.MULTILINE | re.IGNORECASE)
ISSUE_REF_RE = re.compile(r"#(\d+)\b")
CLAIM_COMMIT_RE = re.compile(r"^claim:\s*conveyor#(\d+)\b", re.IGNORECASE)
ISSUE_BRANCH_RE = re.compile(r"^(?:issue/|lane/issue-|slice/[^/]+/issue-)(\d+)(?:-|$)")
CONTRADICTIONS = frozenset(
    {
        "ready_with_local_work",
        "claimed_without_work",
        "pushed_only_claim",
        "duplicate_local_work",
        "duplicate_package_candidate",
        "lane_without_issue",
    }
)


def _labels(issue: dict) -> set[str]:
    values = issue.get("labels") or []
    return {item["name"] if isinstance(item, dict) else str(item) for item in values}


def claim_branch(body: str | None) -> str | None:
    """The Branch cell of an issue's `## Claim` table, or None."""
    if not body:
        return None
    match = CLAIM_BRANCH_RE.search(body)
    if not match:
        return None
    value = match.group(1).strip().strip("`").strip()
    if not value or value in {"—", "-", "to fill"}:
        return None
    return value.split()[0].strip("`")


def issue_refs_in_text(text: str) -> set[int]:
    return {int(number) for number in ISSUE_REF_RE.findall(text or "")}


def normalize_prs(raw) -> list[dict]:
    """Normalise a PR list (live `gh pr list` rows or `--prs-json`) to {number,head,head_sha,state}."""
    if isinstance(raw, dict):
        raw = raw.get("prs") or []
    out: list[dict] = []
    for item in raw or []:
        if not isinstance(item, dict):
            continue
        state = str(item.get("state") or ("MERGED" if item.get("merged") else "OPEN")).upper()
        branch = str(item.get("head") or item.get("headRefName") or "")
        head_sha = str(item.get("head_sha") or item.get("headRefOid") or "")
        number = item.get("number")
        try:
            number = int(number)
        except (TypeError, ValueError):
            number = 0
        if branch or head_sha:
            out.append({"number": number, "head": branch, "head_sha": head_sha, "state": state})
    return out


def analyze(
    worktrees: list[dict],
    issues: list[dict],
    *,
    branches: set[str] | None = None,
    bodies: dict[int, str] | None = None,
    prs: list[dict] | None = None,
) -> dict:
    """Pure analysis over parsed worktrees and issues; no git or network.

    `prs` (normalised, #3548) marks a *delivered* worktree — its branch has a MERGED PR that
    already carries the work on main — as contributing no local work, and an OPEN PR branch as a
    live lane, so a merged branch or a review-in-flight is never reported as a contradiction.
    """
    branches = branches or set()
    bodies = bodies or {}
    open_pr_branches = {
        pr["head"] for pr in (prs or []) if pr.get("state") == "OPEN" and pr.get("head")
    }
    by_number = {int(issue["number"]): issue for issue in issues}
    open_numbers = {n for n, issue in by_number.items() if str(issue.get("state", "OPEN")).upper() == "OPEN"}
    claims: dict[int, str] = {}
    for number, body in bodies.items():
        branch = claim_branch(body)
        if branch:
            claims[number] = branch

    # issue -> list of {worktree, branch, source}
    local_work: dict[int, list[dict]] = {}
    findings: list[dict] = []
    for wt in worktrees:
        wt_refs: dict[int, set[str]] = {}
        wt_commit_refs: dict[int, set[str]] = {}
        if wt.get("delivered"):
            # Its branch's work is already on main through a merged PR (#3548): not local work,
            # and not a duplicate source for any issue.
            wt["issue_refs"] = {}
            continue
        raw_commits = wt.get("commits")
        if raw_commits is None:
            raw_commits = [
                {"sha": "", "subject": subject}
                for subject in (wt.get("subjects") or [])
            ]
        wt_commits = [
            (str(item.get("sha") or ""), str(item.get("subject") or ""))
            for item in raw_commits
            if not item.get("merge")
        ]
        head_sha = wt_commits[0][0] if wt_commits else ""
        branch = wt.get("branch") or ""
        match = ISSUE_BRANCH_RE.match(branch)
        if match:
            wt_refs.setdefault(int(match.group(1)), set()).add("branch")
        for number, claimed_branch in claims.items():
            if claimed_branch and claimed_branch == branch:
                wt_refs.setdefault(number, set()).add("claim")
        for sha, subject in wt_commits:
            for number in issue_refs_in_text(subject):
                if number in open_numbers or number in by_number:
                    wt_refs.setdefault(number, set()).add("commit")
                    if sha:
                        wt_commit_refs.setdefault(number, set()).add(sha)
            claim = CLAIM_COMMIT_RE.match(subject)
            if claim:
                claimed_number = int(claim.group(1))
                wt_refs.setdefault(claimed_number, set()).add("claim")
                if sha:
                    wt_commit_refs.setdefault(claimed_number, set()).add(sha)
        wt["issue_refs"] = {str(n): sorted(s) for n, s in sorted(wt_refs.items())}
        if (wt.get("ahead") or 0) > 0 and not wt_refs:
            findings.append(
                {
                    "kind": "lane_without_issue",
                    "branch": branch or "(detached)",
                    "path": wt.get("path"),
                    "detail": f"{wt.get('ahead')} commit(s) ahead of origin/main name no issue",
                }
            )
        for number, sources in wt_refs.items():
            matched = sorted(wt_commit_refs.get(number) or [])
            commit = matched[0] if matched else head_sha
            entry = {
                "path": wt.get("path"),
                "branch": branch or "(detached)",
                "sources": sorted(sources),
            }
            if head_sha:
                entry["head"] = head_sha
            if matched:
                entry["commits"] = matched
            if commit:
                entry["commit"] = commit
            local_work.setdefault(number, []).append(entry)

    for number, entries in sorted(local_work.items()):
        distinct = {(e["path"], e["branch"]) for e in entries}
        if len(distinct) > 1:
            findings.append(
                {
                    "kind": "duplicate_local_work",
                    "issue": number,
                    "worktrees": sorted(distinct),
                    "detail": f"#{number} has local work in {len(distinct)} worktrees",
                }
            )

    for issue in sorted(issues, key=lambda item: int(item["number"])):
        number = int(issue["number"])
        labels = _labels(issue)
        if str(issue.get("state", "OPEN")).upper() != "OPEN":
            continue
        if "status:ready" in labels and number in local_work:
            findings.append(
                {
                    "kind": "ready_with_local_work",
                    "issue": number,
                    "worktrees": local_work[number],
                    "detail": f"#{number} is status:ready but local work exists: "
                    + ", ".join(
                        f"{e['branch']} ({'/'.join(e['sources'])})" for e in local_work[number]
                    ),
                }
            )
        if "status:claimed" in labels and number not in local_work:
            named = any(
                re.match(rf"^(?:issue/{number}-|lane/issue-{number}-)", b)
                for b in branches
            ) or any(
                re.match(rf"^(?:issue/{number}-|lane/issue-{number}-)", b)
                for b in open_pr_branches
            )
            if not named:
                pushed = sorted(
                    b
                    for b in branches
                    if re.match(rf"^origin/(?:issue/{number}-|lane/issue-{number}-)", b)
                )
                if pushed:
                    findings.append(
                        {
                            "kind": "pushed_only_claim",
                            "issue": number,
                            "branches": pushed,
                            "detail": f"#{number} is status:claimed with no local work "
                            f"(pushed-only claim): pushed branch(es) {', '.join(pushed)}",
                        }
                    )
                else:
                    findings.append(
                        {
                            "kind": "claimed_without_work",
                            "issue": number,
                            "detail": f"#{number} is status:claimed with no local branch or worktree",
                        }
                    )
        body = bodies.get(number) or issue.get("body") or ""
        if number not in local_work and "package" in str(issue.get("title", "")).lower():
            refs = issue_refs_in_text(body) - {number}
            carried = sorted(ref for ref in refs if ref in local_work)
            if len(carried) >= 2:
                lanes = sorted(
                    {
                        entry["branch"]
                        for ref in carried
                        for entry in local_work[ref]
                    }
                )
                findings.append(
                    {
                        "kind": "duplicate_package_candidate",
                        "issue": number,
                        "references": carried,
                        "lanes": lanes,
                        "detail": f"#{number} packages {len(carried)} issue(s) already carried "
                        f"locally on {', '.join(lanes)}",
                    }
                )

    findings.sort(key=lambda f: (f["kind"], f.get("issue", 0)))
    return {
        "schema": SCHEMA,
        "generated_at": dt.datetime.now(dt.timezone.utc)
        .replace(microsecond=0)
        .isoformat()
        .replace("+00:00", "Z"),
        "worktrees": worktrees,
        "findings": findings,
        "contradictions": [f for f in findings if f["kind"] in CONTRADICTIONS],
    }


def _git(repo: str, *args: str) -> str:
    proc = subprocess.run(
        ["git", "-C", repo, *args], capture_output=True, text=True
    )
    if proc.returncode != 0:
        raise RuntimeError(proc.stderr.strip() or f"git {' '.join(args)} failed")
    return proc.stdout


def parse_worktrees(output: str) -> list[dict]:
    worktrees: list[dict] = []
    current: dict | None = None
    for line in output.splitlines():
        if not line.strip():
            if current is not None:
                worktrees.append(current)
                current = None
            continue
        if line.startswith("worktree "):
            current = {"path": line.split(" ", 1)[1], "head": "", "branch": ""}
        elif current is not None and line.startswith("HEAD "):
            current["head"] = line.split(" ", 1)[1]
        elif current is not None and line.startswith("branch "):
            current["branch"] = line.split("refs/heads/", 1)[-1]
    if current is not None:
        worktrees.append(current)
    return worktrees


def fetch_prs(gh_repo: str) -> list[dict]:
    """Open and merged PRs (read-only) for the PR-aware lane truth; raises on failure."""
    proc = subprocess.run(
        [
            "gh", "pr", "list", "--repo", gh_repo, "--state", "all", "--limit", "300",
            "--json", "number,headRefName,headRefOid,state",
        ],
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        raise RuntimeError(proc.stderr.strip() or "gh pr list failed")
    return normalize_prs(json.loads(proc.stdout))


def _git_rc(repo: str, *args: str) -> int:
    return subprocess.run(
        ["git", "-C", repo, *args], capture_output=True, text=True
    ).returncode


def collect(repo: str, prs: list[dict] | None = None) -> tuple[list[dict], set[str]]:
    """Collect worktrees, branches and live (non-merge) local commits.

    With `prs` (#3548): a worktree whose branch has a MERGED PR already carrying its head on main
    is marked `delivered` and gets no local commits. When the merged PR head is an ancestor of
    the worktree HEAD (the branch merged `origin/main` afterwards), only the non-merge commits
    after that head count as live local work. Commits from merge commits are never attributed.
    """
    prs = prs or []
    root = _git(repo, "rev-parse", "--show-toplevel").strip()
    worktrees = parse_worktrees(_git(root, "worktree", "list", "--porcelain"))
    branches = set(
        _git(
            root, "for-each-ref", "--format=%(refname:short)", "refs/heads", "refs/remotes/origin"
        ).splitlines()
    )
    for wt in worktrees:
        path = wt["path"]
        try:
            status = _git(path, "status", "--porcelain=v1", "--untracked-files=normal")
        except RuntimeError:
            status = ""
        dirty = []
        for line in status.splitlines():
            name = line[3:].strip()
            if not name or name == ".local/" or name.startswith(".local/"):
                continue
            dirty.append(name)
        wt["dirty"] = dirty
        branch = wt.get("branch") or ""
        head = wt.get("head") or ""
        merged = next(
            (pr for pr in prs if pr.get("state") == "MERGED" and pr.get("head") == branch),
            None,
        ) if branch else None
        delivered = False
        base_range = "origin/main..HEAD"
        merged_heads = [
            pr for pr in prs
            if pr.get("state") == "MERGED" and pr.get("head_sha")
        ]
        if merged:
            wt["merged_pr"] = merged["number"]
            merged_head = merged.get("head_sha") or ""
            if merged_head and head and (
                head == merged_head
                or _git_rc(path, "merge-base", "--is-ancestor", head, merged_head) == 0
            ):
                # The worktree HEAD is the merged PR head or an ancestor of it: all its content
                # landed through that PR (#3548).
                delivered = True
            elif merged_head and head and _git_rc(path, "merge-base", "--is-ancestor", merged_head, "HEAD") == 0:
                base_range = f"{merged_head}..HEAD"
                try:
                    after = int(
                        _git(path, "rev-list", "--count", "--no-merges", base_range).strip()
                    )
                except (RuntimeError, ValueError):
                    after = 1
                delivered = after == 0
            if delivered:
                base_range = "HEAD..HEAD"
        elif head and not branch and merged_heads and _git_rc(
            path, "merge-base", "--is-ancestor", "HEAD", "origin/main"
        ) != 0:
            # A detached scratch tree with commits not on main: delivered when its HEAD equals,
            # or is an ancestor of, a merged PR head (the squash-merge proof for a branch that no
            # longer exists).
            matched_pr = next(
                (pr["number"] for pr in merged_heads if pr["head_sha"] == head), None
            )
            if matched_pr is not None:
                delivered = True
            else:
                for pr in merged_heads[:200]:
                    if _git_rc(path, "merge-base", "--is-ancestor", head, pr["head_sha"]) == 0:
                        delivered = True
                        matched_pr = pr["number"]
                        break
            if delivered:
                wt["merged_pr"] = matched_pr
                base_range = "HEAD..HEAD"
        open_pr = next(
            (pr for pr in prs if pr.get("state") == "OPEN" and pr.get("head") == branch), None
        ) if branch else None
        if open_pr:
            wt["open_pr"] = open_pr["number"]
        wt["delivered"] = delivered
        commits: list[dict] = []
        if not delivered:
            try:
                log = _git(path, "log", "--no-merges", "--format=%H%x1f%s", base_range)
            except RuntimeError:
                log = ""
            for line in log.splitlines():
                sha, _, subject = line.partition("\x1f")
                commits.append({"sha": sha.strip(), "subject": subject})
        wt["ahead"] = len(commits)
        wt["commits"] = commits
        wt["subjects"] = [item["subject"] for item in commits]
    return worktrees, branches


def merge_live_issues(issues: list[dict], live: list[dict]) -> list[dict]:
    """Overlay the live OPEN issue list on the committed registry (#3548).

    The live list is authoritative for state: a registry row still marked OPEN that the live
    OPEN list no longer carries was closed on GitHub (e.g. #3360/#3362 after the reconciliation)
    and must not keep reporting contradictions.
    """
    by_number = {int(item["number"]): dict(item) for item in issues}
    live_numbers: set[int] = set()
    for item in live:
        number = int(item["number"])
        live_numbers.add(number)
        current = by_number.get(number, {})
        current.update(
            {
                "number": number,
                "title": item.get("title", current.get("title", "")),
                "state": "OPEN",
                "labels": item.get("labels", current.get("labels", [])),
                "body": item.get("body", ""),
            }
        )
        by_number[number] = current
    for number, current in by_number.items():
        if number not in live_numbers and str(current.get("state", "")).upper() == "OPEN":
            current["state"] = "CLOSED"
    return list(by_number.values())


def load_issues(root: str, issues_path: str | None, use_gh: bool, gh_repo: str) -> list[dict]:
    if issues_path:
        rows = json.loads(Path(issues_path).read_text(encoding="utf-8"))
    else:
        programme = Path(root) / "docs/design/data/programme.json"
        if programme.is_file():
            doc = json.loads(programme.read_text(encoding="utf-8"))
            embedded = doc.get("issue_registry") if isinstance(doc, dict) else None
            rows = embedded if isinstance(embedded, dict) else {"issues": []}
        else:
            rows = {"issues": []}
    issues = rows.get("issues", rows) if isinstance(rows, dict) else rows
    if use_gh:
        proc = subprocess.run(
            [
                "gh", "issue", "list", "--repo", gh_repo, "--state", "open",
                "--limit", "500", "--json", "number,title,state,labels,body",
            ],
            capture_output=True,
            text=True,
        )
        if proc.returncode != 0:
            raise RuntimeError(proc.stderr.strip() or "gh issue list failed")
        live = json.loads(proc.stdout)
        issues = merge_live_issues(issues, live)
    return issues


def reconcile(report: dict, gh_repo: str = "nonagenticai/conveyor") -> dict:
    """Read-only repair plan over the report's findings. Never executes `gh`.

    A `status:ready` issue with proven local work has one deterministic repair: move it to
    `status:claimed`, naming the worktree path, branch and commit SHA carrying the work. Every
    other contradiction needs a person's decision and is listed as manual; a pushed-only claim
    (a claimed issue with only a pushed branch and no local work) is its own manual category.
    """
    auto: list[dict] = []
    manual: list[dict] = []
    decisions = {
        "claimed_without_work": "confirm or release the claim; no local branch, worktree or commit carries it",
        "pushed_only_claim": "pushed-only claim: no local work carries it; reconcile the pushed branch/PR "
        "and confirm or release the claim — not auto-fixable",
        "duplicate_local_work": "one issue carries commits in more than one worktree; consolidate first",
        "duplicate_package_candidate": "package duplicates commits already carried locally; needs-human decision",
        "lane_without_issue": "lane commits name no issue; attach to a claimed unit or stop the lane",
    }
    for finding in report.get("findings", []):
        kind = finding.get("kind")
        if kind == "ready_with_local_work":
            number = finding["issue"]
            worktrees = finding.get("worktrees") or []
            entry = worktrees[0] if worktrees else {}
            auto.append(
                {
                    "issue": number,
                    "kind": kind,
                    "branch": entry.get("branch", ""),
                    "path": entry.get("path", ""),
                    "commit": entry.get("commit", ""),
                    "command": (
                        f"gh issue edit {number} --repo {gh_repo} "
                        "--remove-label status:ready --add-label status:claimed"
                    ),
                    "reason": finding.get("detail", ""),
                }
            )
            continue
        entry = {"kind": kind, "detail": finding.get("detail", "")}
        if "issue" in finding:
            entry["issue"] = finding["issue"]
        entry["decision"] = decisions.get(kind, "review the contradiction")
        manual.append(entry)
    return {"schema": "lane-truth-reconcile/v1", "reads_only": True, "auto": auto, "manual": manual}


def self_test() -> int:
    issues = [
        {"number": 10, "title": "ready", "state": "OPEN", "labels": [{"name": "unit"}, {"name": "status:ready"}]},
        {"number": 11, "title": "claimed", "state": "OPEN", "labels": [{"name": "unit"}, {"name": "status:claimed"}]},
        {"number": 12, "title": "package: dup", "state": "OPEN", "labels": [{"name": "unit"}]},
        {"number": 13, "title": "pushed only", "state": "OPEN", "labels": [{"name": "unit"}, {"name": "status:claimed"}]},
    ]
    bodies = {
        10: "## Claim\n| Branch | `lane/a` |\n",
        12: "absorbs #20 and #21",
    }
    worktrees = [
        {
            "path": "/tmp/a", "branch": "lane/a", "ahead": 3, "dirty": [],
            "subjects": ["work (#21)", "work (#20)"],
            "commits": [
                {"sha": "aaa111", "subject": "work (#21)"},
                {"sha": "bbb222", "subject": "work (#20)"},
            ],
        },
        {
            "path": "/tmp/b", "branch": "lane/orphan", "ahead": 1, "dirty": [],
            "subjects": ["no issue"],
            "commits": [{"sha": "ccc333", "subject": "no issue"}],
        },
    ]
    all_issues = issues + [
        {"number": 20, "title": "done", "state": "OPEN", "labels": [{"name": "unit"}]},
        {"number": 21, "title": "done", "state": "OPEN", "labels": [{"name": "unit"}]},
    ]
    report = analyze(
        worktrees,
        all_issues,
        branches={"lane/a", "lane/orphan", "origin/issue/13-pushed"},
        bodies={**bodies, 20: "", 21: ""},
    )
    kinds = {f["kind"] for f in report["findings"]}
    wanted = {
        "ready_with_local_work",
        "claimed_without_work",
        "pushed_only_claim",
        "duplicate_package_candidate",
        "lane_without_issue",
    }
    if not wanted.issubset(kinds):
        print(f"FAIL: lane_truth self-test missing {sorted(wanted - kinds)} in {sorted(kinds)}")
        return 1
    plan = reconcile(report, "owner/repo")
    issue10 = [item for item in plan["auto"] if item["issue"] == 10]
    manual13 = [item for item in plan["manual"] if item.get("issue") == 13]
    if (
        not plan["reads_only"]
        or len(issue10) != 1
        or "--remove-label status:ready --add-label status:claimed" not in issue10[0]["command"]
        or issue10[0].get("path") != "/tmp/a"
        or issue10[0].get("commit") != "aaa111"
        or not any(item.get("issue") == 11 for item in plan["manual"])
        or len(manual13) != 1
        or manual13[0].get("kind") != "pushed_only_claim"
        or "pushed-only" not in manual13[0].get("decision", "")
        or any(item.get("issue") == 10 for item in plan["manual"])
    ):
        print(f"FAIL: lane_truth reconcile self-test: {plan!r}")
        return 1

    # #3548: a delivered (merged-PR) worktree contributes no local work and cannot make a ready
    # issue look claimed by local commits.
    delivered_wt = [
        {
            "path": "/tmp/m", "branch": "issue/30-merged", "head": "mhead", "ahead": 0,
            "delivered": True, "dirty": [],
            "commits": [{"sha": "d1", "subject": "merged work (#30)"}],
        }
    ]
    issue30 = [{"number": 30, "title": "merged", "state": "OPEN",
                "labels": [{"name": "unit"}, {"name": "status:ready"}]}]
    rep2 = analyze(
        delivered_wt, issue30,
        branches={"issue/30-merged", "origin/issue/30-merged"}, bodies={30: ""},
        prs=[{"number": 1, "head": "issue/30-merged", "head_sha": "mhead", "state": "MERGED"}],
    )
    if rep2["findings"] or delivered_wt[0].get("issue_refs"):
        print(f"FAIL: lane_truth self-test delivered worktree was not ignored: {rep2['findings']!r}")
        return 1

    # An OPEN PR branch on a claimed issue is a live lane, not a pushed-only or claimed-without-work
    # contradiction.
    rep3 = analyze(
        [], [{"number": 31, "title": "live pr", "state": "OPEN",
              "labels": [{"name": "unit"}, {"name": "status:claimed"}]}],
        branches={"origin/issue/31-x"}, bodies={31: ""},
        prs=[{"number": 2, "head": "issue/31-x", "head_sha": "phead", "state": "OPEN"}],
    )
    if any(f.get("issue") == 31 for f in rep3["findings"]):
        print(f"FAIL: lane_truth self-test open PR branch reported: {rep3['findings']!r}")
        return 1

    # The live OPEN list is authoritative for state: a registry row marked OPEN that the live
    # list no longer carries is closed on GitHub and must not keep firing contradictions.
    merged = merge_live_issues(
        [
            {"number": 40, "title": "closed on github", "state": "OPEN", "labels": []},
            {"number": 41, "title": "still open", "state": "OPEN", "labels": []},
            {"number": 42, "title": "already closed", "state": "CLOSED", "labels": []},
        ],
        [{"number": 41, "title": "still open", "labels": [{"name": "unit"}]}],
    )
    by_num = {int(item["number"]): item for item in merged}
    if (
        by_num[40].get("state") != "CLOSED"
        or by_num[41].get("state") != "OPEN"
        or by_num[42].get("state") != "CLOSED"
    ):
        print(f"FAIL: lane_truth self-test live-state merge: {merged!r}")
        return 1
    print("ok: lane_truth self-test")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", default=".", help="path inside the git repository")
    parser.add_argument("--issues", help="issue JSON path (default: docs/design/data/programme.json embedded issue_registry)")
    parser.add_argument("--gh", action="store_true", help="also read open unit bodies from GitHub")
    parser.add_argument("--gh-repo", default="nonagenticai/conveyor")
    parser.add_argument(
        "--prs-json",
        metavar="PATH",
        help="offline PR list ({number,headRefName,headRefOid,state}) for the merged/open PR truth",
    )
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument(
        "--reconcile",
        action="store_true",
        help="read-only: print the deterministic label repair for each contradiction and the decisions",
    )
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        root = _git(args.repo, "rev-parse", "--show-toplevel").strip()
        if args.prs_json:
            with open(args.prs_json, encoding="utf-8") as handle:
                prs = normalize_prs(json.load(handle))
        elif args.gh:
            prs = fetch_prs(args.gh_repo)
        else:
            prs = []
        worktrees, branches = collect(root, prs)
        issues = load_issues(root, args.issues, args.gh, args.gh_repo)
    except (RuntimeError, OSError, json.JSONDecodeError) as error:
        print(f"lane_truth: {error}", file=sys.stderr)
        return 2
    bodies = {
        int(issue["number"]): issue.get("body", "")
        for issue in issues
        if issue.get("body")
    }
    report = analyze(worktrees, issues, branches=branches, bodies=bodies, prs=prs)
    plan = reconcile(report, args.gh_repo) if args.reconcile else None
    if plan is not None:
        report["reconcile"] = plan
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        print(f"# lane truth — {root}")
        for wt in sorted(report["worktrees"], key=lambda row: row["path"]):
            dirty = f", dirty {len(wt.get('dirty', []))}" if wt.get("dirty") else ""
            print(
                f"  {wt.get('branch') or '(detached)'}  {wt.get('ahead', 0)} ahead{dirty}  "
                f"{wt['path']}"
            )
            if wt.get("dirty"):
                for path in wt["dirty"]:
                    print(f"      dirty: {path}")
        if not report["findings"]:
            print("no contradiction")
        for finding in report["findings"]:
            print(f"  [{finding['kind']}] {finding['detail']}")
        if plan is not None:
            print("# reconcile (read-only; nothing was executed)")
            for item in plan["auto"]:
                where = []
                if item.get("branch"):
                    where.append(item["branch"])
                if item.get("path"):
                    where.append(item["path"])
                if item.get("commit"):
                    where.append(f"commit {item['commit']}")
                locus = f" ({', '.join(where)})" if where else ""
                print(f"  [apply] #{item['issue']}{locus}: {item['command']}")
            for item in plan["manual"]:
                label = f"#{item['issue']} " if "issue" in item else ""
                print(f"  [manual] {label}[{item['kind']}] {item['decision']}")
    return 1 if args.check and report["contradictions"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
