#!/usr/bin/env python3
"""Offline checker for conveyor-target.archimate.json (stdlib only; no network, no DB).

Checks:
  * JSON shape and model-artefacts/v1 header (language archimate, language_version 3.2,
    phase_code a, DRAFT title/description, elements/relationships/views lists)
  * unique element / relationship / view keys
  * element and relationship kinds are in the repo profile
    (crates/domain/src/profile/archimate.rs: 61 element kinds, 11 relationship kinds;
    parsed from that file where present, otherwise the exact 61/11 embedded below)
  * forbidden kind strings rejected: constraint, stage, restricts, serves
  * ID bounds: AP 1-20, C 1-22 excluding C-11 (DEFERRED, not active), VS 1-3, ST 1-14,
    COA 1-7; plus the inventory families SH 1-8, DR 1-10, AS 1-8, GO 1-12, RQ 1-14,
    CON 1-8 (requirement tagged meta.type='constraint'), RES 1-14; OUT ids only from the
    confirmed OUT catalogue {out-04, out-05, out-07, out-10} with meta.catalogue_status
    CONFIRMED and its operational outcome; undefined OUT ids stay explicit GAP and are
    rejected (never modelled)
  * stage convention: st-xx is a value_stream element with meta.type='stage' and
    meta.key='st-xx' (there is no stage kind)
  * relationship endpoints exist, no duplicate (kind, source, target) edge, meta.source present
  * the ArchiMate 3.2 registry relationship matrix (11,443 allowed triples)
  * views: 3-4 archimate_view objects, meta.viewpoint + meta.metamodel 'ArchiMate 3.2',
    every view object references an existing element, every connection references an
    existing relationship whose endpoints are both placed in that view

Scope: profile + reference legality only; not ArchiMate certification, render, hash,
DB or publish. The profile enforces the ArchiMate 3.2 registry relationship matrix
(11,443 allowed triples over the 61 x 11 x 61 grid).
"""
from __future__ import annotations

import json
import re
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
MODEL_PATH = HERE / "conveyor-target.archimate.json"
# crates/domain/src/profile/archimate.rs relative to this file's package directory.
PROFILE_CANDIDATES = [
    HERE.parents[3] / "crates/domain/src/profile/archimate.rs",
    HERE.parents[2] / "crates/domain/src/profile/archimate.rs",
]

# Exact profile lists from crates/domain/src/profile/archimate.rs (2026-12-19), used only
# if the Rust source cannot be parsed (e.g. the file was copied out of the repo).
ELEMENT_KINDS_FALLBACK = {
    "resource": "Strategy",
    "capability": "Strategy",
    "value_stream": "Strategy",
    "course_of_action": "Strategy",
    "business_actor": "Business",
    "business_role": "Business",
    "business_collaboration": "Business",
    "business_interface": "Business",
    "business_process": "Business",
    "business_function": "Business",
    "business_interaction": "Business",
    "business_event": "Business",
    "business_service": "Business",
    "business_object": "Business",
    "contract": "Business",
    "representation": "Business",
    "product": "Business",
    "application_component": "Application",
    "application_collaboration": "Application",
    "application_interface": "Application",
    "application_function": "Application",
    "application_interaction": "Application",
    "application_process": "Application",
    "application_event": "Application",
    "application_service": "Application",
    "data_object": "Application",
    "node": "Technology",
    "device": "Technology",
    "system_software": "Technology",
    "technology_collaboration": "Technology",
    "technology_interface": "Technology",
    "path": "Technology",
    "communication_network": "Technology",
    "technology_function": "Technology",
    "technology_process": "Technology",
    "technology_interaction": "Technology",
    "technology_event": "Technology",
    "technology_service": "Technology",
    "artifact": "Technology",
    "equipment": "Physical",
    "facility": "Physical",
    "distribution_network": "Physical",
    "material": "Physical",
    "stakeholder": "Motivation",
    "driver": "Motivation",
    "assessment": "Motivation",
    "goal": "Motivation",
    "outcome": "Motivation",
    "principle": "Motivation",
    "requirement": "Motivation",
    "constraint": "Motivation",
    "meaning": "Motivation",
    "value": "Motivation",
    "work_package": "Implementation",
    "deliverable": "Implementation",
    "implementation_event": "Implementation",
    "plateau": "Implementation",
    "gap": "Implementation",
    "location": "Composite",
    "grouping": "Composite",
    "junction": "Composite",
}
RELATIONSHIP_KINDS_FALLBACK = {
    "composition": "Matrix",
    "aggregation": "Matrix",
    "assignment": "Matrix",
    "realization": "Matrix",
    "serving": "Matrix",
    "access": "Matrix",
    "influence": "Matrix",
    "triggering": "Matrix",
    "flow": "Matrix",
    "specialization": "Matrix",
    "association": "Matrix",
}

