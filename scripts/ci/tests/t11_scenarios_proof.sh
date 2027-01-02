#!/usr/bin/env bash
# conveyor#4060 — the T11 acceptance scenarios and their proof harness
# (scripts/ci/tests/t11_svc_proof.sh): the manifest declares all 12 behavioural scenarios and
# their command checks in gate_checks, the harness binds every requirement to its tagged tests,
# and the harness refuses every mutation that drops, moves or de-attributes a bound test.
#
# @verify=T11M.1 — T11.toml declares the 12 behavioural scenarios, every scenario has its
#   T11-scenario-<id> command check listed in gate_checks, the harness passes all 12 at HEAD
#   printing ok: <id>, and an unknown filter exits 2
# @verify=T11M.2 — in a temporary repository, the harness passes unmutated and fails (exit 1,
#   naming the scenario) on each of: a renamed test fn, a de-attributed test fn, a commented-out
#   test attribute, an #[ignore]d test, a dropped @verify tag, a @verify tag moved to another
#   test, a tag whose suffix collides (T11-RQ10.1 against T11-RQ10.11), an unbound tagged test,
#   and an AS-20 @verify line moved away from its Scenario block
#
# Offline: temp repositories only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/t11_scenarios_proof.sh [T11M.1|T11M.2]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|T11M.1|T11M.2) ;;
  *) echo "t11_scenarios_proof: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import pathlib
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
HARNESS = "scripts/ci/tests/t11_svc_proof.sh"
MANIFEST = ROOT / "acceptance" / "programme" / "T11.toml"
AS_DOC = "docs/plans/architecture/services/AS-20-metrics-and-metering.md"
GATE_EVIDENCE = "scripts/ci/gate_evidence.py"
RUST_FILES = [
    "crates/actions/tests/benefit_lifecycle.rs",
    "crates/actions/tests/c1.rs",
    "crates/actions/tests/campaign_join.rs",
    "crates/actions/tests/coach.rs",
    "crates/actions/tests/demo_credit.rs",
    "crates/actions/tests/framework_targets.rs",
    "crates/actions/tests/kata_benchmark.rs",
    "crates/actions/tests/kata_open.rs",
    "crates/actions/tests/lessons.rs",
    "crates/actions/tests/metrics.rs",
    "crates/api/tests/platform_provisioning.rs",
    "crates/store/tests/eval_slot.rs",
    "crates/store/tests/metrics_.rs",
    "crates/store/tests/rls_domain.rs",
]
SCENARIO_IDS = [
    "svc-20.1", "svc-20.2", "svc-20.3", "svc-20.4",
    "con-05", "con-06", "con-07", "rq-03", "rq-09", "rq-10", "rq-13", "rq-14",
]


def run(root: pathlib.Path, identifier: str | None) -> subprocess.CompletedProcess[str]:
    argv = ["bash", HARNESS]
    if identifier is not None:
        argv.append(identifier)
    return subprocess.run(argv, cwd=root, capture_output=True, text=True)


def check_m1() -> list[str]:
    problems: list[str] = []
    manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
    declared = [str(row.get("id")) for row in manifest.get("scenario") or []]
    if sorted(declared) != sorted(SCENARIO_IDS):
        problems.append(f"T11M.1 scenario ids are {sorted(declared)}, expected {sorted(SCENARIO_IDS)}")
    checks = {str(row.get("id")): row for row in manifest.get("check") or []}
    gate_checks = list((manifest.get("project") or {}).get("gate_checks") or [])
    for identifier in SCENARIO_IDS:
        check_id = f"T11-scenario-{identifier}"
        if check_id not in checks:
            problems.append(f"T11M.1 T11.toml declares no [[check]] {check_id}")
        elif checks[check_id].get("command") != f"bash {HARNESS} {identifier}":
            problems.append(f"T11M.1 {check_id} command is {checks[check_id].get('command')!r}")
        if check_id not in gate_checks:
            problems.append(f"T11M.1 gate_checks carries no {check_id}")
    completed = run(ROOT, None)
    if completed.returncode != 0:
        problems.append(f"T11M.1 harness exited {completed.returncode}: {(completed.stdout + completed.stderr)[-400:]}")
    for identifier in SCENARIO_IDS:
        if f"ok: {identifier}\n" not in completed.stdout:
            problems.append(f"T11M.1 harness printed no `ok: {identifier}` line")
    unknown = run(ROOT, "NOPE.1")
    if unknown.returncode != 2:
        problems.append(f"T11M.1 an unknown filter exited {unknown.returncode}, expected 2")
    return problems


def copy_tree(base: pathlib.Path) -> None:
    for relative in [HARNESS, GATE_EVIDENCE, AS_DOC, *RUST_FILES]:
        target = base / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / relative, target)
    subprocess.run(["git", "init", "-q", str(base)], check=True)


def replace(base: pathlib.Path, relative: str, old: str, new: str) -> None:
    path = base / relative
    text = path.read_text(encoding="utf-8")
    if old not in text:
        raise SystemExit(f"T11M.2 fixture drift: {relative} does not contain {old[:80]!r}")
    path.write_text(text.replace(old, new, 1), encoding="utf-8")


