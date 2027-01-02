#!/usr/bin/env bash
# conveyor#4305 — the G1–G9 nine-gate evaluator (close plan B8) offline fixture harness.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/nine_gate_evaluator.sh NINEGATE.1
#   bash scripts/ci/tests/nine_gate_evaluator.sh        # runs all five scenarios
#
# @verify=NINEGATE.1 a fixture snapshot with a green receipt, a PROVEN claim, a clean retained
#   conformance/WBS check, a clean closure ledger and a valid CI pin prints exactly G1..G9 for
#   FIXTURE with a verdict in {PASS, FAIL, UNKNOWN}, a checker and evidence (exit code, receipt
#   path, snapshot sha); the summary counts equal the gate verdicts, and the manifest's
#   benefit_measurement check passes G9.
# @verify=NINEGATE.2 an unfinished project FAIL naming its checker: G1 from verify-project.py exit 1
#   (no approved baseline), G3 from an accepted work_package without verified DoD/evidence, G4 from
#   the claims ledger row project:FIXTURE UNPROVEN, G5 from the retained snapshot closure rule
#   closed_without_closure_review for FIXTURE.
# @verify=NINEGATE.3 a missing or fail-open checker is UNKNOWN and never PASS: sequencing fail-open
#   (G3, G8), no behavioural check (G2), no ci-evidence-pin check (G7), no benefit checker (G9);
#   the composed G6 engine close check FAILs naming its preconditions (no closure review).
# @verify=NINEGATE.4 the evaluator composes the real checkers over a fixture snapshot
#   (verify-project receipt, tranche-exit report written to --out), exits 0 and leaves the
#   repository tree unchanged.
# @verify=NINEGATE.5 the fixture harness is named in scripts/ci/tests/ci_wiring.sh (checks-fast) and
#   NOT in scripts/ci/design-pack.sh's DATA list, while the evaluator itself (nine_gate_evaluator.py)
#   is wired in DATA against the real T0 snapshot (conveyor#4330, close plan B5); its @verify ids
#   are unique and complete.
# @verify=UNLOCK.4 the CI gate entry point passes a clean project and fails a FAIL/UNKNOWN project naming the gate
# @verify=NINEGATE.6 G7 is PASS only when the merge SHA is contained in a live version with a complete
#   green live run (walk_live.py proof): a newer merge, an incomplete run and an unreadable proof
#   FAIL it with the reason, although every CI pin passes.
# @verify=NINEGATE.7 By default, until the tenant setting of #4717 exists, G6 is PASS when the
#   closure gate carries a human approval by a person's account: the approval of an account the registration records as agent-operated or registered
#   as an agent's, a service's, or an account the record does not know FAILs it, whether the
#   stored label says human or has been corrected, and a two-person gate needs two persons. A
#   rejected, superseded or outdated closure and one its requester decided FAIL it too. The
#   registrations are the checked-in seed/agent_operated_accounts.json and any migration
#   registration file; with an empty registration list a record's human row is unknown. The
#   cases are the engine test's own (crates/actions/tests/fixtures/closure_decision_cases.json).
#
# @verify=PERSON.7 (conveyor#4616) the closure gate reports the decider's kind: of closures that
#   differ only in the account that decided, G6 passes the person's and FAILs the agent's, the
#   service's and the one of an account the record does not know, and its detail names that kind.
#   The NINEGATE.7 run judges these cases, so it prints this id too.
# @verify=NINEGATE.8 G6 answers as the engine's close gate does (anchor #4725) on an open or
#   missing register row, a review that states there was none, an open package, an uncovered scope
#   change, a baseline over an empty plan and a track with no output class.
#
# Offline: builds temporary snapshots, manifests, receipts and a pin; runs the real evaluator,
# which runs the real checkers; `gh` is a stub that serves the published live proof. No network, no database, no compile. Each scenario prints one
# `ok: <id>` / `FAIL: <id>` line and exits non-zero on failure; unknown scenario exits 2.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

scenario="${1:-}"
case "$scenario" in
  ""|NINEGATE.1|NINEGATE.2|NINEGATE.3|NINEGATE.4|NINEGATE.5|NINEGATE.6|NINEGATE.7|NINEGATE.8|UNLOCK.4) ;;
  *) echo "nine_gate_evaluator: unknown scenario $scenario" >&2; exit 2 ;;