ELEMENT_KINDS = dict(ELEMENT_KINDS_FALLBACK)
RELATIONSHIP_KINDS = dict(RELATIONSHIP_KINDS_FALLBACK)
PROFILE_SOURCE = "embedded exact copy of crates/domain/src/profile/archimate.rs (61/11)"


MATRIX_TARGETS: list[str] = []
RELATIONSHIP_MATRIX: dict[tuple[str, str], int] = {}


def matrix_legal(relationship: str, source_kind: str, target_kind: str) -> bool:
    if not MATRIX_TARGETS:
        return False
    try:
        bit = MATRIX_TARGETS.index(target_kind)
    except ValueError:
        return False
    mask = RELATIONSHIP_MATRIX.get((source_kind, relationship))
    return mask is not None and bool((mask >> bit) & 1)


def load_profile() -> None:
    global ELEMENT_KINDS, RELATIONSHIP_KINDS, PROFILE_SOURCE, MATRIX_TARGETS, RELATIONSHIP_MATRIX
    for candidate in PROFILE_CANDIDATES:
        if not candidate.is_file():
            continue
        text = candidate.read_text(encoding="utf-8")
        try:
            el_block = text.split("pub static ELEMENT_KINDS", 1)[1].split("];", 1)[0]
            rel_block = text.split("pub static RELATIONSHIP_KINDS", 1)[1].split("];", 1)[0]
            els = re.findall(
                r'kind:\s*"([a-z_]+)",\s*layer:\s*Some\(Layer::([A-Za-z]+)\)', el_block
            )
            rels = re.findall(
                r'kind:\s*"([a-z_]+)",\s*rule:\s*RelationshipRule::([A-Za-z]+)', rel_block
            )
            if len(els) == 61 and len(rels) == 11:
                ELEMENT_KINDS = {k: layer for k, layer in els}
                RELATIONSHIP_KINDS = {k: rule for k, rule in rels}
                try:
                    targets_block = text.split("pub static MATRIX_TARGETS", 1)[1].split("];", 1)[0]
                    MATRIX_TARGETS = re.findall(r'"([a-z_]+)"', targets_block)
                    matrix_block = text.split("pub static RELATIONSHIP_MATRIX", 1)[1].split("];", 1)[0]
                    RELATIONSHIP_MATRIX = {
                        (s, r): int(mask, 16)
                        for s, r, mask in re.findall(
                            r'\("([a-z_]+)",\s*"([a-z_]+)",\s*(0x[0-9a-fA-F]+)\)', matrix_block
                        )
                    }
                except IndexError:
                    MATRIX_TARGETS, RELATIONSHIP_MATRIX = [], {}
                PROFILE_SOURCE = f"parsed from {candidate} (61 element kinds / 11 relationship kinds)"
                return
        except (IndexError, ValueError):
            continue


FORBIDDEN_KINDS = {"constraint", "stage", "restricts", "serves"}

