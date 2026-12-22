#!/usr/bin/env python3
"""Executed offline checks for gap unit #3417 (keybind_gap_c2-signup.sh).

Each group runs real repository check CLIs/scripts with their own arguments and exit codes
against the committed tree and, where the tool supports them, temporary fixtures/paths that
are created and removed inside the run.  No network, no database, no Rust compile, no
Playwright.  The harness keeps the @verify tags and prints the readable verdict lines; this
helper only exits 0/1 and prints diagnostics on failure.

Usage: python3 -I scripts/ci/tests/keybind_gap_3417/execute_checks.py <group>
       groups: RUP-C2.1 .. RUP-C2.7, RUP-SIGNUP.1 .. RUP-SIGNUP.4
"""

from __future__ import annotations

import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
QUALITY_FIXTURE = ROOT / "scripts/ci/tests/fixtures/data-governance/quality_rules.json"
GOVERNANCE_FIXTURE = ROOT / "scripts/ci/tests/fixtures/data-governance/governance.json"
GOVERNANCE_NO_PATH = (
    ROOT / "scripts/ci/tests/fixtures/data-governance/governance-no-enforcing-path.json"
)
CATALOGUE_MISSING = (
    ROOT / "scripts/ci/tests/fixtures/data-governance/catalogue-missing.json"
)
CATALOGUE_GOVERNED = (
    ROOT / "scripts/ci/tests/fixtures/data-governance/catalogue-governed.json"
)
MASTER_DATA = ROOT / "docs/design/architecture/master-data.json"
C2_MANIFEST = ROOT / "acceptance/programme/C2.toml"
C2_PLAN = "docs/plans/maturity/C2-data-governance-and-management.md"


def _run(args: list[str], *, timeout: int = 90) -> subprocess.CompletedProcess[str]:
    env = os.environ.copy()
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    return subprocess.run(
        args,
        cwd=str(ROOT),
        env=env,
        capture_output=True,
        text=True,
        timeout=timeout,
    )


def _py(*args: str, timeout: int = 90) -> subprocess.CompletedProcess[str]:
    return _run(["python3", "-I", *args], timeout=timeout)


def _expect_ok(
    label: str,
    proc: subprocess.CompletedProcess[str],
    errors: list[str],
    *,
    contains: tuple[str, ...] = (),
) -> bool:
    if proc.returncode != 0:
        detail = (proc.stderr or proc.stdout).strip()[-400:]
        errors.append(f"{label} exited {proc.returncode}: {detail}")
        return False
    combined = proc.stdout + proc.stderr
    for needle in contains:
        if needle not in combined:
            errors.append(f"{label} output lacks {needle!r}")
    return True


def _expect_refusal(
    label: str,
    proc: subprocess.CompletedProcess[str],
    errors: list[str],
    *,
    contains: tuple[str, ...] = (),
) -> bool:
    if proc.returncode == 0:
        errors.append(f"{label} exited 0; the fixture must be refused")
        return False
    combined = proc.stdout + proc.stderr
    for needle in contains:
        if needle not in combined:
            errors.append(f"{label} refusal lacks {needle!r}: {combined.strip()[-300:]}")
    return True


def _json_stdout(
    label: str, proc: subprocess.CompletedProcess[str], errors: list[str]
) -> dict | None:
    if proc.returncode != 0:
        detail = (proc.stderr or proc.stdout).strip()[-400:]
        errors.append(f"{label} exited {proc.returncode}: {detail}")
        return None
    try:
        return json.loads(proc.stdout)
    except ValueError as error:
        errors.append(f"{label} did not print JSON: {error}: {proc.stdout[:200]!r}")
        return None


# ── shared quality checks (RUP-C2.1 / RUP-C2.2) ─────────────────────────────────────────────


