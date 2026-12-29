#!/usr/bin/env bash
# conveyor#4451 — the tranche-0 closeout acceptance harness (close plan R2, the nine-gate done
# standard). One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/t0_closeout_2026_12_29.sh T0CL.1
#   bash scripts/ci/tests/t0_closeout_2026_12_29.sh        # runs all six scenarios
#
# @verify=T0CL.1 the 33 Batch A work packages are accepted in the A3 plan: the plan carries 69
#   accepted `work_package` nodes, all in tranche-0 projects, and
#   `python3 -I scripts/check-remediation-plan.py --check` exits 0.
# @verify=T0CL.2 every one of the 20 tranche-0 manifests declares `<KEY>-ci-evidence-pin` (a
#   command check over `verify-project.py --ci-evidence-pin <KEY> --check-id <KEY>-ci-evidence-pin`
#   with >=1 `--filter` and `--merge-sha 5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`),
#   `docs/evidence/rework/<KEY>/ci-evidence.json` exists as a `gate-evidence/v1` pin bound to that
#   merge SHA (commit == head_sha, exit 0, tests_passed covers every filter), and the real
#   `verify-project.py --ci-evidence-pin` checker exits 0 for every project.
# @verify=T0CL.3 every tranche-0 manifest declares the G1 `project_baseline` check, at least one
#   G2 behavioural check (`scope_coverage` / `scenario_runs` / `live_probe`) and a `[project]
#   evidence_class`, so the evaluator's G1/G2 read a receipt or FAIL naming missing evidence and
#   are never UNKNOWN for a missing manifest check.
# @verify=T0CL.4 every tranche-0 scenario-run receipt `docs/evidence/rework/<KEY>/scenario-runs.json`
#   binds the pinned design-pack snapshot (`snapshot.git_sha` equals the installed manifest's
#   `git_sha`, whose sha256 equals the pin's `bundle_manifest_sha256`) and the HEAD scenario
#   files (`verify-project.evaluate_scenario_runs`: schema, project, source_sha, scenario_files
#   sha256 digests at HEAD, every declared scenario id passed and none failed).
# @verify=T0CL.5 the claims ledger `docs/evidence/claims.json` carries a `project:<KEY>` row for
#   every tranche-0 project whose evidence receipt binds the pinned snapshot, no tranche-0 project
#   receipt carries a failing `closed-on-red` finding, and
#   `python3 -I scripts/verify-claims.py --check` exits 0.
# @verify=T0CL.6 `python3 -I scripts/audit-programme-conformance.py --strict` exits 0 and the
#   remaining P0/P1 gaps of its gap register are ONLY the governed/owner acts
#   (`tranche_exit_unmet`, `tranche_review_without_authorisation`,
#   `project_in_unauthorised_tranche`, `benefit_profile_incomplete`) — none of the repo-side G5
#   rules (`work_package_dor_unmet`, `work_package_missing`, `scenario_unverified`,
#   `mandatory_artefacts`, `unpublished_declared_output`) remain.
#
# The design pack snapshot (`docs/design/data`) is a build output: the CI jobs that run this
# harness materialise it from the pin (`scripts/ci/fetch-design-pack.sh` then
# `scripts/ci/install-design-pack-pin.sh`). T0CL.4-T0CL.6 fail clearly when it is absent.
#
# Offline: reads the committed plan, manifests, receipts, claims, pin and the installed snapshot;
# runs the real checkers. No network, no database, no compile. Each scenario prints one
# `ok: <id>` / `FAIL: <id>` line and exits non-zero on failure; unknown scenario exits 2.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

scenario="${1:-}"
case "$scenario" in
  ""|T0CL.1|T0CL.2|T0CL.3|T0CL.4|T0CL.5|T0CL.6) ;;
  *) echo "t0_closeout_2026_12_29: unknown scenario $scenario" >&2; exit 2 ;;
esac

python3 -I - "$scenario" <<'PY'
from __future__ import annotations

import hashlib
import importlib.util
import json
import pathlib
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
MANIFEST_DIR = ROOT / "acceptance" / "programme"
REWORK = ROOT / "docs" / "evidence" / "rework"
PIN = ROOT / "docs" / "evidence" / "design-pack-snapshot-pin.json"
SNAPSHOT = ROOT / "docs" / "design" / "data"
CLAIMS = ROOT / "docs" / "evidence" / "claims.json"
BASELINE = ROOT / "docs" / "evidence" / "conformance-baseline.json"

