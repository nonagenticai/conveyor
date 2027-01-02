#!/usr/bin/env python3
"""Offline checker for the ADM phase coverage content (#3157; stdlib only; no network, no DB).

Usage: python3 05-model/check_adm_phases.py [ADM-PHASE-ARTEFACTS.json]

Checks the authored Phase D / E / F / G / H / A / B package content in
`05-model/ADM-PHASE-ARTEFACTS.json` and `05-model/ADM-PHASES.md`:
  * Phase D (ADMC.1): a technology baseline and technology target (non-empty, indexed) whose
    ArchiMate kinds are the profile's four Technology kinds; a populated `technology_standards`
    catalogue artefact (non-empty entries, catalog, phase d, plateau hld) bound to the seeded
    standard in `crates/store/src/architecture.rs` (`seed_standard_tx`). Each baseline, target
    and standards entry is grounded in its OWN cited source paths: every cited path exists, every
    version token the entry names occurs in a cited file, and a named item occurs in a cited
    file; the repository manifests are also cross-checked (Rust 1.101.0, axum 0.8.9, tokio
    1.53.3, sqlx 0.9.0, rmcp 3.9.0, leptos 0.9.0-rc2, utoipa 6.0.0, pulldown-cmark 0.13.6,
    pgvector/pgvector:0.8.7-pg19, edoburu/pgbouncer:v1.26.1-p0, redis 8.10.1-alpine,
    cargo-leptos 0.3.11, wasm-bindgen 0.2.130, bevy_ecs 0.20.1).
  * Phase E (ADMC.2): one reconciliation mapping every prior COA-N1..COA-N6 to a canonical
    COA-01..COA-07 id or an explicit GAP (all six prior ids, source-cited); a populated
    `gap_analysis` matrix (non-empty, matrix, phase e, plateau hld); a populated
    `candidate_solutions` catalogue (non-empty, catalog, phase e, plateau hld) whose realizing
    capabilities and goals are recomputed from the DRAFT model edges.
  * Phase H (ADMC.3): change triggers (non-empty), change unit CHG-01, populated
    `architecture_change_request` and `architecture_requirement` artefacts, and a prepared
    `request_for_architecture` contract (draft/prepared only, live-pending, no approval value
    or approval timestamp claimed; the contract kind exists in migrations/0054_architecture.sql).
  * Phase A (ADMC.3): a prepared Statement of Architecture Work (`statement_of_architecture_work`
    contract, prepared / live-pending approval, no approval claimed); a populated
    `stakeholder_map` matrix covering every SH-01..SH-08 entry, each explicitly GAP where no
    source states a pair (11 authored influence edges to goals); a populated `requirements_catalog`
    (CON is type `constraint`; an RQ without a source-assigned type stays explicit GAP; 8 authored constraint edges).
  * Phase F (ADMC.4): a prepared `implementation_migration_plan` catalogue (seeded type
    catalog/f/hld) with 26 entries: evolution phases 0–4 (`IMP-00..IMP-04`), waves 1–4
    (`WAVE-1..WAVE-4`), measured migration files (`MIG-01..MIG-08`) and plateau roadmap entries
    (`PL-01..PL-09`), each entry grounded in its cited source; the measured migration state
    (highest committed migration file at HEAD ab804c052d, migrate.rs vector pin, renumbered landed
    ids) and the phase-F delivery_contract gate.
  * Phase G (ADMC.4): a prepared `compliance_review` catalogue (seeded type catalog/g/hld) with 13
    entries: the six COMPLIANCE_LEVELS (CR-01..CR-06), the compliance review record (CR-07), the
    waiver record (CR-08), the PDCA review calendar (CR-09), the Phase-G design gate refusals
    (CR-10, including architecture_soi_missing, architecture_review_missing and
    architecture_artifact_model_stale), the adopted governance baseline (CR-11), the prepared PT-2
    live acts (CR-12, matching evidence.json) and the contract chain (CR-13); no live review,
    waiver or approval is claimed.
  * Phase B (ADMC.6): populated `business_capability_map` diagram artefact (seeded type diagram/b/hld,
    mandatory; 24 active capabilities C-01..C-24, C-11 included, grounded in
    BUSINESS-ARCHITECTURE.md §4, §6, §7, BUSINESS-VIEWPOINTS.md and the DRAFT CONVEYOR-STRATEGY model),
    the optional Business-layer view bindings `business_footprint` (two views), `functional_decomposition`
    and `value_stream_stages`, the optional notation keys `business_use_case` and `process_flow` recorded
    as GAP/not-authored, and gaps `ADM-B-GAP-01..04`; no live artefact row or approval is claimed.
  * Preliminary (ADMC.5): the tailored `adm_profile` content — the live adopted profile
    `conveyor-software-delivery` v3 cited from the read-only receipt (key, name, id, version,
    status, adopted_at, board_decision_id, phase_set preliminary–h, the four contract kinds, the
    artifact_requirements) checked field-by-field against the receipt, the adm_profile schema
    from migrations/0054, the 36-row receipt vs 64-row seeded standard (47 before migration
    0286's 17 rows), and the per-phase
    receipt requirement vs seeded mandatory set comparison; the terminology register (34 terms
    TERM-01..TERM-34, each with a definition and a verbatim quote found in its cited committed
    source; by owner decision 2026-12-23 the seeded type terminology_register exists locally in
    migration 0286 / seed_standard_tx, live artefact row live-pending); the architecture capability
    project plan (5 ARCH projects, 11 milestones MS-01..MS-11, 28 work packages WP-01..WP-28,
    6 roles, 2 capabilities and 6 foundations grounded in PROGRAMME.md, the preliminary-phase
    assessment and the roles document; the seeded type project_plan exists locally in migration
    0286 / seed_standard_tx, live artefact row live-pending); the three seeded mandatory Preliminary artefacts `principles_catalog`,
    `principle_derivation` and `principle_realization` (33 AP-01..AP-33 entries each, grounded in
    the PF-1 v5 catalogue snapshot and the P0 preliminary derivation/realization views); served
    from the snapshot, no live row claimed.
  * Phase C (ADMC.5): the measured committed-HEAD state (423 tables, 13 contexts, 5304 columns,
    28 core entities, 2022 glossary terms, 14 tenancy_allowlist, 409 force-RLS, 1130 FK
    relationships on 384 entities, lifecycle 263/149/11, 335 committed migration files ending 0349,
    migrate.rs pin 349, HEAD ab804c052d) and three prepared diagram artefacts under the seeded
    c/hld types `conceptual_data` (10 entries CD-01..CD-10), `logical_data` (12 entries
    LD-01..LD-12) and `data_dissemination` (10 entries DD-01..DD-10: 7 external stores + 3
    rules), each entry source-grounded; plus the seeded mandatory `data_entity_catalog` catalogue
    (13 bounded-context entries with pinned table counts and core entities); no live artefact row,
    count or approval is invented.
  * every seeded mandatory artifact_type key from `seed_standard_tx` is covered by a prepared
    artefact inside the key's own phase that passes `check_artefact`, or by a structured
    ADM-<phase letter>-GAP-NN gap row naming the key as a backticked token or `key` field
    (fail closed naming the key).
  * every `source` value resolves to an existing repository/package path token; the DRAFT
    Motivation/Strategy model is at 143 elements / 270 relationships / 4 views (checked in the
    file and in every prose count string in the JSON and markdown, so stale 267/217 counts are
    refused); the markdown page has the ten required sections, the scenario ids and every authored id; valid
    AP-01..AP-33 principle citations are allowed, while retired P1..P11 / DP-n / PR-nn ids and
    out-of-range AP ids are refused (the tranche-17 WBS ids P1.M1.1 etc. are not principle ids).

Scope: package-content structure and source grounding only; not a live publish, render, hash
or DB check.
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_JSON = HERE / "ADM-PHASE-ARTEFACTS.json"
DEFAULT_DOC = HERE / "ADM-PHASES.md"
ROOT = HERE.parents[2]
PKG = HERE.parent
MODEL_REL = "docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json"
STORE_REL = "crates/store/src/architecture.rs"
MIGRATION_REL = "migrations/0054_architecture.sql"
PROFILE_REL = "crates/domain/src/profile/archimate.rs"
ANALYSIS_REL = "docs/conveyor-strategy-architecture-2026-12-19/01-prior/02-strategy-motivation-analysis.md"
MIGRATE_REL = "crates/store/src/migrate.rs"
DATA_ENTITIES_REL = "docs/design/architecture/data-entities.json"
DOMAIN_ARCH_REL = "crates/domain/src/architecture.rs"
ACT_ARCH_REL = "crates/actions/src/architecture.rs"
SNAPSHOT_REL = "crates/store/src/snapshot.rs"
GOV_REL = "docs/plans/architecture/preliminary/governance-baseline.md"
PLATEAU_REL = "docs/plans/architecture/plateau-plan.md"
EVID_DIR = "docs/evidence/architecture-buildout/phase-g-compliance-coverage/"
EVID_JSON_REL = EVID_DIR + "evidence.json"
COMPLIANCE_LEVELS = ["irrelevant", "consistent", "compliant", "conformant", "fully_conformant", "non_conformant"]
F_PHASE_IDS = [f"IMP-{i:02d}" for i in range(0, 5)]
F_WAVE_IDS = [f"WAVE-{i}" for i in range(1, 5)]
F_MIGRATION_IDS = [f"MIG-{i:02d}" for i in range(1, 9)]
F_PLATEAU_IDS = [f"PL-{i:02d}" for i in range(1, 10)]
F_ENTRY_IDS = F_PHASE_IDS + F_WAVE_IDS + F_MIGRATION_IDS + F_PLATEAU_IDS
G_ENTRY_IDS = [f"CR-{i:02d}" for i in range(1, 14)]
F_CATEGORIES = {"evolution_phase", "wave", "migration", "plateau"}
G_CATEGORIES = {"compliance_level", "review_record", "waiver", "review_calendar", "gate_refusals",
                "governance_baseline", "prepared_live_acts", "contract_chain"}
P_TERM_IDS = [f"TERM-{i:02d}" for i in range(1, 35)]
P_PROJECT_IDS = ["ARCH-PRELIM", "ARCH-PRINCIPLES", "ARCH-DATA", "ARCH-MODEL", "ARCH-BIZ"]
P_MILESTONE_IDS = [f"MS-{i:02d}" for i in range(1, 12)]
P_WP_IDS = [f"WP-{i:02d}" for i in range(1, 29)]
P_GAP_IDS = [f"ADM-P-GAP-{i:02d}" for i in range(1, 8)]
P_PROJECT_COUNTS = {"ARCH-PRELIM": (2, 6), "ARCH-PRINCIPLES": (2, 3), "ARCH-DATA": (2, 5),
                    "ARCH-MODEL": (3, 7), "ARCH-BIZ": (2, 7)}
P_ROLE_KEYS = ["strategic_architect", "enterprise_architect", "programme_architect",
               "solution_architect", "domain_architect", "system_architect"]
P_ROLES_REL = "docs/plans/architecture/architecture-roles-and-capabilities.md"
P_ASSESS_REL = "docs/plans/architecture/preliminary/preliminary-phase-assessment.md"
P_PROGRAMME_REL = "docs/plans/architecture-buildout/PROGRAMME.md"
P_TAXONOMY_REL = "docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md"
P_RECEIPT_REL = "docs/evidence/t9-live/architecture-reads-20261210T194140Z.json"
P_LIVE_PROFILE = {
    "key": "conveyor-software-delivery",
    "id": "01a1f2c1-14c1-74c5-a078-eef117c4f82c",
    "version": 3,
    "status": "adopted",
    "phase_set": ["preliminary", "a", "b", "c", "d", "e", "f", "g", "h"],
    "contract_kinds": {"a": "statement_of_architecture_work", "f": "delivery_contract",
                       "g": "statement_of_intent", "h": "request_for_architecture"},
}
P_LIVE_ARTIFACT_REQUIREMENTS = {
    "a": {"psa": ["stakeholder_map", "driver_goal_objective", "requirements_catalog", "solution_concept"]},
    "b": {"hld": ["business_capability_map"]},
    "c": {"hld": ["data_entity_catalog"]},
    "d": {"hld": ["technology_standards"]},
    "preliminary": {"psa": ["principles_catalog", "principle_derivation", "principle_realization"]},
}
P_PHASE_PLATEAU = [("preliminary", "psa"), ("a", "psa"), ("b", "hld"), ("c", "hld"), ("d", "hld"),
                   ("e", "hld"), ("f", "hld"), ("g", "hld"), ("h", "hld")]
C_ARTEFACT_KEYS = ["conceptual_data", "logical_data", "data_dissemination"]
C_ENTRY_COUNTS = {"conceptual_data": 10, "logical_data": 12, "data_dissemination": 10}
C_PREFIX = {"conceptual_data": "CD", "logical_data": "LD", "data_dissemination": "DD"}
C_MANDATORY_KEY = "data_entity_catalog"
C_EXPECTED_ARTEFACT_KEYS = C_ARTEFACT_KEYS + [C_MANDATORY_KEY]
C_CONTEXT_ORDER = ["spine", "architecture", "delivery", "organisation", "work", "knowledge",
                   "inference", "benefits", "kata", "operations", "benchmark", "eval", "licensing"]
C_GAP_IDS = [f"ADM-C-GAP-{i:02d}" for i in range(1, 8)]
B_ARTEFACT_KEYS = ["business_capability_map", "business_footprint",
                   "functional_decomposition", "value_stream_stages"]
B_OPTIONAL_VIEW_KEYS = ["business_footprint", "functional_decomposition", "value_stream_stages"]
B_ACTIVE_CAPABILITIES = [f"C-{i:02d}" for i in range(1, 25)]
B_NOTATION_KEYS = ["business_use_case", "process_flow"]
B_GAP_IDS = [f"ADM-B-GAP-{i:02d}" for i in range(1, 5)]
B_MODEL_REL = "docs/architecture/conveyor-strategy/models/business_hld.archimate.json"
P_ARTEFACT_KEYS = ["principles_catalog", "principle_derivation", "principle_realization"]
P_PRINCIPLES_SNAPSHOT_REL = "docs/architecture/principles/catalogue.v5.json"
P_P0_MODEL_REL = "docs/architecture/p0/models/preliminary_psa.archimate.json"
MODEL_COUNT_ALLOWED = {(143, 270, 4), (37, 17, 3), (164, 318, 5), (173, 336, 5)}
MODEL_COUNT_PROSE_RE = re.compile(
    r"(\d+)\s+elements\s*[/,]\s*(\d+)\s+relationships\s*[/,]\s*(\d+)\s+views"
)
C_MEASURED = {
    "tables": 423, "contexts": 13, "columns": 5304, "core_entities": 28, "glossary_terms": 2022,
    "tenancy_allowlist": 14, "force_rls_tables": 409, "fk_relationships": 1130,
    "entities_with_fk": 384, "external_stores": 7, "committed_migration_files": 335,
    "highest_version": 349, "migrate_rs_pin": 349,
}
C_CONTEXT_COUNTS = {"delivery": 58, "spine": 47, "work": 88, "knowledge": 99, "architecture": 39,
                    "inference": 29, "organisation": 21, "eval": 12, "operations": 10, "kata": 7,
                    "benefits": 6, "benchmark": 4, "licensing": 3}
C_LIFECYCLE = {"mutable": 263, "append_only": 149, "configuration": 11}
C_CLASSIFICATION = {"internal": 297, "confidential": 113, "restricted": 12, "public": 1}
C_RETENTION = {"tenant_lifetime": 309, "permanent": 100, "operational": 12, "snapshot_window": 2}
C_EXTERNAL_STORE_NAMES = ["apps/research", "apps/licenses", "apps/inference-router",
                          "apps/scientific", "strata", "minio", "served-record"]
C_REVIEW_REL = "docs/plans/architecture/data-architecture-review.md"
C_DARCH_REL = "docs/design/architecture/data-architecture.md"
PHASE_G_REFUSALS = [
    "architecture_contract_missing", "architecture_review_missing",
    "architecture_review_non_conformant", "architecture_soi_missing",
    "architecture_artifact_missing", "architecture_contract_not_live",
    "architecture_artifact_model_stale",
]
FORBIDDEN_LIVE_KEYS = ("approved_by", "approved_at", "approval_id", "content_hash")

PATH_PART_RE = re.compile(
    r"(?:(?:docs|scripts|crates|apps|migrations|\.github)/[A-Za-z0-9_./-]+"
    r"|Dockerfile"
    r"|[A-Za-z0-9_.-]+\.(?:toml|yaml|yml|md|json|sql))"
)
LEGACY_PRINCIPLE_RE = re.compile(r"\b(P(?:[1-9]|1[01])|DP-\d+|PR-\d\d)\b")
AP_PRINCIPLE_RE = re.compile(r"\bAP-(\d{2})\b")
VERSION_VALUE_RE = re.compile(
    r"(?<![\w.])v?\d+\.\d+\.\d+(?:[-+][A-Za-z0-9][A-Za-z0-9.-]*)?|(?<![\w.])version_\d+"
)
NAME_WORD_RE = re.compile(r"[A-Za-z][A-Za-z0-9_.+-]{2,}")
GENERIC_WORDS = {
    "the", "and", "for", "with", "only", "from", "into", "under", "over", "per", "not", "no",
    "via", "one", "two", "three", "applied", "repository", "database", "record", "runtime",
    "toolchain", "service", "services", "client", "binary", "binaries", "bundle", "target",
    "entry", "entries", "standard", "version", "phase", "plateau", "catalog", "profile", "model",
    "layer", "on", "in", "of", "to", "by", "as", "is", "at", "server", "tool", "boundary",
    "storage", "session", "path", "section", "value", "status", "package", "content", "draft",
    "prepared", "live-pending", "source", "local", "proof", "environment", "single", "schema",
    "table", "migration", "migrations", "set", "file", "files", "based", "current", "baseline",
    "item", "row", "rows", "type", "slim", "multi-stage", "image", "port", "surface", "records",
    "auxiliary", "workspace", "protocol", "pinned", "using", "used", "that", "this", "its",
    "are", "was", "has", "have", "can", "may", "new", "all", "any", "but", "or", "an", "if",
    "it", "phase", "hld", "psa", "csr", "wasm", "of", "the", "a", "d", "on", "no", "not",
    "conveyor", "conveyor's", "nonagentic", "own",
}
TECH_KINDS = {"node", "system_software", "technology_service", "artifact"}
CANONICAL_COAS = [f"COA-{i:02d}" for i in range(1, 8)]
PRIOR_COAS = [f"COA-N{i}" for i in range(1, 7)]
SH_IDS = [f"SH-{i:02d}" for i in range(1, 9)]
RQ_IDS = [f"RQ-{i:02d}" for i in range(1, 15)]
CON_IDS = [f"CON-{i:02d}" for i in range(1, 9)]
GAP_IDS_E = [f"G-{i:02d}" for i in range(1, 13)]
DOC_SECTIONS = [
    "## 1. Phase D — Technology Architecture",
    "## 2. Phase E — Opportunities and Solutions",
    "## 3. Phase H — Architecture Change Management",
    "## 4. Phase A — Architecture Vision",
    "## 5. Gap register and verification",
    "## 6. Phase F — Migration Planning",
    "## 7. Phase G — Implementation Governance",
    "## 8. Preliminary — establishment",
    "## 9. Phase C — Data Architecture",
    "## 10. Phase B — Business Architecture",
]

VERSION_GROUNDING = [
    ("rust-toolchain.toml", "1.101.0"),
    ("Cargo.toml", "0.8.9"),
    ("Cargo.toml", "1.53.3"),
    ("Cargo.toml", "0.9.0"),
    ("Cargo.toml", "3.9.0"),
    ("Cargo.toml", "0.9.0-rc2"),
    ("Cargo.toml", "6.0.0"),
    ("Cargo.toml", "0.13.6"),
    ("compose.yaml", "0.8.7-pg19"),
    ("compose.yaml", "v1.26.1-p0"),
    ("compose.yaml", "8.10.1-alpine"),
    ("Dockerfile", "0.3.11"),
    ("Dockerfile", "0.2.130"),
    ("Dockerfile", "version_123"),
    ("crates/walk-world/Cargo.toml", "0.20.1"),
    ("docs/decisions/0027-bevy-game-ui.md", "Bevy-only"),
    ("migrations/README.md", "expand/contract"),
    ("crates/domain/src/profile/archimate.rs", "plateau"),
]


def read_text(path: Path, errors: list[str], label: str) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"cannot read {label}: {exc}")
        return ""


def resolve_source(value: str) -> bool:
    path_parts = []
    for match in PATH_PART_RE.finditer(value):
        part = match.group(0).rstrip(".,;:")
        part = re.sub(r":\d+.*$", "", part)
        path_parts.append(part)
    return bool(path_parts) and all((ROOT / part).exists() for part in path_parts)


def check_sources(node, errors: list[str], where: str = "payload") -> None:
    if isinstance(node, dict):
        for key, value in node.items():
            if key == "source" and isinstance(value, str):
                if not value.strip():
                    errors.append(f"{where}.source is empty")
                elif not resolve_source(value):
                    errors.append(f"{where}.source does not resolve to a repository/package file: {value[:140]!r}")
            check_sources(value, errors, f"{where}.{key}")
    elif isinstance(node, list):
        for i, item in enumerate(node):
            check_sources(item, errors, f"{where}[{i}]")


def cited_paths(value: str) -> list[str]:
    out: list[str] = []
    for match in PATH_PART_RE.finditer(value or ""):
        part = match.group(0).rstrip(".,;:")
        part = re.sub(r":\d+.*$", "", part)
        if part and part not in out:
            out.append(part)
    return out


def file_texts(paths: list[str], errors: list[str], label: str) -> list[tuple[str, str]]:
    texts: list[tuple[str, str]] = []
    for path in paths:
        target = ROOT / path
        if not target.is_file():
            errors.append(f"{label}: cited source path {path} is not a file")
            continue
        try:
            texts.append((path, target.read_text(encoding="utf-8", errors="replace")))
        except OSError as exc:
            errors.append(f"{label}: cited source path {path} is unreadable: {exc}")
    return texts


def _name_words(text: str) -> list[str]:
    words: list[str] = []
    for word in NAME_WORD_RE.findall(text or ""):
        low = word.lower()
        if low in GENERIC_WORDS or low in words:
            continue
        words.append(low)
    return words


def check_grounding(source: str, name_text: str, value_text: str, label: str, errors: list[str]) -> None:
    """The entry's cited paths must exist and state its version tokens and named item."""
    paths = cited_paths(source)
    if not paths:
        errors.append(f"{label}: source names no repository/package path")
        return
    texts = file_texts(paths, errors, label)
    if not texts:
        return
    for version_value in sorted(set(VERSION_VALUE_RE.findall(f"{name_text or ''} {value_text or ''}"))):
        if not any(version_value in content for _path, content in texts):
            errors.append(f"{label}: version token {version_value!r} does not occur in its cited source {paths}")
    words = _name_words(name_text)
    if not words:
        words = _name_words(value_text)
    missing = [word for word in words if not any(word in content.lower() for _path, content in texts)]
    if words and missing:
        errors.append(f"{label}: named item is not stated in its cited source {paths} (missing {missing[:8]})")


