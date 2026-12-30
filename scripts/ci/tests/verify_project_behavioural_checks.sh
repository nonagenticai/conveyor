#!/usr/bin/env bash
# Behavioural acceptance checks for scripts/verify-project.py (conveyor#3733, U3.1 of the
# 2026-12-25 programme remediation).
#
# @verify=VPB.1 a paperwork-only manifest is refused while a document-only deliverable is explicit
# @verify=VPB.2 scope coverage fails an unmapped baseline item or an unpassed scenario
# @verify=VPB.3 a scenario run is keyed by the spec's @verify id, pinned to the data snapshot, and names the source tree sha it actually ran at
# @verify=VPB.4 a live surface requires a fresh proven live-probe receipt
# @verify=VPB.5 CI evidence is pinned to the snapshot merge SHA and a true proof stays green
# @verify=VPB.6 a receipt listing README.md while the T16 scenario script is mutated is refused
# @verify=VPB.7 omitting a required command script or manifest checker script is refused
# @verify=VPB.8 a correct receipt passes at HEAD with no ancestry requirement
# @verify=B6A.4 the G9 per-project benefit_measurement gate passes only on a measured post-transition benefit bound to the project (#4290), or a held baseline under the D9 maintained-benefit rule (fresh post reading + documented declaration); a bare post_value==baseline is refused
# @verify=CTR-4 every open or accepted work package is in the latest approved scope baseline or added by an approved change made for it
#
# Offline: builds temporary snapshots, manifests and receipts; runs the real verifier functions.
# Usage: bash scripts/ci/tests/verify_project_behavioural_checks.sh [VPB.1|...|VPB.8|B6A.4|CTR-4]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|VPB.1|VPB.2|VPB.3|VPB.4|VPB.5|VPB.6|VPB.7|VPB.8|B6A.4|CTR-4) ;;
  *) echo "verify_project_behavioural_checks: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import copy
import hashlib
import importlib.util
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
SNAPSHOT_SHA = "a" * 40
OTHER_SHA = "b" * 40
SOURCE_SHA = "c" * 40
SCENARIO_FILE = "fixture-scenario.sh"
SCENARIO_BODY = b"#!/usr/bin/env bash\necho fixture scenario ok\n"
KEY = "FIXTURE"


