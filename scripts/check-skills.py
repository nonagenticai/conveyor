#!/usr/bin/env python3
"""Check that a role skill can execute the procedure it states.

A skill's `allowed-actions` is the session's contract: an action named in the Procedure or
Record but absent from that list is a capability the role cannot invoke. The measured case
(2026-11-30): `pmo-lead` states that it maintains the risk/issue register while its frontmatter
does not grant `registers.*`; a session following the skill gets a 403 and reports a blocker.

The checker also pins the architecture skills to the content the ADM gate now requires: the
Phase C data artefacts and the diagram-as-document rule. Those strings are the regression test
for #1090's skill edits.

It also keeps the skill set itself honest (#2017):

- every repo-relative `scripts/…` / `bin/…` path a skill or agent names exists;
- `CLAUDE.md` § Roles and the installed skill directories agree in both directions — the table is
  the index, and an installed skill with no row is invisible to a session that reads only it;
- every `.claude/agents/*.md` declares `name`/`description`/`tools`, its `name` is its filename,
  its description is one line, and it carries the three verdicts `DONE` / `BLOCKED` /
  `NEEDS-SPLIT` — an agent that cannot say which it returned is not a bounded worker;
- every relative Markdown path a skill or agent links resolves.

Usage:
    python3 scripts/check-skills.py --check
    python3 scripts/check-skills.py --self-test
"""

from __future__ import annotations

import argparse
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SKILLS = ROOT / ".claude" / "skills"
DEFAULT_AGENTS = ROOT / ".claude" / "agents"
DEFAULT_CLAUDE = ROOT / "CLAUDE.md"
DEFAULT_ACTIONS = ROOT / "crates" / "actions" / "src"

# A repo-relative path a skill says to run. The lookbehind keeps `~/.claude/scripts/…` out: it is
# a path on the host, not in this repository, and the checker cannot see the host.
SCRIPT_REF = re.compile(r"(?<![~\w/])((?:\./)?(?:scripts|bin)/[A-Za-z0-9_./-]+)")
# `[text](target)`; only repository-relative targets are checked.
LINK_REF = re.compile(r"\]\(([^)\s]+)\)")
# A backticked kebab-case token in the Roles table cell: a skill name.
ROLE_TOKEN = re.compile(r"`([a-z][a-z0-9-]+)`")
AGENT_REQUIRED = ("name", "description", "tools")
# Every bounded worker must be able to say it should be split; the rest of its vocabulary is its
# own (a scout answers CLAIMABLE/RESUME/COLLIDED, an auditor yes/no).
AGENT_BOUNCE_BACK = "NEEDS-SPLIT"
# The route to an agent, not the mention of it. A card is dispatched only when a LOADED step says
# `dispatch <name>`; an index row is a promise, and #2048 measured three installed agents with
# zero dispatches while their names sat in a table. The token is compared against the installed
# set, so the heading "dispatch the one that answers the question" names nothing.
AGENT_DISPATCH = re.compile(r"\bdispatch\s+`?([a-z][a-z0-9-]+)`?", re.I)
# The typed-dispatch rule lives in CLAUDE.md, so it needs a pin of its own (#2145): an unpinned
# instruction is the state that produced 48 Agent calls with no subagent_type, and the fifth
# commit's claim that "pins keep all four from regressing" was false for this one.
AGENT_TYPE_RULE = "Every dispatch names a type the session already lists"
# Text that must NOT appear: the one owner of a command is its card, and a second live copy has
# already drifted once (#2145). `issue-deliver` routes to `issue-verify`; it does not restate the
# gate command, because a session that can copy the command runs it and never loads the card.
CONTENT_ABSENT: dict[str, tuple[str, ...]] = {
    "issue-deliver": ("bash scripts/ci/gate-affected.sh", "Prefer a merge commit"),
    "conveyor-git": ("branch pushes run no CI", "Branch pushes run no CI", "Branch pushes run **no CI**"),
    "issue-pickup": ("`dco` is a required context",),
    "queue-operations": ("The body-edit (`edited_only`) trap",),
    "issue-verify": ("CI always runs them",),
}
# The one number that must not be restated in prose (#2048): the active-lane cap lives in
# `scripts/ci/wip.py` and is enforced by `block-over-cap-lane.py`. Two of the three highest-load
# delivery skills said four while the code enforced eight, so a session at 5-7 lanes was told to
# stop claiming.
LANE_CAP_DEF = re.compile(r"^LANE_CAP\s*=\s*(\d+)", re.M)
LANE_CAP_PHRASE = re.compile(
    r"\b(?:at\s+most|at|below|under|of)\s+"
    r"(two|three|four|five|six|seven|eight|nine|ten|\d+)\s+"
    r"(?:active\s+)?lanes?\b",
    re.I,
)
NUMBER_WORDS = {
    "two": 2, "three": 3, "four": 4, "five": 5, "six": 6,
    "seven": 7, "eight": 8, "nine": 9, "ten": 10,
}
# The shape the catalog had missed: a no-op edit is not a failed one, and re-issuing it is the
# loop. Pinned by `check_refusal_catalog`.
NOOP_EDIT = "No changes to make: old_string and new_string are exactly the same"

