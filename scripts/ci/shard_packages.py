#!/usr/bin/env python3
"""Print the nextest selection arguments for one `checks-shard` job (#2546, #2635).

Why this exists
---------------
Each `tests/*.rs` file is its own statically linked test executable. The workspace has ~844 of
them; at ~140 MB each the compile writes ~117 GB into `target`, against ~114 GB free on the
145 GB GitHub-hosted runner (measured 2026-12-14, run 49219288642: `target` 117G at failure,
largest single artefact 349 MB — i.e. debug-free, and the count is the driver).
`nextest run --partition count:N/4` partitions which tests *run*, not which binaries *compile*,
so every shard compiled the whole set. This splits the *build*: each shard builds only its
assigned targets.

The split (#2546, rebalanced #2635)
-----------------------------------
Workspace members, their `tests/*.rs` integration test targets and their lib unit-test target
come from `cargo metadata --no-deps` (no compile). A package's weight is its number of test
targets plus one when it has a lib target, which is the unit cargo builds.

A package heavier than the ideal shard weight (`total / of`) is split into its individual test
targets (and its lib target, as one unit); every other package stays whole. Whole packages are
assigned by descending weight to the least-loaded shard (ties to the lowest shard index), then
the split package's targets fill the least-loaded shard one by one. For four shards this spreads
`conveyor-actions`' 377 test targets across all four shards and leaves no package above ~1/4 of
the workspace; the heaviest shard is within 1.5x of the lightest (measured ~219 vs ~218).

Each shard's output is one or more nextest argument lines, one invocation per line:

* whole packages: `-p conveyor-api -p conveyor-store ...` (cargo's default targets for them);
* one split package slice: `-p conveyor-actions --test foo --test bar ... [--lib]`.

Cargo's target-selection flags (`--test`, `--lib`) are global to the selected packages, so a
shard that has both whole packages and a split slice runs two invocations rather than mixing
them: mixing would restrict the whole packages to the split package's target names. Each
invocation uses `--no-tests=fail` in the workflow, and this script refuses a shard that selects
no target.

Usage
-----
    scripts/ci/shard_packages.py --shard 3 --of 4          # -> one or more argv lines
    scripts/ci/shard_packages.py --json --of 4             # -> whole assignment, for the fixture

Exit codes: 0 ok, 1 a shard was assigned no target, 2 an unusable invocation or metadata.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True)
class Package:
    """One workspace member: its name, integration test target names and lib target flag."""

    name: str
    tests: tuple[str, ...]
    has_lib: bool

    @property
    def weight(self) -> int:
        return len(self.tests) + (1 if self.has_lib else 0)


def workspace_packages(root: Path) -> list[Package]:
    """Every workspace member's test targets, from `cargo metadata --no-deps` (no compile)."""
    completed = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        sys.exit(f"cargo metadata failed: {completed.stderr.strip()[:400]}")
    metadata = json.loads(completed.stdout)
    members = set(metadata.get("workspace_members") or [])
    packages: list[Package] = []
    for package in metadata.get("packages") or []:
        if package.get("id") not in members:
            continue
        targets = package.get("targets") or []
        tests = tuple(
            sorted(target["name"] for target in targets if "test" in (target.get("kind") or []))
        )
        has_lib = any(target.get("kind") == ["lib"] for target in targets)
        packages.append(Package(package["name"], tests, has_lib))
    if not packages:
        sys.exit("cargo metadata reported no workspace members")
    return sorted(packages, key=lambda package: package.name)


def _new_group(shard: int) -> dict:
    return {
        "shard": shard,
        "packages": [],
        "slices": [],
        "weight": 0,
    }


def assign(packages: list[Package], of: int) -> dict:
    """The balanced assignment: one whole-package list plus split slices per shard."""
    if of < 1:
        sys.exit("--of must be at least 1")
    groups = [_new_group(index + 1) for index in range(of)]
    total = sum(package.weight for package in packages)
    ideal = total / of
    # A package larger than an ideal shard cannot be balanced whole; split it into targets.
    split = [package for package in packages if package.weight > ideal]
    split_names = {package.name for package in split}
    whole = [package for package in packages if package.name not in split_names]

    def least_loaded() -> dict:
        return min(groups, key=lambda group: (group["weight"], group["shard"]))

    # Whole packages: descending weight, then name, so placement never depends on metadata order.
    for package in sorted(whole, key=lambda package: (-package.weight, package.name)):
        target = least_loaded()
        target["packages"].append(package.name)
        target["weight"] += package.weight

    # Split packages: each target is one unit. Tests first (sorted), then the lib target.
    for package in sorted(split, key=lambda package: (-package.weight, package.name)):
        slices = {
            group["shard"]: {
                "package": package.name,
                "tests": [],
                "lib": False,
            }
            for group in groups
        }
        for name in package.tests:
            target = least_loaded()
            target["weight"] += 1
            slices[target["shard"]]["tests"].append(name)
        if package.has_lib:
            target = least_loaded()
            target["weight"] += 1
            slices[target["shard"]]["lib"] = True
        for group in groups:
            slice_ = slices[group["shard"]]
            if slice_["tests"] or slice_["lib"]:
                group["slices"].append(slice_)

    for group in groups:
        group["packages"].sort()
        group["slices"].sort(key=lambda slice_: slice_["package"])
    return {
        "of": of,
        "split_packages": sorted(split_names),
        "groups": groups,
    }


def group_arguments(group: dict) -> list[str]:
    """The nextest argv lines for one shard: whole packages first, then one per split slice."""
    lines: list[str] = []
    if group["packages"]:
        lines.append(" ".join(f"-p {name}" for name in group["packages"]))
    for slice_ in group["slices"]:
        args = ["-p", slice_["package"]]
        for name in slice_["tests"]:
            args.extend(["--test", name])
        if slice_["lib"]:
            args.append("--lib")
        lines.append(" ".join(args))
    return lines


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--shard", type=int, default=1, help="1-based shard index")
    parser.add_argument("--of", type=int, default=4, help="number of shards")
    parser.add_argument("--json", action="store_true", help="print the whole assignment as JSON")
    parser.add_argument(
        "--root",
        default=os.environ.get("GITHUB_WORKSPACE") or os.getcwd(),
        help="workspace root (default: $GITHUB_WORKSPACE or cwd)",
    )
    args = parser.parse_args(argv)
    if not 1 <= args.shard <= args.of:
        parser.error("--shard must be between 1 and --of")

    assignment = assign(workspace_packages(Path(args.root)), args.of)
    if args.json:
        print(json.dumps(assignment, indent=2))
        return 0
    group = assignment["groups"][args.shard - 1]
    if group["weight"] == 0 or not group_arguments(group):
        sys.exit(f"shard {args.shard} of {args.of} was assigned no test target")
    for line in group_arguments(group):
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
