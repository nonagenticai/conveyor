#!/usr/bin/env python3
"""Read a public pack back: it carries reviewed approval fields only (#4720).

`crates/store/src/public_approval_meta.txt` lists the approval fields a public pack may carry and
the form of each value; `crates/store/src/public_approval_meta.rs` applies the list when a pack is
built. This check applies the same list to files that already exist, so a pack from an older binary
is refused before it is published, and the served files can be read back without a login.

  check-public-approval-meta.py --pack DIR        # a pack directory (docs/design/data)
  check-public-approval-meta.py --base-url URL    # the served files, without credentials

It prints, for each file, a count and the names of the fields; never a value. A file or a row set
that is missing, redirected or unreadable is a failure, not a zero.

Exit: 0 every file follows the list, 1 a finding, 2 the list or the arguments cannot be read.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import urllib.error
import urllib.request
from collections import Counter
from collections.abc import Callable, Iterator
from pathlib import Path
from typing import Any

LIST = Path(__file__).resolve().parents[2] / "crates/store/src/public_approval_meta.txt"
WITHHELD = "withheld"
PLACEHOLDER = "placeholder"
#: What `scripts/verify-project.py` calls placeholder evidence.
PLACEHOLDER_TEXT = re.compile(
    r"(?<![A-Za-z0-9])"
    r"(not measured|no instrument|unknown|tbd|to be determined|n/a|na|placeholder|none)"
    r"(?![A-Za-z0-9])",
    re.IGNORECASE | re.ASCII,
)
UUID = re.compile(
    r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|[0-9a-f]{32}", re.I | re.A
)
REFERENCES = (
    UUID,
    re.compile(r"(?:sha256:)?(?:[0-9a-f]{40}|[0-9a-f]{64})"),
    re.compile(r"#[0-9]{1,6}"),
    re.compile(
        r"https://github\.com/nonagenticai/conveyor/(?:issues|pull|commit|actions/runs)/[0-9a-f]{1,40}"
    ),
    re.compile(
        r"(?=.{1,200}\Z)(?:docs|scripts|crates|apps|acceptance|migrations|proof|seed)"
        r"(?:/(?!\.{1,2}(?:/|\Z))[A-Za-z0-9._-]+)+"
    ),
)
#: Field names of an approval that no other public record uses; the record files carry none of them.
APPROVAL_ONLY = (
    "proposed_input",
    "proposed_answer",
    "evidence_waiver",
    "evidence_source",
    "sender_ref",
)
DATA_FILES = ("snapshot.js", "work.json", "architecture.json", "msp.json")
RECORD_FILES = ("standards.json", "standards.js")
MISSING = object()


def read_list(path: Path) -> dict[tuple[str, str], list[str]]:
    reviewed: dict[tuple[str, str], list[str]] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        words = line.split()
        if len(words) > 1 and not line.startswith("#"):
            reviewed.setdefault((words[0], words[1]), []).extend(words[2:])
    if not reviewed:
        raise ValueError("the list is empty")
    return reviewed


class Rule:
    """The Rust filter again. `crates/store/tests/public_approval_meta_cases.json` binds the two."""

    def __init__(self, reviewed: dict[tuple[str, str], list[str]]) -> None:
        self.reviewed = reviewed

    def form(self, group: str, field: str) -> str | None:
        return (self.reviewed.get((group, field)) or [None])[0]

    def is_target(self, text: str) -> bool:
        parts = text.split("/")
        if len(parts) == 1:
            return bool(UUID.fullmatch(text))
        return (
            len(parts) in (2, 3)
            and parts[0] in self.reviewed.get(("words", "noun"), [])
            and bool(UUID.fullmatch(parts[1]))
            and (len(parts) == 2 or parts[2] in self.reviewed.get(("words", "verb"), []))
        )

    def field(self, group: str, field: str, value: Any) -> Any:
        """The value of one field when it has the reviewed form, or MISSING."""
        form = self.form(group, field)
        if not isinstance(value, str):
            return MISSING
        public = (
            (form == "uuid" and UUID.fullmatch(value))
            or (form == "target" and self.is_target(value))
            or (form == "reference" and is_reference(value))
            or (form == "word" and value in self.reviewed[(group, field)][1:])
        )
        return value if public else MISSING

    def fields(self, group: str, value: Any) -> dict[str, Any]:
        """The reviewed fields of one object, WITHHELD where a value has another form."""
        kept: dict[str, Any] = {}
        for name, item in value.items() if isinstance(value, dict) else ():
            form = self.form(group, name)
            if form is None or item is None or item == "":
                continue
            if form == "evidence" and isinstance(item, list):
                kept[name] = [self.marked(self.references(value)) for value in item]
            elif form == "evidence":
                kept[name] = self.marked(self.references(item))
            else:
                kept[name] = self.marked(self.field(group, name, item))
        return kept

    def references(self, value: Any, mark: bool = False) -> Any:
        """The references in an evidence value; with `mark` a placeholder text leaves its mark."""
        if isinstance(value, list):
            items = [kept for item in value if (kept := self.references(item, mark)) is not MISSING]
            return items or MISSING
        if isinstance(value, dict):
            kept: dict[str, Any] = {}
            for name, item in value.items():
                if self.form("evidence", name) is None:
                    if mark and names_placeholder({name: item}):
                        kept[WITHHELD] = PLACEHOLDER
                    continue
                if isinstance(item, dict | list):
                    public = self.references(item, mark)
                else:
                    public = self.field("evidence", name, item)
                    if public is MISSING and mark and names_placeholder(item):
                        public = PLACEHOLDER
                if public is not MISSING:
                    kept[name] = public
            return kept or MISSING
        if isinstance(value, str) and is_reference(value):
            return value
        return PLACEHOLDER if mark and names_placeholder(value) else MISSING

    def meta(self, value: Any) -> Any:
        if value is not None and not isinstance(value, dict):
            return {"target": WITHHELD}
        return self.fields("meta", value)

    def via(self, value: Any) -> Any:
        return self.fields("via", value)

    @staticmethod
    def marked(public: Any) -> Any:
        return WITHHELD if public is MISSING else public

    def demo(self, value: Any) -> Any:
        """The evidence of one demo credit; without any reference it is empty."""
        if not isinstance(value, list):
            public = self.credit(value)
            return [] if public == WITHHELD else public
        items = [self.credit(item) for item in value]
        return [] if all(item == WITHHELD for item in items) else items

    def credit(self, item: Any) -> Any:
        """One item. A check refuses an item without any text, so such an item never gains one
        here: it is published as null, which every check of a credit refuses."""
        public = self.marked(self.references(item, mark=True))
        return None if has_text(public) and not has_text(item) else public

    def dod(self, row: dict[str, Any], scenarios: Any) -> dict[str, Any]:
        """One definition-of-done row as the projection writes it."""
        key = row.get("scenario")
        verify = next(
            (
                s.get("verify")
                for s in scenarios or []
                if isinstance(s, dict) and s.get("key") == key
            ),
            None,
        )
        evidence = row.get("evidence")
        items = evidence if isinstance(evidence, list) else [] if evidence is None else [evidence]
        public = {**row, "evidence": [self.proof(item, (key, verify)) for item in items]}
        if "source" in public and self.field("dod", "source", public["source"]) is MISSING:
            del public["source"]
        return public

    def proof(self, item: Any, known: tuple[Any, Any]) -> Any:
        """One evidence item, or WITHHELD: without a field that says what it proves, the item
        could prove something else."""
        kept = self.references(item)
        if not isinstance(item, dict):
            return WITHHELD if kept is MISSING else kept
        kept = {} if kept is MISSING else kept
        for name, value in item.items():
            form = self.form("dod", name)
            absent = value is None or (form == "uuid" and value == "")
            if absent or form not in ("scenario", "uuid"):
                continue
            if form == "scenario" and isinstance(value, str) and value in known:
                kept[name] = value
            elif form == "scenario" or self.field("dod", name, value) is MISSING:
                return WITHHELD
        return kept or WITHHELD


def is_reference(text: str) -> bool:
    return any(form.fullmatch(text) for form in REFERENCES)


def has_text(item: Any) -> bool:
    values = item.values() if isinstance(item, dict) else [item]
    return any(isinstance(value, str) and value.strip() for value in values)


def names_placeholder(value: Any) -> bool:
    if value is None:
        return True
    if isinstance(value, str):
        return bool(PLACEHOLDER_TEXT.search(value))
    if isinstance(value, list):
        return any(names_placeholder(item) for item in value)
    if isinstance(value, dict):
        return any(
            names_placeholder(name) or names_placeholder(item) for name, item in value.items()
        )
    return False


def printable(name: str) -> str:
    """A field name is printed only when it has the form of one."""
    return name if re.fullmatch(r"[a-z][a-z0-9_]{0,39}", name) else "(unnamed)"


def withheld(raw: Any, kept: Any, name: str) -> Iterator[str]:
    """The name of every field of `raw` that the rule does not publish as it stands."""
    if isinstance(raw, dict) and isinstance(kept, dict):
        for field, value in raw.items():
            if field not in kept:
                yield printable(field)
            else:
                yield from withheld(value, kept[field], printable(field))
    elif isinstance(raw, list) and isinstance(kept, list) and len(raw) == len(kept):
        for value, public in zip(raw, kept, strict=False):
            yield from withheld(value, public, name)
    elif raw != kept:
        yield name


class Pack:
    """The findings of one file."""

    def __init__(self, rule: Rule) -> None:
        self.rule = rule
        self.fields: Counter[str] = Counter()
        self.broken: list[str] = []

    def rows(self, section: Any, name: str) -> list[dict[str, Any]]:
        rows = section.get(name) if isinstance(section, dict) else None
        if not isinstance(rows, list) or not all(isinstance(row, dict) for row in rows):
            self.broken.append(f"no readable `{name}` rows")
            return []
        return rows

    def compare(
        self, rows: list[dict[str, Any]], field: str, publish: Callable[[Any], Any]
    ) -> None:
        for row in rows:
            if field in row:
                self.fields.update(withheld(row[field], publish(row[field]), field))

    def work(self, section: Any) -> None:
        self.compare(self.rows(section, "approvals"), "meta", self.rule.meta)
        self.compare(self.rows(section, "approval_decisions"), "via", self.rule.via)
        for card in self.rows(section, "cards"):
            spec = card.get("spec")
            if spec is None:
                continue
            for row in self.rows(spec, "dod"):
                self.fields.update(withheld(row, self.rule.dod(row, spec.get("scenarios")), "dod"))

    def architecture(self, section: Any) -> None:
        rows = self.rows(section, "board_decisions")
        self.compare(rows, "meta", self.rule.meta)
        for row in rows:
            for decision in self.rows(row, "decisions"):
                if "note" in decision:
                    self.fields["note"] += 1
                if "via" in decision:
                    self.compare([decision], "via", self.rule.via)

    def msp(self, section: Any) -> None:
        self.compare(self.rows(section, "demo_credits"), "evidence", self.rule.demo)

    def record(self, value: Any) -> None:
        if isinstance(value, dict):
            self.fields.update(name for name in APPROVAL_ONLY if name in value)
            for item in value.values():
                self.record(item)
        elif isinstance(value, list):
            for item in value:
                self.record(item)


def parse(name: str, text: str) -> Any:
    if name.endswith(".js"):
        match = re.fullmatch(r"\s*window\.[A-Z_]+\s*=\s*(.*?);?\s*", text, re.S)
        if match is None:
            raise ValueError("not a data script")
        text = match[1]
    return json.loads(text)


def check(name: str, text: str, rule: Rule) -> Pack:
    pack = Pack(rule)
    try:
        document = parse(name, text)
    except (ValueError, RecursionError):
        pack.broken.append("unreadable")
        return pack
    if not isinstance(document, dict):
        pack.broken.append("not an object")
    elif name in RECORD_FILES:
        pack.record(document)
    else:
        for section in ("work", "architecture", "msp"):
            if name == "snapshot.js":
                getattr(pack, section)(document.get(section))
            elif name == f"{section}.json":
                getattr(pack, section)(document)
    return pack


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *_args: Any, **_kwargs: Any) -> None:
        return None


def fetch(base: str, name: str) -> str:
    request = urllib.request.Request(
        f"{base.rstrip('/')}/design/data/{name}",
        headers={"User-Agent": "public-pack-check", "Cache-Control": "no-cache"},
    )
    with urllib.request.build_opener(NoRedirect).open(request, timeout=120) as response:
        if response.status != 200:
            raise OSError(f"HTTP {response.status}")
        return response.read().decode("utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--pack", type=Path, help="a pack directory")
    source.add_argument("--base-url", help="the public origin, read without credentials")
    parser.add_argument("--list", type=Path, default=LIST, help="the reviewed list")
    args = parser.parse_args()
    try:
        rule = Rule(read_list(args.list))
    except (OSError, ValueError) as error:
        print(
            f"public-approval-meta: the reviewed list cannot be read: {type(error).__name__}",
            file=sys.stderr,
        )
        return 2

    # The record files are written after the snapshot, so a bundle in the making has none yet.
    names = [*DATA_FILES, *RECORD_FILES]
    if args.pack:
        names = [*DATA_FILES, *(name for name in RECORD_FILES if (args.pack / name).exists())]
    failed = False
    for name in names:
        try:
            text = (
                (args.pack / name).read_text(encoding="utf-8")
                if args.pack
                else fetch(args.base_url, name)
            )
        except urllib.error.HTTPError as error:
            failed = True
            print(f"FAIL {name}: HTTP {error.code}")
            continue
        except (OSError, ValueError) as error:
            failed = True
            print(f"FAIL {name}: cannot be read ({type(error).__name__})")
            continue
        pack = check(name, text, rule)
        count = sum(pack.fields.values())
        names_found = ", ".join(f"{field} x{n}" for field, n in sorted(pack.fields.items()))
        problems = "; ".join(sorted(set(pack.broken)))
        if count or pack.broken:
            failed = True
            print(
                f"FAIL {name}: {count} withheld field(s)"
                + (f": {names_found}" if count else "")
                + (f"; {problems}" if problems else "")
            )
        else:
            print(f"ok   {name}: 0 withheld fields")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
