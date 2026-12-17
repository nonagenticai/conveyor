#!/usr/bin/env python3
"""Executable acceptance for S01's declared gate.

The declared gate is:

    The decision record states what is observable and marks the rest not recoverable;
    the project re-closes through the one gate.

This check is deliberately stronger than a substring scan of the project's pages. It reads the
snapshot the verifier is running against (``VERIFY_SNAPSHOT``, or ``--snapshot``) and proves all
three clauses of the gate from the record itself:

1. The project's published ``closure-review`` page (the decision record closure review) states
   what is observable: it names the decision (CSR) and the ADR measured table (ADR 0001).
2. The same closure-review page marks the values nobody can now establish as not recoverable:
   it carries the explicit "Metrics 5–7 are not recoverable" statement.
3. The project closed through the one gate: the project row is closed and its latest approved
   closure gate carries an approve decision by an approver distinct from the requester (and,
   when the gate records a target, the target is this project's close).

A page that merely repeats the gate sentence in another output no longer satisfies the check,
and a closure gate decided by its requester no longer passes.

Usage:
    python3 scripts/check-s01-decision-record.py
    python3 scripts/check-s01-decision-record.py --snapshot /tmp/snap/data
    python3 scripts/check-s01-decision-record.py --self-test
"""

from __future__ import annotations

import argparse
import html
import json
import os
import re
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_SNAPSHOT = ROOT / "docs" / "design" / "data"
PROJECT_KEY = "S01"
PROJECT_ID = "01a1d039-0d27-724c-9bae-af96b2d926b1"
TAG = re.compile(r"<[^>]+>")
SCRIPT_STYLE = re.compile(r"<(script|style)\b[^>]*>.*?</\1>", re.IGNORECASE | re.DOTALL)
NOT_RECOVERABLE_METRICS = re.compile(
    r"metrics\s+5\s*[–—-]\s*7\s+are\s+not\s+recoverable", re.IGNORECASE
)


class Refusal(RuntimeError):
    """The snapshot does not discharge S01's declared gate."""


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError as error:
        raise Refusal(f"{path} is missing") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path} is not JSON: {error}") from error


def read_outputs(snapshot: Path) -> list[dict[str, Any]]:
    path = snapshot.parent / "docs" / "outputs.js"
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError as error:
        raise Refusal(f"{path} is missing (the snapshot output index)") from error
    marker = text.rfind("window.CONVEYOR_OUTPUTS")
    start = text.find("{", marker if marker >= 0 else 0)
    end = text.rfind("}")
    if marker < 0 or start < 0 or end < start:
        raise Refusal(f"{path} carries no CONVEYOR_OUTPUTS assignment")
    try:
        value = json.loads(text[start : end + 1])
    except json.JSONDecodeError as error:
        raise Refusal(f"{path} is not JSON: {error}") from error
    outputs = value.get("outputs") if isinstance(value, dict) else None
    if not isinstance(outputs, list):
        raise Refusal(f"{path} does not carry an outputs array")
    return outputs


def page_path(snapshot: Path, entry: dict[str, Any]) -> Path:
    raw = str(entry.get("path") or "")
    if not raw:
        raise Refusal(f"output {entry.get('id')} carries no path")
    candidate = snapshot.parent / raw
    if candidate.is_file():
        return candidate
    fallback = snapshot.parent / "docs" / Path(raw).name
    if fallback.is_file():
        return fallback
    raise Refusal(f"output {entry.get('id')} names a missing page: {raw}")


def page_text(path: Path) -> str:
    raw = path.read_text(encoding="utf-8", errors="replace")
    raw = SCRIPT_STYLE.sub(" ", raw)
    text = html.unescape(TAG.sub(" ", raw))
    return re.sub(r"\s+", " ", text).strip()


def timestamp(value: Any) -> datetime:
    try:
        parsed = datetime.fromisoformat(str(value).replace("Z", "+00:00"))
    except (TypeError, ValueError):
        return datetime.min.replace(tzinfo=timezone.utc)
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=timezone.utc)
    return parsed


def check_closure_gate(snapshot: Path, row: dict[str, Any]) -> None:
    work = read_json(snapshot / "work.json")
    gates = [
        gate
        for gate in work.get("approvals", [])
        if gate.get("project_id") == row.get("id")
        and gate.get("gate") == "closure"
        and gate.get("status") == "approved"
    ]
    if not gates:
        raise Refusal("no approved closure gate for S01")
    gate = max(gates, key=lambda item: timestamp(item.get("created_at")))
    decisions = [
        decision
        for decision in work.get("approval_decisions", [])
        if decision.get("approval_id") == gate.get("id")
        and decision.get("decision") == "approve"
        and decision.get("approver_id")
        and decision.get("approver_id") != gate.get("requested_by")
    ]
    if not decisions:
        raise Refusal(
            f"closure gate {gate.get('id')} carries no approve decision by an approver "
            "other than its requester"
        )
    target = (gate.get("meta") or {}).get("target")
    expected = f"project/{row.get('id')}/close"
    if target and str(target) != expected:
        raise Refusal(f"closure gate {gate.get('id')} targets {target}, not {expected}")


