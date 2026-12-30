#!/usr/bin/env python3
"""Refuse a stored design pack that carries text the public projection withholds (#4599).

The projection filters rows when a pack is generated. A pack is then stored: in a bundle ref, in
the live ref, on the site. This check reads the stored files themselves, so a pack written before
the rule, or edited after it, is refused before it is published again.

  check-public-pack.py --data docs/design/data

It uses the projection's own lists, `crates/store/src/public_card_types.txt` and
`public_approval_gates.txt`, and works by id:
  - every row file exists, parses and carries the rule's stamp; the directory holds only `.json`,
    `.js` and `.md` files and no subdirectory;
  - a card has text only when its type is listed, its board is not one of a project marked
    `work_withheld`, its parent is not withheld, and, for a coach card, the card it repeats is in
    the pack with its text; a withheld row carries structure only;
  - a plan node of a card without text, and every node below it, has no text, in the plan, the
    hierarchy, the phases and the frozen baselines;
  - any other row, in any file, that names a withheld card, run, plan node or project has no text.
    This is the default: a new section is covered without a change here;
  - an approval at an unlisted gate has no metadata, a `cards.*` approval has it only when it names
    a card with text, and a board decision has no note and no more metadata than its approval;
  - a name beside a person's id (approver, author, reviewer, baseline taker, waiver owner) belongs
    to a tenant member of `work.people`, or is the word `non-member`.

Findings name a file, a row id and a rule, never the text.

What it cannot see: text that names no id, such as a unit closure's `reviewer`. A person's name typed into a public card's title, a
register item, a standards page or an issue looks like any other text. The issue registry is
exempt, because it is a copy of the public issues. Pages under `docs/` are not read.

Exit: 0 publishable, 1 refused, 2 a file cannot be read. Both 1 and 2 must stop a publish.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
STAMP = "public-projection/v1"
SECTIONS = (
    "programme", "organisation", "config", "work", "msp", "artefacts", "architecture",
    "compliance", "ops", "measure", "delivery", "proofs", "secrets",
)
NON_MEMBER = "non-member"
#: The name fields the projection fills from a person's account, and the id beside each.
PERSON = {
    "approver_name": "approver_id", "author_name": "author_id", "reviewer_name": "reviewed_by",
    "taken_by_name": "taken_by", "approved_by_name": "approved_by",
    "reviewed_by_name": "reviewed_by", "owner_name": "owner_user_id",
    "assignee_name": "assignee_id",
}
STRUCTURE = {
    "id", "board_id", "list_id", "card_type_id", "parent_card_id", "archived_at", "name",
    "task_lists", "withheld",
}
UUID = re.compile(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}")
WRAPPER = re.compile(r"\A\s*(?:/\*.*?\*/\s*|//[^\n]*\n\s*)*window\.\w+\s*=\s*", re.S)


class Unreadable(Exception):
    pass


def allow_list(name: str) -> set[str]:
    path = ROOT / "crates/store/src" / name
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError as error:
        raise Unreadable(f"{name}: {error.strerror}") from error
    names = {line for line in lines if line and not line.startswith("#")}
    if not names:
        raise Unreadable(f"{name}: the list is empty")
    return names


def load(path: Path):
    try:
        text = path.read_text(encoding="utf-8")
        if path.suffix == ".md":
            return text.split("\n\n")
        if path.suffix == ".js":
            match = WRAPPER.match(text)
            if match is None:
                raise Unreadable(f"{path.name}: is not a window.<NAME> assignment")
            text = text[match.end() :].rstrip().removesuffix(";")
        return json.loads(text)
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as error:
        raise Unreadable(f"{path.name}: {type(error).__name__}") from error


def rows(section, key: str, where: str) -> list[dict]:
    value = section.get(key) if isinstance(section, dict) else None
    if not isinstance(value, list) or not all(isinstance(row, dict) for row in value):
        raise Unreadable(f"{where}: no `{key}` rows")
    return value


def names_any(value, ids: set[str], *, keys: bool = False) -> bool:
    """Whether a string inside `value` holds one of `ids`; with `keys`, an object's keys too."""
    if isinstance(value, str):
        return not ids.isdisjoint(UUID.findall(value)) or value in ids
    if isinstance(value, dict):
        return any(names_any(item, ids, keys=keys) for item in value.values()) or (
            keys and any(names_any(key, ids) for key in value)
        )
    if isinstance(value, list):
        return any(names_any(item, ids, keys=keys) for item in value)
    return False


def kept(key: str) -> bool:
    """The fields `withhold_rows` in `crates/store/src/snapshot.rs` keeps, and the names of states
    and codes the structural rows (runs, steps, usage) carry beside them."""
    return (
        key in {"id", "status", "kind", "severity", "phase_code", "gate", "via", "error_class",
                "decision", "decided_by_kind", "cost_usd", "tool_cost_usd", "project_key"}
        or key.endswith(("_id", "_at", "_hash"))
    )


