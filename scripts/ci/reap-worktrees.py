#!/usr/bin/env python3
"""reap-worktrees.py — remove a local worktree only when its content is provably on main.

WHY THIS EXISTS
---------------
Measured 2026-12-04: 132 worktrees on the build host, 48 of them squash-merged behind a queue base
that had moved past their branch, 41 created in the last day. The claim reaper releases remote
branches and the process reaper reaps dev tools; neither can remove a local worktree. A worktree is
deleted only here, with the same three proofs the manual reaps used:

  1. the worktree is clean — `git status --porcelain` is empty, untracked files included;
  2. its HEAD is provably on main — an ancestor of the main ref, OR a merged PR whose merge
     commit is on main and whose tree matches the worktree's HEAD on every path the branch changed
     or the merge commit touched (the squash-merge proof). The whole trees need not match: the
     merge queue squashes onto a moved base, so the branch never contains main's later changes;
  3. it is not the main checkout, the reaper's own worktree, locked, or the branch of an open PR.

Anything else is KEEP. A failed `gh` lookup is not evidence of a merge: every branch it would
have proven is UNPROVEN and the run exits non-zero. The report is the default; `--apply` is the
explicit removal. No remote branch is ever deleted.

USAGE
    python3 scripts/ci/reap-worktrees.py --repo .             # report; exit 1 if a reap is pending
    python3 scripts/ci/reap-worktrees.py --repo . --json      # the same report as JSON
    python3 scripts/ci/reap-worktrees.py --repo . --apply     # remove the proven worktrees
    python3 scripts/ci/reap-worktrees.py --self-test          # fixtures only; no network, no git repo

EXIT CODES
    0  nothing to reap (or --apply removed everything it found)
    1  a reap is pending, a lookup was unavailable, or --apply failed on a worktree
    2  the instrument is broken (git failed, not a repository, malformed input)
"""

from __future__ import annotations

import argparse
import contextlib
import io
import json
import re
import subprocess
import sys
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

REAP_VERDICTS = {"MERGED", "SQUASH_MERGED"}
VERDICT_ORDER = [
    "MERGED",
    "SQUASH_MERGED",
    "UNIQUE",
    "UNPROVEN",
    "DIRTY",
    "OPEN_PR",
    "CURRENT",
    "ROOT",
    "LOCKED",
]


@dataclass
class Worktree:
    path: Path
    head: str
    branch: str | None
    locked: bool = False
    bare: bool = False


@dataclass
class Row:
    worktree: Worktree
    verdict: str
    reason: str
    proof: str = ""


@dataclass
class SquashProof:
    proven: bool
    branch_paths: set[str]
    merge_paths: set[str]
    differing: set[str]

    @property
    def touched_count(self) -> int:
        return len(self.branch_paths | self.merge_paths)


@dataclass
class PrData:
    open_prs: dict[str, int] = field(default_factory=dict)
    merged_prs: dict[str, dict] = field(default_factory=dict)
    ok: bool = True
    error: str = ""


class GitError(RuntimeError):
    pass


def git(repo: Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["git", "-C", str(repo), *args], capture_output=True, text=True, timeout=60
    )


def git_out(repo: Path, *args: str) -> str:
    result = git(repo, *args)
    if result.returncode != 0:
        raise GitError(f"git {' '.join(args)} failed: {result.stderr.strip()}")
    return result.stdout


def list_worktrees(repo: Path) -> list[Worktree]:
    out = git_out(repo, "worktree", "list", "--porcelain")
    worktrees: list[Worktree] = []
    for block in out.strip().split("\n\n"):
        lines = [line for line in block.splitlines() if line.strip()]
        if not lines or not lines[0].startswith("worktree "):
            continue
        path = Path(lines[0].split(" ", 1)[1])
        head = ""
        branch: str | None = None
        locked = False
        bare = False
        for line in lines[1:]:
            if line.startswith("HEAD "):
                head = line.split(" ", 1)[1].strip()
            elif line.startswith("branch refs/heads/"):
                branch = line.split("refs/heads/", 1)[1].strip()
            elif line.startswith("locked"):
                locked = True
            elif line == "bare":
                bare = True
        worktrees.append(Worktree(path=path, head=head, branch=branch, locked=locked, bare=bare))
    if not worktrees:
        raise GitError("git worktree list returned no worktrees")
    return worktrees


