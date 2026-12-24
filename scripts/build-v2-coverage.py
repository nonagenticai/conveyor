#!/usr/bin/env python3
"""V1 → SPEC_V2 coverage: what exists, what must be extended, what is new.

Reads the authoritative spec tables and the code, and writes:

  * `docs/evidence/v2-coverage.json` — one row per §10.3 table, §10.4 action family and
    §10.5 destination, with the verdict and the evidence the verdict rests on.
  * `docs/evidence/v2-coverage.md` — the same record as a rendered document (the design
    site's Documents destination picks it up through `build-docs.py`).

Verdicts are mechanical where a mechanical answer is honest (a table exists or it does not)
and curated where it is not (a table exists but the concept is only an extension). The
destinations are measured against the **real app**: `apps/web/src/app.rs` and the Playwright
specs in `apps/web/e2e/`, never the design pack's page registry. A mock page is cited as
design reference only (SPEC_V2 D65). The curated answers live in
`scripts/v2-coverage-overrides.json` and are always shown with their note.

An action family is measured by the actions its §10.4 cell names, never by any action that
happens to share its prefix: `actions:production` is not `exists` on `produce.script` alone
when the cell names nine `produce.*` actions (#1416).

    python3 scripts/build-v2-coverage.py            # write both files
    python3 scripts/build-v2-coverage.py --check    # fail if either is stale
    python3 scripts/build-v2-coverage.py --self-test  # the parser/verdict fixtures
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SPEC = ROOT / "docs/SPEC_V2.md"
MIGRATIONS = ROOT / "migrations"
ACTIONS = ROOT / "crates/actions/src"
APP = ROOT / "apps/web/src/app.rs"
E2E = ROOT / "apps/web/e2e"
OVERRIDES = ROOT / "scripts/v2-coverage-overrides.json"
OUT_JSON = ROOT / "docs/evidence/v2-coverage.json"
OUT_MD = ROOT / "docs/evidence/v2-coverage.md"

BACKTICK = re.compile(r"`([^`]+)`")
ROUTE = re.compile(r'path!\(\s*"([^"]+)"\s*\)')
ROUTE_VIEW = re.compile(
    r'<Route\s+path=path!\(\s*"([^"]+)"\s*\)\s+view=([A-Za-z_][A-Za-z0-9_]*)\s*/>'
)

# The record's contract: what each verdict means for each of the three row kinds (#1416).
VERDICT_DEFINITIONS = {
    "exists": (
        "tables: the migration CREATE TABLE (and any V2 ALTER) is present; "
        "actions: every action the spec names exists; "
        "destinations: the real route and its Playwright spec exist"
    ),
    "extend": (
        "tables: only an ALTER is present, so the V2 columns are missing; "
        "actions: some of the actions the spec names exist; "
        "destinations: a V1 ancestor exists, the V2 route has no spec, or the route renders a gate naming its owner"
    ),
    "new": (
        "tables: no migration creates or alters the table; "
        "actions: none of the actions the spec names exists; "
        "destinations: neither the route nor an ancestor exists"
    ),
}


def section(text: str, start: str, end: str) -> str:
    body = text.split(start, 1)
    if len(body) != 2:
        sys.exit(f"build-v2-coverage: section {start!r} not found")
    return body[1].split(end, 1)[0]


def table_rows(body: str) -> list[list[str]]:
    rows = []
    for line in body.splitlines():
        if not line.lstrip().startswith("|"):
            continue
        cells = [cell.strip().replace("\\|", "|") for cell in re.split(r"(?<!\\)\|", line.strip().strip("|"))]
        if len(cells) < 2 or set(cells[0]) <= set("-: "):
            continue
        if cells[0].lower() in ("table", "family", "destination", "#", "seam"):
            continue
        rows.append(cells)
    return rows


def migration_text() -> str:
    return "\n".join(path.read_text() for path in sorted(MIGRATIONS.glob("*.sql")))


# A served action is declared in four shapes in crates/actions: the `#[crate::action(name = "…")]`
# attribute, a manual `ActionSpec` with `name: Cow::Borrowed("…")`, a manual spec whose name is a
# module constant (`name: Cow::Borrowed(TOOLS_CALL)`), or an external `Target { name: "…", … }`
# struct literal that the helper turns into an ActionSpec. All four are read; a local variable
# (`Cow::Borrowed(name)`) is resolved by its call sites, not by guessing the parameter.
ACTION_ATTRIBUTE = re.compile(r'\bname\s*=\s*"([a-z][\w]*\.[\w*.]+)"')
ACTION_COW_LITERAL = re.compile(r'\bname:\s*Cow::Borrowed\("([a-z][\w]*\.[\w*.]+)"\)')
ACTION_COW_CONST = re.compile(r'\bname:\s*Cow::Borrowed\(([A-Z][A-Z0-9_]*)\)')
ACTION_TARGET_LITERAL = re.compile(
    r'\bTarget\s*\{[^{}]*?\bname:\s*"([a-z][\w]*\.[\w*.]+)"', re.S
)
# Builder helpers pass the action name as the first argument: `spec("lean4.check", …)`,
# `action("github.issues_list", …)` and `chat_spec("inference.chat", …)`.
ACTION_HELPER_CALL = re.compile(
    r'\b(?:action|spec|chat_spec)\s*\(\s*"([a-z][\w]*\.[\w*.]+)"'
)
STR_CONST = re.compile(
    r'(?:pub\s+)?const\s+([A-Z][A-Z0-9_]*)\s*:\s*&\s*(?:\'static\s+)?str\s*=\s*"([^"]+)"'
)


def action_names_in_text(text: str) -> set[str]:
    """Every served action name a Rust source file declares, in the four declaration shapes."""
    names = set(ACTION_ATTRIBUTE.findall(text))
    names.update(ACTION_COW_LITERAL.findall(text))
    names.update(ACTION_TARGET_LITERAL.findall(text))
    names.update(ACTION_HELPER_CALL.findall(text))
    constants: dict[str, set[str]] = {}
    for identifier, value in STR_CONST.findall(text):
        constants.setdefault(identifier, set()).add(value)
    for identifier in ACTION_COW_CONST.findall(text):
        names.update(constants.get(identifier, set()))
    return names


def action_names() -> list[str]:
    names: set[str] = set()
    for path in sorted(ACTIONS.rglob("*.rs")):
        names.update(action_names_in_text(path.read_text()))
    return sorted(names)


# The V2 spine every table in SPEC_V2 §10.3 carries is a primary key, tenant scoping and at
# least one domain column. A bare `CREATE TABLE` stub has none of the last two; the RLS
# `ALTER TABLE … ENABLE ROW LEVEL SECURITY` every migration carries is not the V2 shape.
TABLE_SPINE = {"id", "tenant_id", "meta", "version", "created_at", "updated_at", "updated_by"}
CREATE_TABLE_DEF = re.compile(
    r'CREATE\s+TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?(?:"?[a-z_][\w]*"?\.)?'
    r'("?)([a-z_][\w]*)\1\s*\(',
    re.I,
)
ALTER_TABLE_DEF = re.compile(
    r'ALTER\s+TABLE\s+(?:IF\s+EXISTS\s+)?(?:ONLY\s+)?(?:"?[a-z_][\w]*"?\.)?'
    r'("?)([a-z_][\w]*)\1\s+([^;]*);',
    re.I | re.S,
)
DROP_TABLE_DEF = re.compile(
    r'DROP\s+TABLE\s+(?:IF\s+EXISTS\s+)?(?:"?[a-z_][\w]*"?\.)?'
    r'("?)([a-z_][\w]*)\1',
    re.I,
)
RENAME_TO_DEF = re.compile(r'\bRENAME\s+TO\s+("?)([a-z_][\w]*)\1', re.I)
ADD_COLUMN_DEF = re.compile(
    r'\bADD\s+COLUMN\s+(?:IF\s+NOT\s+EXISTS\s+)?("?)([a-z_][\w]*)\1\s+', re.I
)
RENAME_COLUMN_DEF = re.compile(
    r'\bRENAME\s+COLUMN\s+("?)([a-z_][\w]*)\1\s+TO\s+("?)([a-z_][\w]*)\3', re.I
)
DROP_COLUMN_DEF = re.compile(
    r'\bDROP\s+COLUMN\s+(?:IF\s+EXISTS\s+)?("?)([a-z_][\w]*)\1', re.I
)
CONSTRAINT_DEF = re.compile(r'\bADD\s+CONSTRAINT\b[^;]*(PRIMARY\s+KEY|UNIQUE)', re.I)


def _split_top_level(body: str) -> list[str]:
    parts: list[str] = []
    depth = 0
    quote = ""
    start = 0
    index = 0
    while index < len(body):
        char = body[index]
        if quote:
            if char == quote:
                if index + 1 < len(body) and body[index + 1] == quote:
                    index += 2
                    continue
                quote = ""
        elif char in ("'", '"'):
            quote = char
        elif char == "(":
            depth += 1
        elif char == ")":
            depth = max(0, depth - 1)
        elif char == "," and depth == 0:
            parts.append(body[start:index])
            start = index + 1
        index += 1
    parts.append(body[start:])
    return parts


def _create_body(sql: str, start: int) -> tuple[str, int]:
    """The parenthesised body after a CREATE TABLE match and the index after its close paren."""
    open_at = sql.index("(", start)
    depth = 0
    quote = ""
    index = open_at
    while index < len(sql):
        char = sql[index]
        if quote:
            if char == quote:
                if index + 1 < len(sql) and sql[index + 1] == quote:
                    index += 2
                    continue
                quote = ""
        elif char in ("'", '"'):
            quote = char
        elif char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if depth == 0:
                return sql[open_at + 1:index], index + 1
        index += 1
    return sql[open_at + 1:], len(sql)


def _parse_columns(body: str) -> tuple[set[str], bool]:
    columns: set[str] = set()
    has_key = bool(re.search(r"\bPRIMARY\s+KEY\b|\bUNIQUE\b", body, re.I))
    for part in _split_top_level(body):
        stripped = part.strip()
        if not stripped or stripped.startswith("--"):
            continue
        head = stripped.split(None, 1)[0].upper()
        if head in {"CONSTRAINT", "PRIMARY", "UNIQUE", "CHECK", "FOREIGN", "EXCLUDE"}:
            continue
        match = re.match(r'^("?)([a-z_][\w]*)\1\s+', stripped, re.I)
        if match:
            columns.add(match.group(2).lower())
    return columns, has_key


def table_shape(name: str, migrations: str) -> dict:
    """The table's effective shape after its migrations: columns, key, drift and addition log."""
    created = False
    columns: set[str] = set()
    has_key = False
    dropped = False
    renamed_away = False
    added_columns: list[str] = []
    drift: list[str] = []
    events: list[tuple[int, str, object]] = []

    for match in CREATE_TABLE_DEF.finditer(migrations):
        if match.group(2).lower() != name:
            continue
        body, _ = _create_body(migrations, match.start())
        cols, key = _parse_columns(body)
        events.append((match.start(), "create", (cols, key)))
    for match in ALTER_TABLE_DEF.finditer(migrations):
        if match.group(2).lower() == name:
            events.append((match.start(), "alter", match.group(3)))
    for match in DROP_TABLE_DEF.finditer(migrations):
        if match.group(2).lower() == name:
            events.append((match.start(), "drop", None))
    events.sort(key=lambda item: item[0])

    for _, kind, payload in events:
        if kind == "create":
            created = True
            dropped = False
            renamed_away = False
            cols, key = payload  # type: ignore[misc]
            columns = set(cols)
            has_key = bool(key)
        elif kind == "drop":
            if created:
                dropped = True
                columns = set()
        elif kind == "alter":
            clause = str(payload)
            rename_table = RENAME_TO_DEF.search(clause)
            if rename_table:
                new_name = rename_table.group(2).lower()
                if new_name != name:
                    renamed_away = True
                    columns = set()
                continue
            if constraint := CONSTRAINT_DEF.search(clause):
                has_key = True
            for m in RENAME_COLUMN_DEF.finditer(clause):
                old = m.group(2).lower()
                new = m.group(4).lower()
                if old in columns:
                    columns.discard(old)
                    columns.add(new)
                else:
                    drift.append(f"RENAME COLUMN {old} on a missing column")
            for m in DROP_COLUMN_DEF.finditer(clause):
                column = m.group(2).lower()
                if column in columns:
                    columns.discard(column)
                elif not re.search(r"DROP\s+COLUMN\s+IF\s+EXISTS", m.group(0), re.I):
                    drift.append(f"DROP COLUMN {column} on a missing column")
            for m in ADD_COLUMN_DEF.finditer(clause):
                column = m.group(2).lower()
                if column in columns:
                    if not re.search(r"ADD\s+COLUMN\s+IF\s+NOT\s+EXISTS", m.group(0), re.I):
                        drift.append(f"ADD COLUMN {column} twice")
                else:
                    columns.add(column)
                    added_columns.append(column)
            if re.search(r"\bADD\s+(?:CONSTRAINT\b|PRIMARY\s+KEY|UNIQUE\b)", clause, re.I):
                if "PRIMARY KEY" in clause.upper() or "UNIQUE" in clause.upper():
                    has_key = True

    return {
        "created": created,
        "dropped": dropped,
        "renamed_away": renamed_away,
        "columns": columns,
        "has_key": has_key,
        "added_columns": added_columns,
        "drift": drift,
    }


