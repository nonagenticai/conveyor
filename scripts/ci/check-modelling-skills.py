#!/usr/bin/env python3
"""The modelling skills against the code that governs them.

A skill is prose; the profile, the actions and the index are code and data. This check fails when
the prose stops agreeing with them:

  --skill archimate|uml|bpmn  the skill's notation tables equal the Rust profile, and every
                              action it cites is allowed or the named approver handoff
  --actions [skill]            every `allowed-actions:` name is a declared action
  --integration                CLAUDE.md indexes the three skills and the roles hand off
  --plan FILE                  every action token in a proposed plan is a declared action
  --plan FILE --require-model  the plan also names the model lifecycle a diagram needs
  --self-test                  the checker fails on a synthetic bad input
  --all                        every check above except --self-test, plus: every seeded diagram
                              type has exactly one owning skill (the store's seeded standard)

No network, no database, no cargo. Run it with `python3 -I` so a local module cannot shadow the
stdlib.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SKILLS = ROOT / ".claude" / "skills"
PROFILE_ARCHIMATE = ROOT / "crates" / "domain" / "src" / "profile" / "archimate.rs"
PROFILE_UML = ROOT / "crates" / "domain" / "src" / "profile" / "uml.rs"
REGISTRY = ROOT / "crates" / "actions" / "tests" / "registry.rs"
ACTION_SRC = ROOT / "crates" / "actions" / "src"
ARCHITECTURE_STORE = ROOT / "crates" / "store" / "src" / "architecture.rs"
INDEX = ROOT / "CLAUDE.md"

MODELLERS = ("archimate-modeller", "uml-modeller", "bpmn-modeller")
# Only the action families a modelling plan may use. A dotted field path such as
# `meta.diagram_kind` is not an action and must not be read as one.
ACTION_FAMILIES = (
    "models",
    "model_elements",
    "model_relationships",
    "model_views",
    "view_objects",
    "view_connections",
    "architecture",
    "documents",
    "procedures",
    "approvals",
    "governed_assets",
    "processes",
)
# The one action a skill names but never holds: the distinct approver's signature. It is
# exempt from the prose-vs-allowed check (and must itself be a declared action).
HANDOFF_ACTIONS = frozenset({"architecture.artifacts_approve"})
ACTION_RE = re.compile(
    r"\b((?:" + "|".join(ACTION_FAMILIES) + r")\.[a-z][a-z0-9]*(?:_[a-z0-9]+)*)\b"
)
# A file path such as `architecture.rs` is not an action, however action-shaped it looks.
FILE_EXTENSIONS = frozenset(
    {"rs", "py", "md", "json", "toml", "yaml", "yml", "sh", "sql", "ts", "js"}
)


def action_tokens(text: str) -> set[str]:
    return {
        token
        for token in ACTION_RE.findall(text)
        if token.rsplit(".", 1)[1] not in FILE_EXTENSIONS
    }


class Failure(Exception):
    """One check's refusal; the caller prints it and exits 1."""