# A backticked dotted name is an action reference. The registry filter keeps prose and crate
# names out: only names the action sources define are checked.
ACTION_REF = re.compile(r"`([a-z][a-z0-9_]+\.[a-z][a-z0-9_.]+)`")
# `#[crate::action(name = "…")]`; the dotted prefix excludes ordinary `name = "…"` literals.
ACTION_DEF = re.compile(r'name\s*=\s*"([a-z][a-z0-9_]+\.[a-z][a-z0-9_.]+)"')
ALLOWED_BLOCK = re.compile(r"^allowed-actions:\s*\n((?:[ \t]+- .*\n)+)", re.M)
ALLOWED_ITEM = re.compile(r"^[ \t]+- (\S+)\s*$", re.M)

# Acts another role performs; naming them is not a capability gap.
OTHER_ROLE_ACTS: dict[str, set[str]] = {
    "programme-architect": {
        "architecture.board_decide",
        "architecture.contracts_approve",
    },
    "solution-architect": {"architecture.contracts_approve"},
    # The kata skill states it plainly: adoption is a person's decision, not the role's.
    "kata": {"kata.adopt"},
    # The three modeller skills state both rules plainly: the document is published by an
    # admin ("you never call `documents.publish`") and the artefact is approved by a distinct
    # approver ("never yours"). Naming the act is the refusal, not a grant.
    "archimate-modeller": {"architecture.artifacts_approve", "documents.publish"},
    "bpmn-modeller": {
        "architecture.artifacts_approve",
        "documents.publish",
        # The seed catalogue is imported by the operator (`catalogues.import`), not by the
        # modeller; the skill states it as the precondition the publish refuses without.
        "catalogues.import",
    },
    "uml-modeller": {"architecture.artifacts_approve", "documents.publish"},
}

# Actions named as somebody else's act in every skill's verify note, or as a runner rather than
# a role grant. They are not evidence about this role's capability.
IGNORED_ACTIONS = {
    "channels.policy_set",  # the operator's one grant call
    "media.run_gherkin",    # the browser executor, not a role action
}

# Known, tracked gaps. Each entry must name the unit that closes it; a gap without a removal
# plan is not a baseline, it is a hole. Empty since #1157 closed pmo-lead's register gap.
KNOWN_GAPS: dict[str, dict[str, str]] = {}

