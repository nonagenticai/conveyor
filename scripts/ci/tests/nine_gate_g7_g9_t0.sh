#!/usr/bin/env bash
# conveyor#4404 — the seven tranche-0 projects' honest G7/G9 repo-side evidence (close plan R2).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/nine_gate_g7_g9_t0.sh NGG79.1
#   bash scripts/ci/tests/nine_gate_g7_g9_t0.sh        # runs all four scenarios
#
# @verify=NGG79.1 each of ARCH-BIZ, ARCH-DATA, ARCH-MODEL, ARCH-PRELIM, ARCH-PRINCIPLES, P0 and
#   T0 declares a `--ci-evidence-pin <KEY>` command check over its behavioural filters at the
#   main merge SHA ccadabac0b9fcf760b311d175358786bdd0d6c0a, records a
#   gate-evidence/v1 pin whose head is that merge SHA and whose tests_passed names every filter,
#   and `verify-project.py --ci-evidence-pin` exits 0 at that SHA and 1 at another SHA.
# @verify=NGG79.2 with every CI pin green at `--merge-sha ccadabac0b9fcf760b311d175358786bdd0d6c0a`
#   the nine-gate evaluator reads G7 PASS for the seven projects only when the published live
#   proof contains that SHA (walk_live.py proof, owner rule 2026-12-28); it reads FAIL, with the
#   reason, when the live version does not contain it or no proof is published, and FAIL from the
#   pin itself at another merge SHA.
# @verify=NGG79.3 the evaluator reads the per-project `benefit_measurement` receipt row (a
#   measured transition PASS, a post value re-claiming the baseline without the D9
#   maintained-benefit declaration FAIL, a fresh maintained reading with the declaration PASS)
#   and reads UNKNOWN when the manifest declares only `benefit_baseline` (the
#   nine_gate_evaluator.sh NINEGATE.7 fixture).
# @verify=NGG79.4 the tranche-0 manifests (ARCH-*, P0, T0) declare the per-project
#   `<KEY>-benefit-measurement` check (check = "benefit_measurement", severity P1) and P0/T0
#   keep their own benefit_baseline check: with a bound benefit profile and a recorded transition
#   the evaluator reads G9 PASS via benefit_measurement; with the check declared and no bound
#   profile G9 is FAIL naming the missing profile (never UNKNOWN); a manifest declaring only
#   benefit_baseline reads G9 UNKNOWN although that check passes (owner ruling D1).
#
# Offline: temp fixture snapshots and manifests only; `gh` is a stub that serves the published
# live proof, so the verdict never depends on the live service. No network, database or compile.
# Each scenario prints one `ok: <id>` / `FAIL: <id>` line and exits non-zero on failure;
# unknown scenario exits 2.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

scenario="${1:-}"
case "$scenario" in
  ""|NGG79.1|NGG79.2|NGG79.3|NGG79.4) ;;
  *) echo "nine_gate_g7_g9_t0: unknown scenario $scenario" >&2; exit 2 ;;
esac

python3 -I - "$scenario" <<'PY'
from __future__ import annotations

import json
import os
import pathlib
import shlex
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
EVAL = ROOT / "scripts" / "ci" / "nine_gate_evaluator.py"
VERIFY = ROOT / "scripts" / "verify-project.py"
KEYS = ["ARCH-BIZ", "ARCH-DATA", "ARCH-MODEL", "ARCH-PRELIM", "ARCH-PRINCIPLES", "P0", "T0"]
ARCH_KEYS = ["ARCH-BIZ", "ARCH-DATA", "ARCH-MODEL", "ARCH-PRELIM", "ARCH-PRINCIPLES"]
MERGE_SHA = "ccadabac0b9fcf760b311d175358786bdd0d6c0a"
SNAPSHOT_SHA = "a" * 40
CHECK_SUFFIX = "-ci-evidence-pin"
FAILURES: list[str] = []


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    FAILURES.append(message)


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def load_manifest(key: str) -> dict:
    path = ROOT / "acceptance" / "programme" / f"{key}.toml"
    return tomllib.loads(path.read_text(encoding="utf-8"))


def check_rows(manifest: dict) -> dict[str, dict]:
    return {str(row.get("id")): row for row in manifest.get("check") or [] if isinstance(row, dict)}


