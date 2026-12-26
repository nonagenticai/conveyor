#!/usr/bin/env bash
# conveyor#3151 — WP-8 (#3151 C-U9): programme Motivation/Strategy model core (offline static harness).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_programme_model_core.sh CU9.1
#   bash scripts/ci/tests/arch_programme_model_core.sh CU9.2
#   bash scripts/ci/tests/arch_programme_model_core.sh CU9.3
#
# Reads committed files only — the authored model document, the PF-1 v5 catalogue snapshot, the
# capability catalogue/test projections, the profile and the model/trace store sources: no
# network, no clock, no database, no cargo compile.
#
# LIVE-PENDING: the results of `models.validate`, `models.publish` (and its `content_hash` /
# published revision) and `models.traceability` are live results this offline harness cannot
# run. It checks the authored model document and the committed source surface only. The
# `model` table carries `programme_id` and `portfolio_id` anchor columns (migration 0281,
# migrations/0281_strategy_architecture_join.sql, C-U4 #3159; crates/store/src/model.rs); the
# authored document carries the programme anchor in top-level `meta`, and anchoring the live model
# row and publishing it are live-pending (no live work).
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=CU9.1 the authored programme model validates structurally: the 7 Motivation / 4 Strategy
#                 kinds are legal under conveyor-archimate-3.2-v1 (crates/domain/src/profile/
#                 archimate.rs); COA-01..COA-07 are course_of_action; VS-01..VS-03 and stages
#                 ST-01..ST-14 are value_stream elements (meta.type="stage", meta.key="st-xx";
#                 ST-14 composition/flow continuity only); the 21 active capability elements
#                 (c-01..c-10, c-12..c-22; c-11 absent) are grounded in
#                 crates/actions/tests/capability_catalogue.rs and docs/plans/architecture/
#                 capability-model.md; the Motivation spine and AP-01..AP-33 (PF-1 v5 uid/version
#                 from catalogue.v5.json, no retired principle ids) are present; endpoints and
#                 views resolve; the file is <= 524,288 bytes; models.validate and models.publish
#                 source is present in crates/actions/src/model/models.rs. Live validate/publish
#                 results are live-pending.
# @verify=CU9.2 COA-01..COA-07 are kind course_of_action and the model description/meta is
#                 tenant-attributable through the tenant-scoped model schema
#                 (crates/store/src/model.rs + migrations/0009_s08_models.sql), carrying the
#                 programme anchor in meta (migration 0281 adds model.programme_id/portfolio_id,
#                 C-U4 #3159; the live model row anchor/publish is live-pending); no
#                 campaign or benefit trace_link bindings are written by this unit (the model has
#                 no trace/binding fields; crates/store/src/trace_link.rs END_TYPES states the
#                 allowed ends including campaign and benefit_profile). Live publish/traceability
#                 results are live-pending.
# @verify=CU9.3 every element carries a unique meta.key per model (no duplicate key; every active
#                 capability element exists with its meta.key), models.traceability exists in
#                 crates/actions/src/model/tools.rs and returns untraced, and the model fabricates
#                 no trace bindings (unbound items are reported, not invented). Live traceability
#                 results are live-pending.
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
import tempfile
from collections import Counter
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

MODEL_REL = "docs/architecture/programme/models/programme_strategy.archimate.json"
CATALOGUE_REL = "docs/architecture/principles/catalogue.v5.json"
RUST_CATALOGUE_REL = "crates/actions/tests/capability_catalogue.rs"
CAP_MODEL_REL = "docs/plans/architecture/capability-model.md"
PROFILE_REL = "crates/domain/src/profile/archimate.rs"
MODELS_RS_REL = "crates/actions/src/model/models.rs"
TOOLS_RS_REL = "crates/actions/src/model/tools.rs"
STORE_MODEL_REL = "crates/store/src/model.rs"
TRACE_REL = "crates/store/src/trace_link.rs"
MIGRATION_MODEL_REL = "migrations/0009_s08_models.sql"
PROGRAMME_REL = "docs/plans/architecture-buildout/PROGRAMME.md"
MODEL_SCHEMA_CAP_REL = "crates/domain/src/model.rs"
PACKAGE_DRAFT_REL = (
    "docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json"
)

# revision.content cap: crates/domain/src/model.rs REVISION_CONTENT_MAX_BYTES = 512 * 1024.
MAX_BYTES = 524288

# Current model counts as minimums (later BA1.3/WP-14 may extend the model with profile-legal
# Business-layer elements and extra views; required kernels must not shrink).
MIN_ELEMENTS = 156
MIN_RELATIONSHIPS = 230
MIN_VIEWS = 4
REQUIRED_VIEW_MINIMUMS = {
    "view-motivation-overview": (97, 69),
    "view-strategy-capability-map": (61, 115),
    "view-value-stream-stages": (21, 28),
    "view-principles-requirements": (59, 54),
}
# Split Business-layer model the meta.business_layer reference points at (current floor 164:
# 162 baseline + br-39/br-40 added in WP-8 BA1.2).
BUSINESS_LAYER_MIN_ELEMENTS = 164

MOTIVATION_KINDS = (
    "stakeholder", "driver", "assessment", "goal", "outcome", "requirement", "principle",
)
STRATEGY_KINDS = ("resource", "capability", "course_of_action", "value_stream")
ALLOWED_LAYER = {k: "Motivation" for k in MOTIVATION_KINDS}
ALLOWED_LAYER.update({k: "Strategy" for k in STRATEGY_KINDS})

SEVEN_DOMAINS = {
    "strategy_architecture", "programme_benefits", "organisation_governance",
    "delivery_operations", "market_content", "measurement_data", "platform_tools",
}
EXPECTED_OUTCOMES = {
    "out-04": "O3 Every decision is auditable",
    "out-05": "O5 The conveyor develops and operates itself",
    "out-07": "O8 Marketing and sales run on governed runs",
    "out-10": "O11 Configuration changes are measured and adopted on evidence",
}
ACTIVE_CAP_KEYS = [f"c-{n:02d}" for n in range(1, 23) if n != 11]

REQUIRED_TRACE_ENDS = [
    "governed_asset", "card", "project", "document", "feature", "architecture_artifact",
    "architecture_contract", "run", "step", "artefact", "evidence", "model_element",
    "benefit_profile", "programme", "capability", "value_stream", "nonfunctional_requirement",
    "strategy_set", "campaign",
]

FORBIDDEN_BINDING_KEYS = {
    "trace", "traces", "trace_link", "trace_links", "trace_link_id", "trace_ids",
    "traceability", "binding", "bindings", "governed_asset_id",
    "benefit_profile", "benefit_profile_id", "benefit_link", "benefit_link_id", "benefit_id",
    "campaign", "campaign_id",
}


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{path} is unreadable: {exc}")
        return ""


def load_json_text(raw, label):
    try:
        return json.loads(raw)
    except json.JSONDecodeError as exc:
        error(f"{label} is not valid JSON: {exc}")
        return None


# ── shared parsers ──────────────────────────────────────────────────────────────────────


def parse_profile():
    text = read(PROFILE_REL)
    els, rels = {}, {}
    if "pub static ELEMENT_KINDS" in text:
        el_block = text.split("pub static ELEMENT_KINDS", 1)[1].split("];", 1)[0]
        els = dict(re.findall(
            r'kind:\s*"([a-z_]+)",\s*layer:\s*Some\(Layer::([A-Za-z]+)\)', el_block
        ))
    if "pub static RELATIONSHIP_KINDS" in text:
        rel_block = text.split("pub static RELATIONSHIP_KINDS", 1)[1].split("];", 1)[0]
        rels = dict(re.findall(
            r'kind:\s*"([a-z_]+)",\s*rule:\s*RelationshipRule::([A-Za-z]+)', rel_block
        ))
    return els, rels


