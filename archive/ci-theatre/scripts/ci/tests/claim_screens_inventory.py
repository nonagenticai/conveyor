#!/usr/bin/env python3
"""conveyor#2498 — the screen-control inventory, derived from the manifest.

A screen claim is proven by exercising the controls the destination's manifest declares, not by
a load-time API read. This check derives, from `docs/design/data/actions.json` (the compiled
action manifest) and `docs/design/v2.js` (the `data-v2` control dispatch), the inventory the
signed-in probe consumes:

    control (the `data-v2` token) -> the manifest actions it invokes -> a safety class

Safety is computed from the manifest, never from a hand list:

* ``read``   — every action the control reaches is a read verb (``list``, ``get``, …); the probe
               may click it against the live tenant and its successful API call is proof.
* ``write``  — the control reaches at least one write/destructive verb; the probe observes it as
               present and never clicks it (a write is proven by the actions unit).
* ``client`` — the control invokes no manifest action; it mutates the page's own view state (a
               tab, a filter, a selection) and is safe to click but proves nothing about the API.

A control whose dispatch reaches an action-shaped literal that is **not** in the manifest is a
finding: the manifest is the authority, so a control naming an unknown action is refused rather
than clicked (SCR.P1.2).

Modes
-----
``--inventory``   validate the derived inventory and print it; exit 0 when every control carries a
                  safety class, every action it names resolves in the manifest, and every
                  ``data-v2`` literal rendered by ``v2.js`` is a dispatch control (SCR.P1.1).
``--unmapped``    a fixture: inject a control naming an unknown action and prove the validator
                  refuses it, naming the control (SCR.P1.2). Exit 0 when the fixture is refused.
``--controls``    validate recorded per-control evidence in ``docs/evidence/claim-screens/
                  screens.json``: each exercised control names its control, manifest action, API
                  status and success, and each failure names its control and status (SCR.P3.1).
                  This is the deployment-gated half — it reads the live probe's evidence.
``--self-test``   drive the recording rule on fixtures (a bare load is UNPROVEN with a
                  remediation; an exercised read control and a declared snapshot are PROVEN; a
                  failing control is FALSE naming the control and status).

Run from anywhere: ``python3 -I scripts/ci/tests/claim_screens_inventory.py --inventory``.
"""

from __future__ import annotations

import argparse
import functools
import importlib.util
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
V2 = ROOT / "docs" / "design" / "v2.js"
ACTIONS = ROOT / "docs" / "design" / "data" / "actions.json"
SCREENS_JSON = ROOT / "docs" / "evidence" / "claim-screens" / "screens.json"
REMEDIATION = "#2997"

# A read verb returns the record and writes nothing. Anything else is treated as a write — the
# conservative direction: a control we cannot prove read-only is never clicked against the live
# tenant. The list is deliberately short and literal.
READ_VERBS = frozenset(
    {
        "list",
        "get",
        "describe",
        "available",
        "report",
        "search",
        "history",
        "read",
        "entries",
        "links",
        "revision_get",
        "revision_list",
        "ci_status",
        "working_set",
        "rollup",
        "usage",
        "leases",
        "positions",
        "metrics",
        "transition_list",
        "link_list",
        "contracts_list",
        "artifacts_entries",
        "artifacts_links",
        "in_flight",
        "profile_get",
        "attachment",
    }
)

DOTTED = re.compile(r'"([a-z][a-z0-9_]*(?:\.[a-z0-9_]+)+)"')
API_CALL = re.compile(r"\bC\.action\(\s*\"([a-z][a-z0-9_]*(?:\.[a-z0-9_]+)+)\"")
CALL = re.compile(r"\b([A-Za-z_$][\w$]*)\s*\(")
DATA_V2_LITERAL = re.compile(r'data-v2="([^"$]+)"')


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def load_manifest(root: pathlib.Path = ROOT) -> set[str]:
    document = json.loads(read(root / "docs" / "design" / "data" / "actions.json"))
    actions = document.get("actions") if isinstance(document, dict) else None
    if not isinstance(actions, list) or not all(isinstance(a, str) for a in actions):
        raise SystemExit("claim_screens_inventory: actions.json has no `actions` list")
    return set(actions)


# --------------------------------------------------------------------------- v2.js parsing


