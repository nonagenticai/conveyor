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
  - a standalone project tied to a customer is absent. `programme.withheld_projects` lists only its
    id, and no row that names it has text. A project of the CRM type is never public in full;
  - a card has text only when its type is listed, its parent is not withheld, for a coach card the
    card it repeats is in the pack with its text, and beside leads a plan node names it; a withheld
    row carries structure only;
  - a plan node of a card without text, and every node below it, has no text, in the plan, the
    hierarchy, the phases and the frozen baselines;
  - any other row, in any file, that names withheld work has no text. Withheld work is a withheld
    project, card, run or plan node, and every row marked `withheld` that is not `unlinked`. This is
    the default: a new section is covered without a change here;
  - in a project marked `work_withheld`, which holds leads, a row has text only with a link to the
    plan: it names a shown plan node, a baseline, a registered output or a shown card, it is the
    contract of a plan phase, or it names an architecture row with such a link. The same holds for a
    row that names an `unlinked` one;
  - a row marked `withheld` has only ids, dates, states and numbers;
  - an approval at an unlisted gate has no metadata, a `cards.*` approval has it only when it names
    a card with text, and a board decision has no note and no more metadata than its approval;
  - a name beside a person's id (approver, author, reviewer, baseline taker, waiver owner) belongs
    to a tenant member of `work.people`, or is the word `non-member`.

Findings name a file, a row id and a rule, never the text.

