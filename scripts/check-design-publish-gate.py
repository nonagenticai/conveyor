#!/usr/bin/env python3
"""Executable acceptance for DESIGN-PUBLISH's declared gate.

`acceptance/programme/DESIGN-PUBLISH.toml` declares the gate:

    The closure review exists and every declared closure output is published; the project
    re-closes through the one gate.

This check proves both clauses of that gate from the snapshot record (``VERIFY_SNAPSHOT``,
``--snapshot`` or ``docs/design/data``) and the design pack's own executable checks:

1. "The closure review exists and every declared closure output is published" — the project
   publishes at least one ``closure-review`` output whose page exists and carries substantive
   text (not a thin placeholder); every category declared in the project row's
   ``meta.closure_outputs`` has a published output entry (``published_at`` set) with an
   existing page; every published DESIGN-PUBLISH output page exists; and the design pack's
   output-index and data-snapshot checks (``docs/design/scripts/check-outputs.cjs`` and
   ``docs/design/scripts/check-data.cjs``) execute and exit 0.
2. "the project re-closes through the one gate" — the acceptance manifest binds this check
   in ``gate_checks``; the project row is recorded (closed, or active after a governed
   reopen); and its latest approved ``closure`` gate carries an approve decision by an
   approver distinct from its requester, targeting ``project/<id>/close`` when a target is
   recorded. The rule is the same one ``scripts/verify-project.py`` applies in
   ``check_closure_gate`` and ``gate_problem``.

The gate clauses are bound by name to executable checks in ``CLAUSES``; ``--self-test``
proves the mapping and binding and exercises one positive fixture plus refusal fixtures for
each clause and each negative control.

Usage:
    python3 scripts/check-design-publish-gate.py
    python3 scripts/check-design-publish-gate.py --snapshot /tmp/snap/data
    python3 scripts/check-design-publish-gate.py --self-test
"""

from __future__ import annotations

import argparse
import html
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from datetime import datetime, timezone
from pathlib import Path
from typing import Any
import importlib.util


def _load_gate_evidence():
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", Path(__file__).resolve().parent / "ci" / "gate_evidence.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


gate_evidence = _load_gate_evidence()


def _gate_prefix() -> str:
    return str(globals().get("CHECK_ID") or Path(__file__).name)


def _gate_binding_payload() -> dict:
    return gate_evidence.binding_payload(
        globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
    )


def _emit_gate_binding() -> int:
    try:
        payload = _gate_binding_payload()
    except Exception as error:
        print(f"{_gate_prefix()}: cannot compute binding: {error}", file=sys.stderr)
        return 1
    print(json.dumps(payload, indent=2, sort_keys=True))
    return 0

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "acceptance" / "programme" / "DESIGN-PUBLISH.toml"
DEFAULT_SNAPSHOT = ROOT / "docs" / "design" / "data"
CHECK_ID = "DESIGN-PUBLISH-capability-gate"
PROJECT_KEY = "DESIGN-PUBLISH"
PROJECT_ID = "01a1d039-0d39-7414-b43c-450de170ffe1"
PLACEHOLDER = re.compile(r"\b(TODO|TBD|FIXME|PLACEHOLDER|COMING SOON)\b", re.IGNORECASE)
TAG = re.compile(r"<[^>]+>")
SCRIPT_STYLE = re.compile(r"<(script|style)\b[^>]*>.*?</\1>", re.IGNORECASE | re.DOTALL)
JS_SYMBOL = re.compile(r"(?m)^(?:async\s+)?(?:function\s+(\w+)|const\s+(\w+)\s*=)")

#: the manifest gate, clause by clause, bound to the named executable checks that prove it.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "The closure review exists and every declared closure output is published": (
        ("scripts/verify-project.py", "check_closure_outputs"),
        ("docs/design/scripts/check-outputs.cjs", "evaluate"),
        ("scripts/check-design-publish-gate.py", "check_closure_review"),
        ("scripts/check-design-publish-gate.py", "check_declared_outputs"),
    ),
    "the project re-closes through the one gate": (
        ("scripts/verify-project.py", "check_closure_gate"),
        ("scripts/verify-project.py", "gate_problem"),
        ("scripts/check-design-publish-gate.py", "check_closure_gate"),
    ),
}


class Refusal(RuntimeError):
    """The snapshot does not discharge DESIGN-PUBLISH's declared gate."""


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError as error:
        raise Refusal(f"{path} is missing") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path} is not JSON: {error}") from error