# (label, scenario id, [(file, old, new)], expected substring in the failure output)
MUTATIONS = [
    (
        "renamed test fn",
        "rq-09",
        [(
            "crates/actions/tests/c1.rs",
            "async fn a_case_edited_and_restored_during_a_run_measures_nothing()",
            "async fn a_case_edited_and_restored_during_a_run_measures_nothing_helper()",
        )],
        "does not define a_case_edited_and_restored_during_a_run_measures_nothing",
    ),
    (
        "de-attributed test fn",
        "rq-10",
        [(
            "crates/actions/tests/metrics.rs",
            "#[tokio::test(flavor = \"multi_thread\", worker_threads = 2)]\n"
            "async fn a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold()",
            "async fn a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold()",
        )],
        "is not a #[test]/#[tokio::test] fn",
    ),
    (
        "commented-out test attribute",
        "rq-10",
        [(
            "crates/actions/tests/metrics.rs",
            "#[tokio::test(flavor = \"multi_thread\", worker_threads = 2)]\n"
            "async fn a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold()",
            "// #[tokio::test(flavor = \"multi_thread\", worker_threads = 2)]\n"
            "async fn a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold()",
        )],
        "is not a #[test]/#[tokio::test] fn",
    ),
    (
        "ignored test",
        "rq-10",
        [(
            "crates/actions/tests/metrics.rs",
            "#[tokio::test(flavor = \"multi_thread\", worker_threads = 2)]\n"
            "async fn a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold()",
            "#[ignore]\n#[tokio::test(flavor = \"multi_thread\", worker_threads = 2)]\n"
            "async fn a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold()",
        )],
        "#[ignore]d",
    ),
    (
        "dropped @verify tag",
        "con-05",
        [(
            "crates/api/tests/platform_provisioning.rs",
            "// @verify=T11-CON05.2\n",
            "",
        )],
        "T11-CON05.2",
    ),
    (
        "tag moved to another test",
        "con-05",
        [
            ("crates/api/tests/platform_provisioning.rs", "// @verify=T11-CON05.2\n", ""),
            (
                "crates/api/tests/platform_provisioning.rs",
                "#[tokio::test]\nasync fn billing_is_readable_by_the_tenant_admin_and_refused_to_a_member()",
                "// @verify=T11-CON05.2\n#[tokio::test]\n"
                "async fn billing_is_readable_by_the_tenant_admin_and_refused_to_a_member()",
            ),
        ],
        "does not carry @verify=T11-CON05.2 on the test",
    ),
    (
        "tag suffix collision",
        "rq-10",
        [(
            "crates/actions/tests/metrics.rs",
            "// @verify=T11-RQ10.1\n",
            "// @verify=T11-RQ10.11\n",
        )],
        "T11-RQ10.1",
    ),
    (
        "unbound tagged test",
        "rq-10",
        [(
            "crates/actions/tests/metrics.rs",
            "// @verify=T11-RQ10.1\n",
            "// @verify=T11-RQ10.10\n#[test]\nfn an_unbound_t11_scenario() {}\n\n// @verify=T11-RQ10.1\n",
        )],
        "T11-RQ10.10",
    ),
    (
        "AS-20 @verify line moved off its Scenario block",
        "svc-20.1",
        [(
            AS_DOC,
            "  @verify=svc-20.1\n  Scenario: a flow metric recomputes from rows",
            "  Scenario: a flow metric recomputes from rows",
        ), (
            AS_DOC,
            "Invariant proved:",
            "@verify=svc-20.1\nInvariant proved:",
        )],
        "carries no `@verify=svc-20.1` line directly before a `Scenario:` line",
    ),
]


def check_m2() -> list[str]:
    problems: list[str] = []
    with tempfile.TemporaryDirectory(prefix="t11-scenarios-proof-") as tmp:
        base = pathlib.Path(tmp) / "repo"
        base.mkdir()
        copy_tree(base)
        baseline = run(base, None)
        if baseline.returncode != 0 or "t11_svc_proof: all 12 scenarios ok" not in baseline.stdout:
            problems.append(
                f"T11M.2 unmutated fixture fails: exit {baseline.returncode}: "
                f"{(baseline.stdout + baseline.stderr)[-400:]}"
            )
            return problems
        for label, scenario, edits, expected in MUTATIONS:
            edited = pathlib.Path(tmp) / f"mut-{len(problems)}-{abs(hash(label))}" / "repo"
            shutil.copytree(base, edited)
            for relative, old, new in edits:
                replace(edited, relative, old, new)
            completed = run(edited, scenario)
            output = completed.stdout + completed.stderr
            if completed.returncode != 1:
                problems.append(
                    f"T11M.2 {label}: {scenario} exited {completed.returncode}, expected 1: "
                    f"{output[-300:]}"
                )
                continue
            if scenario not in output or expected not in output or "FAIL:" not in output:
                problems.append(
                    f"T11M.2 {label}: {scenario} failed without naming the mutation "
                    f"({expected!r}): {output[-300:]}"
                )
            shutil.rmtree(edited.parent)
    return problems


def main() -> int:
    failures = 0
    if not ONLY or ONLY == "T11M.1":
        problems = check_m1()
        if problems:
            for problem in problems:
                print(f"FAIL: {problem}")
            failures += 1
        else:
            print(
                "ok: T11M.1 T11.toml declares the 12 scenarios and their gate checks, "
                "the harness passes all 12 and an unknown filter exits 2"
            )
    if not ONLY or ONLY == "T11M.2":
        problems = check_m2()
        if problems:
            for problem in problems:
                print(f"FAIL: {problem}")
            failures += 1
        else:
            print(
                "ok: T11M.2 the harness passes unmutated and refuses all 9 mutations: "
                + ", ".join(label for label, _sid, _edits, _expected in MUTATIONS)
            )
    return 1 if failures else 0


raise SystemExit(main())
PY
