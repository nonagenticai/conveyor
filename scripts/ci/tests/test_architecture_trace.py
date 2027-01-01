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
import hashlib
import importlib.util
import json
import re
import shutil
import subprocess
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
SCENARIOS = [f"ARCHTRACE.{n}" for n in range(1, 8)] + [f"A2FIX.{n}" for n in range(1, 5)]


def ok(condition: bool, message: str, gaps: list[str]) -> None:
    if not condition:
        gaps.append(message)


def copy_inputs(tmp: Path, names: list[str]) -> None:
    for rel in names:
        target = tmp / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / rel, target)


def link_git(tmp: Path) -> None:
    """Point a temp root at this repository's git objects for baseline provenance."""
    gitdir = subprocess.run(
        ["git", "-C", str(ROOT), "rev-parse", "--absolute-git-dir"],
        capture_output=True, text=True,
    ).stdout.strip()
    if gitdir:
        (tmp / ".git").write_text(f"gitdir: {gitdir}\n", encoding="utf-8")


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
    ok(len(cap_owners) == 24, f"capability_owners has {len(cap_owners)} entries", gaps)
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
    for key, want in (("capabilities", 24), ("capability_owners", 24), ("requirements", 24),
                      ("projects", 87), ("seed_projects", 75), ("benefit_records", 14),
                      ("seed_benefit_profiles", 12), ("owners", 138), ("trace_rows", 42),
                      ("wbs_outputs", 13)):
        ok(scope.get(key) == want, f"scope.{key} is {scope.get(key)!r}, expected {want}", gaps)
    ok(len(matrix["capabilities"]) == 24, "capabilities count is not 24", gaps)
    ok(len(matrix["requirements"]) == 24, "requirements count is not 24", gaps)
    ok(len(matrix["projects"]) == 87, "projects count is not 87", gaps)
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
    """Findings register and A1 owner-direction fold (32 folded / 17 decided 2026-12-27)."""
    gaps: list[str] = []
    gaps.extend(chk.check_findings(ROOT))
    gaps.extend(chk.check_truth_pass(ROOT))
    matrix = copy.deepcopy(MATRIX)
    ods = matrix.get("owner_directions") or []
    ok(len(ods) == 50, f"owner_directions has {len(ods)} rows", gaps)
    ok(sum(1 for o in ods if o.get("state") == "folded") == 32, "needs 32 folded rows", gaps)
    ok(sum(1 for o in ods if o.get("state") == "decided") == 18, "needs 18 decided rows", gaps)
    ok(all(o.get("answer") and o.get("decided_at") == chk.DECIDED_AT.get(o.get("id"), "2026-12-27")
           for o in ods if o.get("state") == "decided"), "decided rows must carry the answer and date", gaps)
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
    # negative fixture: flip a decided owner direction to folded
    m = copy.deepcopy(MATRIX)
    for o in m["owner_directions"]:
        if o["id"] == "OD-01":
            o["state"] = "folded"
            break
    if not any("decided set differs" in g for g in chk.check_matrix(m, ROOT)):
        gaps.append("negative fixture: flipping OD-01 to folded passed")
    # negative fixtures: the fail-closed register cross-check (presence, digest, row content)
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        copy_inputs(t, [chk.TRUTH_PASS, chk.MATRIX, chk.OWNER_REGISTER])
        if chk.check_truth_pass(t):
            gaps.append("negative fixture: a matching A1 register was refused")
        reg = t / chk.OWNER_REGISTER
        reg_text = reg.read_text(encoding="utf-8")
        reg.unlink()
        if not any("owner-direction register is missing" in g for g in chk.check_truth_pass(t)):
            gaps.append("negative fixture: a deleted A1 register passed")
        reg.write_text(reg_text.replace("The real V2 UI is the app", "The real V2 UI is a mock", 1), encoding="utf-8")
        if not any("sha256" in g for g in chk.check_truth_pass(t)):
            gaps.append("negative fixture: a tampered A1 register digest was not refused")
        reg.write_text(reg_text, encoding="utf-8")
        truth = t / chk.TRUTH_PASS
        truth_text = truth.read_text(encoding="utf-8")
        truth.write_text(
            truth_text.replace(
                "| OD-01 | decided | in-scope-unarchitected | decided |",
                "| OD-01 | decided | retire | decided |", 1),
            encoding="utf-8",
        )
        if not any("OD-01" in g for g in chk.check_truth_pass(t)):
            gaps.append("negative fixture: a tampered truth-pass disposition was not refused")
    return gaps


