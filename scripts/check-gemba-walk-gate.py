#!/usr/bin/env python3
"""The GEMBA-WALK completeness gate as a clause-bound executable instrument.

``acceptance/programme/GEMBA-WALK.toml`` declares the project's gate in six clauses.
The executable proof is distributed across the walk's offline checks (the route/action
grounding gates, the parity instrument, the building-map check) and the named tests in the
walk's Playwright and node suites.  This script binds every clause to the existing named
checks and tests that prove it and refuses a clause that maps to nothing or a named test
that no longer exists.

Modes:
  --self-test  assert every declared clause is mapped and every named check/test exists
               (dependency-free; no cargo, no browser, no server)

A script path maps to an executable check; ``<file>::<test title>`` maps to a named test in
a Playwright (``*.spec.ts``) or node (``*.test.js``) file.  The manifest gate text is read
at run time and compared with the mapping, so a changed gate cannot silently keep an
old clause set.
"""

from __future__ import annotations

import argparse
import ast
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "GEMBA-WALK.toml"

#: The declared gate's clauses (exactly as acceptance/programme/GEMBA-WALK.toml carries them),
#: each mapped to the existing executable checks and named tests that discharge it.
CLAUSES: dict[str, tuple[str, ...]] = {
    "every §10.5 destination and every retained V1 route has a walk route and a Playwright spec asserting empty, error, happy and one refusal or write": (
        "scripts/ci/tests/walk_coverage.sh",
        "scripts/ci/tests/walk_grounding.sh",
        "apps/walk/e2e/deployed/full-matrix.spec.ts",
        "apps/walk/e2e/portfolio/portfolio.spec.ts::the Portfolio read renders with its empty or populated state",
        "apps/walk/e2e/portfolio/portfolio.spec.ts::a create carries Idempotency-Key, refetches, and a duplicate is refused verbatim",
        "apps/walk/e2e/v1/board.spec.ts::the index renders each project with its boards and the project types",
        "apps/walk/e2e/v1/board.spec.ts::the empty project list is the app's own message",
        "apps/walk/e2e/v1/board.spec.ts::a read failure is the problem panel",
        "apps/walk/e2e/v1/board.spec.ts::a refused create is the server's own words",
        "apps/walk/e2e/shell/refusal.spec.ts::a refused action shows the server's field detail",
    ),
    "every action in the frozen census is reachable and schema-rendered": (
        "scripts/ci/tests/walk_coverage.sh",
        "scripts/ci/tests/walk_grounding.sh",
        "apps/walk/src/forms/schema.test.js::required, enum, number and JSON fields are typed",
        "apps/walk/src/forms/schema.test.js::an optional field's null union stays its value type, not JSON",
        "apps/walk/src/forms/schema.test.js::a schema without object properties yields no fields",
        "apps/walk/src/api/idempotency.test.js::a non-idempotent action that is not named create needs a key",
        "apps/walk/src/api/idempotency.test.js::an idempotent action needs none",
        "apps/walk/src/destinations/approvals.test.js::a request-only principal sees the write and the named missing read",
        "apps/walk/src/destinations/approvals.test.js::no action is the honest planned gate",
        "apps/walk/src/destinations/improve.test.js::no action is the honest planned gate",
        "apps/walk/src/router/registry.test.js::the registry composes core first, then the wings, with unique walk patterns",
    ),
    "the named write flows round-trip with the correct headers": (
        "apps/walk/e2e/portfolio/portfolio.spec.ts::a create carries Idempotency-Key, refetches, and a duplicate is refused verbatim",
        "apps/walk/e2e/portfolio/portfolio.spec.ts::an update carries If-Match and refetches the new name",
        "apps/walk/e2e/v1/board.spec.ts::projects.create is a schema sheet carrying an Idempotency-Key",
        "apps/walk/e2e/v1/cockpit.spec.ts::cards.update carries the card's version as If-Match",
        "apps/walk/e2e/v1/cockpit.spec.ts::runs.create carries an Idempotency-Key",
        "apps/walk/e2e/v1/cockpit.spec.ts::approvals.decide is status-guarded and carries no If-Match",
        "apps/walk/e2e/portfolio-organisation/organisation.spec.ts::a department write carries Idempotency-Key and refetches",
        "apps/walk/e2e/portfolio-organisation/plan.spec.ts::the board renders its lanes and cards, and a move carries If-Match",
        "apps/walk/e2e/portfolio-organisation/tools.spec.ts::a grant retire carries the row's version as If-Match",
        "apps/walk/e2e/procedures-governance/models.spec.ts::publish and generate carry the headers and ids the handlers require",
        "apps/walk/e2e/procedures-governance/models.spec.ts::an edit carries the row's version as If-Match",
        "apps/walk/e2e/procedures-governance/procedures.spec.ts::a draft edit carries the row's lock version as If-Match",
        "apps/walk/e2e/procedures-governance/process-map.spec.ts::a draft edit carries the row's lock version as If-Match",
        "apps/walk/e2e/procedures-governance/processes.spec.ts::a draft edit carries the row's lock version as If-Match",
        "apps/walk/e2e/procedures-governance/requirements.spec.ts::an edit carries the row's version as If-Match",
        "apps/walk/src/api/idempotency.test.js::a non-idempotent action that is not named create needs a key",
        "apps/walk/src/api/idempotency.test.js::an idempotent action needs none",
        "apps/walk/src/shell/write-outcome.test.js::a write and its refresh report plain success",
        "apps/walk/src/shell/write-outcome.test.js::a failed refresh is reported as an error, never as success",
    ),
    "the parity instrument is green with no expired exemption": (
        "scripts/ci/tests/walk_coverage.sh",
        "scripts/ci/tests/walk_grounding.sh",
        "scripts/ci/tests/walk_gate_decision.sh",
        "scripts/ci/walk-gate-decision.sh",
    ),
    "accessibility and performance budgets are met": (
        "apps/walk/e2e/a11y/keyboard.spec.ts::the skip link and the room sheet are a keyboard path with focus return",
        "apps/walk/e2e/a11y/keyboard.spec.ts::the advertised Ctrl/Cmd+K opens the Palette, and a field keeps its keystrokes",
        "apps/walk/e2e/a11y/keyboard.spec.ts::world keys stay out of a focused field",
        "apps/walk/e2e/a11y/keyboard.spec.ts::a not-live wall is readable text, not a disabled control",
        "apps/walk/e2e/a11y/layout.spec.ts::the canvas is an image and is not in the tab order",
        "apps/walk/e2e/a11y/layout.spec.ts::the palette is reachable by keyboard and closes on Escape",
        "apps/walk/e2e/a11y/layout.spec.ts::at 390 px there is no horizontal scroll and the controls meet 44 px",
        "apps/walk/e2e/a11y/layout.spec.ts::at 200 % zoom there is no horizontal scroll",
        "apps/walk/e2e/a11y/layout.spec.ts::ink on paper meets WCAG 2.2 AA",
        "apps/walk/e2e/deployed/perf.spec.ts::the shell and entrance stay within 250 KB gzip",
        "apps/walk/e2e/deployed/perf.spec.ts::no frame over 50 ms after the first two",
        "apps/walk/e2e/deployed/perf.spec.ts::a five-minute soak stays within 1.5x the first-load heap",
    ),
    "the building map assigns every census route a home room": (
        "scripts/ci/tests/walk_coverage.sh",
        "apps/walk/src/world/index.test.js::the engine config carries the building the module embeds",
        "apps/walk/src/world/index.test.js::the engine config carries the seed and the census rows",
    ),
}

