#!/usr/bin/env python3
# Acceptance (#2101): @verify=RIVER.7, @verify=RIVER.8
"""served-spec-lock.py test — stdlib only, no network, no cargo, no real token.

Builds throwaway git repos under `tempfile.mkdtemp()` and runs the real CLI with
`--generator` pointed at a stub, so the production code path is exercised without ever building
the server. The push half is checked against a stub `gh` on PATH that records every call: every
refusal must happen before any API call, so the recorder must stay empty.

Run: python3 scripts/ci/tests/served-spec-lock.py
"""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "served-spec-lock.py"
HEAL_SUBJECT = "ci: regenerate the served spec lock"
REPO_SLUG = "example/conveyor"

RESULTS: list[bool] = []


def check(name: str, condition: bool, detail: str = "") -> None:
    if condition:
        print(f"PASS {name}")
        RESULTS.append(True)
    else:
        suffix = f": {detail}" if detail else ""
        print(f"FAIL {name}{suffix}")
        RESULTS.append(False)


def git(repo: Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["git", "-C", str(repo), *args],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )


def make_repo(
    repo: Path,
    *,
    remote_url: str,
    head_branch: str,
    subject: str = "initial commit",
    lock: str = "LOCK_COMMITTED\n",
) -> Path:
    """A throwaway repo with one commit on `head_branch` and an `origin` remote."""
    repo.mkdir(parents=True, exist_ok=True)
    git(repo, "init", "-q")
    git(repo, "config", "user.name", "Test")
    git(repo, "config", "user.email", "test@example.com")
    git(repo, "checkout", "-q", "-b", head_branch)
    (repo / "served-spec.lock.json").write_text(lock)
    git(repo, "add", "served-spec.lock.json")
    git(repo, "commit", "-q", "-m", subject)
    git(repo, "remote", "add", "origin", remote_url)
    return repo


def base_env() -> dict[str, str]:
    """The environment with any real token removed: these tests must never authenticate."""
    return {
        key: value
        for key, value in os.environ.items()
        if key not in ("GH_TOKEN", "GITHUB_TOKEN")
    }


def run_script(
    cwd: Path,
    *args: str,
    generator: str,
    content_file: Path | None = None,
    extra_env: dict[str, str] | None = None,
) -> subprocess.CompletedProcess:
    env = base_env()
    env["STUB_CONTENT_FILE"] = str(content_file) if content_file else os.devnull
    if extra_env:
        env.update(extra_env)
    argv = [sys.executable, str(SCRIPT), "--generator", generator, *args]
    return subprocess.run(
        argv,
        cwd=str(cwd),
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )


def rev_count(repo: Path) -> str:
    return git(repo, "rev-list", "--count", "HEAD").stdout.strip()


def porcelain(repo: Path) -> str:
    return git(repo, "status", "--porcelain").stdout.strip()


def gh_log_lines(log: Path) -> list[str]:
    if not log.exists():
        return []
    return [line for line in log.read_text().splitlines() if line.strip()]


