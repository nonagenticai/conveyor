#!/usr/bin/env bash
# conveyor#3156 — Preliminary foundations: Claude Code harness skills and runtime agent-layer
# wiring (#3176 WP-2).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/preliminary_agent_roles.sh PREAG.1
#   bash scripts/ci/tests/preliminary_agent_roles.sh PREAG.2
# Reads committed files only: no network, no clock, no database, no cargo compile.
#
# @verify=PREAG.1 the five Preliminary repo harness skills exist and are dispositioned
# @verify=PREAG.2 seeded grants name the Preliminary actions and role escalation targets exist in
#                 the runtime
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
errors = []

SKILLS = [
    "architecture-maturity",
    "architecture-rcda",
    "architecture-board-operation",
    "artifact-taxonomy",
    "principles-author",
]
PRELIM_ACTIONS = [
    "architecture.profile_get",
    "architecture.profile_tailor",
    "architecture.maturity_assess",
    "architecture.maturity_plan",
    "architecture.maturity_list",
    "architecture.skills_assess",
    "architecture.skills_list",
    "architecture.types_create",
    "architecture.board_open",
    "architecture.board_get",
    "architecture.board_list",
    "architecture.board_decide",
    "architecture.board_sit_open",
    "architecture.board_sit_decide",
    "architecture.waivers_list",
    "architecture.waivers_renew",
    "architecture.waivers_close",
]
# The delivery's owning-role map for the Preliminary actions and their effects.
OWNERS = {
    "architecture.profile_get": (
        {
            "architect",
            "strategic_architect",
            "enterprise_architect",
            "solution_architect",
            "programme_architect",
            "domain_architect",
            "system_architect",
        },
        "read",
    ),
    "architecture.profile_tailor": ({"architect", "enterprise_architect"}, "write"),
    "architecture.maturity_assess": ({"architect", "enterprise_architect"}, "write"),
    "architecture.maturity_plan": ({"architect", "enterprise_architect"}, "write"),
    "architecture.maturity_list": (
        {"architect", "enterprise_architect", "quality_manager"},
        "read",
    ),
    "architecture.skills_assess": ({"architect", "enterprise_architect"}, "write"),
    "architecture.skills_list": (
        {"architect", "enterprise_architect", "quality_manager"},
        "read",
    ),
    "architecture.types_create": ({"architect", "enterprise_architect"}, "write"),
    "architecture.board_open": ({"architect", "enterprise_architect"}, "write"),
    "architecture.board_get": (
        {
            "architect",
            "enterprise_architect",
            "solution_architect",
            "programme_architect",
            "domain_architect",
            "system_architect",
            "reviewer",
            "quality_manager",
        },
        "read",
    ),
    "architecture.board_list": (
        {
            "architect",
            "enterprise_architect",
            "solution_architect",
            "programme_architect",
            "domain_architect",
            "system_architect",
            "reviewer",
            "quality_manager",
        },
        "read",
    ),
    "architecture.board_decide": ({"reviewer"}, "write"),
    "architecture.board_sit_open": ({"architect", "enterprise_architect"}, "write"),
    "architecture.board_sit_decide": ({"reviewer"}, "write"),
    "architecture.waivers_list": (
        {
            "architect",
            "enterprise_architect",
            "solution_architect",
            "programme_architect",
            "domain_architect",
            "system_architect",
            "quality_manager",
        },
        "read",
    ),
    "architecture.waivers_renew": ({"quality_manager"}, "write"),
    "architecture.waivers_close": ({"quality_manager"}, "write"),
}
ESCALATION_ROUTES = {
    "project manager": "project_manager",
    "project_manager": "project_manager",
    "architecture board": "architecture_board",
    "architecture_board": "architecture_board",
    "product owner": "product_owner",
    "product_owner": "product_owner",
    "sro": "sro",
    "bcm": "bcm",
    "programme manager": "programme_manager",
    "programme_manager": "programme_manager",
    "kanban coach": "kanban_coach",
    "kanban_coach": "kanban_coach",
    "backend engineer": "backend_engineer",
    "backend_engineer": "backend_engineer",
    "programme architect": "programme_architect",
    "programme_architect": "programme_architect",
    "enterprise architect": "enterprise_architect",
    "enterprise_architect": "enterprise_architect",
    "solution architect": "solution_architect",
    "solution_architect": "solution_architect",
    "sponsoring group": "sponsoring_group",
    "sponsoring_group": "sponsoring_group",
    "board": "board",
}
HUMAN_TARGETS = {"owner": "the owner signatory (BR-38) is a person, not a runtime role"}


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except OSError as error:
        errors.append(f"unreadable {path}: {error}")
        return ""