def has_text(value, key: str = "") -> bool:
    if isinstance(value, str):
        return bool(value) and not kept(key) and not UUID.fullmatch(value)
    if isinstance(value, list):
        return any(has_text(item, key) for item in value)
    if isinstance(value, dict):
        return any(has_text(item, name) for name, item in value.items())
    return False


# Lists whose elements are rows of their own inside a larger row: the larger row may keep its text.
INNER = {
    "hierarchy": "work_packages",
    "project_baselines": ("wbs", "register"),
    "phase_progress": "phases",
}


def split_rows(value, names: tuple[str, ...], out: list) -> object:
    """`value` without the lists called `names`; their elements are appended to `out`."""
    if isinstance(value, dict):
        rest = {}
        for key, item in value.items():
            if key in names and isinstance(item, list):
                out.extend(item)
            else:
                rest[key] = split_rows(item, names, out)
        return rest
    if isinstance(value, list):
        return [split_rows(item, names, out) for item in value]
    return value


def outer_rows(value, path: str):
    """The outermost rows of a document: list elements, and the values of an id-keyed map."""
    if isinstance(value, list):
        for item in value:
            yield path, item
    elif isinstance(value, dict):
        for key, item in value.items():
            if UUID.fullmatch(key):
                yield path, {"id": key, "value": item}
            elif isinstance(item, (dict, list)):
                yield from outer_rows(item, f"{path}.{key}" if path else key)
            else:
                yield path, {key: item}


class Pack:
    """The rows of one projection: the files of a pack, or the sections of its `snapshot.js`."""

    def __init__(self, where: str, work, programme, msp, types: set[str], gates: set[str]):
        self.where, self.types, self.gates = where, types, gates
        self.found: list[str] = []
        self.work = work
        self.type_code = {r.get("id"): r.get("code") for r in rows(work, "card_types", where)}
        self.cards = rows(work, "cards", where)
        self.members = {str(r.get("id")) for r in rows(work, "people", where)}
        self.projects = {
            str(r.get("id"))
            for r in rows(programme, "projects", where)
            if r.get("work_withheld")
        }
        self.boards = {
            r.get("id")
            for r in rows(work, "boards", where)
            if str(r.get("project_id")) not in self.projects
        }
        self.cards_hidden = {str(r.get("id")) for r in self.cards if r.get("withheld")}
        self.cards_shown = {str(r.get("id")) for r in self.cards} - self.cards_hidden
        runs = {
            str(r.get("id"))
            for r in rows(work, "runs", where)
            if r.get("card_id") is not None and str(r.get("card_id")) not in self.cards_shown
        }
        self.nodes = self.plan(rows(msp, "wbs_nodes", where))
        self.private = self.cards_hidden | runs | self.nodes

    def refuse(self, what: str, row, why: str) -> None:
        self.found.append(f"{self.where}: {what} {row.get('id')}: {why}")

    def plan(self, nodes: list[dict]) -> set[str]:
        hidden = {
            str(r.get("id"))
            for r in nodes
            if r.get("withheld")
            or (r.get("card_id") is not None and str(r.get("card_id")) not in self.cards_shown)
        }
        while below := {
            str(r.get("id")) for r in nodes if str(r.get("parent_id")) in hidden
        } - hidden:
            hidden |= below
        return hidden

    def check_cards(self) -> None:
        for row in self.cards:
            code = self.type_code.get(row.get("card_type_id"))
            if row.get("withheld"):
                if (
                    row["withheld"] is not True
                    or set(row) - STRUCTURE
                    or row.get("name") is not None
                    or row.get("task_lists")
                ):
                    self.refuse("card", row, "a withheld row carries more than structure")
                if row.get("card_type_id") is not None and code not in self.types:
                    self.refuse("card", row, "a withheld row names its unlisted type")
                continue
            source = row.get("interrupted_card_id")
            if code not in self.types:
                self.refuse("card", row, "its type is not on the allow-list")
            elif row.get("board_id") not in self.boards:
                self.refuse("card", row, "its board holds withheld work")
            elif str(row.get("parent_card_id")) in self.cards_hidden:
                self.refuse("card", row, "its parent is withheld")
            elif (code == "coach" or source) and str(source) not in self.cards_shown:
                self.refuse("card", row, "it repeats the title of a card the pack does not show")

    def check_approvals(self, architecture) -> None:
        bare = set()
        for row in rows(self.work, "approvals", self.where):
            gate = str(row.get("gate"))
            if not row.get("meta"):
                bare.add(row.get("id"))
            elif (
                gate not in self.gates
                or names_any(row, self.private)
                or (gate.startswith("cards.") and not names_any(row, self.cards_shown))
            ):
                self.refuse("approval", row, "carries text it must withhold")
        for row in rows(architecture, "board_decisions", self.where):
            if row.get("meta") and (
                row.get("gate") not in self.gates
                or row.get("id") in bare
                or names_any(row, self.private)
            ):
                self.refuse("board decision", row, "carries text it must withhold")
            if any(one.get("note") for one in rows(row, "decisions", self.where)):
                self.refuse("board decision", row, "carries a decision's note")

    def check_names(self, value, name: str) -> None:
        """Every account name in a projection file is a member's."""
        if isinstance(value, dict):
            for field, key in PERSON.items():
                if (
                    key in value
                    and value.get(field) not in {None, NON_MEMBER}
                    and str(value[key]) not in self.members
                ):
                    self.refuse(f"{name} row", value, f"its {field} is not a tenant member's")
        if isinstance(value, (dict, list)):
            for item in value.values() if isinstance(value, dict) else value:
                self.check_names(item, name)

    def about_private(self, row) -> bool:
        # A project's own name and key are public, so only its `project_id` makes a row its work.
        return names_any(row, self.private, keys=True) or (
            isinstance(row, dict) and str(row.get("project_id")) in self.projects
        )

    def check_document(self, value, name: str) -> None:
        """Every row of a document that names a withheld id must be without text."""
        if not isinstance(value, dict):
            value = {"rows": value}
        for section, item in value.items():
            path = f"{name}.{section}"
            # Checked above, or the project's own row, which is public.
            if path in {"work.cards", "programme.projects"}:
                continue
            # A copy of the public issues.
            if path == "programme.issue_registry" or name == "issues":
                continue
            inner: list = []
            if section in INNER:
                names = INNER[section]
                names = (names,) if isinstance(names, str) else names
                item = split_rows(item, names, inner)
            for where, row in [*outer_rows({section: item}, ""), *((section, r) for r in inner)]:
                if path in {"work.boards", "work.lists"}:
                    continue
                if self.about_private(row) and has_text(row):
                    one = row.get("id") if isinstance(row, dict) else None
                    self.found.append(
                        f"{self.where}: {name}.{where} row {one}: carries text about withheld work"
                    )


