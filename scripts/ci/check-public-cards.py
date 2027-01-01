#!/usr/bin/env python3
"""Read a public pack back: a card has text only when the rule describes it.

`crates/store/src/public_card_text.rs` decides which cards the pack describes, and
`crates/store/src/public_card_types.txt` lists the reviewed types. This check applies what can be
seen from the outside to files that already exist: the pack names the rule it was made with, a card
with text has a reviewed type and a known origin, a withheld card is a structural row, and
`ops.incidents` follows `work.cards`. A card of unknown origin has text only when
`crates/store/src/public_reviewed_cards.txt` names it; when such a card changed, was withheld or is
gone, the check fails until somebody reviews it again. A pack from an older binary does not name the
rule, so the check fails on it.

  check-public-cards.py --pack DIR        # a pack directory (docs/design/data)
  check-public-cards.py --base-url URL    # the served files, without credentials
  check-public-cards.py --pack DIR --review ID...   # the id and checksum for a new reviewed line

It prints counts and kinds of finding, never a value. A file that is missing, redirected or
unreadable is a failure, not a zero.
"""

from __future__ import annotations

import argparse
import collections
import hashlib
import json
import re
import sys
import urllib.request
from pathlib import Path
from typing import Any

LIST = Path(__file__).resolve().parents[2] / "crates/store/src/public_card_types.txt"
REVIEWED = LIST.with_name("public_reviewed_cards.txt")
RULE = "card-text/v1"
FILES = ("work.json", "ops.json", "msp.json", "snapshot.js")
#: A withheld card is exactly these keys; `scenarios_withheld` is a number, on a card with a spec.
STRUCTURE = {
    "id", "board_id", "list_id", "card_type_id", "parent_card_id", "archived_at", "name",
    "task_lists", "withheld",
}
INCIDENT_KEPT = {"id", "board_id", "created_at", "updated_at", "withheld"}
#: The text of a card, in the order of `described_cards_by_tx`.
TEXT = ("name", "rule", "severity", "issue", "process_key", "plan")
INCIDENT_TEXT = (
    "service", "detected_at", "triaged_at", "mitigated_at", "resolved_at", "runbook_procedure_id",
    "postmortem_asset_id",
)
#: What a reviewed card may carry beside its text: ids, instants, the name of a member.
BESIDE = {
    "id", "board_id", "list_id", "card_type_id", "feature_id", "parent_card_id", "position",
    "due_at", "archived_at", "assignee_id", "assignee_name", "list_changed_at", "created_by",
    "version", "created_at", "updated_at", "task_lists",
}


def reviewed_types(path: Path) -> set[str]:
    lines = path.read_text(encoding="utf-8").splitlines()
    types = {line for line in lines if line and not line.startswith("#")}
    if not types:
        raise ValueError("the reviewed list is empty")
    return types


def reviewed_cards(path: Path) -> dict[str, str]:
    """The reviewed cards with the checksum of the text that was read."""
    cards: dict[str, str] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        if not re.fullmatch(r"[0-9a-f-]{36} [0-9a-f]{64} \d{4}-\d\d-\d\d \S+", line):
            raise ValueError("a line is not `<card id> <checksum> <date> <role>`")
        card, checksum, *_ = line.split()
        if card in cards:
            raise ValueError("a card is reviewed twice")
        cards[card] = checksum
    return cards


def text_checksum(text: list[Any]) -> str:
    """`card_text_checksum` of `crates/store/src/public_card_text.rs`."""
    compact = json.dumps(text, separators=(",", ":"), ensure_ascii=False, sort_keys=True)
    return hashlib.sha256(compact.encode()).hexdigest()


def card_checksum(card: dict[str, Any], incident: dict[str, Any] | None) -> str | None:
    """The checksum of a card's text, or None when it has text no checksum covers."""
    if any(value not in (None, "", [], {}) for key, value in card.items()
           if key not in BESIDE and key not in TEXT):
        return None
    text = [card.get(key) for key in TEXT]
    text.append(len(card.get("task_lists") or []))
    text.append([incident.get(key) for key in INCIDENT_TEXT] if incident else None)
    return text_checksum(text)


def rows(section: Any, key: str) -> list[dict[str, Any]]:
    value = section.get(key) if isinstance(section, dict) else None
    if not isinstance(value, list) or not all(isinstance(row, dict) for row in value):
        raise ValueError(f"{key} is not a list of rows")
    return value


def is_structural(row: dict[str, Any]) -> bool:
    count = row.get("scenarios_withheld", 0)
    return (
        set(row) - {"scenarios_withheld"} == STRUCTURE
        and row["withheld"] is True
        and row["name"] is None
        and row["task_lists"] == []
        and type(count) is int
    )


def check_work(work: Any, types: set[str], found: collections.Counter[str]) -> set[str]:
    """Check `work` and return the ids of the cards it describes."""
    if not isinstance(work, dict) or work.get("card_text_rule") != RULE:
        found["the pack does not name the card rule"] += 1
    codes = {row.get("id"): row.get("code") for row in rows(work, "card_types")}
    described = set()
    for card in rows(work, "cards"):
        if "withheld" in card:
            if not is_structural(card):
                found["a withheld card with more than its structure"] += 1
            elif card["card_type_id"] is not None and codes.get(card["card_type_id"]) not in types:
                found["a withheld card that names an unreviewed type"] += 1
        elif codes.get(card.get("card_type_id")) not in types:
            found["a card of an unreviewed type with text"] += 1
        else:
            described.add(str(card.get("id")))
    return described