def load_json(path):
    text = read(path)
    if not text:
        return {}
    try:
        return json.loads(text)
    except json.JSONDecodeError as error:
        errors.append(f"{path} is not JSON: {error}")
        return {}


def registered_actions():
    found = set()
    for path in sorted((ROOT / "crates" / "actions" / "src").rglob("*.rs")):
        found.update(
            re.findall(
                r'name\s*=\s*"([a-z][a-z0-9_]+\.[a-z][a-z0-9_.]+)"',
                path.read_text(encoding="utf-8"),
            )
        )
    return found


def frontmatter(text):
    if not text.startswith("---\n"):
        return {}, ""
    end = text.find("\n---", 4)
    if end < 0:
        return {}, text
    fields = {}
    for line in text[4:end].splitlines():
        key, sep, value = line.partition(":")
        if sep and not line.startswith((" ", "\t")):
            fields[key.strip()] = value.strip()
    return fields, text[end + 4 :]


def allowed_actions(text):
    block = re.search(r"^allowed-actions:\s*\n((?:[ \t]+- .*\n)+)", text, re.M)
    return re.findall(r"^[ \t]+- (\S+)\s*$", block.group(1), re.M) if block else []


def resolve_link(path, target):
    cleaned = target.split("#", 1)[0]
    if not cleaned or cleaned.startswith(("http://", "https://", "mailto:")):
        return True
    candidates = [
        (path.parent / cleaned),
        (ROOT / cleaned.lstrip("/")),
    ]
    return any(candidate.exists() for candidate in candidates)


def run(args):
    proc = subprocess.run(args, cwd=str(ROOT), capture_output=True, text=True)
    return proc.returncode, (proc.stdout or "") + (proc.stderr or "")