def table_verdict(name: str, migrations: str) -> tuple[str, list[str]]:
    shape = table_shape(name, migrations)
    if not shape["created"] or shape["dropped"] or shape["renamed_away"]:
        altered = re.search(
            rf"ALTER\s+TABLE\s+(?:IF\s+EXISTS\s+)?(?:ONLY\s+)?(?:\"?[a-z_][\w]*\"?\.)?\"?{re.escape(name)}\"?\b",
            migrations,
            re.I,
        )
        if altered:
            return (
                "extend",
                [f"migrations: ALTER TABLE {name} only (no V2 table shape is present)"],
            )
        return "new", [f"migrations: no CREATE/ALTER TABLE {name}"]
    columns = shape["columns"]
    problems: list[str] = []
    if not shape["has_key"]:
        problems.append("no primary key or unique constraint")
    if "tenant_id" not in columns:
        problems.append("no tenant_id column")
    domain = sorted(columns - TABLE_SPINE)
    if not domain:
        problems.append("no domain columns beyond the spine")
    if shape["drift"]:
        problems.append("column drift: " + ", ".join(shape["drift"]))
    evidence = [f"migrations: CREATE TABLE {name}"]
    if problems:
        evidence.append(
            f"migrations: CREATE TABLE {name} is a bare stub or drifted — " + "; ".join(problems)
        )
        return "extend", evidence
    evidence.append(
        f"migrations: V2 shape present ({len(columns)} columns, primary key, tenant_id)"
    )
    if shape["added_columns"]:
        evidence.append(
            "migrations: ALTER TABLE "
            + name
            + " ADD COLUMN "
            + ", ".join(shape["added_columns"])
        )
    return "exists", evidence