def _quality_checks(errors: list[str], *, mutation: bool) -> None:
    _expect_ok(
        "check-data-quality.py --check",
        _py("scripts/check-data-quality.py", "--check"),
        errors,
        contains=("data quality:", "clean"),
    )
    _expect_ok(
        "check-data-quality.py --self-test",
        _py("scripts/check-data-quality.py", "--self-test"),
        errors,
        contains=("self-test: all cases pass",),
    )
    model_proc = _py(
        "scripts/check-data-quality.py",
        "--read-model",
        "--fixture",
        str(QUALITY_FIXTURE),
    )
    model = _json_stdout("check-data-quality.py --read-model", model_proc, errors)
    if model is not None:
        measures = {row.get("key"): row for row in model.get("measures", [])}
        rule = measures.get("project_repo_url_not_null")
        if rule is None:
            errors.append("quality read model lacks project_repo_url_not_null")
        elif not (
            rule.get("kind") == "not_null"
            and rule.get("target_table") == "project"
            and rule.get("target_column") == "repo_url"
            and rule.get("value") == 2.0
            and rule.get("threshold_version") == 2
            and rule.get("comparison") == "lte"
            and rule.get("threshold_value") == 0.0
            and rule.get("breached") is True
        ):
            errors.append(f"quality measure mismatch: {rule}")
        systemic = measures.get("project_row_count_min")
        if systemic is None:
            errors.append("quality read model lacks project_row_count_min")
        elif not (
            systemic.get("kind") == "row_count"
            and systemic.get("systemic") is True
            and systemic.get("value") == 3.0
            and systemic.get("comparison") == "gte"
            and systemic.get("threshold_value") == 5.0
            and systemic.get("breached") is True
        ):
            errors.append(f"systemic quality measure mismatch: {systemic}")
        incidents = {row.get("id"): row for row in model.get("incidents", [])}
        inc1 = incidents.get("inc-1")
        if inc1 is None or not (
            inc1.get("rule_key") == "project_repo_url_not_null"
            and inc1.get("status") == "open"
            and inc1.get("kind") == "quality_breach"
            and (inc1.get("observed") or {}).get("value") == 2.0
            and (inc1.get("observed") or {}).get("threshold_version") == 2
        ):
            errors.append(f"open quality incident mismatch: {inc1}")
        inc2 = incidents.get("inc-2")
        if inc2 is None or not (
            inc2.get("rule_key") == "project_row_count_min"
            and inc2.get("status") == "closed"
            and inc2.get("systemic") is True
            and isinstance(inc2.get("kata_id"), str)
            and inc2.get("kata_id", "").strip()
            and isinstance(inc2.get("resolution"), str)
            and inc2.get("resolution", "").strip()
        ):
            errors.append(f"closed systemic incident mismatch: {inc2}")

    if mutation:
        # Copy the real fixture into a temp dir, change the rows and the matching recorded
        # incident values, and prove the real evaluator recomputes both measures from the rows.
        with tempfile.TemporaryDirectory(prefix="keybind3417-quality-") as tmp:
            fixture = json.loads(QUALITY_FIXTURE.read_text(encoding="utf-8"))
            fixture["records"]["project"].append({"id": "p4", "repo_url": None})
            for incident in fixture.get("incidents", []):
                if incident.get("rule_key") == "project_repo_url_not_null":
                    incident["observed"]["value"] = 3.0
                if incident.get("rule_key") == "project_row_count_min":
                    incident["observed"]["value"] = 4.0
            mutated = Path(tmp) / "quality_rules_mutated.json"
            mutated.write_text(json.dumps(fixture), encoding="utf-8")
            proc = _py(
                "scripts/check-data-quality.py",
                "--read-model",
                "--fixture",
                str(mutated),
            )
            mutated_model = _json_stdout(
                "check-data-quality.py --read-model (mutated temp fixture)", proc, errors
            )
            if mutated_model is not None:
                mutated_measures = {
                    row.get("key"): row for row in mutated_model.get("measures", [])
                }
                got_not_null = (mutated_measures.get("project_repo_url_not_null") or {}).get(
                    "value"
                )
                got_rows = (mutated_measures.get("project_row_count_min") or {}).get("value")
                if got_not_null != 3.0:
                    errors.append(
                        "mutated fixture not_null measure is "
                        f"{got_not_null!r}, expected 3.0 recomputed from the rows"
                    )
                if got_rows != 4.0:
                    errors.append(
                        "mutated fixture row_count measure is "
                        f"{got_rows!r}, expected 4.0 recomputed from the rows"
                    )


