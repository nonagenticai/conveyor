#!/usr/bin/env python3
"""Offline checks for the DRAFT Phase B business model (stdlib only; no network, no DB).

Usage: python3 05-model/check_business_model.py [model.json]

Checks the business-family catalogues, C-11/BS-11 exclusion, the 61-kind profile's Business kinds,
the 11 relationship kinds, endpoint kinds per relationship direction, the ArchiMate 3.2 registry
matrix, meta.source on every relationship, the Strategy reference slice, and view/connection consistency.
Profile + reference legality only; not render, hash, publish, DB or certification.
"""
from __future__ import annotations
import json, re, sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT = HERE.parents[2] / "docs/architecture/conveyor-strategy/models/business_hld.archimate.json"
PROFILE_RS = HERE.parents[2] / "crates/domain/src/profile/archimate.rs"

KINDS = {
 "resource": "Strategy", "capability": "Strategy", "value_stream": "Strategy", "course_of_action": "Strategy",
 "business_actor": "Business", "business_role": "Business", "business_collaboration": "Business", "business_interface": "Business",
 "business_process": "Business", "business_function": "Business", "business_interaction": "Business", "business_event": "Business",
 "business_service": "Business", "business_object": "Business", "contract": "Business", "representation": "Business",
 "product": "Business", "application_component": "Application", "application_collaboration": "Application", "application_interface": "Application",
 "application_function": "Application", "application_interaction": "Application", "application_process": "Application", "application_event": "Application",
 "application_service": "Application", "data_object": "Application", "node": "Technology", "device": "Technology",
 "system_software": "Technology", "technology_collaboration": "Technology", "technology_interface": "Technology", "path": "Technology",
 "communication_network": "Technology", "technology_function": "Technology", "technology_process": "Technology", "technology_interaction": "Technology",
 "technology_event": "Technology", "technology_service": "Technology", "artifact": "Technology", "equipment": "Physical",
 "facility": "Physical", "distribution_network": "Physical", "material": "Physical", "stakeholder": "Motivation",
 "driver": "Motivation", "assessment": "Motivation", "goal": "Motivation", "outcome": "Motivation",
 "principle": "Motivation", "requirement": "Motivation", "constraint": "Motivation", "meaning": "Motivation",
 "value": "Motivation", "work_package": "Implementation", "deliverable": "Implementation", "implementation_event": "Implementation",
 "plateau": "Implementation", "gap": "Implementation", "location": "Composite", "grouping": "Composite",
 "junction": "Composite",
}
RELS = {
 "composition": "Matrix", "aggregation": "Matrix", "assignment": "Matrix", "realization": "Matrix",
 "serving": "Matrix", "access": "Matrix", "influence": "Matrix", "triggering": "Matrix",
 "flow": "Matrix", "specialization": "Matrix", "association": "Matrix",
}
FAMILIES = {
 "ba": ("business_actor", 1, 11, set(), "business actors"),
 "br": ("business_role", 1, 40, set(), "business roles (BR-01..BR-40 required minimum)"),
 "bf": ("business_function", 1, 14, set(), "business functions"),
 "bp": ("business_process", 1, 19, set(), "business processes"),
 "bs": ("business_service", 1, 22, {11}, "business services (BS-11 deferred/excluded)"),
 "bo": ("business_object", 1, 21, set(), "business objects"),
}
ALLOWED_PAIRS = {
 ("assignment", "business_actor", "business_role"),
 ("assignment", "business_role", "business_process"),
 ("assignment", "business_role", "business_function"),
 ("assignment", "business_role", "business_service"),
 ("realization", "business_process", "business_service"),
 ("realization", "business_process", "value_stream"),
 ("realization", "business_function", "capability"),
 ("realization", "business_service", "capability"),
 ("serving", "business_service", "business_actor"),
 ("serving", "business_service", "business_role"),
 ("access", "business_process", "business_object"),
 ("access", "business_function", "business_object"),
 ("access", "business_service", "business_object"),
 ("triggering", "business_process", "business_process"),
 ("composition", "value_stream", "value_stream"),
 ("flow", "value_stream", "value_stream"),
}