def action_requirements(cell: str, names: set[str]) -> list[tuple[str, str]]:
    """The requirements a §10.4 cell names, as `(kind, value)` pairs (#1416).

    A backticked token is a family wildcard (`programmes.*`), a prefix wildcard
    (`ops.k8s_*`), or an action (`jobs.create`). `jobs.create\\|update\\|retire` names three
    actions: a bare variant is `family.<variant>` when that action exists, else the first
    verb's noun is carried when that spelling exists (`architecture.board_open\\|get` →
    `architecture.board_get`), else it is reported in the family's direct form. A wildcard
    demands one action of its family/prefix; an action demands itself.
    """
    requirements: list[tuple[str, str]] = []
    for token in BACKTICK.findall(cell):
        token = token.strip()
        if token.endswith(".*"):
            family = token[:-2]
            if re.fullmatch(r"[a-z][\w]*", family):
                requirements.append(("family", family))
            continue
        if token.endswith("*"):
            prefix = token[:-1]
            if re.fullmatch(r"[a-z][\w.]*", prefix):
                requirements.append(("prefix", prefix))
            continue
        parts = [part.strip() for part in re.split(r"\\?\|", token)]
        first = parts[0]
        if "." not in first:
            continue
        family, _, verb = first.partition(".")
        if not re.fullmatch(r"[a-z][\w]*", family) or not re.fullmatch(r"[a-z][\w]*", verb):
            continue
        requirements.append(("action", first))
        noun = verb[: verb.rfind("_") + 1] if "_" in verb else ""
        bare_direct: list[str] = []
        bare_compound: list[str] = []
        pending: list[tuple[str, str | None]] = []
        for bare in parts[1:]:
            if not re.fullmatch(r"[a-z][\w]*", bare):
                continue
            direct = f"{family}.{bare}"
            compound = f"{family}.{noun}{bare}" if noun else None
            if direct in names:
                bare_direct.append(direct)
                requirements.append(("action", direct))
            elif compound and compound in names:
                bare_compound.append(compound)
                requirements.append(("action", compound))
            else:
                pending.append((direct, compound))
        for direct, compound in pending:
            if compound and bare_compound and not bare_direct:
                requirements.append(("action", compound))
            else:
                requirements.append(("action", direct))
    seen: set[tuple[str, str]] = set()
    unique: list[tuple[str, str]] = []
    for requirement in requirements:
        if requirement not in seen:
            seen.add(requirement)
            unique.append(requirement)
    return unique