def pin_path(key: str) -> pathlib.Path:
    return ROOT / "docs" / "evidence" / "rework" / key / "ci-evidence.json"


def pin_check_command(key: str, manifest: dict) -> tuple[str, list[str], str]:
    check_id = key + CHECK_SUFFIX
    project = manifest.get("project") or {}
    if check_id not in (project.get("gate_checks") or []):
        fail(f"NGG79.1 {key} gate_checks carries no {check_id}")
    row = check_rows(manifest).get(check_id)
    if row is None:
        fail(f"NGG79.1 {key} manifest declares no {check_id} check row")
        return "", [], ""
    if row.get("kind") != "command":
        fail(f"NGG79.1 {key} {check_id} kind is {row.get('kind')!r}, expected command")
    command = str(row.get("command") or "")
    try:
        tokens = shlex.split(command)
    except ValueError:
        tokens = command.split()
    filters: list[str] = []
    named_key = ""
    named_sha = ""
    named_check = ""
    for index, token in enumerate(tokens):
        if token == "--ci-evidence-pin" and index + 1 < len(tokens):
            named_key = tokens[index + 1]
        elif token == "--filter" and index + 1 < len(tokens):
            filters.append(tokens[index + 1])
        elif token == "--check-id" and index + 1 < len(tokens):
            named_check = tokens[index + 1]
        elif token == "--merge-sha" and index + 1 < len(tokens):
            named_sha = tokens[index + 1]
    if named_key != key:
        fail(f"NGG79.1 {key} {check_id} names --ci-evidence-pin {named_key!r}, expected {key!r}")
    if named_check != check_id:
        fail(f"NGG79.1 {key} {check_id} names --check-id {named_check!r}")
    if named_sha != MERGE_SHA:
        fail(f"NGG79.1 {key} {check_id} names --merge-sha {named_sha!r}, expected {MERGE_SHA}")
    if not filters:
        fail(f"NGG79.1 {key} {check_id} declares no --filter over a behavioural test")
    return command, filters, check_id


def scenario_1() -> None:
    for key in KEYS:
        manifest = load_manifest(key)
        _command, filters, check_id = pin_check_command(key, manifest)
        if FAILURES:
            return
        path = pin_path(key)
        if not path.is_file():
            fail(f"NGG79.1 {key} records no CI evidence pin at {path.relative_to(ROOT)}")
            continue
        pin = json.loads(path.read_text(encoding="utf-8"))
        if pin.get("schema") != "gate-evidence/v1":
            fail(f"NGG79.1 {key} pin schema is {pin.get('schema')!r}")
        if pin.get("project") != key:
            fail(f"NGG79.1 {key} pin names project {pin.get('project')!r}")
        if pin.get("check_id") != check_id:
            fail(f"NGG79.1 {key} pin names check {pin.get('check_id')!r}, expected {check_id!r}")
        if pin.get("commit") != MERGE_SHA or pin.get("head_sha") != MERGE_SHA:
            fail(f"NGG79.1 {key} pin head {pin.get('commit')!r}/{pin.get('head_sha')!r} is not the merge SHA {MERGE_SHA}")
        if pin.get("exit") != 0:
            fail(f"NGG79.1 {key} pin exit is {pin.get('exit')!r}")
        if pin.get("filters") != filters:
            fail(f"NGG79.1 {key} pin filters {pin.get('filters')!r} are not the manifest's {filters!r}")
        if pin.get("tests_passed") != filters:
            fail(f"NGG79.1 {key} pin tests_passed {pin.get('tests_passed')!r} are not the manifest's {filters!r}")
        if not str(pin.get("run_id") or "").strip():
            fail(f"NGG79.1 {key} pin records no run_id")
        test_files = pin.get("test_files") if isinstance(pin.get("test_files"), dict) else {}
        for filter_spec in filters:
            target = filter_spec.split("::", 1)[0]
            if target not in test_files:
                fail(f"NGG79.1 {key} pin records no test_files digest for {target!r}")
        if not isinstance(pin.get("source_files"), dict) or not pin.get("source_files"):
            fail(f"NGG79.1 {key} pin records no source_files digests")

        argv = [sys.executable, "-I", str(VERIFY), "--ci-evidence-pin", key,
                "--check-id", check_id, "--merge-sha", MERGE_SHA, "--tree-root", str(ROOT)]
        for filter_spec in filters:
            argv += ["--filter", filter_spec]
        proc = subprocess.run(argv, cwd=str(ROOT), capture_output=True, text=True)
        if proc.returncode != 0:
            fail(f"NGG79.1 {key} verify-project --ci-evidence-pin exited {proc.returncode}: "
                 f"{(proc.stderr or proc.stdout).strip()[:300]}")
        wrong = [sys.executable, "-I", str(VERIFY), "--ci-evidence-pin", key,
                 "--check-id", check_id, "--merge-sha", "0" * 40, "--tree-root", str(ROOT)]
        for filter_spec in filters:
            wrong += ["--filter", filter_spec]
        wrong_proc = subprocess.run(wrong, cwd=str(ROOT), capture_output=True, text=True)
        if wrong_proc.returncode == 0:
            fail(f"NGG79.1 {key} the pin was accepted at a merge SHA other than {MERGE_SHA}")
    if FAILURES:
        return
    ok("NGG79.1",
       "the seven manifests declare their --ci-evidence-pin check at the main merge SHA "
       f"{MERGE_SHA[:12]}, their recorded gate-evidence/v1 pins bind that head and every filter, "
       "verify-project --ci-evidence-pin exits 0 at the merge SHA and 1 at another SHA")


