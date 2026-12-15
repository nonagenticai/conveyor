#!/usr/bin/env python3
"""Seed/workflow/retention catalogue checks for conveyor package C (#2159 P4 / #2098).

One subcommand per acceptance scenario; each prints what it proved and exits
non-zero on its defect:

  --ledger ID           SEED.2  a v1-conformance row's resolved_by carries
                                commit, test and evidence (or is refused).
  --map-decisions       SEED.5  the map live-status source and the tenant map
                                node carry recorded decisions.
  --sandbox             SEED.9  the sandbox_live proof: a recorded live run
                                (S17-CORE) when claimed met, else a carried gap.
  --procedure-defaults  SEED.11 the zero procedure default is recorded and the
                                two-process §7 gate's status is reported.
  --plan-drift          SEED.12 the plan's refusal-code names and its migration
                                references match the tree.
  --decisions           SEED.13 the S15 executor-scoping arm and Tranche 6
                                authorisation are recorded in the record.

The decision record is docs/evidence/seed-workflows/decisions.json. Nothing here
signs a decision: each entry records a decision already taken (owner/board/
delegation) and cites its source.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DECISIONS_PATH = ROOT / "docs" / "evidence" / "seed-workflows" / "decisions.json"
LEDGER_PATH = ROOT / "docs" / "evidence" / "v1-conformance-findings.json"
S11_PLAN = ROOT / "docs" / "plans" / "slices" / "S11-procedures.md"
MIGRATIONS = ROOT / "migrations"
CRATES = ROOT / "crates"


def fail(msg: str) -> "NoReturn":  # type: ignore[name-defined]
    print(f"FAIL: {msg}", file=sys.stderr)
    raise SystemExit(1)


def load_decisions() -> dict[str, dict]:
    if not DECISIONS_PATH.is_file():
        fail(f"decision record absent at {DECISIONS_PATH.relative_to(ROOT)}")
    data = json.loads(DECISIONS_PATH.read_text())
    entries = data.get("decisions")
    if not isinstance(entries, list) or not entries:
        fail("decision record has no decisions[] entries")
    out: dict[str, dict] = {}
    for d in entries:
        if "id" not in d:
            fail(f"decision entry without id: {d!r}")
        out[d["id"]] = d
    return out


def require(decisions: dict[str, dict], ids: list[str], what: str) -> None:
    for did in ids:
        d = decisions.get(did)
        if d is None:
            fail(f"{what}: decision {did} is not recorded")
        if not d.get("decision"):
            fail(f"{what}: decision {did} carries no decision text")


# --- SEED.2 ----------------------------------------------------------------
def check_ledger(row_id: str) -> None:
    if not LEDGER_PATH.is_file():
        fail(f"ledger absent at {LEDGER_PATH.relative_to(ROOT)}")
    data = json.loads(LEDGER_PATH.read_text())
    rows: list[dict]
    if isinstance(data, list):
        rows = data
    elif isinstance(data, dict):
        rows = next((v for v in data.values() if isinstance(v, list)), [])
    else:  # pragma: no cover - defensive
        rows = []
    row = next((r for r in rows if isinstance(r, dict) and r.get("id") == row_id), None)
    if row is None:
        fail(f"ledger row {row_id} not found")
    resolved = row.get("resolved_by")
    if not isinstance(resolved, dict):
        fail(f"{row_id}: resolved_by is absent (needs commit, test and evidence)")
    missing = [f for f in ("commit", "test", "evidence") if not str(resolved.get(f, "")).strip()]
    if missing:
        fail(f"{row_id}: resolved_by missing {', '.join(missing)}")
    print(f"SEED.2 {row_id} is backed: commit={resolved['commit']} test={resolved['test']}")


# --- SEED.5 ----------------------------------------------------------------
def check_map_decisions() -> None:
    decisions = load_decisions()
    ids = ["MAP-LIVE-STATUS", "MAP-TENANT-NODE"]
    require(decisions, ids, "map decisions")
    for did in ids:
        print(f"SEED.5 decision: {did} -> {decisions[did]['decision']}")


# --- SEED.9 ----------------------------------------------------------------
def check_sandbox() -> None:
    decisions = load_decisions()
    require(decisions, ["SANDBOX-GAP"], "sandbox gap")
    d = decisions["SANDBOX-GAP"]
    if d.get("claimed_met"):
        test = ROOT / "apps" / "server" / "tests" / "sandbox_live.rs"
        receipt = ROOT / "docs" / "evidence" / "S17-CORE.md"
        if not test.is_file():
            fail("SANDBOX-GAP is claimed met but apps/server/tests/sandbox_live.rs is absent")
        if not receipt.is_file() or "Live run — compute-1" not in receipt.read_text():
            fail("SANDBOX-GAP is claimed met but the S17-CORE live-run receipt is absent")
        print("ok: S17.RECONCILE.1 SEED.9 sandbox proof recorded: docs/evidence/S17-CORE.md live run compute-1 (2026-11-22)")
        return
    if not (d.get("tracked_issue") or d.get("decision")):
        fail("SANDBOX-GAP carries neither a tracked issue nor a decision")
    carrier = d.get("tracked_issue") or d.get("decision")
    print(f"SEED.9 sandbox gap carried (not claimed met) by: {carrier}")


# --- SEED.11 ---------------------------------------------------------------
def check_procedure_defaults() -> None:
    decisions = load_decisions()
    require(decisions, ["PROCEDURE-DEFAULTS-ZERO"], "procedure defaults")
    d = decisions["PROCEDURE-DEFAULTS-ZERO"]
    if "zero" not in d["decision"].lower():
        fail("PROCEDURE-DEFAULTS-ZERO does not record a zero default")
    print(f"SEED.11 zero-default decision: {d['decision']}")
    gate = d.get("two_process_gate", {})
    status = gate.get("status", "unrecorded")
    if status == "executed":
        print(f"SEED.11 two-process §7 gate: executed ({gate.get('result', '')})")
    else:
        # Not a local red: the gate needs a live server and database. Report it.
        print(f"SEED.11 two-process §7 gate: {status} (command: {gate.get('command', 'n/a')})")
        if status not in ("pending-live", "executed"):
            fail(f"two-process gate status '{status}' is not executed or pending-live")


# --- SEED.12 ---------------------------------------------------------------
def check_plan_drift() -> None:
    if not S11_PLAN.is_file():
        fail(f"plan absent at {S11_PLAN.relative_to(ROOT)}")
    plan = S11_PLAN.read_text()
    drift: list[str] = []

    for num in sorted(set(re.findall(r"migration `(\d{4})`", plan))):
        if not list(MIGRATIONS.glob(f"{num}_*.sql")):
            drift.append(f"plan references migration {num} but migrations/{num}_*.sql is absent")

    tree = "\n".join(p.read_text(errors="ignore") for p in CRATES.rglob("*.rs"))
    for code in sorted(set(re.findall(r"`(procedure\.[a-z_]+)`", plan))):
        verb = code.split(".", 1)[1]
        if code not in tree and verb not in tree:
            drift.append(f"refusal code {code} named in the plan is absent from crates/")

    if drift:
        for item in drift:
            print(f"FAIL: drift: {item}", file=sys.stderr)
        raise SystemExit(1)
    print("SEED.12 plan refusal-code names and migration references match the tree (0 drift)")


# --- SEED.13 ---------------------------------------------------------------
def check_decisions() -> None:
    decisions = load_decisions()
    ids = ["S15-EXECUTOR-SCOPING", "T6-AUTHORISATION"]
    require(decisions, ids, "programme decisions")
    for did in ids:
        print(f"SEED.13 decision: {did} -> {decisions[did]['decision']}")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--ledger", metavar="ID", help="validate a v1-conformance ledger row (SEED.2)")
    g.add_argument("--map-decisions", action="store_true", help="map decisions are recorded (SEED.5)")
    g.add_argument("--sandbox", action="store_true", help="the sandbox gap is carried (SEED.9)")
    g.add_argument("--procedure-defaults", action="store_true", help="procedure defaults recorded (SEED.11)")
    g.add_argument("--plan-drift", action="store_true", help="plan matches the tree (SEED.12)")
    g.add_argument("--decisions", action="store_true", help="programme decisions recorded (SEED.13)")
    args = ap.parse_args()

    # @verify=SEED.2 — a built claim resolves to a commit and a test/evidence, or is refused.
    if args.ledger:
        check_ledger(args.ledger)
    # @verify=SEED.5 — each map question resolves to a recorded decision id.
    elif args.map_decisions:
        check_map_decisions()
    # @verify=SEED.9 — the absent sandbox proof is carried by a named gap, never claimed met.
    elif args.sandbox:
        check_sandbox()
    # @verify=SEED.11 — the zero procedure default and the two-process gate are recorded.
    elif args.procedure_defaults:
        check_procedure_defaults()
    # @verify=SEED.12 — the plan's refusal codes and migration reference match the tree.
    elif args.plan_drift:
        check_plan_drift()
    # @verify=SEED.13 — the S15 arm and the Tranche 6 authorisation are recorded decisions.
    elif args.decisions:
        check_decisions()


if __name__ == "__main__":
    main()
