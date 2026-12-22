#!/usr/bin/env bash
# conveyor#3119 — author the OUT catalogue, keep both OUT-04 goal edges and run the
# source-grounded edge pass (GAP-06/GAP-08; owner decision 2026-12-19).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/out_catalogue_edges.sh OUTG.1
#   bash scripts/ci/tests/out_catalogue_edges.sh OUTG.2
#   bash scripts/ci/tests/out_catalogue_edges.sh OUTG.3
# Reads committed source and model files only: no network, no clock, no database,
# no cargo compile.
#
# @verify=OUTG.1 the full OUT catalogue is authored from the package sources; the four documented
#                 labels are confirmed; undefined ids stay explicit GAP
# @verify=OUTG.2 the model carries OUT-04 -> GO-01 and OUT-04 -> GO-04 as two realizations
# @verify=OUTG.3 edges are authored only where a source states the pair; the rest stays GAP and
#                 no edge is invented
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
import tempfile
from collections import Counter
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
PKG = ROOT / "docs/conveyor-strategy-architecture-2026-12-19"
MODEL_REL = "docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json"
CATALOGUE_REL = "docs/conveyor-strategy-architecture-2026-12-19/05-model/OUT-CATALOGUE.md"
ERRORS = []


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{path} is unreadable: {exc}")
        return ""


def load_model():
    try:
        return json.loads(read(MODEL_REL))
    except json.JSONDecodeError as exc:
        error(f"{MODEL_REL} is not valid JSON: {exc}")
        return {"elements": [], "relationships": [], "views": []}


def run(args):
    completed = subprocess.run(args, cwd=str(ROOT), capture_output=True, text=True)
    return completed.returncode, (completed.stdout or "") + (completed.stderr or "")


def by_key(model):
    return {e.get("key"): e for e in model.get("elements", []) if isinstance(e, dict)}


def edges(model):
    return [r for r in model.get("relationships", []) if isinstance(r, dict)]


def edge(rels, kind, source, target):
    return [r for r in rels if r.get("kind") == kind and r.get("source") == source and r.get("target") == target]


# Confirmed OUT catalogue labels and their source operational outcomes.
CONFIRMED = {
    "out-04": ("OUT-04", "O3 Every decision is auditable"),
    "out-05": ("OUT-05", "O5 The conveyor develops and operates itself"),
    "out-07": ("OUT-07", "O8 Marketing and sales run on governed runs"),
    "out-10": ("OUT-10", "O11 Configuration changes are measured and adopted on evidence"),
}
GAP_IDS = ("OUT-02", "OUT-03", "OUT-08", "OUT-09")

