#!/usr/bin/env python3
"""Read a public pack back: a replaced row has an id, a status, a version, links and no text (#4720).

`crates/store/src/public_replaced.txt` names the tables, the statuses that mean replaced and the
fields that stay; the exporter reads the same file. A step and a section follow the row they belong
to. The page of a document that only replaced artefacts use says that it was replaced and refers to
the current version, and no list repeats its old title.

  check-public-replaced.py --pack DIR        # docs/design/data, with docs/design/docs beside it
  check-public-replaced.py --base-url URL    # the served files, without credentials

It prints kinds and the number of rows, never a text.

Exit: 0 every file follows the rule, 1 a finding, 2 the list or the arguments cannot be read.
"""

from __future__ import annotations

import html
import re
import sys
from collections import Counter
from pathlib import Path
from typing import Any

sys.dont_write_bytecode = True  # a check leaves nothing in the work tree
sys.path.insert(0, str(Path(__file__).resolve().parent))
import public_pack  # noqa: E402
import public_replaced  # noqa: E402
from public_pack import rows  # noqa: E402

SECTIONS = ("architecture", "artefacts", "config", "msp", "ops", "register")
EMPTY: tuple[Any, ...] = (None, "", [], {})
UUID = r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}"
#: The text of the page of a replaced version, as crates/pack/src/outputs.rs writes it.
PAGE = re.compile(
    rf"{public_replaced.TITLE} This version was replaced, so its text is not shown\. "
    r"(?:Open the current version ?\."
    rf"|The current version is architecture artefact {UUID} ?\."
    r"|There is no current version\.)"
)
#: The copies of a title in an incident: the link, the copies, the table.
INCIDENT = (
    ("runbook_procedure_id", ("runbook_key", "runbook_title"), "procedure"),
    ("postmortem_asset_id", ("postmortem_title",), "governed_asset"),
)


def check(
    tables: list[public_replaced.Table], sections: public_pack.Sections, found: Counter[str]
) -> str:
    replaced = public_replaced.replaced_ids(tables, sections)
    for table in tables:
        for row in rows(sections[table.section], table.rows):
            if str(row.get("id")) not in replaced[table.name]:
                continue
            if any(row[field] not in EMPTY for field in set(row) - table.keep):
                found[f"text on a replaced {table.name}"] += 1
            if not (table.status or table.parent) and row.get("replaced") is not True:
                found["a document of a replaced version that is not marked"] += 1
    for row in rows(sections["ops"], "incidents"):
        for link, copies, table in INCIDENT:
            if row.get(link) in replaced[table] and any(row.get(field) for field in copies):
                found[f"an incident with the title of a replaced {table}"] += 1
    listed = [
        *rows(sections["register"], "unassigned"),
        *(doc for row in rows(sections["register"], "projects") for doc in rows(row, "documents")),
    ]
    for row in listed:
        if row.get("id") in replaced["document"] and row.get("title") != public_replaced.TITLE:
            found["the title of a replaced version in the register"] += 1
    return ", ".join(f"{name} {len(ids)}" for name, ids in replaced.items())


def check_pages(source: public_pack.Source, tables: list[public_replaced.Table]) -> bool:
    """The pages of the replaced versions, and their titles in the index of the pages."""
    found: Counter[str] = Counter()
    documents: set[str] = set()
    try:
        names = ("architecture", "artefacts", "config", "msp")
        sections = {name: source.content(f"{name}.json") for name in names}
        documents = public_replaced.replaced_ids(tables, sections)["document"]
        for row in rows(source.content("outputs.js", "docs"), "outputs"):
            if row.get("id") in documents and (
                row.get("title") != public_replaced.TITLE or row.get("attachments")
            ):
                found["the title or a file of a replaced version in the index"] += 1
    except (*public_pack.UNREADABLE, AttributeError, TypeError) as error:
        found[f"the index of the pages cannot be read ({type(error).__name__})"] += 1
    for document in sorted(documents):
        if not re.fullmatch(UUID, document):
            found["a document without an id"] += 1
            continue
        try:
            page = source.text(f"output-{document}.html", "docs")
        except public_pack.UNREADABLE:
            found["the page of a replaced version cannot be read"] += 1
            continue
        if not is_short(page):
            found["a page with text of a replaced version"] += 1
    if found:
        kinds = "; ".join(f"{kind} x{number}" for kind, number in sorted(found.items()))
        print(f"FAIL the pages: {kinds}")
        return False
    print(f"ok   the pages: {len(documents)} of a replaced version")
    return True


def is_short(page: str) -> bool:
    """Whether a page has the line about the current version and nothing else."""
    title = re.search(r"<title>(.*?)</title>", page, re.S)
    body = re.search(r'<main class="doc-body">(.*)</main>', page, re.S)
    if not title or not body:
        return False
    text = re.sub(r'<dl class="output-provenance".*?</dl>', " ", body[1], flags=re.S)
    text = re.sub(r'<p class="output-feedback">.*?</p>', " ", text, flags=re.S)
    text = " ".join(html.unescape(re.sub(r"<[^<>]*>", " ", text)).split())
    return title[1].startswith(f"{public_replaced.TITLE} ·") and bool(PAGE.fullmatch(text))


def main() -> int:
    args = public_pack.parser(__doc__).parse_args()
    try:
        tables = public_replaced.read_tables(public_replaced.LIST.read_text(encoding="utf-8"))
    except (KeyError, OSError, ValueError) as error:
        print(f"public-replaced: the list cannot be read: {error}", file=sys.stderr)
        return 2
    source = public_pack.Source(args.pack, args.base_url)
    code = public_pack.report(
        source, SECTIONS, lambda sections, found: check(tables, sections, found)
    )
    return 0 if check_pages(source, tables) and not code else 1


if __name__ == "__main__":
    sys.exit(main())