# The architecture skills must name the artefacts the ADM gate now refuses to pass without.
CONTENT_RULES: dict[str, tuple[str, ...]] = {
    # The blocker register (#1157): the PMO names every register action it uses, and the three
    # delivery skills carry the owned-row protocol (a blocker becomes an owned, dated register
    # row or coach card; one bounded check of at most 10 min; no watch loops).
    "pmo-lead": (
        "registers.create",
        "registers.update",
        "registers.get",
        "registers.list",
        "review_at",
    ),
    "issue-deliver": (
        "register",
        "review_at",
        "10 min",
        "issue-verify",
        "conveyor-ship",
        "conveyor-lane-handoff",
        "conveyor-git",
        "gh pr merge <n> --auto",
        "queue-operations",
    ),
    # The owner's commit/push card (#2242): one copy of the commit contract, the three push
    # events, the pre-push check and the failure route. The tokens are the measured shapes
    # (6,114 pushes, 330 push errors, 54 of 66 sessions with an error).
    "conveyor-git": (
        "commit-with-retry.sh",
        "Signed-off-by",
        "push-check.sh",
        "never force-push",
        "to see CI",
        "dispatch conveyor-git-doctor",
        "preflight.yml",
        "early-gate.sh",
        "install-hooks.sh",
        "queue-operations",
    ),
    "issue-sweep": (
        "register",
        "review_at",
    ),
    "kanban-coach": (
        "register",
        "review_at",
        "10 min",
    ),
    "programme-architect": (
        "TOGAF",
        "data_entity_catalog",
        "data_entity_business_function",
        "application_data",
        "conceptual_data",
        "logical_data",
        "data_dissemination",
        ".mmd",
        "light/dark SVG",
        "meta.viewpoint",
        "document_id",
    ),
    "solution-architect": (
        "TOGAF",
        "data_entity_catalog",
        "data_entity_business_function",
        "application_data",
        "conceptual_data",
        "logical_data",
        "data_dissemination",
        ".mmd",
        "light/dark SVG",
        "meta.viewpoint",
        "document_id",
    ),
    "standards-author": (
        "TOGAF",
        "data_entity_catalog",
        "data_entity_business_function",
        "application_data",
        "conceptual_data",
        "logical_data",
        "data_dissemination",
        ".mmd",
        "light/dark SVG",
        "meta.viewpoint",
        "document_id",
    ),
    # The delivery skill must send a session through the diff gate and, after a red run, through
    # the exact failing test locally. This is the process failure that let #1090 push twice. Split
    # at the write/judge seam (#2017): the proof lives in `issue-verify`, the mutations in
    # `issue-deliver`.
    "issue-verify": (
        "gate-affected.sh",
        "exact failing test",
        "10 min",
        "conveyor-ship",
        "conveyor-acceptance",
        "design_needed",
        "preflight.yml",
    ),
    # The wait and its triage are one card (#2145): 1,924 waits across 58 sessions were
    # hand-rolled while the instrument existed. The route must name the dispatch, and the
    # single `--wait` stays the command it runs.
    "queue-operations": (
        "conveyor-ship",
        "--wait 600",
        "checks-merge",
        "ALLGREEN",
        "live PR body",
        "#1434",
    ),
    # The claim card ends at the claim; the delivery card must be named or the session at 231
    # pickups a cycle never reaches the 57 deliveries (#2145).
    "issue-pickup": (
        "issue-deliver",
        "conveyor-lane-handoff",
        "conveyor-git",
        "id: dco",
        "policy",
        "preflight.yml",
    ),
    # The BDD overlay names the scenario proof/rewrite gates (#2472/#2512).
    "bdd-delivery": (
        "scenario_attest.py",
        "unit_scenario_unverified",
        "unit_scenario_rewritten",
    ),
    # The live CI flow (#2847): tiered checks, proven-push skip, queue batching and the ADR 0044
    # hierarchical branch/merge model (tranche -> project -> work package).
    "conveyor-ci-flow": (
        "checks-fast",
        "checks-shard",
        "checks-merge",
        "merge_proven.py",
        "queue batching",
        "2 full",
        "No local Rust",
        "ADR 0044",
        "tranche/<n>-<slug>",
        "project/<KEY>",
        "Rolls-up: project",
        "Rolls-up: tranche",
        "ALLGREEN",
        "#2803",
        "#2804",
        "#2805",
    ),
    "issue-create": ("issue-deliver",),
    # The failure catalog (#2032): one row per measured shape -- the thrash guard's three
    # refusals, the busy gate, and the CLI failures that are not refusals. A row without its
    # route is a complaint; the pin is the route.
    "conveyor-refusals": (
        "block-session-thrash",
        "block-unfinished-push",
        "block-shared-root-commit",
        "block-unissued-pr",
        "block-over-cap-lane",
        "block-ungated-pr",
        "block-unsigned-commit",
        "block-pr-flags",
        "unfinished commits",
        "conveyor-git-doctor",
        "GATE BUSY",
        "replace_all is false",
        "isInMergeQueue",
        "Working directory",
        "invalid command code",
        "exceeds maximum allowed size",
        "modified since read",
        "WIP_OVERRIDE",
        "DOR_OVERRIDE",
        "GATE_OVERRIDE",
        "wrong_base",
        "rollup_marker_missing",
        "task_branch_forbidden",
        "early-gate",
    ),
    # Owner ruling 2026-12-11: a closure review carrying ANY open item is not a closure — an item
    # deferred to a later tranche or named as a follow-up is still open. Pinned so the rule cannot
    # be softened back into a prose "residual risk" waiver.
    "quality-manager": ("no open items", "not a closure"),
    "project-manager": ("No closure with an open item",),
    "delivery-unit": ("No closure with an open item",),
}


def load_registry(actions_src: Path) -> set[str]:
    """Every action name a `#[crate::action(name = "…")]` declares under the actions src."""
    found: set[str] = set()
    for path in sorted(actions_src.rglob("*.rs")):
        found.update(ACTION_DEF.findall(path.read_text(encoding="utf-8")))
    return found


def allowed_actions(text: str) -> set[str]:
    block = ALLOWED_BLOCK.search(text)
    return set(ALLOWED_ITEM.findall(block.group(1))) if block else set()