def _load_matrix():
    try:
        text = PROFILE_RS.read_text(encoding="utf-8")
        tb = text.split("pub static MATRIX_TARGETS", 1)[1].split("];", 1)[0]
        mb = text.split("pub static RELATIONSHIP_MATRIX", 1)[1].split("];", 1)[0]
    except (OSError, IndexError):
        return [], {}
    targets = re.findall(r'"([a-z_]+)"', tb)
    rows = {
        (s, r): int(mask, 16)
        for s, r, mask in re.findall(
            r'\("([a-z_]+)",\s*"([a-z_]+)",\s*(0x[0-9a-fA-F]+)\)', mb
        )
    }
    return targets, rows


MATRIX_TARGETS, RELATIONSHIP_MATRIX = _load_matrix()


def matrix_legal(kind: str, source_kind: str, target_kind: str) -> bool:
    if not MATRIX_TARGETS:
        return False
    if target_kind not in MATRIX_TARGETS:
        return False
    bit = MATRIX_TARGETS.index(target_kind)
    mask = RELATIONSHIP_MATRIX.get((source_kind, kind))
    return mask is not None and bool((mask >> bit) & 1)


def main() -> int:
    path = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else DEFAULT
    errors: list[str] = []
    if not MATRIX_TARGETS or not RELATIONSHIP_MATRIX:
        errors.append("the ArchiMate 3.2 relationship matrix was not parsed from the profile source")
    try:
        model = json.loads(path.read_text())
    except Exception as exc:
        print(f"FAIL: cannot read {path}: {exc}")
        return 1
    els = {}
    for e in model.get("elements", []):
        k = e.get("key")
        if not k:
            errors.append("element without key"); continue
        if k in els: errors.append(f"duplicate element key {k}")
        els[k] = e
        if e.get("kind") not in KINDS:
            errors.append(f"{k}: kind {e.get('kind')!r} out of 61-kind profile")
        meta = e.get("meta") or {}
        if meta.get("key") != k:
            errors.append(f"{k}: meta.key != key")
        if not str(meta.get("source", "")).strip() and not str(meta.get("reference_model", "")).strip():
            errors.append(f"{k}: missing meta.source")
    fam_seen = {f: set() for f in FAMILIES}
    for k, e in els.items():
        m = re.fullmatch(r"(ba|br|bf|bp|bs|bo)-(\d{2})", k)
        if m:
            fam, n = m.group(1), int(m.group(2))
            kind, lo, hi, excluded, desc = FAMILIES[fam]
            if n in excluded:
                errors.append(f"{k} (Sales) is deferred and must be absent")
            elif n < lo:
                errors.append(f"{k}: out of bounds for {desc}")
            if e.get("kind") != kind:
                errors.append(f"{k}: expected kind {kind}, got {e.get('kind')!r}")
            fam_seen[fam].add(n)
    for fam, (kind, lo, hi, excluded, desc) in FAMILIES.items():
        expected = {n for n in range(lo, hi + 1) if n not in excluded}
        missing = sorted(expected - fam_seen[fam])
        if missing:
            errors.append(f"missing {desc}: " + ", ".join(f"{fam}-{n:02d}" for n in missing))
    if len(els) < 164:
        errors.append(f"expected at least 164 elements, got {len(els)}")
    if len(model.get("relationships", [])) < 318:
        errors.append(f"expected at least 318 relationships, got {len(model.get('relationships', []))}")
    if "c-11" in els:
        errors.append("c-11 (C-11 Sales, deferred) must be absent")
    if "st-14" not in els:
        errors.append("st-14 reference stage missing")
    caps = sorted(k for k in els if k.startswith("c-"))
    if len(caps) != 21:
        errors.append(f"expected 21 active capability elements, got {len(caps)}")
    for k in els:
        if k.startswith("c-") or k.startswith("vs-") or k.startswith("st-"):
            if (els[k].get("meta") or {}).get("reference_model") != "05-model/conveyor-target.archimate.json":
                errors.append(f"{k}: strategy reference slice element missing meta.reference_model")

    rel_keys = set(); triples = set()
    for r in model.get("relationships", []):
        rk = r.get("key"); kind = r.get("kind"); s = r.get("source"); t = r.get("target")
        if rk in rel_keys: errors.append(f"duplicate relationship key {rk}")
        rel_keys.add(rk)
        if kind not in RELS:
            errors.append(f"{rk}: relationship kind {kind!r} out of 11-kind profile"); continue
        if s not in els or t not in els:
            errors.append(f"{rk}: endpoint missing ({s} -> {t})"); continue
        meta = r.get("meta") or {}
        if not str(meta.get("source", "")).strip():
            errors.append(f"{rk}: missing meta.source")
        if (kind, s, t) in triples:
            errors.append(f"duplicate edge {kind} {s} -> {t}")
        triples.add((kind, s, t))
        sk, tk = els[s]["kind"], els[t]["kind"]
        if RELS[kind] == "Matrix" and not matrix_legal(kind, sk, tk):
            errors.append(f"{rk}: illegal {kind} under the ArchiMate 3.2 matrix {s}({sk}) -> {t}({tk})")
        if (kind, sk, tk) not in ALLOWED_PAIRS:
            errors.append(f"{rk}: disallowed endpoint kinds {kind} {sk} -> {tk} ({s} -> {t})")
        if kind == "realization" and t == "st-14":
            errors.append(f"{rk}: active process realizes deferred stage ST-14")
    views = model.get("views", [])
    if len(views) < 5:
        errors.append(f"expected at least 5 views, got {len(views)}")
    for v in views:
        vk = v.get("key"); placed = set(); poss = set()
        if v.get("kind") != "archimate_view":
            errors.append(f"{vk}: kind must be archimate_view")
        if not str((v.get("meta") or {}).get("viewpoint", "")).strip():
            errors.append(f"{vk}: meta.viewpoint required")
        if (v.get("meta") or {}).get("metamodel") != "ArchiMate 3.2":
            errors.append(f"{vk}: meta.metamodel must be ArchiMate 3.2")
        for o in v.get("objects", []):
            ek = o.get("element")
            if ek not in els: errors.append(f"{vk}: unknown element {ek}")
            if ek in placed: errors.append(f"{vk}: element {ek} placed twice")
            placed.add(ek)
            pos = o.get("position")
            if pos in poss: errors.append(f"{vk}: duplicate position {pos}")
            poss.add(pos)
            b = o.get("bounds") or {}
            if not all(isinstance(b.get(x), (int, float)) for x in ("x","y","w","h")) or b.get("w",0) <= 0 or b.get("h",0) <= 0:
                errors.append(f"{vk}: bad bounds for {ek}")
        rmap = {r["key"]: r for r in model.get("relationships", [])}
        for ck in v.get("connections", []):
            if ck not in rmap:
                errors.append(f"{vk}: unknown connection {ck}"); continue
            r = rmap[ck]
            if r["source"] not in placed or r["target"] not in placed:
                errors.append(f"{vk}: connection {ck} endpoint not placed")
    if errors:
        print(f"FAIL: {len(errors)} error(s) in {path.name}")
        for e in errors[:200]:
            print("  - " + e)
        return 1
    print(f"PASS: {path.name} — Phase B DRAFT business model")
    print(f"elements: {len(els)} (kinds: " + ", ".join(f"{k}={v}" for k, v in sorted(Counter(e['kind'] for e in els.values()).items())) + ")")
    print("families: " + ", ".join(f"{f.upper()}={len(fam_seen[f])}" for f in FAMILIES) + f", C={len(caps)}")
    print(f"relationships: {len(model['relationships'])} (kinds: " + ", ".join(f"{k}={v}" for k, v in sorted(Counter(r['kind'] for r in model['relationships']).items())) + ")")
    print("views: " + ", ".join(f"{v['key']}={len(v['objects'])}/{len(v['connections'])}" for v in views))
    print("C-11/BS-11 absent; ST-14 not realized by an active process; matrix legality and endpoint directions satisfied")
    print("Scope: profile + reference legality only; not render, hash, publish, DB or certification")
    return 0


if __name__ == "__main__":
    sys.exit(main())