def check_c2_1(errors: list[str]) -> None:
    gov_check = _py("scripts/check-data-governance.py", "--check")
    _expect_ok(
        "check-data-governance.py --check",
        gov_check,
        errors,
        contains=("data governance:", "clean"),
    )
    read_proc = _py("scripts/check-data-governance.py", "--read-model")
    model = _json_stdout("check-data-governance.py --read-model", read_proc, errors)
    if model is not None:
        catalogue = json.loads(
            (ROOT / "docs/design/architecture/data-entities.json").read_text(
                encoding="utf-8"
            )
        )
        entities = catalogue.get("entities", [])
        coverage = model.get("coverage", {})
        if coverage.get("total") != len(entities):
            errors.append(
                f"coverage total {coverage.get('total')!r} != catalogued tables {len(entities)}"
            )
        if coverage.get("governed") != len(entities) or coverage.get("missing"):
            errors.append(f"coverage is not complete: {coverage}")
        if not (
            coverage.get("owned")
            == coverage.get("classified")
            == coverage.get("retained")
            == len(entities)
        ):
            errors.append(f"coverage counts disagree: {coverage}")
        for key in (
            "classifications",
            "retention_classes",
            "ownership_rows",
            "classification_assignments",
            "retention_policies",
        ):
            if not model.get(key):
                errors.append(f"governance read model lacks {key}")
    _expect_ok(
        "check-data-governance.py --self-test",
        _py("scripts/check-data-governance.py", "--self-test"),
        errors,
        contains=("self-test: all cases pass",),
    )

    missing_proc = _py(
        "scripts/check-data-governance.py",
        "--read-model",
        "--data",
        str(GOVERNANCE_FIXTURE),
        "--catalogue",
        str(CATALOGUE_MISSING),
    )
    missing_model = _json_stdout(
        "check-data-governance.py --read-model (fixture)", missing_proc, errors
    )
    if missing_model is not None:
        coverage = missing_model.get("coverage", {})
        expected_missing = {
            "missing_owner_fixture": ["owner"],
            "missing_classification_fixture": ["classification"],
            "missing_retention_fixture": ["retention_class"],
            "ungoverned_fixture": ["owner", "classification", "retention_class"],
        }
        missing = {
            item.get("table"): sorted(item.get("missing", []))
            for item in coverage.get("missing", [])
        }
        if coverage.get("total") != 5 or coverage.get("governed") != 1:
            errors.append(f"fixture coverage counts wrong: {coverage}")
        for table, fields in expected_missing.items():
            if missing.get(table) != sorted(fields):
                errors.append(
                    f"fixture table {table} missing {missing.get(table)}, expected {fields}"
                )
        if "governed_fixture" in missing:
            errors.append("the fully governed fixture table was named missing")

    _expect_refusal(
        "check-data-governance.py --check (ungoverned fixture)",
        _py(
            "scripts/check-data-governance.py",
            "--check",
            "--data",
            str(GOVERNANCE_FIXTURE),
            "--catalogue",
            str(CATALOGUE_MISSING),
        ),
        errors,
        contains=(
            "ungoverned_fixture",
            "missing_owner_fixture",
            "missing_classification_fixture",
            "missing_retention_fixture",
        ),
    )
    _expect_refusal(
        "check-data-governance.py --check (no enforcing path)",
        _py(
            "scripts/check-data-governance.py",
            "--check",
            "--data",
            str(GOVERNANCE_NO_PATH),
            "--catalogue",
            str(CATALOGUE_GOVERNED),
        ),
        errors,
        contains=("retention.fixture-no-path", "enforcing_path"),
    )
    with tempfile.TemporaryDirectory(prefix="keybind3417-gov-") as tmp:
        data = json.loads(GOVERNANCE_FIXTURE.read_text(encoding="utf-8"))
        data["retention_policies"].append(
            {
                "policy": "retention.fixture-missing-key",
                "subject_kind": "knowledge_class",
                "subject_name": "fixture_knowledge_class",
                "retention_class": "operational",
                "evidence": "apps/server/tests/prune.rs",
                "approval_state": "approved",
                "approved_by": "fixture-owner",
                "approved_at": "2026-12-16T00:00:00Z",
            }
        )
        missing_key = Path(tmp) / "no-path-key.json"
        missing_key.write_text(json.dumps(data), encoding="utf-8")
        _expect_refusal(
            "check-data-governance.py --check (missing enforcing_path key)",
            _py(
                "scripts/check-data-governance.py",
                "--check",
                "--data",
                str(missing_key),
                "--catalogue",
                str(CATALOGUE_GOVERNED),
            ),
            errors,
            contains=("retention.fixture-missing-key", "enforcing_path"),
        )
    _expect_ok(
        "check-data-governance.py --check (governed fixture)",
        _py(
            "scripts/check-data-governance.py",
            "--check",
            "--data",
            str(GOVERNANCE_FIXTURE),
            "--catalogue",
            str(CATALOGUE_GOVERNED),
        ),
        errors,
        contains=("1 tables, 1 governed",),
    )

    _quality_checks(errors, mutation=True)

    for args, label, needles in (
        (
            ("--check",),
            "check-data-architecture.py --check",
            ("data architecture:", "clean"),
        ),
        (
            ("--self-test",),
            "check-data-architecture.py --self-test",
            ("self-test: all cases pass",),
        ),
        (
            ("--wiring",),
            "check-data-architecture.py --wiring",
            ("wiring:",),
        ),
    ):
        _expect_ok(
            label,
            _py("scripts/check-data-architecture.py", *args),
            errors,
            contains=needles,
        )
    _expect_ok(
        "check-migration-ledger.py --check",
        _py("scripts/check-migration-ledger.py", "--check"),
        errors,
        contains=("check-migration-ledger:",),
    )
    _expect_ok(
        "check-registry-invariants.py --quiet",
        _py("scripts/check-registry-invariants.py", "--quiet"),
        errors,
    )
    # The governance actions are served operations in the mirrors (the registry itself was
    # just checked against the Rust source by check-registry-invariants).
    actions = json.loads(
        (ROOT / "docs/design/data/actions.json").read_text(encoding="utf-8")
    ).get("actions", [])
    lock = json.loads(
        (ROOT / "served-spec.lock.json").read_text(encoding="utf-8")
    ).get("operations", {})
    governance_actions = (
        "data.ownership_list",
        "data.classification_list",
        "data.retention_list",
        "data.quality_rule_list",
        "data.quality_rule_measure",
        "data.incident_list",
    )
    for name in governance_actions:
        if name not in actions:
            errors.append(f"docs/design/data/actions.json lacks {name}")
        if f"POST /api/actions/{name}/invocations" not in lock:
            errors.append(f"served-spec.lock.json lacks the {name} invocation route")


