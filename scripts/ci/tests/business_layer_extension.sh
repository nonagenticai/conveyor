#!/usr/bin/env bash
# conveyor#3111 — WP-8: BA1.1–BA1.2 Phase B Business layer extension + new roles/RACI.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/business_layer_extension.sh BA1.1
#   bash scripts/ci/tests/business_layer_extension.sh BA1.2
#   bash scripts/ci/tests/business_layer_extension.sh BA1.3
#   bash scripts/ci/tests/business_layer_extension.sh          # runs BA1.1, BA1.2 and BA1.3
# Reads committed docs, the committed Phase B model and the programme strategy model only: no
# network, no clock, no database, no cargo compile. BA1.3 (the C-U6/model-binding/DB half: 3
# artifact_type rows via migration 0282 + the 4 remaining view bindings, 5 bound total) landed
# locally in WP-14 (#3164); the CONVEYOR-STRATEGY Business-layer model is published live
# (live read-back 2026-12-29: revision seq 4, content_hash d3e0d6e8…28c8).
# BA1.1 asserts the destination: docs/architecture/programme/models/programme_strategy.archimate.json
# meta.business_layer.model must resolve to the Business-layer model; a missing or wrong reference
# fails with a clear message (the reference landed in WP-8, #3151 C-U9).
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=BA1.1 BUSINESS-ARCHITECTURE.md §3–§9 catalogues and §5 capability × stage matrix match
#                 the Phase B model by id/key/kind both directions (BA 11, BR >= 43 incl.
#                 br-39…br-43 with sources, BF 14, BP 19, BS 24 active, BO 21); the model carries
#                 >= 173 elements / >= 336 relationships / >= 5 views, all Business layer kinds,
#                 c-11/c-23/c-24 active and ST-14 composition/flow-only; the capability_stage_matrix
#                 in business_layer_raci.json matches §5 and the model stages; the programme
#                 strategy model meta.business_layer.model points to this Business-layer model; §13
#                 records BA1.1/BA1.2 landed locally in WP-8, BA1.3 landed locally in WP-14
#                 (#3164), the live read-back 2026-12-29 with the published revision seq 4
#                 (01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b, content_hash d3e0d6e8…28c8, Board decision
#                 01a2c1d3-5330-7088-b654-dd660e51e942, validation 01a2c1d3-44d5-780f-b3c9-a054e94890e1),
#                 and the RACI baseline live-pending.
# @verify=BA1.2 the RACI JSON exists (business-layer-raci/v1), has new programme roles with a
#                 resolvable source, covers all 24 active capabilities with exactly one A and
#                 >=1 R (R != A), resolves all BR ids to §3.2, assigns A for C-18..C-24, agrees with
#                 the BUSINESS-ARCHITECTURE.md §3.3 rows, names seats not users, and states that
#                 live raci_assignment rows are live-pending (not claimed).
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
import shutil
import sys
import tempfile
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

