#!/usr/bin/env bash
# conveyor#4451 — the tranche-0 closeout acceptance harness (close plan R2, the nine-gate done
# standard). One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/t0_closeout_2026_12_29.sh T0CL.1
#   bash scripts/ci/tests/t0_closeout_2026_12_29.sh        # runs all six scenarios
#
# @verify=T0CL.1 no accepted tranche-0 node of the A3 plan contradicts the live status in the design-pack
#   snapshot: every accepted node has an accepted row of its project and kind in
#   `docs/design/data/msp.json`, matched by id or by a unique title. For the fixed list
#   PEER_MATCHED in `scripts/ci/plan_acceptance.py`, which can only shrink, every row of the kind
#   in the project is accepted instead. This compares statuses; it does not
#   prove the work. Accepted `work_package` nodes are all in tranche-0 projects,
#   and `python3 -I scripts/check-remediation-plan.py --check` exits 0.
# @verify=T0CL.2 every tranche-0 manifest declares a CI-evidence pin check (a command check over
#   `verify-project.py --ci-evidence-pin <KEY>`) or records the G7 governed gap. Each pin
#   `docs/evidence/rework/<KEY>/ci-evidence.json` is a `gate-evidence/v1` pin validated at the
#   merge SHA its pin records (commit == head_sha, exit 0, tests_passed covers every declared
#   filter, `verify-project.py --ci-evidence-pin` exits 0 at that SHA); there is no single global
#   merge SHA. A project whose manifest records the governed gap is unproven: it is reported by
#   name as a gap, not counted as a pass. A declared scenario that a pin's description does not
#   claim, or whose pin does not validate, is unproven too. Each gap prints a `GAP: T0CL.2` line;
#   a recorded gap does not fail the scenario, a missing or invalid pin does.
# @verify=T0CL.3 every tranche-0 manifest declares the G1 `project_baseline` check, at least one
#   G2 behavioural check (`scope_coverage` / `scenario_runs` / `live_probe`) and a `[project]
#   evidence_class`, so the evaluator's G1/G2 read a receipt or FAIL naming missing evidence and
#   are never UNKNOWN for a missing manifest check.
# @verify=T0CL.4 every tranche-0 scenario-run receipt `docs/evidence/rework/<KEY>/scenario-runs.json`
#   binds the pinned design-pack snapshot (`snapshot.git_sha` equals the `git_sha` of the pinned
#   bundle's manifest, whose sha256 in git equals the pin's `bundle_manifest_sha256` and whose
#   entries and files the installed snapshot carries unchanged) and the HEAD scenario
#   files (`verify-project.evaluate_scenario_runs`: schema, project, source_sha, scenario_files
#   sha256 digests at HEAD, every declared scenario id passed and none failed).
# @verify=T0CL.5 the claims ledger `docs/evidence/claims.json` carries a `project:<KEY>` row for
#   every tranche-0 project whose evidence receipt binds the pinned snapshot, no tranche-0 project
#   receipt carries a failing `closed-on-red` finding, and
#   `python3 -I scripts/verify-claims.py --check` exits 0. Each of those receipts is what the
#   verifier computes on the snapshot (`scripts/ci/acceptance_receipt.py`), and each command row
#   is run again and must give the recorded exit code. The rows of NOT_RERUN (live service) and the
#   rows that can start a Rust build are not run again; each prints a `NOT RERUN: T0CL.5` line with
#   the reason. A Rust tool that starts all the same is refused and fails the scenario.
# @verify=T0CL.6 the nine-gate evaluator's retained-snapshot G3 and G5 rules
#   (G3 `_accepted_wp_problems`, G5 `_conformance_gaps`, in
#   `scripts/ci/nine_gate_evaluator.py` — the replacement for the
#   programme conformance audit that #4533 archived) report no unaccepted P0/P1 gap for any tranche-0
#   project at the pinned snapshot: every gap they report is covered by the accepted
#   `docs/evidence/conformance-baseline.json` (same rule + subject, severity not worsened,
#   unexpired) and the baseline is bound to the pinned snapshot; an accepted-work-package gap
#   (`wbs_accepted_without_verified_dod`) is never baseline-accepted: it fails here even when the
#   baseline lists it. Each run first proves the baseline rule on negative controls.
#
# The design pack snapshot (`docs/design/data`) is a build output: the CI jobs that run this
# harness materialise it from the pin (`scripts/ci/fetch-design-pack.sh` then
# `scripts/ci/install-design-pack-pin.sh`). T0CL.4-T0CL.6 fail clearly when it is absent, and
# T0CL.1 fails for each accepted node when neither it nor the pinned bundle commit is available.
#
# T0CL.5 installs the pinned snapshot when none is installed: the verifier reads it in place.
#
# Offline: reads the committed plan, manifests, receipts, claims, pin and the installed snapshot;
# runs the real checkers. No database, no compile, and no network but one fetch: the scenario-attest
# job installs no pack, so with none installed the snapshot is read from the pinned bundle commit,
# which scripts/ci/resolve-design-pack-data.sh fetches and verifies. Each scenario prints one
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

import concurrent.futures
import datetime
import hashlib
import importlib.util
import json
import os
import pathlib
import re
import shlex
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