def write_json(path: pathlib.Path, document) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")


def build_fixture(base: pathlib.Path, keys: list[str]) -> dict:
    data = base / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    projects = [
        {"key": key, "id": f"project-{index}", "name": f"{key} fixture",
         "programme_id": "prog-1", "status": "active", "meta": {"tranche": 0}}
        for index, key in enumerate(keys, start=1)
    ]
    write_json(data / "programme.json",
               {"programme": [{"id": "prog-1", "name": "Nine-gate fixture programme"}],
                "projects": projects})
    msp = {
        "schema": "design-snapshot/v1",
        "benefit_profiles": [],
        "benefit_transitions": [],
        "project_baselines": [],
        "tranches": [{"id": "tranche-0", "number": 0, "name": "Tranche 0",
                      "programme_id": "prog-1", "state": "planned"}],
        "wbs_nodes": [],
        "tranche_reviews": [],
        "tranche_reconciliation": [],
    }
    write_json(data / "msp.json", msp)
    write_json(data / "architecture.json", {
        "contracts": [], "compliance_reviews": [], "waivers": [], "artifacts": [],
        "links": [], "board": [], "board_decisions": [], "board_problems": [],
        "iterations": [], "maturity": [], "maturity_plan": [],
        "nonfunctional_requirements": [], "phase_nodes": [], "phase_progress": [],
        "principles_catalogs_missing_board_decision": [], "profiles": [],
        "skills": [], "standard": [],
    })
    write_json(data / "work.json", {
        "approvals": [], "approval_decisions": [], "boards": [], "lists": [],
        "cards": [], "runs": [], "card_types": [],
    })
    write_json(data / "artefacts.json", {"documents": [], "governed_assets": []})
    write_json(data / "config.json", {"capabilities": []})
    write_json(data / "measure.json", {"inference": {"by_project": []}})
    write_json(data / "organisation.json", {"bindings": [], "departments": [], "jobs": []})
    write_json(data / "manifest.json", {"git_sha": SNAPSHOT_SHA,
                                        "generated_at": "2026-12-29T00:00:00Z"})
    design_docs = base / "docs" / "design" / "docs"
    design_docs.mkdir(parents=True, exist_ok=True)
    (design_docs / "outputs.js").write_text(
        'window.CONVEYOR_OUTPUTS = {"schema": "v1", "outputs": []};\n', encoding="utf-8")
    write_json(base / "claims.json", {"version": 1, "schema": "claims/v1", "rows": []})
    write_json(base / "closure-seed.json", {"reviews": []})
    write_json(base / "no-accepted-baseline.json", {"accepted": False})
    manifests = base / "acceptance" / "programme"
    manifests.mkdir(parents=True, exist_ok=True)
    evidence = base / "docs" / "evidence" / "rework"
    evidence.mkdir(parents=True, exist_ok=True)
    return {"base": base, "data": data, "manifests": manifests, "evidence": evidence,
            "out": base / "out"}


