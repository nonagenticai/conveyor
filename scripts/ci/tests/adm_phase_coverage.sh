#!/usr/bin/env bash
# conveyor#3157 — close the ADM phase coverage gaps: Phase D technology baseline/target and
# technology standards catalogue; Phase E COA reconciliation and gap analysis / candidate
# solutions content; Phase F implementation and migration plan content; Phase G compliance
# review / implementation governance content; Phase H change triggers, change unit and Request
# for Architecture Work; Phase A Statement of Architecture Work, stakeholder map and Requirements
# Catalog content.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/adm_phase_coverage.sh ADMC.1
#   bash scripts/ci/tests/adm_phase_coverage.sh ADMC.2
#   bash scripts/ci/tests/adm_phase_coverage.sh ADMC.3
#   bash scripts/ci/tests/adm_phase_coverage.sh ADMC.4
#   bash scripts/ci/tests/adm_phase_coverage.sh ADMC.5
# Reads committed package and repository files only: no network, no clock, no database,
# no cargo compile.
#
# @verify=ADMC.1 Phase D carries a technology baseline, a technology target and a populated
#                 technology_standards catalogue artefact (seeded type, source-grounded, validating)
# @verify=ADMC.2 Phase E reconciles every prior COA-N1..N6 to a canonical COA-01..COA-07 or an
#                 explicit GAP, and carries populated gap_analysis and candidate_solutions
# @verify=ADMC.3 Phase H has change triggers, a change unit/artefacts and a prepared
#                 request_for_architecture; Phase A has a prepared Statement of Architecture Work
#                 (live-pending approval, not falsely claimed), populated stakeholder_map entries
#                 (source-stated or explicit GAP) and requirements_catalog entries
# @verify=ADMC.4 Phase F carries a prepared implementation_migration_plan catalogue (seeded type
#                 catalog/f/hld) with evolution phases 0-4, waves 1-4, measured migration files
#                 and plateau roadmap entries, and a measured migration ledger; Phase G carries
#                 a prepared compliance_review catalogue (seeded type catalog/g/hld) with the six
#                 compliance levels, review/waiver/PDCA calendar, Phase-G gate refusals, adopted
#                 governance baseline, prepared #3185 live acts and contract chain; both record
#                 closed vs live-pending gaps and claim no approval or live review
# @verify=ADMC.5 Preliminary carries the live-adopted conveyor-software-delivery v3 adm_profile
#                 content grounded in the read-only profile_get receipt and migration 0054, a
#                 34-term source-quoted terminology register and an architecture capability
#                 project plan (5 ARCH projects, 11 milestones, 28 work packages, roles and
#                 capabilities) from PROGRAMME.md; Phase C carries prepared conceptual_data,
#                 logical_data and data_dissemination diagram artefacts under the seeded c/hld
#                 types with the measured committed-HEAD state; both record closed vs
#                 live-pending gaps and claim no live row, profile row or approval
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
import subprocess
import sys
import tempfile
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
PKG_REL = "docs/conveyor-strategy-architecture-2026-12-19"
DOC_REL = f"{PKG_REL}/05-model/ADM-PHASES.md"
JSON_REL = f"{PKG_REL}/05-model/ADM-PHASE-ARTEFACTS.json"
CHECKER = f"{PKG_REL}/05-model/check_adm_phases.py"
PACKAGE_CHECK = f"{PKG_REL}/check_package.py"
MODEL_CHECK = f"{PKG_REL}/05-model/check_model.py"
MODEL_REL = f"{PKG_REL}/05-model/conveyor-target.archimate.json"
VISION_REL = f"{PKG_REL}/ARCHITECTURE-VISION.md"
TRACE_REL = f"{PKG_REL}/TRACEABILITY.md"
README_REL = f"{PKG_REL}/05-model/README.md"
GLOSSARY_REL = f"{PKG_REL}/GLOSSARY.md"
CHANGELOG_REL = f"{PKG_REL}/CHANGELOG.md"
INDEX_REL = f"{PKG_REL}/INDEX.md"
STORE_REL = "crates/store/src/architecture.rs"
MIGRATION_REL = "migrations/0054_architecture.sql"
PROFILE_REL = "crates/domain/src/profile/archimate.rs"
ANALYSIS_REL = f"{PKG_REL}/01-prior/02-strategy-motivation-analysis.md"
TECH_KINDS = {"node", "system_software", "technology_service", "artifact"}
CANONICAL = [f"COA-{i:02d}" for i in range(1, 8)]
PRIOR = [f"COA-N{i}" for i in range(1, 7)]
ERRORS = []


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{path} is unreadable: {exc}")
        return ""


def run(args):
    completed = subprocess.run(args, cwd=str(ROOT), capture_output=True, text=True)
    return completed.returncode, (completed.stdout or "") + (completed.stderr or "")


def must_contain(text, needle, where):
    if needle not in text and needle not in " ".join(text.split()):
        error(f"{where} does not carry {needle!r}")


def load_json(path):
    try:
        return json.loads(read(path))
    except json.JSONDecodeError as exc:
        error(f"{path} is not valid JSON: {exc}")
        return {}


def negative_fixture(mutate, label):
    """Tamper a temp copy of the payload; the checker must refuse it."""
    data = load_json(JSON_REL)
    probe = copy.deepcopy(data)
    mutate(probe)
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False, encoding="utf-8") as handle:
        json.dump(probe, handle)
        probe_path = handle.name
    try:
        code, out = run([sys.executable, "-I", CHECKER, probe_path])
        if code == 0:
            error(f"checker accepted the negative fixture {label} (expected refusal)")
    finally:
        Path(probe_path).unlink(missing_ok=True)


def positive_fixture(mutate, label):
    """A legitimate mutation of a temp copy; the checker must accept it."""
    data = load_json(JSON_REL)
    probe = copy.deepcopy(data)
    mutate(probe)
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False, encoding="utf-8") as handle:
        json.dump(probe, handle)
        probe_path = handle.name
    try:
        code, out = run([sys.executable, "-I", CHECKER, probe_path])
        if code != 0:
            error(f"checker rejected the positive fixture {label}: {out.strip().splitlines()[:2]}")
    finally:
        Path(probe_path).unlink(missing_ok=True)


def parse_standard():
    text = read(STORE_REL)
    try:
        segment = text.split("let rows: [(&str, &str, &str, &str, &str, bool); 47] = [", 1)[1].split("];", 1)[0]
    except IndexError:
        error(f"{STORE_REL}: seed_standard_tx array not found")
        return {}
    rows = re.findall(
        r'\(\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*(true|false),?\s*\)',
        segment,
    )
    return {key: (kind, phase, plateau, mandatory == "true") for key, _name, kind, phase, plateau, mandatory in rows}


def parse_contract_kinds():
    text = read(MIGRATION_REL)
    match = re.search(r"kind\s+text\s+NOT NULL CHECK \(kind IN \((.*?)\)\)", text, re.S)
    if not match:
        error(f"{MIGRATION_REL}: architecture_contract kind CHECK not found")
        return set()
    return set(re.findall(r"'([a-z_]+)'", match.group(1)))


def parse_profile():
    text = read(PROFILE_REL)
    try:
        el_block = text.split("pub static ELEMENT_KINDS", 1)[1].split("];", 1)[0]
        rel_block = text.split("pub static RELATIONSHIP_KINDS", 1)[1].split("];", 1)[0]
    except IndexError:
        error(f"{PROFILE_REL}: profile arrays not found")
        return {}, {}
    return (
        dict(re.findall(r'kind:\s*"([a-z_]+)",\s*layer:\s*Some\(Layer::([A-Za-z]+)\)', el_block)),
        dict(re.findall(r'kind:\s*"([a-z_]+)",\s*rule:\s*RelationshipRule::([A-Za-z]+)', rel_block)),
    )


def model_coa_edges(model):
    el_kind = {e.get("key"): e.get("kind") for e in model.get("elements", []) if isinstance(e, dict)}
    el_id = {}
    for e in model.get("elements", []):
        if isinstance(e, dict):
            meta = e.get("meta") or {}
            el_id[e.get("key")] = str(meta.get("id") or str(e.get("key", "")).upper())
    caps = {c.lower(): set() for c in CANONICAL}
    goals = {c.lower(): set() for c in CANONICAL}
    for r in model.get("relationships", []):
        if not isinstance(r, dict) or r.get("kind") != "realization":
            continue
        s, t = r.get("source"), r.get("target")
        if el_kind.get(t) == "course_of_action" and el_kind.get(s) == "capability" and str(t) in caps:
            caps[str(t)].add(el_id.get(s, str(s).upper()))
        if el_kind.get(s) == "course_of_action" and el_kind.get(t) == "goal" and str(s) in goals:
            goals[str(s)].add(el_id.get(t, str(t).upper()))
    return caps, goals


def forbid_approval(contract, label):
    if not isinstance(contract, dict):
        error(f"{label} is not an object")
        return
    for field in ("approved_by", "approval_id", "approved_at"):
        if contract.get(field):
            error(f"{label} claims {field} (no approval is claimed)")
    status = str(contract.get("status", "")).lower()
    if not (status.startswith("draft") or status.startswith("prepared")):
        error(f"{label} status must be draft/prepared, got {contract.get('status')!r}")


# Shared checks: the package checker and shared declarations must pass for every scenario.
code, out = run([sys.executable, "-I", CHECKER])
if code != 0:
    error(f"check_adm_phases.py exited {code}: {out.strip().splitlines()[:3]}")
code, out = run([sys.executable, "-I", PACKAGE_CHECK])
if code != 0:
    error(f"check_package.py exited {code}: {out.strip().splitlines()[:3]}")

doc = read(DOC_REL)
payload = load_json(JSON_REL)
model = load_json(MODEL_REL)
analysis = read(ANALYSIS_REL)
vision = read(VISION_REL)
trace = read(TRACE_REL)
readme = read(README_REL)
glossary = read(GLOSSARY_REL)
changelog = read(CHANGELOG_REL)
index = read(INDEX_REL)

for needle in ("ADMC.1", "ADMC.2", "ADMC.3"):
    must_contain(changelog, needle, "CHANGELOG.md")
must_contain(changelog, "Architecture buildout slice #3157", "CHANGELOG.md")
for needle in ("ADM-PHASES.md", "ADM-PHASE-ARTEFACTS.json", "check_adm_phases.py"):
    must_contain(readme, needle, "05-model/README.md")
    must_contain(index, needle, "INDEX.md")
must_contain(trace, "## (k) ADM phase coverage content", "TRACEABILITY.md")
must_contain(trace, "Resolution (#3157, 2026-12-21) — GAP-01, GAP-03, GAP-05", "TRACEABILITY.md")
must_contain(glossary, "ADM phase coverage content", "GLOSSARY.md")
must_contain(glossary, "COA reconciliation", "GLOSSARY.md")
for needle in (
    "Phase A — Architecture Vision",
    "Phase D — Technology Architecture",
    "Phase E — Opportunities & Solutions",
    "Phase H — Architecture Change Management",
    "Authored (#3157)",
):
    must_contain(vision, needle, "ARCHITECTURE-VISION.md §8")
if len(model.get("elements", [])) != 143 or len(model.get("relationships", [])) != 263 or len(model.get("views", [])) != 4:
    error("the DRAFT Motivation/Strategy model is not 143 elements / 263 relationships / 4 views")

