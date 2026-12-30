#!/usr/bin/env python3
"""Standing projects: the declaration and the tranche-exit rule for a project that stays open.

A standing project does not close with its tranche. The tranche exit judges it by its delivered
work packages instead of by its closure. Everything else a member owes still binds.

The declaration is `docs/plans/architecture/standing-projects.json`, reviewed in-tree data. It is
the only source: a manifest, a live `meta` field or an environment variable declares nothing. Each
row cites an owner decision, and the cited record must itself name the project as standing. A
missing, malformed or unrecorded declaration refuses every tranche exit.

The packages judged are the union of three sources:

  * the live `work_package` nodes of the project (snapshot `msp.json`);
  * the work packages in every approved, frozen scope baseline it has;
  * the work packages the A3 plan gives it, matched to a live node by id, else by exact title.

A package is DELIVERED unless the declaration lists it under `ongoing_packages`. Every delivered
package must be live and accepted, and must pass the ordinary acceptance rule that gate G3 applies
(`nine_gate_evaluator._accepted_wp_problems`), with evidence that names files. An ongoing package must be live and still open. No
delivered package at all is a refusal, never a vacuous pass.

This module judges only; it writes nothing and accepts nothing.
"""

from __future__ import annotations

import importlib.util
import json
import re
import uuid
from collections import Counter
from datetime import date
from functools import lru_cache
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = "standing-projects/v1"
DECLARATION = ROOT / "docs" / "plans" / "architecture" / "standing-projects.json"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
LABEL = "standing, not closed"
MISMATCH_LABEL = "declared standing, but the live row is not active"
OPEN_STATUSES = ("active",)
REGISTER_KINDS = ("risk", "issue", "assumption", "dependency")

_RECORD = re.compile(r"docs/plans/architecture/owner-decisions-(\d{4}-\d{2}-\d{2})\.md")
_TOP_FIELDS = {"schema", "projects"}
_PROJECT_FIELDS = {"key", "project_id", "tranche", "decision", "ongoing_packages"}
_DECISION_FIELDS = {"id", "date", "decided_by", "record"}
_PACKAGE_FIELDS = {"id", "title", "reason"}


class DeclarationError(ValueError):
    """The standing-project declaration cannot be trusted; the exit is refused."""


# ── the declaration ──────────────────────────────────────────────────────────────────────


