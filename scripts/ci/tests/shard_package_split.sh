#!/usr/bin/env bash
# Pins the package-partitioned shard build (#2546).
#
# @verify=CI-SHARD-SPLIT.1 — the splitter emits one disjoint, non-empty group per shard
# @verify=CI-SHARD-SPLIT.2 — the shard job builds and runs exactly its group (no --partition)
# @verify=CI-SHARD-SPLIT.3 — the split is pinned offline, with mutation controls
#
# Measured 2026-12-14, run 49219288642: every `checks-shard` job built all ~826 test executables
# (~117 GB into `target`, largest artefact 349 MB — debug-free), against ~114 GB free on the
# 145 GB runner. `nextest --partition count:N/4` partitions which tests RUN, not which binaries
# COMPILE. This fixture proves the four shards' package groups are disjoint and cover the
# workspace, and that the workflow uses them instead of a test-case partition.
#
# Offline except `cargo metadata --no-deps` (no compilation).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WORKFLOW=.github/workflows/ci-public.yml

python3 - "$WORKFLOW" <<'PY'
import json
import re
import subprocess
import sys

workflow_path = sys.argv[1]
workflow = open(workflow_path, encoding="utf-8").read()


def metadata() -> dict:
    completed = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        sys.exit(f"FAIL: cargo metadata failed: {completed.stderr.strip()[:300]}")
    return json.loads(completed.stdout)


def split() -> dict:
    completed = subprocess.run(
        [sys.executable, "-I", "scripts/ci/shard_packages.py", "--json", "--of", "4"],
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        sys.exit(f"FAIL: shard_packages.py failed: {completed.stderr.strip()[:300]}")
    return json.loads(completed.stdout)


META = metadata()
MEMBERS = {
    package["name"]
    for package in META["packages"]
    if package["id"] in set(META.get("workspace_members") or [])
}
HAS_TESTS = {
    package["name"]: sum(
        1
        for target in package.get("targets") or []
        if "test" in (target.get("kind") or []) or target.get("kind") == ["lib"]
    )
    for package in META["packages"]
    if package["id"] in set(META.get("workspace_members") or [])
}


def assignment_gaps(assignment: dict, members: set, has_tests: dict) -> list[str]:
    """Everything wrong with a split, named; empty means the four groups are usable."""
    groups = assignment.get("groups") or []
    gaps: list[str] = []
    if len(groups) != assignment.get("of", 0) or len(groups) != 4:
        gaps.append(f"expected 4 groups, found {len(groups)}")
    seen: dict[str, int] = {}
    for group in groups:
        packages = group.get("packages") or []
        if not packages:
            gaps.append(f"shard {group.get('shard')} has no package")
        if not any(has_tests.get(name, 0) for name in packages):
            gaps.append(f"shard {group.get('shard')} carries no test target")
        for name in packages:
            if name in seen:
                gaps.append(f"{name} is on shards {seen[name]} and {group.get('shard')}")
            seen[name] = group.get("shard")
    missing = sorted(members - set(seen))
    if missing:
        gaps.append(f"no shard builds {missing}")
    unknown = sorted(set(seen) - members)
    if unknown:
        gaps.append(f"shards name non-members {unknown}")
    return gaps


def workflow_gaps(text: str) -> list[str]:
    """The shard step must use the splitter's -p args and must not partition test cases.

    Comment lines are excluded: the workflow documents the retired flag, and documentation of a
    removed mechanism must not read as its presence.
    """
    code = "\n".join(
        line for line in text.splitlines() if not line.lstrip().startswith("#")
    )
    gaps: list[str] = []
    if "scripts/ci/shard_packages.py --shard" not in code:
        gaps.append("the shard step does not invoke scripts/ci/shard_packages.py")
    if re.search(r"--partition\s+\"?count:", code):
        gaps.append("the shard still partitions test cases (--partition count:N/4)")
    return gaps


gaps = assignment_gaps(split(), MEMBERS, HAS_TESTS) + workflow_gaps(workflow)
if gaps:
    for gap in gaps:
        print(f"FAIL: {gap}", file=sys.stderr)
    sys.exit(1)
print(f"ok: 4 disjoint package groups cover all {len(MEMBERS)} workspace members, and the shard uses them")

# Mutation controls: each mutant removes exactly what one case asserts.
real = split()
dropped = json.loads(json.dumps(real))
dropped["groups"][0]["packages"] = dropped["groups"][0]["packages"][1:]
duplicated = json.loads(json.dumps(real))
duplicated["groups"][1]["packages"].append(real["groups"][0]["packages"][0])
emptied = json.loads(json.dumps(real))
emptied["groups"][2]["packages"] = []
mutants = {
    "a package dropped from the union": assignment_gaps(dropped, MEMBERS, HAS_TESTS),
    "a package on two shards": assignment_gaps(duplicated, MEMBERS, HAS_TESTS),
    "an empty group": assignment_gaps(emptied, MEMBERS, HAS_TESTS),
    "the test-case partition back": workflow_gaps(
        workflow.replace(
            'packages="$(python3 -I scripts/ci/shard_packages.py --shard "$SHARD" --of 4)"',
            'echo --partition "count:${SHARD}/4"',
        )
        if 'packages="$(python3 -I scripts/ci/shard_packages.py --shard "$SHARD" --of 4)"' in workflow
        else workflow.replace("--no-tests=fail", '--no-tests=fail --partition "count:${SHARD}/4"')
    ),
}
for name, mutant_gaps in mutants.items():
    if not mutant_gaps:
        print(f"FAIL: mutation control '{name}' was not refused", file=sys.stderr)
        sys.exit(1)
print("ok: every mutation control refuses the removed assertion")
PY