def write_fixture_manifest(fixture: dict, key: str, check_rows_text: str, gate_checks: list[str]) -> None:
    gates = ", ".join(json.dumps(item) for item in gate_checks)
    text = (
        "[project]\n"
        f"key = {json.dumps(key)}\n"
        f"name = {json.dumps(key + ' fixture')}\n"
        'gate = "fixture gate"\n'
        'evidence_class = "behavioural"\n'
        f"gate_checks = [{gates}]\n"
        + check_rows_text
    )
    (fixture["manifests"] / f"{key}.toml").write_text(text, encoding="utf-8")


def live_record() -> dict:
    """What walk-live.yml publishes after a complete live pass on MERGE_SHA."""
    key = "apps/walk/features/x.feature::/x opens"
    row = {"status": "verified", "grounded_scenario": key, "run_id": "job-1", "result": "passed"}
    summary: dict[str, int] = {}
    for kind in ("routes", "actions"):
        summary.update({f"{kind}_total": 1, f"{kind}_verified": 1, f"{kind}_verified_or_excluded": 1})
        summary.update({f"{kind}_{name}": 0 for name in ("absent", "ungrounded", "registered", "excluded")})
    return {
        "schema": 1, "baseline": {"git_sha": MERGE_SHA}, "summary": summary,
        "routes": [{"pattern": "/x", "walk": "/x", **row}], "actions": [{"name": "x.read", **row}],
        "evidence": {
            "mode": "job", "complete": True, "baseline_sha": MERGE_SHA,
            "target": {"deployed_sha": MERGE_SHA, "deployed_sha_after": MERGE_SHA, "run_id": 4100},
            "counts": {"scenarios_total": 1, "scenarios_passed": 1, "scenarios_failed": 0,
                       "scenarios_unavailable": 0, "scenarios_without_run": 0},
            "run_ids": {key: "job-1"},
        },
    }


def stub_gh(base: pathlib.Path, record: dict | None, compare: str = "identical") -> str:
    """A PATH whose `gh` answers the reads of walk_live.py proof (the nine_gate_evaluator.sh
    NINEGATE.6 stub); without a record it fails like an unpublished one."""
    tools = base / "bin"
    tools.mkdir(exist_ok=True)
    write_json(base / "live-record.json", record)
    write_json(base / "live-run.json", {"path": ".github/workflows/walk-live.yml", "head_branch": "main",
                                        "event": "push", "conclusion": "success"})
    write_json(base / "live-corpus.json", {"data": {"repository": {"object": {"entries": [
        {"name": "x.feature", "object": {"text": "Feature: x\n  Scenario: /x opens\n    Given x\n"}}]}}}})
    script = tools / "gh"
    script.write_text(
        "#!/bin/sh\n"
        + ("echo 'HTTP 404' >&2; exit 1\n" if record is None else
           f'case "$*" in\n  *"/compare/"*) echo {compare} ;;\n'
           f"  *\"/actions/runs/4100/jobs\"*) echo walk-corpus; echo 'publish {MERGE_SHA}' ;;\n"
           f"  *\"/actions/runs/4100\"*) cat '{base / 'live-run.json'}' ;;\n"
           f"  *\"graphql\"*) cat '{base / 'live-corpus.json'}' ;;\n"
           f"  *\"/contents/\"*) cat '{base / 'live-record.json'}' ;;\n  *) exit 9 ;;\nesac\n"),
        encoding="utf-8",
    )
    script.chmod(0o755)
    return f"{tools}{os.pathsep}{os.environ['PATH']}"


