#!/usr/bin/env python3
"""nine_gate_evaluator.py — the G1–G9 nine-gate evaluator (close plan B8).

Reports, for every project in the design snapshot (or one `--project KEY`), the nine gates of the
first-close plan (§2 "The nine-gate done standard") as PASS / FAIL / UNKNOWN with the evidence
that decided each one: the checker, its exit code, the receipt/report path and the snapshot sha.

The evaluator COMPOSES the existing checkers and never duplicates their rules:

  G1  scope baseline approved               verify-project.py (`project_baseline`, `scope_coverage`)
  G2  acceptance manifest green behavioural verify-project.py (`scope_coverage`/`scenario_runs`/
                                             `live_probe` + behavioural manifest findings)
  G3  work package accepted, verified DoD   audit-programme-conformance.py
                                             (`wbs_accepted_without_verified_dod`, gated on sequencing)
  G4  claims PROVEN                         docs/evidence/claims.json row `project:<KEY>`
                                             (+ verify-claims.py --check when the ledger is the repo one)
  G5  conformance clean                     audit-programme-conformance.py (P0/P1 gaps for the project)
  G6  closure truth                         verify-project.py closure rows + closure-open-items.py
                                             + the composed engine close check (programme.rs
                                             assert_project_can_close and the #4295 open-card/open-run rule)
  G7  merge-SHA CI                          verify-project.py --ci-evidence-pin with --merge-sha
                                             + walk_live.py proof (the merge SHA is contained in a
                                             live version with a complete green live run)
  G8  order                                 sequencing.py + issue_contract.active_tranche +
                                             check-tranche-exit.py
  G9  benefit measurement                   verify-project.py `benefit_baseline` (when declared)

A gate whose checker is missing or fail-open is UNKNOWN, never PASS: no unique authorised active
tranche (G3/G8), no per-project benefit measurement checker (G9), no ci-evidence-pin check in the
manifest (G7), no behavioural check in the manifest (G2), the snapshot lacks the data the engine close
composition reads (G6). The evaluator is read-only on the repository: the audit report, the tranche
report and the freshly-run receipts go to `--out` (default a temporary directory) and the
repository's committed receipts are read, never rewritten.

Usage:
    python3 scripts/ci/nine_gate_evaluator.py --project T0
    python3 scripts/ci/nine_gate_evaluator.py --project T0 --json
    python3 scripts/ci/nine_gate_evaluator.py --snapshot DIR --evidence-dir DIR \
        --manifest-dir DIR --claims-ledger PATH --out DIR --json

Exit: 0 the report was produced (whatever the gate verdicts); 2 usage or unreadable snapshot.
"""

from __future__ import annotations

import argparse
import json
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
REPO = "nonagenticai/conveyor"
SCHEMA = "nine-gate-evaluation/v1"
PASS, FAIL, UNKNOWN = "PASS", "FAIL", "UNKNOWN"
GATES = ("G1", "G2", "G3", "G4", "G5", "G6", "G7", "G8", "G9")
GATE_NAMES = {
    "G1": "scope baseline approved",
    "G2": "acceptance manifest green behavioural",
    "G3": "work package accepted with verified DoD",
    "G4": "claims PROVEN",
    "G5": "conformance clean",
    "G6": "closure truth",
    "G7": "merge-SHA CI",
    "G8": "order",
    "G9": "benefit measurement",
}
BEHAVIOURAL_CHECKS = frozenset({"scope_coverage", "scenario_runs", "live_probe"})
BEHAVIOURAL_FINDINGS = frozenset({"not-behavioural", "paperwork", "evidence-class"})
CLOSURE_CHECKS = frozenset({"closure_gate", "review", "closure_outputs"})
SEVERITIES = ("P0", "P1")


def _tail(text: str, limit: int = 400) -> str:
    text = (text or "").strip()
    return text if len(text) <= limit else text[-limit:]


def _run(argv: list[str], timeout: int = 900) -> dict[str, Any]:
    try:
        proc = subprocess.run(
            argv,
            cwd=str(ROOT),
            capture_output=True,
            text=True,
            timeout=timeout,
        )
        return {
            "argv": argv,
            "exit": proc.returncode,
            "stdout": _tail(proc.stdout),
            "stderr": _tail(proc.stderr),
        }
    except subprocess.TimeoutExpired:
        return {"argv": argv, "exit": 124, "stdout": "", "stderr": f"timed out after {timeout}s"}
    except OSError as error:
        return {"argv": argv, "exit": 127, "stdout": "", "stderr": str(error)}


def _load_json(path: Path) -> tuple[Any, str | None]:
    try:
        return json.loads(path.read_text(encoding="utf-8")), None
    except OSError as error:
        return None, f"{path}: {error}"
    except json.JSONDecodeError as error:
        return None, f"{path}: invalid JSON at line {error.lineno}: {error.msg}"


def _display(path: Path) -> str:
    try:
        return str(path.resolve().relative_to(ROOT))
    except ValueError:
        return str(path)


def _gate(
    verdict: str,
    checker: str,
    *,
    exit_code: int | None = None,
    receipt: str | None = None,
    sha: str | None = None,
    detail: str = "",
    components: list[dict[str, Any]] | None = None,
) -> dict[str, Any]:
    return {
        "name": GATE_NAMES.get("", ""),
        "verdict": verdict,
        "checker": checker,
        "exit": exit_code,
        "receipt": receipt,
        "sha": sha,
        "detail": detail,
        "components": components or [],
    }


def _comp(checker: str, exit_code: int | None, path: str | None, detail: str) -> dict[str, Any]:
    return {"checker": checker, "exit": exit_code, "path": path, "detail": detail}


def _rows(receipt: Any, *, checks: frozenset[str] | None = None,
          ids: frozenset[str] | None = None) -> list[dict[str, Any]]:
    found: list[dict[str, Any]] = []
    for row in (receipt or {}).get("checks") or []:
        if not isinstance(row, dict):
            continue
        if checks is not None and row.get("check") in checks:
            found.append(row)
        elif ids is not None and row.get("id") in ids:
            found.append(row)
    return found


def _failing(rows: list[dict[str, Any]]) -> list[dict[str, Any]]:
    return [row for row in rows if str(row.get("result") or "").lower() != "pass"]


def _row_label(row: dict[str, Any]) -> str:
    label = row.get("id") or row.get("check") or "?"
    detail = _tail(str(row.get("detail") or ""), 160)
    return f"{label}: {detail}" if detail else str(label)


