#!/usr/bin/env python3
"""Scenario tests for the A2 architecture truth pass, trace matrix and findings register.

Run through the harness:
    bash scripts/ci/tests/architecture_trace_matrix.sh ARCHTRACE.1
    ...
    bash scripts/ci/tests/architecture_trace_matrix.sh all

Each scenario prints `ok: ARCHTRACE.n` on success and `FAIL: ARCHTRACE.n` with its gaps on
failure. Offline: reads committed files only; no network, no clock, no database.
"""

from __future__ import annotations

import copy
import importlib.util
import json
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CHECKER = ROOT / "scripts" / "check-architecture-trace.py"


def load_checker():
    spec = importlib.util.spec_from_file_location("check_architecture_trace", CHECKER)
    if spec is None or spec.loader is None:
        raise SystemExit(f"cannot load {CHECKER}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


chk = load_checker()
MATRIX = json.loads((ROOT / chk.MATRIX).read_text(encoding="utf-8"))
SCENARIOS = [f"ARCHTRACE.{n}" for n in range(1, 8)]


def ok(condition: bool, message: str, gaps: list[str]) -> None:
    if not condition:
        gaps.append(message)


def copy_inputs(tmp: Path, names: list[str]) -> None:
    for rel in names:
        target = tmp / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / rel, target)


def scenario_1() -> list[str]:
    """Truth pass complete; stale corrections applied to capability-model.md."""
    gaps: list[str] = []
    truth = ROOT / chk.TRUTH_PASS
    ok(truth.is_file(), "truth-pass document missing", gaps)
    if truth.is_file():
        text = truth.read_text(encoding="utf-8")
        for marker in ("## Preliminary", "## A ", "## B ", "## C ", "## D "):
            ok(marker in text, f"truth pass lacks phase heading {marker!r}", gaps)
        ok("B8" in text, "truth pass does not name the B8 collision", gaps)
    gaps.extend(chk.check_truth_pass(ROOT))
    gaps.extend(chk.check_capability_model(ROOT))
    # negative fixture: revert the C-08 M5T correction in a temp root
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        copy_inputs(t, [chk.CAPABILITY_MODEL, chk.ACTIONS, chk.SEED_PROGRAMME])
        p = t / chk.CAPABILITY_MODEL
        before = p.read_text(encoding="utf-8")
        mutated = before.replace("| T13, T14, T15, M5T |", "| T13, T14, T15 |", 1)
        ok(mutated != before, "negative fixture could not revert C-08 M5T", gaps)
        p.write_text(mutated, encoding="utf-8")
        if not any("C-08 omits M5T" in g for g in chk.check_capability_model(t)):
            gaps.append("negative fixture: removing M5T from C-08 still passed")
        # negative fixture: put a project key back in a seat cell
        p.write_text(before.replace("accountable seat (R-H12); web presence role (§0.4, D82)",
                                    "accountable seat (R-H12); W1 (§0.4, D82)", 1), encoding="utf-8")
        if not any("seat cell names project key" in g for g in chk.check_capability_model(t)):
            gaps.append("negative fixture: a seat cell naming W1 still passed")
    return gaps


def scenario_2() -> list[str]:
    """One canonical owner per component/service/interface and per capability."""
    gaps: list[str] = []
    matrix = copy.deepcopy(MATRIX)
    gaps.extend(chk.check_matrix(matrix, ROOT))
    owners = {e["subject"]: e for e in matrix["owners"]}
    for sid in ("AS-01", "BS-01", "R-A01", "R-T01", "R-D01", "R-E01", "TECH-STD-01", "IF-mcp"):
        if sid not in owners:
            gaps.append(f"owners map lacks {sid}")
        elif not owners[sid].get("owner_project"):
            gaps.append(f"{sid} has no owner project")
    cap_owners = matrix.get("capability_owners") or {}
    ok(len(cap_owners) == 22, f"capability_owners has {len(cap_owners)} entries", gaps)
    ok(cap_owners.get("C-19") == "T9", "C-19 canonical owner is not T9", gaps)
    ok("T9" in (matrix["capabilities"]["C-19"].get("projects") or []), "C-19 projects omits T9", gaps)
    dup = copy.deepcopy(matrix)
    dup["owners"].append(copy.deepcopy(next(e for e in dup["owners"] if e["subject"] == "AS-01")))
    if not any("duplicate owner entry for AS-01" in g for g in chk.check_matrix(dup, ROOT)):
        gaps.append("negative fixture: a duplicate AS-01 owner entry passed")
    badowner = copy.deepcopy(matrix)
    badowner["capability_owners"]["C-19"] = "ARCH-PRINCIPLES"
    if not any("C-19: capability.canonical_owner" in g for g in chk.check_matrix(badowner, ROOT)):
        gaps.append("negative fixture: a capability owner outside its primary-only mapping passed")
    return gaps


