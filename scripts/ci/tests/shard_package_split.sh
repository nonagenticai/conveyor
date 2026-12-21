#!/usr/bin/env bash
# Pins the package-partitioned shard build (#2546, rebalanced #2635).
#
# @verify=CI-SHARD-SPLIT.1 — the splitter emits one disjoint, non-empty group per shard
# @verify=CI-SHARD-SPLIT.2 — the shard job builds and runs exactly its group (no --partition)
# @verify=CI-SHARD-SPLIT.3 — the split is pinned offline, with mutation controls
# @verify=CI-COST.1 — conveyor-actions' test targets are split across all four shards, the shard
#                      weights are within 1.5x, and the groups cover every workspace test target
#                      disjointly
# @verify=CI-LATENCY.4 — the full assignment balances measured nextest runtime (not target count)
#                        within a tight bound while covering every workspace test target
# @verify=ci-flow.affected-shards.3 — an affected selection runs fewer legs and covers exactly
#                                      its selected targets, with no empty group
# @verify=ci-flow.affected-shards.4 — a full selection keeps the four-shard contract and the
#                                      mutation controls refuse gaps, duplicates and unselected
#                                      packages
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
import importlib.util
import json
import re
import subprocess
import sys

workflow_path = sys.argv[1]
workflow = open(workflow_path, encoding="utf-8").read()
SPLIT_PACKAGE = "conveyor-actions"

_spec = importlib.util.spec_from_file_location("shard_packages", "scripts/ci/shard_packages.py")
sp = importlib.util.module_from_spec(_spec)
# Python 3.14 dataclasses resolve annotations through sys.modules[cls.__module__]; register the
# dynamically loaded module before executing its body.
sys.modules["shard_packages"] = sp
_spec.loader.exec_module(sp)
ACTION_TARGET_WEIGHTS = sp.CONVEYOR_ACTIONS_TARGET_SECONDS
MEASURED_PACKAGE_WEIGHTS = sp.MEASURED_PACKAGE_SECONDS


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
# Every cargo lib-kind target counts as the lib unit-test target (#2805): proc-macro and
# cdylib/rlib crates have real `--lib` tests too (conveyor-actions-derive, walk-game, walk-world,
# conveyor-web), so a kind == ["lib"] test silently undercounted them and missed their coverage.
LIB_KINDS = frozenset({"lib", "proc-macro", "rlib", "dylib", "cdylib", "staticlib"})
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
    lib_targets = [
        target["name"] for target in targets if LIB_KINDS & set(target.get("kind") or [])
    ]
    if name == SPLIT_PACKAGE:
        PACKAGE_WEIGHTS[name] = sum(
            ACTION_TARGET_WEIGHTS.get(test, 1) for test in tests
        ) + (ACTION_TARGET_WEIGHTS.get("lib", 1) if lib_targets else 0)
    else:
        PACKAGE_WEIGHTS[name] = max(1, int(MEASURED_PACKAGE_WEIGHTS.get(name, 1)))
    for test_name in tests:
        WORKSPACE_TARGETS.add((name, "test", test_name))
    for lib_name in lib_targets:
        WORKSPACE_TARGETS.add((name, "lib", lib_name))
PACKAGE_TESTS = {name: set() for name in MEMBERS}
for package, kind, target in WORKSPACE_TARGETS:
    PACKAGE_TESTS[package].add((kind, target))


