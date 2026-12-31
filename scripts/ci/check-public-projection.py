#!/usr/bin/env python3
"""Refuse an unreviewed text column in the public projection (#4599).

`crates/store/src/snapshot.rs` is the one read behind every public design-pack file. This check
parses its SQL, and the SQL of every `crate::<module>::<function>` it calls with the functions of
that module they use, and lists every column and JSON key a query produces. A name that is
structural by its shape (a timestamp, a status, a count) passes. A name ending in `_id`, `_ids` or
`_number` can be a tax id or a telephone number, so it passes only when `structural_ids` in
`scripts/ci/public-projection.lock.json` lists it. Any other name can carry what a person typed, so
it must be recorded for that query in the same file.

A column or JSON key published under another name, or inside any expression, is recorded as
`source AS name`, once for each column the expression reads. That holds when the new name is
structural or already reviewed, so `upper(description) AS status` is a new entry to review.

It reads names, not meaning: it cannot see what a reviewed JSON column holds, or text that Rust code
builds without SQL.

Adding a line to the lock is the review: say in the PR what people write in the column and why it
may be public. A whole-row select (`SELECT *`, or `to_jsonb(x)` of a table) is always refused,
because a later migration would publish its new column with no review.

  check-public-projection.py [--source PATH] [--lock PATH]
  check-public-projection.py --write      # rewrite the lock from the source, then review the diff

Exit: 0 every column is structural or reviewed, 1 a finding, 2 the input cannot be read.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "crates/store/src/snapshot.rs"
LOCK = ROOT / "scripts/ci/public-projection.lock.json"
SCHEMA = "public-projection-lock/v1"

STRUCTURAL = re.compile(
    r"^(id|ts|n|key_count|count|total|position|ordinal|number|version|attempt|depth|status|state"
    r"|is_[a-z_]+|[a-z_]+_(at|on|count|version|sha256|hash|ms|tokens|usd|calls))$"
)
IDENTIFIER = re.compile(r"^[a-z_]+_(id|ids|number)$")
HELPER = re.compile(r"\bcrate::([a-z_]+)::([a-z_]+)\s*\(")
FUNCTION = re.compile(r"(?m)^(?:pub(?:\([a-z]+\))? )?(?:async )?fn ([a-z_0-9]+)")
CONSTANT = re.compile(r'(?m)^(?:pub(?:\([a-z]+\))? )?const ([A-Z_]+): &str\s*=\s*"((?:[^"\\]|\\.)*)"', re.S)
LITERAL = re.compile(r'r#"(?P<raw>.*?)"#|"(?P<plain>(?:[^"\\]|\\.)*)"', re.S)
BINDING = re.compile(r"\blet\s+(?:mut\s+)?([a-z_][a-z0-9_]*)|\bfn\s+([a-z_][a-z0-9_]*)")
TOKEN = re.compile(r"'(?:[^']|'')*'|\"[^\"]*\"|[A-Za-z_][A-Za-z0-9_]*|::|->>|->|#>>|#>|[^\s]")
ARROWS = {"->", "->>", "#>", "#>>"}
KEYWORDS = set(
    "SELECT DISTINCT FROM WHERE AND OR NOT IS NULL TRUE FALSE CASE WHEN THEN ELSE END IN ANY ALL"
    " EXISTS AS LIKE ILIKE BETWEEN FILTER OVER PARTITION BY ORDER ASC DESC INTERVAL CAST ARRAY"
    " COLLATE AT TIME ZONE ON USING WITHIN GROUP LATERAL".split()
)
WORD = re.compile(r'^(?:[A-Za-z_][A-Za-z0-9_]*|"[^"]*")$')


def rust_literals(source: str):
    """Yield `(binding, text)` for each string literal, skipping line comments and char quotes."""
    blanked = re.sub(r"(?m)^\s*//.*$", lambda match: " " * len(match.group(0)), source)
    blanked = blanked.replace("'\"'", "'q'")
    for match in LITERAL.finditer(blanked):
        text = match.group("raw")
        if text is None:
            text = re.sub(r"\\\n\s*", "", match.group("plain")).replace('\\"', '"')
        names = list(BINDING.finditer(blanked, 0, match.start()))
        name = next((n.group(1) or n.group(2) for n in reversed(names)), "?")
        yield name, text


def split_items(tokens: list[str]) -> list[list[str]]:
    items, depth = [[]], 0
    for token in tokens:
        if token == "(":
            depth += 1
        elif token == ")":
            depth -= 1
        if token == "," and depth == 0:
            items.append([])
        else:
            items[-1].append(token)
    return items


def closing(tokens: list[str], start: int) -> int:
    """The index of the bracket closing the one at `start`."""
    depth = 0
    for index in range(start, len(tokens)):
        depth += (tokens[index] == "(") - (tokens[index] == ")")
        if depth == 0:
            return index
    return len(tokens)


def output_name(item: list[str]) -> str | None:
    if len(item) >= 2 and item[-2].upper() == "AS" and WORD.match(item[-1]):
        return item[-1].strip('"')
    if len(item) == 1 and WORD.match(item[0]):
        return item[0].strip('"')
    if len(item) == 3 and item[1] == "." and WORD.match(item[2]):
        return item[2].strip('"')
    return None


def sources(value: list[str], derived: set[str]) -> list[str]:
    """The columns and JSON keys an expression reads. A sub-select and a JSON object inside it are
    skipped, because `projected` reads those as queries and pairs of their own."""
    found: list[str] = []
    index = 0
    while index < len(value):
        token, after = value[index], value[index + 1 : index + 2]
        before = value[index - 1] if index else ""
        upper = token.upper()
        if token == "(" and after and after[0].upper() == "SELECT":
            index = closing(value, index)
        elif upper in {"JSONB_BUILD_OBJECT", "JSON_BUILD_OBJECT"}:
            index = closing(value, index + 1)
        elif upper == "ORDER" and after and after[0].upper() == "BY":
            depth = 0
            while index < len(value) and depth >= 0:
                depth += (value[index] == "(") - (value[index] == ")")
                index += 1
            index -= 1
        elif token in ARROWS and after and after[0].startswith("'"):
            # The key is what is published, not the object it is taken from.
            if found:
                found.pop()
            found.append(after[0].strip("'"))
            index += 1
        elif (
            WORD.match(token)
            and after != ["("]
            and after != ["."]
            and before != "::"
            and before.upper() != "AS"
            and upper not in KEYWORDS
            and token not in derived
        ):
            found.append(token.strip('"'))
        index += 1
    return found


def renamed(value: list[str], name: str | None, derived: set[str]) -> set[str]:
    """What to review when `value`, a column or an expression, is published as `name`."""
    names = {name} if name else set()
    for source in sources(value, derived):
        if source == name or STRUCTURAL.match(source):
            continue
        names.add(source if IDENTIFIER.match(source) or name is None else f"{source} AS {name}")
    return names


def projected(sql: str) -> tuple[set[str], list[str]]:
    """The names a query produces at any depth, and its whole-row selects."""
    sql = re.sub(r"--[^\n]*", " ", sql)
    tokens = TOKEN.findall(sql)
    # `FROM ( SELECT … ) t`: the alias of a sub-select, whose own columns are read below.
    derived = {
        tokens[end + 1]
        for index, token in enumerate(tokens)
        if token == "(" and tokens[index + 1 : index + 2] and tokens[index + 1].upper() == "SELECT"
        for end in [closing(tokens, index)]
        if end + 1 < len(tokens) and WORD.match(tokens[end + 1])
    }
    names: set[str] = set()
    whole: list[str] = []
    for index, token in enumerate(tokens):
        upper = token.upper()
        if upper == "SELECT":
            depth, stop = 0, index + 1
            while stop < len(tokens):
                current = tokens[stop]
                if current == ")" and depth == 0:
                    break
                # `IS [NOT] DISTINCT FROM` is an expression operator, not the FROM clause.
                distinct_from = (
                    current.upper() == "FROM"
                    and stop >= 2
                    and tokens[stop - 1].upper() == "DISTINCT"
                    and tokens[stop - 2].upper() in {"IS", "NOT"}
                )
                if current.upper() in {"FROM", "UNION"} and depth == 0 and not distinct_from:
                    break
                depth += (current == "(") - (current == ")")
                stop += 1
            for item in split_items(tokens[index + 1 : stop]):
                if item and item[-1] == "*" and (len(item) == 1 or item[-2] == "."):
                    whole.append("SELECT " + "".join(item))
                name = output_name(item)
                aliased = len(item) > 2 and item[-2].upper() == "AS"
                names |= renamed(item[:-2] if aliased else item, name, derived)
        elif upper in {"JSONB_BUILD_OBJECT", "JSON_BUILD_OBJECT"}:
            end = closing(tokens, index + 1)
            pairs = split_items(tokens[index + 2 : end])
            for item, value in zip(pairs[::2], [*pairs[1::2], []]):
                if len(item) == 1 and item[0].startswith("'"):
                    name = item[0].strip("'")
                    names |= renamed(value, name, derived)
                elif item:
                    whole.append("a JSON key that is not a literal: " + "".join(item))
        elif upper in {"TO_JSONB", "TO_JSON", "ROW_TO_JSON"}:
            inner = tokens[index + 2 : closing(tokens, index + 1)]
            if len(inner) == 1 and WORD.match(inner[0]) and inner[0] not in derived:
                whole.append(f"{token}({inner[0]})")
    return names, whole


def helper_functions(source: str, modules: Path):
    """Yield `(module::function, body)` for each store function the snapshot calls, and for each
    function of the same file those reach. A top-level item ends at a `}` in the first column."""
    code = re.sub(r"(?m)^\s*//.*$", "", source)
    for module in sorted({name for name, _ in HELPER.findall(code)}):
        text = (modules / f"{module}.rs").read_text(encoding="utf-8")
        for name, value in CONSTANT.findall(text):
            text = text.replace("{" + name + "}", re.sub(r"\\\n\s*", "", value))
        bodies = {}
        for match in FUNCTION.finditer(text):
            end = text.find("\n}", match.start())
            bodies[match.group(1)] = text[match.start() : end]
        todo = {function for name, function in HELPER.findall(code) if name == module}
        absent = sorted(todo - set(bodies))
        if absent:
            raise OSError(f"{module}.rs defines no {', '.join(absent)}")
        done: set[str] = set()
        while todo:
            function = todo.pop()
            done.add(function)
            yield f"{module}::{function}", bodies[function]
            called = set(re.findall(r"\b([a-z_0-9]+)\s*\(", bodies[function]))
            todo |= (called & set(bodies)) - done - todo


def queries_of(source: str, modules: Path):
    """Yield `(name, sql)` for every query behind the projection."""
    yield from rust_literals(source)
    for name, body in helper_functions(source, modules):
        for _, literal in rust_literals(body):
            # `{x}` left in a helper's SQL is a run-time expression; its name is the review.
            yield name, re.sub(r"\{([A-Za-z_]+)\}", r"param_\1", literal)


def measure(source: str, modules: Path) -> tuple[dict[str, list[str]], list[str], int]:
    text: dict[str, set[str]] = {}
    findings: list[str] = []
    queries = 0
    for name, literal in queries_of(source, modules):
        if not re.search(r"\bSELECT\b", literal):
            continue
        queries += 1
        names, whole = projected(literal)
        # A helper decodes into a typed Rust row, so `SELECT x.*` there cannot publish a new column.
        # `to_jsonb(x)` can, there too.
        findings += [
            f"`{name}`: whole-row publication: {item}"
            for item in whole
            if not ("::" in name and item.startswith("SELECT"))
        ]
        text.setdefault(name, set()).update(n for n in names if not STRUCTURAL.match(n))
    return {name: sorted(cols) for name, cols in sorted(text.items()) if cols}, findings, queries


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--source", type=Path, default=SOURCE)
    parser.add_argument("--modules", type=Path, default=SOURCE.parent)
    parser.add_argument("--lock", type=Path, default=LOCK)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    try:
        columns, findings, queries = measure(
            args.source.read_text(encoding="utf-8"), args.modules
        )
    except OSError as error:
        print(f"public-projection: cannot read the source: {error}", file=sys.stderr)
        return 2
    if queries == 0:
        print("public-projection: no query found; the parser no longer fits", file=sys.stderr)
        return 2
    if args.write:
        ids = sorted({name for names in columns.values() for name in names if IDENTIFIER.match(name)})
        kept = {
            query: [name for name in names if not IDENTIFIER.match(name)]
            for query, names in columns.items()
        }
        payload = {
            "schema": SCHEMA,
            "structural_ids": ids,
            "reviewed": {query: names for query, names in kept.items() if names},
        }
        args.lock.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
        print(f"public-projection: wrote {args.lock}; review the diff before you commit it")
        return 0
    try:
        lock = json.loads(args.lock.read_text(encoding="utf-8"))
        if lock.get("schema") != SCHEMA:
            raise ValueError(f"the schema is not {SCHEMA}")
        reviewed = lock["reviewed"]
        ids = set(lock["structural_ids"])
    except (OSError, ValueError, KeyError) as error:
        print(f"public-projection: cannot read the lock: {error}", file=sys.stderr)
        return 2
    for name, names in columns.items():
        for column in names:
            if IDENTIFIER.match(column):
                if column not in ids:
                    findings.append(f"`{name}`: `{column}` is not a reviewed identifier")
            elif column not in reviewed.get(name, []):
                findings.append(f"`{name}`: column `{column}` is not reviewed for publication")
    for name, names in reviewed.items():
        for column in names:
            if column not in columns.get(name, []):
                findings.append(f"`{name}`: the lock names `{column}`, which is not selected")
    for column in sorted(ids - {column for names in columns.values() for column in names}):
        findings.append(f"the lock names the identifier `{column}`, which is not selected")
    for finding in findings:
        print(f"FAIL: public-projection {finding}")
    if findings:
        print(
            "Review what people write in the column. If it may be public, run "
            "`python3 scripts/ci/check-public-projection.py --write` and state the reason in the PR."
        )
        return 1
    total = sum(len(names) for names in columns.values())
    print(f"ok: public-projection {queries} queries, {total} reviewed columns")
    return 0


if __name__ == "__main__":
    sys.exit(main())
