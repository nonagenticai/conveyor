"""Which rows of a public pack were replaced, and what may stay of them (#4720).

The tables, the statuses and the fields are in `crates/store/src/public_replaced.txt`, which the
exporter reads too. Used by check-public-replaced.py, check-pack-publication.py and
docs/design/scripts/publish-standards.sh.
"""

from __future__ import annotations

import dataclasses
from pathlib import Path
from typing import Any

from public_pack import rows

LIST = Path(__file__).resolve().parents[2] / "crates/store/src/public_replaced.txt"
TITLE = "Replaced version"
Ids = dict[str, set[str]]


@dataclasses.dataclass
class Table:
    """One list of rows in the public data."""

    name: str
    section: str
    rows: str
    status: str | None = None  # a row with this status was replaced
    field: str | None = None  # the field that names the row it goes with
    parent: str | None = None  # the table of that row
    keep: frozenset[str] = frozenset()
    text: frozenset[str] = frozenset()


def read_tables(text: str) -> list[Table]:
    tables: dict[str, Table] = {}
    for line in text.splitlines():
        match line.split():
            case ["replaced", name, section, listed, status]:
                tables[name] = Table(name, section, listed, status=status)
            case ["follows", name, section, listed, field, parent]:
                tables[name] = Table(name, section, listed, field=field, parent=parent)
            case ["page", name, section, listed]:
                tables[name] = Table(name, section, listed)
            case ["keep", name, *fields]:
                tables[name].keep = frozenset(fields)
            case ["text", name, *fields]:
                tables[name].text = frozenset(fields)
            case [] | ["current" | "complete", *_]:
                pass
            case [word, *_] if not word.startswith("#"):
                raise ValueError("a line of the list of replaced rows has another form")
    if not tables or not all(table.keep and table.text for table in tables.values()):
        raise ValueError("the list of replaced rows is not complete")
    return list(tables.values())


def replaced_ids(tables: list[Table], sections: dict[str, Any]) -> Ids:
    """The ids of the replaced rows of every table. A section that is absent has no rows."""
    found: Ids = {}
    for table in tables:
        section = sections.get(table.section) or {}
        listed = rows(section, table.rows) if table.rows in section else []
        if table.status:
            found[table.name] = {
                str(r.get("id")) for r in listed if r.get("status") == table.status
            }
        elif table.parent:
            parents = found[table.parent]
            found[table.name] = {
                str(r.get("id")) for r in listed if str(r.get(table.field)) in parents
            }
        else:
            found[table.name] = {str(r.get("id")) for r in listed} & replaced_documents(
                sections, found["architecture_artifact"]
            )
    return found


def replaced_documents(sections: dict[str, Any], artefacts: set[str]) -> set[str]:
    """The documents that only replaced artefacts use, and no tranche review."""
    only, used = set(), set()
    architecture, msp = sections.get("architecture") or {}, sections.get("msp") or {}
    for row in architecture.get("artifacts") or []:
        (only if str(row.get("id")) in artefacts else used).add(row.get("document_id"))
    used |= {row.get("document_id") for row in msp.get("tranche_reviews") or []}
    return {str(document) for document in only - used if document}


def strip(table: Table, row: dict[str, Any]) -> dict[str, Any]:
    """What stays of a replaced row."""
    return {field: value for field, value in row.items() if field in table.keep}