def _subject_matches(gap: dict[str, Any], key: str) -> bool:
    subject = str(gap.get("subject") or "")
    return subject == key or subject.startswith(key + ":")


def _project_tranche(project: dict[str, Any], tranche_by_id: dict[str, int]) -> int | None:
    meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
    for value in (meta.get("tranche"), project.get("tranche")):
        if value is None:
            continue
        try:
            return int(value)
        except (TypeError, ValueError):
            continue
    if project.get("tranche_id") is not None:
        return tranche_by_id.get(str(project.get("tranche_id")))
    return None


def _manifest_checks(manifest: dict[str, Any] | None) -> list[dict[str, Any]]:
    checks = (manifest or {}).get("check")
    return [row for row in checks if isinstance(row, dict)] if isinstance(checks, list) else []


def _pin_invocations(manifest: dict[str, Any] | None, key: str) -> list[dict[str, Any]]:
    """Every manifest command check that consults `verify-project.py --ci-evidence-pin`."""
    found: list[dict[str, Any]] = []
    for check in _manifest_checks(manifest):
        command = str(check.get("command") or "")
        if "--ci-evidence-pin" not in command:
            continue
        try:
            tokens = shlex.split(command)
        except ValueError:
            tokens = command.split()
        entry: dict[str, Any] = {"id": check.get("id"), "filters": [], "check_id": None, "key": None}
        index = 0
        while index < len(tokens):
            token = tokens[index]
            if token == "--ci-evidence-pin" and index + 1 < len(tokens):
                entry["key"] = tokens[index + 1]
                index += 2
                continue
            if token == "--filter" and index + 1 < len(tokens):
                entry["filters"].append(tokens[index + 1])
                index += 2
                continue
            if token == "--check-id" and index + 1 < len(tokens):
                entry["check_id"] = tokens[index + 1]
                index += 2
                continue
            index += 1
        if entry["key"] == key:
            found.append(entry)
    return found


def _load_sequencing(snapshot: Path, programme: dict[str, Any], msp: dict[str, Any]):
    """(active_tranche, reason) through the same loader the audit and the issue contract read."""
    sys.path.insert(0, str(ROOT / "scripts" / "ci"))
    try:
        import issue_contract  # type: ignore
        import sequencing  # type: ignore
    except Exception as error:  # pragma: no cover - an unimportable loader is a named UNKNOWN
        return None, f"sequencing loader unavailable: {error}"
    table, table_error = sequencing.normalize_table(msp, programme, source=str(snapshot))
    if table is None:
        return None, f"sequencing table unreadable: {table_error}"
    try:
        active, reason = issue_contract.active_tranche(table)
    except Exception as error:
        return None, f"active_tranche failed: {error}"
    if active is None:
        text = str(reason or "no unique authorised active tranche")
        if text.startswith("sequencing fail-open:"):
            text = text[len("sequencing fail-open:"):].strip()
        return None, text
    return int(active), ""


_VERIFY_PROJECT_MODULE = None


