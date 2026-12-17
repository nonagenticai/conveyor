#!/usr/bin/env python3
"""The M2 full-capability-design gate as an executable instrument.

`acceptance/programme/M2.toml` declares the project's gate from
`docs/plans/merqi/M0/briefs/M2-target-architecture.md` (Acceptance):

    M2 is accepted when one live architecture contract and its typed artefacts exist for the
    whole merqi capability; every capability screen reuses an existing destination; the four
    input repositories stay read-only; a fresh agent has validated the design before the
    owner's implementation decision

This script binds every clause of that gate to named executable checks/actions and the
checked-in snapshot and output records that prove it:

  * "one live architecture contract and its typed artefacts exist for the whole merqi
    capability" — the brief's M2.1 (architecture-design.md sections and contract
    version/approval) and M2.2 (the modelling-skills gate) checks, the offline coverage check
    `scripts/ci/check-m2-coverage.py` (183 M1 rows, one family owner and one destination), and
    the snapshot record: the M2 delivery contract is `live`, approved by an actor distinct from
    its requester, and names the flows, aggregates, actions, modules, integrations, tools,
    licence gates and budget; the approved matrix, diagram and catalog artefacts carry
    document ids published as M2 outputs and at least one rendered artefact instance is
    published;
  * "every capability screen reuses an existing destination" — the brief's M2.3 check
    (client-surface-map.md: one row per capability screen, an existing apps/web or walk
    destination, no new walk room);
  * "the four input repositories stay read-only" — the brief's M2.4 check
    (dependency-decisions.md: sales, marketing, growth and Twenty are read-only inputs; a
    reopen needs a measured M1 case and a recorded decision);
  * "a fresh agent has validated the design before the owner's implementation decision" — the
    brief's M2.5 check (design-validation.md records the independent verifier's PASS verdict
    and evidence and the owner's implementation decision following it, written by no session).

`--self-test` runs every bound command offline against the snapshot (no cargo, no network)
and exits 0 only when every clause is mapped and every check passes. The manifest binds this
check into `gate_checks`.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "M2.toml"
CHECK_ID = "M2-design-gate"
PROJECT_KEY = "M2"
PROJECT_ID = "01a260f9-567f-7bf9-a803-d62df315f434"
CONTRACT_ID = "01a26100-44bd-70f7-bd43-3d1701600ed8"
COVERAGE_CHECK = "scripts/ci/check-m2-coverage.py"
DESIGN_VALIDATION = "docs/plans/merqi/M2/design-validation.md"

#: the manifest gate, clause by clause, and the executable checks/records bound to each.
CLAUSES: dict[str, tuple[str, ...]] = {
    "M2 is accepted when one live architecture contract and its typed artefacts exist for "
    "the whole merqi capability": (
        "check:M2.1",
        "check:M2.2",
        "script:" + COVERAGE_CHECK,
        "snapshot:architecture",
    ),
    "every capability screen reuses an existing destination": ("check:M2.3",),
    "the four input repositories stay read-only": ("check:M2.4",),
    "a fresh agent has validated the design before the owner's implementation decision": (
        "check:M2.5",
        "doc:" + DESIGN_VALIDATION,
    ),
}

CONTRACT_SECTIONS = (
    "flows",
    "aggregates",
    "actions",
    "modules",
    "integrations",
    "tools",
    "licence_gates",
    "budget",
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def snapshot_dir() -> Path:
    raw = os.environ.get("VERIFY_SNAPSHOT")
    return Path(raw) if raw else ROOT / "docs" / "design" / "data"


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"m2-design-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"m2-design-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def outputs_index(snapshot: Path) -> list[dict]:
    path = snapshot.parent / "docs" / "outputs.js"
    text = read_text(path)
    start, end = text.find("{"), text.rfind("}")
    return json.loads(text[start : end + 1]).get("outputs", [])


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(f"m2-design-gate: {message}")


def run_command(argv: list[str], label: str, snapshot: Path) -> None:
    env = dict(os.environ)
    env.update(
        {
            "VERIFY_PROJECT": PROJECT_KEY,
            "VERIFY_SNAPSHOT": str(snapshot),
            "VERIFY_ROOT": str(ROOT),
        }
    )
    completed = subprocess.run(
        argv,
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    require(
        completed.returncode == 0,
        f"{label} exited {completed.returncode}: "
        f"{(completed.stderr or completed.stdout).strip()[:400]}",
    )


def run_manifest_check(row: dict, snapshot: Path) -> None:
    command = str(row.get("command") or "")
    require(command, f"manifest check {row.get('id')!r} has no command")
    env = dict(os.environ)
    env.update(
        {
            "VERIFY_PROJECT": PROJECT_KEY,
            "VERIFY_SNAPSHOT": str(snapshot),
            "VERIFY_ROOT": str(ROOT),
        }
    )
    completed = subprocess.run(
        command,
        shell=True,
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=300,
    )
    require(
        completed.returncode == 0,
        f"manifest check {row.get('id')!r} exited {completed.returncode}: "
        f"{(completed.stderr or completed.stdout).strip()[:400]}",
    )


def check_snapshot(snapshot: Path) -> None:
    programme = json.loads(read_text(snapshot / "programme.json"))
    row = next(
        (p for p in programme.get("projects", []) if p.get("key") == PROJECT_KEY),
        None,
    )
    require(row is not None, f"the snapshot has no {PROJECT_KEY} row ({snapshot})")
    require(row.get("id") == PROJECT_ID, f"{PROJECT_KEY} row id is {row.get('id')!r}")

    architecture = json.loads(read_text(snapshot / "architecture.json"))
    contracts = [
        c for c in architecture.get("contracts", []) if c.get("project_id") == PROJECT_ID
    ]
    require(len(contracts) == 1, f"the snapshot carries {len(contracts)} M2 contract(s)")
    contract = contracts[0]
    require(contract.get("id") == CONTRACT_ID, f"M2 contract id is {contract.get('id')!r}")
    require(contract.get("status") == "live", f"M2 contract status is {contract.get('status')!r}, not live")
    require(contract.get("approval_id"), "the M2 contract carries no approval id")
    approved_by = contract.get("approved_by")
    requested_by = contract.get("requested_by")
    require(approved_by, "the M2 contract records no approver")
    require(
        approved_by != requested_by,
        "the M2 contract approver is its own requester",
    )
    body = contract.get("body") or {}
    for section in CONTRACT_SECTIONS:
        require(body.get(section), f"the M2 contract body lacks the {section!r} section")
    require(
        len(body.get("flows") or []) >= 5,
        "the M2 contract body names fewer than the five capability flows",
    )

    approved = [
        a
        for a in architecture.get("artifacts", [])
        if a.get("project_id") == PROJECT_ID and a.get("status") == "approved"
    ]
    kinds = {a.get("artifact_kind") for a in approved}
    require(
        {"matrix", "diagram", "catalog"} <= kinds,
        f"the M2 approved typed artefacts lack matrix/diagram/catalog: {sorted(k for k in kinds if k)}",
    )
    outputs = outputs_index(snapshot)
    m2_outputs = [
        o
        for o in outputs
        if o.get("project_key") == PROJECT_KEY or o.get("project_id") == PROJECT_ID
    ]
    require(m2_outputs, "the outputs index carries no M2 output")
    published = {o.get("id") for o in m2_outputs}
    for art in approved:
        document = art.get("document_id")
        require(
            document,
            f"approved M2 artefact {art.get('id')} carries no document id",
        )
        require(
            document in published,
            f"approved M2 artefact {art.get('id')} document {document} is not published as an M2 output",
        )
    require(
        any(str(o.get("category")) == "architecture-artifact-instance" for o in m2_outputs),
        "the M2 outputs carry no rendered architecture artefact instance",
    )


def check_design_validation() -> None:
    text = " ".join(read_text(ROOT / DESIGN_VALIDATION).split())
    require("PASS (YES)" in text, f"{DESIGN_VALIDATION} records no PASS verdict")
    require("validator-deep" in text, f"{DESIGN_VALIDATION} does not name the fresh verifier")
    require(
        "owner's D6 implementation decision follows this verdict" in text,
        f"{DESIGN_VALIDATION} does not record the owner's implementation decision following the verdict",
    )
    require(
        "no session writes it" in text,
        f"{DESIGN_VALIDATION} does not record that no session writes the owner's decision",
    )


def self_test() -> None:
    declared = manifest()
    project = declared.get("project", {})
    require(project.get("key") == PROJECT_KEY, f"the manifest does not declare key {PROJECT_KEY}")
    clauses = manifest_clauses()
    require(
        clauses == list(CLAUSES),
        f"the manifest gate clauses do not match this check's map: {clauses!r}",
    )
    checks = {str(row.get("id")): row for row in declared.get("check", [])}
    require(CHECK_ID in checks, f"the manifest has no check row {CHECK_ID!r}")
    if not (
        str(checks[CHECK_ID].get("kind")) == "command"
        and "scripts/check-m2-design-gate.py" in str(checks[CHECK_ID].get("command"))
        and "--self-test" in str(checks[CHECK_ID].get("command"))
    ):
        raise SystemExit(
            f"m2-design-gate: {CHECK_ID} is not a command check running "
            "scripts/check-m2-design-gate.py --self-test"
        )
    gate_checks = project.get("gate_checks") or []
    require(CHECK_ID in gate_checks, f"gate_checks does not name {CHECK_ID!r}")
    for identifier in gate_checks:
        require(str(identifier) in checks, f"gate_checks names unknown check {identifier!r}")

    snapshot = snapshot_dir()
    for clause, bindings in CLAUSES.items():
        require(bindings, f"clause {clause!r} maps to no executable check")
        for binding in bindings:
            kind, _, name = binding.partition(":")
            if kind == "check":
                require(name in checks, f"clause {clause!r} binds missing check {name!r}")
                run_manifest_check(checks[name], snapshot)
            elif kind == "script":
                require((ROOT / name).is_file(), f"clause {clause!r}: script {name} is missing")
                run_command([sys.executable, "-I", str(ROOT / name)], name, snapshot)
            elif kind == "doc":
                require((ROOT / name).is_file(), f"clause {clause!r}: doc {name} is missing")
            elif kind == "snapshot":
                check_snapshot(snapshot)
                if name == "architecture":
                    pass
            else:
                raise SystemExit(f"m2-design-gate: unknown binding kind {kind!r}")
    check_design_validation()
    print(
        "ok: M2-design-gate — "
        f"{len(clauses)} clauses mapped to "
        f"{sum(len(v) for v in CLAUSES.values())} bound checks/records "
        f"({', '.join(sorted(k for k in checks if k.startswith('M2')))}); "
        "live delivery contract, approved typed artefacts and published renders verified"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if not args.self_test:
        parser.error("choose --self-test")
    self_test()
    return 0


if __name__ == "__main__":
    sys.exit(main())
