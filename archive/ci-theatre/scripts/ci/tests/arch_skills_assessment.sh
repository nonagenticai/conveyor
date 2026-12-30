#!/usr/bin/env bash
# conveyor — WP-SKILLS: prepared architecture skills-assessment evidence pack for the six bound
# architecture roles and the fifteen architecture harness skills (status live-pending), with the
# honesty rules and fail-closed negative fixtures.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_skills_assessment.sh SKLAS.1
#   bash scripts/ci/tests/arch_skills_assessment.sh SKLAS.2
# Reads committed source, seeds, skills, docs and the prepared pack only: no network, no clock,
# no database, no cargo compile.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=SKLAS.1 the prepared pack docs/evidence/architecture-buildout/skills-assessment-2026-12-22/
#                 exists with README frontmatter status live-pending and assessment.json; the six
#                 bound runtime architecture roles (strategic_architect, enterprise_architect,
#                 domain_architect, programme_architect, system_architect, solution_architect) are
#                 active bound roles with playbooks and the fifteen architecture harness skills
#                 have playbooks and harness-only rows; every row carries all seven SKILL_CATEGORIES
#                 from crates/domain/src/architecture.rs; every citation resolves to a committed
#                 file and a non-empty line; no live or approval claim is present.
# @verify=SKLAS.2 honesty rules: GAP/unmeasured cells exist, carry level null and a reason (never a
#                 guessed level), proposed cells carry a basis and resolving citation, live-pending
#                 wording is present in README and assessment.json, and in-memory tampered copies
#                 (dropped citation, live-verified status, live-verified cell mark, invented
#                 approval row, missing role, missing category) are each refused for the intended
#                 reason.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import copy
import json
import re
import sys
from pathlib import Path

ROOT = Path.cwd()
TAG = sys.argv[1]
if TAG not in ("SKLAS.1", "SKLAS.2"):
    print(f"FAIL: {TAG} unknown scenario")
    sys.exit(2)

PACK = ROOT / "docs/evidence/architecture-buildout/skills-assessment-2026-12-22"
README = PACK / "README.md"
ASSESSMENT = PACK / "assessment.json"
HARNESS = ROOT / "scripts/ci/tests/arch_skills_assessment.sh"
FRAMEWORK_DOC = ROOT / "docs/plans/architecture/preliminary/architecture-skills-framework.md"
ROLE_DOC = ROOT / "docs/plans/architecture/architecture-roles-and-capabilities.md"
ORG = ROOT / "seed/organisation.json"
RA = ROOT / "seed/role-agents.json"
RD = ROOT / "seed/role-dispositions.json"
HS_DOC = ROOT / "docs/plans/inception/agent-layer/harness-role-skills.md"
DOMAIN = ROOT / "crates/domain/src/architecture.rs"

EXPECTED_ROLES = [
    "strategic_architect",
    "enterprise_architect",
    "domain_architect",
    "programme_architect",
    "system_architect",
    "solution_architect",
]
EXPECTED_HARNESS = [
    "strategic-architect",
    "enterprise-architect",
    "domain-architect",
    "programme-architect",
    "system-architect",
    "solution-architect",
    "archimate-modeller",
    "uml-modeller",
    "bpmn-modeller",
    "strategy-architect",
    "architecture-maturity",
    "architecture-rcda",
    "architecture-board-operation",
    "artifact-taxonomy",
    "principles-author",
]
SCHEMA = "conveyor.architecture.skills-assessment.prepared.v1"
CIT_RE = re.compile(r"^([A-Za-z0-9_./-]+):([0-9]+)$")
ALLOWED_STATUS = {"pending", "live-pending"}
ALLOWED_MARKS = {"proposed", "GAP", "unmeasured"}
ALLOWED_MARKS_LOWER = {"proposed", "gap", "unmeasured"}
FORBIDDEN_KEYS = {
    "approved",
    "approved_by",
    "approver",
    "approval",
    "approvals",
    "owner",
    "signature",
    "signed_by",
    "signed_off_by",
    "decided_by",
    "decision_by",
    "adopted_by",
    "live_verified",
    "live_verified_by",
}
LIVE_CLAIM_VALUES = {"live-verified", "live_verified", "verified", "live"}
APPROVAL_VALUES = {"approved", "adopted", "signed", "signed-off"}