def parse_outputs_index(path: Path) -> list[dict[str, Any]]:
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


def visible_text(path: Path) -> str:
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


def manifest() -> dict:
    try:
        return tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
    except FileNotFoundError as error:
        raise Refusal(f"{MANIFEST.relative_to(ROOT)} is missing") from error
    except tomllib.TOMLDecodeError as error:
        raise Refusal(f"{MANIFEST.relative_to(ROOT)} is not TOML: {error}") from error


def gate_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip().rstrip(".").strip() for part in gate.split(";") if part.strip()]


def defined_symbols(path: Path, source: str) -> set[str]:
    if path.suffix in (".cjs", ".js", ".mjs"):
        return {
            first or second
            for first, second in JS_SYMBOL.findall(source)
            if first or second
        }
    return set(re.findall(r"(?m)^(?:async\s+)?(?:def|fn)\s+(\w+)\s*[<(]", source))


def mapping_problems() -> list[str]:
    problems: list[str] = []
    try:
        declared = gate_clauses()
    except Refusal as error:
        return [str(error)]
    if not declared:
        problems.append("the manifest declares no gate")
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} is bound to no executable check")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    for clause, bindings in CLAUSES.items():
        if not bindings:
            problems.append(f"clause {clause!r} names no executable check")
        for relative, symbol in bindings:
            file_path = ROOT / relative
            if not file_path.is_file():
                problems.append(f"{relative} is missing (bound to {clause!r})")
                continue
            if symbol not in defined_symbols(
                file_path, file_path.read_text(encoding="utf-8")
            ):
                problems.append(f"{symbol} is not defined in {relative}")
    return problems