def main() -> int:
    tmp = Path(tempfile.mkdtemp(prefix="served-spec-lock-test-"))

    # The stub generator writes whatever the test configured to the path it is handed.
    stub = tmp / "generator.sh"
    stub.write_text('#!/bin/sh\ncat "$STUB_CONTENT_FILE" > "$1"\n')
    stub.chmod(0o755)
    generator = f"sh {stub}"

    drift = tmp / "drift.txt"
    drift.write_text("LOCK_NEW\n")
    clean = tmp / "clean.txt"
    clean.write_text("LOCK_COMMITTED\n")
    matching = "https://github.com/example/conveyor.git"
    fork_url = "https://github.com/forker/conveyor.git"

    # (a) pull_request dry-run: prints the class + one commit, makes no commit.
    repo_a = make_repo(
        tmp / "a", remote_url=matching, head_branch="issue/42-lock"
    )
    before = rev_count(repo_a)
    proc = run_script(
        repo_a,
        "--event",
        "pull_request",
        "--repo",
        REPO_SLUG,
        "--head-ref",
        "issue/42-lock",
        "--pr",
        "42",
        "--dry-run",
        generator=generator,
        content_file=drift,
    )
    check("(a) dry-run exits 0", proc.returncode == 0, proc.stdout)
    check("(a) prints the class", "CLASS: pull_request_drift" in proc.stdout, proc.stdout)
    check("(a) prints one commit", "one commit" in proc.stdout, proc.stdout)
    check("(a) makes no commit", rev_count(repo_a) == before, rev_count(repo_a))
    check("(a) leaves the tree clean", porcelain(repo_a) == "", porcelain(repo_a))

    # (b) fork head in event mode: exit 1, no commit.
    repo_b = make_repo(tmp / "b", remote_url=fork_url, head_branch="issue/43-lock")
    before = rev_count(repo_b)
    proc = run_script(
        repo_b,
        "--event",
        "pull_request",
        "--repo",
        REPO_SLUG,
        "--head-ref",
        "issue/43-lock",
        "--pr",
        "43",
        generator=generator,
        content_file=drift,
    )
    check("(b) fork exits 1", proc.returncode == 1, proc.stdout)
    check("(b) names the fork", "fork" in proc.stdout.lower(), proc.stdout)
    check("(b) makes no commit", rev_count(repo_b) == before)

    # (c) merge_group: exit 1 on drift, naming the PR, and never commits.
    repo_c = make_repo(tmp / "c", remote_url=matching, head_branch="issue/44-lock")
    before = rev_count(repo_c)
    proc = run_script(
        repo_c,
        "--event",
        "merge_group",
        "--repo",
        REPO_SLUG,
        "--head-ref",
        "gh-readonly-queue/main/pr-44-abcdef",
        "--pr",
        "44",
        generator=generator,
        content_file=drift,
    )
    check("(c) merge_group exits 1", proc.returncode == 1, proc.stdout)
    check("(c) names the PR", "#44" in proc.stdout, proc.stdout)
    check("(c) makes no commit", rev_count(repo_c) == before)

    # A stub `gh` on PATH records every call; the refusal tests must leave the log empty.
    bin_dir = tmp / "bin"
    bin_dir.mkdir()
    gh_stub = bin_dir / "gh"
    gh_stub.write_text('#!/bin/sh\nprintf "%s\\n" "$*" >> "$GH_STUB_LOG"\nexit 1\n')
    gh_stub.chmod(0o755)
    gh_log = tmp / "gh-calls.log"
    push_env = {
        "PATH": str(bin_dir) + os.pathsep + os.environ.get("PATH", ""),
        "GH_STUB_LOG": str(gh_log),
        "GH_TOKEN": "test-token-not-real",
    }

    def reset_log() -> None:
        gh_log.unlink(missing_ok=True)

    # (d) a second --apply at the same head is refused, before any API call.
    repo_d = make_repo(
        tmp / "d", remote_url=matching, head_branch="issue/45-lock", subject=HEAL_SUBJECT
    )
    reset_log()
    proc = run_script(
        repo_d,
        "--event",
        "pull_request",
        "--repo",
        REPO_SLUG,
        "--head-ref",
        "issue/45-lock",
        "--pr",
        "45",
        "--apply",
        generator=generator,
        content_file=drift,
        extra_env=push_env,
    )
    check("(d) second heal exits 1", proc.returncode == 1, proc.stdout)
    check(
        "(d) refuses the second heal",
        "REFUSED: heal already attempted at this head" in proc.stdout,
        proc.stdout,
    )
    check("(d) makes no API call", gh_log_lines(gh_log) == [], str(gh_log_lines(gh_log)))

    # (e) --regenerate-out: 3 on drift (file written), 0 on a match.
    repo_e = make_repo(tmp / "e", remote_url=matching, head_branch="issue/46-lock")
    out_drift = tmp / "out-drift.json"
    proc = run_script(
        repo_e,
        "--regenerate-out",
        str(out_drift),
        generator=generator,
        content_file=drift,
    )
    check("(e) drift exits 3", proc.returncode == 3, proc.stdout)
    check(
        "(e) drift file is written",
        out_drift.exists() and out_drift.read_text() == "LOCK_NEW\n",
    )
    out_clean = tmp / "out-clean.json"
    proc = run_script(
        repo_e,
        "--regenerate-out",
        str(out_clean),
        generator=generator,
        content_file=clean,
    )
    check("(e) match exits 0", proc.returncode == 0, proc.stdout)
    check(
        "(e) match file is written",
        out_clean.exists() and out_clean.read_text() == "LOCK_COMMITTED\n",
    )

    # (f) --apply refuses main, a fork, a second heal and a missing token — zero API calls.
    repo_main = make_repo(tmp / "f-main", remote_url=matching, head_branch="main")
    repo_fork = make_repo(tmp / "f-fork", remote_url=fork_url, head_branch="issue/47-lock")
    repo_heal = make_repo(
        tmp / "f-heal", remote_url=matching, head_branch="issue/48-lock", subject=HEAL_SUBJECT
    )
    repo_token = make_repo(tmp / "f-token", remote_url=matching, head_branch="issue/49-lock")

    refusals = [
        (
            "main",
            repo_main,
            ["--head-ref", "main", "--pr", "47"],
            push_env,
            "REFUSED: refusing to heal the protected branch",
        ),
        (
            "fork",
            repo_fork,
            ["--head-ref", "issue/47-lock", "--pr", "47"],
            push_env,
            "REFUSED: the head of issue/47-lock is a fork",
        ),
        (
            "second-heal",
            repo_heal,
            ["--head-ref", "issue/48-lock", "--pr", "48"],
            push_env,
            "REFUSED: heal already attempted at this head",
        ),
        (
            "no-token",
            repo_token,
            ["--head-ref", "issue/49-lock", "--pr", "49"],
            None,  # base_env: no GH_TOKEN / GITHUB_TOKEN
            "REFUSED: neither GH_TOKEN nor GITHUB_TOKEN",
        ),
    ]
    for label, repo, extra, env_extra, expected in refusals:
        reset_log()
        before = rev_count(repo)
        proc = run_script(
            repo,
            "--event",
            "pull_request",
            "--repo",
            REPO_SLUG,
            *extra,
            "--apply",
            generator=generator,
            content_file=drift,
            extra_env=env_extra,
        )
        check(f"(f) {label} exits 1", proc.returncode == 1, proc.stdout)
        check(f"(f) {label} prints the refusal", expected in proc.stdout, proc.stdout)
        check(
            f"(f) {label} makes no API call",
            gh_log_lines(gh_log) == [],
            str(gh_log_lines(gh_log)),
        )
        check(f"(f) {label} makes no commit", rev_count(repo) == before)

    if all(RESULTS):
        print("PASS")
        return 0
    print("FAIL")
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