def parse_matrix():
    text = read(PROFILE_REL)
    if "pub static MATRIX_TARGETS" not in text or "pub static RELATIONSHIP_MATRIX" not in text:
        return [], {}
    targets = re.findall(
        r'"([a-z_]+)"', text.split("pub static MATRIX_TARGETS", 1)[1].split("];", 1)[0]
    )
    rows = {
        (s, r): int(mask, 16)
        for s, r, mask in re.findall(
            r'\("([a-z_]+)",\s*"([a-z_]+)",\s*(0x[0-9a-fA-F]+)\)',
            text.split("pub static RELATIONSHIP_MATRIX", 1)[1].split("];", 1)[0],
        )
    }
    return targets, rows


def matrix_legal(targets, rows, kind, source_kind, target_kind):
    if not targets:
        return False
    try:
        bit = targets.index(target_kind)
    except ValueError:
        return False
    mask = rows.get((source_kind, kind))
    return mask is not None and bool((mask >> bit) & 1)


def parse_rust_catalogue():
    src = read(RUST_CATALOGUE_REL)
    marker = "const CATALOGUE: [CatalogueDefinition; 21] = ["
    if marker not in src:
        error("crates/actions/tests/capability_catalogue.rs CATALOGUE table not found")
        return {}
    block = src.split(marker, 1)[1].split("\n];", 1)[0]
    out = {}
    for body in re.findall(r"CatalogueDefinition \{(.*?)\n    \}", block, re.S):
        code_m = re.search(r'code:\s*"([^"]+)"', body)
        if not code_m:
            continue
        code = code_m.group(1)

        def field(name):
            m = re.search(rf'{name}:\s*"([^"]+)"', body)
            return m.group(1) if m else None

        def array(name):
            m = re.search(rf'{name}:\s*&\[([^\]]*)\]', body)
            return re.findall(r'"([^"]+)"', m.group(1)) if m else []

        out[code] = {
            "code": code,
            "domain": field("domain"),
            "label": field("label"),
            "owner_role": field("owner_role"),
            "stages": array("stages"),
            "goals": array("goals"),
            "principles": array("principles"),
        }
    if len(out) != 21:
        error(f"capability_catalogue.rs CATALOGUE parsed {len(out)} entries, expected 21")
    if "C-11" in out:
        error("capability_catalogue.rs CATALOGUE must not carry deferred C-11")
    return out


def parse_capability_model():
    text = read(CAP_MODEL_REL)
    if "## 2. Capability catalogue" not in text or "## 3." not in text:
        error("docs/plans/architecture/capability-model.md §2 catalogue section not found")
        return {}
    section = text.split("## 2. Capability catalogue", 1)[1].split("## 3.", 1)[0]
    out = {}
    for code, label in re.findall(r"^\|\s*\*\*(C-\d\d)\*\*\s*\|\s*([^|]+?)\s*\|", section, re.M):
        out[code] = re.sub(r"\s*\*\(NEW\)\*", "", label).strip()
    return out


def parse_catalogue():
    raw = read(CATALOGUE_REL)
    data = load_json_text(raw, CATALOGUE_REL) if raw else None
    entries = data.get("entries") if isinstance(data, dict) else None
    if not isinstance(entries, list):
        error("catalogue.v5.json entries list is missing")
        return []
    return entries


def parse_package_draft_relationships():
    raw = read(PACKAGE_DRAFT_REL)
    data = load_json_text(raw, PACKAGE_DRAFT_REL) if raw else None
    rels = data.get("relationships") if isinstance(data, dict) else None
    if not isinstance(rels, list):
        error(f"{PACKAGE_DRAFT_REL} relationships list is missing")
        return {}
    out = {}
    for rel in rels:
        if isinstance(rel, dict) and isinstance(rel.get("key"), str):
            out[rel["key"]] = (rel.get("kind"), rel.get("source"), rel.get("target"))
    return out


def business_layer_errors(model):
    """meta.business_layer must point at the valid split Business-layer model JSON."""
    errs = []
    if not isinstance(model, dict):
        return ["model is not a JSON object"]
    meta = model.get("meta")
    if not isinstance(meta, dict):
        return ["top-level meta is missing the business_layer split reference"]
    ref = meta.get("business_layer")
    if not isinstance(ref, dict):
        return ["meta.business_layer split reference object is required"]
    ref_path = ref.get("model")
    if not isinstance(ref_path, str) or not ref_path.strip():
        errs.append("meta.business_layer.model must name the split Business-layer model path")
        return errs
    if "revision.content cap" not in str(ref.get("split_reason", "")):
        errs.append("meta.business_layer.split_reason must state the revision.content cap it was split under")
    if not str(ref.get("status", "")).strip():
        errs.append("meta.business_layer.status must be non-empty")
    target = ROOT / ref_path
    if not target.is_file():
        errs.append(f"meta.business_layer.model path does not exist: {ref_path}")
        return errs
    try:
        raw = target.read_text(encoding="utf-8")
    except OSError as exc:
        errs.append(f"meta.business_layer.model path is unreadable: {ref_path}: {exc}")
        return errs
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as exc:
        errs.append(f"meta.business_layer.model {ref_path} is not valid JSON: {exc}")
        return errs
    if not isinstance(data, dict):
        errs.append(f"meta.business_layer.model {ref_path} is not a JSON object")
        return errs
    for section in ("elements", "relationships", "views"):
        if not isinstance(data.get(section), list):
            errs.append(f"meta.business_layer.model {ref_path} has no {section} list")
    elements = data.get("elements") if isinstance(data.get("elements"), list) else []
    if len(elements) < BUSINESS_LAYER_MIN_ELEMENTS:
        errs.append(
            f"meta.business_layer.model {ref_path} carries {len(elements)} elements, "
            f"expected at least {BUSINESS_LAYER_MIN_ELEMENTS}"
        )
    return errs


def legacy_tokens(text):
    hits = []
    for pat in (
        re.compile(r"(?<![\w-])DP-\d{1,2}(?![\w.])"),
        re.compile(r"(?<![\w-])P-\d{2}(?![\w.-])"),
        re.compile(r"(?<![\w-])PR-\d\d(?![\w.-])"),
        re.compile(r"\b(?:SPEC(?:_V2)?|PF-1(?:\s+v\d+)?)\s+P\d{1,2}\b"),
    ):
        hits.extend(m.group(0) for m in pat.finditer(text))
    for m in re.finditer(r"(?<![\w-])P-?(\d{1,2})(?![\w.-])", text):
        if 1 <= int(m.group(1)) <= 13:
            hits.append(m.group(0))
    return hits


def binding_errors(model):
    errs = []
    if not isinstance(model, dict):
        return ["model is not a JSON object"]

    def forbidden(name):
        low = str(name).lower()
        return (
            low in FORBIDDEN_BINDING_KEYS
            or "trace_link" in low
            or low.startswith("campaign_")
            or low.startswith("benefit_profile")
            or low.endswith("_binding")
            or low.endswith("_bindings")
        )

    def scan(obj, path):
        if isinstance(obj, dict):
            for k, v in obj.items():
                if forbidden(k):
                    errs.append(
                        f"{path or '/'}: model carries trace/binding field {k!r}; this unit "
                        "writes no campaign/benefit trace_link bindings (C-U6 owns them)"
                    )
                scan(v, f"{path}/{k}")
        elif isinstance(obj, list):
            for i, v in enumerate(obj):
                scan(v, f"{path}[{i}]")

    for key in model.keys():
        if forbidden(key) or str(key).lower() in ("campaigns", "benefits", "trace_links"):
            errs.append(f"top-level key {key!r} is a trace/binding field")
    scan(model.get("meta"), "/meta")
    for section in ("elements", "relationships", "views"):
        scan(model.get(section), f"/{section}")
    return errs


