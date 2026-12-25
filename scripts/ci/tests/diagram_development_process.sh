#!/usr/bin/env bash
# conveyor diagram-development procedure pack — DIAG.1, DIAG.2, DIAG.3, DIAG.4, DIAG.5,
# DIAG.6.
#
# The standardised diagram-development procedure pack assigns every seeded diagram key and BDD
# acceptance artefact to one family, lead role, skill, procedure (PR-DIAG-01..04) and gate:
#   - ArchiMate 3.2 (32 seeded diagram keys) — PR-DIAG-01, archimate-modeller;
#   - UML 2.5.1 (6 seeded diagram keys) — PR-DIAG-02, uml-modeller;
#   - BPMN 2.0 (process_flow) — PR-DIAG-03, bpmn-modeller;
#   - BDD (service BDD and delivery-item BDD) — PR-DIAG-04, bdd-delivery.
#
# Reads committed files only: crates/store/src/architecture.rs (seed_standard_tx),
# seed/organisation.json (jobs), crates/actions/src/**.rs (declared action names),
# crates/domain/src/profile/uml.rs (UML diagram families), the modelling skills and
# docs/plans/procedures/diagram-development-procedures.md. No network, no clock, no database,
# no cargo compile.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/diagram_development_process.sh            # runs DIAG.1..DIAG.6
#   bash scripts/ci/tests/diagram_development_process.sh DIAG.1
#   bash scripts/ci/tests/diagram_development_process.sh DIAG.2
#   ... DIAG.3, DIAG.4, DIAG.5, DIAG.6
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=DIAG.1 every seeded diagram key (39 of the 64 seeded artifact_type rows) appears
#                 exactly once in the diagram-development authoring matrix with its family
#                 (ArchiMate 3.2 / UML 2.5.1 / BPMN 2.0) and one of the three modeller skills;
#                 no missing or extra key, phase/plateau and mandatory flag agree with the seed.
# @verify=DIAG.2 every matrix row has a non-empty When trigger, a lead role that exists in
#                 seed/organisation.json jobs, a PR-DIAG procedure and a skill; PR-DIAG-01
#                 names its 11 ordered lifecycle steps with every lifecycle action registered
#                 in docs/design/data/actions.json, and the gates
#                 architecture.phases_advance, architecture_artifact_model_stale and
#                 architecture.artifacts_approve.
# @verify=DIAG.3 PR-DIAG-02 names the 6 seeded UML keys (business_use_case,
#                 application_use_case, class_diagram, sequence_diagram, component_diagram,
#                 package_diagram), the eight families (class, package, component, use_case,
#                 sequence, activity, state_machine, deployment) and the actions
#                 models.validate, models.publish, models.export_xmi, models.import_xmi.
# @verify=DIAG.4 PR-DIAG-03 names process_flow, both routes (Route A models.create /
#                 models.validate / models.publish / models.render, Route B
#                 procedures.ingest_process / procedures.validate / procedures.review_source /
#                 procedures.publish) and the human review gate.
# @verify=DIAG.5 PR-DIAG-04 names bdd-delivery, the @verify / Definition of Done /
#                 cards.spec_put / cards.spec_get / trace_links.create pieces, the refusal
#                 codes and the ordering rule that BDD never replaces the artefact's own gates.
# @verify=DIAG.6 negative fixtures: a temp copy of the procedure document with a key row
#                 removed, a lead role blanked, a @verify id dropped or duplicated, or a
#                 skill made unknown each fails closed with a named error.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import json
import re
import sys
import tempfile
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

DOC_REL = "docs/plans/procedures/diagram-development-procedures.md"
STORE_REL = "crates/store/src/architecture.rs"
ORG_REL = "seed/organisation.json"
UML_PROFILE_REL = "crates/domain/src/profile/uml.rs"
ACTIONS_SRC = ROOT / "crates" / "actions" / "src"
ACTIONS_MODEL = ACTIONS_SRC / "model"
ACTIONS_JSON = ROOT / "docs" / "design" / "data" / "actions.json"