if tag == "ADMC.1":
    code, out = run([sys.executable, "-I", MODEL_CHECK])
    if code != 0:
        error(f"check_model.py exited {code}: {out.strip().splitlines()[:3]}")
    standard = parse_standard()
    elem_kinds, rel_kinds = parse_profile()
    if len(standard) != 47:
        error(f"seeded artifact_type standard parsed {len(standard)} rows, expected 47")
    if len(elem_kinds) != 61 or len(rel_kinds) != 11:
        error(f"profile parsed {len(elem_kinds)} kinds / {len(rel_kinds)} relationships, expected 61 / 11")
    for kind in TECH_KINDS:
        if kind not in elem_kinds:
            error(f"profile lacks Technology kind {kind}")
    phase_d = payload.get("phase_d") or {}
    baseline = phase_d.get("technology_baseline") or []
    target = phase_d.get("technology_target") or []
    if len(baseline) < 1:
        error("technology baseline must be populated")
    if len(target) < 1:
        error("technology target must be populated")
    for label, items in (("baseline", baseline), ("target", target)):
        for item in items:
            if not isinstance(item, dict):
                error(f"technology {label} item is not an object")
                continue
            if item.get("kind") not in TECH_KINDS:
                error(f"technology {label} {item.get('id')}: kind {item.get('kind')!r} is not a Technology kind")
            elif item.get("kind") not in elem_kinds:
                error(f"technology {label} {item.get('id')}: kind {item.get('kind')!r} is not in the profile")
            for field in ("id", "name", "description", "source"):
                if not str(item.get(field, "")).strip():
                    error(f"technology {label} item missing {field}")
    art = phase_d.get("artefact") or {}
    if art.get("artifact_type_key") != "technology_standards":
        error("Phase D artefact is not the seeded technology_standards type")
    seed = standard.get("technology_standards")
    if seed != ("catalog", "d", "hld", True):
        error(f"seeded technology_standards is {seed}, expected catalog/d/hld/mandatory")
    # ADM-D-GAP-01 / ADM-D-GAP-02 closed (migration 0246): the six Phase D types are seeded,
    # non-mandatory at d/hld.
    for key, want in (
        ("technology_portfolio", ("catalog", "d", "hld", False)),
        ("application_technology_matrix", ("matrix", "d", "hld", False)),
        ("system_technology_matrix", ("matrix", "d", "hld", False)),
        ("platform_decomposition", ("diagram", "d", "hld", False)),
        ("processing", ("diagram", "d", "hld", False)),
        ("environments_locations", ("diagram", "d", "hld", False)),
    ):
        if standard.get(key) != want:
            error(f"seeded {key} is {standard.get(key)}, expected {want}")
    for field, want in (("artifact_kind", "catalog"), ("phase_code", "d"), ("plateau", "hld")):
        if art.get(field) != want:
            error(f"Phase D artefact {field} is {art.get(field)!r}, expected {want!r}")
    entries = art.get("entries") or []
    if len(entries) < 1:
        error("technology_standards catalogue must be populated")
    for entry in entries:
        value = entry.get("value") if isinstance(entry, dict) and isinstance(entry.get("value"), dict) else {}
        for field in ("category", "standard", "value", "status", "source"):
            if not str(value.get(field, "")).strip():
                error(f"technology_standards {entry.get('axis_a') if isinstance(entry, dict) else '?'} missing {field}")
    blob = json.dumps(phase_d)
    for needle in ("PostgreSQL 19", "MinIO", "conveyor-archimate-3.2-v1", "61 element kinds / 11 relationship kinds", "8930"):
        must_contain(blob, needle, "ADM-PHASE-ARTEFACTS.json phase_d")
    # Version and image grounding: the stated standard must exist in the source file it cites.
    grounding = [
        ("rust-toolchain.toml", "1.100.0"),
        ("Cargo.toml", "0.8.9"),
        ("Cargo.toml", "1.53.3"),
        ("Cargo.toml", "0.9.0"),
        ("Cargo.toml", "3.9.0"),
        ("Cargo.toml", "0.9.0-rc1"),
        ("Cargo.toml", "6.0.0"),
        ("Cargo.toml", "0.13.6"),
        ("compose.yaml", "0.8.7-pg19"),
        ("compose.yaml", "v1.26.1-p0"),
        ("compose.yaml", "8.10.1-alpine"),
        ("compose.yaml", "8930"),
        ("Dockerfile", "0.3.11"),
        ("Dockerfile", "0.2.130"),
        ("Dockerfile", "version_123"),
        ("Dockerfile", "1.100.0"),
        ("crates/walk-world/Cargo.toml", "0.20.1"),
        ("docs/decisions/0001-ui-stack.md", "Leptos"),
        ("docs/decisions/0027-bevy-game-ui.md", "Bevy-only"),
        ("migrations/README.md", "expand/contract"),
        ("docs/SPEC_V2.md", "Technology Standards and Technology Portfolio catalogs"),
        ("docs/SPEC_V2.md", "technology contract"),
        ("docs/conveyor-strategy-architecture-2026-12-19/03-sources/01-deck-togaf-adm-non-agentic.md", "Document the technology used to support architecture work."),
        ("docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md", "technology_standards"),
    ]
    for path, needle in grounding:
        must_contain(read(path), needle, path)
    gap_ids = [g.get("id") for g in phase_d.get("gaps", []) if isinstance(g, dict)]
    if not gap_ids or any(not isinstance(g, str) or not re.fullmatch(r"ADM-D-GAP-\d\d", g) for g in gap_ids):
        error(f"Phase D gaps must be a populated ADM-D-GAP-NN list, got {gap_ids}")
    for needle in (
        "## 1. Phase D — Technology Architecture",
        "Technology baseline (as-is)", "Technology target (to-be)",
        "`technology_standards`",
        "prepared — live-pending",
        "143 elements / 263 relationships / 4 views",
        "not a published",
    ):
        must_contain(doc, needle, "ADM-PHASES.md")
    for gid in gap_ids:
        must_contain(doc, gid, "ADM-PHASES.md")
    for entry in entries:
        if isinstance(entry, dict) and entry.get("axis_a"):
            must_contain(doc, entry["axis_a"], "ADM-PHASES.md")

    # session 19 (2026-12-22): the CONVEYOR-TECHNOLOGY model, the three document-backed Phase D
    # artefacts, and ADM-D-GAP-03 closed.
    tech_model_rel = "docs/architecture/conveyor-technology/models/technology_hld.archimate.json"
    tm = load_json(tech_model_rel)
    if (len(tm.get("elements", [])), len(tm.get("relationships", [])), len(tm.get("views", []))) != (37, 17, 3):
        error(f"CONVEYOR-TECHNOLOGY model is {len(tm.get('elements', []))}/{len(tm.get('relationships', []))}/{len(tm.get('views', []))}, expected 37/17/3")
    if sorted(v.get("artifact_type_key") for v in tm.get("views", []) if isinstance(v, dict)) != [
            "environments_locations", "platform_decomposition", "processing"]:
        error("CONVEYOR-TECHNOLOGY view types are not the three Phase D diagram types")
    code, out = run([sys.executable, "-I", "scripts/model-artefacts.py", "--check", "--project", "CONVEYOR-TECHNOLOGY"])
    if code != 0:
        error(f"model-artefacts.py --check --project CONVEYOR-TECHNOLOGY exited {code}: {out.strip()[:200]}")
    d_more = {a.get("artifact_type_key"): a for a in phase_d.get("artefacts", []) if isinstance(a, dict)}
    if sorted(d_more) != ["application_technology_matrix", "system_technology_matrix", "technology_portfolio"]:
        error(f"Phase D document-backed artefacts are {sorted(d_more)}")
    pf = d_more.get("technology_portfolio") or {}
    if len(pf.get("entries", [])) != 30:
        error(f"technology_portfolio has {len(pf.get('entries', []))} entries, expected 30")
    for tk in ("application_technology_matrix", "system_technology_matrix"):
        art2 = d_more.get(tk) or {}
        if not art2.get("entries"):
            error(f"{tk} has no entries")
    pm = phase_d.get("model") or {}
    if (pm.get("project_key"), pm.get("elements"), pm.get("relationships"), pm.get("views")) != ("CONVEYOR-TECHNOLOGY", 37, 17, 3):
        error(f"phase_d.model is {pm.get('project_key')}/{pm.get('elements')}/{pm.get('relationships')}/{pm.get('views')}, expected CONVEYOR-TECHNOLOGY/37/17/3")
    gap3 = next((g for g in phase_d.get("gaps", []) if isinstance(g, dict) and g.get("id") == "ADM-D-GAP-03"), {})
    if "closed 2026-12-22" not in str(gap3.get("text", "")):
        error("ADM-D-GAP-03 text does not record closed 2026-12-22")
    for needle in ("### 1.4 Technology architecture model", "CONVEYOR-TECHNOLOGY", "ADM-D-GAP-03"):
        must_contain(doc, needle, "ADM-PHASES.md")
    must_contain(read("docs/conveyor-strategy-architecture-2026-12-19/ARCHITECTURE-VISION.md"), "CONVEYOR-TECHNOLOGY", "ARCHITECTURE-VISION.md")

    def empty_entries(probe):
        probe["phase_d"]["artefact"]["entries"] = []

    def bogus_type(probe):
        probe["phase_d"]["artefact"]["artifact_type_key"] = "technology_baseline"

    def bogus_kind(probe):
        probe["phase_d"]["technology_baseline"][0]["kind"] = "database"

    def tamper_version(probe):
        for entry in probe["phase_d"]["artefact"]["entries"]:
            if entry.get("axis_a") == "TS-02":
                entry["value"]["value"] = entry["value"]["value"].replace("axum 0.8.9", "axum 9.9.9")

    def wrong_source_path(probe):
        for entry in probe["phase_d"]["artefact"]["entries"]:
            if entry.get("axis_a") == "TS-01":
                entry["value"]["source"] = "docs/SPEC_V2.md"

    def missing_source_path(probe):
        for entry in probe["phase_d"]["artefact"]["entries"]:
            if entry.get("axis_a") == "TS-01":
                entry["value"]["source"] = "docs/NO-SUCH-FILE.md"

    def tamper_baseline_version(probe):
        for item in probe["phase_d"]["technology_baseline"]:
            if item.get("id") == "TECH-B-03":
                item["description"] = item["description"].replace("0.8.7-pg19", "0.8.8-pg19")

    def wrong_baseline_source(probe):
        for item in probe["phase_d"]["technology_baseline"]:
            if item.get("id") == "TECH-B-01":
                item["source"] = "rust-toolchain.toml"

    def valid_ap_citation(probe):
        probe["phase_d"]["gaps"][0]["text"] += " (" + "AP-" + "04" + " measurement before adoption)"

    def legacy_p_citation(probe):
        probe["phase_d"]["gaps"][0]["text"] += " (" + "P" + "3" + " no work without a card)"

    def out_of_range_ap(probe):
        probe["phase_d"]["gaps"][0]["text"] += " (" + "AP-" + "34" + " out of range)"

    negative_fixture(empty_entries, "ADMC.1 unpopulated technology_standards entries")
    negative_fixture(bogus_type, "ADMC.1 unseeded artifact_type_key technology_baseline")
    negative_fixture(bogus_kind, "ADMC.1 baseline element with an out-of-profile kind")
    negative_fixture(tamper_version, "ADMC.1 tampered TS-02 version axum 9.9.9")
    negative_fixture(wrong_source_path, "ADMC.1 TS-01 wrong existing source docs/SPEC_V2.md")
    negative_fixture(missing_source_path, "ADMC.1 TS-01 nonexistent source path")
    negative_fixture(tamper_baseline_version, "ADMC.1 tampered TECH-B-03 version 0.8.8-pg19")
    negative_fixture(wrong_baseline_source, "ADMC.1 TECH-B-01 wrong source rust-toolchain.toml")
    negative_fixture(legacy_p_citation, "ADMC.1 retired single-letter principle id")
    negative_fixture(out_of_range_ap, "ADMC.1 out-of-range AP id")
    positive_fixture(valid_ap_citation, "ADMC.1 valid AP-01..AP-33 citation allowed")

