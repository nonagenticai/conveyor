#!/usr/bin/env python3
"""The modelling skills against the code that governs them.

A skill is prose; the profile, the actions and the index are code and data. This check fails when
the prose stops agreeing with them:

  --skill archimate|uml|bpmn  the skill's notation tables equal the Rust profile
  --actions [skill]            every `allowed-actions:` name is a declared action
  --integration                CLAUDE.md indexes the three skills and the roles hand off
  --plan FILE                  every action token in a proposed plan is a declared action
  --plan FILE --require-model  the plan also names the model lifecycle a diagram needs
  --self-test                  the checker fails on a synthetic bad input
  --all                        every check above except --self-test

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
)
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
        if "RelationshipRule::SameLayer" in block:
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

    notation = section(text, "Notation")
    require(notation is not None, f"{path.name}: no ## Notation section")

    if name == "archimate":
        source = profile(PROFILE_ARCHIMATE)
        elements, relationships = source["elements"], source["relationships"]
        element_sec = subsection(notation, "Element kinds")
        rel_sec = subsection(notation, "Relationships")
        require(
            table_tokens(element_sec) == elements,
            f"{path.name}: element table must equal the 30 ArchiMate kinds "
            f"(missing {sorted(elements - table_tokens(element_sec))}, "
            f"extra {sorted(table_tokens(element_sec) - elements)})",
        )
        require(
            table_tokens(rel_sec) == set(relationships),
            f"{path.name}: relationship table must equal the 11 ArchiMate kinds",
        )
        same = {kind for kind, rule in relationships.items() if rule == "same layer"}
        same_line = next(
            (line for line in (rel_sec or "").splitlines() if "same layer" in line.lower()),
            "",
        )
        require(
            all(f"`{kind}`" in same_line for kind in same),
            f"{path.name}: the same-layer row must name {sorted(same)}",
        )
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
