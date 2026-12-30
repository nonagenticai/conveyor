#!/usr/bin/env python3
"""db_login_ownership — one service, one database, one login (CON-07), as a read-only audit rule.

The rule reads a database CATALOGUE (who owns each database, and which databases each login may
connect to) and refuses:

  owns_many     a role that is not a superuser owns more than one database;
  reaches_many  a login that is not a superuser can use (own or connect to) more than one database.

A service may keep two logins on its one database (one that migrates, one that serves), so
connecting to a database owned by another role is allowed; reaching a SECOND database is not.

The script never opens a database connection. An operator runs the printed query read-only and
hands over its one-value JSON result, so CI proves the rule on fixtures and no credential passes
through here:

    db_login_ownership.py --print-query | psql -XAtq -d postgres > catalogue.json
    db_login_ownership.py --catalogue catalogue.json [--exceptions exceptions.json]

An exception names one role, the EXACT set of databases it may use, and the dated owner decision:

    {"schema": "db-login-exceptions/v1", "exceptions": [
      {"role": "…", "databases": ["…", "…"], "approved_by": "…",
       "decided_on": "YYYY-MM-DD", "reason": "…"}]}

It suppresses a finding only while the measured set is exactly the approved one.

Exit codes: 0 the rule holds · 1 at least one finding · 2 the input cannot be judged (missing,
malformed, empty, or an exception without its decision). An unreadable catalogue is never a pass.
Superusers are outside the rule and are listed, so a service running as one is visible.
"""

from __future__ import annotations

import argparse
import datetime
import json
import sys
from pathlib import Path
from typing import Any

CATALOGUE_SCHEMA = "db-login-catalogue/v1"
EXCEPTIONS_SCHEMA = "db-login-exceptions/v1"

# SELECT-only. `has_database_privilege` resolves grants made to PUBLIC and through role
# membership, so an inherited CONNECT counts. The maintenance database is outside the rule.
QUERY = f"""SELECT json_build_object(
  'schema', '{CATALOGUE_SCHEMA}',
  'databases', (
    SELECT coalesce(json_agg(json_build_object('name', d.datname, 'owner', o.rolname)
                             ORDER BY d.datname), '[]'::json)
      FROM pg_database d JOIN pg_roles o ON o.oid = d.datdba
     WHERE d.datallowconn AND NOT d.datistemplate AND d.datname <> 'postgres'),
  'roles', (
    SELECT coalesce(json_agg(json_build_object(
             'name', r.rolname, 'superuser', r.rolsuper, 'can_login', r.rolcanlogin,
             'connects', (
               SELECT coalesce(json_agg(d.datname ORDER BY d.datname), '[]'::json)
                 FROM pg_database d
                WHERE d.datallowconn AND NOT d.datistemplate AND d.datname <> 'postgres'
                  AND r.rolcanlogin AND has_database_privilege(r.oid, d.oid, 'CONNECT')))
             ORDER BY r.rolname), '[]'::json)
      FROM pg_roles r WHERE r.rolname !~ '^pg_'));
"""


class Unjudgeable(ValueError):
    """The input is not a catalogue or an exception list the rule can be applied to."""


def _text(row: dict[str, Any], field: str, what: str) -> str:
    value = row.get(field)
    if not isinstance(value, str) or not value.strip():
        raise Unjudgeable(f"{what} has no {field}")
    return value


def _rows(document: Any, schema: str, field: str) -> list[dict[str, Any]]:
    if not isinstance(document, dict) or document.get("schema") != schema:
        raise Unjudgeable(f"the document is not {schema}")
    rows = document.get(field)
    if not isinstance(rows, list) or not all(isinstance(row, dict) for row in rows):
        raise Unjudgeable(f"{field} is not a list of objects")
    return rows


def _names(row: dict[str, Any], field: str, what: str) -> set[str]:
    value = row.get(field)
    if not isinstance(value, list) or not all(isinstance(name, str) and name for name in value):
        raise Unjudgeable(f"{what} has no {field} list")
    return set(value)


