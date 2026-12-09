#!/usr/bin/env python3
"""Ground every walk route in a committed Gherkin scenario.

The contract this checker enforces (conveyor#1488 P1.1):

* one `Scenario:` per route pattern in the coverage record, tagged `@route=<pattern>`;
* exactly one navigation step, `I open "{{WALK_ORIGIN}}<path>"` or `I visit` the same, whose
  path has the pattern's shape (static segments equal, a `:param` segment matches one non-empty
  segment);
* at least one positive and one negative observable assertion from the restricted executor's
  vocabulary (`apps/media/src/browser/gherkin.rs`): `I expect to see`, `the page contains`,
  `I expect the title to be`, `the title is`, `I expect the page to have a ... element`, and the
  negative `I expect not to see` / `I expect no ...`;
* every record route is covered exactly once, and no scenario names a route the record does not
  carry (an orphan), a duplicate, or a malformed feature.

`{{WALK_ORIGIN}}` is not a browser URL: the execution unit substitutes the run's target origin
before the feature is posted to `media.run_gherkin`. Keeping it in the corpus is what stops a
committed feature from pinning the deployed, Keycloak-gated host.

The executor refuses `Background:`, `Scenario Outline:`, `Examples:` and `Rule:`; this checker
refuses them too, so a scenario that grounds a route can always be executed.

Usage:
    python3 -I scripts/ci/walk-grounding-check.py --routes \
        --record walk-live:docs/evidence/walk-coverage.json
    python3 -I scripts/ci/walk-grounding-check.py --routes \
        --record docs/evidence/walk-census.json --features apps/walk/features

`--record` takes a path or `<ref>:<path>`; a ref is resolved with `git show`, trying the name, its
`refs/heads/` form and its `origin/` form. A missing ref exits 2 with the fetch command to run.

Exit status: 0 every route is grounded; 1 one or more findings; 2 the record or the corpus cannot
be read (the instrument cannot see its subject).
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ORIGIN = "{{WALK_ORIGIN}}"
FETCH_HINT = "git fetch origin refs/heads/walk-live:refs/heads/walk-live"

STEP_RE = re.compile(r"^(Given|When|Then|And|\*)\s+(.*)$")
REFUSED_PREFIXES = (
    "Background:",
    "Scenario Outline:",
    "Scenario Template:",
    "Examples:",
    "Rule:",
)
POSITIVE_PREFIXES = (
    "i expect to see ",
    "the page contains ",
    "i expect the title to be ",
    "the title is ",
    "i expect the page to have a ",
)
NEGATIVE_PREFIXES = (
    "i expect not to see ",
    "i expect no ",
)
NAVIGATION_PREFIXES = ("i open ", "i visit ")


class Failure(Exception):
    """A record or corpus that cannot be read at all (exit 2)."""


class Malformed(Exception):
    """A feature line the executor would refuse (exit 1, with file:line)."""

    def __init__(self, path: Path, line: int, message: str) -> None:
        self.path = path
        self.line = line
        self.message = message
        super().__init__(f"{path}:{line}: {message}")


# A deployment can lag the repository: a scenario for a route the live record does not yet
# carry is a note there, not a defect. The repository record stays strict.
ALLOW_ORPHANS = False

def run_git(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(["git", *args], capture_output=True, text=True, check=False)


def resolve_record(spec: str) -> dict:
    """Read the coverage record from a path or a `<ref>:<path>` git spec."""
    if ":" in spec and not Path(spec).exists():
        ref, path = spec.split(":", 1)
        candidates = [ref]
        if ref in ("walk-live", "refs/heads/walk-live"):
            candidates += [
                "refs/heads/walk-live",
                "origin/walk-live",
                "refs/remotes/origin/walk-live",
            ]
        for candidate in candidates:
            present = run_git("rev-parse", "--verify", "--quiet", f"{candidate}^{{commit}}")
            if present.returncode != 0:
                continue
            shown = run_git("show", f"{candidate}:{path}")
            if shown.returncode != 0:
                raise Failure(
                    f"cannot read {candidate}:{path}: {shown.stderr.strip() or 'git show failed'}"
                )
            try:
                return json.loads(shown.stdout)
            except json.JSONDecodeError as error:
                raise Failure(f"{candidate}:{path} is not JSON: {error}") from error
        raise Failure(f"the ref {ref!r} is not present; fetch it: {FETCH_HINT}")
    try:
        return json.loads(Path(spec).read_text(encoding="utf-8"))
    except OSError as error:
        raise Failure(f"cannot read the record {spec}: {error}") from error
    except json.JSONDecodeError as error:
        raise Failure(f"the record {spec} is not JSON: {error}") from error


def record_patterns(record: dict) -> list[str]:
    """The population the checker is judged against, or a fail-closed error."""
    routes = record.get("routes")
    if not isinstance(routes, list) or not routes:
        raise Failure("the record has no routes; the instrument cannot see its subject")
    patterns: list[str] = []
    for row in routes:
        pattern = row.get("pattern") if isinstance(row, dict) else None
        if not isinstance(pattern, str) or not pattern:
            raise Failure(f"the record carries a route without a pattern: {row!r}")
        patterns.append(pattern)
    duplicates = sorted({p for p in patterns if patterns.count(p) > 1})
    if duplicates:
        raise Failure(f"the record repeats a route pattern: {', '.join(duplicates)}")
    return patterns


def step(line: str) -> tuple[str, str] | None:
    match = STEP_RE.match(line)
    if not match:
        return None
    return match.group(1), match.group(2).strip()


def unquote(value: str) -> str:
    value = value.strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
        return value[1:-1]
    return value


def shape_matches(pattern: str, path: str) -> bool:
    """The path has the pattern's shape; a `:param` segment matches one non-empty segment."""
    want = [part for part in pattern.split("/") if part]
    have = [part for part in path.split("/") if part]
    if len(want) != len(have):
        return False
    for expected, actual in zip(want, have):
        if expected.startswith(":"):
            if actual == "":
                return False
        elif expected != actual:
            return False
    return True