def _balanced(text: str, opening: int) -> str:
    """The balanced ``{…}`` body starting at ``opening`` (a ``{``), or ``""``."""
    if opening < 0 or opening >= len(text) or text[opening] != "{":
        return ""
    depth = 0
    for index in range(opening, len(text)):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                return text[opening : index + 1]
    return ""


def function_bodies(text: str) -> dict[str, str]:
    """Every named function / const-arrow body in the file, keyed by identifier."""
    bodies: dict[str, str] = {}
    for match in re.finditer(r"\bfunction\s+([A-Za-z_$][\w$]*)\s*\(", text):
        body = _balanced(text, text.find("{", match.end()))
        if body:
            bodies.setdefault(match.group(1), body)
    for match in re.finditer(
        r"\bconst\s+([A-Za-z_$][\w$]*)\s*=\s*(?:async\s*)?"
        r"(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*=>\s*",
        text,
    ):
        body = _balanced(text, text.find("{", match.end()))
        if body:
            bodies.setdefault(match.group(1), body)
    return bodies


def dispatch_cases(text: str) -> dict[str, str]:
    """The ``data-v2`` click-dispatch cases: control token -> the case body between cases."""
    start = text.find('document.addEventListener("click", (event) => {')
    if start < 0:
        raise SystemExit("claim_screens_inventory: v2.js has no click dispatch")
    region = text[start:]
    switch = region.find("switch (d.v2)")
    if switch < 0:
        raise SystemExit("claim_screens_inventory: the click dispatch has no switch (d.v2)")
    region = region[switch:]
    parts = re.split(r'(case\s+"([^"]+)":)', region)
    cases: dict[str, str] = {}
    token = None
    buffer: list[str] = []
    for part in parts:
        if part.startswith("case "):
            if token is not None:
                cases[token] = "".join(buffer)
            token = re.match(r'case\s+"([^"]+)":', part).group(1)
            buffer = [part]
        else:
            buffer.append(part)
    if token is not None:
        cases[token] = "".join(buffer)
    return cases


def _action_literals(text: str, manifest: set[str]) -> set[str]:
    """Manifest action names quoted in a body (an action may be passed as an argument)."""
    return {slug for slug in DOTTED.findall(text) if slug in manifest}


def build_inventory(root: pathlib.Path = ROOT) -> dict[str, dict]:
    """The control inventory: token -> {"actions": [...], "safety": ..., "unmapped": [...]}."""
    manifest = load_manifest(root)
    text = read(root / "docs" / "design" / "v2.js")
    bodies = function_bodies(text)
    cases = dispatch_cases(text)

    @functools.lru_cache(maxsize=None)
    def resolve(name: str, depth: int = 0) -> frozenset[str]:
        if depth > 6:
            return frozenset()
        body = bodies.get(name, "")
        found = set(_action_literals(body, manifest))
        for callee in set(CALL.findall(body)):
            if callee in bodies and callee != name:
                found |= resolve(callee, depth + 1)
        return frozenset(found)

    inventory: dict[str, dict] = {}
    for token, body in cases.items():
        actions = set(_action_literals(body, manifest))
        for callee in set(CALL.findall(body)):
            if callee in bodies:
                actions |= set(resolve(callee))
        # A control that calls an API action the manifest does not carry is a finding.
        unmapped = sorted(
            {slug for slug in API_CALL.findall(body) if slug not in manifest}
        )
        if actions:
            verbs = {name.split(".")[-1] for name in actions}
            safety = "read" if verbs <= READ_VERBS else "write"
        else:
            safety = "client"
        inventory[token] = {
            "actions": sorted(actions),
            "safety": safety,
            "unmapped": unmapped,
        }
    return inventory


def inventory_problems(inventory: dict[str, dict], v2_text: str) -> list[str]:
    """Every reason the inventory is not a complete, manifest-consistent control set."""
    problems: list[str] = []
    for token, entry in sorted(inventory.items()):
        if entry["unmapped"]:
            problems.append(
                f"control {token!r} names action(s) not in the manifest: "
                f"{', '.join(entry['unmapped'])}"
            )
        if entry["safety"] not in ("read", "write", "client"):
            problems.append(f"control {token!r} has no safety class")
    # A rendered control outside the dispatch inventory would escape the probe's rule.
    for literal in sorted(set(DATA_V2_LITERAL.findall(v2_text))):
        if literal not in inventory:
            problems.append(f"data-v2 control {literal!r} is not a dispatch case")
    # A snapshot declaration without a revision is an attribute-only claim, never a proof
    # (#2498 open question 1, #2597): the marker must carry a non-empty data-snapshot-revision.
    for tag in re.findall(r'<[^>]*\bdata-source="snapshot"[^>]*>', v2_text):
        revision = re.search(r'data-snapshot-revision="([^"]*)"', tag)
        if not revision or not revision.group(1).strip():
            problems.append(
                "snapshot marker data-source=\"snapshot\" carries no non-empty "
                "data-snapshot-revision"
            )
    return problems