def check_c2_2(errors: list[str]) -> None:
    _quality_checks(errors, mutation=True)
    _expect_ok(
        "check-data-architecture.py --check",
        _py("scripts/check-data-architecture.py", "--check"),
        errors,
        contains=("data architecture:", "clean"),
    )
    _expect_ok(
        "check-migration-ledger.py --check",
        _py("scripts/check-migration-ledger.py", "--check"),
        errors,
        contains=("check-migration-ledger:",),
    )


def check_c2_3(errors: list[str]) -> None:
    _expect_ok(
        "check-registry-invariants.py --quiet",
        _py("scripts/check-registry-invariants.py", "--quiet"),
        errors,
    )
    _expect_ok(
        "check-data-architecture.py --check",
        _py("scripts/check-data-architecture.py", "--check"),
        errors,
        contains=("data architecture:", "clean"),
    )
    _expect_ok(
        "model-artefacts.py --check --project C2",
        _py("scripts/model-artefacts.py", "--check", "--project", "C2"),
        errors,
        contains=("check C2: ok",),
    )


def check_c2_4(errors: list[str]) -> None:
    _expect_ok(
        "check-master-data.py --check",
        _py("scripts/check-master-data.py", "--check"),
        errors,
        contains=("master data:", "clean"),
    )
    _expect_ok(
        "check-master-data.py --self-test",
        _py("scripts/check-master-data.py", "--self-test"),
        errors,
        contains=("self-test: all cases pass",),
    )
    read_proc = _py("scripts/check-master-data.py", "--read-model")
    model = _json_stdout("check-master-data.py --read-model", read_proc, errors)
    if model is not None:
        entities = model.get("entities", {})
        required = (
            "tenant",
            "app_user",
            "industry",
            "department",
            "position",
            "job_catalogue",
            "job_release",
            "portfolio",
            "programme",
            "project",
            "capability",
            "job_binding",
            "tool",
            "toolkit",
            "document",
            "gate_kind",
            "catalogue_entry",
            "commercial_price",
            "dependency_registry",
        )
        missing_entities = [name for name in required if name not in entities]
        if missing_entities:
            errors.append(f"master-data read model missing entities: {missing_entities}")
        for name, entry in entities.items():
            for field in ("canonical_key", "natural_key", "system_of_record", "owner"):
                if not str(entry.get(field, "")).strip():
                    errors.append(f"master entity {name} lacks {field}")
            if not isinstance(entry.get("system_of_record"), str):
                errors.append(f"master entity {name} names more than one system of record")
        matrix = model.get("source_of_truth_matrix", [])
        if len(matrix) < 10:
            errors.append(f"source-of-truth matrix has only {len(matrix)} rows")
        for row in matrix:
            if not (
                row.get("concern")
                and row.get("system_of_record")
                and row.get("consumer")
            ):
                errors.append(f"incomplete source-of-truth matrix row: {row}")

    base = json.loads(MASTER_DATA.read_text(encoding="utf-8"))
    with tempfile.TemporaryDirectory(prefix="keybind3417-mdm-") as tmp:
        tmpdir = Path(tmp)

        two = json.loads(json.dumps(base))
        for row in two["entities"]:
            if row.get("entity") == "project":
                row["system_of_record"] = ["conveyor", "github"]
        two_path = tmpdir / "two-systems.json"
        two_path.write_text(json.dumps(two), encoding="utf-8")
        _expect_refusal(
            "check-master-data.py --check (two systems of record)",
            _py("scripts/check-master-data.py", "--check", "--data", str(two_path)),
            errors,
            contains=("project", "conveyor", "github"),
        )

        crosswalk = json.loads(json.dumps(base))
        crosswalk["crosswalk"]["entries"] = [
            {
                "entity": "capability",
                "record_id": "cap-software",
                "system": "strata",
                "external_id": "pack:software:delivery@4",
                "source": "capability_knowledge.pack_ref",
                "match_rule": "pinned_reference",
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-15T00:00:00Z",
            },
            {
                "entity": "project",
                "record_id": "proj-conveyor",
                "system": "github",
                "external_id": "nonagenticai/conveyor#2784",
                "source": "development_project.issue_ref",
                "match_rule": "repo_issue_ref",
                "approval_state": "pending",
            },
        ]
        crosswalk_path = tmpdir / "crosswalk.json"
        crosswalk_path.write_text(json.dumps(crosswalk), encoding="utf-8")
        lookup_proc = _py(
            "scripts/check-master-data.py",
            "--lookup",
            "--entity",
            "capability",
            "--record-id",
            "cap-software",
            "--data",
            str(crosswalk_path),
        )
        looked_up = _json_stdout(
            "check-master-data.py --lookup (temp fixture)", lookup_proc, errors
        )
        if looked_up is not None and not (
            looked_up.get("system") == "strata"
            and looked_up.get("external_id") == "pack:software:delivery@4"
            and looked_up.get("source") == "capability_knowledge.pack_ref"
            and looked_up.get("approval_state") == "approved"
        ):
            errors.append(f"crosswalk lookup mismatch: {looked_up}")

        duplicate = json.loads(json.dumps(base))
        duplicate["crosswalk"]["entries"] = [
            {
                "entity": "document",
                "record_id": "doc-a",
                "system": "strata",
                "external_id": "store:shared-7",
                "source": "document.external_ref",
                "match_rule": "pinned_reference",
                "approval_state": "pending",
            },
            {
                "entity": "document",
                "record_id": "doc-b",
                "system": "strata",
                "external_id": "store:shared-7",
                "source": "document.external_ref",
                "match_rule": "pinned_reference",
                "approval_state": "pending",
            },
        ]
        dup_path = tmpdir / "duplicate.json"
        dup_path.write_text(json.dumps(duplicate), encoding="utf-8")
        before = hashlib.sha256(dup_path.read_bytes()).hexdigest()
        _expect_refusal(
            "check-master-data.py --reconcile (temp duplicate fixture)",
            _py(
                "scripts/check-master-data.py",
                "--reconcile",
                "--data",
                str(dup_path),
            ),
            errors,
            contains=(
                "unresolved",
                "strata",
                "store:shared-7",
                "document:doc-a",
                "document:doc-b",
            ),
        )
        if hashlib.sha256(dup_path.read_bytes()).hexdigest() != before:
            errors.append("check-master-data.py --reconcile mutated the fixture file")

        copied = json.loads(json.dumps(base))
        copied["crosswalk"]["entries"] = [
            {
                "entity": "document",
                "record_id": "doc-a",
                "system": "github",
                "external_id": "nonagenticai/conveyor#1",
                "source": "document.external_ref",
                "match_rule": "repo_issue_ref",
                "approval_state": "pending",
                "row": {"id": "copied external row"},
            }
        ]
        copied_path = tmpdir / "copied-row.json"
        copied_path.write_text(json.dumps(copied), encoding="utf-8")
        _expect_refusal(
            "check-master-data.py --check (copied external row)",
            _py("scripts/check-master-data.py", "--check", "--data", str(copied_path)),
            errors,
            contains=("copied row is refused",),
        )

    _expect_ok(
        "check-data-architecture.py --check",
        _py("scripts/check-data-architecture.py", "--check"),
        errors,
        contains=("data architecture:", "clean"),
    )
    _expect_ok(
        "check-migration-ledger.py --check",
        _py("scripts/check-migration-ledger.py", "--check"),
        errors,
        contains=("check-migration-ledger:",),
    )


