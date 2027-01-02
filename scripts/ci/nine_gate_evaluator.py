#!/usr/bin/env python3
"""nine_gate_evaluator.py — the G1–G9 nine-gate evaluator (close plan B8).

Reports, for every project in the design snapshot (or one `--project KEY`), the nine gates of the
first-close plan (§2 "The nine-gate done standard") as PASS / FAIL / UNKNOWN with the evidence
that decided each one: the checker, its exit code, the receipt/report path and the snapshot sha.

The evaluator COMPOSES the existing checkers and never duplicates their rules:

  G1  scope baseline approved               verify-project.py (`project_baseline`, `scope_coverage`)
  G2  acceptance manifest green behavioural verify-project.py (`scope_coverage`/`scenario_runs`/
                                             `live_probe` + behavioural manifest findings)
  G3  work package accepted, verified DoD   the snapshot WBS nodes + work projection:
                                             accepted work_package evidence paths exist and its
                                             linked card spec scenarios each have a verified DoD
                                             row citing a run in which a registered scenario
                                             executor ran the scenario
                                             (`wbs_accepted_without_verified_dod`, gated on
                                             sequencing); a project without a work package or
                                             without an approved scope baseline fails
  G4  claims PROVEN                         docs/evidence/claims.json row `project:<KEY>`
                                             (+ verify-claims.py --check when the ledger is the repo one)
  G5  conformance clean                     retained snapshot conformance: P0/P1 gaps for the
                                             project (closed-without-closure-review, undeclared
                                             closure outputs, unpublished declared outputs)
  G6  closure truth                         verify-project.py closure rows + closure-open-items.py
                                             over a retained owner-state input (registry or owners
                                             supplement; an absent input is UNKNOWN, never a pass)
                                             + the composed engine close check (programme.rs
                                             assert_project_can_close and the #4295 open-card/open-run rule)
  G7  merge-SHA CI                          verify-project.py --ci-evidence-pin with --merge-sha
                                             + walk_live.py proof (the merge SHA is contained in a
                                             live version with a complete green live run)
  G8  order                                 sequencing.py + issue_contract.work_tranches +
                                             check-tranche-exit.py
  G9  benefit measurement                   verify-project.py `benefit_measurement` (else
                                             `benefit_baseline`) when declared

A gate whose checker is missing or fail-open is UNKNOWN, never PASS: no work-authorised
(non-retired) tranche (G3/G8), no WBS, card, run or step projection or no readable scenario executor
list (G3),
no per-project benefit measurement checker (G9), no ci-evidence-pin check in the manifest (G7), no
behavioural check in the manifest (G2), the snapshot lacks the data the engine close composition
reads (G6), no retained closure owner-state input (G6). The evaluator is read-only on the
repository: the tranche report and the freshly-run receipts go to `--out` (default a temporary
directory) and the repository's committed receipts are read, never rewritten. The removed
conformance audit is not called: G3 and G5 compute their verdicts from the retained snapshot,
work projection and outputs evidence.

Usage:
    python3 scripts/ci/nine_gate_evaluator.py --project T0
    python3 scripts/ci/nine_gate_evaluator.py --project T0 --json
    python3 scripts/ci/nine_gate_evaluator.py --snapshot DIR --evidence-dir DIR \
        --manifest-dir DIR --claims-ledger PATH --out DIR --json

Exit: 0 every gate of every evaluated project is PASS; 1 a gate is FAIL or UNKNOWN (#4677, each one
is named on stderr); 2 usage or unreadable snapshot.
"""

from __future__ import annotations

import argparse
import json
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib
import uuid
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
    """(live_tranches, reason, table) through the same loader the issue contract reads.

    Every non-retired tranche is work-authorised (#4677); an empty list means no live tranche
    is declared, so the order gate is fail-open UNKNOWN.
    """
    sys.path.insert(0, str(ROOT / "scripts" / "ci"))
    try:
        import issue_contract  # type: ignore
        import sequencing  # type: ignore
    except Exception as error:  # pragma: no cover - an unimportable loader is a named UNKNOWN
        return [], f"sequencing loader unavailable: {error}", None
    table, table_error = sequencing.normalize_table(msp, programme, source=str(snapshot))
    if table is None:
        return [], f"sequencing table unreadable: {table_error}", None
    try:
        state = issue_contract.sequencing_state(table)
    except Exception as error:
        return [], f"sequencing_state failed: {error}", table
    live = [int(number) for number in state.get("work_tranches") or []]
    if not live:
        text = str(state.get("reason") or "no non-retired tranche is declared")
        if text.startswith("sequencing fail-open:"):
            text = text[len("sequencing fail-open:"):].strip()
        return [], text, table
    return live, "", table


def _evidence_values(evidence: Any) -> list[str]:
    """The string paths an evidence value carries (str, dict or nested list)."""
    values: list[str] = []
    if isinstance(evidence, str):
        values.append(evidence)
    elif isinstance(evidence, dict):
        for field in ("path", "file", "coverage_record", "evidence", "paths", "files"):
            if field in evidence:
                values.extend(_evidence_values(evidence.get(field)))
    elif isinstance(evidence, list):
        for item in evidence:
            values.extend(_evidence_values(item))
    return [value.strip() for value in values if isinstance(value, str) and value.strip()]


def _evidence_problems(node: dict[str, Any], repo_root: Path) -> list[str]:
    """Evidence that is empty, lies outside the tree, or resolves to nothing in it."""
    problems: list[str] = []
    values = _evidence_values(node.get("evidence"))
    root = repo_root.resolve()
    if not values:
        problems.append("no evidence path recorded in the tree")
        return problems
    for value in values:
        path = Path(value)
        if value.startswith(("/", "~")) or ".." in path.parts:
            problems.append(f"evidence {value!r} lies outside the tree")
            continue
        candidate = (root / value).resolve()
        try:
            candidate.relative_to(root)
        except ValueError:
            problems.append(f"evidence {value!r} lies outside the tree")
            continue
        if not candidate.exists():
            problems.append(f"evidence {value!r} is not a path in the tree")
    return problems


# ── Verified DoD-row evidence (SPEC_V2 §5.8) ───────────────────────────────────────────────
#
# Owner rulings 2026-12-30: only a real recorded run of the package's own scenarios counts, and an
# AI step that only states a pass never does. The caller of `runs.create` chooses a run's
# `scenario_keys`, so they prove nothing on their own. A cited `run_id` or `step_id` counts only
# through a succeeded step that itself carries the scenario key and whose action is a registered
# scenario executor, on a succeeded run of this card pinned to its current spec version. A
# `proof_id` certifies the spec text and a string path names a file; neither is a recorded run.
#
# As in the engine (crates/store/src/work_package_spec.rs `verified_dod_tx`), the citation may name
# the scenario by its key or its `@verify` id, recorded rows carry the key only, and an id that is
# not a UUID string is no id. Missing run, step or executor data is UNKNOWN, never PASS. The
# snapshot carries no runner attempt, so the executor's report is checked by the engine alone.