def binding_problems() -> list[str]:
    problems: list[str] = []
    try:
        data = manifest()
    except Refusal as error:
        return [str(error)]
    project = data.get("project", {})
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list) or CHECK_ID not in gate_checks:
        problems.append(f"{CHECK_ID} is not in the manifest gate_checks")
    rows = [row for row in data.get("check", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the manifest carries {len(rows)} check row(s) with id {CHECK_ID}")
    elif str(rows[0].get("kind")) != "command":
        problems.append(f"{CHECK_ID} is not a command check")
    elif "check-design-publish-gate.py" not in str(rows[0].get("command") or ""):
        problems.append(f"{CHECK_ID} does not run check-design-publish-gate.py")
    return problems


def run_node_check(relative: str, *args: str) -> str:
    script = ROOT / relative
    if not script.is_file():
        raise Refusal(f"{relative} is missing")
    completed = None
    for _ in range(2):
        completed = subprocess.run(
            ["node", str(script), *args],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=180,
            check=False,
        )
        if completed.returncode >= 0:
            break
    if completed is None or completed.returncode != 0:
        detail = (completed.stderr or completed.stdout).strip().splitlines()
        raise Refusal(
            f"{relative}{(' ' + ' '.join(args)) if args else ''} failed: "
            + (detail[-1] if detail else f"exit {completed.returncode}")
        )
    return completed.stdout.strip()


def check_closure_review(
    snapshot: Path, mine: list[dict[str, Any]]
) -> list[str]:
    reviews = [entry for entry in mine if str(entry.get("category")) == "closure-review"]
    if not reviews:
        raise Refusal("DESIGN-PUBLISH publishes no closure-review output")
    for entry in reviews:
        if not str(entry.get("published_at") or "").strip():
            raise Refusal(f"closure-review {entry.get('id')} is not published (no published_at)")
        path = page_path(snapshot, entry)
        text = visible_text(path)
        if len(text) < 120:
            raise Refusal(
                f"closure-review {entry.get('id')} is a thin placeholder ({len(text)} chars)"
            )
        if PLACEHOLDER.search(text):
            raise Refusal(f"closure-review {entry.get('id')} carries placeholder text")
        if "gate unrecorded" in text.lower():
            raise Refusal(f"closure-review {entry.get('id')} renders Gate unrecorded")
        if "closure review" not in text.lower():
            raise Refusal(f"closure-review {entry.get('id')} does not read as a closure review")
    return [str(entry.get("id")) for entry in reviews]


def check_declared_outputs(
    snapshot: Path, row: dict[str, Any], mine: list[dict[str, Any]]
) -> list[str]:
    meta = row.get("meta") or {}
    closure_outputs = [str(item) for item in (meta.get("closure_outputs") or [])]
    if not closure_outputs:
        raise Refusal("DESIGN-PUBLISH declares no meta.closure_outputs")
    present = {
        str(entry.get("category"))
        for entry in mine
        if str(entry.get("published_at") or "").strip()
    }
    missing = [category for category in closure_outputs if category not in present]
    if missing:
        raise Refusal(
            "declared closure outputs are not published: " + ", ".join(sorted(missing))
        )
    for entry in mine:
        page_path(snapshot, entry)
    return closure_outputs


def check_closure_gate(snapshot: Path, row: dict[str, Any]) -> str:
    work = read_json(snapshot / "work.json")
    gates = [
        gate
        for gate in work.get("approvals", [])
        if gate.get("project_id") == row.get("id")
        and gate.get("gate") == "closure"
        and gate.get("status") == "approved"
    ]
    if not gates:
        raise Refusal("no approved closure gate for DESIGN-PUBLISH")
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
    return str(gate.get("id"))


def check(snapshot: Path, external: bool = True) -> dict[str, Any]:
    programme = read_json(snapshot / "programme.json")
    rows = programme.get("projects") if isinstance(programme, dict) else None
    row = next(
        (item for item in rows or [] if isinstance(item, dict) and item.get("key") == PROJECT_KEY),
        None,
    )
    if row is None:
        raise Refusal("the snapshot carries no DESIGN-PUBLISH project row")
    if row.get("id") != PROJECT_ID:
        raise Refusal(f"DESIGN-PUBLISH project row id is {row.get('id')!r}, expected {PROJECT_ID}")
    status = str(row.get("status"))
    if status not in ("closed", "active"):
        raise Refusal(f"DESIGN-PUBLISH is {status!r}, neither closed nor active")

    outputs = parse_outputs_index(snapshot.parent / "docs" / "outputs.js")
    mine = [entry for entry in outputs if entry.get("project_id") == PROJECT_ID]
    if not mine:
        raise Refusal("DESIGN-PUBLISH publishes no output")

    closure_reviews = check_closure_review(snapshot, mine)
    closure_outputs = check_declared_outputs(snapshot, row, mine)
    closure_gate = check_closure_gate(snapshot, row)

    executed: list[str] = []
    if external:
        executed.append(run_node_check("docs/design/scripts/check-outputs.cjs"))
        executed.append(run_node_check("docs/design/scripts/check-outputs.cjs", "--self-test"))
        executed.append(run_node_check("docs/design/scripts/check-data.cjs"))

    return {
        "project": PROJECT_KEY,
        "project_id": PROJECT_ID,
        "status": status,
        "closure_gate": closure_gate,
        "closure_reviews": closure_reviews,
        "closure_outputs": closure_outputs,
        "outputs": len(mine),
        "executed": executed,
    }


def self_test() -> int:
    global CLAUSES, MANIFEST
    failures: list[str] = []

    def fixture(root: Path, mutate=None) -> Path:
        data = root / "data"
        docs = root / "docs"
        data.mkdir(parents=True)
        docs.mkdir(parents=True)
        programme: dict[str, Any] = {
            "projects": [
                {
                    "key": PROJECT_KEY,
                    "id": PROJECT_ID,
                    "status": "active",
                    "meta": {
                        "closure_outputs": ["closure-review"],
                        "expected_outputs": ["project-brief", "closure-review", "evidence"],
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
                    "id": "doc-closure",
                    "project_id": PROJECT_ID,
                    "project_key": PROJECT_KEY,
                    "category": "closure-review",
                    "path": "docs/output-doc-closure.html",
                    "published_at": "2026-12-11T18:16:09+00:00",
                },
                {
                    "id": "doc-brief",
                    "project_id": PROJECT_ID,
                    "project_key": PROJECT_KEY,
                    "category": "project-brief",
                    "path": "docs/output-doc-brief.html",
                    "published_at": "2026-12-11T18:16:09+00:00",
                },
                {
                    "id": "doc-evidence",
                    "project_id": PROJECT_ID,
                    "project_key": PROJECT_KEY,
                    "category": "evidence",
                    "path": "docs/output-doc-evidence.html",
                    "published_at": "2026-12-11T18:16:09+00:00",
                },
            ],
        }
        pages = {
            "output-doc-closure.html": (
                "<main><h1>Closure review — DESIGN-PUBLISH</h1>"
                "<p>The closure review exists and every declared closure output is published; "
                "the project re-closes through the one gate and the studio design pack is live "
                "with its outputs and evidence pages.</p></main>"
            ),
            "output-doc-brief.html": "<main><h1>Project brief</h1><p>Design pack brief.</p></main>",
            "output-doc-evidence.html": "<main><h1>Evidence</h1><p>Published evidence.</p></main>",
        }
        state: dict[str, Any] = {"pages": pages}
        if mutate is not None:
            mutate(programme, work, outputs, state)
        (data / "programme.json").write_text(json.dumps(programme), encoding="utf-8")
        (data / "work.json").write_text(json.dumps(work), encoding="utf-8")
        (docs / "outputs.js").write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps(outputs) + ";\n", encoding="utf-8"
        )
        for name, body in state["pages"].items():
            (docs / name).write_text(body, encoding="utf-8")
        return data

    def expect_refusal(name: str, mutate, needle: str) -> None:
        case = fixture(base / name, mutate)
        try:
            check(case, external=False)
        except Refusal as error:
            if needle not in str(error):
                failures.append(f"{name}: refusal {error!s} does not name {needle!r}")
        else:
            failures.append(f"{name}: the check passed a fixture it must refuse")

    with tempfile.TemporaryDirectory(prefix="check-design-publish-gate-") as tmp:
        base = Path(tmp)
        positive = fixture(base / "positive")
        result = check(positive, external=False)
        if result["project"] != PROJECT_KEY or result["closure_reviews"] != ["doc-closure"]:
            failures.append(f"positive fixture returned an unexpected result: {result!r}")
        if result["outputs"] != 3 or result["closure_gate"] != "gate-1":
            failures.append(f"positive fixture counts are unexpected: {result!r}")

        def closed_row(programme, work, outputs, state) -> None:
            programme["projects"][0]["status"] = "closed"

        closed_case = fixture(base / "closed", closed_row)
        if check(closed_case, external=False)["status"] != "closed":
            failures.append("a closed project row is refused or not reported as closed")

        def drop_closure_review(programme, work, outputs, state) -> None:
            for item in outputs["outputs"]:
                if item["category"] == "closure-review":
                    item["category"] = "evidence"

        def thin_closure_review(programme, work, outputs, state) -> None:
            state["pages"]["output-doc-closure.html"] = (
                "<main><p>Closure review placeholder</p></main>"
            )

        def placeholder_closure_review(programme, work, outputs, state) -> None:
            state["pages"]["output-doc-closure.html"] = (
                "<main><h1>Closure review</h1><p>TODO write the closure review of the "
                "published studio design pack and its declared outputs here later.</p></main>"
            )

        def drop_declared_output(programme, work, outputs, state) -> None:
            programme["projects"][0]["meta"]["closure_outputs"].append("project-brief")
            outputs["outputs"] = [
                item for item in outputs["outputs"] if item["category"] != "project-brief"
            ]

        def missing_output_page(programme, work, outputs, state) -> None:
            state["pages"].pop("output-doc-evidence.html")

        def self_approved_gate(programme, work, outputs, state) -> None:
            work["approval_decisions"][0]["approver_id"] = "u-requester"

        def no_closure_gate(programme, work, outputs, state) -> None:
            work["approvals"] = []

        def wrong_target(programme, work, outputs, state) -> None:
            work["approvals"][0]["meta"]["target"] = "project/other/close"

        def project_archived(programme, work, outputs, state) -> None:
            programme["projects"][0]["status"] = "archived"

        def no_closure_outputs(programme, work, outputs, state) -> None:
            programme["projects"][0]["meta"]["closure_outputs"] = []

        def wrong_project_id(programme, work, outputs, state) -> None:
            programme["projects"][0]["id"] = "00000000-0000-0000-0000-000000000000"

        expect_refusal("missing-closure-review", drop_closure_review, "closure-review")
        expect_refusal("thin-closure-review", thin_closure_review, "thin placeholder")
        expect_refusal("placeholder-closure-review", placeholder_closure_review, "placeholder")
        expect_refusal("missing-declared-output", drop_declared_output, "project-brief")
        expect_refusal("missing-output-page", missing_output_page, "missing page")
        expect_refusal("self-approved-gate", self_approved_gate, "other than its requester")
        expect_refusal("no-closure-gate", no_closure_gate, "no approved closure gate")
        expect_refusal("wrong-target", wrong_target, "targets")
        expect_refusal("project-archived", project_archived, "neither closed nor active")
        expect_refusal("no-closure-outputs", no_closure_outputs, "closure_outputs")
        expect_refusal("wrong-project-id", wrong_project_id, "row id")

        # Negative fixtures for the clause map and the manifest binding.
        original = CLAUSES
        try:
            invented = json.loads(json.dumps(original))
            first = next(iter(invented))
            invented[first] = [["scripts/verify-project.py", "an_invented_symbol"]]
            CLAUSES = {key: tuple(tuple(pair) for pair in value) for key, value in invented.items()}
            if not any("an_invented_symbol" in item for item in mapping_problems()):
                failures.append("an invented bound symbol was not refused")
            dropped = dict(original)
            dropped.pop(next(iter(dropped)))
            CLAUSES = dropped
            if not any("bound to no executable check" in item for item in mapping_problems()):
                failures.append("an unbound manifest gate clause was not refused")
        finally:
            CLAUSES = original

        original_manifest = MANIFEST
        with tempfile.TemporaryDirectory() as manifest_tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(
                f', "{CHECK_ID}"]', "]"
            )
            path = Path(manifest_tmp) / "DESIGN-PUBLISH.toml"
            path.write_text(text, encoding="utf-8")
            MANIFEST = path
            try:
                if not any(CHECK_ID in item for item in binding_problems()):
                    failures.append("dropping the capability check from gate_checks was not refused")
            finally:
                MANIFEST = original_manifest

    if failures:
        print("check-design-publish-gate: SELF-TEST FAILED")
        for failure in failures:
            print(f"  - {failure}")
        return 1
    print("check-design-publish-gate: self-test OK (1 positive, 11 refusals)")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--snapshot", type=Path, default=None)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        problems = mapping_problems() + binding_problems()
        if problems:
            for problem in problems:
                print(f"check-design-publish-gate: {problem}", file=sys.stderr)
            return 1
        return self_test()
    snapshot = args.snapshot
    if snapshot is None:
        raw = os.environ.get("VERIFY_SNAPSHOT")
        snapshot = Path(raw) if raw else DEFAULT_SNAPSHOT
    try:
        result = check(snapshot)
    except Refusal as error:
        print(f"check-design-publish-gate: {error}", file=sys.stderr)
        return 1
    print(
        f"check-design-publish-gate: PASS project={result['project']} "
        f"status={result['status']} closure_reviews={','.join(result['closure_reviews'])} "
        f"closure_outputs={','.join(result['closure_outputs'])} outputs={result['outputs']} "
        f"gate={result['closure_gate']}"
    )
    return 0




# ── gate integrity wiring (issue #3130): binding, ignored tests, content-bound --check ──────
def _emit_gate_binding_entry():
    return _emit_gate_binding()

_gate_original_mapping_problems = mapping_problems


def mapping_problems(*args, **kwargs):
    problems = list(_gate_original_mapping_problems(*args, **kwargs))
    root = kwargs.get("root") or globals().get("ROOT") or Path(__file__).resolve().parent.parent
    try:
        problems.extend(
            gate_evidence.ignored_test_problems(
                root, gate_evidence.mapped_refs(globals())
            )
        )
    except OSError:
        pass
    return problems

def _gate_generic_check():
    root = globals().get("ROOT", Path(__file__).resolve().parent.parent)
    problems = []
    if "mapping_problems" in globals():
        try:
            problems.extend(mapping_problems())
        except Exception as error:
            problems.append(str(error))
    if "binding_problems" in globals():
        try:
            problems.extend(binding_problems())
        except Exception as error:
            problems.append(str(error))
    try:
        problems.extend(gate_evidence.project_receipt_problems(root, globals()))
    except Exception as error:
        problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    print(f"{_gate_prefix()}: the receipt records content-bound evidence for the mapped gate")
    return 0

_gate_original_main = main
_GATE_MAIN_TAKES_ARGV = getattr(main, "__code__", None) is not None and main.__code__.co_argcount >= 1


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if "--binding" in args:
        return _emit_gate_binding_entry()
    if True and "--check" in args:
        return _gate_generic_check()
    evidence_path = None
    if False is False and "--evidence" in args:
        index = args.index("--evidence")
        if index + 1 < len(args):
            evidence_path = args[index + 1]
            args = args[:index] + args[index + 2:]
        else:
            args = args[:index]
    if evidence_path is not None:
        globals()["EVIDENCE"] = Path(evidence_path)
    if _GATE_MAIN_TAKES_ARGV:
        return _gate_original_main(args if argv is not None else args)
    saved_argv = sys.argv
    sys.argv = [saved_argv[0], *args]
    try:
        return _gate_original_main()
    finally:
        sys.argv = saved_argv


if __name__ == "__main__":
    sys.exit(main())