def run_evaluator(fixture: dict, keys: list[str], merge_sha: str | None,
                  path: str | None = None) -> dict | None:
    argv = [
        sys.executable, "-I", str(EVAL),
        "--snapshot", str(fixture["data"]),
        "--evidence-dir", str(fixture["evidence"]),
        "--receipts-dir", str(fixture["out"] / "receipts"),
        "--manifest-dir", str(fixture["manifests"]),
        "--claims-ledger", str(fixture["base"] / "claims.json"),
        "--baseline", str(fixture["base"] / "no-accepted-baseline.json"),
        "--standard", str(ROOT / "governance" / "conformance.json"),
        "--seed-dir", str(ROOT / "seed"),
        "--repo-root", str(ROOT),
        "--tree-root", str(ROOT),
        "--closure-seed", str(fixture["base"] / "closure-seed.json"),
        "--closure-outputs", str(fixture["base"] / "docs" / "design" / "docs"),
        "--closure-registry", "",
        "--closure-owners", "",
        "--out", str(fixture["out"]),
        "--json",
    ]
    for key in keys:
        argv += ["--project", key]
    if merge_sha:
        argv += ["--merge-sha", merge_sha]
    env = {**os.environ, "PATH": path} if path else None
    proc = subprocess.run(argv, cwd=str(ROOT), capture_output=True, text=True, timeout=600, env=env)
    if proc.returncode != 0:
        fail(f"the evaluator exited {proc.returncode}: {proc.stderr[:300]}")
        return None
    try:
        return json.loads(proc.stdout)
    except json.JSONDecodeError:
        fail(f"the evaluator printed no JSON: {proc.stdout[:200]} {proc.stderr[:200]}")
        return None


def gate(doc: dict, key: str, gate_id: str) -> dict:
    return (((doc.get("projects") or {}).get(key) or {}).get("gates") or {}).get(gate_id) or {}


def scenario_2() -> None:
    with tempfile.TemporaryDirectory(prefix="ngg79-2-") as tmp:
        fixture = build_fixture(pathlib.Path(tmp), KEYS)
        for key in KEYS:
            manifest = load_manifest(key)
            _command, _filters, check_id = pin_check_command(key, manifest)
            if FAILURES:
                return
            row = check_rows(manifest)[check_id]
            check_text = (
                "\n[[check]]\n"
                f"id = {json.dumps(check_id)}\n"
                'kind = "command"\n'
                'severity = "P0"\n'
                f"command = {json.dumps(str(row.get('command') or ''))}\n"
            )
            write_fixture_manifest(fixture, key, check_text, [check_id])
        proven = stub_gh(fixture["base"], live_record())
        doc = run_evaluator(fixture, KEYS, MERGE_SHA, proven)
        if doc is None:
            return
        for key in KEYS:
            row = gate(doc, key, "G7")
            if row.get("verdict") != "PASS":
                fail(f"NGG79.2 {key} G7 is {row.get('verdict')}, expected PASS at the live-proven merge SHA {MERGE_SHA[:12]}: {row.get('detail')}")
            elif MERGE_SHA not in str(row.get("detail") or ""):
                fail(f"NGG79.2 {key} G7 detail does not name the merge SHA: {row.get('detail')!r}")
        # Another merge SHA is refused by the pin, before the live proof is read.
        wrong = run_evaluator(fixture, KEYS, "0" * 40, proven)
        if wrong is None:
            return
        for key in KEYS:
            row = gate(wrong, key, "G7")
            if row.get("verdict") != "FAIL" or row.get("checker") != "verify-project.py --ci-evidence-pin":
                fail(f"NGG79.2 {key} G7 is {row.get('verdict')} from {row.get('checker')!r} at a wrong merge SHA, expected FAIL from the pin")
        # Green pins alone never pass: the merge SHA must be proven live.
        for label, record, compare, needle in (
            ("a merge after the last green live version", live_record(), "diverged", "does not contain"),
            ("an unpublished proof", None, "identical", "could not be read"),
        ):
            unproven = run_evaluator(fixture, KEYS, MERGE_SHA, stub_gh(fixture["base"], record, compare))
            if unproven is None:
                return
            for key in KEYS:
                row = gate(unproven, key, "G7")
                detail = str(row.get("detail") or "")
                if row.get("verdict") != "FAIL" or row.get("checker") != "walk_live.py proof":
                    fail(f"NGG79.2 {key} {label}: G7 is {row.get('verdict')} from {row.get('checker')!r}: {detail!r}")
                elif "NOT PROVEN LIVE" not in detail or needle not in detail:
                    fail(f"NGG79.2 {key} {label}: the G7 detail does not say why: {detail!r}")
    if FAILURES:
        return
    ok("NGG79.2",
       "with green CI pins the nine-gate evaluator reads G7 PASS for the seven projects at "
       f"--merge-sha {MERGE_SHA[:12]} only when that SHA is proven live, and FAIL when it is not "
       "or at another merge SHA")