ARCHIMATE_FAMILY = "ArchiMate 3.2"
UML_FAMILY = "UML 2.5.1"
BPMN_FAMILY = "BPMN 2.0"
BDD_FAMILY = "BDD"
ALLOWED_FAMILIES = {ARCHIMATE_FAMILY, UML_FAMILY, BPMN_FAMILY, BDD_FAMILY}
MODELLER_SKILLS = {"archimate-modeller", "uml-modeller", "bpmn-modeller"}
ALLOWED_SKILLS = MODELLER_SKILLS | {"bdd-delivery"}
FAMILY_PROCEDURE = {
    ARCHIMATE_FAMILY: "PR-DIAG-01",
    UML_FAMILY: "PR-DIAG-02",
    BPMN_FAMILY: "PR-DIAG-03",
    BDD_FAMILY: "PR-DIAG-04",
}
ARCHIMATE_KEYS = frozenset({
    "principle_derivation", "principle_realization", "solution_concept",
    "business_capability_map", "business_footprint", "functional_decomposition",
    "value_stream_stages", "conceptual_data", "logical_data", "data_dissemination",
    "application_communication", "process_application_realization", "application_migration",
    "software_distribution", "platform_decomposition", "processing",
    "environments_locations", "project_context_diagram", "benefits_diagram",
    "organization", "business_process_cooperation", "product",
    "application_cooperation", "application_structure", "application_usage",
    "service_realization", "physical", "requirements_realization", "strategy",
    "outcome_realization", "resource", "layered",
})
UML_KEYS = frozenset({
    "business_use_case", "application_use_case", "class_diagram", "sequence_diagram",
    "component_diagram", "package_diagram",
})
BPMN_KEYS = frozenset({"process_flow"})
UML_FAMILIES = frozenset({
    "class", "package", "component", "use_case", "sequence",
    "activity", "state_machine", "deployment",
})

SEED_RE = re.compile(
    r"let rows: \[[^\]]*; (?P<count>\d+)\] = \["
    r"(?P<body>.*?)\n\s*\];",
    re.S,
)
SEED_TUPLE_RE = re.compile(
    r'\(\s*"([a-z_]+)",\s*"([^"]*)",\s*"([a-z_]+)",\s*"([a-z0-9]+)",\s*"([a-z0-9]+)",'
    r'\s*(true|false),?\s*(?:None|Some\("[^"]*"\))?\s*,?\s*\)'
)


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


def load_json(rel):
    try:
        return json.loads(read(rel))
    except json.JSONDecodeError as exc:
        error(f"{rel} is not JSON: {exc}")
        return {}


def backticked(cell):
    return re.findall(r"`([^`]+)`", cell)


def parse_seed_rows():
    """The 64 (key, name, kind, phase, plateau, mandatory) rows of seed_standard_tx."""
    problems = []
    text = read(STORE_REL)
    match = SEED_RE.search(text)
    if not match:
        return {}, [f"{STORE_REL}: seed_standard_tx rows array not found"]
    declared = int(match.group("count"))
    body = re.sub(r"//[^\n]*", "", match.group("body"))
    tuples = SEED_TUPLE_RE.findall(body)
    if declared != 64:
        problems.append(f"{STORE_REL}: seed standard declares {declared} rows, expected 64")
    if len(tuples) != declared:
        problems.append(
            f"{STORE_REL}: seed standard declares {declared} rows but {len(tuples)} parsed"
        )
    rows = {}
    for key, name, kind, phase, plateau, mandatory in tuples:
        rows[key] = {
            "name": name,
            "kind": kind,
            "phase": phase,
            "plateau": plateau,
            "mandatory": mandatory == "true",
        }
    return rows, problems


def seed_diagrams(rows):
    return {key: row for key, row in rows.items() if row["kind"] == "diagram"}


def parse_matrix(doc_text):
    """Rows of the §1 authoring matrix as 9-cell lists."""
    problems = []
    lines = doc_text.splitlines()
    header = None
    for index, line in enumerate(lines):
        if line.strip().startswith("| Family | Seeded key | Name |"):
            header = index
            break
    if header is None:
        return [], ["authoring matrix table header `| Family | Seeded key | Name |` not found"]
    rows = []
    seen_data = False
    for line in lines[header + 1:]:
        stripped = line.strip()
        if not stripped.startswith("|"):
            if seen_data:
                break
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if all(re.fullmatch(r":?-{3,}:?", cell.replace(" ", "")) for cell in cells):
            continue
        if len(cells) != 9:
            problems.append(
                f"matrix row has {len(cells)} cells, expected 9: {stripped[:100]}"
            )
            continue
        rows.append(cells)
        seen_data = True
    if not rows:
        problems.append("authoring matrix table has no rows")
    return rows, problems


def row_identity(cells, index):
    tokens = backticked(cells[1])
    if tokens:
        return tokens[0]
    name = cells[2] if len(cells) > 2 else ""
    return f"row {index + 1} ({name})" if name else f"row {index + 1}"


def parse_section(doc_text, heading_prefix):
    start = doc_text.find(heading_prefix)
    if start < 0:
        return ""
    tail = doc_text[start + len(heading_prefix):]
    end = re.search(r"\n(?:##|###) ", tail)
    return tail[:end.start()] if end else tail