def tamper_and_run(model, mutate, check, prefix):
    """Write a tampered copy in a temp dir and return the check's errors for it."""
    probe = copy.deepcopy(model)
    mutate(probe)
    with tempfile.TemporaryDirectory(prefix=prefix) as tmp:
        path = Path(tmp) / "programme_strategy.archimate.json"
        text = json.dumps(probe, indent=2, ensure_ascii=False) + "\n"
        path.write_text(text, encoding="utf-8")
        loaded = json.loads(path.read_text(encoding="utf-8"))
        raw = path.read_text(encoding="utf-8")
        return check(loaded, raw)


# ── CU9.1 ────────────────────────────────────────────────────────────────────────────────


def model_action_source_errors(src):
    errs = []
    for needle, label in (
        ('name = "models.validate"', "the models.validate action"),
        ('name = "models.publish"', "the models.publish action"),
        ("enqueue_validate_tx", "the validation-run enqueue path"),
        ("publish_model_tx", "the publish path"),
        ("content_hash", "the content_hash result"),
    ):
        if needle not in src:
            errs.append(
                f"crates/actions/src/model/models.rs does not carry {label} ({needle!r})"
            )
    return errs


def content_cap_source_errors(src):
    if "REVISION_CONTENT_MAX_BYTES: usize = 512 * 1024;" not in src:
        return [
            "crates/domain/src/model.rs does not define REVISION_CONTENT_MAX_BYTES as 512 * 1024"
        ]
    return []