SCENARIO_EXECUTOR_SOURCE = "crates/actions/src/scenario_executor.rs"


def _rust_source(path: Path) -> str:
    """The file without its comments; empty when it cannot be read."""
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return ""
    return re.sub(r"/\*.*?\*/|//[^\n]*", "", text, flags=re.S)


def _scenario_executor_actions(repo_root: Path) -> frozenset[str] | None:
    """The actions of the engine's `SCENARIO_EXECUTORS`, or None when any part is unreadable."""
    source = _rust_source(repo_root / SCENARIO_EXECUTOR_SOURCE)
    # Exactly one module-level list: with a second one, which of them the engine uses is a guess.
    lists = re.findall(
        r"^pub const SCENARIO_EXECUTORS: &\[ScenarioExecutor\] = &\[(.*?)\];",
        source,
        flags=re.M | re.S,
    )
    if len(lists) != 1:
        return None
    entry = r"ScenarioExecutor\s*\{([^{}]*)\}"
    entries = re.findall(entry, lists[0])
    if not entries or re.sub(entry, "", lists[0]).replace(",", "").strip():
        return None
    actions: set[str] = set()
    for body in entries:
        named = re.search(r"\baction:\s*crate::([a-z0-9_:]+)::([A-Z0-9_]+)\s*,", body)
        if named is None:
            return None
        module, constant = named.groups()
        values = re.findall(
            rf'\bconst {constant}: &str = "([^"\\]+)";',
            _rust_source(repo_root / "crates/actions/src" / (module.replace("::", "/") + ".rs")),
        )
        if len(values) != 1:
            return None
        actions.add(values[0])
    return frozenset(actions)


def _projection(doc: dict[str, Any], name: str) -> list[dict[str, Any]] | None:
    """The rows of one snapshot projection, or None when the snapshot does not carry it."""
    rows = doc.get(name)
    if not isinstance(rows, list):
        return None
    return [row for row in rows if isinstance(row, dict)]


def _row_id(value: Any) -> str:
    """The canonical row id, or empty when the value is not a UUID string."""
    try:
        return str(uuid.UUID(value)) if isinstance(value, str) else ""
    except ValueError:
        return ""


def _carries(row: dict[str, Any], key: str) -> bool:
    keys = row.get("scenario_keys")
    return isinstance(keys, list) and key in keys


class _CardRuns:
    """One card's recorded runs and steps, answering whether a citation really executed.

    Each check returns `(verdict, reason)`; the reason is empty on PASS.
    """

    def __init__(
        self,
        work_doc: dict[str, Any],
        card_id: Any,
        spec_version: Any,
        executors: frozenset[str] | None,
    ) -> None:
        self.runs = _projection(work_doc, "runs")
        self.steps = _projection(work_doc, "run_steps")
        self.card_id = str(card_id)
        self.spec_version = spec_version
        self.executors = executors

    def _run(self, reference: str, key: str = "") -> tuple[str, str]:
        """Whether this is a succeeded run of the card at its spec version, planned for `key`."""
        name = f"run {reference!r}"
        if self.runs is None:
            return UNKNOWN, f"{name}, but the snapshot carries no runs projection"
        run = next((row for row in self.runs if _row_id(row.get("id")) == reference), None)
        if run is None:
            return FAIL, f"{name} that is not in the snapshot's runs"
        if run.get("status") != "succeeded":
            return FAIL, f"{name} whose status is {run.get('status') or 'missing'}, not succeeded"
        if str(run.get("card_id")) != self.card_id:
            return FAIL, (
                f"{name} that belongs to card {run.get('card_id')!r}, not this node's card "
                f"{self.card_id!r}"
            )
        pinned = run.get("work_package_spec_version")
        if pinned is None or pinned != self.spec_version:
            return FAIL, (
                f"{name} pinned to spec version {pinned}, not the current {self.spec_version}"
            )
        if key and not _carries(run, key):
            return FAIL, f"{name} whose scenario_keys do not carry the scenario"
        return PASS, ""

    def _step(self, step: dict[str, Any], key: str) -> tuple[str, str]:
        """Whether this step is a registered executor's succeeded attempt at the scenario."""
        name = f"step {step.get('id')!r}"
        if step.get("status") != "succeeded":
            return FAIL, f"{name} whose status is {step.get('status') or 'missing'}, not succeeded"
        if not _carries(step, key):
            return FAIL, f"{name} whose scenario_keys do not carry the scenario"
        if self.executors is None:
            return UNKNOWN, (
                f"{name}, but the scenario executors cannot be read from {SCENARIO_EXECUTOR_SOURCE}"
            )
        if step.get("action") not in self.executors:
            return FAIL, f"{name} whose action {step.get('action')!r} is not a scenario executor"
        return PASS, ""

    def _cited_run(self, reference: str, key: str) -> tuple[str, str]:
        verdict, reason = self._run(reference, key)
        if verdict != PASS:
            return verdict, reason
        name = f"run {reference!r}"
        if self.steps is None:
            return UNKNOWN, f"{name}, but the snapshot carries no run_steps projection"
        steps = [step for step in self.steps if _row_id(step.get("run_id")) == reference]
        if not steps:
            return FAIL, f"{name} that executed nothing: it has no recorded step"
        results = [self._step(step, key) for step in steps]
        for wanted in (PASS, UNKNOWN):
            for verdict, reason in results:
                if verdict == wanted:
                    return verdict, reason
        return FAIL, f"{name} that did not execute the scenario: " + ", ".join(
            reason for _, reason in results
        )

    def _cited_step(self, reference: str, key: str, cited_run: str) -> tuple[str, str]:
        name = f"step {reference!r}"
        if self.steps is None:
            return UNKNOWN, f"{name}, but the snapshot carries no run_steps projection"
        step = next((row for row in self.steps if _row_id(row.get("id")) == reference), None)
        if step is None:
            return FAIL, f"{name} that is not in the snapshot's run steps"
        run_id = _row_id(step.get("run_id"))
        if cited_run and cited_run != run_id:
            return FAIL, f"{name} that belongs to run {run_id!r}, not {cited_run!r}"
        # A definite refusal by either half outranks data the other half is missing.
        run_verdict, run_reason = self._run(run_id)
        results = [self._step(step, key), (run_verdict, f"{name} on {run_reason}")]
        for wanted in (FAIL, UNKNOWN):
            for verdict, reason in results:
                if verdict == wanted:
                    return verdict, reason
        return PASS, ""

    def check(self, item: Any, key: str, verify: str) -> tuple[str, str]:
        """Whether one DoD evidence item cites a real recorded run of the scenario."""
        if not isinstance(item, dict):
            return FAIL, f"{item!r}, which is not a recorded run or step"
        cited = next(
            (item[name] for name in ("scenario", "scenario_id") if isinstance(item.get(name), str)),
            "",
        )
        if not cited or cited not in (key, verify):
            return FAIL, f"evidence for scenario {cited!r}, not this one"
        run_id, step_id, proof_id = (
            _row_id(item.get(field)) for field in ("run_id", "step_id", "proof_id")
        )
        if proof_id:
            return FAIL, f"proof {proof_id!r}, which is a certificate and not a recorded run"
        if step_id:
            return self._cited_step(step_id, key, run_id)
        if run_id:
            return self._cited_run(run_id, key)
        return FAIL, "evidence with no run_id or step_id that is a UUID"