def read_text(path):
    try:
        return path.read_text(encoding="utf-8")
    except OSError as exc:
        return ""


def load_json(path):
    try:
        return json.loads(path.read_text(encoding="utf-8")), None
    except OSError as exc:
        return None, f"{path} is unreadable: {exc}"
    except json.JSONDecodeError as exc:
        return None, f"{path} is not valid JSON: {exc}"


def domain_categories():
    text = read_text(DOMAIN)
    m = re.search(r"SKILL_CATEGORIES[^=]*=\s*\[(.*?)\];", text, re.S)
    if not m:
        return []
    return re.findall(r'"([a-z_]+)"', m.group(1))


def resolve_citation(cit):
    if not isinstance(cit, str) or not CIT_RE.match(cit):
        return f"malformed citation {cit!r}"
    rel, line_s = CIT_RE.match(cit).groups()
    if rel.startswith("/") or ".." in rel.split("/"):
        return f"citation escapes the repository: {cit}"
    path = ROOT / rel
    if not path.is_file():
        return f"citation file missing: {rel}"
    lines = read_text(path).splitlines()
    n = int(line_s)
    if n < 1 or n > len(lines):
        return f"citation line out of range: {cit} (file has {len(lines)} lines)"
    if not lines[n - 1].strip():
        return f"citation line is blank: {cit}"
    return None


def check_claims(value, where="$", errors=None):
    if errors is None:
        errors = []
    if isinstance(value, dict):
        for key, item in value.items():
            low_key = str(key).lower()
            if low_key in FORBIDDEN_KEYS:
                errors.append(
                    (
                        "approval_row_invented",
                        f"{where}.{key}: forbidden approval/owner/live-verified field",
                    )
                )
            if isinstance(item, str):
                low = item.strip().lower()
                if low_key == "status" or low_key == "mark":
                    allowed = ALLOWED_STATUS if low_key == "status" else ALLOWED_MARKS_LOWER
                    if low not in allowed:
                        if low in LIVE_CLAIM_VALUES or "verified" in low or "live" in low:
                            errors.append(
                                (
                                    "live_verified_claim",
                                    f"{where}.{key}: live/verified claim {item!r}",
                                )
                            )
                        elif low in APPROVAL_VALUES or "approv" in low or "adopt" in low:
                            errors.append(
                                (
                                    "approval_row_invented",
                                    f"{where}.{key}: approval/adoption claim {item!r}",
                                )
                            )
                        else:
                            errors.append(
                                (
                                    "invalid_status",
                                    f"{where}.{key}: invalid value {item!r}",
                                )
                            )
                else:
                    if low in LIVE_CLAIM_VALUES or "live-verified" in low or "live_verified" in low:
                        errors.append(
                            (
                                "live_verified_claim",
                                f"{where}.{key}: live-verified claim {item!r}",
                            )
                        )
                    elif low in APPROVAL_VALUES:
                        errors.append(
                            (
                                "approval_row_invented",
                                f"{where}.{key}: approval/adoption value {item!r}",
                            )
                        )
            check_claims(item, f"{where}.{key}", errors)
    elif isinstance(value, list):
        for index, item in enumerate(value):
            check_claims(item, f"{where}[{index}]", errors)
    return errors


