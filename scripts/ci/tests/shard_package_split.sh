#!/usr/bin/env bash
# Pins the package-partitioned shard build (#2546, rebalanced #2635).
#
# @verify=CI-SHARD-SPLIT.1 — the splitter emits one disjoint, non-empty group per shard
# @verify=CI-SHARD-SPLIT.2 — the shard job builds and runs exactly its group (no --partition)
# @verify=CI-SHARD-SPLIT.3 — the split is pinned offline, with mutation controls
# @verify=CI-COST.1 — conveyor-actions' test targets are split across all four shards, the shard
#                      weights are within 1.5x, and the groups cover every workspace test target
#                      disjointly
#
# Measured 2026-12-14, run 49219288642: every `checks-shard` job built all ~844 test executables
# (~117 GB into `target`, largest artefact 349 MB — debug-free), against ~114 GB free on the
# 145 GB runner. `nextest --partition count:N/4` partitions which tests RUN, not which binaries
# COMPILE. #2546 split whole packages; shard 1 still carried `conveyor-actions` alone (~378 test
# targets against ~165 each on shards 2-4), and main run 49359549235 measured shard 1 at 33m06.
# #2635 splits the heavy package into its individual test targets (and its lib target), balanced
# across all four shards with the other packages whole.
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
SPLIT_PACKAGE = "conveyor-actions"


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
# Every workspace test target: each integration-test target (`--test name`) and each lib target
# (`--lib`, counted once per package; weight +1) — the same model shard_packages.py weights.
WORKSPACE_TARGETS: set[tuple[str, str, str]] = set()
PACKAGE_WEIGHTS: dict[str, int] = {}
for package in META["packages"]:
    if package["id"] not in set(META.get("workspace_members") or []):
        continue
    name = package["name"]
    targets = package.get("targets") or []
    tests = sorted(
        target["name"] for target in targets if "test" in (target.get("kind") or [])
    )
    lib_targets = [target["name"] for target in targets if target.get("kind") == ["lib"]]
    PACKAGE_WEIGHTS[name] = len(tests) + (1 if lib_targets else 0)
    for test_name in tests:
        WORKSPACE_TARGETS.add((name, "test", test_name))
    for lib_name in lib_targets:
        WORKSPACE_TARGETS.add((name, "lib", lib_name))
PACKAGE_TESTS = {name: set() for name in MEMBERS}
for package, kind, target in WORKSPACE_TARGETS:
    PACKAGE_TESTS[package].add((kind, target))