def scenario_3() -> None:
    proc = subprocess.run(
        ["bash", "scripts/ci/tests/nine_gate_evaluator.sh", "NINEGATE.7"],
        cwd=str(ROOT), capture_output=True, text=True, timeout=600,
    )
    if proc.returncode != 0 or "ok: NINEGATE.7" not in proc.stdout:
        fail(f"NGG79.3 the evaluator G9 fixture failed (exit {proc.returncode}): "
             f"{(proc.stdout + proc.stderr).strip()[-400:]}")
        return
    ok("NGG79.3",
       "the evaluator reads the per-project benefit_measurement row (measured transition PASS, "
       "re-claimed baseline FAIL) and reads UNKNOWN on a benefit_baseline-only manifest")


def benefit_check_text(manifest: dict) -> tuple[str, list[str]]:
    rows = []
    ids: list[str] = []
    for row in manifest.get("check") or []:
        if not isinstance(row, dict):
            continue
        if row.get("check") in ("benefit_baseline", "benefit_measurement"):
            identifier = str(row.get("id"))
            ids.append(identifier)
            rows.append(
                "\n[[check]]\n"
                f"id = {json.dumps(identifier)}\n"
                f"check = {json.dumps(str(row.get('check')))}\n"
                f"severity = {json.dumps(str(row.get('severity') or 'P0'))}\n"
            )
    return "".join(rows), ids


