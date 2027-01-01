#!/usr/bin/env python3
"""Read a public pack back: approval evidence follows the origin of its card (#4720).

`crates/store/src/public_approval_meta.rs` applies the rule when a pack is built. This check applies
it to files that already exist, with the same list, `crates/store/src/public_approval_meta.txt`:

- a field that is not on the list is a finding, whatever the origin of the approval is;
- an approval that names a withheld card, or whose origin the pack does not show, has only ids,
  counts, dates, kinds, commits and marks.

The origin is shown by a programme project, a programme contract, a governance body or a described
card that the approval names. The pack lists the architecture boards only, so for a decision of
another body the check relies on its id. `crates/store/tests/public_approval_meta_cases.json` holds
the exporter and this check to one answer.

  check-public-approval-meta.py --pack DIR        # a pack directory (docs/design/data)
  check-public-approval-meta.py --base-url URL    # the served files, without credentials

It prints the place of a field and the number of rows, never a value.

Exit: 0 every file follows the rule, 1 a finding, 2 the list or the arguments cannot be read.
"""

from __future__ import annotations

import re
import sys
import uuid
from collections import Counter
from pathlib import Path
from typing import Any

sys.dont_write_bytecode = True  # a check leaves nothing in the work tree
sys.path.insert(0, str(Path(__file__).resolve().parent))
import public_pack  # noqa: E402
from public_pack import rows  # noqa: E402

LIST = Path(__file__).resolve().parents[2] / "crates/store/src/public_approval_meta.txt"
SECTIONS = ("work", "architecture", "msp", "programme")
WITHHELD, PLACEHOLDER = "withheld", "placeholder"
MARKS = (WITHHELD, PLACEHOLDER)
BOARD_GATES = ("architecture_board", "design_board", "board")
FORMS = {"text", "count", "date", "kind", "target", "never"}
#: What `scripts/verify-project.py` calls placeholder evidence.
PLACEHOLDER_TEXT = re.compile(
    r"(?<![A-Za-z0-9])"
    r"(not measured|no instrument|unknown|tbd|to be determined|n/a|na|placeholder|none)"
    r"(?![A-Za-z0-9])",
    re.IGNORECASE | re.ASCII,
)
UUID = r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}"
ID = re.compile(rf"{UUID}|[0-9a-fA-F]{{32}}")
HASH = re.compile(r"(?:sha256:)?(?:[0-9a-f]{40}|[0-9a-f]{64})")
DATE = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}(?:[T ][0-9:.+Z-]{0,29})?")