def check_readme(text, errors):
    if not text:
        errors.append(("readme_missing", "README.md is missing or empty"))
        return
    if not text.startswith("---\n"):
        errors.append(("frontmatter_missing", "README.md lacks YAML frontmatter"))
        return
    end = text.find("\n---", 4)
    if end == -1:
        errors.append(("frontmatter_missing", "README.md frontmatter is unterminated"))
        return
    front = text[4:end]
    fm = {}
    for raw in front.splitlines():
        if not raw.strip():
            continue
        if ":" not in raw:
            errors.append(("frontmatter_invalid", f"frontmatter line is not key: value: {raw!r}"))
            continue
        key, val = raw.split(":", 1)
        fm[key.strip()] = val.strip()
    status = fm.get("status", "")
    if status not in ALLOWED_STATUS:
        errors.append(
            ("readme_status", f"README frontmatter status is {status!r}, expected pending/live-pending")
        )
    for key in FORBIDDEN_KEYS:
        if key in fm:
            errors.append(("approval_row_invented", f"README frontmatter carries forbidden key {key!r}"))
    for key in ("document", "prepared", "harness", "adoption_action", "adoption_status", "board_owner_adoption"):
        if key not in fm or not fm[key]:
            errors.append(("readme_frontmatter_missing", f"README frontmatter lacks {key!r}"))
    if fm.get("adoption_action") not in (None, "", "architecture.skills_assess"):
        errors.append(("readme_adoption_action", "README adoption_action is not architecture.skills_assess"))
    if fm.get("adoption_status") not in (None, "", "pending"):
        errors.append(("readme_adoption_status", "README adoption_status is not pending"))
    if fm.get("board_owner_adoption") not in (None, "", "pending"):
        errors.append(("readme_adoption_status", "README board_owner_adoption is not pending"))
    low = text.lower()
    required_phrases = [
        "live-pending",
        "architecture.skills_assess",
        "not a live assessment",
        "board/owner-pending",
        "gap",
        "scripts/ci/tests/arch_skills_assessment.sh",
        "docs/plans/architecture/preliminary/architecture-skills-framework.md",
        "@verify=sklas.1",
        "@verify=sklas.2",
    ]
    for needle in required_phrases:
        if needle not in low:
            errors.append(("readme_wording_missing", f"README lacks required honesty wording {needle!r}"))
    live_status = re.search(
        r"(?im)^\s*status\s*:\s*(live-verified|live_verified|verified|approved|adopted)\s*$", text
    )
    if live_status:
        errors.append(("live_verified_claim", f"README claims status {live_status.group(0).strip()!r}"))