def action_verdict(cell: str, names: list[str]) -> tuple[str, list[str]]:
    """`exists` needs every action the cell names, `extend` some, `new` none (#1416)."""
    registry = set(names)
    requirements = action_requirements(cell, registry)
    if not requirements:
        return "new", ["actions: the cell names no action"]

    def satisfied(kind: str, value: str) -> bool:
        if kind == "action":
            return value in registry
        if kind == "family":
            return any(name.startswith(value + ".") for name in registry)
        return any(name.startswith(value) for name in registry)

    met = [requirement for requirement in requirements if satisfied(*requirement)]
    evidence: list[str] = []
    for kind, value in requirements:
        if kind == "family":
            found = [name for name in names if name.startswith(value + ".")]
            evidence.append(
                f"actions: {value}.* {'found' if found else 'absent'}"
                + (f" ({', '.join(found[:3])}{'…' if len(found) > 3 else ''})" if found else "")
            )
        elif kind == "prefix":
            found = [name for name in names if name.startswith(value)]
            evidence.append(
                f"actions: {value}* {'found' if found else 'absent'}"
                + (f" ({', '.join(found[:3])}{'…' if len(found) > 3 else ''})" if found else "")
            )
    by_family: dict[str, list[str]] = {}
    for kind, value in requirements:
        if kind == "action":
            by_family.setdefault(value.split(".", 1)[0], []).append(value)
    for family, required in sorted(by_family.items()):
        present = [name for name in required if name in registry]
        missing = [name for name in required if name not in registry]
        if present:
            evidence.append(
                f"actions: {family}.* found "
                f"({', '.join(present[:3])}{'…' if len(present) > 3 else ''})"
            )
        if missing:
            evidence.append(f"actions: {family}.* missing ({', '.join(sorted(missing))})")
    if len(met) == len(requirements):
        return "exists", evidence
    if met:
        return "extend", evidence
    return "new", evidence


# The design pack's page id per destination, cited as a design reference only. It never
# decides a verdict (SPEC_V2 D65).
DESTINATION_PAGES = {
    "Organisation": "organisation",
    "Procedures": "procedures",
    "Authoring": "authoring",
    "Portfolio": "portfolio",
    "Programme": "programme",
    "Architecture": "adm",
    "Plan": "plan",
    "Improve": "improve",
    "Operations": "operations",
    "Tools": "toolkits",
}


def app_route_paths(text: str) -> set[str]:
    """The route patterns declared in `apps/web/src/app.rs`."""
    return set(ROUTE.findall(text))


def app_route_rows(text: str) -> list[tuple[str, str]]:
    """The `<Route path=path!(…) view=…/>` rows in declaration order."""
    return ROUTE_VIEW.findall(text)


def assert_unique_route_rows(rows: list[tuple[str, str]]) -> None:
    """Refuse a path declared more than once, naming the path and both views."""
    seen: dict[str, str] = {}
    for path, view in rows:
        if path in seen:
            raise ValueError(
                f"apps/web/src/app.rs: route {path!r} is declared twice "
                f"(views {seen[path]!r} and {view!r})"
            )
        seen[path] = view


