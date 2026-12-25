#!/usr/bin/env bash
# conveyor#3162 — WP-12 (#3162 C-U7): strategy-architect skill, viewpoints and allowlist
# (offline static harness).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_strategy_architect.sh CU7.1
#   bash scripts/ci/tests/arch_strategy_architect.sh CU7.2
#   bash scripts/ci/tests/arch_strategy_architect.sh CU7.3
#   bash scripts/ci/tests/arch_strategy_architect.sh CU7.4
#
# Reads committed files only — the skill playbooks, the action registry
# (docs/design/data/actions.json), the profile kinds, the test arrays, the harness page and the
# repo CLAUDE.md: no network, no clock, no database, no cargo compile. The Rust tests
# (`skill_allowlists.rs` cu6_*, `profile_viewpoints.rs`) carry the compile/runtime verdict, which
# is preflight/PR CI only; this harness checks their source shape and the skill/viewpoint facts.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=CU7.1 `.claude/skills/strategy-architect/SKILL.md` lists machine-grantable actions from
#                 models.*, model_elements.create, model_relationships.create,
#                 architecture.artifacts_*, strategy.*, campaign.create, trace_links.*,
#                 benefits.trace, capabilities.* and value_streams.* (all in the action registry),
#                 and no approve/decide action.
# @verify=CU7.2 a temporary allowlist containing architecture.board_decide or
#                 strategy.claim.approve fails the allowlist check naming the forbidden action;
#                 a clean allowlist from the declared families passes.
# @verify=CU7.3 the archimate-modeller viewpoint table carries stakeholder_map,
#                 driver_goal_objective, business_capability_map, value_stream_map and
#                 benefits_diagram with a viewpoint and an edge set each, and every edge kind
#                 named is one of the 11 profile relationship kinds
#                 (crates/domain/src/profile/archimate.rs:RELATIONSHIP_KINDS); an unknown edge
#                 kind fails the check.
# @verify=CU7.4 strategy-architect is in `ROLE_SKILLS` (harness_role_skills.rs) and
#                 `ROLE_PLAYBOOKS` (skill_allowlists.rs), marked harness-only on the harness page,
#                 and has its owner-directed `CLAUDE.md` § Roles row; the allowlist/viewpoint
#                 tests cu6_strategy_architect_allowlist, cu6_forbidden_approval_rejected and
#                 cu6_viewpoint_kinds exist.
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
import sys
import tempfile
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

SKILL_REL = ".claude/skills/strategy-architect/SKILL.md"
MODELLER_REL = ".claude/skills/archimate-modeller/SKILL.md"
ACTIONS_REL = "docs/design/data/actions.json"
PROFILE_REL = "crates/domain/src/profile/archimate.rs"
ALLOWLIST_TEST_REL = "crates/actions/tests/skill_allowlists.rs"
HARNESS_TEST_REL = "crates/actions/tests/harness_role_skills.rs"
VIEWPOINT_TEST_REL = "crates/domain/tests/profile_viewpoints.rs"
PAGE_REL = "docs/plans/inception/agent-layer/harness-role-skills.md"
CLAUDE_REL = "CLAUDE.md"

FAMILIES = (
    "models.",
    "model_elements.create",
    "model_relationships.create",
    "architecture.artifacts_",
    "strategy.",
    "campaign.create",
    "trace_links.",
    "benefits.trace",
    "capabilities.",
    "value_streams.",
)
VIEWPOINT_KEYS = (
    "stakeholder_map",
    "driver_goal_objective",
    "business_capability_map",
    "value_stream_map",
    "benefits_diagram",
)


def fail(message):
    ERRORS.append(message)


def allowed_actions(text):
    match = re.match(r"^---\n(.*?)\n---", text, re.S)
    if not match:
        raise SystemExit("the skill has no closed YAML frontmatter block")
    yaml = match.group(1)
    block = re.search(r"^allowed-actions:\s*\n((?:[ \t]+- .*\n?)+)", yaml, re.M)
    if not block:
        return []
    return [line.strip()[2:].strip() for line in block.group(1).splitlines() if line.strip()]


def in_family(action):
    return any(action == f or action.startswith(f) for f in FAMILIES)


def approval_like(action):
    return any(("approv" in seg or "decid" in seg) for seg in action.split("."))


def registry_actions():
    payload = json.loads((ROOT / ACTIONS_REL).read_text(encoding="utf-8"))
    return set(payload["actions"])