def scenario_8() -> list[str]:
    """A2FIX.1 — F-01 counts corrected and machine-checked."""
    gaps: list[str] = []
    gaps.extend(chk.check_trace_coverage(ROOT))
    cov = copy.deepcopy(MATRIX.get("baseline_trace_coverage") or {})
    ok(cov.get("seed_projects") == 75, f"seed_projects is {cov.get('seed_projects')!r}", gaps)
    ok(len(cov.get("named") or []) == 42, f"named count is {len(cov.get('named') or [])}", gaps)
    ok(len(cov.get("absent") or []) == 33, f"absent count is {len(cov.get('absent') or [])}", gaps)
    ok(cov.get("literal_tokens_named") == 39, "literal tokens != 39", gaps)
    ok(cov.get("simple_key_literal_named") == 36, "simple-key literal != 36", gaps)
    ok(cov.get("range_expanded_named") == 42, "range-expanded named != 42", gaps)
    ok(cov.get("absent_range_expanded") == 33, "absent range-expanded != 33", gaps)
    ok(cov.get("literal_names_uncredited_range") == 37, "literal names uncredited != 37", gaps)
    ok(cov.get("absent_uncredited_range") == 38, "absent uncredited != 38", gaps)
    ok(42 + 33 == 75 and 37 + 38 == 75, "F-01 counts do not sum to 75", gaps)
    findings = (ROOT / chk.FINDINGS).read_text(encoding="utf-8")
    f01 = [line for line in findings.splitlines() if line.startswith("| A2-F-01 |")]
    ok(len(f01) == 1 and "33 of 75 seed projects absent" in f01[0],
       "A2-F-01 does not state 33 of 75 seed projects absent", gaps)
    ok("36 simple-key project tokens named and 39 seed projects absent" not in findings,
       "A2-F-01 still carries the contradictory 36+1+39 count", gaps)
    truth = (ROOT / chk.TRUTH_PASS).read_text(encoding="utf-8")
    ok("42 of the 75 seed projects" in truth and "33 absent" in truth,
       "truth pass does not state 42 of the 75 named / 33 absent", gaps)
    ok("39 seed projects absent" not in truth, "truth pass still states 39 seed projects absent", gaps)
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        copy_inputs(t, [chk.FINDINGS, chk.TRUTH_PASS, chk.MATRIX, chk.SEED_PROGRAMME])
        link_git(t)
        f = t / chk.FINDINGS
        original = f.read_text(encoding="utf-8")
        f.write_text(original.replace("42 named after expanding", "41 named after expanding", 1), encoding="utf-8")
        if not any("A2-F-01" in g for g in chk.check_trace_coverage(t)):
            gaps.append("negative fixture: F-01 count drift passed")
        f.write_text(original, encoding="utf-8")
        mpath = t / chk.MATRIX
        data = json.loads(mpath.read_text(encoding="utf-8"))
        data["baseline_trace_coverage"]["named"] = [
            k for k in data["baseline_trace_coverage"]["named"] if k != "T1"
        ]
        mpath.write_text(json.dumps(data), encoding="utf-8")
        if not any("baseline_trace_coverage" in g for g in chk.check_trace_coverage(t)):
            gaps.append("negative fixture: a truncated baseline named set passed")
        # forged capability-model blob + swapped T1/T2 must fail the pinned provenance
        forged = json.loads((ROOT / chk.MATRIX).read_text(encoding="utf-8"))
        cov = forged["baseline_trace_coverage"]
        cov["named"] = sorted((set(cov["named"]) - {"T1"}) | {"T2"})
        cov["absent"] = sorted((set(cov["absent"]) - {"T2"}) | {"T1"})
        cov["capability_model_blob"] = "0" * 40
        forged["baseline"]["capability_model_blob"] = "0" * 40
        mpath.write_text(json.dumps(forged), encoding="utf-8")
        found = chk.check_trace_coverage(t)
        if not any("capability_model_blob" in g or "named differs" in g for g in found):
            gaps.append("negative fixture: forged blob + swapped T1/T2 passed")
    # no git history: provenance fails closed instead of silently skipping recomputation
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        copy_inputs(t, [chk.FINDINGS, chk.TRUTH_PASS, chk.MATRIX, chk.SEED_PROGRAMME])
        if not any("cannot be resolved" in g for g in chk.check_trace_coverage(t)):
            gaps.append("negative fixture: missing git history skipped baseline provenance")
    return gaps


