#!/usr/bin/env python3
"""Check the CONTENT project design pack holds its contract.

The pack is the content-production design: the project definition under
`docs/plans/inception/CONTENT/`, the delivery plan `docs/plans/content-production.md`, the
issue map and validated draft work-package bodies under `docs/plans/content-production/`, and
the model-backed architecture register under `docs/architecture/content/`.

Modes:
  --definition   the four definition documents exist, carry the common metadata and their
                 required headings with substantive bodies, and cite measured state
  --continuity   the ownership decision and adoption list are recorded, all adopted issues are
                 named, the CONTENT row is registered with its required meta, channel-specific
                 rows remain on their owners, and no umbrella merqi row is claimed
  --issue-map    the issue map names at most five work packages covering every frozen unit,
                 with an acyclic dependency graph, a split rationale and the adopted issues
  --issues       every draft work-package body passes the unit issue contract preview, is
                 substantive, and scenario ids are unique and absent from the design docs
  --traceability every requirement R1–R20 maps consistently across the architecture
                 Requirements table, the artefact traceability table, the issue map and the
                 draft bodies; every draft scenario id appears in the map; the manifest names
                 existing files
  --verification the independent verification record exists, carries a PASS verdict and
                 lists the required command results and the pending live gates
  --bpmn         the four content BPMN processes are well-formed with resolved endpoints,
                 named gateway outcomes, reachable nodes, no dead ends and bounded loops
  (no flag)      every check above

Exit 0 clean; exit 1 names each gap. Offline only: no network, no build, no database.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
INCEPTION = ROOT / "docs" / "plans" / "inception" / "CONTENT"
BRIEF = INCEPTION / "00-project-brief.md"
ANALYSIS = INCEPTION / "01-inception-analysis.md"
ARCH_DESIGN = INCEPTION / "02-architecture-design.md"
PLAN = ROOT / "docs" / "plans" / "content-production.md"
PACK = ROOT / "docs" / "plans" / "content-production"
ISSUE_MAP = PACK / "issue-map.md"
ISSUES = PACK / "issues"
VERIFICATION = PACK / "verification.md"
ARCH = ROOT / "docs" / "architecture" / "content"
MANIFEST = ARCH / "manifest.json"
BPMN_DIR = ARCH / "processes"
DEFAULT_TRANCHE_TABLE = ROOT / "scripts" / "ci" / "tests" / "fixtures" / "tranches.json"

META_FIELDS = (
    "Status",
    "Version",
    "Author",
    "Reviewer",
    "Related project",
    "Rationale",
    "ADM phase",
    "Links",
)

DEFINITION_DOCS = {
    BRIEF: {
        "sections": ("Outcome", "Boundary", "Reuse sources", "Inception units", "Dependencies",
                     "Acceptance", "Capabilities", "Plan"),
        "min_bytes": 8000,
        "min_refs": 6,
    },
    ANALYSIS: {
        "sections": ("Current state", "Reuse sources", "Build vs reuse", "Risks"),
        "min_bytes": 8000,
        "min_refs": 8,
    },
    ARCH_DESIGN: {
        "sections": ("Context and boundary", "Aggregates, tables and actions", "Decisions",
                     "Acceptance", "Architecture artefacts"),
        "min_bytes": 15000,
        "min_refs": 10,
    },
    PLAN: {
        "sections": ("Context", "Current state", "Ownership", "Target design", "Decisions",
                     "Milestones", "Acceptance criteria", "Dependencies", "Out of scope",
                     "Open questions"),
        "min_bytes": 20000,
        "min_refs": 15,
    },
}

ADOPTED_ISSUES = (2433, 2738, 2746, 2742, 2484, 2711, 2439)
FROZEN_UNITS = tuple([f"U{n}" for n in range(1, 18)] + ["REG1"] + [f"CA{n}" for n in range(1, 6)])
ARTEFACT_KEYS = (
    "solution_concept", "business_capability_map", "application_communication",
    "process_application_realization", "logical_data", "project_context_diagram",
    "benefits_diagram", "business_use_case", "application_use_case", "class_diagram",
    "sequence_diagram",
)
PROCESS_KEYS = (
    "content-page-production", "content-newsletter-issue", "content-video-input-pack",
    "content-review-correction",
)

HEADING_RE = re.compile(r"^(#{2,4})\s+(.*?)\s*#*\s*$", re.M)
VERIFY_TAG_RE = re.compile(r"@verify[=:]\s*([A-Za-z0-9._:/-]+)")
TAG_LINE_RE = re.compile(r"^\s*`?@verify[=:]\s*([A-Za-z0-9._:/-]+)`?\s*$", re.M)
REQ_RE = re.compile(r"\bR[0-9]+\b")
REQ_CELL_RE = re.compile(r"^\s*R([0-9]+)\s*$")
WP_RE = re.compile(r"^WP[0-9]+$")
UNIT_RE = re.compile(r"\b(U[0-9]+|REG[0-9]+|CA[0-9]+)\b")
REF_RE = re.compile(
    r"`(?:crates|migrations|docs|scripts|seed|apps)/[A-Za-z0-9_./{}:*-]+`"
    r"|`[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*(?:\.[a-z][a-z0-9_]*)*`"
)


class Gaps:
    def __init__(self) -> None:
        self.items: list[str] = []

    def add(self, check: str, gap: str) -> None:
        self.items.append(f"[{check}] {gap}")

    def fail(self, check: str) -> int:
        print(f"FAIL: {check} — {len(self.items)} gap(s)", file=sys.stderr)
        for item in self.items:
            print(f"  {item}", file=sys.stderr)
        return 1


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def headings(text: str) -> list[str]:
    return [match.group(2).strip() for match in HEADING_RE.finditer(text)]


def section_text(text: str, name: str) -> str | None:
    """The body under the first heading matching `name` (prefix), up to the next heading."""
    lines = text.splitlines()
    start = None
    for index, line in enumerate(lines):
        match = re.match(r"^(#{2,4})\s+(.*?)\s*#*\s*$", line)
        if not match:
            continue
        heading = re.sub(r"\s*[(\[—–\-:/].*$", "", match.group(2).strip()).strip().lower()
        wanted = name.lower()
        if start is None and (heading == wanted or match.group(2).strip().lower().startswith(wanted)):
            start = index + 1
            level = len(match.group(1))
            continue
        if start is not None and len(match.group(1)) <= level:
            return "\n".join(lines[start:index])
    if start is not None:
        return "\n".join(lines[start:])
    return None


def has_section(text: str, name: str) -> bool:
    return section_text(text, name) is not None


def table_rows(text: str) -> list[list[str]]:
    rows: list[list[str]] = []
    for line in text.splitlines():
        stripped = line.strip()
        if not stripped.startswith("|"):
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if all(re.fullmatch(r":?-{3,}:?", cell) for cell in cells):
            continue
        rows.append(cells)
    return rows


def measured_refs(text: str) -> int:
    return len(set(REF_RE.findall(text)))


def check_definition(gaps: Gaps) -> None:
    for path, spec in DEFINITION_DOCS.items():
        if not path.is_file():
            gaps.add("definition", f"{path.relative_to(ROOT)} is missing")
            continue
        text = read(path)
        if len(text.encode("utf-8")) < spec["min_bytes"]:
            gaps.add(
                "definition",
                f"{path.relative_to(ROOT)} is too short for a substantive {path.name} "
                f"({len(text.encode('utf-8'))} bytes < {spec['min_bytes']})",
            )
        head = text[:4000]
        for field in META_FIELDS:
            if field.lower() not in head.lower():
                gaps.add("definition", f"{path.relative_to(ROOT)} lacks metadata field {field!r}")
        for section in spec["sections"]:
            body = section_text(text, section)
            if body is None:
                gaps.add("definition", f"{path.relative_to(ROOT)} lacks heading {section!r}")
            elif len(re.sub(r"\s+", " ", body).strip()) < 60:
                gaps.add("definition", f"{path.relative_to(ROOT)} section {section!r} is empty or trivial")
        if measured_refs(text) < spec["min_refs"]:
            gaps.add(
                "definition",
                f"{path.relative_to(ROOT)} cites fewer than {spec['min_refs']} measured path/action references",
            )
    if BRIEF.is_file() and len(VERIFY_TAG_RE.findall(read(BRIEF))) < 8:
        gaps.add("definition", "the project brief carries fewer than eight project acceptance scenarios")
    if PLAN.is_file() and len(VERIFY_TAG_RE.findall(read(PLAN))) < 10:
        gaps.add("definition", "the delivery plan carries fewer than ten project acceptance scenarios")
    if ANALYSIS.is_file():
        text = read(ANALYSIS)
        if "ABSENT" not in text:
            gaps.add("definition", f"{ANALYSIS.relative_to(ROOT)} records no ABSENT current-state row")
        if not re.search(r"`[A-Za-z0-9_/.-]+\.(?:rs|sql|py|json|yaml):[A-Za-z_]", text) and "path:symbol" not in text:
            gaps.add("definition", f"{ANALYSIS.relative_to(ROOT)} cites no path:symbol evidence")
    if ARCH_DESIGN.is_file():
        text = read(ARCH_DESIGN)
        missing = [f"R{n}" for n in range(1, 21) if f"| R{n} |" not in text]
        if missing:
            gaps.add("definition", f"the architecture design Requirement table is missing {missing}")


def check_continuity(gaps: Gaps) -> None:
    if not PLAN.is_file():
        gaps.add("continuity", f"{PLAN.relative_to(ROOT)} is missing")
        return
    text = read(PLAN)
    ownership = section_text(text, "Ownership")
    if ownership is None:
        gaps.add("continuity", "the plan lacks the Ownership section")
    else:
        lowered = ownership.lower()
        if "content" not in lowered or not re.search(r"(proposed|new)\s+project", lowered):
            gaps.add("continuity", "the Ownership section does not record the proposed project row decision")
        if "registration" not in lowered and "register" not in lowered:
            gaps.add("continuity", "the Ownership section does not record the registration step")
        if "umbrella" not in lowered:
            gaps.add("continuity", "the Ownership section does not state the no-umbrella-merqi-row rule")
        for token in ("seed/programme.json", "seed/programme-definition.json"):
            if token not in lowered:
                gaps.add("continuity", f"the registration checklist does not name {token}")
    adopted = [n for n in ADOPTED_ISSUES if f"#{n}" in text]
    missing = sorted(set(ADOPTED_ISSUES) - set(adopted))
    if missing:
        gaps.add("continuity", f"the adoption list is missing issues {missing}")
    seed = ROOT / "seed" / "programme.json"
    if not seed.is_file():
        gaps.add("continuity", "seed/programme.json is missing")
    else:
        programme = json.loads(read(seed))
        rows = {
            p.get("key"): p
            for p in programme.get("projects") or []
            if isinstance(p, dict) and p.get("key")
        }
        keys = set(rows)
        if "CONTENT" not in rows:
            gaps.add("continuity", "seed/programme.json lacks the registered CONTENT row")
        else:
            meta = rows["CONTENT"].get("meta") or {}
            if meta.get("plan") != "docs/plans/content-production.md":
                gaps.add(
                    "continuity",
                    "the CONTENT row's meta.plan is not docs/plans/content-production.md",
                )
            if not meta.get("track"):
                gaps.add("continuity", "the CONTENT row carries no meta.track")
            if meta.get("tranche") != 15:
                gaps.add("continuity", "the CONTENT row is not registered at tranche 15")
            if meta.get("adm_phase") != "A":
                gaps.add("continuity", "the CONTENT row's meta.adm_phase is not A")
            if meta.get("measured_status") != "proposed":
                gaps.add("continuity", "the CONTENT row's meta.measured_status is not proposed")
            if meta.get("plan_status") != "planned":
                gaps.add("continuity", "the CONTENT row's meta.plan_status is not planned")
            if not isinstance(meta.get("depends_on"), list):
                gaps.add("continuity", "the CONTENT row's meta.depends_on is not a list")
            issues = meta.get("issues")
            if not isinstance(issues, list) or not issues or not all(
                isinstance(number, int) for number in issues
            ):
                gaps.add("continuity", "the CONTENT row names no open first unit in meta.issues")
            outputs = meta.get("expected_outputs")
            if not isinstance(outputs, list) or not outputs:
                gaps.add("continuity", "the CONTENT row declares no meta.expected_outputs")
            gate = meta.get("gate")
            if not isinstance(gate, str) or not gate.strip():
                gaps.add("continuity", "the CONTENT row declares no meta.gate")
        umbrella = sorted(key for key in keys if key.upper().startswith("MERQI"))
        if umbrella:
            gaps.add("continuity", f"seed/programme.json carries an umbrella merqi row: {umbrella}")
        for key in ("W1", "BLOG-PROGRAMME", "M5A", "M5T", "M5V", "M4", "M8"):
            if key not in rows:
                gaps.add(
                    "continuity",
                    f"channel-specific row {key} is missing from seed/programme.json",
                )
    definition = ROOT / "seed" / "programme-definition.json"
    if not definition.is_file():
        gaps.add("continuity", "seed/programme-definition.json is missing")
    else:
        document = json.loads(read(definition))
        if "CONTENT" not in (document.get("projects") or {}):
            gaps.add("continuity", "seed/programme-definition.json lacks CONTENT metadata")
        tranche15 = next(
            (t for t in document.get("tranches") or [] if t.get("number") == 15), None
        )
        if tranche15 is None or "CONTENT" not in str(tranche15.get("exit") or ""):
            gaps.add("continuity", "the tranche-15 exit does not name CONTENT")
    if not ISSUE_MAP.is_file():
        gaps.add("continuity", f"{ISSUE_MAP.relative_to(ROOT)} is missing")


def work_packages(text: str) -> list[dict]:
    """Rows of the work-package table: first cell names a WP id."""
    found = []
    for cells in table_rows(text):
        if cells and WP_RE.match(cells[0]):
            found.append({"id": cells[0], "cells": cells})
    return found


def check_issue_map(gaps: Gaps) -> list[dict]:
    if not ISSUE_MAP.is_file():
        gaps.add("issue-map", f"{ISSUE_MAP.relative_to(ROOT)} is missing")
        return []
    text = read(ISSUE_MAP)
    wps = work_packages(text)
    if not wps:
        gaps.add("issue-map", "the work-package table names no WP rows")
        return []
    if len(wps) > 5:
        gaps.add("issue-map", f"the map names {len(wps)} work packages; at most five are allowed")
    ids = [wp["id"] for wp in wps]
    if len(set(ids)) != len(ids):
        gaps.add("issue-map", f"duplicate work-package ids: {ids}")
    absorbed_units: set[str] = set()
    graph: dict[str, set[str]] = {}
    for wp in wps:
        if len(wp["cells"]) < 5:
            gaps.add("issue-map", f"{wp['id']}: the row needs id, title, absorbed units, dependencies and draft")
            continue
        absorbed = wp["cells"][2]
        units = set(UNIT_RE.findall(absorbed))
        if not units:
            gaps.add("issue-map", f"{wp['id']}: names no frozen unit (U#/REG#/CA#)")
        absorbed_units |= units
        deps_cell = wp["cells"][3].strip()
        if deps_cell.lower() in {"none", "—", "-"}:
            deps: set[str] = set()
        else:
            deps = set(re.findall(r"WP[0-9]+", deps_cell))
            cleaned = re.sub(r"WP[0-9]+", "", deps_cell)
            if cleaned.replace(",", "").strip():
                gaps.add("issue-map", f"{wp['id']}: dependency cell {deps_cell!r} names more than WP ids")
            for dep in deps:
                if dep not in ids:
                    gaps.add("issue-map", f"{wp['id']}: depends on unknown {dep}")
                if dep == wp["id"]:
                    gaps.add("issue-map", f"{wp['id']}: depends on itself")
        graph[wp["id"]] = deps
    missing_units = sorted(set(FROZEN_UNITS) - absorbed_units)
    if missing_units:
        gaps.add("issue-map", f"the absorbed units do not cover {missing_units}")
    if not any(graph.values()):
        gaps.add("issue-map", "the dependency graph carries no edge")
    visiting, done = set(), set()

    def acyclic(node: str) -> bool:
        if node in done:
            return True
        if node in visiting:
            return False
        visiting.add(node)
        for nxt in graph.get(node, set()):
            if not acyclic(nxt):
                return False
        visiting.remove(node)
        done.add(node)
        return True

    for node in graph:
        if not acyclic(node):
            gaps.add("issue-map", f"dependency cycle through {node}")
            break
    split = section_text(text, "Split rationale")
    if split is None or len(split.strip()) < 200:
        gaps.add("issue-map", "the map lacks a substantive Split rationale section")
    adopted = section_text(text, "Adopted and related issues")
    if adopted is None:
        gaps.add("issue-map", "the map lacks the Adopted and related issues section")
    else:
        for issue in ADOPTED_ISSUES:
            if f"#{issue}" not in adopted:
                gaps.add("issue-map", f"adopted issue #{issue} is not named in the adopted section")
        for issue in (2914, 1290):
            if f"#{issue}" not in adopted:
                gaps.add("issue-map", f"related issue #{issue} is not named in the adopted section")
    if "## Traceability" not in text:
        gaps.add("issue-map", "the map lacks the Traceability section")
    if TAG_LINE_RE.search(text):
        gaps.add("issue-map", "the map carries a scenario @verify tag; list scenario ids without the tag")
    for wp in wps:
        if len(wp["cells"]) < 5:
            continue
        for issue_file in re.findall(r"issues/[A-Za-z0-9_.-]+\.md", wp["cells"][4]):
            path = PACK / issue_file
            if not path.is_file():
                gaps.add("issue-map", f"{wp['id']}: names missing draft body {issue_file}")
            elif path.stat().st_size < 4000:
                gaps.add("issue-map", f"{wp['id']}: draft body {issue_file} is too short")
    return wps


def body_scenarios(gaps: Gaps, tranche_table: Path | None = None) -> dict[str, list[str]]:
    bodies = sorted(ISSUES.glob("*.md"))
    if not bodies:
        gaps.add("issues", "no draft issue bodies found")
        return {}
    seen: dict[str, str] = {}
    by_body: dict[str, list[str]] = {}
    board = ROOT / "scripts" / "ci" / "board.py"
    table = tranche_table or DEFAULT_TRANCHE_TABLE
    if not table.is_absolute():
        table = ROOT / table
    for body in bodies:
        rel = body.relative_to(ROOT).as_posix()
        if body.stat().st_size < 4000:
            gaps.add("issues", f"{rel}: body is too short to be a complete contract brief")
        proc = subprocess.run(
            [
                sys.executable,
                "-I",
                str(board),
                "--contract-body",
                str(body),
                "--tranche-table",
                str(table),
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        if proc.returncode != 0:
            detail = (proc.stdout or proc.stderr).strip().splitlines()
            message = detail[0] if detail else f"exit {proc.returncode}"
            gaps.add("issues", f"{rel}: contract preview failed: {message}")
        ids = VERIFY_TAG_RE.findall(read(body))
        by_body[rel] = ids
        if len(ids) < 3:
            gaps.add("issues", f"{rel}: names fewer than three acceptance scenarios")
        for verify_id in ids:
            if verify_id in seen:
                gaps.add("issues", f"duplicate @verify id {verify_id!r} in {rel} and {seen[verify_id]}")
            else:
                seen[verify_id] = rel
    # A body's scenario id must not also be a scenario tag in the design documents.
    for path in (PLAN, BRIEF, ARCH_DESIGN, ISSUE_MAP):
        if not path.is_file():
            continue
        for tag in TAG_LINE_RE.findall(read(path)):
            if tag in seen:
                gaps.add(
                    "issues",
                    f"body scenario id {tag!r} is also a scenario tag in {path.relative_to(ROOT)}",
                )
    return by_body


def check_traceability(gaps: Gaps, wps: list[dict], bodies: dict[str, list[str]]) -> None:
    if not ARCH_DESIGN.is_file() or not ISSUE_MAP.is_file():
        gaps.add("traceability", "the architecture design or the issue map is missing")
        return
    arch = read(ARCH_DESIGN)
    map_text = read(ISSUE_MAP)
    wp_ids = {wp["id"] for wp in wps if re.fullmatch(r"WP[0-9]+", wp["id"])}
    all_ids = sorted({verify_id for ids in bodies.values() for verify_id in ids})
    if not all_ids:
        gaps.add("traceability", "no scenario ids in the draft issue bodies")
        return

    # 1. The architecture Requirements table is authoritative.
    arch_reqs: dict[str, dict] = {}
    for cells in table_rows(arch):
        if cells and re.fullmatch(r"R[0-9]+", cells[0]) and len(cells) >= 5:
            arch_reqs[cells[0]] = {
                "wp": cells[2].strip(),
                "acceptance": cells[3].strip(),
                "text": cells[4],
            }
    missing_reqs = [f"R{n}" for n in range(1, 21) if f"R{n}" not in arch_reqs]
    if missing_reqs:
        gaps.add("traceability", f"the architecture Requirements table lacks {missing_reqs}")
    for rid, row in arch_reqs.items():
        if row["wp"] not in wp_ids:
            gaps.add("traceability", f"architecture {rid} names unknown work package {row['wp']!r}")
        arts = {a for a in ARTEFACT_KEYS if a in row["text"]}
        procs = {p for p in PROCESS_KEYS if p in row["text"]}
        if not arts and not procs:
            gaps.add("traceability", f"architecture {rid} names no artefact key or process")

    # 2. The artefact-to-requirement table must agree with the Requirements table.
    marker = "**Traceability — requirement to artefact/process.**"
    if marker not in arch:
        gaps.add("traceability", "the architecture design lacks the artefact traceability table")
    else:
        tail = arch.split(marker, 1)[1].split("**Modeller checks.**", 1)[0]
        derived: dict[str, set] = {}
        for rid, row in arch_reqs.items():
            for key in ARTEFACT_KEYS:
                if key in row["text"]:
                    derived.setdefault(key, set()).add(rid)
            for key in PROCESS_KEYS:
                if key in row["text"]:
                    derived.setdefault("process " + key, set()).add(rid)
        published: dict[str, set] = {}
        for cells in table_rows(tail):
            if len(cells) < 2:
                continue
            first = cells[0].strip().strip("`")
            m = re.match(r"process `([^`]+)`", cells[0].strip())
            name = "process " + m.group(1) if m else first
            published[name] = set(REQ_RE.findall(cells[1]))
        for name in sorted(set(derived) | set(published)):
            d, p = derived.get(name, set()), published.get(name, set())
            if d != p:
                gaps.add(
                    "traceability",
                    f"artefact traceability row {name!r} disagrees with the Requirements table "
                    f"(derived {sorted(d)}, table {sorted(p)})",
                )

    # 3. The issue map Requirements table: every R, matching WP, at least one body scenario.
    map_reqs: dict[str, dict] = {}
    for cells in table_rows(map_text):
        if cells and re.fullmatch(r"R[0-9]+", cells[0]) and len(cells) >= 5:
            map_reqs[cells[0]] = {
                "wp": cells[2].strip(),
                "artefact_cell": cells[3],
                "scenario_cell": cells[4],
            }
    missing_map = [f"R{n}" for n in range(1, 21) if f"R{n}" not in map_reqs]
    if missing_map:
        gaps.add("traceability", f"the issue map Requirements table lacks {missing_map}")
    for rid, row in map_reqs.items():
        if rid in arch_reqs and row["wp"] != arch_reqs[rid]["wp"]:
            gaps.add(
                "traceability",
                f"{rid}: issue map WP {row['wp']} differs from architecture WP {arch_reqs[rid]['wp']}",
            )
        ids = set(re.findall(r"contentwp[0-9]+\.[0-9]+", row["scenario_cell"]))
        if not ids:
            gaps.add("traceability", f"{rid}: the issue map row names no scenario id")
        for verify_id in ids - set(all_ids):
            gaps.add("traceability", f"{rid}: issue map names unknown scenario {verify_id}")
        if not any(key in row["artefact_cell"] for key in ARTEFACT_KEYS + PROCESS_KEYS):
            gaps.add("traceability", f"{rid}: issue map row names no artefact key or process")

    # 4. The issue map scenario table: one row per body scenario id with a valid WP and R refs.
    scenario_rows: dict[str, list[str]] = {}
    for cells in table_rows(map_text):
        if cells:
            first = cells[0].strip().strip("`")
            if re.fullmatch(r"contentwp[0-9]+\.[0-9]+", first):
                scenario_rows[first] = cells
    for verify_id in all_ids:
        row = scenario_rows.get(verify_id)
        if row is None:
            gaps.add("traceability", f"scenario {verify_id} has no row in the issue map")
            continue
        if len(row) >= 3 and row[1].strip() not in wp_ids:
            gaps.add("traceability", f"scenario {verify_id} names unknown WP {row[1]!r}")
        if len(row) >= 4:
            for rid in REQ_RE.findall(row[3]):
                if rid not in arch_reqs:
                    gaps.add("traceability", f"scenario {verify_id} cites unknown requirement {rid}")
    for verify_id in scenario_rows:
        if verify_id not in all_ids:
            gaps.add("traceability", f"issue map names scenario {verify_id} with no draft body")

    # 4b. The R-to-scenario and scenario-to-R links must agree in both directions.
    req_scenarios = {
        rid: set(re.findall(r"contentwp[0-9]+\.[0-9]+", row["scenario_cell"]))
        for rid, row in map_reqs.items()
    }
    scenario_reqs = {}
    for verify_id, row in scenario_rows.items():
        scenario_reqs[verify_id] = set(REQ_RE.findall(row[3])) if len(row) >= 4 else set()
    for rid, ids in req_scenarios.items():
        for verify_id in ids:
            if verify_id in scenario_rows and rid not in scenario_reqs.get(verify_id, set()):
                gaps.add(
                    "traceability",
                    f"{rid} names scenario {verify_id}, but that scenario's row does not cite {rid}",
                )
    for verify_id, rids in scenario_reqs.items():
        for rid in rids:
            if rid in req_scenarios and verify_id not in req_scenarios[rid]:
                gaps.add(
                    "traceability",
                    f"scenario {verify_id} cites {rid}, but the {rid} row does not name {verify_id}",
                )

    # 5. Manifest integrity.
    if not MANIFEST.is_file():
        gaps.add("traceability", f"{MANIFEST.relative_to(ROOT)} is missing")
        return
    try:
        manifest = json.loads(read(MANIFEST))
    except json.JSONDecodeError as error:
        gaps.add("traceability", f"manifest.json is not JSON: {error}")
        return
    if manifest.get("project_key") != "CONTENT":
        gaps.add("traceability", "manifest.json project_key is not CONTENT")
    for key in ("models", "artefacts", "processes"):
        entries = manifest.get(key) or []
        if not entries:
            gaps.add("traceability", f"manifest.json lists no {key}")
            continue
        for entry in entries:
            value = entry.get("path") if isinstance(entry, dict) else entry
            if not value or not (ARCH / value).is_file():
                gaps.add("traceability", f"manifest.json {key} entry {value!r} does not exist")
    bound_types = set()
    for entry in manifest.get("artefacts") or []:
        path = ARCH / entry
        if path.is_file():
            try:
                binding = json.loads(read(path))
                if binding.get("artifact_type_key"):
                    bound_types.add(binding["artifact_type_key"])
            except json.JSONDecodeError:
                gaps.add("traceability", f"{entry} is not JSON")
    process_keys = set()
    for entry in manifest.get("processes") or []:
        path = ARCH / entry
        if path.is_file():
            try:
                binding = json.loads(read(path))
                if binding.get("process_key"):
                    process_keys.add(binding["process_key"])
            except json.JSONDecodeError:
                gaps.add("traceability", f"{entry} is not JSON")
    for rid, row in arch_reqs.items():
        named = {a for a in ARTEFACT_KEYS if a in row["text"]}
        if named and not named <= bound_types:
            gaps.add(
                "traceability",
                f"{rid}: names artefacts with no binding: {sorted(named - bound_types)}",
            )
        named_procs = {p for p in PROCESS_KEYS if p in row["text"]}
        if named_procs and not named_procs <= process_keys:
            gaps.add(
                "traceability",
                f"{rid}: names processes with no binding: {sorted(named_procs - process_keys)}",
            )


FLOW_NODES = {
    "task", "userTask", "serviceTask", "scriptTask", "manualTask", "businessRuleTask",
    "sendTask", "receiveTask", "callActivity", "subProcess", "exclusiveGateway",
    "inclusiveGateway", "parallelGateway", "eventBasedGateway", "complexGateway",
    "startEvent", "endEvent", "intermediateCatchEvent", "intermediateThrowEvent",
    "boundaryEvent",
}
ACTIVITIES = {
    "task", "userTask", "serviceTask", "scriptTask", "manualTask", "businessRuleTask",
    "sendTask", "receiveTask", "callActivity", "subProcess",
}
DECISION_GATEWAYS = {"exclusiveGateway", "inclusiveGateway"}


def _local(tag: str) -> str:
    return tag.rsplit("}", 1)[-1]


def _loop_bound(node: ET.Element) -> bool:
    for child in node.iter():
        if _local(child.tag) == "standardLoopCharacteristics":
            maximum = (child.get("loopMaximum") or "").strip()
            if maximum.isdigit() and int(maximum) > 0:
                return True
    return False


def _bpmn_findings(path: Path) -> list[str]:
    name = path.name
    try:
        root = ET.parse(path).getroot()
    except ET.ParseError as error:
        return [f"{name}: not well-formed XML: {error}"]
    graph = next((element for element in root if _local(element.tag) == "process"), None)
    if graph is None:
        return [f"{name}: no <process> element"]
    problems: list[str] = []
    process_id = (graph.get("id") or "").strip()
    if process_id != path.stem or process_id not in PROCESS_KEYS:
        problems.append(f"{name}: process id {process_id!r} does not match {path.stem!r}")
    nodes: dict[str, tuple[str, ET.Element]] = {}
    for element in graph:
        tag = _local(element.tag)
        if tag in FLOW_NODES and element.get("id"):
            nodes[element.get("id") or ""] = (tag, element)
    flows: dict[str, dict] = {}
    for element in graph:
        if _local(element.tag) != "sequenceFlow" or not element.get("id"):
            continue
        condition = any(
            _local(child.tag) == "conditionExpression" and (child.text or "").strip()
            for child in element
        )
        flows[element.get("id") or ""] = {
            "source": element.get("sourceRef") or "",
            "target": element.get("targetRef") or "",
            "name": (element.get("name") or "").strip(),
            "condition": condition,
        }
    outgoing: dict[str, list[dict]] = defaultdict(list)
    incoming: dict[str, list[dict]] = defaultdict(list)
    for flow in flows.values():
        outgoing[flow["source"]].append(flow)
        incoming[flow["target"]].append(flow)
        for side in ("source", "target"):
            if not flow[side] or flow[side] not in nodes:
                problems.append(f"{name}: sequenceFlow endpoint {side} {flow[side]!r} is unresolved")
    for node_id, (kind, _element) in nodes.items():
        if kind in DECISION_GATEWAYS:
            for flow in outgoing.get(node_id, []):
                if not flow["name"] and not flow["condition"]:
                    problems.append(f"{name}: gateway {node_id} has an unnamed outcome flow")
            names = [flow["name"] for flow in outgoing.get(node_id, []) if flow["name"]]
            for outcome, count in Counter(value.lower() for value in names).items():
                if count > 1:
                    problems.append(f"{name}: gateway {node_id} repeats outcome {outcome!r}")
        if kind == "endEvent" and not incoming.get(node_id):
            problems.append(f"{name}: end event {node_id} has no incoming flow")
    starts = [node_id for node_id, (kind, _e) in nodes.items() if kind == "startEvent"]
    if not starts:
        problems.append(f"{name}: no startEvent")
    reached: set[str] = set(starts)
    stack = list(starts)
    while stack:
        for flow in outgoing.get(stack.pop(), []):
            if flow["target"] in nodes and flow["target"] not in reached:
                reached.add(flow["target"])
                stack.append(flow["target"])
    for node_id, (kind, _e) in nodes.items():
        if node_id not in reached and kind != "boundaryEvent":
            problems.append(f"{name}: node {node_id} is unreachable from the start")
        if kind in ACTIVITIES and not nodes:
            problems.append(f"{name}: no activity")
    if not any(kind in ACTIVITIES for kind, _e in nodes.values()):
        problems.append(f"{name}: no activity")
    adjacency: dict[str, list[str]] = defaultdict(list)
    for flow in flows.values():
        if flow["source"] in nodes and flow["target"] in nodes:
            adjacency[flow["source"]].append(flow["target"])
    seen: set[frozenset] = set()
    colour: dict[str, int] = {}
    stack_nodes: list[str] = []

    def walk(node: str) -> None:
        colour[node] = 1
        stack_nodes.append(node)
        for nxt in adjacency.get(node, []):
            if colour.get(nxt) == 1:
                members = frozenset(stack_nodes[stack_nodes.index(nxt):])
                seen.add(members)
            elif colour.get(nxt, 0) == 0:
                walk(nxt)
        stack_nodes.pop()
        colour[node] = 2

    for node in sorted(nodes):
        if colour.get(node, 0) == 0:
            walk(node)
    for cycle in seen:
        if not any(nodes[node][0] in ACTIVITIES and _loop_bound(nodes[node][1]) for node in cycle):
            problems.append(f"{name}: cycle {sorted(cycle)} has no bounded loop activity")
    return problems


def check_bpmn(gaps: Gaps) -> None:
    files = sorted(BPMN_DIR.glob("*.bpmn"))
    if not files:
        gaps.add("bpmn", f"no BPMN sources under {BPMN_DIR.relative_to(ROOT)}")
        return
    stems = {path.stem for path in files}
    missing = sorted(set(PROCESS_KEYS) - stems)
    if missing:
        gaps.add("bpmn", f"missing process sources {missing}")
    for path in files:
        for problem in _bpmn_findings(path):
            gaps.add("bpmn", problem)


def check_verification(gaps: Gaps) -> None:
    if not VERIFICATION.is_file():
        gaps.add("verification", f"{VERIFICATION.relative_to(ROOT)} is missing")
        return
    text = read(VERIFICATION)
    if len(text.encode("utf-8")) < 1000:
        gaps.add("verification", "the verification record is too short")
    if not re.search(r"Final verdict:\s*\*\*PASS\*\*", text):
        gaps.add("verification", "the record carries no final PASS verdict")
    for token in (
        "check-content-plan.py",
        "model-artefacts.py --check --project CONTENT",
        "bpmn-validate.py",
        "check-modelling-skills.py --all",
        "board.py --contract-body",
        "Correctly pending",
    ):
        if token not in text:
            gaps.add("verification", f"the record does not name {token!r}")
    if "open findings" in text.lower() and "No blocking or unaddressed findings" not in text:
        gaps.add("verification", "the record mentions open findings without recording their closure")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--definition", action="store_true")
    parser.add_argument("--continuity", action="store_true")
    parser.add_argument("--issue-map", action="store_true")
    parser.add_argument("--issues", action="store_true")
    parser.add_argument("--traceability", action="store_true")
    parser.add_argument("--verification", action="store_true")
    parser.add_argument("--bpmn", action="store_true")
    parser.add_argument(
        "--tranche-table",
        default=None,
        help="tranche table used by --issues (default: scripts/ci/tests/fixtures/tranches.json)",
    )
    args = parser.parse_args()
    modes = [args.definition, args.continuity, args.issue_map, args.issues, args.traceability,
             args.verification, args.bpmn]
    all_modes = not any(modes)
    gaps = Gaps()
    wps: list[dict] = []
    bodies: dict[str, list[str]] = {}
    if all_modes or args.definition:
        check_definition(gaps)
    if all_modes or args.continuity:
        check_continuity(gaps)
    if all_modes or args.issue_map:
        wps = check_issue_map(gaps)
    if all_modes or args.issues:
        bodies = body_scenarios(
            gaps, Path(args.tranche_table) if args.tranche_table else None
        )
    if all_modes or args.traceability:
        if not wps and ISSUE_MAP.is_file():
            wps = work_packages(read(ISSUE_MAP))
        if not bodies:
            bodies = {
                path.relative_to(ROOT).as_posix(): VERIFY_TAG_RE.findall(read(path))
                for path in sorted(ISSUES.glob("*.md"))
            }
        check_traceability(gaps, wps, bodies)
    if all_modes or args.verification:
        check_verification(gaps)
    if all_modes or args.bpmn:
        check_bpmn(gaps)
    if gaps.items:
        return gaps.fail("content production design")
    print("ok: content production design pack satisfies its contract")
    return 0


if __name__ == "__main__":
    sys.exit(main())