def scenario_3() -> list[str]:
    """Complete matrix, zero orphans; capabilities reconciled with the model."""
    gaps: list[str] = []
    matrix = copy.deepcopy(MATRIX)
    gaps.extend(chk.check_matrix(matrix, ROOT))
    scope = matrix.get("scope") or {}
    for key, want in (("capabilities", 22), ("capability_owners", 22), ("requirements", 22),
                      ("projects", 80), ("seed_projects", 75), ("benefit_records", 14),
                      ("seed_benefit_profiles", 12), ("owners", 138), ("trace_rows", 40),
                      ("wbs_outputs", 13)):
        ok(scope.get(key) == want, f"scope.{key} is {scope.get(key)!r}, expected {want}", gaps)
    ok(len(matrix["capabilities"]) == 22, "capabilities count is not 22", gaps)
    ok(len(matrix["requirements"]) == 22, "requirements count is not 22", gaps)
    ok(len(matrix["projects"]) == 80, "projects count is not 80", gaps)
    ok(isinstance(matrix["outputs"], list) and len(matrix["outputs"]) == 13,
       "outputs is not the 13-entry list", gaps)
    for b in chk.SEED_BENEFITS:
        ok(b in matrix["benefits"], f"seed benefit {b} missing", gaps)
    # every capability's project set is Delivered-by union primary
    for cid, cap in matrix["capabilities"].items():
        want = set(cap.get("model_delivered_by") or []) | set(cap.get("primary_projects") or [])
        ok(set(cap.get("projects") or []) == want,
           f"{cid}: projects are not model_delivered_by ∪ primary_projects", gaps)
    return gaps


def scenario_4() -> list[str]:
    """Each orphan class and a duplicate owner fails naming the subject."""
    gaps: list[str] = []
    base = chk.check_matrix(copy.deepcopy(MATRIX), ROOT)
    if base:
        gaps.extend(base)

    def expect(label: str, mutated: dict, needle: str) -> None:
        found = chk.check_matrix(mutated, ROOT)
        if not any(needle in g for g in found):
            gaps.append(f"negative fixture {label}: {needle!r} not named in {found[:3]}")

    m = copy.deepcopy(MATRIX)
    m["trace"] = [r for r in m["trace"] if r.get("requirement") != "RQ-01"]
    expect("orphan requirement", m, "orphan requirement RQ-01")

    # orphan output: the project's declared outputs resolve no requirement chain (T1 dropped
    # from every trace row, capability intact)
    m = copy.deepcopy(MATRIX)
    m["trace"] = [{**r, "projects": [p for p in r.get("projects", []) if p != "T1"]} for r in m["trace"]]
    expect("orphan output", m, "orphan output T1:project-brief")

    m = copy.deepcopy(MATRIX)
    m["benefits"]["B1"]["links"] = []
    expect("orphan benefit", m, "orphan benefit B1")

    m = copy.deepcopy(MATRIX)
    m["projects"]["S00"]["capability"] = "C-99"
    expect("orphan project", m, "orphan project S00")

    m = copy.deepcopy(MATRIX)
    m["owners"].append(copy.deepcopy(next(e for e in m["owners"] if e["subject"] == "AS-01")))
    expect("duplicate subject owner", m, "duplicate owner entry for AS-01")

    m = copy.deepcopy(MATRIX)
    m["outputs"].append(copy.deepcopy(m["outputs"][0]))
    expect("duplicate output owner", m, "duplicate owner for output")

    m = copy.deepcopy(MATRIX)
    m["capabilities"]["C-19"]["projects"] = ["ARCH-PRINCIPLES"]
    expect("capability/model mismatch", m, "C-19: projects")
    return gaps