# --------------------------------------------------------------------------- evidence


def validate_controls(evidence: dict) -> list[str]:
    """Validate the SHAPE of recorded per-control evidence (SCR.P3.1).

    Every recorded exercised control must name its control, manifest action and API outcome;
    every recorded failure must name its control and status. This is a shape check, not a
    coverage check: an UNPROVEN screen (no control exercised, no matched snapshot) is the measured
    truth and is never a problem here — a screen is proven or not by `record_screens`.
    """
    problems: list[str] = []
    screens = evidence.get("screens")
    if not isinstance(screens, list) or not screens:
        return ["screens.json has no screens[] evidence"]
    exercised_screens = 0
    for screen in screens:
        key = screen.get("key", "<no key>")
        controls = screen.get("controls_exercised")
        if not isinstance(controls, dict):
            # No control evidence recorded for this screen: an UNPROVEN row, not a shape problem.
            continue
        exercised = controls.get("exercised") or []
        failures = controls.get("failures") or []
        for item in exercised:
            if not isinstance(item, dict):
                problems.append(f"{key}: an exercised control is not an object")
                continue
            if not item.get("control"):
                problems.append(f"{key}: an exercised control names no control")
            if not item.get("actions"):
                problems.append(f"{key}: control {item.get('control')!r} names no manifest action")
            if "api_statuses" not in item:
                problems.append(f"{key}: control {item.get('control')!r} records no API status")
        for item in failures:
            if not isinstance(item, dict) or not item.get("control"):
                problems.append(f"{key}: a failure names no control")
            elif not (item.get("status") or item.get("error")):
                problems.append(f"{key}: failing control {item.get('control')!r} names no status")
        if exercised or failures:
            exercised_screens += 1
    print(
        f"claim_screens_inventory: {exercised_screens}/{len(screens)} screen(s) carry recorded "
        "control evidence; every recorded control names its action and status"
    )
    return problems


# --------------------------------------------------------------------------- recording rule