elif tag == "ADMC.2":
    phase_e = payload.get("phase_e") or {}
    recon = phase_e.get("coa_reconciliation") or []
    if len(recon) != 6:
        error(f"COA reconciliation has {len(recon)} rows, expected 6")
    if sorted(r.get("prior_id") for r in recon if isinstance(r, dict)) != sorted(PRIOR):
        error(f"COA reconciliation prior ids are {[r.get('prior_id') for r in recon]}, expected {PRIOR}")
    e_gaps = {g.get("id") for g in phase_e.get("gaps", []) if isinstance(g, dict)}
    mapped = 0
    closed = 0
    gaps = 0
    for row in recon:
        if not isinstance(row, dict):
            error("COA reconciliation row is not an object")
            continue
        pid = row.get("prior_id")
        for field in ("prior_statement", "prior_source", "rationale", "source"):
            if not str(row.get(field, "")).strip():
                error(f"COA reconciliation {pid} missing {field}")
        canonical = row.get("canonical_id")
        if canonical is not None:
            if canonical not in CANONICAL:
                error(f"COA reconciliation {pid} maps to non-canonical id {canonical!r}")
            if row.get("status") != "MAPPED":
                error(f"COA reconciliation {pid} has canonical_id but status {row.get('status')!r}")
            mapped += 1
        elif row.get("status") == "CLOSED":
            if not str(row.get("disposition", "")).strip():
                error(f"COA reconciliation {pid} CLOSED without a disposition")
            closed += 1
        else:
            if row.get("status") != "GAP":
                error(f"COA reconciliation {pid} has no canonical id but status {row.get('status')!r}")
            gap_id = row.get("gap_id")
            if not isinstance(gap_id, str) or not re.fullmatch(r"ADM-E-GAP-\d\d", gap_id) or gap_id not in e_gaps:
                error(f"COA reconciliation {pid} lacks an explicit recorded gap id, got {gap_id!r}")
            gaps += 1
        src = str(row.get("source", "")) + str(row.get("prior_source", ""))
        if "01-prior/02-strategy-motivation-analysis.md" not in src and "01-prior/01-strategy-motivation-report-plan.md" not in src:
            error(f"COA reconciliation {pid} does not cite the prior COA-N definition")
    if mapped + gaps + closed != 6:
        error(f"COA reconciliation covers {mapped + gaps + closed} of 6 prior ids")
    artefacts = {a.get("artifact_type_key"): a for a in phase_e.get("artefacts", []) if isinstance(a, dict)}
    if sorted(artefacts) != ["benefits_diagram", "candidate_solutions", "gap_analysis", "project_context_diagram"]:
        error(f"Phase E artefacts are {sorted(artefacts)}, expected gap_analysis, candidate_solutions, project_context_diagram and benefits_diagram")
    pc_art = artefacts.get("project_context_diagram") or {}
    if (pc_art.get("artifact_kind"), pc_art.get("phase_code"), pc_art.get("plateau")) != ("diagram", "e", "hld"):
        error("project_context_diagram binding is not diagram/e/hld")
    if len(pc_art.get("entries") or []) != 14:
        error(f"project_context_diagram carries {len(pc_art.get('entries') or [])} entries, expected the 14 canonical units")
    bd_art = artefacts.get("benefits_diagram") or {}
    if (bd_art.get("artifact_kind"), bd_art.get("phase_code"), bd_art.get("plateau")) != ("diagram", "e", "hld"):
        error("benefits_diagram binding is not diagram/e/hld")
    if not bd_art.get("entries"):
        error("benefits_diagram carries no entries")
    ga = artefacts.get("gap_analysis") or {}
    for field, want in (("artifact_kind", "matrix"), ("phase_code", "e"), ("plateau", "hld")):
        if ga.get(field) != want:
            error(f"gap_analysis {field} is {ga.get(field)!r}, expected {want!r}")
    ga_entries = ga.get("entries") or []
    if len(ga_entries) < 1:
        error("gap_analysis must carry populated entries")
    ga_status = {}
    for entry in ga_entries:
        if not isinstance(entry, dict):
            error("gap_analysis entry is not an object")
            continue
        gid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("gap", "evidence", "disposition", "status", "source"):
            if not str(value.get(field, "")).strip():
                error(f"gap_analysis {gid} missing {field}")
        if not str(entry.get("axis_b", "")).strip():
            error(f"gap_analysis matrix {gid} must carry axis_b")
        ga_status[gid] = str(value.get("status", ""))
        if not ga_status[gid].startswith(("DECIDED", "DELIVERED", "OPEN", "RESOLVED")):
            error(f"gap_analysis {gid} status {ga_status[gid]!r} has no disposition class")
    for gid, needle in (("G-04", "DELIVERED"), ("G-06", "OPEN"), ("G-07", "OPEN"), ("G-08", "OPEN"), ("G-12", "RESOLVED")):
        if needle not in ga_status.get(gid, ""):
            error(f"gap_analysis {gid} must record {needle}")
    cs = artefacts.get("candidate_solutions") or {}
    for field, want in (("artifact_kind", "catalog"), ("phase_code", "e"), ("plateau", "hld")):
        if cs.get(field) != want:
            error(f"candidate_solutions {field} is {cs.get(field)!r}, expected {want!r}")
    cs_entries = cs.get("entries") or []
    if len(cs_entries) < 1:
        error("candidate_solutions must carry populated entries")
    cap_edges, goal_edges = model_coa_edges(model)
    for entry in cs_entries:
        if not isinstance(entry, dict):
            error("candidate_solutions entry is not an object")
            continue
        cid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "definition", "status", "evidence", "source"):
            if not str(value.get(field, "")).strip():
                error(f"candidate_solutions {cid} missing {field}")
        want_caps = sorted(cap_edges.get(str(cid).lower(), set()))
        want_goals = sorted(goal_edges.get(str(cid).lower(), set()))
        if sorted(value.get("realizing_capabilities", [])) != want_caps:
            error(f"candidate_solutions {cid} realizing capabilities {value.get('realizing_capabilities')} != model {want_caps}")
        if sorted(value.get("goals_realized", [])) != want_goals:
            error(f"candidate_solutions {cid} goals {value.get('goals_realized')} != model {want_goals}")
        gap_marker = str(value.get("realization_gap", ""))
        if (want_caps or want_goals) and gap_marker.strip():
            error(f"candidate_solutions {cid} has model edges but marks a realization gap")
        if not (want_caps or want_goals) and not gap_marker.startswith("GAP"):
            error(f"candidate_solutions {cid} has no model realization edge and must record explicit GAP (GAP-05)")
    for cid in ("COA-03", "COA-04", "COA-05", "COA-07"):
        if not cap_edges.get(cid.lower()) or not goal_edges.get(cid.lower()):
            error(f"model lacks the 2026-12-22 capability/goal realization edge for {cid} (ADM-E-GAP-07 closed)")
    e_gap_ids = [g.get("id") for g in phase_e.get("gaps", []) if isinstance(g, dict)]
    if not e_gap_ids or any(not isinstance(g, str) or not re.fullmatch(r"ADM-E-GAP-\d\d", g) for g in e_gap_ids):
        error(f"Phase E gaps must be a populated ADM-E-GAP-NN list, got {e_gap_ids}")
    for gid in e_gap_ids:
        must_contain(doc, gid, "ADM-PHASES.md")
    for needle in (
        "## 2. Phase E — Opportunities and Solutions",
        "COA-N1", "COA-N6", "COA-01", "COA-07", "explicit GAP",
        "gap_analysis", "candidate_solutions",
        "`gap_analysis` matrix artefact content (populated)",
        "`candidate_solutions` catalogue artefact content (populated)",
        "`project_context_diagram` artefact content (populated)",
        "`benefits_diagram` artefact content (populated)",
    ):
        must_contain(doc, needle, "ADM-PHASES.md")

    def drop_prior(probe):
        probe["phase_e"]["coa_reconciliation"] = probe["phase_e"]["coa_reconciliation"][:-1]

    def bad_canonical(probe):
        probe["phase_e"]["coa_reconciliation"][0]["canonical_id"] = "COA-99"
        probe["phase_e"]["coa_reconciliation"][0]["status"] = "MAPPED"

    def invented_realization(probe):
        for entry in probe["phase_e"]["artefacts"][1]["entries"]:
            if entry.get("axis_a") == "COA-03":
                entry["value"]["realizing_capabilities"] = ["C-01"]
                entry["value"]["realization_gap"] = ""

    def empty_gap_analysis(probe):
        probe["phase_e"]["artefacts"][0]["entries"] = []

    negative_fixture(drop_prior, "ADMC.2 missing COA-N6 reconciliation row")
    negative_fixture(bad_canonical, "ADMC.2 non-canonical COA-99 mapping")
    negative_fixture(invented_realization, "ADMC.2 invented COA-03 capability realization")
    negative_fixture(empty_gap_analysis, "ADMC.2 unpopulated gap_analysis entries")

    def closed_without_disposition(probe):
        probe["phase_e"]["coa_reconciliation"][0].pop("disposition", None)

    negative_fixture(closed_without_disposition, "ADMC.2 CLOSED COA-N1 without disposition")