def is_ancestor(repo: Path, commit: str, main_ref: str) -> bool:
    result = git(repo, "merge-base", "--is-ancestor", commit, main_ref)
    if result.returncode not in (0, 1):
        raise GitError(f"git merge-base {commit} {main_ref} failed: {result.stderr.strip()}")
    return result.returncode == 0


def changed_paths(repo: Path, a: str, b: str) -> set[str]:
    """Paths whose trees differ between a and b (renames disabled: a path is a path)."""
    result = git(repo, "diff", "--name-only", "-z", "--no-renames", a, b)
    if result.returncode != 0:
        raise GitError(f"git diff --name-only {a} {b} failed: {result.stderr.strip()}")
    return {path for path in result.stdout.split("\0") if path}


def squash_proof(repo: Path, head: str, merge_commit: str) -> SquashProof:
    """Prove HEAD's content landed in the squash merge commit.

    The merge queue squashes onto a base that has moved past the branch, so the two whole trees
    never match. Compare them only on the paths either side changed: the branch's own paths
    (merge base..HEAD) and the merge commit's patch (merge_commit^..merge_commit). A path in
    neither set is inherited content, not this branch's work, and may legitimately differ.
    """
    base = git_out(repo, "merge-base", head, merge_commit).strip()
    if not base:
        raise GitError(f"no merge base between {head[:12]} and {merge_commit[:12]}")
    branch_paths = changed_paths(repo, base, head)
    merge_paths = changed_paths(repo, f"{merge_commit}^", merge_commit)
    differing = changed_paths(repo, head, merge_commit) & (branch_paths | merge_paths)
    return SquashProof(
        proven=not differing,
        branch_paths=branch_paths,
        merge_paths=merge_paths,
        differing=differing,
    )


def remote_slug(repo: Path) -> tuple[str, str] | None:
    result = git(repo, "remote", "get-url", "origin")
    if result.returncode != 0:
        return None
    match = re.search(r"github\.com[:/]([^/]+)/([^/.]+?)(?:\.git)?$", result.stdout.strip())
    if not match:
        return None
    return match.group(1), match.group(2)


def fetch_pr_data(repo: Path) -> PrData:
    """Read every open and closed PR, page by page.

    The closed list is paginated deliberately: a worktree can outlive a hundred more merges, and
    truncating the lookup silently turns a squash-merged branch into UNIQUE. A branch with several
    PRs keeps the most recently updated one (the payload is sorted newest first).
    """
    slug = remote_slug(repo)
    if not slug:
        return PrData(ok=False, error="no GitHub origin remote")
    owner, name = slug
    data = PrData()
    try:
        for state, query in (
            ("open", "state=open&per_page=100"),
            ("closed", "state=closed&per_page=100&sort=updated&direction=desc"),
        ):
            result = subprocess.run(
                ["gh", "api", "--paginate", "--slurp", f"repos/{owner}/{name}/pulls?{query}"],
                capture_output=True,
                text=True,
                timeout=180,
            )
            if result.returncode != 0:
                raise RuntimeError(result.stderr.strip() or f"gh api {state} failed")
            for page in json.loads(result.stdout):
                if isinstance(page, dict):  # a single-object page from an odd endpoint
                    page = [page]
                for pr in page:
                    head = (pr.get("head") or {}).get("ref")
                    if not head:
                        continue
                    if state == "open":
                        data.open_prs.setdefault(head, pr.get("number", 0))
                    elif pr.get("merged_at"):
                        data.merged_prs.setdefault(
                            head,
                            {
                                "number": pr.get("number", 0),
                                "merge_commit": pr.get("merge_commit_sha"),
                            },
                        )
    except (OSError, RuntimeError, ValueError) as error:
        return PrData(ok=False, error=str(error))
    return data