def extract_numbered(text):
    items = []
    current = None
    for line in text.splitlines():
        match = re.match(r"^\s{0,3}(\d+)\.\s+(.*)$", line)
        if match:
            if current is not None:
                items.append(current)
            current = [int(match.group(1)), match.group(2)]
        elif current is not None and line.startswith("   ") and line.strip() and not line.strip().startswith(("-", "*", "|")):
            current[1] += " " + line.strip()
        elif current is not None:
            items.append(current)
            current = None
    if current is not None:
        items.append(current)
    return [(number, body) for number, body in items]


def declared_actions():
    """The closed action set is the registry `docs/design/data/actions.json`; source strings are
    not proof of registration. `model_names` stays the source-declared model action names."""
    names = set()
    model_names = set()
    problems = []
    try:
        registry = json.loads(ACTIONS_JSON.read_text(encoding="utf-8"))
        names = set(registry.get("actions") or [])
    except (OSError, json.JSONDecodeError) as exc:
        problems.append(f"docs/design/data/actions.json is unreadable: {exc}")
    if not names:
        problems.append("docs/design/data/actions.json declares no actions")
    if not ACTIONS_MODEL.is_dir():
        problems.append(f"{ACTIONS_MODEL} is missing")
    else:
        for path in ACTIONS_MODEL.rglob("*.rs"):
            try:
                text = path.read_text(encoding="utf-8")
            except OSError as exc:
                problems.append(f"{path} is unreadable: {exc}")
                continue
            model_names.update(
                re.findall(r'name\s*=\s*"([a-z][a-z0-9_]*\.[a-z][a-z0-9_.]*)"', text)
            )
    if not model_names:
        problems.append("no declared action names parsed from crates/actions/src/model/*.rs")
    return names, model_names, problems


def check_matrix_keys(doc_text):
    """DIAG.1: exact 39 seeded diagram keys with family, skill and seed metadata."""
    problems = []
    seed, seed_problems = parse_seed_rows()
    problems.extend(seed_problems)
    if not seed:
        return problems
    diagrams = seed_diagrams(seed)
    if len(diagrams) != 39:
        problems.append(f"seed_standard_tx has {len(diagrams)} diagram keys, expected 39")
    expectations = set(ARCHIMATE_KEYS) | set(UML_KEYS) | set(BPMN_KEYS)
    if expectations != set(diagrams):
        problems.append(
            "harness family key sets do not partition the 39 seeded diagram keys "
            f"(missing={sorted(set(diagrams) - expectations)}, extra={sorted(expectations - set(diagrams))})"
        )
    rows, matrix_problems = parse_matrix(doc_text)
    problems.extend(matrix_problems)
    seen = {}
    for index, cells in enumerate(rows):
        family = cells[0]
        if family not in ALLOWED_FAMILIES:
            problems.append(f"matrix row {index + 1} has unknown family {family!r}")
            continue
        if family == BDD_FAMILY:
            skill_tokens = backticked(cells[6])
            if skill_tokens != ["bdd-delivery"]:
                problems.append(
                    f"BDD matrix row {row_identity(cells, index)} skill is {cells[6]!r}, expected bdd-delivery"
                )
            key_tokens = backticked(cells[1])
            for token in key_tokens:
                if token in diagrams:
                    problems.append(
                        f"BDD matrix row {row_identity(cells, index)} claims seeded diagram key {token!r}"
                    )
            continue
        key_tokens = backticked(cells[1])
        if len(key_tokens) != 1:
            problems.append(
                f"matrix row {index + 1} seeded key cell must name exactly one backticked key, "
                f"got {cells[1]!r}"
            )
            continue
        key = key_tokens[0]
        if key not in diagrams:
            problems.append(
                f"matrix row {index + 1} names key {key!r} which is not a seeded diagram key"
            )
            continue
        seen.setdefault(key, []).append(index)
        if key in ARCHIMATE_KEYS:
            expected_family, expected_skill = ARCHIMATE_FAMILY, "archimate-modeller"
        elif key in UML_KEYS:
            expected_family, expected_skill = UML_FAMILY, "uml-modeller"
        elif key in BPMN_KEYS:
            expected_family, expected_skill = BPMN_FAMILY, "bpmn-modeller"
        else:
            problems.append(f"seeded diagram key {key!r} has no family in the harness expectation")
            continue
        if family != expected_family:
            problems.append(
                f"matrix key {key} is family {family!r}, expected {expected_family!r}"
            )
        skill_tokens = backticked(cells[6])
        if len(skill_tokens) != 1:
            problems.append(
                f"matrix key {key} skill cell must name exactly one skill, got {cells[6]!r}"
            )
        elif skill_tokens[0] not in MODELLER_SKILLS:
            problems.append(f"matrix key {key} has unknown skill {skill_tokens[0]!r}")
        elif skill_tokens[0] != expected_skill:
            problems.append(
                f"matrix key {key} skill is {skill_tokens[0]!r}, expected {expected_skill!r}"
            )
        row = diagrams[key]
        name_cell = cells[2].strip()
        if name_cell != row["name"]:
            problems.append(
                f"matrix key {key} name is {name_cell!r}, seeded standard says {row['name']!r}"
            )
        phase_cell = cells[3].lower()
        phase_token = f"{row['phase']}/{row['plateau']}"
        if phase_token not in phase_cell:
            problems.append(
                f"matrix key {key} phase/plateau cell lacks {phase_token!r}: {cells[3]!r}"
            )
        mandatory_label = "mandatory" if row["mandatory"] else "optional"
        if f"{phase_token}, {mandatory_label}" not in phase_cell:
            problems.append(
                f"matrix key {key} mandatory flag cell lacks {mandatory_label!r}: {cells[3]!r}"
            )
    for key, indices in seen.items():
        if len(indices) > 1:
            problems.append(
                f"duplicate seeded diagram key {key!r} appears {len(indices)} times"
            )
    missing = sorted(set(diagrams) - set(seen))
    if missing:
        problems.append(f"seeded diagram key(s) missing from authoring matrix: {missing}")
    extra = sorted(set(seen) - set(diagrams))
    if extra:
        problems.append(f"authoring matrix key(s) not seeded as diagram: {extra}")
    return problems