def check_shape(data, categories, readme_text, check_readme_text=True):
    errors = []
    if not isinstance(data, dict):
        return [("pack_invalid", "assessment.json is not a JSON object")]
    if data.get("schema") != SCHEMA:
        errors.append(("schema", f"schema is {data.get('schema')!r}, expected {SCHEMA!r}"))
    if data.get("status") != "live-pending":
        errors.append(("live_pending_status", f"assessment status is {data.get('status')!r}, expected live-pending"))
    if data.get("not_a_live_assessment") is not True:
        errors.append(("not_live_claim", "assessment must state not_a_live_assessment: true"))
    adoption = data.get("adoption")
    if not isinstance(adoption, dict):
        errors.append(("adoption_missing", "assessment lacks the adoption block"))
    else:
        if adoption.get("action") != "architecture.skills_assess":
            errors.append(("adoption_action", "adoption.action is not architecture.skills_assess"))
        if adoption.get("status") != "pending":
            errors.append(("adoption_status", f"adoption.status is {adoption.get('status')!r}, expected pending"))
        if adoption.get("board_or_owner_adoption") != "pending":
            errors.append(("adoption_status", "adoption.board_or_owner_adoption must be pending"))
        if adoption.get("live_assessment_row_written") is not False:
            errors.append(("live_claim", "adoption.live_assessment_row_written must be false"))
        if adoption.get("owner_role") != "architect":
            errors.append(("adoption_owner_role", "adoption.owner_role must be architect"))
        note = str(adoption.get("note", "")).lower()
        if "architecture.skills_assess" not in note or "pending" not in note or "not live" not in note:
            errors.append(("adoption_wording", "adoption.note lacks the live-pending wording"))
        cit = adoption.get("action_citation")
        if not cit:
            errors.append(("citation_missing", "adoption.action_citation is missing"))
        else:
            why = resolve_citation(cit)
            if why:
                errors.append(("citation_unresolved", f"adoption.action_citation: {why}"))
        cit = adoption.get("owner_role_citation")
        if not cit:
            errors.append(("citation_missing", "adoption.owner_role_citation is missing"))
        else:
            why = resolve_citation(cit)
            if why:
                errors.append(("citation_unresolved", f"adoption.owner_role_citation: {why}"))

    gap = data.get("gap")
    if not isinstance(gap, dict):
        errors.append(("gap_missing", "assessment lacks the gap block"))
    else:
        if not str(gap.get("statement", "")).strip():
            errors.append(("gap_statement_missing", "gap.statement is empty"))
        cits = gap.get("citations", [])
        if not isinstance(cits, list) or not cits:
            errors.append(("citation_missing", "gap.citations is empty"))
        else:
            for c in cits:
                why = resolve_citation(c)
                if why:
                    errors.append(("citation_unresolved", f"gap.citations: {why}"))
        live_pending = str(gap.get("live_adoption_pending", "")).lower()
        if (
            "architecture.skills_assess" not in live_pending
            or "pending" not in live_pending
            or "board/owner-pending" not in live_pending
        ):
            errors.append(("gap_live_pending_wording", "gap.live_adoption_pending lacks required wording"))

    framework = data.get("framework")
    if not isinstance(framework, dict):
        errors.append(("framework_missing", "assessment lacks the framework block"))
    else:
        if framework.get("categories") != categories:
            errors.append(("framework_categories", f"framework.categories {framework.get('categories')!r} != domain {categories!r}"))
        for fld in ("gap_citation", "roles_gap_citation", "categories_citation", "stage_mapping_citation", "surface_citation"):
            cit = framework.get(fld)
            if not cit:
                errors.append(("citation_missing", f"framework.{fld} is missing"))
            else:
                why = resolve_citation(cit)
                if why:
                    errors.append(("citation_unresolved", f"framework.{fld}: {why}"))
        scale = framework.get("scale")
        if not isinstance(scale, dict):
            errors.append(("scale_missing", "framework.scale is missing"))
        else:
            if scale.get("min") != 0 or scale.get("max") != 5:
                errors.append(("scale_range", "framework.scale must be 0-5"))
            for fld in ("citation", "labels_citation"):
                cit = scale.get(fld)
                if not cit:
                    errors.append(("citation_missing", f"framework.scale.{fld} is missing"))
                else:
                    why = resolve_citation(cit)
                    if why:
                        errors.append(("citation_unresolved", f"framework.scale.{fld}: {why}"))

    rubric = data.get("rubric")
    if not isinstance(rubric, dict):
        errors.append(("rubric_missing", "assessment lacks the rubric block"))
    else:
        cit = rubric.get("citation")
        if not cit:
            errors.append(("citation_missing", "rubric.citation is missing"))
        else:
            why = resolve_citation(cit)
            if why:
                errors.append(("citation_unresolved", f"rubric.citation: {why}"))
        if not isinstance(rubric.get("levels"), dict) or not rubric["levels"]:
            errors.append(("rubric_missing", "rubric.levels is empty"))

    errors.extend(check_claims(data))

    rows = data.get("rows")
    if not isinstance(rows, list) or not rows:
        errors.append(("rows_missing", "assessment.rows is missing or empty"))
        rows = []

    org_jobs = {}
    org_data, org_err = load_json(ORG)
    if org_err:
        errors.append(("seed_unreadable", org_err))
    elif isinstance(org_data, dict):
        for job in org_data.get("jobs", []):
            if isinstance(job, dict) and "key" in job:
                org_jobs[job["key"]] = job

    ra_keys = set()
    ra_data, ra_err = load_json(RA)
    if ra_err:
        errors.append(("seed_unreadable", ra_err))
    elif isinstance(ra_data, dict):
        for agent in ra_data.get("agents", []):
            if isinstance(agent, dict) and "key" in agent:
                ra_keys.add(agent["key"])

    rd_data, rd_err = load_json(RD)
    if rd_err:
        errors.append(("seed_unreadable", rd_err))
    elif not isinstance(rd_data, dict):
        rd_data = {}
    rd_roles = rd_data.get("roles", {}) if isinstance(rd_data, dict) else {}
    rd_bound = rd_data.get("bound_roles", {}) if isinstance(rd_data, dict) else {}

    hs_text = read_text(HS_DOC)

    seen_keys = set()
    bound_seen = set()
    harness_seen = set()
    for index, row in enumerate(rows):
        if not isinstance(row, dict):
            errors.append(("row_invalid", f"rows[{index}] is not an object"))
            continue
        key = row.get("key")
        kind = row.get("kind")
        where = f"rows[{index}]({key})"
        if not key or not isinstance(key, str):
            errors.append(("row_invalid", f"{where}: missing key"))
            continue
        if key in seen_keys:
            errors.append(("duplicate_row", f"{where}: duplicate row key"))
        seen_keys.add(key)
        if kind == "bound_role":
            bound_seen.add(key)
        elif kind == "harness_skill":
            harness_seen.add(key)
        else:
            errors.append(("row_kind", f"{where}: kind is {kind!r}"))
        for fld in ("title", "skill", "disposition", "disposition_citation", "role_citation", "charter_citation", "skill_citation", "live_state"):
            if fld not in row:
                errors.append(("citation_missing" if fld.endswith("_citation") else "row_field_missing", f"{where}: missing {fld}"))
        for fld in ("disposition_citation", "role_citation", "charter_citation", "skill_citation"):
            cit = row.get(fld)
            if not cit:
                continue
            why = resolve_citation(cit)
            if why:
                errors.append(("citation_unresolved", f"{where}.{fld}: {why}"))

        skill_path = ROOT / ".claude/skills" / str(row.get("skill", "")) / "SKILL.md"
        if not skill_path.is_file():
            errors.append(("skill_missing", f"{where}: skill file .claude/skills/{row.get('skill', '')}/SKILL.md is missing"))

        if kind == "bound_role":
            if key not in EXPECTED_ROLES:
                errors.append(("unexpected_role", f"{where}: unexpected bound role"))
            if row.get("job_key") != key:
                errors.append(("role_job_key", f"{where}: job_key {row.get('job_key')!r} != role key"))
            if row.get("skill") != key.replace("_", "-"):
                errors.append(("role_skill", f"{where}: skill {row.get('skill')!r} does not match role key"))
            disposition = rd_roles.get(key, {}).get("disposition") if isinstance(rd_roles.get(key), dict) else None
            if disposition != "bound":
                errors.append(("role_disposition", f"{where}: not disposed bound in seed/role-dispositions.json"))
            if key not in rd_bound:
                errors.append(("role_disposition", f"{where}: absent from bound_roles"))
            job = org_jobs.get(key)
            if not job or job.get("status") != "active":
                errors.append(("role_seed", f"{where}: not an active job in seed/organisation.json"))
            if key not in ra_keys:
                errors.append(("role_agent", f"{where}: absent from seed/role-agents.json agents"))

        if kind == "harness_skill":
            if key not in EXPECTED_HARNESS:
                errors.append(("unexpected_harness_skill", f"{where}: unexpected harness skill"))
            if row.get("job_key") not in (None, ""):
                errors.append(("harness_job_key", f"{where}: harness skill must not carry a job_key"))
            if row.get("harness_only") is not True:
                errors.append(("harness_only", f"{where}: harness_only must be true"))
            if row.get("skill") != key:
                errors.append(("harness_skill", f"{where}: skill {row.get('skill')!r} != key"))
            if f"| `{key}` | harness-only |" not in hs_text:
                errors.append(("harness_row_missing", f"{where}: no harness-only row in harness-role-skills.md"))

        cats = row.get("categories")
        if not isinstance(cats, dict):
            errors.append(("categories_missing", f"{where}: categories is missing"))
            continue
        cat_keys = set(cats.keys())
        if set(categories) - cat_keys:
            for missing in sorted(set(categories) - cat_keys):
                errors.append(("missing_category", f"{where}: missing category {missing}"))
        if cat_keys - set(categories):
            for extra in sorted(cat_keys - set(categories)):
                errors.append(("unknown_category", f"{where}: unknown category {extra}"))
        for cat in categories:
            cell = cats.get(cat)
            if not isinstance(cell, dict):
                errors.append(("missing_category", f"{where}.{cat}: cell is not an object"))
                continue
            mark = cell.get("mark")
            if mark not in ALLOWED_MARKS:
                if isinstance(mark, str) and ("verified" in mark.lower() or "live" in mark.lower()):
                    errors.append(("live_verified_claim", f"{where}.{cat}: mark {mark!r} is a live claim"))
                else:
                    errors.append(("mark_invalid", f"{where}.{cat}: mark {mark!r} is invalid"))
            cit = cell.get("citation")
            if "citation" not in cell or not cit:
                errors.append(("citation_missing", f"{where}.{cat}: citation is missing"))
            else:
                why = resolve_citation(cit)
                if why:
                    errors.append(("citation_unresolved", f"{where}.{cat}: {why}"))
            if mark == "proposed":
                level = cell.get("level")
                if not isinstance(level, int) or isinstance(level, bool) or not 0 <= level <= 5:
                    errors.append(("level_invalid", f"{where}.{cat}: level {level!r} is not 0-5"))
                if not str(cell.get("basis", "")).strip():
                    errors.append(("basis_missing", f"{where}.{cat}: proposed cell has no basis"))
            elif mark in ("GAP", "unmeasured"):
                if cell.get("level") is not None:
                    errors.append(("gap_level", f"{where}.{cat}: GAP/unmeasured cell carries a level"))
                if not str(cell.get("reason", "")).strip():
                    errors.append(("gap_reason", f"{where}.{cat}: GAP/unmeasured cell has no reason"))

    for role in EXPECTED_ROLES:
        if role not in bound_seen:
            errors.append(("missing_role", f"missing bound architecture role {role}"))
    for skill in EXPECTED_HARNESS:
        if skill not in harness_seen:
            errors.append(("missing_harness_skill", f"missing harness skill {skill}"))

    if check_readme_text:
        check_readme(readme_text, errors)

    return errors