elif tag == "ADMC.3":
    standard = parse_standard()
    contract_kinds = parse_contract_kinds()
    phase_h = payload.get("phase_h") or {}
    phase_a = payload.get("phase_a") or {}
    triggers = phase_h.get("change_triggers") or []
    if len(triggers) < 1:
        error("Phase H change triggers must be populated")
    t_ids = [t.get("id") for t in triggers if isinstance(t, dict)]
    if len(t_ids) != len(set(t_ids)) or any(not isinstance(i, str) or not i.strip() for i in t_ids):
        error("Phase H change trigger ids must be unique and non-empty")
    for trig in triggers:
        if not isinstance(trig, dict):
            error("change trigger is not an object")
            continue
        for field in ("trigger", "instrument", "source"):
            if not str(trig.get(field, "")).strip():
                error(f"change trigger {trig.get('id')} missing {field}")
    unit = phase_h.get("change_unit") or {}
    if unit.get("id") != "CHG-01":
        error("Phase H change unit CHG-01 is missing")
    unit_status = str(unit.get("status", "")).lower()
    if "prepared" not in unit_status or "live-pending" not in unit_status:
        error("CHG-01 status must be prepared/live-pending")
    if "not recorded" not in unit_status and "no " not in unit_status:
        error("CHG-01 must state it is not recorded live")
    h_arts = {a.get("artifact_type_key"): a for a in phase_h.get("artefacts", []) if isinstance(a, dict)}
    if sorted(h_arts) != ["architecture_change_request", "architecture_requirement"]:
        error(f"Phase H artefacts are {sorted(h_arts)}, expected architecture_change_request and architecture_requirement")
    for key, want in (("architecture_change_request", ("catalog", "h", "hld")), ("architecture_requirement", ("catalog", "h", "hld"))):
        art = h_arts.get(key) or {}
        seed = standard.get(key)
        if seed != (want[0], want[1], want[2], True):
            error(f"seeded {key} is {seed}, expected {want} mandatory")
        if (art.get("artifact_kind"), art.get("phase_code"), art.get("plateau")) != want:
            error(f"{key} binding is {(art.get('artifact_kind'), art.get('phase_code'), art.get('plateau'))}, expected {want}")
        if not art.get("entries"):
            error(f"{key} has no populated entries")
        for entry in art.get("entries", []):
            value = entry.get("value") if isinstance(entry, dict) and isinstance(entry.get("value"), dict) else {}
            if not value or not str(value.get("source", "")).strip():
                error(f"{key} {entry.get('axis_a') if isinstance(entry, dict) else '?'} missing value/source")
    rfa = phase_h.get("contract") or {}
    if rfa.get("kind") != "request_for_architecture":
        error(f"Phase H contract kind is {rfa.get('kind')!r}, expected request_for_architecture")
    if rfa.get("phase_code") != "h":
        error(f"Phase H contract phase is {rfa.get('phase_code')!r}, expected h")
    if "request_for_architecture" not in contract_kinds:
        error("migrations/0054_architecture.sql lacks the request_for_architecture contract kind")
    forbid_approval(rfa, "Phase H request_for_architecture")
    approval_h = str(rfa.get("approval", "")).lower()
    if "live-pending" not in approval_h or ("not claimed" not in approval_h and "no approval" not in approval_h):
        error("request_for_architecture approval must be prepared/live-pending with no approval claimed")
    body_h = rfa.get("body") if isinstance(rfa.get("body"), dict) else {}
    for field in ("subject", "business_request", "driver", "scope", "lean_canvas", "reviewer", "chain"):
        if not str(body_h.get(field, "")).strip():
            error(f"request_for_architecture body missing {field}")
    lc = phase_h.get("lean_canvas") or {}
    lc_blocks = lc.get("blocks") if isinstance(lc.get("blocks"), list) else []
    if sorted(b.get("block") for b in lc_blocks if isinstance(b, dict)) != sorted([
            "problem", "customer_segments", "unique_value_proposition", "solution", "channels",
            "key_metrics", "unfair_advantage", "revenue_streams", "cost_structure"]):
        error("phase_h.lean_canvas must carry the nine Lean Canvas blocks")
    for b in lc_blocks:
        if isinstance(b, dict) and b.get("block") in ("revenue_streams", "cost_structure") and not str(b.get("content", "")).startswith("GAP"):
            error(f"lean_canvas {b.get('block')} must stay explicit GAP (no source states it)")
    if str(body_h.get("lean_canvas", "")).startswith("GAP") or not str(body_h.get("lean_canvas", "")).strip():
        error("request_for_architecture body.lean_canvas must record the authored 2026-12-22 Lean Canvas")
    for needle in ("Lean Canvas", "### 3.4 Lean Canvas content", "ADM-H-GAP-03"):
        must_contain(doc, needle, "ADM-PHASES.md")
    h_gap_ids = [g.get("id") for g in phase_h.get("gaps", []) if isinstance(g, dict)]
    if not h_gap_ids or any(not isinstance(g, str) or not re.fullmatch(r"ADM-H-GAP-\d\d", g) for g in h_gap_ids):
        error(f"Phase H gaps must be a populated ADM-H-GAP-NN list, got {h_gap_ids}")
    for gid in h_gap_ids:
        must_contain(doc, gid, "ADM-PHASES.md")
    soaw = phase_a.get("contract") or {}
    if soaw.get("kind") != "statement_of_architecture_work":
        error(f"Phase A contract kind is {soaw.get('kind')!r}, expected statement_of_architecture_work")
    if soaw.get("phase_code") != "a":
        error(f"Phase A contract phase is {soaw.get('phase_code')!r}, expected a")
    if "statement_of_architecture_work" not in contract_kinds:
        error("migrations/0054_architecture.sql lacks the statement_of_architecture_work contract kind")
    forbid_approval(soaw, "Phase A Statement of Architecture Work")
    approval_a = str(soaw.get("approval", "")).lower()
    for needle in ("prepared", "live-pending"):
        if needle not in approval_a:
            error(f"Statement of Architecture Work approval marker lacks {needle!r}")
    if "not claimed" not in approval_a and "no approval" not in approval_a:
        error("Statement of Architecture Work approval must state no approval is claimed")
    body_a = soaw.get("body") if isinstance(soaw.get("body"), dict) else {}
    if not str(body_a.get("assignment", "")).strip():
        error("Statement of Architecture Work body missing assignment")
    scope_a = body_a.get("scope") if isinstance(body_a.get("scope"), dict) else {}
    for side in ("in", "out"):
        if not isinstance(scope_a.get(side), list) or not scope_a[side]:
            error(f"Statement of Architecture Work body.scope.{side} must be non-empty")
    for field in ("responsibilities", "acceptance_criteria", "deliverables"):
        if not isinstance(body_a.get(field), list) or not body_a[field]:
            error(f"Statement of Architecture Work body.{field} must be non-empty")
    a_arts = {a.get("artifact_type_key"): a for a in phase_a.get("artefacts", []) if isinstance(a, dict)}
    if sorted(a_arts) != ["driver_goal_objective", "requirements_catalog", "solution_concept", "stakeholder_map"]:
        error(f"Phase A artefacts are {sorted(a_arts)}, expected driver_goal_objective, requirements_catalog, solution_concept and stakeholder_map")
    dgo = a_arts.get("driver_goal_objective") or {}
    if (dgo.get("artifact_kind"), dgo.get("phase_code"), dgo.get("plateau")) != ("catalog", "a", "psa"):
        error("driver_goal_objective binding is not catalog/a/psa")
    if sorted(e.get("axis_a") for e in dgo.get("entries") or [] if isinstance(e, dict)) != [f"GO-{i:02d}" for i in range(1, 13)]:
        error("driver_goal_objective entries must be GO-01..GO-12")
    sc = a_arts.get("solution_concept") or {}
    if (sc.get("artifact_kind"), sc.get("phase_code"), sc.get("plateau")) != ("diagram", "a", "psa"):
        error("solution_concept binding is not diagram/a/psa")
    if len(sc.get("entries") or []) != 8:
        error(f"solution_concept carries {len(sc.get('entries') or [])} entries, expected 8")
    sh_map = a_arts.get("stakeholder_map") or {}
    for field, want in (("artifact_kind", "matrix"), ("phase_code", "a"), ("plateau", "psa")):
        if sh_map.get(field) != want:
            error(f"stakeholder_map {field} is {sh_map.get(field)!r}, expected {want!r}")
    sh_entries = sh_map.get("entries") or []
    if sorted(e.get("axis_a") for e in sh_entries if isinstance(e, dict)) != [f"SH-{i:02d}" for i in range(1, 9)]:
        error("stakeholder_map entries must be SH-01..SH-08")
    for entry in sh_entries:
        if not isinstance(entry, dict):
            error("stakeholder_map entry is not an object")
            continue
        sid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "definition", "edge_status", "source"):
            if not str(value.get(field, "")).strip():
                error(f"stakeholder_map {sid} missing {field}")
        if str(value.get("name", "")) and str(value.get("name")) not in analysis:
            error(f"stakeholder_map {sid} name is not in the prior analysis §3.1")
        edge_status = str(value.get("edge_status", ""))
        if edge_status.startswith("GAP"):
            if entry.get("axis_b") != "GAP":
                error(f"stakeholder_map {sid}: a GAP edge cell must use axis_b 'GAP'")
        else:
            pairs = value.get("pairs")
            if not (isinstance(pairs, list) and pairs and str(value.get("pair_source", "")).strip()):
                error(f"stakeholder_map {sid}: a non-GAP edge needs its pairs and pair_source")
            else:
                for pair in pairs:
                    if not (isinstance(pair, list) and len(pair) == 2 and str(pair[0]).lower() == str(sid).lower()):
                        error(f"stakeholder_map {sid}: malformed pair {pair!r}")
                        continue
                    hit = [r for r in model.get("relationships", [])
                           if r.get("source") == str(sid).lower() and r.get("target") == pair[1] and r.get("kind") == "influence"]
                    if not hit:
                        error(f"stakeholder_map {sid}: model lacks the influence edge to {pair[1]}")
                    elif "2026-12-22" not in str((hit[0].get("meta") or {}).get("source", "")):
                        error(f"stakeholder_map {sid}: edge to {pair[1]} does not record the 2026-12-22 authored pass")
    sh_lower = {f"sh-{i:02d}" for i in range(1, 9)}
    con_lower = {f"con-{i:02d}" for i in range(1, 9)}
    for rel in model.get("relationships", []):
        if not isinstance(rel, dict):
            continue
        ends = {rel.get("source"), rel.get("target")}
        if ends & sh_lower or ends & con_lower:
            if rel.get("kind") != "influence" or "2026-12-22" not in str((rel.get("meta") or {}).get("source", "")):
                error(f"model stakeholder/constraint edge {rel.get('key')} is not the authored 2026-12-22 influence pass")
    if not any(con_lower & {r.get("source"), r.get("target")} for r in model.get("relationships", []) if isinstance(r, dict)):
        error("model carries no authored constraint edge (ADM-A-GAP-04 closed)")
    req = a_arts.get("requirements_catalog") or {}
    for field, want in (("artifact_kind", "catalog"), ("phase_code", "a"), ("plateau", "psa")):
        if req.get(field) != want:
            error(f"requirements_catalog {field} is {req.get(field)!r}, expected {want!r}")
    req_entries = req.get("entries") or []
    if len(req_entries) < 1:
        error("requirements_catalog must carry populated entries")
    for entry in req_entries:
        if not isinstance(entry, dict):
            error("requirements_catalog entry is not an object")
            continue
        rid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "definition", "evidence", "status", "type", "source"):
            if not str(value.get(field, "")).strip():
                error(f"requirements_catalog {rid} missing {field}")
        if str(value.get("name", "")) and str(value.get("name")) not in analysis:
            error(f"requirements_catalog {rid} name is not in the prior analysis §3.6/§3.7")
        rtype = str(value.get("type", ""))
        if str(rid).startswith("CON-"):
            if rtype != "constraint":
                error(f"requirements_catalog {rid} must be typed constraint, got {rtype!r}")
        else:
            if rtype not in ("condition", "constraint", "assumption", "delta", "GAP"):
                error(f"requirements_catalog {rid} has a type outside SPEC_V2 §8.1's four or GAP: {rtype!r}")
            if rtype == "GAP" and not str(value.get("type_note", "")).strip():
                error(f"requirements_catalog {rid} GAP type must carry a type_note")
            if rtype != "GAP" and (not str(value.get("type_source", "")).strip() or not str(value.get("type_basis", "")).strip()):
                error(f"requirements_catalog {rid} typed {rtype} must carry type_source and type_basis")
    a_gap_ids = [g.get("id") for g in phase_a.get("gaps", []) if isinstance(g, dict)]
    if not a_gap_ids or any(not isinstance(g, str) or not re.fullmatch(r"ADM-A-GAP-\d\d", g) for g in a_gap_ids):
        error(f"Phase A gaps must be a populated ADM-A-GAP-NN list, got {a_gap_ids}")
    for gid in a_gap_ids:
        must_contain(doc, gid, "ADM-PHASES.md")
    for needle in (
        "## 3. Phase H — Architecture Change Management",
        "## 4. Phase A — Architecture Vision",
        "CHG-01", "CT-01",
        "statement_of_architecture_work", "request_for_architecture",
        "prepared, live-pending approval",
        "no approval",
        "GAP-01", "GAP-03",
        "`stakeholder_map` matrix artefact content (populated)",
        "`requirements_catalog` catalogue artefact content (populated)",
        "`driver_goal_objective` catalogue artefact content (populated)",
        "`solution_concept` diagram artefact content (populated)",
    ):
        must_contain(doc, needle, "ADM-PHASES.md")

    def false_soaw_approval(probe):
        probe["phase_a"]["contract"]["status"] = "live"
        probe["phase_a"]["contract"]["approved_by"] = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"

    def false_rfa_approval(probe):
        probe["phase_h"]["contract"]["status"] = "approved"

    def drop_sh(probe):
        probe["phase_a"]["artefacts"][0]["entries"] = probe["phase_a"]["artefacts"][0]["entries"][:-1]

    def empty_con(probe):
        probe["phase_a"]["artefacts"][1]["entries"] = []

    def invented_sh_edge(probe):
        entry = probe["phase_a"]["artefacts"][0]["entries"][0]
        entry["axis_b"] = "GO-01"
        entry["value"]["edge_status"] = "EDGE — SH-01 influences GO-01"
        entry["value"].pop("pair", None)
        entry["value"].pop("pair_source", None)

    def wrong_con_type(probe):
        for entry in probe["phase_a"]["artefacts"][1]["entries"]:
            if entry.get("axis_a") == "CON-01":
                entry["value"]["type"] = "condition"

    negative_fixture(false_soaw_approval, "ADMC.3 false SoAW approval claimed")
    negative_fixture(false_rfa_approval, "ADMC.3 approved request_for_architecture claimed")
    negative_fixture(drop_sh, "ADMC.3 missing SH-08 stakeholder_map entry")
    negative_fixture(empty_con, "ADMC.3 unpopulated requirements_catalog entries")
    negative_fixture(invented_sh_edge, "ADMC.3 invented source-less stakeholder edge")
    negative_fixture(wrong_con_type, "ADMC.3 constraint not typed constraint")

