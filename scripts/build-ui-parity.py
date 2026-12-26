#!/usr/bin/env python3
"""The UI parity ledger — the studio and the Gemba Walk measured against the console.

WHY THIS FILE EXISTS
--------------------
`scripts/build-v2-coverage.py` checks that a destination's route, table and action exist;
`scripts/build-walk-coverage.py` checks the walk against the frozen census. Neither answers the
owner's question: *which studio page, workbench flow or walk read is the console missing?* This
script reads the design mock (`docs/design/v2.js` pages, `docs/design/learning.js` workbench
tabs), the walk's own screen registry (`crates/walk-game/data/screens.json`), the frozen census
(`docs/evidence/walk-census.json`) and the console sources (`apps/web/src/app.rs`, the screen
modules, the Playwright specs), and emits one row per surface with a verdict:

  live            the console renders the surface and a spec covers it
  partial         the surface exists but a named piece is missing
  absent          the console has no surface for it
  backend-absent  the mock names a read no action or table provides
  pack-only       the surface is the public design pack's, not a console destination
  exempt          a walk read is reached on another console screen or has a recorded reason
                  (the same reasons as `scripts/ci/tests/walk_read_parity.sh`, issue #2673)

Every non-live row outside `pack-only`/`exempt` names the owning issue; `--check` refuses an
unowned gap. The owner map is `UNITS` below — the issue numbers are the live queue, updated
when a unit lands.

Deterministic: no clock, no network, sorted rows. `--print` shows the ledger.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(os.environ.get("UI_PARITY_ROOT", str(Path(__file__).resolve().parents[1]))).resolve()
SCHEMA = "ui-parity/v1"

# The owning issues of the gaps this ledger finds. Updated when a unit lands or a new gap is
# filed; `--check` resolves each against the live issue state (or an --open-issues file).
UNITS = {
    "public-registers": 2668,
    "building-directory": 2669,
    "knowledge-workbench": 2670,
    "scope-page": 2672,
    "walk-read-parity": 2673,
    "knowledge-read-models": 2671,
}

# Every studio page (a key of `pages` in docs/design/v2.js) mapped to the console surface that
# carries it. `tab` is the `?tab=` value a tabbed surface uses; `static` marks a page whose
# content is a study, not a tenant read. `pack_only` marks a page that is the design pack's
# material and not a console destination (the mock's own banner says so).
SURFACES = {
    "portfolio": {"title": "Portfolio", "route": "/portfolio", "tab": "overview"},
    "risk": {"title": "Risk", "route": "/risks"},
    "governance": {"title": "Governance & compliance", "route": "/governance"},
    "delivery": {"title": "Delivery", "route": "/portfolio", "tab": "delivery"},
    "programme": {"title": "Programme definition", "route": "/programme"},
    "adm": {"title": "Architecture capability", "route": "/design/adm"},
    "plan": {"title": "Plan & WBS", "route": "/plan"},
    "validation": {"title": "Validation", "route": "/validation"},
    "proofs": {"title": "Proofs", "route": "/proofs"},
    "standards": {
        "title": "Standards",
        "route": "/documents",
        "tab": "standards",
        "gap": "public-registers",
    },
    "projects": {"title": "Projects", "route": "/projects"},
    "outputs": {"title": "Outputs", "route": "/outputs"},
    "contribute": {
        "title": "Contribute",
        "route": "/plan",
        "tab": "contribute",
        "gap": "public-registers",
    },
    "organisation": {"title": "Organisation", "route": "/organisation"},
    "jobs": {"title": "Jobs", "route": "/jobs"},
    "procedures": {"title": "Procedures", "route": "/procedures"},
    "authoring": {"title": "Authoring", "route": "/authoring"},
    "improve": {"title": "Improve", "route": "/improve"},
    "operations": {"title": "Operations", "route": "/operations"},
    "toolkits": {"title": "Tools", "route": "/tools"},
    "metering": {"title": "Metering", "route": "/metering"},
    "meetings": {"title": "Meetings", "route": "/meetings"},
    "architecture": {"title": "System architecture", "route": "/architecture"},
    "scope": {
        "title": "Capability scope",
        "route": "/programme",
        "tab": "scope",
    },
    "documents": {"title": "Documents", "route": "/documents"},
    "control": {
        "title": "Build control",
        "route": "/validation",
        "tab": "control",
        "gap": "public-registers",
    },
    "overview": {"title": "Overview (Today)", "route": "/"},
    "jobtypes": {"title": "Agent job types (legacy)", "route": "/jobs", "legacy": True},
    "improvement": {"title": "Improvement campaigns (legacy)", "route": "/improve", "legacy": True},
    "tools": {"title": "Coding action catalogue (legacy)", "route": "/tools", "legacy": True},
    "constraints": {"title": "Flow constraints (study)", "pack_only": True},
    "knowledge": {"title": "Knowledge and memory", "route": "/knowledge"},
    "agents": {"title": "Agents", "route": "/agents"},
    "execution": {"title": "Execution room", "route": "/execution"},
}

# The knowledge-and-memory workbench flows (STUDIO-SPEC "Knowledge and memory workbench").
# `actions` are the read/write action names the flow needs; the ledger compares them to the
# served registry, so a flow whose reads do not exist is `backend-absent`, never silently green.
WORKBENCH = [
    {
        "id": "effective-configuration",
        "title": "Effective configuration",
        "route": "/knowledge",
        "actions": ["job_releases.list", "job_catalogue.list", "departments.list"],
    },
    {
        "id": "sources-retrieval",
        "title": "Sources and retrieval",
        "route": "/knowledge/sources",
        "actions": ["knowledge.query", "authoring.assets", "retrieval.query"],
    },
    {
        "id": "memory",
        "title": "Memory records and lessons",
        "route": "/knowledge/memory",
        "actions": ["memory.recall", "lessons.list", "lessons.propose", "lessons.review", "lessons.promote"],
    },
    {
        "id": "explain-context",
        "title": "Explain context",
        "route": "/knowledge",
        "actions": ["runs.context_get"],
        "gap": "knowledge-read-models",
    },
    {
        "id": "evaluation",
        "title": "Object evaluation",
        "route": "/evals",
        "actions": ["evals.list", "eval_cases.list"],
    },
    {
        "id": "review-release",
        "title": "Review and release",
        "route": "/approvals",
        "actions": ["approvals.list", "review.inbox"],
    },
]

# Game features the console is the accessible equivalent of (GEMBA-WALK-SPEC §2 and §4). The
# check is the source marker the console carries for the feature.
GAME_FEATURES = [
    {
        "id": "building-directory",
        "title": "Building / floor directory",
        "marker": "const BUILDING:",
        "file": "apps/web/src/status.rs",
        "gap": "building-directory",
    },
    {
        "id": "game-link",
        "title": "Gemba Walk link",
        "marker": "game_url",
        "file": "apps/web/src/app.rs",
        "gap": "building-directory",
    },
    {
        "id": "andon-cord",
        "title": "Andon cord state in the shell",
        "marker": "andon.state",
        "file": "apps/web/src/status.rs",
    },
    {
        "id": "queues",
        "title": "Approval and meeting queues in the shell",
        "marker": "approvals.list",
        "file": "apps/web/src/status.rs",
    },
]


def read(path: str) -> str:
    target = ROOT / path
    return target.read_text() if target.exists() else ""


def line_of(text: str, needle: str) -> str:
    for number, line in enumerate(text.splitlines(), 1):
        if needle in line:
            return f"{number}"
    return "?"


def mock_pages() -> list[str]:
    """The keys of `const pages = {` in v2.js, in declaration order."""
    lines = read("docs/design/v2.js").splitlines()
    start = next(i for i, line in enumerate(lines) if line.strip() == "const pages = {")
    keys: list[str] = []
    for line in lines[start + 1 :]:
        if line.startswith("  };"):
            break
        match = re.match(r"^    ([a-zA-Z][a-zA-Z0-9_]*)\s*[:,]", line)
        if match:
            keys.append(match.group(1))
    return keys


def app_routes(text: str) -> dict[str, str]:
    """route pattern -> view component name, from app.rs."""
    return dict(re.findall(r'<Route\s+path=path!\("([^"]+)"\)\s+view=([A-Za-z0-9_]+)', text))


def screens() -> dict[str, list[str]]:
    """component name -> screens modules defining it."""
    found: dict[str, list[str]] = {}
    for path in sorted((ROOT / "apps/web/src").rglob("*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        if "/screens" not in rel:
            continue
        for name in re.findall(r"pub fn ([A-Za-z0-9_]+)\s*\(", path.read_text()):
            found.setdefault(name, []).append(rel)
    return found


def screen_text(files: list[str]) -> str:
    """A component's files plus the screens modules they import one hop (issue #2673)."""
    seen = list(files)
    joined = "\n".join(read(path) for path in seen)
    for module in sorted(set(re.findall(r"use crate::screens::([a-z0-9_]+)::", joined))):
        target = f"apps/web/src/screens/{module}.rs"
        if target not in seen and (ROOT / target).exists():
            seen.append(target)
    return "\n".join(read(path) for path in seen)