class Rule:
    """The rule of the exporter, on a value that is already public."""

    def __init__(self, text: str) -> None:
        self.fields: dict[str, dict[str, list[str]]] = {}
        self.containers: dict[str, set[str]] = {}
        self.words: dict[str, list[str]] = {}
        for line in text.splitlines():
            parts = line.split()
            if line.startswith("#") or len(parts) < 2:
                continue
            group, place, form = parts[0], parts[1], parts[2:]
            if group == "words":
                self.words.setdefault(place, []).extend(form)
                continue
            if not form or form[0] not in FORMS:
                raise ValueError("a line has no known form")
            self.fields.setdefault(group, {})[place] = form
            self.containers.setdefault(group, set()).update(
                place[: at.start()] for at in re.finditer(r"[.\[]", place)
            )
        if not {"meta", "via"} <= set(self.fields):
            raise ValueError("the list is empty")

    def leads(self, group: str, place: str) -> bool:
        return place in self.fields[group] or place in self.containers[group]

    def publish(
        self, group: str, value: Any, shown: bool, unknown: set[str], place: str = ""
    ) -> Any:
        """The public form of a value; the places that the list does not know go to `unknown`."""

        def unreadable(where: str) -> str:
            unknown.add(printable(where))
            return WITHHELD

        if isinstance(value, dict):
            if place not in self.containers[group]:
                return unreadable(place) if value else {}
            any_key = f"{place}.<key>"
            public: dict[str, Any] = {}
            for number, (field, item) in enumerate(value.items(), 1):
                if self.leads(group, any_key):
                    key = field if shown else f"{WITHHELD}-{number}"
                    public[key] = self.publish(group, item, shown, unknown, any_key)
                    continue
                inside = f"{place}.{field}"
                if self.fields[group].get(inside) == ["never"]:
                    continue
                if re.search(r"[.\[]", field) or not self.leads(group, inside):
                    unknown.add(printable(inside))
                else:
                    public[field] = self.publish(group, item, shown, unknown, inside)
            return public
        if isinstance(value, list):
            inside = f"{place}[]"
            if self.leads(group, inside):
                return [self.publish(group, item, shown, unknown, inside) for item in value]
            return unreadable(inside) if value else []
        if value is None or value == "":
            return value
        form = self.fields[group].get(place)
        if form is None:
            return unreadable(place)
        return value if shown or self.is_structure(form, value) else mark(value)

    def is_structure(self, form: list[str], value: Any) -> bool:
        kind, words = form[0], form[1:]
        if not isinstance(value, str):
            return kind == "count" and not isinstance(value, bool)
        return bool(
            ID.fullmatch(value)
            or HASH.fullmatch(value)
            or (kind == "date" and DATE.fullmatch(value))
            or (kind == "kind" and value in words)
            or (kind == "target" and self.is_target(value))
        )

    def is_target(self, text: str) -> bool:
        noun, _, rest = text.partition("/")
        row, slash, verb = rest.partition("/")
        return (
            noun in self.words.get("noun", [])
            and bool(ID.fullmatch(row))
            and (not slash or verb in self.words.get("verb", []))
        )

    def meta(self, value: Any, shown: bool, unknown: set[str]) -> Any:
        if value is None:
            return {}
        if not isinstance(value, dict):
            unknown.add("")
            return {"target": WITHHELD}
        return self.publish("meta", value, shown, unknown)

    def via(self, value: Any, shown: bool, unknown: set[str]) -> Any:
        return self.publish("via", value, shown, unknown) if isinstance(value, dict) else {}

    def evidence(self, value: Any, shown: bool, unknown: set[str]) -> Any:
        return self.publish("meta", value, shown, unknown, ".evidence")

    def demo(self, value: Any, shown: bool, unknown: set[str]) -> Any:
        """A demo credit. What a check of a credit refuses stays refusable: an item that names a
        placeholder in an absent field has a mark of its own, and an item without any text never
        gains one."""
        public = self.evidence(value, shown, unknown)
        if isinstance(value, list) and isinstance(public, list):
            return [credit(item, kept) for item, kept in zip(value, public, strict=True)]
        return credit(value, public)

    def findings(
        self, group: str, value: Any, shown: bool, table: str, found: Counter[str]
    ) -> None:
        """What the rule would not have published in a value of a pack."""
        unknown: set[str] = set()
        publish = {"meta": self.meta, "via": self.via, "demo": self.demo, "dod": self.evidence}
        public = publish[group](value, shown, unknown)
        places = sorted(unknown - own_marks(value, group))
        for place in places:
            found[f"{table} {place or '(no object)'}: an unknown field"] += 1
        if not places and public != value:
            found[f"{table}: text or a sender without a shown origin"] += 1


def own_marks(value: Any, group: str) -> set[str]:
    """The places where the exporter itself writes a mark that the list does not know."""
    places = set()
    for item in value if isinstance(value, list) else [value]:
        if group == "demo" and isinstance(item, dict) and item.get(WITHHELD) == PLACEHOLDER:
            places |= {f".evidence.{WITHHELD}", f".evidence[].{WITHHELD}"}
    if value in MARKS and group in ("demo", "dod"):
        places.add(".evidence")
    return places | (mark_places(value, "" if group == "meta" else ".evidence"))


def mark_places(value: Any, place: str) -> set[str]:
    """Every place that holds a mark in place of an object or a list that could not be read."""
    if isinstance(value, dict):
        found = set()
        for field, item in value.items():
            if field != WITHHELD:
                found |= mark_places(item, f"{place}.{field}")
        return found
    if isinstance(value, list):
        return set().union(*(mark_places(item, f"{place}[]") for item in value))
    return {printable(place)} if isinstance(value, str) and value in MARKS else set()


def mark(value: Any) -> str:
    return PLACEHOLDER if isinstance(value, str) and PLACEHOLDER_TEXT.search(value) else WITHHELD


def credit(item: Any, public: Any) -> Any:
    if names_placeholder(item) and not names_placeholder(public):
        public = {**public, WITHHELD: PLACEHOLDER} if isinstance(public, dict) else PLACEHOLDER
    return None if has_text(public) and not has_text(item) else public


def has_text(item: Any) -> bool:
    values = item.values() if isinstance(item, dict) else [item]
    return any(isinstance(value, str) and value.strip() for value in values)


def names_placeholder(value: Any) -> bool:
    if isinstance(value, dict):
        return any(names_placeholder(part) for pair in value.items() for part in pair)
    if isinstance(value, list):
        return any(map(names_placeholder, value))
    return value is None or (isinstance(value, str) and bool(PLACEHOLDER_TEXT.search(value)))


def printable(place: str) -> str:
    """A place whose every part looks like the name of a field; another key is a value."""
    return ".".join(
        part if re.fullmatch(r"(?:<key>|[a-z0-9_]{0,40})(?:\[\])*", part) else "<another key>"
        for part in place.split(".")
    )


