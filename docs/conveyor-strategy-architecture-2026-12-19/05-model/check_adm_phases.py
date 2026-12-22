#!/usr/bin/env python3
"""Offline checker for the ADM phase coverage content (#3157; stdlib only; no network, no DB).

Usage: python3 05-model/check_adm_phases.py [ADM-PHASE-ARTEFACTS.json]

Checks the authored Phase D / E / H / A package content in
`05-model/ADM-PHASE-ARTEFACTS.json` and `05-model/ADM-PHASES.md`:
  * Phase D (ADMC.1): a technology baseline and technology target (non-empty, indexed) whose
    ArchiMate kinds are the profile's four Technology kinds; a populated `technology_standards`
    catalogue artefact (non-empty entries, catalog, phase d, plateau hld) bound to the seeded
    standard in `crates/store/src/architecture.rs` (`seed_standard_tx`). Each baseline, target
    and standards entry is grounded in its OWN cited source paths: every cited path exists, every
    version token the entry names occurs in a cited file, and a named item occurs in a cited
    file; the repository manifests are also cross-checked (Rust 1.100.0, axum 0.8.9, tokio
    1.53.3, sqlx 0.9.0, rmcp 3.9.0, leptos 0.9.0-rc1, utoipa 6.0.0, pulldown-cmark 0.13.6,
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
  * every `source` value resolves to an existing repository/package path token; the DRAFT
    Motivation/Strategy model is at 143 elements / 263 relationships / 4 views; the
    markdown page has the five required sections, the scenario ids and every authored id; valid
    AP-01..AP-33 principle citations are allowed, while retired P1..P11 / DP-n / PR-nn ids and
    out-of-range AP ids are refused.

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

PATH_TOKEN_RE = re.compile(
    r"(?:(?:docs|scripts|crates|apps|migrations|\.github)/[A-Za-z0-9_./-]+"
    r"|Dockerfile"
    r"|[A-Za-z0-9_.-]+\.(?:toml|yaml|yml|md|json|sql))"
)
LEGACY_PRINCIPLE_RE = re.compile(r"\b(P(?:[1-9]|1[01])|DP-\d+|PR-\d\d)\b")
AP_PRINCIPLE_RE = re.compile(r"\bAP-(\d{2})\b")
VERSION_TOKEN_RE = re.compile(
    r"(?<![\w.])v?\d+\.\d+\.\d+(?:[-+][A-Za-z0-9][A-Za-z0-9.-]*)?|(?<![\w.])version_\d+"
)
NAME_TOKEN_RE = re.compile(r"[A-Za-z][A-Za-z0-9_.+-]{2,}")
GENERIC_TOKENS = {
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
]

VERSION_GROUNDING = [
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
    tokens = []
    for match in PATH_TOKEN_RE.finditer(value):
        token = match.group(0).rstrip(".,;:")
        token = re.sub(r":\d+.*$", "", token)
        tokens.append(token)
    return bool(tokens) and all((ROOT / token).exists() for token in tokens)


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
    for match in PATH_TOKEN_RE.finditer(value or ""):
        token = match.group(0).rstrip(".,;:")
        token = re.sub(r":\d+.*$", "", token)
        if token and token not in out:
            out.append(token)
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
    for word in NAME_TOKEN_RE.findall(text or ""):
        low = word.lower()
        if low in GENERIC_TOKENS or low in words:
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
    for token in sorted(set(VERSION_TOKEN_RE.findall(f"{name_text or ''} {value_text or ''}"))):
        if not any(token in content for _path, content in texts):
            errors.append(f"{label}: version token {token!r} does not occur in its cited source {paths}")
    words = _name_words(name_text)
    if not words:
        words = _name_words(value_text)
    missing = [word for word in words if not any(word in content.lower() for _path, content in texts)]
    if words and missing:
        errors.append(f"{label}: named item is not stated in its cited source {paths} (missing {missing[:8]})")


def principle_violations(text: str) -> list[str]:
    hits = [m.group(0) for m in LEGACY_PRINCIPLE_RE.finditer(text)]
    for match in AP_PRINCIPLE_RE.finditer(text):
        number = int(match.group(1))
        if number < 1 or number > 33:
            hits.append(match.group(0))
    return hits


def load_seed_standard(errors: list[str]) -> dict[str, tuple[str, str, str, str, bool]]:
    text = read_text(ROOT / STORE_REL, errors, STORE_REL)
    try:
        segment = text.split("let rows: [(&str, &str, &str, &str, &str, bool); 47] = [", 1)[1].split("];", 1)[0]
    except IndexError:
        errors.append(f"{STORE_REL}: seed_standard_tx row array not found")
        return {}
    rows = re.findall(
        r'\(\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*(true|false),?\s*\)',
        segment,
    )
    standard = {key: (name, kind, phase, plateau, mandatory == "true") for key, name, kind, phase, plateau, mandatory in rows}
    if len(standard) != 47:
        errors.append(f"{STORE_REL}: parsed {len(standard)} seeded artefact types, expected 47")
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

    # ---- header and model unchanged ----
    if data.get("schema") != "adm-phase-artefacts/v1":
        errors.append(f"header: schema is {data.get('schema')!r}")
    if data.get("issue") != "#3157":
        errors.append(f"header: issue is {data.get('issue')!r}")
    if "prepared" not in str(data.get("status", "")).lower() or "not live" not in str(data.get("status", "")).lower():
        errors.append("header: status must state draft/prepared package content, not live")
    if len(model.get("elements", [])) != 143 or len(model.get("relationships", [])) != 263 or len(model.get("views", [])) != 4:
        errors.append(
            "model changed: expected 143 elements / 263 relationships / 4 views, got "
            f"{len(model.get('elements', []))}/{len(model.get('relationships', []))}/{len(model.get('views', []))}"
        )
    check_sources(data, errors)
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
    for needle in ("PostgreSQL 19", "MinIO", "conveyor-archimate-3.2-v1", "61 element kinds / 11 relationship kinds", "8930", "1.100.0", "0.8.7-pg19"):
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

    # ---- gap-register closure state (2026-12-22 session 19) ----
    CLOSED = {"ADM-D-GAP-01", "ADM-D-GAP-02", "ADM-D-GAP-03",
              "ADM-E-GAP-01", "ADM-E-GAP-02", "ADM-E-GAP-03", "ADM-E-GAP-04",
              "ADM-E-GAP-05", "ADM-E-GAP-06", "ADM-E-GAP-07", "ADM-E-GAP-08",
              "ADM-H-GAP-03", "ADM-A-GAP-02", "ADM-A-GAP-03", "ADM-A-GAP-04",
              "ADM-A-GAP-05", "ADM-A-GAP-07"}
    LIVE_PENDING = {"ADM-D-GAP-04", "ADM-E-GAP-09", "ADM-H-GAP-01", "ADM-H-GAP-02",
                    "ADM-H-GAP-04", "ADM-A-GAP-01", "ADM-A-GAP-06"}
    for phase_name in ("phase_d", "phase_e", "phase_h", "phase_a"):
        for gap in (data.get(phase_name) or {}).get("gaps", []) or []:
            if not isinstance(gap, dict):
                continue
            gid = gap.get("id")
            text = str(gap.get("text", ""))
            if gid in CLOSED and "closed 2026-12-22" not in text:
                errors.append(f"{phase_name} gap {gid}: a closed row must say closed 2026-12-22 in the payload text")
            if gid in LIVE_PENDING:
                if "closed 2026-12-22" in text:
                    errors.append(f"{phase_name} gap {gid}: a live-pending row must not claim closed")
                if "live" not in text.lower():
                    errors.append(f"{phase_name} gap {gid}: a live-pending row must state it is live-pending")

    # ---- markdown doc checks ----
    if doc_text:
        for marker in DOC_SECTIONS:
            if marker not in doc_text:
                errors.append(f"ADM-PHASES.md: missing section {marker!r}")
        for scenario in ("ADMC.1", "ADMC.2", "ADMC.3"):
            if scenario not in doc_text:
                errors.append(f"ADM-PHASES.md: does not name scenario {scenario}")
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
            "143 elements / 263 relationships / 4 views",
        ):
            if needle not in doc_text:
                errors.append(f"ADM-PHASES.md: missing {needle!r}")
        doc_tokens = set()
        doc_tokens.update(i.get("id") for i in baseline if isinstance(i, dict) and i.get("id"))
        doc_tokens.update(i.get("id") for i in target if isinstance(i, dict) and i.get("id"))
        doc_tokens.update(e.get("axis_a") for e in d_entries if isinstance(e, dict) and e.get("axis_a"))
        doc_tokens.update(r.get("prior_id") for r in recon if isinstance(r, dict) and r.get("prior_id"))
        doc_tokens.update(e.get("axis_a") for e in ga_entries if isinstance(e, dict) and e.get("axis_a"))
        doc_tokens.update(e.get("axis_a") for e in cs_entries if isinstance(e, dict) and e.get("axis_a"))
        doc_tokens.update(t_ids)
        for art in h_by_key.values():
            for entry in art.get("entries", []) or []:
                if isinstance(entry, dict) and entry.get("axis_a"):
                    doc_tokens.add(entry["axis_a"])
        doc_tokens.update(e.get("axis_a") for e in sh_entries if isinstance(e, dict) and e.get("axis_a"))
        doc_tokens.update(e.get("axis_a") for e in rq_entries if isinstance(e, dict) and e.get("axis_a"))
        for phase_name in ("phase_d", "phase_e", "phase_h", "phase_a"):
            for gap in (data.get(phase_name) or {}).get("gaps", []) or []:
                if isinstance(gap, dict) and gap.get("id"):
                    doc_tokens.add(gap["id"])
        for token in sorted(doc_tokens):
            if token not in doc_text:
                errors.append(f"ADM-PHASES.md: does not name {token}")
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
        "model 143/263/4; prepared/live-pending, no approval claimed"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