FAMILIES = {
    # family: (expected kind, min, max, excluded numbers, description)
    "ap": ("principle", 1, 20, set(), "principles AP-01..AP-20"),
    "c": ("capability", 1, 22, {11}, "active capabilities C-01..C-10, C-12..C-22 (C-11 DEFERRED)"),
    "vs": ("value_stream", 1, 3, set(), "value streams VS-01..VS-03"),
    "st": ("value_stream", 1, 14, set(), "stages ST-01..ST-14 (value_stream elements)"),
    "coa": ("course_of_action", 1, 7, set(), "courses of action COA-01..COA-07"),
    "sh": ("stakeholder", 1, 8, set(), "stakeholders SH-01..SH-08"),
    "dr": ("driver", 1, 10, set(), "drivers DR-01..DR-10"),
    "as": ("assessment", 1, 8, set(), "assessments AS-01..AS-08"),
    "go": ("goal", 1, 12, set(), "goals GO-01..GO-12"),
    "rq": ("requirement", 1, 14, set(), "requirements RQ-01..RQ-14"),
    "con": ("requirement", 1, 8, set(), "constraints CON-01..CON-08 (requirement meta.type='constraint')"),
    "res": ("resource", 1, 14, set(), "resources RES-01..RES-14"),
}
OUT_ALLOWED = {"out-04", "out-05", "out-07", "out-10"}
# Confirmed OUT catalogue (05-model/OUT-CATALOGUE.md; package sources 01-prior/02 §4 chains and
# 00-decisions/02 §3b). Undefined OUT ids stay explicit GAP and are not modelled.
OUT_CONFIRMED = {
    "out-04": "O3 Every decision is auditable",
    "out-05": "O5 The conveyor develops and operates itself",
    "out-07": "O8 Marketing and sales run on governed runs",
    "out-10": "O11 Configuration changes are measured and adopted on evidence",
}
OUT_GAP_IDS = {"OUT-02", "OUT-03", "OUT-08", "OUT-09"}
KEY_RE = re.compile(r"^(ap|c|vs|st|coa|sh|dr|as|go|rq|con|res|out)-(\d{2})$")


