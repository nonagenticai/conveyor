#!/usr/bin/env python3
"""Would a deployed server accept these database settings? (CON-07, conveyor#4074)

`Config::database_url_for` (crates/api/src/config.rs) refuses to start `serve` and `worker` when a
database URL is missing or still the development default, when the URLs name different databases,
or when the runtime or listen URL uses the migration role. This answers the same question BEFORE a
rollout, from the settings themselves, and never prints a URL, host, database, role or password:
only equal / different / yes / no.

The self-test reads crates/api/tests/fixtures/database_settings_cases.json. The server's own test
(crates/api/tests/database_ownership.rs) reads the same file, so the two agree
on every case listed there. A URL of another shape may still get another answer from the server,
whose parsers are sqlx and the Rust `url` crate.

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
import ipaddress
import json
import re
import sys
from pathlib import Path
from urllib.parse import parse_qsl, unquote, urlsplit

API = Path(__file__).resolve().parent.parent / "crates" / "api"
CONFIG = API / "src" / "config.rs"
CASES = API / "tests" / "fixtures" / "database_settings_cases.json"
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


SSL_MODES = ("disable", "allow", "prefer", "require", "verify-ca", "verify-full")


def number(text: str, limit: int) -> None:
    """An unsigned integer as Rust parses one: ASCII digits, an optional plus, no overflow."""
    if not re.fullmatch(r"\+?[0-9]+", text) or int(text) > limit:
        raise ValueError("not a number in range")


def address(text: str) -> None:
    """An IP address as Rust parses one: without the interface that Python allows after a `%`."""
    if "%" in text:
        raise ValueError("an address with an interface")
    ipaddress.ip_address(text)


def check_authority(netloc: str) -> None:
    """Refuse the hosts that the `url` crate refuses."""
    host = netloc.rpartition("@")[2]
    if host.startswith("["):
        address(host[1:].partition("]")[0])
    elif re.search(r"[\x00 <>\[\\\]^|]", host):
        raise ValueError("a character that no host has")
    elif netloc and not host.partition(":")[0]:
        # `?host=` does not help: a role or a port without a host is no URL.
        raise ValueError("a role or a port without a host")


def check_parameters(pairs: list[tuple[str, str]]) -> None:
    """Refuse the values that make sqlx refuse the whole URL."""
    for key, value in pairs:
        if key in ("sslmode", "ssl-mode") and value.lower() not in SSL_MODES:
            raise ValueError("unknown ssl mode")
        if key == "port":
            number(value, 2**16 - 1)
        if key == "statement-cache-capacity":
            number(value, 2**64 - 1)
        if key == "hostaddr":
            address(value)


def identity(url: str) -> dict[str, str | None] | None:
    """Host, database and role the way sqlx reads them: query parameters win over the URL."""
    try:
        parts = urlsplit(url.strip())
        if parts.scheme not in ("postgres", "postgresql"):
            return None
        check_authority(parts.netloc)
        # Not used, but sqlx refuses a password that does not decode.
        unquote(parts.password or "", errors="strict")
        # A blank value counts: `?dbname=` replaces the database in the path with nothing.
        pairs = parse_qsl(parts.query, keep_blank_values=True)
        check_parameters(pairs)
        query = dict(pairs)
        host = query.get("host", unquote(parts.hostname or ""))
        port = int(query.get("port", parts.port or 5432))
        database = query.get("dbname", unquote(parts.path.lstrip("/"), errors="strict"))
        role = query.get("user", unquote(parts.username or "", errors="strict"))
    except ValueError:
        return None
    return {
        "host": f"{host}:{port}" if host else None,
        "database": database or None,
        "role": role or None,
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
        default = url.strip() == defaults[variable]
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
    shared = json.loads(CASES.read_text(encoding="utf-8"))
    # Everything a report may not repeat: each part of the shared URLs.
    words = ("app@", "caf", "eth0", "owner", "pooler", "primary", "billing", "conveyor", "://")
    failed = 0
    for case in shared["cases"]:
        settings = {
            variable: url.replace("<default>", defaults[variable])
            for variable, url in {**shared["settings"], **case["change"]}.items()
            if url is not None
        }
        encoded = {k: base64.b64encode(v.encode()).decode() for k, v in settings.items()}
        lines, accepted = evaluate(from_secret(json.dumps({"data": encoded})), defaults)
        leaked = [word for word in words if word in "\n".join(lines)]
        passed = accepted is case["accepted"] and not leaked
        failed += not passed
        print(f"{'ok' if passed else 'FAIL'}: {case['name']}")
    total = len(shared["cases"])
    print(f"check-database-settings self-test: {'FAILED' if failed else 'OK'} ({total} cases)")
    return 1 if failed or not total else 0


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