def scenario_9() -> list[str]:
    """A2FIX.2 — the A1 owner-direction cross-check is fail-closed on presence, digest and content."""
    gaps: list[str] = []
    gaps.extend(chk.check_truth_pass(ROOT))
    reg = ROOT / chk.OWNER_REGISTER
    ok(reg.is_file(), "the pinned A1 register file is missing", gaps)
    if reg.is_file():
        ok(hashlib.sha256(reg.read_bytes()).hexdigest() == chk.A1_REGISTER_SHA256,
           "the pinned A1 register digest does not match", gaps)
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        copy_inputs(t, [chk.TRUTH_PASS, chk.MATRIX, chk.OWNER_REGISTER])
        if chk.check_truth_pass(t):
            gaps.append("a matching register/truth-pass/matrix fixture was refused")
        reg_t = t / chk.OWNER_REGISTER
        original = reg_t.read_text(encoding="utf-8")
        reg_t.unlink()
        if not any("owner-direction register is missing" in g for g in chk.check_truth_pass(t)):
            gaps.append("deleted register passed")
        reg_t.write_text(original.replace("The real V2 UI is the app", "The real V2 UI is a mock", 1),
                         encoding="utf-8")
        if not any("sha256" in g for g in chk.check_truth_pass(t)):
            gaps.append("tampered register row passed")
        reg_t.write_text(original, encoding="utf-8")
        mpath = t / chk.MATRIX
        mdata = json.loads((ROOT / chk.MATRIX).read_text(encoding="utf-8"))
        mdata["owner_directions"][0]["requirement"] = "tampered requirement"
        mpath.write_text(json.dumps(mdata), encoding="utf-8")
        if not any("OD-01" in g for g in chk.check_truth_pass(t)):
            gaps.append("tampered matrix requirement passed")
        mdata = json.loads((ROOT / chk.MATRIX).read_text(encoding="utf-8"))
        mdata["owner_directions"][0]["disposition"] = "retire"
        mpath.write_text(json.dumps(mdata), encoding="utf-8")
        if not any("OD-01" in g for g in chk.check_truth_pass(t)):
            gaps.append("tampered matrix disposition passed")
        mpath.write_text((ROOT / chk.MATRIX).read_text(encoding="utf-8"), encoding="utf-8")
        tp = t / chk.TRUTH_PASS
        ttext = tp.read_text(encoding="utf-8")
        tp.write_text(
            ttext.replace(
                "| OD-01 | decided | in-scope-unarchitected | decided |",
                "| OD-01 | decided | retire | decided |", 1),
            encoding="utf-8",
        )
        if not any("OD-01" in g for g in chk.check_truth_pass(t)):
            gaps.append("tampered truth-pass disposition passed")
    return gaps


