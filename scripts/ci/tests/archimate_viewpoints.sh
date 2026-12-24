#!/usr/bin/env bash
# conveyor — ArchiMate 3.2 standard viewpoint catalogue (owner decision 2026-12-22): the 25
# registry viewpoints, the authored archimate-modeller catalogue, their allowed concepts and
# matrix-legal edge cells under the 61-kind profile matrix (ruleset version 2).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.1
#   bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.2
#   bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.3
# Reads committed source, evidence and docs only: no network, no clock, no database,
# no cargo compile.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=ARCHVP.1 the registry viewpoint snapshot and README exist; the snapshot carries 25
#                 viewpoints verbatim, ruleset_id, verbatim license_notice, source sha256 and
#                 fetch date; the archimate-modeller standard catalogue names all 25 standard
#                 viewpoint ids and names with their registry allowed concepts, maps all 25 to
#                 their seeded diagram key(s) (0 GAP; the 13 new keys seeded by migration 0280),
#                 and carries authored spec-grounded edge rows for the 13 newly mapped rows.
# @verify=ARCHVP.2 offline Python replay proves every edge cell in every `### Viewpoints` table
#                 of the modelling skills is matrix-legal under crates/domain/src/profile/
#                 archimate.rs (61 element kinds, 11 relationship kinds, relationship_allowed),
#                 every standard viewpoint's allowed concepts are profile kinds, the 13 authored
#                 standard rows are present, and tampered copies with one illegal edge or
#                 unknown kind fail the same checker (fail-closed).
# @verify=ARCHVP.3 crates/domain/tests/profile_viewpoints.rs test names and the skills text
#                 agree (the 25-viewpoint catalogue test and existing viewpoint tests are named
#                 in both), the Rust catalogue has 25 entries matching the snapshot, and no
#                 stale viewpoint count claim remains in the skills, docs or harnesses.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
EVIDENCE = ROOT / "docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22"
SNAPSHOT = EVIDENCE / "registry-viewpoints.json"
README = EVIDENCE / "README.md"
MATRIX_SNAPSHOT = (
    ROOT
    / "docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22"
    / "registry-matrix.json"
)
MODELLER = ROOT / ".claude/skills/archimate-modeller/SKILL.md"
MODEL_SKILLS = [
    ROOT / ".claude/skills/archimate-modeller/SKILL.md",
    ROOT / ".claude/skills/uml-modeller/SKILL.md",
    ROOT / ".claude/skills/bpmn-modeller/SKILL.md",
    ROOT / ".claude/skills/strategy-architect/SKILL.md",
]
PROFILE = ROOT / "crates/domain/src/profile/archimate.rs"
TESTFILE = ROOT / "crates/domain/tests/profile_viewpoints.rs"
VIEWPOINTS_DOC = (
    ROOT / "docs/conveyor-strategy-architecture-2026-12-19/05-model/VIEWPOINTS.md"
)
RULESET = "archimate-3.2/archi-5.10.0"
SOURCE_SHA256 = "8f4494b06d92ce480442bff506d8e08ecbe2a71bc62325cef350c12f758f0499"
FETCH_DATE = "2026-12-22"

EXPECTED_VIEWPOINTS = [
    ("organization", "Organization"),
    ("business_process_cooperation", "Business Process Cooperation"),
    ("product", "Product"),
    ("application_cooperation", "Application Cooperation"),
    ("application_structure", "Application Structure"),
    ("application_usage", "Application Usage"),
    ("implementation_deployment", "Implementation and Deployment"),
    ("technology", "Technology"),
    ("technology_usage", "Technology Usage"),
    ("information_structure", "Information Structure"),
    ("service_realization", "Service Realization"),
    ("physical", "Physical"),
    ("stakeholder", "Stakeholder"),
    ("goal_realization", "Goal Realization"),
    ("requirements_realization", "Requirements Realization"),
    ("motivation", "Motivation"),
    ("strategy", "Strategy"),
    ("capability", "Capability Map"),
    ("value_stream", "Value Stream"),
    ("outcome_realization", "Outcome Realization"),
    ("resource", "Resource Map"),
    ("project", "Project"),
    ("migration", "Migration"),
    ("implementation_migration", "Implementation and Migration"),
    ("layered", "Layered"),
]