#: Named tests are quoted strings in the modern JS/TS test APIs (`test("...", ...)`).
TEST_DECL = re.compile(
    r'(?m)^\s*test(?:\.(?:skip|only|fixme))?\(\s*'
    r'(?:"((?:[^"\\]|\\.)*)"|\'((?:[^\'\\]|\\.)*)\'|`((?:[^`\\]|\\.)*)`)'
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def _decode_js_string(raw: str) -> str:
    """Decode the common escapes in a JS string literal; titles here are plain text."""
    if "\\" not in raw:
        return raw
    # ast.literal_eval understands JSON-compatible backslash escapes for a quoted literal.
    try:
        value = ast.literal_eval('"' + raw.replace('"', '\\"') + '"')
        if isinstance(value, str):
            return value
    except (SyntaxError, ValueError):
        pass
    return raw.replace('\\"', '"').replace("\\'", "'").replace("\\\\", "\\")


def defined_tests(path: Path) -> set[str]:
    """Every literal test title declared in a Playwright or node test file."""
    titles: set[str] = set()
    for match in TEST_DECL.finditer(read_text(path)):
        raw = next(group for group in match.groups() if group is not None)
        titles.add(_decode_js_string(raw))
    return titles


def declared_clauses(manifest: Path) -> list[str]:
    data = tomllib.loads(read_text(manifest))
    gate = str(data.get("project", {}).get("gate") or "")
    return [part.strip() for part in gate.split(";") if part.strip()]


def verify_mapping(
    root: Path,
    clauses: dict[str, tuple[str, ...]],
    declared: list[str],
) -> list[str]:
    """Every declared clause mapped, every named check/test present, no duplicate in a clause."""
    problems: list[str] = []
    if list(clauses) != declared:
        missing = [clause for clause in declared if clause not in clauses]
        extra = [clause for clause in clauses if clause not in declared]
        if missing:
            problems.append("unmapped clause(s): " + "; ".join(missing))
        if extra:
            problems.append("clause(s) not in the manifest gate: " + "; ".join(extra))
        if not missing and not extra:
            problems.append("the clause order differs from the manifest gate")
    cache: dict[Path, set[str]] = {}
    for clause, refs in clauses.items():
        if not refs:
            problems.append(f"clause {clause!r} maps to no test or check")
            continue
        seen: set[str] = set()
        for ref in refs:
            if ref in seen:
                problems.append(f"duplicate mapping {ref!r} in clause {clause!r}")
                continue
            seen.add(ref)
            if "::" in ref:
                file_part, title = ref.split("::", 1)
                path = root / file_part
                if not path.is_file():
                    problems.append(
                        f"{ref}: {file_part} is not present in {root}"
                    )
                    continue
                if path not in cache:
                    cache[path] = defined_tests(path)
                if title not in cache[path]:
                    problems.append(f"{ref}: test {title!r} is not declared in {file_part}")
            else:
                path = root / ref
                if not path.is_file():
                    problems.append(f"{ref}: executable check is missing in {root}")
    return problems


def self_test(root: Path = ROOT) -> int:
    manifest = root / "acceptance" / "programme" / "GEMBA-WALK.toml"
    if not manifest.is_file():
        print(f"gemba-walk-gate: {manifest} is missing", file=sys.stderr)
        return 1
    try:
        declared = declared_clauses(manifest)
    except (OSError, tomllib.TOMLDecodeError) as error:
        print(f"gemba-walk-gate: cannot read {manifest}: {error}", file=sys.stderr)
        return 1
    problems = verify_mapping(root, CLAUSES, declared)
    if problems:
        for problem in problems:
            print(f"gemba-walk-gate: {problem}", file=sys.stderr)
        return 1
    total = sum(len(refs) for refs in CLAUSES.values())
    print(f"gemba-walk-gate: {len(CLAUSES)} clauses and {total} named checks/tests are mapped")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the clause mapping")
    parser.add_argument(
        "--root",
        type=Path,
        default=ROOT,
        help="repository root for a fixture (default: this checkout)",
    )
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test(args.root)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