DOC_REL = "docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md"
MODEL_REL = "docs/architecture/conveyor-strategy/models/business_hld.archimate.json"
RACI_REL = "docs/architecture/programme/models/business_layer_raci.json"
PGM_REL = "docs/architecture/programme/models/programme_strategy.archimate.json"
ACTIVE_CAPS = [f"C-{n:02d}" for n in range(1, 25)]
INACTIVE_CAPS = []
BR_RE = re.compile(r"\bBR-\d\d\b")
ACTIVE_CAP_SET = set(ACTIVE_CAPS)
MIN_ELEMENTS = 173
MIN_RELATIONSHIPS = 336
MIN_VIEWS = 5
MIN_ROLES = 43
FAMILY_KINDS = {
    "BA": "business_actor",
    "BR": "business_role",
    "BF": "business_function",
    "BP": "business_process",
    "BS": "business_service",
    "BO": "business_object",
}


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(root, rel):
    try:
        return (Path(root) / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


def section(text, start, end):
    i = text.find(start)
    if i < 0:
        return ""
    j = text.find(end, i + len(start))
    return text[i:j] if j >= 0 else text[i:]


def cells_of(line):
    return [c.strip() for c in line.strip().strip("|").split("|")]


# ── shared doc parsers ───────────────────────────────────────────────────────────────────
def parse_roles(doc):
    sec = section(doc, "### 3.2 Business roles", "### 3.3 ")
    roles = {}
    for line in sec.splitlines():
        if not line.strip().startswith("|"):
            continue
        cells = cells_of(line)
        if not cells:
            continue
        m = re.match(r"^\*\*(BR-\d\d)\*\*\s*(.*)$", cells[0])
        if m:
            roles[m.group(1)] = {"name": m.group(2).strip(), "cells": cells, "line": line}
    return roles


def parse_family(doc, start, end, prefix):
    sec = section(doc, start, end)
    rows = {}
    for line in sec.splitlines():
        if not line.strip().startswith("|"):
            continue
        cells = cells_of(line)
        if not cells:
            continue
        m = re.match(rf"^\*\*({prefix}-\d\d)\*\*\s*(.*)$", cells[0])
        if m:
            rows[m.group(1)] = {"name": re.sub(r"`", "", m.group(2)).strip(), "cells": cells, "line": line}
    return rows


def parse_raci_table(doc):
    sec = section(doc, "### 3.3 RACI accountability matrix", "**Architecture-process accountability facts")
    rows = {}
    bad = []
    for line in sec.splitlines():
        if not line.strip().startswith("|"):
            continue
        cells = cells_of(line)
        if not cells or not re.match(r"^C-\d\d$", cells[0]):
            continue
        if len(cells) != 5:
            bad.append(f"{cells[0]} has {len(cells)} columns, expected 5")
            continue
        rows[cells[0]] = cells
    return sec, rows, bad


def parse_ci(cell):
    text = cell.strip()
    if text in ("", "—", "-"):
        return [], []
    c_part = ""
    i_part = ""
    if text.startswith("I:"):
        i_part = text[2:].strip()
    elif "I:" in text:
        before, i_part = text.split("I:", 1)
        i_part = i_part.strip()
        if "C:" in before:
            c_part = before.split("C:", 1)[1].strip()
    else:
        if "C:" in text:
            c_part = text.split("C:", 1)[1].strip()
    return re.findall(r"BR-\d\d", c_part), re.findall(r"BR-\d\d", i_part)


# ── BA1.1 ────────────────────────────────────────────────────────────────────────────────
def programme_meta_errors(root):
    errs = []
    ppath = Path(root) / PGM_REL
    if not ppath.is_file():
        return [f"programme strategy model {PGM_REL} is missing (WP-8, #3151 C-U9)"]
    try:
        pgm = json.loads(ppath.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        return [f"programme strategy model is unreadable: {exc}"]
    meta = pgm.get("meta")
    bl = meta.get("business_layer") if isinstance(meta, dict) else None
    if not isinstance(bl, dict):
        return [
            "programme strategy model meta.business_layer reference is not present yet "
            "(expected meta.business_layer.model naming "
            "docs/architecture/conveyor-strategy/models/business_hld.archimate.json; WP-8, #3151 C-U9)"
        ]
    ref = bl.get("model")
    if not isinstance(ref, str) or not ref.strip():
        return ["programme strategy model meta.business_layer.model is missing or empty"]
    target = (Path(root) / MODEL_REL).resolve()
    candidates = []
    raw = Path(ref)
    if raw.is_absolute():
        candidates.append(raw)
    else:
        candidates.append(Path(root) / ref)
        candidates.append(ppath.parent / ref)
    resolved = next((c.resolve() for c in candidates if c.exists()), None)
    if resolved is None:
        errs.append(f"programme strategy model meta.business_layer.model {ref!r} does not resolve to an existing file")
    elif resolved != target:
        errs.append(
            f"programme strategy model meta.business_layer.model {ref!r} resolves to {resolved}, "
            f"expected this Business-layer model {target}"
        )
    return errs


def model_errors(root):
    errs = []
    model_path = Path(root) / MODEL_REL
    try:
        model_raw = model_path.read_text(encoding="utf-8")
        model = json.loads(model_raw)
    except (OSError, json.JSONDecodeError) as exc:
        return [f"Phase B business model unreadable: {exc}"], None, None
    elements = model.get("elements") or []
    relationships = model.get("relationships") or []
    views = model.get("views") or []
    if len(elements) < MIN_ELEMENTS:
        errs.append(f"Phase B business model elements {len(elements)} < required minimum {MIN_ELEMENTS}")
    if len(relationships) < MIN_RELATIONSHIPS:
        errs.append(f"Phase B business model relationships {len(relationships)} < required minimum {MIN_RELATIONSHIPS}")
    if len(views) < MIN_VIEWS:
        errs.append(f"Phase B business model views {len(views)} < required minimum {MIN_VIEWS}")
    if len(model_raw.encode("utf-8")) > 512 * 1024:
        errs.append("Phase B business model exceeds the 512 KiB revision.content cap")
    by_key = {}
    for e in elements:
        k = e.get("key")
        if k in by_key:
            errs.append(f"Phase B business model duplicate element key {k!r}")
        by_key[k] = e
    kind_counts = {}
    for e in elements:
        k = e.get("kind")
        kind_counts[k] = kind_counts.get(k, 0) + 1
    minimum_kind_counts = {
        "business_actor": 11, "business_role": MIN_ROLES, "business_function": 14,
        "business_process": 19, "business_service": 24, "business_object": 21,
        "capability": 24, "value_stream": 17,
    }
    for kind, count in minimum_kind_counts.items():
        if kind_counts.get(kind, 0) < count:
            errs.append(f"business model kind {kind} has {kind_counts.get(kind, 0)}, expected >= {count}")
    for kind in FAMILY_KINDS.values():
        if kind_counts.get(kind, 0) < 1:
            errs.append(f"business model lacks the Business layer kind {kind}")

    # required family elements by id / meta.key / meta.id
    for n in range(1, 12):
        key = f"ba-{n:02d}"
        if key not in by_key or by_key[key].get("kind") != "business_actor":
            errs.append(f"business model is missing business_actor element {key}")
    for n in range(1, MIN_ROLES + 1):
        key = f"br-{n:02d}"
        if key not in by_key or by_key[key].get("kind") != "business_role":
            errs.append(f"business model is missing business_role element {key}")
    for n in range(1, 15):
        key = f"bf-{n:02d}"
        if key not in by_key or by_key[key].get("kind") != "business_function":
            errs.append(f"business model is missing business_function element {key}")
    for n in range(1, 20):
        key = f"bp-{n:02d}"
        if key not in by_key or by_key[key].get("kind") != "business_process":
            errs.append(f"business model is missing business_process element {key}")
    for n in range(1, 25):
        key = f"bs-{n:02d}"
        if key not in by_key or by_key[key].get("kind") != "business_service":
            errs.append(f"business model is missing business_service element {key}")
    for cid in ACTIVE_CAPS:
        key = cid.lower()
        if key not in by_key or by_key[key].get("kind") != "capability":
            errs.append(f"business model is missing capability element {key}")
    for n in range(1, 22):
        key = f"bo-{n:02d}"
        if key not in by_key or by_key[key].get("kind") != "business_object":
            errs.append(f"business model is missing business_object element {key}")

    # new programme roles br-39/br-40 are real model elements with source
    for rid, key, source_needles in (
        ("BR-39", "br-39", ("§3.2", "BR-39", "C-16")),
        ("BR-40", "br-40", ("§3.2", "BR-40", "C-22")),
    ):
        e = by_key.get(key)
        if not e:
            errs.append(f"business model is missing new role element {key} ({rid})")
            continue
        meta = e.get("meta") or {}
        if e.get("kind") != "business_role":
            errs.append(f"{key}: kind {e.get('kind')!r}, expected business_role")
        if meta.get("key") != key or meta.get("id") != rid:
            errs.append(f"{key}: meta.key/meta.id must be {key!r}/{rid!r}, got {meta.get('key')!r}/{meta.get('id')!r}")
        if not str(meta.get("source", "")).strip():
            errs.append(f"{key}: missing meta.source")
        elif not all(n in meta["source"] for n in source_needles):
            errs.append(f"{key}: meta.source does not cite the role grounding ({source_needles})")
        if not str(e.get("name", "")).startswith(f"{rid} "):
            errs.append(f"{key}: name {e.get('name')!r} must start with {rid!r}")
    # required source-stated edges for the new roles
    triples = {(r.get("kind"), r.get("source"), r.get("target")) for r in relationships}
    for triple in (
        ("assignment", "br-39", "bp-14"),
        ("assignment", "br-40", "bp-19"),
        ("serving", "bs-16", "br-39"),
        ("serving", "bs-22", "br-40"),
    ):
        if triple not in triples:
            errs.append(f"business model is missing the source-stated edge {triple}")

    # active capabilities present (c-11, c-23, c-24 included); ST-14 not realized by a process
    cap_keys = sorted(k for k in by_key if isinstance(k, str) and k.startswith("c-"))
    if set(cap_keys) != {c.lower() for c in ACTIVE_CAPS}:
        errs.append(f"business model capability elements {cap_keys} != 24 active capabilities")
    if "st-14" not in by_key:
        errs.append("business model is missing ST-14 reference stage")
    else:
        st14 = by_key["st-14"]
        if st14.get("kind") != "value_stream" or (st14.get("meta") or {}).get("type") != "stage":
            errs.append("business model st-14 is not a value_stream stage (meta.type=stage)")
    for r in relationships:
        if "st-14" in (r.get("source"), r.get("target")):
            if r.get("kind") not in ("composition", "flow"):
                errs.append(f"st-14 relationship {r.get('key')} has kind {r.get('kind')!r} (only composition/flow allowed)")
            if r.get("kind") == "realization" and r.get("target") == "st-14":
                errs.append(f"st-14 is realized by {r.get('source')} (no active process realizes ST-14 yet)")
    return errs, model, by_key


def ba11_errors(root):
    errs = []
    doc = read(root, DOC_REL)
    if not doc:
        return ["BUSINESS-ARCHITECTURE.md missing"]

    # §3.1 BA 11 (required ids), §3.2 BR >= 40 with new roles
    sec31 = section(doc, "### 3.1 Business actors", "### 3.2 ")
    ba_ids = set()
    for line in sec31.splitlines():
        if line.strip().startswith("|"):
            cells = cells_of(line)
            m = re.match(r"^\*\*(BA-\d\d)\*\*", cells[0]) if cells else None
            if m:
                ba_ids.add(m.group(1))
    for n in range(1, 12):
        if f"BA-{n:02d}" not in ba_ids:
            errs.append(f"§3.1 is missing business actor BA-{n:02d}")

    roles = parse_roles(doc)
    if len(roles) < MIN_ROLES:
        errs.append(f"§3.2 business roles count {len(roles)} < {MIN_ROLES}")
    for n in range(1, MIN_ROLES + 1):
        if f"BR-{n:02d}" not in roles:
            errs.append(f"§3.2 is missing BR-{n:02d}")
    for new_id in ("BR-39", "BR-40"):
        if new_id not in roles:
            errs.append(f"§3.2 is missing new programme role {new_id}")

    # §4 capability catalogue (24 defined / 24 active, C-11 active)
    sec4 = section(doc, "## 4. Capability catalogue", "## 5. Value streams")
    cap_rows = {}
    for line in sec4.splitlines():
        if line.strip().startswith("|"):
            cells = cells_of(line)
            if cells and re.match(r"^C-\d\d$", cells[0]):
                cap_rows[cells[0]] = cells
    expected_c = set(f"C-{n:02d}" for n in range(1, 25))
    if set(cap_rows) != expected_c:
        errs.append(f"§4 capability catalogue ids {sorted(cap_rows)} != C-01..C-24")
    if "C-11" in cap_rows and "DEFERRED" in " ".join(cap_rows["C-11"]):
        errs.append("§4 C-11 row still carries DEFERRED; C-11 opened with M3 on 2026-12-27")
    active_c_rows = set(cap_rows)
    if len(active_c_rows) != 24:
        errs.append(f"§4 active capability rows {len(active_c_rows)}, expected 24")

    # §5 value streams / stages / matrix
    sec5 = section(doc, "## 5. Value streams, stages and capability", "## 6. Business services")
    for n in range(1, 4):
        if f"VS-{n:02d}" not in sec5:
            errs.append(f"§5 is missing VS-{n:02d}")
    for n in range(1, 15):
        if f"ST-{n:02d}" not in sec5:
            errs.append(f"§5 is missing ST-{n:02d}")
    matrix_sec = section(sec5, "**Capability × value-stream stage matrix**", "Sources by row:")
    table_lines = [l for l in matrix_sec.splitlines() if l.strip().startswith("|")]
    doc_matrix = {}
    if not table_lines:
        errs.append("§5 capability × stage matrix table is missing")
    else:
        header = cells_of(table_lines[0])
        want_header = ["Capability"] + [f"ST-{n:02d}" for n in range(1, 15)]
        if header != want_header:
            errs.append(f"§5 matrix header is {header}, expected {want_header}")
        for line in table_lines[1:]:
            cells = cells_of(line)
            if not cells or not re.match(r"^C-\d\d$", cells[0]):
                continue
            if len(cells) != len(want_header):
                errs.append(f"§5 matrix row {cells[0]} has {len(cells)} cells, expected {len(want_header)}")
                continue
            doc_matrix[cells[0]] = [f"ST-{i:02d}" for i in range(1, 15) if cells[i].strip()]
            if cells[-1].strip() and cells[0] != "C-11":
                errs.append(f"§5 matrix {cells[0]} has an ST-14 mark ({cells[-1]!r}); only C-11 serves ST-14")
        if set(doc_matrix) != ACTIVE_CAP_SET:
            errs.append(f"§5 matrix rows {sorted(doc_matrix)} != 24 active capabilities")
        if "C-11" not in doc_matrix:
            errs.append("§5 matrix omits the C-11 row (C-11 is active since 2026-12-27)")
        if "ST-14" not in doc_matrix.get("C-11", []):
            errs.append("§5 matrix C-11 row does not mark ST-14 (VS-03 ST-13-ST-14)")

    # §6 business services: BS-01..BS-24 present, 24 active
    bs_rows = parse_family(doc, "## 6. Business services", "## 7. Business functions", "BS")
    for n in range(1, 25):
        if f"BS-{n:02d}" not in bs_rows:
            errs.append(f"§6 is missing BS-{n:02d}")
    if "BS-11" in bs_rows and "DEFERRED" in bs_rows["BS-11"]["line"]:
        errs.append("§6 BS-11 still marked DEFERRED; C-11/BS-11 are active since 2026-12-27")
    active_bs = [b for b in bs_rows]
    for bid in active_bs:
        cells = bs_rows[bid]["cells"]
        cid = next((m.group(0) for c in cells[1:2] for m in [re.search(r"C-\d\d", c)] if m), "")
        if cid not in ACTIVE_CAP_SET:
            errs.append(f"§6 {bid} maps to {cid!r}, not an active capability")

    # §7 BF 14, §8 BP 19, §9 BO 21 (required ids)
    doc_families = {
        "BA": parse_family(doc, "### 3.1 Business actors", "### 3.2 ", "BA"),
        "BR": roles,
        "BS": bs_rows,
    }
    for label, start, end, prefix, count in (
        ("BF", "## 7. Business functions", "## 8. Business processes", "BF", 14),
        ("BP", "## 8. Business processes", "## 9. Business objects", "BP", 19),
        ("BO", "## 9. Business objects", "## 10. Business interactions", "BO", 21),
    ):
        rows = parse_family(doc, start, end, prefix)
        doc_families[label] = rows
        for n in range(1, count + 1):
            if f"{prefix}-{n:02d}" not in rows:
                errs.append(f"{start[:7]} is missing {prefix}-{n:02d}")

    # §13 positions: BA1.1/BA1.2 landed locally in WP-8; BA1.3 landed locally in WP-14 #3164;
    # the Business-layer model is published live (live read-back 2026-12-29); RACI stays live-pending
    sec13 = section(doc, "## 13. Phase B positions", "## 14.")
    pos_rows = {}
    for line in sec13.splitlines():
        if line.strip().startswith("|"):
            cells = cells_of(line)
            if cells and cells[0].startswith("**P-BA-"):
                m = re.search(r"P-BA-\d\d", cells[0])
                if m:
                    pos_rows[m.group(0)] = (cells, line)
    for n in range(1, 9):
        if f"P-BA-{n:02d}" not in pos_rows:
            errs.append(f"§13 is missing P-BA-{n:02d}")
    for pid in ("P-BA-01", "P-BA-02", "P-BA-03", "P-BA-04", "P-BA-08"):
        if pid not in pos_rows:
            continue
        cells, line = pos_rows[pid]
        if len(cells) < 6:
            errs.append(f"§13 {pid} has {len(cells)} columns, expected at least 6 (with landing status)")
        for needle in ("BA1.1", "BA1.2", "WP-8", "C-U9", "BA1.3", "WP-14", "#3164"):
            if needle not in line:
                errs.append(f"§13 {pid} does not record {needle!r}")
    if "P-BA-01" in pos_rows:
        line = pos_rows["P-BA-01"][1]
        for needle in ("256 KiB", "512 KiB", "programme_strategy.archimate.json", "business_hld.archimate.json",
                       "meta.business_layer.model"):
            if needle not in line:
                errs.append(f"§13 P-BA-01 does not record the model split/reference ({needle!r})")
    if "P-BA-02" in pos_rows:
        line = pos_rows["P-BA-02"][1]
        for needle in ("BS-01", "BS-22", "BS-11", "24 active"):
            if needle not in line:
                errs.append(f"§13 P-BA-02 landing status missing {needle!r}")
    if "P-BA-03" in pos_rows:
        line = pos_rows["P-BA-03"][1]
        for needle in ("BA", "BR", "BF", "BP", "BO", "BR-01", "BR-39", "BR-40"):
            if needle not in line:
                errs.append(f"§13 P-BA-03 landing status missing {needle!r}")
    if "P-BA-04" in pos_rows:
        line = pos_rows["P-BA-04"][1]
        for needle in ("24 active capabilities", "BR-39", "BR-40", "business_layer_raci.json",
                       "business-layer-raci/v1", "capability_stage_matrix", "live-pending", "R ≠ A"):
            if needle not in line:
                errs.append(f"§13 P-BA-04 landing status missing {needle!r}")
    if "P-BA-08" in pos_rows:
        line = pos_rows["P-BA-08"][1]
        for needle in ("business_footprint", "functional_decomposition", "value_stream_stages",
                       "bindings"):
            if needle not in line:
                errs.append(f"§13 P-BA-08 landing status missing {needle!r}")
    if "WP-8 landing" not in sec13:
        errs.append("§13 has no WP-8 landing paragraph")
    for needle in ("live read-back 2026-12-29", "01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b",
                   "d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8",
                   "01a2c1d3-5330-7088-b654-dd660e51e942", "01a2c1d3-44d5-780f-b3c9-a054e94890e1",
                   "365,882", "published", "live-pending", "BA1.1–BA1.2", "BA1.3", "WP-14", "#3164"):
        if needle not in sec13:
            errs.append(f"§13 landing text does not state {needle!r}")
    if "prepared-only" in sec13:
        errs.append("§13 still carries the old 'prepared-only' model wording; the model is published live")
    if "as-authored baseline" in doc or "GAP (not stated)" in doc:
        errs.append("BUSINESS-ARCHITECTURE.md still carries the old RACI baseline/GAP wording")

    # Phase B business model
    m_errs, model, by_key = model_errors(root)
    errs.extend(m_errs)

    # catalogue identity against the model, both directions (ids/keys/kinds/names)
    if by_key is not None:
        for fam, kind in FAMILY_KINDS.items():
            rows = doc_families.get(fam, {})
            for fid, row in sorted(rows.items()):
                key = fid.lower()
                e = by_key.get(key)
                if not e:
                    errs.append(f"catalogue identity: §{fam} row {fid} has no model element {key}")
                    continue
                meta = e.get("meta") or {}
                if e.get("kind") != kind:
                    errs.append(f"catalogue identity: {fid} model kind {e.get('kind')!r}, expected {kind}")
                if meta.get("key") != key:
                    errs.append(f"catalogue identity: {fid} model meta.key {meta.get('key')!r} != {key!r}")
                if meta.get("id") != fid:
                    errs.append(f"catalogue identity: {fid} model meta.id {meta.get('id')!r} != {fid!r}")
                model_name = str(e.get("name", ""))
                if not model_name.startswith(f"{fid} "):
                    errs.append(f"catalogue identity: {fid} model name {model_name!r} does not start with the id")
                doc_name = row.get("name", "").strip()
                if doc_name:
                    first = next((w for w in re.findall(r"[A-Za-z0-9][A-Za-z0-9-]*", doc_name)), "")
                    if first and first.lower() not in model_name.lower():
                        errs.append(
                            f"catalogue identity: {fid} doc name {doc_name!r} and model name {model_name!r} drift"
                        )
            model_ids = {
                str((e.get("meta") or {}).get("id") or k.upper())
                for k, e in by_key.items() if e.get("kind") == kind
            }
            # ignore the deferred BS-11 if it is absent from model; any other model id must be a doc row
            for mid in sorted(model_ids - set(rows)):
                if fam == "BS" and mid == "BS-11":
                    continue
                errs.append(f"catalogue identity: model {kind} element {mid} is not a §{fam} catalogue row")

    # capability_stage_matrix in business_layer_raci.json cross-checked against §5 and the model
    raci_text = read(root, RACI_REL)
    raci = None
    try:
        raci = json.loads(raci_text) if raci_text else None
    except json.JSONDecodeError as exc:
        errs.append(f"business_layer_raci.json is not valid JSON: {exc}")
    if isinstance(raci, dict):
        csm = raci.get("capability_stage_matrix")
        if not isinstance(csm, dict):
            errs.append("business_layer_raci.json has no capability_stage_matrix section")
        else:
            src = str(csm.get("source", ""))
            if "BUSINESS-ARCHITECTURE.md" not in src or "§5" not in src:
                errs.append("capability_stage_matrix.source must cite BUSINESS-ARCHITECTURE.md §5")
            rows = csm.get("rows")
            if not isinstance(rows, list):
                errs.append("capability_stage_matrix.rows must be a list")
                rows = []
            json_matrix = {}
            for row in rows:
                if not isinstance(row, dict):
                    errs.append("capability_stage_matrix row is not an object")
                    continue
                cid = row.get("capability")
                if not isinstance(cid, str) or not re.fullmatch(r"C-\d\d", cid):
                    errs.append(f"capability_stage_matrix row has bad capability {cid!r}")
                    continue
                if cid in json_matrix:
                    errs.append(f"capability_stage_matrix duplicate row {cid}")
                stages = row.get("stages")
                if not isinstance(stages, list) or not all(isinstance(x, str) and re.fullmatch(r"ST-\d\d", x) for x in stages):
                    errs.append(f"capability_stage_matrix {cid} stages must be a list of ST-nn ids")
                    stages = []
                if len(set(stages)) != len(stages):
                    errs.append(f"capability_stage_matrix {cid} repeats a stage")
                if "ST-14" in stages and cid != "C-11":
                    errs.append(f"capability_stage_matrix {cid} marks ST-14; only C-11 serves ST-14")
                for st in stages:
                    if by_key is not None:
                        se = by_key.get(st.lower())
                        if not se or se.get("kind") != "value_stream" or (se.get("meta") or {}).get("type") != "stage":
                            errs.append(f"capability_stage_matrix {cid} stage {st} has no model stage element")
                json_matrix[cid] = sorted(stages)
            if set(json_matrix) != ACTIVE_CAP_SET:
                errs.append(f"capability_stage_matrix rows {sorted(json_matrix)} != 24 active capabilities")
            if "C-11" not in json_matrix:
                errs.append("capability_stage_matrix omits C-11 (active since 2026-12-27)")
            for cap in sorted(ACTIVE_CAP_SET):
                want = sorted(doc_matrix.get(cap, []))
                got = json_matrix.get(cap)
                if got != want:
                    errs.append(f"capability_stage_matrix {cap} {got} != §5 matrix {want}")
            for vs in ("VS-01", "VS-02", "VS-03"):
                if by_key is not None and (vs.lower() not in by_key or by_key[vs.lower()].get("kind") != "value_stream"):
                    errs.append(f"business model is missing value_stream element {vs.lower()}")
            if "ST-14" not in json.dumps(csm) or "st_14" not in csm:
                errs.append("capability_stage_matrix does not explicitly record the ST-14 position")

    # programme strategy model destination reference
    errs.extend(programme_meta_errors(root))
    return errs


def negative_reason(errs, errors, needle, accepted_message):
    """A negative fixture must fail for the stated reason, not any error at all."""
    if not errors:
        errs.append(accepted_message)
    elif not any(needle in message for message in errors):
        errs.append(f"{accepted_message} for an unrelated reason: {errors[:2]}")


def ba11_negative_fixtures():
    errs = []
    with tempfile.TemporaryDirectory(prefix="ba11-fixtures.") as td:
        td = Path(td)
        doc_dst = td / DOC_REL
        model_dst = td / MODEL_REL
        raci_dst = td / RACI_REL
        pgm_dst = td / PGM_REL
        for dst in (doc_dst, model_dst, raci_dst, pgm_dst):
            dst.parent.mkdir(parents=True, exist_ok=True)
        pgm_src = ROOT / PGM_REL
        if pgm_src.is_file():
            shutil.copyfile(pgm_src, pgm_dst)
        else:
            pgm_dst.write_text(json.dumps({"meta": {"business_layer": {"model": MODEL_REL}}}), encoding="utf-8")

        def reset():
            shutil.copyfile(ROOT / DOC_REL, doc_dst)
            shutil.copyfile(ROOT / MODEL_REL, model_dst)
            shutil.copyfile(ROOT / RACI_REL, raci_dst)
            if pgm_src.is_file():
                shutil.copyfile(pgm_src, pgm_dst)
            else:
                pgm_dst.write_text(json.dumps({"meta": {"business_layer": {"model": MODEL_REL}}}), encoding="utf-8")

        # 1. a §5 capability × stage matrix missing the C-11 row
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        lines = [l for l in doc.splitlines() if not l.startswith("| C-11 |")]
        if len(lines) == len(doc.splitlines()):
            errs.append("negative fixture could not drop the C-11 matrix row")
        else:
            doc_dst.write_text("\n".join(lines) + "\n", encoding="utf-8")
            negative_reason(errs, ba11_errors(td), "C-11", "negative fixture: ba11_errors accepted a §5 matrix without the C-11 row")

        # 2. an ST-14 realization mark in the §5 matrix
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        lines = doc.splitlines()
        in_matrix = False
        changed = False
        for i, line in enumerate(lines):
            if "Capability × value-stream stage matrix" in line:
                in_matrix = True
            elif in_matrix and line.startswith("| C-01 |"):
                cells = line.split("|")
                cells[-2] = " ● "
                lines[i] = "|".join(cells)
                changed = True
                break
        if not changed:
            errs.append("negative fixture could not seed an ST-14 matrix mark")
        else:
            doc_dst.write_text("\n".join(lines) + "\n", encoding="utf-8")
            negative_reason(errs, ba11_errors(td), "ST-14 mark", "negative fixture: ba11_errors accepted an ST-14 mark on a non-C-11 row")

        # 3. model loses the active c-11 element
        reset()
        model = json.loads(model_dst.read_text(encoding="utf-8"))
        model["elements"] = [e for e in model["elements"] if e.get("key") != "c-11"]
        model_dst.write_text(json.dumps(model), encoding="utf-8")
        negative_reason(errs, ba11_errors(td), "c-11", "negative fixture: ba11_errors accepted a business model missing c-11")

        # 4. model loses a required element (bo-21)
        reset()
        model = json.loads(model_dst.read_text(encoding="utf-8"))
        model["elements"] = [e for e in model["elements"] if e.get("key") != "bo-21"]
        model_dst.write_text(json.dumps(model), encoding="utf-8")
        negative_reason(errs, ba11_errors(td), "bo-21", "negative fixture: ba11_errors accepted a business model missing bo-21")

        # 5. model loses the new role br-39
        reset()
        model = json.loads(model_dst.read_text(encoding="utf-8"))
        model["elements"] = [e for e in model["elements"] if e.get("key") != "br-39"]
        model_dst.write_text(json.dumps(model), encoding="utf-8")
        negative_reason(errs, ba11_errors(td), "br-39", "negative fixture: ba11_errors accepted a business model missing br-39")

        # 6. §13 loses the BA1.3 / WP-14 (#3164) deferral
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        mutated = doc.replace("#3164", "#9999")
        if mutated == doc:
            errs.append("negative fixture could not alter the §13 WP-14 (#3164) deferral")
        else:
            doc_dst.write_text(mutated, encoding="utf-8")
            negative_reason(errs, ba11_errors(td), "#3164", "negative fixture: ba11_errors accepted §13 without the WP-14 #3164 deferral")

        # 7. a removed BF row
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        lines = [l for l in doc.splitlines() if not l.startswith("| **BF-14**")]
        if len(lines) == len(doc.splitlines()):
            errs.append("negative fixture could not remove BF-14 from §7")
        else:
            doc_dst.write_text("\n".join(lines) + "\n", encoding="utf-8")
            negative_reason(errs, ba11_errors(td), "BF-14", "negative fixture: ba11_errors accepted a §7 BF catalogue missing BF-14")

        # 8. capability_stage_matrix disagrees with §5
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        for row in raci["capability_stage_matrix"]["rows"]:
            if row["capability"] == "C-01":
                row["stages"] = ["ST-14"]
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        negative_reason(errs, ba11_errors(td), "ST-14", "negative fixture: ba11_errors accepted a capability_stage_matrix marking ST-14/mismatching §5")

        # 9. programme strategy model meta reference missing/wrong
        reset()
        pgm = json.loads(pgm_dst.read_text(encoding="utf-8"))
        if not isinstance(pgm.get("meta"), dict):
            pgm["meta"] = {}
        pgm["meta"]["business_layer"] = {"model": "docs/architecture/wrong_model.json"}
        pgm_dst.write_text(json.dumps(pgm), encoding="utf-8")
        negative_reason(errs, ba11_errors(td), "does not resolve to an existing file", "negative fixture: ba11_errors accepted a programme meta.business_layer.model pointing elsewhere")

        # 10. doc/model id drift: §3.2 BR-39 row renamed to BR-41
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        mutated = doc.replace("| **BR-39** T8 knowledge job seat |", "| **BR-41** T8 knowledge job seat |", 1)
        if mutated == doc:
            errs.append("negative fixture could not drift the BR-39 doc id")
        else:
            doc_dst.write_text(mutated, encoding="utf-8")
            negative_reason(errs, ba11_errors(td), "BR-39", "negative fixture: ba11_errors accepted §3.2/model id drift")

        # 11. §13 loses the live published content_hash
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        live_hash = "d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8"
        mutated = doc.replace(live_hash, "0" * 64)
        if mutated == doc:
            errs.append("negative fixture could not alter the §13 live content_hash")
        else:
            doc_dst.write_text(mutated, encoding="utf-8")
            negative_reason(
                errs, ba11_errors(td), live_hash,
                "negative fixture: ba11_errors accepted §13 without the live published content_hash")
    return errs


# ── BA1.2 ────────────────────────────────────────────────────────────────────────────────
def parse_raci(row):
    errs = []
    if not isinstance(row, dict):
        return None, ["raci entry is not an object"]
    cap = row.get("capability")
    if not isinstance(cap, str):
        errs.append(f"raci entry cap {cap!r} is not a string")
        return None, errs
    a = row.get("a")
    if isinstance(a, list):
        errs.append(f"{cap}: a must be a single BR id, got a list")
        a_norm = None
    elif not isinstance(a, str) or not re.fullmatch(r"BR-\d\d", a):
        errs.append(f"{cap}: a must be one BR id, got {a!r}")
        a_norm = None
    else:
        a_norm = a
    letters = {}
    for letter in ("r", "c", "i"):
        val = row.get(letter)
        if not isinstance(val, list):
            errs.append(f"{cap}: {letter} must be a list of BR ids")
            letters[letter] = []
            continue
        for rid in val:
            if not isinstance(rid, str) or not re.fullmatch(r"BR-\d\d", rid):
                errs.append(f"{cap}: {letter} names {rid!r}, not a BR id")
        letters[letter] = [x for x in val if isinstance(x, str)]
    if a_norm is not None:
        if not letters["r"]:
            errs.append(f"{cap}: has no R")
        if a_norm in letters["r"]:
            errs.append(f"{cap}: R equals A ({a_norm}); dual_control_same_holder")
        if a_norm in letters["c"] or a_norm in letters["i"]:
            errs.append(f"{cap}: A also appears in C/I")
    if len(set(letters["r"])) != len(letters["r"]) or len(set(letters["c"])) != len(letters["c"]) or len(set(letters["i"])) != len(letters["i"]):
        errs.append(f"{cap}: duplicate role id in R/C/I")
    return {"a": a_norm, "r": letters["r"], "c": letters["c"], "i": letters["i"]}, errs


def walk_keys(obj):
    keys = []
    if isinstance(obj, dict):
        for k, v in obj.items():
            keys.append(k)
            keys.extend(walk_keys(v))
    elif isinstance(obj, list):
        for v in obj:
            keys.extend(walk_keys(v))
    return keys


def walk_strings(obj):
    if isinstance(obj, str):
        yield obj
    elif isinstance(obj, dict):
        for v in obj.values():
            yield from walk_strings(v)
    elif isinstance(obj, list):
        for v in obj:
            yield from walk_strings(v)


def citation_errors(root, source):
    """Resolve a new-role source citation: each segment names an existing committed file whose
    text carries the cited ids (C-16, BS-22, ...) and section refs (§3.2, §2.2, §3a)."""
    errs = []
    if not isinstance(source, str) or not source.strip():
        return ["new role has no source"]
    segs = [s.strip() for s in source.split(";") if s.strip()]
    resolved_paths = 0
    for seg in segs:
        paths = re.findall(r"[A-Za-z0-9_./-]+\.(?:md|json|py)", seg)
        if not paths:
            errs.append(f"citation segment {seg[:80]!r} names no committed file path")
            continue
        for rp in paths:
            pure = Path(root) / rp
            if not pure.is_file():
                errs.append(f"citation path {rp!r} does not exist")
                continue
            resolved_paths += 1
            try:
                text = pure.read_text(encoding="utf-8")
            except OSError as exc:
                errs.append(f"citation path {rp!r} is unreadable: {exc}")
                continue
            for ident in sorted(set(re.findall(r"\b(?:BA|BR|BF|BP|BS|BO|C|VS|ST)-\d\d\b", seg))):
                if ident not in text:
                    errs.append(f"citation id {ident} does not appear in {rp}")
            for sec in sorted(set(re.findall(r"§\s*([0-9]+(?:\.[0-9]+)?[a-z]?)", seg))):
                # Token-boundary section match: "§3.2" must not be satisfied by "§13.2" or "3.20";
                # a markdown heading ("## 2.2 ...") in the cited file is also a section reference.
                pat = r"(?:§\s*|^#{1,6}\s+)" + re.escape(sec) + r"(?![0-9]|\.[0-9]|[A-Za-z])"
                if not re.search(pat, text, re.MULTILINE):
                    errs.append(f"citation section §{sec} does not appear in {rp}")
    if resolved_paths == 0:
        errs.append("new role source resolves to no existing committed file path")
    return errs


def ba12_errors(root):
    errs = []
    doc = read(root, DOC_REL)
    raci_text = read(root, RACI_REL)
    if not doc:
        return ["BUSINESS-ARCHITECTURE.md missing"]
    if not raci_text:
        return ["business_layer_raci.json missing"]
    try:
        raci = json.loads(raci_text)
    except json.JSONDecodeError as exc:
        return [f"business_layer_raci.json is not valid JSON: {exc}"]
    if not isinstance(raci, dict):
        return ["business_layer_raci.json top level is not an object"]

    roles = parse_roles(doc)
    role_ids = set(roles)
    if raci.get("schema") != "business-layer-raci/v1":
        errs.append(f"schema is {raci.get('schema')!r}, expected 'business-layer-raci/v1'")

    # new roles: id after BR-38, source resolvable, resolves to §3.2 with the same name
    new_roles = raci.get("new_roles")
    if not isinstance(new_roles, list) or not new_roles:
        errs.append("new_roles must be a non-empty list")
        new_roles = []
    seen_new = set()
    for role in new_roles:
        if not isinstance(role, dict):
            errs.append("new role entry is not an object")
            continue
        rid = role.get("id")
        if not isinstance(rid, str) or not re.fullmatch(r"BR-\d\d", rid):
            errs.append(f"new role id {rid!r} is not a BR id")
            continue
        num = int(rid.split("-")[1])
        if num <= 38:
            errs.append(f"new role {rid} must extend BR ids after BR-38")
        if rid in seen_new:
            errs.append(f"duplicate new role {rid}")
        seen_new.add(rid)
        if not isinstance(role.get("name"), str) or not role["name"].strip():
            errs.append(f"new role {rid} has no name")
        if not isinstance(role.get("source"), str) or not role["source"].strip():
            errs.append(f"new role {rid} has no source")
        else:
            for problem in citation_errors(root, role["source"]):
                errs.append(f"new role {rid} source: {problem}")
        if rid not in roles:
            errs.append(f"new role {rid} does not resolve to §3.2")
        elif isinstance(role.get("name"), str) and role["name"].strip() != roles[rid]["name"]:
            errs.append(f"new role {rid} name {role['name']!r} != §3.2 {roles[rid]['name']!r}")
    if len(new_roles) < 2:
        errs.append(f"new_roles count {len(new_roles)}, expected the source-grounded new roles (BR-39, BR-40)")

    # RACI rows
    raci_rows = raci.get("raci")
    if not isinstance(raci_rows, list):
        errs.append("raci must be a list")
        raci_rows = []
    parsed = {}
    for row in raci_rows:
        parsed_row, row_errs = parse_raci(row)
        errs.extend(row_errs)
        if parsed_row is None:
            continue
        cap = row.get("capability")
        if cap in parsed:
            errs.append(f"duplicate RACI row for {cap}")
        parsed[cap] = parsed_row
    if len(raci_rows) != 24:
        errs.append(f"raci rows {len(raci_rows)}, expected 24")
    if set(parsed) != ACTIVE_CAP_SET:
        errs.append(f"raci capabilities {sorted(parsed)} != 24 active capabilities")
    for cap in INACTIVE_CAPS:
        if cap in parsed or any(isinstance(r, dict) and r.get("capability") == cap for r in raci_rows):
            errs.append(f"deferred {cap} must be absent from the RACI")
    for cap in ("C-18", "C-19", "C-20", "C-21", "C-22", "C-23", "C-24"):
        p = parsed.get(cap)
        if not p or not p.get("a"):
            errs.append(f"{cap} has no A seat")
    for cap, p in parsed.items():
        if p.get("a") is None:
            continue
        if p["a"] not in role_ids:
            errs.append(f"{cap}: A {p['a']} does not resolve to §3.2")
        for letter in ("r", "c", "i"):
            for rid in p[letter]:
                if rid not in role_ids:
                    errs.append(f"{cap}: {letter} {rid} does not resolve to §3.2")

    # no user/person fields, no emails / local paths; seat values are BR ids
    keys = walk_keys(raci)
    for k in keys:
        if re.search(r"user|person|holder|email|name_of", str(k), re.I) and k not in ("name",):
            errs.append(f"raci JSON carries a user/person-like key {k!r}")
    for text in walk_strings(raci):
        if "@" in text:
            errs.append(f"raci JSON string looks like a user/email ref: {text[:80]!r}")
        if "/Users/" in text or "~/Downloads" in text:
            errs.append(f"raci JSON carries a local person path: {text[:80]!r}")

    # live-pending, not claimed
    live = raci.get("live")
    if not isinstance(live, dict) or live.get("raci_assignment_rows") != "live-pending":
        errs.append("live.raci_assignment_rows must be 'live-pending'")
    flat = " ".join(raci_text.split()).lower()
    if "live-pending" not in flat:
        errs.append("RACI JSON does not state live-pending")
    if "raci_assignment" not in flat:
        errs.append("RACI JSON does not name raci_assignment")
    if "no live raci_assignment row is written or claimed" not in flat:
        errs.append("RACI JSON does not state that no live raci_assignment row is written or claimed")

    # §3.3 doc table agrees with JSON
    sec33, doc_rows, bad_cols = parse_raci_table(doc)
    errs.extend(bad_cols)
    if set(doc_rows) != ACTIVE_CAP_SET:
        errs.append(f"§3.3 RACI rows {sorted(doc_rows)} != 24 active capabilities")
    if "C-11" not in doc_rows:
        errs.append("§3.3 table omits C-11 (active since 2026-12-27)")
    for phrase in ("GAP (not stated)", "as-authored baseline"):
        if phrase in sec33 or phrase in doc:
            errs.append(f"BUSINESS-ARCHITECTURE.md still carries the old RACI phrase {phrase!r}")
    for phrase in ("live-pending", "raci_assignment", "NOT written"):
        if phrase not in sec33:
            errs.append(f"§3.3 does not state {phrase!r} (live rows live-pending, not claimed)")
    if "2026-12-19" not in sec33 or "P-BA-04" not in sec33:
        errs.append("§3.3 does not record the 2026-12-19 owner decision P-BA-04")
    for cap, p in parsed.items():
        cells = doc_rows.get(cap)
        if not cells:
            continue
        a_ids = BR_RE.findall(cells[2])
        r_ids = BR_RE.findall(cells[3])
        c_ids, i_ids = parse_ci(cells[4])
        if len(a_ids) != 1:
            errs.append(f"§3.3 {cap} A cell names {a_ids}, expected exactly one A")
        elif p.get("a") and a_ids[0] != p["a"]:
            errs.append(f"§3.3 {cap} A {a_ids[0]} != JSON A {p['a']}")
        if set(r_ids) != set(p.get("r", [])):
            errs.append(f"§3.3 {cap} R {sorted(r_ids)} != JSON R {sorted(p.get('r', []))}")
        if set(c_ids) != set(p.get("c", [])):
            errs.append(f"§3.3 {cap} C {sorted(c_ids)} != JSON C {sorted(p.get('c', []))}")
        if set(i_ids) != set(p.get("i", [])):
            errs.append(f"§3.3 {cap} I {sorted(i_ids)} != JSON I {sorted(p.get('i', []))}")
        for rid in a_ids + r_ids + c_ids + i_ids:
            if rid not in role_ids:
                errs.append(f"§3.3 {cap} role {rid} does not resolve to §3.2")
        if "@" in " ".join(cells):
            errs.append(f"§3.3 {cap} carries an @ user reference")
    return errs


def ba12_negative_fixtures():
    errs = []
    with tempfile.TemporaryDirectory(prefix="ba12-fixtures.") as td:
        td = Path(td)
        doc_dst = td / DOC_REL
        raci_dst = td / RACI_REL
        doc_dst.parent.mkdir(parents=True, exist_ok=True)
        raci_dst.parent.mkdir(parents=True, exist_ok=True)

        def reset():
            shutil.copyfile(ROOT / DOC_REL, doc_dst)
            shutil.copyfile(ROOT / RACI_REL, raci_dst)

        # 1. two A seats on one row (list)
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["raci"][0]["a"] = ["BR-01", "BR-02"]
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        negative_reason(errs, ba12_errors(td), "C-01: a must be", "negative fixture: ba12_errors accepted two A seats on C-01")

        # 2. R equals A
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        for row in raci["raci"]:
            if row["capability"] == "C-02":
                row["r"] = [row["a"]]
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        negative_reason(errs, ba12_errors(td), "C-02: R equals A", "negative fixture: ba12_errors accepted R == A on C-02")

        # 3. C-11 RACI row missing
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["raci"] = [r for r in raci["raci"] if r.get("capability") != "C-11"]
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        negative_reason(errs, ba12_errors(td), "!= 24 active capabilities", "negative fixture: ba12_errors accepted a RACI missing C-11")

        # 4. unresolved role id
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        for row in raci["raci"]:
            if row["capability"] == "C-01":
                row["r"] = ["BR-99"]
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        negative_reason(errs, ba12_errors(td), "BR-99", "negative fixture: ba12_errors accepted an unresolved role BR-99")

        # 5. new role without a source
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["new_roles"][0]["source"] = ""
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        negative_reason(errs, ba12_errors(td), "has no source", "negative fixture: ba12_errors accepted a new role with no source")

        # 6. new role source cites a missing file / missing id
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["new_roles"][0]["source"] = "docs/does-not-exist.md §3.2 C-16"
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        negative_reason(errs, ba12_errors(td), "does not exist", "negative fixture: ba12_errors accepted a new role source citing a missing file")

        # 7. doc §3.3 disagrees with JSON (A seat changed)
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        mutated = doc.replace("| C-01 | SRO, BCM, programme manager | BR-01 SRO |",
                              "| C-01 | SRO, BCM, programme manager | BR-02 BCM |", 1)
        if mutated == doc:
            errs.append("negative fixture could not alter the §3.3 C-01 A cell")
        else:
            doc_dst.write_text(mutated, encoding="utf-8")
            negative_reason(errs, ba12_errors(td), "!= JSON A", "negative fixture: ba12_errors accepted a §3.3 A cell disagreeing with JSON")

        # 8. doc §3.3 restores a GAP cell
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        mutated = doc.replace("| C-01 | SRO, BCM, programme manager | BR-01 SRO | BR-03 programme manager | C: BR-02 BCM; I: BR-31 Sponsoring Group seat, BR-32 Programme Board seat |",
                              "| C-01 | SRO, BCM, programme manager | BR-01 SRO | GAP (not stated) | GAP (not stated) |", 1)
        if mutated == doc:
            errs.append("negative fixture could not restore a §3.3 GAP cell")
        else:
            doc_dst.write_text(mutated, encoding="utf-8")
            negative_reason(errs, ba12_errors(td), "GAP (not stated)", "negative fixture: ba12_errors accepted a §3.3 GAP cell")

        # 9. JSON drops the live-pending statement
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["status"] = "prepared locally; rows written"
        raci["live"] = {"raci_assignment_rows": "written", "claim": "written to the database"}
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        negative_reason(errs, ba12_errors(td), "live-pending", "negative fixture: ba12_errors accepted a JSON claiming live rows written")

        # 10. JSON names a user key
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["raci"][0]["user"] = "fixture"
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        negative_reason(errs, ba12_errors(td), "user/person-like key", "negative fixture: ba12_errors accepted a user key in the RACI JSON")

        # 11. missing C-18 A seat
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["raci"] = [r for r in raci["raci"] if r.get("capability") != "C-18"]
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        negative_reason(errs, ba12_errors(td), "C-18", "negative fixture: ba12_errors accepted a RACI missing C-18")
    return errs


def ba13_project_errors(root):
    errs = []
    base = Path(root) / "docs/architecture/conveyor-strategy"
    try:
        manifest = json.loads((base / "manifest.json").read_text(encoding="utf-8"))
        model = json.loads((base / "models/business_hld.archimate.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        return [f"BA1.3 records unreadable: {exc}"]
    views = {v.get("key"): v for v in model.get("views") or []}
    arts = manifest.get("artefacts") or []
    if len(arts) != 5:
        errs.append(f"manifest declares {len(arts)} artefact bindings, expected 5")
    bound = set()
    for rel in arts:
        path = base / rel
        if not path.is_file():
            errs.append(f"manifest names missing binding {rel}")
            continue
        try:
            binding = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            errs.append(f"{rel} is not JSON: {exc}")
            continue
        view_key = binding.get("view")
        view = views.get(view_key)
        if view is None:
            errs.append(f"{rel}: view {view_key!r} is not in business_hld.archimate.json")
            continue
        bound.add(view_key)
        if binding.get("artifact_type_key") != view.get("artifact_type_key"):
            errs.append(f"{rel}: artifact_type_key {binding.get('artifact_type_key')!r} differs from the view's {view.get('artifact_type_key')!r}")
        if binding.get("entries_from_view") is not True:
            errs.append(f"{rel}: entries_from_view must be true")
        if not str(binding.get("authoring_key") or "").strip():
            errs.append(f"{rel}: authoring_key is required")
    if bound != set(views):
        errs.append(f"bound views {sorted(bound)} != the model's {sorted(views)}")
    return errs


def ba13_errors(root):
    errs = ba13_project_errors(root)
    mig = Path(root) / "migrations/0282_phase_b_business_artifact_types.sql"
    if not mig.is_file():
        errs.append("migration 0282_phase_b_business_artifact_types.sql is missing")
    else:
        text = mig.read_text(encoding="utf-8")
        for key in ("business_footprint", "functional_decomposition", "value_stream_stages"):
            if f"'{key}'" not in text:
                errs.append(f"migration 0282 does not create artifact_type {key}")
        for needle in ("NO FORCE ROW LEVEL SECURITY", "FORCE ROW LEVEL SECURITY",
                       "ON CONFLICT (tenant_id, key, phase_code, plateau) DO NOTHING"):
            if needle not in text:
                errs.append(f"migration 0282 lacks {needle!r}")
    arch = read(root, "crates/store/src/architecture.rs")
    if not re.search(r"let rows: \[[^\]]*; 64\] = \[", arch):
        errs.append("seed_standard_tx row count is not 64")
    start = arch.find("pub async fn seed_standard_tx")
    block = arch[start:start + 16000] if start >= 0 else ""
    for key in ("business_footprint", "functional_decomposition", "value_stream_stages"):
        if f'"{key}"' not in block:
            errs.append(f"seed_standard_tx does not seed {key}")
    mig_src = read(root, "crates/store/src/migrate.rs")
    if '(282, "phase b business artifact types".to_owned())' not in mig_src:
        errs.append("migrate.rs ledger lacks (282, phase b business artifact types)")
    try:
        record = json.loads(read(root, "docs/evidence/record/evidence/T9-acceptance-record-2026-11-25.json"))
    except json.JSONDecodeError as exc:
        errs.append(f"T9 acceptance record is not JSON: {exc}")
        record = {}
    rows = record.get("rows") or []
    if len(rows) != 64:
        errs.append(f"T9 acceptance record has {len(rows)} rows, expected 64")
    by_key = {(r.get("key"), r.get("phase_code")): r for r in rows if isinstance(r, dict)}
    for key in ("business_footprint", "functional_decomposition", "value_stream_stages"):
        row = by_key.get((key, "b"))
        if not row or row.get("artifact_kind") != "diagram" or row.get("plateau") != "hld" or row.get("mandatory") is not False:
            errs.append(f"T9 acceptance record lacks the b/hld diagram non-mandatory row for {key}")
    for key, kind in (
        ("technology_portfolio", "catalog"),
        ("application_technology_matrix", "matrix"),
        ("system_technology_matrix", "matrix"),
        ("platform_decomposition", "diagram"),
        ("processing", "diagram"),
        ("environments_locations", "diagram"),
    ):
        row = by_key.get((key, "d"))
        if not row or row.get("artifact_kind") != kind or row.get("plateau") != "hld" or row.get("mandatory") is not False:
            errs.append(f"T9 acceptance record lacks the d/hld {kind} non-mandatory row for {key}")
    doc = read(root, DOC_REL)
    if "landed locally in WP-14 (#3164)" not in doc:
        errs.append("BUSINESS-ARCHITECTURE.md does not record BA1.3 landing locally in WP-14 (#3164)")
    if Path(root).resolve() == Path.cwd().resolve():
        import subprocess
        run = subprocess.run(
            ["python3", "-I", "scripts/model-artefacts.py", "--check", "--project", "CONVEYOR-STRATEGY"],
            capture_output=True, text=True)
        if run.returncode != 0:
            errs.append(f"model-artefacts.py --check --project CONVEYOR-STRATEGY failed: {run.stderr.strip()[:300]}")
    return errs


def ba13_negative_fixtures():
    errs = []
    with tempfile.TemporaryDirectory() as raw:
        td = Path(raw)
        shutil.copytree(Path.cwd() / "docs/architecture/conveyor-strategy", td / "docs/architecture/conveyor-strategy")
        manifest_path = td / "docs/architecture/conveyor-strategy/manifest.json"
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        manifest["artefacts"] = manifest["artefacts"][:-1]
        manifest_path.write_text(json.dumps(manifest), encoding="utf-8")
        if not ba13_project_errors(td):
            errs.append("negative fixture: ba13_project_errors accepted 4 bindings")
    with tempfile.TemporaryDirectory() as raw:
        td = Path(raw)
        shutil.copytree(Path.cwd() / "docs/architecture/conveyor-strategy", td / "docs/architecture/conveyor-strategy")
        binding_path = td / "docs/architecture/conveyor-strategy/artefacts/functional_decomposition.json"
        binding = json.loads(binding_path.read_text(encoding="utf-8"))
        binding["artifact_type_key"] = "business_footprint"
        binding_path.write_text(json.dumps(binding), encoding="utf-8")
        if not ba13_project_errors(td):
            errs.append("negative fixture: ba13_project_errors accepted a binding type differing from its view")
    return errs


# ── dispatch ──────────────────────────────────────────────────────────────────────────────
if tag == "BA1.1":
    for problem in ba11_errors(ROOT):
        error(problem)
    for problem in ba11_negative_fixtures():
        error(problem)
elif tag == "BA1.2":
    for problem in ba12_errors(ROOT):
        error(problem)
    for problem in ba12_negative_fixtures():
        error(problem)
elif tag == "BA1.3":
    for problem in ba13_errors(ROOT):
        error(problem)
    for problem in ba13_negative_fixtures():
        error(problem)
else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)

if tag == "BA1.1":
    print(
        "ok: BA1.1 BUSINESS-ARCHITECTURE.md catalogues and §5 matrix match the Phase B model by "
        "id/key/kind both directions (BA 11, BR >= 43 incl. br-39…br-43, BF 14, BP 19, BS 24 "
        "active, BO 21); model >= 173/336/5 with Business layer kinds, c-11/c-23/c-24 active, "
        "ST-14 composition/flow-only; capability_stage_matrix in "
        "business_layer_raci.json matches §5 and the model stages; programme strategy model "
        "meta.business_layer.model points to this Business-layer model; §13 records BA1.1/BA1.2 "
        "landed locally in WP-8, BA1.3 landed locally in WP-14 (#3164), the live read-back 2026-12-29 "
        "with the published model revision seq 4 (01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b, "
        "content_hash d3e0d6e8…28c8, Board decision 01a2c1d3-5330-7088-b654-dd660e51e942, "
        "validation 01a2c1d3-44d5-780f-b3c9-a054e94890e1) and the RACI baseline live-pending; "
        "negative fixtures refused"
    )
elif tag == "BA1.2":
    print(
        "ok: BA1.2 business_layer_raci.json (business-layer-raci/v1) has new roles BR-39…BR-43 "
        "with resolvable sources, 24 active capability rows with exactly one A and >=1 R "
        "(R != A), all BR ids resolve to §3.2, C-18..C-24 have A seats, §3.3 rows "
        "agree with the JSON, seats not users, and live raci_assignment rows are live-pending; "
        "negative fixtures refused"
    )
else:
    print(
        "ok: BA1.3 migration 0282 creates business_footprint, functional_decomposition and "
        "value_stream_stages (64-row standard; T9 acceptance record carries all 64 rows incl. the six Phase D types of migration 0285), the manifest "
        "binds 5 views (4 new bindings), model-artefacts --check --project CONVEYOR-STRATEGY "
        "passes, BUSINESS-ARCHITECTURE records the landing locally; negative fixtures refused"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  "") for s in BA1.1 BA1.2 BA1.3; do run_check "$s"; done ;;
  BA1.1 | BA1.2 | BA1.3) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/business_layer_extension.sh [BA1.1|BA1.2|BA1.3]" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "business_layer_extension: FAIL" >&2
  exit 1
fi