def app_route_views(text: str) -> dict[str, str]:
    """The component each `<Route … view=…/>` renders, by route pattern.

    A route whose view ends in `Gate` is the honest "not yet live" page for a destination whose
    owning slice is absent; it keeps the route honest but it is not the destination (SPEC_V2
    §10.5.2 and D65). The spec file alone must not turn a gate into `exists`.
    """
    return {path: view for path, view in ROUTE_VIEW.findall(text)}


def app_routes() -> set[str]:
    return app_route_paths(APP.read_text())


def e2e_specs() -> set[str]:
    return {path.name for path in sorted(E2E.glob("*.spec.ts"))}


def destination_rows(body: str) -> list[dict]:
    """The §10.5 destination table as route/spec rows.

    The first backticked path in the route cell is the V2 route; a path after the literal
    `V1:` is the ancestor the destination extends. The spec cell names one Playwright file.
    """
    rows: list[dict] = []
    for cells in table_rows(body):
        if len(cells) < 5:
            continue
        destination = cells[0].replace("*", "").strip()
        v2_part, _, v1_part = cells[1].partition("V1:")
        v2_routes = BACKTICK.findall(v2_part)
        if not v2_routes:
            continue
        v1_routes = BACKTICK.findall(v1_part)
        specs = BACKTICK.findall(cells[4])
        rows.append(
            {
                "destination": destination,
                "v2": v2_routes,
                "v1": v1_routes,
                "owner": cells[3].replace("*", "").replace("`", "").strip(),
                "spec": specs[0] if specs else "",
            }
        )
    return rows


def destination_verdict(
    row: dict,
    routes: set[str],
    specs: set[str],
    views: dict[str, str],
    spec_texts: dict[str, str] | None = None,
) -> tuple[str, list[str]]:
    """`exists` needs the real route and a spec that proves it; a gate is only `extend`."""
    v2_found = [path for path in row["v2"] if path in routes]
    v1_found = [path for path in row["v1"] if path in routes]
    spec = row["spec"]
    spec_present = bool(spec) and spec in specs
    spec_proven = spec_present
    evidence = [
        f"apps/web/src/app.rs: route {path!r} {'found' if path in routes else 'absent'}"
        for path in row["v2"]
    ]
    if spec:
        evidence.append(f"apps/web/e2e/{spec}: {'present' if spec_present else 'absent'}")
    if spec_present and spec_texts is not None:
        text = spec_texts.get(spec, "")
        # The route literal needs a boundary so `/plan` does not match `/platform`.
        matched = [
            path
            for path in row["v2"]
            if re.search(re.escape(path) + r"""(?=["'/?]|$)""", text)
        ]
        spec_proven = bool(matched) and "test(" in text
        if spec_proven:
            evidence.append(f"apps/web/e2e/{spec}: route {matched[0]!r} referenced by a test")
        else:
            evidence.append(
                f"apps/web/e2e/{spec}: no test references "
                f"{', '.join(repr(path) for path in row['v2'])}"
            )
    if row["v1"]:
        evidence.append(
            "apps/web/src/app.rs: V1 ancestor "
            f"{', '.join(repr(path) for path in row['v1'])} {'found' if v1_found else 'absent'}"
        )
    page = DESTINATION_PAGES.get(row["destination"])
    if page:
        evidence.append(f"docs/design/v2.js: page {page!r} — design reference, not implementation")
    v2_all = len(v2_found) == len(row["v2"])
    # A gate keeps a deep link honest, but it is not the destination. Even with its own spec it
    # cannot be `exists`: the spec asserts the gate, not the screen (SPEC_V2 §10.5.2/D65).
    gate_views = [views.get(path, "") for path in v2_found]
    all_gates = v2_all and bool(gate_views) and all(view.endswith("Gate") for view in gate_views)
    if all_gates:
        for path, view in zip(v2_found, gate_views):
            evidence.append(
                f"apps/web/src/app.rs: route {path!r} renders {view} "
                f"(a gate; owner: {row['owner'] or 'unassigned'})"
            )
        return "extend", evidence
    if v2_all and spec_proven:
        return "exists", evidence
    if v2_all or v1_found:
        return "extend", evidence
    return "new", evidence


def load_overrides() -> dict[str, dict]:
    if not OVERRIDES.exists():
        return {}
    document = json.loads(OVERRIDES.read_text())
    return document.get("overrides", {})


class Contradiction(Exception):
    """A curated verdict or note that denies the evidence recorded beside it."""


# The phrases in which a curated note denies the thing the evidence found. Deliberately narrow:
# a note may honestly say a *sub-feature* is absent, so only the route/destination itself counts
# ("the benefit profiles are not rendered here" is a fact about a panel, not about the route).
ABSENCE = re.compile(
    r"(?i)\b(no route|route is absent|not rendered in the app|is not wired in the app)\b"
)