def scenario_10() -> list[str]:
    """A2FIX.3 — benefit docs state the measured record (11 of 12; only seed B8 unmeasured)."""
    gaps: list[str] = []
    gaps.extend(chk.check_benefits_statements(ROOT))
    rp = (ROOT / chk.REALIZATION_PLAN).read_text(encoding="utf-8")
    transition: dict[str, str] = {}
    in_transition = False
    for line in rp.splitlines():
        if line.strip().lower() == "## transition":
            in_transition = True
            continue
        if in_transition and line.startswith("## "):
            break
        if in_transition and line.startswith("| B") and " | " in line:
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) == 5:
                transition[cells[0].split()[0]] = cells[1]
    for b, want in (("B1", "0.15861"), ("B2", "18"), ("B3", "0.0"), ("B4", "0.0"),
                    ("B5", "1.0"), ("B6", "28.0"), ("B7", "0.0"), ("B9", "0.0"),
                    ("B10", "0.0"), ("B11", "0.0"), ("B12", "0.0")):
        ok(b in transition and "not measured" not in transition[b].lower()
           and re.search(rf"\bmeasured\s+{re.escape(want)}\b", transition[b]),
           f"REALIZATION-PLAN {b} numeric baseline {want} is not a measured record", gaps)
    ok("B8" in transition and "unmeasured" in transition["B8"].lower(),
       "REALIZATION-PLAN B8 baseline is not reported unmeasured", gaps)
    strategy = (ROOT / chk.BENEFITS_STRATEGY).read_text(encoding="utf-8")
    ok("b9" in strategy.lower() and "measured 0" in strategy.lower()
       and "2026-12-16" in strategy and "does not yet exist" not in strategy.lower(),
       "BENEFITS-STRATEGY.md does not carry B9's measured 0 baseline at 2026-12-16", gaps)
    for b in chk.BENEFIT_PROFILE_DOCS:
        text = (ROOT / chk.BENEFITS_DIR / f"{b}.md").read_text(encoding="utf-8")
        ok("2026-12-16" in text and re.search(r"measured\s+0", text),
           f"{b}.md does not state the measured 0 baseline at 2026-12-16", gaps)
    b8 = (ROOT / chk.BENEFITS_DIR / "B8.md").read_text(encoding="utf-8")
    ok("not measured" in b8, "B8.md does not keep the seed B8 baseline unmeasured", gaps)
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        copy_inputs(t, [chk.MATRIX])
        shutil.copytree(ROOT / chk.BENEFITS_DIR, t / chk.BENEFITS_DIR)
        rp_t = t / chk.REALIZATION_PLAN
        original = rp_t.read_text(encoding="utf-8")
        rp_t.write_text(
            original.replace("| B1 Auditable decisions | measured 0.15861",
                             "| B1 Auditable decisions | not measured", 1),
            encoding="utf-8",
        )
        if not any("REALIZATION-PLAN B1" in g for g in chk.check_benefits_statements(t)):
            gaps.append("negative fixture: a stale REALIZATION-PLAN B1 row passed")
        rp_t.write_text(original.replace("measured 0.15861 decisions", "measured 0.2 decisions", 1),
                        encoding="utf-8")
        if not any("REALIZATION-PLAN B1" in g for g in chk.check_benefits_statements(t)):
            gaps.append("negative fixture: a wrong REALIZATION-PLAN B1 number passed")
        rp_t.write_text(original, encoding="utf-8")
        b9 = t / chk.BENEFITS_DIR / "B9.md"
        b9_original = b9.read_text(encoding="utf-8")
        b9.write_text(
            re.sub(r"- \*\*Baseline:\*\*[^\n]*\n(?:  [^\n]*\n)*",
                   "- **Baseline:** not measured - no instrument exists\n", b9_original, count=1),
            encoding="utf-8",
        )
        if not any("B9.md" in g for g in chk.check_benefits_statements(t)):
            gaps.append("negative fixture: a stale B9 baseline passed")
        b9.write_text(b9_original, encoding="utf-8")
        strategy_path = t / chk.BENEFITS_STRATEGY
        strategy_original = strategy_path.read_text(encoding="utf-8")
        strategy_path.write_text(
            strategy_original.replace(
                "For B9 the read instrument exists in the live record",
                "A method that names an instrument that does not yet exist (B9) is recorded as a gap", 1),
            encoding="utf-8",
        )
        if not any("BENEFITS-STRATEGY.md" in g for g in chk.check_benefits_statements(t)):
            gaps.append("negative fixture: a stale BENEFITS-STRATEGY.md B9 statement passed")
    return gaps


def scenario_11() -> list[str]:
    """A2FIX.4 — the dead no-op is gone and an unlinked trace-row requirement fails."""
    gaps: list[str] = []
    source = (ROOT / "scripts" / "check-architecture-trace.py").read_text(encoding="utf-8")
    ok("need not carry the row's requirement" not in source,
       "the dead no-op comment remains in the checker", gaps)
    ok('if r not in (caps.get(projects[p].get("capability")' not in source,
       "the dead no-op conditional remains in the checker", gaps)
    gaps.extend(chk.check_matrix(copy.deepcopy(MATRIX), ROOT))
    m = copy.deepcopy(MATRIX)
    row = m["trace"][0]
    cap_reqs = set(m["capabilities"][row["capability"]].get("requirements") or [])
    other = next(r for r in chk.REQUIREMENT_IDS if r not in cap_reqs)
    row["requirement"] = other
    needle = f"trace row {row['capability']}/{other}: requirement {other!r} is not linked to capability {row['capability']}"
    found = chk.check_matrix(m, ROOT)
    ok(any(needle in g for g in found),
       f"negative fixture: an unlinked trace-row requirement passed ({needle!r})", gaps)
    return gaps


CHECKS = {
    "ARCHTRACE.1": scenario_1,
    "ARCHTRACE.2": scenario_2,
    "ARCHTRACE.3": scenario_3,
    "ARCHTRACE.4": scenario_4,
    "ARCHTRACE.5": scenario_5,
    "ARCHTRACE.6": scenario_6,
    "ARCHTRACE.7": scenario_7,
    "A2FIX.1": scenario_8,
    "A2FIX.2": scenario_9,
    "A2FIX.3": scenario_10,
    "A2FIX.4": scenario_11,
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
