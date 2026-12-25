#!/usr/bin/env bash
# conveyor architecture role split (owner direction 2026-12-22) — ARCHROLE.1, ARCHROLE.2,
# ARCHROLE.3, ARCHROLE.LMA.1–4 and ARCHROLE.CMA.1–3.
#
# The split of the architecture roles into strategic, enterprise (future domain and system),
# programme and solution (project), and the two architecture capabilities with their own
# procedures and artefacts standards:
#   - line-management architecture (continuous; strategic and tactical) — LMA-AS-1;
#   - change-management architecture (non-continuous; programmes/projects, MSP/SAFe) — CMA-AS-1.
#
# Reads committed files only: seed/organisation.json, seed/role-agents.json,
# seed/role-dispositions.json, seed/output-standard.json, docs/evidence/agent-wiring/role-text.json,
# the two skills, CLAUDE.md, the disposition doc, the design doc and the two procedure documents.
# No network, no clock, no database, no cargo compile.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.1
#   bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.2
#   ... ARCHROLE.3, ARCHROLE.4, ARCHROLE.LMA.1, ARCHROLE.LMA.2, ARCHROLE.LMA.3, ARCHROLE.LMA.4,
#       ARCHROLE.CMA.1, ARCHROLE.CMA.2, ARCHROLE.CMA.3
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=ARCHROLE.1 the five architecture roles are seeded: strategic_architect,
#                 enterprise_architect, programme_architect, domain_architect and
#                 system_architect active internal_agent jobs with least-privilege grants
#                 (no approve/decide action), and solution_architect active; dispositions
#                 counted (21 bound / 5 governance-only / 12 standby); role agents, role texts,
#                 the six skills (no destructive grant), the CLAUDE.md § Roles rows and the
#                 role-text evidence (role text and allowed_actions) agree.
# @verify=ARCHROLE.2 the line-management architecture capability has its procedures
#                 (PR-LMA-01..03 plus the re-seated PR-ARCH-01/02/03/04/06/07/08/14) and its
#                 artefact standard LMA-AS-1 in line-management-architecture-procedures.md, with
#                 the design doc mapping strategic + enterprise roles to it.
# @verify=ARCHROLE.3 the change-management architecture capability has its procedures
#                 (PR-CMA-01..03 plus the re-seated PR-ARCH-05/09/10/11/12/13) and its artefact
#                 standard CMA-AS-1 in change-management-architecture-procedures.md, including
#                 just-in-time architecture and the architecture runway, with the design doc
#                 mapping programme + solution roles to it.
# @verify=ARCHROLE.4 negative fixtures: a role allowlist naming a forbidden approve/decide
#                 action, a role text without the may-call/must-not clauses, a procedure without
#                 its lead seat, and a standard without required metadata each fail named.
# @verify=ARCHROLE.LMA.1 PR-LMA-01 strategic architecture review: lead seat strategic_architect,
#                 Board/owner approval by a distinct approver, LMA-AS-1 metadata and strategic
#                 architecture artefact output.
# @verify=ARCHROLE.LMA.2 PR-LMA-02 enterprise architecture standard and principles governance:
#                 lead seat enterprise_architect, distinct approver, LMA-AS-1 categories and
#                 required metadata.
# @verify=ARCHROLE.LMA.3 PR-LMA-03 architecture governance calendar and maturity cycle: lead seat
#                 enterprise_architect, review calendar, maturity/skills assessments and dated
#                 target plan outputs.
# @verify=ARCHROLE.LMA.4 the seven strategic-artefact categories (business-model-canvas,
#                 target-operating-model, go-to-market, three-horizon-planning,
#                 enterprise-continuum, swot-balanced-scorecard, strategic-workshop-sequence)
#                 exist in seed/output-standard.json categories and templates, each template has
#                 required headings present in its skeleton with declared sources and explicit
#                 GAP cells, LMA-AS-1 names them, and missing/tampered categories fail closed.
# @verify=ARCHROLE.CMA.1 PR-CMA-01 just-in-time architecture decision: lead seat
#                 solution_architect, ADR (adr-register) traced to the delivery contract/artefact,
#                 Board decision only when a contract, principle or deviation changes.
# @verify=ARCHROLE.CMA.2 PR-CMA-02 architecture runway enabler intake: enabler feature row
#                 (enabler_kind), measurable nonfunctional_requirement (ISO/IEC 25010), trace_link
#                 to the architecture_artifact before acceptance.
# @verify=ARCHROLE.CMA.3 PR-CMA-03 programme architecture contract set-up: lead seat
#                 programme_architect, the contract kind decides the gate, distinct approver, the
#                 live delivery contract is the Phase-G subject.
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
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