def scenario_5() -> list[str]:
    """12 benefit profiles re-linked to real outputs with pre-transition baselines."""
    gaps: list[str] = []
    matrix = copy.deepcopy(MATRIX)
    gaps.extend(chk.check_matrix(matrix, ROOT))
    for b in chk.SEED_BENEFITS:
        ben = matrix["benefits"].get(b)
        if not ben:
            continue
        links = ben.get("links") or []
        resolved = sum(1 for l in links for o in (l.get("outputs") or []) if o)
        ok(resolved >= 1, f"{b} has no real output", gaps)
        base = ben.get("baseline") or {}
        if base.get("unmeasured"):
            ok(bool(base.get("evidence")), f"{b} unmeasured baseline has no reason", gaps)
        else:
            ok(base.get("measured_before_transition") is True, f"{b} not marked before transition", gaps)
    ok(matrix["benefits"]["B8"]["baseline"].get("unmeasured") is True, "seed B8 should be unmeasured", gaps)
    ok("B8-LIVE-GEMBA" in matrix["benefits"], "B8-LIVE-GEMBA collision record missing", gaps)
    # 11 of 12 seed benefits carry a measured baseline; only seed B8 is unmeasured
    measured = [b for b in chk.SEED_BENEFITS if not (matrix["benefits"][b].get("baseline") or {}).get("unmeasured")]
    ok(len(measured) == 11 and measured == ["B1", "B2", "B3", "B4", "B5", "B6", "B7", "B9", "B10", "B11", "B12"],
       f"measured seed baselines count is {len(measured)}: {measured}", gaps)
    # negative fixture: put B1's baseline after its transition
    m = copy.deepcopy(MATRIX)
    m["benefits"]["B1"]["baseline"]["baseline_measured_at"] = "2026-12-30T00:00:00+00:00"
    m["benefits"]["B1"]["baseline"]["measured_before_transition"] = False
    if not any("B1: baseline" in g for g in chk.check_matrix(m, ROOT)):
        gaps.append("negative fixture: a baseline after its transition passed")
    return gaps


def scenario_6() -> list[str]:
    """Stale published outputs corrected; the programme mirror manifest still matches."""
    gaps: list[str] = []
    gaps.extend(chk.check_stale_outputs(ROOT))
    for rel in chk.STALE_OUTPUT_DOCS:
        text = (ROOT / rel).read_text(encoding="utf-8")
        ok("83 projects" in text, f"{rel} lacks 83 projects", gaps)
        ok("18 tranches" in text, f"{rel} lacks 18 tranches", gaps)
        ok("13 benefit profiles" in text, f"{rel} lacks 13 benefit profiles", gaps)
    # every p0 output with a stale count must carry the reconciliation marker
    for path in sorted((ROOT / "programme" / "p0").rglob("*.md")):
        text = path.read_text(encoding="utf-8")
        if chk.STALE_PATTERN.search(text) and chk.STALE_MARKER not in text:
            gaps.append(f"{path.relative_to(ROOT)}: stale count without reconciliation marker")
    # negative fixture: a p0 output with a stale count and no marker fails
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        copy_inputs(t, [chk.PROGRAMME_MANIFEST])
        rel = next(iter(chk.STALE_OUTPUT_DOCS))
        target = t / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text("The dossier states 48 projects and 14 tranches as current.\n", encoding="utf-8")
        found = chk.check_stale_outputs(t)
        if not any("states a stale count as current" in g for g in found):
            gaps.append("negative fixture: a stale count was not refused")
        extra = t / "programme" / "p0" / "other" / "x.md"
        extra.parent.mkdir(parents=True, exist_ok=True)
        extra.write_text("The record holds 7 benefit profiles.\n", encoding="utf-8")
        found = chk.check_stale_outputs(t)
        if not any("carries a stale count without the reconciliation marker" in g for g in found):
            gaps.append("negative fixture: an unmarked p0 stale count was not refused")
    return gaps