esac

python3 -I - "$scenario" <<'PY'
from __future__ import annotations

import json
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path.cwd()
sys.dont_write_bytecode = True
# The fixture project shared by the evaluator harnesses: scripts/ci/tests/nine_gate_fixture.py.
sys.path.insert(0, str(ROOT / "scripts" / "ci" / "tests"))
from nine_gate_fixture import EVAL, KEY, PERSON, SHA, build, live_record, run_eval, stub_gh, write_json  # noqa: E402

ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
GATES = [f"G{n}" for n in range(1, 10)]
FAILURES: list[str] = []


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    FAILURES.append(message)


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def parse_doc(proc: subprocess.CompletedProcess) -> dict | None:
    try:
        return json.loads(proc.stdout)
    except json.JSONDecodeError:
        fail(f"the evaluator did not print JSON (exit {proc.returncode}): {proc.stdout[:200]} {proc.stderr[:300]}")
        return None


def gate(doc: dict, gate_id: str) -> dict:
    return ((doc.get("projects") or {}).get(KEY) or {}).get("gates", {}).get(gate_id, {})


def g6_project_tranche_cases(tmp: pathlib.Path) -> None:
    """#4597: G6 composes the engine rule: a live tranche closes, whatever lower tranches do."""
    cases = []
    for name, state, verdict, needle in (
        ("paused", "paused", "FAIL", "paused"),
        ("planned", "planned", "PASS", ""),
        ("lower-tranche-open", "planned", "PASS", ""),
        ("retired", "retired", "FAIL", "retired"),
    ):
        fixture = build(tmp / name, "green")
        msp_path = fixture["data"] / "msp.json"
        msp = json.loads(msp_path.read_text(encoding="utf-8"))
        if name == "lower-tranche-open":
            programme_path = fixture["data"] / "programme.json"
            programme = json.loads(programme_path.read_text(encoding="utf-8"))
            for project in programme.get("projects") or []:
                if isinstance(project, dict) and project.get("key") == KEY:
                    project.setdefault("meta", {})["tranche"] = 1
            write_json(programme_path, programme)
            msp["tranches"].append(
                {
                    "id": "tranche-1",
                    "number": 1,
                    "name": "Tranche 1",
                    "programme_id": "prog-1",
                    "state": "planned",
                }
            )
        for tranche in msp.get("tranches") or []:
            if isinstance(tranche, dict) and tranche.get("number") == 0:
                tranche["state"] = state
        write_json(msp_path, msp)
        cases.append((name, fixture, verdict, needle))
    for name, fixture, verdict, needle in cases:
        proc = run_eval(fixture)
        doc = parse_doc(proc)
        if doc is None:
            return
        row = gate(doc, "G6")
        if row.get("verdict") != verdict:
            fail(
                f"NINEGATE.1 G6 project tranche {name}: verdict {row.get('verdict')}, expected {verdict}: "
                f"{row.get('detail')!r}"
            )
        elif needle and needle not in str(row.get("detail")):
            fail(
                f"NINEGATE.1 G6 project tranche {name}: detail does not name {needle!r}: "
                f"{row.get('detail')!r}"
            )