def _write_c2_command_manifest(path: Path, doc: dict) -> list[str]:
    command_checks = [check for check in doc.get("check", []) if check.get("kind") == "command"]
    ids = [str(check.get("id")) for check in command_checks]
    lines = [
        "[project]",
        'key = "C2"',
        f"name = {json.dumps(doc['project'].get('name', 'C2'))}",
        f"gate = {json.dumps(doc['project'].get('gate', 'fixture gate'))}",
        f"gate_checks = {json.dumps(ids)}",
        "",
    ]
    for check in command_checks:
        lines.append("[[check]]")
        for key in ("id", "kind", "severity", "description", "command"):
            if key in check:
                lines.append(f"{key} = {json.dumps(check[key])}")
        lines.append("")
    path.write_text("\n".join(lines), encoding="utf-8")
    return ids


def check_c2_5(errors: list[str]) -> None:
    _expect_ok(
        "programme_hierarchy.py --record docs/design/data --check --issue-label C2",
        _py(
            "scripts/ci/programme_hierarchy.py",
            "--record",
            "docs/design/data",
            "--check",
            "--issue-label",
            "C2",
        ),
        errors,
        contains=("programme_hierarchy:",),
    )
    audit_proc = _py(
        "scripts/ci/programme_hierarchy.py",
        "--record",
        "docs/design/data",
        "--audit",
        "--issue-label",
        "C2",
        "--json",
    )
    audit = _json_stdout("programme_hierarchy.py --audit --json", audit_proc, errors)
    if audit is not None:
        tree = audit.get("tree", {})
        issues = {
            row.get("number"): row
            for row in tree.get("issues", [])
            if isinstance(row, dict)
        }
        for number in (2781, 2782, 2783, 2784, 2796):
            if number not in issues:
                errors.append(f"programme_hierarchy audit lacks C2 issue #{number}")
        row = issues.get(2796) or {}
        project = row.get("project") or {}
        meta = project.get("meta") or {}
        if project.get("key") != "C2":
            errors.append(f"#2796 resolves to project {project.get('key')!r}, expected C2")
        if meta.get("tranche") != 15:
            errors.append(f"C2 tranche is {meta.get('tranche')!r}, expected 15")
        if meta.get("track") != "maturity":
            errors.append(f"C2 track is {meta.get('track')!r}, expected maturity")
        if meta.get("plan") != C2_PLAN:
            errors.append(f"C2 plan is {meta.get('plan')!r}, expected {C2_PLAN!r}")
        if list(meta.get("issues") or []) != [2781, 2782, 2783, 2784, 2796]:
            errors.append(f"C2 meta.issues is {meta.get('issues')!r}")
        if row.get("gap_codes"):
            errors.append(f"#2796 carries hierarchy gaps: {row.get('gap_codes')}")

    _expect_ok(
        "verify-project.py --self-test",
        _py("scripts/verify-project.py", "--self-test"),
        errors,
        contains=("verify-project: self-test OK",),
    )

    doc = tomllib.loads(C2_MANIFEST.read_text(encoding="utf-8"))
    original_command_ids = [
        check.get("id")
        for check in doc.get("check", [])
        if check.get("kind") == "command"
    ]
    with tempfile.TemporaryDirectory(prefix="keybind3417-c2manifest-") as tmp:
        tmpdir = Path(tmp)
        manifest = tmpdir / "C2.toml"
        ids = _write_c2_command_manifest(manifest, doc)
        evidence_dir = tmpdir / "evidence"
        proc = _py(
            "scripts/verify-project.py",
            "--project",
            "C2",
            "--manifest",
            str(manifest),
            "--evidence-dir",
            str(evidence_dir),
            "--kind",
            "command",
        )
        if _expect_ok(
            "verify-project.py --project C2 --kind command (temp manifest)",
            proc,
            errors,
            contains=("C2: green",),
        ):
            receipt_path = evidence_dir / "C2.json"
            try:
                receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
            except (OSError, ValueError) as error:
                errors.append(f"verify-project receipt unreadable: {error}")
            else:
                if receipt.get("verdict") != "green":
                    errors.append(f"verify-project receipt verdict is {receipt.get('verdict')!r}")
                checks = receipt.get("checks", [])
                receipts = {row.get("id"): row for row in checks if isinstance(row, dict)}
                for check_id in ids:
                    row = receipts.get(check_id)
                    if row is None:
                        errors.append(f"verify-project receipt lacks check {check_id}")
                    elif row.get("result") != "pass":
                        errors.append(
                            f"verify-project check {check_id} result is {row.get('result')!r}"
                        )
        if ids != original_command_ids:
            errors.append(
                f"temp manifest check ids {ids} differ from the committed {original_command_ids}"
            )

    _expect_ok(
        "check-registers.py --check --only issue",
        _py("scripts/check-registers.py", "--check", "--only", "issue"),
        errors,
        contains=("check-registers: 0 finding(s)",),
    )