BEHAVIOURAL_CHECKS = ("scope_coverage", "scenario_runs", "live_probe")
SEVERITY_RANK = {"P0": 0, "P1": 1, "P2": 2}
EVALUATOR = ROOT / "scripts" / "ci" / "nine_gate_evaluator.py"
PLAN_ACCEPTANCE = ROOT / "scripts" / "ci" / "plan_acceptance.py"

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


# Bundle entries the installer (scripts/ci/install-design-pack-data.sh) deliberately does not install
# as the bundle carries them: the retired issue registry (conveyor#4369) is dropped, and the
# tracked actions.json stays the branch's own. Every other entry must be installed unchanged.
NOT_INSTALLED_FROM_BUNDLE = {"issues.json", "actions.json"}


def installed_bundle_problems(bundle: dict) -> list[str]:
    """Every way the installed docs/design tree differs from the verified bundle manifest."""
    try:
        installed = json.loads((SNAPSHOT / "manifest.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return [f"installed docs/design/data/manifest.json is unreadable: {error}"]
    problems = [
        f"installed manifest {field} {installed.get(field)!r} is not the pinned bundle's "
        f"{bundle.get(field)!r}"
        for field in sorted((set(bundle) | set(installed)) - {"files"})
        if installed.get(field) != bundle.get(field)
    ]
    listed = {str(entry.get("path")): entry for entry in installed.get("files") or []}
    expected = {str(entry.get("path")): entry for entry in bundle.get("files") or []}
    for path, entry in expected.items():
        if path in NOT_INSTALLED_FROM_BUNDLE:
            continue
        sha = entry.get("sha256")
        if (listed.get(path) or {}).get("sha256") != sha:
            problems.append(f"installed manifest entry {path} is not the pinned bundle's")
        try:
            actual = hashlib.sha256((SNAPSHOT / path).read_bytes()).hexdigest()
        except OSError:
            actual = "absent"
        if actual != sha:
            problems.append(f"installed file {path} sha256 {actual} is not the pinned bundle's {sha}")
    # Entries carried from the live pack are legitimate; an output page the bundle lacks is not.
    problems += [
        f"installed manifest names {path}, which the pinned bundle does not carry"
        for path in sorted(set(listed) - set(expected))
        if path.startswith("../docs/output-")
    ]
    if len(problems) > 5:
        problems = problems[:5] + [f"... and {len(problems) - 5} more installed-snapshot mismatches"]
    return problems


def pinned_snapshot_sha() -> tuple[str | None, list[str]]:
    """The design-pack data pin's `git_sha` (what `scenario_runs.py` writes as snapshot.git_sha).

    `bundle_manifest_sha256` is the hash of the bundle's own manifest, so it is verified against
    that manifest in git at the pinned commit. The installed manifest is a merge the installer
    writes (retired entries dropped, live-pack entries carried), so its hash is never the pin's;
    when a snapshot is installed, its header, entries and files are checked against the verified
    bundle manifest instead.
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
    show = subprocess.run(
        ["git", "show", f"{bundle}:docs/design/data/manifest.json"],
        cwd=str(ROOT), capture_output=True, timeout=60,
    )
    if show.returncode != 0:
        return None, problems + [
            f"the pinned bundle commit {bundle[:10]} is not in this checkout "
            "(run scripts/ci/fetch-design-pack.sh && scripts/ci/install-design-pack-pin.sh)"
        ]
    actual_sha = hashlib.sha256(show.stdout).hexdigest()
    if actual_sha != expected_manifest_sha:
        return None, problems + [
            f"bundle {bundle[:10]} manifest sha256 {actual_sha} is not the pin's "
            f"bundle_manifest_sha256 {expected_manifest_sha}"
        ]
    document = json.loads(show.stdout.decode("utf-8"))
    if (SNAPSHOT / "manifest.json").is_file():
        mismatches = installed_bundle_problems(document)
        if mismatches:
            return None, problems + mismatches
    sha = str(document.get("git_sha") or "").strip()
    if not sha:
        return None, problems + ["the pinned bundle manifest carries no git_sha"]
    return sha, problems


def use_pinned_bundle(target: pathlib.Path) -> str | None:
    """Read the snapshot from the pinned bundle commit, extracted under `target`, not from an install.

    `resolve-design-pack-data.sh` is what the installer uses: it fetches the pin's commit and
    refuses a manifest that is not the pin's. Its fallback to an older base tag is refused here.
    Returns why the bundle cannot be read, or None.
    """
    global SNAPSHOT
    try:
        pinned = json.loads(PIN.read_text(encoding="utf-8"))["bundle_commit"]
    except FileNotFoundError:
        return f"the snapshot pin {PIN.relative_to(ROOT)} is absent"
    except (OSError, ValueError, KeyError, TypeError) as error:
        return f"{PIN.relative_to(ROOT)} names no bundle_commit ({type(error).__name__}: {error})"
    resolved = run(["bash", "scripts/ci/resolve-design-pack-data.sh"])
    commit = resolved.stdout.strip()
    if resolved.returncode != 0:
        reason = resolved.stderr.strip()[-300:] or "it gave no reason"
        return f"the pinned bundle does not resolve (exit {resolved.returncode}): {reason}"
    if commit != pinned:
        return f"the pinned bundle commit is unreachable (resolved {commit[:10]} instead)"
    archive = target / "bundle.tar"
    paths = ["docs/design/data", "docs/design/docs"]
    for argv in (
        ["git", "archive", "--format=tar", "-o", str(archive), commit, "--", *paths],
        ["tar", "-xf", str(archive), "-C", str(target)],
    ):
        done = run(argv)
        if done.returncode != 0:
            return f"the pinned bundle {commit[:10]} is unreadable: {done.stderr.strip()[-300:]}"
    SNAPSHOT = target / "docs" / "design" / "data"
    return None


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
    spec = importlib.util.spec_from_file_location("plan_acceptance", PLAN_ACCEPTANCE)
    plan_acceptance = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(plan_acceptance)
    matched, unsupported = plan_acceptance.match_accepted(
        plan, plan_acceptance.load_snapshot(ROOT), tranche0
    )
    problems.extend(unsupported + plan_acceptance.wording_problems(plan, tranche0))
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
            "no accepted tranche-0 node contradicts the live snapshot status "
            f"({matched['id']} matched by id, {matched['title']} by title, {matched['peers']} by "
            "project peers only); accepted means matches live status, not proven",
        )


def claimed_scenarios(key: str, declared: list[str], description: str) -> set[str]:
    """The declared scenario ids a CI-evidence pin check's description claims its filters prove.

    A clause (`;`-separated) that says "not proven" claims nothing, and an id it names is never
    claimed. `the <KEY> behavioural scenarios ran green` claims every declared id. Otherwise only
    ids named in the text, alone or in an `X.1 to X.4` range, are claimed: a description that
    names no scenario proves none.
    """

    def named(text: str) -> set[str]:
        ids = {
            item for item in declared
            if re.search(rf"(?<![\w.-]){re.escape(item)}(?![\w-]|\.\d)", text)
        }
        for prefix, first, last in re.findall(r"([\w-]+)\.(\d+) to \1\.(\d+)", text):
            ids |= {f"{prefix}.{n}" for n in range(int(first), int(last) + 1)} & set(declared)
        return ids

    claimed: set[str] = set()
    denied: set[str] = set()
    for clause in description.split(";"):
        if "not proven" in clause:
            denied |= named(clause)
        elif f"the {key} behavioural scenarios ran green" in clause:
            claimed |= set(declared)
        else:
            claimed |= named(clause)
    return claimed - denied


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
    claimed: dict[str, set[str]] = {}
    declared: dict[str, list[str]] = {}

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
        declared[key] = [str(r.get("id")) for r in manifest.get("scenario") or []]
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
            claimed[key] = claimed_scenarios(key, declared[key], str(row.get("description") or ""))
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
                claimed.setdefault(key, set()).add(named_check or str(row.get("id") or ""))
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

    unproven = 0
    for key in keys:
        if any(problem.startswith(f"{key}: ") for problem in problems):
            missing, reason = declared[key], "its CI-evidence pin is absent or does not validate"
        elif key in gaps:
            missing, reason = declared[key], "recorded governed gap, no CI-evidence pin at all"
        else:
            missing = [item for item in declared[key] if item not in claimed.get(key, set())]
            reason = "the pin validates but does not claim them"
        if missing:
            unproven += len(missing)
            print(
                f"GAP: T0CL.2 {key} UNPROVEN in CI: {len(missing)} of {len(declared[key])} "
                f"scenarios ({', '.join(missing)}) — {reason}"
            )
    total = sum(len(ids) for ids in declared.values())
    print(f"GAP: T0CL.2 total: {unproven} of {total} declared tranche-0 scenarios UNPROVEN in CI")
    for problem in problems:
        fail("T0CL.2", problem)
    if not problems:
        ok(
            "T0CL.2",
            f"{len(pinned)} tranche-0 projects carry a valid gate-evidence/v1 CI-evidence pin "
            "whose merge SHA and filters verify-project --ci-evidence-pin accepts; recorded "
            f"governed gaps (no behavioural CI filter): {', '.join(gaps) or 'none'}; this is not "
            f"a pass for the {unproven} scenarios reported as GAP above",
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


def closed_on_red_problems(findings: dict[str, str]) -> list[str]:
    """One problem per project whose receipt fails `closed-on-red`. No project is excepted."""
    return [
        f"{key}: receipt carries a closed-on-red finding: {findings[key]}" for key in sorted(findings)
    ]


def closed_on_red_finding(receipt: object) -> tuple[str, str]:
    """(finding, unreadable reason) of one receipt; both empty when it records no finding.

    verify-project.py writes the `closed-on-red` row only when a closed project is red, so an absent
    row is normal, but a receipt without a readable list of checks proves nothing and is refused.
    """
    if not isinstance(receipt, dict):
        return "", "receipt is not a JSON object"
    checks = receipt.get("checks")
    if not isinstance(checks, list) or not checks or not all(isinstance(c, dict) for c in checks):
        return "", "receipt has no readable list of checks"
    failures = receipt.get("failures")
    if not isinstance(failures, list):
        return "", "receipt has no readable list of failures"
    for check in checks:
        if check.get("id") == "closed-on-red" and check.get("result") != "pass":
            return f"result {check.get('result')!r}: {check.get('detail')}", ""
    for failure in failures:
        if "closed-on-red" in str(failure):
            return f"failures[]: {failure}", ""
    return "", ""


def _closed_on_red_controls() -> list[str]:
    """The rule must refuse every closed-on-red project before it is trusted."""
    broken = []
    if closed_on_red_problems({}):
        broken.append("control: a problem was reported without a finding")
    every = {key: "red" for key in tranche_zero_keys()}
    reported = closed_on_red_problems(every)
    if not every or [key for key in every if not any(r.startswith(f"{key}: ") for r in reported)]:
        broken.append("control: a tranche-0 project closed on red was not reported")
    green = {"checks": [{"id": "x", "result": "pass"}], "failures": []}
    red_row = {"id": "closed-on-red", "result": "fail", "detail": "red"}
    if closed_on_red_finding(green) != ("", ""):
        broken.append("control: a receipt without the finding was not accepted")
    for name, bad in {
        "a list-shaped receipt": [],
        "no checks": {"failures": []},
        "empty checks": {**green, "checks": []},
        "dict checks": {**green, "checks": {"a": 1}},
        "no failures list": {"checks": green["checks"]},
    }.items():
        if not closed_on_red_finding(bad)[1]:
            broken.append(f"control: {name} was accepted as readable")
    for name, bad in {
        "a failing row": {**green, "checks": [red_row]},
        "a skipped row": {**green, "checks": [{**red_row, "result": "skip"}]},
        "a finding only in failures[]": {**green, "failures": ["closed-on-red (P0): red"]},
    }.items():
        if not closed_on_red_finding(bad)[0]:
            broken.append(f"control: {name} was not reported")
    return broken


def open_owner_problems(ledger: dict) -> list[str]:
    """Unproven claim rows whose owner is no open issue in the snapshot's registry."""
    spec = importlib.util.spec_from_file_location("verify_claims", ROOT / "scripts/verify-claims.py")
    verifier = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(verifier)
    programme = json.loads((SNAPSHOT / "programme.json").read_text(encoding="utf-8"))
    registry = {
        issue["number"]: issue
        for issue in (programme.get("issue_registry") or {}).get("issues") or []
        if isinstance(issue, dict) and "number" in issue
    }
    if not registry:
        return ["the snapshot's programme.json carries no issue_registry, so owners cannot be checked"]
    found = [
        f"{row.get('id')}: {problem}"
        for row in ledger.get("rows") or []
        if row.get("verdict") != "PROVEN"
        for problem in [verifier.owner_problem(registry, row.get("remediation_issue"))]
        if problem
    ]
    return found[:5] + ([f"... and {len(found) - 5} more owner problems"] if len(found) > 5 else [])


# The command rows T0CL.5 does not run again, each with the reason: their recorded exit code is
# taken on trust. Add a row only when its command cannot run offline.
READS_LIVE_RECORD = "it reads the live service"
READS_LIVE_SITE = "its proof harness reads the live site; the harness's other scenarios are in the scenario runs"
NOT_RERUN = {
    "DESIGN-PUBLISH-charter": READS_LIVE_RECORD,
    "P0-charter": READS_LIVE_RECORD,
    "PLATFORM-charter": READS_LIVE_RECORD,
    "S00-charter": READS_LIVE_RECORD,
    "S01-charter": READS_LIVE_RECORD,
    "SPEC-V2-charter": READS_LIVE_RECORD,
    "T0-charter": READS_LIVE_RECORD,
    "DESIGN-PUBLISH-scenario-proof": READS_LIVE_SITE,
    "P0-scenario-proof": READS_LIVE_SITE,
}
# Audit tests of tranche-0 projects that no proof harness calls whole: some of their tests judge
# the project's own receipt and status, so they run here.
UNCALLED_AUDITS = ("m0", "s00", "s01", "website_prospects")


RUST_TOOLS = ("cargo", "cargo-nextest", "rustc")
# In a shell line any mention counts; in Python only a command (a list or a call that starts with it).
SHELL_RUST_RE = re.compile(r"\b(?:cargo|nextest|rustc)\b")
PYTHON_RUST_RE = re.compile(r"""[\[(]\s*f?["'](?:\S*/)?(?:cargo|cargo-nextest|rustc)(?:["']|\s)""")


def starts_rust(command: str, verifier, root: pathlib.Path = ROOT) -> str:
    """Where a command can start a Rust tool: the command itself, or a script it uses."""
    if SHELL_RUST_RE.search(command):
        return "its command line"
    scripts = verifier._command_script_paths(command)
    for relative in [*scripts, *verifier._named_scripts(root, scripts)]:
        source = root / relative
        if not source.is_file():
            continue
        text = source.read_text(encoding="utf-8", errors="replace")
        if relative.endswith(".py"):
            if PYTHON_RUST_RE.search(text):
                return relative
        elif any(SHELL_RUST_RE.search(line) for line in text.splitlines() if not line.lstrip().startswith("#")):
            return relative
    return ""


def not_rerun_reason(check: dict, verifier) -> str:
    """Why T0CL.5 does not run this row again; empty when it does."""
    reason = NOT_RERUN.get(str(check.get("id")), "")
    if reason or not check.get("command"):
        return reason
    rust = starts_rust(str(check["command"]), verifier)
    return f"it can start a Rust build ({rust}), and Rust is built in CI only" if rust else ""


def refuse_rust_tools(folder: pathlib.Path) -> pathlib.Path:
    """Put Rust tools that only refuse first in PATH; returns the log of refused calls."""
    log = folder / "refused.log"
    for tool in RUST_TOOLS:
        stub = folder / tool
        stub.write_text(
            f'#!/bin/bash\necho "{tool} $*" >> "{log}"\necho "local Rust build refused" >&2\nexit 97\n',
            encoding="utf-8",
        )
        stub.chmod(0o755)
    os.environ["PATH"] = f"{folder}{os.pathsep}{os.environ.get('PATH', '')}"
    return log


def rerun_problems(key: str, receipt: dict, manifest: dict, execute, verifier) -> list[str]:
    """Command rows whose recorded exit code is not what the command gives now."""
    recorded = {str(row.get("id")): row for row in receipt.get("checks") or [] if isinstance(row, dict)}
    found = []
    for check in manifest.get("check") or []:
        identifier, command = str(check.get("id")), check.get("command")
        if not command or not_rerun_reason(check, verifier):
            continue
        if identifier not in recorded:
            found.append(f"{key}: the receipt has no row for the command check {identifier}")
            continue
        code, detail = execute(command, key)
        if recorded[identifier].get("exit") != code:
            found.append(
                f"{key}: {identifier} records exit {recorded[identifier].get('exit')!r}, the "
                f"command exits {code} now ({detail[-200:]})"
            )
    return found


def _rerun_controls(verifier) -> list[str]:
    """The rerun refuses a forged exit code and a missing row, and never runs a Rust tool."""
    manifest = {"check": [{"id": "C", "command": "x"}, {"id": "T0-charter", "command": "live"}]}
    broken = []
    for name, rows, code, refuse in (
        ("a true pass", [{"id": "C", "exit": 0}], 0, False),
        ("a true failure", [{"id": "C", "exit": 1}], 1, False),
        ("a forged pass", [{"id": "C", "exit": 0, "stdout": "ok"}], 1, True),
        ("a forged failure", [{"id": "C", "exit": 1}], 0, True),
        ("no row", [], 0, True),
    ):
        found = rerun_problems("K", {"checks": rows}, manifest, lambda *_a, _c=code: (_c, ""), verifier)
        if bool(found) != refuse:
            broken.append(f"control: {name} was {'accepted' if refuse else 'refused'}")
    # The fixtures only ask for a version: nothing is built even when this selection breaks.
    ran: list[str] = []
    rust = {"check": [{"id": "R", "command": "bash -c 'cargo --version'"}]}
    rerun_problems("K", {"checks": [{"id": "R", "exit": 0}]}, rust, lambda command, _key: ran.append(command) or (0, ""), verifier)
    if ran:
        broken.append("control: a command row that starts a Rust tool was run")
    with tempfile.TemporaryDirectory(prefix="t0cl5-rust-") as tmp:
        root = pathlib.Path(tmp)
        (root / "scripts").mkdir()
        (root / "scripts/outer.sh").write_text("bash scripts/inner.sh\n", encoding="utf-8")
        for name, text, command, expected in (
            ("inner.sh", "cargo --version\n", "bash scripts/outer.sh", True),
            ("inner.sh", "# cargo is not used here\ntrue\n", "bash scripts/outer.sh", False),
            ("tool.py", 'import subprocess\nsubprocess.run(["cargo", "--version"])\n', "python3 -I scripts/tool.py", True),
            ("tool.py", '"""No cargo."""\n', "python3 -I scripts/tool.py", False),
        ):
            (root / "scripts" / name).write_text(text, encoding="utf-8")
            if bool(starts_rust(command, verifier, root)) != expected:
                broken.append(f"control: {name} with {text.strip()!r} was read wrongly")
    return broken


def receipt_truth_problems(keys: list[str]) -> list[str]:
    """Each receipt against the verifier's own computation, and its offline commands run again."""
    sys.path.insert(0, str(ROOT / "scripts" / "ci"))
    import acceptance_receipt  # noqa: PLC0415

    acceptance_receipt.ensure_design_pack(ROOT)
    verifier = acceptance_receipt.load_verifier(ROOT)
    installed = ROOT / "docs" / "design" / "data"
    os.environ.pop("CONVEYOR_ALLOW_LOCAL_COMPILE", None)
    stubs = tempfile.TemporaryDirectory(prefix="t0cl5-no-rust-")
    refused = refuse_rust_tools(pathlib.Path(stubs.name))

    def execute(command: str, key: str) -> tuple[int, str]:
        _passed, detail, code, _stdout, _stderr = verifier.run_command(command, key, installed)
        return code, detail

    def judge(key: str) -> list[str]:
        path = REWORK / f"{key}.json"
        if not path.is_file():
            return []  # already reported
        receipt = json.loads(path.read_text(encoding="utf-8"))
        problems = [f"{key}: {problem}" for problem in acceptance_receipt.receipt_problems(key, receipt)]
        return problems + rerun_problems(key, receipt, load_manifest(key), execute, verifier)

    def audit(name: str) -> list[str]:
        done = run([sys.executable, "-I", f"scripts/ci/tests/test_audit_{name}.py"])
        failed = re.findall(r"^(?:FAIL|ERROR): (\w+)", done.stderr, re.M)
        return [f"test_audit_{name}.py exits {done.returncode}: {', '.join(failed)}"] if done.returncode else []

    checks = [check for key in keys for check in load_manifest(key).get("check") or []]
    declared = {str(check.get("id")) for check in checks}
    found = _rerun_controls(verifier)
    if found:
        return found  # nothing is run on a selection that is not proven
    found += [f"NOT_RERUN names {item}, which no tranche-0 manifest declares" for item in sorted(NOT_RERUN.keys() - declared)]
    for check in checks:
        reason = not_rerun_reason(check, verifier)
        if reason:
            print(f"NOT RERUN: T0CL.5 {check['id']}: {reason}", flush=True)
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
        for problems in [*pool.map(judge, keys), *pool.map(audit, UNCALLED_AUDITS)]:
            found += problems
    if refused.is_file():
        found.append(f"a rerun started a Rust tool, which was refused: {refused.read_text(encoding='utf-8').strip()}")
    return found


def scenario_t0cl5() -> None:
    snapshot_sha, pin_problems = pinned_snapshot_sha()
    for problem in pin_problems:
        fail("T0CL.5", problem)
    if not snapshot_sha:
        return
    problems: list[str] = _closed_on_red_controls()
    closed_on_red: dict[str, str] = {}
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
        finding, unreadable = closed_on_red_finding(receipt)
        if unreadable:
            problems.append(f"{key}: {unreadable}")
        if finding:
            closed_on_red[key] = finding
    problems.extend(closed_on_red_problems(closed_on_red))
    # verify-claims.py skips two rules, and still exits 0, when the repository has no pack: published
    # outputs without a row, and unproven rows without an open owner issue. It takes the index from a
    # file; the owner rule is applied here, with its own function and the snapshot's issue registry.
    outputs_index = SNAPSHOT.parent / "docs" / "outputs.js"
    if not outputs_index.is_file():
        problems.append("the snapshot carries no docs/outputs.js, so missing outputs cannot be checked")
    check = run([
        sys.executable, "-I", "scripts/verify-claims.py", "--check",
        "--outputs-file", str(outputs_index),
    ])
    if check.returncode != 0:
        problems.append(
            f"verify-claims.py --check exited {check.returncode}: "
            f"{(check.stderr or check.stdout).strip()[-300:]}"
        )
    if SNAPSHOT != ROOT / "docs" / "design" / "data":
        problems += open_owner_problems(ledger)
    problems += receipt_truth_problems(keys)
    for problem in problems:
        fail("T0CL.5", problem)
    if not problems:
        ok(
            "T0CL.5",
            f"claims.json carries project:<KEY> rows for all {len(keys)} tranche-0 projects at "
            f"snapshot {snapshot_sha[:10]}, no closed-on-red finding, verify-claims.py --check "
            "exits 0, every receipt is what the verifier computes and every command row gives its "
            "recorded exit code again, except the NOT RERUN rows named above",
        )


def _load_nine_gate():
    spec = importlib.util.spec_from_file_location("conveyor_nine_gate_evaluator", EVALUATOR)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load {EVALUATOR.relative_to(ROOT)}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# Rules no baseline entry can accept: an accepted work package needs its evidence and verified DoD.
NEVER_BASELINE_ACCEPTED = frozenset({"wbs_accepted_without_verified_dod"})


def baseline_refusal(
    rule: str,
    subject: str,
    severity: str,
    accepted: dict[tuple[str, str], dict],
    today: datetime.date,
) -> str | None:
    """Why the accepted conformance baseline does not cover a gap, or None when it does."""
    entry = accepted.get((rule, subject))
    if rule in NEVER_BASELINE_ACCEPTED:
        listed = " (the baseline lists it, which accepts nothing)" if entry is not None else ""
        return f"this rule is never baseline-accepted{listed}"
    if entry is None:
        return "no baseline entry"
    expires = str(entry.get("expires") or "").strip()
    try:
        expired = datetime.date.fromisoformat(expires) < today
    except ValueError:
        return f"baseline entry has no valid expiry ({expires!r})"
    if expired:
        return f"baseline entry expired on {expires}"
    if SEVERITY_RANK.get(severity, 2) < SEVERITY_RANK.get(str(entry.get("severity")), 2):
        return f"severity worsened beyond the accepted {entry.get('severity')} baseline entry"
    return None


def baseline_rule_problems() -> list[str]:
    """Controls for `baseline_refusal`: one covered gap is accepted, every other case refused."""
    today = datetime.date(2026, 12, 30)
    entry = {"severity": "P1", "expires": "2027-12-31"}
    ordinary = ("unpublished_declared_output", "K:out")
    accepted_wp = ("wbs_accepted_without_verified_dod", "K:wp")
    cases = (
        ("a gap with a valid entry", ordinary, "P1", entry, True),
        ("a gap with no entry", ordinary, "P1", None, False),
        ("a gap with an expired entry", ordinary, "P1", {**entry, "expires": "2026-12-29"}, False),
        ("a gap with an entry without expiry", ordinary, "P1", {"severity": "P1"}, False),
        ("a gap worse than its entry", ordinary, "P0", entry, False),
        ("an accepted-work-package gap with no entry", accepted_wp, "P1", None, False),
        ("an accepted-work-package gap with a valid entry", accepted_wp, "P1", entry, False),
    )
    return [
        f"negative control: {label} is {'refused' if covered else 'accepted'} by the baseline rule"
        for label, gap, severity, row, covered in cases
        if (baseline_refusal(*gap, severity, {gap: row} if row else {}, today) is None) != covered
    ]


def accepted_package_gaps(result) -> list[str]:
    """Every row of the G3 accepted-work-package rule.

    The evaluator answers one list, or `(failures, unknowns)` once #4543 is merged. A package
    whose proof cannot be decided is a gap too, so both lists count.
    """
    parts = result if isinstance(result, tuple) else (result,)
    if (isinstance(result, tuple) and len(parts) != 2) or not all(isinstance(part, list) for part in parts):
        raise TypeError(f"the evaluator answered neither one list nor two lists: {result!r}")
    return [row for part in parts for row in part]


def accepted_package_gap_problems() -> list[str]:
    """Controls for `accepted_package_gaps`: no failed or undecided package is lost."""
    cases = (
        ("one list", ["a", "b"], ["a", "b"]),
        ("an empty list", [], []),
        ("failures and unknowns", (["a"], ["b"]), ["a", "b"]),
        ("unknowns only", ([], ["b"]), ["b"]),
        ("two empty lists", ([], []), []),
    )
    broken = [
        f"control: {label} is read as {accepted_package_gaps(result)!r}, not {expected!r}"
        for label, result, expected in cases
        if accepted_package_gaps(result) != expected
    ]
    for unexpected in (None, "", {}, (), ("", ""), ([],), ([], None), ([], [], [])):
        try:
            accepted_package_gaps(unexpected)
        except TypeError:
            continue
        broken.append(f"control: the unexpected answer {unexpected!r} was accepted")
    return broken


def scenario_t0cl6() -> None:
    """Repo-side G3/G5 closeout (issue #4451 T0CL.6) in the post-Batch-B world.

    Batch B (#4533) archived the programme conformance audit script (and the conformance
    gate, register and ratchet scripts); the surviving checker is
    `scripts/ci/nine_gate_evaluator.py`, whose G3 (`_accepted_wp_problems`, rule
    `wbs_accepted_without_verified_dod`) and G5 (`_conformance_gaps`: closed-without-closure-
    review, undeclared closure outputs, unpublished declared outputs) compute their verdicts
    from the retained snapshot. This scenario calls those same rule functions over the pinned
    snapshot for every tranche-0 project and applies the accepted conformance baseline: every
    gap they report must be covered by a baseline entry (same rule + subject, severity not
    worsened, unexpired) and the baseline must bind the pinned snapshot. Any unaccepted gap
    fails here, and `wbs_accepted_without_verified_dod` fails even when the baseline lists it
    (`baseline_refusal`).
    """
    problems: list[str] = baseline_rule_problems() + accepted_package_gap_problems()
    if not (SNAPSHOT / "programme.json").is_file() or not (SNAPSHOT / "manifest.json").is_file():
        fail(
            "T0CL.6",
            "docs/design/data/programme.json or manifest.json is absent: the design pack "
            "snapshot is not installed (run scripts/ci/fetch-design-pack.sh && "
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
    try:
        pin_doc = json.loads(PIN.read_text(encoding="utf-8"))
        installed_manifest = json.loads(
            (SNAPSHOT / "manifest.json").read_text(encoding="utf-8")
        )
    except (OSError, json.JSONDecodeError) as error:
        fail("T0CL.6", f"cannot read the snapshot pin or installed manifest: {error}")
        return
    _bundle_sha, pin_problems = pinned_snapshot_sha()
    problems += pin_problems
    pinned_sha = str(installed_manifest.get("git_sha") or "").strip()
    pin_manifest_sha = str(pin_doc.get("bundle_manifest_sha256") or "").strip()
    baseline_snapshot = baseline_doc.get("snapshot") or {}
    if not pinned_sha:
        problems.append("the installed docs/design/data/manifest.json carries no git_sha")
    if str(baseline_snapshot.get("git_sha") or "") != pinned_sha:
        problems.append(
            f"the accepted baseline snapshot git_sha {baseline_snapshot.get('git_sha')!r} is "
            f"not the pinned snapshot {pinned_sha!r}"
        )
    if str(baseline_snapshot.get("manifest_sha256") or "") != pin_manifest_sha:
        problems.append(
            "the accepted baseline snapshot manifest_sha256 "
            f"{baseline_snapshot.get('manifest_sha256')!r} is not the pin's "
            f"bundle_manifest_sha256 {pin_manifest_sha!r}"
        )
    accepted: dict[tuple[str, str], dict] = {}
    for entry in baseline_doc.get("entries") or []:
        if isinstance(entry, dict):
            accepted[(str(entry.get("rule")), str(entry.get("subject")))] = entry
    today = datetime.datetime.now(datetime.timezone.utc).date()

    try:
        evaluator = _load_nine_gate()
    except Exception as error:  # noqa: BLE001 — an unloadable evaluator is a failure
        fail("T0CL.6", f"cannot load scripts/ci/nine_gate_evaluator.py: {error}")
        return
    programme = json.loads((SNAPSHOT / "programme.json").read_text(encoding="utf-8"))
    try:
        msp = json.loads((SNAPSHOT / "msp.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        msp = {}
    try:
        work_doc = json.loads((SNAPSHOT / "work.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        work_doc = None
    standard_doc = json.loads((ROOT / "governance" / "conformance.json").read_text(encoding="utf-8"))
    published_pairs, outputs_problem = evaluator._load_outputs(SNAPSHOT.parent / "docs")
    if outputs_problem:
        fail("T0CL.6", f"published outputs index unreadable: {outputs_problem}")
        return
    _active, sequencing_reason, sequencing_table = evaluator._load_sequencing(
        SNAPSHOT, programme, msp
    )
    by_key = {
        str(row.get("key")): row
        for row in programme.get("projects") or []
        if isinstance(row, dict) and row.get("key")
    }
    present: list[str] = []
    absent: list[str] = []
    by_rule: dict[str, int] = {}
    unaccepted: list[str] = []

    def judge(rule: str, subject: str, severity: str, detail: str) -> None:
        by_rule[rule] = by_rule.get(rule, 0) + 1
        refusal = baseline_refusal(rule, subject, severity, accepted, today)
        if refusal is not None:
            unaccepted.append(f"{severity} {rule} {subject} — {refusal}: {detail[:160]}")

    for key in tranche_zero_keys():
        project = by_key.get(key)
        if project is None:
            absent.append(key)
            continue
        present.append(key)
        for gap in evaluator._conformance_gaps(project, programme, standard_doc, published_pairs):
            head, _, detail = str(gap).partition(": ")
            parts = head.split(" ", 2)
            if len(parts) == 3 and parts[0] in SEVERITY_RANK:
                severity, rule, subject = parts
            else:
                severity, rule, subject = "P1", "unknown", head
            if severity not in ("P0", "P1"):
                continue
            judge(rule, subject, severity, detail)
        if sequencing_table is None:
            problems.append(
                "the sequencing table is unreadable, so the G3 accepted-work-package rule "
                f"cannot be computed: {sequencing_reason}"
            )
        else:
            for problem in accepted_package_gaps(
                evaluator._accepted_wp_problems(
                    sequencing_table, msp, programme, work_doc, ROOT, key
                )
            ):
                rule, _, rest = str(problem).partition(" ")
                subject, _, detail = rest.partition(": ")
                judge(rule, subject, "P1", detail)

    # Every gap is named: a cut list read as the whole list hid 16 of 28 on 2026-12-30.
    for gap in unaccepted:
        problems.append(f"unaccepted P0/P1 conformance gap: {gap}")
    for problem in problems:
        fail("T0CL.6", problem)
    if not problems:
        summary = ", ".join(f"{rule}={count}" for rule, count in sorted(by_rule.items()))
        ok(
            "T0CL.6",
            f"the nine-gate evaluator's retained-snapshot G3/G5 rules report no unaccepted "
            f"P0/P1 conformance gap for {len(present)} tranche-0 projects at snapshot "
            f"{pinned_sha[:10]} ({summary or 'none reported'}); every reported gap is covered "
            "by the accepted conformance-baseline.json bound to the pinned snapshot"
            + (f"; absent from the pinned snapshot: {', '.join(absent)}" if absent else ""),
        )


SCENARIOS = {
    "T0CL.1": scenario_t0cl1,
    "T0CL.2": scenario_t0cl2,
    "T0CL.3": scenario_t0cl3,
    "T0CL.4": scenario_t0cl4,
    "T0CL.5": scenario_t0cl5,
    "T0CL.6": scenario_t0cl6,
}

# T0CL.1 needs the bundle commit in git at most, and judges its absence itself.
READS_SNAPSHOT = {"T0CL.4", "T0CL.5", "T0CL.6"}
bundle_dir = tempfile.TemporaryDirectory(prefix="t0cl-bundle-")
bundle_problem = None
if (not ONLY or ONLY in READS_SNAPSHOT | {"T0CL.1"}) and not (SNAPSHOT / "manifest.json").is_file():
    bundle_problem = use_pinned_bundle(pathlib.Path(bundle_dir.name))
    if bundle_problem:
        print(f"note: no design pack snapshot is installed and {bundle_problem}")

for identifier, function in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    if bundle_problem and identifier in READS_SNAPSHOT:
        fail(identifier, f"no design pack snapshot is installed and {bundle_problem}")
        continue
    try:
        function()
    except Exception as error:  # noqa: BLE001 — a crashing scenario is a failure, never a pass
        fail(identifier, f"crashed: {type(error).__name__}: {error}")

if FAILURES:
    print(f"t0_closeout_2026_12_29: {len(FAILURES)} failure(s)")
    sys.exit(1)
PY