FORBIDDEN = (
    "architecture.artifacts_approve",
    "architecture.contracts_approve",
    "architecture.board_decide",
    "architecture.board_sit_decide",
    "approvals.decide",
)
NEW_ROLES = (
    "strategic_architect",
    "enterprise_architect",
    "programme_architect",
    "domain_architect",
    "system_architect",
)
LMA_DOC = "docs/plans/procedures/line-management-architecture-procedures.md"
CMA_DOC = "docs/plans/procedures/change-management-architecture-procedures.md"
DESIGN_DOC = "docs/plans/architecture/architecture-roles-and-capabilities.md"
OUTPUT_STANDARD_REL = "seed/output-standard.json"
STRATEGIC_CATEGORIES = (
    "business-model-canvas",
    "target-operating-model",
    "go-to-market",
    "three-horizon-planning",
    "enterprise-continuum",
    "swot-balanced-scorecard",
    "strategic-workshop-sequence",
)


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


def load(rel):
    text = read(rel)
    if not text:
        return {}
    try:
        return json.loads(text)
    except json.JSONDecodeError as exc:
        error(f"{rel} is not JSON: {exc}")
        return {}


def frontmatter(text):
    if not text.startswith("---\n"):
        return {}, text
    end = text.find("\n---", 4)
    if end < 0:
        return {}, text
    fields = {}
    for line in text[4:end].splitlines():
        key, sep, value = line.partition(":")
        if sep and not line.startswith((" ", "\t")):
            fields[key.strip()] = value.strip()
    return fields, text[end + 4:]


def skill_allowed(text):
    block = re.search(r"^allowed-actions:\s*\n((?:[ \t]+- .*\n)+)", text, re.M)
    return sorted(re.findall(r"^[ \t]+- (\S+)\s*$", block.group(1), re.M)) if block else []


def section(text, heading, stop="\n### "):
    if heading not in text:
        return ""
    tail = text.split(heading, 1)[1]
    return tail.split(stop, 1)[0]


def forbidden_in(actions):
    return sorted(set(actions) & set(FORBIDDEN))


def role_text_problems(key, text):
    problems = []
    if "You may call" not in text:
        problems.append(f"{key}: role text has no `You may call` clause")
    if "You must not call" not in text:
        problems.append(f"{key}: role text has no `You must not call` clause")
    may_call, _, must_not = text.partition("You must not call")
    for action in forbidden_in(re.findall(r"[a-z][a-z0-9_]+\.[a-z][a-z0-9_.]+", text)):
        if action in may_call:
            problems.append(f"{key}: role text grants forbidden {action} in its may-call clause")
        if action not in must_not:
            problems.append(f"{key}: role text does not refuse {action}")
    if "Escalate" not in must_not and "Escalate" not in text:
        problems.append(f"{key}: role text has no escalation route")
    return problems


def procedure_problems(name, block, seat):
    problems = []
    if seat not in block:
        problems.append(f"{name}: lead seat {seat} is not named")
    if "Gates:" not in block and "**Gates:**" not in block and "| Gates |" not in block:
        problems.append(f"{name}: gates are not named")
    if "Outputs:" not in block and "**Outputs:**" not in block and "| Outputs |" not in block:
        problems.append(f"{name}: outputs are not named")
    return problems


def standard_metadata_problems(name, text):
    problems = []
    if "required metadata" not in text.lower():
        problems.append(f"{name}: required metadata is not named")
    if "artifact-taxonomy-and-metadata.md" not in text:
        problems.append(f"{name}: the common metadata standard is not cited")
    return problems


def heading_key(value):
    return " ".join(str(value).split()).strip().lower()


def skeleton_headings(markdown):
    found = set()
    fence = None
    for line in markdown.splitlines():
        stripped = line.lstrip()
        if stripped.startswith("```") or stripped.startswith("~~~"):
            marker = stripped[0]
            if fence is None:
                fence = marker
            elif fence == marker:
                fence = None
            continue
        if fence is not None or not stripped.startswith("#"):
            continue
        level = len(stripped) - len(stripped.lstrip("#"))
        rest = stripped[level:]
        if level > 6 or not rest[:1].isspace():
            continue
        text = rest.strip().rstrip("#").strip()
        if text:
            found.add(heading_key(text))
    return found