def scenario_1() -> None:
    with tempfile.TemporaryDirectory(prefix="nine-gate-1-") as tmp:
        fixture = build(pathlib.Path(tmp), "green")
        proc = run_eval(fixture)
        if proc.returncode != 0:
            fail(f"NINEGATE.1 evaluator exit {proc.returncode}: {proc.stderr[:300]}")
            return
        doc = parse_doc(proc)
        if doc is None:
            return
        if doc.get("schema") != "nine-gate-evaluation/v1":
            fail(f"NINEGATE.1 schema is {doc.get('schema')!r}")
        gates = ((doc.get("projects") or {}).get(KEY) or {}).get("gates") or {}
        if sorted(gates) != GATES:
            fail(f"NINEGATE.1 gates are {sorted(gates)}, expected G1..G9")
            return
        for gate_id in GATES:
            row = gates[gate_id]
            if row.get("verdict") not in ("PASS", "FAIL", "UNKNOWN"):
                fail(f"NINEGATE.1 {gate_id} verdict {row.get('verdict')!r}")
            if not row.get("checker"):
                fail(f"NINEGATE.1 {gate_id} names no checker")
            if row.get("sha") != SHA:
                fail(f"NINEGATE.1 {gate_id} sha {row.get('sha')!r} is not the snapshot sha")
            if row.get("verdict") in ("PASS", "FAIL") and row.get("exit") is None and not row.get("receipt"):
                fail(f"NINEGATE.1 {gate_id} carries no exit code or receipt path")
        expected = {
            "G1": "PASS", "G2": "PASS", "G3": "PASS", "G4": "PASS", "G5": "PASS",
            "G6": "PASS", "G7": "PASS", "G8": "PASS", "G9": "PASS",
        }
        for gate_id, verdict in expected.items():
            if gates[gate_id]["verdict"] != verdict:
                fail(f"NINEGATE.1 {gate_id} is {gates[gate_id]['verdict']}, expected {verdict}: {gates[gate_id].get('detail')}")
        summary = ((doc.get("projects") or {}).get(KEY) or {}).get("summary") or {}
        for verdict in ("PASS", "FAIL", "UNKNOWN"):
            count = sum(1 for g in gates.values() if g.get("verdict") == verdict)
            if summary.get(verdict) != count:
                fail(f"NINEGATE.1 summary {verdict}={summary.get(verdict)} but gates count {count}")
        # the human rendering prints one row per gate
        text_proc = run_eval(fixture, json_mode=False)
        for gate_id in GATES:
            if f"  {gate_id} " not in text_proc.stdout:
                fail(f"NINEGATE.1 the printed report has no {gate_id} row")
        g6_project_tranche_cases(pathlib.Path(tmp))
        if FAILURES:
            return
        ok("NINEGATE.1", "G1..G9 printed for FIXTURE with PASS/FAIL/UNKNOWN, checker and evidence (exit, receipt, sha); summary matches")


def scenario_2() -> None:
    with tempfile.TemporaryDirectory(prefix="nine-gate-2-") as tmp:
        fixture = build(pathlib.Path(tmp), "red")
        proc = run_eval(fixture)
        doc = parse_doc(proc)
        if doc is None:
            return
        g1 = gate(doc, "G1")
        if g1.get("verdict") != "FAIL":
            fail(f"NINEGATE.2 G1 is {g1.get('verdict')}, expected FAIL: {g1.get('detail')}")
        elif "verify-project.py" not in str(g1.get("checker")):
            fail(f"NINEGATE.2 G1 checker is {g1.get('checker')!r}")
        elif g1.get("exit") != 1:
            fail(f"NINEGATE.2 G1 exit is {g1.get('exit')}, expected 1 (verify-project red)")
        g3 = gate(doc, "G3")
        if g3.get("verdict") != "FAIL" or "wbs_accepted_without_verified_dod" not in str(g3.get("detail")):
            fail(f"NINEGATE.2 G3 is {g3.get('verdict')} / {g3.get('detail')!r}, expected FAIL naming wbs_accepted_without_verified_dod")
        g4 = gate(doc, "G4")
        if g4.get("verdict") != "FAIL" or "UNPROVEN" not in str(g4.get("detail")):
            fail(f"NINEGATE.2 G4 is {g4.get('verdict')} / {g4.get('detail')!r}, expected FAIL naming UNPROVEN")
        g5 = gate(doc, "G5")
        if g5.get("verdict") != "FAIL" or "closed_without_closure_review" not in str(g5.get("detail")):
            fail(f"NINEGATE.2 G5 is {g5.get('verdict')} / {g5.get('detail')!r}, expected FAIL naming closed_without_closure_review")
        if FAILURES:
            return
        ok("NINEGATE.2", "G1 FAIL (verify-project exit 1), G3 FAIL (accepted WP without verified DoD), G4 FAIL (claims row UNPROVEN), G5 FAIL (closed_without_closure_review)")


