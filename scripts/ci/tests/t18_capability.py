#!/usr/bin/env python3
"""T18's declared-gate capability check (issue #2898, part P1).

The T18 manifest's declared gate is:

  a signed-in tenant drives portfolio -> programme -> project -> work package,
  organisation -> release -> binding, procedures intake -> publish, tools call -> ledger,
  improve -> kata -> adoption, operations incident -> postmortem, and the ADM phase rail
  from the app; every destination's spec asserts empty, error, happy and one refusal; the
  V2 coverage record reports `exists` only from a real route and a present spec; no
  production screen renders a fixture

This check measures the repository evidence for those clauses offline and exits non-zero
naming every gap. It does not run a browser or compile Rust: the browser proof is `web.yml`,
and the spec assertions are the executable contract admitted there. A clause is recorded
only when the source carries the assertion; a route-stubbed action or a missing state case
is a gap, never a pass.

Clauses:
  1. coverage soundness — every destination is `exists` in docs/evidence/v2-coverage.json
     only from a real route in apps/web/src/app.rs (not a Gate view) and a present spec
     whose test references the route.
  2. no screenshot fixture — no route screen under apps/web/src/screens carries a static
     fixture binding, data-fixture attribute or included fixtures payload (the same rule as
     scripts/ci/tests/web_no_fixture.sh).
  3. four states — every destination's Playwright spec names the empty, error, happy and
     one-refusal cases in the repository's machine-readable test-title convention, the one
     scripts/ci/tests/web_four_state.sh enforces.
  4. the seven chains — the named spec carries the executable assertion that drives the
     chain against the real actions (never only a page.route stub).
  5. required T18 destinations and development surfaces — Execution is declared in §10.5;
     the #3179 development surfaces (Repository connect, Development project, Issue backlog)
     are declared in §10.5 and each has its route in apps/web/src/app.rs, its spec with all
     four state cases, and a real route+spec coverage row (#3188).
  6. required unit harnesses — the #3141, #3179 and #3180 unit harnesses exist under
     scripts/ci/tests/ and a missing one is a named gap (#3188).

Usage:
    python3 scripts/ci/tests/t18_capability.py [--root PATH]
Exit 0 when every clause holds, 1 naming each gap.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

DEFAULT_ROOT = Path(__file__).resolve().parents[3]
STATES = ("empty", "error", "happy", "refusal")

# #3188 P1 — Execution is a declared T18 surface (the route and spec already shipped in
# docs/plans/T18-real-v2-ui.md §7 W3); a deleted §10.5 row must be a named capability gap.
REQUIRED_DESTINATIONS = ("Execution",)

# #3188 P2 — the development surfaces #3179 commits to. The destination, route and spec names
# are the registry contract settled here; t18_capability requires each one and measures it
# through the §10.5 coverage and four-state checks once it lands.
DEVELOPMENT_SURFACES = (
    {
        "destination": "Repository connect",
        "route": "/repositories",
        "spec": "repositories.spec.ts",
        "issue": "#3179",
    },
    {
        "destination": "Development project",
        "route": "/development",
        "spec": "development.spec.ts",
        "issue": "#3179",
    },
    {
        "destination": "Issue backlog",
        "route": "/issues",
        "spec": "issues.spec.ts",
        "issue": "#3179",
    },
)

# #3188 P3 — the unit harnesses of the related T18 units. A missing harness is a named gap until
# the owning unit lands it.
REQUIRED_HARNESSES = (
    {"path": "scripts/ci/tests/t18_delivery_view.sh", "issue": "#3141"},
    {"path": "scripts/ci/tests/t18_development_surfaces.sh", "issue": "#3179"},
    {"path": "scripts/ci/tests/repository_scope.sh", "issue": "#3180"},
)

ROUTE = re.compile(r'path!\(\s*"([^"]+)"\s*\)')
ROUTE_VIEW = re.compile(
    r'<Route\s+path=path!\(\s*"([^"]+)"\s*\)\s+view=([A-Za-z_][A-Za-z0-9_]*)\s*/>'
)
FIXTURE = re.compile(
    r'^[ \t]*(pub[ \t]+)?(const|static)[ \t]+[A-Z0-9_]*FIXTURE'
    r'|data-fixture='
    r'|include_(str|bytes)![ \t]*\([ \t]*"[^"]*fixtures?/',
    re.MULTILINE,
)


def section(text: str, start: str, end: str) -> str:
    body = text.split(start, 1)
    if len(body) != 2:
        return ""
    return body[1].split(end, 1)[0]


def destinations_from_spec(spec_text: str) -> list[dict]:
    """The §10.5 destination table as destination/route/spec rows."""
    body = section(spec_text, "### 10.5 UI additions", "### 10.6")
    rows: list[dict] = []
    for line in body.splitlines():
        if not line.lstrip().startswith("|"):
            continue
        cells = [
            cell.strip().replace("\\|", "|")
            for cell in re.split(r"(?<!\\)\|", line.strip().strip("|"))
        ]
        if len(cells) < 5 or set(cells[0]) <= set("-: "):
            continue
        if cells[0].lower() == "destination":
            continue
        destination = cells[0].replace("*", "").strip()
        v2_part = cells[1].partition("V1:")[0]
        routes = re.findall(r"`([^`]+)`", v2_part)
        specs = re.findall(r"`([^`]+)`", cells[4])
        if not routes or not specs:
            continue
        rows.append({"destination": destination, "routes": routes, "spec": specs[0]})
    return rows


def spec_titles(text: str) -> list[str]:
    return re.findall(
        r'^\s*test(?:\.(?:skip|only|fixme))?\(\s*"([^"]+)"', text, flags=re.MULTILINE
    )


def four_state_gaps(root: Path, destinations: list[dict]) -> list[str]:
    gaps: list[str] = []
    for row in destinations:
        spec = root / "apps" / "web" / "e2e" / row["spec"]
        if not spec.is_file():
            gaps.append(f"four-state: {row['spec']} is missing (destination {row['destination']})")
            continue
        titles = spec_titles(spec.read_text(encoding="utf-8"))
        missing = [state for state in STATES if not any(f"[{state}]" in t for t in titles)]
        if missing:
            gaps.append(
                f"four-state: {row['spec']} ({row['destination']}) lacks the "
                f"{', '.join(f'[{state}]' for state in missing)} case(s) "
                "(the test-title convention web_four_state.sh enforces)"
            )
    return gaps


def fixture_hits(root: Path) -> list[str]:
    gaps: list[str] = []
    screens = root / "apps" / "web" / "src" / "screens"
    if not screens.is_dir():
        return ["no-fixture: apps/web/src/screens is missing"]
    for path in sorted(screens.rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        for match in FIXTURE.finditer(text):
            line = text.count("\n", 0, match.start()) + 1
            rel = path.relative_to(root)
            gaps.append(f"no-fixture: {rel}:{line} renders a static fixture")
    return gaps


def coverage_gaps(root: Path, destinations: list[dict]) -> list[str]:
    gaps: list[str] = []
    record = root / "docs" / "evidence" / "v2-coverage.json"
    app = root / "apps" / "web" / "src" / "app.rs"
    if not record.is_file():
        return [f"coverage: {record.relative_to(root)} is missing"]
    if not app.is_file():
        return ["coverage: apps/web/src/app.rs is missing"]
    rows = {
        row.get("id"): row
        for row in json.loads(record.read_text(encoding="utf-8")).get("rows", [])
        if row.get("kind") == "destination"
    }
    app_text = app.read_text(encoding="utf-8")
    routes = set(ROUTE.findall(app_text))
    views = {path: view for path, view in ROUTE_VIEW.findall(app_text)}
    e2e = root / "apps" / "web" / "e2e"
    specs = {
        path.name: path.read_text(encoding="utf-8")
        for path in sorted(e2e.glob("*.spec.ts"))
        if path.is_file()
    } if e2e.is_dir() else {}
    for row in destinations:
        destination = row["destination"]
        entry = rows.get(f"destination:{destination}")
        if entry is None:
            gaps.append(f"coverage: the record has no row for destination:{destination}")
            continue
        found = [path for path in row["routes"] if path in routes]
        all_routes = len(found) == len(row["routes"])
        gate_only = bool(found) and all(views.get(path, "").endswith("Gate") for path in found)
        spec_present = row["spec"] in specs
        proven = False
        if spec_present:
            text = specs[row["spec"]]
            matched = any(
                re.search(re.escape(path) + r"""(?=["'/?]|$)""", text)
                for path in row["routes"]
            )
            proven = bool(matched) and "test(" in text
        real_exists = all_routes and not gate_only and spec_present and proven
        if entry.get("verdict") != "exists" or not real_exists:
            gaps.append(
                f"coverage: destination:{destination} verdict is "
                f"{entry.get('verdict')!r} but real route+spec exists={real_exists} "
                f"(routes={all_routes}, gate={gate_only}, spec={spec_present}, proven={proven})"
            )
    return gaps