def strategic_category_problems(standard):
    problems = []
    if not isinstance(standard, dict):
        return ["seed/output-standard.json is not an object"]
    categories = standard.get("categories")
    templates = standard.get("templates")
    if not isinstance(categories, list):
        problems.append("categories is not a list")
        categories = []
    if not isinstance(templates, dict):
        problems.append("templates is not an object")
        templates = {}
    for category in STRATEGIC_CATEGORIES:
        if category not in categories:
            problems.append(f"category {category!r} is missing from categories")
        template = templates.get(category)
        if not isinstance(template, dict):
            problems.append(f"category {category!r} has no template")
            continue
        required = template.get("required")
        if not isinstance(required, list) or not required:
            problems.append(f"template {category!r} has no required headings")
            continue
        skeleton = template.get("skeleton")
        if not isinstance(skeleton, str) or not skeleton.strip():
            problems.append(f"template {category!r} has no skeleton")
            continue
        present = skeleton_headings(skeleton)
        sources = template.get("sources") if isinstance(template.get("sources"), dict) else {}
        for heading in required:
            if not isinstance(heading, str) or not heading.strip():
                problems.append(f"template {category!r} has an empty required heading")
                continue
            if heading_key(heading) not in present:
                problems.append(
                    f"template {category!r} skeleton lacks required heading {heading!r}"
                )
            if not sources.get(heading):
                problems.append(
                    f"template {category!r} required heading {heading!r} has no source"
                )
        if "GAP" not in skeleton:
            problems.append(f"template {category!r} does not mark unanswered content GAP")
    return problems


def strategic_standard_problems(text):
    problems = []
    standard = section(text, "## 4. Artefact standard LMA-AS-1", "\n### Gherkin")
    if not standard:
        return [f"{LMA_DOC} has no LMA-AS-1 section"]
    for category in STRATEGIC_CATEGORIES:
        if category not in standard:
            problems.append(f"LMA-AS-1 does not name category {category!r}")
    if "recorded gap" in standard.lower():
        problems.append("LMA-AS-1 still records a gap instead of naming the categories")
    return problems


org = load("seed/organisation.json")
jobs = {job.get("key"): job for job in org.get("jobs", []) if isinstance(job, dict)}
role_agents = load("seed/role-agents.json")
agents = {a.get("key"): a for a in role_agents.get("agents", []) if isinstance(a, dict)}
role_texts = role_agents.get("role_text") or {}
dispositions = load("seed/role-dispositions.json")
roles = dispositions.get("roles") or {}
bound_roles = dispositions.get("bound_roles") or {}
evidence = load("docs/evidence/agent-wiring/role-text.json")
evidence_agents = {
    row.get("agent_key"): row
    for row in evidence.get("agents", [])
    if isinstance(row, dict)
}
claude = read("CLAUDE.md")
disposition_doc = read("docs/plans/inception/agent-layer/harness-role-skills.md")
design = read(DESIGN_DOC)


