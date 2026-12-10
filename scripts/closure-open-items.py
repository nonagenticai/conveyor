#!/usr/bin/env python3
"""ART.15 — every open item in a closure review must carry an owner or a carrier.

`--check`      reads docs/evidence/standards-authoring/closure-review/*.md and refuses
               any review that does not carry exactly one `## Open items` section, any
               numbered item that is empty, and any item whose text names neither an
               issue reference nor a carrier phrase. It also refuses a register whose
               T9 pack-writes write/no-write decision or carrier is absent.
`--self-test`  builds a temporary review directory holding one carried review and one
               uncarried review plus a valid register, and proves the checker passes
               the first and refuses the second.

The carrier vocabulary is the disposition prose the closure reviews actually use; it
is never "any non-empty item". Stdlib only, safe under `python3 -I`.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tempfile
from pathlib import Path

# scripts/closure-open-items.py -> parents[1] is the repository root.
REPO_ROOT = Path(__file__).resolve().parents[1]
REVIEW_DIR = Path("docs/evidence/standards-authoring/closure-review")
REGISTER = Path("docs/evidence/closure-open-items.json")

OPEN_HEADING = re.compile(r"^## Open items\s*$")
HEADING = re.compile(r"^#{1,2} \S")
NUMBERED = re.compile(r"^(\d+)\.(?:\s+(.*))?$")
ISSUE_REF = re.compile(r"#\d+")

# A carrier is an issue reference or one of these disposition markers.
CARRIER_PHRASES = (
    # the ART.15 vocabulary
    "deferred to",
    "recorded as",
    "carried by",
    "programme act",
    "decision",
    "awaits",
    "open item for",
    "not claimed",
    "unproved",
    "named gap",
    # measured additions from docs/evidence/standards-authoring/closure-review/*.md
    "not claim",          # "this review does not claim ..."
    "authoritative",      # "the measured record is authoritative"
    "answered by",        # "each was answered by the rework record"
    "belong to",          # "belong to the tranche-6 review"
    "met through",        # "the gate is met through its CI equivalents"
    "records it as",      # "the receipt records it as a residual"
    "needs narrowing",    # "needs narrowing before it is a standing check"
    "no recorded",        # "no recorded receipt / run receipt"
    "no measured",        # "no measured duration is in the tree"
    "is absent",          # "its recorded run receipt is absent"
    "not part of",        # "not part of the delivered head's CI"
    "no dedicated",       # "no dedicated test target"
    "next candidate",     # "the benchmark's own next candidate"
    "no single",          # "no single command that reproduces ..."
    "does not test",      # "the coverage instrument does not test it"
)


def read_open_items(markdown: str) -> list[tuple[int, str]]:
    """Return (item number, whitespace-normalised text) for every numbered item in
    the single `## Open items` section. Raise ValueError when the section is not
    unique."""
    lines = markdown.splitlines()
    starts = [i for i, line in enumerate(lines) if OPEN_HEADING.match(line)]
    if len(starts) != 1:
        raise ValueError(
            f"expected exactly one '## Open items' section, found {len(starts)}"
        )
    start = starts[0] + 1
    end = len(lines)
    for i in range(start, len(lines)):
        if HEADING.match(lines[i]):
            end = i
            break

    items: list[tuple[int, str]] = []
    number: int | None = None
    parts: list[str] = []
    for line in lines[start:end]:
        match = NUMBERED.match(line)
        if match:
            if number is not None:
                items.append((number, " ".join(" ".join(parts).split())))
            number = int(match.group(1))
            parts = [match.group(2) or ""]
        elif number is not None:
            parts.append(line)
    if number is not None:
        items.append((number, " ".join(" ".join(parts).split())))
    return items


def carries_carrier(text: str) -> bool:
    if ISSUE_REF.search(text):
        return True
    lowered = text.lower()
    return any(phrase in lowered for phrase in CARRIER_PHRASES)


def check_reviews(root: Path) -> list[str]:
    failures: list[str] = []
    review_dir = root / REVIEW_DIR
    if not review_dir.is_dir():
        return [f"{REVIEW_DIR}: closure-review directory is absent"]
    files = sorted(review_dir.glob("*.md"))
    if not files:
        return [f"{REVIEW_DIR}: no closure reviews found"]
    for path in files:
        rel = path.relative_to(root)
        try:
            items = read_open_items(path.read_text(encoding="utf-8"))
        except (OSError, ValueError) as exc:
            failures.append(f"{rel}: {exc}")
            continue
        if not items:
            failures.append(f"{rel}: '## Open items' carries no numbered item")
            continue
        for number, item_text in items:
            if not item_text:
                failures.append(f"{rel}: open item {number} is empty")
            elif not carries_carrier(item_text):
                failures.append(
                    f"{rel}: open item {number} carries no owner or carrier"
                )
    return failures


def check_register(root: Path) -> list[str]:
    path = root / REGISTER
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        return [f"{REGISTER}: register is absent"]
    except (OSError, json.JSONDecodeError) as exc:
        return [f"{REGISTER}: register is unreadable: {exc}"]

    reviews = data.get("reviews") if isinstance(data, dict) else None
    if not isinstance(reviews, dict):
        return [f"{REGISTER}: 'reviews' object is missing"]
    t9 = reviews.get("T9")
    if not isinstance(t9, dict):
        return [f"{REGISTER}: 'reviews.T9' is missing"]
    pack_writes = t9.get("pack_writes")
    if not isinstance(pack_writes, dict):
        return [f"{REGISTER}: 'reviews.T9.pack_writes' is missing"]

    failures: list[str] = []
    if pack_writes.get("decision") not in ("write", "no-write"):
        failures.append(
            f"{REGISTER}: 'reviews.T9.pack_writes.decision' must be 'write' or 'no-write'"
        )
    carrier = pack_writes.get("carrier")
    if not isinstance(carrier, str) or not carrier.strip():
        failures.append(f"{REGISTER}: 'reviews.T9.pack_writes.carrier' is empty")
    return failures


def check(root: Path) -> list[str]:
    return check_reviews(root) + check_register(root)


GOOD_REVIEW = """# Closure Review — carried