EXPECTED_KEYS = {
    "organization": ["organization"],
    "business_process_cooperation": ["business_process_cooperation"],
    "product": ["product"],
    "application_cooperation": ["application_cooperation"],
    "application_structure": ["application_structure"],
    "application_usage": ["application_usage"],
    "implementation_deployment": ["environments_locations"],
    "technology": ["platform_decomposition", "software_distribution"],
    "technology_usage": ["processing"],
    "information_structure": ["conceptual_data", "logical_data", "data_dissemination"],
    "service_realization": ["service_realization"],
    "physical": ["physical"],
    "stakeholder": ["stakeholder_map"],
    "goal_realization": ["driver_goal_objective"],
    "requirements_realization": ["requirements_realization"],
    "motivation": ["principle_derivation", "principle_realization"],
    "strategy": ["strategy"],
    "capability": ["business_capability_map"],
    "value_stream": ["value_stream_stages", "value_stream_map", "artifact_type"],
    "outcome_realization": ["outcome_realization"],
    "resource": ["resource"],
    "project": ["project_context_diagram"],
    "migration": ["application_migration"],
    "implementation_migration": ["application_migration", "process_application_realization"],
    "layered": ["layered"],
}

AUTHORED_STANDARD_VIEWPOINTS = {
    "organization",
    "business_process_cooperation",
    "product",
    "application_cooperation",
    "application_structure",
    "application_usage",
    "service_realization",
    "physical",
    "requirements_realization",
    "strategy",
    "outcome_realization",
    "resource",
    "layered",
}

SEED_SRC = ROOT / "crates/store/src/architecture.rs"

ERRORS = []


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(path):
    try:
        return path.read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{path.relative_to(ROOT)} is unreadable: {exc}")
        return ""