def scenario_7() -> list[str]:
    """Findings register and A1 owner-direction fold (32 folded / 16 pending-owner)."""
    gaps: list[str] = []
    gaps.extend(chk.check_findings(ROOT))
    gaps.extend(chk.check_truth_pass(ROOT))
    matrix = copy.deepcopy(MATRIX)
    ods = matrix.get("owner_directions") or []
    ok(len(ods) == 48, f"owner_directions has {len(ods)} rows", gaps)
    ok(sum(1 for o in ods if o.get("state") == "folded") == 32, "needs 32 folded rows", gaps)
    ok(sum(1 for o in ods if o.get("state") == "pending-owner") == 16, "needs 16 pending rows", gaps)
    source = matrix.get("owner_directions_source") or {}
    ok(source.get("sha256") == chk.A1_REGISTER_SHA256, "A1 register digest is not the pinned source digest", gaps)
    # negative fixture: mark an orphan finding as not closed
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        source_text = (ROOT / chk.FINDINGS).read_text(encoding="utf-8")
        lines = source_text.splitlines()
        changed = False
        for i, line in enumerate(lines):
            if line.startswith("| A2-F-") and "| closed" in line:
                cells = [c.strip() for c in line.strip().strip("|").split("|")]
                cells[5] = "owner-pending"
                lines[i] = "| " + " | ".join(cells) + " |"
                changed = True
                break
        ok(changed, "negative fixture could not mutate a finding row", gaps)
        (t / chk.FINDINGS).parent.mkdir(parents=True, exist_ok=True)
        (t / chk.FINDINGS).write_text("\n".join(lines) + "\n", encoding="utf-8")
        if not any("is not closed" in g for g in chk.check_findings(t)):
            gaps.append("negative fixture: an open orphan finding passed")
    # negative fixture: flip a pending owner direction to folded
    m = copy.deepcopy(MATRIX)
    for o in m["owner_directions"]:
        if o["id"] == "OD-01":
            o["state"] = "folded"
            break
    if not any("pending set differs" in g for g in chk.check_matrix(m, ROOT)):
        gaps.append("negative fixture: flipping OD-01 to folded passed")
    # negative fixture: the register cross-check when an A1 register file is present
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        copy_inputs(t, [chk.TRUTH_PASS, chk.MATRIX])
        reg = t / chk.OWNER_REGISTER
        reg.parent.mkdir(parents=True, exist_ok=True)
        lines = ["| ID | Source | Requirement | Disposition | Capability | Target project / WP | Benefit | Slot | Confirm |",
                 "|---|---|---|---|---|---|---|---|---|"]
        for n in range(1, 49):
            oid = f"OD-{n:02d}"
            confirm = "owner" if oid in chk.PENDING_DIRECTIONS else "-"
            lines.append(f"| {oid} | s | r | d | c | p | b | slot | {confirm} |")
        reg.write_text("\n".join(lines) + "\n", encoding="utf-8")
        if chk.check_truth_pass(t):
            gaps.append("negative fixture: a matching A1 register was refused")
        good = reg.read_text(encoding="utf-8")
        reg.write_text(good.replace("| OD-01 | s | r | d | c | p | b | slot | owner |",
                                    "| OD-01 | s | r | d | c | p | b | slot | - |", 1), encoding="utf-8")
        if not any("OD-01" in g for g in chk.check_truth_pass(t)):
            gaps.append("negative fixture: a disagreeing A1 register was not refused")
    return gaps


CHECKS = {
    "ARCHTRACE.1": scenario_1,
    "ARCHTRACE.2": scenario_2,
    "ARCHTRACE.3": scenario_3,
    "ARCHTRACE.4": scenario_4,
    "ARCHTRACE.5": scenario_5,
    "ARCHTRACE.6": scenario_6,
    "ARCHTRACE.7": scenario_7,
}


def main(argv: list[str]) -> int:
    only = argv[1] if len(argv) > 1 else "all"
    if only != "all" and only not in CHECKS:
        print(f"FAIL: unknown scenario {only}; expected one of {', '.join(SCENARIOS)} or all")
        return 2
    failures = 0
    for name, fn in CHECKS.items():
        if only != "all" and only != name:
            continue
        gaps = fn()
        if gaps:
            failures += 1
            print(f"FAIL: {name}")
            for gap in gaps[:15]:
                print("  - " + gap)
        else:
            print(f"ok: {name}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