def assignment_gaps(assignment: dict, members: set, weights: dict) -> list[str]:
    """Everything wrong with a split, named; empty means the four groups are usable."""
    groups = assignment.get("groups") or []
    gaps: list[str] = []
    if len(groups) != assignment.get("of", 0) or len(groups) != 4:
        gaps.append(f"expected 4 groups, found {len(groups)}")
    seen_targets: dict[tuple[str, str, str], int] = {}
    seen_packages: dict[str, int] = {}
    seen_whole: set[str] = set()
    split_packages = set(assignment.get("split_packages") or [])
    split_seen: set[str] = set()
    computed_weights: list[int] = []
    action_test_counts: list[int] = []
    non_action_weights: list[int] = []

    for group in groups:
        shard = group.get("shard")
        packages = group.get("packages") or []
        slices = group.get("slices") or []
        if not packages and not slices:
            gaps.append(f"shard {shard} has no targets")
        if not packages and not slices:
            computed_weights.append(0)
            action_test_counts.append(0)
            non_action_weights.append(0)
            continue
        for name in packages:
            if name not in members:
                gaps.append(f"shard {shard} names non-member {name}")
                continue
            if name in seen_packages:
                gaps.append(f"package {name} is on shards {seen_packages[name]} and {shard}")
            seen_packages[name] = shard
            seen_whole.add(name)
            if name in split_packages:
                gaps.append(f"split package {name} is also assigned whole on shard {shard}")
            for kind, target in sorted(PACKAGE_TESTS.get(name, set())):
                key = (name, kind, target)
                if key in seen_targets:
                    gaps.append(f"target {key} is on shards {seen_targets[key]} and {shard}")
                seen_targets[key] = shard
        weight = 0
        for name in packages:
            weight += weights.get(name, 0)
        shard_action_tests = 0
        shard_non_action_weight = weight
        for slice_ in slices:
            name = slice_.get("package")
            if name not in members:
                gaps.append(f"shard {shard} slice names non-member {name}")
                continue
            if name not in split_packages:
                gaps.append(f"shard {shard} slices unsplit package {name}")
            split_seen.add(name)
            if name in seen_packages:
                gaps.append(
                    f"package {name} is both whole on shard {seen_packages[name]} and sliced on {shard}"
                )
            tests = slice_.get("tests") or []
            if len(tests) != len(set(tests)):
                gaps.append(f"shard {shard} repeats a test target in {name} slice")
            for test_name in tests:
                key = (name, "test", test_name)
                if key not in WORKSPACE_TARGETS:
                    gaps.append(f"shard {shard} names unknown test target {key}")
                if key in seen_targets:
                    gaps.append(f"target {key} is on shards {seen_targets[key]} and {shard}")
                seen_targets[key] = shard
            lib = bool(slice_.get("lib"))
            if lib:
                lib_targets = [
                    target for pkg, kind, target in WORKSPACE_TARGETS
                    if pkg == name and kind == "lib"
                ]
                if not lib_targets:
                    gaps.append(f"shard {shard} assigns a lib target to {name}, which has none")
                for lib_name in lib_targets:
                    key = (name, "lib", lib_name)
                    if key in seen_targets:
                        gaps.append(f"target {key} is on shards {seen_targets[key]} and {shard}")
                    seen_targets[key] = shard
            weight += len(tests) + (1 if lib else 0)
            if name == SPLIT_PACKAGE:
                shard_action_tests += len(tests)
            if name != SPLIT_PACKAGE:
                gaps.append(f"shard {shard} unexpectedly slices non-heavy package {name}")
        if weight != group.get("weight"):
            gaps.append(
                f"shard {shard} reports weight {group.get('weight')} but assigns {weight}"
            )
        computed_weights.append(weight)
        action_test_counts.append(shard_action_tests)
        non_action_weights.append(shard_non_action_weight)

    if not split_packages:
        gaps.append("no package was split across shards")
    if SPLIT_PACKAGE not in split_packages:
        gaps.append(f"{SPLIT_PACKAGE} is not split across shards")
    for shard, count in enumerate(action_test_counts, 1):
        if count == 0:
            gaps.append(f"shard {shard} carries no {SPLIT_PACKAGE} test target")
    for name in members:
        if name not in seen_whole and name not in split_seen:
            gaps.append(f"no shard builds {name}")
    for name in split_packages:
        if name not in split_seen:
            gaps.append(f"split package {name} has no slice on any shard")
    missing = sorted(WORKSPACE_TARGETS - set(seen_targets))
    if missing:
        gaps.append(f"no shard covers test targets {missing}")
    extra = sorted(set(seen_targets) - WORKSPACE_TARGETS)
    if extra:
        gaps.append(f"shards name targets outside the workspace {extra}")
    if computed_weights and min(computed_weights) > 0:
        if max(computed_weights) > 1.5 * min(computed_weights):
            gaps.append(
                f"shard weights {computed_weights} exceed the 1.5x bound "
                f"(max {max(computed_weights)} > 1.5 * min {min(computed_weights)})"
            )
        if non_action_weights and min(non_action_weights) > 0 and max(non_action_weights) > 1.5 * min(non_action_weights):
            gaps.append(
                f"non-{SPLIT_PACKAGE} weights {non_action_weights} exceed the 1.5x bound"
            )
    if len(seen_targets) != len(WORKSPACE_TARGETS):
        gaps.append(
            f"seen {len(seen_targets)} test targets vs {len(WORKSPACE_TARGETS)} in the workspace"
        )
    return gaps