def _test_title_has(text: str, needles: tuple[str, ...]) -> bool:
    titles = spec_titles(text)
    return any(all(needle in title for needle in needles) for title in titles)


def registry_rows(spec_text: str) -> tuple[list[dict], list[str]]:
    """The §10.5 destination rows plus the required T18 work, and the declaration gaps."""
    declared = destinations_from_spec(spec_text)
    by_destination = {row["destination"]: row for row in declared}
    gaps: list[str] = []
    for name in REQUIRED_DESTINATIONS:
        if name not in by_destination:
            gaps.append(f"registry: destination {name} is not declared in docs/SPEC_V2.md §10.5")
    rows = list(declared)
    for expected in DEVELOPMENT_SURFACES:
        destination = expected["destination"]
        row = by_destination.get(destination)
        if row is None:
            gaps.append(
                f"development-surface: {destination} is not declared in docs/SPEC_V2.md §10.5 "
                f"(route '{expected['route']}', spec '{expected['spec']}', {expected['issue']})"
            )
            rows.append(
                {
                    "destination": destination,
                    "routes": [expected["route"]],
                    "spec": expected["spec"],
                }
            )
            continue
        if expected["route"] not in row["routes"] or row["spec"] != expected["spec"]:
            gaps.append(
                f"development-surface: {destination} §10.5 row must name route "
                f"'{expected['route']}' and spec '{expected['spec']}' "
                f"(found routes {row['routes']}, spec '{row['spec']}'; {expected['issue']})"
            )
    return rows, gaps