def check_origins(
    work: Any, ops: Any, msp: Any, described: set[str], reviewed: dict[str, str],
    found: collections.Counter[str],
) -> None:
    """A described card has a known origin or a review of the text it has now."""
    codes = {row.get("id"): row.get("code") for row in rows(work, "card_types")}
    cards = {str(card.get("id")): card for card in rows(work, "cards")}
    incidents = {str(row.get("id")): row for row in rows(ops, "incidents")}
    for card, checksum in reviewed.items():
        if card not in cards:
            found["a reviewed card that is gone"] += 1
        elif card not in described:
            found["a reviewed card that is withheld: its text changed or it names an enquiry"] += 1
        elif card_checksum(cards[card], incidents.get(card)) != checksum:
            found["a reviewed card whose text changed"] += 1
    open_origin = [
        cards[card] for card in described
        if card not in reviewed and codes.get(cards[card].get("card_type_id")) != "coach"
        and not any(str(cards[card].get(key) or "").strip() for key in ("unit_key", "rework_key"))
        and not cards[card].get("spec")
    ]
    if open_origin:
        planned = {row.get("card_id") for row in rows(msp, "wbs_nodes")}
        people = {row.get("id") for row in rows(work, "people") if row.get("kind") == "human"}
        unknown = sum(card.get("id") not in planned and card.get("created_by") not in people
                      for card in open_origin)
        if unknown:
            found["a card of unknown origin with text"] += unknown


def check_ops(ops: Any, described: set[str], found: collections.Counter[str]) -> None:
    for row in rows(ops, "incidents"):
        if str(row.get("id")) in described and "withheld" not in row:
            continue
        if any(value is not None for key, value in row.items() if key not in INCIDENT_KEPT):
            found["an incident of a withheld card with text"] += 1


def fetch(base: str, name: str) -> str:
    class NoRedirect(urllib.request.HTTPRedirectHandler):
        def redirect_request(self, *_args: Any, **_kwargs: Any) -> None:
            return None

    request = urllib.request.Request(
        f"{base.rstrip('/')}/design/data/{name}",
        headers={"User-Agent": "public-pack-check", "Cache-Control": "no-cache"},
    )
    with urllib.request.build_opener(NoRedirect).open(request, timeout=120) as response:
        return response.read().decode("utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--pack", type=Path, help="a pack directory")
    source.add_argument("--base-url", help="the public origin, read without credentials")
    parser.add_argument("--review", nargs="+", metavar="ID", help="print id and checksum")
    args = parser.parse_args()
    try:
        types = reviewed_types(LIST)
        reviewed = reviewed_cards(REVIEWED)
    except (OSError, ValueError) as error:
        print(f"public-cards: the reviewed list cannot be read: {error}", file=sys.stderr)
        return 2

    documents: dict[str, Any] = {}
    failed = False
    for name in FILES:
        try:
            text = (
                (args.pack / name).read_text(encoding="utf-8")
                if args.pack
                else fetch(args.base_url, name)
            )
            if name == "snapshot.js":
                match = re.fullmatch(r"\s*window\.CONVEYOR_SNAPSHOT\s*=\s*(.*?);?\s*", text, re.S)
                if match is None:
                    raise ValueError("not a snapshot script")
                text = match[1]
            documents[name] = json.loads(text)
        except (OSError, ValueError, RecursionError) as error:
            failed = True
            print(f"FAIL {name}: cannot be read ({type(error).__name__})")
    if args.review:
        cards = {row.get("id"): row for row in rows(documents.get("work.json"), "cards")}
        incidents = {row.get("id"): row for row in rows(documents.get("ops.json"), "incidents")}
        for card in args.review:
            checksum = card_checksum(cards[card], incidents.get(card)) if card in cards else None
            print(card, checksum or "cannot be reviewed: it is absent or has other text")
        return 1 if failed else 0
    sections = [
        ("the files", *(documents.get(name) for name in ("work.json", "ops.json", "msp.json"))),
    ]
    bundle = documents.get("snapshot.js")
    if isinstance(bundle, dict):
        sections.append(("snapshot.js", *(bundle.get(key) for key in ("work", "ops", "msp"))))
    elif "snapshot.js" in documents:
        failed = True
        print("FAIL snapshot.js: not an object")
    for name, work, ops, msp in sections:
        found: collections.Counter[str] = collections.Counter()
        described: set[str] = set()
        try:
            described = check_work(work, types, found)
            check_ops(ops, described, found)
            check_origins(work, ops, msp, described, reviewed, found)
        except (TypeError, ValueError) as error:
            found[f"unreadable rows ({type(error).__name__})"] += 1
        if found:
            failed = True
            print(f"FAIL {name}: " + "; ".join(f"{kind} x{n}" for kind, n in sorted(found.items())))
        else:
            total = len(rows(work, "cards"))
            print(f"ok   {name}: {len(described)} described, {total - len(described)} withheld")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