def parse_jobs():
    org = load_json(ORG_REL)
    jobs = {
        job.get("key")
        for job in org.get("jobs", [])
        if isinstance(job, dict) and isinstance(job.get("key"), str)
    }
    problems = []
    if not jobs:
        problems.append(f"{ORG_REL} has no jobs")
    return jobs, problems


def check_matrix_rows(doc_text):
    """DIAG.2 (matrix part): every row has When, a seeded lead role, procedure and skill."""
    problems = []
    rows, matrix_problems = parse_matrix(doc_text)
    problems.extend(matrix_problems)
    jobs, job_problems = parse_jobs()
    problems.extend(job_problems)
    if not rows:
        return problems
    if not any(cells[0] == BDD_FAMILY for cells in rows):
        problems.append("authoring matrix has no BDD artefact row")
    for index, cells in enumerate(rows):
        ident = row_identity(cells, index)
        family = cells[0]
        if family not in ALLOWED_FAMILIES:
            problems.append(f"matrix row {ident} has unknown family {family!r}")
        when = cells[4].strip()
        if not when or when in ("-", "—", "n/a"):
            problems.append(f"matrix row {ident} has an empty When trigger")
        lead_tokens = backticked(cells[5])
        if not lead_tokens:
            problems.append(f"matrix row {ident} has no lead role (blank role)")
        else:
            for token in lead_tokens:
                if token not in jobs:
                    problems.append(
                        f"matrix row {ident} lead role {token!r} is not a seed/organisation.json job"
                    )
        procedure_tokens = re.findall(r"\bPR-DIAG-0[1-4]\b", cells[7])
        if not procedure_tokens:
            problems.append(f"matrix row {ident} has no PR-DIAG procedure id")
        elif family in FAMILY_PROCEDURE and procedure_tokens[0] != FAMILY_PROCEDURE[family]:
            problems.append(
                f"matrix row {ident} procedure is {procedure_tokens[0]!r}, "
                f"expected {FAMILY_PROCEDURE[family]!r}"
            )
        skill_tokens = backticked(cells[6])
        if not skill_tokens:
            problems.append(f"matrix row {ident} has no skill")
        else:
            if len(skill_tokens) != 1:
                problems.append(
                    f"matrix row {ident} skill cell names more than one skill: {cells[6]!r}"
                )
            for token in skill_tokens:
                if token not in ALLOWED_SKILLS:
                    problems.append(f"matrix row {ident} has unknown skill {token!r}")
    return problems