def frontmatter(text: str) -> dict[str, str]:
    """The `---` block's `key: value` pairs, one per line."""
    if not text.startswith("---\n"):
        return {}
    end = text.find("\n---", 4)
    if end < 0:
        return {}
    fields: dict[str, str] = {}
    for line in text[4:end].splitlines():
        key, sep, value = line.partition(":")
        if sep:
            fields[key.strip()] = value.strip()
    return fields


def check_script_refs(name: str, text: str, root: Path) -> list[str]:
    """Every repo-relative `scripts/…` / `bin/…` path the text names must exist."""
    failures: list[str] = []
    for ref in sorted(set(SCRIPT_REF.findall(text))):
        target = ref[2:] if ref.startswith("./") else ref
        if not (root / target).exists():
            failures.append(f"{name}: names `{ref}`, which does not exist in the repository")
    return failures


def check_links(name: str, path: Path, text: str, root: Path) -> list[str]:
    """Every repository-relative Markdown link in the text must resolve."""
    failures: list[str] = []
    for target in sorted(set(LINK_REF.findall(text))):
        if not target or target.startswith(("http://", "https://", "mailto:", "#", "<")):
            continue
        target = target.split("#", 1)[0]
        if not target:
            continue
        if target.startswith("/"):
            candidates = [root / target.lstrip("/")]
        else:
            candidates = [(path.parent / target), (root / target)]
        if not any(candidate.exists() for candidate in candidates):
            failures.append(f"{name}: links `{target}`, which does not resolve")
    return failures


def roles_section(claude_md: Path) -> set[str]:
    """The skill names in `CLAUDE.md` § Roles table rows.

    Only the last cell of a row is read, so prose in the work column ("red on main") cannot be
    mistaken for a skill name.
    """
    tokens: set[str] = set()
    inside = False
    for line in claude_md.read_text(encoding="utf-8").splitlines():
        if line.startswith("## "):
            inside = line.lower().startswith("## roles")
            continue
        if inside and line.startswith("|"):
            cells = [cell for cell in line.split("|")[1:-1] if cell.strip()]
            if cells:
                tokens.update(ROLE_TOKEN.findall(cells[-1]))
    return tokens


def check_roles(skills_dir: Path, claude_md: Path) -> list[str]:
    """The Roles table and the installed skills must agree in both directions."""
    installed = {path.parent.name for path in skills_dir.glob("*/SKILL.md")}
    indexed = roles_section(claude_md)
    failures = [
        f"CLAUDE.md § Roles has no row for the installed skill `{name}`"
        for name in sorted(installed - indexed)
    ]
    failures += [
        f"CLAUDE.md § Roles names `{name}`, which is not an installed skill"
        for name in sorted(indexed - installed)
    ]
    return failures


def agents_section(claude_md: Path) -> set[str]:
    """The agent names in `CLAUDE.md` § Agents table rows.

    Only the last cell of a row is read, so prose in the question column cannot be mistaken for
    an agent name.
    """
    tokens: set[str] = set()
    inside = False
    for line in claude_md.read_text(encoding="utf-8").splitlines():
        if line.startswith("## "):
            inside = line.lower().startswith("## agents")
            continue
        if inside and line.startswith("|"):
            cells = [cell for cell in line.split("|")[1:-1] if cell.strip()]
            if cells:
                tokens.update(ROLE_TOKEN.findall(cells[-1]))
    return tokens


def check_agent_table(agents_dir: Path, claude_md: Path) -> list[str]:
    """The Agents table and the installed agents must agree in both directions (#2032).

    An agent with no row is installed and invisible -- a session that reads only `CLAUDE.md`
    never learns it exists, which is the defect the Roles rule fixed for skills.
    """
    installed = {path.stem for path in agents_dir.glob("*.md")}
    indexed = agents_section(claude_md)
    failures = [
        f"CLAUDE.md § Agents has no row for the installed agent `{name}`"
        for name in sorted(installed - indexed)
    ]
    failures += [
        f"CLAUDE.md § Agents names `{name}`, which is not an installed agent"
        for name in sorted(indexed - installed)
    ]
    return failures


def check_agents(agents_dir: Path) -> list[str]:
    """Each agent declares the contract it needs to be dispatched as a bounded card."""
    failures: list[str] = []
    for path in sorted(agents_dir.glob("*.md")):
        text = path.read_text(encoding="utf-8")
        fields = frontmatter(text)
        for field in AGENT_REQUIRED:
            if not fields.get(field):
                failures.append(f"{path.name}: frontmatter has no `{field}`")
        name = fields.get("name", "")
        if name and name != path.stem:
            failures.append(f"{path.name}: name `{name}` does not match the filename")
        description = fields.get("description", "")
        if "\n" in description or len(description) > 400:
            failures.append(f"{path.name}: the description is not one line")
        if "## Verdicts" not in text:
            failures.append(f"{path.name}: has no `## Verdicts` section")
        if AGENT_BOUNCE_BACK not in text:
            failures.append(f"{path.name}: never returns `{AGENT_BOUNCE_BACK}`")
    return failures