def main() -> int:
    load_profile()
    errors: list[str] = []
    if not MATRIX_TARGETS or not RELATIONSHIP_MATRIX:
        errors.append("the ArchiMate 3.2 relationship matrix was not parsed from the profile source")

    def err(msg: str) -> None:
        errors.append(msg)

    model_path = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else MODEL_PATH
    try:
        raw = model_path.read_text(encoding="utf-8")
        model = json.loads(raw)
    except FileNotFoundError:
        print(f"FAIL: model file not found: {model_path}")
        return 1
    except json.JSONDecodeError as exc:
        print(f"FAIL: JSON syntax error: {exc}")
        return 1

    if not isinstance(model, dict):
        print("FAIL: top-level JSON value is not an object")
        return 1

    # ---- header / shape ----
    expected_header = {
        "schema": "model-artefacts/v1",
        "language": "archimate",
        "language_version": "3.2",
        "phase_code": "a",
    }
    for field, want in expected_header.items():
        if model.get(field) != want:
            err(f"header: {field} must be {want!r}, got {model.get(field)!r}")
    for field in ("title", "description"):
        val = model.get(field)
        if not isinstance(val, str) or not val.strip():
            err(f"header: {field} must be a non-empty string")
        elif "DRAFT" not in val.upper():
            err(f"header: {field} must be marked DRAFT")
    for field in ("elements", "relationships", "views"):
        if not isinstance(model.get(field), list):
            err(f"header: {field} must be a list")

    elements = model.get("elements") if isinstance(model.get("elements"), list) else []
    relationships = model.get("relationships") if isinstance(model.get("relationships"), list) else []
    views = model.get("views") if isinstance(model.get("views"), list) else []

    # ---- elements ----
    el_by_key: dict[str, dict] = {}
    family_seen: dict[str, set[int]] = {f: set() for f in FAMILIES}
    out_seen: set[str] = set()
    for i, e in enumerate(elements):
        if not isinstance(e, dict):
            err(f"element[{i}]: not an object")
            continue
        key = e.get("key")
        kind = e.get("kind")
        name = e.get("name")
        if not isinstance(key, str) or not key:
            err(f"element[{i}]: missing key")
            continue
        if key in el_by_key:
            err(f"element {key}: duplicate key")
        el_by_key[key] = e
        if not isinstance(kind, str) or not kind:
            err(f"element {key}: missing kind")
            continue
        if kind in FORBIDDEN_KINDS:
            err(f"element {key}: forbidden kind string {kind!r} (use value_stream for stages, requirement with meta.type='constraint' for constraints, no restricts/serves)")
        elif kind not in ELEMENT_KINDS:
            err(f"element {key}: kind {kind!r} is not in the 61-kind repo profile")
        if not isinstance(name, str) or not name.strip():
            err(f"element {key}: missing name")
        meta = e.get("meta")
        if not isinstance(meta, dict):
            err(f"element {key}: meta object is required")
            meta = {}
        elif meta.get("key") != key:
            err(f"element {key}: meta.key must equal the element key (got {meta.get('key')!r})")

        m = KEY_RE.match(key)
        if not m:
            err(f"element {key}: key is not in a known ID family (ap/c/vs/st/coa/sh/dr/as/go/rq/con/res/out)")
            continue
        fam, num_s = m.group(1), m.group(2)
        num = int(num_s)
        if fam == "out":
            if key not in OUT_ALLOWED:
                err(f"element {key}: undefined OUT id stays explicit GAP and is not modelled (confirmed catalogue only: {sorted(OUT_ALLOWED)})")
            out_seen.add(key)
            if kind != "outcome":
                err(f"element {key}: OUT id must have kind 'outcome', got {kind!r}")
            status = meta.get("catalogue_status")
            if not isinstance(status, str) or not status.startswith("CONFIRMED"):
                err(f"element {key}: OUT element must carry meta.catalogue_status starting 'CONFIRMED' from the authored OUT catalogue")
            if meta.get("operational_outcome") != OUT_CONFIRMED.get(key):
                err(f"element {key}: meta.operational_outcome must be {OUT_CONFIRMED.get(key)!r} (confirmed OUT catalogue label)")
            if not isinstance(meta.get("source"), str) or not meta["source"].strip():
                err(f"element {key}: OUT element must cite its catalogue source in meta.source")
            continue
        exp_kind, lo, hi, excluded, desc = FAMILIES[fam]
        if not (lo <= num <= hi):
            err(f"element {key}: out of ID bounds {desc} ({lo}-{hi})")
        if num in excluded:
            err(f"element {key}: C-11 (Sales) is DEFERRED and not active until M3 opens; it must be excluded from the model")
        if kind != exp_kind:
            err(f"element {key}: expected kind {exp_kind!r}, got {kind!r}")
        if fam == "st":
            if meta.get("type") != "stage":
                err(f"element {key}: stage element must carry meta.type='stage'")
            if meta.get("key") != key:
                err(f"element {key}: stage element must carry meta.key={key!r}")
        if fam == "con":
            if kind != "requirement" or meta.get("type") != "constraint":
                err(f"element {key}: constraint must be kind 'requirement' with meta.type='constraint'")
        if fam == "rq" and meta.get("type") == "constraint":
            err(f"element {key}: meta.type='constraint' belongs to con-NN keys, not rq-NN")
        if fam == "c" and not isinstance(meta.get("domain"), str):
            err(f"element {key}: capability must state its 7-domain meta.domain")
        family_seen[fam].add(num)

    # ID bounds completeness for the defined catalogues
    for fam, (exp_kind, lo, hi, excluded, desc) in FAMILIES.items():
        expected = {n for n in range(lo, hi + 1) if n not in excluded}
        missing = sorted(expected - family_seen[fam])
        if missing:
            labels = ", ".join(f"{fam}-{n:02d}" for n in missing)
            err(f"ID bounds: missing expected {desc}: {labels}")
    missing_out = sorted(OUT_ALLOWED - out_seen)
    if missing_out:
        err("ID bounds: the full confirmed OUT catalogue is not present; missing " + ", ".join(missing_out))
    catalogue_path = HERE / "OUT-CATALOGUE.md"
    if not catalogue_path.is_file():
        err("OUT catalogue: 05-model/OUT-CATALOGUE.md is missing")
    else:
        catalogue_text = catalogue_path.read_text(encoding="utf-8")
        for key in sorted(OUT_ALLOWED):
            if key.upper() not in catalogue_text:
                err(f"OUT catalogue: OUT-CATALOGUE.md does not name confirmed {key.upper()}")
        for gap_id in sorted(OUT_GAP_IDS):
            if gap_id not in catalogue_text:
                err(f"OUT catalogue: OUT-CATALOGUE.md does not record undefined id {gap_id} as an explicit GAP")
        if "GAP" not in catalogue_text:
            err("OUT catalogue: OUT-CATALOGUE.md must record the undefined OUT ids as explicit GAP")

    # ---- relationships ----
    rel_by_key: dict[str, dict] = {}
    rel_triples: set[tuple[str, str, str]] = set()
    for i, r in enumerate(relationships):
        if not isinstance(r, dict):
            err(f"relationship[{i}]: not an object")
            continue
        key = r.get("key")
        kind = r.get("kind")
        source = r.get("source")
        target = r.get("target")
        if not isinstance(key, str) or not key:
            err(f"relationship[{i}]: missing key")
            continue
        if key in rel_by_key:
            err(f"relationship {key}: duplicate key")
        rel_by_key[key] = r
        if not isinstance(kind, str) or not kind:
            err(f"relationship {key}: missing kind")
            continue
        if kind in FORBIDDEN_KINDS:
            err(f"relationship {key}: forbidden kind string {kind!r}")
        elif kind not in RELATIONSHIP_KINDS:
            err(f"relationship {key}: kind {kind!r} is not in the 11-kind repo profile")
        if source not in el_by_key:
            err(f"relationship {key}: source {source!r} does not exist")
        if target not in el_by_key:
            err(f"relationship {key}: target {target!r} does not exist")
        meta = r.get("meta")
        if not isinstance(meta, dict) or not isinstance(meta.get("source"), str) or not meta["source"].strip():
            err(f"relationship {key}: meta.source (the document section) is required")
        triple = (kind, source, target)
        if triple in rel_triples:
            err(f"relationship {key}: duplicate edge {source} -[{kind}]-> {target}")
        rel_triples.add(triple)
        if kind in RELATIONSHIP_KINDS and RELATIONSHIP_KINDS[kind] == "Matrix":
            if source in el_by_key and target in el_by_key:
                sk = el_by_key[source].get("kind")
                tk = el_by_key[target].get("kind")
                if sk in ELEMENT_KINDS and tk in ELEMENT_KINDS and not matrix_legal(kind, sk, tk):
                    err(
                        f"relationship {key}: illegal {kind} under the ArchiMate 3.2 matrix: "
                        f"{source} ({sk}) -> {target} ({tk})"
                    )

    # ---- views ----
    if not (3 <= len(views) <= 4):
        err(f"views: expected 3-4 archimate_view objects, got {len(views)}")
    view_keys: set[str] = set()
    for i, v in enumerate(views):
        if not isinstance(v, dict):
            err(f"view[{i}]: not an object")
            continue
        vkey = v.get("key")
        if not isinstance(vkey, str) or not vkey:
            err(f"view[{i}]: missing key")
            continue
        if vkey in view_keys:
            err(f"view {vkey}: duplicate key")
        view_keys.add(vkey)
        if v.get("kind") != "archimate_view":
            err(f"view {vkey}: kind must be 'archimate_view', got {v.get('kind')!r}")
        if not isinstance(v.get("name"), str) or not v["name"].strip():
            err(f"view {vkey}: missing name")
        if not isinstance(v.get("artifact_type_key"), str) or not v["artifact_type_key"].strip():
            err(f"view {vkey}: missing artifact_type_key")
        meta = v.get("meta")
        if not isinstance(meta, dict):
            err(f"view {vkey}: missing meta")
        else:
            if not isinstance(meta.get("viewpoint"), str) or not meta["viewpoint"].strip():
                err(f"view {vkey}: meta.viewpoint is required")
            if meta.get("metamodel") != "ArchiMate 3.2":
                err(f"view {vkey}: meta.metamodel must be 'ArchiMate 3.2', got {meta.get('metamodel')!r}")
        objects = v.get("objects")
        connections = v.get("connections")
        if not isinstance(objects, list) or not objects:
            err(f"view {vkey}: objects must be a non-empty list")
            objects = []
        if not isinstance(connections, list):
            err(f"view {vkey}: connections must be a list")
            connections = []
        placed: set[str] = set()
        positions: set[int] = set()
        for j, o in enumerate(objects):
            if not isinstance(o, dict):
                err(f"view {vkey}: object[{j}] is not an object")
                continue
            ek = o.get("element")
            if ek not in el_by_key:
                err(f"view {vkey}: object references unknown element {ek!r}")
            if ek in placed:
                err(f"view {vkey}: element {ek} is placed more than once")
            placed.add(ek)
            pos = o.get("position")
            if isinstance(pos, int):
                if pos in positions:
                    err(f"view {vkey}: duplicate position {pos}")
                positions.add(pos)
            else:
                err(f"view {vkey}: object {ek} missing integer position")
            b = o.get("bounds")
            if not isinstance(b, dict) or not all(isinstance(b.get(k), (int, float)) for k in ("x", "y", "w", "h")):
                err(f"view {vkey}: object {ek} bounds must have numeric x,y,w,h")
            elif b["w"] <= 0 or b["h"] <= 0:
                err(f"view {vkey}: object {ek} bounds w/h must be positive")
        seen_conn: set[str] = set()
        for ck in connections:
            if ck in seen_conn:
                err(f"view {vkey}: duplicate connection {ck}")
            seen_conn.add(ck)
            if ck not in rel_by_key:
                err(f"view {vkey}: connection references unknown relationship {ck!r}")
                continue
            r = rel_by_key[ck]
            if r.get("source") not in placed or r.get("target") not in placed:
                err(f"view {vkey}: connection {ck} endpoints ({r.get('source')} -> {r.get('target')}) are not both placed in the view")

    if errors:
        print(f"FAIL: {len(errors)} error(s) in {model_path.name}")
        for e in errors[:200]:
            print("  - " + e)
        if len(errors) > 200:
            print(f"  ... and {len(errors) - 200} more")
        return 1

    # ---- PASS summary ----
    el_kinds = Counter(e["kind"] for e in elements)
    rel_kinds = Counter(r["kind"] for r in relationships)
    print(f"PASS: {model_path.name} is a DRAFT conveyor Motivation & Strategy target model")
    print(f"profile: conveyor-archimate-3.2-v1 ({PROFILE_SOURCE})")
    print(f"header: schema={model['schema']} language={model['language']} language_version={model['language_version']} phase_code={model['phase_code']}")
    print(f"elements: {len(elements)} (kinds: {', '.join(f'{k}={v}' for k, v in sorted(el_kinds.items()))})")
    fam_counts = (
        [f"{fam.upper()}={len(v)}" for fam, v in (("ap", family_seen["ap"]), ("c", family_seen["c"]), ("vs", family_seen["vs"]),
         ("st", family_seen["st"]), ("coa", family_seen["coa"]), ("sh", family_seen["sh"]), ("dr", family_seen["dr"]),
         ("as", family_seen["as"]), ("go", family_seen["go"]), ("rq", family_seen["rq"]), ("con", family_seen["con"]),
         ("res", family_seen["res"]))]
        + [f"OUT={len(out_seen)}"]
    )
    print("element families: " + ", ".join(fam_counts))
    print(f"constraints: {sum(1 for e in elements if e.get('meta', {}).get('type') == 'constraint')} requirement elements tagged meta.type='constraint'")
    print(f"stages: {sum(1 for e in elements if e.get('meta', {}).get('type') == 'stage')} value_stream elements tagged meta.type='stage' (meta.key='st-xx')")
    print(f"relationships: {len(relationships)} (kinds: {', '.join(f'{k}={v}' for k, v in sorted(rel_kinds.items()))})")
    print(f"views: {len(views)} (objects/connections: " + ", ".join(f"{v['key']}={len(v['objects'])}/{len(v['connections'])}" for v in views) + ")")
    print("forbidden kind strings constraint/stage/restricts/serves: none present")
    print("ID bounds and exclusions: AP 1-20, C 1-22 excluding C-11 (deferred), VS 1-3, ST 1-14, COA 1-7, SH/DR/AS/GO/RQ/CON/RES within inventory bounds; OUT catalogue confirmed 4 labels (OUT-04, OUT-05, OUT-07, OUT-10); undefined OUT ids stay explicit GAP")
    print("ArchiMate 3.2 registry matrix: satisfied on every edge")
    print("Scope: profile + reference legality only; not ArchiMate certification, render, hash, DB or publish")
    return 0


if __name__ == "__main__":
    sys.exit(main())