if tag == "ARCHROLE.1":
    for key in NEW_ROLES + ("solution_architect",):
        job = jobs.get(key)
        if not job:
            error(f"seed/organisation.json has no {key} job")
            continue
        if job.get("status") != "active":
            error(f"{key} job status is {job.get('status')!r}, expected active")
        definition = job.get("definition") or {}
        if definition.get("executor_kind") != "internal_agent":
            error(f"{key} executor_kind is {definition.get('executor_kind')!r}")
        grant_ops = {
            grant.get("op"): grant.get("max_side_effect")
            for grant in definition.get("grants") or []
            if isinstance(grant, dict)
        }
        if grant_ops.get("surfaces.show") != "read":
            error(f"{key} lacks surfaces.show read grant")
        bad_grants = forbidden_in(grant_ops)
        if bad_grants:
            error(f"{key} grants forbidden action(s) {bad_grants}")
        destructive = sorted(op for op, effect in grant_ops.items() if effect == "destructive")
        if destructive:
            error(f"{key} must hold no destructive grant: {destructive}")
        agent = agents.get(key)
        if agent is None:
            error(f"seed/role-agents.json has no {key} agent")
        else:
            allowed = agent.get("allowed_actions") or []
            bad_allowed = forbidden_in(allowed)
            if bad_allowed:
                error(f"{key} allowed_actions names forbidden action(s) {bad_allowed}")
            if sorted(grant_ops) != sorted(allowed):
                missing = sorted(set(allowed) - set(grant_ops))
                extra = sorted(set(grant_ops) - set(allowed))
                error(f"{key} job grants differ from allowed_actions (missing={missing}, extra={extra})")
        text = role_texts.get(key, "")
        if not text:
            error(f"{key} has no role_text")
        for problem in role_text_problems(key, text):
            error(problem)
        skill_path = f".claude/skills/{key.replace('_', '-')}/SKILL.md"
        skill_text = read(skill_path)
        if not skill_text:
            error(f"{skill_path} is missing")
        else:
            fields, _body = frontmatter(skill_text)
            if fields.get("name") != key.replace("_", "-"):
                error(f"{skill_path} frontmatter name is {fields.get('name')!r}")
            if not fields.get("description") or "Use when" not in fields.get("description", ""):
                error(f"{skill_path} description has no Use-when trigger")
            allowed = skill_allowed(skill_text)
            bad = forbidden_in(allowed)
            if bad:
                error(f"{skill_path} allowed-actions names forbidden {bad}")
            if agent is not None and sorted(agent.get("allowed_actions") or []) != allowed:
                error(f"{skill_path} allowed-actions differ from the {key} role agent allowlist")
        row = f"`{key.replace('_', '-')}` |"
        if not any(row in line and "|" in line for line in claude.splitlines()):
            error(f"CLAUDE.md § Roles has no row for `{key.replace('_', '-')}`")
        if not any(
            f"`{key.replace('_', '-')}`" in line and "harness-only" in line
            for line in disposition_doc.splitlines()
        ):
            error(f"harness-role-skills.md has no harness-only row for `{key.replace('_', '-')}`")
        recorded = evidence_agents.get(key)
        if recorded is None:
            error(f"role-text evidence has no {key} row")
        elif recorded.get("role_text") != text:
            error(f"role-text evidence for {key} differs from seed/role-agents.json")
        if recorded is not None and agent is not None:
            if sorted(recorded.get("allowed_actions") or []) != sorted(
                agent.get("allowed_actions") or []
            ):
                error(
                    f"role-text evidence allowed_actions for {key} differ from "
                    "seed/role-agents.json"
                )
        if roles.get(key, {}).get("disposition") != "bound":
            error(f"{key} disposition is {roles.get(key, {}).get('disposition')!r}, expected bound")
        if bound_roles.get(key) != [key]:
            error(f"{key} bound_roles is {bound_roles.get(key)!r}")
    if roles.get("architecture_board", {}).get("disposition") != "governance-only":
        error("architecture_board disposition must remain governance-only")
    if roles.get("solution_architect", {}).get("disposition") != "bound":
        error("solution_architect disposition must remain bound")
    counts = {}
    for row in roles.values():
        key = row.get("disposition") if isinstance(row, dict) else None
        counts[key] = counts.get(key, 0) + 1
    if counts != {"bound": 21, "governance-only": 5, "standby": 12}:
        error(f"disposition census is {counts}, expected bound 21 / governance-only 5 / standby 12")
    for role in (
        "strategic_architect",
        "enterprise_architect",
        "programme_architect",
        "domain_architect",
        "system_architect",
        "solution_architect",
    ):
        if role not in design:
            error(f"{DESIGN_DOC} does not name role {role}")
    if "line-management" not in design or "change-management" not in design:
        error(f"{DESIGN_DOC} does not name both capabilities")

elif tag == "ARCHROLE.2":
    lma = read(LMA_DOC)
    if not lma:
        error(f"{LMA_DOC} is missing")
    for token in (
        "PR-LMA-01", "PR-LMA-02", "PR-LMA-03", "LMA-AS-1",
        "PR-ARCH-01", "PR-ARCH-02", "PR-ARCH-03", "PR-ARCH-04",
        "PR-ARCH-06", "PR-ARCH-07", "PR-ARCH-08", "PR-ARCH-14",
        "strategic_architect", "enterprise_architect", "line-management architecture",
    ):
        if token not in lma:
            error(f"{LMA_DOC} lacks {token!r}")
    if "draft" not in lma.lower():
        error(f"{LMA_DOC} does not mark its procedures as drafts")
    if "no procedure published live" not in lma and "no procedure is published" not in lma:
        error(f"{LMA_DOC} does not state that no procedure is published live")
    for token in ("line-management", "strategic architect", "enterprise architect"):
        if token not in design.lower():
            error(f"{DESIGN_DOC} lacks the line-management mapping token {token!r}")