def report(errors):
    codes = sorted({code for code, _ in errors})
    for code, message in errors:
        print(f"FAIL: {TAG} [{code}] {message}", file=sys.stderr)
    return codes


if TAG == "SKLAS.1":
    errors = []
    if not HARNESS.is_file():
        errors.append(("harness_missing", "scripts/ci/tests/arch_skills_assessment.sh is missing"))
    if not PACK.is_dir():
        errors.append(("pack_missing", "docs/evidence/architecture-buildout/skills-assessment-2026-12-22 is missing"))
    readme_text = read_text(README)
    data, err = load_json(ASSESSMENT)
    if err:
        print(f"FAIL: SKLAS.1 [pack_invalid] {err}", file=sys.stderr)
        sys.exit(1)
    categories = domain_categories()
    if len(categories) != 7:
        errors.append(("domain_categories", f"domain SKILL_CATEGORIES has {len(categories)} keys, expected 7"))
    errors.extend(check_shape(data, categories, readme_text, True))
    if errors:
        report(errors)
        sys.exit(1)
    rows = data["rows"]
    print(
        f"ok: SKLAS.1 arch skills assessment scenario passed "
        f"({sum(1 for r in rows if r['kind'] == 'bound_role')} bound roles, "
        f"{sum(1 for r in rows if r['kind'] == 'harness_skill')} harness skills, "
        f"{len(rows) * len(categories)} cells, citations resolve, no live/approval claim)"
    )
    sys.exit(0)