def check_skills_bundle():
    registry = registered_actions()
    if not registry:
        errors.append("no registered actions found under crates/actions/src")
    skill_texts = {}
    for name in SKILLS:
        path = ROOT / ".claude" / "skills" / name / "SKILL.md"
        if not path.is_file():
            errors.append(f"missing skill .claude/skills/{name}/SKILL.md")
            continue
        text = path.read_text(encoding="utf-8")
        skill_texts[name] = text
        fields, body = frontmatter(text)
        if fields.get("name") != name:
            errors.append(f"{name}: frontmatter name is {fields.get('name')!r}")
        description = fields.get("description", "")
        if not description or "Use when" not in description:
            errors.append(f"{name}: description must carry a Use-when trigger")
        actions = allowed_actions(text)
        if not actions:
            errors.append(f"{name}: declares no allowed-actions")
        for action in actions:
            if action not in registry:
                errors.append(f"{name}: allowed action {action} is not registered")
        named = sorted(set(re.findall(r"`([a-z][a-z0-9_]+\.[a-z][a-z0-9_.]+)`", text)) & registry)
        for action in named:
            if action not in actions:
                errors.append(f"{name}: names `{action}` but does not allow it")
        for section in ("## Triggers", "## Procedure", "## Refusals", "## Links"):
            if section not in body:
                errors.append(f"{name}: missing {section} section")
        if "harness-only" not in body.lower():
            errors.append(f"{name}: does not state it is harness-only")
        if "job_catalogue" not in body:
            errors.append(f"{name}: does not disclaim a job_catalogue position")
        if "## Triggers" in body:
            trigger_block = body.split("## Triggers", 1)[1].split("\n## ", 1)[0]
            if not re.search(r"^\s*[-*]\s+\S", trigger_block, re.M):
                errors.append(f"{name}: Triggers section has no trigger")
        refusals = body.split("## Refusals", 1)[1].split("\n## ", 1)[0] if "## Refusals" in body else ""
        if refusals.count("Refused:") < 2:
            errors.append(f"{name}: names fewer than two refusals")
        links = re.findall(r"\]\(([^)\s]+)\)", body)
        if not links:
            errors.append(f"{name}: names no links")
        for target in links:
            if not resolve_link(path, target):
                errors.append(f"{name}: link {target} does not resolve")

    required_terms = {
        "architecture-maturity": [
            "architecture.maturity_assess",
            "architecture.maturity_plan",
            "architecture.maturity_list",
            "architecture.skills_assess",
            "architecture.skills_list",
            "nine",
            "seven",
            "0–5",
            "ART.16",
        ],
        "architecture-rcda": [
            "RCDA",
            "risk and cost",
            "PR-ARCH-09",
            "PR-ARCH-10",
            "enabler_kind",
            "nonfunctional_requirement",
            "trace_link",
        ],
        "architecture-board-operation": [
            "charter",
            "quorum",
            "waiver",
            "compliance",
            "conveyor-architecture-board",
            "Design Board",
            "architecture.board_decide",
            "architecture.board_sit_decide",
        ],
        "artifact-taxonomy": [
            "47",
            "mandatory metadata",
            "artifact_type",
            "diagram",
            "meta.viewpoint",
            "document_id",
            "entries",
            "architecture.types_create",
        ],
        "principles-author": [
            "AP-01",
            "AP-33",
            "20 core",
            "13 data",
            "check-principles.py",
            "scripts/ci/",
            "citation",
            "retired",
            "crosswalk",
            "architecture.artifacts_entries",
        ],
    }
    for name, terms in required_terms.items():
        text = skill_texts.get(name, "")
        for term in terms:
            if term not in text:
                errors.append(f"{name}: missing required content {term!r}")
    # No legacy principle ids or out-of-range AP ids in the principles skill.
    principles = skill_texts.get("principles-author", "")
    for match in re.finditer(r"(?<![\w-])DP-\d{1,2}(?![\w.])", principles):
        errors.append(f"principles-author: cites legacy id {match.group(0)!r}")
    for match in re.finditer(r"(?<![\w-])AP-(\d{2})(?!\d)", principles):
        if match.group(0) not in {f"AP-{i:02d}" for i in range(1, 34)}:
            errors.append(f"principles-author: cites out-of-range id {match.group(0)!r}")

    # Harness-only discipline: no skill name is a seeded runtime job, agent or disposition.
    org = load_json("seed/organisation.json")
    role_agents = load_json("seed/role-agents.json")
    dispositions = load_json("seed/role-dispositions.json")
    job_keys = {job.get("key") for job in org.get("jobs", [])}
    agent_keys = {agent.get("key") for agent in role_agents.get("agents", [])}
    role_text_keys = set((role_agents.get("role_text") or {}).keys())
    disposition_keys = set((dispositions.get("roles") or {}).keys())
    for name in SKILLS:
        variants = {name, name.replace("-", "_")}
        clash = variants & (job_keys | agent_keys | role_text_keys | disposition_keys)
        if clash:
            errors.append(f"{name}: harness skill name collides with runtime seed key(s) {sorted(clash)}")

    # The disposition doc records each skill harness-only and prepares the CLAUDE.md rows.
    doc_path = ROOT / "docs" / "plans" / "inception" / "agent-layer" / "harness-role-skills.md"
    doc = read("docs/plans/inception/agent-layer/harness-role-skills.md")
    if doc:
        flat = " ".join(doc.split())
        if "no `job_catalogue` claim" not in flat:
            errors.append("harness-role-skills.md: does not state the no `job_catalogue` claim")
        for name in SKILLS:
            rows = [line for line in doc.splitlines() if f"`{name}`" in line]
            if not any("harness-only" in line for line in rows):
                errors.append(f"harness-role-skills.md: no harness-only row for `{name}`")
            prepared = [
                line for line in rows
                if line.strip().startswith("|") and line.rstrip().endswith(f"`{name}` |")
            ]
            if not prepared:
                errors.append(
                    f"harness-role-skills.md: no prepared CLAUDE.md Roles row for `{name}`"
                )
        # Build a temporary CLAUDE.md with the prepared rows applied and run the real checker.
        claude = read("CLAUDE.md")
        prepared_rows = []
        for name in SKILLS:
            for line in doc.splitlines():
                if (
                    line.strip().startswith("|")
                    and line.rstrip().endswith(f"`{name}` |")
                    and "harness-only" not in line
                ):
                    prepared_rows.append(line)
                    break
        if not prepared_rows:
            errors.append("harness-role-skills.md: prepared CLAUDE.md rows are absent")
        elif claude:
            marker = "\n## Agents — dispatch the one that answers the question"
            if marker not in claude:
                errors.append("CLAUDE.md: could not locate the Roles table boundary")
            else:
                patched = claude.replace(
                    marker,
                    "\n" + "\n".join(prepared_rows) + "\n" + marker,
                    1,
                )
                with tempfile.TemporaryDirectory(prefix="preag-claude.") as tmp:
                    temp_claude = Path(tmp) / "CLAUDE.md"
                    temp_claude.write_text(patched, encoding="utf-8")
                    code, out = run(
                        [
                            sys.executable,
                            "-I",
                            "scripts/check-skills.py",
                            "--check",
                            "--claude-md",
                            str(temp_claude),
                        ]
                    )
                if code != 0:
                    errors.append(
                        "check-skills.py --check is not green with the prepared CLAUDE.md rows: "
                        + out.strip().splitlines()[0][:200]
                    )
        code, out = run([sys.executable, "-I", "scripts/check-skills.py", "--self-test"])
        if code != 0:
            errors.append(f"check-skills.py --self-test exited {code}")
        # The live tree is green, or red only on the owner-applied rows still pending.
        code, out = run([sys.executable, "-I", "scripts/check-skills.py", "--check"])
        if code != 0:
            lines = [line.strip() for line in out.splitlines() if line.strip()]
            fails = [line for line in lines if line.startswith("FAIL: ")]
            allowed_missing = {
                f"FAIL: CLAUDE.md § Roles has no row for the installed skill `{name}`"
                for name in SKILLS
            }
            unexpected = fails and any(line not in allowed_missing for line in fails)
            if unexpected:
                errors.append(
                    "check-skills.py --check fails beyond the pending owner-applied rows: "
                    + "; ".join(fails[:4])
                )
            elif not fails:
                errors.append("check-skills.py --check exited non-zero without a FAIL line")

    # Run the modelling-skill checker's architecture consistency if present (no compile).
    if (ROOT / "scripts" / "ci" / "check-modelling-skills.py").is_file():
        code, out = run([sys.executable, "-I", "scripts/ci/check-modelling-skills.py", "--skill", "archimate"])
        if code != 0:
            errors.append(f"check-modelling-skills.py --skill archimate exited {code}")


