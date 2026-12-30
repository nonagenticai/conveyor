#!/usr/bin/env python3
"""Refuse an unreviewed text column in the public projection (#4599).

`crates/store/src/snapshot.rs` is the one read behind every public design-pack file. This check
parses its SQL and lists every column and JSON key a query produces. A name that is structural by
its shape (an id, a timestamp, a status, a count) passes. Any other name can carry what a person
typed, so it must be recorded for that query in `scripts/ci/public-projection.lock.json`.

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
    r"|is_[a-z_]+|[a-z_]+_(id|ids|at|on|count|version|sha256|hash|ms|tokens|usd|calls|number))$"
)
LITERAL = re.compile(r'r#"(?P<raw>.*?)"#|"(?P<plain>(?:[^"\\]|\\.)*)"', re.S)
BINDING = re.compile(r"\blet\s+(?:mut\s+)?([a-z_][a-z0-9_]*)|\bfn\s+([a-z_][a-z0-9_]*)")
TOKEN = re.compile(r"'(?:[^']|'')*'|\"[^\"]*\"|[A-Za-z_][A-Za-z0-9_]*|::|->>|->|[^\s]")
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
                if current.upper() in {"FROM", "UNION"} and depth == 0:
                    break
                depth += (current == "(") - (current == ")")
                stop += 1
            for item in split_items(tokens[index + 1 : stop]):
                if item and item[-1] == "*" and (len(item) == 1 or item[-2] == "."):
                    whole.append("SELECT " + "".join(item))
                name = output_name(item)
                if name:
                    names.add(name)
        elif upper in {"JSONB_BUILD_OBJECT", "JSON_BUILD_OBJECT"}:
            end = closing(tokens, index + 1)
            for item in split_items(tokens[index + 2 : end])[::2]:
                if len(item) == 1 and item[0].startswith("'"):
                    names.add(item[0].strip("'"))
                elif item:
                    whole.append("a JSON key that is not a literal: " + "".join(item))
        elif upper in {"TO_JSONB", "TO_JSON", "ROW_TO_JSON"}:
            inner = tokens[index + 2 : closing(tokens, index + 1)]
            if len(inner) == 1 and WORD.match(inner[0]) and inner[0] not in derived:
                whole.append(f"{token}({inner[0]})")
    return names, whole


def measure(source: str) -> tuple[dict[str, list[str]], list[str], int]:
    text: dict[str, set[str]] = {}
    findings: list[str] = []
    queries = 0
    for name, literal in rust_literals(source):
        if not re.search(r"\bSELECT\b", literal):
            continue
        queries += 1
        names, whole = projected(literal)
        findings += [f"`{name}`: whole-row publication: {item}" for item in whole]
        text.setdefault(name, set()).update(n for n in names if not STRUCTURAL.match(n))
    return {name: sorted(cols) for name, cols in sorted(text.items()) if cols}, findings, queries


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--source", type=Path, default=SOURCE)
    parser.add_argument("--lock", type=Path, default=LOCK)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    try:
        columns, findings, queries = measure(args.source.read_text(encoding="utf-8"))
    except OSError as error:
        print(f"public-projection: cannot read the source: {error}", file=sys.stderr)
        return 2
    if queries == 0:
        print("public-projection: no query found; the parser no longer fits", file=sys.stderr)
        return 2
    if args.write:
        payload = {"schema": SCHEMA, "reviewed": columns}
        args.lock.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
        print(f"public-projection: wrote {args.lock}; review the diff before you commit it")
        return 0
    try:
        lock = json.loads(args.lock.read_text(encoding="utf-8"))
        if lock.get("schema") != SCHEMA:
            raise ValueError(f"the schema is not {SCHEMA}")
        reviewed = lock["reviewed"]
    except (OSError, ValueError, KeyError) as error:
        print(f"public-projection: cannot read the lock: {error}", file=sys.stderr)
        return 2
    for name, names in columns.items():
        for column in names:
            if column not in reviewed.get(name, []):
                findings.append(f"`{name}`: column `{column}` is not reviewed for publication")
    for name, names in reviewed.items():
        for column in names:
            if column not in columns.get(name, []):
                findings.append(f"`{name}`: the lock names `{column}`, which is not selected")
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
