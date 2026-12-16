#!/usr/bin/env python3
"""The WEBSITE-PROSPECTS prospect-pipeline gate as an executable instrument.

`acceptance/programme/WEBSITE-PROSPECTS.toml` declares the gate:

    The website-prospects CRM project holds its intake cards on its board; it publishes its
    prospect-pipeline epic; it carries its tranche-14 accepted decision record

This script binds every clause of that gate to the checked-in snapshot records, outputs
index and decision record that prove it.

Modes:
  --self-test  assert every manifest gate clause maps to the snapshot row, board cards,
               published epic output and decision record, and the manifest binds this check
               (no cargo, no network).

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import json
import os
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "WEBSITE-PROSPECTS.toml"
CHECK_ID = "WEBSITE-PROSPECTS-capability-gate"
PROJECT_ID = "01a260ea-fd7a-7009-ae83-c715ac36d787"
DECISION = "docs/decisions/0039-website-prospects-decision-record.md"
INTAKE_CARD = "Prospect intake on the website qualifies and converts inbound prospects"
EPIC_ID = "01a2759c-7411-7649-a805-2b907fe2e422"

#: the manifest gate, clause by clause.
CLAUSES = (
    "The website-prospects CRM project holds its intake cards on its board",
    "it publishes its prospect-pipeline epic",
    "it carries its tranche-14 accepted decision record",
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
        raise SystemExit(f"website-prospects-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(
            f"website-prospects-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}"
        )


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
        raise SystemExit(f"website-prospects-gate: {message}")


def self_test() -> None:
    declared = manifest()
    project = declared.get("project", {})
    require(
        project.get("key") == "WEBSITE-PROSPECTS",
        "the manifest does not declare key WEBSITE-PROSPECTS",
    )
    clauses = manifest_clauses()
    require(
        clauses == list(CLAUSES),
        f"the manifest gate clauses do not match this check's map: {clauses!r}",
    )
    check_ids = {str(row.get("id")) for row in declared.get("check", [])}
    require(CHECK_ID in check_ids, f"the manifest has no check row {CHECK_ID!r}")
    require(
        CHECK_ID in (project.get("gate_checks") or []),
        f"gate_checks does not name {CHECK_ID!r}",
    )

    snapshot = snapshot_dir()
    programme = json.loads(read_text(snapshot / "programme.json"))
    row = next(
        (p for p in programme.get("projects", []) if p.get("key") == "WEBSITE-PROSPECTS"),
        None,
    )
    require(row is not None, f"the snapshot has no WEBSITE-PROSPECTS row ({snapshot})")
    require(row.get("id") == PROJECT_ID, f"WEBSITE-PROSPECTS row id is {row.get('id')!r}")
    require(row.get("status") == "active", f"WEBSITE-PROSPECTS status is {row.get('status')!r}, not active")
    require(
        row.get("project_type_code") == "crm",
        f"WEBSITE-PROSPECTS project type is {row.get('project_type_code')!r}, not crm",
    )
    meta = row.get("meta") or {}
    require(meta.get("tranche") == 14, f"WEBSITE-PROSPECTS tranche is {meta.get('tranche')!r}, not 14")

    work = json.loads(read_text(snapshot / "work.json"))
    boards = {b.get("id") for b in work.get("boards", []) if b.get("project_id") == PROJECT_ID}
    require(boards, "the snapshot carries no board for WEBSITE-PROSPECTS")
    cards = [c for c in work.get("cards", []) if c.get("board_id") in boards]
    names = [str(c.get("name") or "") for c in cards]
    require(len(cards) >= 10, f"the WEBSITE-PROSPECTS board holds {len(cards)} cards, expected its intake set")
    require(INTAKE_CARD in names, "the WEBSITE-PROSPECTS board carries no prospect-intake card")

    outputs = outputs_index(snapshot)
    epics = [
        o
        for o in outputs
        if (o.get("project_id") == PROJECT_ID or o.get("project_key") == "WEBSITE-PROSPECTS")
        and str(o.get("category")) == "epic"
    ]
    require(epics, "WEBSITE-PROSPECTS publishes no epic output")
    require(
        any(o.get("id") == EPIC_ID for o in epics),
        "the WEBSITE-PROSPECTS epic output id is not the published prospect-pipeline epic",
    )
    require(
        any("prospect pipeline" in str(o.get("title") or "").lower() for o in epics),
        "the WEBSITE-PROSPECTS epic output is not the prospect pipeline",
    )

    decision_text = read_text(ROOT / DECISION)
    require("**Status:** Accepted" in decision_text, f"{DECISION} is not accepted")
    require(PROJECT_ID in decision_text, f"{DECISION} does not name the project id")
    require("tranche 14" in decision_text, f"{DECISION} does not record tranche 14")
    require("14 intake cards" in decision_text, f"{DECISION} does not record the intake cards")
    print(
        f"ok: WEBSITE-PROSPECTS gate — {len(clauses)} clauses, "
        f"{len(cards)} intake cards, epic {EPIC_ID}, accepted decision record"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if not args.self_test:
        parser.error("choose --self-test")
    self_test()
    return 0


if __name__ == "__main__":
    sys.exit(main())