elif tag == "ADMC.4":
    standard = parse_standard()
    phase_f = payload.get("phase_f") or {}
    phase_g = payload.get("phase_g") or {}
    for label, obj in (("Phase F", phase_f), ("Phase G", phase_g)):
        if obj.get("scenario") != "ADMC.4":
            error(f"{label} scenario is {obj.get('scenario')!r}, expected ADMC.4")
    for key, phase, obj in (("implementation_migration_plan", "f", phase_f),
                            ("compliance_review", "g", phase_g)):
        seed = standard.get(key)
        if seed != ("catalog", phase, "hld", True):
            error(f"seeded {key} is {seed}, expected catalog/{phase}/hld mandatory")
        art = obj.get("artefact") or {}
        if art.get("artifact_type_key") != key:
            error(f"{key} artefact type is {art.get('artifact_type_key')!r}, expected {key}")
        if (art.get("artifact_kind"), art.get("phase_code"), art.get("plateau")) != ("catalog", phase, "hld"):
            error(f"{key} binding is {(art.get('artifact_kind'), art.get('phase_code'), art.get('plateau'))}, expected catalog/{phase}/hld")
        status = str(art.get("status", "")).lower()
        if not status.startswith("draft") or "prepared" not in status:
            error(f"{key} status must be draft/prepared package content, got {art.get('status')!r}")
        if not art.get("entries"):
            error(f"{key} carries no entries")
    f_entries = (phase_f.get("artefact") or {}).get("entries") or []
    want_f_ids = (
        [f"IMP-{i:02d}" for i in range(0, 5)] + [f"WAVE-{i}" for i in range(1, 5)]
        + [f"MIG-{i:02d}" for i in range(1, 9)] + [f"PL-{i:02d}" for i in range(1, 10)]
    )
    if len(f_entries) != 26:
        error(f"implementation_migration_plan carries {len(f_entries)} entries, expected 26")
    if sorted(e.get("axis_a") for e in f_entries if isinstance(e, dict)) != sorted(want_f_ids):
        error("implementation_migration_plan entries must be IMP-00..04, WAVE-1..4, MIG-01..08 and PL-01..09")
    for entry in f_entries:
        if not isinstance(entry, dict):
            error("implementation_migration_plan entry is not an object")
            continue
        eid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "category", "description", "status", "source"):
            if not str(value.get(field, "")).strip():
                error(f"implementation_migration_plan {eid} missing {field}")
        cat = value.get("category")
        if cat == "evolution_phase":
            for field in ("units", "schema_change", "content_change", "doc_spec_change", "acceptance_check"):
                if not str(value.get(field, "")).strip():
                    error(f"implementation_migration_plan {eid} missing {field}")
        elif cat == "wave":
            if not isinstance(value.get("units"), list) or not value["units"]:
                error(f"implementation_migration_plan {eid} missing units list")
            for field in ("parallel", "precondition"):
                if not str(value.get(field, "")).strip():
                    error(f"implementation_migration_plan {eid} missing {field}")
        elif cat == "migration":
            fpath = str(value.get("file", ""))
            mid = str(value.get("migration_id", ""))
            if not re.fullmatch(r"\d{4}", mid) or not fpath.startswith("migrations/" + mid + "_") or not (ROOT / fpath).is_file():
                error(f"implementation_migration_plan {eid} migration {mid!r} file {fpath!r} is not a real migration file")
            for field in ("unit", "state"):
                if not str(value.get(field, "")).strip():
                    error(f"implementation_migration_plan {eid} missing {field}")
        elif cat == "plateau":
            for field in ("key", "tranches", "projects", "views_fixed", "exit_evidence"):
                if not str(value.get(field, "")).strip():
                    error(f"implementation_migration_plan {eid} missing {field}")
        else:
            error(f"implementation_migration_plan {eid} has unknown category {cat!r}")
    ms = phase_f.get("migration_state") or {}
    highest = str(ms.get("highest_committed_migration", ""))
    if highest != "migrations/0257_locale_catalog.sql":
        error(f"highest committed migration is {highest!r}, expected migrations/0257_locale_catalog.sql")
    if not (ROOT / highest).is_file():
        error("highest committed migration file does not exist")
    if ms.get("highest_version") != 257 or ms.get("next_free_id") != "0258":
        error(f"migration_state highest_version/next_free_id are {ms.get('highest_version')!r}/{ms.get('next_free_id')!r}, expected 257/0258")
    migrate_text = read("crates/store/src/migrate.rs")
    if '(257, "locale catalog"' not in migrate_text:
        error("crates/store/src/migrate.rs vector does not pin migration 257")
    renumbered = ms.get("renumbered_landed") or {}
    for key, want in (("planned_0226", "migrations/0242_strategy_architecture_join.sql"),
                      ("planned_0227", "migrations/0240_capability_domain_vocabulary.sql"),
                      ("planned_0228", "migrations/0245_drop_business_capability.sql")):
        if renumbered.get(key) != want or not (ROOT / want).is_file():
            error(f"renumbered_landed {key} is {renumbered.get(key)!r}, expected {want}")
    for path in ("migrations/0233_trace_link_meta.sql", "migrations/0240_capability_domain_vocabulary.sql",
                 "migrations/0241_waiver_review_calendar.sql", "migrations/0242_strategy_architecture_join.sql",
                 "migrations/0243_phase_b_business_artifact_types.sql",
                 "migrations/0244_waiver_review_calendar_tenant_fk.sql",
                 "migrations/0245_drop_business_capability.sql",
                 "migrations/0246_phase_d_technology_artifact_types.sql",
                 "migrations/0250_improvement_baseline.sql",
                 "migrations/0257_locale_catalog.sql"):
        if not (ROOT / path).is_file():
            error(f"real migration file {path} is missing")
    gate = phase_f.get("gate") or {}
    if gate.get("contract_kind") != "delivery_contract" or gate.get("phase_code") != "f":
        error("phase_f.gate must record delivery_contract at phase f")
    g_entries = (phase_g.get("artefact") or {}).get("entries") or []
    if len(g_entries) != 13:
        error(f"compliance_review carries {len(g_entries)} entries, expected 13")
    if sorted(e.get("axis_a") for e in g_entries if isinstance(e, dict)) != [f"CR-{i:02d}" for i in range(1, 14)]:
        error("compliance_review entries must be CR-01..CR-13")
    levels = []
    refusal_codes = []
    for entry in g_entries:
        if not isinstance(entry, dict):
            error("compliance_review entry is not an object")
            continue
        eid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "category", "description", "source"):
            if not str(value.get(field, "")).strip():
                error(f"compliance_review {eid} missing {field}")
        cat = value.get("category")
        if cat == "compliance_level":
            if str(value.get("level", "")) not in ("irrelevant", "consistent", "compliant", "conformant", "fully_conformant", "non_conformant"):
                error(f"compliance_review {eid} level {value.get('level')!r} is not a COMPLIANCE_LEVELS value")
            levels.append(str(value.get("level", "")))
            if not str(value.get("definition", "")).strip():
                error(f"compliance_review {eid} missing definition")
        elif cat == "review_record":
            if value.get("table") != "architecture_compliance_review":
                error(f"compliance_review {eid} table is {value.get('table')!r}")
            if "requester_is_reviewer" not in (value.get("refusal_codes") or []):
                error(f"compliance_review {eid} lacks requester_is_reviewer")
        elif cat == "waiver":
            if value.get("table") != "architecture_waiver":
                error(f"compliance_review {eid} table is {value.get('table')!r}")
            for code in ("architecture.reviews_waive", "architecture.waivers_renew", "architecture.waivers_close"):
                if code not in (value.get("actions") or []):
                    error(f"compliance_review {eid} lacks action {code}")
        elif cat == "review_calendar":
            if value.get("table") != "architecture_review_calendar":
                error(f"compliance_review {eid} table is {value.get('table')!r}")
            if value.get("pdca_stages") != ["plan", "do", "check", "act"]:
                error(f"compliance_review {eid} pdca_stages are {value.get('pdca_stages')!r}")
        elif cat == "gate_refusals":
            refusal_codes = list(value.get("refusal_codes") or [])
            for code in ("architecture_soi_missing", "architecture_review_missing",
                         "architecture_artifact_model_stale", "architecture_review_non_conformant",
                         "architecture_contract_missing"):
                if code not in refusal_codes:
                    error(f"compliance_review {eid} lacks refusal code {code}")
        elif cat == "governance_baseline":
            if value.get("status") != "adopted" or value.get("adopted") != "2026-12-19":
                error(f"compliance_review {eid} must record status adopted and date 2026-12-19")
        elif cat == "prepared_live_acts":
            if value.get("issue") != "#3185" or value.get("status") != "prepared-live-pending":
                error(f"compliance_review {eid} must record issue #3185 and status prepared-live-pending")
            counts = value.get("counts") or {}
            for key, want in (("live_contracts", 153), ("compliance_reviews_total", 175),
                              ("live_contracts_with_review", 53), ("live_contracts_without_review", 100),
                              ("projects_total", 127), ("projects_without_live_contract", 73),
                              ("waivers_total", 0), ("self_reviews", 0)):
                if counts.get(key) != want:
                    error(f"compliance_review {eid} count {key} is {counts.get(key)!r}, expected {want}")
        elif cat == "contract_chain":
            if sorted(value.get("contract_kinds") or []) != sorted([
                    "statement_of_architecture_work", "delivery_contract",
                    "statement_of_intent", "request_for_architecture"]):
                error(f"compliance_review {eid} contract_kinds are wrong")
        else:
            error(f"compliance_review {eid} has unknown category {cat!r}")
    if sorted(levels) != sorted(["irrelevant", "consistent", "compliant", "conformant", "fully_conformant", "non_conformant"]):
        error(f"compliance_review levels are {sorted(levels)}, expected the six COMPLIANCE_LEVELS")
    ev = load_json("docs/evidence/architecture-buildout/phase-g-compliance-coverage/evidence.json")
    if ev.get("status") != "prepared-live-pending":
        error(f"evidence.json status is {ev.get('status')!r}, expected prepared-live-pending")
    ev_counts = (ev.get("p1_measurement") or {}).get("counts") or {}
    for key, want in (("live_contracts", 153), ("compliance_reviews_total", 175),
                      ("live_contracts_with_review", 53), ("live_contracts_without_review", 100),
                      ("projects_total", 127), ("projects_without_live_contract", 73)):
        if ev_counts.get(key) != want:
            error(f"evidence.json count {key} is {ev_counts.get(key)!r}, expected {want}")
    for path, needle in (
        ("crates/domain/src/architecture.rs", "COMPLIANCE_LEVELS"),
        ("migrations/0054_architecture.sql", "'fully_conformant'"),
        ("migrations/0241_waiver_review_calendar.sql", "pdca_stage"),
        ("migrations/0244_waiver_review_calendar_tenant_fk.sql", "architecture_review_calendar_waiver_fk"),
        ("crates/store/src/architecture.rs", "assert_phase_g_tx"),
        ("crates/actions/src/architecture.rs", "architecture_artifact_model_stale"),
        ("crates/store/src/snapshot.rs", "architecture_artifact_model_stale"),
        ("docs/plans/architecture/preliminary/governance-baseline.md", "status: adopted"),
        ("docs/evidence/architecture-buildout/phase-g-compliance-coverage/README.md", "153 live contracts"),
        ("docs/evidence/architecture-buildout/phase-g-compliance-coverage/prepared-live-acts.md", "live-pending"),
        ("docs/plans/architecture/plateau-plan.md", "P-tranche-16"),
        ("migrations/README.md", "expand/contract"),
    ):
        must_contain(read(path), needle, path)
    f_gaps = {g.get("id"): str(g.get("text", "")) for g in (phase_f.get("gaps") or []) if isinstance(g, dict)}
    g_gaps = {g.get("id"): str(g.get("text", "")) for g in (phase_g.get("gaps") or []) if isinstance(g, dict)}
    if len(f_gaps) != 4 or any(not re.fullmatch(r"ADM-F-GAP-\d\d", str(g)) for g in f_gaps):
        error(f"Phase F gaps are {sorted(f_gaps)}, expected four ADM-F-GAP-NN rows")
    if len(g_gaps) != 7 or any(not re.fullmatch(r"ADM-G-GAP-\d\d", str(g)) for g in g_gaps):
        error(f"Phase G gaps are {sorted(g_gaps)}, expected seven ADM-G-GAP-NN rows")
    for gid in ("ADM-F-GAP-01", "ADM-F-GAP-02", "ADM-G-GAP-01", "ADM-G-GAP-02", "ADM-G-GAP-03", "ADM-G-GAP-04"):
        text = f_gaps.get(gid) or g_gaps.get(gid) or ""
        if "closed 2026-12-22" not in text:
            error(f"{gid} must record closed 2026-12-22")
    for gid in ("ADM-F-GAP-03", "ADM-F-GAP-04", "ADM-G-GAP-05", "ADM-G-GAP-06", "ADM-G-GAP-07"):
        text = f_gaps.get(gid) or g_gaps.get(gid) or ""
        if "live-pending" not in text or "closed 2026-12-22" in text:
            error(f"{gid} must stay open — live-pending")
    if "100 of 153" not in g_gaps.get("ADM-G-GAP-07", ""):
        error("ADM-G-GAP-07 must record the measured 100 of 153 live contracts without a compliance review")

    def walk_forbidden(node, path):
        if isinstance(node, dict):
            for key, value in node.items():
                if key in ("approved_by", "approved_at", "approval_id", "content_hash") and value not in (None, "", [], {}):
                    error(f"{path}.{key} must not be set (no approval or content_hash is claimed)")
                walk_forbidden(value, f"{path}.{key}")
        elif isinstance(node, list):
            for idx, value in enumerate(node):
                walk_forbidden(value, f"{path}[{idx}]")

    walk_forbidden(phase_f, "phase_f")
    walk_forbidden(phase_g, "phase_g")
    for needle in (
        "## 6. Phase F — Migration Planning",
        "## 7. Phase G — Implementation Governance",
        "`implementation_migration_plan`",
        "`compliance_review`",
        "0257_locale_catalog.sql",
        "P-tranche-16",
        "plan | do | check | act",
        "architecture_soi_missing",
        "architecture_review_missing",
        "architecture_artifact_model_stale",
        "100 of 153",
        "prepared — live-pending",
        "open — live-pending",
    ):
        must_contain(doc, needle, "ADM-PHASES.md")
    for gid in list(f_gaps) + list(g_gaps):
        must_contain(doc, gid, "ADM-PHASES.md")
    for entry in f_entries + g_entries:
        if isinstance(entry, dict) and entry.get("axis_a"):
            must_contain(doc, entry["axis_a"], "ADM-PHASES.md")
    for needle in ("Phase F — Migration Planning", "Phase G — Implementation Governance",
                   "implementation_migration_plan", "compliance_review"):
        must_contain(vision, needle, "ARCHITECTURE-VISION.md §8")
    for needle in ("(k.4)", "Phase F", "Phase G", "ADM-F-GAP", "ADM-G-GAP"):
        must_contain(trace, needle, "TRACEABILITY.md")

    def tamper_closed_gap(probe):
        for g in probe["phase_f"]["gaps"]:
            if g.get("id") == "ADM-F-GAP-01":
                g["text"] = g["text"].replace("closed 2026-12-22", "pending review")

    def false_closed_live_gap(probe):
        for g in probe["phase_g"]["gaps"]:
            if g.get("id") == "ADM-G-GAP-07":
                g["text"] = "closed 2026-12-22 — live coverage complete"

    def bogus_f_type(probe):
        probe["phase_f"]["artefact"]["artifact_type_key"] = "migration_plan"

    def bogus_g_type(probe):
        probe["phase_g"]["artefact"]["artifact_type_key"] = "phase_g_compliance"

    def drop_f_entry(probe):
        probe["phase_f"]["artefact"]["entries"] = probe["phase_f"]["artefact"]["entries"][:-1]

    def drop_g_entry(probe):
        probe["phase_g"]["artefact"]["entries"] = probe["phase_g"]["artefact"]["entries"][:-1]

    def false_g_approval(probe):
        probe["phase_g"]["artefact"]["approved_by"] = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"

    def tamper_migration_state(probe):
        probe["phase_f"]["migration_state"]["highest_committed_migration"] = "migrations/0240_capability_domain_vocabulary.sql"

    def wrong_compliance_level(probe):
        for entry in probe["phase_g"]["artefact"]["entries"]:
            if entry.get("axis_a") == "CR-01":
                entry["value"]["level"] = "partially_compliant"

    negative_fixture(tamper_closed_gap, "ADMC.4 closed gap row without closed 2026-12-22")
    negative_fixture(false_closed_live_gap, "ADMC.4 live-pending G-07 row falsely claimed closed")
    negative_fixture(bogus_f_type, "ADMC.4 unseeded implementation_migration_plan artifact_type")
    negative_fixture(bogus_g_type, "ADMC.4 unseeded compliance_review artifact_type")
    negative_fixture(drop_f_entry, "ADMC.4 missing Phase F plan entry")
    negative_fixture(drop_g_entry, "ADMC.4 missing Phase G compliance_review entry")
    negative_fixture(false_g_approval, "ADMC.4 false Phase G approval claimed")
    negative_fixture(tamper_migration_state, "ADMC.4 tampered highest migration measurement")
    negative_fixture(wrong_compliance_level, "ADMC.4 unknown compliance level")