def cu91_model_errors(
    model, raw_text, profile_els, profile_rels, rust_cat, cap_labels, cat_entries, draft_rels
):
    errs = []

    def e(message):
        errs.append(message)

    if not isinstance(model, dict):
        return ["model is not a JSON object"]

    for field, want in (
        ("schema", "model-artefacts/v1"),
        ("language", "archimate"),
        ("language_version", "3.2"),
    ):
        if model.get(field) != want:
            e(f"header: {field} must be {want!r}, got {model.get(field)!r}")
    if not isinstance(model.get("phase_code"), str) or not model["phase_code"].strip():
        e("header: phase_code must be a non-empty string")
    for field in ("title", "description"):
        if not isinstance(model.get(field), str) or not model[field].strip():
            e(f"header: {field} must be a non-empty string")
    for field in ("elements", "relationships", "views"):
        if not isinstance(model.get(field), list):
            e(f"header: {field} must be a list")
    size = len(raw_text.encode("utf-8"))
    if size > MAX_BYTES:
        e(f"model file is {size} bytes, over the 512 KiB revision.content cap ({MAX_BYTES})")

    if len(profile_els) != 61:
        e(f"profile archimate.rs parsed {len(profile_els)} element kinds, expected 61")
    if len(profile_rels) != 11:
        e(f"profile archimate.rs parsed {len(profile_rels)} relationship kinds, expected 11")
    for kind, layer in sorted(ALLOWED_LAYER.items()):
        if profile_els.get(kind) != layer:
            e(
                f"profile: kind {kind!r} is not a {layer} kind in "
                f"crates/domain/src/profile/archimate.rs (parsed {profile_els.get(kind)!r})"
            )

    for token in sorted(set(legacy_tokens(raw_text))):
        e(f"model document carries retired/legacy principle token {token!r}")

    elements = model.get("elements") if isinstance(model.get("elements"), list) else []
    relationships = (
        model.get("relationships") if isinstance(model.get("relationships"), list) else []
    )
    views = model.get("views") if isinstance(model.get("views"), list) else []

    el_by_key = {}
    meta_key_seen = {}
    used_kinds = set()
    for i, el in enumerate(elements):
        if not isinstance(el, dict):
            e(f"element[{i}] is not an object")
            continue
        key = el.get("key")
        kind = el.get("kind")
        name = el.get("name")
        if not isinstance(key, str) or not key:
            e(f"element[{i}]: missing key")
            continue
        if key in el_by_key:
            e(f"element {key}: duplicate element key")
        el_by_key[key] = el
        if not isinstance(kind, str) or not kind:
            e(f"element {key}: missing kind")
            continue
        used_kinds.add(kind)
        if kind not in profile_els:
            e(
                f"element {key}: kind {kind!r} is not a profile-legal kind "
                "(crates/domain/src/profile/archimate.rs)"
            )
        elif kind in ALLOWED_LAYER and profile_els.get(kind) != ALLOWED_LAYER[kind]:
            e(f"element {key}: kind {kind!r} layer mismatch against the profile")
        if not isinstance(name, str) or not name.strip():
            e(f"element {key}: missing name")
        meta = el.get("meta")
        if not isinstance(meta, dict):
            e(f"element {key}: meta object is required")
            meta = {}
        else:
            mk = meta.get("key")
            if mk != key:
                e(f"element {key}: meta.key must equal the element key (got {mk!r})")
            if isinstance(mk, str) and mk:
                if mk in meta_key_seen:
                    e(
                        f"element {key}: duplicate meta.key {mk!r} "
                        f"(also on {meta_key_seen[mk]})"
                    )
                meta_key_seen[mk] = key
            src = meta.get("source")
            if not isinstance(src, str) or not src.strip():
                e(f"element {key}: meta.source is required (non-empty citation)")
    missing_kinds = sorted(set(ALLOWED_LAYER) - used_kinds)
    if missing_kinds:
        e(f"model does not use the full 7 Motivation / 4 Strategy kind set; missing {missing_kinds}")

    expected_keys = {}

    def expect(family, kind, lo, hi, excluded=()):
        for n in range(lo, hi + 1):
            if n in excluded:
                continue
            expected_keys[f"{family}-{n:02d}"] = kind

    expect("coa", "course_of_action", 1, 7)
    expect("vs", "value_stream", 1, 3)
    expect("st", "value_stream", 1, 14)
    expect("sh", "stakeholder", 1, 8)
    expect("dr", "driver", 1, 10)
    expect("as", "assessment", 1, 8)
    expect("go", "goal", 1, 12)
    expect("rq", "requirement", 1, 14)
    expect("con", "requirement", 1, 8)
    expect("res", "resource", 1, 14)
    for n in range(1, 34):
        expected_keys[f"ap-{n:02d}"] = "principle"
    for n in range(1, 23):
        if n != 11:
            expected_keys[f"c-{n:02d}"] = "capability"
    for key in EXPECTED_OUTCOMES:
        expected_keys[key] = "outcome"

    if len(elements) < MIN_ELEMENTS:
        e(f"model has {len(elements)} elements, expected at least {MIN_ELEMENTS}")
    missing = sorted(set(expected_keys) - set(el_by_key))
    if missing:
        e(f"missing expected element keys: {missing}")
    # Extra elements are allowed when profile-legal and fully shaped (later BA1.3/WP-14 may add
    # Business-layer elements such as business_role); every element is validated above.
    if "c-11" in el_by_key:
        e("c-11 (C-11 Sales, deferred) must be absent from the model")
    for gap in ("out-02", "out-03", "out-08", "out-09"):
        if gap in el_by_key:
            e(f"undefined OUT id {gap} must stay explicit GAP and not be modelled")
    for key, kind in expected_keys.items():
        el = el_by_key.get(key)
        if el is not None and el.get("kind") != kind:
            e(f"element {key}: expected kind {kind!r}, got {el.get('kind')!r}")

    for n in range(1, 8):
        key = f"coa-{n:02d}"
        el = el_by_key.get(key)
        if el is None:
            continue
        meta = el.get("meta") if isinstance(el.get("meta"), dict) else {}
        if meta.get("id") != f"COA-{n:02d}":
            e(f"element {key}: meta.id must be 'COA-{n:02d}', got {meta.get('id')!r}")
        if not str(el.get("name", "")).startswith(f"COA-{n:02d} "):
            e(f"element {key}: name must start with 'COA-{n:02d} '")
    for n in range(1, 4):
        key = f"vs-{n:02d}"
        el = el_by_key.get(key)
        if el is None:
            continue
        meta = el.get("meta") if isinstance(el.get("meta"), dict) else {}
        if meta.get("id") != f"VS-{n:02d}":
            e(f"element {key}: meta.id must be 'VS-{n:02d}', got {meta.get('id')!r}")
    for n in range(1, 15):
        key = f"st-{n:02d}"
        el = el_by_key.get(key)
        if el is None:
            continue
        meta = el.get("meta") if isinstance(el.get("meta"), dict) else {}
        if meta.get("type") != "stage":
            e(f"element {key}: stage element must carry meta.type='stage'")
        if meta.get("key") != key:
            e(f"element {key}: stage element must carry meta.key={key!r}")
        if meta.get("id") != f"ST-{n:02d}":
            e(f"element {key}: meta.id must be 'ST-{n:02d}', got {meta.get('id')!r}")
    for n in range(1, 15):
        key = f"rq-{n:02d}"
        el = el_by_key.get(key)
        if el is None:
            continue
        if (el.get("meta") or {}).get("type") != "requirement":
            e(f"element {key}: requirement element must carry meta.type='requirement'")
    for n in range(1, 9):
        key = f"con-{n:02d}"
        el = el_by_key.get(key)
        if el is None:
            continue
        meta = el.get("meta") if isinstance(el.get("meta"), dict) else {}
        if el.get("kind") != "requirement" or meta.get("type") != "constraint":
            e(f"element {key}: constraint must be kind 'requirement' with meta.type='constraint'")
    for key, outcome in EXPECTED_OUTCOMES.items():
        el = el_by_key.get(key)
        if el is None:
            continue
        meta = el.get("meta") if isinstance(el.get("meta"), dict) else {}
        if not str(meta.get("catalogue_status", "")).startswith("CONFIRMED"):
            e(f"element {key}: meta.catalogue_status must start with CONFIRMED")
        if meta.get("operational_outcome") != outcome:
            e(
                f"element {key}: meta.operational_outcome must be {outcome!r}, "
                f"got {meta.get('operational_outcome')!r}"
            )

    for n in range(1, 23):
        if n == 11:
            continue
        key = f"c-{n:02d}"
        code = f"C-{n:02d}"
        el = el_by_key.get(key)
        if el is None:
            continue
        meta = el.get("meta") if isinstance(el.get("meta"), dict) else {}
        if meta.get("id") != code:
            e(f"element {key}: meta.id must be {code!r}, got {meta.get('id')!r}")
        rdef = rust_cat.get(code)
        if rdef is None:
            e(f"capability_catalogue.rs CATALOGUE has no {code}")
            continue
        label = rdef.get("label")
        cm_label = cap_labels.get(code)
        if cm_label is None:
            e(f"capability-model.md §2 catalogue has no {code}")
        elif cm_label != label:
            e(
                f"{code}: capability-model.md label {cm_label!r} differs from "
                f"capability_catalogue.rs {label!r}"
            )
        want_name = f"{code} {label}"
        if el.get("name") != want_name:
            e(
                f"element {key}: name must be {want_name!r} (grounded in "
                f"capability_catalogue.rs + capability-model.md), got {el.get('name')!r}"
            )
        if meta.get("domain") != rdef.get("domain"):
            e(
                f"element {key}: meta.domain must be {rdef.get('domain')!r} from "
                f"capability_catalogue.rs, got {meta.get('domain')!r}"
            )
        if meta.get("domain") not in SEVEN_DOMAINS:
            e(f"element {key}: meta.domain {meta.get('domain')!r} is not one of the seven L1 domains")
        if meta.get("stages") != [s.lower() for s in rdef.get("stages", [])]:
            e(
                f"element {key}: meta.stages must equal capability_catalogue.rs stages "
                f"{[s.lower() for s in rdef.get('stages', [])]}, got {meta.get('stages')!r}"
            )
        if meta.get("goals") != [g.lower() for g in rdef.get("goals", [])]:
            e(
                f"element {key}: meta.goals must equal capability_catalogue.rs goals "
                f"{[g.lower() for g in rdef.get('goals', [])]}, got {meta.get('goals')!r}"
            )
        if meta.get("principles") != rdef.get("principles", []):
            e(
                f"element {key}: meta.principles must equal capability_catalogue.rs principles "
                f"{rdef.get('principles', [])}, got {meta.get('principles')!r}"
            )

    cat_by_id = {}
    for entry in cat_entries:
        if isinstance(entry, dict) and isinstance(entry.get("id"), str):
            cat_by_id[entry["id"]] = entry
    if len(cat_entries) != 33:
        e(f"catalogue.v5.json carries {len(cat_entries)} entries, expected 33")
    for n in range(1, 34):
        aid = f"AP-{n:02d}"
        key = f"ap-{n:02d}"
        entry = cat_by_id.get(aid)
        el = el_by_key.get(key)
        if entry is None:
            e(f"catalogue.v5.json has no entry {aid}")
            continue
        if el is None:
            continue
        meta = el.get("meta") if isinstance(el.get("meta"), dict) else {}
        if meta.get("pf1_entry_uid") != entry.get("uid"):
            e(
                f"element {key}: meta.pf1_entry_uid must match catalogue.v5.json {aid} uid "
                f"{entry.get('uid')!r}, got {meta.get('pf1_entry_uid')!r}"
            )
        if meta.get("pf1_version") != "v5":
            e(f"element {key}: meta.pf1_version must be 'v5', got {meta.get('pf1_version')!r}")
        if meta.get("id") != aid:
            e(f"element {key}: meta.id must be {aid!r}, got {meta.get('id')!r}")
        if meta.get("statement") != entry.get("statement"):
            e(f"element {key}: meta.statement must equal catalogue.v5.json {aid} statement")
        want_name = f"{aid} {entry.get('short_name')}"
        if el.get("name") != want_name:
            e(f"element {key}: name must be {want_name!r} from catalogue.v5.json, got {el.get('name')!r}")
        doc = str(el.get("documentation") or "")
        if (
            f"PF-1 v5 {aid}" not in doc
            or str(entry.get("uid")) not in doc
            or str(entry.get("statement")) not in doc
        ):
            e(f"element {key}: documentation must name PF-1 v5 {aid}, its entry uid and its statement")
    for key, el in el_by_key.items():
        if el.get("kind") == "principle" and not re.fullmatch(
            r"ap-(0[1-9]|[12]\d|3[0-3])", str(key)
        ):
            e(f"element {key}: kind principle outside ap-01..ap-33 (retired/unknown AP id)")

    matrix_targets, matrix_rows = parse_matrix()
    if not matrix_targets or not matrix_rows:
        e("profile archimate.rs relationship matrix was not parsed")
    rel_by_key = {}
    triples = set()
    for i, r in enumerate(relationships):
        if not isinstance(r, dict):
            e(f"relationship[{i}] is not an object")
            continue
        key = r.get("key")
        kind = r.get("kind")
        source = r.get("source")
        target = r.get("target")
        if not isinstance(key, str) or not key:
            e(f"relationship[{i}]: missing key")
            continue
        if key in rel_by_key:
            e(f"relationship {key}: duplicate relationship key")
        rel_by_key[key] = r
        if not isinstance(kind, str) or not kind:
            e(f"relationship {key}: missing kind")
            continue
        if kind not in profile_rels:
            e(f"relationship {key}: kind {kind!r} is not in the 11-kind repo profile")
        if source not in el_by_key:
            e(f"relationship {key}: source {source!r} does not exist")
        if target not in el_by_key:
            e(f"relationship {key}: target {target!r} does not exist")
        meta = r.get("meta")
        if not isinstance(meta, dict) or not isinstance(meta.get("source"), str) or not meta["source"].strip():
            e(f"relationship {key}: meta.source is required")
        triple = (kind, source, target)
        if triple in triples:
            e(f"relationship {key}: duplicate edge {source} -[{kind}]-> {target}")
        triples.add(triple)
        if kind in profile_rels and profile_rels[kind] == "Matrix":
            if source in el_by_key and target in el_by_key:
                sk = el_by_key[source].get("kind")
                tk = el_by_key[target].get("kind")
                if sk in profile_els and tk in profile_els and not matrix_legal(
                    matrix_targets, matrix_rows, kind, sk, tk
                ):
                    e(
                        f"relationship {key}: illegal {kind} under the ArchiMate 3.2 matrix: "
                        f"{source} ({sk}) -> {target} ({tk})"
                    )

    if len(relationships) < MIN_RELATIONSHIPS:
        e(f"model has {len(relationships)} relationships, expected at least {MIN_RELATIONSHIPS}")
    draft_keys = [f"rel-{n:03d}" for n in range(1, 218)]
    if len(draft_rels) < 217:
        e(
            f"package draft {PACKAGE_DRAFT_REL} parsed {len(draft_rels)} relationships, "
            "expected 217 (rel-001..rel-217)"
        )
    for dkey in draft_keys:
        rel = rel_by_key.get(dkey)
        if rel is None:
            e(f"draft relationship {dkey} is missing from the programme model")
            continue
        want = draft_rels.get(dkey)
        if want is None:
            e(f"package draft does not carry relationship {dkey}")
            continue
        got = (rel.get("kind"), rel.get("source"), rel.get("target"))
        if got != want:
            e(
                f"relationship {dkey} triple differs from the package draft: "
                f"programme model {got!r} != draft {want!r}"
            )

    for r in relationships:
        if not isinstance(r, dict):
            continue
        if "st-14" in (r.get("source"), r.get("target")) and r.get("kind") not in (
            "composition",
            "flow",
        ):
            e(
                f"st-14 must be present for composition/flow continuity only; "
                f"{r.get('key')} is {r.get('kind')!r}"
            )
    if not any(
        isinstance(r, dict) and r.get("kind") == "composition" and r.get("source") == "vs-03"
        and r.get("target") == "st-14" for r in relationships
    ):
        e("st-14 must be composed by vs-03 (composition vs-03 -> st-14)")
    if not any(
        isinstance(r, dict) and r.get("kind") == "flow" and r.get("source") == "st-13"
        and r.get("target") == "st-14" for r in relationships
    ):
        e("st-14 must follow st-13 by flow (flow st-13 -> st-14)")
    if any(
        isinstance(r, dict) and r.get("kind") == "realization" and r.get("target") == "st-14"
        for r in relationships
    ):
        e("st-14 must not be realized by an active process")

    for target in ("go-01", "go-04"):
        hits = [
            r for r in relationships
            if isinstance(r, dict) and r.get("kind") == "realization"
            and r.get("source") == "out-04" and r.get("target") == target
        ]
        if len(hits) != 1:
            e(
                f"expected exactly one realization out-04 -> {target} "
                f"(#3119 OUT-04 goal edge), found {len(hits)}"
            )

    for entry in cat_entries:
        if not isinstance(entry, dict):
            continue
        m = re.fullmatch(r"AP-(\d{2})", str(entry.get("id", "")))
        if not m or int(m.group(1)) < 21:
            continue
        n = int(m.group(1))
        deriv = entry.get("derivation") or []
        if not deriv:
            continue
        goal = str(deriv[0].get("goal", "")).lower()
        hits = [
            r for r in relationships
            if isinstance(r, dict) and r.get("kind") == "influence"
            and r.get("source") == f"ap-{n:02d}" and r.get("target") == goal
        ]
        if not hits:
            e(f"ap-{n:02d}: missing influence edge to its catalogue.v5.json derivation goal {goal}")
        for hit in hits:
            src = str((hit.get("meta") or {}).get("source", ""))
            if "catalogue.v5.json" not in src:
                e(
                    f"{hit.get('key')}: influence {hit.get('source')} -> {hit.get('target')} "
                    "does not cite catalogue.v5.json"
                )

    if len(views) < MIN_VIEWS:
        e(f"expected at least {MIN_VIEWS} archimate_view objects, got {len(views)}")
    view_keys = set()
    drawn = set()
    for i, v in enumerate(views):
        if not isinstance(v, dict):
            e(f"view[{i}] is not an object")
            continue
        vkey = v.get("key")
        if not isinstance(vkey, str) or not vkey:
            e(f"view[{i}]: missing key")
            continue
        if vkey in view_keys:
            e(f"view {vkey}: duplicate view key")
        view_keys.add(vkey)
        if v.get("kind") != "archimate_view":
            e(f"view {vkey}: kind must be 'archimate_view', got {v.get('kind')!r}")
        if not isinstance(v.get("name"), str) or not v["name"].strip():
            e(f"view {vkey}: missing name")
        if not isinstance(v.get("artifact_type_key"), str) or not v["artifact_type_key"].strip():
            e(f"view {vkey}: missing artifact_type_key")
        meta = v.get("meta")
        if not isinstance(meta, dict):
            e(f"view {vkey}: missing meta")
        else:
            if not isinstance(meta.get("viewpoint"), str) or not meta["viewpoint"].strip():
                e(f"view {vkey}: meta.viewpoint is required")
            if meta.get("metamodel") != "ArchiMate 3.2":
                e(f"view {vkey}: meta.metamodel must be 'ArchiMate 3.2', got {meta.get('metamodel')!r}")
        objects = v.get("objects")
        connections = v.get("connections")
        if not isinstance(objects, list) or not objects:
            e(f"view {vkey}: objects must be a non-empty list")
            objects = []
        if not isinstance(connections, list):
            e(f"view {vkey}: connections must be a list")
            connections = []
        placed = set()
        positions = set()
        for j, o in enumerate(objects):
            if not isinstance(o, dict):
                e(f"view {vkey}: object[{j}] is not an object")
                continue
            ek = o.get("element")
            if ek not in el_by_key:
                e(f"view {vkey}: object references unknown element {ek!r}")
            if ek in placed:
                e(f"view {vkey}: element {ek} is placed more than once")
            placed.add(ek)
            drawn.add(ek)
            pos = o.get("position")
            if isinstance(pos, int):
                if pos in positions:
                    e(f"view {vkey}: duplicate position {pos}")
                positions.add(pos)
            else:
                e(f"view {vkey}: object {ek} missing integer position")
            b = o.get("bounds")
            if not isinstance(b, dict) or not all(
                isinstance(b.get(k), (int, float)) for k in ("x", "y", "w", "h")
            ):
                e(f"view {vkey}: object {ek} bounds must have numeric x,y,w,h")
            elif b["w"] <= 0 or b["h"] <= 0:
                e(f"view {vkey}: object {ek} bounds w/h must be positive")
        seen_conn = set()
        for ck in connections:
            if not isinstance(ck, str):
                e(f"view {vkey}: connection {ck!r} is not a relationship key string")
                continue
            if ck in seen_conn:
                e(f"view {vkey}: duplicate connection {ck}")
            seen_conn.add(ck)
            if ck not in rel_by_key:
                e(f"view {vkey}: connection references unknown relationship {ck!r}")
                continue
            r = rel_by_key[ck]
            if r.get("source") not in placed or r.get("target") not in placed:
                e(
                    f"view {vkey}: connection {ck} endpoints "
                    f"({r.get('source')} -> {r.get('target')}) are not both placed in the view"
                )
    view_by_key = {v.get("key"): v for v in views if isinstance(v, dict)}
    for vkey, (min_objects, min_connections) in sorted(REQUIRED_VIEW_MINIMUMS.items()):
        v = view_by_key.get(vkey)
        if v is None:
            e(f"required view {vkey} is missing")
            continue
        objs = v.get("objects") if isinstance(v.get("objects"), list) else []
        conns = v.get("connections") if isinstance(v.get("connections"), list) else []
        if len(objs) < min_objects:
            e(f"view {vkey} has {len(objs)} objects, expected at least {min_objects}")
        if len(conns) < min_connections:
            e(f"view {vkey} has {len(conns)} connections, expected at least {min_connections}")
    unplaced = sorted(set(el_by_key) - drawn)
    if unplaced:
        e(
            "elements not placed in any view: "
            + ", ".join(unplaced[:12])
            + ("..." if len(unplaced) > 12 else "")
        )
    return errs