def parse_feature(path: Path) -> list[dict]:
    """Parse one feature file into scenarios, refusing what the executor refuses."""
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError as error:
        raise Failure(f"cannot read {path}: {error}") from error

    feature: str | None = None
    scenarios: list[dict] = []
    pending: list[tuple[str, int]] = []
    current: dict | None = None

    def close() -> None:
        nonlocal current
        if current is not None:
            scenarios.append(current)
            current = None

    for number, raw in enumerate(lines, 1):
        line = raw.strip()
        if not line:
            pending = []
            continue
        if line.startswith("#"):
            continue
        if line.startswith("@"):
            # A tag line follows the previous scenario's steps and opens the tag block for the
            # next one; Gherkin tags never sit between a scenario's steps.
            close()
            pending.extend((token, number) for token in line.split() if token.startswith("@"))
            continue
        if line.startswith("Feature:"):
            if feature is not None:
                raise Malformed(path, number, "a second Feature: line")
            feature = line[len("Feature:") :].strip()
            if not feature:
                raise Malformed(path, number, "a Feature: line needs a name")
            pending = []
            continue
        if line.startswith("Scenario:"):
            if feature is None:
                raise Malformed(path, number, "a Scenario: before the Feature:")
            close()
            current = {
                "name": line[len("Scenario:") :].strip(),
                "line": number,
                "tags": pending,
                "steps": [],
            }
            pending = []
            continue
        refused = next((prefix for prefix in REFUSED_PREFIXES if line.startswith(prefix)), None)
        if refused is not None:
            raise Malformed(
                path,
                number,
                f"{refused[:-1]} is refused by the executor; write a flat Scenario:",
            )
        matched = step(line)
        if matched is None:
            raise Malformed(path, number, f"unsupported Gherkin line: {line!r}")
        if current is None:
            raise Malformed(path, number, "a step outside a Scenario:")
        current["steps"].append((matched[0], matched[1], number))

    close()
    if pending:
        raise Malformed(path, pending[-1][1], "a tag without a Scenario:")
    if feature is None:
        raise Malformed(path, 1, "no Feature: line")
    if not scenarios:
        raise Malformed(path, 1, "the Feature: has no Scenario:")
    return scenarios