def _unique_fields(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    row: dict[str, Any] = {}
    for name, value in pairs:
        if name in row:
            raise DeclarationError(f"the field {name!r} is given twice")
        row[name] = value
    return row


def _object(value: Any, fields: set[str], where: str) -> dict[str, Any]:
    if not isinstance(value, dict):
        raise DeclarationError(f"{where} is not an object")
    if set(value) != fields:
        missing = sorted(fields - set(value))
        unknown = sorted(set(value) - fields)
        raise DeclarationError(f"{where}: missing fields {missing}, unknown fields {unknown}")
    return value


def _text(value: Any, where: str) -> str:
    if not isinstance(value, str) or not value.strip() or value != value.strip():
        raise DeclarationError(f"{where} is not a non-empty trimmed string")
    return value


def _uuid(value: Any, where: str) -> str:
    text = _text(value, where)
    try:
        canonical = str(uuid.UUID(text))
    except ValueError:
        raise DeclarationError(f"{where} {text!r} is not a uuid") from None
    if canonical != text:
        raise DeclarationError(f"{where} {text!r} is not a canonical uuid")
    return text


def _check_decision(decision: dict[str, Any], project: str, root: Path, where: str) -> None:
    """The cited owner record exists, carries the same date and names this project as standing."""
    for field in sorted(_DECISION_FIELDS):
        _text(decision[field], f"{where} field {field}")
    try:
        date.fromisoformat(decision["date"])
    except ValueError:
        raise DeclarationError(f"{where} date {decision['date']!r} is not a date") from None
    match = _RECORD.fullmatch(decision["record"])
    if match is None:
        raise DeclarationError(f"{where} record is not an owner-decisions record path")
    if match.group(1) != decision["date"]:
        raise DeclarationError(f"{where} record is dated {match.group(1)}, not {decision['date']}")
    try:
        text = (root / decision["record"]).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        raise DeclarationError(f"{where} record {decision['record']} is not readable") from None
    rows = [line for line in text.splitlines() if line.startswith(f"| `{decision['id']}` |")]
    # The exact opening of the answer: a denial or another use of the word does not declare it.
    ruling = f"| `{decision['id']}` | `{project}` is a standing project: "
    if len(rows) != 1 or not rows[0].startswith(ruling):
        raise DeclarationError(
            f"{decision['record']} has no {decision['id']} row naming {project} as standing"
        )


def load_declaration(path: Path = DECLARATION, root: Path = ROOT) -> dict[str, dict[str, Any]]:
    """The declared standing projects by project key. Raises DeclarationError on any doubt."""
    try:
        document = json.loads(
            Path(path).read_text(encoding="utf-8"), object_pairs_hook=_unique_fields
        )
    except (OSError, UnicodeDecodeError) as error:
        raise DeclarationError(f"it is not readable ({type(error).__name__})") from None
    except json.JSONDecodeError as error:
        raise DeclarationError(f"it is not JSON (line {error.lineno})") from None
    _object(document, _TOP_FIELDS, "the document")
    if document["schema"] != SCHEMA:
        raise DeclarationError(f"schema is {document['schema']!r}, expected {SCHEMA!r}")
    if not isinstance(document["projects"], list):
        raise DeclarationError("projects is not a list")
    declared: dict[str, dict[str, Any]] = {}
    for index, row in enumerate(document["projects"]):
        where = f"project {index}"
        _object(row, _PROJECT_FIELDS, where)
        name = _text(row["key"], f"{where} name")
        if name in declared:
            raise DeclarationError(f"{name} is declared twice")
        _uuid(row["project_id"], f"{where} id")
        if type(row["tranche"]) is not int or row["tranche"] < 0:
            raise DeclarationError(f"{where} tranche is not a tranche number")
        _object(row["decision"], _DECISION_FIELDS, f"{where} decision")
        _check_decision(row["decision"], name, Path(root), f"{where} decision")
        if not isinstance(row["ongoing_packages"], list):
            raise DeclarationError(f"{where} ongoing_packages is not a list")
        seen: set[str] = set()
        for position, package in enumerate(row["ongoing_packages"]):
            at = f"{where} ongoing package {position}"
            _object(package, _PACKAGE_FIELDS, at)
            package_id = _uuid(package["id"], f"{at} id")
            _text(package["title"], f"{at} title")
            _text(package["reason"], f"{at} reason")
            if package_id in seen:
                raise DeclarationError(f"{at} {package_id} is listed twice")
            seen.add(package_id)
        declared[name] = row
    return declared


# ── the packages ─────────────────────────────────────────────────────────────────────────


def _rows(document: Any, name: str) -> list[dict[str, Any]]:
    rows = document.get(name) if isinstance(document, dict) else None
    return [row for row in rows if isinstance(row, dict)] if isinstance(rows, list) else []


def _is_package(node: dict[str, Any]) -> bool:
    return str(node.get("kind") or "").strip().lower() == "work_package"


def _name(node: dict[str, Any]) -> str:
    return f"{node.get('title') or 'untitled'} ({node.get('id')})"


def _baseline_packages(msp: Any, project_id: str) -> list[list[dict[str, Any]]]:
    """The work packages of each scope baseline approved by someone other than its taker.

    Every one counts, not only the newest: a later baseline cannot drop a package silently.
    """
    approved = [
        row
        for row in _rows(msp, "project_baselines")
        if str(row.get("project_id")) == project_id
        and row.get("kind") == "scope"
        and row.get("approved_by")
        and row.get("approved_by") != row.get("taken_by")
        and isinstance(row.get("snapshot"), dict)
        and row["snapshot"].get("frozen") is True
    ]
    return [
        [node for node in _rows(row["snapshot"], "wbs") if _is_package(node)] for row in approved
    ]


def _plan_packages(plan: Any, project: str) -> list[dict[str, Any]] | None:
    """The plan's work packages for the project, or None when the plan has no such project."""
    if not any(row.get("key") == project for row in _rows(plan, "projects")):
        return None
    return [
        node
        for node in _rows(plan, "wbs_nodes")
        if node.get("project_key") == project and _is_package(node)
    ]


def classify_packages(
    entry: dict[str, Any], msp: Any, plan: Any
) -> tuple[list[dict[str, Any]], list[dict[str, Any]], list[str]]:
    """`(delivered, ongoing, problems)` for one declared project; both lists hold live nodes."""
    project_id = entry["project_id"]
    problems: list[str] = []
    live = {
        str(node.get("id")): node
        for node in _rows(msp, "wbs_nodes")
        if str(node.get("project_id")) == project_id and _is_package(node)
    }
    counts = Counter(str(node.get("id")) for node in _rows(msp, "wbs_nodes"))
    for node_id in sorted(live):
        if counts[node_id] > 1:
            problems.append(f"package id {node_id} is on {counts[node_id]} live rows")
    baselines = _baseline_packages(msp, project_id)
    if not baselines:
        problems.append("no approved, frozen scope baseline to decide the delivered packages from")
    if not all(baselines):
        problems.append("an approved scope baseline names no work package")
    baselined = {str(node.get("id")): node for baseline in baselines for node in baseline}
    for node_id, node in sorted(baselined.items()):
        if node_id not in live:
            problems.append(f"scope baseline package {_name(node)} has no live row")
    planned = _plan_packages(plan, entry["key"])
    if planned is None:
        problems.append("the plan has no row for the project")
    for node in planned or []:
        if str(node.get("id")) in live:
            continue
        titled = [row for row in live.values() if row.get("title") == node.get("title")]
        if len(titled) != 1:
            problems.append(f"plan package {_name(node)} matches {len(titled)} live rows")
    ongoing: list[dict[str, Any]] = []
    for package in entry["ongoing_packages"]:
        node = live.get(package["id"])
        if node is None:
            problems.append(f"declared ongoing package {package['id']} has no live row")
            continue
        if node.get("title") != package["title"]:
            problems.append(f"declared ongoing package {package['id']} has another live title")
        if node.get("status") != "open":
            problems.append(
                f"declared ongoing package {_name(node)} is {node.get('status')!r}, not open"
            )
        ongoing.append(node)
    listed = {package["id"] for package in entry["ongoing_packages"]}
    delivered = [node for node_id, node in sorted(live.items()) if node_id not in listed]
    return delivered, ongoing, problems


# ── the member verdict ───────────────────────────────────────────────────────────────────


@lru_cache(maxsize=None)
def _module(relative: str, name: str) -> Any:
    """Load an existing checker by path; its rules are composed here, never copied."""
    spec = importlib.util.spec_from_file_location(name, ROOT / relative)
    if spec is None or spec.loader is None:
        raise ImportError(relative)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def _evaluator() -> Any:
    return _module("scripts/ci/nine_gate_evaluator.py", "standing_nine_gate_evaluator")


def _verifier() -> Any:
    return _module("scripts/verify-project.py", "standing_verify_project")


def _read(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def _acceptance_problems(
    delivered: list[dict[str, Any]], entry: dict[str, Any], work: Any, repo_root: Path
) -> list[str]:
    problems = [
        f"delivered package {_name(node)} is {node.get('status')!r}, neither accepted nor "
        "declared ongoing"
        for node in delivered
        if node.get("status") != "accepted"
    ]
    projects = {"projects": [{"id": entry["project_id"], "key": entry["key"]}]}
    # The rule takes its packages from the first argument, and since #4543 from the second.
    nodes = {"wbs_nodes": delivered}
    found = _evaluator()._accepted_wp_problems(
        nodes, nodes, projects, work, repo_root, entry["key"]
    )
    # #4543 splits the result into (failures, unknowns); an unknown is not verified evidence.
    for part in found if isinstance(found, tuple) else (found,):
        problems += part
    # The ordinary rule accepts any existing path, so "." or a directory would pass as evidence.
    for node in delivered:
        for value in _evaluator()._evidence_values(node.get("evidence")):
            if (repo_root / value).is_dir():
                problems.append(f"package {_name(node)}: evidence {value!r} is a directory")
    return problems


def _register_problems(msp: Any, project_id: str) -> list[str]:
    is_live = _evaluator()._register_row_is_live
    kinds = {
        row.get("kind")
        for row in _rows(msp, "register_items")
        if str(row.get("project_id")) == project_id and is_live(row)
    }
    missing = [kind for kind in REGISTER_KINDS if kind not in kinds]
    return [f"no live register row of kind {', '.join(missing)}"] if missing else []


def _verifier_problems(snapshot: Path, project: str) -> list[str]:
    """The open-P0 and benefit checks every other member's acceptance uses."""
    verifier = _verifier()
    record = verifier.Snapshot(Path(snapshot))
    problems = []
    for label, check in (
        ("open P0", verifier.check_product_findings),
        ("benefit", verifier.check_benefit_measurement),
    ):
        passed, detail = check(record, project, {})
        if not passed:
            problems.append(f"{label}: {detail}")
    return problems


def judge(
    entry: dict[str, Any],
    project: dict[str, Any],
    snapshot: Path | None,
    *,
    plan_path: Path = PLAN,
    repo_root: Path = ROOT,
) -> dict[str, Any]:
    """Judge one declared standing project. Anything unreadable is a problem, never a pass."""
    problems: list[str] = []
    delivered: list[dict[str, Any]] = []
    ongoing: list[dict[str, Any]] = []
    if str(project.get("id")) != entry["project_id"]:
        problems.append("the live project id differs from the declaration")
    if project.get("status") not in OPEN_STATUSES:
        problems.append("the live row is not active, so it does not match the declaration")
    if snapshot is None:
        problems.append("no snapshot directory to read the work packages from")
    else:
        try:
            msp, work = _read(Path(snapshot) / "msp.json"), _read(Path(snapshot) / "work.json")
            delivered, ongoing, found = classify_packages(entry, msp, _read(Path(plan_path)))
            problems += found
            if not delivered:
                problems.append("no delivered work package")
            problems += _acceptance_problems(delivered, entry, work, Path(repo_root))
            problems += _register_problems(msp, entry["project_id"])
            problems += _verifier_problems(Path(snapshot), entry["key"])
        except (Exception, SystemExit) as error:  # noqa: BLE001 — unreadable input refuses
            problems.append(f"a standing check could not run: {type(error).__name__}")
    return {
        "label": LABEL if project.get("status") in OPEN_STATUSES else MISMATCH_LABEL,
        "decision": entry["decision"]["id"],
        "delivered": [str(node.get("id")) for node in delivered],
        "ongoing": [str(node.get("id")) for node in ongoing],
        "ongoing_titles": [str(node.get("title")) for node in ongoing],
        "problems": problems,
    }