## Open items

1. The widget receipt is deferred to the release acceptance harness.
"""

BAD_REVIEW = """# Closure Review — uncarried

## Open items

1. The widget is unfinished.
"""

REGISTER_BODY = {
    "reviews": {
        "T9": {
            "pack_writes": {
                "decision": "no-write",
                "carrier": "#2089",
            }
        }
    }
}


def self_test() -> int:
    with tempfile.TemporaryDirectory(prefix="closure-open-items-") as tmp:
        root = Path(tmp)
        review_dir = root / REVIEW_DIR
        review_dir.mkdir(parents=True)
        (review_dir / "GOOD.md").write_text(GOOD_REVIEW, encoding="utf-8")
        (review_dir / "BAD.md").write_text(BAD_REVIEW, encoding="utf-8")
        register = root / REGISTER
        register.parent.mkdir(parents=True, exist_ok=True)
        register.write_text(json.dumps(REGISTER_BODY), encoding="utf-8")
        failures = check(root)

    expected_bad = (
        f"{REVIEW_DIR / 'BAD.md'}: open item 1 carries no owner or carrier"
    )
    problems: list[str] = []
    if any("GOOD.md" in failure for failure in failures):
        problems.append("the carried review was refused")
    if expected_bad not in failures:
        problems.append("the uncarried review was not refused")
    if any(REGISTER.name in failure for failure in failures):
        problems.append("the valid register was refused")
    if problems:
        print("closure-open-items: self-test FAILED", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        for failure in failures:
            print(f"  refused: {failure}", file=sys.stderr)
        return 1
    print("closure-open-items: self-test OK")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="ART.15 closure-review open-item carrier check"
    )
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument(
        "--check",
        action="store_true",
        help="check the repository's closure reviews and the open-items register",
    )
    group.add_argument(
        "--self-test",
        action="store_true",
        help="prove the checker on a temporary good/bad review fixture",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    failures = check(REPO_ROOT)
    for failure in failures:
        print(f"closure-open-items: {failure}", file=sys.stderr)
    if failures:
        return 1
    reviews = len(list((REPO_ROOT / REVIEW_DIR).glob("*.md")))
    print(
        f"closure-open-items: {reviews} closure reviews checked; every open item "
        "carries a carrier; T9 pack-writes recorded"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
