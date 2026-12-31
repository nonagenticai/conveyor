#!/usr/bin/env python3
"""T15 WP1 (#4081): CON-07 — one service = one database = one database user — for tool authoring.

A source-text guard: it proves no scenario. t15-wp1.1 to t15-wp1.5 are Rust tests.

This repository builds several services, each with its own database. The constraint breaks in three
ways a reviewer can miss: another service creates or reads a tool-authoring table, the authoring
route opens a connection of its own, or a row starts to hold a credential instead of a secret's
name. Each check runs over the tree and then over a tree with that defect added: a check that cannot
refuse proves nothing.
"""

from __future__ import annotations

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
#: The tables T15 reads and writes. `tool` is a common word, so it counts only as an SQL relation.
TABLES = ("tool_source", "tool_promotion", "tool_binding", "tool_call", "toolkit", "tool")
RELATION = re.compile(
    r"\b(?:FROM|INTO|UPDATE|JOIN|TABLE|REFERENCES)\s+(?:IF NOT EXISTS\s+|ONLY\s+)?"
    rf"(?:public\.)?({'|'.join(TABLES)})\b(?!\s*=)"
)
#: The crates that own the conveyor database; linking one is how a service would reach it.
OWNERS = {"conveyor-store", "conveyor-actions", "conveyor-api"}
#: `apps/server` is the conveyor service itself.
SERVICE = "server"
ROUTE = (
    "crates/actions/src/tool_authoring.rs",
    "crates/actions/src/tool_authoring/",
    "crates/actions/src/broker.rs",
    "crates/actions/src/toolkits/",
    "crates/store/src/tool_authoring.rs",
    "crates/store/src/tool.rs",
    "crates/store/src/secret.rs",
)
CONNECTS = re.compile(
    r"PgPoolOptions|PgConnectOptions|PgListener|(?:PgPool|PgConnection|Pool)::connect"
    r"|DATABASE_(?:\w+_)?URL"
)
CREDENTIAL = re.compile(r"credential|secret|password|bearer|api_key|(?<!resume_)token")
Tree = dict[str, str]


def load() -> Tree:
    """Every service's sources, manifests and migrations, and the authoring route."""
    files: list[Path] = [*(ROOT / "migrations").glob("*.sql")]
    for pattern in ("*.rs", "*.sql", "Cargo.toml"):
        files += (ROOT / "apps").rglob(pattern)
    for entry in ROUTE:
        path = ROOT / entry
        files += path.rglob("*.rs") if path.is_dir() else [path]
    return {
        path.relative_to(ROOT).as_posix(): path.read_text(encoding="utf-8")
        for path in files
        if "target" not in path.parts and "node_modules" not in path.parts
    }


def sole_owner(tree: Tree) -> list[str]:
    created = {
        table
        for path, text in tree.items()
        if path.startswith("migrations/")
        for table in re.findall(r"CREATE TABLE (?:IF NOT EXISTS )?(\w+)", text)
    }
    found = [f"migrations/ creates no {table}" for table in TABLES if table not in created]
    for path, text in tree.items():
        if not path.startswith("apps/") or path.split("/")[1] == SERVICE:
            continue
        if path.endswith("Cargo.toml"):
            manifest = tomllib.loads(text)
            for linked in sorted(OWNERS & set(manifest.get("dependencies", {}))):
                found.append(f"{path} links {linked}, which owns the conveyor database")
        else:
            for table in sorted(set(RELATION.findall(text))):
                found.append(f"{path} uses the conveyor table {table}")
    return found


def no_own_connection(tree: Tree) -> list[str]:
    route = {path: text for path, text in tree.items() if path.startswith(ROUTE)}
    found = [
        f"{entry} is missing" for entry in ROUTE if not any(p.startswith(entry) for p in route)
    ]
    for path, text in route.items():
        code = re.sub(r"//[^\n]*", "", text)
        found += [
            f"{path} opens a connection: {hit}" for hit in sorted(set(CONNECTS.findall(code)))
        ]
    return found


def names_only(tree: Tree) -> list[str]:
    found = []
    for path, text in sorted(tree.items()):
        if not path.startswith("migrations/"):
            continue
        for statement in re.sub(r"--[^\n]*", "", text).split(";"):
            head = re.search(
                r"(CREATE|ALTER) TABLE (?:IF NOT EXISTS |IF EXISTS |ONLY )?(\w+)", statement
            )
            if not head or head[2] not in TABLES:
                continue
            columns = re.findall(r"ADD COLUMN (?:IF NOT EXISTS )?(\w+)", statement)
            if head[1] == "CREATE":
                columns += re.findall(r"^\s{4}([a-z_]+)\s+\S", statement, re.M)
            for column in columns:
                if CREDENTIAL.search(column) and column != "credential_alias":
                    found.append(f"{path}: {head[2]}.{column} could hold a credential")
    return found


CHECKS = {
    "sole-owner": (
        sole_owner,
        (
            {"apps/licenses/src/x.rs": 'query("SELECT key FROM toolkit WHERE tenant_id = $1")'},
            {"apps/research/migrations/9999.sql": "CREATE TABLE tool_source (id uuid);"},
            {"apps/media/Cargo.toml": '[dependencies]\nconveyor-store = { path = "x" }\n'},
        ),
    ),
    "no-own-connection": (
        no_own_connection,
        (
            {"crates/actions/src/toolkits/x.rs": "let pool = PgPool::connect(&url).await?;"},
            {"crates/store/src/tool_authoring.rs": 'std::env::var("OTHER_DATABASE_URL")'},
        ),
    ),
    "names-only": (
        names_only,
        (
            {"migrations/9999.sql": "ALTER TABLE tool_source ADD COLUMN bearer_token text;"},
            {"migrations/9998.sql": "ALTER TABLE tool_call ADD COLUMN client_secret text;"},
        ),
    ),
}


def main(only: str) -> int:
    if only not in ("all", *CHECKS):
        print(f"unknown guard: {only}", file=sys.stderr)
        return 2
    tree = load()
    failed = False
    for name, (check, defects) in CHECKS.items():
        if only not in ("all", name):
            continue
        clean = check(tree)
        found = list(clean)
        for defect in defects:
            if set(check({**tree, **defect})) <= set(clean):
                found.append(f"the check accepted {defect}")
        for line in found:
            print(f"FAIL: {name} — {line}")
        if found:
            failed = True
        else:
            print(f"ok: {name} ({len(defects)} controls refused)")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "all"))
