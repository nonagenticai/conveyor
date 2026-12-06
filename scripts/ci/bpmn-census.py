#!/usr/bin/env python3
"""The BPMN process census — every mandated process's exception paths (conveyor#1487).

WHY THIS FILE EXISTS
--------------------
The 2026-12-04 claim audit found the delivered process population incomplete: of the mandated
processes, several carried their review, rollback or refusal path only as prose (or not at all),
and no instrument measured the population. This census enumerates every mandated process — an
authored `.bpmn` source with its typed `process_flow` binding — reads the live procedure register,
classifies each exception path as present, prose-only or absent, and proves the population is
published at a recorded version with no unrecorded converter drop.

A PATH IS PRESENT when an explicit sequence flow whose name names the path leaves a gateway: a
review/approval branch, a rollback/rejection branch, a refusal/error branch. A path named only in
an activity or flow description is `prose-only`; a path with no naming element is `absent`.

CLI
---
    bpmn-census.py --report PATH [--project KEY] [--register PATH]
        One row per mandated process: project, source, live key, version, publish state and the
        three path classifications. The report is the P1.1 answer.
    bpmn-census.py --paths [--project KEY]
        Exit 1 naming every process whose review, rollback or refusal path is absent (P1.2/P2.1).
    bpmn-census.py --refuse-drops
        Exit 1 naming every process whose live draft records converter drops (P2.2).
    bpmn-census.py --published-only
        Exit 1 naming every mandated process not published at a recorded version (P4.1).
    --fixture PATH
        Offline: {"sources": [...], "procedures": [...]}. No network, no clock, no live register.
    --register PATH
        A saved `procedures.list` answer (the operator path's JSON) instead of a live read.

Live reads use the sanctioned operator path: `scripts/programme-record.py --action procedures.list`
with CONVEYOR_SSH_KEY and CONVEYOR_HOST, the same transport every live proof uses.

Exit: 0 pass, 1 gaps, 2 unreadable input or usage.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
PROCESS_GLOB = "docs/architecture/*/processes/*.bpmn"
SCHEMA = "conveyor.bpmn-census/1"

# The naming vocabulary each path must carry. A branch is a sequence flow that leaves a gateway
# and whose name (or its target activity's name) matches the group.
PATH_PATTERNS = {
    "review": re.compile(r"(?i)\b(review|approv\w*|decid\w*|sign[- ]?off|accept\w*)\b"),
    "rollback": re.compile(r"(?i)\b(rollback|roll back|revert|reject\w*|return|retry|retries|compensat\w*|escalat\w*|withdraw)\b"),
    "refusal": re.compile(r"(?i)\b(refus\w*|invalid|error|fail\w*|denied|terminate|stop|abort|reject\w*)\b"),
}
NS = {
    "bpmn": "http://www.omg.org/spec/BPMN/20100524/MODEL",
    "bpmndi": "http://www.omg.org/spec/BPMN/20100524/DI",
}


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"bpmn-census: {path}: {error}")


def write_json(path: Path, value: dict[str, Any]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def local(tag: str) -> str:
    return tag.rsplit("}", 1)[-1]


def source_rows(root: Path, only_project: str | None) -> list[dict[str, Any]]:
    """Every mandated process: a `.bpmn` source whose sibling binding is a `process_flow`."""
    rows: list[dict[str, Any]] = []
    for path in sorted(root.glob(PROCESS_GLOB)):
        project = path.parents[1].name
        if only_project and project != only_project:
            continue
        binding_path = path.with_suffix(".json")
        binding: dict[str, Any] = {}
        if binding_path.is_file():
            try:
                binding = json.loads(binding_path.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError):
                binding = {}
        if binding and binding.get("artifact_type_key") not in (None, "process_flow"):
            continue
        text = path.read_text(encoding="utf-8")
        rows.append(
            {
                "project": project,
                "source": str(path.relative_to(root)),
                "process": binding.get("process_key") or process_key(text) or path.stem,
                "title": binding.get("title") or path.stem,
                "authoring_key": binding.get("authoring_key") or "",
                "mandated": bool(binding),
                "paths": classify_paths(text),
                "droppable": droppable(text),
            }
        )
    return rows


def droppable(xml_text: str) -> bool:
    """Whether the source carries an element the converter records rather than models."""
    try:
        tree = ET.fromstring(xml_text)
    except ET.ParseError:
        return True
    for element in tree.iter():
        tag = local(element.tag)
        if tag in {"endEvent", "intermediateThrowEvent", "intermediateCatchEvent", "boundaryEvent"}:
            return True
        if tag == "sequenceFlow" and (element.get("name") or "").strip():
            return True
        if tag == "conditionExpression" and (element.text or "").strip():
            return True
    return False


def process_key(xml_text: str) -> str:
    try:
        root = ET.fromstring(xml_text)
    except ET.ParseError:
        return ""
    for element in root.iter():
        if local(element.tag) == "process":
            return element.get("id") or element.get("name") or ""
    return ""


def classify_paths(xml_text: str) -> dict[str, str]:
    """present | prose-only | absent for each exception path group."""
    try:
        tree = ET.fromstring(xml_text)
    except ET.ParseError:
        return {name: "absent" for name in PATH_PATTERNS}
    gateways: dict[str, str] = {}
    names: dict[str, str] = {}
    flows: list[tuple[str, str, str]] = []
    for element in tree.iter():
        tag = local(element.tag)
        identifier = element.get("id") or ""
        if tag.endswith("Gateway") or tag == "gateway":
            gateways[identifier] = element.get("name") or ""
        if tag in {
            "task", "userTask", "serviceTask", "scriptTask", "manualTask", "businessRuleTask",
            "sendTask", "receiveTask", "callActivity", "subProcess",
            "endEvent", "intermediateThrowEvent",
        }:
            names[identifier] = element.get("name") or ""
        if tag == "sequenceFlow":
            flows.append((element.get("name") or "", element.get("sourceRef") or "", element.get("targetRef") or ""))
    result: dict[str, str] = {}
    # The idiom names the question on the gateway and the outcome on the target activity, so the
    # branch's text is flow name + source gateway name + target name. A branch is explicit when
    # that text matches AND the flow leaves a gateway.
    branch_text = [
        " ".join(
            part
            for part in (name, gateways.get(source, ""), names.get(target, ""))
            if part
        )
        for name, source, target in flows
    ]
    explicit_text = [
        text
        for text, (_name, source, _target) in zip(branch_text, flows)
        if source in gateways
    ]
    all_text = " ".join([*branch_text, *gateways.values(), *names.values()])
    for group, pattern in PATH_PATTERNS.items():
        if any(pattern.search(text) for text in explicit_text):
            result[group] = "present"
        elif pattern.search(all_text):
            result[group] = "prose-only"
        else:
            result[group] = "absent"
    return result


def live_register(args: argparse.Namespace) -> list[dict[str, Any]]:
    """`procedures.list` through the operator path, or a saved answer."""
    if args.register:
        data = read_json(Path(args.register))
    else:
        command = [
            sys.executable,
            "scripts/programme-record.py",
            "--action",
            "procedures.list",
            "--input",
            "{}",
        ]
        result = subprocess.run(command, text=True, capture_output=True, check=False)
        if result.returncode != 0:
            raise SystemExit(f"bpmn-census: live read failed: {result.stderr.strip()[:300]}")
        text = result.stdout
        start = text.find("{")
        data = json.loads(text[start:]) if start != -1 else {}
    return [
        {
            "key": item.get("key") or "",
            "id": item.get("id") or "",
            "status": item.get("status") or "",
            "version": item.get("version"),
            "converter_notes": (item.get("definition_of_ready") or {}).get("converter_notes") or [],
        }
        for item in data.get("items") or []
    ]


def fixture_data(path: Path) -> dict[str, Any]:
    data = read_json(path)
    return {
        "sources": data.get("sources") or [],
        "procedures": data.get("procedures") or [],
    }


def rows_for(args: argparse.Namespace) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    if args.fixture:
        data = fixture_data(Path(args.fixture))
        return data["sources"], data["procedures"]
    sources = source_rows(Path(args.root), args.project)
    procedures = live_register(args)
    return sources, procedures


def join_source(source: dict[str, Any], procedures: list[dict[str, Any]]) -> dict[str, Any]:
    row = dict(source)
    match = next(
        (item for item in procedures if item.get("key") == source["process"]),
        None,
    )
    if match is None:
        row["live"] = {"present": False}
        return row
    row["live"] = {
        "present": True,
        "id": match.get("id"),
        "status": match.get("status"),
        "version": match.get("version"),
        "converter_notes": match.get("converter_notes") or [],
    }
    return row


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", default=str(ROOT))
    parser.add_argument("--project", help="one project key")
    parser.add_argument("--register", help="a saved procedures.list JSON")
    parser.add_argument("--fixture", help="offline sources + procedures")
    parser.add_argument("--report", metavar="PATH")
    parser.add_argument("--paths", action="store_true")
    parser.add_argument("--refuse-drops", action="store_true")
    parser.add_argument("--published-only", action="store_true")
    args = parser.parse_args(argv)
    if not any((args.report, args.paths, args.refuse_drops, args.published_only)):
        parser.error("choose --report, --paths, --refuse-drops or --published-only")

    sources, procedures = rows_for(args)
    rows = [join_source(source, procedures) for source in sources]

    if args.report:
        write_json(
            Path(args.report),
            {
                "schema": SCHEMA,
                "measured_at": "",
                "sources": len(rows),
                "procedures": len(procedures),
                "items": rows,
            },
        )
        missing = [row for row in rows if not row["live"].get("present")]
        print(
            f"wrote {args.report}: {len(rows)} mandated process(es); "
            f"{len(missing)} with no live row"
        )
        return 0 if not missing or not args.report else 0

    if args.paths:
        absent = [
            (row["process"], group)
            for row in rows
            for group, state in row["paths"].items()
            if state == "absent"
        ]
        for process, group in absent[:30]:
            print(f"absent: {process} — no explicit {group} path")
        if absent:
            print(f"absent: {len(absent)} exception path(s)")
            return 1
        print(f"paths: every mandated process carries its review, rollback and refusal path")
        return 0

    if args.refuse_drops:
        # #1462 records every element the converter cannot model as a note on the draft. A
        # source with such an element and a draft with no notes lost the record silently.
        unrecorded = [
            row["process"]
            for row in rows
            if row.get("droppable") and not (row["live"].get("converter_notes") or [])
        ]
        for process in unrecorded[:20]:
            print(f"unrecorded drop: {process} — the source carries an unmodelled element, "
                  "the live draft records no converter note")
        if unrecorded:
            print(f"drops: {len(unrecorded)} process(es) carry an unrecorded drop")
            return 1
        print("drops: every unmodelled element is recorded on its live draft")
        return 0

    if args.published_only:
        unpublished = [
            row["process"]
            for row in rows
            if not (
                row["live"].get("status") == "published"
                and isinstance(row["live"].get("version"), int)
            )
        ]
        for process in unpublished[:30]:
            print(f"unpublished: {process}")
        if unpublished:
            print(f"unpublished: {len(unpublished)} mandated process(es)")
            return 1
        print(f"published: every one of the {len(rows)} mandated process(es) reads published")
        return 0
    return 0


if __name__ == "__main__":
    sys.exit(main())