# The walk-read parity reasons recorded by issue #2673 (`walk_read_parity.sh`): a walk read
# reached on another console screen, or a route that is a redirect/duplicate. A row is never
# exempt without a reason.
WALK_EXEMPT = {
    ("/evals/improvement", "coach.list"):
        "the console's /improve screen renders coach.list; /evals/improvement is the benchmark hillclimb screen",
    ("/evals/improvement", "lessons.list"):
        "the console's /improve screen renders lessons.list; /evals/improvement is the benchmark hillclimb screen",
    ("/settings/inference", "approval_policies.list"):
        "/settings/inference redirects to /settings/services; approval_policies.list is read on /organisation and /approvals",
    ("/knowledge", "capabilities.list"):
        "the Sources & retrieval screen (sources.rs) reads capabilities.list; /knowledge mounts it in the #2670 workbench",
    ("/architecture", "architecture.profile_get"):
        "the game's Architecture wall reads architecture.profile_get for the phase overview (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.board_list"):
        "the game's Architecture wall reads architecture.board_list for the board decisions (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.contracts_list"):
        "the game's Architecture wall reads architecture.contracts_list for the delivery contracts (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.artifacts_list"):
        "the game's Architecture wall reads architecture.artifacts_list for the artefact register (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.repository_search"):
        "the game's Architecture wall reads architecture.repository_search for the artefact repository search (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.waivers_list"):
        "the game's Architecture wall reads architecture.waivers_list for the waivers register (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "architecture.reviews_list"):
        "the game's Architecture wall reads architecture.reviews_list for the architecture reviews (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "positions.chart"):
        "the game's Architecture wall reads positions.chart for the organisation context (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/architecture", "departments.list"):
        "the game's Architecture wall reads departments.list for the organisation context (BGG.18-19, #3665); the console SystemArchitectureScreen reads only models and model views",
    ("/design/adm", "architecture.waivers_list"):
        "the game's Architecture wall reads architecture.waivers_list for the waivers register (BGG.18, #3665); the console ArchitectureScreen has no waivers register",
    ("/design/adm", "architecture.reviews_list"):
        "the game's Architecture wall reads architecture.reviews_list for the architecture reviews (BGG.18, #3665); the console ArchitectureScreen has no reviews register",
    ("/design/adm", "positions.chart"):
        "the game's Architecture wall reads positions.chart for the organisation context (BGG.18, #3665); the console ArchitectureScreen has no organisation section",
    ("/design/adm", "departments.list"):
        "the game's Architecture wall reads departments.list for the organisation context (BGG.18, #3665); the console ArchitectureScreen has no organisation section",
    ("/board/:board_id", "boards.get"):
        "the game's Board flow panel reads boards.get lanes (wip_limit, card_count); the console BoardScreen reads the same lanes through GET /api/boards/:id",
    ("/board/:board_id", "metrics.flow"):
        "the game's Board flow summary reads metrics.flow; the console board screen has no flow panel",
    ("/board/:board_id", "coach.list"):
        "the game's Board flow panel reads the board's coach queue items; the console coach queue lives on /improve",
    ("/board/:board_id", "messages.list"):
        "the game's Board flow panel reads the board's collaboration threads; the console messages.list lives on the meetings screen",
    ("/portfolio", "value_stream_budgets.list"):
        "the game's Portfolio dashboard reads value_stream_budgets.list for the budget and capacity section; the console PortfolioScreen has no budget panel",
    ("/portfolio", "stakeholders.list"):
        "the game's Portfolio dashboard reads the tenant stakeholders list; the console PortfolioScreen has no stakeholder panel",
    ("/portfolio", "metrics.flow"):
        "the game's Portfolio dashboard reads metrics.flow for the flow and capacity section; the console PortfolioScreen has no flow panel",
    ("/portfolio/:programme_id", "programmes.stream_list"):
        "the game's Programme dashboard reads the programme's streams; the console PortfolioScreen names no stream read",
    ("/portfolio/:programme_id", "stakeholders.list"):
        "the game's Programme dashboard reads stakeholders.list for the stakeholders section; the console PortfolioScreen has no stakeholder panel",
    ("/meetings", "decisions.list"):
        "the game's Council view reads decisions.list for the governance decision records (BGG.25, #3675); the console MeetingsScreen reads only meetings.* and messages.*",
    ("/meetings", "ladder.list"):
        "the game's Council view reads ladder.list for the ladder decision records (BGG.25, #3675); the console MeetingsScreen reads only meetings.* and messages.*",
    ("/meetings", "governed_assets.list"):
        "the game's Council view reads governed_assets.list (kind=minutes) for the published minutes (BGG.25, #3675); the console MeetingsScreen reads only meetings.* and messages.*",
    ("/projects/:project_id", "baselines.list"):
        "the game's Project wall reads baselines.list for the delivery timeline; the console ProjectWorkspace has no baselines panel",
    ("/projects/:project_id", "positions.chart"):
        "the game's Project wall reads the project-scoped positions.chart for the organisation section; the console ProjectWorkspace names no organisation chart",
    ("/projects/:project_id", "raci.matrix"):
        "the game's Project wall reads the project-scoped raci.matrix for the organisation section; the console ProjectWorkspace names no RACI matrix",
    ("/operations", "runs.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the selected run on /operations; the console operations screen has no run panel (the console run queue is /runs)",
    ("/operations", "runs.get"):
        "the game's runtime rack chain (#3683 BGG.26) shows the selected run's details on /operations; the console operations screen has no run panel (the console run detail is /runs/:run_id)",
    ("/operations", "jobs.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the service queue from jobs.list on /operations; the console operations screen has no queue panel",
    ("/operations", "workers.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the worker queue buckets and host registry from workers.list on /operations; the console operations screen has no worker panel",
    ("/platform", "runs.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the selected run on /platform; the console platform screen names only git_ci_status and the cluster-only k8s reads",
    ("/platform", "runs.get"):
        "the game's runtime rack chain (#3683 BGG.26) shows the selected run's details on /platform; the console platform screen names only git_ci_status and the cluster-only k8s reads",
    ("/platform", "jobs.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the service queue from jobs.list on /platform; the console platform screen names only git_ci_status and the cluster-only k8s reads",
    ("/platform", "workers.list"):
        "the game's runtime rack chain (#3683 BGG.26) shows the worker queue buckets and host registry from workers.list on /platform; the console platform screen names only git_ci_status and the cluster-only k8s reads",
    ("/platform", "ops.stack"):
        "the game's runtime rack chain (#3683 BGG.26) shows the app, pod section state and dependency summary from ops.stack on /platform; the console platform screen has no stack panel",
    ("/platform", "ops.dependency_health"):
        "the game's runtime rack chain (#3683 BGG.26) shows the probed dependencies from ops.dependency_health on /platform; the console operations screen reads ops.dependency_health, not platform.rs",
}


def spec_files() -> dict[str, str]:
    return {
        path.name: path.read_text()
        for path in sorted((ROOT / "apps/web/e2e").glob("*.spec.ts"))
    }


def spec_covers(route: str, specs: dict[str, str]) -> str | None:
    """The first spec whose text references the route (a param route matches its base).

    A spec may navigate with a query string or fragment (`goto("/risks?project=…")`), so a
    quoted or backticked route followed by `?` or `#` also counts.
    """
    base = re.sub(r"/:[A-Za-z0-9_]+.*$", "/", route) if ":" in route else route
    needles = {route, base}
    if base == "/":
        needles = {"/"}
    for name, text in specs.items():
        for needle in sorted(needles):
            if needle == "/":
                if re.search(r'goto\(["\'`]/["\'`]\)', text):
                    return name
            elif (
                f'"{needle}"' in text
                or f"'{needle}'" in text
                or f"`{needle}`" in text
                or re.search('["\'`]' + re.escape(needle) + "[?#]", text)
            ):
                return name
    return None


def action_literals(text: str, registry: set[str]) -> set[str]:
    return set(re.findall(r'"([a-z][a-z0-9_]*\.[a-z][a-z0-9_]*)"', text)) & registry


def surface_rows(registry: set[str]) -> list[dict]:
    routes = app_routes(read("apps/web/src/app.rs"))
    comps = screens()
    specs = spec_files()
    rows: list[dict] = []

    for key in mock_pages():
        spec = SURFACES.get(key)
        if spec is None:
            rows.append({
                "section": "studio-page",
                "id": key,
                "title": key,
                "verdict": "absent",
                "evidence": ["docs/design/v2.js"],
                "owner": None,
                "note": "the mock page has no row in the ledger's SURFACES map",
            })
            continue
        evidence: list[str] = []
        if spec.get("pack_only"):
            rows.append({
                "section": "studio-page",
                "id": key,
                "title": spec["title"],
                "verdict": "pack-only",
                "evidence": [f"docs/design/v2.js:{line_of(read('docs/design/v2.js'), 'constraints:')}"],
                "owner": None,
                "note": "the mock's own banner: a design-pack study, not a console destination",
            })
            continue
        route = spec["route"]
        if route not in routes:
            rows.append({
                "section": "studio-page",
                "id": key,
                "title": spec["title"],
                "verdict": "absent",
                "evidence": ["apps/web/src/app.rs (no route)"],
                "owner": UNITS.get(spec.get("gap", ""), 0) or None,
                "note": f"no console route for the mock page (planned on {route})",
            })
            continue
        comp = routes[route]
        files = comps.get(comp, [])
        if not files:
            rows.append({
                "section": "studio-page",
                "id": key,
                "title": spec["title"],
                "verdict": "absent",
                "evidence": [f"apps/web/src/app.rs:{line_of(read('apps/web/src/app.rs'), route)}"],
                "owner": UNITS.get(spec.get("gap", ""), 0) or None,
                "note": f"route {route} renders {comp}, which no screen module defines",
            })
            continue
        text = "\n".join(read(f) for f in files)
        evidence.append(f"{files[0]}:{line_of(read(files[0]), f'pub fn {comp}')}")
        tab = spec.get("tab")
        if tab is not None and re.search(rf'"{re.escape(tab)}"', text) is None:
            rows.append({
                "section": "studio-page",
                "id": key,
                "title": spec["title"],
                "verdict": "absent",
                "evidence": evidence,
                "owner": UNITS.get(spec.get("gap", ""), 0) or None,
                "note": f"no `{tab}` tab on {route}; the page is not a console surface yet",
            })
            continue
        verdict = "live"
        note = ""
        covering = spec_covers(route, specs)
        if covering:
            evidence.append(f"apps/web/e2e/{covering}")
        else:
            verdict = "partial"
            note = f"no Playwright spec references {route}"
        used = action_literals(text, registry)
        if verdict == "live" and not spec.get("static") and not used:
            verdict = "partial"
            note = f"{comp} names no served action"
        if used:
            evidence.append(f"{len(used)} action literal(s) in {files[0]}")
        rows.append({
            "section": "studio-page",
            "id": key,
            "title": spec["title"],
            "verdict": verdict,
            "evidence": evidence,
            "owner": UNITS.get(spec.get("gap", ""), 0) or None if verdict != "live" else None,
            "note": note,
        })
    return rows


def workbench_rows(registry: set[str]) -> list[dict]:
    routes = app_routes(read("apps/web/src/app.rs"))
    comps = screens()
    specs = spec_files()
    rows = []
    # The workbench shell: the six flows share one URL-tabbed surface (STUDIO-SPEC "Knowledge
    # and memory workbench"; issue #2670). The marker is the tab row's test id.
    shell = read("apps/web/src/screens/knowledge.rs")
    shell_found = "knowledge-workbench" in shell
    rows.append({
        "section": "workbench",
        "id": "workbench-shell",
        "title": "One URL-tabbed workbench",
        "verdict": "live" if shell_found else "absent",
        "evidence": [f"apps/web/src/screens/knowledge.rs:{line_of(shell, 'knowledge-workbench')}" if shell_found else "apps/web/src/screens/knowledge.rs (no tab shell)"],
        "owner": None if shell_found else UNITS.get("knowledge-workbench"),
        "note": "" if shell_found else "the six flows are three screens with no shared URL-tabbed workbench",
    })
    for flow in WORKBENCH:
        present = [a for a in flow["actions"] if a in registry]
        missing = [a for a in flow["actions"] if a not in registry]
        route = flow["route"]
        evidence: list[str] = []
        if route and route in routes:
            files = comps.get(routes[route], [])
            if files:
                evidence.append(f"{files[0]}:{line_of(read(files[0]), 'pub fn ' + routes[route])}")
        if not present:
            verdict = "backend-absent"
            note = "no served action provides this flow: " + ", ".join(missing)
            evidence.append("docs/design/data/actions.json (" + ", ".join(missing) + " absent)")
        elif route and route not in routes:
            verdict = "absent"
            note = f"no console route for the flow (planned on {route})"
        elif missing:
            verdict = "partial"
            note = "missing read(s): " + ", ".join(missing)
        else:
            verdict = "live"
            note = "all reads served"
        if route and route in routes and spec_covers(route, specs):
            evidence.append(f"apps/web/e2e/{spec_covers(route, specs)}")
        rows.append({
            "section": "workbench",
            "id": flow["id"],
            "title": flow["title"],
            "verdict": verdict,
            "evidence": evidence,
            "owner": UNITS.get(flow.get("gap", "knowledge-workbench"), 0) or None if verdict != "live" else None,
            "note": note,
        })
    return rows


def game_rows() -> list[dict]:
    rows = []
    for feature in GAME_FEATURES:
        path = feature["file"]
        text = read(path)
        found = feature["marker"] in text
        rows.append({
            "section": "game-feature",
            "id": feature["id"],
            "title": feature["title"],
            "verdict": "live" if found else "absent",
            "evidence": [f"{path}:{line_of(text, feature['marker'])}" if found else f"{path} (marker absent)"],
            "owner": UNITS.get(feature.get("gap", ""), 0) or None if not found else None,
            "note": "" if found else "the console shell carries no equivalent of this game feature",
        })
    return rows


def walk_rows(registry: set[str]) -> list[dict]:
    """Every walk read action the console screen for the same route does not name."""
    routes = app_routes(read("apps/web/src/app.rs"))
    comps = screens()
    walk = json.loads(read("crates/walk-game/data/screens.json"))["screens"]
    rows = []
    for screen in walk:
        path = screen["path"]
        reads = [r["action"] for r in screen.get("reads", []) if isinstance(r, dict) and "action" in r]
        if not reads:
            continue
        if path not in routes:
            rows.append({
                "section": "walk-read",
                "id": path,
                "title": screen.get("title") or path,
                "verdict": "absent",
                "evidence": ["apps/web/src/app.rs (no route)", "crates/walk-game/data/screens.json"],
                "owner": UNITS.get("walk-read-parity", 0) or None,
                "note": "the walk screen reads actions on a route the console does not serve",
            })
            continue
        comp = routes[path]
        files = comps.get(comp, [])
        text = screen_text(files) if files else ""
        named = action_literals(text, registry)
        gap = [a for a in reads if a not in named]
        if gap:
            remaining = [a for a in gap if (path, a) not in WALK_EXEMPT]
            evidence = [f"{files[0] if files else 'apps/web/src/app.rs'} ({comp})", "crates/walk-game/data/screens.json"]
            if remaining:
                rows.append({
                    "section": "walk-read",
                    "id": path,
                    "title": screen.get("title") or path,
                    "verdict": "partial",
                    "evidence": evidence,
                    "owner": UNITS.get("walk-read-parity", 0) or None,
                    "note": "walk reads not named by the console screen: " + ", ".join(remaining),
                })
            else:
                reasons = "; ".join(
                    f"{a}: {WALK_EXEMPT[(path, a)]}" for a in gap if (path, a) in WALK_EXEMPT
                )
                rows.append({
                    "section": "walk-read",
                    "id": path,
                    "title": screen.get("title") or path,
                    "verdict": "exempt",
                    "evidence": evidence,
                    "owner": None,
                    "note": "walk reads exempt with reason: " + reasons,
                })
    return rows


def build() -> dict:
    registry = set(json.loads(read("docs/design/data/actions.json"))["actions"])
    rows = surface_rows(registry) + workbench_rows(registry) + game_rows() + walk_rows(registry)
    order = {"absent": 0, "partial": 1, "backend-absent": 2, "pack-only": 3, "exempt": 4, "live": 5}
    rows.sort(key=lambda r: (r["section"], order.get(r["verdict"], 9), r["id"]))
    counts: dict[str, int] = {}
    for row in rows:
        counts[row["verdict"]] = counts.get(row["verdict"], 0) + 1
    return {"schema": SCHEMA, "counts": counts, "rows": rows}


def render_md(ledger: dict) -> str:
    counts = ", ".join(f"{k}: {v}" for k, v in sorted(ledger["counts"].items()))
    out = [
        "# UI parity ledger — the studio and the Gemba Walk against the console",
        "",
        "Generated by `scripts/build-ui-parity.py` from `docs/design/v2.js`, `docs/design/learning.js`",
        "flows, `docs/evidence/walk-census.json`, `crates/walk-game/data/screens.json` and the console",
        "sources. The JSON beside this file is the record.",
        "",
        f"Verdicts — {counts}.",
        "",
        "| Section | Id | Verdict | Owner | Evidence | Note |",
        "|---|---|---|---|---|---|",
    ]
    for row in ledger["rows"]:
        owner = f"#{row['owner']}" if row.get("owner") else "—"
        evidence = "<br>".join(row["evidence"]).replace("|", "\\|")
        out.append(
            f"| {row['section']} | `{row['id']}` | `{row['verdict']}` | {owner} | {evidence} | {row['note'].replace('|', '/')} |"
        )
    out.append("")
    return "\n".join(out)


def open_issues_from_gh() -> dict[int, str]:
    """The live state of every owner issue the ledger names (gh must be authenticated)."""
    numbers = sorted({row["owner"] for row in build()["rows"] if row.get("owner")})
    states: dict[int, str] = {}
    for number in numbers:
        result = subprocess.run(
            ["gh", "issue", "view", str(number), "--json", "state", "--jq", ".state"],
            cwd=ROOT, capture_output=True, text=True,
        )
        states[number] = result.stdout.strip() if result.returncode == 0 else "unknown"
    return states


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--print", action="store_true", help="print the ledger JSON")
    parser.add_argument("--write", action="store_true", help="write docs/evidence/ui-parity.{json,md}")
    parser.add_argument("--check", action="store_true", help="fail on an unowned or closed-issue gap")
    parser.add_argument("--open-issues", help="JSON file {number: state}, for an offline check")
    parser.add_argument("--root", help="the repository root to read (default: this checkout)")
    args = parser.parse_args(argv)

    if args.root:
        global ROOT
        ROOT = Path(args.root).resolve()
    ledger = build()
    text = json.dumps(ledger, indent=2, sort_keys=True) + "\n"
    if args.write:
        (ROOT / "docs/evidence/ui-parity.json").write_text(text)
        (ROOT / "docs/evidence/ui-parity.md").write_text(render_md(ledger))
    if args.print:
        print(text, end="")
    if args.check:
        states = {}
        if args.open_issues:
            states = {int(k): v for k, v in json.loads(Path(args.open_issues).read_text()).items()}
        else:
            states = open_issues_from_gh()
        gaps = 0
        for row in ledger["rows"]:
            if row["verdict"] in {"live", "pack-only", "exempt"}:
                continue
            owner = row.get("owner")
            if not owner:
                print(f"unowned gap: {row['section']}/{row['id']} ({row['verdict']}) — {row['note']}")
                gaps += 1
                continue
            state = states.get(owner, "unknown")
            if state != "OPEN":
                print(f"gap owner #{owner} is {state}: {row['section']}/{row['id']} ({row['verdict']})")
                gaps += 1
        if gaps:
            print(f"ui parity: {gaps} gap(s) without an open owning issue")
            return 1
        print("ok: every parity gap owns an open issue")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