def _verification_problems(
    node: dict[str, Any], work_doc: dict[str, Any] | None, executors: frozenset[str] | None
) -> tuple[list[str], list[str]]:
    """`(failures, unknowns)`: why an accepted work_package has an unproven scenario."""
    if work_doc is None:
        return ["the snapshot carries no work projection to verify the DoD"], []
    cards = _projection(work_doc, "cards")
    if cards is None:
        return [], ["the snapshot carries no cards projection to verify the DoD"]
    card_id = node.get("card_id")
    card = next(
        (row for row in cards if card_id is not None and str(row.get("id")) == str(card_id)),
        None,
    )
    spec = card.get("spec") if isinstance(card, dict) else None
    if not isinstance(spec, dict):
        return ["no linked card BDD spec (no verified scenario run or DoD)"], []
    scenarios = [row for row in (spec.get("scenarios") or []) if isinstance(row, dict)]
    if not scenarios:
        return ["the linked card spec carries no scenarios"], []
    card_runs = _CardRuns(work_doc, card_id, spec.get("version"), executors)
    dod_rows = {
        str(row.get("scenario")): row
        for row in (spec.get("dod") or [])
        if isinstance(row, dict) and row.get("scenario") is not None
    }
    failures: list[str] = []
    unknowns: list[str] = []
    for scenario in scenarios:
        key = str(scenario.get("key") or "")
        verify = str(scenario.get("verify") or "")
        label = key or verify or "?"
        row = dod_rows.get(key)
        if row is None:
            failures.append(f"scenario {label!r} has no DoD row")
            continue
        if row.get("verified") is not True:
            failures.append(f"the DoD row for scenario {label!r} is not verified")
            continue
        evidence = row.get("evidence")
        items = evidence if isinstance(evidence, list) else [evidence] if evidence else []
        if not items:
            failures.append(f"the DoD row for scenario {label!r} carries no evidence")
            continue
        # One real run is enough; otherwise an undecidable item outranks a refuted one.
        results = [card_runs.check(item, key, verify) for item in items]
        verdicts = {verdict for verdict, _ in results}
        if PASS in verdicts:
            continue
        outcome, bucket = (UNKNOWN, unknowns) if UNKNOWN in verdicts else (FAIL, failures)
        bucket.extend(
            f"the DoD row for scenario {label!r} cites {reason}"
            for verdict, reason in results
            if verdict == outcome
        )
    return failures, unknowns


def _accepted_wp_problems(
    table: dict[str, Any] | None,
    msp: dict[str, Any],
    programme: dict[str, Any],
    work_doc: dict[str, Any] | None,
    repo_root: Path,
    key: str,
) -> tuple[list[str], list[str]]:
    """The wbs_accepted_without_verified_dod rule: `(failures, unknowns)`, one row per node."""
    if table is None:
        return [], []
    project_keys = {
        str(project.get("id")): project.get("key") or project.get("id")
        for project in (programme.get("projects") or [])
        if isinstance(project, dict)
    }
    # The sequencing table reads an absent list as empty, so ask the snapshot itself.
    nodes = _projection(msp, "wbs_nodes")
    if nodes is None:
        return [], ["the snapshot carries no wbs_nodes projection to find accepted work packages"]
    executors = _scenario_executor_actions(repo_root)
    failures: list[str] = []
    unknowns: list[str] = []
    for node in nodes:
        if str(node.get("kind") or "").strip().lower() != "work_package":
            continue
        if str(node.get("status") or "").strip().lower() != "accepted":
            continue
        project_key = project_keys.get(str(node.get("project_id")))
        if project_key != key and str(node.get("project_id")) != key:
            continue
        node_failures, node_unknowns = _verification_problems(node, work_doc, executors)
        node_failures = _evidence_problems(node, repo_root) + node_failures
        subject = f"{project_key or node.get('project_id')}:{node.get('title') or node.get('id')}"
        for reasons, rows in ((node_failures, failures), (node_unknowns, unknowns)):
            if reasons:
                rows.append(
                    f"wbs_accepted_without_verified_dod {subject}: "
                    + "; ".join(dict.fromkeys(reasons))
                )
    return failures, unknowns


def _package_scope_problems(
    msp: dict[str, Any], project: dict[str, Any]
) -> tuple[list[str], list[str]]:
    """`(failures, unknowns)`: why the project's packages were not measured against a scope.

    Without a work package, or without a scope baseline that somebody other than its taker
    approved, "no accepted package lacks its proof" says nothing about the project.
    """
    key, project_id = project.get("key"), str(project.get("id"))
    nodes, baselines = _projection(msp, "wbs_nodes"), _projection(msp, "project_baselines")
    failures: list[str] = []
    unknowns: list[str] = []
    # A snapshot without wbs_nodes is reported by `_accepted_wp_problems`.
    if nodes is not None and not any(
        str(node.get("project_id")) == project_id
        and _lowered(node.get("kind")) == "work_package"
        and _lowered(node.get("status")) != "cancelled"
        for node in nodes
    ):
        failures.append(f"project {key} has no work package, so nothing was measured")
    if baselines is None:
        unknowns.append("the snapshot carries no project_baselines projection")
    elif not any(
        str(row.get("project_id")) == project_id
        and str(row.get("kind")) == "scope"
        and row.get("approved_by")
        and row.get("approved_by") != row.get("taken_by")
        for row in baselines
    ):
        failures.append(
            f"project {key} has no scope baseline approved by somebody other than its taker"
        )
    return failures, unknowns


def _load_outputs(outputs_dir: Path) -> tuple[set[str], str | None]:
    """Published `(project_key, category)` pairs from the snapshot's outputs.js."""
    path = outputs_dir / "outputs.js"
    if not path.is_file():
        return set(), None
    try:
        text = path.read_text(encoding="utf-8").strip()
        prefix = "window.CONVEYOR_OUTPUTS = "
        if text.startswith(prefix):
            text = text[len(prefix):].rstrip().rstrip(";")
        doc = json.loads(text)
    except (OSError, ValueError) as error:
        return set(), f"{path}: {error}"
    pairs: set[str] = set()
    for row in (doc or {}).get("outputs", []) if isinstance(doc, dict) else []:
        if not isinstance(row, dict):
            continue
        key, category = row.get("project_key"), row.get("category")
        if isinstance(key, str) and isinstance(category, str):
            pairs.add(f"{key}\0{category}")
    return pairs, None