# SKLAS.2 — honesty rules and fail-closed negative fixtures.
readme_text = read_text(README)
data, err = load_json(ASSESSMENT)
if err:
    print(f"FAIL: SKLAS.2 [pack_invalid] {err}", file=sys.stderr)
    sys.exit(1)
categories = domain_categories()
base_errors = check_shape(data, categories, readme_text, True)
if base_errors:
    report(base_errors)
    sys.exit(1)

honesty_errors = []
rows = data["rows"]
cells = [(r["key"], cat, cell) for r in rows for cat, cell in r["categories"].items()]
gaps = [(k, c, cell) for k, c, cell in cells if cell["mark"] in ("GAP", "unmeasured")]
proposed = [(k, c, cell) for k, c, cell in cells if cell["mark"] == "proposed"]
if not gaps:
    honesty_errors.append(("no_gap_cells", "the pack has no explicit GAP/unmeasured cell"))
if not proposed:
    honesty_errors.append(("no_proposed_cells", "the pack has no proposed level cell"))
for key, cat, cell in gaps:
    if cell.get("level") is not None:
        honesty_errors.append(("gap_level", f"{key}.{cat}: GAP cell has a guessed level"))
    if not str(cell.get("reason", "")).strip():
        honesty_errors.append(("gap_reason", f"{key}.{cat}: GAP cell has no explicit reason"))
    if not cell.get("citation"):
        honesty_errors.append(("citation_missing", f"{key}.{cat}: GAP cell has no citation"))
