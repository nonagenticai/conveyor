#!/usr/bin/env python3
"""suite_scope — did the source of this suite change, so that the suite must run? (#4848)

The browser, game, proof and parity suites run on no pull request (owner decision 2027-01-02). They
run on a push to `main`, in the merge queue (`web`, `walk`) and on a dispatch. `web.yml`, `walk.yml`,
`bevy.yml`, `proof.yml` and `parity.yml` ask this file whether there is a reason to run.

    suite_scope.py --suite web      prints `true` or `false`; the reason goes to stderr

The reason is a change of real source. Markdown, evidence, fixtures and generated files are none,
and a changed `Cargo.lock` counts only when a third-party package changed that the crates of the
suite are built from.

A push is compared with the last commit of `main` whose push run of the same workflow was green, not
with the push before it. GitHub keeps one waiting run per concurrency group, so a newer push replaces
an older one that waits, and a failed suite is not repaired by a push that does not touch it. In both
cases the change stays in the range, and the suite runs again until it is green. A green run proves
what is before it: it ran the suite, the merge queue proved its commit, or no source had changed since
the green run before.

Fail-safe: when the range or the lockfile cannot be read, the suite runs.

Environment: EVENT_NAME, HEAD_SHA (the commit under test), REPO and GH_TOKEN (push), MQ_BASE_REF
(merge_group).
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import tomllib
from typing import NamedTuple

SHA_RE = re.compile(r"[0-9a-f]{40}")
LOCK = "Cargo.lock"


class Suite(NamedTuple):
    """A path that ends in `/` is a directory. An exact path in `source` wins over every exclusion."""

    workflow: str
    source: tuple[str, ...]
    excluded: tuple[str, ...] = ()
    # The workspace crates whose third-party packages count as source.
    crates: tuple[str, ...] = ()


SUITES = {
    "web": Suite(
        "web.yml",
        (
            "apps/web/",
            # Compiled into the web app (`services_model.rs`).
            "docs/contracts/tenant-services/v1/catalogue.json",
            ".github/workflows/web.yml",
        ),
        # Host tests and their generated fixtures: the shards of ci-public.yml run them.
        ("apps/web/tests/",),
        ("conveyor-web",),
    ),
    "walk": Suite(
        "walk.yml",
        (
            "apps/walk/",
            "crates/walk-world/",
            # The server files that answer the walk's own host and its client id.
            "crates/api/src/web.rs",
            "crates/api/src/config.rs",
            ".github/workflows/walk.yml",
        ),
        # Written by `build-walk-coverage.py --freeze` from the console's routes and actions.
        ("apps/walk/data/world.json",),
        ("walk-world",),
    ),
    "bevy": Suite(
        "bevy.yml",
        (
            "crates/walk-game/",
            "crates/walk-world/",
            # The page and the assets that the game host serves.
            "web/",
            "scripts/ci/strip-wasm.py",
            ".github/workflows/bevy.yml",
        ),
        (),
        ("walk-game",),
    ),
    "proof": Suite(
        "proof.yml",
        (
            "proof/",
            "crates/proof-core/",
            "crates/spec-ir/",
            # The Gherkin parser that `spec-ir` builds the scenarios with.
            "crates/domain/src/work_package_spec.rs",
            "scripts/proof/",
            ".github/workflows/proof.yml",
        ),
        # Outputs of the proof's own generators and verifier.
        (
            "proof/generated/",
            "proof/extracted/",
            "proof/verifier/",
            "proof/classification/",
            "proof/classification.json",
        ),
        ("conveyor-spec-ir", "conveyor-proof-core"),
    ),
    "parity": Suite(
        "parity.yml",
        (
            "parity/",
            # It holds the signature of the contract.
            "parity/SUMMARY.md",
            "scripts/check-parity.py",
            ".github/workflows/parity.yml",
        ),
    ),
}


class Unreadable(Exception):
    """A fact is missing, so the suite runs."""


def _run(*argv: str) -> str:
    try:
        done = subprocess.run(argv, capture_output=True, text=True, timeout=60, check=False)
    except (OSError, UnicodeDecodeError, subprocess.TimeoutExpired) as error:
        raise Unreadable(f"{' '.join(argv[:3])}: {error}") from error
    if done.returncode != 0:
        raise Unreadable(f"{' '.join(argv[:3])}: {done.stderr.strip()[:200] or 'failed'}")
    return done.stdout


def _under(path: str, names: tuple[str, ...]) -> bool:
    return any(path.startswith(name) if name.endswith("/") else path == name for name in names)


def is_source(suite: Suite, path: str) -> bool:
    if path in suite.source:
        return True
    return _under(path, suite.source) and not path.endswith(".md") and not _under(path, suite.excluded)


def third_party(lock_text: str, crates: tuple[str, ...]) -> set[tuple[str, str, str]]:
    """(name, version, checksum) of every registry or git package that the crates are built from."""
    try:
        packages = tomllib.loads(lock_text)["package"]
        by_name: dict[str, list[dict]] = {}
        for package in packages:
            by_name.setdefault(package["name"], []).append(package)
        missing = [name for name in crates if name not in by_name]
        if missing:
            raise Unreadable(f"{LOCK} has no package {', '.join(missing)}")
        queue = [package for name in crates for package in by_name[name]]
        seen: dict[tuple[str, str, str], dict] = {}
        while queue:
            package = queue.pop()
            key = (package["name"], package["version"], package.get("source", ""))
            if key in seen:
                continue
            seen[key] = package
            for needed in package.get("dependencies", []):
                # `name`, `name version` or `name version (source)`, as short as it is unambiguous.
                name, _, version = needed.partition(" ")
                version = version.partition(" ")[0]
                queue += [one for one in by_name[name] if not version or one["version"] == version]
    except (tomllib.TOMLDecodeError, KeyError, TypeError, AttributeError) as error:
        raise Unreadable(f"{LOCK} cannot be read: {error!r}") from error
    return {
        (name, version, package.get("checksum", source))
        for (name, version, source), package in seen.items()
        # No suite builds for Windows, and the lockfile does not say which packages are only for it.
        if source and not name.startswith("windows")
    }


def reason_between(suite: Suite, base: str, head: str) -> str:
    """Why the suite must run for the changes between two commits, or ''."""
    # A moved file counts under both its names; `-z` keeps every name as it is.
    changed = _run("git", "diff", "--name-only", "--no-renames", "-z", base, head).split("\0")
    for path in changed:
        if path and is_source(suite, path):
            return f"{path} changed"
    if LOCK in changed and suite.crates:
        before, after = (third_party(_run("git", "show", f"{sha}:{LOCK}"), suite.crates) for sha in (base, head))
        if before != after:
            name, version, _ = sorted(before ^ after)[0]
            return f"{LOCK}: {name} {version} changed, which {suite.crates[0]} is built from"
    return ""


def last_green(repo: str, workflow: str, head: str) -> str:
    """The newest commit of `main` inside `head` whose push run of this workflow was green."""
    answer = _run(
        "gh", "api",
        f"repos/{repo}/actions/workflows/{workflow}/runs?branch=main&event=push&status=success&per_page=100",
    )
    try:
        runs = json.loads(answer)["workflow_runs"]
        green = [
            run["head_sha"] for run in runs
            if (run["event"], run["head_branch"], run["conclusion"]) == ("push", "main", "success")
        ]
    except (ValueError, KeyError, TypeError) as error:
        raise Unreadable(f"the runs of {workflow}: {error!r}") from error
    for sha in green:
        # A rerun of a green commit tests it again, so the commit itself is no base.
        if sha == head or not SHA_RE.fullmatch(sha):
            continue
        try:
            _run("git", "merge-base", "--is-ancestor", sha, head)
        except Unreadable:
            continue
        return sha
    raise Unreadable(f"{workflow} has no green push run on main before this commit")


def decide(name: str, env: dict[str, str]) -> tuple[bool, str]:
    """(run the suite?, why)."""
    suite, event = SUITES[name], env.get("EVENT_NAME", "")
    if event == "pull_request":
        return False, "the suite is not run on a pull request; it runs on the push to main"
    if event not in ("push", "merge_group"):
        return True, f"{event or 'an unnamed event'} runs the suite"
    head = env.get("HEAD_SHA", "")
    try:
        if event == "push":
            base = last_green(env.get("REPO", ""), suite.workflow, head)
            since = f"the last green push run at {base[:12]}"
        else:
            # #2674: the queue chains its entries, so the group is everything since the base branch.
            branch = env.get("MQ_BASE_REF", "").removeprefix("refs/heads/")
            if not branch:
                raise Unreadable("the merge group names no base branch")
            base = _run("git", "merge-base", f"origin/{branch}", head).strip()
            since = f"{branch} at {base[:12]}"
        why = reason_between(suite, base, head)
    except Unreadable as error:
        return True, f"the changes cannot be read, so the suite runs ({error})"
    return bool(why), f"{why or 'no source of the suite changed'} since {since}"


def main() -> int:
    parser = argparse.ArgumentParser(description="must this suite run?")
    parser.add_argument("--suite", required=True, choices=sorted(SUITES))
    name = parser.parse_args().suite
    run, why = decide(name, dict(os.environ))
    print(f"{name}: {'run' if run else 'skip'} — {why}", file=sys.stderr)
    print("true" if run else "false")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