class Origins:
    """Which approvals show their origin, as far as the pack tells."""

    def __init__(self, sections: public_pack.Sections) -> None:
        work, architecture = sections["work"], sections["architecture"]
        cards = rows(work, "cards")
        self.described = {row["id"] for row in cards if "withheld" not in row}
        hidden = {row["id"] for row in cards if "withheld" in row}
        self.card_of_run = {row["id"]: row.get("card_id") for row in rows(work, "runs")}
        runs = {run for run, card in self.card_of_run.items() if card in hidden}
        steps = {row["id"] for row in rows(work, "run_steps") if row.get("run_id") in runs}
        self.withheld = hidden | runs | steps
        self.projects = {
            row["id"] for row in rows(sections["programme"], "projects") if row.get("programme_id")
        }
        contracts = [
            row for row in rows(architecture, "contracts") if row.get("project_id") in self.projects
        ]
        self.contracts = {row["id"] for row in contracts}
        self.cited = {row.get("approval_id") for row in contracts}
        # A board decision is an approval too; the list of approvals has not all of them.
        self.approvals = {row["id"]: row for row in rows(architecture, "board_decisions")}
        self.approvals |= {row["id"]: row for row in rows(work, "approvals")}

    def names_withheld(self, value: Any) -> bool:
        if isinstance(value, dict):
            return any(self.names_withheld(part) for pair in value.items() for part in pair)
        if isinstance(value, list):
            return any(map(self.names_withheld, value))
        if not isinstance(value, str):
            return False
        found = re.findall(rf"(?=({UUID}))", value)
        if re.fullmatch(r"[0-9a-fA-F]{32}", value):
            found.append(str(uuid.UUID(value)))
        return any(text.lower() in self.withheld for text in found)

    def shown(self, approval: Any) -> bool:
        row = self.approvals.get(approval)
        if row is None:
            return False
        stored = row.get("meta")
        meta: dict[str, Any] = stored if isinstance(stored, dict) else {}
        target = re.match(rf"card/({UUID})", str(meta.get("target") or ""))
        proposed = meta.get("proposed_input")
        cards = {
            row.get("card_id"),
            self.card_of_run.get(row.get("run_id")),
            target and target[1].lower(),
            proposed.get("id") if isinstance(proposed, dict) else None,
        }
        known = (
            row.get("project_id") in self.projects
            or approval in self.cited
            or meta.get("subject_id") in self.contracts
            or (row.get("gate") in BOARD_GATES and ID.fullmatch(str(meta.get("body_id"))))
            or bool(cards & self.described)
        )
        named = [row.get("card_id"), row.get("run_id"), meta]
        return bool(known) and not self.names_withheld(named)


def check(rule: Rule, sections: public_pack.Sections, found: Counter[str]) -> str:
    work, architecture = sections["work"], sections["architecture"]
    origins = Origins(sections)
    shown = {approval for approval in origins.approvals if origins.shown(approval)}
    for row in rows(work, "approvals"):
        rule.findings("meta", row.get("meta"), row["id"] in shown, "approval.meta", found)
    for row in rows(architecture, "board_decisions"):
        rule.findings("meta", row.get("meta"), row["id"] in shown, "board decision meta", found)
        for decision in rows(row, "decisions"):
            if row["id"] not in shown and decision.get("note") not in (None, "", *MARKS):
                found["a note without a shown origin"] += 1
    for row in rows(work, "approval_decisions"):
        rule.findings("via", row.get("via"), row.get("approval_id") in shown, "via", found)
    for row in rows(sections["msp"], "demo_credits"):
        rule.findings("demo", row.get("evidence"), row["id"] in shown, "demo credit", found)
    for card in rows(work, "cards"):
        if not card.get("spec"):
            continue
        for row in rows(card["spec"], "dod"):
            evidence = row.get("evidence")
            of_card = card["id"] in origins.described and not origins.names_withheld(evidence)
            rule.findings("dod", evidence, of_card, "definition of done", found)
            if not of_card and (row.get("verified") is not False or "source" in row):
                found["a definition-of-done row proven without a shown origin"] += 1
    return f"{len(shown)} approval(s) shown, {len(origins.approvals) - len(shown)} withheld"


def main() -> int:
    args = public_pack.parser(__doc__).parse_args()
    try:
        rule = Rule(LIST.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        print(f"public-approval-meta: the list cannot be read: {error}", file=sys.stderr)
        return 2
    source = public_pack.Source(args.pack, args.base_url)
    return public_pack.report(
        source, SECTIONS, lambda sections, found: check(rule, sections, found)
    )


if __name__ == "__main__":
    sys.exit(main())