def scenario_4() -> None:
    # D1 owner ruling (2026-12-29): the tranche 0-2 manifests declare the per-project
    # benefit_measurement check; P0 and T0 also keep their programme-wide benefit_baseline check,
    # which does not decide G9.
    for key in KEYS:
        manifest = load_manifest(key)
        checks = check_rows(manifest)
        check_id = f"{key}-benefit-measurement"
        row = checks.get(check_id)
        if row is None or row.get("check") != "benefit_measurement":
            fail(f"NGG79.4 {key} declares no {check_id} benefit_measurement check row")
        elif str(row.get("severity") or "") != "P1":
            fail(f"NGG79.4 {key} {check_id} severity is {row.get('severity')!r}, expected P1")
        if check_id not in ((manifest.get("project") or {}).get("gate_checks") or []):
            fail(f"NGG79.4 {key} gate_checks carries no {check_id}")
    for key in ("P0", "T0"):
        manifest = load_manifest(key)
        rows = check_rows(manifest)
        if not any(r.get("check") == "benefit_baseline" for r in rows.values()):
            fail(f"NGG79.4 {key} lost its benefit_baseline check")
        if f"{key}-benefit-baseline" not in ((manifest.get("project") or {}).get("gate_checks") or []):
            fail(f"NGG79.4 {key} gate_checks lost {key}-benefit-baseline")

    # A bound profile with a recorded transition reads G9 PASS via benefit_measurement; every
    # key with the check declared and no bound profile reads G9 FAIL naming the missing profile,
    # never UNKNOWN.
    with tempfile.TemporaryDirectory(prefix="ngg79-4-") as tmp:
        fixture = build_fixture(pathlib.Path(tmp), KEYS)
        msp_path = fixture["data"] / "msp.json"
        msp_doc = json.loads(msp_path.read_text(encoding="utf-8"))
        msp_doc["benefit_profiles"] = [{
            "id": "bp-fixture",
            "project_id": "project-6",
            "baseline": {
                "value": 28.0, "unit": "open findings",
                "measured_at": "2026-11-22T20:00:00+00:00",
                "method": "fixture measurement", "evidence": "fixture evidence",
            },
        }]
        msp_doc["benefit_transitions"] = [{
            "benefit_id": "bp-fixture",
            "baseline_measured_at": "2026-11-22T20:00:00+00:00",
            "enacted_at": "2026-12-04T06:00:00+00:00",
            "post_measured_at": "2026-12-04T06:50:00+00:00",
            "post_value": 1.0,
            "evidence": ["fixture evidence"],
        }]
        write_json(msp_path, msp_doc)
        for key in KEYS:
            text, ids = benefit_check_text(load_manifest(key))
            write_fixture_manifest(fixture, key, text, ids)
        doc = run_evaluator(fixture, KEYS, None)
        if doc is None:
            return
        row = gate(doc, "P0", "G9")
        if row.get("verdict") != "PASS":
            fail(f"NGG79.4 P0 G9 is {row.get('verdict')}, expected PASS on the recorded transition: {row.get('detail')}")
        elif "benefit_measurement" not in str(row.get("checker") or ""):
            fail(f"NGG79.4 P0 G9 checker is {row.get('checker')!r}, expected benefit_measurement")
        elif "measured through a recorded transition" not in str(row.get("detail") or ""):
            fail(f"NGG79.4 P0 G9 detail does not name the recorded transition: {row.get('detail')!r}")
        for key in ARCH_KEYS + ["T0"]:
            row = gate(doc, key, "G9")
            if row.get("verdict") != "FAIL":
                fail(f"NGG79.4 {key} G9 is {row.get('verdict')}, expected FAIL naming the missing benefit profile: {row.get('detail')}")
            elif "no benefit profile bound to it" not in str(row.get("detail") or ""):
                fail(f"NGG79.4 {key} G9 detail does not name the missing profile: {row.get('detail')!r}")

    # Where the per-project row is absent, a passing benefit_baseline check leaves G9 UNKNOWN.
    with tempfile.TemporaryDirectory(prefix="ngg79-4-baseline-only-") as tmp:
        fixture = build_fixture(pathlib.Path(tmp), ["P0", "T0"])
        msp_path = fixture["data"] / "msp.json"
        msp_doc = json.loads(msp_path.read_text(encoding="utf-8"))
        msp_doc["benefit_profiles"] = [{
            "id": "bp-baseline-only",
            "project_id": "project-1",
            "baseline": {
                "value": 28.0, "unit": "open findings",
                "measured_at": "2026-11-22T20:00:00+00:00",
                "method": "fixture measurement", "evidence": "fixture evidence",
            },
        }]
        msp_doc["benefit_transitions"] = []
        write_json(msp_path, msp_doc)
        for key in ("P0", "T0"):
            identifier = f"{key}-benefit-baseline"
            text = (
                "\n[[check]]\n"
                f"id = {json.dumps(identifier)}\n"
                'check = "benefit_baseline"\n'
                'severity = "P1"\n'
            )
            write_fixture_manifest(fixture, key, text, [identifier])
        doc = run_evaluator(fixture, ["P0", "T0"], None)
        if doc is None:
            return
        for key in ("P0", "T0"):
            row = gate(doc, key, "G9")
            if row.get("verdict") != "UNKNOWN":
                fail(f"NGG79.4 {key} G9 is {row.get('verdict')}, expected UNKNOWN on a benefit_baseline-only manifest: {row.get('detail')}")
            elif "no per-project benefit measurement checker" not in str(row.get("detail") or ""):
                fail(f"NGG79.4 {key} G9 detail does not name the missing per-project checker: {row.get('detail')!r}")

    if FAILURES:
        return
    ok("NGG79.4",
       "the tranche-0 manifests declare the per-project benefit_measurement check; a bound "
       "profile with a recorded transition reads G9 PASS via benefit_measurement, no bound "
       "profile reads G9 FAIL naming the missing profile (never UNKNOWN), and a manifest with "
       "only the benefit_baseline check reads G9 UNKNOWN")


SCENARIOS = {
    "NGG79.1": scenario_1,
    "NGG79.2": scenario_2,
    "NGG79.3": scenario_3,
    "NGG79.4": scenario_4,
}
selected = [ONLY] if ONLY else list(SCENARIOS)
for identifier in selected:
    SCENARIOS[identifier]()
    if FAILURES:
        print(f"FAIL: {identifier} failed ({len(FAILURES)} assertion(s))")
        sys.exit(1)
sys.exit(0)
PY
status=$?
if [ "$status" -ne 0 ]; then
  exit "$status"
fi
echo "nine_gate_g7_g9_t0: OK"