# ── CU9.2 ────────────────────────────────────────────────────────────────────────────────


def cu92_model_errors(model, programme_text):
    errs = []
    if not isinstance(model, dict):
        return ["model is not a JSON object"]
    el_by_key = {
        e.get("key"): e for e in (model.get("elements") or []) if isinstance(e, dict)
    }
    for n in range(1, 8):
        key = f"coa-{n:02d}"
        code = f"COA-{n:02d}"
        el = el_by_key.get(key)
        if el is None:
            errs.append(f"missing COA element {key}")
            continue
        if el.get("kind") != "course_of_action":
            errs.append(f"{key}: kind must be 'course_of_action', got {el.get('kind')!r}")
        meta = el.get("meta") if isinstance(el.get("meta"), dict) else {}
        if meta.get("key") != key:
            errs.append(f"{key}: meta.key must equal {key!r}, got {meta.get('key')!r}")
        if meta.get("id") != code:
            errs.append(f"{key}: meta.id must be {code!r}, got {meta.get('id')!r}")
        if not str(el.get("name", "")).startswith(code + " "):
            errs.append(f"{key}: name must start with {code!r}")

    meta = model.get("meta")
    if not isinstance(meta, dict):
        errs.append(
            "top-level meta is required to carry the programme/tenant anchor "
            "(migration 0281 adds model.programme_id; live model row anchor/publish live-pending)"
        )
        meta = {}
    if meta.get("programme_anchor") != "meta":
        errs.append(
            "meta.programme_anchor must be 'meta' (the committed document carries the anchor in "
            "meta; migration 0281 adds model.programme_id; live model row anchor/publish "
            f"live-pending), got {meta.get('programme_anchor')!r}"
        )

    def uuid_like(value):
        return isinstance(value, str) and re.fullmatch(
            r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", value
        ) is not None

    if not uuid_like(meta.get("programme_id")):
        errs.append(f"meta.programme_id must be a uuid, got {meta.get('programme_id')!r}")
    if not uuid_like(meta.get("tenant_id")):
        errs.append(f"meta.tenant_id must be a uuid, got {meta.get('tenant_id')!r}")
    prog = programme_text or ""
    if not prog.strip():
        errs.append(
            "PROGRAMME.md is missing or empty; the programme/tenant/tranche anchor cannot be "
            "verified (fail closed)"
        )
        pm = tm = tr = None
    else:
        pm = re.search(r"\|\s*Programme\s*\|\s*id\s*`([0-9a-f-]{36})`", prog)
        tm = re.search(
            r"\|\s*Programme\s*\|\s*id\s*`[0-9a-f-]{36}`,\s*tenant\s*`([0-9a-f-]{36})`", prog
        )
        tr = re.search(r"\|\s*Tranche 17\s*\|\s*id\s*`([0-9a-f-]{36})`", prog)
    for label, match, field in (
        ("programme id", pm, "programme_id"),
        ("tenant id", tm, "tenant_id"),
        ("tranche 17 id", tr, "tranche_id"),
    ):
        if match is None:
            errs.append(f"PROGRAMME.md does not state the {label} (regex unmatched; fail closed)")
            continue
        if meta.get(field) != match.group(1):
            errs.append(
                f"meta.{field} {meta.get(field)!r} does not match PROGRAMME.md {label} "
                f"{match.group(1)!r}"
            )
    desc = str(model.get("description") or "")
    low = desc.lower()
    if "0281_strategy_architecture_join.sql" not in desc:
        errs.append(
            "description must name migration 0281_strategy_architecture_join.sql for the "
            "model.programme_id anchor column"
        )
    if "no programme_id column" in low:
        errs.append("description must not claim the model table lacks a programme_id column")
    if "live-pending" not in low:
        errs.append("description must mark the live model row anchor/publish live-pending")
    if "tenant-scoped" not in low:
        errs.append("description must state the model is tenant-attributable through the tenant-scoped model schema")
    if "no campaign or benefit trace_link bindings" not in low:
        errs.append("description must state that no campaign or benefit trace_link bindings are written by this unit")
    return errs