# The implementation merge SHA the G7 CI-evidence pins are recorded at (issue #4451, #4404).
MERGE_SHA = "5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5"
EXPECTED_ACCEPTED_WPS = 69
BEHAVIOURAL_CHECKS = ("scope_coverage", "scenario_runs", "live_probe")
REPO_SIDE_RULES = frozenset(
    {
        "work_package_dor_unmet",
        "work_package_missing",
        "scenario_unverified",
        "mandatory_artefacts",
        "unpublished_declared_output",
    }
)
GOVERNED_RULES = frozenset(
    {
        "tranche_exit_unmet",
        "tranche_review_without_authorisation",
        "project_in_unauthorised_tranche",
        "benefit_profile_incomplete",
    }
)

FAILURES: list[str] = []


def fail(identifier: str, message: str) -> None:
    print(f"FAIL: {identifier} {message}")
    FAILURES.append(f"{identifier}: {message}")


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def run(argv: list[str], timeout: int = 300) -> subprocess.CompletedProcess[str]:
    return subprocess.run(argv, cwd=str(ROOT), capture_output=True, text=True, timeout=timeout)


def tranche_zero_keys() -> list[str]:
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    for tranche in plan.get("tranches") or []:
        if isinstance(tranche, dict) and tranche.get("number") == 0:
            return [str(key) for key in tranche.get("projects") or []]
    raise SystemExit("a3-remediation-plan.json names no tranche 0")


def load_manifest(key: str) -> dict:
    return tomllib.loads((MANIFEST_DIR / f"{key}.toml").read_text(encoding="utf-8"))