for key, cat, cell in proposed:
    if not str(cell.get("basis", "")).strip() or not cell.get("citation"):
        honesty_errors.append(("proposed_ungrounded", f"{key}.{cat}: proposed cell lacks basis/citation"))

low_readme = readme_text.lower()
for needle in ("live-pending", "not a live assessment", "board/owner-pending", "gap"):
    if needle not in low_readme:
        honesty_errors.append(("honesty_wording", f"README lacks {needle!r}"))
if data.get("status") != "live-pending":
    honesty_errors.append(("live_pending_status", "assessment status is not live-pending"))
if data.get("adoption", {}).get("status") != "pending":
    honesty_errors.append(("adoption_status", "adoption.status is not pending"))
if data.get("adoption", {}).get("board_or_owner_adoption") != "pending":
    honesty_errors.append(("adoption_status", "adoption.board_or_owner_adoption is not pending"))
if data.get("adoption", {}).get("live_assessment_row_written") is not False:
    honesty_errors.append(("live_claim", "adoption.live_assessment_row_written is not false"))
claim_errors = check_claims(data)
honesty_errors.extend(claim_errors)
for key, cat, cell in cells:
    if str(cell.get("mark", "")).lower() in ("verified", "live-verified", "live_verified"):
        honesty_errors.append(("live_verified_claim", f"{key}.{cat}: cell mark claims verification"))

if honesty_errors:
    report(honesty_errors)
    sys.exit(1)

# Fail-closed negative fixtures: tamper deep copies in memory only.
fixtures = []

# 1. Dropped citation: remove the citation from a proposed cell.
f = copy.deepcopy(data)
for row in f["rows"]:
    removed = False
    for cat, cell in row["categories"].items():
        if cell.get("mark") == "proposed" and "citation" in cell:
            del cell["citation"]
            removed = True
            break
    if removed:
        break
fixtures.append(("dropped_citation", "citation_missing", f))

# 2a. Live-verified upgrade at the assessment status.
f = copy.deepcopy(data)
f["status"] = "live-verified"
fixtures.append(("live_verified_status", "live_verified_claim", f))

# 2b. Live-verified upgrade on a cell mark.
f = copy.deepcopy(data)
f["rows"][0]["categories"]["general"]["mark"] = "live-verified"
fixtures.append(("live_verified_cell", "live_verified_claim", f))

# 3. Invented approval row.
f = copy.deepcopy(data)
f["approval"] = {
    "decision": "approved",
    "approved_by": "Architecture Board",
    "decided_at": "2026-12-22",
}
fixtures.append(("invented_approval_row", "approval_row_invented", f))

# 4a. Missing bound role.
f = copy.deepcopy(data)
f["rows"] = [r for r in f["rows"] if not (r.get("kind") == "bound_role" and r.get("key") == "enterprise_architect")]
fixtures.append(("missing_role", "missing_role", f))

# 4b. Missing category on a row.
f = copy.deepcopy(data)
del f["rows"][0]["categories"]["legal"]
fixtures.append(("missing_category", "missing_category", f))

fixture_errors = []
for name, expected_code, tampered in fixtures:
    found = check_shape(tampered, categories, None, False)
    codes = {code for code, _ in found}
    if not found:
        fixture_errors.append(
            ("fixture_accepted", f"negative fixture {name} was accepted, expected refusal {expected_code}")
        )
    elif expected_code not in codes:
        fixture_errors.append(
            (
                "fixture_wrong_reason",
                f"negative fixture {name} was refused for {sorted(codes)}, expected {expected_code}",
            )
        )

if fixture_errors:
    report(fixture_errors)
    sys.exit(1)

print(
    f"ok: SKLAS.2 arch skills assessment scenario passed "
    f"({len(gaps)} GAP cells level null with reason, {len(proposed)} proposed cells grounded, "
    f"{len(fixtures)} negative fixtures refused for the intended reason)"
)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  SKLAS.1) run_check SKLAS.1 ;;
  SKLAS.2) run_check SKLAS.2 ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_skills_assessment.sh SKLAS.1|SKLAS.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_skills_assessment: FAIL" >&2
  exit 1
fi