def assignment_gaps(
    assignment: dict,
    members: set,
    weights: dict,
    expected_members: set | None = None,
    require_four: bool = True,
) -> list[str]:
    """Everything wrong with a split, named; empty means the groups are usable."""
    if expected_members is None:
        expected_members = set(members)
    expected_targets = {
        (name, kind, target)
        for name in expected_members
        for kind, target in PACKAGE_TESTS.get(name, set())
    }
    groups = assignment.get("groups") or []
    gaps: list[str] = []
    if len(groups) != assignment.get("of", 0) or (require_four and len(groups) != 4):
        want = 4 if require_four else assignment.get("of")
        gaps.append(f"expected {want} groups, found {len(groups)}")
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
            if name not in expected_members:
                gaps.append(f"shard {shard} assigns unselected package {name}")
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
            if name not in expected_members:
                gaps.append(f"shard {shard} slice names unselected package {name}")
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
            weight += sum(ACTION_TARGET_WEIGHTS.get(test, 1) for test in tests)
            if lib:
                weight += ACTION_TARGET_WEIGHTS.get("lib", 1)
            if name == SPLIT_PACKAGE:
                shard_action_tests += len(tests)
            if require_four and name != SPLIT_PACKAGE:
                gaps.append(f"shard {shard} unexpectedly slices non-heavy package {name}")
        if weight != group.get("weight"):
            gaps.append(
                f"shard {shard} reports weight {group.get('weight')} but assigns {weight}"
            )
        computed_weights.append(weight)
        action_test_counts.append(shard_action_tests)
        non_action_weights.append(shard_non_action_weight)

    if require_four:
        if not split_packages:
            gaps.append("no package was split across shards")
        if SPLIT_PACKAGE not in split_packages:
            gaps.append(f"{SPLIT_PACKAGE} is not split across shards")
        for shard, count in enumerate(action_test_counts, 1):
            if count == 0:
                gaps.append(f"shard {shard} carries no {SPLIT_PACKAGE} test target")
    for name in split_packages:
        if name not in expected_members:
            gaps.append(f"split package {name} is not selected")
    for name in expected_members:
        if name not in seen_whole and name not in split_seen:
            gaps.append(f"no shard builds {name}")
    for name in split_packages:
        if name not in split_seen:
            gaps.append(f"split package {name} has no slice on any shard")
    missing = sorted(expected_targets - set(seen_targets))
    if missing:
        gaps.append(f"no shard covers test targets {missing}")
    extra = sorted(set(seen_targets) - expected_targets)
    if extra:
        gaps.append(f"shards name targets outside the expected set {extra}")
    if computed_weights and min(computed_weights) > 0:
        if max(computed_weights) > 1.5 * min(computed_weights):
            gaps.append(
                f"shard weights {computed_weights} exceed the 1.5x bound "
                f"(max {max(computed_weights)} > 1.5 * min {min(computed_weights)})"
            )
        # Runtime weighting intentionally assigns a large whole package (e.g. conveyor-api) to a
        # shard with a smaller conveyor-actions slice; only the total shard runtime must balance.
    if len(seen_targets) != len(expected_targets):
        gaps.append(
            f"seen {len(seen_targets)} test targets vs {len(expected_targets)} expected"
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
    if '--of "$SHARD_OF"' not in code:
        gaps.append("the shard step does not take the planned shard count")
    if '--packages "$SHARD_PACKAGES"' not in code:
        gaps.append("the shard step does not pass the affected package selection")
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
if min(weights) <= 0 or max(weights) > 1.1 * min(weights):
    print(
        f"FAIL: measured-runtime shard weights {weights} are not within the 1.1x balance bound",
        file=sys.stderr,
    )
    sys.exit(1)
print(
    f"ok: CI-LATENCY.4 measured-runtime shard weights {weights} are balanced within 1.1x "
    f"(max/min {max(weights)/min(weights):.2f})"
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
dropped_target = json.loads(json.dumps(real))
dropped_target_name = None
for group in dropped_target["groups"]:
    for slice_ in group["slices"]:
        if slice_["package"] == SPLIT_PACKAGE and slice_["tests"]:
            dropped_target_name = slice_["tests"].pop()
            group["weight"] -= ACTION_TARGET_WEIGHTS.get(dropped_target_name, 1)
            break
    if dropped_target_name:
        break
if not dropped_target_name:
    print("FAIL: cannot build the dropped-test-target mutant", file=sys.stderr)
    sys.exit(1)
mutants = {
    "a package dropped from the union": assignment_gaps(dropped, MEMBERS, PACKAGE_WEIGHTS),
    "a package on two shards": assignment_gaps(duplicated, MEMBERS, PACKAGE_WEIGHTS),
    "an empty group": assignment_gaps(emptied, MEMBERS, PACKAGE_WEIGHTS),
    "all conveyor-actions targets on one shard": assignment_gaps(
        all_actions_one, MEMBERS, PACKAGE_WEIGHTS
    ),
    "weights beyond 1.5x": assignment_gaps(unbalanced, MEMBERS, PACKAGE_WEIGHTS),
    "a test target dropped from a slice": assignment_gaps(
        dropped_target, MEMBERS, PACKAGE_WEIGHTS
    ),
    "the test-case partition back": workflow_gaps(
        workflow.replace(
            'scripts/ci/shard_packages.py --shard "$SHARD" --of "$SHARD_OF"',
            "echo '--partition count:${SHARD}/4'",
        )
        if 'scripts/ci/shard_packages.py --shard "$SHARD" --of "$SHARD_OF"' in workflow
        else workflow.replace("--no-tests=fail", '--no-tests=fail --partition "count:${SHARD}/4"')
    ),
    "the no-tests refusal dropped": workflow_gaps(
        workflow.replace("--no-tests=fail", "--no-tests=pass")
    ),
    "the affected package selection dropped": workflow_gaps(
        workflow.replace('--packages "$SHARD_PACKAGES"', '--packages ""')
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


# ── #2805 affected selection and validation ─────────────────────────────────────────────────
def plan_for(packages: list[str]) -> dict:
    completed = subprocess.run(
        [sys.executable, "-I", "scripts/ci/shard_packages.py", "--plan",
         "--packages", json.dumps(packages)],
        capture_output=True, text=True, check=False,
    )
    if completed.returncode != 0:
        print(f"FAIL: --plan failed for {packages}: {completed.stderr.strip()[:300]}",
              file=sys.stderr)
        sys.exit(1)
    return json.loads(completed.stdout)


def assignment_for(packages: list[str], of: int) -> dict:
    completed = subprocess.run(
        [sys.executable, "-I", "scripts/ci/shard_packages.py", "--json",
         "--of", str(of), "--packages", json.dumps(packages)],
        capture_output=True, text=True, check=False,
    )
    if completed.returncode != 0:
        print(f"FAIL: --json failed for {packages}: {completed.stderr.strip()[:300]}",
              file=sys.stderr)
        sys.exit(1)
    return json.loads(completed.stdout)


# A heavy selection must not collapse to one leg: it chooses >1 leg and no group exceeds the
# full four-shard maximum weight (#2805).
full_max_weight = max(weights)
heavy_closure = subprocess.run(
    [sys.executable, "-I", "scripts/ci/affected.py", "--fail-closed",
     "--files", "crates/domain/src/lib.rs"],
    capture_output=True, text=True, check=False,
)
if heavy_closure.returncode != 0:
    print(f"FAIL: affected.py failed for the crates/domain closure: "
          f"{heavy_closure.stderr.strip()[:200]}", file=sys.stderr)
    sys.exit(1)
heavy_closure_packages = json.loads(heavy_closure.stdout)["packages"]
for heavy_label, heavy_selection in (
    ("conveyor-actions", ["conveyor-actions"]),
    ("crates/domain closure", heavy_closure_packages),
):
    heavy_plan = plan_for(heavy_selection)
    if heavy_plan.get("mode") != "affected" or heavy_plan.get("of", 0) <= 1:
        print(f"FAIL: heavy selection {heavy_label} did not choose >1 leg: {heavy_plan}",
              file=sys.stderr)
        sys.exit(1)
    heavy_assignment = assignment_for(heavy_plan["packages"], heavy_plan["of"])
    heavy_weights = [group["weight"] for group in heavy_assignment["groups"]]
    if max(heavy_weights) > full_max_weight:
        print(f"FAIL: heavy selection {heavy_label} weights {heavy_weights} exceed the "
              f"full-shard max {full_max_weight}", file=sys.stderr)
        sys.exit(1)
    print(f"ok: heavy selection {heavy_label} chooses affected:{heavy_plan['of']}, "
          f"weights {heavy_weights} <= full-shard max {full_max_weight}")

# The smallest safe leg count wins: one selected crate needs one leg, never a split for its
# two targets.
for package, expected_of in (
    ("conveyor-actions-derive", 1),
    ("conveyor-billing-shim", 1),
):
    plan = plan_for([package])
    if plan.get("mode") != "affected" or plan.get("of") != expected_of:
        print(f"FAIL: {package} plan expected affected/{expected_of}, got {plan}",
              file=sys.stderr)
        sys.exit(1)
    if plan.get("shards") != list(range(1, expected_of + 1)):
        print(f"FAIL: {package} plan shards {plan.get('shards')}", file=sys.stderr)
        sys.exit(1)
    assignment = assignment_for([package], expected_of)
    if assignment.get("mode") != "affected" or assignment.get("shards") != plan["shards"]:
        print(f"FAIL: {package} assignment shape {assignment}", file=sys.stderr)
        sys.exit(1)
    affected_gaps = assignment_gaps(
        assignment,
        MEMBERS,
        PACKAGE_WEIGHTS,
        expected_members={package},
        require_four=False,
    )
    if affected_gaps:
        print(f"FAIL: {package} affected coverage gaps: {affected_gaps}", file=sys.stderr)
        sys.exit(1)
    for shard in plan["shards"]:
        completed = subprocess.run(
            [sys.executable, "-I", "scripts/ci/shard_packages.py", "--shard", str(shard),
             "--of", str(expected_of), "--packages", json.dumps([package])],
            capture_output=True, text=True, check=False,
        )
        if completed.returncode != 0 or not completed.stdout.strip():
            print(f"FAIL: {package} shard {shard} produced no argv: {completed.stderr}",
                  file=sys.stderr)
            sys.exit(1)
    over = subprocess.run(
        [sys.executable, "-I", "scripts/ci/shard_packages.py", "--shard",
         str(expected_of + 1), "--of", str(expected_of), "--packages", json.dumps([package])],
        capture_output=True, text=True, check=False,
    )
    if over.returncode == 0:
        print(f"FAIL: {package} shard {expected_of + 1} should not exist", file=sys.stderr)
        sys.exit(1)
    # mutation control: an unselected package assigned to a shard is refused.
    unselected = json.loads(json.dumps(assignment))
    unselected["groups"][0]["packages"].append("conveyor-domain")
    unselected["groups"][0]["weight"] += PACKAGE_WEIGHTS["conveyor-domain"]
    if not assignment_gaps(
        unselected, MEMBERS, PACKAGE_WEIGHTS,
        expected_members={package}, require_four=False,
    ):
        print(f"FAIL: mutation control did not refuse an unselected package for {package}",
              file=sys.stderr)
        sys.exit(1)

# A full selection keeps four legs; --packages with a candidate mutation is refused by the
# splitter itself (unknown member, empty selection, empty resulting group).
full_plan = plan_for(sorted(MEMBERS))
if full_plan.get("mode") != "full" or full_plan.get("of") != 4:
    print(f"FAIL: full plan expected full/4, got {full_plan}", file=sys.stderr)
    sys.exit(1)
for bad_args, needle in (
    (["--packages", '["not-a-member"]'], "non-member"),
    (["--packages", "[]"], "empty selection"),
    (["--of", "4", "--packages", '["conveyor-actions-derive"]'], "empty shard"),
    (["--of", "5"], "between 1 and 4"),
):
    completed = subprocess.run(
        [sys.executable, "-I", "scripts/ci/shard_packages.py", "--json", *bad_args],
        capture_output=True, text=True, check=False,
    )
    if completed.returncode == 0 or needle not in (completed.stderr + completed.stdout):
        print(f"FAIL: shard_packages.py accepted or misreported {bad_args}: "
              f"rc={completed.returncode} out={completed.stdout[:200]} err={completed.stderr[:200]}",
              file=sys.stderr)
        sys.exit(1)

print("ok: ci-flow.affected-shards.3 an affected selection runs fewer legs and covers exactly its targets")
print("ok: ci-flow.affected-shards.4 a full selection keeps four legs; mutation controls refuse gaps, duplicates and unselected packages")
PY