def classify(
    repo: Path,
    main_ref: str,
    prs: PrData,
    cwd: Path | None = None,
) -> list[Row]:
    worktrees = list_worktrees(repo)
    root = worktrees[0].path.resolve()
    here = (cwd or Path.cwd()).resolve()
    rows: list[Row] = []
    for wt in worktrees:
        path = wt.path.resolve()
        if path == root:
            rows.append(Row(wt, "ROOT", "the main checkout"))
            continue
        if here == path or path in here.parents:
            rows.append(Row(wt, "CURRENT", "the reaper's own worktree"))
            continue
        if wt.bare:
            rows.append(Row(wt, "LOCKED", "bare worktree"))
            continue
        if wt.locked:
            rows.append(Row(wt, "LOCKED", "git-locked worktree"))
            continue
        dirty = git(wt.path, "status", "--porcelain")
        if dirty.returncode != 0:
            rows.append(Row(wt, "UNPROVEN", f"status failed: {dirty.stderr.strip()}"))
            continue
        if dirty.stdout.strip():
            first = dirty.stdout.strip().splitlines()[0]
            rows.append(Row(wt, "DIRTY", f"worktree has changes: {first}"))
            continue
        if wt.branch and wt.branch in prs.open_prs:
            rows.append(Row(wt, "OPEN_PR", f"open PR #{prs.open_prs[wt.branch]}"))
            continue
        if not wt.head:
            rows.append(Row(wt, "UNPROVEN", "no HEAD"))
            continue
        try:
            ancestor = is_ancestor(repo, wt.head, main_ref)
        except GitError as error:
            rows.append(Row(wt, "UNPROVEN", str(error)))
            continue
        if wt.branch is None:
            # A detached checkout has no claim to protect: the ancestor proof is complete.
            if ancestor:
                rows.append(
                    Row(wt, "MERGED", f"detached HEAD {wt.head[:12]} is an ancestor of {main_ref}")
                )
            else:
                rows.append(Row(wt, "UNPROVEN", "detached HEAD is not on main"))
            continue
        if not prs.ok:
            rows.append(Row(wt, "UNPROVEN", f"gh lookup unavailable: {prs.error}"))
            continue
        merged = prs.merged_prs.get(wt.branch)
        if not merged or not merged.get("merge_commit"):
            # A branch at main's HEAD can be a freshly claimed worktree with no PR yet. Its
            # content being on main is not evidence that the claim is finished.
            reason = (
                "branch is at main but has no merged PR (possibly a live claim)"
                if ancestor
                else "no merged PR and HEAD is not on main"
            )
            rows.append(Row(wt, "UNIQUE", reason))
            continue
        merge_commit = merged["merge_commit"]
        try:
            if not is_ancestor(repo, merge_commit, main_ref):
                rows.append(
                    Row(
                        wt,
                        "UNPROVEN",
                        f"PR #{merged['number']} merge commit {merge_commit[:12]} is not on "
                        f"{main_ref}",
                    )
                )
                continue
            proof = squash_proof(repo, wt.head, merge_commit)
        except GitError as error:
            rows.append(Row(wt, "UNPROVEN", str(error)))
            continue
        if proof.proven:
            rows.append(
                Row(
                    wt,
                    "SQUASH_MERGED",
                    f"PR #{merged['number']} merge commit {merge_commit[:12]} is on {main_ref} "
                    f"and the branch tree matches it on the {proof.touched_count} path(s) the "
                    f"branch changed or the merge touched",
                    proof=f"tree identity on {proof.touched_count} touched path(s)",
                )
            )
        else:
            example = sorted(proof.differing)[0]
            rows.append(
                Row(
                    wt,
                    "UNPROVEN",
                    f"PR #{merged['number']} merge commit {merge_commit[:12]} differs on "
                    f"{len(proof.differing)} path(s) the branch changed or the merge touched "
                    f"(e.g. {example})",
                )
            )
    return rows


def apply_reaps(repo: Path, rows: list[Row]) -> tuple[int, int]:
    removed = 0
    failed = 0
    for row in rows:
        if row.verdict not in REAP_VERDICTS:
            continue
        result = git(repo, "worktree", "remove", str(row.worktree.path))
        if result.returncode != 0:
            failed += 1
            print(
                f"FAILED  {row.worktree.path}  {result.stderr.strip() or result.stdout.strip()}",
                file=sys.stderr,
            )
            continue
        removed += 1
        print(f"REMOVED {row.worktree.path}  ({row.verdict})")
        if row.worktree.branch:
            # The worktree removal already proves no other worktree holds the branch. -D is
            # deliberate: a squash-merged branch is not an ancestor and -d would refuse it.
            branch = git(repo, "branch", "-D", row.worktree.branch)
            if branch.returncode != 0:
                print(f"NOTE    local branch kept: {branch.stderr.strip()}", file=sys.stderr)
    return removed, failed