def tenant_scoping_errors(store_src, migration_src):
    errs = []
    checks = (
        ("model insert binds tenant_id", r"INSERT INTO model\s*\(\s*tenant_id\b"),
        (
            "get_model_tx scopes model by tenant_id",
            r"SELECT \{MODEL_COLUMNS\} FROM model WHERE tenant_id = \$1 AND id = \$2",
        ),
        (
            "load_snapshot_tx scopes model_element by tenant_id",
            r"SELECT id, kind, name, documentation, parent_element_id, meta\s+"
            r"FROM model_element WHERE tenant_id = \$1 AND model_id = \$2",
        ),
        (
            "load_snapshot_tx scopes model_relationship by tenant_id",
            r"SELECT id, kind, source_id, target_id, meta\s+"
            r"FROM model_relationship WHERE tenant_id = \$1 AND model_id = \$2",
        ),
        (
            "load_snapshot_tx scopes model_view by tenant_id",
            r"SELECT id, kind, name, meta FROM model_view WHERE tenant_id = \$1 AND model_id = \$2",
        ),
        (
            "load_snapshot_tx scopes view_object by tenant_id",
            r"FROM view_object o\s+JOIN model_view v ON v\.id = o\.view_id AND v\.tenant_id = o\.tenant_id\s+"
            r"WHERE o\.tenant_id = \$1 AND v\.model_id = \$2",
        ),
        (
            "load_snapshot_tx scopes view_connection by tenant_id",
            r"FROM view_connection c\s+JOIN model_view v ON v\.id = c\.view_id AND v\.tenant_id = c\.tenant_id\s+"
            r"WHERE c\.tenant_id = \$1 AND v\.model_id = \$2",
        ),
        ("model update/publish scopes by tenant_id", r"WHERE tenant_id = \$1 AND id = \$2"),
    )
    for label, pattern in checks:
        if re.search(pattern, store_src) is None:
            errs.append(f"crates/store/src/model.rs does not scope {label}")
    model_tables = (
        "model", "model_element", "model_relationship", "model_view", "view_object",
        "view_connection", "model_validation_run",
    )
    for statement, label in (
        ("ENABLE ROW LEVEL SECURITY", "ENABLE ROW LEVEL SECURITY"),
        ("FORCE ROW LEVEL SECURITY", "FORCE ROW LEVEL SECURITY"),
        ("USING (tenant_id = app_current_tenant())", "USING tenant policy"),
        ("WITH CHECK (tenant_id = app_current_tenant())", "WITH CHECK tenant policy"),
    ):
        count = migration_src.count(statement)
        if count < len(model_tables):
            errs.append(
                f"migrations/0009_s08_models.sql has {count} {label} statements, "
                f"expected >= {len(model_tables)} (model tables)"
            )
    return errs


def trace_ends_errors(trace_src):
    errs = []
    m = re.search(r"pub const END_TYPES:\s*\[&str;\s*(\d+)\]\s*=\s*\[(.*?)\];", trace_src, re.S)
    if not m:
        return ["crates/store/src/trace_link.rs END_TYPES declaration not found"]
    declared = int(m.group(1))
    found = re.findall(r'"([^"]+)"', m.group(2))
    if len(found) != declared:
        errs.append(f"trace_link.rs END_TYPES declares {declared} ends but lists {len(found)}")
    missing = [e for e in REQUIRED_TRACE_ENDS if e not in found]
    if missing:
        errs.append(f"trace_link.rs END_TYPES omits allowed ends {missing}")
    if "campaign" not in found or "benefit_profile" not in found:
        errs.append("trace_link.rs END_TYPES must state the campaign and benefit_profile ends (C-U2)")
    return errs


