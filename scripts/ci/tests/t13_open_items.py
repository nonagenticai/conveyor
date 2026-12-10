#!/usr/bin/env python3
"""T13 closure ledger — every open v1 item is carried by a result or a decision.

conveyor#2092 P1.6 (TOOL.6). The ledger is ``docs/evidence/closure-open-items.json``; this
checker refuses an item that has no carrier, a carrier of an unknown kind, or a carrier that
names no evidence. A carried item resolves to exactly one of:

* ``closed_result`` — a named result already on the record (``result`` + ``evidence``);
* ``live_proof``    — a live command and its observation (``command`` + ``result`` + ``observed_at``);
* ``decision``      — an explicit decision naming the home and its source (``decision`` + ``source`` + ``date``).

Usage:
    python3 -I scripts/ci/tests/t13_open_items.py --check
    python3 -I scripts/ci/tests/t13_open_items.py --self-test
    python3 -I scripts/ci/tests/t13_open_items.py --check --ledger PATH

@verify=TOOL.6
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[3]
DEFAULT_LEDGER = ROOT / "docs/evidence/closure-open-items.json"

# The five items the T13 brief names (#2092 Baseline / P1.6).
REQUIRED = (
    "v1-w4a-5",
    "v1-p111-3",
    "v1-p118-2",
    "v1-w4a-6",
    "v1-u5a-tool-idempotency-publish-1",
)

CARRIER_FIELDS = {
    "closed_result": ("result", "evidence"),
    "live_proof": ("command", "result", "observed_at"),
    "decision": ("decision", "source", "date"),
}


def _non_empty(value: object) -> bool:
    return isinstance(value, str) and bool(value.strip())


def _is_external(ref: str) -> bool:
    parsed = urlparse(ref)
    if parsed.scheme in ("http", "https"):
        return True
    # An issue/record reference is not a filesystem path.
    return ref.startswith("#") or "/" not in ref and "." not in ref


def _evidence_exists(ref: str) -> bool:
    if _is_external(ref):
        return True
    candidate = Path(ref)
    if not candidate.is_absolute():
        candidate = ROOT / candidate
    return candidate.exists()


def check(ledger_path: Path) -> list[str]:
    """Return every problem; an empty list means the ledger is fully carried."""
    problems: list[str] = []
    try:
        document = json.loads(ledger_path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        return [f"ledger not found: {ledger_path}"]
    except json.JSONDecodeError as exc:
        return [f"ledger is not JSON: {exc}"]

    items = document.get("items") if isinstance(document, dict) else None
    if not isinstance(items, list):
        return ["ledger must be an object with an 'items' array"]

    by_id: dict[str, dict] = {}
    for index, item in enumerate(items):
        if not isinstance(item, dict):
            problems.append(f"items[{index}] is not an object")
            continue
        item_id = item.get("id")
        if not _non_empty(item_id):
            problems.append(f"items[{index}] has no id")
            continue
        if item_id in by_id:
            problems.append(f"{item_id}: duplicate ledger row")
            continue
        by_id[item_id] = item

    for item_id in REQUIRED:
        item = by_id.get(item_id)
        if item is None:
            problems.append(f"UNCARRIED {item_id}: no ledger row")
            continue
        carrier = item.get("carrier")
        if not isinstance(carrier, dict):
            problems.append(f"UNCARRIED {item_id}: no carrier object")
            continue
        kind = carrier.get("kind")
        fields = CARRIER_FIELDS.get(kind) if isinstance(kind, str) else None
        if fields is None:
            problems.append(
                f"UNCARRIED {item_id}: carrier kind {kind!r} is not one of {sorted(CARRIER_FIELDS)}"
            )
            continue
        missing = [field for field in fields if not _non_empty(carrier.get(field))]
        if missing:
            problems.append(
                f"UNCARRIED {item_id}: {kind} carrier is missing {', '.join(missing)}"
            )
            continue
        if kind in ("closed_result", "live_proof"):
            evidence = carrier.get("evidence")
            if _non_empty(evidence) and not _evidence_exists(evidence):
                problems.append(f"UNCARRIED {item_id}: evidence does not exist: {evidence}")

    return problems


def self_test() -> int:
    failures: list[str] = []
    with tempfile.TemporaryDirectory(prefix="t13-open-items-") as tmp:
        root = Path(tmp)
        evidence = root / "result.json"
        evidence.write_text("{}\n", encoding="utf-8")

        def ledger(path: Path, items: list[dict]) -> Path:
            path.write_text(json.dumps({"items": items}), encoding="utf-8")
            return path

        def item(item_id: str, kind: str, **carrier) -> dict:
            return {"id": item_id, "carrier": {"kind": kind, **carrier}}

        good = [
            item("v1-w4a-5", "closed_result", result="named test", evidence=str(evidence)),
            item("v1-p111-3", "closed_result", result="named test", evidence=str(evidence)),
            item(
                "v1-p118-2",
                "decision",
                decision="homed",
                source="#2092 P2.6",
                date="2026-12-10",
            ),
            item(
                "v1-w4a-6",
                "decision",
                decision="homed to T15",
                source="#2092 P2.5",
                date="2026-12-10",
            ),
            item(
                "v1-u5a-tool-idempotency-publish-1",
                "decision",
                decision="homed to TOOL.12",
                source="#2092 P2.6",
                date="2026-12-10",
            ),
        ]

        cases = [
            ("all five carried", good, []),
            (
                "a missing item is named",
                [row for row in good if row["id"] != "v1-p118-2"],
                ["UNCARRIED v1-p118-2"],
            ),
            (
                "a bad kind is refused",
                [row for row in good if row["id"] != "v1-w4a-6"]
                + [item("v1-w4a-6", "waiver", decision="x")],
                ["UNCARRIED v1-w4a-6", "not one of"],
            ),
            (
                "an empty result is refused",
                [row for row in good if row["id"] != "v1-p111-3"]
                + [item("v1-p111-3", "closed_result", result="", evidence=str(evidence))],
                ["UNCARRIED v1-p111-3", "missing result"],
            ),
            (
                "a missing evidence file is refused",
                [row for row in good if row["id"] != "v1-w4a-5"]
                + [
                    item(
                        "v1-w4a-5",
                        "closed_result",
                        result="named test",
                        evidence=str(root / "absent.json"),
                    )
                ],
                ["UNCARRIED v1-w4a-5", "does not exist"],
            ),
        ]

        for index, (name, items, expected) in enumerate(cases):
            path = ledger(root / f"case-{index}.json", items)
            got = check(path)
            if expected and not got:
                failures.append(f"{name}: expected problems, got none")
                continue
            for needle in expected:
                if not any(needle in problem for problem in got):
                    failures.append(f"{name}: no problem contains {needle!r}; got {got!r}")
            if not expected and got:
                failures.append(f"{name}: unexpected problems {got!r}")

    if failures:
        for failure in failures:
            print(f"SELFTEST FAILED: {failure}", file=sys.stderr)
        return 1
    print("SELFTEST: OK (5 cases)")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="check the ledger (default)")
    parser.add_argument("--self-test", action="store_true", help="run the offline self-test")
    parser.add_argument("--ledger", type=Path, default=DEFAULT_LEDGER)
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    problems = check(args.ledger)
    if problems:
        for problem in problems:
            print(problem, file=sys.stderr)
        print(f"FAILED: {len(problems)} problem(s) in {args.ledger}", file=sys.stderr)
        return 1
    print(f"OK: {len(REQUIRED)}/{len(REQUIRED)} open v1 items carried ({args.ledger})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