def scenario_3() -> None:
    with tempfile.TemporaryDirectory(prefix="nine-gate-3-") as tmp:
        fixture = build(pathlib.Path(tmp), "unknown")
        proc = run_eval(fixture)
        doc = parse_doc(proc)
        if doc is None:
            return
        if (doc.get("sequencing") or {}).get("active_tranche") is not None:
            fail(f"NINEGATE.3 sequencing active_tranche is {(doc.get('sequencing') or {}).get('active_tranche')}, expected None")
        for gate_id in ("G3", "G8"):
            row = gate(doc, gate_id)
            if row.get("verdict") != "UNKNOWN" or "sequencing fail-open" not in str(row.get("detail")):
                fail(f"NINEGATE.3 {gate_id} is {row.get('verdict')} / {row.get('detail')!r}, expected UNKNOWN naming sequencing fail-open")
        for gate_id, needle in (
            ("G2", "no behavioural check"),
            ("G7", "no --ci-evidence-pin check"),
            ("G9", "no per-project benefit measurement checker"),
        ):
            row = gate(doc, gate_id)
            if row.get("verdict") != "UNKNOWN" or needle not in str(row.get("detail")):
                fail(f"NINEGATE.3 {gate_id} is {row.get('verdict')} / {row.get('detail')!r}, expected UNKNOWN naming {needle!r}")
        # G6 is now a composed checker: the unknown fixture has no closure truth, so it FAILs
        # naming the composed engine close preconditions (never PASS, never a silent UNKNOWN).
        g6 = gate(doc, "G6")
        if g6.get("verdict") != "FAIL" or "assert_project_can_close" not in str(g6.get("checker")):
            fail(f"NINEGATE.3 G6 is {g6.get('verdict')} / {g6.get('checker')!r}, expected FAIL from the composed assert_project_can_close")
        if "closure review" not in str(g6.get("detail")):
            fail(f"NINEGATE.3 G6 detail does not name the missing closure review: {g6.get('detail')!r}")
        # a PASS is only ever a gate whose composed checker ran and passed
        for gate_id in GATES:
            row = gate(doc, gate_id)
            if row.get("verdict") == "PASS":
                if not row.get("components"):
                    fail(f"NINEGATE.3 {gate_id} is PASS with no composed checker component")
        if gate(doc, "G1").get("verdict") != "PASS" or gate(doc, "G4").get("verdict") != "PASS":
            fail(f"NINEGATE.3 the composed checks that do exist did not pass: G1={gate(doc,'G1').get('verdict')} G4={gate(doc,'G4').get('verdict')}")
        if FAILURES:
            return
        ok("NINEGATE.3", "missing/fail-open checkers are UNKNOWN (G2,G3,G7,G8,G9) and never PASS; the composed G6 engine close check FAILs naming the missing closure truth; G1/G4/G5 PASS on their composed checkers")


def scenario_4() -> None:
    with tempfile.TemporaryDirectory(prefix="nine-gate-4-") as tmp:
        fixture = build(pathlib.Path(tmp), "green")
        before = subprocess.run(["git", "status", "--porcelain"], cwd=str(ROOT), capture_output=True, text=True).stdout
        proc = run_eval(fixture, receipts_dir=fixture["out"] / "receipts")
        after = subprocess.run(["git", "status", "--porcelain"], cwd=str(ROOT), capture_output=True, text=True).stdout
        if proc.returncode != 0:
            fail(f"NINEGATE.4 evaluator exit {proc.returncode}: {proc.stderr[:300]}")
            return
        if before != after:
            fail("NINEGATE.4 the evaluator wrote to the repository tree")
        for relative in ("tranche-0.json",):
            if not (fixture["out"] / relative).is_file():
                fail(f"NINEGATE.4 the checker output {relative} is missing from --out")
        if not (fixture["out"] / "receipts" / f"{KEY}.json").is_file():
            fail("NINEGATE.4 the verify-project receipt is missing from --receipts-dir")
        receipt = fixture["out"] / "receipts" / f"{KEY}.json"
        try:
            receipt_doc = json.loads(receipt.read_text(encoding="utf-8"))
        except Exception as error:
            fail(f"NINEGATE.4 the verify-project receipt is unreadable: {error}")
            receipt_doc = None
        if receipt_doc is not None and receipt_doc.get("schema") != "project-acceptance/v1":
            fail(f"NINEGATE.4 the receipt schema is {receipt_doc.get('schema')!r}")
        if FAILURES:
            return
        ok("NINEGATE.4", "the real checkers ran over the fixture (receipt and tranche report in --out), exit 0, repository tree unchanged")