elif tag == "ADMC.5":
    standard = parse_standard()
    if len(standard) != 47:
        error(f"seeded artifact_type standard parsed {len(standard)} rows, expected 47")
    pp = payload.get("phase_preliminary") or {}
    pc = payload.get("phase_c") or {}
    for label, obj in (("Preliminary", pp), ("Phase C", pc)):
        if obj.get("scenario") != "ADMC.5":
            error(f"{label} scenario is {obj.get('scenario')!r}, expected ADMC.5")
    # ---- tailored adm_profile content (live-adopted cited, no new row) ----
    adm = pp.get("adm_profile") or {}
    la = adm.get("live_adopted") or {}
    if la.get("key") != "conveyor-software-delivery":
        error(f"Preliminary adm_profile key is {la.get('key')!r}, expected conveyor-software-delivery")
    if la.get("id") != "01a1f2c1-14c1-74c5-a078-eef117c4f82c":
        error(f"Preliminary adm_profile id is {la.get('id')!r}")
    if la.get("version") != 3 or la.get("status") != "adopted":
        error(f"Preliminary adm_profile version/status are {la.get('version')!r}/{la.get('status')!r}, expected 3/adopted")
    if la.get("phase_set") != ["preliminary", "a", "b", "c", "d", "e", "f", "g", "h"]:
        error(f"Preliminary adm_profile phase_set is {la.get('phase_set')!r}")
    want_contract_kinds = {"a": "statement_of_architecture_work", "f": "delivery_contract",
                           "g": "statement_of_intent", "h": "request_for_architecture"}
    if la.get("contract_kinds") != want_contract_kinds:
        error(f"Preliminary adm_profile contract_kinds are {la.get('contract_kinds')!r}")
    receipt = load_json("docs/evidence/t9-live/architecture-reads-20261210T194140Z.json")
    actions = receipt.get("actions") or [{}]
    live_profile = (actions[0].get("output") or {}).get("profile") or {}
    for field in ("key", "name", "id", "version", "status", "adopted_at", "board_decision_id",
                  "phase_set", "contract_kinds", "artifact_requirements"):
        if la.get(field) != live_profile.get(field):
            error(f"Preliminary adm_profile live_adopted.{field} does not equal the receipt profile_get value")
    if adm.get("receipt_standard_row_count") != 36 or adm.get("seeded_standard_row_count") != 47:
        error("Preliminary adm_profile row counts must be 36 (receipt) and 47 (seeded standard)")
    preq = adm.get("phase_requirements") or []
    want_phases = [("preliminary", "psa"), ("a", "psa"), ("b", "hld"), ("c", "hld"), ("d", "hld"),
                   ("e", "hld"), ("f", "hld"), ("g", "hld"), ("h", "hld")]
    if [(r.get("phase"), r.get("plateau")) for r in preq if isinstance(r, dict)] != want_phases:
        error(f"Preliminary adm_profile phase_requirements phases are {[(r.get('phase'), r.get('plateau')) for r in preq if isinstance(r, dict)]}")
    for row in preq:
        if not isinstance(row, dict):
            error("Preliminary phase_requirements row is not an object")
            continue
        if row.get("phase") == "preliminary":
            if sorted(row.get("receipt_artifact_requirements") or []) != ["principle_derivation", "principle_realization", "principles_catalog"]:
                error("Preliminary receipt artifact_requirements are wrong")
            if sorted(row.get("seeded_mandatory") or []) != ["principle_derivation", "principle_realization", "principles_catalog"]:
                error("Preliminary seeded mandatory set is wrong")
        if row.get("phase") in ("e", "f", "g", "h") and row.get("receipt_artifact_requirements"):
            error(f"phase {row.get('phase')} must have no receipt artifact_requirements entry (the receipt lacks e/f/g/h)")
        if row.get("phase") == "a" and row.get("contract_kind") != "statement_of_architecture_work":
            error("phase a contract_kind must be statement_of_architecture_work")
        if row.get("phase") == "f" and row.get("contract_kind") != "delivery_contract":
            error("phase f contract_kind must be delivery_contract")
        if row.get("phase") == "g" and row.get("contract_kind") != "statement_of_intent":
            error("phase g contract_kind must be statement_of_intent")
        if row.get("phase") == "h" and row.get("contract_kind") != "request_for_architecture":
            error("phase h contract_kind must be request_for_architecture")
    for key, want in (
        ("principles_catalog", ("principles_catalog", "preliminary", "psa", True)),
        ("principle_derivation", ("diagram", "preliminary", "psa", True)),
        ("principle_realization", ("diagram", "preliminary", "psa", True)),
        ("data_entity_catalog", ("catalog", "c", "hld", True)),
        ("conceptual_data", ("diagram", "c", "hld", False)),
        ("logical_data", ("diagram", "c", "hld", False)),
        ("data_dissemination", ("diagram", "c", "hld", False)),
    ):
        if standard.get(key) != want:
            error(f"seeded {key} is {standard.get(key)}, expected {want}")
    # ---- terminology register ----
    treg = pp.get("terminology_register") or {}
    if "artifact_type_key" in treg:
        error("Preliminary terminology_register must not invent an artifact_type_key")
    terms = treg.get("terms") or []
    want_terms = [f"TERM-{i:02d}" for i in range(1, 35)]
    if len(terms) != 34 or [t.get("id") for t in terms if isinstance(t, dict)] != want_terms:
        error(f"Preliminary terminology register must hold 34 terms TERM-01..TERM-34")
    for t in terms:
        if not isinstance(t, dict):
            error("Preliminary terminology term is not an object")
            continue
        for field in ("term", "definition", "quote", "source"):
            if not str(t.get(field, "")).strip():
                error(f"Preliminary terminology {t.get('id')} missing {field}")
    # ---- architecture capability project plan ----
    plan = pp.get("capability_project_plan") or {}
    summary = plan.get("summary") or {}
    if (summary.get("projects"), summary.get("milestones"), summary.get("work_packages")) != (5, 11, 28):
        error(f"Preliminary plan summary is {summary.get('projects')}/{summary.get('milestones')}/{summary.get('work_packages')}, expected 5/11/28")
    want_cbp = {"ARCH-PRELIM": {"milestones": 2, "work_packages": 6},
                "ARCH-PRINCIPLES": {"milestones": 2, "work_packages": 3},
                "ARCH-DATA": {"milestones": 2, "work_packages": 5},
                "ARCH-MODEL": {"milestones": 3, "work_packages": 7},
                "ARCH-BIZ": {"milestones": 2, "work_packages": 7}}
    if summary.get("counts_by_project") != want_cbp:
        error(f"Preliminary plan counts_by_project is {summary.get('counts_by_project')}")
    p_entries = plan.get("entries") or []
    if len(p_entries) != 16:
        error(f"Preliminary plan carries {len(p_entries)} entries, expected 16 (5 projects + 11 milestones)")
    if sorted(e.get("id") for e in p_entries if isinstance(e, dict) and e.get("category") == "project") != sorted(want_cbp):
        error("Preliminary plan project entries must be ARCH-PRELIM..ARCH-BIZ")
    if sorted(e.get("id") for e in p_entries if isinstance(e, dict) and e.get("category") == "milestone") != [f"MS-{i:02d}" for i in range(1, 12)]:
        error("Preliminary plan milestone entries must be MS-01..MS-11")
    wps = plan.get("work_packages") or []
    if len(wps) != 28 or [w.get("id") for w in wps if isinstance(w, dict)] != [f"WP-{i:02d}" for i in range(1, 29)]:
        error(f"Preliminary plan work_packages are {len(wps)}, expected 28 WP-01..WP-28")
    for w in wps:
        if not isinstance(w, dict):
            error("Preliminary plan work package is not an object")
            continue
        for field in ("project", "milestone", "wbs_id", "title", "issues", "source"):
            if not str(w.get(field, "")).strip():
                error(f"Preliminary plan work package {w.get('id')} missing {field}")
        if w.get("project") not in want_cbp:
            error(f"Preliminary plan work package {w.get('id')} unknown project {w.get('project')!r}")
    roles = plan.get("roles") or []
    want_roles = ["strategic_architect", "enterprise_architect", "programme_architect",
                  "solution_architect", "domain_architect", "system_architect"]
    if [r.get("runtime_key") for r in roles if isinstance(r, dict)] != want_roles:
        error(f"Preliminary plan roles are {[r.get('runtime_key') for r in roles if isinstance(r, dict)]}, expected {want_roles}")
    caps = plan.get("capabilities") or []
    if len(caps) != 2:
        error(f"Preliminary plan capabilities count is {len(caps)}, expected 2")
    if len(plan.get("preliminary_foundations") or []) != 6:
        error(f"Preliminary plan foundations count is {len(plan.get('preliminary_foundations') or [])}, expected 6")
    for needle in ("conveyor buildout", "Tranche 17 — Architecture buildout",
                   "ARCH-PRELIM", "ARCH-BIZ", "P1.M1.1", "P5.M2.2"):
        must_contain(read("docs/plans/architecture-buildout/PROGRAMME.md"), needle, "PROGRAMME.md")
    must_contain(read("docs/evidence/t9-live/architecture-reads-20261210T194140Z.json"),
                 "conveyor-software-delivery", "architecture-reads-20261210T194140Z.json")
    # ---- Phase C measured state and seeded views ----
    ms = pc.get("measured_state") or {}
    for key, want in (("tables", 339), ("contexts", 13), ("columns", 4221), ("core_entities", 28),
                      ("glossary_terms", 1645), ("tenancy_allowlist", 13), ("force_rls_tables", 326),
                      ("fk_relationships", 789), ("entities_with_fk", 301), ("external_stores", 7),
                      ("committed_migration_files", 253), ("highest_version", 257), ("migrate_rs_pin", 257)):
        if ms.get(key) != want:
            error(f"Phase C measured_state.{key} is {ms.get(key)!r}, expected {want!r}")
    if ms.get("measured_head") != "46c16f2652":
        error(f"Phase C measured_head is {ms.get('measured_head')!r}, expected 46c16f2652")
    if ms.get("highest_committed_migration") != "migrations/0257_locale_catalog.sql":
        error(f"Phase C highest_committed_migration is {ms.get('highest_committed_migration')!r}")
    want_contexts = {"delivery": 49, "spine": 46, "work": 70, "knowledge": 44, "architecture": 39,
                     "inference": 28, "organisation": 21, "eval": 12, "operations": 10, "kata": 7,
                     "benefits": 6, "benchmark": 4, "licensing": 3}
    if ms.get("context_table_counts") != want_contexts:
        error(f"Phase C context_table_counts are {ms.get('context_table_counts')}")
    if ms.get("lifecycle") != {"mutable": 233, "append_only": 97, "configuration": 9}:
        error(f"Phase C lifecycle counts are {ms.get('lifecycle')}")
    c_arts = {a.get("artifact_type_key"): a for a in pc.get("artefacts", []) if isinstance(a, dict)}
    if sorted(c_arts) != ["conceptual_data", "data_dissemination", "logical_data"]:
        error(f"Phase C artefacts are {sorted(c_arts)}, expected conceptual_data, logical_data and data_dissemination")
    for key, count, prefix in (("conceptual_data", 10, "CD"), ("logical_data", 12, "LD"), ("data_dissemination", 10, "DD")):
        art = c_arts.get(key) or {}
        if (art.get("artifact_kind"), art.get("phase_code"), art.get("plateau")) != ("diagram", "c", "hld"):
            error(f"{key} binding is {(art.get('artifact_kind'), art.get('phase_code'), art.get('plateau'))}, expected diagram/c/hld")
        status = str(art.get("status", "")).lower()
        if not status.startswith("draft") or "prepared" not in status:
            error(f"{key} status must be draft/prepared package content, got {art.get('status')!r}")
        entries = art.get("entries") or []
        if len(entries) != count:
            error(f"{key} carries {len(entries)} entries, expected {count}")
        if [e.get("axis_a") for e in entries if isinstance(e, dict)] != [f"{prefix}-{i:02d}" for i in range(1, count + 1)]:
            error(f"{key} entries must be {prefix}-01..{prefix}-{count:02d}")
        for e in entries:
            if not isinstance(e, dict):
                error(f"{key} entry is not an object")
                continue
            v = e.get("value") if isinstance(e.get("value"), dict) else {}
            for field in ("category", "name", "description", "source"):
                if not str(v.get(field, "")).strip():
                    error(f"{key} {e.get('axis_a')} missing {field}")
    dd_entries = (c_arts.get("data_dissemination") or {}).get("entries") or []
    if [e.get("axis_b") for e in dd_entries[:7] if isinstance(e, dict)] != [
            "apps/research", "apps/licenses", "apps/inference-router", "apps/scientific",
            "strata", "minio", "served-record"]:
        error("data_dissemination external stores are not the seven catalogued external_stores")
    if "organisation" in {c for e in ((c_arts.get("conceptual_data") or {}).get("entries") or [])
                          if isinstance(e, dict)
                          for c in ((e.get("value") or {}).get("contexts") or [])}:
        error("conceptual_data must not invent an organisation-context entry (ADM-C-GAP-06)")
    for path, needle in (
        ("docs/plans/architecture/data-architecture-review.md", "339 tables in 13 bounded contexts"),
        ("docs/plans/architecture/data-architecture-review.md", "253 migration files"),
        ("docs/plans/architecture/data-architecture-review.md", "1645 glossary terms"),
        ("docs/design/architecture/data-entities.json", "external_stores"),
        ("crates/store/src/migrate.rs", '"locale catalog"'),
    ):
        must_contain(read(path), needle, path)
    # ---- gaps ----
    for label, gaps, prefix, closed_ids, live_ids in (
        ("Preliminary", pp.get("gaps") or [], "ADM-P-GAP",
         ("ADM-P-GAP-01", "ADM-P-GAP-02", "ADM-P-GAP-03"),
         ("ADM-P-GAP-04", "ADM-P-GAP-05", "ADM-P-GAP-06", "ADM-P-GAP-07")),
        ("Phase C", pc.get("gaps") or [], "ADM-C-GAP",
         ("ADM-C-GAP-01", "ADM-C-GAP-02", "ADM-C-GAP-03", "ADM-C-GAP-04"),
         ("ADM-C-GAP-05", "ADM-C-GAP-06", "ADM-C-GAP-07")),
    ):
        if len(gaps) != 7 or [g.get("id") for g in gaps if isinstance(g, dict)] != [f"{prefix}-{i:02d}" for i in range(1, 8)]:
            error(f"{label} gaps must be {prefix}-01..{prefix}-07")
        for g in gaps:
            if not isinstance(g, dict):
                error(f"{label} gap is not an object")
                continue
            if g.get("scenario") != "ADMC.5":
                error(f"{label} gap {g.get('id')} scenario must be ADMC.5")
            text = str(g.get("text", ""))
            if not text.strip() or not str(g.get("source", "")).strip():
                error(f"{label} gap {g.get('id')} missing text/source")
            if g.get("id") in closed_ids and "closed 2026-12-22" not in text:
                error(f"{g.get('id')} must record closed 2026-12-22")
            if g.get("id") in live_ids and ("live-pending" not in text or "closed 2026-12-22" in text):
                error(f"{g.get('id')} must stay open — live-pending")
    def walk_forbidden_5(node, path):
        if isinstance(node, dict):
            for key, value in node.items():
                if key in ("approved_by", "approved_at", "approval_id", "content_hash") and value not in (None, "", [], {}):
                    error(f"{path}.{key} must not be set (no approval or content_hash is claimed)")
                walk_forbidden_5(value, f"{path}.{key}")
        elif isinstance(node, list):
            for idx, value in enumerate(node):
                walk_forbidden_5(value, f"{path}[{idx}]")
    walk_forbidden_5(pp, "phase_preliminary")
    walk_forbidden_5(pc, "phase_c")
    for needle in (
        "## 8. Preliminary — establishment",
        "## 9. Phase C — Data Architecture",
        "ADMC.5",
        "`conveyor-software-delivery`",
        "terminology register",
        "architecture capability project plan",
        "`conceptual_data`",
        "`logical_data`",
        "`data_dissemination`",
        "339 tables",
        "4221 columns",
        "0257_locale_catalog.sql",
        "46c16f2652",
        "closed 2026-12-22",
        "open — live-pending",
    ):
        must_contain(doc, needle, "ADM-PHASES.md")
    for tok in (want_terms + list(want_cbp) + [f"MS-{i:02d}" for i in range(1, 12)]
                + [f"WP-{i:02d}" for i in range(1, 29)]
                + [f"CD-{i:02d}" for i in range(1, 11)]
                + [f"LD-{i:02d}" for i in range(1, 13)]
                + [f"DD-{i:02d}" for i in range(1, 11)]
                + [f"ADM-P-GAP-{i:02d}" for i in range(1, 8)]
                + [f"ADM-C-GAP-{i:02d}" for i in range(1, 8)]):
        must_contain(doc, tok, "ADM-PHASES.md")
    for needle in ("Preliminary — establishment", "Phase C — Data Architecture", "conceptual_data",
                   "logical_data", "data_dissemination", "conveyor-software-delivery",
                   "ADM-P-GAP", "ADM-C-GAP"):
        must_contain(vision, needle, "ARCHITECTURE-VISION.md §8")
    for needle in ("(k.5)", "ADM-P-GAP", "ADM-C-GAP", "ADMC.5"):
        must_contain(trace, needle, "TRACEABILITY.md")
    for needle in ("ADM-P-GAP-NN", "ADM-C-GAP-NN", "49 gaps", "Preliminary terminology register",
                   "architecture capability project plan"):
        must_contain(glossary, needle, "GLOSSARY.md")
    must_contain(readme, "ADMC.5", "05-model/README.md")

    def tamper_closed_gap_p(probe):
        for g in probe["phase_preliminary"]["gaps"]:
            if g.get("id") == "ADM-P-GAP-01":
                g["text"] = g["text"].replace("closed 2026-12-22", "pending review")

    def false_closed_live_gap_p(probe):
        for g in probe["phase_preliminary"]["gaps"]:
            if g.get("id") == "ADM-P-GAP-04":
                g["text"] = "closed 2026-12-22 — terminology register type exists"

    def false_closed_live_gap_c(probe):
        for g in probe["phase_c"]["gaps"]:
            if g.get("id") == "ADM-C-GAP-05":
                g["text"] = "closed 2026-12-22 — live views approved"

    def bogus_c_type(probe):
        probe["phase_c"]["artefacts"][0]["artifact_type_key"] = "conceptual_view"

    def drop_c_entry(probe):
        probe["phase_c"]["artefacts"][0]["entries"] = probe["phase_c"]["artefacts"][0]["entries"][:-1]

    def drop_term(probe):
        probe["phase_preliminary"]["terminology_register"]["terms"] = probe["phase_preliminary"]["terminology_register"]["terms"][:-1]

    def false_approval_5(probe):
        probe["phase_preliminary"]["adm_profile"]["live_adopted"]["approved_by"] = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"

    def tampered_count(probe):
        probe["phase_c"]["measured_state"]["tables"] = 325

    def wrong_kind(probe):
        probe["phase_c"]["artefacts"][1]["artifact_kind"] = "catalog"

    def invented_quote(probe):
        probe["phase_preliminary"]["terminology_register"]["terms"][0]["quote"] = "invented definition not in any cited source"

    def wrong_profile_version(probe):
        probe["phase_preliminary"]["adm_profile"]["live_adopted"]["version"] = 4

    def drop_wp(probe):
        probe["phase_preliminary"]["capability_project_plan"]["work_packages"] = probe["phase_preliminary"]["capability_project_plan"]["work_packages"][:-1]

    def bogus_wp_title(probe):
        probe["phase_preliminary"]["capability_project_plan"]["work_packages"][0]["title"] = "invented work package"

    def wrong_context_count(probe):
        probe["phase_c"]["measured_state"]["context_table_counts"]["delivery"] = 50

    def tamper_ld10_tables(probe):
        for entry in probe["phase_c"]["artefacts"][1]["entries"]:
            if entry.get("axis_a") == "LD-10":
                entry["value"]["counts"]["tables"] = 9999

    def tamper_ld05_force_rls(probe):
        for entry in probe["phase_c"]["artefacts"][1]["entries"]:
            if entry.get("axis_a") == "LD-05":
                entry["value"]["counts"]["force_rls_tables"] = 0

    negative_fixture(tamper_closed_gap_p, "ADMC.5 Preliminary closed gap row without closed 2026-12-22")
    negative_fixture(false_closed_live_gap_p, "ADMC.5 Preliminary live-pending gap falsely closed")
    negative_fixture(false_closed_live_gap_c, "ADMC.5 Phase C live-pending gap falsely closed")
    negative_fixture(bogus_c_type, "ADMC.5 Phase C unseeded artifact_type conceptual_view")
    negative_fixture(drop_c_entry, "ADMC.5 Phase C dropped conceptual_data entry")
    negative_fixture(drop_term, "ADMC.5 Preliminary dropped terminology term")
    negative_fixture(false_approval_5, "ADMC.5 false adm_profile approval claimed")
    negative_fixture(tampered_count, "ADMC.5 tampered measured tables count")
    negative_fixture(wrong_kind, "ADMC.5 logical_data wrong artifact_kind")
    negative_fixture(invented_quote, "ADMC.5 terminology quote not in cited source")
    negative_fixture(wrong_profile_version, "ADMC.5 adm_profile version not matching receipt")
    negative_fixture(drop_wp, "ADMC.5 dropped work package from project plan")
    negative_fixture(bogus_wp_title, "ADMC.5 invented work package title")
    negative_fixture(wrong_context_count, "ADMC.5 tampered context table count")
    negative_fixture(tamper_ld10_tables, "ADMC.5 tampered LD-10 structured tables count")
    negative_fixture(tamper_ld05_force_rls, "ADMC.5 tampered LD-05 structured force_rls_tables count")

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)