What it cannot see: text that names no id. A name typed into a public title or a plan document looks
like any other text, so authors keep outside names out of them. The issue registry is exempt,
because it is a copy of the public issues. Pages under `docs/` are not read.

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
UUID = re.compile(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", re.I)
#: Checked row by row in `check_approvals`; their ids withhold nothing.
DECIDED = {"work.approvals", "architecture.board_decisions"}
#: Their `snapshot` holds copies of rows.
COPIES = {"msp.project_baselines", "msp.programme_baselines"}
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
        return any(one.lower() in ids for one in UUID.findall(value)) or value in ids
    if isinstance(value, dict):
        return any(names_any(item, ids, keys=keys) for item in value.values()) or (
            keys and any(names_any(key, ids) for key in value)
        )
    if isinstance(value, list):
        return any(names_any(item, ids, keys=keys) for item in value)
    return False


def kept(key: str, strict: bool) -> bool:
    """The fields `withhold_row` in `crates/store/src/snapshot.rs` keeps. Without `strict`, also the
    names of states and codes the structural rows (runs, steps, usage) carry beside them."""
    return (
        key in {"id", "status", "state", "decision", "kind", "severity", "phase_code"}
        or key.endswith(("_id", "_at"))
        or not strict
        and (
            key in {"gate", "via", "error_class", "decided_by_kind", "cost_usd", "tool_cost_usd",
                    "project_key"}
            or key.endswith("_hash")
        )
    )


def has_text(value, key: str = "", *, strict: bool = False) -> bool:
    if isinstance(value, str):
        return bool(value) and not kept(key, strict) and not UUID.fullmatch(value)
    if isinstance(value, list):
        return any(has_text(item, key, strict=strict) for item in value)
    if isinstance(value, dict):
        return any(has_text(item, name, strict=strict) for name, item in value.items())
    return False


def output_categories() -> set[str]:
    """The names `canonical_category` in `crates/domain/src/output_standard.rs` accepts."""
    path = ROOT / "seed/output-standard.json"
    try:
        standard = json.loads(path.read_text(encoding="utf-8"))
        return {*standard["categories"], *standard["aliases"]}
    except (OSError, ValueError, KeyError) as error:
        raise Unreadable(f"{path.name}: {type(error).__name__}") from error


# Lists whose elements are rows of their own inside a larger row: the larger row may keep its text.
INNER = {
    "hierarchy": "work_packages",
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


def copied_rows(value, out: list, of_plan: bool = False) -> object:
    """A baseline's `snapshot` without the rows copied into it. Those are appended to `out`, each
    with whether it is a copy of the plan."""
    if isinstance(value, dict):
        return {k: copied_rows(item, out, of_plan or k == "wbs") for k, item in value.items()}
    if isinstance(value, list):
        out.extend((item, of_plan) for item in value if isinstance(item, dict))
        return [item for item in value if not isinstance(item, dict)]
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

    def __init__(self, where: str, part: dict, types: set[str], gates: set[str]):
        self.where, self.types, self.gates = where, types, gates
        self.found: list[str] = []
        work, programme, msp = part["work.json"], part["programme.json"], part["msp.json"]
        artefacts, architecture = part["artefacts.json"], part["architecture.json"]
        self.work, self.architecture = work, architecture
        self.type_code = {r.get("id"): r.get("code") for r in rows(work, "card_types", where)}
        self.cards = rows(work, "cards", where)
        self.members = {str(r.get("id")) for r in rows(work, "people", where)}
        self.projects = rows(programme, "projects", where)
        absent = programme.get("withheld_projects")
        if not isinstance(absent, list):
            self.found.append(f"{where}: programme.withheld_projects: is absent")
            absent = []
        self.absent = {str(one).lower() for one in absent}
        self.lead_projects = {str(r.get("id")) for r in self.projects if r.get("work_withheld")}
        boards = rows(work, "boards", where)
        self.boards = {r.get("id") for r in boards}
        self.lead_boards = {r.get("id") for r in boards if self.beside_leads(r)}
        self.cards_hidden = {str(r.get("id")) for r in self.cards if r.get("withheld")}
        self.cards_shown = {str(r.get("id")) for r in self.cards} - self.cards_hidden
        runs = {
            str(r.get("id"))
            for r in rows(work, "runs", where)
            if str(r.get("card_id")) not in self.cards_shown
            and (r.get("card_id") is not None or self.beside_leads(r))
        }
        nodes = rows(msp, "wbs_nodes", where)
        hidden_nodes = self.plan(nodes)
        self.planned = {
            str(r.get("card_id")) for r in nodes if str(r.get("id")) not in hidden_nodes
        }
        marked = {True: set(), False: set()}
        for name in SECTIONS:
            section = part[f"{name}.json"]
            for key, value in section.items() if isinstance(section, dict) else ():
                if f"{name}.{key}" in DECIDED or name in {"delivery", "proofs"}:
                    continue
                for row in value if isinstance(value, list) else ():
                    if isinstance(row, dict) and row.get("withheld") and row.get("id"):
                        marked[bool(row.get("unlinked"))].add(str(row["id"]))
        self.unlinked = marked[True]
        self.private = self.absent | self.cards_hidden | runs | hidden_nodes | marked[False]
        self.linked = self.plan_links(nodes, rows(msp, "project_baselines", where),
                                      rows(artefacts, "documents", where))
        # An approval, a copy in a baseline, a delivery step or a proof is about a row, so a row
        # beside leads that kept its text is a link for these.
        self.followed = self.linked | {
            str(row.get("id"))
            for name in SECTIONS
            if isinstance(part[f"{name}.json"], dict)
            for key, value in part[f"{name}.json"].items()
            if isinstance(value, list) and f"{name}.{key}" not in DECIDED
            for row in value
            if self.beside_leads(row) and not row.get("withheld")
        } - self.private

    def beside_leads(self, row) -> bool:
        return isinstance(row, dict) and str(row.get("project_id")) in self.lead_projects

    def plan_links(self, nodes: list[dict], baselines: list[dict], documents: list[dict]) -> set:
        """The plan of the projects that hold leads, and what is linked to it."""
        if not self.lead_projects:
            return set()
        categories = output_categories()
        outputs = [
            r for r in documents
            if str(r.get("category")).strip() in categories
            or str(r.get("card_id")) in self.cards_shown
        ]
        linked = {
            str(r.get("id")) for r in [*nodes, *baselines, *outputs] if self.beside_leads(r)
        }
        linked |= {str(r.get("id")) for r in self.cards if r.get("board_id") in self.lead_boards}
        linked -= self.private
        phases = {
            (r.get("project_id"), r.get("phase_code"))
            for r in rows(self.architecture, "phase_nodes", self.where)
            if str(r.get("id")) in linked
        }
        for key in ("artifacts", "contracts", "compliance_reviews", "waivers"):
            linked |= {
                str(r.get("id"))
                for r in rows(self.architecture, key, self.where)
                if self.beside_leads(r)
                and (
                    names_any(r, linked)
                    or key == "contracts"
                    and (r.get("project_id"), r.get("phase_code")) in phases
                )
            }
        return linked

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

    def check_projects(self) -> None:
        for row in self.projects:
            if str(row.get("id")) in self.absent:
                self.refuse("project", row, "is withheld and must be absent")
            elif row.get("project_type_code") == "crm" and str(row.get("id")) not in (
                self.lead_projects
            ):
                self.refuse("project", row, "holds customer records and is not marked")
            elif row.get("work_withheld") and row.get("programme_id") is None:
                self.refuse("project", row, "is a customer's and must be absent")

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
                self.refuse("card", row, "its board is not in the pack")
            elif row.get("board_id") in self.lead_boards and str(row.get("id")) not in self.planned:
                self.refuse("card", row, "it is beside leads and no plan node names it")
            elif names_any(row, self.private):
                self.refuse("card", row, "it names withheld work")
            elif str(row.get("parent_card_id")) in self.cards_hidden:
                self.refuse("card", row, "its parent is withheld")
            elif (code == "coach" or source) and str(source) not in self.cards_shown:
                self.refuse("card", row, "it repeats the title of a card the pack does not show")

    def check_approvals(self) -> None:
        bare = set()
        for row in rows(self.work, "approvals", self.where):
            gate = str(row.get("gate"))
            if not row.get("meta"):
                bare.add(row.get("id"))
            elif (
                gate not in self.gates
                or row.get("withheld")
                or self.must_be_bare(row, beside=True, links=self.followed)
                or (gate.startswith("cards.") and not names_any(row, self.cards_shown))
            ):
                self.refuse("approval", row, "carries text it must withhold")
        for row in rows(self.architecture, "board_decisions", self.where):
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

    def must_be_bare(self, row, *, beside: bool, links: set[str]) -> bool:
        """Whether the row names withheld work or, with `beside`, names none of `links`."""
        return names_any(row, self.private, keys=True) or (
            beside
            and (self.beside_leads(row) or names_any(row, self.unlinked))
            and not names_any(row, links)
        )

    def check_document(self, value, name: str) -> None:
        """Every row of a document that names a withheld id must be without text."""
        if not isinstance(value, dict):
            value = {"rows": value}
        # A derived file is made from the sections; its rows are held to the ids they name.
        projected = name in SECTIONS
        for section, item in value.items():
            path = f"{name}.{section}"
            if path in {"work.cards", *DECIDED}:
                continue
            # A copy of the public issues.
            if path == "programme.issue_registry" or name == "issues":
                continue
            inner: list = []
            if section in INNER:
                item = split_rows(item, (INNER[section],), inner)
            found = [(where, row, False) for where, row in outer_rows({section: item}, "")]
            found += [(section, row, False) for row in inner]
            if path in COPIES:
                found = []
                for row in rows(value, section, self.where):
                    copies: list = []
                    rest = {**row, "snapshot": copied_rows(row.get("snapshot"), copies)}
                    found.append((section, rest, False))
                    found += [
                        (section, one, self.beside_leads(row) and not of_plan)
                        for one, of_plan in copies
                    ]
            follows = path in COPIES or name in {"delivery", "proofs"}
            links = self.followed if follows else self.linked
            for where, row, copied_beside in found:
                marked = isinstance(row, dict) and row.get("withheld") is True
                # A board's name is structure; its cards are checked one by one.
                beside = projected and path != "work.boards"
                bare = marked or self.must_be_bare(row, beside=beside, links=links) or (
                    copied_beside and not names_any(row, links)
                )
                if bare and has_text(row, strict=marked and projected):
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
        pack = Pack(where, part, types, gates)
        pack.check_projects()
        pack.check_cards()
        pack.check_approvals()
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