def check_pragmatic_lifecycle(doc_text):
    """DIAG.2 (PR-DIAG-01 part): 11 ordered lifecycle steps, their actions and gates."""
    problems = []
    section = parse_section(doc_text, "### PR-DIAG-01")
    if not section:
        return ["PR-DIAG-01 section is missing from the procedure document"]
    if "`archimate-modeller`" not in section:
        problems.append("PR-DIAG-01 does not name the archimate-modeller skill")
    steps = extract_numbered(section)
    numbers = [number for number, _body in steps]
    if numbers != list(range(1, 12)):
        problems.append(
            f"PR-DIAG-01 must have 11 ordered numbered steps 1..11, got {numbers}"
        )
    step_body = {number: body for number, body in steps}
    required_tokens = {
        1: ["architecture.profile_get"],
        2: ["models.list", "models.create", "archimate", "3.2"],
        3: ["model_elements.create", "model_relationships.create"],
        4: ["model_views.create", "archimate_view", "meta.viewpoint", "model_views.generate",
            "view_objects.create", "view_connections.create"],
        5: ["models.validate", "models.get", "content_hash"],
        6: ["models.publish"],
        7: ["models.render", "graph_hash"],
        8: ["documents.create", "documents.request_publish", "documents.publish"],
        9: ["architecture.artifacts_create", "artifact_type_id", "document_id", "meta.viewpoint"],
        10: ["architecture.artifacts_link", "trace_links.create"],
        11: ["architecture.artifacts_approve"],
    }
    for number, tokens in required_tokens.items():
        body = step_body.get(number, "")
        for token in tokens:
            if token not in body:
                problems.append(f"PR-DIAG-01 step {number} lacks {token!r}")
    lifecycle_actions = (
        "architecture.profile_get",
        "models.list", "models.create",
        "model_elements.create", "model_relationships.create",
        "model_views.create", "model_views.generate", "view_objects.create", "view_connections.create",
        "models.validate", "models.get",
        "models.publish", "models.render",
        "documents.create", "documents.request_publish", "documents.publish",
        "architecture.artifacts_create", "architecture.artifacts_link", "trace_links.create",
        "architecture.artifacts_approve",
    )
    declared, model_declared, action_problems = declared_actions()
    problems.extend(action_problems)
    for action in lifecycle_actions:
        if action not in declared:
            problems.append(f"PR-DIAG-01 action {action!r} is not a declared action")
    model_actions = [
        action for action in lifecycle_actions
        if action.startswith(("models.", "model_elements.", "model_relationships.",
                              "model_views.", "view_objects.", "view_connections."))
    ]
    for action in model_actions:
        if action not in model_declared:
            problems.append(
                f"PR-DIAG-01 model action {action!r} is not declared in crates/actions/src/model/*.rs"
            )
    for gate in ("architecture.phases_advance", "architecture_artifact_model_stale",
                 "architecture.artifacts_approve"):
        if gate not in section:
            problems.append(f"PR-DIAG-01 does not name gate {gate!r}")
    for role in ("strategic_architect", "domain_architect", "system_architect", "solution_architect"):
        if role not in section:
            problems.append(f"PR-DIAG-01 handoffs do not name {role!r}")
    return problems


def check_uml_procedure(doc_text):
    """DIAG.3: PR-DIAG-02 seeded UML keys, eight families and XMI actions."""
    problems = []
    section = parse_section(doc_text, "### PR-DIAG-02")
    if not section:
        return ["PR-DIAG-02 section is missing from the procedure document"]
    for key in sorted(UML_KEYS):
        if key not in section:
            problems.append(f"PR-DIAG-02 does not name seeded UML key {key!r}")
    tokens = set(backticked(section))
    for family in sorted(UML_FAMILIES):
        if family not in tokens:
            problems.append(f"PR-DIAG-02 does not name UML family `{family}`")
    uml_profile = read(UML_PROFILE_REL)
    match = re.search(r"pub static DIAGRAM_KINDS[^=]*=\s*&\[(.*?)\];", uml_profile, re.S)
    if not match:
        problems.append(f"{UML_PROFILE_REL}: DIAGRAM_KINDS not found")
    else:
        profile_families = set(re.findall(r'"([a-z_]+)"', match.group(1)))
        if profile_families != UML_FAMILIES:
            problems.append(
                f"UML profile DIAGRAM_KINDS is {sorted(profile_families)}, "
                f"expected {sorted(UML_FAMILIES)}"
            )
    if "uml_diagram" not in section or "meta.diagram_kind" not in section:
        problems.append("PR-DIAG-02 does not name `uml_diagram` and `meta.diagram_kind`")
    declared, _model_declared, action_problems = declared_actions()
    problems.extend(action_problems)
    for action in ("models.validate", "models.publish", "models.export_xmi", "models.import_xmi"):
        if action not in section:
            problems.append(f"PR-DIAG-02 does not name action {action!r}")
        if action not in declared:
            problems.append(f"PR-DIAG-02 action {action!r} is not a declared action")
    for role in ("enterprise_architect", "solution_architect", "system_architect"):
        if role not in section:
            problems.append(f"PR-DIAG-02 does not name lead seat {role!r}")
    return problems