def _load_verify_project():
    """Load `scripts/verify-project.py` by path once (Snapshot, checks, rework register)."""
    global _VERIFY_PROJECT_MODULE
    if _VERIFY_PROJECT_MODULE is not None:
        return _VERIFY_PROJECT_MODULE
    import importlib.util

    path = ROOT / "scripts" / "verify-project.py"
    spec = importlib.util.spec_from_file_location("nine_gate_verify_project", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    _VERIFY_PROJECT_MODULE = module
    return module


def _register_row_is_live(row: dict[str, Any]) -> bool:
    """The engine's `register_row_is_live` (crates/actions/src/programme.rs)."""
    status = str(row.get("status") or "").strip().lower()
    if status in ("archived", "closed", "cancelled", "retired"):
        return False
    kind = str(row.get("kind") or "")
    if kind == "risk":
        return status in ("open", "assessed", "mitigating", "accepted")
    if kind == "issue":
        return status == "open"
    return bool(status)


def _closure_engine_composition(
    snapshot: Path, key: str, receipt: dict[str, Any] | None = None
) -> tuple[str, str, list[dict[str, Any]]]:
    """Compose the engine close refusal (`assert_project_can_close` + #4295) from the snapshot.

    Read-only: reads the snapshot's own rows (programme.json, work.json, msp.json,
    architecture.json, artefacts.json and the published outputs index) and evaluates the
    preconditions the engine checks before `projects.close`:

    * the declared closure outputs are published;
    * every published closure review carries no open item (a missing `## Open items` section
      refuses);
    * the latest closure gate is approved by a distinct approver, carries a human approval
      decision, names an approved closure asset whose owner is not the approver, and (programme
      project) cites a published standing delegation;
    * the project's tranche is authorised or closed;
    * the charter gate is approved; the scope, schedule and cost baselines are approved; a
      deliverable is accepted; the four running registers (risk, issue, assumption, dependency)
      are live (an archived or folded project is exempt from the v1-p83-6 plan-completeness set);
    * a live board-approved delivery contract, its Phase-G compliance review (or an active
      waiver), and the receipt's composed mandatory-artefact / open-P0 / rework rows when the
      manifest declares them;
    * no open card (non-archived card in a lane whose kind is not done/archive, minus the
      project's own start card) and no live run (queued, running, waiting_approval).

    Returns (verdict, detail, components): PASS when every composed precondition holds, FAIL
    naming each failed precondition, UNKNOWN when the snapshot lacks the data to evaluate them.
    """
    data = Path(snapshot)
    needed = ("programme.json", "work.json", "msp.json", "architecture.json", "artefacts.json")
    missing = [name for name in needed if not (data / name).is_file()]
    if missing:
        return (
            UNKNOWN,
            f"the snapshot lacks {', '.join(missing)}; the engine close preconditions cannot be composed",
            [],
        )
    try:
        vp = _load_verify_project()
        snap = vp.Snapshot(data)
        ct = vp.load_claim_truth()
    except Exception as error:  # noqa: BLE001 — an unloadable verifier is UNKNOWN, never PASS
        return UNKNOWN, f"verify-project/claim_truth could not be loaded: {error}", []
    row = snap.projects.get(key)
    if not isinstance(row, dict):
        return FAIL, f"the snapshot has no project row {key}", []
    project_id = str(row.get("id") or "")
    meta = row.get("meta") if isinstance(row.get("meta"), dict) else {}
    work = snap.work if isinstance(snap.work, dict) else {}
    approvals = [a for a in (work.get("approvals") or []) if isinstance(a, dict)]
    decisions = [d for d in (work.get("approval_decisions") or []) if isinstance(d, dict)]
    msp = snap.msp if isinstance(snap.msp, dict) else {}
    problems: list[str] = []

    # 1. closure outputs published
    declared_outputs = meta.get("closure_outputs") or []
    if isinstance(declared_outputs, list) and declared_outputs:
        unpublished = sorted(
            str(c) for c in declared_outputs if not snap.published(project_id, str(c))
        )
        if unpublished:
            problems.append("closure outputs not published: " + ", ".join(unpublished))

    # 2. the published closure reviews carry no open item
    root = data.parents[2] if len(data.parents) > 2 else data.parent
    reviews = ct.load_closure_reviews(root, key, project_id)
    review_problem = ct.closure_review_problem(reviews)
    if review_problem:
        problems.append(review_problem)
    for review in reviews:
        if not review.get("published"):
            continue
        source = review.get("html")
        if not isinstance(source, str):
            continue
        items = ct.closure_review_open_items(source)
        if items:
            text = f"closure review {review.get('id')} lists an open item: {items[0]}"
            if text not in problems:
                problems.append(text)

    # 3. closure gate: distinct approver, human decision, approved closure asset, delegation
    gate = ct.closure_gate_result(project_id, approvals, decisions)
    if not gate.ok:
        problems.append(gate.problem or "no approved closure gate for the project")
    else:
        gate_id = str(gate.gate_id or "")
        gate_row = snap.approval_by_id(gate_id) or {}
        gate_meta = gate_row.get("meta") if isinstance(gate_row.get("meta"), dict) else {}
        gate_decisions = snap.decisions(gate_id)
        human = any(
            str(d.get("decision") or "").lower() == "approve"
            and str(d.get("decided_by_kind") or "") == "human"
            for d in gate_decisions
        )
        if not human:
            kinds = sorted(
                {str(d.get("decided_by_kind") or "unknown") for d in gate_decisions}
            ) or ["none"]
            problems.append(
                f"the closure gate {gate_id} carries no human approval decision "
                f"(decisions recorded: {', '.join(kinds)})"
            )
        asset_id = str(gate_meta.get("closure_asset_id") or "")
        assets = snap.artefacts.get("governed_assets") if isinstance(snap.artefacts, dict) else []
        asset = (
            next(
                (
                    a
                    for a in (assets or [])
                    if isinstance(a, dict) and str(a.get("id")) == asset_id
                ),
                None,
            )
            if asset_id
            else None
        )
        if asset is None:
            problems.append("the closure gate names no closure asset in the snapshot")
        else:
            if str(asset.get("status") or "") != "approved":
                problems.append(
                    f"the closure asset {asset_id} is {asset.get('status') or 'unknown'}, not approved"
                )
            approver = str(gate.approver_id or "")
            if approver and str(asset.get("owner_user_id") or "") == approver:
                problems.append("the closure author approved their own closure")
        if row.get("programme_id"):
            delegation = str(gate_meta.get("delegation_ref") or "")
            if not delegation:
                problems.append("the closure gate cites no standing delegation (delegation_ref)")
            elif not snap.published_id(delegation):
                problems.append(
                    f"the closure gate's delegation_ref {delegation} is not a published output"
                )

    # 4. the project's tranche is authorised (or closed)
    if row.get("programme_id"):
        number = meta.get("tranche")
        tranches = {
            t.get("number"): t for t in (msp.get("tranches") or []) if isinstance(t, dict)
        }
        state = str((tranches.get(number) or {}).get("state") or "")
        if state not in ("closed", "authorised", "in_review"):
            problems.append(
                f"the project's tranche {number} is {state or 'absent'}; the close requires "
                "an authorised or closed tranche"
            )

    # 5. charter gate approved
    charter = [
        a
        for a in approvals
        if str(a.get("project_id")) == project_id
        and str(a.get("gate")) == "charter"
        and str(a.get("status")) == "approved"
    ]
    if not charter:
        problems.append("the project has no approved charter gate")

    # 6-8. baselines, accepted deliverable, registers
    baselines = [
        b
        for b in (msp.get("project_baselines") or [])
        if isinstance(b, dict) and str(b.get("project_id")) == project_id
    ]

    def approved_baseline(kind: str) -> bool:
        return any(str(b.get("kind")) == kind and b.get("approved_by") for b in baselines)

    if not approved_baseline("scope"):
        problems.append("the project has no approved scope baseline")
    exempt = str(meta.get("measured_status") or "") == "archived" or str(
        meta.get("viability") or ""
    ) in ("fold", "close-by-decision")
    if not exempt:
        for kind in ("schedule", "cost"):
            if not approved_baseline(kind):
                problems.append(f"the project has no approved {kind} baseline")
        wbs = [
            n
            for n in (msp.get("wbs_nodes") or [])
            if isinstance(n, dict) and str(n.get("project_id")) == project_id
        ]
        if not any(
            str(n.get("kind")) == "deliverable" and str(n.get("status")) == "accepted"
            for n in wbs
        ):
            problems.append("the project has no accepted deliverable")
        registers = [
            r
            for r in (msp.get("register_items") or [])
            if isinstance(r, dict) and str(r.get("project_id")) == project_id
        ]
        missing_registers = [
            kind
            for kind in ("risk", "issue", "assumption", "dependency")
            if not any(
                str(r.get("kind")) == kind and _register_row_is_live(r) for r in registers
            )
        ]
        if missing_registers:
            problems.append(
                "the project's registers are incomplete (missing: "
                + ", ".join(missing_registers)
                + ")"
            )

    # 9-10. contract, compliance review, waivers (verify-project checks over the snapshot)
    for check_name, label in (
        ("check_contract", "delivery contract"),
        ("check_review", "Phase-G compliance review"),
        ("check_waivers", "waiver"),
    ):
        fn = getattr(vp, check_name, None)
        if fn is None:
            continue
        try:
            passed, detail = fn(snap, key, {})
        except SystemExit:
            passed, detail = False, f"{label} check refused"
        except Exception as error:  # noqa: BLE001
            return UNKNOWN, f"the {label} composition failed: {error}", []
        if not passed:
            problems.append(f"{label}: {detail}")

    # 11. the receipt's composed mandatory-artefact / open-P0 / rework rows, when declared
    if isinstance(receipt, dict):
        for row in receipt.get("checks") or []:
            if not isinstance(row, dict):
                continue
            kind = str(row.get("check") or "")
            if kind not in ("artefact_standard", "product_findings", "rework_resolution"):
                continue
            if str(row.get("result") or "").lower() != "pass":
                problems.append(
                    f"{row.get('id') or kind}: {_tail(str(row.get('detail') or ''), 200)}"
                )

    # 12. no open card or live run (#4295)
    boards = {
        str(b.get("id"))
        for b in (work.get("boards") or [])
        if isinstance(b, dict) and str(b.get("project_id")) == project_id
    }
    list_kinds = {
        str(l.get("id")): str(l.get("kind"))
        for l in (work.get("lists") or [])
        if isinstance(l, dict)
    }
    start_types = {
        str(t.get("id"))
        for t in (work.get("card_types") or [])
        if isinstance(t, dict) and str(t.get("code")) == "project_start_request_analysis"
    }
    open_cards = [
        c
        for c in (work.get("cards") or [])
        if isinstance(c, dict)
        and str(c.get("board_id")) in boards
        and not c.get("archived_at")
        and list_kinds.get(str(c.get("list_id"))) not in ("done", "archive")
        and str(c.get("card_type_id")) not in start_types
    ]
    if open_cards:
        problems.append(
            "the project has open cards: "
            + ", ".join(str(c.get("name") or c.get("id")) for c in open_cards[:5])
        )
    live_runs = [
        r
        for r in (work.get("runs") or [])
        if isinstance(r, dict)
        and str(r.get("project_id")) == project_id
        and str(r.get("status")) in ("queued", "running", "waiting_approval")
    ]
    if live_runs:
        problems.append(
            "the project has live runs: " + ", ".join(str(r.get("id")) for r in live_runs[:5])
        )

    components = [
        {
            "checker": "programme.rs assert_project_can_close (composed)",
            "exit": 1 if problems else 0,
            "path": None,
            "detail": problems[0] if problems else "all composed close preconditions hold",
        }
    ]
    if problems:
        return FAIL, "; ".join(problems), components
    return (
        PASS,
        "the composed engine close preconditions hold (closure outputs, closure review, closure "
        "gate with a human decision and delegation, tranche, charter, baselines, deliverable, "
        "registers, contract, artefacts, no open card or run)",
        components,
    )

def _run_audit(args: argparse.Namespace, out: Path) -> tuple[dict[str, Any], Any, Path, str | None, bool]:
    baseline = Path(args.baseline)
    baseline_copy = out / "baseline.json"
    strict = baseline.is_file()
    if strict:
        shutil.copyfile(baseline, baseline_copy)
    argv = [
        sys.executable,
        str(ROOT / "scripts" / "audit-programme-conformance.py"),
        "--snapshot", str(Path(args.snapshot).resolve()),
        "--seed-dir", str(Path(args.seed_dir).resolve()),
        "--standard", str(Path(args.standard).resolve()),
        "--repo-root", str(Path(args.repo_root).resolve()),
        "--evidence-dir", str(Path(args.evidence_dir).resolve()),
        "--out", str(out),
        "--report",
    ]
    if strict:
        argv += ["--baseline", str(baseline_copy), "--strict", "--fail-on", "P0,P1"]
    result = _run(argv)
    report_path = out / "conformance-gap-register.json"
    report, problem = _load_json(report_path) if report_path.is_file() else (None, "no report written")
    if problem and not result["stderr"]:
        result["stderr"] = problem
    return result, report, report_path, problem, strict


def _run_closure_open_items(args: argparse.Namespace) -> dict[str, Any]:
    registry = Path(args.closure_registry)
    owners = Path(args.closure_owners)
    argv = [
        sys.executable,
        str(ROOT / "scripts" / "closure-open-items.py"),
        "--check",
        "--seed", str(Path(args.closure_seed)),
        "--outputs", str(Path(args.closure_outputs)),
        "--registry", str(registry) if registry.is_file() else "",
        "--owners", str(owners) if owners.is_file() else "",
    ]
    return _run(argv)


def _run_verify_project(key: str, args: argparse.Namespace, receipts_dir: Path):
    receipts_dir.mkdir(parents=True, exist_ok=True)
    argv = [
        sys.executable,
        "-I",
        str(ROOT / "scripts" / "verify-project.py"),
        "--project", key,
        "--snapshot", str(Path(args.snapshot).resolve()),
        "--evidence-dir", str(receipts_dir.resolve()),
    ]
    manifest_path = Path(args.manifest_dir) / f"{key}.toml"
    if manifest_path.is_file():
        argv += ["--manifest", str(manifest_path.resolve())]
    result = _run(argv)
    receipt_path = receipts_dir / f"{key}.json"
    receipt, problem = _load_json(receipt_path) if receipt_path.is_file() else (None, "no receipt written")
    return result, receipt, receipt_path, problem


def _run_tranche_exit(tranche: int, args: argparse.Namespace, out: Path):
    json_out = out / f"tranche-{tranche}.json"
    argv = [
        sys.executable,
        str(ROOT / "scripts" / "check-tranche-exit.py"),
        "--tranche", str(tranche),
        "--snapshot", str(Path(args.snapshot).resolve()),
        "--evidence-dir", str(Path(args.evidence_dir).resolve()),
        "--json-out", str(json_out),
    ]
    result = _run(argv)
    report, _ = _load_json(json_out) if json_out.is_file() else (None, None)
    return result, report, json_out


def _run_pin_cli(key: str, entry: dict[str, Any], args: argparse.Namespace, merge_sha: str) -> dict[str, Any]:
    argv = [
        sys.executable,
        "-I",
        str(ROOT / "scripts" / "verify-project.py"),
        "--ci-evidence-pin", key,
    ]
    if entry.get("check_id"):
        argv += ["--check-id", str(entry["check_id"])]
    for value in entry.get("filters") or []:
        argv += ["--filter", value]
    if merge_sha:
        argv += ["--merge-sha", merge_sha]
    argv += ["--tree-root", str(Path(args.tree_root).resolve())]
    return _run(argv)


def _run_live_proof(merge_sha: str) -> dict[str, Any]:
    """Owner rule 2026-12-28: work is not done until the live tests passed on a version with it."""
    return _run([sys.executable, "-I", str(ROOT / "scripts" / "ci" / "walk_live.py"), "proof",
                 "--repo", REPO, "--sha", merge_sha])


def _claims_rows(path: Path) -> tuple[dict[str, dict[str, Any]] | None, str | None]:
    doc, problem = _load_json(path)
    if doc is None:
        return None, problem
    rows = doc.get("rows") if isinstance(doc, dict) else None
    if not isinstance(rows, list):
        return None, "claims ledger has no rows list"
    return {str(row.get("id")): row for row in rows if isinstance(row, dict) and row.get("id")}, None


def _claims_global_check(args: argparse.Namespace) -> dict[str, Any] | None:
    """verify-claims.py --check, only when the ledger is the repository's own (its path is fixed)."""
    ledger = Path(args.claims_ledger).resolve()
    if ledger != (ROOT / "docs" / "evidence" / "claims.json").resolve():
        return None
    return _run([sys.executable, str(ROOT / "scripts" / "verify-claims.py"), "--check"])


def evaluate(args: argparse.Namespace) -> tuple[dict[str, Any], int]:
    snapshot = Path(args.snapshot).resolve()
    programme, problem = _load_json(snapshot / "programme.json")
    if not isinstance(programme, dict):
        print(f"nine_gate_evaluator: unreadable snapshot {snapshot}: {problem}", file=sys.stderr)
        return {}, 2
    msp, msp_problem = _load_json(snapshot / "msp.json")
    msp = msp if isinstance(msp, dict) else {}
    manifest_doc, _ = _load_json(snapshot / "manifest.json")
    sha = str((manifest_doc or {}).get("git_sha") or "") if isinstance(manifest_doc, dict) else ""
    merge_sha = str(args.merge_sha or sha).strip()
    live_proof: dict[str, Any] | None = None

    projects = [p for p in (programme.get("projects") or []) if isinstance(p, dict)]
    by_key = {str(p.get("key")): p for p in projects if p.get("key")}
    if args.project:
        missing = [key for key in args.project if key not in by_key]
        if missing:
            print(f"nine_gate_evaluator: unknown project(s) in snapshot: {', '.join(missing)}", file=sys.stderr)
            return {}, 2
        selected = list(dict.fromkeys(args.project))
    else:
        selected = sorted(by_key)

    tranche_by_id = {
        str(t.get("id")): t.get("number")
        for t in (msp.get("tranches") or [])
        if isinstance(t, dict) and t.get("id") is not None and isinstance(t.get("number"), int)
    }
    active, active_reason = _load_sequencing(snapshot, programme, msp)

    out = Path(args.out).resolve() if args.out else Path(tempfile.mkdtemp(prefix="nine-gate-"))
    out.mkdir(parents=True, exist_ok=True)
    receipts_dir = Path(args.receipts_dir).resolve() if args.receipts_dir else (out / "receipts")

    audit_result, audit_report, audit_report_path, audit_problem, audit_strict = _run_audit(args, out)
    audit_gaps = [g for g in ((audit_report or {}).get("gaps") or []) if isinstance(g, dict)] if audit_report else None
    closure_result = _run_closure_open_items(args)

    # verify-project runs first so a freshly written receipt exists where the tranche-exit
    # gate reads it (the receipts directory the caller named, never the repository).
    prepared: dict[str, dict[str, Any]] = {}
    for key in selected:
        manifest_path = Path(args.manifest_dir) / f"{key}.toml"
        manifest: dict[str, Any] | None = None
        manifest_problem: str | None = None
        if manifest_path.is_file():
            try:
                manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
            except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
                manifest_problem = str(error)
        else:
            manifest_problem = f"no manifest at {_display(manifest_path)}"
        vp_result, receipt, receipt_path, receipt_problem = _run_verify_project(key, args, receipts_dir)
        prepared[key] = {
            "manifest_path": manifest_path,
            "manifest": manifest,
            "manifest_problem": manifest_problem,
            "vp_result": vp_result,
            "receipt": receipt,
            "receipt_path": receipt_path,
            "receipt_problem": receipt_problem,
        }

    tranche_exit: dict[int, dict[str, Any]] = {}
    if active is not None:
        result, report, report_path = _run_tranche_exit(active, args, out)
        tranche_exit[active] = {
            "result": result,
            "report": report,
            "path": report_path,
        }

    claims, claims_problem = _claims_rows(Path(args.claims_ledger))
    claims_global = _claims_global_check(args)

    result_doc: dict[str, Any] = {
        "schema": SCHEMA,
        "generated_at": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "snapshot": {"path": _display(snapshot), "git_sha": sha},
        "merge_sha": merge_sha,
        "sequencing": {"active_tranche": active, "reason": active_reason},
        "audit": {
            "exit": audit_result["exit"],
            "strict": audit_strict,
            "report": _display(audit_report_path),
            "counts": (audit_report or {}).get("counts") if isinstance(audit_report, dict) else None,
            "problem": audit_problem,
        },
        "closure_open_items": {
            "exit": closure_result["exit"],
            "stderr": closure_result["stderr"],
        },
        "projects": {},
    }

    for key in selected:
        project = by_key[key]
        tranche = _project_tranche(project, tranche_by_id)
        entry = prepared[key]
        manifest_path = entry["manifest_path"]
        manifest = entry["manifest"]
        manifest_problem = entry["manifest_problem"]
        vp_result = entry["vp_result"]
        receipt = entry["receipt"]
        receipt_path = entry["receipt_path"]
        receipt_problem = entry["receipt_problem"]
        receipt_display = _display(receipt_path) if receipt_path.is_file() else None
        gates: dict[str, dict[str, Any]] = {}

        # ── G1 scope baseline approved ────────────────────────────────────────────────
        baseline_rows = _rows(receipt, checks=frozenset({"project_baseline"}))
        scope_rows = _rows(receipt, checks=frozenset({"scope_coverage"}))
        components = [
            _comp("verify-project.py", vp_result["exit"], receipt_display, _row_label(row))
            for row in baseline_rows + scope_rows
        ]
        if receipt is None:
            gates["G1"] = _gate(UNKNOWN, "verify-project.py", exit_code=vp_result["exit"], sha=sha,
                                detail=f"no receipt: {receipt_problem or 'none written'}", components=components)
        elif _failing(baseline_rows + scope_rows):
            bad = "; ".join(_row_label(row) for row in _failing(baseline_rows + scope_rows))
            gates["G1"] = _gate(FAIL, "verify-project.py", exit_code=vp_result["exit"], receipt=receipt_display,
                                sha=sha, detail=bad, components=components)
        elif not baseline_rows:
            gates["G1"] = _gate(UNKNOWN, "verify-project.py", exit_code=vp_result["exit"], receipt=receipt_display,
                                sha=sha, detail="manifest declares no project_baseline check", components=components)
        else:
            detail = "; ".join(_row_label(row) for row in baseline_rows)
            if not scope_rows:
                detail += " (no scope_coverage check declared in the manifest)"
            gates["G1"] = _gate(PASS, "verify-project.py", exit_code=vp_result["exit"], receipt=receipt_display,
                                sha=sha, detail=detail, components=components)

        # ── G2 acceptance manifest green behavioural ─────────────────────────────────
        behaviour_rows = _rows(receipt, checks=BEHAVIOURAL_CHECKS)
        finding_rows = _rows(receipt, ids=BEHAVIOURAL_FINDINGS)
        components = [
            _comp("verify-project.py", vp_result["exit"], receipt_display, _row_label(row))
            for row in behaviour_rows + finding_rows
        ]
        if receipt is None:
            gates["G2"] = _gate(UNKNOWN, "verify-project.py", exit_code=vp_result["exit"], sha=sha,
                                detail=f"no receipt: {receipt_problem or 'none written'}", components=components)
        elif _failing(behaviour_rows + finding_rows):
            bad = "; ".join(_row_label(row) for row in _failing(behaviour_rows + finding_rows))
            gates["G2"] = _gate(FAIL, "verify-project.py", exit_code=vp_result["exit"], receipt=receipt_display,
                                sha=sha, detail=bad, components=components)
        elif not behaviour_rows:
            gates["G2"] = _gate(UNKNOWN, "verify-project.py", exit_code=vp_result["exit"], receipt=receipt_display,
                                sha=sha,
                                detail="manifest declares no behavioural check (scope_coverage / scenario_runs / live_probe)",
                                components=components)
        else:
            gates["G2"] = _gate(PASS, "verify-project.py", exit_code=vp_result["exit"], receipt=receipt_display,
                                sha=sha, detail="; ".join(_row_label(row) for row in behaviour_rows),
                                components=components)

        # ── G3 work package accepted with verified DoD ───────────────────────────────
        if active is None:
            gates["G3"] = _gate(UNKNOWN, "audit-programme-conformance.py", exit_code=audit_result["exit"],
                                receipt=_display(audit_report_path), sha=sha,
                                detail=f"sequencing fail-open: {active_reason}")
        elif audit_gaps is None:
            gates["G3"] = _gate(UNKNOWN, "audit-programme-conformance.py", exit_code=audit_result["exit"],
                                receipt=_display(audit_report_path), sha=sha,
                                detail=f"audit report unavailable: {audit_problem}")
        else:
            wbs_gaps = [g for g in audit_gaps if g.get("rule") == "wbs_accepted_without_verified_dod"
                        and _subject_matches(g, key)]
            if wbs_gaps:
                gates["G3"] = _gate(FAIL, "audit-programme-conformance.py", exit_code=audit_result["exit"],
                                    receipt=_display(audit_report_path), sha=sha,
                                    detail="; ".join(f"{g.get('rule')} {g.get('subject')}: {_tail(str(g.get('detail') or ''), 160)}" for g in wbs_gaps))
            else:
                gates["G3"] = _gate(PASS, "audit-programme-conformance.py", exit_code=audit_result["exit"],
                                    receipt=_display(audit_report_path), sha=sha,
                                    detail=f"no accepted work_package without verified DoD for {key}; sequencing active tranche {active}")

        # ── G4 claims PROVEN ─────────────────────────────────────────────────────────
        claim_row = (claims or {}).get(f"project:{key}") if claims is not None else None
        components = []
        if claims_global is not None:
            components.append(_comp("verify-claims.py --check", claims_global["exit"], None,
                                    _tail(claims_global["stderr"] or claims_global["stdout"], 160)))
        if claim_row is not None:
            components.append(_comp("docs/evidence/claims.json", None, _display(Path(args.claims_ledger)),
                                    f"project:{key} verdict {claim_row.get('verdict')}"))
        ledger_display = _display(Path(args.claims_ledger))
        if claims is None:
            gates["G4"] = _gate(UNKNOWN, "verify-claims.py", sha=sha,
                                detail=f"claims ledger unreadable: {claims_problem}", components=components)
        elif claim_row is None:
            gates["G4"] = _gate(UNKNOWN, "verify-claims.py", sha=sha, receipt=ledger_display,
                                detail=f"no project:{key} row in the claims ledger", components=components)
        elif str(claim_row.get("verdict")) != "PROVEN":
            gates["G4"] = _gate(FAIL, "verify-claims.py", sha=sha, receipt=ledger_display,
                                detail=f"project:{key} verdict {claim_row.get('verdict')}", components=components)
        elif claims_global is not None and claims_global["exit"] != 0:
            gates["G4"] = _gate(FAIL, "verify-claims.py", exit_code=claims_global["exit"], sha=sha,
                                receipt=ledger_display,
                                detail=f"verify-claims.py --check exit {claims_global['exit']}: {_tail(claims_global['stderr'] or claims_global['stdout'], 160)}",
                                components=components)
        else:
            gates["G4"] = _gate(PASS, "verify-claims.py", exit_code=(claims_global or {}).get("exit"),
                                receipt=ledger_display, sha=sha,
                                detail=f"project:{key} PROVEN in the claims ledger", components=components)

        # ── G5 conformance clean ─────────────────────────────────────────────────────
        if audit_gaps is None:
            gates["G5"] = _gate(UNKNOWN, "audit-programme-conformance.py", exit_code=audit_result["exit"],
                                receipt=_display(audit_report_path), sha=sha,
                                detail=f"audit report unavailable: {audit_problem}")
        else:
            project_gaps = [g for g in audit_gaps if str(g.get("severity")) in SEVERITIES
                            and _subject_matches(g, key)]
            strict_detail = (
                f"strict gate exit {audit_result['exit']} over the accepted baseline"
                if audit_strict
                else "no accepted baseline supplied; audit report only"
            )
            if project_gaps:
                gates["G5"] = _gate(FAIL, "audit-programme-conformance.py", exit_code=audit_result["exit"],
                                    receipt=_display(audit_report_path), sha=sha,
                                    detail="; ".join(f"{g.get('severity')} {g.get('rule')} {g.get('subject')}: {_tail(str(g.get('detail') or ''), 160)}" for g in project_gaps) + f" ({strict_detail})")
            else:
                gates["G5"] = _gate(PASS, "audit-programme-conformance.py", exit_code=audit_result["exit"],
                                    receipt=_display(audit_report_path), sha=sha,
                                    detail=f"no P0/P1 conformance gap attributed to {key} ({strict_detail})")

        # ── G6 closure truth ─────────────────────────────────────────────────────────
        closure_rows = _rows(receipt, checks=CLOSURE_CHECKS)
        components = [
            _comp("verify-project.py", vp_result["exit"], receipt_display, _row_label(row))
            for row in closure_rows
        ] + [
            _comp("closure-open-items.py --check", closure_result["exit"], None,
                  _tail(closure_result["stderr"] or closure_result["stdout"], 160) or "clean")
        ]
        if receipt is None:
            gates["G6"] = _gate(UNKNOWN, "closure-open-items.py", exit_code=closure_result["exit"], sha=sha,
                                detail=f"no receipt: {receipt_problem or 'none written'}", components=components)
        elif _failing(closure_rows):
            gates["G6"] = _gate(FAIL, "verify-project.py", exit_code=vp_result["exit"], receipt=receipt_display,
                                sha=sha, detail="; ".join(_row_label(row) for row in _failing(closure_rows)),
                                components=components)
        elif closure_result["exit"] != 0:
            gates["G6"] = _gate(FAIL, "closure-open-items.py", exit_code=closure_result["exit"], sha=sha,
                                detail=f"closure-open-items --check exit {closure_result['exit']}: {_tail(closure_result['stderr'] or closure_result['stdout'], 200)}",
                                components=components)
        else:
            composed_verdict, composed_detail, composed_components = _closure_engine_composition(
                snapshot, key, receipt
            )
            components = components + composed_components
            if composed_verdict == PASS:
                gates["G6"] = _gate(PASS, "programme.rs assert_project_can_close (composed)",
                                    exit_code=closure_result["exit"], receipt=receipt_display, sha=sha,
                                    detail=composed_detail, components=components)
            elif composed_verdict == FAIL:
                gates["G6"] = _gate(FAIL, "programme.rs assert_project_can_close (composed)",
                                    exit_code=1, receipt=receipt_display, sha=sha,
                                    detail=composed_detail, components=components)
            else:
                gates["G6"] = _gate(UNKNOWN, "programme.rs assert_project_can_close (composed)",
                                    exit_code=closure_result["exit"], receipt=receipt_display, sha=sha,
                                    detail=composed_detail, components=components)

        # ── G7 merge-SHA CI ──────────────────────────────────────────────────────────
        pins = _pin_invocations(manifest, key)
        if manifest is None:
            gates["G7"] = _gate(UNKNOWN, "verify-project.py --ci-evidence-pin", sha=sha,
                                detail=f"manifest unavailable: {manifest_problem}")
        elif not pins:
            gates["G7"] = _gate(UNKNOWN, "verify-project.py --ci-evidence-pin", sha=sha,
                                detail=f"manifest {key} declares no --ci-evidence-pin check")
        else:
            components = []
            exits = []
            for entry in pins:
                pin_result = _run_pin_cli(key, entry, args, merge_sha)
                exits.append(pin_result["exit"])
                components.append(_comp("verify-project.py --ci-evidence-pin", pin_result["exit"], None,
                                        f"check {entry.get('id')}: exit {pin_result['exit']} "
                                        f"merge-sha {merge_sha}: {_tail(pin_result['stderr'] or pin_result['stdout'], 120)}"))
            if all(value == 0 for value in exits):
                if live_proof is None:
                    live_proof = _run_live_proof(merge_sha)
                live_detail = _tail(live_proof["stdout"] or live_proof["stderr"])
                components.append(_comp("walk_live.py proof", live_proof["exit"], None, live_detail))
                if live_proof["exit"] == 0:
                    gates["G7"] = _gate(PASS, "verify-project.py --ci-evidence-pin + walk_live.py proof",
                                        exit_code=0, sha=merge_sha,
                                        detail=f"{len(pins)} ci-evidence-pin check(s) pass at merge-sha "
                                               f"{merge_sha}; {live_detail}",
                                        components=components)
                else:
                    gates["G7"] = _gate(FAIL, "walk_live.py proof", exit_code=live_proof["exit"], sha=merge_sha,
                                        detail=live_detail, components=components)
            else:
                gates["G7"] = _gate(FAIL, "verify-project.py --ci-evidence-pin",
                                    exit_code=next(value for value in exits if value != 0), sha=merge_sha,
                                    detail=f"ci-evidence-pin exit(s) {exits} at merge-sha {merge_sha}",
                                    components=components)

        # ── G8 order ─────────────────────────────────────────────────────────────────
        if active is None:
            gates["G8"] = _gate(UNKNOWN, "check-tranche-exit.py", sha=sha,
                                detail=f"sequencing fail-open: {active_reason}")
        elif tranche is None:
            gates["G8"] = _gate(UNKNOWN, "check-tranche-exit.py", sha=sha,
                                detail=f"project {key} names no tranche")
        elif tranche != active:
            gates["G8"] = _gate(FAIL, "sequencing.py", sha=sha,
                                detail=f"project {key} is in tranche {tranche}, the active tranche is {active}")
        else:
            entry = tranche_exit.get(active) or {}
            te_result = entry.get("result") or {"exit": None, "stderr": ""}
            te_report = entry.get("report") or {}
            te_path = _display(entry["path"]) if entry.get("path") else None
            if te_result["exit"] == 0:
                gates["G8"] = _gate(PASS, "check-tranche-exit.py", exit_code=0, receipt=te_path, sha=sha,
                                    detail=f"tranche {active} exit criteria hold at {sha}")
            elif te_result["exit"] == 1:
                blocking = "; ".join(str(line) for line in (te_report.get("blocking") or []))
                gates["G8"] = _gate(FAIL, "check-tranche-exit.py", exit_code=1, receipt=te_path, sha=sha,
                                    detail=f"tranche {active} not ready: {_tail(blocking, 240)}")
            else:
                gates["G8"] = _gate(UNKNOWN, "check-tranche-exit.py", exit_code=te_result["exit"],
                                    receipt=te_path, sha=sha,
                                    detail=f"check-tranche-exit exit {te_result['exit']}: {_tail(te_result['stderr'] or te_result['stdout'], 200)}")

        # ── G9 benefit measurement ───────────────────────────────────────────────────
        benefit_rows = _rows(receipt, checks=frozenset({"benefit_baseline"}))
        components = [
            _comp("verify-project.py", vp_result["exit"], receipt_display, _row_label(row))
            for row in benefit_rows
        ]
        if receipt is None:
            gates["G9"] = _gate(UNKNOWN, "verify-project.py benefit_baseline",
                                exit_code=vp_result["exit"], sha=sha,
                                detail=f"no receipt: {receipt_problem or 'none written'}", components=components)
        elif not benefit_rows:
            gates["G9"] = _gate(UNKNOWN, "verify-project.py benefit_baseline",
                                exit_code=vp_result["exit"], receipt=receipt_display, sha=sha,
                                detail="no per-project benefit measurement checker: manifest declares no benefit_baseline check (B6a #4290 / benefits.measure)",
                                components=components)
        elif _failing(benefit_rows):
            gates["G9"] = _gate(FAIL, "verify-project.py", exit_code=vp_result["exit"], receipt=receipt_display,
                                sha=sha, detail="; ".join(_row_label(row) for row in _failing(benefit_rows)),
                                components=components)
        else:
            gates["G9"] = _gate(PASS, "verify-project.py", exit_code=vp_result["exit"], receipt=receipt_display,
                                sha=sha, detail="; ".join(_row_label(row) for row in benefit_rows),
                                components=components)

        for gate_id, gate_doc in gates.items():
            gate_doc["name"] = GATE_NAMES[gate_id]
        summary = {PASS: 0, FAIL: 0, UNKNOWN: 0}
        for gate_doc in gates.values():
            summary[gate_doc["verdict"]] = summary.get(gate_doc["verdict"], 0) + 1
        result_doc["projects"][key] = {
            "tranche": tranche,
            "manifest": _display(manifest_path) if manifest_path.is_file() else None,
            "manifest_problem": manifest_problem,
            "receipt": receipt_display,
            "receipt_exit": vp_result["exit"],
            "gates": {gate_id: gates[gate_id] for gate_id in GATES},
            "summary": summary,
        }

    return result_doc, 0


def render_text(doc: dict[str, Any]) -> str:
    lines = [f"nine-gate evaluation  snapshot={doc['snapshot']['git_sha']}  merge_sha={doc['merge_sha']}"]
    seq = doc.get("sequencing") or {}
    if seq.get("active_tranche") is None:
        lines.append(f"  sequencing: fail-open ({seq.get('reason')})")
    else:
        lines.append(f"  sequencing: active tranche {seq.get('active_tranche')}")
    for key, project in (doc.get("projects") or {}).items():
        lines.append(f"{key} (tranche {project.get('tranche')})")
        for gate_id in GATES:
            gate_doc = project["gates"][gate_id]
            evidence = gate_doc.get("receipt") or ""
            exit_text = "" if gate_doc.get("exit") is None else f" exit={gate_doc.get('exit')}"
            sha_text = f" sha={gate_doc.get('sha')}" if gate_doc.get("sha") else ""
            lines.append(
                f"  {gate_id} {gate_doc['verdict']:<7} {gate_doc['name']:<42} "
                f"[{gate_doc['checker']}{exit_text}{sha_text}] {evidence} :: {gate_doc['detail']}"
            )
        summary = project["summary"]
        lines.append(f"  summary: PASS={summary.get(PASS, 0)} FAIL={summary.get(FAIL, 0)} UNKNOWN={summary.get(UNKNOWN, 0)}")
    return "\n".join(lines)


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--project", action="append", default=[], metavar="KEY",
                        help="evaluate only this project (repeatable); default every project in the snapshot")
    parser.add_argument("--snapshot", default=str(ROOT / "docs" / "design" / "data"))
    parser.add_argument("--evidence-dir", default=str(ROOT / "docs" / "evidence" / "rework"),
                        help="the receipts directory the tranche-exit gate and the audit read (read-only)")
    parser.add_argument("--manifest-dir", default=str(ROOT / "acceptance" / "programme"))
    parser.add_argument("--claims-ledger", default=str(ROOT / "docs" / "evidence" / "claims.json"))
    parser.add_argument("--baseline", default=str(ROOT / "docs" / "evidence" / "conformance-baseline.json"))
    parser.add_argument("--standard", default=str(ROOT / "governance" / "conformance.json"))
    parser.add_argument("--seed-dir", default=str(ROOT / "seed"))
    parser.add_argument("--repo-root", default=str(ROOT))
    parser.add_argument("--tree-root", default=str(ROOT),
                        help="the tree the --ci-evidence-pin CLI resolves docs/evidence/rework/<KEY>/ci-evidence.json in")
    parser.add_argument("--merge-sha", default=None,
                        help="the merge SHA the CI-evidence pin must match; default the snapshot manifest git_sha")
    parser.add_argument("--closure-seed", default=str(ROOT / "docs" / "evidence" / "closure-open-items.json"))
    parser.add_argument("--closure-outputs", default=str(ROOT / "docs" / "design" / "docs"))
    parser.add_argument("--closure-registry", default=str(ROOT / "docs" / "design" / "data" / "issues.json"))
    parser.add_argument("--closure-owners", default=str(ROOT / "docs" / "evidence" / "closure-open-owners.json"))
    parser.add_argument("--receipts-dir", default=None,
                        help="where verify-project writes its receipts; default <out>/receipts (the repository is never written)")
    parser.add_argument("--out", default=None, help="the directory for the audit report, tranche report and receipts (default a temp dir)")
    parser.add_argument("--json", action="store_true", help="print the machine record as JSON")
    parser.add_argument("--json-out", default=None, help="also write the machine record to this path")
    parser.add_argument("--quiet", action="store_true", help="print nothing to stdout")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    doc, code = evaluate(args)
    if code != 0:
        return code
    if args.json_out:
        Path(args.json_out).write_text(json.dumps(doc, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    if not args.quiet:
        if args.json:
            print(json.dumps(doc, indent=2, sort_keys=True))
        else:
            print(render_text(doc))
    return 0


if __name__ == "__main__":
    sys.exit(main())
