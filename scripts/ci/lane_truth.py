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
    python3 scripts/ci/lane_truth.py [--repo .] [--gh] [--json] [--check] [--reconcile]
    python3 scripts/ci/lane_truth.py --self-test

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


def analyze(
    worktrees: list[dict],
    issues: list[dict],
    *,
    branches: set[str] | None = None,
    bodies: dict[int, str] | None = None,
) -> dict:
    """Pure analysis over parsed worktrees and issues; no git or network."""
    branches = branches or set()
    bodies = bodies or {}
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
        raw_commits = wt.get("commits")
        if raw_commits is None:
            raw_commits = [
                {"sha": "", "subject": subject}
                for subject in (wt.get("subjects") or [])
            ]
        wt_commits = [
            (str(item.get("sha") or ""), str(item.get("subject") or ""))
            for item in raw_commits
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


def collect(repo: str) -> tuple[list[dict], set[str]]:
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
            wt["ahead"] = int(_git(path, "rev-list", "--count", "origin/main..HEAD").strip())
        except (RuntimeError, ValueError):
            wt["ahead"] = 0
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
        commits: list[dict] = []
        if wt["ahead"]:
            for line in _git(path, "log", "--format=%H%x1f%s", "origin/main..HEAD").splitlines():
                sha, _, subject = line.partition("\x1f")
                commits.append({"sha": sha.strip(), "subject": subject})
        wt["commits"] = commits
        wt["subjects"] = [item["subject"] for item in commits]
        wt.pop("head", None)
    return worktrees, branches


def load_issues(root: str, issues_path: str | None, use_gh: bool, gh_repo: str) -> list[dict]:
    path = Path(issues_path) if issues_path else Path(root) / "docs/design/data/issues.json"
    rows = json.loads(path.read_text(encoding="utf-8"))
    issues = rows.get("issues", rows) if isinstance(rows, dict) else rows
    if use_gh:
        proc = subprocess.run(
            [
                "gh", "issue", "list", "--repo", gh_repo, "--state", "open",
                "--limit", "300", "--json", "number,title,state,labels,body",
            ],
            capture_output=True,
            text=True,
        )
        if proc.returncode != 0:
            raise RuntimeError(proc.stderr.strip() or "gh issue list failed")
        live = json.loads(proc.stdout)
        by_number = {int(item["number"]): item for item in issues}
        for item in live:
            current = by_number.get(int(item["number"]), {})
            current.update(
                {
                    "number": int(item["number"]),
                    "title": item.get("title", current.get("title", "")),
                    # The list call returns OPEN rows; the registry keeps the same convention.
                    "state": "OPEN",
                    "labels": item.get("labels", current.get("labels", [])),
                    "body": item.get("body", ""),
                }
            )
            by_number[int(item["number"])] = current
        issues = list(by_number.values())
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
    print("ok: lane_truth self-test")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", default=".", help="path inside the git repository")
    parser.add_argument("--issues", help="issue JSON path (default docs/design/data/issues.json)")
    parser.add_argument("--gh", action="store_true", help="also read open unit bodies from GitHub")
    parser.add_argument("--gh-repo", default="nonagenticai/conveyor")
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
        worktrees, branches = collect(root)
        issues = load_issues(root, args.issues, args.gh, args.gh_repo)
    except (RuntimeError, OSError, json.JSONDecodeError) as error:
        print(f"lane_truth: {error}", file=sys.stderr)
        return 2
    bodies = {
        int(issue["number"]): issue.get("body", "")
        for issue in issues
        if issue.get("body")
    }
    report = analyze(worktrees, issues, branches=branches, bodies=bodies)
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