def summarize(rows: list[Row]) -> dict[str, int]:
    counts = {verdict: 0 for verdict in VERDICT_ORDER}
    for row in rows:
        counts[row.verdict] = counts.get(row.verdict, 0) + 1
    return counts


def report(rows: list[Row], prs: PrData, main_ref: str, as_json: bool, removed: int) -> None:
    counts = summarize(rows)
    if as_json:
        print(
            json.dumps(
                {
                    "main_ref": main_ref,
                    "gh_ok": prs.ok,
                    "gh_error": prs.error,
                    "worktrees": len(rows),
                    "counts": counts,
                    "merged_candidates": counts["MERGED"] + counts["SQUASH_MERGED"],
                    "removed": removed,
                    "remaining": len(rows) - removed,
                    "rows": [
                        {
                            "path": str(row.worktree.path),
                            "branch": row.worktree.branch,
                            "head": row.worktree.head,
                            "verdict": row.verdict,
                            "reason": row.reason,
                            "proof": row.proof,
                        }
                        for row in rows
                    ],
                },
                indent=2,
                sort_keys=True,
            )
        )
        return
    width = max(len(row.verdict) for row in rows) if rows else 0
    for row in rows:
        branch = row.worktree.branch or "(detached)"
        print(
            f"{row.verdict.ljust(width)}  {str(row.worktree.path):<50}  "
            f"{branch:<40}  {row.worktree.head[:12]:<12}  {row.reason}"
        )
    print()
    print(
        "worktrees {total}  merged {m}  squash {s}  unique {u}  unproven {p}  dirty {d}  "
        "open-pr {o}  removed {r}  remaining {remaining}".format(
            total=len(rows),
            m=counts["MERGED"],
            s=counts["SQUASH_MERGED"],
            u=counts["UNIQUE"],
            p=counts["UNPROVEN"],
            d=counts["DIRTY"],
            o=counts["OPEN_PR"],
            r=removed,
            remaining=len(rows) - removed,
        )
    )
    if not prs.ok:
        print(f"gh lookup unavailable: {prs.error}", file=sys.stderr)


def _run(cmd: list[str], cwd: Path | None = None) -> str:
    result = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=60)
    if result.returncode != 0:
        raise RuntimeError(f"{' '.join(cmd)} failed: {result.stderr.strip()}")
    return result.stdout


def _git_repo(root: Path, *args: str) -> str:
    return _run(["git", "-C", str(root), *args])