def read_json(path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except OSError as exc:
        error(f"{path.relative_to(ROOT)} is unreadable: {exc}")
    except json.JSONDecodeError as exc:
        error(f"{path.relative_to(ROOT)} is not valid JSON: {exc}")
    return None


def static_body(text, name):
    match = re.search(rf"pub static {name}\b[^=]*=\s*&\[(.*?)\];", text, re.S)
    return match.group(1) if match else ""


def load_profile():
    text = read(PROFILE)
    elements = dict(
        re.findall(
            r'kind:\s*"([a-z_]+)",\s*layer:\s*Some\(Layer::([A-Za-z]+)\)',
            static_body(text, "ELEMENT_KINDS"),
        )
    )
    relationships = [
        kind
        for kind, _rule in re.findall(
            r'kind:\s*"([a-z_]+)",\s*rule:\s*RelationshipRule::([A-Za-z]+)',
            static_body(text, "RELATIONSHIP_KINDS"),
        )
    ]
    targets = re.findall(r'"([a-z_]+)"', static_body(text, "MATRIX_TARGETS"))
    rows = {
        (source, relationship): int(mask, 16)
        for source, relationship, mask in re.findall(
            r'\("([a-z_]+)",\s*"([a-z_]+)",\s*(0x[0-9a-fA-F]+)\)',
            static_body(text, "RELATIONSHIP_MATRIX"),
        )
    }
    return elements, relationships, targets, rows



def load_seed_kinds():
    """The seeded artifact_type key -> kind map from seed_standard_tx's typed rows array."""
    text = read(SEED_SRC)
    match = re.search(
        r"let rows: \[[^\]]*; (?P<count>\d+)\] = \[(?P<body>.*?)\n\s*\];",
        text,
        re.S,
    )
    if not match:
        error("crates/store/src/architecture.rs: seed_standard_tx rows array not found")
        return {}
    body = re.sub(r"//[^\n]*", "", match.group("body"))
    rows = re.findall(
        r'\(\s*"([a-z_]+)",\s*"[^"]*",\s*"([a-z_]+)",\s*"[a-z0-9]+",\s*"[a-z0-9]+",'
        r'\s*(?:true|false)\s*(?:,\s*(?:None|Some\("[a-z]+"\)))?\s*,?\s*\)',
        body,
    )
    declared = int(match.group("count"))
    if len(rows) != declared:
        error(
            f"seed_standard_tx declares {declared} rows but {len(rows)} parsed"
        )
    return dict(rows)


def make_legal(targets, rows):
    def legal(relationship, source, target):
        if target not in targets:
            return False
        mask = rows.get((source, relationship))
        return mask is not None and bool((mask >> targets.index(target)) & 1)

    return legal


def split_row(line):
    """Split a Markdown table row on unescaped `|`, keeping `\\|` inside cells."""
    stripped = line.strip()
    parts = []
    current = []
    index = 1 if stripped.startswith("|") else 0
    while index < len(stripped):
        char = stripped[index]
        if char == "\\" and index + 1 < len(stripped) and stripped[index + 1] == "|":
            current.append("\\|")
            index += 2
        elif char == "|":
            parts.append("".join(current).strip())
            current = []
            index += 1
        else:
            current.append(char)
            index += 1
    if "".join(current).strip():
        parts.append("".join(current).strip())
    return parts


def backticked_tokens(cell):
    return re.findall(r"`([^`]+)`", cell)


def standard_catalogue_rows(text):
    rows = []
    in_section = False
    for line in text.splitlines():
        if line.startswith("### "):
            in_section = line.strip().startswith("### Viewpoints — standard catalogue")
            continue
        if not in_section:
            continue
        if line.startswith("## "):
            break
        stripped = line.strip()
        if not stripped.startswith("|"):
            continue
        cells = split_row(stripped)
        if cells and cells[0].startswith("`"):
            rows.append(cells)
    return rows


def parse_edge_cell(cell, where):
    """Parse one `;`-separated edge cell; every segment must be `X -[kind]-> Y`."""
    problems = []
    edges = []
    cell = cell.strip()
    if cell.endswith("|"):
        cell = cell[:-1].rstrip()
    for raw in cell.split(";"):
        segment = raw.strip().strip("`").strip()
        if not segment:
            continue
        if " -[" not in segment:
            if "-[" in segment:
                problems.append(f"{where}: unparseable edge segment `{segment}`")
            continue
        left, rest = segment.split(" -[", 1)
        if "]-> " not in rest:
            problems.append(f"{where}: unparseable edge segment `{segment}`")
            continue
        kind, right = rest.split("]-> ", 1)
        kind = kind.strip()

        def split_side(side):
            side = side.replace("\\|", "|")
            return [
                part.strip().strip("`")
                for part in side.split("|")
                if part.strip().strip("`")
            ]

        sources = split_side(left)
        targets = split_side(right)
        if not sources or not targets:
            problems.append(f"{where}: edge segment `{segment}` names no endpoint")
            continue
        edges.append((sources, kind.strip(), targets, segment))
    return edges, problems


def validate_edge_cell(cell, where, elements, relationships, legal):
    problems = []
    edges, parse_problems = parse_edge_cell(cell, where)
    problems.extend(parse_problems)
    checked = 0
    for sources, kind, targets, segment in edges:
        checked += 1
        if kind not in relationships:
            problems.append(
                f"{where}: edge kind `{kind}` is not one of the 11 profile kinds"
            )
            continue
        for token in sources + targets:
            if token not in elements:
                problems.append(
                    f"{where}: edge `{segment}` names `{token}`, which is not a "
                    "profile element kind"
                )
        for source in sources:
            for target in targets:
                if (
                    source in elements
                    and target in elements
                    and not legal(kind, source, target)
                ):
                    problems.append(
                        f"{where}: edge `{source} -[{kind}]-> {target}` is not legal "
                        "under the ArchiMate 3.2 matrix"
                    )
    return checked, problems


def check_standard_catalogue(text, elements, relationships, legal):
    problems = []
    checked = 0
    rows = standard_catalogue_rows(text)
    if len(rows) != 25:
        problems.append(
            f"archimate-modeller: standard catalogue has {len(rows)} rows, expected 25"
        )
    for cells in rows:
        if len(cells) < 5:
            problems.append(
                f"archimate-modeller: standard catalogue row has {len(cells)} cells, expected 5"
            )
            continue
        viewpoint_id = cells[0].strip("`")
        concepts = backticked_tokens(cells[2])
        if not concepts:
            problems.append(f"{viewpoint_id}: standard catalogue row lists no allowed concepts")
        for concept in concepts:
            if concept not in elements:
                problems.append(
                    f"{viewpoint_id}: allowed concept `{concept}` is not a profile element kind"
                )
        edge = cells[4]
        if "-[" in edge:
            count, edge_problems = validate_edge_cell(
                edge, viewpoint_id, elements, relationships, legal
            )
            checked += count
            problems.extend(edge_problems)
        elif "allowed_relationships" not in edge or "profile matrix" not in edge:
            problems.append(
                f"{viewpoint_id}: edge cell carries no edges and does not state the "
                "profile-matrix rule"
            )
    return checked, problems


def check_modelling_skills(elements, relationships, legal, modeller_text=None):
    problems = []
    checked = 0
    edge_rows = 0
    header_names = {"Diagram key", "Standard viewpoint id", "Standard viewpoint"}
    for path in MODEL_SKILLS:
        if path == MODELLER and modeller_text is not None:
            text = modeller_text
        else:
            text = read(path)
        if not text:
            continue
        in_viewpoints = False
        for lineno, line in enumerate(text.splitlines(), 1):
            if line.startswith("### "):
                in_viewpoints = line.strip().startswith("### Viewpoints")
                continue
            if not in_viewpoints:
                continue
            if line.startswith("## "):
                in_viewpoints = False
                continue
            stripped = line.strip()
            if not stripped.startswith("|"):
                continue
            cells = split_row(stripped)
            if not cells or cells[0] in header_names:
                continue
            if all(set(cell) <= set("-: ") for cell in cells):
                continue
            for cell in cells:
                if "-[" not in cell:
                    continue
                count, cell_problems = validate_edge_cell(
                    cell, f"{path.name}:{lineno}", elements, relationships, legal
                )
                problems.extend(cell_problems)
                checked += count
                if count:
                    edge_rows += 1
    return checked, edge_rows, problems


def check_skill_text(text, elements, relationships, legal):
    checked_edges, edge_rows, problems = check_modelling_skills(
        elements, relationships, legal, modeller_text=text
    )
    standard_checked, standard_problems = check_standard_catalogue(
        text, elements, relationships, legal
    )
    return checked_edges + standard_checked, edge_rows, problems + standard_problems


if tag == "ARCHVP.1":
    if not README.is_file() or README.stat().st_size < 500:
        error("evidence README.md is missing or too small")
    if not SNAPSHOT.is_file():
        error("registry-viewpoints.json snapshot is missing")
    snap = read_json(SNAPSHOT)
    if snap is not None:
        if snap.get("ruleset_id") != RULESET:
            error(f"snapshot ruleset_id {snap.get('ruleset_id')!r} is not {RULESET!r}")
        license_notice = snap.get("license_notice")
        if not isinstance(license_notice, str) or "Permission is hereby granted" not in license_notice:
            error("snapshot lacks the verbatim license_notice")
        elif "Copyright (c)" not in license_notice:
            error("snapshot license_notice lacks the copyright line")
        if snap.get("source_sha256") != SOURCE_SHA256:
            error(f"snapshot source_sha256 {snap.get('source_sha256')!r} is not {SOURCE_SHA256}")
        if snap.get("fetch_date") != FETCH_DATE:
            error(f"snapshot fetch_date {snap.get('fetch_date')!r} is not {FETCH_DATE!r}")
        viewpoints = snap.get("viewpoints")
        if not isinstance(viewpoints, list) or len(viewpoints) != 25:
            error(
                f"snapshot has {len(viewpoints) if isinstance(viewpoints, list) else 'no'} "
                "viewpoints, expected 25"
            )
            viewpoints = []
        got_pairs = []
        for viewpoint in viewpoints:
            if not isinstance(viewpoint, dict):
                error("snapshot viewpoint entry is not an object")
                continue
            vid = viewpoint.get("id")
            name = viewpoint.get("name")
            concepts = viewpoint.get("allowed_concepts")
            relationships = viewpoint.get("allowed_relationships")
            got_pairs.append((vid, name))
            if not isinstance(vid, str) or not vid:
                error("snapshot viewpoint lacks id")
            if not isinstance(name, str) or not name:
                error(f"snapshot viewpoint {vid!r} lacks name")
            if not isinstance(concepts, list) or not concepts:
                error(f"snapshot viewpoint {vid!r} lacks allowed_concepts")
            if relationships != []:
                error(f"snapshot viewpoint {vid!r} allowed_relationships is not []")
        if got_pairs != EXPECTED_VIEWPOINTS:
            error(
                "snapshot viewpoints differ from the 25 registry viewpoints: "
                f"missing={sorted(set(EXPECTED_VIEWPOINTS) - set(got_pairs))} "
                f"extra={sorted(set(got_pairs) - set(EXPECTED_VIEWPOINTS))}"
            )
        if not MATRIX_SNAPSHOT.is_file():
            error(f"{MATRIX_SNAPSHOT.relative_to(ROOT)} is missing; the matrix cross-check cannot be skipped")
        else:
            matrix = read_json(MATRIX_SNAPSHOT)
            if matrix is None:
                error(f"{MATRIX_SNAPSHOT.relative_to(ROOT)} is unreadable; the matrix cross-check cannot be skipped")
            else:
                if matrix.get("source_sha256") != snap.get("source_sha256"):
                    error("viewpoint snapshot and matrix snapshot source_sha256 differ")
                if matrix.get("license_notice") != snap.get("license_notice"):
                    error("viewpoint snapshot and matrix snapshot license_notice differ")
    skill = read(MODELLER)
    if skill:
        elements, relationships, targets, matrix_rows = load_profile()
        legal = make_legal(targets, matrix_rows)
        seed_kinds = load_seed_kinds()
        for vid, keys in EXPECTED_KEYS.items():
            for key in keys:
                if key == "artifact_type":
                    continue
                if key == "value_stream_map":
                    if key in seed_kinds:
                        error(f"seeded artifact_type {key!r} is unexpectedly seeded")
                    continue
                expected_kind = (
                    "matrix"
                    if key == "stakeholder_map"
                    else "catalog"
                    if key == "driver_goal_objective"
                    else "diagram"
                )
                got = seed_kinds.get(key)
                if got != expected_kind:
                    error(
                        f"seeded artifact_type {key!r} is {got!r}, expected {expected_kind!r}"
                    )
        rows = standard_catalogue_rows(skill)
        by_id = {row[0].strip("`"): row for row in rows if row}
        if len(rows) != 25:
            error(f"archimate-modeller standard catalogue has {len(rows)} rows, expected 25")
        snap_by_id = {}
        if snap is not None and isinstance(snap.get("viewpoints"), list):
            snap_by_id = {v.get("id"): v for v in snap["viewpoints"] if isinstance(v, dict)}
        mapped = 0
        authored = 0
        for vid, name in EXPECTED_VIEWPOINTS:
            row = by_id.get(vid)
            if row is None:
                error(f"archimate-modeller standard catalogue lacks viewpoint id {vid!r}")
                continue
            if len(row) < 5:
                error(f"archimate-modeller standard catalogue row {vid} has {len(row)} cells")
                continue
            if row[1] != name:
                error(f"archimate-modeller standard catalogue {vid} name is {row[1]!r}, expected {name!r}")
            expected_concepts = snap_by_id.get(vid, {}).get("allowed_concepts", [])
            if backticked_tokens(row[2]) != expected_concepts:
                error(f"archimate-modeller standard catalogue {vid} allowed concepts differ from the snapshot")
            key_tokens = backticked_tokens(row[3])
            expected_keys = EXPECTED_KEYS.get(vid, [])
            if key_tokens == expected_keys and "GAP" not in row[3]:
                mapped += 1
            else:
                error(
                    f"archimate-modeller standard catalogue {vid} key cell names "
                    f"{key_tokens}, expected {expected_keys} with no GAP"
                )
            edge = row[4]
            if "-[" in edge:
                count, edge_problems = validate_edge_cell(
                    edge, f"standard:{vid}", elements, relationships, legal
                )
                for problem in edge_problems:
                    error(problem)
                if count == 0:
                    error(f"archimate-modeller standard catalogue {vid} edge cell has no parseable edges")
            if vid in AUTHORED_STANDARD_VIEWPOINTS:
                authored += 1
                if "-[" not in edge:
                    error(
                        f"archimate-modeller standard catalogue {vid} lacks authored edge rows"
                    )
            elif "allowed_relationships" not in edge or "profile matrix" not in edge:
                error(f"archimate-modeller standard catalogue {vid} edge cell lacks the profile-matrix rule")
        if mapped != 25:
            error(f"standard catalogue maps {mapped} of 25 viewpoints (expected 25, 0 GAP)")
        if authored != 13:
            error(f"standard catalogue has {authored} authored rows, expected 13")
        for vid in by_id:
            if vid not in {item[0] for item in EXPECTED_VIEWPOINTS}:
                error(f"archimate-modeller standard catalogue has unexpected viewpoint id {vid!r}")
    readme_text = read(README) if README.is_file() else ""
    if readme_text:
        for needle in (
            SOURCE_SHA256,
            RULESET,
            "25",
            "2026-12-23",
            "0 GAP",
            "ArchiMate 3.2 specification",
            "migration 0280",
        ):
            if needle not in readme_text:
                error(f"evidence README.md lacks {needle!r}")

elif tag == "ARCHVP.2":
    elements, relationships, targets, rows = load_profile()
    if len(elements) != 61:
        error(f"archimate.rs ELEMENT_KINDS has {len(elements)} kinds, expected 61")
    if len(relationships) != 11:
        error(f"archimate.rs RELATIONSHIP_KINDS has {len(relationships)} kinds, expected 11")
    if len(targets) != 61:
        error(f"archimate.rs MATRIX_TARGETS has {len(targets)} kinds, expected 61")
    if len(set(targets)) != len(targets):
        error("archimate.rs MATRIX_TARGETS lists a kind twice")
    if set(targets) != set(elements):
        error(
            "archimate.rs MATRIX_TARGETS differs from ELEMENT_KINDS: "
            f"missing={sorted(set(elements) - set(targets))} extra={sorted(set(targets) - set(elements))}"
        )
    checker = ROOT / "scripts/ci/check-archimate-matrix.py"
    if not checker.is_file():
        error("scripts/ci/check-archimate-matrix.py is missing")
    else:
        done = subprocess.run(
            [sys.executable, "-I", str(checker)],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        if done.returncode != 0:
            error(
                "check-archimate-matrix.py refused the committed profile: "
                f"{(done.stdout + done.stderr).strip()[:400]}"
            )
    if len(rows) != 671:
        error(f"archimate.rs RELATIONSHIP_MATRIX has {len(rows)} rows, expected 671")
    triples = sum(mask.bit_count() for mask in rows.values())
    if triples != 11443:
        error(f"archimate.rs RELATIONSHIP_MATRIX decodes {triples} triples, expected 11443")
    legal = make_legal(targets, rows)
    skill_text = read(MODELLER)
    checked, edge_rows, problems = check_skill_text(
        skill_text, elements, relationships, legal
    )
    for problem in problems:
        error(problem)
    if checked < 300:
        error(f"expected at least 300 matrix-legal edge segments across the skills, checked {checked}")
    if edge_rows < 23:
        error(f"expected at least 23 authored edge rows across the skills, checked {edge_rows}")
    snapshot = read_json(SNAPSHOT)
    if snapshot is None:
        error("registry-viewpoints.json snapshot is unavailable for the standard catalogue check")
    else:
        standard_rows = standard_catalogue_rows(skill_text)
        snap_by_id = {
            viewpoint.get("id"): viewpoint
            for viewpoint in snapshot.get("viewpoints", [])
            if isinstance(viewpoint, dict)
        }
        if len(standard_rows) != 25:
            error(f"standard catalogue has {len(standard_rows)} rows, expected 25")
        authored_rows = 0
        for cells in standard_rows:
            if len(cells) < 5:
                error("standard catalogue row has fewer than 5 cells")
                continue
            vid = cells[0].strip("`")
            concepts = backticked_tokens(cells[2])
            for concept in concepts:
                if concept not in elements:
                    error(f"{vid}: allowed concept `{concept}` is not a profile element kind")
            expected = snap_by_id.get(vid, {}).get("allowed_concepts")
            if expected is not None and concepts != expected:
                error(f"{vid}: allowed concepts differ from the registry snapshot")
            if "-[" in cells[4]:
                authored_rows += 1
        if authored_rows != 13:
            error(
                f"standard catalogue has {authored_rows} authored edge rows, expected 13"
            )

    # Fail-closed negative fixtures: tampered copies must make the same checker fail.
    def assert_tamper(name, mutated, needles):
        if mutated == skill_text:
            error(f"negative fixture {name}: tamper replacement did not match the skill text")
            return
        with tempfile.TemporaryDirectory(prefix="archimate-viewpoints.") as tmp:
            path = Path(tmp) / "SKILL.md"
            path.write_text(mutated, encoding="utf-8")
            tampered = path.read_text(encoding="utf-8")
            _count, _rows, tampered_problems = check_skill_text(
                tampered, elements, relationships, legal
            )
        joined = "\n".join(tampered_problems)
        if not tampered_problems:
            error(f"negative fixture {name}: tampered copy was accepted (vacuous checker)")
            return
        for needle in needles:
            if needle not in joined:
                error(
                    f"negative fixture {name}: checker did not report {needle!r}: "
                    f"{joined[:300]}"
                )

    unknown_kind = skill_text.replace("-[influence]->", "-[bogus_kind]->", 1)
    assert_tamper(
        "unknown-edge-kind",
        unknown_kind,
        ("bogus_kind", "not one of the 11 profile kinds"),
    )
    illegal_edge = skill_text.replace(
        "capability -[serving]-> value_stream",
        "capability -[composition]-> goal",
        1,
    )
    assert_tamper(
        "illegal-matrix-edge",
        illegal_edge,
        ("not legal under the ArchiMate 3.2 matrix",),
    )
    unknown_concept = skill_text.replace(
        "| `organization` | Organization | `business_actor`",
        "| `organization` | Organization | `ghost_kind`",
        1,
    )
    assert_tamper(
        "unknown-allowed-concept",
        unknown_concept,
        ("ghost_kind", "not a profile element kind"),
    )
    standard_illegal_edge = skill_text.replace(
        "business_actor -[assignment]-> business_role",
        "business_role -[assignment]-> business_actor",
        1,
    )
    assert_tamper(
        "standard-catalogue-illegal-edge",
        standard_illegal_edge,
        ("not legal under the ArchiMate 3.2 matrix",),
    )

elif tag == "ARCHVP.3":
    test_src = read(TESTFILE)
    skill_text = read(MODELLER)
    if not test_src:
        error("crates/domain/tests/profile_viewpoints.rs is unreadable")
    required_tests = [
        "fn cu6_viewpoint_kinds(",
        "fn every_skill_viewpoint_edge_is_matrix_legal(",
        "fn standard_viewpoint_catalogue_is_complete_and_matrix_legal(",
    ]
    for name in required_tests:
        if name not in test_src:
            error(f"profile_viewpoints.rs lacks test {name!r}")
        bare = name.replace("fn ", "").rstrip("(")
        if bare not in skill_text:
            error(f"archimate-modeller skill text does not name test {bare!r}")
    for needle in ("ELEMENT_KINDS", "RELATIONSHIP_KINDS", "relationship_allowed", "endpoint_problems"):
        if needle not in test_src:
            error(f"profile_viewpoints.rs does not use profile check helper {needle!r}")
    match = re.search(
        r"const STANDARD_VIEWPOINTS:\s*\[\(&str,\s*&str\);\s*(\d+)\]\s*=\s*\[(.*?)\];",
        test_src,
        re.S,
    )
    if not match:
        error("profile_viewpoints.rs lacks the STANDARD_VIEWPOINTS constant")
    else:
        declared = int(match.group(1))
        pairs = re.findall(r'\(\s*"([a-z_]+)",\s*"([^"]+)"\s*,?\s*\)', match.group(2))
        if declared != 25:
            error(f"STANDARD_VIEWPOINTS declares {declared} entries, expected 25")
        if len(pairs) != 25:
            error(f"STANDARD_VIEWPOINTS parses {len(pairs)} entries, expected 25")
        if [tuple(pair) for pair in pairs] != EXPECTED_VIEWPOINTS:
            error("STANDARD_VIEWPOINTS ids/names differ from the 25 registry viewpoints")
        if "standard_viewpoint_catalogue_is_complete_and_matrix_legal" not in skill_text:
            error("archimate-modeller skill does not name the standard catalogue test")
    if "### Viewpoints — standard catalogue" not in skill_text:
        error("archimate-modeller skill lacks the ### Viewpoints — standard catalogue section")
    if "25" not in skill_text:
        error("archimate-modeller skill does not state the 25 standard viewpoints")
    doc_text = read(VIEWPOINTS_DOC)
    for needle in (
        "25 standard viewpoints",
        "registry-viewpoints.json",
        "archimate-modeller",
        "archimate_viewpoints.sh",
        "@verify=ARCHVP.1",
        "@verify=ARCHVP.2",
        "@verify=ARCHVP.3",
    ):
        if needle not in doc_text:
            error(f"05-model/VIEWPOINTS.md lacks {needle!r}")
    harness = ROOT / "scripts/ci/tests/archimate_viewpoints.sh"
    if not harness.is_file():
        error("scripts/ci/tests/archimate_viewpoints.sh is missing")
    stale_patterns = [
        re.compile(
            r"(?i)\b(?:five|5)\s+(?:standard\s+|strategy-architect\s+|archimate\s+)?viewpoints?\b"
        ),
        re.compile(r"(?i)\b(?:five|5)\s+(?:standard\s+)?viewpoint\s+keys?\b"),
        re.compile(r"(?i)\b(?:eight|8)\s+(?:standard\s+)?viewpoints?\b"),
        re.compile(r"(?i)\bviewpoints?\s+(?:count|total)\s*[:=]?\s*(?:5|five)\b"),
    ]
    stale_files = [
        MODELLER,
        ROOT / ".claude/skills/strategy-architect/SKILL.md",
        TESTFILE,
        VIEWPOINTS_DOC,
        README,
        ROOT / "scripts/ci/tests/archimate_profile_full.sh",
        ROOT / "scripts/ci/tests/archimate_matrix_crosscheck.sh",
        harness,
        ROOT / "scripts/ci/check-modelling-skills.py",
    ]
    for path in stale_files:
        if not path.is_file():
            error(f"stale-count sweep target {path.relative_to(ROOT)} is missing")
            continue
        text = read(path)
        for pattern in stale_patterns:
            found = pattern.search(text)
            if found:
                error(
                    f"{path.relative_to(ROOT)} carries a stale viewpoint count: "
                    f"{found.group(0)!r}"
                )

else:
    error(f"unknown scenario {tag!r}")
    print(f"usage: {sys.argv[0]} ARCHVP.1|ARCHVP.2|ARCHVP.3", file=sys.stderr)
    sys.exit(2)

if ERRORS:
    for line in ERRORS:
        print(f"FAIL: {line}", file=sys.stderr)
    sys.exit(1)
print(f"ok: {tag} archimate viewpoints scenario passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  ARCHVP.1) run_check ARCHVP.1 ;;
  ARCHVP.2) run_check ARCHVP.2 ;;
  ARCHVP.3) run_check ARCHVP.3 ;;
  *)
    echo "usage: bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.1|ARCHVP.2|ARCHVP.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "archimate_viewpoints: FAIL" >&2
  exit 1
fi