def machine_denied():
    """The machine floor lists from crates/actions/src/channel/mod.rs."""
    source = (ROOT / "crates/actions/src/channel/mod.rs").read_text(encoding="utf-8")

    def const_names(name):
        match = re.search(rf"pub const {name}: \[&str; \d+\] = \[(.*?)\];", source, re.S)
        if not match:
            raise SystemExit(f"{name} not found in channel/mod.rs")
        return set(re.findall(r'"([^"]+)"', match.group(1)))

    return (
        const_names("MACHINE_DENIED_RESOURCES"),
        const_names("MACHINE_DENIED_ACTIONS"),
        const_names("MACHINE_DENIED_SCOPES"),
    )


def action_scopes():
    """Each declared action's `scopes` list, read from the `#[crate::action(...)]` blocks."""
    found = {}
    for path in sorted((ROOT / "crates/actions/src").rglob("*.rs")):
        text = path.read_text(encoding="utf-8", errors="ignore")
        for block in re.finditer(r"#\[crate::action\((.*?)\)\]", text, re.S):
            body = block.group(1)
            name = re.search(r'name\s*=\s*"([^"]+)"', body)
            scopes = re.search(r"scopes\s*=\s*\[(.*?)\]", body, re.S)
            if name:
                found[name.group(1)] = (
                    re.findall(r'"([^"]+)"', scopes.group(1)) if scopes else []
                )
    return found


def strategy_architect_violations(actions, registry):
    found = []
    denied_resources, denied_actions, denied_scopes = machine_denied()
    scopes = action_scopes()
    for action in actions:
        if action not in registry:
            found.append(f"{action}: not in the action registry")
        if not in_family(action):
            found.append(f"{action}: outside the strategy-architect action families")
        if action.split(".", 1)[0] in denied_resources or action in denied_actions:
            found.append(f"{action}: machine-forbidden (the channel floor closes it)")
        if set(scopes.get(action, [])) & denied_scopes:
            found.append(f"{action}: machine-forbidden scope (the channel floor closes it)")
        if approval_like(action):
            found.append(
                f"{action}: forbidden approve/decide action in the strategy-architect allowlist"
            )
    return found


def first_cell(line):
    line = line.strip()
    if not line.startswith("|"):
        return None
    rest = line[1:]
    if "|" not in rest:
        return None
    return rest.split("|", 1)[0].strip()


def second_cell(line):
    line = line.strip()
    if not line.startswith("|"):
        return None
    rest = line[1:]
    if rest.count("|") < 2:
        return None
    return rest.split("|")[1].strip()


def edge_kinds(cell):
    return re.findall(r"-\[([^\]\s]+)\]->", cell)


def viewpoint_cell(text, key):
    needle = f"`{key}`"
    in_section = False
    for line in text.splitlines():
        if line.startswith("### "):
            in_section = line.strip().startswith("### Viewpoints")
            continue
        if not in_section:
            continue
        if line.startswith("## "):
            break
        cell = first_cell(line)
        if cell is not None and needle in cell:
            return second_cell(line)
    return None


def edge_cell(text, key):
    needle = f"`{key}`"
    in_table = False
    for line in text.splitlines():
        if line.strip().startswith("| Diagram key | Edges"):
            in_table = True
            continue
        if in_table:
            if not line.strip().startswith("|"):
                break
            cell = first_cell(line)
            if cell is not None and needle in cell:
                rest = line.strip()[1:]
                return rest.split("|", 1)[1]
    return None


def profile_kinds():
    source = (ROOT / PROFILE_REL).read_text(encoding="utf-8")
    block = re.search(r"pub static RELATIONSHIP_KINDS:.*?=\s*&\[(.*?)\n\];", source, re.S)
    if not block:
        raise SystemExit("RELATIONSHIP_KINDS not found in the profile")
    return re.findall(r'kind:\s*"([^"]+)"', block.group(1))


def check_viewpoints(text, kinds):
    problems = []
    kinds_set = set(kinds)
    for key in VIEWPOINT_KEYS:
        view = viewpoint_cell(text, key)
        if not view or view == "---":
            problems.append(f"{key}: no viewpoint row in ### Viewpoints")
        cell = edge_cell(text, key)
        if cell is None:
            problems.append(f"{key}: no edge set row in the viewpoints edge table")
            continue
        found = edge_kinds(cell)
        if not found:
            problems.append(f"{key}: edge set names no relationship kind")
        for kind in found:
            if kind not in kinds_set:
                problems.append(f"{key}: edge kind `{kind}` is not one of the 11 profile kinds")
    return problems