def check(snapshot: Path) -> dict[str, Any]:
    programme = read_json(snapshot / "programme.json")
    rows = programme.get("projects") if isinstance(programme, dict) else None
    row = next(
        (item for item in rows or [] if isinstance(item, dict) and item.get("key") == PROJECT_KEY),
        None,
    )
    if row is None:
        raise Refusal("the snapshot carries no S01 project row")
    if str(row.get("status")) != "closed":
        raise Refusal(f"S01 is {row.get('status')!r}, not closed through its one gate")

    record = (row.get("meta") or {}).get("decision_record")
    if not isinstance(record, dict):
        raise Refusal("the S01 project row carries no decision_record")
    if str(record.get("schema") or "") != "project-decision-record/1":
        raise Refusal(f"the decision_record schema is {record.get('schema')!r}")
    if not str(record.get("summary") or "").strip():
        raise Refusal("the decision_record carries no summary")
    if not record.get("evidence"):
        raise Refusal("the decision_record carries no evidence")

    outputs = read_outputs(snapshot)
    reviews = [
        entry
        for entry in outputs
        if entry.get("project_id") == row.get("id")
        and entry.get("category") == "closure-review"
        and entry.get("path")
    ]
    if not reviews:
        raise Refusal("S01 publishes no closure-review decision record")
    # Every published closure-review page must state both halves of the gate; if the project
    # publishes a superseding closure review, all of them are checked, not whichever sorts first.
    for entry in reviews:
        text = page_text(page_path(snapshot, entry))
        lowered = text.lower()
        if len(text) < 100:
            raise Refusal(
                f"closure-review {entry.get('id')} is a thin placeholder ({len(text)} chars)"
            )
        if "observable" not in lowered:
            raise Refusal(
                f"closure-review {entry.get('id')} does not state what is observable"
            )
        if "csr" not in lowered or not (
            "adr 0001" in lowered or "0001-ui-stack" in lowered
        ):
            raise Refusal(
                f"closure-review {entry.get('id')} does not state the recorded decision "
                "(CSR, ADR 0001)"
            )
        if "not recoverable" not in lowered:
            raise Refusal(
                f"closure-review {entry.get('id')} does not mark the rest not recoverable"
            )
        if not NOT_RECOVERABLE_METRICS.search(text):
            raise Refusal(
                f"closure-review {entry.get('id')} does not mark metrics 5–7 as not recoverable"
            )

    check_closure_gate(snapshot, row)
    return {
        "project": PROJECT_KEY,
        "project_id": row.get("id") or PROJECT_ID,
        "closure_reviews": [str(entry.get("id")) for entry in reviews],
        "gate": "closed through the one closure gate",
    }