if tag == "OUTG.1":
    code, out = run([sys.executable, "-I", "docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py"])
    if code != 0:
        error(f"check_model.py exited {code}: {out.strip()[:400]}")
    code, out = run([sys.executable, "-I", "docs/conveyor-strategy-architecture-2026-12-19/check_package.py"])
    if code != 0:
        error(f"check_package.py exited {code}: {out.strip()[:400]}")

    catalogue = read(CATALOGUE_REL)
    if not catalogue.strip():
        error("05-model/OUT-CATALOGUE.md is missing or empty")
    else:
        for key, (out_id, outcome_label) in CONFIRMED.items():
            if out_id not in catalogue:
                error(f"OUT-CATALOGUE.md does not name confirmed {out_id}")
            if outcome_label not in catalogue:
                error(f"OUT-CATALOGUE.md does not confirm the operational outcome label {outcome_label!r}")
        for gap_id in GAP_IDS:
            if gap_id not in catalogue:
                error(f"OUT-CATALOGUE.md does not record undefined id {gap_id} as GAP")
        if "GAP" not in catalogue:
            error("OUT-CATALOGUE.md does not record the undefined OUT ids as explicit GAP")

    model = load_model()
    elements = by_key(model)
    out_elements = sorted(k for k, e in elements.items() if isinstance(e, dict) and e.get("kind") == "outcome")
    if out_elements != sorted(CONFIRMED):
        error(f"model outcome elements are {out_elements}, expected only the four confirmed labels {sorted(CONFIRMED)}")
    for key, (out_id, outcome_label) in CONFIRMED.items():
        e = elements.get(key)
        if not e:
            error(f"confirmed OUT element {key} is absent from the model")
            continue
        meta = e.get("meta") or {}
        if not str(meta.get("catalogue_status", "")).startswith("CONFIRMED"):
            error(f"{key}: meta.catalogue_status must start CONFIRMED, got {meta.get('catalogue_status')!r}")
        if meta.get("operational_outcome") != outcome_label:
            error(f"{key}: meta.operational_outcome is {meta.get('operational_outcome')!r}, want {outcome_label!r}")
        if not str(meta.get("source", "")).strip():
            error(f"{key}: meta.source must cite the catalogue source")
        if out_id not in str(e.get("name", "")):
            error(f"{key}: name must carry the confirmed id {out_id}")
    for gap_id in GAP_IDS:
        key = gap_id.lower()
        if key in elements:
            error(f"undefined id {gap_id} must stay GAP and not be modelled (found element {key})")

    # The four labels must be grounded in the package sources.
    analysis = read("docs/conveyor-strategy-architecture-2026-12-19/01-prior/02-strategy-motivation-analysis.md")
    for out_id, token in (("OUT-04", "O3"), ("OUT-05", "O5"), ("OUT-07", "O8"), ("OUT-10", "O11")):
        if out_id not in analysis or token not in analysis:
            error(f"package source analysis does not carry the {out_id} / {token} label")
    decision = read("docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md")
    for out_id in ("OUT-04", "OUT-05", "OUT-07", "OUT-10"):
        if out_id not in decision:
            error(f"capability catalogue decision §3b does not cite {out_id}")

    # Negative test: an undefined OUT id is rejected by the checker (stays explicit GAP).
    base_model = json.loads(read(MODEL_REL))
    probe = json.loads(json.dumps(base_model))
    template = next((e for e in probe.get("elements", []) if e.get("key") == "out-04"), None)
    if template is None:
        error("cannot build the undefined-OUT negative fixture: out-04 template absent")
    else:
        bogus = json.loads(json.dumps(template))
        bogus["key"] = "out-02"
        bogus["name"] = "OUT-02 INVENTED LABEL"
        bogus["meta"] = {"key": "out-02", "id": "OUT-02", "catalogue_status": "CONFIRMED", "operational_outcome": "invented", "source": "none"}
        probe["elements"].append(bogus)
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as handle:
            json.dump(probe, handle)
            probe_path = handle.name
        try:
            code, out = run([sys.executable, "-I", "docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py", probe_path])
            if code == 0:
                error("check_model.py accepted an invented undefined OUT id out-02")
            elif "GAP" not in out and "undefined OUT" not in out:
                error(f"check_model.py rejected out-02 without the explicit-GAP message: {out.strip()[:300]}")
        finally:
            Path(probe_path).unlink(missing_ok=True)

elif tag == "OUTG.2":
    code, out = run([sys.executable, "-I", "docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py"])
    if code != 0:
        error(f"check_model.py exited {code}: {out.strip()[:400]}")
    model = load_model()
    elements = by_key(model)
    rels = edges(model)
    for target, chain_hint in (("go-01", "chain 1"), ("go-04", "chain 3")):
        hits = edge(rels, "realization", "out-04", target)
        if len(hits) != 1:
            error(f"expected exactly one realization out-04 -> {target}, found {len(hits)}")
            continue
        meta = hits[0].get("meta") or {}
        source_text = str(meta.get("source", ""))
        if "01-prior/02-strategy-motivation-analysis.md" not in source_text or chain_hint not in source_text:
            error(f"out-04 -> {target} meta.source does not cite analysis §4 {chain_hint}: {source_text!r}")
        if "GAP-08" not in source_text and "DECISION-REGISTER" not in source_text:
            error(f"out-04 -> {target} meta.source does not cite the owner decision GAP-08")
    if elements.get("out-04", {}).get("kind") != "outcome":
        error("out-04 must exist with kind outcome")
    for goal in ("go-01", "go-04"):
        if elements.get(goal, {}).get("kind") != "goal":
            error(f"{goal} must exist with kind goal")
    if not edge(rels, "realization", "vs-01", "out-04"):
        error("value stream realization vs-01 -> out-04 must remain")
    goal_targets = sorted(
        r.get("target") for r in rels
        if r.get("kind") == "realization" and r.get("source") == "out-04"
        and elements.get(r.get("target"), {}).get("kind") == "goal"
    )
    if goal_targets != ["go-01", "go-04"]:
        error(f"out-04 goal realizations are {goal_targets}, expected exactly ['go-01', 'go-04']")
    rel_map = {(r.get("kind"), r.get("source"), r.get("target")): r.get("key") for r in rels}
    for view in model.get("views", []):
        placed = {o.get("element") for o in view.get("objects", []) if isinstance(o, dict)}
        for kind, source, target in (("realization", "out-04", "go-01"), ("realization", "out-04", "go-04")):
            if source in placed and target in placed:
                key = rel_map.get((kind, source, target))
                if key and key not in view.get("connections", []):
                    error(f"view {view.get('key')} places both ends of {source} -> {target} but omits its connection {key}")