PINNED_DIRECTIONS = (
    (
        "business_capability_map",
        "capability -[realization]-> course_of_action",
        "course_of_action -[realization]-> capability",
    ),
    (
        "value_stream_map",
        "value_stream -[realization]-> outcome",
        "outcome -[realization]-> value_stream",
    ),
)


def check_pinned_direction(text):
    """Pinned edge directions (03 §3.1); a reversed edge is profile-legal by kind, so assert it."""
    problems = []
    for key, forward, reverse in PINNED_DIRECTIONS:
        cell = edge_cell(text, key) or ""
        if forward not in cell:
            problems.append(f"{key}: missing the pinned {forward}")
        if reverse in text:
            problems.append(f"{key}: the pinned direction is reversed ({reverse})")
    return problems


def array_items(rel, const_name):
    source = (ROOT / rel).read_text(encoding="utf-8")
    match = re.search(
        rf"const {const_name}: \[&str; (\d+)\] = \[(.*?)\];", source, re.S
    )
    if not match:
        raise SystemExit(f"const {const_name} not found in {rel}")
    declared = int(match.group(1))
    items = re.findall(r'"([^"]+)"', match.group(2))
    return declared, items


if tag == "CU7.1":
    skill = (ROOT / SKILL_REL).read_text(encoding="utf-8")
    actions = allowed_actions(skill)
    if not actions:
        fail("the skill declares no allowed-actions")
    registry = registry_actions()
    for problem in strategy_architect_violations(actions, registry):
        fail(problem)
    for family in FAMILIES:
        if not any(a == family or a.startswith(family) for a in actions):
            fail(f"the allowlist names no action from the required family {family}")
    for line in skill.splitlines():
        if line.startswith("name:") and line.split(":", 1)[1].strip() != "strategy-architect":
            fail(f"frontmatter name is not strategy-architect: {line}")
    if "Harness-only" not in skill and "harness-only" not in skill:
        fail("the skill does not state its harness-only disposition")
    if ERRORS:
        print("\n".join(ERRORS), file=sys.stderr)
        raise SystemExit(1)
    print(
        f"ok: CU7.1 strategy-architect allowlist holds {len(actions)} machine-grantable actions "
        "across the 10 required families and no approve/decide action"
    )

elif tag == "CU7.2":
    registry = registry_actions()
    temp = ["models.get", "architecture.board_decide", "strategy.claim.approve"]
    problems = strategy_architect_violations(temp, registry)
    joined = "\n".join(problems)
    for action in ("architecture.board_decide", "strategy.claim.approve"):
        if action not in joined:
            fail(f"temporary allowlist with {action} was not refused naming the action")
    if "forbidden approve/decide action" not in joined:
        fail("the refusal does not state the approve/decide rule")
    clean = [
        "models.get",
        "model_elements.create",
        "model_relationships.create",
        "architecture.artifacts_create",
        "strategy.set_get",
        "campaign.create",
        "trace_links.create",
        "benefits.trace",
        "capabilities.list",
        "value_streams.list",
    ]
    clean_problems = strategy_architect_violations(clean, registry)
    if clean_problems:
        fail("a clean allowlist from the declared families was refused: " + "; ".join(clean_problems))
    # The Rust allowlist test is the compile/runtime arm of this scenario; assert its source
    # carries the same predicate and both forbidden names so a regression cannot go unseen here.
    rust = (ROOT / ALLOWLIST_TEST_REL).read_text(encoding="utf-8")
    for needle in (
        "fn is_approval_or_decision(",
        "fn strategy_architect_violations(",
        "fn cu6_forbidden_approval_rejected(",
        "architecture.board_decide",
        "strategy.claim.approve",
        "forbidden approve/decide action",
    ):
        if needle not in rust:
            fail(f"skill_allowlists.rs is missing the forbid predicate/name: {needle}")
    if ERRORS:
        print("\n".join(ERRORS), file=sys.stderr)
        raise SystemExit(1)
    print(
        "ok: CU7.2 a temporary allowlist with architecture.board_decide and "
        "strategy.claim.approve fails naming each forbidden action; a clean allowlist passes"
    )