def _conformance_gaps(
    project: dict[str, Any],
    programme: dict[str, Any],
    standard: dict[str, Any],
    published_pairs: set[str],
) -> list[str]:
    """Retained snapshot conformance gaps for one project (P0/P1 closure and output rules)."""
    key = str(project.get("key") or "?")
    status = str(project.get("status") or "")
    meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
    declared = []
    for field in ("expected_outputs", "closure_outputs") if status == "closed" else ("expected_outputs",):
        for category in meta.get(field) or []:
            if category not in declared:
                declared.append(str(category))
    published = {
        pair.split("\0", 1)[1]
        for pair in published_pairs
        if pair.split("\0", 1)[0] == key and "\0" in pair
    }
    gaps: list[str] = []
    if status == "closed":
        if not (meta.get("closure_outputs") or []):
            gaps.append(f"P1 closure_outputs_undeclared {key}: project is closed but declares no closure_outputs")
        programme_cfg = standard.get("programme") if isinstance(standard.get("programme"), dict) else {}
        closure_category = str(programme_cfg.get("closure_review_category") or "closure-review")
        programme_key = str(programme_cfg.get("project_key") or "P0")
        if closure_category not in published:
            if not (key == programme_key and "tranche-review" in published):
                severity = "P0" if closure_category in declared else "P1"
                gaps.append(
                    f"{severity} closed_without_closure_review {key}: "
                    "project is closed but its closure review is not published"
                )
    if status != "archived" and declared:
        missing = sorted(set(declared) - published)
        if missing:
            severity = "P1" if status in {"active", "closed"} else "P2"
            gaps.append(
                f"{severity} unpublished_declared_output {key}: "
                f"unpublished declared outputs: {', '.join(missing)}"
            )
    return gaps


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


# The register, package and scope rules below mirror crates/actions/src/programme.rs (anchor #4725)
# over the snapshot's own rows.

_REGISTER_KINDS = {
    "risk": "risks",
    "issue": "issues",
    "assumption": "assumptions",
    "dependency": "dependencies",
}
_SETTLED_REGISTER_STATUSES = {
    "risk": {"closed", "mitigated", "cancelled", "archived", "retired"},
    "issue": {"closed", "accepted", "cancelled", "archived", "retired"},
}
_SETTLED_OTHER = {"accepted", "met", "satisfied", "closed", "cancelled", "archived", "retired"}


def _lowered(value: Any) -> str:
    return str(value or "").strip().lower()


def _register_row_is_open(row: dict[str, Any]) -> bool:
    """`register_row_is_open`: the status is not one of the kind's settled ones."""
    settled = _SETTLED_REGISTER_STATUSES.get(str(row.get("kind")), _SETTLED_OTHER)
    return _lowered(row.get("status")) not in settled


def _register_row_satisfies(row: dict[str, Any]) -> bool:
    """`register_row_satisfies`: a settled row with text, not archived or retired."""
    return (
        bool(str(row.get("body") or "").strip())
        and not _register_row_is_open(row)
        and _lowered(row.get("status")) not in ("archived", "retired")
    )


def _line_states_no_register_rows(line: str, kind: str) -> bool:
    """`line_states_no_register_rows`: the line says the project had no row of this kind."""
    padded = " " + " ".join(re.findall(r"[a-z0-9]+", line.lower())) + " "
    plural = _REGISTER_KINDS[kind]
    phrases = [f"no {kind} row", f"no {kind} rows", f"no open {plural} rows"]
    phrases += [f"no open {kind} row", f"no open {kind} rows"]
    for name in (kind, plural):
        phrases += [f"no open {name}", f"no {name} recorded", f"{name} none"]
        phrases += [f"none recorded for {name}", f"none recorded for the {name}"]
        phrases += [f"none for {name}", f"none for the {name}"]
    return any(f" {phrase} " in padded for phrase in phrases)


def _register_problems(rows: list[dict[str, Any]], review_lines: list[str]) -> list[str]:
    """Open rows, and each kind with no settled row and no statement that there were none."""
    problems: list[str] = []
    for kind in _REGISTER_KINDS:
        of_kind = [row for row in rows if str(row.get("kind")) == kind]
        open_rows = [row for row in of_kind if _register_row_is_open(row)]
        if open_rows:
            listed = ", ".join(
                f"{row.get('code') or row.get('title')} ({row.get('id')}, status {row.get('status')!r})"
                for row in open_rows
            )
            problems.append(f"the project holds open {kind} register rows ({listed})")
        elif not any(_register_row_satisfies(row) for row in of_kind) and not any(
            _line_states_no_register_rows(line, kind) for line in review_lines
        ):
            problems.append(
                f"the project has no {kind} register row with text, and no closure review states "
                "that there were none"
            )
    return problems


def _node_ids(values: Any) -> set[str]:
    return {_lowered(value) for value in values if _lowered(value)}


def _scope_node_ids(nodes: Any) -> set[str]:
    """The work-package and deliverable ids of a plan; phases are not scope."""
    return _node_ids(
        node.get("id")
        for node in (nodes if isinstance(nodes, list) else [])
        if isinstance(node, dict) and str(node.get("kind")) in ("work_package", "deliverable")
    )


def _approved_changes(
    registers: list[dict[str, Any]], approvals: list[dict[str, Any]]
) -> list[dict[str, Any]]:
    """`approved_changes_tx`: one entry per approved `change` gate, with the ids it covers. The
    register row's own status and text approve and cover nothing."""
    rows = {str(row.get("id")): row for row in registers if str(row.get("kind")) == "change"}
    changes = []
    for gate in approvals:
        meta = gate.get("meta") if isinstance(gate.get("meta"), dict) else {}
        row = rows.get(str(meta.get("change_id") or ""))
        if row is None or gate.get("gate") != "change" or gate.get("status") != "approved":
            continue
        covers = meta.get("covers_node_ids")
        changes.append(
            {
                "id": str(row.get("id")),
                "baseline_ref": str(row.get("baseline_ref") or ""),
                "covers": _node_ids(covers if isinstance(covers, list) else []),
            }
        )
    return changes