def _load_verifier():
    spec = importlib.util.spec_from_file_location(
        "verify_claims", ROOT / "scripts" / "verify-claims.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def _screen_row(key: str) -> dict:
    return {
        "id": f"screen:{key}",
        "kind": "screen",
        "subject": key,
        "title": key,
        "source": "docs/design/v2.js",
        "claim": f"the destination {key} is a working surface",
        "probe": "browser: signed-in load; every control invokes its manifest action",
        "verdict": "UNPROVEN",
        "reason": "",
        "remediation_issue": None,
    }


def self_test() -> int:
    """Prove the recording rule on fixtures, offline (the live probe is deployment-gated)."""
    verifier = _load_verifier()
    rows = [
        _screen_row("proven-by-control"),
        _screen_row("proven-by-snapshot"),
        _screen_row("attr-only"),
        _screen_row("mismatch"),
        _screen_row("bare"),
        _screen_row("failing"),
    ]
    ledger = {"schema": verifier.SCHEMA, "summary": {}, "rows": rows}
    evidence = {
        "signed_in": True,
        "screens": [
            {
                "key": "proven-by-control",
                "api_ok": 0,
                "rows": 0,
                "snapshot_present": True,
                "snapshot_declared": False,
                "controls_exercised": {
                    "count": 1,
                    "api_ok": 2,
                    "exercised": [
                        {"control": "run-open", "label": "run", "actions": ["runs.get"], "api_statuses": [200], "api_ok": 2}
                    ],
                    "failures": [],
                },
            },
            {
                "key": "proven-by-snapshot",
                "api_ok": 0,
                "rows": 12,
                "snapshot_present": True,
                "snapshot_declared": True,
                "snapshot_revision": "rev-2026-12-13",
                "served_revision": "rev-2026-12-13",
                "controls_exercised": {"count": 0, "api_ok": 0, "exercised": [], "failures": []},
            },
            {
                "key": "attr-only",
                "api_ok": 0,
                "rows": 12,
                "snapshot_present": True,
                "snapshot_declared": True,
                "snapshot_revision": "",
                "served_revision": "rev-2026-12-13",
                "controls_exercised": {"count": 0, "api_ok": 0, "exercised": [], "failures": []},
            },
            {
                "key": "mismatch",
                "api_ok": 0,
                "rows": 12,
                "snapshot_present": True,
                "snapshot_declared": True,
                "snapshot_revision": "rev-stale",
                "served_revision": "rev-2026-12-13",
                "controls_exercised": {"count": 0, "api_ok": 0, "exercised": [], "failures": []},
            },
            {
                "key": "bare",
                "api_ok": 2,
                "rows": 5,
                "snapshot_present": True,
                "snapshot_declared": False,
                "controls_exercised": {"count": 0, "api_ok": 0, "exercised": [], "failures": []},
            },
            {
                "key": "failing",
                "api_ok": 0,
                "rows": 0,
                "snapshot_present": True,
                "snapshot_declared": False,
                "controls_exercised": {
                    "count": 1,
                    "api_ok": 0,
                    "exercised": [],
                    "failures": [{"control": "project-select", "label": "p", "actions": ["documents.list"], "status": 500}],
                },
            },
        ],
    }
    import tempfile

    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as handle:
        json.dump(evidence, handle)
        path = pathlib.Path(handle.name)
    try:
        verifier.record_screens(ledger, evidence, path, remediation=REMEDIATION)
    finally:
        path.unlink(missing_ok=True)
    by_key = {row["subject"]: row for row in rows}
    failures: list[str] = []

    def check(label: str, condition: bool) -> None:
        print(f"{'ok  ' if condition else 'FAIL'}  {label}")
        if not condition:
            failures.append(label)

    # @verify=SCR.P2.2
    check(
        "SCR.P2.2 an exercised read control is PROVEN naming the control and action",
        by_key["proven-by-control"]["verdict"] == "PROVEN"
        and "run-open" in by_key["proven-by-control"]["reason"]
        and "runs.get" in by_key["proven-by-control"]["reason"],
    )
    # @verify=SCR.P2.1
    check(
        "SCR.P2.1 a declared snapshot whose revision matches the served one is PROVEN",
        by_key["proven-by-snapshot"]["verdict"] == "PROVEN"
        and "rev-2026-12-13" in by_key["proven-by-snapshot"]["reason"],
    )
    check(
        "SCR.P2.1 an attribute-only snapshot (no revision) is UNPROVEN",
        by_key["attr-only"]["verdict"] == "UNPROVEN"
        and "revision" in by_key["attr-only"]["reason"],
    )
    check(
        "SCR.P2.1 a mismatched snapshot revision is UNPROVEN naming the mismatch",
        by_key["mismatch"]["verdict"] == "UNPROVEN"
        and "rev-stale" in by_key["mismatch"]["reason"],
    )
    check(
        "a bare load is UNPROVEN with a remediation",
        by_key["bare"]["verdict"] == "UNPROVEN"
        and by_key["bare"]["remediation_issue"] == REMEDIATION,
    )
    # @verify=SCR.P3.2
    check(
        "SCR.P3.2 a failing control is FALSE naming the control and status, with remediation",
        by_key["failing"]["verdict"] == "FALSE"
        and "project-select" in by_key["failing"]["reason"]
        and "500" in by_key["failing"]["reason"]
        and by_key["failing"]["remediation_issue"] == REMEDIATION,
    )
    # The per-control evidence is preserved on the PROVEN row.
    detail = by_key["proven-by-control"]["evidence"]["detail"]["controls_exercised"]["exercised"][0]
    # @verify=SCR.P3.1
    check(
        "SCR.P3.1 the PROVEN row carries per-control evidence (control, action, status)",
        detail["control"] == "run-open"
        and detail["actions"] == ["runs.get"]
        and detail["api_statuses"] == [200],
    )
    # #2597: a snapshot marker without a revision is refused; one naming a revision is accepted.
    missing_revision = inventory_problems({}, '<div data-source="snapshot"></div>')
    check(
        "a snapshot marker with no data-snapshot-revision is refused",
        any("data-snapshot-revision" in problem for problem in missing_revision),
    )
    with_revision = inventory_problems(
        {}, '<div data-source="snapshot" data-snapshot-revision="abc"></div>'
    )
    check(
        "a snapshot marker naming its revision passes the static rule",
        not any("data-snapshot-revision" in problem for problem in with_revision),
    )
    real_inventory = build_inventory(ROOT)
    page_read = real_inventory.get("page-read") or {}
    check(
        "page-read is a manifest-derived read-safe control",
        page_read.get("safety") == "read" and bool(page_read.get("actions")),
    )
    if failures:
        print(f"claim_screens_inventory: self-test FAILED ({len(failures)})", file=sys.stderr)
        return 1
    print("claim_screens_inventory: self-test passed")
    return 0


# --------------------------------------------------------------------------- CLI


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inventory", action="store_true", help="validate and print the inventory")
    parser.add_argument("--unmapped", action="store_true", help="prove an unmapped control is refused")
    parser.add_argument("--controls", action="store_true", help="validate recorded per-control evidence")
    parser.add_argument("--self-test", action="store_true", help="drive the recording rule on fixtures")
    parser.add_argument("--evidence", type=pathlib.Path, default=SCREENS_JSON)
    parser.add_argument("--json", action="store_true", help="print the inventory as JSON")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    # @verify=SCR.P1.2
    if args.unmapped:
        # A synthetic dispatch whose control calls an action the manifest does not carry.
        fixture = (
            'document.addEventListener("click", (event) => {\n'
            "  const d = el.dataset;\n"
            "  switch (d.v2) {\n"
            '      case "bad-control":\n'
            '        C.action("no.such_action", {});\n'
            "        break;\n"
            '      case "fine-control":\n'
            '        C.action("actions.list", {});\n'
            "        break;\n"
            "    }\n"
            "});\n"
        )
        # Build the inventory against the fixture by writing it to a temp copy of v2.js.
        import tempfile

        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "docs" / "design" / "data").mkdir(parents=True)
            (root / "docs" / "design" / "data" / "actions.json").write_text(
                (ROOT / "docs" / "design" / "data" / "actions.json").read_text(encoding="utf-8"),
                encoding="utf-8",
            )
            (root / "docs" / "design" / "v2.js").write_text(fixture, encoding="utf-8")
            try:
                inventory = build_inventory(root)
            except SystemExit as error:
                print(f"claim_screens_inventory: fixture could not be parsed: {error}", file=sys.stderr)
                return 1
            problems = inventory_problems(inventory, fixture)
        named = any(
            "bad-control" in problem and "no.such_action" in problem for problem in problems
        )
        if named:
            print("claim_screens_inventory: --unmapped refused the fixture naming bad-control")
            return 0
        print("claim_screens_inventory: --unmapped did NOT refuse the fixture", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        return 1

    # @verify=SCR.P1.1
    if args.inventory:
        inventory = build_inventory(ROOT)
        problems = inventory_problems(inventory, read(V2))
        read_controls = sorted(k for k, v in inventory.items() if v["safety"] == "read")
        write_controls = sorted(k for k, v in inventory.items() if v["safety"] == "write")
        client_controls = sorted(k for k, v in inventory.items() if v["safety"] == "client")
        if args.json:
            print(json.dumps(inventory, indent=2, sort_keys=True))
        else:
            print(
                f"claim_screens_inventory: {len(inventory)} control(s) — "
                f"read {len(read_controls)}, write {len(write_controls)}, client {len(client_controls)}"
            )
            print(f"  read-safe (clicked for proof): {', '.join(read_controls)}")
            for problem in problems:
                print(f"  PROBLEM {problem}")
        if problems:
            print(
                f"claim_screens_inventory: {len(problems)} unmapped control(s)", file=sys.stderr
            )
            return 1
        return 0

    if args.controls:
        if not args.evidence.is_file():
            print(
                f"claim_screens_inventory: {args.evidence} does not exist; the live probe has not "
                "run (deployment-gated)",
                file=sys.stderr,
            )
            return 1
        evidence = json.loads(read(args.evidence))
        problems = validate_controls(evidence)
        for problem in problems:
            print(f"  PROBLEM {problem}", file=sys.stderr)
        return 1 if problems else 0

    parser.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