def development_surface_gaps(root: Path) -> list[str]:
    """The routes, specs and four-state cases #3179 commits to must exist by name."""
    gaps: list[str] = []
    app = root / "apps" / "web" / "src" / "app.rs"
    routes = set(ROUTE.findall(app.read_text(encoding="utf-8"))) if app.is_file() else set()
    e2e = root / "apps" / "web" / "e2e"
    for expected in DEVELOPMENT_SURFACES:
        destination = expected["destination"]
        route = expected["route"]
        spec_name = expected["spec"]
        if route not in routes:
            gaps.append(
                f"development-surface: {destination} route '{route}' is missing "
                "from apps/web/src/app.rs"
            )
        spec = e2e / spec_name
        if not spec.is_file():
            gaps.append(
                f"development-surface: {destination} spec '{spec_name}' is missing "
                "from apps/web/e2e/"
            )
            continue
        titles = spec_titles(spec.read_text(encoding="utf-8"))
        missing = [state for state in STATES if not any(f"[{state}]" in t for t in titles)]
        if missing:
            gaps.append(
                f"development-surface: {spec_name} ({destination}) lacks the "
                f"{', '.join(f'[{state}]' for state in missing)} case(s)"
            )
    return gaps


def harness_gaps(root: Path) -> list[str]:
    """The unit harnesses of the related T18 units are required evidence (#3188 P3)."""
    gaps: list[str] = []
    for expected in REQUIRED_HARNESSES:
        path = root / expected["path"]
        if not path.is_file():
            gaps.append(
                f"harness: {expected['path']} is missing "
                f"(required unit harness for {expected['issue']})"
            )
    return gaps