def check_bpmn_procedure(doc_text):
    """DIAG.4: PR-DIAG-03 process_flow, both routes and the human review gate."""
    problems = []
    section = parse_section(doc_text, "### PR-DIAG-03")
    if not section:
        return ["PR-DIAG-03 section is missing from the procedure document"]
    folded = " ".join(section.split()).lower()
    for token in ("process_flow", "bpmn-modeller", "programme_architect",
                  "solution_architect", "route a", "route b",
                  "human review gate", "scripts/ci/bpmn-validate.py",
                  "models.render", "crates/render/tests/bpmn.rs", "reconciled"):
        if token not in folded:
            problems.append(f"PR-DIAG-03 does not name {token!r}")
    route_b_index = section.find("#### Route B")
    if route_b_index < 0:
        problems.append("PR-DIAG-03 has no Route B procedure ingestion section")
        route_a, route_b = section, ""
    else:
        route_a = section[:route_b_index]
        route_b = section[route_b_index:]
    for action in ("models.create", "models.validate", "models.publish", "models.render"):
        if action not in route_a:
            problems.append(f"PR-DIAG-03 Route A does not name {action!r}")
    for rule in ("unresolved_endpoint", "flow_endpoint_not_flow_node", "dead_end_event",
                 "unreachable_node", "unbounded_loop", "duplicate_outcome_name"):
        if rule not in folded:
            problems.append(f"PR-DIAG-03 does not name BPMN flow rule {rule!r}")
    for token in ('renderer:"none"', "process_id", "source_asset_id", "converter_version", "process_key"):
        if token not in route_b:
            problems.append(f"PR-DIAG-03 Route B does not name procedure-route metadata {token!r}")
    for action in ("procedures.ingest_process", "procedures.validate",
                   "procedures.review_source", "procedures.publish"):
        if action not in route_b:
            problems.append(f"PR-DIAG-03 Route B does not name {action!r}")
    declared, model_declared, action_problems = declared_actions()
    problems.extend(action_problems)
    actions = (
        "models.create", "models.validate", "models.publish", "models.render",
        "procedures.ingest_process", "procedures.validate", "procedures.review_source",
        "procedures.publish", "architecture.artifacts_create", "architecture.artifacts_link",
        "trace_links.create", "architecture.artifacts_approve",
    )
    for action in actions:
        if action not in declared:
            problems.append(f"PR-DIAG-03 action {action!r} is not a declared action")
    for action in ("models.create", "models.validate", "models.publish", "models.render"):
        if action not in model_declared:
            problems.append(
                f"PR-DIAG-03 model action {action!r} is not declared in crates/actions/src/model/*.rs"
            )
    seed, seed_problems = parse_seed_rows()
    problems.extend(seed_problems)
    row = seed.get("process_flow")
    if row is None:
        problems.append("process_flow is not a seeded artifact_type row")
    elif row["kind"] != "diagram" or row["phase"] != "b" or row["plateau"] != "hld":
        problems.append(
            f"seeded process_flow is {row['kind']}/{row['phase']}/{row['plateau']}, expected diagram/b/hld"
        )
    return problems


def check_bdd_procedure(doc_text):
    """DIAG.5: PR-DIAG-04 BDD artefacts, actions, refusal codes and ordering rule."""
    problems = []
    section = parse_section(doc_text, "### PR-DIAG-04")
    if not section:
        return ["PR-DIAG-04 section is missing from the procedure document"]
    folded = " ".join(section.split()).lower()
    required = (
        "bdd-delivery",
        "@verify",
        "definition of done",
        "invest",
        "cards.spec_put",
        "cards.spec_get",
        "trace_links.create",
        "work_package_scenarios_missing",
        "work_package_dor_unmet",
        "work_package_evidence_unmet",
        "ordering rule",
        "reviewable only with its bdd acceptance scenarios authored",
        "never replace",
        "service bdd",
        "delivery-item",
        "pr-arch-07",
    )
    for token in required:
        if token not in folded:
            problems.append(f"PR-DIAG-04 does not name {token!r}")
    declared, _model_declared, action_problems = declared_actions()
    problems.extend(action_problems)
    for action in ("cards.spec_put", "cards.spec_get", "trace_links.create"):
        if action not in declared:
            problems.append(f"PR-DIAG-04 action {action!r} is not a declared action")
    return problems