def apply_override(
    row_id: str, mechanical: str, evidence: list[str], override: dict
) -> tuple[str, str, list[str]]:
    """The curated verdict, note and evidence — refusing a curation that denies its own evidence.

    Measured 2026-12-02 on main@22004695b: `actions:kata` and `actions:decision` carried verdict
    `new` beside evidence naming the families found, and `destination:Operations`/`Programme`
    carried notes saying "No route" beside `route '…' found`. The record was published that way
    while `--check` (and so the required design-pack gate) was green, because `--check` compares
    the file with its generator, never a row with its evidence.
    """
    verdict = override.get("verdict", mechanical)
    note = override.get("note", "")
    merged = evidence + override.get("evidence", [])
    if verdict == "new" and mechanical == "exists":
        found = next((line for line in evidence if " found" in line), evidence[0] if evidence else "")
        raise Contradiction(
            f"{row_id}: the override says new, but the evidence records it present: {found}"
        )
    if note and ABSENCE.search(note) and any(
        "route " in line and line.endswith(" found") for line in evidence
    ):
        raise Contradiction(
            f"{row_id}: the note denies the route, but the evidence records it found: {note!r}"
        )
    return verdict, note, merged


def build() -> dict:
    text = SPEC.read_text()
    migrations = migration_text()
    names = action_names()
    app_text = APP.read_text()
    try:
        assert_unique_route_rows(app_route_rows(app_text))
    except ValueError as error:
        sys.exit(f"build-v2-coverage: {error}")
    routes = app_route_paths(app_text)
    views = app_route_views(app_text)
    specs = e2e_specs()
    spec_texts = {path.name: path.read_text() for path in sorted(E2E.glob("*.spec.ts"))}
    overrides = load_overrides()

    rows: list[dict] = []

    def add(row_id: str, spec_ref: str, kind: str, concept: str, verdict: str, evidence: list[str], note: str = "") -> None:
        override = overrides.get(row_id)
        if override:
            verdict, note, evidence = apply_override(row_id, verdict, evidence, override)
        rows.append(
            {
                "id": row_id,
                "spec_ref": spec_ref,
                "kind": kind,
                "concept": concept,
                "verdict": verdict,
                "evidence": evidence,
                **({"note": note} if note else {}),
            }
        )

    data_body = section(text, "### 10.3 Data model additions", "### 10.4 Action families")
    for cells in table_rows(data_body):
        concept = cells[0].replace("*", "").strip()
        names_in_cell = BACKTICK.findall(cells[0])
        for name in names_in_cell:
            verdict, evidence = table_verdict(name, migrations)
            add(f"table:{name}", "§10.3", "table", name, verdict, evidence)

    action_body = section(text, "### 10.4 Action families", "### 10.5 UI additions")
    for cells in table_rows(action_body):
        family = cells[0].replace("*", "").strip()
        verdict, evidence = action_verdict(cells[1], names)
        add(f"actions:{family}", "§10.4", "actions", family, verdict, evidence)

    ui_body = section(text, "### 10.5 UI additions", "### 10.6")
    for row in destination_rows(ui_body):
        verdict, evidence = destination_verdict(row, routes, specs, views, spec_texts)
        add(f"destination:{row['destination']}", "§10.5", "destination", row["destination"], verdict, evidence)

    counts: dict[str, int] = {}
    for row in rows:
        counts[row["verdict"]] = counts.get(row["verdict"], 0) + 1

    return {
        "version": 1,
        "schema": "v2-coverage/v1",
        "generated_from": [
            "docs/SPEC_V2.md",
            "migrations/*.sql",
            "crates/actions/src/**",
            "apps/web/src/app.rs",
            "apps/web/e2e/*.spec.ts",
        ],
        "verdicts": VERDICT_DEFINITIONS,
        "counts": dict(sorted(counts.items())),
        "rows": rows,
    }


def render_markdown(document: dict) -> str:
    lines = [
        "# V1 → SPEC_V2 coverage",
        "",
        "Generated by `scripts/build-v2-coverage.py` from `docs/SPEC_V2.md` §10.3–§10.5 and the",
        "code. The JSON beside this file is the record; this page is its rendered form.",
        "",
        "| Verdict | Meaning | Count |",
        "|---|---|---|",
    ]
    for verdict, meaning in document["verdicts"].items():
        lines.append(f"| `{verdict}` | {meaning} | {document['counts'].get(verdict, 0)} |")
    lines += ["", "## Rows", "", "| Id | Spec | Kind | Concept | Verdict | Evidence |", "|---|---|---|---|---|---|"]
    for row in document["rows"]:
        evidence = "<br>".join(row["evidence"])
        note = f"<br>*{row['note']}*" if row.get("note") else ""
        lines.append(
            f"| `{row['id']}` | {row['spec_ref']} | {row['kind']} | {row['concept']} | "
            f"`{row['verdict']}` | {evidence}{note} |"
        )
    lines.append("")
    return "\n".join(lines)