def self_test() -> int:
    failures = 0

    def check(name: str, got, want) -> None:
        nonlocal failures
        if got == want:
            print(f"PASS {name}")
        else:
            failures += 1
            print(f"FAIL {name}: got {got!r}, want {want!r}")

    with tempfile.TemporaryDirectory() as temp:
        temp_path = Path(temp)
        root = temp_path / "repo"
        root.mkdir()
        _git_repo(root, "init", "-b", "main")
        _git_repo(root, "config", "user.email", "test@example.invalid")
        _git_repo(root, "config", "user.name", "Test")
        (root / "base.txt").write_text("base\n")
        _git_repo(root, "add", "base.txt")
        _git_repo(root, "commit", "-m", "base")

        # 1. ancestor-merged branch
        _git_repo(root, "checkout", "-b", "merged")
        (root / "merged.txt").write_text("merged\n")
        _git_repo(root, "add", "merged.txt")
        _git_repo(root, "commit", "-m", "merged")
        _git_repo(root, "checkout", "main")
        _git_repo(root, "merge", "--ff-only", "merged")
        merged_commit = _git_repo(root, "rev-parse", "main").strip()

        # 2. squash-merged branch: a commit on main whose tree equals the branch head
        _git_repo(root, "checkout", "-b", "squash")
        (root / "squash.txt").write_text("squash\n")
        _git_repo(root, "add", "squash.txt")
        _git_repo(root, "commit", "-m", "squash")
        squash_head = _git_repo(root, "rev-parse", "HEAD").strip()
        _git_repo(root, "checkout", "main")
        _git_repo(root, "merge", "--squash", "squash")
        _git_repo(root, "commit", "-m", "squash merge")
        squash_merge = _git_repo(root, "rev-parse", "HEAD").strip()

        # 2b. squash-merged onto a moved base: main advances after the branch forks, so the
        # branch tree can never equal the merge commit's whole tree; only the touched paths match.
        _git_repo(root, "checkout", "-b", "moved", "main")
        (root / "moved.txt").write_text("moved\n")
        _git_repo(root, "add", "moved.txt")
        _git_repo(root, "commit", "-m", "moved")
        _git_repo(root, "checkout", "main")
        (root / "advance.txt").write_text("advance\n")
        _git_repo(root, "add", "advance.txt")
        _git_repo(root, "commit", "-m", "advance")
        _git_repo(root, "merge", "--squash", "moved")
        _git_repo(root, "commit", "-m", "moved squash merge")
        moved_merge = _git_repo(root, "rev-parse", "HEAD").strip()

        # 2c. squash-merged, then a unique commit lands on the branch: that path is in no merge
        # commit, so the worktree must stay UNPROVEN and is not a removal candidate.
        _git_repo(root, "checkout", "-b", "extra", "main")
        (root / "extra.txt").write_text("extra\n")
        _git_repo(root, "add", "extra.txt")
        _git_repo(root, "commit", "-m", "extra")
        _git_repo(root, "checkout", "main")
        _git_repo(root, "merge", "--squash", "extra")
        _git_repo(root, "commit", "-m", "extra squash merge")
        extra_merge = _git_repo(root, "rev-parse", "HEAD").strip()
        _git_repo(root, "checkout", "extra")
        (root / "late.txt").write_text("late\n")
        _git_repo(root, "add", "late.txt")
        _git_repo(root, "commit", "-m", "late unique commit")

        # 3. unique branch
        _git_repo(root, "checkout", "-b", "unique", "main")
        (root / "unique.txt").write_text("unique\n")
        _git_repo(root, "add", "unique.txt")
        _git_repo(root, "commit", "-m", "unique")

        # 4. open-PR branch: on main, but an open PR keeps it
        _git_repo(root, "branch", "open-pr", "main")

        # 5. unproven branch: not on main and no merged PR
        _git_repo(root, "checkout", "-b", "unproven", "main")
        (root / "unproven.txt").write_text("unproven\n")
        _git_repo(root, "add", "unproven.txt")
        _git_repo(root, "commit", "-m", "unproven")

        # 6. dirty branch
        _git_repo(root, "branch", "dirty", "main")

        # 7. a fresh claim: a branch at main's HEAD with no PR yet
        _git_repo(root, "branch", "claim", "main")

        _git_repo(root, "checkout", "main")
        for branch in (
            "merged",
            "squash",
            "moved",
            "extra",
            "unique",
            "open-pr",
            "unproven",
            "dirty",
            "claim",
        ):
            _git_repo(root, "worktree", "add", str(temp_path / f"wt-{branch}"), branch)
        (temp_path / "wt-dirty" / "untracked.txt").write_text("untracked\n")
        _git_repo(root, "worktree", "add", "--detach", str(temp_path / "wt-detached"), "main")

        prs = PrData(
            open_prs={"open-pr": 101},
            merged_prs={
                "merged": {"number": 103, "merge_commit": merged_commit},
                "squash": {"number": 102, "merge_commit": squash_merge},
                "moved": {"number": 104, "merge_commit": moved_merge},
                "extra": {"number": 105, "merge_commit": extra_merge},
            },
        )
        rows = classify(root, "main", prs, cwd=temp_path / "elsewhere")
        verdicts = {row.worktree.path.name: row.verdict for row in rows}

        check("a merged-PR branch reaps", verdicts.get("wt-merged") in REAP_VERDICTS, True)
        check("squash-merged is SQUASH_MERGED", verdicts.get("wt-squash"), "SQUASH_MERGED")
        check(
            "a squash merge onto a moved base is SQUASH_MERGED",
            verdicts.get("wt-moved"),
            "SQUASH_MERGED",
        )
        check("a post-merge unique commit is UNPROVEN", verdicts.get("wt-extra"), "UNPROVEN")
        moved_row = next(row for row in rows if row.worktree.path.name == "wt-moved")
        check("the squash verdict names the merge commit", moved_merge[:12] in moved_row.reason, True)
        check(
            "the squash verdict names the proof",
            moved_row.proof.startswith("tree identity"),
            True,
        )
        check("unique is UNIQUE", verdicts.get("wt-unique"), "UNIQUE")
        check("a fresh claim at main is UNIQUE", verdicts.get("wt-claim"), "UNIQUE")
        check("open PR is OPEN_PR", verdicts.get("wt-open-pr"), "OPEN_PR")
        check("dirty is DIRTY", verdicts.get("wt-dirty"), "DIRTY")
        check("detached ancestor is MERGED", verdicts.get("wt-detached"), "MERGED")
        check("the main checkout is ROOT", verdicts.get("repo"), "ROOT")

        # The same fixture with the gh lookup unavailable: the non-ancestor branch is UNPROVEN.
        unproven_rows = classify(
            root, "main", PrData(ok=False, error="gh unavailable"), cwd=temp_path / "elsewhere"
        )
        unproven = {row.worktree.path.name: row.verdict for row in unproven_rows}
        check("a failed lookup is UNPROVEN", unproven.get("wt-unproven"), "UNPROVEN")
        check("a merged-PR branch is UNPROVEN on a failed lookup", unproven.get("wt-merged"), "UNPROVEN")
        check("a detached ancestor still reaps on a failed lookup", unproven.get("wt-detached"), "MERGED")

        # The squash proof must fail when the claimed merge commit carries a different tree.
        _git_repo(root, "checkout", "-b", "other", "main")
        (root / "other.txt").write_text("other\n")
        _git_repo(root, "add", "other.txt")
        _git_repo(root, "commit", "-m", "other")
        _git_repo(root, "checkout", "main")
        _git_repo(root, "merge", "--squash", "other")
        _git_repo(root, "commit", "-m", "other merge")
        other_merge = _git_repo(root, "rev-parse", "HEAD").strip()
        mismatch = classify(
            root,
            "main",
            PrData(merged_prs={"squash": {"number": 102, "merge_commit": other_merge}}),
            cwd=temp_path / "elsewhere",
        )
        mismatch_verdicts = {row.worktree.path.name: row.verdict for row in mismatch}
        check("a mismatched tree is UNPROVEN", mismatch_verdicts.get("wt-squash"), "UNPROVEN")

        # P2.1/P2.2: --apply removes only the proven trees and reports before/after counts.
        reap = {row.worktree.path for row in rows if row.verdict in REAP_VERDICTS}
        keep = {
            row.worktree.path
            for row in rows
            if row.worktree.path.name.startswith("wt-") and row.verdict not in REAP_VERDICTS
        }
        apply_output = io.StringIO()
        with contextlib.redirect_stdout(apply_output):
            removed, failed = apply_reaps(root, rows)
        report_output = io.StringIO()
        with contextlib.redirect_stdout(report_output):
            report(rows, prs, "main", True, removed)
        applied = json.loads(report_output.getvalue())
        check("apply removes every proven tree", removed, len(reap))
        check("apply fails on nothing", failed, 0)
        check("apply removes only the proven paths", all(not path.exists() for path in reap), True)
        check("apply leaves unique/dirty/open-PR trees", all(path.exists() for path in keep), True)
        check("the applied report carries the before count", applied["worktrees"], len(rows))
        check(
            "the applied report carries the after count",
            applied["remaining"],
            len(rows) - removed,
        )

    print(f"self-test: {failures} failure(s)")
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", default=str(Path(__file__).resolve().parents[2]))
    parser.add_argument("--main-ref", default="origin/main")
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--json", action="store_true", dest="as_json")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    repo = Path(args.repo).resolve()
    if not repo.exists():
        print(f"reap-worktrees: no such repository: {repo}", file=sys.stderr)
        return 2
    try:
        if git(repo, "rev-parse", "--git-dir").returncode != 0:
            print(f"reap-worktrees: not a git repository: {repo}", file=sys.stderr)
            return 2
        if git(repo, "rev-parse", "--verify", args.main_ref).returncode != 0:
            print(f"reap-worktrees: main ref not found: {args.main_ref}", file=sys.stderr)
            return 2
        prs = fetch_pr_data(repo)
        rows = classify(repo, args.main_ref, prs)
    except GitError as error:
        print(f"reap-worktrees: {error}", file=sys.stderr)
        return 2

    removed = 0
    failed = 0
    if args.apply:
        removed, failed = apply_reaps(repo, rows)
    report(rows, prs, args.main_ref, args.as_json, removed)
    pending = any(row.verdict in REAP_VERDICTS for row in rows)
    if args.apply:
        return 1 if failed or not prs.ok else 0
    return 1 if pending or not prs.ok else 0


if __name__ == "__main__":
    sys.exit(main())