def check_verify_block(doc_text):
    """The document's Gherkin block carries unique DIAG.1..DIAG.6 ids and Verify lines."""
    problems = []
    expected = [f"DIAG.{number}" for number in range(1, 7)]
    ids = re.findall(r"@verify=([A-Za-z0-9._-]+)", doc_text)
    duplicates = sorted({value for value in ids if ids.count(value) > 1})
    if duplicates:
        problems.append(f"duplicate @verify id(s): {duplicates}")
    missing = [value for value in expected if value not in ids]
    if missing:
        problems.append(f"missing @verify id(s): {missing}")
    extra = sorted(set(ids) - set(expected))
    if extra:
        problems.append(f"unexpected @verify id(s): {extra}")
    verify_lines = [line.strip() for line in doc_text.splitlines()
                    if line.strip().startswith("Verify:")]
    for number in range(1, 7):
        needle = f"bash scripts/ci/tests/diagram_development_process.sh DIAG.{number}"
        if not any(needle in line for line in verify_lines):
            problems.append(
                f"missing Verify: line pointing at the harness for DIAG.{number}"
            )
    return problems


doc = read(DOC_REL)

if tag == "DIAG.1":
    if not doc:
        error(f"{DOC_REL} is missing")
    else:
        for problem in check_matrix_keys(doc):
            error(problem)

elif tag == "DIAG.2":
    if not doc:
        error(f"{DOC_REL} is missing")
    else:
        for problem in check_matrix_rows(doc):
            error(problem)
        for problem in check_pragmatic_lifecycle(doc):
            error(problem)

elif tag == "DIAG.3":
    if not doc:
        error(f"{DOC_REL} is missing")
    else:
        for problem in check_uml_procedure(doc):
            error(problem)

elif tag == "DIAG.4":
    if not doc:
        error(f"{DOC_REL} is missing")
    else:
        for problem in check_bpmn_procedure(doc):
            error(problem)

elif tag == "DIAG.5":
    if not doc:
        error(f"{DOC_REL} is missing")
    else:
        for problem in check_bdd_procedure(doc):
            error(problem)