def route_guard_self_test() -> None:
    """The duplicate-route and spec-provenance fixtures; no repository state is read."""
    duplicate = [("/alpha", "A"), ("/alpha", "B")]
    try:
        assert_unique_route_rows(duplicate)
    except ValueError as error:
        message = str(error)
        assert "'/alpha'" in message and "'A'" in message and "'B'" in message, message
    else:
        raise AssertionError("the duplicate-route check accepted a duplicate")
    assert_unique_route_rows([("/alpha", "A"), ("/beta", "B")])

    table = """
| Destination | Route (app) | Screens | Owning slice | Spec |
|---|---|---|---|---|
| **Alpha** | `/alpha`, `/alpha/:id` | one | T0 | `alpha.spec.ts` |
| **Plan** | `/plan` | one | T1 | `plan.spec.ts` |
"""
    rows = {row["destination"]: row for row in destination_rows(table)}
    routes = {"/alpha", "/alpha/:id", "/plan"}
    proven = destination_verdict(
        rows["Alpha"],
        routes,
        {"alpha.spec.ts"},
        {},
        {"alpha.spec.ts": 'test("one", async ({ page }) => { await page.goto("/alpha"); })'},
    )
    assert proven[0] == "exists", proven
    unproven = destination_verdict(
        rows["Alpha"], routes, {"alpha.spec.ts"}, {}, {"alpha.spec.ts": 'test("one", () => {})'}
    )
    assert unproven[0] == "extend", unproven
    assert any("no test references" in line for line in unproven[1]), unproven
    route_only = destination_verdict(
        rows["Alpha"],
        routes,
        {"alpha.spec.ts"},
        {},
        {"alpha.spec.ts": 'page.goto("/alpha")'},
    )
    assert route_only[0] == "extend", route_only
    near = destination_verdict(
        rows["Plan"],
        routes,
        {"plan.spec.ts"},
        {},
        {"plan.spec.ts": 'test("one", () => { page.goto("/platform"); })'},
    )
    assert near[0] == "extend", near