elif tag == "ARCHROLE.3":
    cma = read(CMA_DOC)
    if not cma:
        error(f"{CMA_DOC} is missing")
    for token in (
        "PR-CMA-01", "PR-CMA-02", "PR-CMA-03", "CMA-AS-1",
        "PR-ARCH-05", "PR-ARCH-09", "PR-ARCH-10", "PR-ARCH-11",
        "PR-ARCH-12", "PR-ARCH-13",
        "programme_architect", "solution_architect", "change-management architecture",
        "just-in-time", "architecture runway", "MSP", "SAFe",
    ):
        if token not in cma:
            error(f"{CMA_DOC} lacks {token!r}")
    if "draft" not in cma.lower():
        error(f"{CMA_DOC} does not mark its procedures as drafts")
    if "no procedure published live" not in cma and "no procedure is published" not in cma:
        error(f"{CMA_DOC} does not state that no procedure is published live")
    for token in ("change-management", "programme architect", "solution architect", "just-in-time", "runway"):
        if token not in design.lower():
            error(f"{DESIGN_DOC} lacks the change-management mapping token {token!r}")

elif tag == "ARCHROLE.4":
    fixture_errors = []
    if not forbidden_in(["architecture.board_decide"]):
        fixture_errors.append("a forbidden action in an allowlist was not flagged")
    if not role_text_problems("fixture", "You may call everything. approvals.decide is fine."):
        fixture_errors.append("a role text without the must-not clauses was not flagged")
    if not procedure_problems("PR-FIXTURE", "Gates: x. Outputs: y.", "strategic_architect"):
        fixture_errors.append("a procedure without its lead seat was not flagged")
    if not standard_metadata_problems("AS-FIXTURE", "scope only"):
        fixture_errors.append("a standard without required metadata was not flagged")
    for problem in fixture_errors:
        error(f"negative fixture: {problem}")

elif tag == "ARCHROLE.LMA.1":
    lma = read(LMA_DOC)
    block = section(lma, "### PR-LMA-01")
    if not block:
        error(f"{LMA_DOC} has no PR-LMA-01 section")
    for problem in procedure_problems("PR-LMA-01", block, "strategic_architect"):
        error(problem)
    for token in ("Board/owner", "distinct", "LMA-AS-1", "strategic architecture artefact"):
        if token not in block:
            error(f"PR-LMA-01 lacks {token!r}")

elif tag == "ARCHROLE.LMA.2":
    lma = read(LMA_DOC)
    block = section(lma, "### PR-LMA-02")
    if not block:
        error(f"{LMA_DOC} has no PR-LMA-02 section")
    for problem in procedure_problems("PR-LMA-02", block, "enterprise_architect"):
        error(problem)
    for token in ("distinct approver", "ADM profile", "artefact standard", "principles"):
        if token not in block:
            error(f"PR-LMA-02 lacks {token!r}")
    standard = section(lma, "## 4. Artefact standard LMA-AS-1", "\n### Gherkin")
    for problem in standard_metadata_problems("LMA-AS-1", standard):
        error(problem)
    for token in ("architecture-principles", "adm-profile", "artifact-standard", "maturity-assessment", "phase-b"):
        if token not in standard:
            error(f"LMA-AS-1 lacks category {token!r}")

elif tag == "ARCHROLE.LMA.3":
    lma = read(LMA_DOC)
    block = section(lma, "### PR-LMA-03")
    if not block:
        error(f"{LMA_DOC} has no PR-LMA-03 section")
    for problem in procedure_problems("PR-LMA-03", block, "enterprise_architect"):
        error(problem)
    for token in ("review calendar", "maturity", "skills", "dated target plan", "never a person"):
        if token not in block:
            error(f"PR-LMA-03 lacks {token!r}")

