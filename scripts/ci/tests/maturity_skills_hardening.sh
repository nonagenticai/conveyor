#!/usr/bin/env bash
# conveyor#3154 — WP-2: harden the maturity and skills assessment surface (MSH.1, MSH.2).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/maturity_skills_hardening.sh MSH.1
#   bash scripts/ci/tests/maturity_skills_hardening.sh MSH.2
# Reads committed files only: no network, no clock, no database, no cargo compile.
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=MSH.1 the duplicate maturity group removal path exists (destructive action with an
#                 approval_target, store duplicate-check/delete/typed refusal), the new action
#                 is mirrored (registry invariants), T9 declares it, a behavioural test drives
#                 architecture.maturity_plan (201, node_ids, wbs_node milestone rows with
#                 meta.assessment_id, unknown assessment refused with no node) and duplicate
#                 removal (twin groups -> one retained baseline, non-duplicate refused), and a
#                 prepared dated target plan template is pending with no live claim; the live
#                 Then (a dated target plan recorded in the tenant) is printed live-pending and
#                 is not claimed satisfied.
# @verify=MSH.2 migration 0287 adds the composite job_catalogue FK NOT VALID and the owner_role
#                 columns (default + non-blank CHECK), the ledger and data-entities catalogue are
#                 updated, architecture.skills_assess validates job_key/role against the tenant
#                 job_catalogue with typed 422 refusals and keeps legacy rows readable, the
#                 fixtures/tests seed and cover the link, and the runtime owner `architect` is
#                 named in the docs and seeded grants (including architecture.assessments_remove).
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
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
errors = []


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except OSError as error:
        errors.append(f"unreadable {path}: {error}")
        return ""


def block(text, marker):
    """The brace-balanced block starting at marker's first `{`."""
    i = text.find(marker)
    if i < 0:
        return ""
    j = text.find("{", i)
    if j < 0:
        return ""
    depth = 0
    k = j
    while k < len(text):
        c = text[k]
        if c == '"':
            k += 1
            while k < len(text):
                if text[k] == "\\":
                    k += 2
                    continue
                if text[k] == '"':
                    break
                k += 1
        elif c == "/" and k + 1 < len(text) and text[k + 1] == "/":
            while k < len(text) and text[k] != "\n":
                k += 1
            continue
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return text[j : k + 1]
        k += 1
    return text[j:]


def run(args):
    proc = subprocess.run(args, cwd=str(ROOT), capture_output=True, text=True)
    return proc.returncode, (proc.stdout or "") + (proc.stderr or "")


STORE = read("crates/store/src/architecture.rs")
ACTIONS = read("crates/actions/src/architecture.rs")
TESTS = read("crates/api/tests/architecture_capability.rs")
SUPPORT = read("crates/api/tests/architecture_support/mod.rs")
DESTRUCTIVE = read("crates/actions/tests/destructive_gate.rs")
PARITY = read("crates/actions/tests/parity_http_mcp.rs")
REGISTRY = read("crates/actions/tests/registry.rs")
API_LIB = read("crates/api/src/lib.rs")
ACTIONS_JSON_TEXT = read("docs/design/data/actions.json")
T9 = read("docs/plans/T9-architecture-capability.md")
MATURITY_DOC = read("docs/plans/architecture/preliminary/architecture-maturity-model.md")
SKILLS_DOC = read("docs/plans/architecture/preliminary/architecture-skills-framework.md")
READY = read("docs/evidence/architecture-preliminary/maturity-target-plan-prepared.md")
MIGRATE = read("crates/store/src/migrate.rs")
MIGRATION = read("migrations/0287_skill_assessment_links.sql")
DATA_ENTITIES_TEXT = read("docs/design/architecture/data-entities.json")

if tag == "MSH.1":
    marker_at = ACTIONS.find('name = "architecture.assessments_remove"')
    action = ""
    if marker_at >= 0:
        start = ACTIONS.rfind("#[crate::action(", 0, marker_at)
        end = ACTIONS.find(")]", marker_at)
        if start >= 0 and end >= 0:
            action = ACTIONS[start : end + 2]
    if not action:
        errors.append("crates/actions/src/architecture.rs has no architecture.assessments_remove")
    for needle in (
        'effect = "destructive"',
        'approval_target = "target_assessments_remove"',
    ):
        if needle not in action:
            errors.append(f"architecture.assessments_remove lacks {needle}")
    handler = block(ACTIONS, "async fn architecture_assessments_remove(")
    if "remove_duplicate_assessment_tx" not in handler:
        errors.append("architecture.assessments_remove does not call remove_duplicate_assessment_tx")
    target = block(ACTIONS, "fn target_assessments_remove(")
    if "assessment_id" not in target or "maturity_assessment/" not in target:
        errors.append("target_assessments_remove does not compute a deterministic object target")

    remove = block(STORE, "pub async fn remove_duplicate_assessment_tx(")
    if not remove:
        errors.append("crates/store/src/architecture.rs has no remove_duplicate_assessment_tx")
    for needle in (
        "vocab::MATURITY_DIMENSIONS.len()",
        "AssessmentNotDuplicate",
        "stage = $3",
        "DELETE FROM architecture_maturity",
    ):
        if needle not in remove:
            errors.append(f"remove_duplicate_assessment_tx lacks {needle!r}")
    if remove.find("DELETE FROM architecture_maturity") < remove.find("AssessmentNotDuplicate"):
        errors.append("remove_duplicate_assessment_tx deletes before proving the duplicate")
    if "ArchitectureRule::AssessmentNotDuplicate" not in STORE:
        errors.append("store lacks the typed AssessmentNotDuplicate refusal")

    if (
        "architecture.assessments_remove"
        not in block(DESTRUCTIVE, "fn declaring_targets()")
    ):
        errors.append("destructive_gate.rs declaring_targets has no architecture.assessments_remove")
    if "architecture.assessments_remove" not in T9.split("adds_actions:", 1)[-1].split("\n", 1)[0]:
        errors.append("T9-architecture-capability.md adds_actions omits architecture.assessments_remove")

    if ACTIONS_JSON_TEXT:
        try:
            names = json.loads(ACTIONS_JSON_TEXT).get("actions", [])
        except json.JSONDecodeError as error:
            errors.append(f"actions.json is invalid JSON: {error}")
            names = []
        if "architecture.assessments_remove" not in names:
            errors.append("docs/design/data/actions.json omits architecture.assessments_remove")
        if names and not re.search(rf"assert_eq!\(\s*registry\.len\(\)\s*,\s*{len(names)}\b", API_LIB):
            errors.append(
                f"crates/api/src/lib.rs does not pin registry.len() to the {len(names)} actions in docs/design/data/actions.json"
            )
    if '"architecture.assessments_remove"' not in REGISTRY:
        errors.append("crates/actions/tests/registry.rs EXPECTED omits architecture.assessments_remove")
    code, out = run([sys.executable, "-I", "scripts/check-registry-invariants.py", "--root", ".", "--check"])
    if code != 0:
        errors.append(f"check-registry-invariants.py --check exited {code}: {out.strip()[:200]}")

    # Behavioural tests: maturity_plan and duplicate removal assertions.
    plan_test = block(TESTS, "async fn a_maturity_assessment_needs_every_dimension(")
    for needle in (
        "architecture.maturity_plan",
        "node_ids",
        "wbs_node",
        "milestone",
        "assessment_id",
        "404",
    ):
        if needle not in plan_test:
            errors.append(f"the behavioural maturity_plan test lacks {needle!r}")
    dup_test = block(TESTS, "async fn a_duplicate_maturity_group_is_removed_against_its_identical_twin(")
    for needle in (
        "architecture.assessments_remove",
        "invoke_gated",
        "architecture_assessment_not_duplicate",
        "architecture.maturity_list",
        "retained",
    ):
        if needle not in dup_test:
            errors.append(f"the duplicate-removal behavioural test lacks {needle!r}")

    # Prepared dated target plan: pending, exact input, dated milestones, baseline receipt,
    # no invented target scores and no live claim.
    if not READY:
        errors.append("the prepared dated target plan is missing")
    else:
        if not READY.startswith("---\n") or "status: pending" not in READY.split("---", 2)[1]:
            errors.append("maturity-target-plan-prepared.md frontmatter status is not pending")
        for needle in ("project_id", "assessment_id", "milestones", "architecture.maturity_plan"):
            if needle not in READY:
                errors.append(f"the prepared target plan lacks {needle!r}")
        if "architecture-reads-20261210T194140Z.json" not in READY:
            errors.append("the prepared target plan does not cite the recorded baseline receipt")
        if not re.search(r"\b20\d{2}-\d{2}-\d{2}\b", READY):
            errors.append("the prepared target plan has no dated milestone")
        if "2026-11-19" not in READY or "2026-12-19" not in READY or "2027-01-15" not in READY:
            errors.append("the prepared target plan's dates are not the adopted model/baseline dates")
        low = READY.lower()
        for phrase in (
            "pending",
            "live-pending",
            "not recorded live",
            "board decision is pending",
            "template",
        ):
            if phrase not in low:
                errors.append(f"the prepared target plan lacks the pending/no-live phrase {phrase!r}")
        if not re.search(r"no target score is\s+adopted", low):
            errors.append("the prepared target plan does not state no target score is adopted")
        if "01a29281-ea0a-765f-8ef6-2b5f0d015b7e" not in READY or "ARCH-PRELIM" not in READY:
            errors.append("the prepared target plan does not resolve the project id to ARCH-PRELIM")
        if "<project-id>" in READY:
            errors.append("the prepared target plan still carries the unresolved <project-id> placeholder")
        if "PROJECT_ID_TO_RESOLVE_AT_LIVE_CALL" in READY:
            errors.append("the prepared target plan still carries the old project_id placeholder")
        if "prepared input" not in low:
            errors.append("the prepared target plan does not state the input is prepared, not live")
        if "01a1f2c2-3e8c-730f-906d-cd2baf65722a" not in READY:
            errors.append("the prepared target plan does not name the retained baseline assessment id")
        if "architecture_process 2 → 3" in READY:
            errors.append("the prepared target plan still carries the deck's Stage 1 architecture_process 2 → 3 target below the recorded baseline 3")
        if "architecture_process 3 → 4" not in READY or "operating_unit_participation 1 → 2" not in READY:
            errors.append("the prepared target plan milestones are not expressed above the recorded baseline")
        if "status: proven" in low or "claim: pass" in low:
            errors.append("the prepared target plan claims a live proof")

    for needle in (
        "architecture.assessments_remove",
        "remove_duplicate_assessment_tx",
        "a_duplicate_maturity_group_is_removed_against_its_identical_twin",
        "maturity-target-plan-prepared.md",
        "owner_role",
    ):
        if needle not in MATURITY_DOC:
            errors.append(f"architecture-maturity-model.md lacks {needle!r}")
    if "not present in the code" in MATURITY_DOC:
        errors.append("architecture-maturity-model.md still says the removal action is absent")

elif tag == "MSH.2":
    if not MIGRATION:
        errors.append("migrations/0287_skill_assessment_links.sql is missing")
    else:
        flat = " ".join(MIGRATION.split())
        for needle in (
            "ALTER TABLE architecture_skill_assessment",
            "ADD CONSTRAINT architecture_skill_assessment_job_fk",
            "FOREIGN KEY (tenant_id, job_key)",
            "REFERENCES job_catalogue (tenant_id, job_key) NOT VALID",
            "ADD COLUMN owner_role text NOT NULL DEFAULT 'architect'",
            "CHECK (btrim(owner_role) <> '')",
        ):
            if needle not in flat:
                errors.append(f"migration 0287 lacks {needle!r}")
        if flat.count("ADD COLUMN owner_role text NOT NULL DEFAULT 'architect'") < 2:
            errors.append("migration 0287 must add owner_role to both assessment tables")
        for forbidden in ("DROP TABLE", "DROP COLUMN", "RENAME COLUMN", "ALTER COLUMN"):
            if forbidden in MIGRATION:
                errors.append(f"migration 0287 is not additive: it contains {forbidden!r}")

    if '(287, "skill assessment links".to_owned())' not in MIGRATE:
        errors.append("crates/store/src/migrate.rs lacks the (285, \"skill assessment links\") ledger row")
    code, out = run([sys.executable, "scripts/check-migration-ledger.py", "--check"])
    if code != 0:
        errors.append(f"check-migration-ledger.py --check exited {code}: {out.strip()[:200]}")

    if DATA_ENTITIES_TEXT:
        try:
            catalogue = json.loads(DATA_ENTITIES_TEXT)
        except json.JSONDecodeError as error:
            errors.append(f"data-entities.json is invalid JSON: {error}")
            catalogue = {}
        entities = {entry.get("table"): entry for entry in catalogue.get("entities", [])}
        terms = {entry.get("term") for entry in catalogue.get("glossary", [])}
        if "owner_role" not in terms:
            errors.append("data-entities glossary lacks the owner_role term")
        for table in ("architecture_maturity", "architecture_skill_assessment"):
            entry = entities.get(table) or {}
            columns = {column.get("name"): column for column in entry.get("columns", [])}
            owner_role = columns.get("owner_role")
            if not owner_role:
                errors.append(f"data-entities {table} lacks the owner_role column")
            else:
                for field in ("definition", "glossary_term", "owner", "classification", "retention_class"):
                    if not str(owner_role.get(field) or "").strip():
                        errors.append(f"data-entities {table}.owner_role lacks {field}")
                if owner_role.get("glossary_term") != "owner_role":
                    errors.append(f"data-entities {table}.owner_role names the wrong glossary term")
            if table == "architecture_skill_assessment":
                job_key = columns.get("job_key") or {}
                if not any(
                    "references job_catalogue(tenant_id, industry_id, job_key)" in constraint
                    or "references job_catalogue(tenant_id, job_key)" in constraint
                    for constraint in job_key.get("constraints", [])
                ):
                    errors.append("data-entities architecture_skill_assessment.job_key lacks the FK")
                relations = {(r.get("to"), r.get("kind")) for r in entry.get("relationships", [])}
                if ("job_catalogue", "foreign_key") not in relations:
                    errors.append("data-entities architecture_skill_assessment lacks the job_catalogue relationship")
        code, out = run([sys.executable, "scripts/check-data-architecture.py", "--check"])
        if code != 0:
            errors.append(f"check-data-architecture.py --check exited {code}: {out.strip()[:300]}")

    if 'pub const ASSESSMENT_OWNER_ROLE: &str = "architect"' not in STORE:
        errors.append("store lacks ASSESSMENT_OWNER_ROLE = \"architect\"")
    assess_skills = block(STORE, "pub async fn assess_skills_tx(")
    for needle in (
        "SkillJobKeyRequired",
        "SELECT job_key, title FROM job_catalogue",
        "SkillJobKeyUnknown",
        "eq_ignore_ascii_case(catalogue_key.as_str())",
        "eq_ignore_ascii_case(title.as_str())",
        "SkillRoleMismatch",
        "ASSESSMENT_OWNER_ROLE",
        "owner_role",
    ):
        if needle not in assess_skills:
            errors.append(f"assess_skills_tx lacks {needle!r}")
    for needle in (
        'invalid("job_key", "job_key_required"',
        'invalid("job_key", "job_key_not_found"',
        'invalid("role", "role_job_mismatch"',
    ):
        if needle not in ACTIONS:
            errors.append(f"arch_error lacks the typed 422 refusal {needle!r}")

    for needle in (
        "pub async fn seed_job",
        'seed_job(&pg, seeded.tenant_id, "architect", "Architect")',
    ):
        if needle not in SUPPORT:
            errors.append(f"architecture_support/mod.rs lacks {needle!r}")
    for needle in (
        'job_key, industry_id, family, title, status, definition)',
        "'architect', $2, 'architecture', 'Architect'",
        '"role": "Architect"',
        '"job_key": "architect"',
        "seed_arch_duplicate_maturity",
    ):
        if needle not in PARITY:
            errors.append(f"parity_http_mcp.rs lacks the fixture/sample update {needle!r}")
    for needle in (
        "async fn a_skills_assessment_links_its_role_and_job_key_to_the_catalogue(",
        "job_key_not_found",
        "job_key_required",
        "role_job_mismatch",
        "legacy free-text role",
    ):
        if needle not in TESTS:
            errors.append(f"architecture_capability.rs lacks the link test assertion {needle!r}")
    if 'assert_eq!(out["owner_role"], "architect"' not in TESTS:
        errors.append("architecture_capability.rs does not assert owner_role defaults to architect")

    for doc, name in ((MATURITY_DOC, "architecture-maturity-model.md"), (SKILLS_DOC, "architecture-skills-framework.md")):
        if "architect" not in doc:
            errors.append(f"{name} does not name the runtime owner architect")
        low = doc.lower()
        if "runtime owner" not in low and "owner_role" not in low:
            errors.append(f"{name} does not name a runtime owner")
        if "never a person or an approval" not in low and "never a person" not in low:
            errors.append(f"{name} does not state the owner is never a person or an approval")
    for needle in ("migrations/0287_skill_assessment_links.sql", "owner_role", "a_skills_assessment_links_its_role_and_job_key_to_the_catalogue"):
        if needle not in SKILLS_DOC:
            errors.append(f"architecture-skills-framework.md lacks {needle!r}")

    try:
        org = json.loads(read("seed/organisation.json") or "{}")
    except json.JSONDecodeError as error:
        errors.append(f"seed/organisation.json is invalid JSON: {error}")
        org = {}
    jobs = {job.get("key"): job for job in org.get("jobs", [])}
    architect = (jobs.get("architect") or {}).get("definition") or {}
    grants = {
        grant.get("op"): grant.get("max_side_effect")
        for grant in architect.get("grants") or []
        if isinstance(grant, dict)
    }
    if "architect" not in jobs:
        errors.append("seed/organisation.json has no seeded architect job")
    for action in (
        "architecture.maturity_assess",
        "architecture.maturity_plan",
        "architecture.maturity_list",
        "architecture.skills_assess",
        "architecture.skills_list",
        "architecture.assessments_remove",
    ):
        if action not in grants:
            errors.append(f"seed/organisation.json architect grants lack {action}")
    if grants.get("architecture.assessments_remove") != "destructive":
        errors.append(
            "seed/organisation.json architect grant architecture.assessments_remove ceiling is "
            f"{grants.get('architecture.assessments_remove')!r}, expected 'destructive'"
        )
    try:
        role_agents = json.loads(read("seed/role-agents.json") or "{}")
    except json.JSONDecodeError as error:
        errors.append(f"seed/role-agents.json is invalid JSON: {error}")
        role_agents = {}
    architect_agent = next(
        (agent for agent in role_agents.get("agents", []) if agent.get("key") == "architect"),
        None,
    )
    if architect_agent is None:
        errors.append("seed/role-agents.json has no declared architect agent")
    elif "architecture.assessments_remove" not in (architect_agent.get("allowed_actions") or []):
        errors.append(
            "seed/role-agents.json architect allowed_actions lacks architecture.assessments_remove"
        )
    architect_text = (role_agents.get("role_text") or {}).get("architect") or ""
    if "architecture.assessments_remove" not in architect_text:
        errors.append(
            "seed/role-agents.json architect role_text does not name architecture.assessments_remove"
        )

else:
    print(f"FAIL: unknown scenario {tag}")
    sys.exit(2)

if errors:
    for error in errors:
        print(f"FAIL: {tag} {error}")
    sys.exit(1)

if tag == "MSH.1":
    print(
        "ok: MSH.1 local checks pass (duplicate maturity removal path: destructive + "
        "approval_target, store duplicate check/delete/typed refusal; registry mirrors; T9 plan; "
        "behavioural maturity_plan and duplicate-removal tests; prepared dated target plan "
        "template pending the Board decision and live call)"
    )
    print(
        "live-pending: dated target plan recorded in the tenant requires the Board-gated "
        "maturity.plan call"
    )
else:
    print(
        "ok: MSH.2 migration 0287 adds the job_catalogue FK NOT VALID and owner_role default/check, "
        "ledger and data-entities updated, skills_assess validates job_key/role with typed 422 "
        "refusals and legacy rows readable, fixtures/tests updated, runtime owner architect named "
        "and granted architecture.assessments_remove (destructive, approval-gated)"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  MSH.1 | MSH.2) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/maturity_skills_hardening.sh MSH.1|MSH.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "maturity_skills_hardening: FAIL" >&2
  exit 1
fi
