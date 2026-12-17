#!/usr/bin/env python3
"""Print the nextest selection arguments for one `checks-shard` job (#2546, #2635, #2805).

Why this exists
---------------
Each `tests/*.rs` file is its own statically linked test executable. The workspace has ~844 of
them; at ~140 MB each the compile writes ~117 GB into `target`, against ~114 GB free on the
145 GB GitHub-hosted runner (measured 2026-12-14, run 49219288642: `target` 117G at failure,
largest single artefact 349 MB — i.e. debug-free, and the count is the driver).
`nextest run --partition count:N/4` partitions which tests *run*, not which binaries *compile*,
so every shard compiled the whole set. This splits the *build*: each shard builds only its
assigned targets.

The split (#2546, rebalanced #2635, affected selection #2805)
-------------------------------------------------------------
Workspace members, their `tests/*.rs` integration test targets and their lib unit-test target
come from `cargo metadata --no-deps` (no compile). A package's weight is its number of test
targets plus one when it has a lib target, which is the unit cargo builds. Every lib-kind target
(`lib`, `proc-macro`, `rlib`, `dylib`, `cdylib`, `staticlib`) counts as the lib target: a
proc-macro or cdylib crate's unit tests are real targets too.

A package heavier than the ideal shard weight (`total / of`) is split into its individual test
targets (and its lib target, as one unit); every other package stays whole. Whole packages are
assigned by descending weight to the least-loaded shard (ties to the lowest shard index), then
the split package's targets fill the least-loaded shard one by one. For four shards this spreads
`conveyor-actions`' test targets across all four shards and leaves no package above ~1/4 of the
workspace; the heaviest shard is within 1.5x of the lightest.

`--packages` runs the splitter over the affected selection from `scripts/ci/affected.py`
instead of the whole workspace. `--plan` returns the CI plan object:

    {"mode": "full"|"affected", "of": N, "shards": [1..N], "packages": [...]}

A full selection (all workspace members, or no `--packages`) always uses four shards. An
affected selection uses the smallest N in 1..4 whose assignment has no empty group, weights
within the 1.5x bound, and no group heavier than the full four-shard assignment's heaviest
group, so only as many legs as the selection needs run without exceeding the full-shard
maximum weight. When no N satisfies all three (a heavy selection cannot be spread within the
cap in 1..4 legs), it fails safe to the full four-shard plan. Any non-member package, an empty
selection, or a full assignment with an empty group is refused.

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
    scripts/ci/shard_packages.py --plan --packages '["conveyor-domain"]'   # -> CI plan

Exit codes: 0 ok, 1 a shard was assigned no target, 2 an unusable invocation or metadata.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

# Cargo target kinds that are a package's library unit-test target. `cargo metadata` reports
# `kind: ["lib"]` for a plain lib, `["proc-macro"]` for a proc macro, and `["cdylib","rlib"]`
# (or other crate-type combinations) for a cdylib/rlib crate; all are selected by `--lib`.
LIB_KINDS = frozenset({"lib", "proc-macro", "rlib", "dylib", "cdylib", "staticlib"})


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
        has_lib = any(LIB_KINDS & set(target.get("kind") or []) for target in targets)
        packages.append(Package(package["name"], tests, has_lib))
    if not packages:
        sys.exit("cargo metadata reported no workspace members")
    return sorted(packages, key=lambda package: package.name)


def parse_packages(raw: str | None, packages: list[Package]) -> list[Package] | None:
    """The selected package subset from `--packages` (JSON list/object or comma list)."""
    if raw is None:
        return None
    text = raw.strip()
    if not text:
        sys.exit("--packages: empty selection; omit it for the full workspace")
    if text.startswith("["):
        try:
            names = json.loads(text)
        except json.JSONDecodeError as exc:
            sys.exit(f"--packages: invalid JSON list: {exc}")
    elif text.startswith("{"):
        try:
            data = json.loads(text)
        except json.JSONDecodeError as exc:
            sys.exit(f"--packages: invalid JSON object: {exc}")
        names = data.get("packages") if isinstance(data, dict) else None
    else:
        names = [name for name in re.split(r"[,\s]+", text) if name]
    if not isinstance(names, list) or not all(isinstance(name, str) for name in names):
        sys.exit("--packages: expected a JSON list of package names or a plan object")
    names = sorted(set(name.strip() for name in names if name.strip()))
    if not names:
        sys.exit("--packages: empty selection; omit it for the full workspace")
    known = {package.name for package in packages}
    unknown = [name for name in names if name not in known]
    if unknown:
        sys.exit(f"--packages names non-member package(s): {', '.join(unknown)}")
    selected = set(names)
    return [package for package in packages if package.name in selected]


def _new_group(shard: int) -> dict:
    return {
        "shard": shard,
        "packages": [],
        "slices": [],
        "weight": 0,
    }


def assign(packages: list[Package], of: int) -> dict:
    """The balanced assignment: one whole-package list plus split slices per shard."""
    if not 1 <= of <= 4:
        sys.exit("--of must be between 1 and 4")
    if not packages:
        sys.exit("no packages selected")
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


def empty_groups(assignment: dict) -> list[int]:
    """Shards in an assignment that selected no target."""
    return [
        group["shard"]
        for group in assignment["groups"]
        if group["weight"] == 0 or not group_arguments(group)
    ]


def plan_for(packages: list[Package], selected: list[Package] | None) -> dict:
    """The CI plan for the full workspace or an affected selection (#2805)."""
    all_names = [package.name for package in packages]
    full_assignment = assign(packages, 4)
    gaps = empty_groups(full_assignment)
    if gaps:
        sys.exit(f"the full workspace assignment leaves empty shard(s): {gaps}")
    full_plan = {
        "mode": "full",
        "of": 4,
        "shards": [1, 2, 3, 4],
        "packages": all_names,
    }
    if selected is None or {package.name for package in selected} == set(all_names):
        return full_plan
    selected_names = sorted(package.name for package in selected)
    if not selected:
        sys.exit("no packages selected")
    full_max_weight = max(group["weight"] for group in full_assignment["groups"])
    for of in range(1, 5):
        assignment = assign(selected, of)
        if empty_groups(assignment):
            continue
        weights = [group["weight"] for group in assignment["groups"]]
        if min(weights) <= 0 or max(weights) > 1.5 * min(weights):
            continue
        if max(weights) > full_max_weight:
            continue
        return {
            "mode": "affected",
            "of": of,
            "shards": list(range(1, of + 1)),
            "packages": selected_names,
        }
    # Fail safe: never put a heavy selection on an unsafe single leg; run the full four shards.
    return full_plan


def github_output(plan: dict) -> list[str]:
    """The GITHUB_OUTPUT lines classify appends for a plan (#2805)."""
    if plan["mode"] == "full":
        return [
            "shard_plan=full",
            "shard_of=4",
            'shard_matrix={"shard":[1,2,3,4]}',
            'shard_plan_matrix={"include":[{"label":"full"}]}',
            "shard_packages=",
        ]
    label = f"affected:{plan['of']}"
    return [
        f"shard_plan={label}",
        f"shard_of={plan['of']}",
        "shard_matrix=" + json.dumps({"shard": plan["shards"]}),
        "shard_plan_matrix=" + json.dumps({"include": [{"label": label}]}),
        "shard_packages=" + json.dumps(plan["packages"]),
    ]


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--shard", type=int, default=1, help="1-based shard index")
    parser.add_argument("--of", type=int, default=4, help="number of shards (1..4)")
    parser.add_argument("--json", action="store_true", help="print the whole assignment as JSON")
    parser.add_argument(
        "--packages",
        help="selected package list: JSON array, affected-plan object, or comma list",
    )
    parser.add_argument("--plan", action="store_true", help="print the CI shard plan JSON")
    parser.add_argument(
        "--github-output",
        action="store_true",
        help="with --plan: print GITHUB_OUTPUT lines instead of the JSON plan",
    )
    parser.add_argument(
        "--root",
        default=os.environ.get("GITHUB_WORKSPACE") or os.getcwd(),
        help="workspace root (default: $GITHUB_WORKSPACE or cwd)",
    )
    args = parser.parse_args(argv)

    packages = workspace_packages(Path(args.root))
    selected = parse_packages(args.packages, packages)
    if args.plan:
        plan = plan_for(packages, selected)
        if args.github_output:
            for line in github_output(plan):
                print(line)
        else:
            print(json.dumps(plan, indent=2))
        return 0
    if not 1 <= args.of <= 4:
        sys.exit("--of must be between 1 and 4")
    if not 1 <= args.shard <= args.of:
        sys.exit("--shard must be between 1 and --of")

    chosen = selected if selected is not None else packages
    assignment = assign(chosen, args.of)
    if args.json:
        gaps = empty_groups(assignment)
        if gaps:
            sys.exit(f"shard assignment of {args.of} leaves empty shard(s): {gaps}")
        mode = (
            "full"
            if selected is None or {p.name for p in selected} == {p.name for p in packages}
            else "affected"
        )
        print(
            json.dumps(
                {
                    "mode": mode,
                    "of": args.of,
                    "shards": list(range(1, args.of + 1)),
                    "selected_packages": sorted(p.name for p in chosen),
                    **assignment,
                },
                indent=2,
            )
        )
        return 0
    group = assignment["groups"][args.shard - 1]
    if group["weight"] == 0 or not group_arguments(group):
        sys.exit(f"shard {args.shard} of {args.of} was assigned no test target")
    gaps = empty_groups(assignment)
    if gaps:
        sys.exit(f"shard assignment of {args.of} leaves empty shard(s): {gaps}")
    for line in group_arguments(group):
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