def read(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except OSError as error:
        raise Failure(f"cannot read {path.relative_to(ROOT)}: {error}") from error


def static_body(text: str, name: str) -> str:
    """The body of `pub static NAME: ... = &[ ... ];`, braces included."""
    match = re.search(rf"pub static {re.escape(name)}\b[^=]*=\s*&\[(.*?)\];", text, re.S)
    if not match:
        raise Failure(f"{name} not found in the profile source")
    return match.group(1)


def blocks(body: str, marker: str) -> list[str]:
    """Balanced `marker { ... }` blocks (the rule bodies nest braces)."""
    out: list[str] = []
    index = 0
    while True:
        start = body.find(marker, index)
        if start < 0:
            return out
        brace = body.find("{", start)
        if brace < 0:
            return out
        depth = 0
        for position in range(brace, len(body)):
            char = body[position]
            if char == "{":
                depth += 1
            elif char == "}":
                depth -= 1
                if depth == 0:
                    out.append(body[brace + 1 : position])
                    index = position + 1
                    break
        else:
            return out


def kind_list(body: str) -> set[str]:
    return set(re.findall(r'kind:\s*"([a-z_]+)"', body))


def profile(path: Path) -> dict[str, object]:
    text = read(path)
    elements = kind_list(static_body(text, "ELEMENT_KINDS"))
    relationships: dict[str, str] = {}
    for block in blocks(static_body(text, "RELATIONSHIP_KINDS"), "RelationshipKind"):
        kind = re.search(r'kind:\s*"([a-z_]+)"', block)
        if not kind:
            continue
        if "RelationshipRule::Matrix" in block:
            relationships[kind.group(1)] = "matrix"
        elif "RelationshipRule::SameLayer" in block:
            relationships[kind.group(1)] = "same layer"
        elif "RelationshipRule::Kinds" in block:
            sources = re.search(r"sources:\s*(None|Some\(&\[([^\]]*)\]\))", block)
            targets = re.search(r"targets:\s*(None|Some\(&\[([^\]]*)\]\))", block)

            def names(match: re.Match[str] | None) -> list[str]:
                if not match or match.group(1) == "None":
                    return []
                return re.findall(r'"([a-z_]+)"', match.group(2) or "")

            relationships[kind.group(1)] = (
                f"{'/'.join(names(sources)) or 'any'} -> "
                f"{'/'.join(names(targets)) or 'any'}"
            )
        else:
            relationships[kind.group(1)] = "any"
    diagrams: set[str] = set()
    if "DIAGRAM_KINDS" in text:
        diagrams = set(re.findall(r'"([a-z_]+)"', static_body(text, "DIAGRAM_KINDS")))
    return {"elements": elements, "relationships": relationships, "diagrams": diagrams}


def archimate_matrix(path: Path) -> tuple[list[str], dict[tuple[str, str], int]]:
    """The ArchiMate registry legality matrix from the profile source.

    Returns (targets, rows): `MATRIX_TARGETS` (the 61 target kinds, bit order) and
    `RELATIONSHIP_MATRIX` mapped `(source_kind, relationship_kind) -> target bitmask`.
    """
    text = read(path)
    targets = re.findall(r'"([a-z_]+)"', static_body(text, "MATRIX_TARGETS"))
    rows: dict[tuple[str, str], int] = {}
    for match in re.finditer(
        r'\("([a-z_]+)",\s*"([a-z_]+)",\s*(0x[0-9a-fA-F]+)\)',
        static_body(text, "RELATIONSHIP_MATRIX"),
    ):
        rows[(match.group(1), match.group(2))] = int(match.group(3), 16)
    return targets, rows


def matrix_legal(targets: list[str], rows: dict[tuple[str, str], int], relationship: str,
                 source_kind: str, target_kind: str) -> bool:
    try:
        bit = targets.index(target_kind)
    except ValueError:
        return False
    mask = rows.get((source_kind, relationship))
    return mask is not None and bool((mask >> bit) & 1)


def section(text: str, title: str, level: int = 2) -> str | None:
    hashes = "#" * level
    match = re.search(rf"^{hashes} {re.escape(title)}\s*$", text, re.M)
    if not match:
        return None
    start = match.end()
    following = re.search(rf"^{'#' * level} ", text[start:], re.M)
    return text[start : start + following.start()] if following else text[start:]


def subsection(text: str, title: str) -> str | None:
    return section(text, title, level=3)


def table_tokens(section_text: str | None) -> set[str]:
    if section_text is None:
        return set()
    tokens: set[str] = set()
    for line in section_text.splitlines():
        if line.lstrip().startswith("|"):
            tokens.update(re.findall(r"`([^`]+)`", line))
    return tokens


def first_column_tokens(section_text: str | None) -> set[str]:
    """The backticked tokens in a table's first cell only.

    A diagram-key table's other columns may name viewpoints, phrases or families in backticks
    (the ArchiMate Viewpoints table does); only the key cell declares an owned key.
    """
    if section_text is None:
        return set()
    tokens: set[str] = set()
    for line in section_text.splitlines():
        stripped = line.lstrip()
        if not stripped.startswith("|"):
            continue
        cells = stripped.split("|")
        if len(cells) > 1:
            tokens.update(re.findall(r"`([^`]+)`", cells[1]))
    return tokens


# The seeded artefact standard: `seed_standard_tx`'s function-local typed array of
# (key, title, kind, phase, plateau, mandatory) tuples. `static_body` cannot read a `let`.
SEED_RE = re.compile(
    r"let rows: \[\(&str, &str, &str, &str, &str, bool\); (?P<count>\d+)\] = \["
    r"(?P<body>.*?)\n\s*\];",
    re.S,
)
SEED_TUPLE_RE = re.compile(
    r'\(\s*"([a-z_]+)",\s*"[^"]*",\s*"([a-z_]+)",\s*"[a-z0-9]+",\s*"[a-z0-9]+",'
    r"\s*(?:true|false)\s*,?\s*\)"
)


def seed_rows(text: str) -> list[tuple[str, str]]:
    """The (key, kind) pairs of the seeded standard; the declared count must match."""
    match = SEED_RE.search(text)
    if not match:
        raise Failure("the seeded artefact standard (seed_standard_tx's typed array) was not found")
    body = re.sub(r"//[^\n]*", "", match.group("body"))
    rows = SEED_TUPLE_RE.findall(body)
    declared = int(match.group("count"))
    require(
        len(rows) == declared,
        f"the seeded standard declares {declared} rows but {len(rows)} parsed; the array shape moved",
    )
    return rows


def seed_diagram_keys(text: str) -> set[str]:
    return {key for key, kind in seed_rows(text) if kind == "diagram"}


# The section of each skill that declares the diagram keys it owns. ArchiMate's Viewpoints
# table already has one cell per key; UML and BPMN declare theirs under `### Seeded keys`.
KEY_TABLES = {"archimate": "Viewpoints", "uml": "Seeded keys", "bpmn": "Seeded keys"}


def skill_key_table(name: str, root: Path = ROOT) -> set[str]:
    path = root / ".claude" / "skills" / f"{name}-modeller" / "SKILL.md"
    notation = section(read(path), "Notation")
    require(notation is not None, f"{path.name}: no ## Notation section")
    return first_column_tokens(subsection(notation, KEY_TABLES[name]))


def seed_coverage_failures(owned: dict[str, set[str]], seeded: set[str]) -> list[str]:
    """Every seeded diagram key has exactly one owning skill, and no skill invents one."""
    failures: list[str] = []
    union = set().union(*owned.values()) if owned else set()
    missing = sorted(seeded - union)
    if missing:
        failures.append(f"seeded diagram key(s) with no owning skill: {missing}")
    extra = sorted(union - seeded)
    if extra:
        failures.append(f"key(s) declared by a skill but not seeded as a diagram: {extra}")
    owners: dict[str, list[str]] = {}
    for name, keys in owned.items():
        for key in keys:
            owners.setdefault(key, []).append(name)
    duplicated = sorted(
        f"{key} ({', '.join(names)})" for key, names in owners.items() if len(names) > 1
    )
    if duplicated:
        failures.append(f"key(s) owned by more than one skill: {duplicated}")
    return failures


def prose_action_failures(
    text: str, allowed: list[str] | set[str], handoff: frozenset[str] = HANDOFF_ACTIONS
) -> list[str]:
    """Every action a skill cites is either allowed for it or the named approver handoff."""
    permitted = set(allowed) | set(handoff)
    return sorted(action_tokens(text) - permitted)


def check_seed_coverage(root: Path = ROOT) -> int:
    seeded = seed_diagram_keys(read(root / "crates" / "store" / "src" / "architecture.rs"))
    owned = {name: skill_key_table(name, root) for name in ("archimate", "uml", "bpmn")}
    failures = seed_coverage_failures(owned, seeded)
    require(not failures, "; ".join(failures))
    return len(seeded)


def frontmatter(text: str, path: Path) -> dict[str, object]:
    if not text.startswith("---\n"):
        raise Failure(f"{path.name} has no YAML frontmatter")
    end = text.find("\n---", 4)
    if end < 0:
        raise Failure(f"{path.name} frontmatter is not closed")
    raw = text[4:end]
    name = re.search(r"^name:\s*(\S+)\s*$", raw, re.M)
    description = re.search(r"^description:\s*(.+)$", raw, re.M)
    if not name or not description:
        raise Failure(f"{path.name} frontmatter needs name and description")
    actions: list[str] = []
    if re.search(r"^allowed-actions:\s*$", raw, re.M):
        for line in raw.splitlines():
            item = re.match(r"^\s+-\s+(\S+)\s*$", line)
            if item:
                actions.append(item.group(1))
    return {
        "name": name.group(1),
        "description": description.group(1).strip(),
        "actions": actions,
    }


def declared_actions() -> set[str]:
    names = set(re.findall(r'"([a-z_]+\.[a-z_]+)"', read(REGISTRY)))
    for path in ACTION_SRC.rglob("*.rs"):
        names.update(
            re.findall(r'name\s*=\s*"([a-z_]+\.[a-z_]+)"', read(path))
        )
    return names


def require(condition: bool, message: str) -> None:
    if not condition:
        raise Failure(message)


def check_skill(name: str, root: Path = ROOT) -> None:
    path = root / ".claude" / "skills" / f"{name}-modeller" / "SKILL.md"
    text = read(path)
    meta = frontmatter(text, path)
    require(meta["name"] == f"{name}-modeller", f"{path.name}: name must be {name}-modeller")
    require(
        str(meta["description"]).lower().startswith("use when"),
        f"{path.name}: description must start with 'Use when'",
    )
    lines = len(text.splitlines())
    require(80 <= lines <= 240, f"{path.name}: {lines} lines; keep it within 80-240")
    require(len(meta["actions"]) >= 4, f"{path.name}: name at least four allowed-actions")
    stray = prose_action_failures(text, meta["actions"])
    require(
        not stray,
        f"{path.name}: action(s) cited in the skill but not in allowed-actions: {stray}",
    )

    notation = section(text, "Notation")
    require(notation is not None, f"{path.name}: no ## Notation section")

    if name == "archimate":
        source = profile(PROFILE_ARCHIMATE)
        elements, relationships = source["elements"], source["relationships"]
        element_sec = subsection(notation, "Element kinds")
        rel_sec = subsection(notation, "Relationships")
        require(
            table_tokens(element_sec) == elements,
            f"{path.name}: element table must equal the {len(elements)} ArchiMate kinds "
            f"(missing {sorted(elements - table_tokens(element_sec))}, "
            f"extra {sorted(table_tokens(element_sec) - elements)})",
        )
        require(
            table_tokens(rel_sec) == set(relationships),
            f"{path.name}: relationship table must equal the 11 ArchiMate kinds",
        )
        require(
            all(rule == "matrix" for rule in relationships.values()),
            f"{path.name}: every ArchiMate relationship must be RelationshipRule::Matrix",
        )
        matrix_line = next(
            (line for line in (rel_sec or "").splitlines() if "matrix" in line.lower()),
            "",
        )
        require(
            all(f"`{kind}`" in matrix_line for kind in relationships),
            f"{path.name}: the matrix row must name {sorted(relationships)}",
        )
        targets, rows = archimate_matrix(PROFILE_ARCHIMATE)
        require(len(targets) == 61, f"{path.name}: MATRIX_TARGETS has {len(targets)} kinds, expected 61")
        triples = sum(mask.bit_count() for mask in rows.values())
        require(triples == 11443, f"{path.name}: the registry matrix carries {triples} triples, expected 11443")
        require("conveyor-archimate-3.2-v1" in text, f"{path.name}: ruleset id missing")
        for phrase in ("out-of-profile", "viewpoint", "entries", "graph_hash", "self-approv"):
            require(phrase in text.lower(), f"{path.name}: refusal clause {phrase!r} missing")

    elif name == "uml":
        source = profile(PROFILE_UML)
        elements, relationships = source["elements"], source["relationships"]
        diagrams = source["diagrams"]
        element_sec = subsection(notation, "Element kinds")
        rel_sec = subsection(notation, "Relationships")
        diagram_sec = subsection(notation, "Diagram families")
        require(
            table_tokens(element_sec) == elements,
            f"{path.name}: element table must equal the 10 UML kinds "
            f"(missing {sorted(elements - table_tokens(element_sec))})",
        )
        tokens = table_tokens(rel_sec)
        require(
            set(relationships) <= tokens,
            f"{path.name}: relationship table misses {sorted(set(relationships) - tokens)}",
        )
        require(
            table_tokens(diagram_sec) == diagrams,
            f"{path.name}: diagram table must equal {sorted(diagrams)}",
        )
        require("conveyor-uml-2.5.1-v1" in text, f"{path.name}: ruleset id missing")
        for phrase in ("diagram_kind", "use_case", "lifeline", "self-approv"):
            require(phrase in text.lower(), f"{path.name}: clause {phrase!r} missing")
        require(
            "`use_case` → `use_case`" in (rel_sec or ""),
            f"{path.name}: include/extend must connect use_case to use_case",
        )
        require(
            "`lifeline` → `lifeline`" in (rel_sec or ""),
            f"{path.name}: message must connect lifeline to lifeline",
        )
        require(
            "`interface`" in (rel_sec or "") and "`component`" in (rel_sec or ""),
            f"{path.name}: realization must target interface or component",
        )

    elif name == "bpmn":
        order = [
            "procedures.ingest_process",
            "procedures.validate",
            "procedures.review_source",
            "procedures.publish",
        ]
        positions = [text.find(action) for action in order]
        require(all(position >= 0 for position in positions), f"{path.name}: lifecycle action missing")
        require(
            positions == sorted(positions),
            f"{path.name}: the lifecycle must be ingest -> validate -> review -> publish",
        )
        require('"none"' in text or "`none`" in text, f"{path.name}: meta.renderer none missing")
        require(
            "no BPMN-to-image renderer" in text,
            f"{path.name}: the no-renderer honesty clause is missing",
        )
        require("models." not in text, f"{path.name}: BPMN must not claim the models family")
        require("graph_hash" not in text, f"{path.name}: BPMN must not claim graph_hash")
        require("SVG" not in text, f"{path.name}: BPMN must not claim SVG")
        require("self-review" in text.lower(), f"{path.name}: the human gate clause is missing")
    else:
        raise Failure(f"unknown skill {name!r}")


def check_actions(name: str | None, root: Path = ROOT) -> None:
    known = declared_actions()
    undeclared_handoffs = sorted(set(HANDOFF_ACTIONS) - known)
    require(
        not undeclared_handoffs,
        f"the handoff exemption names undeclared action(s) {undeclared_handoffs}",
    )
    targets = [name] if name else ["archimate", "uml", "bpmn"]
    for target in targets:
        path = root / ".claude" / "skills" / f"{target}-modeller" / "SKILL.md"
        meta = frontmatter(read(path), path)
        missing = [action for action in meta["actions"] if action not in known]
        require(not missing, f"{path.name}: unknown action(s) {missing}")


def check_integration(root: Path = ROOT) -> None:
    index = read(INDEX)
    for skill in MODELLERS:
        require(
            skill in index,
            f"CLAUDE.md: no roles-table row for {skill}",
        )
    roles = ("programme-architect", "solution-architect", "standards-author")
    for role in roles:
        path = root / ".claude" / "skills" / role / "SKILL.md"
        text = read(path)
        handoffs = section(text, "Handoffs")
        require(handoffs is not None, f"{path.name}: no ## Handoffs section")
        require(
            any(skill in handoffs for skill in MODELLERS),
            f"{path.name}: Handoffs does not name a modelling skill",
        )


MODEL_LIFECYCLE = (
    "models.create",
    "model_elements.create",
    "models.validate",
    "models.publish",
    "models.render",
    "architecture.artifacts_create",
)


def check_plan(path: Path) -> None:
    text = read(path)
    known = declared_actions()
    unknown = sorted(token for token in action_tokens(text) if token not in known)
    require(not unknown, f"{path.name}: unknown action(s) {unknown}")


def check_model_lifecycle(text: str) -> None:
    """A diagram plan without the model lifecycle is the baseline this skill exists to fix."""
    missing = [action for action in MODEL_LIFECYCLE if action not in text]
    require(not missing, f"the plan misses the model lifecycle: {missing}")


def self_test() -> None:
    # The checker's own failure paths, so a green run is not a checker that never fails.
    try:
        require(False, "synthetic")
    except Failure:
        pass
    else:
        raise Failure("require() accepted a false condition")
    try:
        check_plan_text("architecture.invented", {"architecture.artifacts_create"})
    except Failure:
        pass
    else:
        raise Failure("check_plan_text accepted an unknown action")
    check_plan_text("architecture.artifacts_create", {"architecture.artifacts_create"})
    tokens = action_tokens("meta.diagram_kind architecture.rs models.create")
    require(tokens == {"models.create"}, f"action_tokens read a non-action: {sorted(tokens)}")
    try:
        frontmatter("no frontmatter", Path("x.md"))
    except Failure:
        pass
    else:
        raise Failure("frontmatter() accepted a document without frontmatter")
    # The prose cross-check: a cited action outside allowed-actions fails, unless it is the
    # named approver handoff.
    require(
        prose_action_failures("approvals.request", set()) == ["approvals.request"],
        "prose_action_failures accepted a cited action outside allowed-actions",
    )
    require(
        prose_action_failures("architecture.artifacts_approve", set()) == [],
        "prose_action_failures refused the named approver handoff",
    )
    require(
        prose_action_failures("approvals.request", {"approvals.request"}) == [],
        "prose_action_failures refused an allowed action",
    )
    # The seeded-key coverage: one owner per seeded diagram key, none unowned, none invented.
    seeded = {"a", "b"}
    require(
        seed_coverage_failures({"x": {"a"}, "y": {"b"}}, seeded) == [],
        "seed_coverage_failures refused a complete, disjoint set",
    )
    require(
        seed_coverage_failures({"x": {"a"}}, seeded),
        "seed_coverage_failures accepted an unowned seeded key",
    )
    require(
        seed_coverage_failures({"x": {"a", "b"}, "y": {"a"}}, seeded),
        "seed_coverage_failures accepted a key owned twice",
    )
    require(
        seed_coverage_failures({"x": {"a", "b", "c"}}, seeded),
        "seed_coverage_failures accepted a key the seed does not carry",
    )
    # The seed parser: the typed count, the tuple shape, comments and non-diagram rows.
    mini = (
        "let rows: [(&str, &str, &str, &str, &str, bool); 2] = [\n"
        '    ("a", "A", "diagram", "b", "hld", false),\n'
        '    // ("ghost", "Ghost", "diagram", "b", "hld", false),\n'
        '    ("b", "B", "catalog", "b", "hld", false),\n'
        "    ];\n"
    )
    require(
        seed_rows(mini) == [("a", "diagram"), ("b", "catalog")],
        "seed_rows must skip comments and keep non-diagram rows",
    )
    try:
        seed_rows(mini.replace("; 2]", "; 3]"))
    except Failure:
        pass
    else:
        raise Failure("seed_rows accepted a declared count that does not match the parsed rows")
    require(
        first_column_tokens("| `a` | `not_a_key` |\n|---|---|") == {"a"},
        "first_column_tokens read a second-column backtick as an owned key",
    )
    print("self-test: ok")


def check_plan_text(text: str, known: set[str]) -> None:
    unknown = sorted(token for token in action_tokens(text) if token not in known)
    require(not unknown, f"unknown action(s) {unknown}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--skill", choices=("archimate", "uml", "bpmn"))
    parser.add_argument("--actions", nargs="?", const="", choices=("", "archimate", "uml", "bpmn"))
    parser.add_argument("--integration", action="store_true")
    parser.add_argument("--plan", type=Path)
    parser.add_argument("--require-model", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--all", action="store_true")
    args = parser.parse_args()

    if not any((args.skill, args.actions is not None, args.integration, args.plan, args.self_test, args.all)):
        parser.error("choose a check: --skill, --actions, --integration, --plan, --self-test or --all")

    try:
        if args.self_test:
            self_test()
        if args.all:
            for name in ("archimate", "uml", "bpmn"):
                check_skill(name)
                print(f"skill {name}: ok")
            check_actions(None)
            print("actions: ok")
            check_integration()
            print("integration: ok")
            keys = check_seed_coverage()
            print(f"seed coverage: ok ({keys} diagram keys)")
        if args.skill:
            check_skill(args.skill)
            print(f"skill {args.skill}: ok")
        if args.actions is not None:
            check_actions(args.actions or None)
            print("actions: ok")
        if args.integration:
            check_integration()
            print("integration: ok")
        if args.plan:
            check_plan(args.plan)
            if args.require_model:
                check_model_lifecycle(read(args.plan))
            print(f"plan {args.plan}: ok")
    except Failure as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
