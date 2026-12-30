#!/usr/bin/env python3
"""Would a deployed server accept these database settings? (CON-07, conveyor#4074)

`Config::database_url_for` (crates/api/src/config.rs) refuses to start `serve` and `worker` when a
database URL is missing or still the development default, when the URLs name different databases,
or when the runtime or listen URL uses the migration role. This answers the same question BEFORE a
rollout, from the settings themselves, and never prints a URL, host, database, role or password:
only equal / different / yes / no.

Input on stdin: the JSON of a Kubernetes Secret (`kubectl get secret <name> -o json`). Nothing is
written and nothing is connected to.

  kubectl -n <namespace> get secret <name> -o json | scripts/check-database-settings.py
  scripts/check-database-settings.py --self-test

Exit 0: the server's check accepts the settings. Exit 1: it refuses them, or an input is missing.
What it cannot show: that the settings reach the pod, that APP_ENV is set there, or that the shared
database is the right one.
"""

from __future__ import annotations

import base64
import json
import re
import sys
from pathlib import Path
from urllib.parse import parse_qsl, unquote, urlsplit

CONFIG = Path(__file__).resolve().parent.parent / "crates" / "api" / "src" / "config.rs"
RUNTIME, MIGRATE, LISTEN = "DATABASE_URL", "DATABASE_MIGRATE_URL", "DATABASE_LISTEN_URL"
VARIABLES = (RUNTIME, MIGRATE, LISTEN)
DEFAULT_CONST = {
    RUNTIME: "DEFAULT_RUNTIME_URL",
    MIGRATE: "DEFAULT_MIGRATE_URL",
    LISTEN: "DEFAULT_LISTEN_URL",
}


def development_defaults() -> dict[str, str]:
    source = CONFIG.read_text(encoding="utf-8")
    found = {}
    for variable, name in DEFAULT_CONST.items():
        match = re.search(rf'pub const {name}: &str =\s*"([^"]+)"', source)
        if not match:
            raise SystemExit(f"{name} is not in {CONFIG.name}: this check no longer matches it")
        found[variable] = match.group(1)
    return found


def identity(url: str) -> dict[str, str | None] | None:
    """Host, database and role the way sqlx reads them: query parameters win over the URL."""
    try:
        parts = urlsplit(url.strip())
        if parts.scheme not in ("postgres", "postgresql"):
            return None
        query = dict(parse_qsl(parts.query))
        host = query.get("host") or unquote(parts.hostname or "")
        port = query.get("port") or str(parts.port or 5432)
    except ValueError:
        return None
    return {
        "host": f"{host}:{port}" if host else None,
        "database": query.get("dbname") or unquote(parts.path.lstrip("/")) or None,
        "role": query.get("user") or unquote(parts.username or "") or None,
    }


def evaluate(settings: dict[str, str], defaults: dict[str, str]) -> tuple[list[str], bool]:
    """The report lines, which hold no value from `settings`, and whether the server starts."""
    lines, accepted, parsed = [], True, {}
    for variable in VARIABLES:
        url = settings.get(variable, "")
        if not url.strip():
            lines.append(f"{variable}: missing")
            accepted = False
            continue
        parsed[variable] = identity(url)
        default = url == defaults[variable]
        complete = parsed[variable] is not None and all(
            parsed[variable][key] for key in ("database", "role")
        )
        lines.append(
            f"{variable}: set; development default: {'yes' if default else 'no'}; "
            f"names a database and a role: {'yes' if complete else 'no'}"
        )
        accepted = accepted and complete and not default
    for left, right in ((RUNTIME, MIGRATE), (RUNTIME, LISTEN), (LISTEN, MIGRATE)):
        if not parsed.get(left) or not parsed.get(right):
            lines.append(f"{left} / {right}: not comparable")
            accepted = False
            continue
        same = {key: parsed[left][key] == parsed[right][key] for key in ("host", "database", "role")}
        lines.append(
            f"{left} / {right}: "
            + ", ".join(f"{key} {'equal' if value else 'different'}" for key, value in same.items())
        )
        accepted = accepted and same["database"] and not (right == MIGRATE and same["role"])
    lines.append(f"verdict: the server's start-up check {'ACCEPTS' if accepted else 'REFUSES'} these settings")
    return lines, accepted


def from_secret(text: str) -> dict[str, str]:
    data = json.loads(text).get("data") or {}
    return {
        name: base64.b64decode(data[name]).decode("utf-8") for name in VARIABLES if name in data
    }


def self_test() -> int:
    defaults = development_defaults()
    good = {
        RUNTIME: "postgres://app@pooler:6432/conveyor",
        MIGRATE: "postgres://owner@primary/conveyor",
        LISTEN: "postgres://app@primary:5432/conveyor",
    }
    cases = [
        ("the deployed shape", good, True),
        ("a missing listen URL", {k: v for k, v in good.items() if k != LISTEN}, False),
        ("the development default", {**good, RUNTIME: defaults[RUNTIME]}, False),
        ("another database", {**good, LISTEN: "postgres://app@primary/billing"}, False),
        ("a database set in the query", {**good, LISTEN: good[LISTEN] + "?dbname=billing"}, False),
        ("the runtime as the owner", {**good, RUNTIME: "postgres://owner@pooler/conveyor"}, False),
        ("listen as the owner", {**good, LISTEN: "postgres://%6Fwner@primary/conveyor"}, False),
        ("no role", {**good, RUNTIME: "postgres://pooler/conveyor"}, False),
        ("not a URL", {**good, RUNTIME: "conveyor"}, False),
    ]
    failed = 0
    for name, settings, expected in cases:
        encoded = {k: base64.b64encode(v.encode()).decode() for k, v in settings.items()}
        lines, accepted = evaluate(from_secret(json.dumps({"data": encoded})), defaults)
        words = ("app@", "owner", "pooler", "primary", "billing", "conveyor", "://")
        leaked = [word for word in words if word in "\n".join(lines)]
        good_case = accepted is expected and not leaked
        failed += not good_case
        print(f"{'ok' if good_case else 'FAIL'}: {name}")
    print(f"check-database-settings self-test: {'FAILED' if failed else 'OK'} ({len(cases)} cases)")
    return 1 if failed else 0


def main(argv: list[str]) -> int:
    if argv == ["--self-test"]:
        return self_test()
    if argv:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        settings = from_secret(sys.stdin.read())
    except (ValueError, AttributeError):
        # Never echo the input: it is a secret.
        print("stdin is not the JSON of a Kubernetes Secret", file=sys.stderr)
        return 1
    lines, accepted = evaluate(settings, development_defaults())
    print("\n".join(lines))
    return 0 if accepted else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