def check_c2_6(errors: list[str]) -> None:
    _expect_ok(
        "check-registry-invariants.py --quiet",
        _py("scripts/check-registry-invariants.py", "--quiet"),
        errors,
    )
    _expect_ok(
        "model-artefacts.py --check --project C2",
        _py("scripts/model-artefacts.py", "--check", "--project", "C2"),
        errors,
        contains=("check C2: ok",),
    )
    _expect_ok(
        "build-walk-coverage.py --check",
        _py("scripts/build-walk-coverage.py", "--check"),
        errors,
        contains=("absent 0",),
    )
    _expect_ok(
        "web_no_fixture.sh apps/web/src/screens/data_governance.rs",
        _run(
            [
                "bash",
                "scripts/ci/tests/web_no_fixture.sh",
                "apps/web/src/screens/data_governance.rs",
            ]
        ),
        errors,
        contains=("web_no_fixture: OK",),
    )


def check_c2_7(errors: list[str]) -> None:
    if shutil.which("node") is None:
        errors.append("node is required to parse the Playwright spec offline")
    else:
        _expect_ok(
            "node --check apps/web/e2e/keybind_gap_c2_data_governance.spec.ts",
            _run(
                [
                    "node",
                    "--check",
                    "apps/web/e2e/keybind_gap_c2_data_governance.spec.ts",
                ]
            ),
            errors,
        )
    _expect_ok(
        "build-walk-coverage.py --check",
        _py("scripts/build-walk-coverage.py", "--check"),
        errors,
        contains=("absent 0",),
    )
    _expect_ok(
        "web_no_fixture.sh apps/web/src/screens/data_governance.rs",
        _run(
            [
                "bash",
                "scripts/ci/tests/web_no_fixture.sh",
                "apps/web/src/screens/data_governance.rs",
            ]
        ),
        errors,
        contains=("web_no_fixture: OK",),
    )