def principle_violations(text: str) -> list[str]:
    # Tranche-17 WBS ids such as P1.M1.1 and "P1 findings" (a T9 finding priority label)
    # are not legacy principle ids.
    text = re.sub(r"\bP[1-5]\.M\d\.\d\b", " ", text)
    text = re.sub(r"\bP[1-5] findings\b", " ", text)
    hits = [m.group(0) for m in LEGACY_PRINCIPLE_RE.finditer(text)]
    for match in AP_PRINCIPLE_RE.finditer(text):
        number = int(match.group(1))
        if number < 1 or number > 33:
            hits.append(match.group(0))
    return hits


def load_seed_standard(errors: list[str]) -> dict[str, tuple[str, str, str, str, bool]]:
    text = read_text(ROOT / STORE_REL, errors, STORE_REL)
    header = re.search(
        r"let rows: \[[^\]]*; (\d+)\] = \[",
        text,
    )
    if not header:
        errors.append(f"{STORE_REL}: seed_standard_tx row array not found")
        return {}
    segment = text[header.end():].split("];", 1)[0]
    rows = re.findall(
        r'\(\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*(true|false),?\s*'
        r'(?:None|Some\("[^"]*"\))?\s*,?\s*\)',
        segment,
    )
    standard = {key: (name, kind, phase, plateau, mandatory == "true") for key, name, kind, phase, plateau, mandatory in rows}
    # 47 rows before migration 0286's 17 diagram / Preliminary rows (2026-12-23) = 64.
    if len(standard) != 64:
        errors.append(f"{STORE_REL}: parsed {len(standard)} seeded artefact types, expected 64")
    return standard


def load_contract_kinds(errors: list[str]) -> set[str]:
    text = read_text(ROOT / MIGRATION_REL, errors, MIGRATION_REL)
    match = re.search(r"kind\s+text\s+NOT NULL CHECK \(kind IN \((.*?)\)\)", text, re.S)
    if not match:
        errors.append(f"{MIGRATION_REL}: architecture_contract kind CHECK not found")
        return set()
    return set(re.findall(r"'([a-z_]+)'", match.group(1)))


def load_profile(errors: list[str]) -> tuple[dict[str, str], dict[str, str]]:
    text = read_text(ROOT / PROFILE_REL, errors, PROFILE_REL)
    try:
        el_block = text.split("pub static ELEMENT_KINDS", 1)[1].split("];", 1)[0]
        rel_block = text.split("pub static RELATIONSHIP_KINDS", 1)[1].split("];", 1)[0]
    except IndexError:
        errors.append(f"{PROFILE_REL}: ELEMENT_KINDS / RELATIONSHIP_KINDS not found")
        return {}, {}
    els = dict(re.findall(r'kind:\s*"([a-z_]+)",\s*layer:\s*Some\(Layer::([A-Za-z]+)\)', el_block))
    rels = dict(re.findall(r'kind:\s*"([a-z_]+)",\s*rule:\s*RelationshipRule::([A-Za-z]+)', rel_block))
    if len(els) != 61 or len(rels) != 11:
        errors.append(f"{PROFILE_REL}: profile parsed {len(els)} kinds / {len(rels)} relationship kinds, expected 61 / 11")
    return els, rels


def load_compliance_levels(errors: list[str]) -> list[str]:
    text = read_text(ROOT / DOMAIN_ARCH_REL, errors, DOMAIN_ARCH_REL)
    try:
        block = text.split("pub const COMPLIANCE_LEVELS", 1)[1].split("];", 1)[0]
    except IndexError:
        errors.append(f"{DOMAIN_ARCH_REL}: COMPLIANCE_LEVELS not found")
        return []
    levels = re.findall(r'"([a-z_]+)"', block)
    if sorted(levels) != sorted(COMPLIANCE_LEVELS):
        errors.append(f"{DOMAIN_ARCH_REL}: COMPLIANCE_LEVELS parsed {levels}, expected {COMPLIANCE_LEVELS}")
    return levels


def forbidden_live_keys(node, label: str, errors: list[str]) -> None:
    """No prepared payload may carry an approval/hash key with a value."""
    if isinstance(node, dict):
        for key, value in node.items():
            if key in FORBIDDEN_LIVE_KEYS and value not in (None, "", [], {}):
                errors.append(f"{label}: forbidden live/approval key {key!r} is set")
            forbidden_live_keys(value, label, errors)
    elif isinstance(node, list):
        for item in node:
            forbidden_live_keys(item, label, errors)


def check_entry_grounding(entry, label: str, errors: list[str]) -> None:
    value = entry.get("value") if isinstance(entry, dict) and isinstance(entry.get("value"), dict) else {}
    source = value.get("source")
    name = value.get("name")
    if isinstance(source, str) and source.strip():
        check_grounding(source, str(name or ""), str(value.get("description", "")), label, errors)


def check_artefact(art, label, standard, errors, allow_non_mandatory=False):
    """Validate one prepared artefact against the seeded standard; return its entries."""
    if not isinstance(art, dict):
        errors.append(f"{label}: artefact is not an object")
        return []
    key = art.get("artifact_type_key")
    if key not in standard:
        errors.append(f"{label}: artifact_type_key {key!r} is not in the seeded standard")
        return art.get("entries", []) if isinstance(art.get("entries"), list) else []
    name, kind, phase, plateau, mandatory = standard[key]
    for field, want in (("artifact_kind", kind), ("phase_code", phase), ("plateau", plateau)):
        if art.get(field) != want:
            errors.append(f"{label}: {field} is {art.get(field)!r}, seeded standard says {want!r} for {key}")
    if not mandatory and not allow_non_mandatory:
        errors.append(f"{label}: {key} is not mandatory in the seeded standard")
    for field in ("title", "purpose", "scope", "status"):
        if not isinstance(art.get(field), str) or not art[field].strip():
            errors.append(f"{label}: missing {field}")
    if not isinstance(art.get("stakeholders"), list) or not art["stakeholders"]:
        errors.append(f"{label}: missing stakeholders")
    status = str(art.get("status", "")).lower()
    if not status.startswith("draft") or "prepared" not in status:
        errors.append(f"{label}: status must be draft/prepared package content, got {art.get('status')!r}")
    entries = art.get("entries")
    if not isinstance(entries, list) or not entries:
        errors.append(f"{label}: entries must be a non-empty list")
        return []
    seen = set()
    for i, entry in enumerate(entries):
        if not isinstance(entry, dict):
            errors.append(f"{label}: entry[{i}] is not an object")
            continue
        axis_a = entry.get("axis_a")
        axis_b = entry.get("axis_b")
        if not isinstance(axis_a, str) or not axis_a.strip():
            errors.append(f"{label}: entry[{i}] missing axis_a")
            continue
        if axis_a in seen:
            errors.append(f"{label}: duplicate axis_a {axis_a!r}")
        seen.add(axis_a)
        if not isinstance(axis_b, str):
            errors.append(f"{label}: {axis_a} axis_b must be a string")
        elif kind == "catalog" and axis_b != "":
            errors.append(f"{label}: catalog entry {axis_a} must have empty axis_b, got {axis_b!r}")
        elif kind == "matrix" and not axis_b.strip():
            errors.append(f"{label}: matrix entry {axis_a} must name its second axis (axis_b)")
        value = entry.get("value")
        if not isinstance(value, dict) or not value:
            errors.append(f"{label}: {axis_a} missing value object")
        elif not isinstance(value.get("source"), str) or not value["source"].strip():
            errors.append(f"{label}: {axis_a} missing value.source")
    return entries


def no_live_claim(text: str) -> bool:
    low = text.lower()
    return "live" not in low and "approved" not in low


def check_contract(contract, label, kind_want, phase_want, kinds, errors, extra_required=("body",)):
    if not isinstance(contract, dict):
        errors.append(f"{label}: contract is not an object")
        return
    kind = contract.get("kind")
    if kind != kind_want:
        errors.append(f"{label}: kind is {kind!r}, expected {kind_want!r}")
    if kind not in kinds:
        errors.append(f"{label}: contract kind {kind!r} is not in {MIGRATION_REL}")
    if contract.get("phase_code") != phase_want:
        errors.append(f"{label}: phase_code is {contract.get('phase_code')!r}, expected {phase_want!r}")
    status = str(contract.get("status", ""))
    low = status.lower()
    if not (low.startswith("draft") or low.startswith("prepared")):
        errors.append(f"{label}: status must be draft/prepared, got {status!r}")
    if any(word in low for word in ("live", "approved")) and "not live" not in low and "live-pending" not in low:
        errors.append(f"{label}: status falsely claims live/approved: {status!r}")
    approval = str(contract.get("approval", ""))
    if "live-pending" not in approval.lower():
        errors.append(f"{label}: approval marker must state live-pending")
    if "not claimed" not in approval.lower() and "no approval" not in approval.lower():
        errors.append(f"{label}: approval marker must state no approval is claimed")
    for forbidden in ("approved_by", "approval_id", "approved_at"):
        if contract.get(forbidden):
            errors.append(f"{label}: {forbidden} must not be set (no approval is claimed)")
    for field in extra_required:
        if field not in contract or not contract.get(field):
            errors.append(f"{label}: missing {field}")
    for field in ("title", "source"):
        if not isinstance(contract.get(field), str) or not contract[field].strip():
            errors.append(f"{label}: missing {field}")


def coa_model_edges(model, errors):
    el_kind = {e.get("key"): e.get("kind") for e in model.get("elements", []) if isinstance(e, dict)}
    el_id = {}
    for e in model.get("elements", []):
        if not isinstance(e, dict):
            continue
        meta = e.get("meta") or {}
        raw = meta.get("id") or str(e.get("key", "")).upper()
        el_id[e.get("key")] = str(raw)
    caps: dict[str, set[str]] = {c.lower(): set() for c in CANONICAL_COAS}
    goals: dict[str, set[str]] = {c.lower(): set() for c in CANONICAL_COAS}
    for r in model.get("relationships", []):
        if not isinstance(r, dict) or r.get("kind") != "realization":
            continue
        src, tgt = r.get("source"), r.get("target")
        if el_kind.get(tgt) == "course_of_action" and el_kind.get(src) == "capability":
            key = str(tgt)
            if key in caps:
                caps[key].add(el_id.get(src, str(src).upper()))
            else:
                errors.append(f"model has a capability generalization edge to unknown COA {tgt!r}")
        if el_kind.get(src) == "course_of_action" and el_kind.get(tgt) == "goal":
            key = str(src)
            if key in goals:
                goals[key].add(el_id.get(tgt, str(tgt).upper()))
            else:
                errors.append(f"model has a realization edge from unknown COA {src!r}")
    return caps, goals


def load_catalogue_measurements(errors: list[str]) -> dict | None:
    """Recompute the measured data-architecture state from the committed catalogue."""
    text = read_text(ROOT / DATA_ENTITIES_REL, errors, DATA_ENTITIES_REL)
    if not text:
        return None
    try:
        cat = json.loads(text)
    except json.JSONDecodeError as exc:
        errors.append(f"{DATA_ENTITIES_REL}: invalid JSON: {exc}")
        return None
    entities = cat.get("entities")
    if not isinstance(entities, list) or not entities:
        errors.append(f"{DATA_ENTITIES_REL}: missing entities list")
        return None
    context_counts: dict[str, int] = {str(c): 0 for c in (cat.get("contexts") or {})}
    core_by_context: dict[str, list[str]] = {str(c): [] for c in (cat.get("contexts") or {})}
    lifecycle = {"mutable": 0, "append_only": 0, "configuration": 0}
    classifications = {"internal": 0, "confidential": 0, "restricted": 0, "public": 0}
    retentions = {"tenant_lifetime": 0, "permanent": 0, "operational": 0, "snapshot_window": 0}
    columns = core = fk = with_fk = force = 0
    for entity in entities:
        if not isinstance(entity, dict):
            errors.append(f"{DATA_ENTITIES_REL}: non-object entity")
            continue
        ctx = str(entity.get("context"))
        context_counts[ctx] = context_counts.get(ctx, 0) + 1
        cols = entity.get("columns") or []
        columns += len(cols) if isinstance(cols, list) else 0
        if entity.get("core"):
            core += 1
            core_by_context.setdefault(ctx, []).append(str(entity.get("table")))
        rels = entity.get("relationships") or []
        if isinstance(rels, list) and rels:
            with_fk += 1
            fk += len(rels)
        tenancy = entity.get("tenancy")
        if tenancy == "force":
            force += 1
        elif tenancy != "none":
            errors.append(f"{DATA_ENTITIES_REL}: entity {entity.get('table')!r} tenancy {tenancy!r} is not force/none")
        lc = str(entity.get("lifecycle_class", "")).replace("-", "_")
        if lc in lifecycle:
            lifecycle[lc] += 1
        else:
            errors.append(f"{DATA_ENTITIES_REL}: entity {entity.get('table')!r} unknown lifecycle_class {entity.get('lifecycle_class')!r}")
        cl = str(entity.get("classification", ""))
        if cl in classifications:
            classifications[cl] += 1
        else:
            errors.append(f"{DATA_ENTITIES_REL}: entity {entity.get('table')!r} unknown classification {cl!r}")
        rt = str(entity.get("retention_class", "")).replace("-", "_")
        if rt in retentions:
            retentions[rt] += 1
        else:
            errors.append(f"{DATA_ENTITIES_REL}: entity {entity.get('table')!r} unknown retention_class {entity.get('retention_class')!r}")
    return {
        "tables": len(entities),
        "contexts": len(cat.get("contexts") or {}),
        "columns": columns,
        "core_entities": core,
        "glossary_terms": len(cat.get("glossary") or {}),
        "tenancy_allowlist": len(cat.get("tenancy_allowlist") or {}),
        "force_rls_tables": force,
        "fk_relationships": fk,
        "entities_with_fk": with_fk,
        "external_stores": len(cat.get("external_stores") or []),
        "context_table_counts": context_counts,
        "core_entities_by_context": {k: sorted(v) for k, v in core_by_context.items()},
        "lifecycle": lifecycle,
        "classification_counts": classifications,
        "retention_counts": retentions,
    }