def check_agent_routing(
    agents_dir: Path, skills_dir: Path, claude_md: Path
) -> list[str]:
    """Every installed agent must be reachable from a loaded step (#2048).

    Existence is not reachability: three agents shipped named only in an index table and were
    dispatched zero times in 72 sessions. The route is a `dispatch <name>` instruction in
    `CLAUDE.md` or in any skill body -- the text a session is actually holding when the work
    arrives.
    """
    installed = {path.stem for path in agents_dir.glob("*.md")}
    if not installed:
        return []
    named: set[str] = set()
    sources = [claude_md, *sorted(skills_dir.glob("*/SKILL.md"))]
    for path in sources:
        if not path.is_file():
            continue
        named |= {
            token.lower()
            for token in AGENT_DISPATCH.findall(path.read_text(encoding="utf-8"))
            if token.lower() in installed
        }
    return [
        f"{name}: installed agent is named by no `dispatch {name}` step in CLAUDE.md or a "
        "skill body -- an index row is not a route"
        for name in sorted(installed - named)
    ]


def check_lane_cap(skills_dir: Path, claude_md: Path, root: Path) -> list[str]:
    """A skill or `CLAUDE.md` may not state an active-lane cap the code does not enforce (#2048).

    Reading the constant out of `scripts/ci/wip.py` keeps the pin on the source, not on a copy:
    the defect was exactly a copy that drifted.
    """
    wip = root / "scripts" / "ci" / "wip.py"
    if not wip.is_file():
        return []
    match = LANE_CAP_DEF.search(wip.read_text(encoding="utf-8"))
    if not match:
        return [f"{wip}: no `LANE_CAP = <n>` to pin the prose against"]
    cap = int(match.group(1))
    failures: list[str] = []
    sources = [claude_md, *sorted(skills_dir.glob("*/SKILL.md"))]
    for path in sources:
        if not path.is_file():
            continue
        for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            for token in LANE_CAP_PHRASE.findall(line):
                stated = NUMBER_WORDS.get(token.lower())
                stated = int(token) if stated is None and token.isdigit() else stated
                if stated is not None and stated != cap:
                    failures.append(
                        f"{path.name}:{lineno}: states a cap of {token} active lanes but "
                        f"`scripts/ci/wip.py` sets LANE_CAP = {cap}"
                    )
    return failures


def check_refusal_catalog(skills_dir: Path, root: Path) -> list[str]:
    """Every repo guard's deny message names the catalog, and the catalog covers the no-op edit.

    A refusal whose text stops at "denied" costs the session the next turn; the measured fix is a
    message that hands back the sanctioned route, and one catalog that carries every shape
    (#2048: 780 refusals, `conveyor-refusals` loaded zero times).
    """
    failures: list[str] = []
    catalog = skills_dir / "conveyor-refusals" / "SKILL.md"
    if catalog.is_file() and NOOP_EDIT not in catalog.read_text(encoding="utf-8"):
        failures.append(f"conveyor-refusals: the catalog has no row for `{NOOP_EDIT}`")
    for path in sorted((root / ".claude" / "hooks").glob("block-*.py")):
        if "conveyor-refusals" not in path.read_text(encoding="utf-8"):
            failures.append(
                f"{path.name}: the deny message does not name the `conveyor-refusals` skill"
            )
    return failures


def check_set(
    skills_dir: Path,
    *,
    root: Path,
    agents_dir: Path,
    claude_md: Path,
    registry: set[str],
) -> tuple[list[str], list[str]]:
    """`check_skills` plus the set-level rules: paths, links, the Roles index, the agents."""
    failures, warnings = check_skills(skills_dir, registry)
    for path in sorted(skills_dir.glob("*/SKILL.md")):
        text = path.read_text(encoding="utf-8")
        name = path.parent.name
        failures += check_script_refs(name, text, root)
        failures += check_links(name, path, text, root)
    for path in sorted(agents_dir.glob("*.md")):
        text = path.read_text(encoding="utf-8")
        failures += check_script_refs(f"agent {path.stem}", text, root)
        failures += check_links(f"agent {path.stem}", path, text, root)
    failures += check_roles(skills_dir, claude_md)
    failures += check_agents(agents_dir)
    failures += check_agent_table(agents_dir, claude_md)
    failures += check_agent_routing(agents_dir, skills_dir, claude_md)
    failures += check_dispatch_type_rule(claude_md)
    failures += check_lane_cap(skills_dir, claude_md, root)
    failures += check_refusal_catalog(skills_dir, root)
    return failures, warnings