def check_runtime_wiring():
    org = load_json("seed/organisation.json")
    role_agents = load_json("seed/role-agents.json")
    dispositions = load_json("seed/role-dispositions.json")
    programme = load_json("seed/programme-definition.json")
    evidence = load_json("docs/evidence/agent-wiring/role-text.json")

    jobs = {job.get("key"): job for job in org.get("jobs", [])}
    agents = {agent.get("key"): agent for agent in role_agents.get("agents", [])}
    role_texts = role_agents.get("role_text") or {}
    roles = dispositions.get("roles") or {}

    # Every Preliminary action is seeded to its owning role(s), consistently and with the right effect.
    for action in PRELIM_ACTIONS:
        owners, effect = OWNERS[action]
        found = []
        for job in org.get("jobs", []):
            definition = job.get("definition") or {}
            if definition.get("executor_kind") != "internal_agent":
                continue
            grants = {
                grant.get("op"): grant.get("max_side_effect")
                for grant in definition.get("grants") or []
            }
            if action in grants:
                found.append(job.get("key"))
                if grants[action] != effect:
                    errors.append(
                        f"{job.get('key')}: grant {action} has ceiling {grants[action]!r}, expected {effect!r}"
                    )
        if set(found) != owners:
            errors.append(
                f"{action}: granted to {sorted(found)}, expected owning roles {sorted(owners)}"
            )
        for role in owners:
            agent = agents.get(role)
            if agent is None:
                errors.append(f"{action}: owning role {role} has no declared role agent")
            elif action not in (agent.get("allowed_actions") or []):
                errors.append(f"{action}: owning role {role} allowed_actions does not name it")

    # architect's grants and role text agree: approval authority escalates, not granted.
    architect = agents.get("architect")
    architect_job = jobs.get("architect")
    arch_grants = {
        grant.get("op") for grant in (architect_job.get("definition") or {}).get("grants") or []
    }
    arch_allowed = set((architect or {}).get("allowed_actions") or [])
    for forbidden in (
        "architecture.artifacts_approve",
        "architecture.contracts_approve",
        "architecture.board_decide",
        "architecture.board_sit_decide",
        "approvals.decide",
    ):
        if forbidden in arch_allowed:
            errors.append(f"architect: still allows approval/decision action {forbidden}")
        if forbidden in arch_grants:
            errors.append(f"architect: still holds grant {forbidden}")
    arch_text = role_texts.get("architect", "")
    if "You may call" not in arch_text or "You must not call" not in arch_text:
        errors.append("architect role text lacks the may-call / must-not clauses")
    else:
        may_call, _, must_not = arch_text.partition("You must not call")
        for forbidden in (
            "architecture.artifacts_approve",
            "architecture.contracts_approve",
            "architecture.board_decide",
            "architecture.board_sit_decide",
        ):
            if forbidden in may_call:
                errors.append(f"architect role text grants {forbidden} in its may-call clause")
            if forbidden not in must_not:
                errors.append(f"architect role text does not refuse {forbidden}")
        for action in sorted(OWNERS):
            if "architect" in OWNERS[action][0] and action not in may_call:
                errors.append(f"architect role text does not name its granted action {action}")
    if "Escalate an authority or gate decision to the project manager and the architecture board" not in arch_text:
        errors.append("architect role text no longer escalates to the project manager and architecture board")

    # Every role granted a Preliminary action names it in its role text and refuses nothing granted.
    for action, (owners, _effect) in OWNERS.items():
        for role in owners:
            text = role_texts.get(role, "")
            if not text:
                errors.append(f"{role}: no role_text for its Preliminary grants")
                continue
            may_call, _, must_not = text.partition("You must not call")
            if action not in may_call:
                errors.append(f"{role}: role text does not name granted Preliminary action {action}")
            if action in must_not:
                errors.append(f"{role}: role text refuses the granted action {action}")

    # Every escalation target named by role text resolves to a runtime role or job.
    runtime_keys = (
        set(jobs)
        | {job.get("key") for job in programme.get("jobs", [])}
        | set(roles)
    )
    for role, text in sorted(role_texts.items()):
        for match in re.finditer(r"\bEscalate\b[^.]*?\bto\s+(.*?)(?:;|\.|$)", text, re.I):
            clause = match.group(1).strip()
            parts = [part.strip() for part in re.split(r"\s+and\s+|,\s*", clause) if part.strip()]
            for part in parts:
                target = re.sub(r"^(?:the\s+)+", "", part, flags=re.I).strip().lower()
                if target in HUMAN_TARGETS:
                    continue
                key = ESCALATION_ROUTES.get(target)
                if key is None:
                    errors.append(f"{role}: unclassified escalation target {part!r}")
                elif key not in runtime_keys:
                    errors.append(f"{role}: escalation target {part!r} -> {key} is not a runtime role or job")

    # The two missing runtime targets exist as seeded jobs and dispositions.
    for key, disposition in (("architecture_board", "governance-only"), ("programme_architect", "bound")):
        if key not in jobs:
            errors.append(f"runtime target {key} is not seeded in seed/organisation.json jobs")
        row = roles.get(key)
        if row is None:
            errors.append(f"runtime target {key} has no disposition")
        elif row.get("disposition") != disposition:
            errors.append(
                f"runtime target {key} disposition is {row.get('disposition')!r}, expected {disposition!r}"
            )
    doc = read("docs/plans/inception/agent-layer/harness-role-skills.md")
    if "owner" not in doc or "BR-38" not in doc:
        errors.append("disposition doc does not record the human owner escalation target (BR-38)")
    if "architecture_board" not in doc or "programme_architect" not in doc:
        errors.append("disposition doc does not record the added runtime targets")

    # Committed live role-text receipt agrees with the seed role texts (LIVE.1 stays green).
    recorded = {row.get("agent_key"): row.get("role_text") for row in evidence.get("agents", [])}
    if set(recorded) != set(role_texts):
        errors.append(
            f"role-text evidence keys {sorted(set(recorded) ^ set(role_texts))} differ from the seed"
        )
    for key, text in role_texts.items():
        if recorded.get(key) != text:
            errors.append(f"role-text evidence for {key} differs from seed/role-agents.json")

    # The agent-wiring gate (R1 dispositions, R2/R3 grants, R4 role text, R7 conversational grants).
    code, out = run([sys.executable, "-I", "scripts/check-agent-wiring.py"])
    if code != 0:
        errors.append(f"check-agent-wiring.py exited {code}: {out.strip().splitlines()[:2]}")
    code, out = run([sys.executable, "-I", "scripts/check-agent-wiring.py", "--self-test"])
    if code != 0:
        errors.append(f"check-agent-wiring.py --self-test exited {code}: {out.strip().splitlines()[:2]}")

    # Grants live in the job definitions and role allowlists, not a made-up toolkit grant.
    grants_doc = load_json("seed/agent-grants.json")
    for grant in grants_doc.get("grants", []):
        for action in grant.get("expected_tools") or []:
            if action in PRELIM_ACTIONS:
                errors.append(f"agent-grants.json invents toolkit tool {action} for a Preliminary action")

    return len(org.get("jobs", []))


if tag == "PREAG.1":
    check_skills_bundle()
elif tag == "PREAG.2":
    check_runtime_wiring()
else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if errors:
    for error in errors:
        print(f"FAIL: {tag} {error}")
    sys.exit(1)

if tag == "PREAG.1":
    print(
        "ok: PREAG.1 the five Preliminary repo harness skills exist, carry triggers/steps/refusals/actions/links, "
        "are dispositioned harness-only without a job_catalogue claim, and the prepared CLAUDE.md Roles rows "
        "make check-skills.py --check green"
    )
else:
    print(
        "ok: PREAG.2 seeded grants name the Preliminary actions for their owning roles, architect's grants and "
        "role text agree on escalating approval authority, and every escalation target resolves to a runtime role or job"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  PREAG.1 | PREAG.2) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/preliminary_agent_roles.sh PREAG.1|PREAG.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "preliminary_agent_roles: FAIL" >&2
  exit 1
fi
