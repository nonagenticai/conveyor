#!/usr/bin/env python3
"""Print the `-p <package>` arguments for one `checks-shard` job (#2546).

Why this exists
---------------
Each `tests/*.rs` file is its own statically linked test executable. The workspace has ~826 of
them; at ~140 MB each the compile writes ~117 GB into `target`, against ~114 GB free on the
145 GB GitHub-hosted runner (measured 2026-12-14, run 49219288642: `target` 117G at failure,
largest single artefact 349 MB — i.e. debug-free, and the count is the driver).
`nextest run --partition count:N/4` partitions which tests *run*, not which binaries *compile*,
so every shard compiled the whole set. This splits the *build*: each shard builds only its
packages.

The split
---------
Workspace members come from `cargo metadata --no-deps` (no compile). A package's weight is its
number of `tests/*.rs` files plus one when it has a lib target (the unit-test binary), which is the
unit cargo builds. Packages are assigned by descending weight to the least-loaded shard; ties go to
the lowest shard index. The assignment is a pure function of the workspace, so every shard computes
the same one and the union is exactly the member set.

A package is never split across shards: the heaviest one (`crates/actions`, ~376 binaries) sets that
shard's floor. That is still a third of the whole build, well inside the runner's free space.

Usage
-----
    scripts/ci/shard_packages.py --shard 3 --of 4          # -> "-p conveyor-api -p conveyor-store ..."
    scripts/ci/shard_packages.py --json --of 4             # -> the whole assignment, for the fixture

Exit codes: 0 ok, 2 an unusable invocation or metadata.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

TEST_FILE_GLOB = "tests/*.rs"


def workspace_packages(root: Path) -> list[tuple[str, Path, bool]]:
    """(name, manifest dir, has a lib target) for every workspace member, sorted by name."""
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
    packages: list[tuple[str, Path, bool]] = []
    for package in metadata.get("packages") or []:
        if package.get("id") not in members:
            continue
        manifest = Path(package["manifest_path"])
        has_lib = any(target.get("kind") == ["lib"] for target in package.get("targets") or [])
        packages.append((package["name"], manifest.parent, has_lib))
    if not packages:
        sys.exit("cargo metadata reported no workspace members")
    return sorted(packages)


def weight(package: tuple[str, Path, bool]) -> int:
    _name, directory, has_lib = package
    tests = len(list(directory.glob(TEST_FILE_GLOB)))
    return tests + (1 if has_lib else 0)


def assign(packages: list[tuple[str, Path, bool]], of: int) -> list[dict]:
    """Greedy balanced assignment: [{"shard": 1, "packages": [...], "weight": N}, ...]."""
    if of < 1:
        sys.exit("--of must be at least 1")
    groups = [{"shard": index + 1, "packages": [], "weight": 0} for index in range(of)]
    # Descending weight, then name, so the placement never depends on metadata order.
    ordered = sorted(packages, key=lambda package: (-weight(package), package[0]))
    for package in ordered:
        target = min(groups, key=lambda group: (group["weight"], group["shard"]))
        target["packages"].append(package[0])
        target["weight"] += weight(package)
    for group in groups:
        group["packages"].sort()
    return groups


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

    groups = assign(workspace_packages(Path(args.root)), args.of)
    if args.json:
        print(json.dumps({"of": args.of, "groups": groups}, indent=2))
        return 0
    group = groups[args.shard - 1]
    if not group["packages"]:
        sys.exit(f"shard {args.shard} of {args.of} was assigned no package")
    print(" ".join(f"-p {name}" for name in group["packages"]))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