elif tag == "ARCHROLE.LMA.4":
    standard = load(OUTPUT_STANDARD_REL)
    if not standard:
        error(f"{OUTPUT_STANDARD_REL} is missing or unreadable")
    for problem in strategic_category_problems(standard):
        error(problem)
    lma = read(LMA_DOC)
    for problem in strategic_standard_problems(lma):
        error(problem)
    for category in STRATEGIC_CATEGORIES:
        if category not in design:
            error(f"{DESIGN_DOC} does not name strategic category {category!r}")
    # Fail-closed negative fixtures: a missing category, a missing template, an empty required
    # list, a skeleton that invents content instead of GAP, and an LMA-AS-1 table that drops a
    # category each must be refused.
    if standard:
        missing_category = json.loads(json.dumps(standard))
        missing_category["categories"].remove("business-model-canvas")
        if not strategic_category_problems(missing_category):
            error("negative fixture: a missing strategic category was not flagged")
        missing_template = json.loads(json.dumps(standard))
        missing_template["templates"].pop("go-to-market", None)
        if not strategic_category_problems(missing_template):
            error("negative fixture: a missing strategic template was not flagged")
        empty_required = json.loads(json.dumps(standard))
        empty_required["templates"]["three-horizon-planning"]["required"] = []
        if not strategic_category_problems(empty_required):
            error("negative fixture: a template with no required headings was not flagged")
        invented = json.loads(json.dumps(standard))
        invented["templates"]["swot-balanced-scorecard"]["skeleton"] = (
            "# SWOT and Balanced Scorecard\n\n## Strengths\n\nINVENTED CONTENT\n"
        )
        if not strategic_category_problems(invented):
            error("negative fixture: a skeleton without GAP was not flagged")
    tampered_lma = lma.replace("business-model-canvas", "removed-category")
    if tampered_lma != lma and not strategic_standard_problems(tampered_lma):
        error("negative fixture: an LMA-AS-1 table missing a category was not flagged")

elif tag == "ARCHROLE.CMA.1":
    cma = read(CMA_DOC)
    block = section(cma, "### PR-CMA-01")
    if not block:
        error(f"{CMA_DOC} has no PR-CMA-01 section")
    for problem in procedure_problems("PR-CMA-01", block, "solution_architect"):
        error(problem)
    for token in ("adr-register", "Board", "contract, a principle or a deviation", "trace"):
        if token not in block:
            error(f"PR-CMA-01 lacks {token!r}")

elif tag == "ARCHROLE.CMA.2":
    cma = read(CMA_DOC)
    block = section(cma, "### PR-CMA-02")
    if not block:
        error(f"{CMA_DOC} has no PR-CMA-02 section")
    for problem in procedure_problems("PR-CMA-02", block, "programme_architect"):
        error(problem)
    for token in ("enabler_kind", "nonfunctional_requirement", "ISO/IEC 25010", "trace_link", "architecture_artifact"):
        if token not in block:
            error(f"PR-CMA-02 lacks {token!r}")

elif tag == "ARCHROLE.CMA.3":
    cma = read(CMA_DOC)
    block = section(cma, "### PR-CMA-03")
    if not block:
        error(f"{CMA_DOC} has no PR-CMA-03 section")
    for problem in procedure_problems("PR-CMA-03", block, "programme_architect"):
        error(problem)
    for token in ("contract kind decides the gate", "distinct approver", "delivery contract", "Phase-G"):
        if token not in block:
            error(f"PR-CMA-03 lacks {token!r}")
    standard = section(cma, "## 4. Artefact standard CMA-AS-1", "\n### Gherkin")
    for problem in standard_metadata_problems("CMA-AS-1", standard):
        error(problem)
    for token in ("statement-of-architecture-work", "delivery-contract", "statement-of-intent", "request-for-architecture-work", "adr-register", "compliance-review", "waiver"):
        if token not in standard:
            error(f"CMA-AS-1 lacks category {token!r}")

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)
print(f"ok: {tag} architecture roles split scenario passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  ARCHROLE.1 | ARCHROLE.2 | ARCHROLE.3 | ARCHROLE.4 | ARCHROLE.LMA.1 | ARCHROLE.LMA.2 | ARCHROLE.LMA.3 | ARCHROLE.LMA.4 | ARCHROLE.CMA.1 | ARCHROLE.CMA.2 | ARCHROLE.CMA.3)
    run_check "$scenario"
    ;;
  *)
    echo "usage: bash scripts/ci/tests/architecture_roles_split.sh ARCHROLE.1|ARCHROLE.2|ARCHROLE.3|ARCHROLE.4|ARCHROLE.LMA.1..4|ARCHROLE.CMA.1..3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "architecture_roles_split: FAIL" >&2
  exit 1
fi