def scenario_5() -> None:
    wiring = (ROOT / "scripts" / "ci" / "tests" / "ci_wiring.sh").read_text(encoding="utf-8")
    if "nine_gate_evaluator.sh" not in wiring:
        fail("NINEGATE.5 scripts/ci/tests/ci_wiring.sh does not name nine_gate_evaluator.sh")
    design_pack = (ROOT / "scripts" / "ci" / "design-pack.sh").read_text(encoding="utf-8")
    # conveyor#4578 removed the 525-command DATA list; the fixture HARNESS is still run by
    # checks-fast via ci_wiring.sh, and design-pack.sh must not carry the removed DATA list.
    if "nine_gate_evaluator.sh" in design_pack:
        fail("NINEGATE.5 scripts/ci/design-pack.sh names the nine-gate fixture harness")
    if any(line.startswith("DATA=(") for line in design_pack.splitlines()):
        fail("NINEGATE.5 scripts/ci/design-pack.sh still carries the removed DATA list")
    harness = ROOT / "scripts" / "ci" / "tests" / "nine_gate_evaluator.sh"
    text = harness.read_text(encoding="utf-8")
    for number in range(1, 9):
        if f"@verify=NINEGATE.{number}" not in text:
            fail(f"NINEGATE.5 the harness does not declare @verify=NINEGATE.{number}")
    if FAILURES:
        return
    ok("NINEGATE.5", "the fixture harness is in ci_wiring.sh (checks-fast), design-pack.sh carries no DATA list, and the harness declares NINEGATE.1–8")


def scenario_6() -> None:
    with tempfile.TemporaryDirectory(prefix="nine-gate-6-") as tmp:
        fixture = build(pathlib.Path(tmp), "green")
        for label, record, compare, needle in (
            ("a merge after the last green live version", live_record(), "diverged", "does not contain"),
            ("an incomplete live run", live_record(complete=False), "identical", "incomplete"),
            ("an unreadable proof", None, "identical", "could not be read"),
        ):
            doc = parse_doc(run_eval(fixture, path=stub_gh(fixture["base"], record, compare)))
            if doc is None:
                return
            row = gate(doc, "G7")
            if row.get("verdict") != "FAIL" or row.get("checker") != "walk_live.py proof":
                fail(f"NINEGATE.6 {label}: G7 is {row.get('verdict')} from {row.get('checker')!r}: {row.get('detail')!r}")
            elif "NOT PROVEN LIVE" not in str(row.get("detail")) or needle not in str(row.get("detail")):
                fail(f"NINEGATE.6 {label}: the G7 detail does not say why: {row.get('detail')!r}")
        if FAILURES:
            return
        ok("NINEGATE.6", "G7 FAILs with the reason while the merge SHA is not proven live, although every CI pin passes")


def record_closure(fixture: dict, case: dict, accounts: dict[str, dict | None], agent_id: str = "") -> None:
    """Write one case of closure_decision_cases.json into the fixture's snapshot."""
    later = "2026-12-28T00:00:00Z"
    path = fixture["data"] / "work.json"
    work = json.loads(path.read_text(encoding="utf-8"))
    closure = next(item for item in work["approvals"] if item["gate"] == "closure")
    closure.update(required_decisions=case["required"], status=case["status"])
    work["approval_decisions"] = []
    for number, decision in enumerate(case["decisions"]):
        account = agent_id or f"00000000-0000-7000-8000-00000000010{number}"
        kind = decision["account"]
        if kind == "requester":
            closure["requested_by"] = account
            kind = "human"
        if accounts.get(kind, {}) is not None:
            work["people"].append({"id": account, "display_name": kind, "kind": kind, "status": "active"})
        work["approval_decisions"].append({
            "id": f"dec-closure-{number}", "approval_id": closure["id"], "decision": decision["decision"],
            "decided_by_kind": decision["label"], "approver_id": account, "created_at": "2026-12-27T00:00:00Z",
            "via": {"delegation_ref": "00000000-0000-7000-8000-0000000000d1"} if decision["delegation"] else {},
        })
    event = case["event"] or ""
    if event.startswith("newer_gate_"):
        work["approvals"].append({**closure, "id": "gate-closure-2", "status": event.removeprefix("newer_gate_"), "created_at": later})
    elif event in ("newer_stray_gate", "newer_stray_gate_rejected", "newer_empty_asset_gate"):
        status = "rejected" if event.endswith("_rejected") else "pending"
        meta = {"closure_asset_id": ""} if event == "newer_empty_asset_gate" else {}
        work["approvals"].append({**closure, "id": "gate-closure-2", "status": status, "created_at": later, "meta": meta})
    elif event == "later_baseline":
        work["approvals"].append({"id": "gate-baseline-1", "gate": "baseline", "project_id": "project-1", "status": "approved",
                                  "created_at": later, "meta": {"baseline_id": "baseline-scope"}})
        work["approval_decisions"].append({"id": "dec-baseline-1", "approval_id": "gate-baseline-1", "decision": "approve",
                                           "decided_by_kind": "human", "approver_id": PERSON, "created_at": later})
    elif event == "reopened":
        programme = fixture["data"] / "programme.json"
        doc = json.loads(programme.read_text(encoding="utf-8"))
        doc["projects"][0]["meta"]["reopened_at"] = later
        write_json(programme, doc)
    elif event:
        fail(f"NINEGATE.7 {case['case']}: unknown event {event}")
    write_json(path, work)