def flow_gaps(root: Path) -> list[str]:
    e2e = root / "apps" / "web" / "e2e"
    gaps: list[str] = []

    def read(name: str) -> str:
        path = e2e / name
        return path.read_text(encoding="utf-8") if path.is_file() else ""

    # 1. portfolio -> programme -> project -> work package.
    portfolio = read("portfolio.spec.ts")
    if "the delivery view renders L1-L4 and the work package's execution" not in spec_titles(
        portfolio
    ):
        gaps.append(
            "flow: portfolio.spec.ts does not drive the L1-L4 delivery view to the work package"
        )
    projects = read("projects.spec.ts")
    if "the Work packages tab opens a stored spec" not in spec_titles(
        projects
    ) or "work-package-spec" not in projects:
        gaps.append(
            "flow: projects.spec.ts does not open the work package's §5.8 spec from the project"
        )
    programme = read("programme.spec.ts")
    if "a created programme renders from the live read" not in spec_titles(programme):
        gaps.append("flow: programme.spec.ts does not create and read a live programme")

    # 2. organisation -> release -> binding.
    jobs = read("jobs.spec.ts")
    helpers = read("helpers.ts")
    if (
        "job_releases.publish" not in jobs
        or "createActiveBinding" not in jobs
        or "job_bindings.create" not in helpers
        or re.search(r"page\.route\([^\n]*job_(releases|bindings)\.", jobs)
    ):
        gaps.append(
            "flow: jobs.spec.ts does not drive a real release -> binding (or route-stubs it)"
        )

    # 3. procedures intake -> publish.
    procedures = read("procedures.spec.ts")
    if "procedures.ingest_process" not in procedures:
        gaps.append("flow: procedures.spec.ts does not drive SOP intake")
    happy_publish = [
        title
        for title in spec_titles(procedures)
        if "publish" in title.lower() and not re.search(r"cannot|refus", title.lower())
    ]
    if not happy_publish:
        gaps.append(
            "flow: procedures.spec.ts has no happy publish path from the app "
            "(only the unreviewed-source refusal)"
        )

    # 4. tools call -> ledger.
    execution = read("execution.spec.ts")
    if (
        "tools.call" not in execution
        or "execution-tool-calls" not in execution
        or re.search(r"page\.route\([^\n]*tools\.call", execution)
    ):
        gaps.append(
            "flow: execution.spec.ts does not drive a real tools.call and render its ledger row"
        )

    # 5. improve -> kata -> adoption.
    improve = read("improve.spec.ts")
    if "kata.adopt" not in improve:
        gaps.append("flow: improve.spec.ts does not drive kata.adopt")
    elif re.search(r"page\.route\([^\n]*kata\.adopt", improve):
        gaps.append(
            "flow: improve.spec.ts route-stubs kata.adopt; no real signed-in tenant drives "
            "kata -> adoption from the app"
        )

    # 6. operations incident -> postmortem.
    operations = read("operations.spec.ts")
    for needle in ("ops.incident", "ops.triage", "ops.mitigate", "ops.postmortem", "tab=postmortems"):
        if needle not in operations:
            gaps.append(f"flow: operations.spec.ts lacks the incident -> postmortem step {needle!r}")
            break
    for action in ("ops.incident", "ops.triage", "ops.mitigate", "ops.postmortem"):
        if re.search(r"page\.route\([^\n]*" + re.escape(action), operations):
            gaps.append(f"flow: operations.spec.ts route-stubs {action}")
            break

    # 7. ADM phase rail.
    adm = read("adm.spec.ts")
    if not adm:
        gaps.append("flow: adm.spec.ts is missing")
    else:
        titles = spec_titles(adm)
        happy_advance = [
            title
            for title in titles
            if re.search(r"advance|phase", title, flags=re.IGNORECASE)
            and not re.search(r"cannot|refus", title, flags=re.IGNORECASE)
        ]
        if not happy_advance:
            gaps.append(
                "flow: adm.spec.ts exercises only the phase-advance refusal; no successful "
                "phase advance from the app is asserted"
            )

    return gaps


def audit(root: Path) -> list[str]:
    spec_path = root / "docs" / "SPEC_V2.md"
    if not spec_path.is_file():
        return ["spec: docs/SPEC_V2.md is missing"]
    spec_text = spec_path.read_text(encoding="utf-8")
    if not destinations_from_spec(spec_text):
        return ["spec: docs/SPEC_V2.md §10.5 names no destination rows"]
    destinations, gaps = registry_rows(spec_text)
    gaps.extend(coverage_gaps(root, destinations))
    gaps.extend(fixture_hits(root))
    gaps.extend(four_state_gaps(root, destinations))
    gaps.extend(development_surface_gaps(root))
    gaps.extend(harness_gaps(root))
    gaps.extend(flow_gaps(root))
    return gaps


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=DEFAULT_ROOT)
    args = parser.parse_args(argv)
    gaps = audit(args.root.resolve())
    if gaps:
        print(f"t18_capability: {len(gaps)} gap(s); the declared gate is not discharged")
        for gap in gaps:
            print(f"FAIL  {gap}")
        return 1
    print("t18_capability: OK — the declared gate's stored-capability clauses are discharged")
    return 0


if __name__ == "__main__":
    sys.exit(main())