def workflow_gaps(text: str) -> list[str]:
    """The shard step must use the splitter's argv lines and must not partition test cases.

    Comment lines are excluded: the workflow documents the retired flag, and documentation of a
    removed mechanism must not read as its presence.
    """
    code = "\n".join(
        line for line in text.splitlines() if not line.lstrip().startswith("#")
    )
    gaps: list[str] = []
    if "scripts/ci/shard_packages.py --shard" not in code:
        gaps.append("the shard step does not invoke scripts/ci/shard_packages.py")
    if "--of 4" not in code:
        gaps.append("the shard step does not ask for four shards")
    if "--no-tests=fail" not in code:
        gaps.append("the shard step dropped --no-tests=fail")
    if 'nextest_args[@]' not in code:
        gaps.append("the shard step does not pass the splitter's argv lines to nextest")
    if re.search(r"--partition\s+\"?count:", code):
        gaps.append("the shard still partitions test cases (--partition count:N/4)")
    return gaps


gaps = assignment_gaps(split(), MEMBERS, PACKAGE_WEIGHTS) + workflow_gaps(workflow)
if gaps:
    for gap in gaps:
        print(f"FAIL: {gap}", file=sys.stderr)
    sys.exit(1)
real = split()
weights = [group["weight"] for group in real["groups"]]
print(
    f"ok: 4 disjoint groups cover all {len(MEMBERS)} workspace members and "
    f"{len(WORKSPACE_TARGETS)} test targets; weights {weights}"
)

# Mutation controls: each mutant removes exactly what one case asserts.
dropped = json.loads(json.dumps(real))
dropped["groups"][0]["packages"] = dropped["groups"][0]["packages"][1:]
duplicated = json.loads(json.dumps(real))
duplicated["groups"][1]["packages"].append(real["groups"][0]["packages"][0])
emptied = json.loads(json.dumps(real))
emptied["groups"][2]["packages"] = []
emptied["groups"][2]["slices"] = []
emptied["groups"][2]["weight"] = 0
all_actions_one = json.loads(json.dumps(real))
moved_tests = []
moved_lib = False
for group in all_actions_one["groups"]:
    for slice_ in group["slices"]:
        if slice_["package"] == SPLIT_PACKAGE:
            moved_tests.extend(slice_["tests"])
            moved_lib = moved_lib or slice_["lib"]
            slice_["tests"] = []
            slice_["lib"] = False
for slice_ in all_actions_one["groups"][0]["slices"]:
    if slice_["package"] == SPLIT_PACKAGE:
        slice_["tests"] = moved_tests
        slice_["lib"] = moved_lib
unbalanced = json.loads(json.dumps(real))
victim = max(unbalanced["groups"][0]["packages"], key=lambda name: PACKAGE_WEIGHTS[name])
unbalanced["groups"][0]["packages"].remove(victim)
unbalanced["groups"][1]["packages"].append(victim)
unbalanced["groups"][0]["weight"] -= PACKAGE_WEIGHTS[victim]
unbalanced["groups"][1]["weight"] += PACKAGE_WEIGHTS[victim]
mutants = {
    "a package dropped from the union": assignment_gaps(dropped, MEMBERS, PACKAGE_WEIGHTS),
    "a package on two shards": assignment_gaps(duplicated, MEMBERS, PACKAGE_WEIGHTS),
    "an empty group": assignment_gaps(emptied, MEMBERS, PACKAGE_WEIGHTS),
    "all conveyor-actions targets on one shard": assignment_gaps(
        all_actions_one, MEMBERS, PACKAGE_WEIGHTS
    ),
    "weights beyond 1.5x": assignment_gaps(unbalanced, MEMBERS, PACKAGE_WEIGHTS),
    "the test-case partition back": workflow_gaps(
        workflow.replace(
            "scripts/ci/shard_packages.py --shard \"$SHARD\" --of 4",
            "echo '--partition count:${SHARD}/4'",
        )
        if 'scripts/ci/shard_packages.py --shard "$SHARD" --of 4' in workflow
        else workflow.replace("--no-tests=fail", '--no-tests=fail --partition "count:${SHARD}/4"')
    ),
    "the no-tests refusal dropped": workflow_gaps(
        workflow.replace("--no-tests=fail", "--no-tests=pass")
    ),
}
for name, mutant_gaps in mutants.items():
    if not mutant_gaps:
        print(f"FAIL: mutation control '{name}' was not refused", file=sys.stderr)
        sys.exit(1)
print("ok: every mutation control refuses the removed assertion")
print(
    f"ok: CI-COST.1 {SPLIT_PACKAGE} is split across all four shards, shard weights "
    f"{weights} are within 1.5x, and the groups cover every workspace test target disjointly"
)
PY