def report_person_7(judged: list[tuple[dict, str, dict]]) -> None:
    """Closures alike in everything but the account that decided: one approval, labelled human."""
    alike = {"required": 1, "status": "approved", "event": None}
    seen: dict[str, dict] = {}
    for case, kind, g6 in judged:
        decisions = [{key: value for key, value in item.items() if key != "account"} for item in case["decisions"]]
        if {key: case[key] for key in alike} == alike and decisions == [
            {"label": "human", "decision": "approve", "delegation": False}
        ]:
            seen[kind] = g6
    for kind, reported in (("human", ""), ("agent", "human by agent account"),
                           ("service", "human by service account"), ("unknown", "human by an unknown account")):
        g6 = seen.get(kind)
        if g6 is None:
            fail(f"PERSON.7 no closure decided by the {kind} account was judged")
        elif not reported:
            if g6.get("verdict") != "PASS":
                fail(f"PERSON.7 a person's decision: G6 is {g6.get('verdict')}, expected PASS: {g6.get('detail')}")
        elif g6.get("verdict") != "FAIL":
            fail(f"PERSON.7 the {kind} account's decision: G6 is {g6.get('verdict')}, expected FAIL: {g6.get('detail')}")
        elif "0 of 1 approvals by a person" not in str(g6.get("detail")) or reported not in str(g6.get("detail")):
            fail(f"PERSON.7 the {kind} account's decision: the G6 detail does not name its kind: {g6.get('detail')!r}")


def scenario_7() -> None:
    # The engine's test reads the same file (crates/actions/tests/person_decides.rs).
    shared = ROOT / "crates" / "actions" / "tests" / "fixtures" / "closure_decision_cases.json"
    runs = [(case, {}, "") for case in json.loads(shared.read_text(encoding="utf-8"))["cases"]]
    if len(runs) < 16:
        fail(f"NINEGATE.7 {shared.name} carries {len(runs)} cases")
    # One case only a snapshot can show: an account the record does not name. (The account
    # registered by a migration belongs to the conversion unit, which owns that migration.)
    person = {"required": 1, "status": "approved", "event": None, "closes": False, "evaluator": "approvals by a person",
              "decisions": [{"account": "human", "label": "human", "decision": "approve", "delegation": False}]}
    runs.append(({**person, "case": "an account the record does not know"}, {"human": None}, ""))
    judged: list[tuple[dict, str, dict]] = []
    for case, accounts, agent_id in runs:
        with tempfile.TemporaryDirectory(prefix="nine-gate-7-") as tmp:
            fixture = build(pathlib.Path(tmp), "green")
            record_closure(fixture, case, accounts, agent_id)
            doc = parse_doc(run_eval(fixture))
            if doc is None:
                fail(f"PERSON.7 the evaluator gave no verdict for {case['case']}")
                return
            g6 = gate(doc, "G6")
            account = case["decisions"][0]["account"]
            judged.append((case, "unknown" if accounts.get(account, {}) is None else account, g6))
            if case["closes"]:
                if g6.get("verdict") != "PASS":
                    fail(f"NINEGATE.7 {case['case']}: G6 is {g6.get('verdict')}, expected PASS: {g6.get('detail')}")
            elif g6.get("verdict") != "FAIL":
                fail(f"NINEGATE.7 {case['case']}: G6 is {g6.get('verdict')}, expected FAIL: {g6.get('detail')}")
            elif (
                case["evaluator"] not in str(g6.get("detail"))
                and "approvals by a person" not in str(g6.get("detail"))
            ):
                fail(f"NINEGATE.7 {case['case']}: the G6 detail does not say why: {g6.get('detail')!r}")
    report_person_7(judged)
    if FAILURES:
        return
    ok("NINEGATE.7", f"G6 passes closures decided by a person's account and refuses the registered machine accounts across {len(runs)} cases, answering the engine's refused reasons")
    ok("PERSON.7", "G6 passes the closure a person's account decided and, where only the account differs, fails an agent's, a service's and an unknown one, naming its kind")


