#!/usr/bin/env python3
"""Refuse a stored design pack that carries text the public projection withholds (#4599).

The projection filters rows when a pack is generated. A pack is then stored: in a bundle ref, in
the live ref, on the site. This check reads the stored files themselves, so a pack written before
the rule, or edited after it, is refused before it is published again.

  check-public-pack.py --data docs/design/data

It uses the projection's own lists, `crates/store/src/public_card_types.txt` and
`public_approval_gates.txt`. A pack passes when:
  - every row file exists, parses and carries the rule's stamp;
  - every other `.json` and `.js` data file parses;
  - in `work.json` and in the `work` section of `snapshot.js`, a card has text only when its type
    is listed, its board belongs to a programme project and its parent is not withheld, and a
    withheld row carries structure only;
  - an approval or lesson that names a withheld card, and an approval at an unlisted gate,
    carries no text.

Findings name a file, a row id and a rule, never the text. A coach card repeats the title of a card
the stored row no longer names, so that rule is proven by the stamp, not by the rows.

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
STRUCTURE = {
    "id", "board_id", "list_id", "card_type_id", "parent_card_id", "archived_at", "name",
    "task_lists", "withheld",
}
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


def names_any(value, ids: set[str]) -> bool:
    if isinstance(value, str):
        return any(one in value for one in ids)
    if isinstance(value, dict):
        return any(names_any(item, ids) for item in value.values())
    if isinstance(value, list):
        return any(names_any(item, ids) for item in value)
    return False


def check_rows(where: str, work, programme, msp, types: set[str], gates: set[str]) -> list[str]:
    found: list[str] = []
    type_code = {row.get("id"): row.get("code") for row in rows(work, "card_types", where)}
    programme_projects = {
        row.get("id") for row in rows(programme, "projects", where) if row.get("programme_id")
    }
    boards = {
        row.get("id")
        for row in rows(work, "boards", where)
        if row.get("project_id") in programme_projects
    }
    cards = rows(work, "cards", where)
    withheld = {str(row.get("id")) for row in cards if row.get("withheld") is True}
    for row in cards:
        at = f"{where}: card {row.get('id')}"
        if row.get("withheld") is True:
            if set(row) - STRUCTURE or row.get("name") is not None or row.get("task_lists"):
                found.append(f"{at}: a withheld row carries more than structure")
            code = type_code.get(row.get("card_type_id"))
            if row.get("card_type_id") is not None and code not in types:
                found.append(f"{at}: a withheld row names its unlisted type")
            continue
        if type_code.get(row.get("card_type_id")) not in types:
            found.append(f"{at}: its type is not on the allow-list")
        elif row.get("board_id") not in boards:
            found.append(f"{at}: its board is outside the programme")
        elif str(row.get("parent_card_id")) in withheld:
            found.append(f"{at}: its parent is withheld")
        if row.get("assignee_name"):
            found.append(f"{at}: carries an assignee name")
    runs = {str(r.get("id")) for r in rows(work, "runs", where) if r.get("card_id") in withheld}
    private = withheld | runs
    for row in rows(work, "approvals", where):
        if row.get("meta") and (row.get("gate") not in gates or names_any(row, private)):
            found.append(f"{where}: approval {row.get('id')}: carries text it must withhold")
    for row in rows(msp, "lessons", where):
        if (row.get("statement") or row.get("meta")) and names_any(row, private):
            found.append(f"{where}: lesson {row.get('id')}: carries text about a withheld card")
    return found


def check(data: Path) -> tuple[list[str], int]:
    types = allow_list("public_card_types.txt")
    gates = allow_list("public_approval_gates.txt")
    if not data.is_dir():
        raise Unreadable(f"{data}: is not a directory")
    needed = {f"{section}.json" for section in SECTIONS} | {"snapshot.js"}
    files = {path.name: path for path in sorted(data.iterdir()) if path.suffix in {".json", ".js"}}
    missing = sorted(needed - set(files))
    if missing:
        raise Unreadable(f"absent from the pack: {', '.join(missing)}")
    found: list[str] = []
    kept: dict[str, object] = {}
    for name, path in files.items():
        value = load(path)
        if name in needed:
            if not isinstance(value, dict) or value.get("public_projection") != STAMP:
                found.append(f"{name}: has no `{STAMP}` stamp; regenerate the pack")
            kept[name] = value
    found += check_rows(
        "work.json", kept["work.json"], kept["programme.json"], kept["msp.json"], types, gates
    )
    wrapper = kept["snapshot.js"]
    if not isinstance(wrapper, dict):
        raise Unreadable("snapshot.js: is not an object")
    sections = (wrapper.get("work"), wrapper.get("programme"), wrapper.get("msp"))
    found += check_rows("snapshot.js", *sections, types, gates)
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