def self_test() -> int:
    failures: list[str] = []

    def fixture(root: Path, mutate=None) -> Path:
        data = root / "data"
        docs = root / "docs"
        data.mkdir(parents=True)
        docs.mkdir(parents=True)
        programme: dict[str, Any] = {
            "projects": [
                {
                    "key": "S01",
                    "id": PROJECT_ID,
                    "status": "closed",
                    "meta": {
                        "closure_outputs": ["closure-review"],
                        "decision_record": {
                            "schema": "project-decision-record/1",
                            "summary": "S01 is closed through its one gate.",
                            "evidence": [{"kind": "contract", "id": "c1"}],
                        },
                    },
                }
            ]
        }
        work: dict[str, Any] = {
            "approvals": [
                {
                    "id": "gate-1",
                    "project_id": PROJECT_ID,
                    "gate": "closure",
                    "status": "approved",
                    "requested_by": "u-requester",
                    "created_at": "2026-11-21T17:42:39+00:00",
                    "meta": {"target": f"project/{PROJECT_ID}/close"},
                }
            ],
            "approval_decisions": [
                {
                    "approval_id": "gate-1",
                    "decision": "approve",
                    "approver_id": "u-approver",
                }
            ],
        }
        outputs = {
            "schema": "design-outputs/v1",
            "outputs": [
                {
                    "id": "doc-1",
                    "project_id": PROJECT_ID,
                    "project_key": "S01",
                    "category": "closure-review",
                    "path": "docs/output-doc-1.html",
                    "published_at": "2026-12-11T18:16:09+00:00",
                }
            ],
        }
        body = (
            "<main><h1>Closure review — S01</h1>"
            "<p>The observable numbers are ADR 0001's measured table; the decision is CSR.</p>"
            "<p>Open items: Metrics 5–7 are not recoverable: metric 5 was captured once for "
            "CSR and never for SSR; metric 6 was skipped; metric 7's SSR set is two runs.</p>"
            "<p>Decision: close the project.</p></main>"
        )
        if mutate is not None:
            mutate(programme, work, outputs, doc := {"body": body})
            body = doc["body"]
        (data / "programme.json").write_text(json.dumps(programme), encoding="utf-8")
        (data / "work.json").write_text(json.dumps(work), encoding="utf-8")
        (docs / "outputs.js").write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps(outputs) + ";\n", encoding="utf-8"
        )
        (docs / "output-doc-1.html").write_text(body, encoding="utf-8")
        return data

    with tempfile.TemporaryDirectory(prefix="check-s01-decision-record-") as tmp:
        base = Path(tmp)
        ok = fixture(base / "positive")
        result = check(ok)
        if result["project"] != "S01" or result["closure_reviews"] != ["doc-1"]:
            failures.append(f"positive fixture returned an unexpected result: {result!r}")

        def expect_refusal(name: str, mutate, needle: str) -> None:
            case = fixture(base / name, mutate)
            try:
                check(case)
            except Refusal as error:
                if needle not in str(error):
                    failures.append(f"{name}: refusal {error!s} does not name {needle!r}")
            else:
                failures.append(f"{name}: the check passed a fixture it must refuse")

        def drop_not_recoverable(programme, work, outputs, doc) -> None:
            doc["body"] = doc["body"].replace("not recoverable", "recoverable")

        def vague_not_recoverable(programme, work, outputs, doc) -> None:
            doc["body"] = doc["body"].replace(
                "Metrics 5–7 are not recoverable", "Metrics 5–7 were skipped; the rest is not recoverable"
            )

        def drop_observable(programme, work, outputs, doc) -> None:
            doc["body"] = doc["body"].replace("observable", "recorded")

        def drop_decision(programme, work, outputs, doc) -> None:
            doc["body"] = doc["body"].replace("CSR", "SSR").replace("ADR 0001", "the ADR")

        def thin_page(programme, work, outputs, doc) -> None:
            doc["body"] = "<main><p>not recoverable observable CSR ADR 0001</p></main>"

        def missing_closure_review(programme, work, outputs, doc) -> None:
            outputs["outputs"][0]["category"] = "evidence"

        def self_approved_gate(programme, work, outputs, doc) -> None:
            work["approval_decisions"][0]["approver_id"] = "u-requester"

        def no_closure_gate(programme, work, outputs, doc) -> None:
            work["approvals"] = []

        def wrong_target(programme, work, outputs, doc) -> None:
            work["approvals"][0]["meta"]["target"] = "project/other/close"

        def project_active(programme, work, outputs, doc) -> None:
            programme["projects"][0]["status"] = "active"

        def no_decision_record(programme, work, outputs, doc) -> None:
            programme["projects"][0]["meta"].pop("decision_record")

        expect_refusal("missing-not-recoverable", drop_not_recoverable, "not recoverable")
        expect_refusal("vague-not-recoverable", vague_not_recoverable, "metrics 5–7")
        expect_refusal("missing-observable", drop_observable, "what is observable")
        expect_refusal("missing-decision", drop_decision, "recorded decision")
        expect_refusal("thin-page", thin_page, "placeholder")
        expect_refusal("missing-closure-review", missing_closure_review, "closure-review")
        expect_refusal("self-approved-gate", self_approved_gate, "other than its requester")
        expect_refusal("no-closure-gate", no_closure_gate, "no approved closure gate")
        expect_refusal("wrong-target", wrong_target, "targets")
        expect_refusal("project-active", project_active, "not closed")
        expect_refusal("no-decision-record", no_decision_record, "decision_record")

    if failures:
        print("check-s01-decision-record: SELF-TEST FAILED")
        for failure in failures:
            print(f"  - {failure}")
        return 1
    print("check-s01-decision-record: self-test OK (1 positive, 11 refusals)")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--snapshot", type=Path, default=None)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    snapshot = args.snapshot
    if snapshot is None:
        raw = os.environ.get("VERIFY_SNAPSHOT")
        snapshot = Path(raw) if raw else DEFAULT_SNAPSHOT
    try:
        result = check(snapshot)
    except Refusal as error:
        print(f"check-s01-decision-record: {error}", file=sys.stderr)
        return 1
    print(
        f"check-s01-decision-record: PASS project={result['project']} "
        f"closure_reviews={','.join(result['closure_reviews'])} gate={result['gate']}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
