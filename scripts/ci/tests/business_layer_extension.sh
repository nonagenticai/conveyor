#!/usr/bin/env bash
# conveyor#3111 — WP-8: BA1.1–BA1.2 Phase B Business layer extension + new roles/RACI.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/business_layer_extension.sh BA1.1
#   bash scripts/ci/tests/business_layer_extension.sh BA1.2
# Reads committed docs and the offline Phase B model only: no network, no clock, no database,
# no cargo compile. BA1.3 (the C-U6/model-binding/DB half: 3 artifact_type rows + 4 view bindings)
# is deferred to WP-14 (#3164) and is NOT tested here; no migration/artifact_type/view binding
# is asserted. The WP-8a programme model file is not required to exist and is not depended on.
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=BA1.1 BUSINESS-ARCHITECTURE.md §3–§9 catalogues (BA 11, BR >= 38 with new roles, BF 14,
#                 BP 19, BS 21 active with BS-11 deferred/absent, BO 21) and the §5 capability ×
#                 stage matrix (21 active rows, no C-11 row, no ST-14 mark) are present and match
#                 the Phase B model (162 elements / 314 relationships / 5 views, business kinds,
#                 C-11/BS-11 absent, ST-14 composition/flow only); §13 records BA1.1/BA1.2 landed
#                 locally in WP-8 and BA1.3 deferred to WP-14 (#3164) truthfully, prepared-only.
# @verify=BA1.2 the RACI JSON exists (business-layer-raci/v1), has new programme roles with a
#                 source, covers all 21 active capabilities with exactly one A and >=1 R (R != A),
#                 resolves all BR ids to §3.2, assigns A for C-18..C-22, excludes C-11, agrees with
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
ACTIVE_CAPS = [f"C-{n:02d}" for n in list(range(1, 11)) + list(range(12, 23))]
INACTIVE_CAPS = ["C-11"]
BR_RE = re.compile(r"\bBR-\d\d\b")
ACTIVE_CAP_SET = set(ACTIVE_CAPS)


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
def ba11_errors(root):
    errs = []
    doc = read(root, DOC_REL)
    if not doc:
        return ["BUSINESS-ARCHITECTURE.md missing"]
    model_path = Path(root) / MODEL_REL
    try:
        model_raw = model_path.read_text(encoding="utf-8")
        model = json.loads(model_raw)
    except (OSError, json.JSONDecodeError) as exc:
        return [f"Phase B business model unreadable: {exc}"]

    # §3–§9 catalogues
    sec31 = section(doc, "### 3.1 Business actors", "### 3.2 ")
    ba_ids = sorted({m.group(1) for c in (cells_of(l)[0] for l in sec31.splitlines() if l.strip().startswith("|"))
                     if c for m in [re.match(r"^\*\*(BA-\d\d)\*\*", c)] if m})
    if ba_ids != [f"BA-{n:02d}" for n in range(1, 12)]:
        errs.append(f"§3.1 business actors are {ba_ids}, expected BA-01..BA-11 (11)")

    roles = parse_roles(doc)
    br_ids = sorted(roles)
    if len(roles) < 38:
        errs.append(f"§3.2 business roles count {len(roles)} < 38")
    for new_id in ("BR-39", "BR-40"):
        if new_id not in roles:
            errs.append(f"§3.2 is missing new programme role {new_id}")
    for n in range(1, 41):
        rid = f"BR-{n:02d}"
        if rid not in roles:
            errs.append(f"§3.2 is missing {rid}")
    if len(roles) != 40:
        errs.append(f"§3.2 business roles count {len(roles)}, expected 40 (BR-01..BR-40)")

    sec4 = section(doc, "## 4. Capability catalogue", "## 5. Value streams")
    cap_rows = {}
    for line in sec4.splitlines():
        if line.strip().startswith("|"):
            cells = cells_of(line)
            if cells and re.match(r"^C-\d\d$", cells[0]):
                cap_rows[cells[0]] = cells
    expected_c = set(f"C-{n:02d}" for n in range(1, 23))
    if set(cap_rows) != expected_c:
        errs.append(f"§4 capability catalogue ids {sorted(cap_rows)} != C-01..C-22")
    if "C-11" in cap_rows and "DEFERRED" not in " ".join(cap_rows["C-11"]):
        errs.append("§4 C-11 row does not carry DEFERRED")
    active_c_rows = {k for k, v in cap_rows.items() if k != "C-11"}
    if len(active_c_rows) != 21:
        errs.append(f"§4 active capability rows {len(active_c_rows)}, expected 21")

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
    if not table_lines:
        errs.append("§5 capability × stage matrix table is missing")
        matrix_rows = {}
    else:
        header = cells_of(table_lines[0])
        want_header = ["Capability"] + [f"ST-{n:02d}" for n in range(1, 15)]
        if header != want_header:
            errs.append(f"§5 matrix header is {header}, expected {want_header}")
        matrix_rows = {}
        for line in table_lines[1:]:
            cells = cells_of(line)
            if not cells or not re.match(r"^C-\d\d$", cells[0]):
                continue
            if len(cells) != len(want_header):
                errs.append(f"§5 matrix row {cells[0]} has {len(cells)} cells, expected {len(want_header)}")
                continue
            matrix_rows[cells[0]] = cells
        if set(matrix_rows) != ACTIVE_CAP_SET:
            errs.append(f"§5 matrix rows {sorted(matrix_rows)} != 21 active capabilities")
        if "C-11" in matrix_rows:
            errs.append("§5 matrix carries a C-11 row (DEFERRED must be absent)")
        for cid, cells in matrix_rows.items():
            if cells[-1].strip():
                errs.append(f"§5 matrix {cid} has an ST-14 realization mark ({cells[-1]!r})")

    # §6 business services: 22 rows incl. deferred BS-11; 21 active
    sec6 = section(doc, "## 6. Business services", "## 7. Business functions")
    bs_rows = {}
    for line in sec6.splitlines():
        if line.strip().startswith("|"):
            cells = cells_of(line)
            if cells and re.match(r"^\*\*BS-\d\d\*\*", cells[0]):
                bid = re.search(r"BS-\d\d", cells[0]).group(0)
                cid = re.search(r"C-\d\d", cells[1]).group(0) if len(cells) > 1 and re.search(r"C-\d\d", cells[1]) else ""
                bs_rows[bid] = (cells, cid, line)
    if set(bs_rows) != {f"BS-{n:02d}" for n in range(1, 23)}:
        errs.append(f"§6 business service ids {sorted(bs_rows)} != BS-01..BS-22")
    if "BS-11" not in bs_rows or "DEFERRED" not in bs_rows["BS-11"][2]:
        errs.append("§6 BS-11 is not marked DEFERRED")
    active_bs = [b for b in bs_rows if b != "BS-11"]
    if len(active_bs) != 21:
        errs.append(f"§6 active business services {len(active_bs)}, expected 21")
    for bid in active_bs:
        if bs_rows[bid][1] not in ACTIVE_CAP_SET:
            errs.append(f"§6 {bid} maps to {bs_rows[bid][1]!r}, not an active capability")

    # §7 BF 14, §8 BP 19, §9 BO 21
    for start, end, prefix, count in (
        ("## 7. Business functions", "## 8. Business processes", "BF", 14),
        ("## 8. Business processes", "## 9. Business objects", "BP", 19),
        ("## 9. Business objects", "## 10. Business interactions", "BO", 21),
    ):
        sec = section(doc, start, end)
        ids = sorted({m.group(1) for l in sec.splitlines() if l.strip().startswith("|")
                      for m in [re.match(rf"^\*\*({prefix}-\d\d)\*\*", cells_of(l)[0] if cells_of(l) else "")] if m})
        want = [f"{prefix}-{n:02d}" for n in range(1, count + 1)]
        if ids != want:
            errs.append(f"{start[:7]} {prefix} catalogue ids {ids} != {want[0]}..{want[-1]} ({count})")

    # §13 positions: BA1.1/BA1.2 landed locally in WP-8; BA1.3 deferred to WP-14 #3164
    sec13 = section(doc, "## 13. Phase B positions", "## 14.")
    pos_rows = {}
    for line in sec13.splitlines():
        if line.strip().startswith("|"):
            cells = cells_of(line)
            if cells and cells[0].startswith("**P-BA-"):
                m = re.search(r"P-BA-\d\d", cells[0])
                if m:
                    pos_rows[m.group(0)] = (cells, line)
    if len(pos_rows) != 8:
        errs.append(f"§13 position rows {sorted(pos_rows)}, expected P-BA-01..P-BA-08")
    for pid in ("P-BA-01", "P-BA-02", "P-BA-03", "P-BA-04", "P-BA-08"):
        if pid not in pos_rows:
            errs.append(f"§13 is missing {pid}")
            continue
        cells, line = pos_rows[pid]
        if len(cells) != 6:
            errs.append(f"§13 {pid} has {len(cells)} columns, expected 6 (with landing status)")
        for needle in ("BA1.1", "BA1.2", "WP-8", "C-U9", "BA1.3", "WP-14", "#3164"):
            if needle not in line:
                errs.append(f"§13 {pid} does not record {needle!r}")
    if "P-BA-01" in pos_rows:
        line = pos_rows["P-BA-01"][1]
        for needle in ("256 KiB", "programme_strategy.archimate.json", "WP-8a", "162 elements", "314", "5 views"):
            if needle not in line:
                errs.append(f"§13 P-BA-01 does not record the split/counts ({needle!r})")
    if "P-BA-02" in pos_rows:
        line = pos_rows["P-BA-02"][1]
        for needle in ("BS-01", "BS-22", "BS-11", "21 active"):
            if needle not in line:
                errs.append(f"§13 P-BA-02 landing status missing {needle!r}")
    if "P-BA-03" in pos_rows:
        line = pos_rows["P-BA-03"][1]
        for needle in ("BA 11", "BR-01", "BR-40", "BR-39", "BF 14", "BP 19", "BO 21"):
            if needle not in line:
                errs.append(f"§13 P-BA-03 landing status missing {needle!r}")
    if "P-BA-04" in pos_rows:
        line = pos_rows["P-BA-04"][1]
        for needle in ("21 active capabilities", "BR-39", "BR-40", "business_layer_raci.json",
                       "business-layer-raci/v1", "live-pending", "R ≠ A"):
            if needle not in line:
                errs.append(f"§13 P-BA-04 landing status missing {needle!r}")
    if "P-BA-08" in pos_rows:
        line = pos_rows["P-BA-08"][1]
        for needle in ("business_footprint", "functional_decomposition", "value_stream_stages",
                       "4 remaining view bindings", "no migration"):
            if needle not in line:
                errs.append(f"§13 P-BA-08 landing status missing {needle!r}")
    if "WP-8 landing" not in sec13:
        errs.append("§13 has no WP-8 landing paragraph")
    for needle in ("prepared-only", "live-pending", "BA1.1–BA1.2", "BA1.3", "WP-14", "#3164"):
        if needle not in sec13:
            errs.append(f"§13 landing text does not state {needle!r}")
    if "as-authored baseline" in doc or "GAP (not stated)" in doc:
        errs.append("BUSINESS-ARCHITECTURE.md still carries the old RACI baseline/GAP wording")

    # Phase B business model JSON (pinned measured counts)
    elements = model.get("elements") or []
    relationships = model.get("relationships") or []
    views = model.get("views") or []
    if len(elements) != 162 or len(relationships) != 314 or len(views) != 5:
        errs.append(
            f"Phase B business model counts are {len(elements)}/{len(relationships)}/{len(views)}, "
            "expected 162/314/5"
        )
    if len(model_raw.encode("utf-8")) > 256 * 1024:
        errs.append("Phase B business model exceeds the 256 KiB revision.content cap")
    by_key = {e.get("key"): e for e in elements}
    kind_counts = {}
    for e in elements:
        k = e.get("kind")
        kind_counts[k] = kind_counts.get(k, 0) + 1
    expected_kind_counts = {
        "business_actor": 11, "business_role": 38, "business_function": 14,
        "business_process": 19, "business_service": 21, "business_object": 21,
        "capability": 21, "value_stream": 17,
    }
    for kind, count in expected_kind_counts.items():
        if kind_counts.get(kind, 0) != count:
            errs.append(f"business model kind {kind} has {kind_counts.get(kind, 0)}, expected {count}")
    for kind in ("business_actor", "business_role", "business_process", "business_function",
                 "business_service", "business_object"):
        if kind_counts.get(kind, 0) < 1:
            errs.append(f"business model lacks the Business layer kind {kind}")
    if "c-11" in by_key:
        errs.append("business model carries deferred c-11 (must be absent)")
    if "bs-11" in by_key:
        errs.append("business model carries deferred bs-11 (must be absent)")
    cap_keys = sorted(k for k in by_key if isinstance(k, str) and k.startswith("c-"))
    want_cap_keys = sorted(c.lower() for c in ACTIVE_CAPS)
    if cap_keys != want_cap_keys:
        errs.append(f"business model capability elements {cap_keys} != 21 active capabilities")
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
                errs.append(f"st-14 is realized by {r.get('source')} (deferred stage must not be realized)")
        if r.get("kind") == "realization" and r.get("target") == "st-14":
            errs.append(f"st-14 realized by active process {r.get('source')}")
    return errs


def ba11_negative_fixtures():
    errs = []
    with tempfile.TemporaryDirectory(prefix="ba11-fixtures.") as td:
        td = Path(td)
        doc_src = ROOT / DOC_REL
        model_src = ROOT / MODEL_REL
        doc_dst = td / DOC_REL
        model_dst = td / MODEL_REL
        doc_dst.parent.mkdir(parents=True, exist_ok=True)
        model_dst.parent.mkdir(parents=True, exist_ok=True)

        def reset():
            shutil.copyfile(doc_src, doc_dst)
            shutil.copyfile(model_src, model_dst)

        # 1. a C-11 row in the §5 capability × stage matrix
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        mutated = doc.replace(
            "| C-01 | ● | | ● |", "| C-11 | ● | | ● |", 1
        )
        if mutated == doc:
            errs.append("negative fixture could not seed a C-11 matrix row")
        else:
            doc_dst.write_text(mutated, encoding="utf-8")
            if not ba11_errors(td):
                errs.append("negative fixture: ba11_errors accepted a §5 matrix C-11 row")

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
                # cells[0]='' ; cells[-1]='' ; last stage cell is cells[-2]
                cells[-2] = " ● "
                lines[i] = "|".join(cells)
                changed = True
                break
        if not changed:
            errs.append("negative fixture could not seed an ST-14 matrix mark")
        else:
            doc_dst.write_text("\n".join(lines) + "\n", encoding="utf-8")
            if not ba11_errors(td):
                errs.append("negative fixture: ba11_errors accepted an ST-14 realization mark")

        # 3. model carries deferred c-11 (also changes counts)
        reset()
        model = json.loads(model_dst.read_text(encoding="utf-8"))
        model["elements"].append({
            "key": "c-11", "kind": "capability", "name": "C-11 Sales",
            "meta": {"key": "c-11", "id": "C-11", "source": "fixture"},
        })
        model_dst.write_text(json.dumps(model), encoding="utf-8")
        if not ba11_errors(td):
            errs.append("negative fixture: ba11_errors accepted c-11 in the business model")

        # 4. model loses an element / count drifts
        reset()
        model = json.loads(model_dst.read_text(encoding="utf-8"))
        model["elements"] = [e for e in model["elements"] if e.get("key") != "bo-21"]
        model_dst.write_text(json.dumps(model), encoding="utf-8")
        if not ba11_errors(td):
            errs.append("negative fixture: ba11_errors accepted a business model missing bo-21")

        # 5. §13 loses the BA1.3 / WP-14 (#3164) deferral
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        mutated = doc.replace("#3164", "#9999")
        if mutated == doc:
            errs.append("negative fixture could not alter the §13 WP-14 (#3164) deferral")
        else:
            doc_dst.write_text(mutated, encoding="utf-8")
            if not ba11_errors(td):
                errs.append("negative fixture: ba11_errors accepted §13 without the WP-14 #3164 deferral")

        # 6. a removed BF row
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        lines = [l for l in doc.splitlines() if not l.startswith("| **BF-14**")]
        if len(lines) == len(doc.splitlines()):
            errs.append("negative fixture could not remove BF-14 from §7")
        else:
            doc_dst.write_text("\n".join(lines) + "\n", encoding="utf-8")
            if not ba11_errors(td):
                errs.append("negative fixture: ba11_errors accepted a §7 BF catalogue missing BF-14")
    return errs


# ── BA1.2 ────────────────────────────────────────────────────────────────────────────────
def parse_raci(row):
    """Parse one RACI entry; returns (value, errors)."""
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

    # new roles: id after BR-38, source present, resolves to §3.2 with the same name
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
    if len(raci_rows) != 21:
        errs.append(f"raci rows {len(raci_rows)}, expected 21")
    if set(parsed) != ACTIVE_CAP_SET:
        errs.append(f"raci capabilities {sorted(parsed)} != 21 active capabilities")
    for cap in INACTIVE_CAPS:
        if cap in parsed or any(isinstance(r, dict) and r.get("capability") == cap for r in raci_rows):
            errs.append(f"deferred {cap} must be absent from the RACI")
    for cap in ("C-18", "C-19", "C-20", "C-21", "C-22"):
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
    # every role id referenced anywhere in the matrix must resolve
    for cap in sorted(parsed):
        p = parsed[cap]
        if p.get("a") and p["a"] not in role_ids:
            pass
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
        errs.append(f"§3.3 RACI rows {sorted(doc_rows)} != 21 active capabilities")
    if "C-11" in doc_rows:
        errs.append("§3.3 table carries C-11 (must be absent)")
    if "C-11" in sec33 and not ("DEFERRED" in sec33 and "no RACI row" in sec33):
        errs.append("§3.3 names C-11 without the deferred/no-RACI-row note")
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
        doc_src = ROOT / DOC_REL
        raci_src = ROOT / RACI_REL
        doc_dst = td / DOC_REL
        raci_dst = td / RACI_REL
        doc_dst.parent.mkdir(parents=True, exist_ok=True)
        raci_dst.parent.mkdir(parents=True, exist_ok=True)

        def reset():
            shutil.copyfile(doc_src, doc_dst)
            shutil.copyfile(raci_src, raci_dst)

        # 1. two A seats on one row (list)
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["raci"][0]["a"] = ["BR-01", "BR-02"]
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        if not ba12_errors(td):
            errs.append("negative fixture: ba12_errors accepted two A seats on C-01")

        # 2. R equals A
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        for row in raci["raci"]:
            if row["capability"] == "C-02":
                row["r"] = [row["a"]]
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        if not ba12_errors(td):
            errs.append("negative fixture: ba12_errors accepted R == A on C-02")

        # 3. C-11 row in the RACI
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["raci"].append({
            "capability": "C-11", "a": "BR-12", "r": ["BR-27"], "c": [], "i": [],
            "basis": "fixture",
        })
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        if not ba12_errors(td):
            errs.append("negative fixture: ba12_errors accepted a C-11 RACI row")

        # 4. unresolved role id
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        for row in raci["raci"]:
            if row["capability"] == "C-01":
                row["r"] = ["BR-99"]
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        if not ba12_errors(td):
            errs.append("negative fixture: ba12_errors accepted an unresolved role BR-99")

        # 5. new role without a source
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["new_roles"][0]["source"] = ""
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        if not ba12_errors(td):
            errs.append("negative fixture: ba12_errors accepted a new role with no source")

        # 6. doc §3.3 disagrees with JSON (A seat changed)
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        mutated = doc.replace("| C-01 | SRO, BCM, programme manager | BR-01 SRO |",
                              "| C-01 | SRO, BCM, programme manager | BR-02 BCM |", 1)
        if mutated == doc:
            errs.append("negative fixture could not alter the §3.3 C-01 A cell")
        else:
            doc_dst.write_text(mutated, encoding="utf-8")
            if not ba12_errors(td):
                errs.append("negative fixture: ba12_errors accepted a §3.3 A cell disagreeing with JSON")

        # 7. doc §3.3 restores a GAP cell
        reset()
        doc = doc_dst.read_text(encoding="utf-8")
        mutated = doc.replace("| C-01 | SRO, BCM, programme manager | BR-01 SRO | BR-03 programme manager | C: BR-02 BCM; I: BR-31 Sponsoring Group seat, BR-32 Programme Board seat |",
                              "| C-01 | SRO, BCM, programme manager | BR-01 SRO | GAP (not stated) | GAP (not stated) |", 1)
        if mutated == doc:
            errs.append("negative fixture could not restore a §3.3 GAP cell")
        else:
            doc_dst.write_text(mutated, encoding="utf-8")
            if not ba12_errors(td):
                errs.append("negative fixture: ba12_errors accepted a §3.3 GAP cell")

        # 8. JSON drops the live-pending statement
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["status"] = "prepared locally; rows written"
        raci["live"] = {"raci_assignment_rows": "written", "claim": "written to the database"}
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        if not ba12_errors(td):
            errs.append("negative fixture: ba12_errors accepted a JSON claiming live rows written")

        # 9. JSON names a user key
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["raci"][0]["user"] = "fixture"
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        if not ba12_errors(td):
            errs.append("negative fixture: ba12_errors accepted a user key in the RACI JSON")

        # 10. missing C-18 A seat
        reset()
        raci = json.loads(raci_dst.read_text(encoding="utf-8"))
        raci["raci"] = [r for r in raci["raci"] if r.get("capability") != "C-18"]
        raci_dst.write_text(json.dumps(raci), encoding="utf-8")
        if not ba12_errors(td):
            errs.append("negative fixture: ba12_errors accepted a RACI missing C-18")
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
else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)

if tag == "BA1.1":
    print(
        "ok: BA1.1 BUSINESS-ARCHITECTURE.md §3–§9 catalogues (BA 11, BR 40 incl. BR-39/BR-40, "
        "BF 14, BP 19, BS 21 active with BS-11 deferred/absent, BO 21) and §5 matrix (21 active "
        "rows, no C-11 row, no ST-14 mark) match the Phase B model (162/314/5, business kinds, "
        "C-11/BS-11 absent, ST-14 composition/flow only); §13 records BA1.1/BA1.2 landed locally "
        "in WP-8 and BA1.3 deferred to WP-14 (#3164), prepared-only; negative fixtures refused"
    )
else:
    print(
        "ok: BA1.2 business_layer_raci.json (business-layer-raci/v1) has new roles BR-39/BR-40 "
        "with sources, 21 active capability rows with exactly one A and >=1 R (R != A), all "
        "BR ids resolve to §3.2, C-18..C-22 have A seats, C-11 absent, §3.3 rows agree with the "
        "JSON, seats not users, and live raci_assignment rows are live-pending; negative "
        "fixtures refused"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  BA1.1 | BA1.2) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/business_layer_extension.sh BA1.1|BA1.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "business_layer_extension: FAIL" >&2
  exit 1
fi