if tag == "ADMC.1":
    print(
        "ok: ADMC.1 Phase D carries a populated technology baseline, technology target and "
        "technology_standards catalogue (seeded type catalog/d/hld, each entry source-grounded "
        "in its cited files) and records its gaps explicitly"
    )
elif tag == "ADMC.2":
    print(
        "ok: ADMC.2 Phase E reconciles every prior COA-N1..COA-N6 to a canonical COA-01..COA-07 "
        "or an explicit GAP (sources cited), and carries populated gap_analysis and "
        "candidate_solutions content with model-recomputed realization"
    )
elif tag == "ADMC.3":
    print(
        "ok: ADMC.3 Phase H carries change triggers, change unit CHG-01 and artefacts, and a "
        "prepared request_for_architecture (live-pending, no approval claimed); Phase A carries "
        "a prepared Statement of Architecture Work (live-pending approval, not falsely claimed), "
        "a populated stakeholder_map covering SH-01..SH-08 (explicit GAP edges) and a populated "
        "requirements_catalog (CON typed constraint, RQ types explicit GAP)"
    )
elif tag == "ADMC.4":
    print(
        "ok: ADMC.4 Phase F carries a prepared implementation_migration_plan catalogue (26 "
        "entries: evolution phases 0-4, waves 1-4, measured migration files and the plateau "
        "roadmap) with highest committed migration 0257 measured at HEAD 46c16f2652; Phase G carries a "
        "prepared compliance_review catalogue (13 entries: six compliance levels, review/waiver/"
        "PDCA calendar, Phase-G gate refusals, adopted governance baseline, prepared #3185 live "
        "acts and contract chain); gaps are closed or live-pending with no approval or live "
        "review claimed"
    )
else:
    print(
        "ok: ADMC.5 Preliminary cites the live-adopted conveyor-software-delivery v3 adm_profile "
        "from the read-only receipt, carries a 34-term source-quoted terminology register and an "
        "architecture capability project plan from PROGRAMME.md (5 projects, 11 milestones, 28 "
        "work packages); Phase C carries prepared conceptual_data (10), logical_data (12) and "
        "data_dissemination (10) diagram views under the seeded c/hld types with the measured "
        "committed-HEAD state (339 tables, 13 contexts, 4221 columns, 1645 glossary terms, 253 "
        "migration files ending 0257); gaps are closed or live-pending with no live row, profile "
        "row or approval claimed"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  ADMC.1 | ADMC.2 | ADMC.3 | ADMC.4 | ADMC.5) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/adm_phase_coverage.sh ADMC.1|ADMC.2|ADMC.3|ADMC.4|ADMC.5" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "adm_phase_coverage: FAIL" >&2
  exit 1
fi