elif tag == "DIAG.6":
    if not doc:
        error(f"{DOC_REL} is missing")
    else:
        for problem in check_verify_block(doc):
            error(f"positive: {problem}")
        with tempfile.TemporaryDirectory() as temp_dir:
            temp_root = Path(temp_dir)

            def tampered(name, text):
                path = temp_root / name
                path.write_text(text, encoding="utf-8")
                return path.read_text(encoding="utf-8")

            # 1. remove a seeded key row from the matrix.
            without_row = "\n".join(
                line for line in doc.splitlines() if "`principle_derivation`" not in line
            )
            if without_row == doc:
                error("negative fixture could not remove the principle_derivation matrix row")
            else:
                fixture = tampered("no_key_row.md", without_row)
                problems = check_matrix_keys(fixture)
                if not problems:
                    error("negative fixture accepted: a removed seeded diagram key row")
                elif not any("principle_derivation" in message for message in problems):
                    error(f"negative fixture error did not name the missing key: {problems[:2]}")

            # 2. blank a lead role cell in the matrix.
            lines = doc.splitlines()
            blanked = False
            for index, line in enumerate(lines):
                if line.strip().startswith("|") and "`solution_concept`" in line:
                    cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
                    if len(cells) == 9:
                        cells[5] = ""
                        lines[index] = "| " + " | ".join(cells) + " |"
                        blanked = True
                        break
            if not blanked:
                error("negative fixture could not blank the solution_concept lead role")
            else:
                fixture = tampered("blank_role.md", "\n".join(lines))
                problems = check_matrix_rows(fixture)
                if not problems:
                    error("negative fixture accepted: a blank lead role")
                elif not any("lead role" in message or "role" in message for message in problems):
                    error(f"negative fixture error did not name the role: {problems[:2]}")

            # 3. drop a @verify id from the Gherkin block.
            dropped = doc.replace("@verify=DIAG.4", "@verify-removed")
            if dropped == doc:
                error("negative fixture could not drop @verify=DIAG.4")
            else:
                fixture = tampered("drop_verify.md", dropped)
                problems = check_verify_block(fixture)
                if not problems:
                    error("negative fixture accepted: a dropped @verify id")
                elif not any("DIAG.4" in message for message in problems):
                    error(f"negative fixture error did not name DIAG.4: {problems[:2]}")

            # 4. duplicate a @verify id.
            duplicated = doc.replace("@verify=DIAG.3", "@verify=DIAG.2")
            if duplicated == doc:
                error("negative fixture could not duplicate @verify=DIAG.2")
            else:
                fixture = tampered("duplicate_verify.md", duplicated)
                problems = check_verify_block(fixture)
                if not problems:
                    error("negative fixture accepted: a duplicated @verify id")
                elif not any("duplicate" in message and "DIAG.2" in message for message in problems):
                    error(f"negative fixture error did not name the duplicate: {problems[:2]}")

            # 5. unknown modeller skill in the matrix.
            unknown_skill = doc.replace("`archimate-modeller`", "`unknown-modeller`")
            if unknown_skill == doc:
                error("negative fixture could not replace archimate-modeller")
            else:
                fixture = tampered("unknown_skill.md", unknown_skill)
                problems = check_matrix_keys(fixture)
                if not problems:
                    error("negative fixture accepted: an unknown modeller skill")
                elif not any("unknown skill" in message for message in problems):
                    error(f"negative fixture error did not name the unknown skill: {problems[:2]}")

            # 6. PR-DIAG-01 step loses its model_views.generate action (check_pragmatic_lifecycle).
            renamed_view = doc.replace("`model_views.generate`", "`model_views.regenerate`")
            if renamed_view == doc:
                error("negative fixture could not rename model_views.generate")
            else:
                fixture = tampered("pragmatic_missing_action.md", renamed_view)
                problems = check_pragmatic_lifecycle(fixture)
                if not problems:
                    error("negative fixture accepted: PR-DIAG-01 lost model_views.generate")
                elif not any("model_views.generate" in message for message in problems):
                    error(f"negative fixture error did not name model_views.generate: {problems[:2]}")

            # 7. PR-DIAG-02 loses a seeded UML key (check_uml_procedure).
            renamed_uml = doc.replace("`class_diagram`", "`klass_diagram`")
            if renamed_uml == doc:
                error("negative fixture could not rename class_diagram")
            else:
                fixture = tampered("uml_missing_key.md", renamed_uml)
                problems = check_uml_procedure(fixture)
                if not problems:
                    error("negative fixture accepted: PR-DIAG-02 lost class_diagram")
                elif not any("class_diagram" in message for message in problems):
                    error(f"negative fixture error did not name class_diagram: {problems[:2]}")

            # 8. PR-DIAG-03 loses the human review gate phrase (check_bpmn_procedure).
            lowered_review = re.sub(r"human review gate", "review gate", doc, flags=re.IGNORECASE)
            if lowered_review == doc:
                error("negative fixture could not remove the human review gate phrase")
            else:
                fixture = tampered("bpmn_missing_gate.md", lowered_review)
                problems = check_bpmn_procedure(fixture)
                if not problems:
                    error("negative fixture accepted: PR-DIAG-03 lost the human review gate")
                elif not any("human review gate" in message for message in problems):
                    error(f"negative fixture error did not name the human review gate: {problems[:2]}")

            # 9. PR-DIAG-04 loses a BDD refusal code (check_bdd_procedure).
            renamed_code = doc.replace("work_package_dor_unmet", "work_package_dor_missing")
            if renamed_code == doc:
                error("negative fixture could not rename work_package_dor_unmet")
            else:
                fixture = tampered("bdd_missing_code.md", renamed_code)
                problems = check_bdd_procedure(fixture)
                if not problems:
                    error("negative fixture accepted: PR-DIAG-04 lost work_package_dor_unmet")
                elif not any("work_package_dor_unmet" in message for message in problems):
                    error(f"negative fixture error did not name work_package_dor_unmet: {problems[:2]}")

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)
print(f"ok: {tag} diagram development process scenario passed")
PY
  then
    fail=1
  fi
}

if [ "$#" -gt 1 ]; then
  echo "usage: bash scripts/ci/tests/diagram_development_process.sh [DIAG.1|DIAG.2|DIAG.3|DIAG.4|DIAG.5|DIAG.6]" >&2
  exit 2
fi

scenario="${1:-}"
if [ -z "$scenario" ]; then
  for tag in DIAG.1 DIAG.2 DIAG.3 DIAG.4 DIAG.5 DIAG.6; do
    run_check "$tag"
  done
else
  case "$scenario" in
    DIAG.1 | DIAG.2 | DIAG.3 | DIAG.4 | DIAG.5 | DIAG.6)
      run_check "$scenario"
      ;;
    *)
      echo "usage: bash scripts/ci/tests/diagram_development_process.sh [DIAG.1|DIAG.2|DIAG.3|DIAG.4|DIAG.5|DIAG.6]" >&2
      exit 2
      ;;
  esac
fi

if [ "$fail" -ne 0 ]; then
  echo "diagram_development_process: FAIL" >&2
  exit 1
fi