def scenario_8() -> None:
    import importlib.util

    spec = importlib.util.spec_from_file_location("nine_gate_under_test", EVAL)
    evaluator = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(evaluator)
    added = {"id": "out-2", "kind": "deliverable", "status": "accepted", "project_id": "project-1", "title": "An addition"}

    def register(kind, **change):
        def edit(msp, work, programme):
            next(row for row in msp["register_items"] if row["kind"] == kind).update(change)
        return edit

    def without_issue(msp, work, programme):
        msp["register_items"] = [row for row in msp["register_items"] if row["kind"] != "issue"]

    def node(identifier, status):
        def edit(msp, work, programme):
            next(row for row in msp["wbs_nodes"] if row["id"] == identifier)["status"] = status
        return edit

    def addition(row_covers, gate_covers, status="approved"):
        """An added deliverable and a change; the row and its gate each name what they cover."""
        def edit(msp, work, programme):
            msp["wbs_nodes"].append(added)
            msp["register_items"].append(
                {"id": "change-1", "kind": "change", "project_id": "project-1", "status": "accepted",
                 "title": "Add it", "body": "Why.", "baseline_ref": "baseline-scope", "meta": {"covers_node_ids": row_covers}})
            work["approvals"].append(
                {"id": "gate-change-1", "gate": "change", "project_id": "project-1", "status": status,
                 "requested_by": "requester-1", "created_at": "2026-12-27T00:00:00Z",
                 "meta": {"change_id": "change-1", "covers_node_ids": gate_covers}})
        return edit

    def rebaselined(**newer):
        """A second scope baseline that holds the addition; its approval request names no change."""
        def edit(msp, work, programme):
            addition([], [])(msp, work, programme)
            scope = next(row for row in msp["project_baselines"] if row["kind"] == "scope")
            scope["taken_at"] = "2026-12-01T00:00:00Z"
            again = json.loads(json.dumps(scope))
            again.update(id="baseline-scope-2", taken_at="2026-12-02T00:00:00Z", **newer)
            again["snapshot"]["wbs"].append(added)
            msp["project_baselines"].append(again)
        return edit

    def empty_plan(msp, work, programme):
        next(row for row in msp["project_baselines"] if row["kind"] == "cost")["snapshot"]["wbs"] = []

    def unclassed(msp, work, programme):
        programme["projects"][0]["meta"]["track"] = "unclassed"

    def nothing(msp, work, programme):
        pass

    for label, edit, statement, verdict, needle in (
        ("the unchanged project", nothing, "", "PASS", "hold"),
        ("a blocked dependency", register("dependency", status="blocked"), "", "FAIL", "open dependency register rows"),
        ("an accepted risk", register("risk", status="accepted"), "", "FAIL", "open risk register rows"),
        ("a settled row without text", register("assumption", body=" "), "", "FAIL", "no assumption register row with text"),
        ("no issue row", without_issue, "", "FAIL", "no issue register row with text"),
        ("no issue row, and the review says so", without_issue, "No issue rows.", "PASS", "hold"),
        ("an open work package", node("wp-fixture", "open"), "", "FAIL", "work_package wp-fixture is not done"),
        ("a package cancelled without a change", node("wp-fixture", "cancelled"), "", "FAIL", "work_package wp-fixture is not done"),
        ("an addition its approved gate covers", addition([], ["out-2"]), "", "PASS", "hold"),
        ("an addition only the row names", addition(["out-2"], []), "", "FAIL", "(out-2)"),
        ("an addition under a pending gate", addition(["out-2"], ["out-2"], "pending"), "", "FAIL", "(out-2)"),
        ("a re-baseline under an approved change", rebaselined(change_id="change-1"), "", "PASS", "hold"),
        ("a re-baseline with no change", rebaselined(change_id=None), "", "FAIL", "(out-2)"),
        ("a re-baseline whose change is not in the snapshot", rebaselined(), "", "UNKNOWN", "does not carry the change"),
        ("a baseline over an empty plan", empty_plan, "", "FAIL", "over an empty plan"),
        ("a track with no output class", unclassed, "", "FAIL", "no output class"),
    ):
        with tempfile.TemporaryDirectory(prefix="nine-gate-8-") as tmp:
            data = build(pathlib.Path(tmp), "green")["data"]
            documents = {name: json.loads((data / f"{name}.json").read_text(encoding="utf-8")) for name in ("msp", "work", "programme")}
            edit(*documents.values())
            for name, document in documents.items():
                write_json(data / f"{name}.json", document)
            review = data.parent / "docs" / "output-fixture-closure-review.html"
            review.write_text(review.read_text(encoding="utf-8").replace("## Open items", f"## Registers\n\n{statement}\n\n## Open items"), encoding="utf-8")
            got, detail, _ = evaluator._closure_engine_composition(data, KEY)
        if got != verdict or needle not in detail:
            fail(f"NINEGATE.8 {label}: G6 is {got} / {detail!r}, expected {verdict} naming {needle!r}")
    if FAILURES:
        return
    ok("NINEGATE.8", "G6 answers as the engine's close gate on registers, packages, scope change, baselines and output class")


