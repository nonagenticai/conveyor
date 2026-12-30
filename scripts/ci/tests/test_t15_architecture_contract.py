#!/usr/bin/env python3
"""T15 WP0 (#4080): a source-text guard over the design's "Scope baseline as built" section.

It proves no scenario; t15-wp0.1 is crates/actions/tests/tool_scope_baseline.rs.

The section names what was built as typed tokens (`table:`, `column:`, `action:`, `test:`) and what
was not as `absent:`. Each token is resolved against the migrations, the action registry source and
the Rust tests, so a dropped column, a renamed action, an ignored test or a deviation that has since
been built all fail here. The same check runs over broken inputs first: a check that cannot refuse
proves nothing.
"""

from __future__ import annotations

import importlib.util
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DESIGN = ROOT / "docs/plans/inception/T15/02-architecture-design.md"
SECTION = "## Scope baseline as built"
TOKEN = re.compile(r"`(table|column|action|test|absent):([^`]+)`")
#: The inception design's own rows (tables, columns and actions T15 was contracted for).
CONTRACTED = (
    "`tool`", "`toolkit`", "`toolkit.kind`", "`toolkit.source_hash`", "`tool_binding`",
    "`tool_binding.scope`", "`tool_call`", "`approval_policy`", "`toolkits.import_openapi`",
    "`toolkits.import_mcp`", "`tools.publish\\|retire`", "`toolkits.promote`",
    "`tool_authoring.draft\\|validate\\|test\\|review`",
    "`tool_bindings.create\\|update\\|retire`", "Events",
)  # fmt: skip

sys.dont_write_bytecode = True
_spec = importlib.util.spec_from_file_location(
    "gate_evidence", ROOT / "scripts/ci/gate_evidence.py"
)
assert _spec and _spec.loader
gate_evidence = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(gate_evidence)


def schema(migrations: list[str]) -> dict[str, set[str]]:
    """Table → columns after every migration, in order."""
    tables: dict[str, set[str]] = {}
    for sql in migrations:
        sql = re.sub(r"--[^\n]*", "", sql)
        for statement in sql.split(";"):
            created = re.search(r"CREATE TABLE (?:IF NOT EXISTS )?(\w+)\s*\((.*)", statement, re.S)
            if created:
                tables[created[1]] = set(re.findall(r"^\s{4}([a-z_]+)\s+\S", created[2], re.M))
            altered = re.search(r"ALTER TABLE (?:IF EXISTS )?(?:ONLY )?(\w+)", statement)
            if altered and altered[1] in tables:
                columns = tables[altered[1]]
                columns |= set(re.findall(r"ADD COLUMN (?:IF NOT EXISTS )?(\w+)", statement))
                columns -= set(re.findall(r"DROP COLUMN (?:IF EXISTS )?(\w+)", statement))
            for dropped in re.findall(r"DROP TABLE (?:IF EXISTS )?(\w+)", statement):
                tables.pop(dropped, None)
    return tables


def problems(design: str, tables: dict[str, set[str]], actions: set[str], root: Path) -> list[str]:
    if SECTION not in design:
        return [f"the design has no {SECTION!r} section"]
    section = design.split(SECTION, 1)[1].split("\n## ", 1)[0]
    found = [
        f"no row for the contracted {row}" for row in CONTRACTED if f"\n{row} | " not in section
    ]
    for number in range(1, 9):
        if not re.search(rf"^{number} \| `test:", section, re.M):
            found.append(f"acceptance {number} names no test")
    for kind, name in TOKEN.findall(section):
        if kind == "table":
            built = name in tables
        elif kind in ("column", "absent"):
            table, _, column = name.partition(".")
            if table not in tables:
                found.append(f"{kind}:{name}: no such table")
                continue
            built = column in tables[table]
        elif kind == "action":
            built = name in actions
        else:
            path, _, test = name.partition("::")
            source = (root / path).read_text(encoding="utf-8") if (root / path).is_file() else ""
            built = bool(re.search(rf"\bfn {re.escape(test)}\(", source))
            built = built and not gate_evidence.rust_test_ignored(source, test)
        if built == (kind == "absent"):
            found.append(f"{kind}:{name}: the tree says otherwise")
    return found


def main() -> int:
    design = DESIGN.read_text(encoding="utf-8")
    tables = schema(
        [p.read_text(encoding="utf-8") for p in sorted((ROOT / "migrations").glob("*.sql"))]
    )
    actions: set[str] = set()
    for path in (ROOT / "crates/actions/src").rglob("*.rs"):
        actions |= set(
            re.findall(r'^\s*name = "([a-z_]+\.[a-z_.]+)"', path.read_text(encoding="utf-8"), re.M)
        )

    fewer = {**tables, "tool_binding": tables["tool_binding"] - {"credential_alias"}}
    more = {**tables, "tool_binding": tables["tool_binding"] | {"scope"}}
    controls = {
        "a dropped column": problems(design, fewer, actions, ROOT),
        "a deviation since built": problems(design, more, actions, ROOT),
        "a renamed action": problems(design, tables, actions - {"toolkits.discover_mcp"}, ROOT),
        "a removed test": problems(
            design.replace("::promotion_is_not", "::gone"), tables, actions, ROOT
        ),
        "a missing contracted row": problems(
            design.replace("\nEvents | ", "\n"), tables, actions, ROOT
        ),
        "a missing section": problems(design.replace(SECTION, ""), tables, actions, ROOT),
    }
    vacuous = [name for name, found in controls.items() if not found]
    found = problems(design, tables, actions, ROOT)
    for line in [f"control accepted {name}" for name in vacuous] + found:
        print(f"FAIL: T15 baseline text guard — {line}")
    if vacuous or found:
        return 1
    count = len(TOKEN.findall(design))
    print(f"ok: T15 baseline text guard ({count} tokens, {len(controls)} controls)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