def check(data: Path) -> tuple[list[str], int]:
    types = allow_list("public_card_types.txt")
    gates = allow_list("public_approval_gates.txt")
    if not data.is_dir():
        raise Unreadable(f"{data}: is not a directory")
    needed = {f"{section}.json" for section in SECTIONS} | {"snapshot.js"}
    found: list[str] = []
    files = {}
    for path in sorted(data.iterdir()):
        if path.is_dir() or path.is_symlink() or path.suffix not in {".json", ".js", ".md"}:
            found.append(f"{path.name}: is not a data file this check can read")
        else:
            files[path.name] = path
    missing = sorted(needed - set(files))
    if missing:
        raise Unreadable(f"absent from the pack: {', '.join(missing)}")
    read: dict[str, object] = {}
    for name, path in files.items():
        read[name] = load(path)
        if name in needed and (
            not isinstance(read[name], dict) or read[name].get("public_projection") != STAMP
        ):
            found.append(f"{name}: has no `{STAMP}` stamp; regenerate the pack")
    wrapper = read.pop("snapshot.js")
    if not isinstance(wrapper, dict):
        raise Unreadable("snapshot.js: is not an object")
    sections = {f"{section}.json": wrapper.get(section) for section in SECTIONS}
    # The wrapper's other keys are sections too (`rework`, `register`).
    extra = {key: value for key, value in wrapper.items() if key not in SECTIONS}
    for where, part in (("files", read), ("snapshot.js", {**sections, "wrapper.json": extra})):
        pack = Pack(
            where, part["work.json"], part["programme.json"], part["msp.json"], types, gates
        )
        pack.check_cards()
        pack.check_approvals(part["architecture.json"])
        for name, value in part.items():
            pack.check_document(value, name.rsplit(".", 1)[0])
            pack.check_names(value, name.rsplit(".", 1)[0])
        found += pack.found
    return found, len(files)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--data", type=Path, required=True, help="the pack's data directory")
    args = parser.parse_args()
    try:
        found, count = check(args.data)
    except Unreadable as error:
        print(f"FAIL: public-pack cannot read: {error}", file=sys.stderr)
        return 2
    for finding in found[:40]:
        print(f"FAIL: public-pack {finding}", file=sys.stderr)
    if found:
        print(f"public-pack: refused, {len(found)} finding(s)", file=sys.stderr)
        return 1
    print(f"ok: public-pack {count} data files carry only reviewed text")
    return 0


if __name__ == "__main__":
    sys.exit(main())