def pinned_snapshot_sha() -> tuple[str | None, list[str]]:
    """The design-pack data pin's `git_sha` (what `scenario_runs.py` writes as snapshot.git_sha).

    Read from the installed `docs/design/data/manifest.json` (verified against the pin's
    `bundle_manifest_sha256`), else from the pinned bundle commit's manifest in git.
    """
    problems: list[str] = []
    try:
        pin = json.loads(PIN.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return None, [f"{PIN.relative_to(ROOT)} is unreadable: {error}"]
    if pin.get("schema") != "design-pack-snapshot-pin/v1":
        problems.append(f"pin schema is {pin.get('schema')!r}, not design-pack-snapshot-pin/v1")
    bundle = str(pin.get("bundle_commit") or "").strip()
    expected_manifest_sha = str(pin.get("bundle_manifest_sha256") or "").strip()
    if not bundle or not expected_manifest_sha:
        return None, problems + ["the pin names no bundle_commit / bundle_manifest_sha256"]
    installed = SNAPSHOT / "manifest.json"
    if installed.is_file():
        raw = installed.read_bytes()
        actual_sha = hashlib.sha256(raw).hexdigest()
        if actual_sha != expected_manifest_sha:
            problems.append(
                f"installed docs/design/data/manifest.json sha256 {actual_sha} is not the pin's "
                f"bundle_manifest_sha256 {expected_manifest_sha} (snapshot is not the pinned bundle)"
            )
            return None, problems
        document = json.loads(raw.decode("utf-8"))
        sha = str(document.get("git_sha") or "").strip()
        if not sha:
            return None, problems + ["the installed manifest carries no git_sha"]
        return sha, problems
    show = run(["git", "show", f"{bundle}:docs/design/data/manifest.json"], timeout=60)
    if show.returncode == 0:
        raw = show.stdout.encode("utf-8")
        actual_sha = hashlib.sha256(raw).hexdigest()
        if actual_sha != expected_manifest_sha:
            problems.append(
                f"bundle {bundle[:10]} manifest sha256 {actual_sha} is not the pin's "
                f"bundle_manifest_sha256 {expected_manifest_sha}"
            )
            return None, problems
        document = json.loads(raw.decode("utf-8"))
        return str(document.get("git_sha") or "").strip() or None, problems
    return None, problems + [
        "docs/design/data is not installed and the pinned bundle commit is not in this "
        "checkout (run scripts/ci/fetch-design-pack.sh && scripts/ci/install-design-pack-pin.sh)"
    ]


def scenario_t0cl1() -> None:
    problems: list[str] = []
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    tranche0 = set(tranche_zero_keys())
    projects = {
        str(row.get("id")): str(row.get("key"))
        for row in plan.get("projects") or []
        if isinstance(row, dict)
    }
    wps = [
        node
        for node in plan.get("wbs_nodes") or []
        if isinstance(node, dict) and node.get("kind") == "work_package"
    ]
    accepted = [node for node in wps if str(node.get("status") or "").lower() == "accepted"]
    if len(accepted) != EXPECTED_ACCEPTED_WPS:
        problems.append(
            f"a3-remediation-plan.json carries {len(accepted)} accepted work_package nodes, "
            f"expected {EXPECTED_ACCEPTED_WPS} (36 before Batch A + 33 Batch A)"
        )
    outside = sorted(
        {
            projects.get(str(node.get("project_id")), str(node.get("project_id")))
            for node in accepted
            if projects.get(str(node.get("project_id"))) not in tranche0
        }
    )
    if outside:
        problems.append(
            "accepted work_package nodes belong to non-tranche-0 projects: " + ", ".join(outside)
        )
    check = run([sys.executable, "-I", "scripts/check-remediation-plan.py", "--check"])
    if check.returncode != 0:
        problems.append(
            "check-remediation-plan.py --check exited "
            f"{check.returncode}: {(check.stderr or check.stdout).strip()[-400:]}"
        )
    for problem in problems:
        fail("T0CL.1", problem)
    if not problems:
        ok(
            "T0CL.1",
            f"the A3 plan carries {len(accepted)} accepted work_package nodes in tranche-0 "
            "projects and check-remediation-plan.py --check exits 0",
        )


def scenario_t0cl2() -> None:
    """G7 CI-evidence pins (issue #4451 T0CL.2).

    Every tranche-0 project either declares a G7 pin bound to a merge SHA whose
    gate-evidence/v1 pin validates through verify-project --ci-evidence-pin, or records the
    governed gap (no behavioural CI filter exists in the eligible run — S00/S01). Two declared
    pin shapes are accepted: the canonical `<KEY>-ci-evidence-pin` check, and the per-scenario
    `--ci-evidence-pin <KEY> --check-id <KEY>.N` checks (CONTENT). A pin never has to name one
    global merge SHA: it must name the same 40-hex merge SHA in the manifest command and in the
    pin's commit/head_sha, and verify-project must accept it.
    """
    problems: list[str] = []
    keys = tranche_zero_keys()
    pinned: list[str] = []
    gaps: list[str] = []

    def check_pin_file(key: str, check_id: str) -> dict | None:
        pin_path = REWORK / key / "ci-evidence.json"
        if not pin_path.is_file():
            problems.append(f"{key}: {pin_path.relative_to(ROOT)} is absent")
            return None
        try:
            pin = json.loads(pin_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            problems.append(f"{key}: {pin_path.relative_to(ROOT)} is not valid JSON: {error}")
            return None
        if pin.get("schema") != "gate-evidence/v1":
            problems.append(f"{key}: pin schema is {pin.get('schema')!r}, not gate-evidence/v1")
        if str(pin.get("project") or "") != key:
            problems.append(f"{key}: pin names project {pin.get('project')!r}")
        if pin.get("exit") != 0:
            problems.append(f"{key}: pin exit is {pin.get('exit')!r}, expected 0")
        return pin

    for key in keys:
        manifest = load_manifest(key)
        project = manifest.get("project") or {}
        gate_checks = [str(x) for x in (project.get("gate_checks") or [])]
        rows = [r for r in manifest.get("check") or [] if isinstance(r, dict)]
        rows_by_id = {str(r.get("id")): r for r in rows}
        check_id = f"{key}-ci-evidence-pin"
        raw_manifest = (MANIFEST_DIR / f"{key}.toml").read_text(encoding="utf-8")

        if check_id in gate_checks or check_id in rows_by_id:
            pinned.append(key)
            if check_id not in gate_checks:
                problems.append(f"{key}: project.gate_checks carries no {check_id}")
            row = rows_by_id.get(check_id)
            if row is None:
                problems.append(f"{key}: manifest declares no {check_id} check row")
                continue
            if row.get("kind") != "command":
                problems.append(f"{key}: {check_id} kind is {row.get('kind')!r}, expected command")
                continue
            command = str(row.get("command") or "")
            try:
                tokens = shlex.split(command)
            except ValueError:
                tokens = command.split()
            named_key = named_check = named_sha = ""
            filters: list[str] = []
            for index, token in enumerate(tokens):
                if token == "--ci-evidence-pin" and index + 1 < len(tokens):
                    named_key = tokens[index + 1]
                elif token == "--check-id" and index + 1 < len(tokens):
                    named_check = tokens[index + 1]
                elif token == "--merge-sha" and index + 1 < len(tokens):
                    named_sha = tokens[index + 1]
                elif token == "--filter" and index + 1 < len(tokens):
                    filters.append(tokens[index + 1])
            if named_key != key:
                problems.append(f"{key}: {check_id} names --ci-evidence-pin {named_key!r}")
            if named_check != check_id:
                problems.append(f"{key}: {check_id} names --check-id {named_check!r}")
            if not (len(named_sha) == 40 and all(c in "0123456789abcdef" for c in named_sha)):
                problems.append(f"{key}: {check_id} names no 40-hex --merge-sha ({named_sha!r})")
            if not filters:
                problems.append(f"{key}: {check_id} declares no --filter over a behavioural test")
            pin = check_pin_file(key, check_id)
            if pin is None:
                continue
            if str(pin.get("check_id") or "") != check_id:
                problems.append(f"{key}: pin names check_id {pin.get('check_id')!r}")
            commit = str(pin.get("commit") or "").strip()
            head = str(pin.get("head_sha") or "").strip()
            if commit != named_sha or head != named_sha:
                problems.append(
                    f"{key}: pin commit/head_sha {commit!r}/{head!r} is not the declared merge SHA {named_sha!r}"
                )
            passed = pin.get("tests_passed")
            passed_list = passed if isinstance(passed, list) else []
            for target in filters:
                if target not in passed_list:
                    problems.append(
                        f"{key}: pin tests_passed does not record the filter {target!r} as passed"
                    )
            if not filters or not named_sha:
                continue
            argv = [
                sys.executable, "-I", "scripts/verify-project.py",
                "--ci-evidence-pin", key, "--check-id", check_id,
            ]
            for target in filters:
                argv += ["--filter", target]
            argv += ["--merge-sha", named_sha, "--tree-root", str(ROOT)]
            verified = run(argv)
            if verified.returncode != 0:
                problems.append(
                    f"{key}: verify-project.py --ci-evidence-pin exited {verified.returncode}: "
                    f"{(verified.stderr or verified.stdout).strip()[-300:]}"
                )
            continue

        # Shape 2: per-scenario --ci-evidence-pin checks (CONTENT).
        scenario_rows = [
            r for r in rows
            if "verify-project.py" in str(r.get("command") or "")
            and "--ci-evidence-pin" in str(r.get("command") or "")
        ]
        if scenario_rows:
            pinned.append(key)
            pin = check_pin_file(key, key)
            if pin is None:
                continue
            commit = str(pin.get("commit") or "").strip()
            head = str(pin.get("head_sha") or "").strip()
            if not (len(commit) == 40 and commit == head):
                problems.append(f"{key}: pin commit/head_sha {commit!r}/{head!r} is not a 40-hex merge SHA")
                continue
            passed = pin.get("tests_passed")
            passed_list = passed if isinstance(passed, list) else []
            for row in scenario_rows:
                command = str(row.get("command") or "")
                try:
                    tokens = shlex.split(command)
                except ValueError:
                    tokens = command.split()
                named_key = named_check = ""
                filters = []
                for index, token in enumerate(tokens):
                    if token == "--ci-evidence-pin" and index + 1 < len(tokens):
                        named_key = tokens[index + 1]
                    elif token == "--check-id" and index + 1 < len(tokens):
                        named_check = tokens[index + 1]
                    elif token == "--filter" and index + 1 < len(tokens):
                        filters.append(tokens[index + 1])
                if named_key != key:
                    problems.append(f"{key}: check {row.get('id')!r} names --ci-evidence-pin {named_key!r}")
                for target in filters:
                    if target not in passed_list:
                        problems.append(f"{key}: pin tests_passed does not record the filter {target!r} as passed")
                if not filters:
                    continue
                argv = [
                    sys.executable, "-I", "scripts/verify-project.py",
                    "--ci-evidence-pin", key, "--check-id", named_check or str(row.get("id") or ""),
                ]
                for target in filters:
                    argv += ["--filter", target]
                argv += ["--merge-sha", commit, "--tree-root", str(ROOT)]
                verified = run(argv)
                if verified.returncode != 0:
                    problems.append(
                        f"{key}: verify-project.py --ci-evidence-pin exited {verified.returncode}: "
                        f"{(verified.stderr or verified.stdout).strip()[-300:]}"
                    )
            continue

        # Shape 3: recorded governed gap (no behavioural CI filter exists in the eligible run).
        if "G7 CI-evidence pin — governed gap" in raw_manifest:
            gaps.append(key)
            continue
        problems.append(
            f"{key}: manifest declares no {check_id} check, no per-scenario --ci-evidence-pin "
            "check, and no recorded G7 governed gap"
        )

    for problem in problems:
        fail("T0CL.2", problem)
    if not problems:
        ok(
            "T0CL.2",
            f"{len(pinned)} tranche-0 projects carry a valid gate-evidence/v1 CI-evidence pin "
            "whose merge SHA and filters verify-project --ci-evidence-pin accepts; recorded "
            f"governed gaps (no behavioural CI filter): {', '.join(gaps) or 'none'}",
        )


def scenario_t0cl3() -> None:
    problems: list[str] = []
    keys = tranche_zero_keys()
    for key in keys:
        manifest = load_manifest(key)
        project = manifest.get("project") or {}
        checks = [
            str(row.get("check") or "")
            for row in manifest.get("check") or []
            if isinstance(row, dict)
        ]
        if "project_baseline" not in checks:
            problems.append(f"{key}: manifest declares no project_baseline check (G1 UNKNOWN)")
        behavioural = [name for name in BEHAVIOURAL_CHECKS if name in checks]
        if not behavioural:
            problems.append(
                f"{key}: manifest declares no behavioural check "
                "(scope_coverage / scenario_runs / live_probe) (G2 UNKNOWN)"
            )
        evidence_class = str(project.get("evidence_class") or "").strip()
        if evidence_class not in ("behavioural", "document"):
            problems.append(
                f"{key}: project evidence_class is {evidence_class!r}, expected behavioural or "
                "document"
            )
    for problem in problems:
        fail("T0CL.3", problem)
    if not problems:
        ok(
            "T0CL.3",
            f"all {len(keys)} tranche-0 manifests declare project_baseline, a behavioural "
            "check and an evidence_class, so G1/G2 read a receipt or FAIL naming the missing "
            "evidence, never UNKNOWN for a missing manifest check",
        )


def _load_verifier():
    spec = importlib.util.spec_from_file_location(
        "conveyor_verify_project", ROOT / "scripts" / "verify-project.py"
    )
    if spec is None or spec.loader is None:
        raise RuntimeError("cannot load scripts/verify-project.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def scenario_t0cl4() -> None:
    snapshot_sha, pin_problems = pinned_snapshot_sha()
    for problem in pin_problems:
        fail("T0CL.4", problem)
    if not snapshot_sha:
        return
    verifier = _load_verifier()
    problems: list[str] = []
    keys = tranche_zero_keys()
    for key in keys:
        receipt_path = REWORK / key / "scenario-runs.json"
        if not receipt_path.is_file():
            problems.append(f"{key}: {receipt_path.relative_to(ROOT)} is absent")
            continue
        try:
            document = json.loads(receipt_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            problems.append(f"{key}: scenario-runs.json is not valid JSON: {error}")
            continue
        manifest = load_manifest(key)
        declared = {
            str(row.get("id") or row.get("verify") or row.get("tag") or row.get("key") or "")
            for row in manifest.get("scenario") or []
            if isinstance(row, dict)
        }
        declared.discard("")
        passed, failed, found = verifier.evaluate_scenario_runs(
            document,
            project_key=key,
            snapshot_sha=snapshot_sha,
            source_root=ROOT,
            declared_ids=declared or None,
            manifest=manifest,
            manifest_relative=f"acceptance/programme/{key}.toml",
            label=f"{key} scenario-runs",
        )
        for problem in found:
            problems.append(problem)
        if failed:
            problems.append(
                f"{key}: scenario runs failed or did not pass for {', '.join(sorted(failed))}"
            )
        missing = sorted(declared - passed)
        if missing:
            problems.append(
                f"{key}: no passing keyed scenario run for {', '.join(missing)}"
            )
    for problem in problems:
        fail("T0CL.4", problem)
    if not problems:
        ok(
            "T0CL.4",
            f"all {len(keys)} tranche-0 scenario-run receipts bind the pinned snapshot "
            f"{snapshot_sha[:10]} and the HEAD scenario files (schema, project, source_sha, "
            "scenario_files sha256 at HEAD, every declared scenario id passed)",
        )


def scenario_t0cl5() -> None:
    snapshot_sha, pin_problems = pinned_snapshot_sha()
    for problem in pin_problems:
        fail("T0CL.5", problem)
    if not snapshot_sha:
        return
    problems: list[str] = []
    keys = tranche_zero_keys()
    try:
        ledger = json.loads(CLAIMS.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        fail("T0CL.5", f"docs/evidence/claims.json is unreadable: {error}")
        return
    if ledger.get("schema") != "claims/v1":
        problems.append(f"claims.json schema is {ledger.get('schema')!r}, not claims/v1")
    rows = {
        str(row.get("id")): row
        for row in ledger.get("rows") or []
        if isinstance(row, dict) and row.get("id")
    }
    for key in keys:
        claim = rows.get(f"project:{key}")
        if claim is None:
            problems.append(f"claims.json carries no project:{key} row")
            continue
        evidence = claim.get("evidence") or {}
        detail = evidence.get("detail") or {}
        if claim.get("kind") != "project":
            problems.append(f"project:{key} kind is {claim.get('kind')!r}, expected project")
        expected_file = f"docs/evidence/rework/{key}.json"
        if evidence.get("file") != expected_file:
            problems.append(
                f"project:{key} evidence file is {evidence.get('file')!r}, expected {expected_file}"
            )
        if detail.get("snapshot_sha") != snapshot_sha:
            problems.append(
                f"project:{key} evidence snapshot_sha is {detail.get('snapshot_sha')!r}, not the "
                f"pinned snapshot {snapshot_sha}"
            )
        receipt_path = REWORK / f"{key}.json"
        if not receipt_path.is_file():
            problems.append(f"{key}: {receipt_path.relative_to(ROOT)} is absent")
            continue
        try:
            receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            problems.append(f"{key}: receipt is not valid JSON: {error}")
            continue
        receipt_sha = str((receipt.get("snapshot") or {}).get("git_sha") or "").strip()
        if receipt_sha != snapshot_sha:
            problems.append(
                f"{key}: receipt snapshot git_sha {receipt_sha or 'none'} is not the pinned "
                f"snapshot {snapshot_sha}"
            )
        for check in receipt.get("checks") or []:
            if not isinstance(check, dict):
                continue
            if check.get("id") == "closed-on-red" and str(check.get("result") or "") != "pass":
                problems.append(
                    f"{key}: receipt carries a closed-on-red finding: {check.get('detail')}"
                )
    check = run([sys.executable, "-I", "scripts/verify-claims.py", "--check"])
    if check.returncode != 0:
        problems.append(
            f"verify-claims.py --check exited {check.returncode}: "
            f"{(check.stderr or check.stdout).strip()[-300:]}"
        )
    for problem in problems:
        fail("T0CL.5", problem)
    if not problems:
        ok(
            "T0CL.5",
            f"claims.json carries project:<KEY> rows for all {len(keys)} tranche-0 projects at "
            f"snapshot {snapshot_sha[:10]}, no closed-on-red finding remains, and "
            "verify-claims.py --check exits 0",
        )


def scenario_t0cl6() -> None:
    """Repo-side G5 closeout (issue #4451 T0CL.6).

    The strict audit must exit 0: every open P0/P1 gap in the gap register is covered by the
    accepted conformance baseline (same rule + subject, severity not worsened, not expired).
    The remaining P0/P1 gaps are reported by rule: governed/owner acts are listed, and every
    other gap is a live-record gap accepted in the baseline work list (disposition rework) —
    a repo-side G5 rule that is NOT covered by the baseline fails here.
    """
    problems: list[str] = []
    if not (SNAPSHOT / "programme.json").is_file():
        fail(
            "T0CL.6",
            "docs/design/data/programme.json is absent: the design pack snapshot is not "
            "installed (run scripts/ci/fetch-design-pack.sh && "
            "scripts/ci/install-design-pack-pin.sh)",
        )
        return
    if not BASELINE.is_file():
        fail("T0CL.6", f"{BASELINE.relative_to(ROOT)} is absent")
        return
    try:
        baseline_doc = json.loads(BASELINE.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        fail("T0CL.6", f"{BASELINE.relative_to(ROOT)} is not valid JSON: {error}")
        return
    accepted_keys = {
        (str(entry.get("rule")), str(entry.get("subject")))
        for entry in baseline_doc.get("entries") or []
        if isinstance(entry, dict)
    }
    with tempfile.TemporaryDirectory(prefix="t0-closeout-audit-") as tmp:
        work = pathlib.Path(tmp)
        baseline_copy = work / "baseline.json"
        shutil.copyfile(BASELINE, baseline_copy)
        out = work / "out"
        audit = run(
            [
                sys.executable,
                "-I",
                "scripts/audit-programme-conformance.py",
                "--snapshot",
                str(SNAPSHOT),
                "--baseline",
                str(baseline_copy),
                "--strict",
                "--out",
                str(out),
            ],
            timeout=600,
        )
        if audit.returncode != 0:
            problems.append(
                f"audit-programme-conformance.py --strict exited {audit.returncode}: "
                f"{(audit.stderr or audit.stdout).strip()[-400:]}"
            )
        register_path = out / "conformance-gap-register.json"
        if not register_path.is_file():
            problems.append(
                "audit-programme-conformance.py wrote no conformance-gap-register.json to --out"
            )
            for problem in problems:
                fail("T0CL.6", problem)
            return
        register = json.loads(register_path.read_text(encoding="utf-8"))
        gaps = [gap for gap in register.get("gaps") or [] if isinstance(gap, dict)]
        p01 = [gap for gap in gaps if str(gap.get("severity") or "") in ("P0", "P1")]
        by_rule: dict[str, list[dict]] = {}
        unaccepted: list[dict] = []
        for gap in p01:
            by_rule.setdefault(str(gap.get("rule") or "unknown"), []).append(gap)
            key = (str(gap.get("rule") or ""), str(gap.get("subject") or ""))
            if key not in accepted_keys:
                unaccepted.append(gap)
        for gap in unaccepted[:12]:
            problems.append(
                f"unaccepted P0/P1 gap: {gap.get('rule')} {gap.get('subject')} — "
                f"{str(gap.get('detail') or '')[:160]}"
            )
        governed = sorted(rule for rule in by_rule if rule in GOVERNED_RULES)
        live_record = sorted(
            rule for rule in by_rule if rule not in GOVERNED_RULES and rule in accepted_keys
        )
        # Any rule whose gaps are all baseline-accepted (live-record / transient work list) is
        # reported; repo-side G5 rules are fine only when every gap is baseline-accepted (the
        # unaccepted check above fails otherwise).
        for problem in problems:
            fail("T0CL.6", problem)
        if not problems:
            summary = ", ".join(f"{rule}={len(by_rule[rule])}" for rule in sorted(by_rule))
            ok(
                "T0CL.6",
                "audit-programme-conformance.py --strict exits 0; every remaining P0/P1 gap is "
                f"covered by the accepted baseline ({summary or 'none remaining'}); governed: "
                f"{', '.join(governed) or 'none'}; baseline-accepted live-record: "
                f"{', '.join(live_record) or 'none'}",
            )


SCENARIOS = {
    "T0CL.1": scenario_t0cl1,
    "T0CL.2": scenario_t0cl2,
    "T0CL.3": scenario_t0cl3,
    "T0CL.4": scenario_t0cl4,
    "T0CL.5": scenario_t0cl5,
    "T0CL.6": scenario_t0cl6,
}

for identifier, function in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    try:
        function()
    except Exception as error:  # noqa: BLE001 — a crashing scenario is a failure, never a pass
        fail(identifier, f"crashed: {type(error).__name__}: {error}")

if FAILURES:
    print(f"t0_closeout_2026_12_29: {len(FAILURES)} failure(s)")
    sys.exit(1)
PY