def check_dispatch_type_rule(claude_md: Path) -> list[str]:
    """A CLAUDE.md with an Agents section must carry the typed-dispatch rule (#2145)."""
    try:
        text = claude_md.read_text(encoding="utf-8")
    except OSError:
        return []
    if "## Agents" not in text:
        return []
    if AGENT_TYPE_RULE not in text:
        return [
            f"{claude_md.name}: the Agents section carries no typed-dispatch rule "
            f"({AGENT_TYPE_RULE!r})"
        ]
    return []


def check_skills(
    skills_dir: Path,
    registry: set[str],
    *,
    content_rules: dict[str, tuple[str, ...]] | None = None,
    other_role_acts: dict[str, set[str]] | None = None,
    known_gaps: dict[str, dict[str, str]] | None = None,
) -> tuple[list[str], list[str]]:
    """Return (failures, warnings) for every skill under `skills_dir`."""
    content_rules = CONTENT_RULES if content_rules is None else content_rules
    other_role_acts = OTHER_ROLE_ACTS if other_role_acts is None else other_role_acts
    known_gaps = KNOWN_GAPS if known_gaps is None else known_gaps
    failures: list[str] = []
    warnings: list[str] = []

    for path in sorted(skills_dir.glob("*/SKILL.md")):
        name = path.parent.name
        text = path.read_text(encoding="utf-8")
        allowed = allowed_actions(text)

        unknown_allowed = sorted(allowed - registry)
        if unknown_allowed:
            failures.append(
                f"{name}: allowed-actions names unknown action(s): {', '.join(unknown_allowed)}"
            )

        named = sorted(set(ACTION_REF.findall(text)) & registry)
        exceptions = other_role_acts.get(name, set())
        for action in named:
            if action in IGNORED_ACTIONS:
                continue
            if action in allowed or action in exceptions:
                continue
            gap = known_gaps.get(name, {}).get(action)
            if gap:
                warnings.append(f"{name}: {action} is a known gap until {gap}")
                continue
            failures.append(
                f"{name}: names `{action}` in its procedure but does not allow it"
            )

        for required in content_rules.get(name, ()):
            if required not in text:
                failures.append(f"{name}: the required content {required!r} is missing")

        for forbidden in CONTENT_ABSENT.get(name, ()):
            if forbidden in text:
                failures.append(
                    f"{name}: restates {forbidden!r}; the step that owns it is the routed card"
                )

    return failures, warnings