def _wbs_closure_problems(
    wbs: list[dict[str, Any]], changes: list[dict[str, Any]]
) -> list[str]:
    """Each work package and deliverable that is neither accepted nor cancelled under an approved
    change covering it."""
    covered = set().union(*(change["covers"] for change in changes))
    problems: list[str] = []
    for node in wbs:
        kind, status = str(node.get("kind")), _lowered(node.get("status"))
        if kind not in ("work_package", "deliverable") or status == "accepted":
            continue
        if status == "cancelled" and _lowered(node.get("id")) in covered:
            continue
        problems.append(f"the {kind} {node.get('id')} is not done (status {node.get('status')})")
    return problems


def _latest_first(baselines: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """The approved baselines, newest first."""
    return sorted(
        (row for row in baselines if row.get("approved_by")),
        key=lambda row: (str(row.get("taken_at") or ""), str(row.get("id") or "")),
        reverse=True,
    )


def _scope_change_problem(
    wbs: list[dict[str, Any]],
    baselines: list[dict[str, Any]],
    changes: list[dict[str, Any]],
    approvals: list[dict[str, Any]],
) -> tuple[str, str]:
    """`scope_change_uncovered_tx`: `(verdict, reason)`.

    UNKNOWN when a re-baseline names no change on its approval request and the snapshot does not
    carry the baseline row's own `change_id`, which the engine also reads.
    """
    scopes = _latest_first([row for row in baselines if str(row.get("kind")) == "scope"])
    if not scopes:
        return PASS, ""
    newest = scopes[0]
    previous = next(
        (r for r in scopes[1:] if str(r.get("taken_at") or "") < str(newest.get("taken_at") or "")),
        None,
    )
    current = _scope_node_ids(wbs)

    def planned(baseline: dict[str, Any]) -> set[str]:
        frozen = baseline.get("snapshot")
        return _scope_node_ids(frozen.get("wbs") if isinstance(frozen, dict) else None)

    def tied(change: dict[str, Any], baseline: dict[str, Any]) -> bool:
        return change["baseline_ref"] == str(baseline.get("id")) or (
            baseline.get("change_id") is not None and change["id"] == str(baseline["change_id"])
        )

    reference, undecided = newest, False
    if previous is not None:
        gates = [
            gate
            for gate in approvals
            if gate.get("gate") == "baseline"
            and gate.get("status") == "approved"
            and str((gate.get("meta") or {}).get("baseline_id") or "") == str(newest.get("id"))
        ]
        gate = max(
            gates, key=lambda g: (str(g.get("created_at") or ""), str(g.get("id") or "")), default={}
        )
        requested = str((gate.get("meta") or {}).get("change_id") or "")
        distinct = str(gate.get("requested_by") or newest.get("taken_by") or "") != str(
            newest.get("approved_by")
        )
        compliant = distinct and any(
            change["id"] == str(newest.get("change_id") or "")
            or (change["id"] == requested and change["baseline_ref"] == str(previous.get("id")))
            for change in changes
        )
        if compliant and current <= planned(newest):
            return PASS, ""
        if not compliant:
            reference = previous
            undecided = distinct and "change_id" not in newest
    covered = set().union(
        *(
            change["covers"]
            for change in changes
            if tied(change, newest) or (previous is not None and tied(change, previous))
        )
    )
    uncovered = sorted((planned(reference) ^ current) - covered)
    if not uncovered:
        return PASS, ""
    if undecided:
        return UNKNOWN, (
            f"the snapshot does not carry the change that caused scope baseline {newest.get('id')}"
        )
    return FAIL, (
        f"the scope differs from its approved scope baseline {reference.get('id')}: the node ids "
        f"not covered by an approved change are ({', '.join(uncovered)})"
    )


def _output_class_problem(
    project_row: dict[str, Any], standard_path: Path | None = None
) -> str | None:
    """H8 (anchor #4725): a non-exempt programme project's track must select an output class."""
    project = project_row if isinstance(project_row, dict) else {}
    if not project.get("programme_id"):
        return None
    meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
    if str(meta.get("measured_status") or "") == "archived" or str(
        meta.get("viability") or ""
    ) in ("fold", "close-by-decision"):
        return None
    path = (
        Path(standard_path)
        if standard_path is not None
        else ROOT / "seed" / "output-standard.json"
    )
    try:
        standard = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return f"the output standard at {path} is unreadable: {error}"
    facts = {
        "key": project.get("key"),
        "track": meta.get("track"),
        "status": project.get("status"),
        "measured_status": meta.get("measured_status"),
    }
    for cls in standard.get("classes") or []:
        when = cls.get("when") if isinstance(cls, dict) else None
        if isinstance(when, dict) and all(facts.get(key) == value for key, value in when.items()):
            return None
    return f"track {meta.get('track')!r} has no output class in the output standard"


def _baseline_plan_problems(vp: Any, baselines: list[dict[str, Any]]) -> list[str]:
    """The latest approved baseline of each kind must freeze a work package and a deliverable."""
    latest: dict[str, dict[str, Any]] = {}
    for row in _latest_first(baselines):
        latest.setdefault(str(row.get("kind") or ""), row)
    return [
        f"the approved {kind} baseline {row.get('id')} is over an empty plan: {gap}"
        for kind, row in sorted(latest.items())
        if (gap := vp._baseline_plan_problem(row.get("snapshot"))) is not None
    ]
def _closing_gates(approvals: list[dict]) -> list[dict]:
    """The approvals without the closure gates that the engine does not count.

    `latest_gate_tx` (crates/actions/src/pm/mod.rs) leaves out a closure gate that names no closure
    asset: it cannot close a project, so it does not hide the gate that can. A rejected one counts,
    because a person refused the closure. As in SQL, only an absent or null value is no asset; an
    empty text is a value.
    """

    def counts(gate: dict) -> bool:
        meta = gate.get("meta") if isinstance(gate.get("meta"), dict) else {}
        return (
            str(gate.get("gate")) != "closure"
            or str(gate.get("status")) == "rejected"
            or meta.get("closure_asset_id") is not None
        )

    return [gate for gate in approvals if counts(gate)]


def _closure_gate_problem(ct: Any, project: dict, approvals: list[dict]) -> str | None:
    """The engine reads the newest closure gate since the last reopening, whatever its status."""
    since = (project.get("meta") or {}).get("reopened_at")
    gates = [
        gate
        for gate in approvals
        if str(gate.get("gate")) == "closure"
        and str(gate.get("project_id")) == str(project.get("id"))
        and (not since or ct._time_key(gate.get("created_at")) > ct._time_key(since))
    ]
    if not gates:
        return "no closure gate" + (" since the project was reopened" if since else " for the project")
    newest = max(gates, key=lambda gate: (ct._time_key(gate.get("created_at")), str(gate.get("id"))))
    if str(newest.get("status")) != "approved":
        return f"the latest closure gate {newest.get('id')} is {newest.get('status')}, not approved"
    return None


def _closure_decision_problems(
    ct: Any,
    project: dict,
    gate: dict,
    gate_decisions: list[dict],
    persons: set[str],
    approvals: list[dict],
    decisions: list[dict],
    baselines: list[dict],
) -> list[str]:
    """What else the engine refuses in an approved closure gate: its requester decided it first, or
    a person decided it before the current scope baseline was approved.

    A closed project is already decided, so a later baseline does not make its closure outdated.
    The snapshot does not publish when a baseline without an approval gate was last written; its
    `taken_at` stands in for that.
    """
    found: list[str] = []

    def at(item: dict) -> tuple:
        return ct._time_key(item.get("created_at"))

    approving = sorted(
        (d for d in gate_decisions if str(d.get("decision") or "").lower() == "approve"),
        key=lambda d: (at(d), str(d.get("approver_id"))),
    )
    requester = str(gate.get("requested_by") or "")
    if approving and requester and str(approving[0].get("approver_id")) == requester:
        found.append(f"the closure gate {gate.get('id')} was decided by its requester")
    scope = [b for b in baselines if str(b.get("kind")) == "scope" and b.get("approved_by")]
    by_person = [d for d in approving if str(d.get("approver_id") or "").lower() in persons]
    if str(project.get("status")) in ("closed", "archived") or not scope or not by_person:
        return found
    baseline = max(scope, key=lambda b: (ct._time_key(b.get("taken_at")), str(b.get("id"))))
    gates = {
        str(a.get("id"))
        for a in approvals
        if str(a.get("gate")) == "baseline"
        and str(a.get("status")) == "approved"
        and str((a.get("meta") or {}).get("baseline_id")) == str(baseline.get("id"))
    }
    approved_at = max(
        (
            at(d)
            for d in decisions
            if str(d.get("approval_id")) in gates
            and str(d.get("decision") or "").lower() == "approve"
        ),
        default=ct._time_key(baseline.get("taken_at")),
    )
    if at(by_person[0]) < approved_at:
        found.append(
            f"the closure gate {gate.get('id')} was decided before the scope baseline "
            f"{baseline.get('id')} was approved"
        )
    return found


def _load_decider_kind():
    """Load the shared decision check (`scripts/ci/decider_kind.py`) by path (#4616)."""
    import importlib.util

    path = ROOT / "scripts" / "ci" / "decider_kind.py"
    spec = importlib.util.spec_from_file_location("nine_gate_decider_kind", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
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
    * the latest closure gate is approved by a distinct approver, carries the approval of a
      person (the account's kind, not only the decision's label), names an approved closure asset whose owner is not the approver, and (programme
      project) cites a published standing delegation;
    * the project's tranche is live: a paused, stopped, retired or absent tranche is refused,
      and the state of other tranches does not matter;
    * the charter gate is approved; the scope, schedule and cost baselines are approved and each
      freezes a work package and a deliverable; the project has an output class; a deliverable is
      accepted and no work package or deliverable is open; the scope change since the baseline is
      covered by approved changes; none of the four running registers (risk, issue, assumption,
      dependency) holds an open row, and each holds a settled row with text or a closure review
      states that there were none (an archived or folded project is exempt from this set);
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
    undecided: list[str] = []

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
    review_lines: list[str] = []
    reopened_at = meta.get("reopened_at")
    for review in reviews:
        if not review.get("published"):
            continue
        source = review.get("html")
        if not isinstance(source, str):
            continue
        # A review published before the project was reopened does not count.
        if not reopened_at or ct._time_key(review.get("published_at")) >= ct._time_key(reopened_at):
            review_lines += source.splitlines() + ct._html_lines(source)
        items = ct.closure_review_open_items(source)
        if items:
            text = f"closure review {review.get('id')} lists an open item: {items[0]}"
            if text not in problems:
                problems.append(text)

    # the project's baselines, for the closure decision's age and for 6-8
    baselines = [
        b
        for b in (msp.get("project_baselines") or [])
        if isinstance(b, dict) and str(b.get("project_id")) == project_id
    ]

    # 3. closure gate: distinct approver, a person's decision, approved closure asset, delegation
    closing = _closing_gates(approvals)
    gate = ct.closure_gate_result(project_id, closing, decisions)
    current = _closure_gate_problem(ct, row, closing)
    if current:
        problems.append(current)
    elif not gate.ok:
        problems.append(gate.problem or "no approved closure gate for the project")
    else:
        gate_id = str(gate.gate_id or "")
        gate_row = snap.approval_by_id(gate_id) or {}
        gate_meta = gate_row.get("meta") if isinstance(gate_row.get("meta"), dict) else {}
        gate_decisions = snap.decisions(gate_id)
        # By default, until the tenant setting of #4717 exists, a closure needs a person's
        # approval: the label alone does not show who did, so the account behind the decision is
        # read as well (#4616).
        dk = _load_decider_kind()
        accounts = dk.account_kinds(people=work.get("people") or [])
        persons = {
            dk.approver_of(d)
            for d in gate_decisions
            if str(d.get("decision") or "").lower() == "approve"
            and dk.decided_by_person(d, accounts)
        }
        required = max(int(gate_row.get("required_decisions") or 1), 1)
        if len(persons) < required:
            recorded = sorted(
                {
                    f"{dk.label_of(d) or 'unlabelled'} by "
                    f"{accounts.get(dk.approver_of(d), 'an unknown')} account"
                    for d in gate_decisions
                }
            ) or ["none"]
            problems.append(
                f"the closure gate {gate_id} carries {len(persons)} of {required} "
                f"approvals by a person (by default until the tenant setting of #4717 exists; "
                f"decisions recorded: {', '.join(recorded)})"
            )
        problems.extend(
            _closure_decision_problems(
                ct, row, gate_row, gate_decisions, persons, approvals, decisions, baselines
            )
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
            if str(asset.get("kind")) != "closure" or str(asset.get("project_id")) != str(row.get("id")):
                problems.append(f"the asset {asset_id} is not a closure of this project")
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

    # 4. the project's tranche is live (the engine's assert_project_tranche_can_close_tx). Tranches
    #    run and close side by side, so a lower-numbered open tranche does not matter (#4597).
    if row.get("programme_id"):
        programme_id = str(row.get("programme_id") or "")
        number, tranche_id = meta.get("tranche"), row.get("tranche_id")
        # As in `project_tranche_state_tx`: the project's own tranche_id wins over its meta.
        project_tranche = next(
            (
                t
                for t in (msp.get("tranches") or [])
                if isinstance(t, dict)
                and (not t.get("programme_id") or str(t.get("programme_id")) == programme_id)
                and (str(t.get("id")) == str(tranche_id) if tranche_id else t.get("number") == number)
            ),
            None,
        )
        state = str((project_tranche or {}).get("state") or "")
        if project_tranche is None or state in {"retired", "paused", "stopped"}:
            named = (project_tranche or {}).get("number", number)
            problems.append(
                f"the project's tranche {named} is {state or 'absent'}; a project in a paused, "
                "stopped, retired or undeclared tranche cannot close"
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
        changes = _approved_changes(registers, approvals)
        problems += _baseline_plan_problems(vp, baselines)
        problems += _wbs_closure_problems(wbs, changes)
        scope_verdict, scope_reason = _scope_change_problem(wbs, baselines, changes, approvals)
        if scope_verdict != PASS:
            (undecided if scope_verdict == UNKNOWN else problems).append(scope_reason)
        problems += _register_problems(registers, review_lines)
        class_problem = _output_class_problem(row)
        if class_problem:
            problems.append(class_problem)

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
            "exit": 1 if problems or undecided else 0,
            "path": None,
            "detail": (problems + undecided + ["all composed close preconditions hold"])[0],
        }
    ]
    if problems:
        return FAIL, "; ".join(problems), components
    if undecided:
        return UNKNOWN, "; ".join(undecided), components
    return (
        PASS,
        "the composed engine close preconditions hold (closure outputs, closure review, closure "
        "gate with a human decision and delegation, tranche, charter, baselines, deliverable, "
        "registers, contract, artefacts, no open card or run)",
        components,
    )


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
    if args.attestation:
        argv += ["--attestation", str(Path(args.attestation).resolve())]
        if args.merge_sha:
            argv += ["--merge-sha", str(args.merge_sha)]
    result = _run(argv)
    receipt_path = receipts_dir / f"{key}.json"
    receipt, problem = _load_json(receipt_path) if receipt_path.is_file() else (None, "no receipt written")
    return result, receipt, receipt_path, problem


def _run_tranche_exit(tranche: int, args: argparse.Namespace, out: Path, receipts_dir: Path):
    json_out = out / f"tranche-{tranche}.json"
    argv = [
        sys.executable,
        str(ROOT / "scripts" / "check-tranche-exit.py"),
        "--tranche", str(tranche),
        "--snapshot", str(Path(args.snapshot).resolve()),
        "--evidence-dir", str(receipts_dir.resolve()),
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
    live, active_reason, sequencing_table = _load_sequencing(snapshot, programme, msp)
    active = live[0] if len(live) == 1 else None

    out = Path(args.out).resolve() if args.out else Path(tempfile.mkdtemp(prefix="nine-gate-"))
    out.mkdir(parents=True, exist_ok=True)
    receipts_dir = Path(args.receipts_dir).resolve() if args.receipts_dir else (out / "receipts")

    closure_result = _run_closure_open_items(args)
    work_doc, work_problem = _load_json(snapshot / "work.json")
    work_doc = work_doc if isinstance(work_doc, dict) else None
    standard_doc, standard_problem = _load_json(Path(args.standard))
    standard_doc = standard_doc if isinstance(standard_doc, dict) else {}
    published_pairs, outputs_problem = _load_outputs(Path(args.closure_outputs).resolve())
    registry_path = Path(args.closure_registry) if args.closure_registry else None
    owners_path = Path(args.closure_owners) if args.closure_owners else None
    closure_input_available = bool(
        (registry_path is not None and registry_path.is_file())
        or (owners_path is not None and owners_path.is_file())
    )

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

    def tranche_exit_for(number: int) -> dict[str, Any]:
        if number not in tranche_exit:
            result, report, report_path = _run_tranche_exit(number, args, out, receipts_dir)
            tranche_exit[number] = {
                "result": result,
                "report": report,
                "path": report_path,
            }
        return tranche_exit[number]

    claims, claims_problem = _claims_rows(Path(args.claims_ledger))
    claims_global = _claims_global_check(args)

    result_doc: dict[str, Any] = {
        "schema": SCHEMA,
        "generated_at": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "snapshot": {"path": _display(snapshot), "git_sha": sha},
        "merge_sha": merge_sha,
        "sequencing": {
            "active_tranche": active,
            "work_tranches": live,
            "reason": active_reason,
        },
        "closure_open_items": {
            "exit": closure_result["exit"],
            "stderr": closure_result["stderr"],
            "retained_input": closure_input_available,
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
        if not live:
            gates["G3"] = _gate(UNKNOWN, "wbs-accepted-without-verified-dod", sha=sha,
                                detail=f"sequencing fail-open: {active_reason}")
        elif sequencing_table is None:
            gates["G3"] = _gate(UNKNOWN, "wbs-accepted-without-verified-dod", sha=sha,
                                detail="sequencing table unavailable")
        else:
            wp_problems, wp_unknowns = _accepted_wp_problems(
                sequencing_table, msp, programme, work_doc, Path(args.repo_root), key
            )
            scope_problems, scope_unknowns = _package_scope_problems(msp, project)
            wp_problems, wp_unknowns = scope_problems + wp_problems, scope_unknowns + wp_unknowns
            components = [
                _comp(
                    "snapshot wbs_nodes + work.json",
                    None,
                    _display(Path(args.snapshot) / "msp.json"),
                    problem,
                )
                for problem in wp_problems + wp_unknowns
            ]
            if not components:
                components.append(
                    _comp(
                        "snapshot wbs_nodes + work.json",
                        None,
                        _display(Path(args.snapshot) / "work.json"),
                        f"no accepted work_package without verified DoD for {key}",
                    )
                )
            if wp_problems:
                gates["G3"] = _gate(FAIL, "wbs-accepted-without-verified-dod", sha=sha,
                                    receipt=_display(Path(args.snapshot) / "msp.json"),
                                    detail="; ".join(wp_problems), components=components)
            elif wp_unknowns:
                gates["G3"] = _gate(UNKNOWN, "wbs-accepted-without-verified-dod", sha=sha,
                                    receipt=_display(Path(args.snapshot) / "work.json"),
                                    detail="; ".join(wp_unknowns), components=components)
            else:
                gates["G3"] = _gate(PASS, "wbs-accepted-without-verified-dod", sha=sha,
                                    receipt=_display(Path(args.snapshot) / "msp.json"),
                                    detail=f"no accepted work_package without verified DoD for {key}; sequencing live tranches {live}",
                                    components=components)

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

        # ── G5 conformance clean (retained snapshot checks) ──────────────────────────
        if not standard_doc:
            gates["G5"] = _gate(UNKNOWN, "snapshot-conformance", sha=sha,
                                detail=f"standard unreadable: {standard_problem or 'none'}")
        elif outputs_problem:
            gates["G5"] = _gate(UNKNOWN, "snapshot-conformance", sha=sha,
                                detail=f"outputs index unreadable: {outputs_problem}")
        else:
            gap_problems = _conformance_gaps(project, programme, standard_doc, published_pairs)
            components = [
                _comp("snapshot closure/outputs", None, _display(Path(args.closure_outputs)),
                      problem)
                for problem in gap_problems
            ]
            if not gap_problems:
                components.append(
                    _comp("snapshot closure/outputs", None, _display(Path(args.closure_outputs)),
                          f"no P0/P1 conformance gap attributed to {key} (retained closure + outputs rules)")
                )
            if gap_problems:
                gates["G5"] = _gate(FAIL, "snapshot-conformance", sha=sha,
                                    receipt=_display(Path(args.closure_outputs)),
                                    detail="; ".join(gap_problems), components=components)
            else:
                gates["G5"] = _gate(PASS, "snapshot-conformance", sha=sha,
                                    receipt=_display(Path(args.closure_outputs)),
                                    detail=f"no P0/P1 conformance gap attributed to {key} (retained closure + outputs rules)",
                                    components=components)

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
        elif not closure_input_available:
            gates["G6"] = _gate(UNKNOWN, "closure-open-items.py", sha=sha,
                                detail="no retained closure owner-state input (registry or owners supplement); closure-open-items fails closed for issue carriers",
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
        if not live:
            gates["G8"] = _gate(UNKNOWN, "check-tranche-exit.py", sha=sha,
                                detail=f"sequencing fail-open: {active_reason}")
        elif tranche is None:
            gates["G8"] = _gate(UNKNOWN, "check-tranche-exit.py", sha=sha,
                                detail=f"project {key} names no tranche")
        elif tranche not in live:
            gates["G8"] = _gate(FAIL, "sequencing.py", sha=sha,
                                detail=f"project {key} is in tranche {tranche}, which is not a work-authorised live tranche ({live})")
        else:
            entry = tranche_exit_for(tranche)
            te_result = entry.get("result") or {"exit": None, "stderr": ""}
            te_report = entry.get("report") or {}
            te_path = _display(entry["path"]) if entry.get("path") else None
            if te_result["exit"] == 0:
                gates["G8"] = _gate(PASS, "check-tranche-exit.py", exit_code=0, receipt=te_path, sha=sha,
                                    detail=f"tranche {tranche} exit criteria hold at {sha}")
            elif te_result["exit"] == 1:
                blocking = "; ".join(str(line) for line in (te_report.get("blocking") or []))
                gates["G8"] = _gate(FAIL, "check-tranche-exit.py", exit_code=1, receipt=te_path, sha=sha,
                                    detail=f"tranche {tranche} not ready: {_tail(blocking, 240)}")
            else:
                gates["G8"] = _gate(UNKNOWN, "check-tranche-exit.py", exit_code=te_result["exit"],
                                    receipt=te_path, sha=sha,
                                    detail=f"check-tranche-exit exit {te_result['exit']}: {_tail(te_result['stderr'] or te_result['stdout'], 200)}")

        # ── G9 benefit measurement ───────────────────────────────────────────────────
        # #4290 added the per-project `benefit_measurement` gate (the recorded transition);
        # `benefit_baseline` is the older global baseline check some manifests still declare.
        benefit_rows = _rows(receipt, checks=frozenset({"benefit_measurement"}))
        if not benefit_rows:
            benefit_rows = _rows(receipt, checks=frozenset({"benefit_baseline"}))
        components = [
            _comp("verify-project.py", vp_result["exit"], receipt_display, _row_label(row))
            for row in benefit_rows
        ]
        if receipt is None:
            gates["G9"] = _gate(UNKNOWN, "verify-project.py benefit_measurement",
                                exit_code=vp_result["exit"], sha=sha,
                                detail=f"no receipt: {receipt_problem or 'none written'}", components=components)
        elif not benefit_rows:
            gates["G9"] = _gate(UNKNOWN, "verify-project.py benefit_measurement",
                                exit_code=vp_result["exit"], receipt=receipt_display, sha=sha,
                                detail="no per-project benefit measurement checker: manifest declares no benefit_measurement or benefit_baseline check (B6a #4290 / benefits.measure)",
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

    # #4677: the gate is blocking — any FAIL or UNKNOWN gate fails the CI check naming the gate.
    failed = [
        f"{key}:{gate_id}={project['gates'][gate_id]['verdict']}"
        for key, project in result_doc["projects"].items()
        for gate_id in GATES
        if project["gates"][gate_id]["verdict"] in (FAIL, UNKNOWN)
    ]
    return result_doc, (1 if failed else 0)


def render_text(doc: dict[str, Any]) -> str:
    lines = [f"nine-gate evaluation  snapshot={doc['snapshot']['git_sha']}  merge_sha={doc['merge_sha']}"]
    seq = doc.get("sequencing") or {}
    if not seq.get("work_tranches"):
        lines.append(f"  sequencing: fail-open ({seq.get('reason')})")
    else:
        lines.append(f"  sequencing: work-authorised tranches {seq.get('work_tranches')}")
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
                        help="the receipts directory the tranche-exit gate reads (read-only)")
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
    parser.add_argument("--attestation", default=None,
                        help="the test record of the checked commit, passed on to verify-project.py")
    parser.add_argument("--closure-seed", default=str(ROOT / "docs" / "evidence" / "closure-open-items.json"))
    parser.add_argument("--closure-outputs", default=str(ROOT / "docs" / "design" / "docs"))
    parser.add_argument("--closure-registry", default=str(ROOT / "docs" / "design" / "data" / "programme.json"),
                        help="retained issue-state registry passed to closure-open-items.py (default the snapshot programme.json embedded issue_registry; an empty value disables it)")
    parser.add_argument("--closure-owners", default=str(ROOT / "docs" / "evidence" / "closure-open-owners.json"))
    parser.add_argument("--receipts-dir", default=None,
                        help="where verify-project writes its receipts; default <out>/receipts (the repository is never written)")
    parser.add_argument("--out", default=None, help="the directory for the tranche report and receipts (default a temp dir)")
    parser.add_argument("--json", action="store_true", help="print the machine record as JSON")
    parser.add_argument("--json-out", default=None, help="also write the machine record to this path")
    parser.add_argument("--quiet", action="store_true", help="print nothing to stdout")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    doc, code = evaluate(args)
    if docs_missing := (code == 2 and not doc):
        return code
    if args.json_out:
        Path(args.json_out).write_text(json.dumps(doc, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    if not args.quiet:
        if args.json:
            print(json.dumps(doc, indent=2, sort_keys=True))
        else:
            print(render_text(doc))
    if code != 0:
        for key, project in (doc.get("projects") or {}).items():
            for gate_id in GATES:
                row = (project.get("gates") or {}).get(gate_id) or {}
                if row.get("verdict") in (FAIL, UNKNOWN):
                    print(
                        f"nine_gate_evaluator: FAILED {key} {gate_id} {row.get('verdict')}: "
                        f"{row.get('detail')}",
                        file=sys.stderr,
                    )
    return code


if __name__ == "__main__":
    sys.exit(main())