def self_test() -> None:
    """The parser and verdict fixtures; no repository state is read."""
    route_guard_self_test()
    table = """
| Destination | Route (app) | Screens | Owning slice | Spec |
|---|---|---|---|---|
| **Alpha** | `/alpha`, `/alpha/:id` | one | T0 | `alpha.spec.ts` |
| **Beta** | `/beta` (V1: `/old-beta`) | two | T1 | `beta.spec.ts` |
| **Gamma** | `/gamma` | three | T2 | `gamma.spec.ts` |
"""
    rows = {row["destination"]: row for row in destination_rows(table)}
    assert set(rows) == {"Alpha", "Beta", "Gamma"}, rows
    assert rows["Alpha"]["v2"] == ["/alpha", "/alpha/:id"], rows["Alpha"]
    assert rows["Beta"]["v1"] == ["/old-beta"], rows["Beta"]
    assert rows["Gamma"]["spec"] == "gamma.spec.ts", rows["Gamma"]
    routes = {"/alpha", "/alpha/:id", "/old-beta"}
    cases = [
        ("Alpha", {"alpha.spec.ts"}, "exists"),
        ("Alpha", set(), "extend"),
        ("Beta", {"beta.spec.ts"}, "extend"),
        ("Gamma", {"gamma.spec.ts"}, "new"),
    ]
    for destination, specs, expected in cases:
        verdict, evidence = destination_verdict(rows[destination], routes, specs, {})
        assert verdict == expected, (destination, verdict, evidence)
    app = 'view! { <Route path=path!("/alpha") view=A/> <Route path=path!("/alpha/:id") view=B/> }'
    assert app_route_paths(app) == {"/alpha", "/alpha/:id"}, app_route_paths(app)
    assert app_route_views(app) == {"/alpha": "A", "/alpha/:id": "B"}, app_route_views(app)
    gate_app = 'view! { <Route path=path!("/gamma") view=GammaGate/> }'
    gate_views = app_route_views(gate_app)
    verdict, evidence = destination_verdict(rows["Gamma"], {"/gamma"}, {"gamma.spec.ts"}, gate_views)
    assert verdict == "extend", (verdict, evidence)
    assert any("a gate; owner: T2" in line for line in evidence), evidence

    # The contradiction guard (2026-12-02): a curation may not deny the evidence beside it.
    present = ["apps/web/src/app.rs: route '/alpha' found"]
    refused = (
        {"verdict": "new", "note": "the family is planned"},
        {"note": "No route; the destination is elsewhere."},
    )
    for override in refused:
        try:
            apply_override("destination:Alpha", "exists", present, override)
        except Contradiction:
            continue
        raise AssertionError(f"the guard accepted a contradiction: {override}")
    # Honest curations pass: an accurate destination note, `exists` → `extend` (the department
    # table) and `extend` → `new`.
    accurate = "The /alpha route renders the destination's table."
    verdict, note, _ = apply_override("destination:Alpha", "exists", present, {"note": accurate})
    assert (verdict, note) == ("exists", accurate), (verdict, note)
    verdict, note, _ = apply_override(
        "table:department",
        "exists",
        ["migrations: CREATE TABLE department"],
        {"verdict": "extend", "note": "the V2 columns only"},
    )
    assert (verdict, note) == ("extend", "the V2 columns only"), (verdict, note)
    verdict, _, _ = apply_override(
        "actions:alpha",
        "extend",
        ["actions: alpha_one.* found (alpha_one.run)"],
        {"verdict": "new", "note": "the named family is absent"},
    )
    assert verdict == "new", verdict

    # The verb-true action verdict (#1416): a family passes on the actions its cell names.
    # P1.1 — every named action exists.
    out = action_verdict("`alpha.one\\|two`", ["alpha.one", "alpha.two"])
    assert out[0] == "exists", out
    assert not any("missing" in line for line in out[1]), out
    # P1.2 — a partial family is extend and names each missing action.
    produce = (
        "`produce.brief`, `produce.script`, `produce.asset`, `produce.speech`, "
        "`produce.render`, `produce.still`, `produce.deck`, `produce.qc`, "
        "`produce.publish_youtube`"
    )
    out = action_verdict(produce, ["produce.script"])
    assert out[0] == "extend", out
    missing_line = next(line for line in out[1] if "missing" in line)
    for name in (
        "produce.brief",
        "produce.asset",
        "produce.speech",
        "produce.render",
        "produce.still",
        "produce.deck",
        "produce.qc",
        "produce.publish_youtube",
    ):
        assert name in missing_line, (name, missing_line)
    # P1.3 — none of the named actions is new, naming all six.
    out = action_verdict(
        "`dev.open\\|implement\\|verify\\|merge\\|release\\|rollback`", ["other.thing"]
    )
    assert out[0] == "new", out
    missing_line = next(line for line in out[1] if "missing" in line)
    for name in (
        "dev.open",
        "dev.implement",
        "dev.verify",
        "dev.merge",
        "dev.release",
        "dev.rollback",
    ):
        assert name in missing_line, (name, missing_line)
    # P1.4 — wildcards stay family-level.
    out = action_verdict("`programmes.*`, `ops.k8s_*`", ["programmes.list", "ops.k8s_read"])
    assert out[0] == "exists", out
    # P1.5 — compound shorthand resolves to the spec's names.
    cell = (
        "`architecture.board_open\\|get\\|decide`, "
        "`messages.open_thread\\|post\\|list\\|resolve`"
    )
    registry = [
        "architecture.board_open",
        "architecture.board_get",
        "architecture.board_decide",
        "messages.open_thread",
        "messages.post",
        "messages.list",
        "messages.resolve",
    ]
    actions = {
        value for kind, value in action_requirements(cell, set(registry)) if kind == "action"
    }
    assert "architecture.board_get" in actions and "architecture.board_decide" in actions, actions
    assert {"messages.post", "messages.list", "messages.resolve"} <= actions, actions
    out = action_verdict(cell, registry)
    assert out[0] == "exists", out
    # P2.1 — the record's contract defines all three kinds for each verdict.
    for definition in VERDICT_DEFINITIONS.values():
        for kind in ("tables", "actions", "destinations"):
            assert kind in definition, (kind, definition)

    # P2.2 — every manual ActionSpec spelling is read (attribute, Cow literal, const, Target,
    # builder helper), and a bare CREATE TABLE is not the V2 table shape.
    fixture = """
    #[crate::action(name = "alpha.one")] fn one() {}
    fn two() -> ActionSpec { ActionSpec { name: Cow::Borrowed("alpha.two"), .. } }
    const ALPHA_THREE: &str = "alpha.three";
    fn three() -> ActionSpec { ActionSpec { name: Cow::Borrowed(ALPHA_THREE), .. } }
    fn four() -> ActionSpec { spec(Target { name: "alpha.four", method: "GET" }, no_input) }
    fn five() -> ActionSpec { spec("alpha.five", "/api/five", 1000, input) }
    """
    assert action_names_in_text(fixture) == {
        "alpha.one", "alpha.two", "alpha.three", "alpha.four", "alpha.five",
    }, action_names_in_text(fixture)
    assert table_verdict("alpha", "CREATE TABLE alpha (id uuid);")[0] == "extend"
    assert table_verdict(
        "alpha",
        "CREATE TABLE alpha (id uuid, tenant_id uuid);"
        "ALTER TABLE alpha ENABLE ROW LEVEL SECURITY;",
    )[0] == "extend"
    assert table_verdict(
        "alpha",
        "CREATE TABLE alpha (id uuid PRIMARY KEY, tenant_id uuid, key text NOT NULL);"
        "ALTER TABLE alpha ENABLE ROW LEVEL SECURITY;",
    )[0] == "exists"
    print("build-v2-coverage: self-test OK")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true", help="fail if an output is stale")
    parser.add_argument("--self-test", action="store_true", help="run the parser/verdict fixtures")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    try:
        document = build()
    except Contradiction as error:
        sys.exit(f"build-v2-coverage: {error}")
    rendered = json.dumps(document, indent=2, ensure_ascii=False) + "\n"
    markdown = render_markdown(document)
    if args.check:
        stale = [
            str(path)
            for path, expected in ((OUT_JSON, rendered), (OUT_MD, markdown))
            if not path.exists() or path.read_text() != expected
        ]
        if stale:
            sys.exit(f"build-v2-coverage: stale output(s): {', '.join(stale)}; re-run without --check")
        print("build-v2-coverage: both outputs are current")
        return
    OUT_JSON.write_text(rendered)
    OUT_MD.write_text(markdown)
    print(f"build-v2-coverage: {len(document['rows'])} rows {document['counts']}")


if __name__ == "__main__":
    main()