def self_test() -> int:
    """Fixtures for the gap, the allowed gap, the unknown action and the other-role act, plus the
    set-level rules: a missing script path, a host path, the Roles index, the Agents index in both
    directions, an agent's verdicts and an unresolvable link."""
    registry = {"architecture.artifacts_create", "registers.create", "architecture.board_decide"}
    passed = 0

    def fixture(skill: str, allowed: str, body: str) -> Path:
        # A fresh root per fixture: `check_skills` scans every `*/SKILL.md` under its root, so a
        # shared root would carry one fixture's failure into the next assertion.
        root = Path(tempfile.mkdtemp(dir=tmp))
        skill_dir = root / skill
        skill_dir.mkdir(parents=True, exist_ok=True)
        (skill_dir / "SKILL.md").write_text(
            "---\n"
            f"name: {skill}\n"
            f"allowed-actions:\n{allowed}"
            "---\n\n"
            f"## Procedure\n\n{body}\n",
            encoding="utf-8",
        )
        return root

    def tree(skills: dict[str, str], *, agents: dict[str, str] | None = None,
             roles: str | None = None, agents_index: str | None = None) -> Path:
        """A repository skeleton: `.claude/skills/<name>/SKILL.md`, `.claude/agents/<name>.md`,
        `CLAUDE.md` § Roles and one real `scripts/` file."""
        root = Path(tempfile.mkdtemp(dir=tmp))
        for name, body in skills.items():
            skill_dir = root / ".claude" / "skills" / name
            skill_dir.mkdir(parents=True, exist_ok=True)
            (skill_dir / "SKILL.md").write_text(
                f"---\nname: {name}\n---\n\n{body}\n", encoding="utf-8"
            )
        (root / ".claude" / "agents").mkdir(parents=True, exist_ok=True)
        for name, body in (agents or {}).items():
            (root / ".claude" / "agents" / f"{name}.md").write_text(body, encoding="utf-8")
        (root / "scripts").mkdir(parents=True, exist_ok=True)
        (root / "scripts" / "real.sh").write_text("#!/bin/sh\n", encoding="utf-8")
        (root / "scripts" / "ci").mkdir(parents=True, exist_ok=True)
        (root / "scripts" / "ci" / "wip.py").write_text("LANE_CAP = 8\n", encoding="utf-8")
        index = roles if roles is not None else "".join(f"| work | `{name}` |\n" for name in skills)
        agent_index = agents_index if agents_index is not None else "".join(
            f"| question | `{name}` |\n" for name in (agents or {})
        )
        (root / "CLAUDE.md").write_text(
            f"## Roles — load the skill\n\n{index}\n\n"
            f"## Agents — dispatch one\n\n| Question | Agent |\n|---|---|\n{agent_index}\n\n"
            f"{AGENT_TYPE_RULE}.\n",
            encoding="utf-8",
        )
        return root

    def run(root: Path) -> list[str]:
        failures, _ = check_set(
            root / ".claude" / "skills",
            root=root,
            agents_dir=root / ".claude" / "agents",
            claude_md=root / "CLAUDE.md",
            registry=set(),
        )
        return failures

    with tempfile.TemporaryDirectory() as tmp:
        root = fixture("tester", "", "Call `registers.create`.")
        failures, warnings = check_skills(root, registry, content_rules={})
        assert any("registers.create" in finding for finding in failures), failures
        passed += 1

        root = fixture("tester", "  - registers.create\n", "Call `registers.create`.")
        failures, _ = check_skills(root, registry, content_rules={})
        assert not failures, failures
        passed += 1

        root = fixture("tester", "  - not.real\n", "Do the work.")
        failures, _ = check_skills(root, registry, content_rules={})
        assert any("not.real" in finding for finding in failures), failures
        passed += 1

        root = fixture(
            "programme-architect", "", "The Board runs `architecture.board_decide`."
        )
        failures, _ = check_skills(root, registry, content_rules={})
        assert not failures, failures
        passed += 1

        root = fixture("tester", "", "Call `registers.create`.")
        failures, warnings = check_skills(
            root,
            registry,
            content_rules={},
            known_gaps={"tester": {"registers.create": "#1"}},
        )
        assert not failures and any("#1" in warning for warning in warnings), (
            failures,
            warnings,
        )
        passed += 1

        # A missing repo script fails; a host path is not the repository's to resolve.
        root = tree({"alpha": "Run `scripts/nope.sh`."})
        assert any("scripts/nope.sh" in finding for finding in run(root)), run(root)
        passed += 1
        root = tree({"alpha": "Run `~/.claude/scripts/commit-with-retry.sh`."})
        assert not run(root), run(root)
        passed += 1
        root = tree({"alpha": "Run `scripts/real.sh`."})
        assert not run(root), run(root)
        passed += 1

        # The Roles table is the index, in both directions.
        root = tree({"alpha": "Do the work."}, roles="| work | `ghost` |\n")
        found = run(root)
        assert any("no row for the installed skill `alpha`" in f for f in found), found
        assert any("names `ghost`, which is not an installed skill" in f for f in found), found
        passed += 1

        # An agent must declare its contract and all three verdicts.
        good_agent = (
            "---\nname: worker\ndescription: one line\ntools: Bash\n---\n\n"
            "## Verdicts\n\nReturn `DONE`, `BLOCKED` or `NEEDS-SPLIT`.\n"
        )
        root = tree({"alpha": "Dispatch `worker`. Do the work."}, agents={"worker": good_agent})
        assert not run(root), run(root)
        passed += 1
        root = tree(
            {"alpha": "Do the work."},
            agents={"worker": good_agent.replace("`NEEDS-SPLIT`", "")},
        )
        assert any("NEEDS-SPLIT" in finding for finding in run(root)), run(root)
        passed += 1
        root = tree(
            {"alpha": "Do the work."},
            agents={"worker": good_agent.replace("## Verdicts", "## Results")},
        )
        assert any("## Verdicts" in finding for finding in run(root)), run(root)
        passed += 1

        # The Agents table is the agent index, in both directions (#2032).
        root = tree({"alpha": "Do the work."}, agents={"worker": good_agent}, agents_index="")
        found = run(root)
        assert any("no row for the installed agent `worker`" in f for f in found), found
        passed += 1
        root = tree(
            {"alpha": "Do the work."},
            agents={"worker": good_agent},
            agents_index="| question | `ghost` |\n",
        )
        found = run(root)
        assert any("names `ghost`, which is not an installed agent" in f for f in found), found
        passed += 1
        root = tree(
            {"alpha": "Dispatch `worker`. Do the work."},
            agents={"worker": good_agent},
            agents_index="| question | `worker` |\n",
        )
        assert not run(root), run(root)
        passed += 1

        # An installed agent must be reachable from a loaded step, not only from an index row
        # (#2048): the index above lists `worker` and this tree still fails.
        root = tree({"alpha": "Do the work."}, agents={"worker": good_agent})
        assert any("dispatch worker" in finding for finding in run(root)), run(root)
        passed += 1

        # The active-lane cap must be the code's, not a number restated in prose.
        root = tree({"alpha": "At four active lanes a new claim is refused."})
        assert any("LANE_CAP = 8" in finding for finding in run(root)), run(root)
        passed += 1
        root = tree({"alpha": "At most eight active lanes may be claimed."})
        assert not run(root), run(root)
        passed += 1

        # The refusal catalog is the route every repo guard names, and it covers the no-op edit.
        catalog_body = " ".join(CONTENT_RULES.get("conveyor-refusals", ())) + (
            " No changes to make: old_string and new_string are exactly the same."
        )
        root = tree({"conveyor-refusals": catalog_body})
        (root / ".claude" / "hooks").mkdir(parents=True, exist_ok=True)
        (root / ".claude" / "hooks" / "block-alpha.py").write_text(
            "# Full catalog: the `conveyor-refusals` skill.\n", encoding="utf-8"
        )
        assert not run(root), run(root)
        passed += 1
        (root / ".claude" / "hooks" / "block-beta.py").write_text("# nothing\n", encoding="utf-8")
        assert any("block-beta.py" in finding for finding in run(root)), run(root)
        passed += 1

        # A relative link that does not resolve fails.
        root = tree({"alpha": "See [the plan](../plans/missing.md)."})
        assert any("missing.md" in finding for finding in run(root)), run(root)
        passed += 1

        # A restated command is a failure; the routed card is its one owner (#2145).
        root = tree({"issue-deliver": "Run `bash scripts/ci/gate-affected.sh`."})
        assert any("restates" in finding for finding in run(root)), run(root)
        passed += 1
        root = tree({"issue-deliver": "The gate is `issue-verify` §1."})
        assert not any("restates" in finding for finding in run(root)), run(root)
        passed += 1

        # Stale skill instructions are pinned out by CONTENT_ABSENT (#2847).
        root = tree({"conveyor-git": "Branch pushes run no CI."})
        assert any("restates" in finding for finding in run(root)), run(root)
        passed += 1

        # Required live-flow content is pinned by CONTENT_RULES (#2847).
        root = tree({"conveyor-ci-flow": "checks-fast only."})
        assert any("required content" in finding for finding in run(root)), run(root)
        passed += 1

        # The typed-dispatch rule is pinned, not advice (#2145): dropping it reddens the check.
        root = tree({"alpha": "Run `scripts/real.sh`."})
        assert not any("typed-dispatch" in finding for finding in run(root)), run(root)
        passed += 1
        (root / "CLAUDE.md").write_text(
            "## Agents — dispatch one\n\n| q | `alpha` |\n", encoding="utf-8"
        )
        assert any("typed-dispatch" in finding for finding in run(root)), run(root)
        passed += 1

    print(f"check-skills: self-test OK ({passed} checks)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--skills-dir", type=Path, default=DEFAULT_SKILLS)
    parser.add_argument("--agents-dir", type=Path, default=DEFAULT_AGENTS)
    parser.add_argument("--claude-md", type=Path, default=DEFAULT_CLAUDE)
    parser.add_argument("--actions-src", type=Path, default=DEFAULT_ACTIONS)
    parser.add_argument("--check", action="store_true", help="check the repository skills")
    parser.add_argument("--self-test", action="store_true", help="run the fixture matrix")
    args = parser.parse_args()

    if args.self_test:
        return self_test()
    if not args.check:
        parser.error("one of --check or --self-test is required")

    registry = load_registry(args.actions_src)
    if not registry:
        print("check-skills: no actions found; is --actions-src correct?", file=sys.stderr)
        return 1
    failures, warnings = check_set(
        args.skills_dir,
        root=args.skills_dir.parent.parent,
        agents_dir=args.agents_dir,
        claude_md=args.claude_md,
        registry=registry,
    )
    for warning in warnings:
        print(f"warning: {warning}")
    for failure in failures:
        print(f"FAIL: {failure}")
    if failures:
        print(f"check-skills: {len(failures)} failure(s)", file=sys.stderr)
        return 1
    print(
        f"check-skills: {len(list(args.skills_dir.glob('*/SKILL.md')))} skills and "
        f"{len(list(args.agents_dir.glob('*.md')))} agents checked; 0 failures"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
