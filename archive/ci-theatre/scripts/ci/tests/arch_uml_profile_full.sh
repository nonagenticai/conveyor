#!/usr/bin/env bash
# conveyor — UML 2.5.1 profile completion (WP-1, 2026-12-23): all 25 element kinds, the three
# completed diagram families (eight total) and the unchanged 9 relationship kinds.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_uml_profile_full.sh UMLPROF.1
#   bash scripts/ci/tests/arch_uml_profile_full.sh UMLPROF.2
#   bash scripts/ci/tests/arch_uml_profile_full.sh UMLPROF.3
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=UMLPROF.1 the profile carries all 25 UML 2.5.1 element kinds (10 structure plus the
#                 15 activity/state-machine/deployment constructs), 8 diagram families and the
#                 9 relationship kinds, under ruleset conveyor-uml-2.5.1-v1
# @verify=UMLPROF.2 the uml-modeller skill's element, diagram and seeded tables equal the
#                 profile; the XMI element-type table maps all 25 kinds one-to-one; a tampered
#                 kind fixture is rejected and the real checker accepts the committed skill
# @verify=UMLPROF.3 the relationship endpoint rules (include/extend, message, realization) and
#                 the out-of-profile refusal text agree across profile, skill, validator and
#                 XMI codec
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import re
import subprocess
import sys
import tempfile
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

PROFILE_REL = "crates/domain/src/profile/uml.rs"
SKILL_REL = ".claude/skills/uml-modeller/SKILL.md"
XMI_REL = "crates/render/src/xmi.rs"
VALIDATE_REL = "crates/domain/src/validate.rs"
MODEL_MOD_REL = "crates/actions/src/model/mod.rs"
MODEL_VIEWS_REL = "crates/actions/src/model/model_views.rs"

EXPECTED_ELEMENTS = [
    "class", "interface", "enumeration", "datatype", "package", "component", "object",
    "actor", "use_case", "lifeline",
    "activity", "action", "initial_node", "final_node", "decision_node", "fork_node",
    "join_node",
    "state_machine", "state", "pseudostate", "final_state",
    "node", "device", "artifact", "deployment",
]
EXPECTED_DIAGRAMS = [
    "class", "package", "component", "use_case", "sequence",
    "activity", "state_machine", "deployment",
]
EXPECTED_RELATIONSHIPS = [
    "association", "aggregation", "composition", "generalization", "realization",
    "dependency", "include", "extend", "message",
]


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


def static_body(text, name):
    match = re.search(rf"pub static {name}\b[^=]*=\s*&\[(.*?)\];", text, re.S)
    return match.group(1) if match else ""


def elements(text):
    return re.findall(r'kind:\s*"([a-z_]+)"', static_body(text, "ELEMENT_KINDS"))


def diagrams(text):
    return re.findall(r'"([a-z_]+)"', static_body(text, "DIAGRAM_KINDS"))


def blocks(body, marker):
    out = []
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


def relationships(text):
    parsed = {}
    for block in blocks(static_body(text, "RELATIONSHIP_KINDS"), "RelationshipKind"):
        match = re.search(r'kind:\s*"([a-z_]+)"', block)
        if not match:
            continue
        kind = match.group(1)
        if "RelationshipRule::Any" in block:
            parsed[kind] = ("any", None, None)
        elif "RelationshipRule::Kinds" in block:
            sources = re.search(r"sources:\s*(None|Some\(&\[([^\]]*)\]\))", block)
            targets = re.search(r"targets:\s*(None|Some\(&\[([^\]]*)\]\))", block)

            def names(found):
                if not found or found.group(1) == "None":
                    return None
                return re.findall(r'"([a-z_]+)"', found.group(2) or "")

            parsed[kind] = ("kinds", names(sources), names(targets))
    return parsed


def section(text, title, level=2):
    hashes = "#" * level
    match = re.search(rf"^{hashes} {re.escape(title)}\s*$", text, re.M)
    if not match:
        return None
    start = match.end()
    following = re.search(rf"^{'#' * level} ", text[start:], re.M)
    return text[start : start + following.start()] if following else text[start:]


def subsection(text, title):
    return section(text, title, level=3)


def table_tokens(section_text):
    if section_text is None:
        return set()
    tokens = set()
    for line in section_text.splitlines():
        if line.lstrip().startswith("|"):
            tokens.update(re.findall(r"`([^`]+)`", line))
    return tokens


def first_column_tokens(section_text):
    if section_text is None:
        return set()
    tokens = set()
    for line in section_text.splitlines():
        stripped = line.lstrip()
        if not stripped.startswith("|"):
            continue
        cells = stripped.split("|")
        if len(cells) > 1:
            tokens.update(re.findall(r"`([^`]+)`", cells[1]))
    return tokens


def profile_problems(text):
    """Static profile checks; returns a list of problems for one uml.rs text."""
    problems = []
    els = elements(text)
    if els != EXPECTED_ELEMENTS:
        missing = sorted(set(EXPECTED_ELEMENTS) - set(els))
        extra = sorted(set(els) - set(EXPECTED_ELEMENTS))
        problems.append(
            f"ELEMENT_KINDS is not the 25-kind list in order "
            f"(len={len(els)}, missing={missing}, extra={extra})"
        )
    if len(els) != len(set(els)):
        problems.append("ELEMENT_KINDS lists a kind twice")
    dgs = diagrams(text)
    if dgs != EXPECTED_DIAGRAMS:
        problems.append(f"DIAGRAM_KINDS is {dgs}, expected {EXPECTED_DIAGRAMS}")
    rels = relationships(text)
    if sorted(rels) != sorted(EXPECTED_RELATIONSHIPS):
        problems.append(f"RELATIONSHIP_KINDS is {sorted(rels)}, expected {EXPECTED_RELATIONSHIPS}")
    if 'ruleset: "conveyor-uml-2.5.1-v1"' not in text:
        problems.append("ruleset id conveyor-uml-2.5.1-v1 is missing")
    if 'ruleset_version: "1"' not in text:
        problems.append("ruleset_version is not 1")
    return problems


def parse_xmi_types(xmi_text):
    match = re.search(
        r"const UML_ELEMENT_TYPES: &\[\(&str, &str\)\] = &\[(.*?)\];", xmi_text, re.S
    )
    if not match:
        return None
    return re.findall(r'\("([a-z_]+)",\s*"([A-Za-z]+)"\)', match.group(1))


if tag == "UMLPROF.1":
    text = read(PROFILE_REL)
    for problem in profile_problems(text):
        error(problem)
    if "25 element kinds and 9 relationship kinds" not in text:
        error("uml.rs module header does not state the 25-kind / 9-relationship profile")
    for kind in EXPECTED_ELEMENTS:
        if f'kind: "{kind}"' not in static_body(text, "ELEMENT_KINDS"):
            error(f"ELEMENT_KINDS lacks {kind}")
    for family in EXPECTED_DIAGRAMS:
        if f'"{family}"' not in static_body(text, "DIAGRAM_KINDS"):
            error(f"DIAGRAM_KINDS lacks {family}")
    mod = read("crates/domain/src/profile/mod.rs")
    if "fn uml_profile_has_25_element_kinds_and_9_relationships()" not in mod:
        error("profile/mod.rs lacks the updated 25-kind profile test")

elif tag == "UMLPROF.2":
    profile_text = read(PROFILE_REL)
    els = elements(profile_text)
    dgs = diagrams(profile_text)
    if set(els) != set(EXPECTED_ELEMENTS):
        error(f"profile element kinds are not the 25 expected: {sorted(set(els))}")
    skill = read(SKILL_REL)
    line_count = len(skill.splitlines())
    if not 80 <= line_count <= 240:
        error(f"{SKILL_REL}: {line_count} lines; keep it within 80-240")
    notation = section(skill, "Notation")
    if notation is None:
        error(f"{SKILL_REL}: no ## Notation section")
    else:
        element_tokens = table_tokens(subsection(notation, "Element kinds"))
        if element_tokens != set(els):
            error(
                "skill Element kinds table != profile: "
                f"missing={sorted(set(els) - element_tokens)} extra={sorted(element_tokens - set(els))}"
            )
        diagram_tokens = table_tokens(subsection(notation, "Diagram families"))
        if diagram_tokens != set(dgs):
            error(
                "skill Diagram families table != profile: "
                f"missing={sorted(set(dgs) - diagram_tokens)} extra={sorted(diagram_tokens - set(dgs))}"
            )
        seeded = first_column_tokens(subsection(notation, "Seeded keys"))
        for key in (
            "business_use_case",
            "application_use_case",
            "class_diagram",
            "sequence_diagram",
            "package_diagram",
            "component_diagram",
        ):
            if key not in seeded:
                error(f"skill Seeded keys table lacks {key}")
    if "conveyor-uml-2.5.1-v1" not in skill:
        error("skill lacks ruleset id conveyor-uml-2.5.1-v1")

    xmi = read(XMI_REL)
    mapped = parse_xmi_types(xmi)
    if mapped is None:
        error("xmi.rs UML_ELEMENT_TYPES not found")
    else:
        names = [kind for kind, _ in mapped]
        xmi_types = [xmi_type for _, xmi_type in mapped]
        if len(names) != 25 or len(set(names)) != 25:
            error(f"UML_ELEMENT_TYPES maps {len(names)} kinds ({len(set(names))} distinct), expected 25")
        if set(names) != set(els):
            error(
                "UML_ELEMENT_TYPES differs from the profile: "
                f"missing={sorted(set(els) - set(names))} extra={sorted(set(names) - set(els))}"
            )
        if len(set(xmi_types)) != len(xmi_types):
            error("UML_ELEMENT_TYPES maps two kinds to the same XMI type")
        for kind, xmi_type in mapped:
            if not xmi_type or not xmi_type[0].isupper():
                error(f"UML_ELEMENT_TYPES type for {kind} is not a UML class name: {xmi_type!r}")
        for kind, expected_type in (
            ("activity", "Activity"),
            ("state_machine", "StateMachine"),
            ("node", "Node"),
            ("device", "Device"),
            ("artifact", "Artifact"),
            ("deployment", "Deployment"),
        ):
            if dict(mapped).get(kind) != expected_type:
                error(f"UML_ELEMENT_TYPES maps {kind} to {dict(mapped).get(kind)!r}, expected {expected_type}")

    # Negative fixture: a tampered profile with an invented kind must be rejected by the same
    # static check, and the real checker must accept the committed profile and skill.
    with tempfile.TemporaryDirectory() as temp:
        tampered = profile_text.replace('kind: "class"', 'kind: "invented_kind"', 1)
        if tampered == profile_text:
            error("could not construct the tampered-kind fixture")
        else:
            path = Path(temp) / "uml.rs"
            path.write_text(tampered, encoding="utf-8")
            problems = profile_problems(path.read_text(encoding="utf-8"))
            if not problems:
                error("the tampered-kind fixture was accepted (it must be rejected)")
            elif not any("invented_kind" in problem or "in order" in problem for problem in problems):
                error(f"the tampered-kind fixture was rejected without naming the invented kind: {problems}")
    checker = ROOT / "scripts/ci/check-modelling-skills.py"
    if not checker.is_file():
        error("scripts/ci/check-modelling-skills.py is missing")
    else:
        done = subprocess.run(
            [sys.executable, "-I", str(checker), "--skill", "uml"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
        )
        if done.returncode != 0:
            error(
                "check-modelling-skills.py --skill uml refused the committed skill: "
                f"{(done.stdout + done.stderr).strip()[:400]}"
            )

elif tag == "UMLPROF.3":
    profile_text = read(PROFILE_REL)
    rels = relationships(profile_text)
    if sorted(rels) != sorted(EXPECTED_RELATIONSHIPS):
        error(f"relationship kinds are {sorted(rels)}, expected 9")
    for kind in ("include", "extend"):
        if rels.get(kind) != ("kinds", ["use_case"], ["use_case"]):
            error(f"{kind} must allow use_case -> use_case only, got {rels.get(kind)}")
    if rels.get("message") != ("kinds", ["lifeline"], ["lifeline"]):
        error(f"message must allow lifeline -> lifeline only, got {rels.get('message')}")
    if rels.get("realization") != ("kinds", None, ["interface", "component"]):
        error(f"realization must target interface/component only, got {rels.get('realization')}")
    for kind in ("association", "aggregation", "composition", "generalization", "dependency"):
        if rels.get(kind) != ("any", None, None):
            error(f"{kind} must be unrestricted, got {rels.get(kind)}")

    skill = read(SKILL_REL)
    notation = section(skill, "Notation")
    rel_sec = subsection(notation, "Relationships") if notation is not None else None
    if rel_sec is None:
        error(f"{SKILL_REL}: no ### Relationships subsection")
    else:
        if not set(EXPECTED_RELATIONSHIPS) <= table_tokens(rel_sec):
            error(
                "skill Relationships table misses profile relationships: "
                f"{sorted(set(EXPECTED_RELATIONSHIPS) - table_tokens(rel_sec))}"
            )
        for phrase in ("`use_case` → `use_case`", "`lifeline` → `lifeline`", "`interface`", "`component`"):
            if phrase not in rel_sec:
                error(f"skill Relationships section lacks endpoint rule {phrase!r}")
    for phrase in ("out-of-profile", "diagram_kind", "use_case", "lifeline", "self-approv"):
        if phrase not in skill.lower():
            error(f"skill lacks required refusal clause {phrase!r}")
    skill_lines = skill.splitlines()
    start = next(
        (i for i, line in enumerate(skill_lines) if "meta.diagram_kind" in line and "not one of" in line),
        None,
    )
    refusal = ""
    if start is not None:
        block = [skill_lines[start]]
        for line in skill_lines[start + 1 :]:
            if line.startswith(("  ", "\t")):
                block.append(line)
            else:
                break
        refusal = " ".join(block)
    for family in EXPECTED_DIAGRAMS:
        if f"`{family}`" not in refusal:
            error(f"skill diagram-family refusal line does not name {family}")
    if "is out-of-profile" not in skill:
        error("skill refusal does not state the out-of-profile text")

    validate = read(VALIDATE_REL)
    for family in ("activity", "state_machine", "deployment"):
        if f'"{family}" => Some(&[' not in validate:
            error(f"validate.rs uml_family_element_kinds does not map {family}")
    if "five UML diagram families" in validate:
        error("validate.rs still says five UML diagram families")
    if "is not in profile {}" not in validate:
        error("validate.rs lacks the out-of-profile kind refusal text")
    if "diagram kind {diagram:?} is not in profile" not in validate:
        error("validate.rs lacks the out-of-profile diagram-family refusal text")
    if "!profile.has_diagram_kind(diagram)" not in validate:
        error("validate.rs does not consult profile.has_diagram_kind")
    xmi = read(XMI_REL)
    if "is not in the UML profile" not in xmi:
        error("xmi.rs lacks the out-of-profile refusal report text")
    if "!profile.has_diagram_kind(diagram_kind)" not in xmi:
        error("xmi.rs does not report an unknown UML diagram family")
    model_mod = read(MODEL_MOD_REL)
    if "model-profile-violation" not in model_mod or "out_of_profile" not in model_mod:
        error("actions model profile_violation refusal is missing")
    model_views = read(MODEL_VIEWS_REL)
    if "profile.has_diagram_kind(diagram)" not in model_views:
        error("model_views.rs does not refuse an unknown diagram family at the door")

else:
    error(f"unknown scenario {tag!r}")
    print(
        f"usage: {sys.argv[0]} UMLPROF.1|UMLPROF.2|UMLPROF.3",
        file=sys.stderr,
    )
    sys.exit(2)

if ERRORS:
    for line in ERRORS:
        print(f"FAIL: {line}", file=sys.stderr)
    sys.exit(1)
print(f"ok: {tag} uml profile full scenario passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  UMLPROF.1) run_check UMLPROF.1 ;;
  UMLPROF.2) run_check UMLPROF.2 ;;
  UMLPROF.3) run_check UMLPROF.3 ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_uml_profile_full.sh UMLPROF.1|UMLPROF.2|UMLPROF.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_uml_profile_full: FAIL" >&2
  exit 1
fi