def approved_sets(document: Any) -> dict[str, set[str]]:
    """Role -> the exact database set a dated owner decision allows."""
    approved: dict[str, set[str]] = {}
    for row in _rows(document, EXCEPTIONS_SCHEMA, "exceptions"):
        role = _text(row, "role", "an exception")
        what = f"the exception for {role}"
        _text(row, "approved_by", what)
        _text(row, "reason", what)
        try:
            datetime.date.fromisoformat(_text(row, "decided_on", what))
        except Unjudgeable:
            raise
        except ValueError as error:
            raise Unjudgeable(f"{what} has no valid decided_on date") from error
        if role in approved:
            raise Unjudgeable(f"{what} is given twice")
        approved[role] = _names(row, "databases", what)
    return approved


def audit(catalogue: Any, approved: dict[str, set[str]]) -> tuple[list[str], list[str]]:
    """(findings, superusers) for one catalogue."""
    databases = _rows(catalogue, CATALOGUE_SCHEMA, "databases")
    roles = _rows(catalogue, CATALOGUE_SCHEMA, "roles")
    if not databases or not roles:
        raise Unjudgeable("the catalogue lists no database or no role")

    owned: dict[str, set[str]] = {}
    known: set[str] = set()
    for row in databases:
        name = _text(row, "name", "a database")
        if name in known:
            raise Unjudgeable(f"database {name} is listed twice")
        known.add(name)
        owned.setdefault(_text(row, "owner", f"database {name}"), set()).add(name)

    findings: list[str] = []
    superusers: list[str] = []
    seen: set[str] = set()
    for row in roles:
        role = _text(row, "name", "a role")
        if role in seen:
            raise Unjudgeable(f"role {role} is listed twice")
        seen.add(role)
        for flag in ("superuser", "can_login"):
            if not isinstance(row.get(flag), bool):
                raise Unjudgeable(f"role {role} has no {flag} flag")
        connects = _names(row, "connects", f"role {role}")
        if connects - known:
            raise Unjudgeable(f"role {role} connects to a database the catalogue does not list")
        if row["superuser"]:
            superusers.append(role)
            continue
        owns = owned.get(role, set())
        reach = owns | (connects if row["can_login"] else set())
        if len(reach) < 2 or approved.get(role) == reach:
            continue
        kind = "owns_many" if len(owns) > 1 else "reaches_many"
        findings.append(f"{kind}: {role} -> {', '.join(sorted(reach))}")
    unknown = set(owned) - seen
    if unknown:
        raise Unjudgeable(f"database owners missing from the role list: {', '.join(sorted(unknown))}")
    return sorted(findings), sorted(superusers)


def _load(path: str) -> Any:
    try:
        text = sys.stdin.read() if path == "-" else Path(path).read_text(encoding="utf-8")
        return json.loads(text)
    except (OSError, ValueError) as error:
        raise Unjudgeable(f"{path} is unreadable: {error}") from error


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="one service, one database, one login (CON-07)")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--print-query", action="store_true", help="print the read-only query")
    mode.add_argument("--catalogue", metavar="FILE", help="the query's JSON result, or - for stdin")
    parser.add_argument("--exceptions", metavar="FILE", help="dated, owner-approved exceptions")
    args = parser.parse_args(argv)
    if args.print_query:
        print(QUERY, end="")
        return 0
    try:
        approved = approved_sets(_load(args.exceptions)) if args.exceptions else {}
        findings, superusers = audit(_load(args.catalogue), approved)
    except Unjudgeable as error:
        print(f"db-login-ownership: CANNOT JUDGE: {error}", file=sys.stderr)
        return 2
    if superusers:
        print(f"db-login-ownership: outside the rule (superuser): {', '.join(superusers)}")
    for finding in findings:
        print(f"db-login-ownership: FINDING {finding}")
    if findings:
        return 1
    print("db-login-ownership: ok, no role uses a second database")
    return 0


if __name__ == "__main__":
    sys.exit(main())