def load_verify_project():
    spec = importlib.util.spec_from_file_location(
        "verify_project_vpb", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


VP = load_verify_project()


def scenario_runs_receipt(
    keys,
    *,
    sha=SNAPSHOT_SHA,
    source_sha=SOURCE_SHA,
    status="passed",
    project=KEY,
    manifest=None,
    command=None,
    extra_files=None,
    scenario_files=None,
):
    manifest_text = GREEN_MANIFEST if manifest is None else manifest
    if scenario_files is None:
        scenario_files = {
            SCENARIO_FILE: "sha256:" + hashlib.sha256(SCENARIO_BODY).hexdigest(),
            "acceptance/programme/FIXTURE.toml": "sha256:"
            + hashlib.sha256(manifest_text.encode("utf-8")).hexdigest(),
        }
        if extra_files:
            scenario_files.update(extra_files)
    return {
        "schema": "scenario-runs/v1",
        "project": project,
        "snapshot": {"git_sha": sha},
        "source_sha": source_sha,
        "scenario_files": scenario_files,
        "runs": [
            {
                "id": "run-1",
                "command": command if command is not None else f"bash {SCENARIO_FILE}",
                "status": status,
                "scenario_keys": list(keys),
                "exit": 0,
            }
        ],
    }


def live_probe_receipt(keys, *, sha=SNAPSHOT_SHA, proven=True, read_back=None, project=KEY):
    return {
        "schema": "live-probe/v1",
        "project": project,
        "surface": "https://fixture.invalid/api/behaviour",
        "snapshot": {"git_sha": sha},
        "proven": proven,
        "status": "passed",
        "read_back": {"status": 200, "body": "ok"} if read_back is None else read_back,
        "scenario_keys": list(keys),
    }


def write_json(path: pathlib.Path, document) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")


def build_fixture(base: pathlib.Path, *, manifest: str, runs=None, probe=None, extras=None):
    subprocess.run(["git", "init", "-q"], cwd=base, check=False, capture_output=True)
    (base / SCENARIO_FILE).write_bytes(SCENARIO_BODY)
    data = base / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    write_json(
        data / "programme.json",
        {
            "projects": [
                {
                    "key": KEY,
                    "id": "project-1",
                    "programme_id": "prog-1",
                    "status": "active",
                    "meta": {"tranche": 0},
                }
            ]
        },
    )
    write_json(
        data / "architecture.json",
        {"contracts": [], "compliance_reviews": [], "waivers": []},
    )
    write_json(data / "work.json", {"approvals": [], "approval_decisions": []})
    write_json(
        data / "msp.json",
        {
            "project_baselines": [
                {
                    "id": "baseline-1",
                    "project_id": "project-1",
                    "kind": "scope",
                    "approved_by": "approver-1",
                    "taken_by": "taker-1",
                    "snapshot": {
                        "frozen": True,
                        "project_id": "project-1",
                        "register": [
                            {
                                "id": "req-1",
                                "code": "R1",
                                "kind": "requirement",
                                "title": "The gate refuses an unproved call",
                            },
                            {
                                "id": "benefit-1",
                                "code": "B1",
                                "kind": "benefit",
                                "title": "Predictable delivery",
                            },
                        ],
                        "wbs": [
                            {
                                "id": "out-1",
                                "code": "O1",
                                "kind": "deliverable",
                                "title": "The delivered behaviour",
                            }
                        ],
                    },
                }
            ]
        },
    )
    write_json(data / "artefacts.json", {"documents": []})
    write_json(
        data / "manifest.json",
        {"git_sha": SNAPSHOT_SHA, "generated_at": "2026-12-25T00:00:00Z"},
    )
    design_docs = base / "docs" / "design" / "docs"
    design_docs.mkdir(parents=True, exist_ok=True)
    (design_docs / "outputs.js").write_text(
        'window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8"
    )
    # The design pack carries its own docs/evidence HTML pages; the evidence root must still
    # resolve to the repository tree that holds docs/evidence/rework (regression: #3780).
    design_evidence = design_docs / "evidence"
    design_evidence.mkdir(parents=True, exist_ok=True)
    (design_evidence / "design-page.html").write_text("<p>design</p>\n", encoding="utf-8")
    # The built design pack renders its own evidence tree, including rework/ pages; the
    # repo evidence root must still be the tree with acceptance/programme manifests.
    design_rework = design_evidence / "rework"
    design_rework.mkdir(parents=True, exist_ok=True)
    (design_rework / "design-page.html").write_text("<p>design</p>\n", encoding="utf-8")
    evidence = base / "docs" / "evidence" / "rework" / KEY
    evidence.mkdir(parents=True, exist_ok=True)
    manifest_path = base / "acceptance" / "programme" / f"{KEY}.toml"
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_path.write_text(manifest, encoding="utf-8")
    if runs is not None:
        write_json(evidence / "scenario-runs.json", runs)
    if probe is not None:
        write_json(evidence / "live-probe.json", probe)
    if extras:
        for relative, document in extras.items():
            target = base / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            if isinstance(document, bytes):
                target.write_bytes(document)
            elif isinstance(document, str):
                target.write_text(document, encoding="utf-8")
            else:
                target.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
    return data, manifest_path, base / "evidence"


def run_fixture(data, manifest_path, evidence_dir):
    return VP.run_project(KEY, data, manifest_path, evidence_dir, quiet=True)


GREEN_MANIFEST = '''
[project]
key = "FIXTURE"
name = "Behavioural fixture"
gate = "the fixture behaviour is delivered and proved"
evidence_class = "behavioural"
gate_checks = ["FIXTURE-scope", "FIXTURE-runs", "FIXTURE-probe"]

[[check]]
id = "FIXTURE-scope"
check = "scope_coverage"
severity = "P0"

[[check]]
id = "FIXTURE-runs"
check = "scenario_runs"
scenario_keys = ["FIX.1", "FIX.2", "FIX.L1"]
severity = "P0"

[[check]]
id = "FIXTURE-probe"
check = "live_probe"
scenario_keys = ["FIX.L1"]
severity = "P0"

[[scenario]]
verify = "FIX.1"
surface = "code"

[[scenario]]
verify = "FIX.2"
surface = "code"

[[scenario]]
verify = "FIX.L1"
surface = "live"
probe = "docs/evidence/rework/FIXTURE/live-probe.json"

[[scope]]
kind = "requirement"
id = "R1"
scenarios = ["FIX.1"]

[[scope]]
kind = "output"
id = "O1"
scenarios = ["FIX.2"]

[[scope]]
kind = "benefit"
id = "B1"
scenarios = ["FIX.1"]
'''


def green_fixture(base: pathlib.Path, *, manifest=GREEN_MANIFEST, runs=None, probe=None):
    runs = (
        runs
        if runs is not None
        else scenario_runs_receipt(["FIX.1", "FIX.2", "FIX.L1"], manifest=manifest)
    )
    probe = probe if probe is not None else live_probe_receipt(["FIX.L1"])
    data, manifest_path, evidence_dir = build_fixture(
        base, manifest=manifest, runs=runs, probe=probe
    )
    return data, manifest_path, evidence_dir


def failing_rows(evidence, *, identifier=None):
    rows = evidence.get("checks") or []
    if identifier:
        return [row for row in rows if row.get("id") == identifier]
    return [row for row in rows if row.get("result") == "fail"]


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    raise SystemExit(1)


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


# ── VPB.1 — paperwork-only manifest refused; document-only deliverable explicit ──────────


def scenario_vpb1() -> None:
    paper_manifest = '''
[project]
key = "FIXTURE"
name = "Paperwork fixture"
gate = "the fixture behaviour is delivered"
gate_checks = ["FIXTURE-paper"]

[[check]]
id = "FIXTURE-paper"
kind = "command"
severity = "P0"
description = "the page file exists and is long enough"
command = "python3 -c \\"import pathlib; p=pathlib.Path('acceptance/programme/T15.toml'); assert p.is_file(); assert len(p.read_text().splitlines()) >= 1\\""
'''
    with tempfile.TemporaryDirectory(prefix="vpb1-") as tmp:
        base = pathlib.Path(tmp)
        data, manifest_path, evidence_dir = build_fixture(base, manifest=paper_manifest)
        result = run_fixture(data, manifest_path, evidence_dir)
        if result["verdict"] != "red":
            fail(f"VPB.1 a paperwork-only manifest was {result['verdict']}, expected red")
        paper_rows = failing_rows(result, identifier="paperwork")
        if not paper_rows:
            fail(f"VPB.1 no paperwork finding recorded: {result.get('failures')}")
        if "page existence proves a page, not a behaviour" not in paper_rows[0]["detail"]:
            fail(f"VPB.1 paperwork detail does not explain page vs behaviour: {paper_rows[0]['detail']}")
        if "FIXTURE-paper" not in paper_rows[0]["detail"]:
            fail(f"VPB.1 paperwork finding does not name the check: {paper_rows[0]['detail']}")
        if any(row["id"] == "FIXTURE-paper" and row["result"] == "pass" for row in result["checks"]):
            fail("VPB.1 the paper command was credited as passing evidence")

    # The explicit legacy allowance for a document-only deliverable: evidence_class = "document".
    with tempfile.TemporaryDirectory(prefix="vpb1-doc-") as tmp:
        base = pathlib.Path(tmp)
        document_manifest = paper_manifest.replace(
            'key = "FIXTURE"', 'key = "FIXTURE"\nevidence_class = "document"'
        )
        data, manifest_path, evidence_dir = build_fixture(base, manifest=document_manifest)
        result = run_fixture(data, manifest_path, evidence_dir)
        if result["verdict"] != "green":
            fail(
                "VPB.1 an explicit document-only deliverable was refused: "
                f"{result.get('failures')}"
            )
    # evidence_class = "legacy" / "governance" / unknown are not aliases and fail by name.
    for bad_class in ("legacy", "governance", "audit"):
        with tempfile.TemporaryDirectory(prefix="vpb1-class-") as tmp:
            base = pathlib.Path(tmp)
            bad_manifest = paper_manifest.replace(
                'key = "FIXTURE"', f'key = "FIXTURE"\nevidence_class = "{bad_class}"'
            )
            data, manifest_path, evidence_dir = build_fixture(base, manifest=bad_manifest)
            result = run_fixture(data, manifest_path, evidence_dir)
            rows = failing_rows(result, identifier="evidence-class")
            if result["verdict"] != "red" or not rows:
                fail(
                    f"VPB.1 evidence_class={bad_class!r} was not refused: "
                    f"{result.get('failures')}"
                )
            if bad_class not in rows[0]["detail"]:
                fail(f"VPB.1 evidence-class finding does not name {bad_class!r}: {rows[0]['detail']}")

    # Four token-abuse bypass commands must never count as behavioural evidence.
    needle_text = "pytest --ci-evidence-pin scripts/ci/tests/foo.sh\n"
    bypass_commands = [
        ("echo pytest", "not-behavioural"),
        ("grep -q pytest {needle}", "paperwork"),
        ("grep -q -- --ci-evidence-pin {needle}", "paperwork"),
        ("grep -q scripts/ci/tests/foo.sh {needle}", "paperwork"),
    ]
    for template, expected_finding in bypass_commands:
        with tempfile.TemporaryDirectory(prefix="vpb1-bypass-") as tmp:
            base = pathlib.Path(tmp)
            needle = base / "needle.txt"
            needle.write_text(needle_text, encoding="utf-8")
            command = template.format(needle=needle)
            if VP.command_evidence_class(command) == "behavioural":
                fail(f"VPB.1 bypass command classified behavioural: {command}")
            bypass_manifest = f'''
[project]
key = "FIXTURE"
name = "Bypass fixture"
gate = "the bypass token is not behavioural evidence"
gate_checks = ["FIXTURE-bypass"]

[[check]]
id = "FIXTURE-bypass"
kind = "command"
severity = "P0"
command = \'\'\'{command}\'\'\'
'''
            data, manifest_path, evidence_dir = build_fixture(base, manifest=bypass_manifest)
            result = run_fixture(data, manifest_path, evidence_dir)
            if result["verdict"] != "red":
                fail(f"VPB.1 bypass command {template!r} stayed green")
            rows = failing_rows(result, identifier=expected_finding)
            if not rows:
                fail(
                    f"VPB.1 bypass command {template!r} produced no {expected_finding} finding: "
                    f"{result.get('failures')}"
                )
    ok("VPB.1", "paperwork refused; evidence_class = document allowed explicitly; bypass tokens refused")


# ── VPB.2 — scope coverage mapping and missing check ────────────────────────────────────


def scenario_vpb2() -> None:
    with tempfile.TemporaryDirectory(prefix="vpb2-ok-") as tmp:
        base = pathlib.Path(tmp)
        data, manifest_path, evidence_dir = green_fixture(base)
        result = run_fixture(data, manifest_path, evidence_dir)
        if result["verdict"] != "green":
            fail(f"VPB.2 the covered green fixture was refused: {result.get('failures')}")
        row = next(r for r in result["checks"] if r["id"] == "FIXTURE-scope")
        if "baseline item(s) map to" not in row["detail"] or "passing keyed scenario run(s)" not in row["detail"]:
            fail(f"VPB.2 scope_coverage detail lacks the measured coverage: {row['detail']}")

    # A baseline benefit with no [[scope]] row fails naming the item.
    unmapped = GREEN_MANIFEST.replace(
        '[[scope]]\nkind = "benefit"\nid = "B1"\nscenarios = ["FIX.1"]\n', ""
    )
    with tempfile.TemporaryDirectory(prefix="vpb2-unmapped-") as tmp:
        base = pathlib.Path(tmp)
        data, manifest_path, evidence_dir = green_fixture(base, manifest=unmapped)
        result = run_fixture(data, manifest_path, evidence_dir)
        row = next(r for r in result["checks"] if r["id"] == "FIXTURE-scope")
        if row["result"] != "fail" or "benefit B1" not in row["detail"]:
            fail(f"VPB.2 an unmapped baseline benefit did not fail by name: {row}")

    # A mapped scenario with no passing keyed run fails naming the scenario id.
    partial_runs = scenario_runs_receipt(["FIX.1", "FIX.L1"])
    with tempfile.TemporaryDirectory(prefix="vpb2-unpassed-") as tmp:
        base = pathlib.Path(tmp)
        data, manifest_path, evidence_dir = green_fixture(base, runs=partial_runs)
        result = run_fixture(data, manifest_path, evidence_dir)
        if result["verdict"] != "red":
            fail("VPB.2 a scenario with no passing keyed run did not fail")
        text = " ".join(result.get("failures") or [])
        if "FIX.2" not in text or "no passing scenario_keys run" not in text:
            fail(f"VPB.2 the unpassed scenario was not named: {text}")

    # A behavioural manifest without a scope_coverage check fails missing scope_coverage.
    without_scope = GREEN_MANIFEST.replace(
        'gate_checks = ["FIXTURE-scope", "FIXTURE-runs", "FIXTURE-probe"]',
        'gate_checks = ["FIXTURE-runs", "FIXTURE-probe"]',
    ).replace(
        '[[check]]\nid = "FIXTURE-scope"\ncheck = "scope_coverage"\nseverity = "P0"\n\n', ""
    )
    with tempfile.TemporaryDirectory(prefix="vpb2-missing-") as tmp:
        base = pathlib.Path(tmp)
        data, manifest_path, evidence_dir = green_fixture(base, manifest=without_scope)
        result = run_fixture(data, manifest_path, evidence_dir)
        rows = failing_rows(result, identifier="scope-coverage-missing")
        if result["verdict"] != "red" or not rows:
            fail(f"VPB.2 a behavioural manifest without scope_coverage did not fail: {result.get('failures')}")
        if "scope_coverage" not in rows[0]["detail"]:
            fail(f"VPB.2 missing-scope finding does not name scope_coverage: {rows[0]['detail']}")

    # Completely legacy-shaped manifest (no evidence_class, no scope/scenario tables) with a
    # real behavioural check still requires scope_coverage: not opt-in.
    legacy_gate_manifest = '''
[project]
key = "FIXTURE"
name = "Legacy-shaped behavioural gate"
gate = "the gate is bound to a test gate"
gate_checks = ["FIXTURE-tool-gate"]

[[check]]
id = "FIXTURE-tool-gate"
kind = "command"
severity = "P0"
command = "python3 -I scripts/check-t15-tool-gate.py --self-test"
'''
    with tempfile.TemporaryDirectory(prefix="vpb2-legacy-") as tmp:
        base = pathlib.Path(tmp)
        data, manifest_path, evidence_dir = build_fixture(
            base, manifest=legacy_gate_manifest
        )
        result = run_fixture(data, manifest_path, evidence_dir)
        rows = failing_rows(result, identifier="scope-coverage-missing")
        if result["verdict"] != "red" or not rows:
            fail(
                "VPB.2 a legacy-shaped behavioural gate without scope_coverage stayed "
                f"{result['verdict']}: {result.get('failures')}"
            )
    ok("VPB.2", "scope coverage maps baseline items; unmapped, unpassed and missing-scope fail")


# ── VPB.3 — scenario runs keyed by @verify id and fresh at snapshot git_sha ────────────


def scenario_vpb3() -> None:
    with tempfile.TemporaryDirectory(prefix="vpb3-ok-") as tmp:
        data, manifest_path, evidence_dir = green_fixture(pathlib.Path(tmp))
        result = run_fixture(data, manifest_path, evidence_dir)
        if result["verdict"] != "green":
            fail(f"VPB.3 the keyed fresh scenario run fixture was refused: {result.get('failures')}")
        rows = [r for r in result["checks"] if r["id"] == "FIXTURE-runs"]
        if not rows or rows[0]["result"] != "pass" or "passing keyed scenario run(s)" not in rows[0]["detail"]:
            fail(f"VPB.3 scenario_runs did not report the keyed runs: {rows}")

    no_source_sha = scenario_runs_receipt(["FIX.1", "FIX.2", "FIX.L1"])
    no_source_sha.pop("source_sha")
    no_scenario_files = scenario_runs_receipt(["FIX.1", "FIX.2", "FIX.L1"])
    no_scenario_files.pop("scenario_files")
    stale_files = scenario_runs_receipt(["FIX.1", "FIX.2", "FIX.L1"])
    stale_files["scenario_files"][SCENARIO_FILE] = "sha256:" + "0" * 64
    cases = [
        ("stale receipt", scenario_runs_receipt(["FIX.1", "FIX.2", "FIX.L1"], sha=OTHER_SHA), ["stale", OTHER_SHA, SNAPSHOT_SHA]),
        ("missing source_sha", no_source_sha, ["source_sha", "data pin"]),
        ("bad source_sha", scenario_runs_receipt(["FIX.1", "FIX.2", "FIX.L1"], source_sha="not-a-sha"), ["40-hex"]),
        ("missing scenario_files", no_scenario_files, ["scenario_files"]),
        ("changed scenario file", stale_files, ["scenario file has changed", SCENARIO_FILE]),
        ("unknown key", scenario_runs_receipt(["FIX.1", "FIX.2", "FIX.L1", "FIX.99"]), ["FIX.99", "not declared"]),
        ("failed run", scenario_runs_receipt(["FIX.1", "FIX.2", "FIX.L1"], status="failed"), ["failed or did not pass", "FIX.1"]),
        ("missing key", scenario_runs_receipt(["FIX.1", "FIX.L1"]), ["FIX.2", "no passing scenario_keys run"]),
        ("missing scenario_keys", {**scenario_runs_receipt(["FIX.1"]), "runs": [{"id": "run-1", "status": "passed", "scenario_keys": [], "exit": 0}]}, ["no non-empty scenario_keys"]),
    ]
    for name, runs, needles in cases:
        with tempfile.TemporaryDirectory(prefix="vpb3-neg-") as tmp:
            data, manifest_path, evidence_dir = green_fixture(pathlib.Path(tmp), runs=runs)
            result = run_fixture(data, manifest_path, evidence_dir)
            if result["verdict"] != "red":
                fail(f"VPB.3 {name} stayed {result['verdict']}, expected red")
            text = " ".join(result.get("failures") or [])
            for needle in needles:
                if needle not in text:
                    fail(f"VPB.3 {name} failure does not name {needle!r}: {text}")
    # Fail-closed in archive mode: without .git the source provenance cannot be verified.
    with tempfile.TemporaryDirectory(prefix="vpb3-archive-") as tmp:
        archive = pathlib.Path(tmp)
        problems = VP._source_sha_problems({"source_sha": SOURCE_SHA}, archive)
        if not any("no git repository" in problem for problem in problems):
            fail(f"VPB.3 archive mode accepted source_sha without .git: {problems}")
    # A real non-ancestor commit (the post-squash state): content binding decides.
    with tempfile.TemporaryDirectory(prefix="vpb3-squash-") as tmp:
        repo = pathlib.Path(tmp)
        def git(*args):
            completed = subprocess.run(
                ["git", "-C", str(repo), *args],
                capture_output=True,
                text=True,
                check=False,
            )
            if completed.returncode != 0:
                raise RuntimeError(f"git {' '.join(args)}: {completed.stderr}")
            return completed.stdout.strip()
        git("init", "-q")
        git("config", "user.email", "fixture@example.com")
        git("config", "user.name", "Fixture")
        scenario_path = repo / SCENARIO_FILE
        scenario_path.write_bytes(SCENARIO_BODY)
        git("add", SCENARIO_FILE)
        git("commit", "-q", "-m", "source tree")
        source_commit = git("rev-parse", "HEAD")
        git("checkout", "-q", "--orphan", "squashed-main")
        scenario_path.write_bytes(SCENARIO_BODY + b"# squashed-main edit\n")
        git("add", SCENARIO_FILE)
        git("commit", "-q", "-m", "squashed main")
        # Existing non-ancestor commit with stale scenario content is refused.
        old_files = {
            SCENARIO_FILE: "sha256:" + hashlib.sha256(SCENARIO_BODY).hexdigest()
        }
        problems = VP._scenario_files_problems({"scenario_files": old_files}, repo)
        if not any("scenario file has changed" in problem for problem in problems):
            fail(f"VPB.3 a stale content binding on a non-ancestor commit was not refused: {problems}")
        # Existing non-ancestor commit with matching content is the squash equivalent and passes.
        new_body = SCENARIO_BODY + b"# squashed-main edit\n"
        new_files = {
            SCENARIO_FILE: "sha256:" + hashlib.sha256(new_body).hexdigest()
        }
        if VP._source_sha_problems({"source_sha": source_commit}, repo):
            fail("VPB.3 non-ancestor source_sha was refused despite squash equivalence")
        if VP._scenario_files_problems({"scenario_files": new_files}, repo):
            fail("VPB.3 squash-equivalent scenario content was refused")
    ok("VPB.3", "keyed scenario runs pass; source_sha + scenario_files binding; stale, archive, non-ancestor stale content, unknown and missing keys fail")


# ── VPB.4 — live surface needs a fresh proven live-probe receipt ────────────────────────


def scenario_vpb4() -> None:
    with tempfile.TemporaryDirectory(prefix="vpb4-ok-") as tmp:
        data, manifest_path, evidence_dir = green_fixture(pathlib.Path(tmp))
        result = run_fixture(data, manifest_path, evidence_dir)
        if result["verdict"] != "green":
            fail(f"VPB.4 the fresh proven live-probe fixture was refused: {result.get('failures')}")
        row = next(r for r in result["checks"] if r["id"] == "FIXTURE-probe")
        if row["result"] != "pass" or "live-probe receipt" not in row["detail"]:
            fail(f"VPB.4 the live probe did not report the fresh proven receipt: {row}")

    with tempfile.TemporaryDirectory(prefix="vpb4-neg-") as tmp:
        base = pathlib.Path(tmp)
        data, manifest_path, evidence_dir = build_fixture(
            base,
            manifest=GREEN_MANIFEST,
            runs=scenario_runs_receipt(["FIX.1", "FIX.2", "FIX.L1"]),
            probe=None,
        )
        result = run_fixture(data, manifest_path, evidence_dir)
        text = " ".join(result.get("failures") or [])
        if result["verdict"] != "red" or "live-probe.json does not exist" not in text:
            fail(f"VPB.4 a missing live-probe receipt did not fail: {text}")

    cases = [
        ("unproven", live_probe_receipt(["FIX.L1"], proven=False), "not proven"),
        ("read-back null", live_probe_receipt(["FIX.L1"]), "read-back"),
        ("stale probe", live_probe_receipt(["FIX.L1"], sha=OTHER_SHA), "stale"),
        ("wrong scenario key", live_probe_receipt(["FIX.1"]), "scenario_keys"),
    ]
    for name, probe, needle in cases:
        if name == "read-back null":
            probe["read_back"] = None
        with tempfile.TemporaryDirectory(prefix="vpb4-case-") as tmp:
            data, manifest_path, evidence_dir = green_fixture(pathlib.Path(tmp), probe=probe)
            result = run_fixture(data, manifest_path, evidence_dir)
            if result["verdict"] != "red":
                fail(f"VPB.4 {name} stayed {result['verdict']}, expected red")
            text = " ".join(result.get("failures") or [])
            if needle and needle not in text:
                fail(f"VPB.4 {name} failure does not name {needle!r}: {text}")
    for name, falsy in (
        ("zero", 0), ("false", False), ("empty string", ""), ("empty object", {}), ("empty list", [])
    ):
        probe = live_probe_receipt(["FIX.L1"])
        probe["read_back"] = falsy
        with tempfile.TemporaryDirectory(prefix="vpb4-falsy-") as tmp:
            data, manifest_path, evidence_dir = green_fixture(pathlib.Path(tmp), probe=probe)
            result = run_fixture(data, manifest_path, evidence_dir)
            text = " ".join(result.get("failures") or [])
            if result["verdict"] != "red" or "read-back" not in text:
                fail(f"VPB.4 falsy read_back {name} stayed {result['verdict']}: {text}")
    ok("VPB.4", "fresh proven live probe passes; missing, unproven, stale, falsy and mismatched fail")


# ── VPB.5 — CI evidence pinned to snapshot merge SHA; T15 reference stays green ────────


def scenario_vpb5() -> None:
    test_rel = "crates/actions/tests/vpb_fixture.rs"
    source_rel = "crates/actions/src/vpb_fixture.rs"
    test_source = "#[test]\nfn fixture_test_passes() {\n    assert_eq!(2 + 2, 4);\n}\n"
    source_source = "pub fn fixture_value() -> i32 {\n    42\n}\n"
    filter_name = test_rel + "::fixture_test_passes"

    def digest(text: str) -> str:
        return "sha256:" + hashlib.sha256(text.encode("utf-8")).hexdigest()

    def materialize(base: pathlib.Path, relative: str) -> str:
        target = base / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        body = (ROOT / relative).read_bytes()
        target.write_bytes(body)
        return "sha256:" + hashlib.sha256(body).hexdigest()

    def pin_at(sha: str) -> dict:
        stdout = "fixture_test_passes passed\n"
        return {
            "schema": "gate-evidence/v1",
            "project": KEY,
            "check_id": "FIXTURE-ci",
            "run_id": "424242",
            "commit": sha,
            "ran_at": "2026-12-25T00:00:00Z",
            "filters": [filter_name],
            "exit": 0,
            "tests_passed": [filter_name],
            "test_files": {test_rel: digest(test_source)},
            "source_files": {source_rel: digest(source_source)},
            "stdout": stdout,
            "stderr": "",
            "output_digest": digest(stdout),
        }

    ci_manifest = f'''
[project]
key = "FIXTURE"
name = "CI evidence fixture"
gate = "the fixture behaviour is proved by CI at the merge SHA"
gate_checks = ["FIXTURE-ci", "FIXTURE-scope"]

[[check]]
id = "FIXTURE-ci"
kind = "command"
severity = "P0"
description = "the recorded CI evidence pin at the merge SHA discharges the check"
command = """python3 -I scripts/verify-project.py --ci-evidence-pin FIXTURE --check-id FIXTURE-ci --tree-root {{tree}} --filter '{filter_name}'"""

[[check]]
id = "FIXTURE-scope"
check = "scope_coverage"
severity = "P0"

[[scenario]]
verify = "FIX.1"

[[scope]]
kind = "requirement"
id = "R1"
scenarios = ["FIX.1"]

[[scope]]
kind = "output"
id = "O1"
scenarios = ["FIX.1"]

[[scope]]
kind = "benefit"
id = "B1"
scenarios = ["FIX.1"]
'''

    def ci_fixture(base: pathlib.Path, pin_doc: dict, snapshot_sha: str = SNAPSHOT_SHA):
        (base / test_rel).parent.mkdir(parents=True, exist_ok=True)
        (base / source_rel).parent.mkdir(parents=True, exist_ok=True)
        (base / test_rel).write_text(test_source, encoding="utf-8")
        (base / source_rel).write_text(source_source, encoding="utf-8")
        manifest = ci_manifest.replace("{tree}", str(base))
        verify_digest = materialize(base, "scripts/verify-project.py")
        data, manifest_path, evidence_dir = build_fixture(
            base,
            manifest=manifest,
            runs=scenario_runs_receipt(
                ["FIX.1"],
                sha=snapshot_sha,
                manifest=manifest,
                extra_files={"scripts/verify-project.py": verify_digest},
            ),
            extras={
                "docs/evidence/rework/FIXTURE/ci-evidence.json": pin_doc,
            },
        )
        # set the snapshot git_sha (merge SHA) explicitly
        (data / "manifest.json").write_text(
            json.dumps({"git_sha": snapshot_sha, "generated_at": "2026-12-25T00:00:00Z"}),
            encoding="utf-8",
        )
        return data, manifest_path, evidence_dir

    with tempfile.TemporaryDirectory(prefix="vpb5-ok-") as tmp:
        base = pathlib.Path(tmp)
        data, manifest_path, evidence_dir = ci_fixture(base, pin_at(SNAPSHOT_SHA))
        result = run_fixture(data, manifest_path, evidence_dir)
        if result["verdict"] != "green":
            fail(f"VPB.5 a valid merge-SHA CI pin was refused: {result.get('failures')}")
        row = next(r for r in result["checks"] if r["id"] == "FIXTURE-ci")
        if "pinned CI evidence" not in row["detail"]:
            fail(f"VPB.5 the pin detail does not record the pinned evidence: {row['detail']}")

    with tempfile.TemporaryDirectory(prefix="vpb5-wrong-sha-") as tmp:
        base = pathlib.Path(tmp)
        data, manifest_path, evidence_dir = ci_fixture(base, pin_at(OTHER_SHA))
        result = run_fixture(data, manifest_path, evidence_dir)
        if result["verdict"] != "red":
            fail("VPB.5 a CI pin at another commit stayed green")
        text = " ".join(result.get("failures") or [])
        if "merge SHA" not in text or OTHER_SHA not in text or SNAPSHOT_SHA not in text:
            fail(f"VPB.5 the merge-SHA mismatch was not named: {text}")

    # The T15 reference: its manifest classifies its tool gate as behavioural, has no
    # paperwork gate check, and its committed receipt — honestly red after the 2026-12-26
    # record reset (tranche 12 is planned, so project_in_unauthorised_tranche:T15) — still
    # carries the passing content-bound T15-tool-gate row.
    t15_manifest = tomllib.loads(
        (ROOT / "acceptance" / "programme" / "T15.toml").read_text(encoding="utf-8")
    )
    by_id = {str(c.get("id")): c for c in t15_manifest.get("check", [])}
    if VP.classify_manifest_check(by_id["T15-tool-gate"]) != "behavioural":
        fail("VPB.5 T15-tool-gate is not classified behavioural")
    paper = [
        ident
        for ident in t15_manifest["project"]["gate_checks"]
        if ident in by_id and VP.classify_manifest_check(by_id[ident]) == "paperwork"
    ]
    if paper:
        fail(f"VPB.5 T15 carries paperwork gate checks: {paper}")
    t15_receipt = json.loads(
        (ROOT / "docs" / "evidence" / "rework" / "T15.json").read_text(encoding="utf-8")
    )
    if t15_receipt.get("verdict") != "red":
        fail(f"VPB.5 T15 receipt is {t15_receipt.get('verdict')!r}, expected the post-reset red")
    t15_failures = " ".join(str(item) for item in t15_receipt.get("failures") or [])
    if "project_in_unauthorised_tranche:T15" not in t15_failures:
        fail("VPB.5 T15 receipt does not name the post-reset tranche gap")
    if t15_receipt.get("snapshot", {}).get("git_sha") != "0233ef455da561b144e34d4ec137709d4d5d0cf8":
        fail("VPB.5 T15 receipt does not carry the post-reset snapshot sha")
    tool_gate = next(c for c in t15_receipt["checks"] if c.get("id") == "T15-tool-gate")
    content = tool_gate.get("content") or {}
    if content.get("schema") != "gate-content/v1" or not content.get("filters") or tool_gate.get("result") != "pass":
        fail("VPB.5 T15-tool-gate receipt row is not a passing content-bound test gate")

    # The only scope_coverage exception is T15, explicitly recorded and named.
    if sorted(VP.SCOPE_COVERAGE_EXCEPTIONS) != ["T15"]:
        fail(f"VPB.5 the scope_coverage exception is not exactly T15: {VP.SCOPE_COVERAGE_EXCEPTIONS}")
    if not VP.SCOPE_COVERAGE_EXCEPTIONS["T15"].strip():
        fail("VPB.5 the T15 scope_coverage exception carries no reason")

    # A T15-shaped content-bound gate command stays green through verify-project when it also
    # carries the mandatory scope coverage.
    t15_shaped = '''
[project]
key = "FIXTURE"
name = "T15-shaped gate fixture"
gate = "the declared gate is bound to named tests"
gate_checks = ["FIXTURE-tool-gate", "FIXTURE-scope"]

[[check]]
id = "FIXTURE-tool-gate"
kind = "command"
severity = "P0"
description = "the T15 tool gate binds named tests"
command = "python3 -I scripts/check-t15-tool-gate.py --self-test"

[[check]]
id = "FIXTURE-scope"
check = "scope_coverage"
severity = "P0"

[[scenario]]
verify = "FIX.1"

[[scope]]
kind = "requirement"
id = "R1"
scenarios = ["FIX.1"]

[[scope]]
kind = "output"
id = "O1"
scenarios = ["FIX.1"]

[[scope]]
kind = "benefit"
id = "B1"
scenarios = ["FIX.1"]
'''
    with tempfile.TemporaryDirectory(prefix="vpb5-t15-") as tmp:
        base = pathlib.Path(tmp)
        gate_digest = materialize(base, "scripts/check-t15-tool-gate.py")
        data, manifest_path, evidence_dir = build_fixture(
            base,
            manifest=t15_shaped,
            runs=scenario_runs_receipt(
                ["FIX.1"],
                manifest=t15_shaped,
                extra_files={"scripts/check-t15-tool-gate.py": gate_digest},
            ),
        )
        result = run_fixture(data, manifest_path, evidence_dir)
        if result["verdict"] != "green":
            fail(f"VPB.5 a T15-shaped content-bound gate fixture was refused: {result.get('failures')}")

    # The behavioural harness is wired into the repository's one gate source; a synthetic
    # file missing VPB.5 is the red fixture for the wiring check itself.
    expected_commands = [
        f"bash scripts/ci/tests/verify_project_behavioural_checks.sh VPB.{index}"
        for index in range(1, 9)
    ]

    def wiring_problems(path: pathlib.Path) -> list[str]:
        text = path.read_text(encoding="utf-8")
        return [command for command in expected_commands if f'"{command}"' not in text]

    design_pack = ROOT / "scripts" / "ci" / "design-pack.sh"
    if wiring_problems(design_pack):
        fail(f"VPB.5 the harness is not wired into scripts/ci/design-pack.sh DATA: {wiring_problems(design_pack)}")
    with tempfile.TemporaryDirectory(prefix="vpb5-wiring-") as tmp:
        red_wiring = pathlib.Path(tmp) / "design-pack.sh"
        red_wiring.write_text(
            "\n".join(f'  "{command}"' for command in expected_commands[:-1]) + "\n",
            encoding="utf-8",
        )
        if wiring_problems(red_wiring) != [expected_commands[-1]]:
            fail("VPB.5 the design-pack wiring red fixture did not name the missing VPB.8 entry")

    self_test = subprocess.run(
        [sys.executable, "-I", str(ROOT / "scripts" / "verify-project.py"), "--self-test"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if self_test.returncode != 0:
        fail(f"VPB.5 verify-project --self-test exited {self_test.returncode}: {self_test.stdout}{self_test.stderr}")
    ok("VPB.5", "merge-SHA CI pin passes; other SHA fails; T15 reference and T15-shaped gate green")


# ── VPB.6–VPB.8 — scenario_files binds the command scripts and manifest at HEAD ───────────


T16_FILES = (
    "acceptance/programme/T16.toml",
    "scripts/ci/tests/t16_t17_ingest_authoring.sh",
    "scripts/check-t16-sop-gate.py",
    "scripts/programme-record.py",
)
T16_SCRIPT = "scripts/ci/tests/t16_t17_ingest_authoring.sh"
T16_MANIFEST = "acceptance/programme/T16.toml"


def t16_fixture(base: pathlib.Path, *, mutate_script: bool = False, source_sha: str | None = None):
    """Copy the real T16 manifest, scenario script, checker scripts and receipt into base."""
    for relative in T16_FILES:
        target = base / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes((ROOT / relative).read_bytes())
    if mutate_script:
        script = base / T16_SCRIPT
        script.write_bytes(script.read_bytes() + b"# mutated at HEAD\n")
    (base / "README.md").write_bytes(b"# scenario fixture README\n")
    (base / ".git").mkdir(exist_ok=True)
    receipt = json.loads(
        (ROOT / "docs" / "evidence" / "rework" / "T16" / "scenario-runs.json").read_text(
            encoding="utf-8"
        )
    )
    if source_sha is not None:
        receipt["source_sha"] = source_sha
    manifest = tomllib.loads((base / T16_MANIFEST).read_text(encoding="utf-8"))
    declared = {
        row["id"] for row in VP._manifest_scenarios(manifest) if row.get("id")
    }
    return receipt, manifest, declared


def evaluate_t16(base: pathlib.Path, receipt, manifest, declared):
    return VP.evaluate_scenario_runs(
        receipt,
        project_key="T16",
        snapshot_sha=str(receipt["snapshot"]["git_sha"]),
        source_root=base,
        declared_ids=declared,
        manifest=manifest,
        manifest_relative=T16_MANIFEST,
    )


def scenario_vpb6() -> None:
    with tempfile.TemporaryDirectory(prefix="vpb6-readme-") as tmp:
        base = pathlib.Path(tmp)
        receipt, manifest, declared = t16_fixture(base, mutate_script=True)
        readme_digest = (
            "sha256:" + hashlib.sha256((base / "README.md").read_bytes()).hexdigest()
        )
        receipt["scenario_files"] = {"README.md": readme_digest}
        _passed, _failed, problems = evaluate_t16(base, receipt, manifest, declared)
        text = " ".join(problems)
        if not problems:
            fail(
                "VPB.6 a receipt listing only README.md while the T16 scenario script is "
                "mutated passed the scenario_files binding"
            )
        for needle in ("omits required", T16_SCRIPT):
            if needle not in text:
                fail(
                    f"VPB.6 README-only receipt failure does not name {needle!r}: {text}"
                )
    with tempfile.TemporaryDirectory(prefix="vpb6-stale-") as tmp:
        base = pathlib.Path(tmp)
        receipt, manifest, declared = t16_fixture(base, mutate_script=True)
        _passed, _failed, problems = evaluate_t16(base, receipt, manifest, declared)
        needle = f"a scenario file has changed since the receipt was recorded: {T16_SCRIPT}"
        if not any(needle in str(problem) for problem in problems):
            fail(f"VPB.6 a stale T16 script digest was not refused: {problems}")
    ok(
        "VPB.6",
        "a README-only receipt and a stale T16 script digest are refused naming the required script",
    )


def scenario_vpb7() -> None:
    with tempfile.TemporaryDirectory(prefix="vpb7-command-") as tmp:
        base = pathlib.Path(tmp)
        receipt, manifest, declared = t16_fixture(base)
        del receipt["scenario_files"][T16_SCRIPT]
        _passed, _failed, problems = evaluate_t16(base, receipt, manifest, declared)
        text = " ".join(problems)
        if "omits required" not in text or T16_SCRIPT not in text:
            fail(
                f"VPB.7 omitting the required command script was not refused naming it: {text}"
            )
    with tempfile.TemporaryDirectory(prefix="vpb7-checker-") as tmp:
        base = pathlib.Path(tmp)
        receipt, manifest, declared = t16_fixture(base)
        del receipt["scenario_files"]["scripts/check-t16-sop-gate.py"]
        _passed, _failed, problems = evaluate_t16(base, receipt, manifest, declared)
        text = " ".join(problems)
        if "omits required" not in text or "scripts/check-t16-sop-gate.py" not in text:
            fail(
                f"VPB.7 omitting the manifest checker script was not refused naming it: {text}"
            )
    ok(
        "VPB.7",
        "omitting a required command script or manifest checker script is refused naming the omitted file",
    )


def scenario_vpb8() -> None:
    with tempfile.TemporaryDirectory(prefix="vpb8-ok-") as tmp:
        base = pathlib.Path(tmp)
        receipt, manifest, declared = t16_fixture(base, source_sha="f" * 40)
        passed, failed, problems = evaluate_t16(base, receipt, manifest, declared)
        if problems:
            fail(f"VPB.8 a correct T16 receipt with a non-ancestor source_sha was refused: {problems}")
        missing = sorted(declared - passed)
        if missing:
            fail(f"VPB.8 the correct receipt did not pass every declared scenario: {missing}")
    for key in ("T13", "T16", "T2"):
        manifest_path = ROOT / "acceptance" / "programme" / f"{key}.toml"
        receipt_path = ROOT / "docs" / "evidence" / "rework" / key / "scenario-runs.json"
        manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
        receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
        declared = {
            row["id"] for row in VP._manifest_scenarios(manifest) if row.get("id")
        }
        _passed, _failed, problems = VP.evaluate_scenario_runs(
            receipt,
            project_key=key,
            snapshot_sha=str(receipt["snapshot"]["git_sha"]),
            source_root=ROOT,
            declared_ids=declared,
            manifest=manifest,
            manifest_relative=manifest_path.relative_to(ROOT).as_posix(),
        )
        if problems:
            fail(
                f"VPB.8 the committed {key} scenario-run receipt is not bound at HEAD: {problems}"
            )
    with tempfile.TemporaryDirectory(prefix="vpb8-mutated-") as tmp:
        base = pathlib.Path(tmp)
        receipt, manifest, declared = t16_fixture(base)
        script = base / T16_SCRIPT
        script.write_bytes(script.read_bytes() + b"# mutated at HEAD\n")
        _passed, _failed, problems = evaluate_t16(base, receipt, manifest, declared)
        needle = f"a scenario file has changed since the receipt was recorded: {T16_SCRIPT}"
        if not any(needle in str(problem) for problem in problems):
            fail(
                f"VPB.8 mutating the T16 script after the receipt was not refused: {problems}"
            )
    ok(
        "VPB.8",
        "a correct receipt passes with no ancestry requirement; T13/T16/T2 committed receipts bind HEAD; a mutation fails",
    )


# ── B6A.4 — G9 per-project benefit measurement (#4290) ──────────────────────────────────


def scenario_b6a4() -> None:
    def snapshot(tag: str, msp: dict) -> object:
        base = pathlib.Path(tempfile.mkdtemp(prefix=f"vpb-b6a4-{tag}-"))
        (base / "data").mkdir(parents=True)
        (base / "docs").mkdir()
        (base / "data" / "programme.json").write_text(
            json.dumps(
                {"projects": [{"key": "FIXTURE", "id": "pid-FIXTURE", "status": "active", "meta": {}}]}
            )
        )
        (base / "data" / "architecture.json").write_text(
            json.dumps({"contracts": [], "compliance_reviews": [], "waivers": []})
        )
        (base / "data" / "work.json").write_text(json.dumps({"approvals": [], "approval_decisions": []}))
        (base / "data" / "msp.json").write_text(json.dumps(msp))
        (base / "data" / "artefacts.json").write_text(json.dumps({"documents": []}))
        (base / "data" / "manifest.json").write_text(json.dumps({"git_sha": "a" * 40}))
        (base / "docs" / "outputs.js").write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps({"schema": "v1", "outputs": []}) + ";\n"
        )
        return VP.Snapshot(base / "data")

    if "benefit_measurement" not in VP.CHECKS:
        fail("B6A.4 the per-project benefit_measurement check is not registered in CHECKS")
    profile = {
        "id": "bp-g9",
        "project_id": "pid-FIXTURE",
        "baseline": {
            "value": 5,
            "unit": "decisions/week",
            "measured_at": "2026-11-01",
            "method": "action ledger count",
            "evidence": "o1",
        },
    }
    transition = {
        "id": "bt-g9",
        "benefit_id": "bp-g9",
        "baseline_measured_at": "2026-11-01",
        "baseline_value": 5,
        "enacted_at": "2026-11-10",
        "post_measured_at": "2026-12-01",
        "post_value": 9,
        "evidence": {"post_reading": "9 decisions/week"},
    }
    cases = (
        ("pass", {"benefit_profiles": [profile], "benefit_transitions": [transition]}, True),
        ("no-profile", {"benefit_profiles": [], "benefit_transitions": []}, False),
        (
            "other-project",
            {
                "benefit_profiles": [dict(profile, project_id="pid-OTHER")],
                "benefit_transitions": [transition],
            },
            False,
        ),
        ("no-transition", {"benefit_profiles": [profile], "benefit_transitions": []}, False),
        (
            "no-evidence",
            {
                "benefit_profiles": [profile],
                "benefit_transitions": [dict(transition, evidence={})],
            },
            False,
        ),
        (
            "post-equals-baseline",
            {
                "benefit_profiles": [profile],
                "benefit_transitions": [dict(transition, post_value=5)],
            },
            False,
        ),
        (
            "maintained-benefit",
            {
                "benefit_profiles": [profile],
                "benefit_transitions": [
                    dict(
                        transition,
                        post_value=5,
                        evidence={
                            "maintained": True,
                            "rule": "D9 maintained benefit: fresh BCM reading confirms the baseline value is held",
                            "reading": {"value": 5, "unit": "decisions/week"},
                            "source": "docs/SPEC_V2.md 10.1 ownership matrix",
                        },
                    )
                ],
            },
            True,
        ),
        (
            "maintained-not-fresh",
            {
                "benefit_profiles": [profile],
                "benefit_transitions": [
                    dict(
                        transition,
                        post_value=5,
                        post_measured_at="2026-11-10",
                        evidence={
                            "maintained": True,
                            "rule": "D9 maintained benefit: held",
                            "reading": 5,
                            "source": "fixture",
                        },
                    )
                ],
            },
            False,
        ),
        (
            "maintained-measurement-evidence",
            {
                "benefit_profiles": [profile],
                "benefit_transitions": [
                    dict(transition, post_value=5, evidence={"post_reading": "held"})
                ],
                "benefit_measurements": [
                    {
                        "benefit_id": "bp-g9",
                        "kind": "post",
                        "actual_value": 5,
                        "measured_at": "2026-12-01",
                        "evidence": {
                            "maintained": True,
                            "rule": "D9 maintained benefit: fresh BCM reading confirms the baseline value is held",
                            "reading": 5,
                            "source": "fixture",
                        },
                    }
                ],
            },
            True,
        ),
        (
            "string-baseline",
            {
                "benefit_profiles": [dict(profile, baseline="5 decisions/week")],
                "benefit_transitions": [transition],
            },
            False,
        ),
    )
    for tag, msp, expect_ok in cases:
        ok_result, detail = VP.check_benefit_measurement(snapshot(tag, msp), "FIXTURE", {})
        if ok_result is not expect_ok:
            fail(f"B6A.4 case {tag}: ok={ok_result} detail={detail}")
    ok(
        "B6A.4",
        "the G9 per-project benefit gate passes only on a measured post-transition benefit bound to the project",
    )


# ── CTR-4 — the approved scope names every open or accepted work package ─────────────────

CTR4_MANIFEST = '''
[project]
key = "FIXTURE"
name = "Scope cover fixture"
gate = "every open work package is approved scope"
evidence_class = "document"
gate_checks = ["FIXTURE-scope-cover"]

[[check]]
id = "FIXTURE-scope-cover"
check = "scope_covers_open_packages"
severity = "P0"
'''


def scenario_ctr4() -> None:
    old_id, new_id, change_id = "baseline-old", "baseline-new", "change-1"

    def package(number: int, **fields) -> dict:
        return {
            "id": f"wp-{number}",
            "project_id": "project-1",
            "kind": "work_package",
            "status": "open",
            "title": f"Package {number}",
            **fields,
        }

    def baseline(identifier: str, day: int, listed, **fields) -> dict:
        return {
            "id": identifier,
            "project_id": "project-1",
            "kind": "scope",
            "approved_by": "approver-1",
            "taken_by": "taker-1",
            "taken_at": f"2026-12-{day:02d}T00:00:00+00:00",
            "snapshot": {"frozen": True, "wbs": listed, "register": []},
            **fields,
        }

    def change(scope, **fields) -> dict:
        return {
            "id": change_id,
            "project_id": "project-1",
            "kind": "change",
            "status": "approved",
            "baseline_ref": old_id,
            "title": "Change the scope",
            "body": "",
            "meta": {"impact": {"scope": scope}},
            **fields,
        }

    def gate(**fields) -> dict:
        return {
            "id": "approval-1",
            "project_id": "project-1",
            "gate": "change",
            "status": "approved",
            "meta": {"change_id": change_id},
            **fields,
        }

    deliverable = {"id": "out-1", "kind": "deliverable", "title": "The model", "status": "open"}
    four = [package(number) for number in range(1, 5)]
    # T0's real shape: the first approved baseline listed one deliverable and none of the four
    # packages; the second lists all four.
    old = baseline(old_id, 1, [deliverable])
    new = baseline(new_id, 30, [deliverable, *four])
    adds_all = change({"adds": ["wp-1", "wp-2", "wp-3", "Package 4"]})

    def record(nodes=four, baselines=(old,), changes=(), approvals=()) -> tuple[dict, dict]:
        return (
            {
                "wbs_nodes": list(nodes),
                "project_baselines": list(baselines),
                "register_items": list(changes),
            },
            {"approvals": list(approvals), "approval_decisions": []},
        )

    def without(field: str) -> tuple[dict, dict]:
        msp, work = record(baselines=(old, new))
        del msp[field]
        return msp, work

    every = ("wp-1", "wp-2", "wp-3", "wp-4")
    # (case, record, passes, text the detail must carry)
    cases = (
        ("covered by the latest baseline", record(baselines=(new, old)), True, (new_id,)),
        (
            "an accepted package in the baseline",
            record(nodes=[package(1, status="accepted"), *four[1:]], baselines=(new,)),
            True,
            (new_id,),
        ),
        (
            "a cancelled package needs no cover",
            record(nodes=[*four, package(5, status="cancelled")], baselines=(new,)),
            True,
            ("4 open or accepted",),
        ),
        (
            "added by an approved change",
            record(changes=(adds_all,), approvals=(gate(),)),
            True,
            ("4 by an approved change",),
        ),
        ("T0 before its new baseline", record(), False, ("4 of 4", old_id, *every)),
        (
            "one package in neither",
            record(nodes=[*four, package(5)], baselines=(old, new)),
            False,
            ("1 of 5", "wp-5"),
        ),
        (
            "an accepted package in neither",
            record(nodes=[*four, package(5, status="accepted")], baselines=(new,)),
            False,
            ("wp-5", "accepted"),
        ),
        (
            "the latest baseline dropped a package an older one listed",
            record(baselines=(baseline(old_id, 1, four), baseline(new_id, 30, four[:3]))),
            False,
            ("1 of 4", "wp-4"),
        ),
        (
            "a schedule baseline is not scope",
            record(baselines=(old, baseline(new_id, 30, four, kind="schedule"))),
            False,
            every,
        ),
        (
            "another project's baseline",
            record(baselines=(old, baseline(new_id, 30, four, project_id="project-2"))),
            False,
            every,
        ),
        (
            "a change approved to accept the packages, naming each of them",
            record(
                changes=(
                    change(
                        "Accept wp-1, wp-2, wp-3 and wp-4; no new scope is added",
                        title="Accept Package 1, Package 2, Package 3 and Package 4",
                    ),
                ),
                approvals=(gate(),),
            ),
            False,
            every,
        ),
        (
            "a change that adds a different package",
            record(changes=(change({"adds": ["wp-9"]}),), approvals=(gate(),)),
            False,
            every,
        ),
        (
            "an adding change whose gate is pending, though its row says approved",
            record(changes=(adds_all,), approvals=(gate(status="pending"),)),
            False,
            every,
        ),
        (
            "an adding change whose approval decided another change",
            record(changes=(adds_all,), approvals=(gate(meta={"change_id": "change-2"}),)),
            False,
            every,
        ),
        (
            "an adding change against a superseded baseline",
            record(
                baselines=(old, baseline(new_id, 30, [deliverable])),
                changes=(adds_all,),
                approvals=(gate(),),
            ),
            False,
            every,
        ),
        (
            "a title two packages share",
            record(
                nodes=[package(1, title="Same"), package(2, title="Same")],
                changes=(change({"adds": ["Same"]}),),
                approvals=(gate(),),
            ),
            False,
            ("wp-1", "wp-2"),
        ),
        ("no baseline", record(baselines=()), False, ("no approved scope baseline",)),
        (
            "an unapproved baseline",
            record(baselines=(baseline(new_id, 30, four, approved_by=None),)),
            False,
            ("no approved scope baseline",),
        ),
        (
            "a baseline its taker approved",
            record(baselines=(baseline(new_id, 30, four, taken_by="approver-1"),)),
            False,
            ("its own taker",),
        ),
        (
            "a baseline that is not frozen",
            record(baselines=(baseline(new_id, 30, four, snapshot={"wbs": four}),)),
            False,
            ("not a frozen snapshot",),
        ),
        (
            "a baseline with no wbs list",
            record(baselines=(baseline(new_id, 30, four, snapshot={"frozen": True}),)),
            False,
            ("no `wbs` list",),
        ),
        (
            "a baseline with no date",
            record(baselines=(baseline(new_id, 30, four, taken_at=None),)),
            False,
            ("taken_at",),
        ),
        ("no work package recorded", record(nodes=(), baselines=(new,)), False, ("nothing was",)),
        ("no wbs_nodes list", without("wbs_nodes"), False, ("wbs_nodes",)),
        ("no project_baselines list", without("project_baselines"), False, ("project_baselines",)),
    )
    for name, (msp, work), passes, needles in cases:
        with tempfile.TemporaryDirectory(prefix="ctr4-") as tmp:
            base = pathlib.Path(tmp)
            data, manifest_path, evidence_dir = build_fixture(base, manifest=CTR4_MANIFEST)
            write_json(data / "msp.json", msp)
            write_json(data / "work.json", work)
            result = run_fixture(data, manifest_path, evidence_dir)
            rows = failing_rows(result, identifier="FIXTURE-scope-cover")
            if len(rows) != 1:
                fail(f"CTR-4 {name}: the check did not run once: {result.get('checks')}")
            verdict, detail = rows[0].get("result"), str(rows[0].get("detail"))
            if (verdict == "pass") is not passes or (result["verdict"] == "green") is not passes:
                fail(f"CTR-4 {name}: expected pass={passes}, got {verdict}: {detail}")
            missing = [needle for needle in needles if needle not in detail]
            if missing:
                fail(f"CTR-4 {name}: the detail does not carry {missing}: {detail}")
            if name == "T0 before its new baseline":
                # The gap this check closes: the older check passes the same record.
                old_ok, _ = VP.check_project_baseline(
                    VP.Snapshot(data), KEY, {"require_approved": True}
                )
                if not old_ok:
                    fail("CTR-4 the T0 fixture no longer reproduces the project_baseline gap")
    refused = sum(1 for case in cases if not case[2])
    ok(
        "CTR-4",
        f"{len(cases) - refused} covered records pass and {refused} uncovered or unreadable "
        "records are refused",
    )


SCENARIOS = {
    "B6A.4": scenario_b6a4,
    "CTR-4": scenario_ctr4,
    "VPB.1": scenario_vpb1,
    "VPB.2": scenario_vpb2,
    "VPB.3": scenario_vpb3,
    "VPB.4": scenario_vpb4,
    "VPB.5": scenario_vpb5,
    "VPB.6": scenario_vpb6,
    "VPB.7": scenario_vpb7,
    "VPB.8": scenario_vpb8,
}

selected = [ONLY] if ONLY else list(SCENARIOS)
for identifier in selected:
    SCENARIOS[identifier]()
PY