def check_scenario(path: Path, scenario: dict, patterns: list[str], findings: list[str]) -> str | None:
    """Check one scenario; return its route key when it is well-formed enough to cross-check."""
    where = f"{path}:{scenario['line']}"
    routes = [(token, line) for token, line in scenario["tags"] if token.startswith("@route=")]
    if not routes:
        findings.append(f"{where}: scenario {scenario['name']!r} carries no @route=<pattern> tag")
        return None
    if len(routes) > 1:
        findings.append(f"{where}: scenario {scenario['name']!r} carries {len(routes)} @route tags")
        return None
    route = routes[0][0][len("@route=") :]
    if not route:
        findings.append(f"{where}: the @route= tag is empty")
        return None
    if not scenario["steps"]:
        findings.append(f"{where}: scenario {route!r} has no steps")
        return None

    navigation = [
        (text, line)
        for _keyword, text, line in scenario["steps"]
        if text.lower().startswith(NAVIGATION_PREFIXES)
    ]
    if len(navigation) != 1:
        findings.append(
            f"{where}: scenario {route!r} must carry exactly one I open/I visit step, found {len(navigation)}"
        )
        return route
    target = unquote(navigation[0][0].split(" ", 2)[2])
    if not target.startswith(ORIGIN):
        findings.append(
            f"{where}: scenario {route!r} opens {target!r}; the navigation URL must start with {ORIGIN}"
        )
        return route
    path_part = target[len(ORIGIN) :]
    if not path_part.startswith("/"):
        findings.append(
            f"{where}: scenario {route!r} opens {target!r}; {ORIGIN} must be followed by an absolute path"
        )
        return route
    if not shape_matches(route, path_part):
        findings.append(
            f"{where}: scenario {route!r}: the navigation path {path_part!r} does not match the pattern"
        )

    lowered = [text.lower() for _keyword, text, _line in scenario["steps"]]
    positive = any(text.startswith(POSITIVE_PREFIXES) for text in lowered)
    negative = any(text.startswith(NEGATIVE_PREFIXES) for text in lowered)
    if not positive or not negative:
        findings.append(
            f"{where}: scenario {route!r} has no observable outcome (positive={positive}, negative={negative})"
        )
    if route not in patterns:
        message = f"{where}: orphan @route={route} — the record does not carry that route"
        if ALLOW_ORPHANS:
            print(f"note: {message}")
        else:
            findings.append(message)
    return route


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Ground every walk route in a committed Gherkin scenario."
    )
    parser.add_argument("--routes", action="store_true", help="check the route population")
    parser.add_argument("--record", required=True, help="coverage record path or <ref>:<path>")
    parser.add_argument(
        "--features",
        default="apps/walk/features",
        help="feature directory (default: apps/walk/features)",
    )
    parser.add_argument("--json", action="store_true", help="machine-readable output")
    parser.add_argument(
        "--allow-orphans",
        action="store_true",
        help="print a scenario for a route outside the record as a note, not a finding",
    )
    args = parser.parse_args(argv)
    global ALLOW_ORPHANS
    ALLOW_ORPHANS = args.allow_orphans

    if not args.routes:
        parser.error("--routes is required (the only mode this checker implements)")

    try:
        record = resolve_record(args.record)
        patterns = record_patterns(record)
    except Failure as error:
        print(f"walk-grounding: {error}", file=sys.stderr)
        return 2

    directory = Path(args.features)
    if not directory.is_dir():
        print(f"walk-grounding: the feature directory {directory} does not exist", file=sys.stderr)
        return 2
    files = sorted(directory.glob("*.feature"))
    if not files:
        print(f"walk-grounding: no .feature files under {directory}", file=sys.stderr)
        return 2

    findings: list[str] = []
    seen: dict[str, str] = {}
    scenarios_total = 0
    for path in files:
        try:
            scenarios = parse_feature(path)
        except Malformed as error:
            findings.append(f"{error.path}:{error.line}: {error.message}")
            continue
        for scenario in scenarios:
            scenarios_total += 1
            route = check_scenario(path, scenario, patterns, findings)
            if route is None:
                continue
            where = f"{path}:{scenario['line']}"
            if route in seen:
                findings.append(
                    f"duplicate @route={route} at {where} and {seen[route]}"
                )
            else:
                seen[route] = where

    for pattern in patterns:
        if pattern not in seen:
            findings.append(f"unmapped route {pattern}: no scenario carries @route={pattern}")

    result = {
        "routes_total": len(patterns),
        "scenarios_total": scenarios_total,
        "grounded": len(seen),
        "findings": findings,
    }
    if args.json:
        print(json.dumps(result, indent=2))
    elif findings:
        for finding in findings:
            print(f"walk-grounding: {finding}", file=sys.stderr)
    else:
        print(
            f"walk-grounding: {len(patterns)} routes grounded across {len(files)} feature "
            f"files ({scenarios_total} scenarios); 0 unmapped"
        )
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