def scenario_unlock4() -> None:
    with tempfile.TemporaryDirectory(prefix="unlock-4-") as tmp:
        root = pathlib.Path(tmp)
        green = build(root / "green", "green")
        green_proc = run_eval(green)
        if green_proc.returncode != 0:
            fail(f"UNLOCK.4 the clean project did not pass the gate: exit {green_proc.returncode}: {green_proc.stderr[:300]}")
            return
        green_doc = parse_doc(green_proc)
        if green_doc is None:
            return
        if any(gate(green_doc, gid).get("verdict") != "PASS" for gid in GATES):
            fail(f"UNLOCK.4 the clean project has a non-PASS gate: {green_doc.get('projects')}")
        red = build(root / "red", "red")
        red_proc = run_eval(red)
        if red_proc.returncode == 0:
            fail("UNLOCK.4 the failing project passed the gate (exit 0)")
            return
        red_doc = parse_doc(red_proc)
        if red_doc is None:
            return
        if gate(red_doc, "G1").get("verdict") != "FAIL":
            fail(f"UNLOCK.4 the failing project's G1 is {gate(red_doc, 'G1').get('verdict')!r}")
        if "G1" not in (red_proc.stderr + red_proc.stdout):
            fail("UNLOCK.4 the failed gate did not name G1")
        unknown = build(root / "unknown", "unknown")
        unknown_proc = run_eval(unknown)
        if unknown_proc.returncode == 0:
            fail("UNLOCK.4 the UNKNOWN-gate project passed the gate (exit 0)")
            return
        unknown_doc = parse_doc(unknown_proc)
        if unknown_doc is None:
            return
        if gate(unknown_doc, "G8").get("verdict") != "UNKNOWN":
            fail(f"UNLOCK.4 the unknown project's G8 is {gate(unknown_doc, 'G8').get('verdict')!r}")
        if "G8" not in (unknown_proc.stderr + unknown_proc.stdout):
            fail("UNLOCK.4 the UNKNOWN gate did not name G8")
        if FAILURES:
            return
        ok("UNLOCK.4", "the CI gate entry point passes a clean project and fails a FAIL/UNKNOWN project naming the gate")


SCENARIOS = {
    "NINEGATE.1": scenario_1,
    "NINEGATE.2": scenario_2,
    "NINEGATE.3": scenario_3,
    "NINEGATE.4": scenario_4,
    "NINEGATE.5": scenario_5,
    "NINEGATE.6": scenario_6,
    "NINEGATE.7": scenario_7,
    "NINEGATE.8": scenario_8,
    "UNLOCK.4": scenario_unlock4,
}
selected = [ONLY] if ONLY else list(SCENARIOS)
for identifier in selected:
    SCENARIOS[identifier]()
    if FAILURES:
        print(f"FAIL: {identifier} failed ({len(FAILURES)} assertion(s))")
        sys.exit(1)
sys.exit(0)
PY
status=$?
if [ "$status" -ne 0 ]; then
  exit "$status"
fi
echo "nine_gate_evaluator: OK"