def _signup_checks(errors: list[str]) -> None:
    _expect_ok(
        "check-migration-ledger.py --check",
        _py("scripts/check-migration-ledger.py", "--check"),
        errors,
        contains=("check-migration-ledger:",),
    )
    _expect_ok(
        "check-data-architecture.py --check",
        _py("scripts/check-data-architecture.py", "--check"),
        errors,
        contains=("data architecture:", "clean"),
    )
    _expect_ok(
        "check-data-architecture.py --self-test",
        _py("scripts/check-data-architecture.py", "--self-test"),
        errors,
        contains=("self-test: all cases pass",),
    )


def check_signup_1(errors: list[str]) -> None:
    _signup_checks(errors)


def check_signup_2(errors: list[str]) -> None:
    _signup_checks(errors)


def check_signup_3(errors: list[str]) -> None:
    _signup_checks(errors)


def check_signup_4(errors: list[str]) -> None:
    _signup_checks(errors)


CHECKS = {
    "RUP-C2.1": check_c2_1,
    "RUP-C2.2": check_c2_2,
    "RUP-C2.3": check_c2_3,
    "RUP-C2.4": check_c2_4,
    "RUP-C2.5": check_c2_5,
    "RUP-C2.6": check_c2_6,
    "RUP-C2.7": check_c2_7,
    "RUP-SIGNUP.1": check_signup_1,
    "RUP-SIGNUP.2": check_signup_2,
    "RUP-SIGNUP.3": check_signup_3,
    "RUP-SIGNUP.4": check_signup_4,
}


def main(argv: list[str]) -> int:
    if len(argv) != 1 or argv[0] not in CHECKS:
        print(
            "usage: execute_checks.py <" + "|".join(CHECKS) + ">",
            file=sys.stderr,
        )
        return 2
    errors: list[str] = []
    CHECKS[argv[0]](errors)
    for error in errors:
        print(
            f"keybind_gap_3417[{argv[0]}]: {error}",
            file=sys.stderr,
        )
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