elif tag == "CU7.3":
    kinds = profile_kinds()
    if len(kinds) != 11:
        fail(f"RELATIONSHIP_KINDS holds {len(kinds)} kinds, expected 11: {kinds}")
    text = (ROOT / MODELLER_REL).read_text(encoding="utf-8")
    for problem in check_viewpoints(text, kinds):
        fail(problem)
    for problem in check_pinned_direction(text):
        fail(problem)
    # Negative fixture 1: an unknown edge kind must be refused by the same check.
    bad = text.replace("-[influence]->", "-[bogus_kind]->", 1)
    if bad == text:
        fail("negative fixture: no `-[influence]->` edge found to corrupt")
    else:
        bad_problems = check_viewpoints(bad, kinds)
        if not any("bogus_kind" in p for p in bad_problems):
            fail("negative fixture: an unknown edge kind was not refused")
    # Negative fixture 2: reversing a pinned realization must be refused.
    for _key, forward, reverse in PINNED_DIRECTIONS:
        reversed_text = text.replace(forward, reverse)
        if reversed_text == text:
            fail(f"negative fixture: the pinned edge {forward} was not found")
        elif not any("reversed" in p for p in check_pinned_direction(reversed_text)):
            fail(f"negative fixture: the reversed pinned direction {reverse} was not refused")
    if ERRORS:
        print("\n".join(ERRORS), file=sys.stderr)
        raise SystemExit(1)
    print(
        "ok: CU7.3 the archimate-modeller viewpoint table carries all five keys with a viewpoint "
        "and edge set; every edge kind is one of the 11 profile kinds; the pinned capability "
        "realization direction holds; an unknown kind and a reversed direction are refused"
    )

elif tag == "CU7.4":
    declared, skills = array_items(HARNESS_TEST_REL, "ROLE_SKILLS")
    if len(skills) != declared:
        fail(f"ROLE_SKILLS declares {declared} entries but holds {len(skills)}")
    if len(set(skills)) != len(skills):
        fail("ROLE_SKILLS repeats a skill")
    if "strategy-architect" not in skills:
        fail("strategy-architect is not in ROLE_SKILLS (harness_role_skills.rs)")

    declared, playbooks = array_items(ALLOWLIST_TEST_REL, "ROLE_PLAYBOOKS")
    if len(playbooks) != declared:
        fail(f"ROLE_PLAYBOOKS declares {declared} entries but holds {len(playbooks)}")
    if len(set(playbooks)) != len(playbooks):
        fail("ROLE_PLAYBOOKS repeats a playbook")
    if "strategy-architect" not in playbooks:
        fail("strategy-architect is not in ROLE_PLAYBOOKS (skill_allowlists.rs)")

    allowlist_src = (ROOT / ALLOWLIST_TEST_REL).read_text(encoding="utf-8")
    for test_name in ("cu6_strategy_architect_allowlist", "cu6_forbidden_approval_rejected"):
        if f"fn {test_name}(" not in allowlist_src:
            fail(f"skill_allowlists.rs has no test fn {test_name}")

    viewpoint_src = (ROOT / VIEWPOINT_TEST_REL).read_text(encoding="utf-8")
    if "fn cu6_viewpoint_kinds(" not in viewpoint_src:
        fail("profile_viewpoints.rs has no test fn cu6_viewpoint_kinds")
    if "RELATIONSHIP_KINDS" not in viewpoint_src:
        fail("profile_viewpoints.rs does not read RELATIONSHIP_KINDS")
    for key in VIEWPOINT_KEYS:
        if key not in viewpoint_src:
            fail(f"profile_viewpoints.rs does not name the viewpoint key {key}")

    page = (ROOT / PAGE_REL).read_text(encoding="utf-8")
    page_row = [line for line in page.splitlines() if "`strategy-architect`" in line]
    if not page_row:
        fail("harness-role-skills.md has no strategy-architect row")
    elif not any("harness-only" in line for line in page_row):
        fail("harness-role-skills.md strategy-architect row is not marked harness-only")

    claude = (ROOT / CLAUDE_REL).read_text(encoding="utf-8")
    roles_lines = []
    in_roles = False
    for line in claude.splitlines():
        if line.startswith("## "):
            in_roles = line.lower().startswith("## roles")
            continue
        if in_roles and "`strategy-architect`" in line:
            roles_lines.append(line)
    if not roles_lines:
        fail("CLAUDE.md § Roles has no strategy-architect row")

    if ERRORS:
        print("\n".join(ERRORS), file=sys.stderr)
        raise SystemExit(1)
    print(
        "ok: CU7.4 strategy-architect is in ROLE_SKILLS and ROLE_PLAYBOOKS, marked harness-only, "
        "carries its CLAUDE.md § Roles row, and the allowlist/viewpoint tests exist"
    )
else:
    print(f"unknown scenario {tag}", file=sys.stderr)
    raise SystemExit(2)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  CU7.1 | CU7.2 | CU7.3 | CU7.4) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_strategy_architect.sh CU7.1|CU7.2|CU7.3|CU7.4" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_strategy_architect: FAIL" >&2
  exit 1
fi