# ── CU9.3 ────────────────────────────────────────────────────────────────────────────────


def cu93_errors(model):
    errs = []
    if not isinstance(model, dict):
        return ["model is not a JSON object"]
    elements = model.get("elements") if isinstance(model.get("elements"), list) else []
    el_by_key = {}
    meta_keys = {}
    for el in elements:
        if not isinstance(el, dict):
            continue
        key = el.get("key")
        if key in el_by_key:
            errs.append(f"duplicate element key {key!r}")
        el_by_key[key] = el
        meta = el.get("meta")
        if not isinstance(meta, dict):
            errs.append(f"element {key}: meta object is required so meta.key is unique per model")
            continue
        mk = meta.get("key")
        if not isinstance(mk, str) or not mk:
            errs.append(f"element {key}: meta.key is required")
            continue
        if mk in meta_keys:
            errs.append(
                f"element {key}: duplicate meta.key {mk!r} in this model (also {meta_keys[mk]})"
            )
        meta_keys[mk] = key
        if mk != key:
            errs.append(f"element {key}: meta.key {mk!r} must equal the element key")
    for key in ACTIVE_CAP_KEYS:
        el = el_by_key.get(key)
        if el is None:
            errs.append(f"active capability element {key} is missing")
            continue
        if el.get("kind") != "capability":
            errs.append(f"{key}: kind must be 'capability', got {el.get('kind')!r}")
        meta = el.get("meta") if isinstance(el.get("meta"), dict) else {}
        if not meta.get("key"):
            errs.append(f"active capability {key} has no meta.key")
    if "c-11" in el_by_key:
        errs.append("c-11 (deferred) must not be present")
    rel_keys = [r.get("key") for r in model.get("relationships", []) if isinstance(r, dict)]
    if len(rel_keys) != len(set(rel_keys)):
        errs.append("duplicate relationship keys in the model")
    view_keys = [v.get("key") for v in model.get("views", []) if isinstance(v, dict)]
    if len(view_keys) != len(set(view_keys)):
        errs.append("duplicate view keys in the model")
    errs.extend(binding_errors(model))
    return errs


def traceability_source_errors(tools_src):
    errs = []
    for needle, label in (
        ('name = "models.traceability"', "the models.traceability action"),
        ('name = "models.gaps"', "the models.gaps reporting action"),
        ("let mut untraced", "the untraced counter"),
        ("untraced += 1", "the untraced increment"),
        ("trace_counts_tx", "the tenant-scoped trace count read"),
        ("TraceabilityOut", "the TraceabilityOut result"),
    ):
        if needle not in tools_src:
            errs.append(f"crates/actions/src/model/tools.rs does not carry {label} ({needle!r})")
    return errs


# ── scenarios ────────────────────────────────────────────────────────────────────────────

if tag == "CU9.1":
    model_raw = read(MODEL_REL)
    model = load_json_text(model_raw, MODEL_REL) if model_raw else None
    profile_els, profile_rels = parse_profile()
    rust_cat = parse_rust_catalogue()
    cap_labels = parse_capability_model()
    cat_entries = parse_catalogue()
    draft_rels = parse_package_draft_relationships()
    models_src = read(MODELS_RS_REL)
    schema_src = read(MODEL_SCHEMA_CAP_REL)
    if isinstance(model, dict):
        def check_cu91(candidate, raw):
            return cu91_model_errors(
                candidate, raw, profile_els, profile_rels, rust_cat, cap_labels, cat_entries,
                draft_rels,
            ) + business_layer_errors(candidate)

        for problem in check_cu91(model, model_raw):
            error(problem)

        # Negative fixtures: a tampered copy in a temp dir must be refused by the same checks.
        def drop_key(key):
            def mutate(probe):
                probe["elements"] = [e for e in probe["elements"] if e.get("key") != key]
            return mutate

        def add_c11(probe):
            c10 = next(e for e in probe["elements"] if e.get("key") == "c-10")
            clone = copy.deepcopy(c10)
            clone["key"] = "c-11"
            clone["name"] = "C-11 Sales"
            clone["meta"] = copy.deepcopy(c10.get("meta") or {})
            clone["meta"]["key"] = "c-11"
            clone["meta"]["id"] = "C-11"
            probe["elements"].append(clone)

        def change_kind(key, kind):
            def mutate(probe):
                next(e for e in probe["elements"] if e.get("key") == key)["kind"] = kind
            return mutate

        def change_cap_domain(probe):
            meta = next(e for e in probe["elements"] if e.get("key") == "c-05")["meta"]
            meta["domain"] = "not_a_domain"

        def restore_old_c09_name(probe):
            next(e for e in probe["elements"] if e.get("key") == "c-09")["name"] = (
                "C-09 Software delivery and operations"
            )

        def bad_ap_uid(probe):
            meta = next(e for e in probe["elements"] if e.get("key") == "ap-21")["meta"]
            meta["pf1_entry_uid"] = "00000000-0000-0000-0000-000000000000"

        def dangling_relationship(probe):
            probe["relationships"][0]["target"] = "not-an-element"

        def unknown_view_object(probe):
            probe["views"][0]["objects"][0]["element"] = "zz-99"

        def duplicate_view_position(probe):
            probe["views"][0]["objects"][1]["position"] = probe["views"][0]["objects"][0]["position"]

        def oversized(probe):
            probe["elements"][0]["documentation"] = "x" * (MAX_BYTES + 100)

        def alter_relationship_triple(probe):
            rel = next(r for r in probe["relationships"] if r.get("key") == "rel-002")
            rel["target"] = "go-02"

        def drop_element_source(probe):
            meta = next(e for e in probe["elements"] if e.get("key") == "dr-01")["meta"]
            meta.pop("source", None)

        def drop_relationship_source(probe):
            meta = next(r for r in probe["relationships"] if r.get("key") == "rel-001")["meta"]
            meta.pop("source", None)

        def drop_business_layer_ref(probe):
            (probe.get("meta") or {}).pop("business_layer", None)

        def rename_required_view(probe):
            next(v for v in probe["views"] if v.get("key") == "view-strategy-capability-map")[
                "key"
            ] = "view-renamed"

        fixtures = (
            (drop_key("c-22"), "a model missing active capability c-22"),
            (add_c11, "a model carrying deferred c-11"),
            (change_kind("c-05", "goal"), "a capability with kind goal"),
            (change_cap_domain, "a capability with an ungrounded domain"),
            (restore_old_c09_name, "an ungrounded C-09 name"),
            (bad_ap_uid, "an AP-21 uid that does not match catalogue.v5.json"),
            (dangling_relationship, "a relationship with a missing target"),
            (alter_relationship_triple, "a draft relationship whose triple was altered"),
            (drop_element_source, "an element without meta.source"),
            (drop_relationship_source, "a relationship without meta.source"),
            (unknown_view_object, "a view object for an unknown element"),
            (duplicate_view_position, "duplicate object positions in a view"),
            (rename_required_view, "a model missing the required view-strategy-capability-map key"),
            (drop_business_layer_ref, "a model without the meta.business_layer split reference"),
            (oversized, "a model over the 512 KiB cap"),
        )
        for mutate, label in fixtures:
            if not tamper_and_run(model, mutate, check_cu91, "arch-programme-cu91-"):
                error(f"negative fixture: cu91_model_errors accepted {label}")

    for problem in model_action_source_errors(models_src):
        error(problem)
    for problem in content_cap_source_errors(schema_src):
        error(problem)