elif tag == "OUTG.3":
    code, out = run([sys.executable, "-I", "docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py"])
    if code != 0:
        error(f"check_model.py exited {code}: {out.strip()[:400]}")
    model = load_model()
    elements = by_key(model)
    rels = edges(model)
    rel_keys = [r.get("key") for r in rels]
    if len(rel_keys) != len(set(rel_keys)):
        error("duplicate relationship keys in the model")

    # 1) Recompute the resource -> capability pairs from the cited source table.
    capability_model = read("docs/plans/architecture/capability-model.md")
    marker = "## 4. Capability → resource realization matrix"
    if marker not in capability_model:
        error("docs/plans/architecture/capability-model.md lacks the §4 resource matrix")
        cap_res = {}
    else:
        section = capability_model.split(marker, 1)[1].split("## 5.", 1)[0]
        cap_res = {}
        for line in section.splitlines():
            match = re.match(r"\|\s*\*\*(C-\d\d)\*\*\s*\|(.*)\|\s*$", line)
            if not match:
                continue
            pairs = []
            for part in match.group(2).split(","):
                pair = re.search(r"(R-[A-Z]\d\d)\s*\(([a-z]+)\)", part)
                if pair:
                    pairs.append((pair.group(1), pair.group(2)))
            cap_res[match.group(1)] = pairs
    if len(cap_res) != 17:
        error(f"capability-model §4 parsed {len(cap_res)} capabilities, expected 17")

    # The inventoried RES -> R-code identities (01-prior/02 §3.8).
    res_map = {
        "RES-01": ["R-A01", "R-A05"],
        "RES-02": ["R-A02", "R-A03"],
        "RES-03": ["R-T01"],
        "RES-04": ["R-T02", "R-D10"],
        "RES-05": ["R-T04", "R-T05", "R-T06"],
        "RES-06": ["R-D11"],
        "RES-07": ["R-E03", "R-T08"],
        "RES-08": ["R-D01", "R-D02", "R-D07"],
        "RES-09": ["R-D03", "R-D04", "R-D05", "R-D06"],
        "RES-10": [f"R-H{i:02d}" for i in range(1, 13)],
        "RES-14": ["R-E01", "R-E02", "R-E05"],
    }
    analysis = read("docs/conveyor-strategy-architecture-2026-12-19/01-prior/02-strategy-motivation-analysis.md")
    if "capability-model.md" not in analysis.split("### 3.8 Resources", 1)[-1].split("### 3.9", 1)[0]:
        error("analysis §3.8 does not cite capability-model.md for the resource inventory")
    for res, codes in res_map.items():
        row = next((line for line in analysis.splitlines() if re.match(rf"\| {res} \|", line)), "")
        if not row:
            error(f"analysis §3.8 has no inventory row for {res}")
        elif not any(code in row for code in codes):
            error(f"analysis §3.8 {res} row does not carry its R code ({codes[0]})")
    for res in ("RES-11", "RES-12", "RES-13"):
        row = next((line for line in analysis.splitlines() if re.match(rf"\| {res} \|", line)), "")
        if "R-" in row:
            error(f"analysis §3.8 {res} unexpectedly carries an R code; expected no capability-model mapping")

    expected_pairs = set()
    for res, codes in res_map.items():
        for cap, pairs in cap_res.items():
            if cap == "C-11":
                continue  # Sales is DEFERRED and absent from the model
            if any(code in codes for code, _ in pairs):
                expected_pairs.add((res.lower(), cap.lower()))

    assignment_edges = [r for r in rels if r.get("kind") == "assignment"]
    actual_pairs = {(r.get("source"), r.get("target")) for r in assignment_edges}
    missing = sorted(expected_pairs - actual_pairs)
    extra = sorted(actual_pairs - expected_pairs)
    if missing:
        error(f"source-stated resource assignment pairs missing from the model: {missing[:12]}{'...' if len(missing) > 12 else ''}")
    if extra:
        error(f"resource assignment edges not stated by the source matrix (invented): {extra[:12]}{'...' if len(extra) > 12 else ''}")
    if ("res-01", "c-11") in actual_pairs or any(t == "c-11" for _, t in actual_pairs):
        error("deferred capability c-11 must have no edge")
    for r in assignment_edges:
        source_text = str((r.get("meta") or {}).get("source", ""))
        if "capability-model.md §4" not in source_text or "01-prior/02-strategy-motivation-analysis.md §3.8" not in source_text:
            error(f"{r.get('key')}: assignment edge {r.get('source')} -> {r.get('target')} does not cite capability-model.md §4 and analysis §3.8")
        if "00-decisions/03-data-architecture-evolution.md §3.1" not in source_text:
            error(f"{r.get('key')}: assignment edge does not cite the pinned resource -[assignment]-> capability rule (§3.1)")

    # 2) Source-grounded motivation edges from the P0 model and the derivation decision.
    expected_influence = [
        ("dr-02", "go-01", ("preliminary_psa.archimate.json", "d1")),
        ("as-03", "go-01", ("preliminary_psa.archimate.json", "d2")),
        ("dr-08", "go-11", ("01-principles-authoritative.md", "GO-11")),
    ]
    for source, target, needles in expected_influence:
        hits = edge(rels, "influence", source, target)
        if len(hits) != 1:
            error(f"expected exactly one influence {source} -> {target}, found {len(hits)}")
            continue
        meta_source = str((hits[0].get("meta") or {}).get("source", ""))
        for needle in needles:
            if needle not in meta_source:
                error(f"{source} -> {target} meta.source does not cite {needle}: {meta_source!r}")

    # Every source-grounded edge must carry a source citation naming a package/repo source.
    allowed_source_docs = (
        "01-prior/02-strategy-motivation-analysis.md",
        "00-decisions/",
        "capability-model.md",
        "preliminary_psa.archimate.json",
        "05-model/ADM-PHASES.md",
    )
    for r in rels:
        meta_source = str((r.get("meta") or {}).get("source", ""))
        if not meta_source.strip():
            error(f"{r.get('key')}: missing meta.source")
        elif not any(doc in meta_source for doc in allowed_source_docs):
            error(f"{r.get('key')}: meta.source cites no package/repo source: {meta_source[:120]!r}")

    # 3) Authored 2026-12-22 (session 19, owner decision): stakeholder, constraint, requirement
    #    and COA edges now exist and must carry the dated authored-pass citation; the remaining
    #    families with no source-stated pair stay unconnected.
    authored_families = (
        [f"sh-{i:02d}" for i in range(1, 9)]
        + [f"con-{i:02d}" for i in range(1, 9)]
        + ["rq-04", "rq-11", "coa-03", "coa-04", "coa-05", "coa-07", "go-09"]
    )
    for node in authored_families:
        incident = [r for r in rels if r.get("source") == node or r.get("target") == node]
        if not incident:
            error(f"authored element {node} has no edge after the 2026-12-22 closure pass")
            continue
        for r in incident:
            if "2026-12-22" not in str((r.get("meta") or {}).get("source", "")):
                error(f"{node}: edge {r.get('key')} does not record the 2026-12-22 authored pass")
    gap_nodes = (
        ["dr-01", "dr-03", "dr-06", "dr-09", "dr-10"]
        + ["as-01", "as-02", "as-05", "as-06", "as-07"]
        + ["res-11", "res-12", "res-13"]
    )
    for node in gap_nodes:
        incident = [r for r in rels if r.get("source") == node or r.get("target") == node]
        if incident:
            error(f"GAP element {node} has an edge no source states: {incident[0].get('key')} {incident[0].get('source')} -> {incident[0].get('target')}")
        if node not in elements:
            error(f"GAP element {node} is missing from the model")
    for undefined in ("out-02", "out-03", "out-08", "out-09"):
        if undefined in elements:
            error(f"undefined OUT id {undefined} must stay explicit GAP and not be modelled")

    kinds = Counter(r.get("kind") for r in rels)
    print(
        f"summary: elements={len(elements)} relationships={len(rels)} "
        f"assignment={kinds.get('assignment', 0)} influence={kinds.get('influence', 0)} "
        f"realization={kinds.get('realization', 0)} gap_nodes={len(gap_nodes)}"
    )
else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)

if tag == "OUTG.1":
    print(
        "ok: OUTG.1 the full OUT catalogue is authored from the package sources; "
        "four documented labels confirmed; undefined OUT ids stay explicit GAP"
    )
elif tag == "OUTG.2":
    print(
        "ok: OUTG.2 the model carries OUT-04 -> GO-01 and OUT-04 -> GO-04 as two realizations"
    )
else:
    print(
        "ok: OUTG.3 edges are authored only where a source states the pair; "
        "the rest stays GAP and no edge is invented"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  OUTG.1 | OUTG.2 | OUTG.3) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/out_catalogue_edges.sh OUTG.1|OUTG.2|OUTG.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "out_catalogue_edges: FAIL" >&2
  exit 1
fi