def main() -> int:
    errors: list[str] = []
    payload_path = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else DEFAULT_JSON
    try:
        data = json.loads(payload_path.read_text(encoding="utf-8"))
    except OSError as exc:
        print(f"FAIL: cannot read {payload_path}: {exc}")
        return 1
    except json.JSONDecodeError as exc:
        print(f"FAIL: {payload_path.name} is not valid JSON: {exc}")
        return 1

    doc_text = read_text(DEFAULT_DOC, errors, DEFAULT_DOC.name)
    model = json.loads(read_text(ROOT / MODEL_REL, errors, MODEL_REL) or "{}")
    seed_standard = load_seed_standard(errors)
    contract_kinds = load_contract_kinds(errors)
    elem_kinds, rel_kinds = load_profile(errors)
    analysis = read_text(ROOT / ANALYSIS_REL, errors, ANALYSIS_REL)
    catalogue = load_catalogue_measurements(errors)

    # ---- header and model unchanged ----
    if data.get("schema") != "adm-phase-artefacts/v1":
        errors.append(f"header: schema is {data.get('schema')!r}")
    if data.get("issue") != "#3157":
        errors.append(f"header: issue is {data.get('issue')!r}")
    if "prepared" not in str(data.get("status", "")).lower() or "not live" not in str(data.get("status", "")).lower():
        errors.append("header: status must state draft/prepared package content, not live")
    if len(model.get("elements", [])) != 143 or len(model.get("relationships", [])) != 270 or len(model.get("views", [])) != 4:
        errors.append(
            "model changed: expected 143 elements / 270 relationships / 4 views, got "
            f"{len(model.get('elements', []))}/{len(model.get('relationships', []))}/{len(model.get('views', []))}"
        )
    if "143 elements / 270 relationships / 4 views" not in str(data.get("model_unchanged", "")):
        errors.append(
            "header model_unchanged must state 143 elements / 270 relationships / 4 views for conveyor-target.archimate.json"
        )

    def check_model_count_prose(text: str, label: str) -> None:
        for elems, rels, views in MODEL_COUNT_PROSE_RE.findall(text or ""):
            triple = (int(elems), int(rels), int(views))
            if triple not in MODEL_COUNT_ALLOWED:
                errors.append(
                    f"{label}: stale model count {triple[0]} elements / {triple[1]} relationships / "
                    f"{triple[2]} views (expected 143 elements / 270 relationships / 4 views for conveyor-target.archimate.json)"
                )

    check_model_count_prose(json.dumps(data, ensure_ascii=False), "ADM-PHASE-ARTEFACTS.json")
    check_sources(data, errors)
    if "b6d109b07c" in json.dumps(data):
        errors.append("payload: stale HEAD b6d109b07c remains in ADM-PHASE-ARTEFACTS.json")
    if isinstance(data.get("sources"), list):
        for i, source in enumerate(data["sources"]):
            if not isinstance(source, str) or not resolve_source(source):
                errors.append(f"header sources[{i}] does not resolve: {source!r}")

    # ---- Phase D (ADMC.1) ----
    phase_d = data.get("phase_d") or {}
    baseline = phase_d.get("technology_baseline")
    target = phase_d.get("technology_target")
    if not isinstance(baseline, list) or len(baseline) < 1:
        errors.append("phase_d.technology_baseline must be a populated list")
        baseline = baseline if isinstance(baseline, list) else []
    if not isinstance(target, list) or len(target) < 1:
        errors.append("phase_d.technology_target must be a populated list")
        target = target if isinstance(target, list) else []
    for label, items in (("baseline", baseline), ("target", target)):
        seen = set()
        for item in items:
            if not isinstance(item, dict):
                errors.append(f"phase_d.technology_{label}: item is not an object")
                continue
            iid = item.get("id")
            if not iid or iid in seen:
                errors.append(f"phase_d.technology_{label}: missing or duplicate id {iid!r}")
            seen.add(iid)
            if item.get("kind") not in TECH_KINDS:
                errors.append(f"phase_d.technology_{label} {iid}: kind {item.get('kind')!r} is not a Technology profile kind")
            elif item.get("kind") not in elem_kinds:
                errors.append(f"phase_d.technology_{label} {iid}: kind {item.get('kind')!r} is not in the profile")
            for field in ("name", "description", "source"):
                if not isinstance(item.get(field), str) or not item[field].strip():
                    errors.append(f"phase_d.technology_{label} {iid}: missing {field}")
            if isinstance(item.get("source"), str) and item["source"].strip():
                check_grounding(
                    item["source"],
                    str(item.get("name", "")),
                    str(item.get("description", "")),
                    f"phase_d.technology_{label} {iid}",
                    errors,
                )
    d_art = phase_d.get("artefact")
    d_entries = check_artefact(d_art, "phase_d.artefact", seed_standard, errors)
    if isinstance(d_art, dict) and d_art.get("artifact_type_key") != "technology_standards":
        errors.append("phase_d.artefact must use the seeded type technology_standards")
    if len(d_entries) < 1:
        errors.append("phase_d technology_standards must carry populated entries")
    for entry in d_entries:
        if not isinstance(entry, dict):
            continue
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("category", "standard", "value", "status"):
            if not isinstance(value.get(field), str) or not value[field].strip():
                errors.append(f"phase_d technology_standards {entry.get('axis_a')}: missing {field}")
        if isinstance(value.get("source"), str) and value["source"].strip():
            check_grounding(
                value["source"],
                str(value.get("standard", "")),
                f"{value.get('category', '')} {value.get('value', '')}",
                f"phase_d technology_standards {entry.get('axis_a')}",
                errors,
            )
    d_blob = json.dumps(phase_d)
    for needle in ("PostgreSQL 19", "MinIO", "conveyor-archimate-3.2-v1", "61 element kinds / 11 relationship kinds", "8930", "1.101.0", "0.8.7-pg19"):
        if needle not in d_blob:
            errors.append(f"phase_d content does not carry the grounded standard {needle!r}")
    for rel, needle in VERSION_GROUNDING:
        text = read_text(ROOT / rel, errors, rel)
        if needle not in text:
            errors.append(f"version grounding drift: {rel} does not contain {needle!r}")
    # ---- Phase D: the three document-backed Phase D artefacts and the CONVEYOR-TECHNOLOGY model ----
    d_more = phase_d.get("artefacts")
    if not isinstance(d_more, list):
        errors.append("phase_d.artefacts must be a list of the three document-backed Phase D artefacts")
        d_more = []
    by_d = {a.get("artifact_type_key"): a for a in d_more if isinstance(a, dict)}
    if sorted(by_d) != ["application_technology_matrix", "system_technology_matrix", "technology_portfolio"]:
        errors.append(f"phase_d.artefacts must be technology_portfolio, application_technology_matrix and "
                      f"system_technology_matrix, got {sorted(by_d)}")
    pf = by_d.get("technology_portfolio")
    pf_entries = check_artefact(pf, "phase_d.technology_portfolio", seed_standard, errors, allow_non_mandatory=True)
    want_ids = sorted([i.get("id") for i in baseline if isinstance(i, dict)] + [i.get("id") for i in target if isinstance(i, dict)])
    if sorted(e.get("axis_a") for e in pf_entries if isinstance(e, dict)) != want_ids:
        errors.append("phase_d.technology_portfolio entries must cover TECH-B-01..18 and TECH-T-01..12 exactly once")
    for entry in pf_entries:
        if not isinstance(entry, dict):
            continue
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "kind", "set", "description", "model_element", "source"):
            if not isinstance(value.get(field), str) or not value[field].strip():
                errors.append(f"phase_d technology_portfolio {entry.get('axis_a')}: missing {field}")
        if entry.get("axis_b") != "":
            errors.append(f"phase_d technology_portfolio {entry.get('axis_a')}: catalog axis_b must be empty")
        if isinstance(value.get("source"), str) and value["source"].strip():
            check_grounding(value["source"], str(value.get("name", "")), str(value.get("description", "")),
                            f"phase_d technology_portfolio {entry.get('axis_a')}", errors)
    for tk in ("application_technology_matrix", "system_technology_matrix"):
        art = by_d.get(tk)
        entries = check_artefact(art, f"phase_d.{tk}", seed_standard, errors, allow_non_mandatory=True)
        if not entries:
            errors.append(f"phase_d {tk} must carry populated entries")
        for entry in entries:
            if not isinstance(entry, dict):
                continue
            value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
            if not str(entry.get("axis_b", "")).strip():
                errors.append(f"phase_d {tk} {entry.get('axis_a')}: matrix entry must name its second axis")
            for field in ("evidence", "source"):
                if not isinstance(value.get(field), str) or not value[field].strip():
                    errors.append(f"phase_d {tk} {entry.get('axis_a')}: missing {field}")
        for entry in entries:
            if not isinstance(entry, dict):
                continue
            value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
            label = str(value.get("system") or value.get("application") or entry.get("axis_a"))
            if isinstance(value.get("source"), str) and value["source"].strip():
                check_grounding(value["source"], label, str(value.get("evidence", "")),
                                f"phase_d {tk} {entry.get('axis_a')}", errors)
    p_model = phase_d.get("model")
    if not isinstance(p_model, dict) or p_model.get("project_key") != "CONVEYOR-TECHNOLOGY":
        errors.append("phase_d.model must name the CONVEYOR-TECHNOLOGY project")
    else:
        model_rel = p_model.get("model") or ""
        if not resolve_source(str(model_rel)):
            errors.append(f"phase_d.model.model {model_rel!r} does not resolve")
        else:
            tm = json.loads(read_text(ROOT / model_rel, errors, model_rel) or "{}")
            if (p_model.get("elements"), p_model.get("relationships"), p_model.get("views")) != (
                    len(tm.get("elements", [])), len(tm.get("relationships", [])), len(tm.get("views", []))):
                errors.append("phase_d.model counts do not match the CONVEYOR-TECHNOLOGY model file")
            if sorted(v.get("artifact_type_key") for v in tm.get("views", []) if isinstance(v, dict)) != [
                    "environments_locations", "platform_decomposition", "processing"]:
                errors.append("the CONVEYOR-TECHNOLOGY model views are not the three Phase D diagram types")
    d_gap_ids = [g.get("id") for g in phase_d.get("gaps", []) if isinstance(g, dict)]
    if not d_gap_ids or any(not re.fullmatch(r"ADM-D-GAP-\d\d", str(g)) for g in d_gap_ids):
        errors.append(f"phase_d gaps must be a populated ADM-D-GAP-NN list, got {d_gap_ids}")
    for g in phase_d.get("gaps", []):
        if not isinstance(g, dict) or not str(g.get("text", "")).strip():
            errors.append("phase_d gap missing text")

    # ---- Phase E (ADMC.2) ----
    phase_e = data.get("phase_e") or {}
    recon = phase_e.get("coa_reconciliation")
    if not isinstance(recon, list) or len(recon) != 6:
        errors.append("phase_e.coa_reconciliation must have 6 rows (COA-N1..COA-N6)")
        recon = recon if isinstance(recon, list) else []
    if sorted(r.get("prior_id") for r in recon if isinstance(r, dict)) != sorted(PRIOR_COAS):
        errors.append(f"phase_e.coa_reconciliation prior ids must be {PRIOR_COAS}")
    e_gap_ids_all = {g.get("id") for g in phase_e.get("gaps", []) if isinstance(g, dict)}
    for row in recon:
        if not isinstance(row, dict):
            errors.append("phase_e.coa_reconciliation row is not an object")
            continue
        pid = row.get("prior_id")
        for field in ("prior_statement", "prior_source", "rationale", "source", "status"):
            if not isinstance(row.get(field), str) or not row[field].strip():
                errors.append(f"phase_e.coa_reconciliation {pid}: missing {field}")
        canonical = row.get("canonical_id")
        status = row.get("status")
        if canonical is not None:
            if canonical not in CANONICAL_COAS:
                errors.append(f"phase_e.coa_reconciliation {pid}: canonical_id {canonical!r} is not COA-01..COA-07")
            if status != "MAPPED":
                errors.append(f"phase_e.coa_reconciliation {pid}: status must be MAPPED when canonical_id is set")
        elif status == "CLOSED":
            if not str(row.get("disposition", "")).strip():
                errors.append(f"phase_e.coa_reconciliation {pid}: CLOSED row must carry a disposition")
            if row.get("gap_id") and row.get("gap_id") not in e_gap_ids_all:
                errors.append(f"phase_e.coa_reconciliation {pid}: gap_id {row.get('gap_id')} is not in phase_e.gaps")
        else:
            if status != "GAP":
                errors.append(f"phase_e.coa_reconciliation {pid}: no canonical id, status must be GAP or CLOSED, got {status!r}")
            if not re.fullmatch(r"ADM-E-GAP-\d\d", str(row.get("gap_id", ""))):
                errors.append(f"phase_e.coa_reconciliation {pid}: missing explicit gap_id")
            elif row.get("gap_id") not in e_gap_ids_all:
                errors.append(f"phase_e.coa_reconciliation {pid}: gap_id {row.get('gap_id')} is not in phase_e.gaps")
        related = row.get("related_canonical", [])
        if not isinstance(related, list) or any(c not in CANONICAL_COAS for c in related):
            errors.append(f"phase_e.coa_reconciliation {pid}: related_canonical must be canonical COA ids")
        text_check = str(row.get("source", "")) + str(row.get("prior_source", ""))
        if "01-prior/02-strategy-motivation-analysis.md" not in text_check and "01-prior/01-strategy-motivation-report-plan.md" not in text_check:
            errors.append(f"phase_e.coa_reconciliation {pid}: source does not cite the prior COA-N definition")
    canonical = phase_e.get("canonical_coa")
    if (not isinstance(canonical, list) or not canonical
            or any(not isinstance(c, dict) or c.get("id") not in CANONICAL_COAS for c in canonical)):
        errors.append("phase_e.canonical_coa must be a populated list of canonical COA ids")
    e_artefacts = phase_e.get("artefacts")
    if not isinstance(e_artefacts, list):
        errors.append("phase_e.artefacts must be a list")
        e_artefacts = []
    by_key = {a.get("artifact_type_key"): a for a in e_artefacts if isinstance(a, dict)}
    if sorted(by_key) != ["benefits_diagram", "candidate_solutions", "gap_analysis", "project_context_diagram"]:
        errors.append(f"phase_e.artefacts must be gap_analysis, candidate_solutions, project_context_diagram and benefits_diagram, got {sorted(by_key)}")
    for extra_e in ("project_context_diagram", "benefits_diagram"):
        art_e = by_key.get(extra_e)
        es = check_artefact(art_e, f"phase_e.{extra_e}", seed_standard, errors)
        if not es:
            errors.append(f"phase_e {extra_e} must carry populated entries")
        for entry in es:
            if not isinstance(entry, dict):
                continue
            value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
            for field in ("description", "source"):
                if not isinstance(value.get(field), str) or not value[field].strip():
                    errors.append(f"phase_e {extra_e} {entry.get('axis_a')}: missing {field}")
    ga = by_key.get("gap_analysis")
    ga_entries = check_artefact(ga, "phase_e.gap_analysis", seed_standard, errors)
    if len(ga_entries) < 1:
        errors.append("phase_e gap_analysis must carry populated entries")
    for entry in ga_entries:
        if not isinstance(entry, dict):
            continue
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("gap", "evidence", "disposition", "status"):
            if not isinstance(value.get(field), str) or not value[field].strip():
                errors.append(f"phase_e gap_analysis {entry.get('axis_a')}: missing {field}")
        status = str(value.get("status", ""))
        if not status.startswith(("DECIDED", "DELIVERED", "OPEN", "RESOLVED")):
            errors.append(f"phase_e gap_analysis {entry.get('axis_a')}: status {status!r} has no disposition class")
    ga_status = {e.get("axis_a"): str((e.get("value") or {}).get("status", "")) for e in ga_entries if isinstance(e, dict)}
    for gid, needle in (("G-04", "DELIVERED"), ("G-06", "OPEN"), ("G-07", "OPEN"), ("G-08", "OPEN"), ("G-12", "RESOLVED")):
        if needle not in ga_status.get(gid, ""):
            errors.append(f"phase_e gap_analysis {gid} disposition must record {needle}")
    cs = by_key.get("candidate_solutions")
    cs_entries = check_artefact(cs, "phase_e.candidate_solutions", seed_standard, errors)
    if len(cs_entries) < 1:
        errors.append("phase_e candidate_solutions must carry populated entries")
    model_caps, model_goals = coa_model_edges(model, errors)
    for entry in cs_entries:
        if not isinstance(entry, dict):
            continue
        cid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "definition", "status", "evidence", "source"):
            if not isinstance(value.get(field), str) or not value[field].strip():
                errors.append(f"phase_e candidate_solutions {cid}: missing {field}")
        key = str(cid).lower()
        want_caps = sorted(model_caps.get(key, set()))
        want_goals = sorted(model_goals.get(key, set()))
        got_caps = sorted(value.get("realizing_capabilities", []))
        got_goals = sorted(value.get("goals_realized", []))
        if got_caps != want_caps:
            errors.append(f"phase_e candidate_solutions {cid}: realizing_capabilities {got_caps} != model {want_caps}")
        if got_goals != want_goals:
            errors.append(f"phase_e candidate_solutions {cid}: goals_realized {got_goals} != model {want_goals}")
        gap_marker = str(value.get("realization_gap", ""))
        if want_caps or want_goals:
            if gap_marker.strip():
                errors.append(f"phase_e candidate_solutions {cid}: has model realization edges but marks realization_gap {gap_marker!r}")
        elif not gap_marker.startswith("GAP"):
            errors.append(f"phase_e candidate_solutions {cid}: no model realization edge, must record explicit GAP")
    e_gap_ids = [g.get("id") for g in phase_e.get("gaps", []) if isinstance(g, dict)]
    if not e_gap_ids or any(not re.fullmatch(r"ADM-E-GAP-\d\d", str(g)) for g in e_gap_ids):
        errors.append(f"phase_e gaps must be a populated ADM-E-GAP-NN list, got {e_gap_ids}")

    # ---- Phase H (ADMC.3) ----
    phase_h = data.get("phase_h") or {}
    triggers = phase_h.get("change_triggers")
    if not isinstance(triggers, list) or len(triggers) < 1:
        errors.append("phase_h.change_triggers must be a populated list")
        triggers = triggers if isinstance(triggers, list) else []
    t_ids = [t.get("id") for t in triggers if isinstance(t, dict)]
    if len(t_ids) != len(set(t_ids)) or any(not isinstance(i, str) or not i.strip() for i in t_ids):
        errors.append("phase_h.change_triggers ids must be unique and non-empty")
    for trig in triggers:
        if not isinstance(trig, dict):
            errors.append("phase_h.change_triggers item is not an object")
            continue
        for field in ("trigger", "instrument", "source"):
            if not isinstance(trig.get(field), str) or not trig[field].strip():
                errors.append(f"phase_h.change_triggers {trig.get('id')}: missing {field}")
    unit = phase_h.get("change_unit")
    if not isinstance(unit, dict) or unit.get("id") != "CHG-01":
        errors.append("phase_h.change_unit CHG-01 is missing")
    else:
        for field in ("title", "trigger", "outcome_kind", "status", "source"):
            if not isinstance(unit.get(field), str) or not unit[field].strip():
                errors.append(f"phase_h.change_unit CHG-01: missing {field}")
        st = str(unit.get("status", "")).lower()
        if "prepared" not in st or "live-pending" not in st:
            errors.append("phase_h.change_unit CHG-01 status must be prepared/live-pending")
        if "no " not in st and "not " not in st:
            errors.append("phase_h.change_unit CHG-01 must state it is not recorded live")
    h_artefacts = phase_h.get("artefacts")
    if not isinstance(h_artefacts, list):
        errors.append("phase_h.artefacts must be a list")
        h_artefacts = []
    h_by_key = {a.get("artifact_type_key"): a for a in h_artefacts if isinstance(a, dict)}
    if sorted(h_by_key) != ["architecture_change_request", "architecture_requirement"]:
        errors.append(f"phase_h.artefacts must be architecture_change_request and architecture_requirement, got {sorted(h_by_key)}")
    acr_entries = check_artefact(h_by_key.get("architecture_change_request"), "phase_h.architecture_change_request", seed_standard, errors)
    ar_entries = check_artefact(h_by_key.get("architecture_requirement"), "phase_h.architecture_requirement", seed_standard, errors)
    if not acr_entries:
        errors.append("phase_h.architecture_change_request must carry at least one entry")
    if len(ar_entries) < 1:
        errors.append("phase_h.architecture_requirement must carry populated entries")
    for label, entries in (("architecture_change_request", acr_entries), ("architecture_requirement", ar_entries)):
        for entry in entries:
            value = entry.get("value") if isinstance(entry, dict) and isinstance(entry.get("value"), dict) else {}
            if not value:
                errors.append(f"phase_h.{label} {entry.get('axis_a') if isinstance(entry, dict) else '?'}: missing value")
    check_contract(phase_h.get("contract"), "phase_h.contract", "request_for_architecture", "h", contract_kinds, errors)
    rfa = phase_h.get("contract") or {}
    body = rfa.get("body") if isinstance(rfa.get("body"), dict) else {}
    for field in ("subject", "business_request", "driver", "scope", "lean_canvas", "reviewer", "chain"):
        if not isinstance(body.get(field), str) or not body[field].strip():
            errors.append(f"phase_h.contract body missing {field}")
    lc = phase_h.get("lean_canvas")
    if not isinstance(lc, dict) or not isinstance(lc.get("blocks"), list):
        errors.append("phase_h.lean_canvas must carry the nine authored Lean Canvas blocks")
    else:
        want_blocks = ["problem", "customer_segments", "unique_value_proposition", "solution",
                       "channels", "key_metrics", "unfair_advantage", "revenue_streams", "cost_structure"]
        got_blocks = [b.get("block") for b in lc["blocks"] if isinstance(b, dict)]
        if sorted(got_blocks) != sorted(want_blocks):
            errors.append(f"phase_h.lean_canvas blocks are {got_blocks}, expected the nine Lean Canvas blocks")
        for b in lc["blocks"]:
            if not isinstance(b, dict):
                errors.append("phase_h.lean_canvas block is not an object")
                continue
            for field in ("content", "source"):
                if not str(b.get(field, "")).strip():
                    errors.append(f"phase_h.lean_canvas {b.get('block')}: missing {field}")
            if b.get("block") in ("revenue_streams", "cost_structure") and not str(b.get("content", "")).startswith("GAP"):
                errors.append(f"phase_h.lean_canvas {b.get('block')}: no source states it — must stay explicit GAP")
    if str(body.get("lean_canvas", "")).startswith("GAP") or not str(body.get("lean_canvas", "")).strip():
        errors.append("phase_h.contract body.lean_canvas must record the authored 2026-12-22 Lean Canvas")
    if not isinstance(body.get("evidence"), list) or not body["evidence"]:
        errors.append("phase_h.contract body.evidence must be a non-empty list")
    h_gap_ids = [g.get("id") for g in phase_h.get("gaps", []) if isinstance(g, dict)]
    if not h_gap_ids or any(not re.fullmatch(r"ADM-H-GAP-\d\d", str(g)) for g in h_gap_ids):
        errors.append(f"phase_h gaps must be a populated ADM-H-GAP-NN list, got {h_gap_ids}")
    if "request_for_architecture" not in contract_kinds:
        errors.append("migrations/0054_architecture.sql lacks the request_for_architecture contract kind")

    # ---- Phase A (ADMC.3) ----
    phase_a = data.get("phase_a") or {}
    model_els = {e.get("key"): e for e in model.get("elements", []) if isinstance(e, dict)}
    check_contract(phase_a.get("contract"), "phase_a.contract", "statement_of_architecture_work", "a", contract_kinds, errors)
    soaw = phase_a.get("contract") or {}
    soaw_body = soaw.get("body") if isinstance(soaw.get("body"), dict) else {}
    if not isinstance(soaw_body.get("assignment"), str) or not soaw_body["assignment"].strip():
        errors.append("phase_a.contract body missing assignment")
    scope = soaw_body.get("scope") if isinstance(soaw_body.get("scope"), dict) else {}
    for side in ("in", "out"):
        if not isinstance(scope.get(side), list) or not scope[side]:
            errors.append(f"phase_a.contract body.scope.{side} must be a non-empty list")
    for field, required in (("responsibilities", ("role", "responsibility", "source")),
                            ("acceptance_criteria", ("criterion", "source"))):
        items = soaw_body.get(field)
        if not isinstance(items, list) or not items:
            errors.append(f"phase_a.contract body.{field} must be a non-empty list")
            continue
        for i, item in enumerate(items):
            if not isinstance(item, dict):
                errors.append(f"phase_a.contract body.{field}[{i}] is not an object")
                continue
            for key in required:
                if not isinstance(item.get(key), str) or not item[key].strip():
                    errors.append(f"phase_a.contract body.{field}[{i}] missing {key}")
    if not isinstance(soaw_body.get("deliverables"), list) or not soaw_body["deliverables"]:
        errors.append("phase_a.contract body.deliverables must be a non-empty list")
    if "statement_of_architecture_work" not in contract_kinds:
        errors.append("migrations/0054_architecture.sql lacks the statement_of_architecture_work contract kind")
    a_artefacts = phase_a.get("artefacts")
    if not isinstance(a_artefacts, list):
        errors.append("phase_a.artefacts must be a list")
        a_artefacts = []
    a_by_key = {a.get("artifact_type_key"): a for a in a_artefacts if isinstance(a, dict)}
    if sorted(a_by_key) != ["driver_goal_objective", "requirements_catalog", "solution_concept", "stakeholder_map"]:
        errors.append(f"phase_a.artefacts must be driver_goal_objective, requirements_catalog, solution_concept and stakeholder_map, got {sorted(a_by_key)}")
    for extra_a in ("driver_goal_objective", "solution_concept"):
        art_a = a_by_key.get(extra_a)
        ea = check_artefact(art_a, f"phase_a.{extra_a}", seed_standard, errors)
        if not ea:
            errors.append(f"phase_a {extra_a} must carry populated entries")
        for entry in ea:
            if not isinstance(entry, dict):
                continue
            value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
            for field in ("description", "source"):
                if not isinstance(value.get(field), str) or not value[field].strip():
                    errors.append(f"phase_a {extra_a} {entry.get('axis_a')}: missing {field}")
    dgo_entries = (a_by_key.get("driver_goal_objective") or {}).get("entries") or []
    dgo_ids = sorted(e.get("axis_a") for e in dgo_entries if isinstance(e, dict))
    if dgo_ids != [f"GO-{i:02d}" for i in range(1, 13)]:
        errors.append(f"phase_a driver_goal_objective entries must be GO-01..GO-12, got {dgo_ids}")
    sh_entries = check_artefact(a_by_key.get("stakeholder_map"), "phase_a.stakeholder_map", seed_standard, errors)
    if sorted(e.get("axis_a") for e in sh_entries if isinstance(e, dict)) != SH_IDS:
        errors.append("phase_a stakeholder_map entries must be SH-01..SH-08")
    for entry in sh_entries:
        if not isinstance(entry, dict):
            continue
        sid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "definition", "edge_status", "source"):
            if not isinstance(value.get(field), str) or not value[field].strip():
                errors.append(f"phase_a stakeholder_map {sid}: missing {field}")
        name = str(value.get("name", ""))
        if name and name not in analysis:
            errors.append(f"phase_a stakeholder_map {sid}: name {name!r} is not in the prior analysis §3.1")
        edge_status = str(value.get("edge_status", ""))
        if edge_status.startswith("GAP"):
            if entry.get("axis_b") != "GAP":
                errors.append(f"phase_a stakeholder_map {sid}: GAP edge must use axis_b 'GAP'")
        else:
            pairs = value.get("pairs")
            pair_source = value.get("pair_source")
            if not (isinstance(pairs, list) and pairs and isinstance(pair_source, str) and resolve_source(pair_source)):
                errors.append(f"phase_a stakeholder_map {sid}: a non-GAP edge must cite its pairs and pair_source")
            else:
                for pair in pairs:
                    if not (isinstance(pair, list) and len(pair) == 2 and str(pair[0]).lower() == sid.lower()):
                        errors.append(f"phase_a stakeholder_map {sid}: malformed pair {pair!r}")
                        continue
                    goal_el = model_els.get(str(pair[1]))
                    if goal_el is None or goal_el.get("kind") != "goal":
                        errors.append(f"phase_a stakeholder_map {sid}: pair goal {pair[1]!r} is not a model goal")
                    hit = [r for r in model.get("relationships", [])
                           if r.get("source") == sid.lower() and r.get("target") == pair[1] and r.get("kind") == "influence"]
                    if not hit:
                        errors.append(f"phase_a stakeholder_map {sid}: model lacks the influence edge to {pair[1]}")
                    elif "2026-12-22" not in str((hit[0].get("meta") or {}).get("source", "")):
                        errors.append(f"phase_a stakeholder_map {sid}: edge to {pair[1]} does not record the 2026-12-22 authored pass")
    con_lower = {c.lower() for c in CON_IDS}
    sh_lower = {s.lower() for s in SH_IDS}
    for r in model.get("relationships", []):
        if not isinstance(r, dict):
            continue
        ends = {r.get("source"), r.get("target")}
        if ends & sh_lower or ends & con_lower:
            if r.get("kind") != "influence" or "2026-12-22" not in str((r.get("meta") or {}).get("source", "")):
                errors.append(f"model stakeholder/constraint edge {r.get('key')} ({r.get('source')} -> {r.get('target')}) is not the authored 2026-12-22 influence pass")
    if not any(str((r.get("meta") or {}).get("source", "")).find("2026-12-22") >= 0
               for r in model.get("relationships", [])
               if {r.get("source"), r.get("target")} & con_lower):
        errors.append("model carries no authored constraint edge (ADM-A-GAP-04 closed)")
    for r in model.get("relationships", []):
        if r.get("source") == "rq-04" or r.get("source") == "rq-11" or (r.get("source") == "rq-12" and r.get("target") == "ap-14"):
            if "2026-12-22" not in str((r.get("meta") or {}).get("source", "")):
                errors.append(f"model RQ edge {r.get('key')} does not record the 2026-12-22 authored pass")
    rq_entries = check_artefact(a_by_key.get("requirements_catalog"), "phase_a.requirements_catalog", seed_standard, errors)
    if len(rq_entries) < 1:
        errors.append("phase_a requirements_catalog must carry populated entries")
    for entry in rq_entries:
        if not isinstance(entry, dict):
            continue
        rid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "definition", "evidence", "status", "type", "source"):
            if not isinstance(value.get(field), str) or not value[field].strip():
                errors.append(f"phase_a requirements_catalog {rid}: missing {field}")
        name = str(value.get("name", ""))
        if name and name not in analysis:
            errors.append(f"phase_a requirements_catalog {rid}: name {name!r} is not in the prior analysis §3.6/§3.7")
        rtype = str(value.get("type", ""))
        if rid in CON_IDS:
            if rtype != "constraint":
                errors.append(f"phase_a requirements_catalog {rid}: constraint must be typed constraint, got {rtype!r}")
        else:
            if rtype not in ("condition", "constraint", "assumption", "delta", "GAP"):
                errors.append(f"phase_a requirements_catalog {rid}: type {rtype!r} is not one of SPEC_V2 §8.1's four or GAP")
            if rtype != "GAP" and not str(value.get("type_source", "")).strip():
                errors.append(f"phase_a requirements_catalog {rid}: a non-GAP type must cite type_source")
            if rtype != "GAP" and not str(value.get("type_basis", "")).strip():
                errors.append(f"phase_a requirements_catalog {rid}: a non-GAP type must carry a type_basis")
            if rtype == "GAP" and not str(value.get("type_note", "")).strip():
                errors.append(f"phase_a requirements_catalog {rid}: GAP type must carry a type_note")
    a_gap_ids = [g.get("id") for g in phase_a.get("gaps", []) if isinstance(g, dict)]
    if not a_gap_ids or any(not re.fullmatch(r"ADM-A-GAP-\d\d", str(g)) for g in a_gap_ids):
        errors.append(f"phase_a gaps must be a populated ADM-A-GAP-NN list, got {a_gap_ids}")

    # ---- Phase B (ADMC.6) ----
    phase_b = data.get("phase_b") or {}
    if phase_b.get("scenario") != "ADMC.6":
        errors.append(f"phase_b.scenario is {phase_b.get('scenario')!r}, expected 'ADMC.6'")
    b_artefacts = phase_b.get("artefacts")
    if not isinstance(b_artefacts, list):
        errors.append("phase_b.artefacts must be a list")
        b_artefacts = []
    b_by_key = {a.get("artifact_type_key"): a for a in b_artefacts if isinstance(a, dict)}
    if sorted(b_by_key) != sorted(B_ARTEFACT_KEYS):
        errors.append(f"phase_b.artefacts must be {B_ARTEFACT_KEYS}, got {sorted(b_by_key)}")
    b_model_text = read_text(ROOT / B_MODEL_REL, errors, B_MODEL_REL)
    try:
        b_model = json.loads(b_model_text or "{}")
    except json.JSONDecodeError:
        b_model = {}
        errors.append(f"{B_MODEL_REL}: invalid JSON")
    if (len(b_model.get("elements", [])), len(b_model.get("relationships", [])), len(b_model.get("views", []))) != (173, 336, 5):
        errors.append(
            f"{B_MODEL_REL}: expected 173 elements / 336 relationships / 5 views, got "
            f"{len(b_model.get('elements', []))}/{len(b_model.get('relationships', []))}/{len(b_model.get('views', []))}"
        )
    b_model_els = {e.get("key"): e for e in b_model.get("elements", []) if isinstance(e, dict)}
    b_model_views = {v.get("key"): v for v in b_model.get("views", []) if isinstance(v, dict)}
    for bkey in B_ARTEFACT_KEYS:
        art_b = b_by_key.get(bkey)
        if not isinstance(art_b, dict):
            continue
        seed_row = seed_standard.get(bkey)
        want_mandatory = bkey == "business_capability_map"
        if not seed_row or seed_row[1:] != ("diagram", "b", "hld", want_mandatory):
            errors.append(f"seeded {bkey} is {seed_row}, expected diagram/b/hld/mandatory={want_mandatory}")
        b_bind = art_b.get("binding")
        if isinstance(b_bind, dict):
            for bfld in ("model", "manifest", "artefact_binding"):
                bval = b_bind.get(bfld)
                if bval is not None and (not isinstance(bval, str) or not (ROOT / bval).is_file()):
                    errors.append(f"phase_b.{bkey}: binding.{bfld} {bval!r} does not resolve to a file")
    b_cap = b_by_key.get("business_capability_map")
    b_cap_entries = check_artefact(b_cap, "phase_b.business_capability_map", seed_standard, errors)
    if sorted(e.get("axis_a") for e in b_cap_entries if isinstance(e, dict)) != sorted(B_ACTIVE_CAPABILITIES):
        errors.append("phase_b business_capability_map entries must be the 24 active capabilities C-01..C-24")
    for entry in b_cap_entries:
        if not isinstance(entry, dict):
            continue
        cid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "definition", "domain", "domain_label", "owner_role", "business_service",
                      "model_element", "source"):
            if not isinstance(value.get(field), str) or not value[field].strip():
                errors.append(f"phase_b business_capability_map {cid}: missing {field}")
        if not isinstance(value.get("realizing_functions"), list) or not value["realizing_functions"]:
            errors.append(f"phase_b business_capability_map {cid}: missing realizing_functions")
        el_b = b_model_els.get(str(value.get("model_element", "")))
        if el_b is None:
            errors.append(f"phase_b business_capability_map {cid}: model_element {value.get('model_element')!r} is not in {B_MODEL_REL}")
        else:
            meta_b = el_b.get("meta") or {}
            if el_b.get("kind") != "capability":
                errors.append(f"phase_b business_capability_map {cid}: model_element is not a capability")
            if value.get("name") != el_b.get("name"):
                errors.append(f"phase_b business_capability_map {cid}: name does not equal the model element name")
            if value.get("domain") != meta_b.get("domain"):
                errors.append(f"phase_b business_capability_map {cid}: domain {value.get('domain')!r} != model meta.domain {meta_b.get('domain')!r}")
            if value.get("definition") != el_b.get("documentation"):
                errors.append(f"phase_b business_capability_map {cid}: definition does not equal the model element documentation")
        check_entry_grounding(entry, f"phase_b business_capability_map {cid}", errors)
    if not any(e.get("axis_a") == "C-11" for e in b_cap_entries if isinstance(e, dict)):
        errors.append("phase_b business_capability_map must include the active C-11")
    for vkey in B_OPTIONAL_VIEW_KEYS:
        art_v = b_by_key.get(vkey)
        if not isinstance(art_v, dict):
            continue
        v_entries = check_artefact(art_v, f"phase_b.{vkey}", seed_standard, errors, allow_non_mandatory=True)
        if not v_entries:
            errors.append(f"phase_b {vkey} must carry populated view-binding entries")
        for entry in v_entries:
            if not isinstance(entry, dict):
                continue
            eid = entry.get("axis_a")
            value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
            for field in ("name", "view", "viewpoint", "binding", "model", "description", "source"):
                if not isinstance(value.get(field), str) or not value[field].strip():
                    errors.append(f"phase_b {vkey} {eid}: missing {field}")
            view = b_model_views.get(str(value.get("view", "")))
            if view is None:
                errors.append(f"phase_b {vkey} {eid}: view {value.get('view')!r} is not in {B_MODEL_REL}")
            elif (view.get("meta") or {}).get("viewpoint") != value.get("viewpoint"):
                errors.append(f"phase_b {vkey} {eid}: viewpoint {value.get('viewpoint')!r} != model viewpoint {(view.get('meta') or {}).get('viewpoint')!r}")
            binding_rel = str(value.get("binding", ""))
            if not binding_rel or not (ROOT / binding_rel).is_file():
                errors.append(f"phase_b {vkey} {eid}: binding {binding_rel!r} does not resolve to a file")
            else:
                try:
                    bd = json.loads((ROOT / binding_rel).read_text(encoding="utf-8"))
                except (OSError, json.JSONDecodeError) as exc:
                    bd = {}
                    errors.append(f"phase_b {vkey} {eid}: binding unreadable: {exc}")
                if bd and bd.get("artifact_type_key") != vkey:
                    errors.append(f"phase_b {vkey} {eid}: binding artifact_type_key is {bd.get('artifact_type_key')!r}")
                if bd and bd.get("view") != value.get("view"):
                    errors.append(f"phase_b {vkey} {eid}: binding view is {bd.get('view')!r}, expected {value.get('view')!r}")
            check_entry_grounding(entry, f"phase_b {vkey} {eid}", errors)
    b_notation = phase_b.get("notation")
    if not isinstance(b_notation, dict):
        errors.append("phase_b.notation must be an object")
    else:
        if sorted(b_notation) != sorted(B_NOTATION_KEYS):
            errors.append(f"phase_b.notation must carry {B_NOTATION_KEYS}, got {sorted(b_notation)}")
        for nkey in B_NOTATION_KEYS:
            item = b_notation.get(nkey)
            seed_row = seed_standard.get(nkey)
            if not seed_row or seed_row[1:] != ("diagram", "b", "hld", False):
                errors.append(f"seeded notation key {nkey} is {seed_row}, expected diagram/b/hld/non-mandatory")
            if not isinstance(item, dict):
                errors.append(f"phase_b.notation {nkey} is not an object")
                continue
            for field in ("artifact_type_key", "artifact_kind", "phase_code", "plateau", "status", "rationale", "source"):
                if not isinstance(item.get(field), str) or not item[field].strip():
                    errors.append(f"phase_b.notation {nkey}: missing {field}")
            if (item.get("artifact_type_key"), item.get("artifact_kind"), item.get("phase_code"), item.get("plateau")) != (
                    nkey, "diagram", "b", "hld"):
                errors.append(f"phase_b.notation {nkey}: binding fields do not match the seeded diagram/b/hld type")
            b_status = str(item.get("status", ""))
            if "GAP" not in b_status or "not authored" not in b_status.lower():
                errors.append(f"phase_b.notation {nkey}: status must record GAP and not authored, got {b_status!r}")
            if item.get("entries"):
                errors.append(f"phase_b.notation {nkey}: optional key must carry no invented prepared entries")
    if any(a.get("artifact_type_key") in B_NOTATION_KEYS for a in b_artefacts if isinstance(a, dict)):
        errors.append("phase_b.artefacts must not carry prepared content for the unauthored notation keys")
    b_gaps = phase_b.get("gaps")
    if not isinstance(b_gaps, list) or not b_gaps:
        errors.append("phase_b.gaps must be a populated list")
        b_gaps = []
    b_gap_ids = [g.get("id") for g in b_gaps if isinstance(g, dict)]
    if b_gap_ids != B_GAP_IDS:
        errors.append(f"phase_b gaps must be {B_GAP_IDS}, got {b_gap_ids}")
    for gap in b_gaps:
        if not isinstance(gap, dict):
            errors.append("phase_b gap is not an object")
            continue
        for field in ("text", "source"):
            if not isinstance(gap.get(field), str) or not gap[field].strip():
                errors.append(f"phase_b gap {gap.get('id')}: missing {field}")
        if gap.get("scenario") != "ADMC.6":
            errors.append(f"phase_b gap {gap.get('id')}: scenario must be ADMC.6")
    forbidden_live_keys(phase_b, "phase_b", errors)

    # ---- Phase F (ADMC.4) ----
    phase_f = data.get("phase_f") or {}
    if phase_f.get("scenario") != "ADMC.4":
        errors.append(f"phase_f.scenario is {phase_f.get('scenario')!r}, expected 'ADMC.4'")
    f_art = phase_f.get("artefact")
    f_entries = check_artefact(f_art, "phase_f.artefact", seed_standard, errors)
    if isinstance(f_art, dict) and f_art.get("artifact_type_key") != "implementation_migration_plan":
        errors.append("phase_f.artefact must use the seeded type implementation_migration_plan")
    f_ids = [e.get("axis_a") for e in f_entries if isinstance(e, dict)]
    if sorted(f_ids) != sorted(F_ENTRY_IDS):
        errors.append(f"phase_f.artefact entries are {sorted(str(i) for i in f_ids)}, expected {sorted(F_ENTRY_IDS)}")
    f_cat_counts: dict[str, int] = {}
    migrate_text = read_text(ROOT / MIGRATE_REL, errors, MIGRATE_REL)
    for entry in f_entries:
        if not isinstance(entry, dict):
            continue
        eid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "category", "description", "status", "source"):
            if not isinstance(value.get(field), str) or not value[field].strip():
                errors.append(f"phase_f.artefact {eid}: missing {field}")
        category = value.get("category")
        if category not in F_CATEGORIES:
            errors.append(f"phase_f.artefact {eid}: category {category!r} is not an implementation_migration_plan category")
        else:
            f_cat_counts[category] = f_cat_counts.get(category, 0) + 1
        if category == "evolution_phase":
            for field in ("units", "schema_change", "content_change", "doc_spec_change", "acceptance_check"):
                if not isinstance(value.get(field), str) or not value[field].strip():
                    errors.append(f"phase_f.artefact {eid}: evolution_phase missing {field}")
        elif category == "wave":
            if not isinstance(value.get("units"), list) or not value["units"]:
                errors.append(f"phase_f.artefact {eid}: wave missing units list")
            for field in ("parallel", "precondition"):
                if not isinstance(value.get(field), str) or not value[field].strip():
                    errors.append(f"phase_f.artefact {eid}: wave missing {field}")
        elif category == "migration":
            for field in ("migration_id", "file", "unit", "state"):
                if not isinstance(value.get(field), str) or not value[field].strip():
                    errors.append(f"phase_f.artefact {eid}: migration missing {field}")
            file_rel = str(value.get("file", ""))
            mid = str(value.get("migration_id", ""))
            if not file_rel.startswith("migrations/") or not (ROOT / file_rel).is_file():
                errors.append(f"phase_f.artefact {eid}: file {file_rel!r} is not a migration file")
            elif not re.fullmatch(r"\d{4}", mid) or not Path(file_rel).name.startswith(mid + "_"):
                errors.append(f"phase_f.artefact {eid}: migration_id {mid!r} does not match file {file_rel!r}")
            elif f"({int(mid)}, " not in migrate_text:
                errors.append(f"phase_f.artefact {eid}: migration {mid} is not pinned in {MIGRATE_REL}")
        elif category == "plateau":
            for field in ("key", "tranches", "projects", "views_fixed", "exit_evidence"):
                if not isinstance(value.get(field), str) or not value[field].strip():
                    errors.append(f"phase_f.artefact {eid}: plateau missing {field}")
        check_entry_grounding(entry, f"phase_f.artefact {eid}", errors)
    want_f_counts = {"evolution_phase": 5, "wave": 4, "migration": 8, "plateau": 9}
    if f_cat_counts != want_f_counts:
        errors.append(f"phase_f.artefact categories are {f_cat_counts}, expected {want_f_counts}")
    f_ms = phase_f.get("migration_state")
    if not isinstance(f_ms, dict):
        errors.append("phase_f.migration_state must be an object")
    else:
        for field in ("measured_at", "measured_head", "highest_committed_migration", "next_free_id", "note", "source"):
            if not isinstance(f_ms.get(field), str) or not f_ms[field].strip():
                errors.append(f"phase_f.migration_state missing {field}")
        if not isinstance(f_ms.get("highest_version"), int):
            errors.append("phase_f.migration_state.highest_version must be an integer")
        highest = str(f_ms.get("highest_committed_migration", ""))
        if not highest.startswith("migrations/") or not (ROOT / highest).is_file():
            errors.append(f"phase_f.migration_state.highest_committed_migration {highest!r} is not a migration file")
        else:
            match = re.match(r"^(\d{4})_", Path(highest).name)
            if not match or not isinstance(f_ms.get("highest_version"), int) or int(match.group(1)) != f_ms["highest_version"]:
                errors.append("phase_f.migration_state.highest_version does not match the highest migration file")
            elif not re.search(rf"\(\s*{f_ms['highest_version']},\s*\"", migrate_text):
                errors.append(f"phase_f.migration_state highest_version {f_ms['highest_version']} is not pinned in {MIGRATE_REL}")
        if isinstance(f_ms.get("highest_version"), int):
            if f_ms.get("next_free_id") != f"{f_ms['highest_version'] + 1:04d}":
                errors.append("phase_f.migration_state.next_free_id is not highest_version + 1")
        renumbered = f_ms.get("renumbered_landed")
        if not isinstance(renumbered, dict) or sorted(renumbered) != ["planned_0226", "planned_0227", "planned_0228"]:
            errors.append("phase_f.migration_state.renumbered_landed must map planned_0226, planned_0227 and planned_0228")
        else:
            for key, path in renumbered.items():
                if not isinstance(path, str) or not path.startswith("migrations/") or not (ROOT / path).is_file():
                    errors.append(f"phase_f.migration_state.renumbered_landed {key} does not resolve to a migration file")
    f_gate = phase_f.get("gate")
    if not isinstance(f_gate, dict):
        errors.append("phase_f.gate must be an object")
    else:
        if f_gate.get("contract_kind") != "delivery_contract":
            errors.append(f"phase_f.gate.contract_kind is {f_gate.get('contract_kind')!r}, expected 'delivery_contract'")
        if f_gate.get("phase_code") != "f":
            errors.append(f"phase_f.gate.phase_code is {f_gate.get('phase_code')!r}, expected 'f'")
        for field in ("rule", "source"):
            if not isinstance(f_gate.get(field), str) or not f_gate[field].strip():
                errors.append(f"phase_f.gate missing {field}")
    f_gaps = phase_f.get("gaps")
    if not isinstance(f_gaps, list) or not f_gaps:
        errors.append("phase_f.gaps must be a populated list")
        f_gaps = []
    f_gap_ids = [g.get("id") for g in f_gaps if isinstance(g, dict)]
    if len(f_gap_ids) != 4 or any(not re.fullmatch(r"ADM-F-GAP-\d\d", str(g)) for g in f_gap_ids):
        errors.append(f"phase_f gaps must be four ADM-F-GAP-NN rows, got {f_gap_ids}")
    for gap in f_gaps:
        if not isinstance(gap, dict):
            errors.append("phase_f gap is not an object")
            continue
        for field in ("text", "source"):
            if not isinstance(gap.get(field), str) or not gap[field].strip():
                errors.append(f"phase_f gap {gap.get('id')}: missing {field}")
        if gap.get("scenario") != "ADMC.4":
            errors.append(f"phase_f gap {gap.get('id')}: scenario must be ADMC.4")
    f_gap2 = next((g for g in f_gaps if isinstance(g, dict) and g.get("id") == "ADM-F-GAP-02"), None)
    if f_gap2 is not None:
        ft = str(f_gap2.get("text", ""))
        for needle in ("ab804c052d", "0349_mcp_session.sql", "mcp session", "349"):
            if needle not in ft:
                errors.append(f"phase_f ADM-F-GAP-02 text lacks the current ledger fact {needle!r}")
    forbidden_live_keys(phase_f, "phase_f", errors)

    # ---- Phase G (ADMC.4) ----
    phase_g = data.get("phase_g") or {}
    if phase_g.get("scenario") != "ADMC.4":
        errors.append(f"phase_g.scenario is {phase_g.get('scenario')!r}, expected 'ADMC.4'")
    g_art = phase_g.get("artefact")
    g_entries = check_artefact(g_art, "phase_g.artefact", seed_standard, errors)
    if isinstance(g_art, dict) and g_art.get("artifact_type_key") != "compliance_review":
        errors.append("phase_g.artefact must use the seeded type compliance_review")
    g_ids = [e.get("axis_a") for e in g_entries if isinstance(e, dict)]
    if sorted(g_ids) != sorted(G_ENTRY_IDS):
        errors.append(f"phase_g.artefact entries are {sorted(str(i) for i in g_ids)}, expected {sorted(G_ENTRY_IDS)}")
    domain_levels = load_compliance_levels(errors)
    migration_text = read_text(ROOT / MIGRATION_REL, errors, MIGRATION_REL)
    for level in COMPLIANCE_LEVELS:
        if f"'{level}'" not in migration_text:
            errors.append(f"{MIGRATION_REL}: compliance level {level!r} is not in the architecture_compliance_review CHECK")
    g_cat_counts: dict[str, int] = {}
    g_levels: list[str] = []
    g_refusal_codes: list[str] = []
    for entry in g_entries:
        if not isinstance(entry, dict):
            continue
        eid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "category", "description", "source"):
            if not isinstance(value.get(field), str) or not value[field].strip():
                errors.append(f"phase_g.artefact {eid}: missing {field}")
        category = value.get("category")
        if category not in G_CATEGORIES:
            errors.append(f"phase_g.artefact {eid}: category {category!r} is not a compliance_review category")
        else:
            g_cat_counts[category] = g_cat_counts.get(category, 0) + 1
        if category == "compliance_level":
            level = value.get("level")
            if level not in domain_levels:
                errors.append(f"phase_g.artefact {eid}: level {level!r} is not in COMPLIANCE_LEVELS")
            g_levels.append(str(level))
            if not isinstance(value.get("definition"), str) or not value["definition"].strip():
                errors.append(f"phase_g.artefact {eid}: compliance_level missing definition")
        elif category == "review_record":
            if value.get("table") != "architecture_compliance_review":
                errors.append(f"phase_g.artefact {eid}: review_record table must be architecture_compliance_review")
            actions = value.get("actions")
            if not isinstance(actions, list) or "architecture.reviews_record" not in actions:
                errors.append(f"phase_g.artefact {eid}: review_record must name architecture.reviews_record")
            refusals = value.get("refusal_codes")
            if not isinstance(refusals, list) or "requester_is_reviewer" not in refusals:
                errors.append(f"phase_g.artefact {eid}: review_record must record requester_is_reviewer")
        elif category == "waiver":
            if value.get("table") != "architecture_waiver":
                errors.append(f"phase_g.artefact {eid}: waiver table must be architecture_waiver")
            actions = value.get("actions")
            if not isinstance(actions, list) or not {"architecture.reviews_waive", "architecture.waivers_renew", "architecture.waivers_close"} <= set(actions):
                errors.append(f"phase_g.artefact {eid}: waiver must name reviews_waive, waivers_renew and waivers_close")
            refusals = value.get("refusal_codes") or []
            for code in ("requester_is_waiver_owner", "reviewer_is_waiver_owner"):
                if code not in refusals:
                    errors.append(f"phase_g.artefact {eid}: waiver must record {code}")
            if sorted(value.get("statuses") or []) != ["active", "closed", "expired"]:
                errors.append(f"phase_g.artefact {eid}: waiver statuses must be active, expired and closed")
        elif category == "review_calendar":
            if value.get("table") != "architecture_review_calendar":
                errors.append(f"phase_g.artefact {eid}: review_calendar table must be architecture_review_calendar")
            if value.get("pdca_stages") != ["plan", "do", "check", "act"]:
                errors.append(f"phase_g.artefact {eid}: review_calendar pdca_stages must be plan, do, check, act")
            if sorted(value.get("statuses") or []) != ["active", "cancelled", "completed", "scheduled"]:
                errors.append(f"phase_g.artefact {eid}: review_calendar statuses are wrong")
            for mig_rel in value.get("migrations") or []:
                if not isinstance(mig_rel, str) or not (ROOT / mig_rel).is_file():
                    errors.append(f"phase_g.artefact {eid}: migration {mig_rel!r} does not exist")
            if not isinstance(value.get("lifecycle"), list) or len(value["lifecycle"]) != 3:
                errors.append(f"phase_g.artefact {eid}: review_calendar must record the plan/do, check and act lifecycle")
        elif category == "gate_refusals":
            if not isinstance(value.get("gate_requires"), list) or not value["gate_requires"]:
                errors.append(f"phase_g.artefact {eid}: gate_refusals missing gate_requires")
            codes = value.get("refusal_codes")
            if not isinstance(codes, list) or not set(PHASE_G_REFUSALS) <= set(codes):
                errors.append(f"phase_g.artefact {eid}: gate_refusals must name {PHASE_G_REFUSALS}")
            else:
                g_refusal_codes = list(codes)
                texts = file_texts(cited_paths(str(value.get("source", ""))), errors, f"phase_g.artefact {eid}")
                for code in codes:
                    if not any(code in content for _path, content in texts):
                        errors.append(f"phase_g.artefact {eid}: refusal code {code!r} does not occur in its cited sources")
        elif category == "governance_baseline":
            document = str(value.get("document", ""))
            if not resolve_source(document) or not (ROOT / document).is_file():
                errors.append(f"phase_g.artefact {eid}: governance baseline document does not resolve")
            if value.get("status") != "adopted" or value.get("adopted") != "2026-12-19":
                errors.append(f"phase_g.artefact {eid}: governance baseline must record status adopted and date 2026-12-19")
            if value.get("version") != 2:
                errors.append(f"phase_g.artefact {eid}: governance baseline version must be 2")
            if not isinstance(value.get("sections"), list) or not value["sections"]:
                errors.append(f"phase_g.artefact {eid}: governance baseline missing sections")
            if not isinstance(value.get("open_gaps"), list) or not value["open_gaps"]:
                errors.append(f"phase_g.artefact {eid}: governance baseline missing open_gaps")
        elif category == "prepared_live_acts":
            if value.get("issue") != "#3185" or value.get("status") != "prepared-live-pending":
                errors.append(f"phase_g.artefact {eid}: prepared_live_acts must record issue #3185 and status prepared-live-pending")
            counts = value.get("counts")
            if not isinstance(counts, dict) or not counts:
                errors.append(f"phase_g.artefact {eid}: prepared_live_acts missing counts")
            else:
                ev = json.loads(read_text(ROOT / EVID_JSON_REL, errors, EVID_JSON_REL) or "{}")
                if ev.get("status") != "prepared-live-pending":
                    errors.append(f"{EVID_JSON_REL}: status is {ev.get('status')!r}, expected prepared-live-pending")
                ev_counts = (ev.get("p1_measurement") or {}).get("counts") or {}
                for key, want in counts.items():
                    if ev_counts.get(key) != want:
                        errors.append(f"phase_g.artefact {eid}: count {key}={want} != evidence.json {ev_counts.get(key)!r}")
                if ev_counts.get("live_contracts_without_review") != 100 or ev_counts.get("projects_without_live_contract") != 73:
                    errors.append(f"{EVID_JSON_REL}: expected 100 uncovered contracts and 73 projects without a live contract")
            if not isinstance(value.get("p2"), str) or not value["p2"].strip() or not isinstance(value.get("p3"), str) or not value["p3"].strip():
                errors.append(f"phase_g.artefact {eid}: prepared_live_acts must record the review-plan and project-plan summaries")
            if value.get("blocker_count") != 7:
                errors.append(f"phase_g.artefact {eid}: prepared_live_acts blocker_count must be 7")
        elif category == "contract_chain":
            kinds = value.get("contract_kinds")
            if not isinstance(kinds, list) or sorted(kinds) != sorted(contract_kinds):
                errors.append(f"phase_g.artefact {eid}: contract_kinds must equal the four contract kinds in {MIGRATION_REL}")
            if value.get("chain") != ["request_for_architecture", "statement_of_architecture_work", "delivery_contract", "statement_of_intent"]:
                errors.append(f"phase_g.artefact {eid}: contract chain order is wrong")
            if not isinstance(value.get("chain_mechanic"), str) or not value["chain_mechanic"].strip():
                errors.append(f"phase_g.artefact {eid}: contract_chain missing chain_mechanic")
        check_entry_grounding(entry, f"phase_g.artefact {eid}", errors)
    want_g_counts = {"compliance_level": 6, "review_record": 1, "waiver": 1, "review_calendar": 1,
                     "gate_refusals": 1, "governance_baseline": 1, "prepared_live_acts": 1,
                     "contract_chain": 1}
    if g_cat_counts != want_g_counts:
        errors.append(f"phase_g.artefact categories are {g_cat_counts}, expected {want_g_counts}")
    if sorted(g_levels) != sorted(COMPLIANCE_LEVELS):
        errors.append(f"phase_g.artefact compliance_level entries are {sorted(g_levels)}, expected {sorted(COMPLIANCE_LEVELS)}")
    gov_text = read_text(ROOT / GOV_REL, errors, GOV_REL)
    for needle in ("status: adopted", "2026-12-19", "architecture_board"):
        if needle not in gov_text:
            errors.append(f"{GOV_REL}: missing {needle!r}")
    plateau_text = read_text(ROOT / PLATEAU_REL, errors, PLATEAU_REL)
    for needle in ("P-programme-2026", "P-programme-TARGET", "P-tranche-16", "P-tranche-00"):
        if needle not in plateau_text:
            errors.append(f"{PLATEAU_REL}: missing {needle!r}")
    g_gaps = phase_g.get("gaps")
    if not isinstance(g_gaps, list) or not g_gaps:
        errors.append("phase_g.gaps must be a populated list")
        g_gaps = []
    g_gap_ids = [g.get("id") for g in g_gaps if isinstance(g, dict)]
    if len(g_gap_ids) != 7 or any(not re.fullmatch(r"ADM-G-GAP-\d\d", str(g)) for g in g_gap_ids):
        errors.append(f"phase_g gaps must be seven ADM-G-GAP-NN rows, got {g_gap_ids}")
    for gap in g_gaps:
        if not isinstance(gap, dict):
            errors.append("phase_g gap is not an object")
            continue
        for field in ("text", "source"):
            if not isinstance(gap.get(field), str) or not gap[field].strip():
                errors.append(f"phase_g gap {gap.get('id')}: missing {field}")
        if gap.get("scenario") != "ADMC.4":
            errors.append(f"phase_g gap {gap.get('id')}: scenario must be ADMC.4")
    forbidden_live_keys(phase_g, "phase_g", errors)

    # ---- Preliminary (ADMC.5) ----
    phase_p = data.get("phase_preliminary") or {}
    if phase_p.get("scenario") != "ADMC.5":
        errors.append(f"phase_preliminary.scenario is {phase_p.get('scenario')!r}, expected 'ADMC.5'")
    p_adm = phase_p.get("adm_profile")
    if not isinstance(p_adm, dict):
        errors.append("phase_preliminary.adm_profile must be an object")
    else:
        live_adm = p_adm.get("live_adopted")
        if not isinstance(live_adm, dict):
            errors.append("phase_preliminary.adm_profile.live_adopted must be an object")
        else:
            receipt = json.loads(read_text(ROOT / P_RECEIPT_REL, errors, P_RECEIPT_REL) or "{}")
            live_src = None
            try:
                live_src = receipt["actions"][0]["output"]["profile"]
            except (KeyError, IndexError, TypeError):
                errors.append(f"{P_RECEIPT_REL}: actions[0].output.profile not found")
            for field, want in P_LIVE_PROFILE.items():
                if live_adm.get(field) != want:
                    errors.append(f"phase_preliminary.adm_profile.live_adopted.{field} is {live_adm.get(field)!r}, expected {want!r}")
            if live_adm.get("artifact_requirements") != P_LIVE_ARTIFACT_REQUIREMENTS:
                errors.append("phase_preliminary.adm_profile.live_adopted.artifact_requirements does not equal the receipt mapping")
            for field in ("name", "adopted_at", "board_decision_id", "source"):
                if not isinstance(live_adm.get(field), str) or not live_adm[field].strip():
                    errors.append(f"phase_preliminary.adm_profile.live_adopted missing {field}")
            if live_src is not None:
                for field in ("key", "name", "id", "version", "status", "adopted_at", "board_decision_id",
                              "phase_set", "contract_kinds", "artifact_requirements"):
                    if live_adm.get(field) != live_src.get(field):
                        errors.append(f"phase_preliminary.adm_profile.live_adopted.{field} is not the receipt profile_get value")
        schema = p_adm.get("schema")
        if not isinstance(schema, dict) or schema.get("table") != "adm_profile":
            errors.append("phase_preliminary.adm_profile.schema must name the adm_profile table")
        else:
            want_columns = ["id", "tenant_id", "key", "name", "phase_set", "artifact_requirements",
                            "contract_kinds", "status", "adopted_at", "board_decision_id", "version",
                            "created_at", "updated_at"]
            if sorted(schema.get("columns") or []) != sorted(want_columns):
                errors.append("phase_preliminary.adm_profile.schema.columns does not match the adm_profile columns")
            if schema.get("status_values") != ["draft", "adopted", "retired"]:
                errors.append("phase_preliminary.adm_profile.schema.status_values must be draft, adopted, retired")
            adm_mig_text = read_text(ROOT / MIGRATION_REL, errors, MIGRATION_REL)
            if "CREATE TABLE adm_profile" not in adm_mig_text:
                errors.append(f"{MIGRATION_REL} lacks CREATE TABLE adm_profile")
            for col in want_columns:
                if col not in adm_mig_text:
                    errors.append(f"{MIGRATION_REL}: adm_profile column {col!r} not found")
        if p_adm.get("receipt_standard_row_count") != 36 or p_adm.get("seeded_standard_row_count") != 64:
            errors.append("phase_preliminary.adm_profile row counts must be 36 (receipt) and 64 (seeded standard)")
        taxonomy_text = read_text(ROOT / P_TAXONOMY_REL, errors, P_TAXONOMY_REL)
        if "reads 36 rows" not in taxonomy_text or "64 rows" not in taxonomy_text:
            errors.append(f"{P_TAXONOMY_REL}: does not state the 36-row receipt and the 64-row standard")
        if len(seed_standard) != 64:
            errors.append(f"seeded standard parsed {len(seed_standard)} rows, expected 64")
        preq = p_adm.get("phase_requirements")
        if not isinstance(preq, list) or [(r.get("phase"), r.get("plateau")) for r in preq if isinstance(r, dict)] != P_PHASE_PLATEAU:
            errors.append("phase_preliminary.adm_profile.phase_requirements must cover preliminary..h at psa/hld")
        else:
            for row in preq:
                ph, pl = row.get("phase"), row.get("plateau")
                want_receipt = list((P_LIVE_ARTIFACT_REQUIREMENTS.get(ph) or {}).get(pl, []))
                want_mandatory = sorted(k for k, v in seed_standard.items()
                                        if v[2] == ph and v[3] == pl and v[4])
                if sorted(row.get("receipt_artifact_requirements") or []) != sorted(want_receipt):
                    errors.append(f"phase_preliminary phase_requirements {ph}/{pl}: receipt requirements mismatch")
                if sorted(row.get("seeded_mandatory") or []) != want_mandatory:
                    errors.append(f"phase_preliminary phase_requirements {ph}/{pl}: seeded mandatory {row.get('seeded_mandatory')} != {want_mandatory}")
                if row.get("contract_kind") != P_LIVE_PROFILE["contract_kinds"].get(ph):
                    errors.append(f"phase_preliminary phase_requirements {ph}: contract_kind mismatch")
                if not isinstance(row.get("source"), str) or not resolve_source(row["source"]):
                    errors.append(f"phase_preliminary phase_requirements {ph}: source does not resolve")
        for field in ("status", "package_prepared", "notes", "source"):
            if not p_adm.get(field):
                errors.append(f"phase_preliminary.adm_profile missing {field}")
    treg = phase_p.get("terminology_register")
    if not isinstance(treg, dict):
        errors.append("phase_preliminary.terminology_register must be an object")
    else:
        if "artifact_type_key" in treg:
            errors.append("phase_preliminary.terminology_register must not invent an artifact_type_key")
        tstatus = str(treg.get("status", "")).lower()
        if "prepared" not in tstatus or "no live" not in tstatus:
            errors.append("phase_preliminary.terminology_register status must state prepared package content and no live row")
        terms = treg.get("terms")
        if not isinstance(terms, list) or [t.get("id") for t in terms if isinstance(t, dict)] != P_TERM_IDS:
            errors.append(f"phase_preliminary.terminology_register terms must be {P_TERM_IDS[0]}..{P_TERM_IDS[-1]}")
            terms = terms if isinstance(terms, list) else []
        seen_terms = set()
        for term in terms:
            if not isinstance(term, dict):
                errors.append("phase_preliminary.terminology_register term is not an object")
                continue
            tid = term.get("id")
            for field in ("term", "definition", "quote", "source"):
                if not isinstance(term.get(field), str) or not term[field].strip():
                    errors.append(f"phase_preliminary terminology {tid}: missing {field}")
            label = f"phase_preliminary terminology {tid}"
            if isinstance(term.get("source"), str) and resolve_source(term["source"]):
                texts = file_texts(cited_paths(term["source"]), errors, label)
                quote = str(term.get("quote", ""))
                if quote and not any(quote in content for _path, content in texts):
                    errors.append(f"{label}: quote is not stated in its cited source {cited_paths(term['source'])}")
            elif isinstance(term.get("source"), str):
                errors.append(f"{label}: source does not resolve: {term['source']!r}")
            tname = str(term.get("term", ""))
            if tname in seen_terms:
                errors.append(f"{label}: duplicate term {tname!r}")
            seen_terms.add(tname)
    plan = phase_p.get("capability_project_plan")
    if not isinstance(plan, dict):
        errors.append("phase_preliminary.capability_project_plan must be an object")
    else:
        pstatus = str(plan.get("status", "")).lower()
        if "prepared" not in pstatus or "no live" not in pstatus:
            errors.append("phase_preliminary.capability_project_plan status must state prepared package content and no live row")
        programme_text = read_text(ROOT / P_PROGRAMME_REL, errors, P_PROGRAMME_REL)
        programme = plan.get("programme")
        if not isinstance(programme, dict) or programme.get("id") != "01a1d039-0d24-7d16-ae52-4841e96ccfac":
            errors.append("phase_preliminary.capability_project_plan.programme must name the conveyor buildout programme id")
        elif "conveyor buildout" not in programme_text or "01a1d039-0d24-7d16-ae52-4841e96ccfac" not in programme_text:
            errors.append(f"{P_PROGRAMME_REL}: programme record not found")
        tranche = plan.get("tranche")
        if not isinstance(tranche, dict) or tranche.get("number") != 17 or tranche.get("id") != "01a29281-cf55-7e8a-82bb-903f1b6a28e5":
            errors.append("phase_preliminary.capability_project_plan.tranche must be tranche 17 01a29281-cf55-7e8a-82bb-903f1b6a28e5")
        elif "Tranche 17 — Architecture buildout" not in programme_text:
            errors.append(f"{P_PROGRAMME_REL}: Tranche 17 title not found")
        summary = plan.get("summary")
        if not isinstance(summary, dict) or (summary.get("projects"), summary.get("milestones"), summary.get("work_packages")) != (5, 11, 28):
            errors.append("phase_preliminary.capability_project_plan.summary must record 5 projects, 11 milestones, 28 work packages")
        else:
            cbp = summary.get("counts_by_project")
            got_cbp = {k: (v.get("milestones"), v.get("work_packages")) for k, v in cbp.items() if isinstance(v, dict)} if isinstance(cbp, dict) else {}
            if got_cbp != P_PROJECT_COUNTS:
                errors.append(f"phase_preliminary.capability_project_plan.summary.counts_by_project is {got_cbp}, expected {P_PROJECT_COUNTS}")
        entries_p = plan.get("entries")
        if not isinstance(entries_p, list) or len(entries_p) != 16:
            errors.append("phase_preliminary.capability_project_plan.entries must hold 16 entries (5 projects + 11 milestones)")
            entries_p = entries_p if isinstance(entries_p, list) else []
        proj_rows = [e for e in entries_p if isinstance(e, dict) and e.get("category") == "project"]
        ms_rows = [e for e in entries_p if isinstance(e, dict) and e.get("category") == "milestone"]
        if [e.get("id") for e in proj_rows] != P_PROJECT_IDS:
            errors.append(f"phase_preliminary plan project entries must be {P_PROJECT_IDS}")
        if [e.get("id") for e in ms_rows] != P_MILESTONE_IDS:
            errors.append(f"phase_preliminary plan milestone entries must be {P_MILESTONE_IDS[0]}..{P_MILESTONE_IDS[-1]}")
        for entry in entries_p:
            if not isinstance(entry, dict):
                errors.append("phase_preliminary plan entry is not an object")
                continue
            eid = entry.get("id")
            for field in ("id", "category", "name", "source", "description"):
                if not isinstance(entry.get(field), str) or not entry[field].strip():
                    errors.append(f"phase_preliminary plan {eid}: missing {field}")
            if isinstance(entry.get("name"), str) and entry["name"] not in programme_text:
                errors.append(f"phase_preliminary plan {eid}: name is not in {P_PROGRAMME_REL}: {entry['name']!r}")
            if entry.get("category") == "project":
                if not isinstance(entry.get("project_id"), str) or entry["project_id"] not in programme_text:
                    errors.append(f"phase_preliminary plan project {eid}: project_id not in {P_PROGRAMME_REL}")
                if not isinstance(entry.get("adm_phase"), str) or not entry["adm_phase"].strip():
                    errors.append(f"phase_preliminary plan project {eid}: missing adm_phase")
            elif entry.get("category") == "milestone":
                if entry.get("project") not in P_PROJECT_IDS:
                    errors.append(f"phase_preliminary plan milestone {eid}: unknown project {entry.get('project')!r}")
                m_wps = entry.get("work_packages")
                if not isinstance(m_wps, list) or not m_wps:
                    errors.append(f"phase_preliminary plan milestone {eid}: missing work_packages list")
                else:
                    for wid in m_wps:
                        if not re.fullmatch(r"P[1-5]\.M\d\.\d", str(wid)) or str(wid) not in programme_text:
                            errors.append(f"phase_preliminary plan milestone {eid}: bad work package id {wid!r}")
            else:
                errors.append(f"phase_preliminary plan {eid}: unknown category {entry.get('category')!r}")
        wps = plan.get("work_packages")
        if not isinstance(wps, list) or len(wps) != 28:
            errors.append("phase_preliminary.capability_project_plan.work_packages must hold 28 work packages")
            wps = wps if isinstance(wps, list) else []
        if [w.get("id") for w in wps if isinstance(w, dict)] != P_WP_IDS:
            errors.append(f"phase_preliminary plan work_packages must be {P_WP_IDS[0]}..{P_WP_IDS[-1]}")
        derived = {k: {"milestones": set(), "work_packages": 0} for k in P_PROJECT_IDS}
        for w in wps:
            if not isinstance(w, dict):
                errors.append("phase_preliminary work package is not an object")
                continue
            wid = w.get("id")
            for field in ("id", "project", "milestone", "wbs_id", "title", "issues", "source"):
                if not isinstance(w.get(field), str) or not w[field].strip():
                    errors.append(f"phase_preliminary plan work package {wid}: missing {field}")
            if w.get("project") not in P_PROJECT_IDS:
                errors.append(f"phase_preliminary plan work package {wid}: unknown project {w.get('project')!r}")
            else:
                derived[w["project"]]["work_packages"] += 1
                derived[w["project"]]["milestones"].add(w.get("milestone"))
            if not re.fullmatch(r"P[1-5]\.M\d\.\d", str(w.get("wbs_id", ""))):
                errors.append(f"phase_preliminary plan work package {wid}: bad wbs_id {w.get('wbs_id')!r}")
            elif str(w["wbs_id"]) not in programme_text:
                errors.append(f"phase_preliminary plan work package {wid}: wbs_id not in {P_PROGRAMME_REL}")
            if isinstance(w.get("title"), str) and w["title"] not in programme_text.replace("\\|", "|"):
                errors.append(f"phase_preliminary plan work package {wid}: title not in {P_PROGRAMME_REL}")
        for key, (want_ms, want_wp) in P_PROJECT_COUNTS.items():
            if derived[key]["work_packages"] != want_wp or len(derived[key]["milestones"]) != want_ms:
                errors.append(f"phase_preliminary plan WBS counts for {key} are "
                              f"{len(derived[key]['milestones'])}/{derived[key]['work_packages']}, expected {want_ms}/{want_wp}")
        roles_doc = read_text(ROOT / P_ROLES_REL, errors, P_ROLES_REL)
        roles_p = plan.get("roles")
        if not isinstance(roles_p, list) or [r.get("runtime_key") for r in roles_p if isinstance(r, dict)] != P_ROLE_KEYS:
            errors.append(f"phase_preliminary plan roles must be {P_ROLE_KEYS}")
            roles_p = roles_p if isinstance(roles_p, list) else []
        for role in roles_p:
            if not isinstance(role, dict):
                errors.append("phase_preliminary plan role is not an object")
                continue
            for field in ("role", "runtime_key", "capability", "mandate", "source"):
                if not isinstance(role.get(field), str) or not role[field].strip():
                    errors.append(f"phase_preliminary plan role {role.get('runtime_key')}: missing {field}")
            if role.get("runtime_key") and role["runtime_key"] not in roles_doc:
                errors.append(f"phase_preliminary plan role {role.get('runtime_key')}: runtime key not in {P_ROLES_REL}")
            if role.get("skill") and role["skill"] not in roles_doc:
                errors.append(f"phase_preliminary plan role {role.get('runtime_key')}: skill {role['skill']!r} not in {P_ROLES_REL}")
        caps = plan.get("capabilities")
        if not isinstance(caps, list) or len(caps) != 2:
            errors.append("phase_preliminary plan capabilities must hold the two architecture capabilities")
            caps = caps if isinstance(caps, list) else []
        for cap in caps:
            if not isinstance(cap, dict):
                errors.append("phase_preliminary plan capability is not an object")
                continue
            for field in ("key", "name", "definition", "source"):
                if not isinstance(cap.get(field), str) or not cap[field].strip():
                    errors.append(f"phase_preliminary plan capability {cap.get('key')}: missing {field}")
            if isinstance(cap.get("name"), str) and cap["name"] not in roles_doc:
                errors.append(f"phase_preliminary plan capability {cap.get('key')}: name not in {P_ROLES_REL}")
        fnds = plan.get("preliminary_foundations")
        if not isinstance(fnds, list) or len(fnds) != 6:
            errors.append("phase_preliminary plan preliminary_foundations must hold the six foundations")
            fnds = fnds if isinstance(fnds, list) else []
        assess_doc = read_text(ROOT / P_ASSESS_REL, errors, P_ASSESS_REL)
        for fnd in fnds:
            if not isinstance(fnd, dict):
                errors.append("phase_preliminary plan foundation is not an object")
                continue
            for field in ("name", "state", "source"):
                if not isinstance(fnd.get(field), str) or not fnd[field].strip():
                    errors.append(f"phase_preliminary plan foundation missing {field}")
            if isinstance(fnd.get("name"), str) and fnd["name"] not in assess_doc:
                errors.append(f"phase_preliminary plan foundation {fnd.get('name')!r} not in {P_ASSESS_REL}")
    p_artefacts = phase_p.get("artefacts")
    if not isinstance(p_artefacts, list):
        errors.append("phase_preliminary.artefacts must be a list of the three seeded mandatory Preliminary artefacts")
        p_artefacts = []
    p_by_key = {a.get("artifact_type_key"): a for a in p_artefacts if isinstance(a, dict)}
    if sorted(p_by_key) != sorted(P_ARTEFACT_KEYS):
        errors.append(f"phase_preliminary.artefacts must be {P_ARTEFACT_KEYS}, got {sorted(p_by_key)}")
    p_snapshot = {}
    try:
        p_snapshot = json.loads(read_text(ROOT / P_PRINCIPLES_SNAPSHOT_REL, errors, P_PRINCIPLES_SNAPSHOT_REL) or "{}")
    except json.JSONDecodeError as exc:
        errors.append(f"{P_PRINCIPLES_SNAPSHOT_REL}: invalid JSON: {exc}")
    p_snap_entries = {e.get("id"): e for e in p_snapshot.get("entries", []) if isinstance(e, dict)}
    if len(p_snap_entries) != 33:
        errors.append(f"{P_PRINCIPLES_SNAPSHOT_REL}: expected 33 principle entries, got {len(p_snap_entries)}")
    if not (ROOT / P_P0_MODEL_REL).is_file():
        errors.append(f"{P_P0_MODEL_REL}: missing")
    p_want_ids = [f"AP-{i:02d}" for i in range(1, 34)]
    for pkey in P_ARTEFACT_KEYS:
        art_p = p_by_key.get(pkey)
        seed_row = seed_standard.get(pkey)
        want_kind = "principles_catalog" if pkey == "principles_catalog" else "diagram"
        if not seed_row or seed_row[1:] != (want_kind, "preliminary", "psa", True):
            errors.append(f"seeded {pkey} is {seed_row}, expected {want_kind}/preliminary/psa/mandatory")
        pentries = check_artefact(art_p, f"phase_preliminary.{pkey}", seed_standard, errors)
        if len(pentries) != 33:
            errors.append(f"phase_preliminary {pkey} carries {len(pentries)} entries, expected 33")
        if [e.get("axis_a") for e in pentries if isinstance(e, dict)] != p_want_ids:
            errors.append(f"phase_preliminary {pkey} entries must be AP-01..AP-33")
        for entry in pentries:
            if not isinstance(entry, dict):
                continue
            pid = entry.get("axis_a")
            value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
            for field in ("name", "category", "source"):
                if not isinstance(value.get(field), str) or not value[field].strip():
                    errors.append(f"phase_preliminary {pkey} {pid}: missing {field}")
            if pkey == "principles_catalog":
                for field in ("statement", "description"):
                    if not isinstance(value.get(field), str) or not value[field].strip():
                        errors.append(f"phase_preliminary {pkey} {pid}: missing {field}")
                if not isinstance(value.get("derivation"), list):
                    errors.append(f"phase_preliminary {pkey} {pid}: derivation must be a list")
            elif pkey == "principle_derivation":
                if not isinstance(value.get("derivation"), list) or not value["derivation"]:
                    errors.append(f"phase_preliminary {pkey} {pid}: missing derivation list")
                if value.get("view") != "view-principle-derivation":
                    errors.append(f"phase_preliminary {pkey} {pid}: view must be view-principle-derivation")
            elif pkey == "principle_realization":
                if not isinstance(value.get("realization"), list) or not value["realization"]:
                    errors.append(f"phase_preliminary {pkey} {pid}: missing realization list")
                if value.get("view") != "view-principle-realization":
                    errors.append(f"phase_preliminary {pkey} {pid}: view must be view-principle-realization")
            snap_entry = p_snap_entries.get(str(pid))
            if snap_entry is not None and value.get("name") != snap_entry.get("short_name"):
                errors.append(f"phase_preliminary {pkey} {pid}: name does not equal the PF-1 v5 catalogue short_name")
            check_entry_grounding(entry, f"phase_preliminary {pkey} {pid}", errors)
    p_gap_ids = [g.get("id") for g in phase_p.get("gaps", []) if isinstance(g, dict)]
    if p_gap_ids != P_GAP_IDS:
        errors.append(f"phase_preliminary gaps must be {P_GAP_IDS[0]}..{P_GAP_IDS[-1]}, got {p_gap_ids}")
    for gap in phase_p.get("gaps", []):
        if not isinstance(gap, dict):
            errors.append("phase_preliminary gap is not an object")
            continue
        for field in ("text", "source"):
            if not isinstance(gap.get(field), str) or not gap[field].strip():
                errors.append(f"phase_preliminary gap {gap.get('id')}: missing {field}")
        if gap.get("scenario") != "ADMC.5":
            errors.append(f"phase_preliminary gap {gap.get('id')}: scenario must be ADMC.5")
    forbidden_live_keys(phase_p, "phase_preliminary", errors)

    # ---- Phase C (ADMC.5) ----
    phase_c = data.get("phase_c") or {}
    if phase_c.get("scenario") != "ADMC.5":
        errors.append(f"phase_c.scenario is {phase_c.get('scenario')!r}, expected 'ADMC.5'")
    c_ms = phase_c.get("measured_state")
    if not isinstance(c_ms, dict):
        errors.append("phase_c.measured_state must be an object")
    else:
        for key, want in C_MEASURED.items():
            if c_ms.get(key) != want:
                errors.append(f"phase_c.measured_state.{key} is {c_ms.get(key)!r}, expected {want!r}")
        if c_ms.get("measured_head") != "ab804c052d":
            errors.append(f"phase_c.measured_state.measured_head is {c_ms.get('measured_head')!r}, expected 'ab804c052d'")
        for field in ("measured_at", "measurement", "highest_committed_migration", "next_free_committed_id", "note", "source"):
            if not isinstance(c_ms.get(field), str) or not c_ms[field].strip():
                errors.append(f"phase_c.measured_state missing {field}")
        if c_ms.get("highest_committed_migration") != "migrations/0349_mcp_session.sql":
            errors.append("phase_c.measured_state.highest_committed_migration must be 0349_mcp_session.sql")
        if c_ms.get("next_free_committed_id") != "0350":
            errors.append("phase_c.measured_state.next_free_committed_id must be 0350")
        if c_ms.get("lifecycle") != C_LIFECYCLE:
            errors.append(f"phase_c.measured_state.lifecycle is {c_ms.get('lifecycle')!r}, expected {C_LIFECYCLE}")
        if c_ms.get("classification_counts") != C_CLASSIFICATION:
            errors.append("phase_c.measured_state.classification_counts mismatch")
        if c_ms.get("retention_counts") != C_RETENTION:
            errors.append("phase_c.measured_state.retention_counts mismatch")
        if c_ms.get("context_table_counts") != C_CONTEXT_COUNTS:
            errors.append("phase_c.measured_state.context_table_counts mismatch")
        if sum(C_CONTEXT_COUNTS.values()) != C_MEASURED["tables"]:
            errors.append("phase_c constant context counts do not sum to the table count")
        if catalogue is not None:
            for key, want in C_MEASURED.items():
                if key not in catalogue:
                    continue
                if catalogue.get(key) != want:
                    errors.append(f"{DATA_ENTITIES_REL}: measured {key} is {catalogue.get(key)!r}, expected pinned {want!r}")
            for label, want in (("context_table_counts", C_CONTEXT_COUNTS), ("lifecycle", C_LIFECYCLE),
                                ("classification_counts", C_CLASSIFICATION), ("retention_counts", C_RETENTION)):
                if catalogue.get(label) != want:
                    errors.append(f"{DATA_ENTITIES_REL}: measured {label} mismatch against pinned value")
    if "71a57e4380" in json.dumps(phase_c):
        errors.append("phase_c: stale HEAD 71a57e4380 remains in the Phase C payload")
    for art in phase_c.get("artefacts") or []:
        if not isinstance(art, dict):
            continue
        ckey = art.get("artifact_type_key")
        blob = f"{art.get('purpose', '')} {art.get('scope', '')}"
        for hit in re.findall(r"HEAD\s+`?([0-9a-f]{10})`?", blob):
            if hit != "ab804c052d":
                errors.append(f"phase_c {ckey}: purpose/scope cites stale HEAD {hit}")
        if "untracked" in blob.lower():
            errors.append(f"phase_c {ckey}: purpose/scope still calls migrations untracked")
        if ckey in ("conceptual_data", "logical_data") and "ab804c052d" not in blob:
            errors.append(f"phase_c {ckey}: purpose/scope does not state committed HEAD ab804c052d")
        if not (ROOT / "migrations/0349_mcp_session.sql").is_file():
            errors.append("committed migration 0349_mcp_session.sql is missing")
        c_migrate_text = read_text(ROOT / MIGRATE_REL, errors, MIGRATE_REL)
        if not re.search(r'\(\s*288,\s*"capability domain vocabulary"', c_migrate_text):
            errors.append(f"{MIGRATE_REL}: migration 288 pin is missing")
        if not re.search(r'\(\s*285,\s*"phase d technology artifact types"', c_migrate_text):
            errors.append(f"{MIGRATE_REL}: migration 328 pin is missing")
        review_text = read_text(ROOT / C_REVIEW_REL, errors, C_REVIEW_REL)
        review_norm = " ".join(review_text.split())
        for needle in (
            "423 tables in 13 bounded contexts", "5304 columns and 28 core entities",
            "2022 glossary terms", "1130 foreign-key relationships on 384 entities",
            "263 mutable / 149 append-only / 11 configuration lifecycle classes",
            "14 `tenancy_allowlist` tables (409 force-RLS, 14 none)",
            "335 migration files", "0349_mcp_session.sql",
        ):
            if needle not in review_norm:
                errors.append(f"{C_REVIEW_REL}: missing the committed measurement statement {needle!r}")
    darch_text = read_text(ROOT / C_DARCH_REL, errors, C_DARCH_REL)
    for heads in ("## 3. The conceptual model", "## 4. The logical model", "## 10. Physical catalogue (generated)",
                  "## 11. External stores (the dissemination view)"):
        if heads not in darch_text:
            errors.append(f"{C_DARCH_REL}: missing section {heads!r}")
    c_arts = phase_c.get("artefacts")
    if not isinstance(c_arts, list):
        errors.append("phase_c.artefacts must be a list")
        c_arts = []
    by_c = {a.get("artifact_type_key"): a for a in c_arts if isinstance(a, dict)}
    if sorted(by_c) != sorted(C_EXPECTED_ARTEFACT_KEYS):
        errors.append(f"phase_c.artefacts must be {C_EXPECTED_ARTEFACT_KEYS}, got {sorted(by_c)}")
    conceptual_entries: list = []
    dd_entries: list = []
    for key in C_ARTEFACT_KEYS:
        art = by_c.get(key)
        seed_row = seed_standard.get(key)
        if not seed_row or seed_row[1:] != ("diagram", "c", "hld", False):
            errors.append(f"seeded {key} is {seed_row}, expected diagram/c/hld/non-mandatory")
        entries_c = check_artefact(art, f"phase_c.{key}", seed_standard, errors, allow_non_mandatory=True)
        if len(entries_c) != C_ENTRY_COUNTS[key]:
            errors.append(f"phase_c {key} carries {len(entries_c)} entries, expected {C_ENTRY_COUNTS[key]}")
        prefix = C_PREFIX[key]
        want_ids = [f"{prefix}-{i:02d}" for i in range(1, C_ENTRY_COUNTS[key] + 1)]
        if [e.get("axis_a") for e in entries_c if isinstance(e, dict)] != want_ids:
            errors.append(f"phase_c {key} entries must be {want_ids[0]}..{want_ids[-1]}")
        if key == "conceptual_data":
            conceptual_entries = [e for e in entries_c if isinstance(e, dict)]
        if key == "data_dissemination":
            dd_entries = [e for e in entries_c if isinstance(e, dict)]
        for entry in entries_c:
            if not isinstance(entry, dict):
                continue
            eid = entry.get("axis_a")
            value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
            for field in ("category", "name", "description", "source"):
                if not isinstance(value.get(field), str) or not value[field].strip():
                    errors.append(f"phase_c {key} {eid}: missing {field}")
            if isinstance(value.get("source"), str) and value["source"].strip():
                check_grounding(value["source"], str(value.get("name", "")), str(value.get("description", "")),
                                f"phase_c {key} {eid}", errors)
            if key == "conceptual_data":
                ctxs = value.get("contexts")
                if not isinstance(ctxs, list) or not ctxs:
                    errors.append(f"phase_c conceptual_data {eid}: missing contexts")
                else:
                    want_counts = {c: C_CONTEXT_COUNTS.get(c) for c in ctxs}
                    if value.get("context_table_counts") != want_counts:
                        errors.append(f"phase_c conceptual_data {eid}: context_table_counts {value.get('context_table_counts')} != {want_counts}")
                    want_total = sum(int(v) for v in (value.get("context_table_counts") or {}).values() if isinstance(v, int))
                    if f"Measured tables: {want_total} across " not in str(value.get("description", "")):
                        errors.append(f"phase_c conceptual_data {eid}: description lacks measured table total {want_total}")
                    if not isinstance(value.get("section"), str) or not value["section"].strip():
                        errors.append(f"phase_c conceptual_data {eid}: missing section")
            elif key == "logical_data":
                if not isinstance(value.get("section"), str) or not value["section"].strip():
                    errors.append(f"phase_c logical_data {eid}: missing section")
            elif key == "data_dissemination":
                if eid in [f"DD-{i:02d}" for i in range(1, 8)]:
                    if value.get("category") != "external_store":
                        errors.append(f"phase_c data_dissemination {eid}: category must be external_store")
                    for field in ("store_kind", "owner", "boundary", "retention_class", "access_path"):
                        if not isinstance(value.get(field), str) or not value[field].strip():
                            errors.append(f"phase_c data_dissemination {eid}: missing {field}")
                elif value.get("category") != "dissemination_rule":
                    errors.append(f"phase_c data_dissemination {eid}: category must be dissemination_rule")
            if catalogue is not None:
                counts = value.get("counts") if isinstance(value.get("counts"), dict) else {}
                description = str(value.get("description", ""))
                if key == "logical_data":
                    if eid == "LD-03":
                        want = {"core_entities": catalogue["core_entities"]}
                        if counts != want:
                            errors.append(f"phase_c logical_data LD-03: counts {counts!r} != measured catalogue {want!r}")
                    elif eid == "LD-04":
                        want = {"contexts": catalogue["contexts"], "context_table_counts": catalogue["context_table_counts"]}
                        if counts != want:
                            errors.append(f"phase_c logical_data LD-04: counts {counts!r} != measured catalogue {want!r}")
                        for ctx, n in catalogue["context_table_counts"].items():
                            if f"{ctx} {n}" not in description:
                                errors.append(f"phase_c logical_data LD-04: description lacks measured '{ctx} {n}'")
                    elif eid == "LD-05":
                        want = {"force_rls_tables": catalogue["force_rls_tables"], "tenancy_allowlist": catalogue["tenancy_allowlist"]}
                        if counts != want:
                            errors.append(f"phase_c logical_data LD-05: counts {counts!r} != measured catalogue {want!r}")
                        for needle in (f"{catalogue['force_rls_tables']} force-RLS", f"{catalogue['tenancy_allowlist']} none"):
                            if needle not in description:
                                errors.append(f"phase_c logical_data LD-05: description lacks measured '{needle}'")
                    elif eid == "LD-06":
                        want = {"lifecycle": catalogue["lifecycle"], "retention_counts": catalogue["retention_counts"],
                                "classifications": catalogue["classification_counts"]}
                        if counts != want:
                            errors.append("phase_c logical_data LD-06: counts mismatch against measured catalogue")
                        lc = catalogue["lifecycle"]
                        needle = f"mutable {lc['mutable']}, append-only {lc['append_only']}, configuration {lc['configuration']}"
                        if needle not in description:
                            errors.append(f"phase_c logical_data LD-06: description lacks measured '{needle}'")
                    elif eid == "LD-10":
                        want = {k: catalogue[k] for k in ("tables", "contexts", "columns", "core_entities",
                                                          "glossary_terms", "fk_relationships", "entities_with_fk")}
                        if counts != want:
                            errors.append(f"phase_c logical_data LD-10: counts {counts!r} != measured catalogue {want!r}")
                        for needle in (
                            f"{catalogue['tables']} tables in {catalogue['contexts']} bounded contexts",
                            f"{catalogue['columns']} columns",
                            f"{catalogue['core_entities']} core entities",
                            f"{catalogue['glossary_terms']} glossary terms",
                            f"{catalogue['fk_relationships']} foreign-key relationships on {catalogue['entities_with_fk']} entities",
                            f"{catalogue['force_rls_tables']} force-RLS, {catalogue['tenancy_allowlist']} none",
                        ):
                            if needle not in description:
                                errors.append(f"phase_c logical_data LD-10: description lacks measured '{needle}'")
                    elif eid == "LD-11":
                        want = {"external_stores": catalogue["external_stores"]}
                        if counts != want:
                            errors.append(f"phase_c logical_data LD-11: counts {counts!r} != measured catalogue {want!r}")
                elif key == "data_dissemination" and eid == "DD-09":
                    want = {"classification_counts": catalogue["classification_counts"],
                            "retention_counts": catalogue["retention_counts"]}
                    got = {k: counts.get(k) for k in ("classification_counts", "retention_counts")}
                    if got != want or set(counts) - {"classification_counts", "retention_counts", "rule"}:
                        errors.append("phase_c data_dissemination DD-09: counts mismatch against measured catalogue")
                    cl = catalogue["classification_counts"]
                    rt = catalogue["retention_counts"]
                    rule_text = str(counts.get("rule", ""))
                    rule_checks = (
                        ("classification counts", f"public {cl['public']}, internal {cl['internal']}, confidential {cl['confidential']}, restricted {cl['restricted']}"),
                        ("retention counts", f"tenant-lifetime {rt['tenant_lifetime']}, permanent {rt['permanent']}, operational {rt['operational']}, snapshot-window {rt['snapshot_window']}"),
                        ("committed HEAD ab804c052d", "committed HEAD ab804c052d"),
                    )
                    for check_name, needle in rule_checks:
                        if needle not in rule_text:
                            errors.append(f"phase_c data_dissemination DD-09: rule text lacks measured {check_name}")
                    if "71a57e4380" in rule_text:
                        errors.append("phase_c data_dissemination DD-09: rule text cites stale HEAD 71a57e4380")
    cat_art = by_c.get(C_MANDATORY_KEY)
    cat_seed = seed_standard.get(C_MANDATORY_KEY)
    if not cat_seed or cat_seed[1:] != ("catalog", "c", "hld", True):
        errors.append(f"seeded {C_MANDATORY_KEY} is {cat_seed}, expected catalog/c/hld/mandatory")
    cat_entries = check_artefact(cat_art, "phase_c.data_entity_catalog", seed_standard, errors)
    if [e.get("axis_a") for e in cat_entries if isinstance(e, dict)] != C_CONTEXT_ORDER:
        errors.append(f"phase_c data_entity_catalog entries must be the 13 bounded contexts in catalogue order: {C_CONTEXT_ORDER}")
    for entry in cat_entries:
        if not isinstance(entry, dict):
            continue
        cid = entry.get("axis_a")
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        for field in ("name", "category", "owns", "description", "source"):
            if not isinstance(value.get(field), str) or not value[field].strip():
                errors.append(f"phase_c data_entity_catalog {cid}: missing {field}")
        if value.get("category") != "bounded_context":
            errors.append(f"phase_c data_entity_catalog {cid}: category must be bounded_context")
        if value.get("name") != cid:
            errors.append(f"phase_c data_entity_catalog {cid}: name must equal the context code")
        if value.get("table_count") != C_CONTEXT_COUNTS.get(cid):
            errors.append(f"phase_c data_entity_catalog {cid}: table_count {value.get('table_count')!r} != pinned {C_CONTEXT_COUNTS.get(cid)!r}")
        want_desc = f"{C_CONTEXT_COUNTS.get(cid)} tables in the pinned"
        if want_desc not in str(value.get("description", "")):
            errors.append(f"phase_c data_entity_catalog {cid}: description lacks measured '{want_desc}'")
        if catalogue is not None:
            core_list = value.get("core_entities")
            if not isinstance(core_list, list):
                errors.append(f"phase_c data_entity_catalog {cid}: core_entities must be a list")
            elif sorted(str(x) for x in core_list) != catalogue["core_entities_by_context"].get(cid, []):
                errors.append(f"phase_c data_entity_catalog {cid}: core_entities do not match the catalogue")
        if value.get("measured_head") != "ab804c052d":
            errors.append(f"phase_c data_entity_catalog {cid}: measured_head must be ab804c052d")
        check_entry_grounding(entry, f"phase_c data_entity_catalog {cid}", errors)
    covered_contexts = set()
    for entry in conceptual_entries:
        value = entry.get("value") if isinstance(entry.get("value"), dict) else {}
        ctxs = value.get("contexts") if isinstance(value.get("contexts"), list) else []
        covered_contexts.update(str(c) for c in ctxs)
    if covered_contexts != set(C_CONTEXT_COUNTS) - {"organisation"}:
        errors.append(f"phase_c conceptual_data contexts are {sorted(covered_contexts)}, expected the 12 contexts described in §3 without organisation")
    store_names = [e.get("axis_b") for e in dd_entries[:7] if isinstance(e, dict)]
    if store_names != C_EXTERNAL_STORE_NAMES:
        errors.append(f"phase_c data_dissemination external stores are {store_names}, expected {C_EXTERNAL_STORE_NAMES}")
    c_gap_ids = [g.get("id") for g in phase_c.get("gaps", []) if isinstance(g, dict)]
    if c_gap_ids != C_GAP_IDS:
        errors.append(f"phase_c gaps must be {C_GAP_IDS[0]}..{C_GAP_IDS[-1]}, got {c_gap_ids}")
    for gap in phase_c.get("gaps", []):
        if not isinstance(gap, dict):
            errors.append("phase_c gap is not an object")
            continue
        for field in ("text", "source"):
            if not isinstance(gap.get(field), str) or not gap[field].strip():
                errors.append(f"phase_c gap {gap.get('id')}: missing {field}")
        if gap.get("scenario") != "ADMC.5":
            errors.append(f"phase_c gap {gap.get('id')}: scenario must be ADMC.5")
    forbidden_live_keys(phase_c, "phase_c", errors)

    # ---- gap-register closure state (2026-12-22 session 19; Phase F/G 2026-12-22; Preliminary/Phase C 2026-12-22; live-executed session 30 2026-12-25) ----
    CLOSED = {"ADM-D-GAP-01", "ADM-D-GAP-02", "ADM-D-GAP-03",
              "ADM-E-GAP-01", "ADM-E-GAP-02", "ADM-E-GAP-03", "ADM-E-GAP-04",
              "ADM-E-GAP-05", "ADM-E-GAP-06", "ADM-E-GAP-07", "ADM-E-GAP-08",
              "ADM-H-GAP-03", "ADM-A-GAP-02", "ADM-A-GAP-03", "ADM-A-GAP-04",
              "ADM-A-GAP-05", "ADM-A-GAP-07",
              "ADM-F-GAP-01", "ADM-F-GAP-02", "ADM-G-GAP-01", "ADM-G-GAP-02",
              "ADM-G-GAP-03", "ADM-G-GAP-04",
              "ADM-P-GAP-01", "ADM-P-GAP-02", "ADM-P-GAP-03",
              "ADM-C-GAP-01", "ADM-C-GAP-02", "ADM-C-GAP-03", "ADM-C-GAP-04",
              "ADM-C-GAP-06",
              "ADM-B-GAP-01", "ADM-B-GAP-03",
              # live-executed 2026-12-29 (reopen #3111): the CONVEYOR-STRATEGY model published
              "ADM-B-GAP-04",
              # live-executed 2026-12-25 (session 30)
              "ADM-A-GAP-01", "ADM-A-GAP-06", "ADM-C-GAP-05", "ADM-D-GAP-04",
              "ADM-E-GAP-09", "ADM-H-GAP-04", "ADM-P-GAP-04", "ADM-P-GAP-05",
              "ADM-P-GAP-07"}
    # Closed locally on 2026-12-23 by a documentation change (no live act): the organisation
    # bounded-context conceptual description in data-architecture.md §3.11 (ADM-C-GAP-06).
    CLOSED_LOCALLY = {"ADM-C-GAP-06"}
    # Closed live-executed 2026-12-25 (session 30): the archived session-30 live-act evidence pack.
    LIVE_EXECUTED_2026_12_25 = {"ADM-A-GAP-01", "ADM-A-GAP-06", "ADM-C-GAP-05",
                                "ADM-D-GAP-04", "ADM-E-GAP-09", "ADM-H-GAP-04",
                                "ADM-P-GAP-04", "ADM-P-GAP-05", "ADM-P-GAP-07"}
    # Closed live-executed 2026-12-29 (reopen #3111): the CONVEYOR-STRATEGY Business-layer model
    # published revision seq 4 with its Architecture Board decision and validation.
    LIVE_EXECUTED_2026_12_29 = {"ADM-B-GAP-04"}
    LIVE_PENDING = {"ADM-B-GAP-02", "ADM-C-GAP-07", "ADM-F-GAP-03",
                    "ADM-F-GAP-04", "ADM-G-GAP-05", "ADM-G-GAP-06", "ADM-G-GAP-07",
                    "ADM-H-GAP-01", "ADM-H-GAP-02", "ADM-P-GAP-06"}
    all_gap_ids: list[str] = []
    all_gap_texts: list[str] = []
    for phase_name in ("phase_d", "phase_e", "phase_h", "phase_a", "phase_b", "phase_f",
                       "phase_g", "phase_preliminary", "phase_c"):
        for gap in (data.get(phase_name) or {}).get("gaps", []) or []:
            if not isinstance(gap, dict):
                continue
            gid = gap.get("id")
            if gid:
                all_gap_ids.append(str(gid))
            text = str(gap.get("text", ""))
            all_gap_texts.append(text)
            if gid not in CLOSED and gid not in LIVE_PENDING:
                errors.append(f"{phase_name} gap {gid}: not classified in the closure-state sets")
            if gid in CLOSED:
                if gid in CLOSED_LOCALLY:
                    if "closed-locally 2026-12-23" not in text:
                        errors.append(f"{phase_name} gap {gid}: a locally-closed row must say closed-locally 2026-12-23 in the payload text")
                elif gid in LIVE_EXECUTED_2026_12_25:
                    if "closed 2026-12-25" not in text:
                        errors.append(f"{phase_name} gap {gid}: a live-executed row must say closed 2026-12-25 in the payload text")
                elif gid in LIVE_EXECUTED_2026_12_29:
                    if "closed 2026-12-29" not in text:
                        errors.append(f"{phase_name} gap {gid}: a live-executed row must say closed 2026-12-29 in the payload text")
                elif "closed 2026-12-22" not in text:
                    errors.append(f"{phase_name} gap {gid}: a closed row must say closed 2026-12-22 in the payload text")
            if gid in LIVE_PENDING:
                if "closed 2026-12-22" in text:
                    errors.append(f"{phase_name} gap {gid}: a live-pending row must not claim closed")
                if "live-pending" not in text.lower():
                    errors.append(f"{phase_name} gap {gid}: a live-pending row must state the literal 'live-pending'")
    if len(all_gap_ids) != 53 or len(set(all_gap_ids)) != 53:
        errors.append(f"gap register must hold 53 unique rows, got {len(all_gap_ids)} ({len(set(all_gap_ids))} unique)")
    if len(CLOSED) != 43 or len(LIVE_PENDING) != 10:
        errors.append(f"closure-state sets must hold 43 closed and 10 live-pending, got {len(CLOSED)}/{len(LIVE_PENDING)}")
    if set(CLOSED) - set(all_gap_ids) or set(LIVE_PENDING) - set(all_gap_ids):
        errors.append("closure-state sets name gap ids that are absent from the payload")

    # ---- mandatory seeded artefact-type coverage (fail closed naming the key) ----
    # A mandatory key is covered only by (a) a prepared artefact inside the phase matching the
    # key's seeded phase that passes the existing check_artefact shape, or (b) a structured gap
    # row in that same phase with an id ADM-<phase letter>-GAP-NN whose text names the key as a
    # backticked token (or in an explicit key field). Free-text mentions elsewhere do not count.
    phase_gap_letters = {
        "preliminary": "P", "a": "A", "b": "B", "c": "C", "d": "D",
        "e": "E", "f": "F", "g": "G", "h": "H",
    }

    def phase_artefact_candidates(phase_obj) -> list:
        candidates = []
        single = phase_obj.get("artefact")
        if isinstance(single, dict):
            candidates.append(single)
        many = phase_obj.get("artefacts")
        if isinstance(many, list):
            candidates.extend(item for item in many if isinstance(item, dict))
        return candidates

    def gap_row_covers_key(gap, key: str) -> bool:
        if gap.get("key") == key or gap.get("artifact_type_key") == key:
            return True
        text = gap.get("text")
        if not isinstance(text, str):
            return False
        if re.search(r"`" + re.escape(key) + r"`", text):
            return True
        return re.search(r"\bkey\s*:\s*`?" + re.escape(key) + r"`?(?![A-Za-z0-9_])", text) is not None

    for mandatory_key in sorted(k for k, v in seed_standard.items() if v[4]):
        _name, _kind, phase_code, _plateau, _mandatory = seed_standard[mandatory_key]
        phase_name = "phase_preliminary" if phase_code == "preliminary" else f"phase_{phase_code}"
        phase_obj = data.get(phase_name)
        covered = False
        if isinstance(phase_obj, dict):
            for candidate in phase_artefact_candidates(phase_obj):
                if candidate.get("artifact_type_key") != mandatory_key:
                    continue
                entries = candidate.get("entries")
                status = str(candidate.get("status", "")).lower()
                if not (status.startswith("draft") or status.startswith("prepared")):
                    continue
                if not isinstance(entries, list) or not entries:
                    continue
                shape_errors: list[str] = []
                checked = check_artefact(
                    candidate,
                    f"{phase_name} {mandatory_key} mandatory coverage",
                    seed_standard,
                    shape_errors,
                )
                if not shape_errors and checked:
                    covered = True
                    break
            if not covered:
                letter = phase_gap_letters.get(phase_code)
                gaps = phase_obj.get("gaps")
                if letter and isinstance(gaps, list):
                    gap_id = re.compile(rf"ADM-{letter}-GAP-\d\d")
                    for gap in gaps:
                        if not isinstance(gap, dict):
                            continue
                        row_id = gap.get("id")
                        if not isinstance(row_id, str) or not gap_id.fullmatch(row_id):
                            continue
                        if gap_row_covers_key(gap, mandatory_key):
                            covered = True
                            break
        if not covered:
            letter = phase_gap_letters.get(phase_code, phase_code.upper())
            errors.append(
                f"mandatory seeded artifact_type_key {mandatory_key!r} has neither a prepared artefact "
                f"in {phase_name} passing the artefact shape nor a structured ADM-{letter}-GAP-NN row "
                "naming it (backticked token or key field)"
            )

    # ---- highest-migration source and range guards on the JSON ----
    for label, gaps_list, gid in (
        ("phase_c", (data.get("phase_c") or {}).get("gaps") or [], "ADM-C-GAP-04"),
        ("phase_f", (data.get("phase_f") or {}).get("gaps") or [], "ADM-F-GAP-02"),
    ):
        for gap in gaps_list:
            if isinstance(gap, dict) and gap.get("id") == gid:
                if "migrations/0349_mcp_session.sql" not in str(gap.get("source", "")):
                    errors.append(f"{label} gap {gid}: source does not cite the highest committed migration 0349")
    payload_text = json.dumps(data, ensure_ascii=False)
    for stale_range in ("0258–265", "0258–0265", "0258–0266"):
        if stale_range in payload_text:
            errors.append(f"ADM-PHASE-ARTEFACTS.json: stale migration range {stale_range!r} implies 0262 exists")

    # ---- markdown doc checks ----
    if doc_text:
        for stale_head in ("b6d109b07c", "71a57e4380"):
            if stale_head in doc_text:
                errors.append(f"ADM-PHASES.md: stale HEAD {stale_head} remains")
        for stale_end in ("ending `0257_locale_catalog.sql`", "ending 0257_locale_catalog.sql", "ending 0256", "ending 0265", "ending `0265", "vector pin 265", "migrate.rs pin 265", "next free 0266", "next free committed id `0266`"):
            if stale_end in doc_text:
                errors.append(f"ADM-PHASES.md: stale highest-migration ending {stale_end!r}")
        for stale_range in ("0258–0265", "`0258`–`0265`", "0258–265", "0258–0266", "`0258`–`0266`"):
            if stale_range in doc_text:
                errors.append(f"ADM-PHASES.md: stale migration range {stale_range!r} implies 0262 exists")
        for marker in DOC_SECTIONS:
            if marker not in doc_text:
                errors.append(f"ADM-PHASES.md: missing section {marker!r}")
        for scenario in ("ADMC.1", "ADMC.2", "ADMC.3", "ADMC.4", "ADMC.5", "ADMC.6"):
            if scenario not in doc_text:
                errors.append(f"ADM-PHASES.md: does not name scenario {scenario}")
        check_model_count_prose(doc_text, "ADM-PHASES.md")
        for needle in (
            "Technology baseline",
            "Technology target",
            "`technology_standards`",
            "`gap_analysis`",
            "candidate_solutions",
            "change triggers",
            "CHG-01",
            "Statement of Architecture Work",
            "`stakeholder_map`",
            "`requirements_catalog`",
            "`implementation_migration_plan`",
            "`compliance_review`",
            "Phase F — Migration Planning",
            "Phase G — Implementation Governance",
            "architecture_soi_missing",
            "architecture_review_missing",
            "architecture_artifact_model_stale",
            "0349_mcp_session.sql",
            "0285_phase_d_technology_artifact_types.sql",
            "P-tranche-16",
            "plan | do | check | act",
            "100 of 153",
            "143 elements / 270 relationships / 4 views",
            "Preliminary — establishment",
            "Phase C — Data Architecture",
            "conveyor-software-delivery",
            "terminology register",
            "architecture capability project plan",
            "`conceptual_data`",
            "`logical_data`",
            "`data_dissemination`",
            "423 tables",
            "5304 columns",
            "ADM-P-GAP-01",
            "ADM-C-GAP-01",
            "Phase B — Business Architecture",
            "business_capability_map",
            "business_use_case",
            "process_flow",
            "`principles_catalog`",
            "`principle_derivation`",
            "`principle_realization`",
            "`data_entity_catalog`",
            "ADM-B-GAP-01",
            "ADM-B-GAP-04",
            "53 recorded GAP rows",
            "43 closed and 10 open",
        ):
            if needle not in doc_text:
                errors.append(f"ADM-PHASES.md: missing {needle!r}")
        # The Phase C markdown tables must carry the pinned per-context counts too: the §9.2 CD
        # rows (context (...), pair values and trailing total) and the §9.5 bounded-context rows.
        for m in re.finditer(r"(?m)^\| `(CD-\d\d)` \| ([^|]+) \| [^|]+ \| [^|]+ \| [^|]* \| (\d+) \|$", doc_text):
            pairs = re.findall(r"`([a-z_]+)` \((\d+)\)", m.group(2))
            if not pairs:
                errors.append(f"ADM-PHASES.md {m.group(1)} row names no bounded context count")
                continue
            for ctx, count in pairs:
                if ctx not in C_CONTEXT_COUNTS:
                    errors.append(f"ADM-PHASES.md {m.group(1)} names unknown context {ctx!r}")
                elif int(count) != C_CONTEXT_COUNTS[ctx]:
                    errors.append(f"ADM-PHASES.md {m.group(1)} {ctx} count {count} != pinned {C_CONTEXT_COUNTS[ctx]}")
            total = sum(int(c) for _, c in pairs if _ in C_CONTEXT_COUNTS)
            if int(m.group(3)) != total:
                errors.append(f"ADM-PHASES.md {m.group(1)} total {m.group(3)} != sum of its contexts {total}")
        sec95 = doc_text.split("### 9.5", 1)[-1].split("### 9.6", 1)[0] if "### 9.5" in doc_text else ""
        for ctx, want in C_CONTEXT_COUNTS.items():
            row = re.search(rf"(?m)^\| `{ctx}` \| [^|\n]+ \| (\d+) \|", sec95)
            if not row:
                errors.append(f"ADM-PHASES.md §9.5 has no bounded-context row for {ctx}")
            elif int(row.group(1)) != want:
                errors.append(f"ADM-PHASES.md §9.5 row {ctx} count {row.group(1)} != pinned {want}")
        ld06_match = re.search(r"(?m)^\| `LD-06` \|.*$", doc_text)
        if not ld06_match:
            errors.append("ADM-PHASES.md: missing the LD-06 row")
        else:
            for needle in (f"mutable {C_LIFECYCLE['mutable']}", f"append-only {C_LIFECYCLE['append_only']}",
                           f"configuration {C_LIFECYCLE['configuration']}"):
                if needle not in ld06_match.group(0):
                    errors.append(f"ADM-PHASES.md LD-06 row lacks measured '{needle}'")
        dd09_match = re.search(r"(?m)^\| `DD-09` \|.*$", doc_text)
        if not dd09_match:
            errors.append("ADM-PHASES.md: missing the DD-09 row")
        else:
            for needle in (f"internal {C_CLASSIFICATION['internal']}", f"confidential {C_CLASSIFICATION['confidential']}",
                           f"restricted {C_CLASSIFICATION['restricted']}", f"tenant-lifetime {C_RETENTION['tenant_lifetime']}",
                           f"permanent {C_RETENTION['permanent']}", f"operational {C_RETENTION['operational']}",
                           f"snapshot-window {C_RETENTION['snapshot_window']}"):
                if needle not in dd09_match.group(0):
                    errors.append(f"ADM-PHASES.md DD-09 row lacks measured '{needle}'")
        doc_markers = set()
        doc_markers.update(i.get("id") for i in baseline if isinstance(i, dict) and i.get("id"))
        doc_markers.update(i.get("id") for i in target if isinstance(i, dict) and i.get("id"))
        doc_markers.update(e.get("axis_a") for e in d_entries if isinstance(e, dict) and e.get("axis_a"))
        doc_markers.update(r.get("prior_id") for r in recon if isinstance(r, dict) and r.get("prior_id"))
        doc_markers.update(e.get("axis_a") for e in ga_entries if isinstance(e, dict) and e.get("axis_a"))
        doc_markers.update(e.get("axis_a") for e in cs_entries if isinstance(e, dict) and e.get("axis_a"))
        doc_markers.update(t_ids)
        for art in h_by_key.values():
            for entry in art.get("entries", []) or []:
                if isinstance(entry, dict) and entry.get("axis_a"):
                    doc_markers.add(entry["axis_a"])
        doc_markers.update(e.get("axis_a") for e in sh_entries if isinstance(e, dict) and e.get("axis_a"))
        doc_markers.update(e.get("axis_a") for e in rq_entries if isinstance(e, dict) and e.get("axis_a"))
        doc_markers.update(e.get("axis_a") for e in f_entries if isinstance(e, dict) and e.get("axis_a"))
        doc_markers.update(e.get("axis_a") for e in g_entries if isinstance(e, dict) and e.get("axis_a"))
        for term in (phase_p.get("terminology_register") or {}).get("terms", []) or []:
            if isinstance(term, dict) and term.get("id"):
                doc_markers.add(term["id"])
        plan_doc = phase_p.get("capability_project_plan") or {}
        for entry in plan_doc.get("entries", []) or []:
            if isinstance(entry, dict) and entry.get("id"):
                doc_markers.add(entry["id"])
        for wp in plan_doc.get("work_packages", []) or []:
            if isinstance(wp, dict) and wp.get("id"):
                doc_markers.add(wp["id"])
        for art_b in phase_b.get("artefacts", []) or []:
            if isinstance(art_b, dict):
                for entry in art_b.get("entries", []) or []:
                    if isinstance(entry, dict) and entry.get("axis_a"):
                        doc_markers.add(entry["axis_a"])
        for art_c in phase_c.get("artefacts", []) or []:
            if isinstance(art_c, dict):
                for entry in art_c.get("entries", []) or []:
                    if isinstance(entry, dict) and entry.get("axis_a"):
                        doc_markers.add(entry["axis_a"])
        for phase_name in ("phase_d", "phase_e", "phase_h", "phase_a", "phase_b", "phase_f",
                           "phase_g", "phase_preliminary", "phase_c"):
            for gap in (data.get(phase_name) or {}).get("gaps", []) or []:
                if isinstance(gap, dict) and gap.get("id"):
                    doc_markers.add(gap["id"])
        for marker in sorted(doc_markers):
            if marker not in doc_text:
                errors.append(f"ADM-PHASES.md: does not name {marker}")
        low_doc = doc_text.lower()
        for needle in ("prepared — live-pending", "no approval", "content_hash"):
            if needle not in low_doc:
                errors.append(f"ADM-PHASES.md: does not state {needle!r}")
        for hit in principle_violations(doc_text):
            errors.append(f"ADM-PHASES.md: legacy principle id cited: {hit!r}")
    for hit in principle_violations(json.dumps(data)):
        errors.append(f"ADM-PHASE-ARTEFACTS.json: legacy principle id cited: {hit!r}")

    if errors:
        print(f"FAIL: {len(errors)} error(s) in {payload_path.name}")
        for e in errors[:120]:
            print("  - " + e)
        if len(errors) > 120:
            print(f"  ... and {len(errors) - 120} more")
        return 1
    print(
        "PASS: ADM phase coverage content #3157 is authored and source-grounded: "
        f"Phase D {len(baseline)} baseline + {len(target)} target items, {len(d_entries)} technology_standards entries; "
        f"Phase E {len(recon)} COA-N reconciliation rows, {len(ga_entries)} gap_analysis entries, "
        f"{len(cs_entries)} candidate_solutions entries; Phase H {len(triggers)} change triggers, CHG-01, prepared "
        "request_for_architecture; Phase A prepared Statement of Architecture Work, "
        f"{len(sh_entries)} stakeholder_map entries (11 authored edges), {len(rq_entries)} requirements_catalog entries; "
        f"Phase F {len(f_entries)} implementation_migration_plan entries (migration 349 measured, 4 gaps); "
        f"Phase G {len(g_entries)} compliance_review entries (6 compliance levels, PT-2 prepared acts, 7 gaps); "
        "Preliminary live-adopted adm_profile conveyor-software-delivery v3 cited, 34 terminology terms, "
        "architecture capability project plan 5 projects / 11 milestones / 28 work packages, and 3 mandatory "
        "artefacts principles_catalog/principle_derivation/principle_realization (33 entries each, 7 gaps); "
        "Phase C conceptual_data 10 + logical_data 12 + data_dissemination 10 entries plus data_entity_catalog "
        "13 entries (423 tables measured, 7 gaps); Phase B business_capability_map 24 entries + 3 optional views "
        "+ 2 notation keys (4 gaps); 53 gap rows (43 closed, 10 live-pending); all 18 mandatory seeded keys covered; "
        "model 143/270/4; prepared/live-pending, no approval claimed"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