elif tag == "CU9.2":
    model_raw = read(MODEL_REL)
    model = load_json_text(model_raw, MODEL_REL) if model_raw else None
    programme_text = read(PROGRAMME_REL)
    store_src = read(STORE_MODEL_REL)
    migration_src = read(MIGRATION_MODEL_REL)
    trace_src = read(TRACE_REL)
    if isinstance(model, dict):
        def check_cu92(candidate, raw):
            return (
                cu92_model_errors(candidate, programme_text)
                + binding_errors(candidate)
                + business_layer_errors(candidate)
            )

        for problem in check_cu92(model, model_raw):
            error(problem)
        for problem in tenant_scoping_errors(store_src, migration_src):
            error(problem)
        for problem in trace_ends_errors(trace_src):
            error(problem)

        # Negative fixtures: tampered model copies and tampered source copies must be refused.
        def coa_kind_changed(probe):
            next(e for e in probe["elements"] if e.get("key") == "coa-01")["kind"] = "goal"

        def drop_coa(probe):
            probe["elements"] = [e for e in probe["elements"] if e.get("key") != "coa-07"]

        def drop_programme_anchor(probe):
            (probe.get("meta") or {}).pop("programme_anchor", None)

        def drop_programme_id(probe):
            (probe.get("meta") or {}).pop("programme_id", None)

        def add_binding_field(probe):
            next(e for e in probe["elements"] if e.get("key") == "c-01")["meta"]["trace_link_id"] = (
                "00000000-0000-0000-0000-000000000000"
            )

        for mutate, label in (
            (coa_kind_changed, "a COA element whose kind is not course_of_action"),
            (drop_coa, "a model missing COA-07"),
            (drop_programme_anchor, "a model without meta.programme_anchor"),
            (drop_programme_id, "a model without meta.programme_id"),
            (add_binding_field, "a model carrying a trace_link_id binding field"),
        ):
            if not tamper_and_run(model, mutate, check_cu92, "arch-programme-cu92-"):
                error(f"negative fixture: cu92/binding checks accepted {label}")

        if not cu92_model_errors(model, ""):
            error("negative fixture: cu92_model_errors accepted an empty PROGRAMME.md text")
        mangled_tenant = re.sub(
            r"tenant `[0-9a-f-]{36}`", "tenant `not-a-uuid`", programme_text, count=1
        )
        if mangled_tenant == programme_text:
            error("negative fixture could not mangle the PROGRAMME.md tenant id")
        elif not cu92_model_errors(model, mangled_tenant):
            error(
                "negative fixture: cu92_model_errors accepted a PROGRAMME.md without a "
                "matching tenant id"
            )
        mangled_tranche = programme_text.replace("| Tranche 17 | id", "| Tranche 17 | ix", 1)
        if mangled_tranche != programme_text and not cu92_model_errors(model, mangled_tranche):
            error(
                "negative fixture: cu92_model_errors accepted a PROGRAMME.md without the "
                "tranche 17 id"
            )

        with tempfile.TemporaryDirectory(prefix="arch-programme-cu92-bl-") as tmp:
            bad = Path(tmp) / "bad.json"
            bad.write_text("{not json", encoding="utf-8")
            probe = copy.deepcopy(model)
            probe["meta"]["business_layer"] = dict(probe["meta"].get("business_layer") or {})
            probe["meta"]["business_layer"]["model"] = str(bad)
            if not business_layer_errors(probe):
                error("negative fixture: business_layer_errors accepted an invalid JSON split model")
            few = Path(tmp) / "few.json"
            few.write_text(
                json.dumps({"elements": [], "relationships": [], "views": []}), encoding="utf-8"
            )
            probe["meta"]["business_layer"]["model"] = str(few)
            if not business_layer_errors(probe):
                error(
                    "negative fixture: business_layer_errors accepted a split model with too "
                    "few elements"
                )
            probe["meta"]["business_layer"]["model"] = "docs/architecture/programme/models/missing.json"
            if not business_layer_errors(probe):
                error("negative fixture: business_layer_errors accepted a missing split model path")

        if not trace_ends_errors(trace_src.replace('    "campaign",\n', "", 1)):
            error("negative fixture: trace_ends_errors accepted END_TYPES without campaign")
        if not tenant_scoping_errors(
            store_src.replace(
                "FROM model_element WHERE tenant_id = $1 AND model_id = $2",
                "FROM model_element WHERE model_id = $2",
            ),
            migration_src,
        ):
            error("negative fixture: tenant_scoping_errors accepted an unscoped model_element query")
        if not tenant_scoping_errors(
            store_src, migration_src.replace("FORCE ROW LEVEL SECURITY", "ENABLE ROW LEVEL SECURITY")
        ):
            error("negative fixture: tenant_scoping_errors accepted a model schema without FORCE RLS")

elif tag == "CU9.3":
    model_raw = read(MODEL_REL)
    model = load_json_text(model_raw, MODEL_REL) if model_raw else None
    tools_src = read(TOOLS_RS_REL)
    if isinstance(model, dict):
        def check_cu93(candidate, raw):
            return cu93_errors(candidate)

        for problem in check_cu93(model, model_raw):
            error(problem)
        for problem in traceability_source_errors(tools_src):
            error(problem)

        def duplicate_meta_key(probe):
            meta = next(e for e in probe["elements"] if e.get("key") == "c-02")["meta"]
            meta["key"] = "c-01"

        def drop_active_capability(probe):
            probe["elements"] = [e for e in probe["elements"] if e.get("key") != "c-22"]

        def fabricate_binding(probe):
            meta = next(e for e in probe["elements"] if e.get("key") == "c-01")["meta"]
            meta["trace_link_id"] = "00000000-0000-0000-0000-000000000000"

        for mutate, label in (
            (duplicate_meta_key, "a duplicate meta.key"),
            (drop_active_capability, "a model missing active capability c-22"),
            (fabricate_binding, "a fabricated trace_link_id binding on a capability"),
        ):
            if not tamper_and_run(model, mutate, check_cu93, "arch-programme-cu93-"):
                error(f"negative fixture: cu93_errors accepted {label}")

    if not traceability_source_errors(
        tools_src.replace('name = "models.traceability"', 'name = "models.trace"', 1)
    ):
        error("negative fixture: traceability_source_errors accepted a missing models.traceability action")

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)

if tag == "CU9.1":
    kinds = Counter(e.get("kind") for e in model["elements"])
    print(
        f"ok: CU9.1 programme model core validates structurally: {len(model['elements'])} elements "
        f"({', '.join(f'{k}={v}' for k, v in sorted(kinds.items()))}), "
        f"{len(model['relationships'])} relationships, {len(model['views'])} views, "
        f"{len(model_raw.encode('utf-8'))} bytes <= {MAX_BYTES}; COA-01..07, VS-01..03 + ST-01..14, "
        "21 active capabilities (c-11 absent), Motivation spine, AP-01..AP-33 PF-1 v5 uid/version "
        "grounded; endpoints and views resolve; models.validate/models.publish source present "
        "(live validate/publish results live-pending; model.programme_id column from migration "
        "0281, live model row anchor live-pending)"
    )
elif tag == "CU9.2":
    print(
        "ok: CU9.2 COA-01..COA-07 are course_of_action; the model meta/description is "
        "tenant-attributable (tenant-scoped model schema, tenant_id/FORCE RLS verified statically) "
        "with the programme anchor in meta; no campaign/benefit trace_link binding fields are "
        "written; trace_link END_TYPES states the allowed ends (live publish/traceability results "
        "live-pending; model.programme_id column from migration 0281, live model row anchor "
        "live-pending)"
    )
else:
    print(
        "ok: CU9.3 every element carries a unique meta.key per model (no duplicate key; every "
        "active capability element exists with its meta.key); models.traceability exists in "
        "crates/actions/src/model/tools.rs and returns untraced; the model fabricates no trace "
        "bindings, so unbound items are reported, not invented (live traceability results "
        "live-pending)"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  CU9.1 | CU9.2 | CU9.3) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_programme_model_core.sh CU9.1|CU9.2|CU9.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_programme_model_core: FAIL" >&2
  exit 1
fi
