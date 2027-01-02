#!/usr/bin/env python3
"""The Gemba Walk parity instrument (W0).

The walk's parity claim is machine-checked, never prose. This script has two jobs:

* `--freeze` builds `docs/evidence/walk-census.json` from the sources the parity gate
  measures — the `apps/web` route table (through the shared parser in
  `scripts/build-v2-coverage.py`) and the action registry (the `#[crate::action]` attributes
  plus the manual `inventory::submit!` registrations). The freeze is a signed commit; a
  re-baseline is another signed commit, never a silent edit.
* `--check` validates the committed record with **no server, database or network**: every
  claimed state has its grounding — a registry row, a mapped spec file, the action-sheet modules —
  and no exclusion is expired. It does **not** re-run the specs; the verification gate is
  `--gate=P6 --evidence <walk-evidence.json>`, which joins the executed results to every grounded
  scenario.

**Method and its limits** (owner decision 2026-12-17; supersedes the 2026-11-29 proxy method):

* **Executed evidence replaces the spec-file and source-seam proxies.** A route is `verified` only
  when the Gherkin scenario grounding it (`@route=<pattern>` in `apps/walk/features`) has a
  job-backed `run_id` and a recorded `result` of `passed` in the executed-evidence record
  (`walk-evidence.json`, written by `scripts/ci/run-walk-gherkin.py`). An action is `verified`
  only when the scenario granted to it in `docs/evidence/walk-action-map.json` has that same
  job-backed passed evidence. A passing Playwright spec file or the `schema-rendered` source seam
  no longer marks anything `verified`.
* **An approved exclusion** (`docs/evidence/walk-exemptions.json`: signed, unexpired, disposition
  `plan` or `exempt`) marks the surface `excluded` and counts as covered without executed evidence.
  Every other route or action is refused by `--require-verified` and `--gate=P6` by name.
* **The proxy counts stay in the method block for one baseline only.** `method.proxy_baseline`
  records the spec-file route count and the schema-rendered action count the old gate would have
  reported; they are not summary counts and never produce a `verified` status.
* **The committed record is the claim snapshot**, not a verification result: written without
  executed evidence every grounded row reads `registered`. A `--gate=P6 --evidence` run computes
  `verified`/`excluded` from the executed record and is the gate.

`--gate=P6` is the strict completeness mode wired at S4: an absent census row is a failure. It needs
the deployed application, so it runs after each deploy (`.github/workflows/walk-live.yml`).
`--gate=suite` is the pre-merge form (`walk-gate`): the same refusals without the executed evidence,
and every registered route's spec must have passed in this build's own suite. It verifies nothing.
`--check` deliberately accepts absence — a destination owned by a not-yet-started sibling is
`absent`, not a gap. The failure modes (including #1457's unclassified app-only action and the
proxy-only refusal) are fixture-tested by `--self-test`.

The census is a frozen comparator. When actions or routes land after the freeze, the live
drift is recorded in the coverage (`drift`) and fails `--gate=P6`; it does not fail `--check`,
because the census is re-baselined deliberately, not on every unrelated merge.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "apps/web/src/app.rs"
ACTIONS_SRC = ROOT / "crates/actions/src"
ACTIONS_JSON = ROOT / "docs/design/data/actions.json"
SPEC_RS = ROOT / "crates/actions/src/spec.rs"
# `Scope`, `Effect` and `Role` moved to the dependency-free leaf for Aeneas extraction
# (conveyor#2579); the coverage parsers read both files so they see the shipped definitions.
PROOF_CORE_RS = ROOT / "crates/proof-core/src/lib.rs"
EVIDENCE = ROOT / "docs/evidence"
CENSUS = EVIDENCE / "walk-census.json"
BUILDING = ROOT / "crates/walk-world/data/building.json"
# The game's own route registry and screen catalog (P6): one row per census route, proved
# equal by --game.
DESTINATIONS = ROOT / "crates/walk-game/data/destinations.json"
SCREENS = ROOT / "crates/walk-game/data/screens.json"
EXEMPTIONS = EVIDENCE / "walk-exemptions.json"
ACTION_MAP = EVIDENCE / "walk-action-map.json"
COVERAGE = EVIDENCE / "walk-coverage.json"
WALK = ROOT / "apps/walk"
FEATURES = WALK / "features"
ROUTE_DIR = WALK / "src/router/routes"
SPEC_DIR = WALK / "e2e"
WORLD = WALK / "data/world.json"

# The eight wings of SPEC §4 plus the research room (R10, conveyor#3423): the world's rooms are
# the wings; the walls are the routes.
ROOMS: tuple[dict[str, str], ...] = (
    {"id": "portfolio", "label": "Portfolio & plan"},
    {"id": "organisation", "label": "Organisation"},
    {"id": "procedures", "label": "Procedures & authoring"},
    {"id": "governance", "label": "Govern & design"},
    {"id": "knowledge", "label": "Knowledge & memory"},
    {"id": "measure", "label": "Measure & improve"},
    {"id": "operations", "label": "Operations"},
    {"id": "utilities", "label": "Utilities"},
    {"id": "research", "label": "Research"},
)

# One row per `apps/web` route pattern: (room, owning issue, the walk spec that asserts it).
# The owner is the delivery sibling that fills the route file row (plan §8). A pattern not in
# this table fails the freeze — a new route is a deliberate decision, never a silent default.
ROUTES: dict[str, tuple[str, str, str]] = {
    # G0 — the entrance and the Portfolio exemplar.
    "/": ("portfolio", "G0", "e2e/shell/entrance.spec.ts"),
    "/portfolio": ("portfolio", "G0", "e2e/portfolio/portfolio.spec.ts"),
    "/portfolio/:programme_id": ("portfolio", "G0", "e2e/portfolio/portfolio.spec.ts"),
    # S1 — Portfolio & plan (except portfolio.*) + Organisation.
    "/programme": ("portfolio", "S1", "e2e/portfolio-organisation/programme.spec.ts"),
    "/plan": ("portfolio", "S1", "e2e/portfolio-organisation/plan.spec.ts"),
    "/board/:board_id": ("portfolio", "S1", "e2e/portfolio-organisation/plan.spec.ts"),
    "/validation": ("portfolio", "S1", "e2e/portfolio-organisation/validation.spec.ts"),
    "/proofs": ("portfolio", "S1", "e2e/portfolio-organisation/proofs.spec.ts"),
    "/execution": ("portfolio", "S1", "e2e/portfolio-organisation/execution.spec.ts"),
    "/decisions": ("portfolio", "S1", "e2e/portfolio-organisation/decisions.spec.ts"),
    "/runs": ("portfolio", "S1", "e2e/portfolio-organisation/runs.spec.ts"),
    "/runs/:run_id": ("portfolio", "S1", "e2e/portfolio-organisation/runs.spec.ts"),
    "/meetings": ("portfolio", "S1", "e2e/portfolio-organisation/meetings.spec.ts"),
    "/meetings/:id": ("portfolio", "S1", "e2e/portfolio-organisation/meetings.spec.ts"),
    "/organisation": ("organisation", "S1", "e2e/portfolio-organisation/organisation.spec.ts"),
    "/organisation/chart": ("organisation", "T20", "e2e/portfolio-organisation/org-chart.spec.ts"),
    "/organisation/raci": ("organisation", "T20", "e2e/portfolio-organisation/raci.spec.ts"),
    "/organisation/positions/:id": ("organisation", "T20", "e2e/portfolio-organisation/seat.spec.ts"),
    "/jobs": ("organisation", "S1", "e2e/portfolio-organisation/jobs.spec.ts"),
    "/agents": ("organisation", "S1", "e2e/portfolio-organisation/agents.spec.ts"),
    "/tools": ("organisation", "S1", "e2e/portfolio-organisation/tools.spec.ts"),
    "/project-types": ("organisation", "S1", "e2e/portfolio-organisation/project-types.spec.ts"),
    # S2 — Procedures & authoring + Govern & design.
    "/procedures": ("procedures", "S2", "e2e/procedures-governance/procedures.spec.ts"),
    "/build/processes": ("procedures", "S2", "e2e/procedures-governance/processes.spec.ts"),
    "/build/processes/:process_id": ("procedures", "S2", "e2e/procedures-governance/processes.spec.ts"),
    "/build/process-map": ("procedures", "S2", "e2e/procedures-governance/process-map.spec.ts"),
    "/build/process-map/:map_id": ("procedures", "S2", "e2e/procedures-governance/process-map.spec.ts"),
    "/authoring": ("procedures", "S2", "e2e/procedures-governance/authoring.spec.ts"),
    "/studio": ("procedures", "T15", "e2e/studio.spec.ts"),
    "/studio/:tool": ("procedures", "T15", "e2e/studio.spec.ts"),
    # M5V W4: the video editor is a web-only surface; the walk route renders the
    # planned state that names the console, so the route is censused and explained.
    "/studio/edit/:card_id": ("procedures", "M5V", "e2e/studio.spec.ts"),
    "/design/adm": ("governance", "S2", "e2e/procedures-governance/adm.spec.ts"),
    "/documents": ("governance", "S2", "e2e/procedures-governance/documents.spec.ts"),
    # conveyor#2122 — the cross-project review queue and its decision screen.
    "/review": ("governance", "T15", "e2e/procedures-governance/artifact-review.spec.ts"),
    # conveyor#2983 — the governance and compliance screen is a web-first surface; the walk
    # route renders the planned disposition that names the console, so the route is censused.
    "/governance": ("governance", "T9", "e2e/procedures-governance/governance.spec.ts"),
    "/architecture": ("governance", "S2", "e2e/procedures-governance/architecture.spec.ts"),
    # conveyor#2796 — the C2 Data governance destination (catalogue, governance, lineage,
    # master data). The walk claims no path yet, so the census records it ABSENT.
    "/data": ("governance", "T15", "e2e/procedures-governance/data-governance.spec.ts"),
    # session-21 C3 — the M3 sales screen, the M4 marketing screen and the three M8 strategy
    # rooms (Executive strategy floor S2). All five are served in the governance room.
    "/sales": ("governance", "M3", "e2e/procedures-governance/sales.spec.ts"),
    "/marketing": ("governance", "M4", "e2e/procedures-governance/marketing.spec.ts"),
    # CONTENT WP5 (conveyor#2945): the content workbench is a web console surface; the walk
    # route renders the disposition that names the console at /content.
    "/content": ("governance", "CONTENT", "e2e/procedures-governance/content.spec.ts"),
    "/strategy/business-model-canvas": (
        "governance",
        "M8",
        "e2e/procedures-governance/strategy-rooms.spec.ts",
    ),
    "/strategy/operating-model": (
        "governance",
        "M8",
        "e2e/procedures-governance/strategy-rooms.spec.ts",
    ),
    "/strategy/go-to-market": (
        "governance",
        "M8",
        "e2e/procedures-governance/strategy-rooms.spec.ts",
    ),
    "/design/requirements": ("governance", "S2", "e2e/procedures-governance/requirements.spec.ts"),
    "/design/requirements/:id": ("governance", "S2", "e2e/procedures-governance/requirements.spec.ts"),
    "/design/models": ("governance", "S2", "e2e/procedures-governance/models.spec.ts"),
    "/design/models/:model_id": ("governance", "S2", "e2e/procedures-governance/models.spec.ts"),
    "/copilot": ("governance", "S2", "e2e/procedures-governance/copilot.spec.ts"),
    # S3 — Knowledge + Measure & improve + Operations + Utilities.
    "/knowledge": ("knowledge", "S3", "e2e/measure-operations-utilities/knowledge.spec.ts"),
    "/knowledge/memory": ("knowledge", "S3", "e2e/measure-operations-utilities/memory.spec.ts"),
    "/knowledge/sources": ("knowledge", "S3", "e2e/measure-operations-utilities/sources.spec.ts"),
    # T15/#1804 — the storyboard panel board and per-line voice-over review. The walk claims
    # no path for either route yet, so the census records them ABSENT, never a silent default;
    # the console e2e (apps/web/e2e/storyboard-review.spec.ts) is the assertion today.
    "/storyboards": ("knowledge", "T15", "e2e/measure-operations-utilities/storyboards.spec.ts"),
    "/storyboards/:id": ("knowledge", "T15", "e2e/measure-operations-utilities/storyboards.spec.ts"),
    "/improve": ("measure", "S3", "e2e/measure-operations-utilities/improve.spec.ts"),
    "/evals": ("measure", "S3", "e2e/measure-operations-utilities/evals.spec.ts"),
    "/evals/:eval_id": ("measure", "S3", "e2e/measure-operations-utilities/evals.spec.ts"),
    "/evals/:eval_id/:tab": ("measure", "S3", "e2e/measure-operations-utilities/evals.spec.ts"),
    "/evals/improvement": ("measure", "S3", "e2e/measure-operations-utilities/improve.spec.ts"),
    "/evals/benchmarks": ("measure", "S3", "e2e/measure-operations-utilities/benchmarks.spec.ts"),
    "/evals/benchmarks/run/:run_id": ("measure", "S3", "e2e/measure-operations-utilities/benchmarks.spec.ts"),
    "/measure": ("measure", "S3", "e2e/measure-operations-utilities/measure.spec.ts"),
    "/measure/usage": ("measure", "S3", "e2e/measure-operations-utilities/usage.spec.ts"),
    "/measure/prompt-audit": ("measure", "S3", "e2e/measure-operations-utilities/prompt-audit.spec.ts"),
    "/recipes": ("measure", "S3", "e2e/measure-operations-utilities/recipes.spec.ts"),
    "/metering": ("measure", "S3", "e2e/measure-operations-utilities/metering.spec.ts"),
    "/operations": ("operations", "S3", "e2e/measure-operations-utilities/operations.spec.ts"),
    "/search": ("utilities", "S3", "e2e/measure-operations-utilities/search.spec.ts"),
    "/platform": ("utilities", "S3", "e2e/measure-operations-utilities/platform.spec.ts"),
    "/settings/admin": ("utilities", "S3", "e2e/measure-operations-utilities/settings.spec.ts"),
    "/settings/inference": ("utilities", "S3", "e2e/measure-operations-utilities/settings.spec.ts"),
    "/settings/members": ("utilities", "S3", "e2e/measure-operations-utilities/settings.spec.ts"),
    "/settings/roles": ("utilities", "S3", "e2e/measure-operations-utilities/settings.spec.ts"),
    "/settings/services": ("utilities", "S3", "e2e/measure-operations-utilities/settings.spec.ts"),
    # conveyor#2377 U2 — the autonomy console: Modes, Audit, Spend and Halt.
    "/modes": ("governance", "U2", "e2e/procedures-governance/modes.spec.ts"),
    "/audit": ("governance", "U2", "e2e/procedures-governance/audit.spec.ts"),
    "/spend": ("measure", "U2", "e2e/measure-operations-utilities/spend.spec.ts"),
    "/halt": ("operations", "U2", "e2e/measure-operations-utilities/halt.spec.ts"),
    "/approvals": ("utilities", "S3", "e2e/measure-operations-utilities/approvals.spec.ts"),
    "/feedback": ("utilities", "S3", "e2e/measure-operations-utilities/feedback.spec.ts"),
    # S4 — retained V1 surfaces with no owning destination module.
    "/boards": ("portfolio", "S4", "e2e/v1/board.spec.ts"),
    "/card/:card_id": ("portfolio", "S4", "e2e/v1/cockpit.spec.ts"),
    # #2342 — the Outputs register and the Projects workspace. The walk claims no path for these
    # routes yet, so the census records them ABSENT (the spec paths name the claim the walk will
    # make); the console specs (apps/web/e2e/outputs.spec.ts, projects.spec.ts) assert them today.
    "/outputs": ("portfolio", "T18", "e2e/portfolio/outputs.spec.ts"),
    "/risks": ("portfolio", "T9", "e2e/portfolio/risks.spec.ts"),
    "/projects": ("portfolio", "T18", "e2e/portfolio/projects.spec.ts"),
    "/projects/:project_id": ("portfolio", "T18", "e2e/portfolio/projects.spec.ts"),
    # conveyor#3141 — the L4 work-package board route (SPEC_V2 §10.5.9).
    "/projects/:project_id/wp/:card_id": (
        "portfolio",
        "T18",
        "e2e/portfolio/projects.spec.ts",
    ),
    # #3179 — the T18 development surfaces: repository connect, the development-project charter
    # and gates, and the live issue backlog. The walk registers all three in
    # `development-surfaces.js` and asserts them in `e2e/development-surfaces.spec.ts`.
    "/repositories": ("portfolio", "T18", "e2e/development-surfaces.spec.ts"),
    "/development": ("portfolio", "T18", "e2e/development-surfaces.spec.ts"),
    "/issues": ("portfolio", "T18", "e2e/development-surfaces.spec.ts"),
    # R10, conveyor#3423 — the research room: the six research capability destinations on the
    # research room's wall, asserted in `e2e/research/research.spec.ts`.
    "/research/protocols": ("research", "R10", "e2e/research/research.spec.ts"),
    "/research/corpus": ("research", "R10", "e2e/research/research.spec.ts"),
    "/research/screening": ("research", "R10", "e2e/research/research.spec.ts"),
    "/research/evidence": ("research", "R10", "e2e/research/research.spec.ts"),
    "/research/analysis": ("research", "R10", "e2e/research/research.spec.ts"),
    "/research/outputs": ("research", "R10", "e2e/research/research.spec.ts"),
    # R16-C, conveyor#3423 — the business/strategy research destination on the same room wall.
    "/research/business": ("research", "R16", "e2e/research/research.spec.ts"),
}

ATTR_RE = re.compile(r"#\[crate::action\((.*?)\)\]", re.S)
ATTR_NAME = re.compile(r'\bname\s*=\s*"([^"]+)"')
ATTR_STR = re.compile(r'\b{key}\s*=\s*"([^"]*)"')
ATTR_BOOL = re.compile(r"\b{key}\s*=\s*(true|false)")
ATTR_INT = re.compile(r"\b{key}\s*=\s*(\d[\d_]*)")
ATTR_LIST = re.compile(r"\bscopes\s*=\s*\[(.*?)\]", re.S)

SUBMIT_RE = re.compile(
    r"inventory::submit!\s*\{\s*(?:crate::registry::)?ActionRegistration::new\((\w+)\)\s*\}"
)
FN_RE = re.compile(r"fn\s+{fn}\s*\(.*?\)\s*->\s*ActionSpec\s*\{{(.*?)\n\}}", re.S)
CONST_RE = re.compile(r'const\s+{name}\s*:\s*&str\s*=\s*"([^"]+)"')

ROUTE_BLOCK_RE = re.compile(r"\{([^{}]*)\}", re.S)
ROUTE_FIELD = {
    key: re.compile(r'\b{key}\s*:\s*"([^"]*)"'.format(key=key))
    for key in ("walk", "app", "room", "spec")
}

SCOPE_MAP: dict[str, str] = {}


def git(*args: str) -> str:
    """Run git in the repository and return stdout, or the empty string off-repo."""
    try:
        return subprocess.run(
            ["git", *args], cwd=ROOT, check=True, capture_output=True, text=True
        ).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return ""


def sha256_file(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else ""


def sha256_tree(paths: list[Path]) -> str:
    h = hashlib.sha256()
    for path in sorted(paths):
        rel = path.relative_to(ROOT).as_posix()
        h.update(rel.encode() + b"\0" + path.read_bytes() + b"\0")
    return h.hexdigest()


def walk_path(pattern: str) -> str:
    """The walk path is the app path on the game host (ADR 0024).

    The `/walk` prefix was the sub-site shape; the game host serves at the root, so parity is
    an equality. The no-host dev origin still serves this same tree under `/walk/`, but the
    census and the route registry use the production path.
    """
    return pattern


def load_route_parser() -> Any:
    """Import the shared parser rather than re-implementing the router grammar (plan §6)."""
    path = ROOT / "scripts/build-v2-coverage.py"
    spec = importlib.util.spec_from_file_location("build_v2_coverage", path)
    if spec is None or spec.loader is None:
        sys.exit("build-walk-coverage: cannot load scripts/build-v2-coverage.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def parse_routes(app_text: str) -> dict[str, str]:
    """pattern -> view, from the same parser the V2 coverage record uses."""
    parser = load_route_parser()
    views = parser.app_route_views(app_text)
    if not views:
        sys.exit("build-walk-coverage: the apps/web route parser found no routes")
    return views


def spec_source() -> str:
    """The shipped Rust text declaring `Scope` and its `as_str`/`granted_to` tables.

    The leaf enums live in `crates/proof-core/src/lib.rs` after conveyor#2579, so concatenate
    the action-spec file with the leaf: the existing parsers find `impl Scope` wherever it is.
    """
    return SPEC_RS.read_text() + "\n" + PROOF_CORE_RS.read_text()


def parse_scope_map(spec_text: str) -> dict[str, str]:
    """Scope::Variant -> `<resource>:<verb>`, parsed from the enum's own as_str match."""
    mapping: dict[str, str] = {}
    impl = re.search(r"impl Scope \{(.*?)\n\}", spec_text, re.S)
    block = impl.group(1) if impl else spec_text
    match = re.search(r"pub fn as_str\(self\).*?\{(.*?)\n\s{4}\}", block, re.S)
    if not match:
        return mapping
    for variant, wire in re.findall(r'Self::(\w+)\s*=>\s*"([^"]+)"', match.group(1)):
        mapping[variant] = wire
    return mapping


def rust_kind(value: str | None) -> str | None:
    if not value:
        return None
    return {
        "Internal": "internal",
        "External": "external",
        "InternalRead": "internal",
    }.get(value, value.lower())


def rust_effect(value: str | None) -> str | None:
    return value.lower() if value else None


def rust_confirm(value: str | None) -> str | None:
    if not value:
        return None
    return {"None": "none", "Card": "card", "CardTyped": "card-typed"}.get(
        value, value.lower()
    )


def rust_tenancy(value: str | None) -> str | None:
    if not value:
        return None
    return {"Tenant": "tenant", "Global": "global", "Self_": "self"}.get(
        value, value.lower()
    )


def scopes_from_attr(block: str) -> list[str] | None:
    m = ATTR_LIST.search(block)
    if not m:
        return None
    return sorted(set(re.findall(r'"([^"]+)"', m.group(1))))


def action_meta_from_attr(block: str) -> dict[str, Any]:
    def field(key: str) -> str | None:
        m = re.search(ATTR_STR.pattern.format(key=key), block)
        return m.group(1) if m else None

    def flag(key: str) -> bool | None:
        m = re.search(ATTR_BOOL.pattern.format(key=key), block)
        return (m.group(1) == "true") if m else None

    def number(key: str) -> int | None:
        m = re.search(ATTR_INT.pattern.format(key=key), block)
        return int(m.group(1).replace("_", "")) if m else None

    return {
        "kind": field("kind"),
        "effect": field("effect"),
        "confirm": field("confirm"),
        "tenancy": field("tenancy"),
        "idempotent": flag("idempotent"),
        "timeout_ms": number("timeout_ms"),
        "scopes": scopes_from_attr(block),
    }


def parse_attrs(files: list[Path]) -> list[dict[str, Any]]:
    rows = []
    for path in files:
        text = path.read_text()
        for block in ATTR_RE.findall(text):
            m = ATTR_NAME.search(block)
            if not m:
                sys.exit(f"build-walk-coverage: attribute without a name in {path}")
            rows.append(
                {
                    "name": m.group(1),
                    "source": "attr",
                    "metadata_complete": True,
                    **action_meta_from_attr(block),
                }
            )
    return rows


def resolve_const(text: str, name: str) -> str | None:
    m = re.search(CONST_RE.pattern.format(name=re.escape(name)), text)
    return m.group(1) if m else None


def manual_spec_body(text: str, fn: str) -> tuple[str, str] | None:
    """The fn's body and the file; the body is the ActionSpec literal or a helper call."""
    m = re.search(FN_RE.pattern.format(fn=re.escape(fn)), text, re.S)
    if not m:
        return None
    return m.group(1), text


def manual_name(body: str, text: str) -> str | None:
    m = re.search(r'name:\s*"([^"]+)"', body)
    if m:
        return m.group(1)
    # A const behind a wrapper (`name: Cow::Borrowed(DISPATCH_ACTION)`, #846's tools_dispatch):
    # resolve the const, never the wrapper's type name (`Cow` also starts uppercase).
    m = re.search(r"name:\s*\w+::\w+\(\s*([A-Z][A-Z0-9_]*)\s*\)", body)
    if m:
        return resolve_const(text, m.group(1))
    m = re.search(r"name:\s*([A-Z][A-Z0-9_]+)", body)
    if m:
        return resolve_const(text, m.group(1))
    # A helper's first string literal is the action name (`spec("lean4.check", ...)`,
    # `chat_spec("completions.create")`).
    m = re.search(r'\b\w+\s*\(\s*"([^"]+)"', body)
    return m.group(1) if m else None


def literal_for_helper(body: str, text: str) -> str | None:
    """If the fn delegates to a helper, return the helper's ActionSpec body."""
    m = re.search(r"\b(\w+)\s*\(", body)
    if not m:
        return None
    helper = m.group(1)
    if helper in ("ActionSpec",):
        return body
    hm = re.search(
        r"fn\s+" + re.escape(helper) + r"\s*\(.*?\)\s*->\s*ActionSpec\s*\{(.*?)\n\}",
        text,
        re.S,
    )
    return hm.group(1) if hm else None


def manual_meta(body: str, text: str) -> dict[str, Any]:
    # The metadata may be in the fn's own struct (a `Target` literal) or in the helper it
    # delegates to (`spec(...)`, `chat_spec(...)`). Search the fn first, then the helper.
    literal = literal_for_helper(body, text) or ""
    haystack = body + "\n" + literal

    def field(key: str, pattern: str) -> str | None:
        m = re.search(pattern.format(key=key), haystack)
        return m.group(1) if m else None

    scopes: list[str] | None = None
    m = re.search(r"scopes:\s*&?\[(.*?)\]", haystack, re.S)
    if m:
        variants = re.findall(r"Scope::(\w+)", m.group(1))
        scopes = sorted({SCOPE_MAP.get(v, f"Scope::{v}") for v in variants})
    else:
        m = re.search(r"scopes:\s*([A-Z][A-Z0-9_]+)", haystack)
        if m:
            const_name = m.group(1)
            cm = re.search(
                r"const\s+" + re.escape(const_name) + r"\s*:\s*&\[Scope\]\s*=\s*&\[(.*?)\];",
                text,
                re.S,
            )
            if cm:
                variants = re.findall(r"Scope::(\w+)", cm.group(1))
                scopes = sorted({SCOPE_MAP.get(v, f"Scope::{v}") for v in variants})

    timeout = field("timeout_ms", r"timeout_ms:\s*(\d[\d_]*)")
    return {
        "kind": rust_kind(field("kind", r"kind:\s*ActionKind::(\w+)")),
        "effect": rust_effect(field("effect", r"effect:\s*Effect::(\w+)")),
        "confirm": rust_confirm(field("confirm", r"confirm:\s*Confirm::(\w+)")),
        "tenancy": rust_tenancy(field("tenancy", r"tenancy:\s*Tenancy::(\w+)")),
        "idempotent": (field("idempotent", r"idempotent:\s*(true|false)") == "true")
        if re.search(r"idempotent:\s*(true|false)", haystack)
        else None,
        "timeout_ms": int(timeout.replace("_", "")) if timeout else None,
        "scopes": scopes,
    }


def parse_manual(files: list[Path]) -> list[dict[str, Any]]:
    rows = []
    for path in files:
        text = path.read_text()
        for fn in SUBMIT_RE.findall(text):
            found = manual_spec_body(text, fn)
            if not found:
                sys.exit(
                    f"build-walk-coverage: {path}: submit of {fn} has no ActionSpec constructor"
                )
            body, _ = found
            name = manual_name(body, text)
            if not name:
                sys.exit(
                    f"build-walk-coverage: {path}: submit of {fn} has no resolvable action name"
                )
            meta = manual_meta(body, text)
            rows.append(
                {
                    "name": name,
                    "source": "manual",
                    "metadata_complete": all(
                        meta[key] is not None
                        for key in ("kind", "effect", "confirm", "tenancy", "idempotent", "scopes")
                    ),
                    **meta,
                }
            )
    return rows


def check_unique(rows: list[dict[str, Any]], what: str) -> None:
    seen: dict[str, int] = {}
    for row in rows:
        seen[row["name"]] = seen.get(row["name"], 0) + 1
    dupes = sorted(name for name, count in seen.items() if count > 1)
    if dupes:
        sys.exit(f"build-walk-coverage: duplicate {what} names: {dupes[:10]}")


def freeze(baseline: str | None) -> dict[str, Any]:
    action_files = sorted(ACTIONS_SRC.rglob("*.rs"))
    attrs = parse_attrs(action_files)
    manual = parse_manual(action_files)
    check_unique(attrs, "attribute action")
    check_unique(manual, "manual action")
    actions = attrs + manual
    check_unique(actions, "action")

    actual = set(json.loads(ACTIONS_JSON.read_text())["actions"])
    parsed = {row["name"] for row in actions}
    missing = sorted(actual - parsed)
    extra = sorted(parsed - actual)
    if missing or extra:
        sys.exit(
            "build-walk-coverage: the parsed action set does not equal actions.json\n"
            f"  missing: {missing[:20]}\n  extra: {extra[:20]}"
        )

    views = parse_routes(APP.read_text())
    unknown = sorted(set(views) - set(ROUTES))
    stale = sorted(set(ROUTES) - set(views))
    if unknown or stale:
        sys.exit(
            "build-walk-coverage: the route map and apps/web disagree\n"
            f"  unmapped routes: {unknown[:20]}\n  stale map rows: {stale[:20]}"
        )

    git_sha = baseline or git("rev-parse", "origin/main") or git("rev-parse", "HEAD")
    routes = []
    for pattern in sorted(views):
        room, owner, spec = ROUTES[pattern]
        routes.append(
            {
                "pattern": pattern,
                "walk": walk_path(pattern),
                "view": views[pattern],
                "room": room,
                "owner": owner,
                "spec": spec,
                "status": "absent",
            }
        )
    actions = [
        {
            "name": row["name"],
            "source": row["source"],
            "kind": row["kind"],
            "effect": row["effect"],
            "confirm": row["confirm"],
            "tenancy": row["tenancy"],
            "idempotent": row["idempotent"],
            "timeout_ms": row.get("timeout_ms"),
            "scopes": row["scopes"],
            "metadata_complete": row["metadata_complete"],
            "status": "absent",
        }
        for row in sorted(actions, key=lambda r: r["name"])
    ]

    census = {
        "schema": 1,
        "baseline": {
            "date": dt.date.today().isoformat(),
            "git_sha": git_sha,
            "prior": {"routes": 52, "actions": 597, "source": "inception measurement 2026-11-26"},
        },
        "counts": {
            "routes": len(routes),
            "actions": len(actions),
            "attrs": len(attrs),
            "manual": len(manual),
        },
        "provenance": {
            "app_sha256": sha256_file(APP),
            "actions_sha256": sha256_tree(action_files),
            "actions_json_sha256": sha256_file(ACTIONS_JSON),
            "scope_map_entries": len(SCOPE_MAP),
        },
        "routes": routes,
        "actions": actions,
    }
    EVIDENCE.mkdir(parents=True, exist_ok=True)
    CENSUS.write_text(json.dumps(census, indent=2, sort_keys=False) + "\n")
    if not EXEMPTIONS.exists():
        EXEMPTIONS.write_text(json.dumps({"schema": 1, "exemptions": []}, indent=2) + "\n")
    write_world(census)
    return census


def write_world(census: dict[str, Any]) -> None:
    WORLD.parent.mkdir(parents=True, exist_ok=True)
    world = {
        "schema": 1,
        "baseline": census["baseline"],
        "rooms": list(ROOMS),
        "walls": [
            {
                "route": row["pattern"],
                "walk": row["walk"],
                "room": row["room"],
                "view": row["view"],
                "owner": row["owner"],
            }
            for row in census["routes"]
        ],
    }
    WORLD.write_text(json.dumps(world, indent=2) + "\n")


def load_census() -> dict[str, Any]:
    if not CENSUS.is_file():
        sys.exit(f"build-walk-coverage: {CENSUS.relative_to(ROOT)} is missing; run --freeze")
    return json.loads(CENSUS.read_text())


def load_exemptions() -> list[dict[str, Any]]:
    if not EXEMPTIONS.is_file():
        return []
    data = json.loads(EXEMPTIONS.read_text())
    return data.get("exemptions", [])


def canonical_scenario_key(key: str) -> str:
    """Canonical `<feature path>::<scenario name>` used by the corpus, grants and evidence."""
    if "::" not in key:
        return key.replace("\\", "/")
    feature, name = key.split("::", 1)
    feature = feature.replace("\\", "/")
    while feature.startswith("./"):
        feature = feature[2:]
    marker = "apps/walk/features/"
    if marker in feature:
        feature = marker + feature.split(marker, 1)[1]
    elif feature.startswith("features/"):
        feature = "apps/walk/" + feature
    elif "/" not in feature and feature.endswith(".feature"):
        feature = marker + feature
    return f"{feature}::{name}"


def load_route_grounding(features_dir: Path, findings: list[str]) -> dict[str, str]:
    """walk path -> `<feature>::<scenario>` from the corpus @route tags.

    A route with two grounding scenarios is a finding, never a first-row guess: one executed
    scenario could not prove both.
    """
    grounding: dict[str, str] = {}
    if not features_dir.is_dir():
        try:
            where = features_dir.resolve().relative_to(ROOT).as_posix()
        except ValueError:
            where = features_dir.as_posix()
        findings.append(f"route grounding corpus {where} is missing")
        return grounding
    files = sorted(features_dir.glob("*.feature"))
    if not files:
        findings.append(f"route grounding corpus under {features_dir.as_posix()} has no .feature files")
        return grounding
    seen: dict[str, str] = {}
    for path in files:
        try:
            text = path.read_text(encoding="utf-8")
        except OSError as error:
            findings.append(f"cannot read feature {path}: {error}")
            continue
        try:
            rel = path.resolve().relative_to(ROOT).as_posix()
        except ValueError:
            rel = canonical_scenario_key(path.as_posix() + "::").split("::", 1)[0]
        feature: str | None = None
        tags: list[str] = []
        for raw in text.splitlines():
            line = raw.strip()
            if not line:
                tags = []
                continue
            if line.startswith("#"):
                continue
            if line.startswith("@"):
                tags.extend(token for token in line.split() if token.startswith("@"))
                continue
            if line.startswith("Feature:"):
                feature = line[len("Feature:"):].strip()
                continue
            if line.startswith("Scenario:"):
                if feature is None:
                    findings.append(f"{rel}: a Scenario: appears before the Feature:")
                name = line[len("Scenario:"):].strip()
                routes = [token[len("@route="):] for token in tags if token.startswith("@route=")]
                tags = []
                if not routes:
                    continue
                for route in routes:
                    key = canonical_scenario_key(f"{rel}::{name}")
                    if route in seen:
                        findings.append(
                            f"route {route}: duplicate grounding scenarios {seen[route]} and {key}"
                        )
                    elif route in grounding:
                        pass
                    else:
                        grounding[route] = key
                        seen[route] = key
    return grounding


def load_action_grounding(map_path: Path, findings: list[str]) -> dict[str, list[str]]:
    """action name -> the grounding scenarios granted in walk-action-map.json."""
    grounding: dict[str, list[str]] = {}
    if not map_path.is_file():
        try:
            where = map_path.resolve().relative_to(ROOT).as_posix()
        except ValueError:
            where = map_path.as_posix()
        findings.append(f"action grounding map {where} is missing")
        return grounding
    try:
        data = json.loads(map_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        findings.append(f"cannot read the action grounding map {map_path}: {error}")
        return grounding
    grants = data.get("grants") if isinstance(data, dict) else None
    if not isinstance(grants, list):
        findings.append("the action grounding map has no grants list")
        return grounding
    for number, grant in enumerate(grants, 1):
        if not isinstance(grant, dict):
            findings.append(f"action grant {number} is not an object")
            continue
        scenario = grant.get("scenario")
        actions = grant.get("actions")
        if not isinstance(scenario, str) or "::" not in scenario:
            findings.append(f"action grant {number} has no '<feature>::<scenario>' key")
            continue
        if not isinstance(actions, list) or not actions or any(
            not isinstance(name, str) or not name for name in actions
        ):
            findings.append(f"action grant {number} has no action names")
            continue
        key = canonical_scenario_key(scenario)
        for name in actions:
            grounding.setdefault(name, []).append(key)
    return grounding


def load_evidence(path_spec: str | None) -> dict[str, Any] | None:
    """Read a walk-evidence.json (or the directory holding it) for executed scenario evidence."""
    if not path_spec:
        return None
    path = Path(path_spec)
    if path.is_dir():
        path = path / "walk-evidence.json"
    if not path.is_file():
        sys.exit(f"build-walk-coverage: no executed-evidence record at {path_spec}")
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        sys.exit(f"build-walk-coverage: cannot read the executed-evidence record {path_spec}: {error}")
    if not isinstance(data, dict):
        sys.exit(f"build-walk-coverage: the executed-evidence record {path_spec} is not a JSON object")
    rows = data.get("scenarios")
    if not isinstance(rows, list):
        sys.exit(f"build-walk-coverage: {path_spec} has no scenarios list")
    index: dict[str, dict[str, Any]] = {}
    for row in rows:
        if not isinstance(row, dict):
            continue
        key = row.get("scenario")
        if not isinstance(key, str) or "::" not in key:
            continue
        index[canonical_scenario_key(key)] = row
    baseline = data.get("baseline")
    baseline_sha = baseline.get("git_sha") if isinstance(baseline, dict) else None
    target = data.get("target")
    return {
        "path": path_spec,
        "mode": data.get("mode"),
        "complete": data.get("complete") is True,
        "baseline_sha": baseline_sha if isinstance(baseline_sha, str) else None,
        "target": target if isinstance(target, dict) else None,
        "rows": index,
        "raw": data,
    }


def scenario_evidence(evidence: dict[str, Any] | None, scenario_key: str | None) -> dict[str, Any]:
    """The executed-evidence verdict for one grounded scenario.

    Only a job-backed row with a recorded `passed` result proves a route or action. A failed
    row is recorded evidence that refuses verification; an unavailable row, a missing row, a
    local-mode run id or a record without a job mode is not executed evidence at all.
    """
    result: dict[str, Any] = {
        "scenario": scenario_key,
        "state": "missing",
        "run_id": None,
        "result": None,
        "reason": "",
    }
    if scenario_key is None:
        result.update(state="ungrounded", reason="no grounded scenario")
        return result
    if evidence is None:
        result.update(
            state="missing-evidence-record",
            reason="no executed-evidence record supplied (--evidence)",
        )
        return result
    row = evidence.get("rows", {}).get(canonical_scenario_key(scenario_key))
    if row is None:
        result.update(state="missing", reason="no row in the executed-evidence record")
        return result
    outcome = row.get("result")
    run_id = row.get("run_id")
    result["result"] = outcome if isinstance(outcome, str) else None
    result["run_id"] = run_id if isinstance(run_id, str) and run_id.strip() else None
    if outcome == "unavailable":
        reason = row.get("reason")
        detail = reason.strip() if isinstance(reason, str) and reason.strip() else "no reason recorded"
        result.update(state="unavailable", reason=f"unavailable: {detail}")
        return result
    if outcome not in ("passed", "failed"):
        result.update(state="incomplete", reason=f"result {outcome!r} is not passed or failed")
        return result
    if result["run_id"] is None:
        result.update(state="no-run-id", reason="carries no run id")
        return result
    if result["run_id"].startswith("local-"):
        result.update(
            state="not-job-backed",
            reason=f"run id {result['run_id']} is not a job-backed media.run_gherkin run",
        )
        return result
    if evidence.get("mode") != "job":
        result.update(
            state="not-job-backed",
            reason=f"evidence mode {evidence.get('mode')!r} is not a job-backed media.run_gherkin run",
        )
        return result
    result["state"] = outcome
    if outcome == "failed":
        result["reason"] = f"executed scenario failed (run {result['run_id']})"
    return result


def combined_scenario_evidence(
    evidence: dict[str, Any] | None, scenarios: list[str]
) -> dict[str, Any]:
    """The verdict for one action granted to one or more grounding scenarios."""
    if not scenarios:
        return {
            "scenario": None,
            "state": "ungrounded",
            "run_id": None,
            "result": None,
            "reason": "no action-map grant and no approved exclusion",
        }
    verdicts = [scenario_evidence(evidence, scenario) for scenario in scenarios]
    for verdict in verdicts:
        if verdict["state"] != "passed":
            return verdict
    return dict(verdicts[0], reason="")


def parse_registry() -> dict[str, dict[str, str]]:
    """walk path -> {app, room, spec}, from the route files' constrained row syntax."""
    rows: dict[str, dict[str, str]] = {}
    if not ROUTE_DIR.is_dir():
        return rows
    for path in sorted(ROUTE_DIR.glob("*.js")):
        if path.name == "registry.js":
            continue
        text = path.read_text()
        for block in ROUTE_BLOCK_RE.findall(text):
            walk = ROUTE_FIELD["walk"].search(block)
            if not walk:
                continue
            row = {"file": path.relative_to(WALK).as_posix(), "walk": walk.group(1)}
            for key in ("app", "room", "spec"):
                m = ROUTE_FIELD[key].search(block)
                if not m:
                    sys.exit(
                        f"build-walk-coverage: {path.relative_to(ROOT)}: a route row has no {key}"
                    )
                row[key] = m.group(1)
            if row["walk"] in rows:
                sys.exit(f"build-walk-coverage: duplicate walk path {row['walk']}")
            rows[row["walk"]] = row
    return rows


CAPABILITIES: dict[str, re.Pattern[str]] = {
    # The capability, not a guessed file path (SPEC §6.1 fixes the seam's name and
    # responsibility, not the implementation's module layout). A rename must not flip the
    # status; the per-destination specs remain the proof that a destination is wired.
    "manifest": re.compile(r"\bmanifest\s*\("),
    "sheet": re.compile(r"\bopenAction\s*\("),
    "form": re.compile(r"\brenderSchemaForm\s*\("),
}


def detect_modules(sources: dict[str, str]) -> dict[str, bool]:
    """Capability detection over the walk's JavaScript sources (path -> text)."""
    text = "\n".join(sources.values())
    return {name: bool(pattern.search(text)) for name, pattern in CAPABILITIES.items()}


def walk_sources(root: Path) -> dict[str, str]:
    """The ship-able capability sources: a seam module, never a destination caller or a test.

    SPEC §6.1: destinations may import `api`, `forms`, `shell` and `router` — they consume the
    seam, they are not it. A token found only in a destination or a `*.test.js` proves a call,
    not the capability.
    """
    src = root / "src"
    if not src.is_dir():
        return {}
    sources: dict[str, str] = {}
    for path in sorted(src.rglob("*.js")):
        rel = path.relative_to(root).as_posix()
        if rel.startswith("src/destinations/") or path.name.endswith(".test.js"):
            continue
        sources[rel] = path.read_text()
    return sources


def modules_present() -> dict[str, bool]:
    return detect_modules(walk_sources(WALK))


def walk_action_names() -> set[str]:
    """The action names the walk's own source references.

    A destination names its action as a string literal (`ctx.hasAction("evals.list")`,
    `ctx.api.invoke("benchmarks.runs", …)`). A name found in a shipped source file is an
    affordance seam; a name found only in a `*.test.js` is a test, not a control, so tests are
    excluded exactly as the capability greps exclude them.
    """
    pattern = re.compile(r'"([a-z][a-z0-9_]*\.[a-z][a-z0-9_]*)"')
    found: set[str] = set()
    for path in (WALK / "src").rglob("*.js"):
        if path.name.endswith(".test.js"):
            continue
        found.update(pattern.findall(path.read_text()))
    return found


def web_action_names(census: dict[str, Any]) -> set[str]:
    """The census actions the operator console references.

    `apps/web` is the console; a census action named there and absent from the walk's source is
    the app-only row P4 dispositions. The check is a literal reference, the same proof class the
    capability greps use: a source seam, not a browser.
    """
    names = {row["name"] for row in census["actions"]}
    console = ROOT / "apps/web/src"
    found: set[str] = set()
    for path in console.rglob("*.rs"):
        text = path.read_text()
        for name in names:
            if f'"{name}"' in text:
                found.add(name)
    return found


def normalize_spec(file: str) -> str:
    """A Playwright report file as a walk-relative spec path.

    Measured on Playwright 1.65.0: the JSON report's `file` is relative to the config's
    `testDir` (`shell/entrance.spec.ts`), while the census holds the walk-relative path
    (`e2e/shell/entrance.spec.ts`); a report may also carry an absolute path. Normalise both.
    """
    path = file.replace("\\", "/")
    marker = "apps/walk/"
    if marker in path:
        path = path.split(marker, 1)[1]
    while path.startswith("./"):
        path = path[2:]
    if not path.startswith(SPEC_DIR.relative_to(WALK).as_posix() + "/"):
        path = f"{SPEC_DIR.relative_to(WALK).as_posix()}/{path}"
    return path


def load_report(path: str | None) -> set[str] | None:
    """The Playwright JSON report's passing spec files, relative to apps/walk; None without one."""
    if not path:
        return None
    p = Path(path)
    if not p.is_file():
        sys.exit(f"build-walk-coverage: no Playwright report at {path}")
    data = json.loads(p.read_text())
    passed: set[str] = set()

    def walk(suite: dict[str, Any], inherited: str) -> None:
        file = suite.get("file") or inherited
        for spec in suite.get("specs", []):
            if spec.get("ok") and file:
                passed.add(normalize_spec(file))
        for child in suite.get("suites", []):
            walk(child, file)

    for suite in data.get("suites", []):
        walk(suite, "")
    return passed


def build_coverage(
    census: dict[str, Any],
    registry: dict[str, dict[str, str]],
    exemptions: list[dict[str, Any]],
    passed: set[str] | None = None,
    committed: dict[str, Any] | None = None,
    modules: dict[str, bool] | None = None,
    evidence: dict[str, Any] | None = None,
    route_grounding: dict[str, str] | None = None,
    action_grounding: dict[str, list[str]] | None = None,
) -> dict[str, Any]:
    reported = passed is not None
    passed = passed or set()
    modules = modules if modules is not None else modules_present()
    route_grounding = route_grounding or {}
    action_grounding = action_grounding or {}
    today = dt.date.today()
    gaps: list[str] = []

    approved_surfaces: set[str] = set()
    expired: list[str] = []
    for ex in exemptions:
        surface = ex.get("surface", "")
        expires = ex.get("expires", "")
        valid = True
        if not ex.get("signer"):
            gaps.append(f"exemption {surface!r}: no signer")
            valid = False
        if surface not in (
            {row["pattern"] for row in census["routes"]}
            | {row["walk"] for row in census["routes"]}
            | {row["name"] for row in census["actions"]}
        ):
            gaps.append(f"exemption {surface!r}: not a census surface")
            valid = False
        disposition = ex.get("disposition", "exempt")
        if disposition not in ("plan", "exempt"):
            gaps.append(f"exemption {surface!r}: disposition {disposition!r} is not plan|exempt")
            valid = False
        try:
            when = dt.date.fromisoformat(expires)
        except ValueError:
            gaps.append(f"exemption {surface!r}: expires is not an ISO date")
            valid = False
            when = None
        if when is not None and when < today:
            expired.append(surface)
            gaps.append(f"exemption {surface!r}: expired {expires}")
            valid = False
        if valid and surface:
            approved_surfaces.add(surface)

    capability = {
        "manifest": bool(modules["manifest"]),
        "sheet": bool(modules["sheet"]),
        "form": bool(modules["form"]),
        "schema_rendered": bool(modules["manifest"] and modules["sheet"] and modules["form"]),
    }

    routes = []
    for row in census["routes"]:
        walk = row["walk"]
        reg = registry.get(walk)
        spec_present = (WALK / row["spec"]).is_file()
        scenario = route_grounding.get(walk) or route_grounding.get(row["pattern"])
        verdict = scenario_evidence(evidence, scenario)
        excluded = row["pattern"] in approved_surfaces or walk in approved_surfaces
        proxy_verified = bool(reg is not None and spec_present and row["spec"] in passed)
        if reg is None:
            status = "absent"
        else:
            if reg.get("app") != row["pattern"]:
                gaps.append(f"route {walk}: registry app {reg.get('app')!r} != {row['pattern']!r}")
            if reg.get("room") != row["room"]:
                gaps.append(f"route {walk}: registry room {reg.get('room')!r} != {row['room']!r}")
            if not spec_present:
                gaps.append(f"route {walk}: claims a spec but {row['spec']} is missing")
            if verdict["state"] == "passed":
                status = "verified"
            elif excluded:
                status = "excluded"
            else:
                status = "registered"
        routes.append(
            {
                **row,
                "status": status,
                "spec_present": spec_present,
                "registered": reg is not None,
                "grounded_scenario": scenario,
                "run_id": verdict.get("run_id") if status == "verified" else None,
                "result": verdict.get("result"),
                "evidence": verdict,
                "proxy_only": bool(proxy_verified and status == "registered"),
            }
        )

    # A committed claim the instrument cannot substantiate is the parity lie the census exists
    # to catch: `registered` with no row, `reachable` with no sheet.
    if committed:
        prior = {row["walk"]: row.get("status") for row in committed.get("routes", [])}
        for row in routes:
            claimed = prior.get(row["walk"], "absent")
            if claimed != "absent" and not row["registered"]:
                gaps.append(f"route {row['walk']}: committed status {claimed!r} has no registry row")
        prior_actions = {row["name"]: row.get("status") for row in committed.get("actions", [])}
        for row in census["actions"]:
            claimed = prior_actions.get(row["name"], "absent")
            if claimed in ("reachable", "schema-rendered") and not (
                modules["manifest"] and modules["sheet"] and modules["form"]
            ):
                gaps.append(
                    f"action {row['name']}: committed status {claimed!r} has no action-sheet module"
                )

    actions = []
    for row in census["actions"]:
        name = row["name"]
        scenarios = action_grounding.get(name, [])
        verdict = combined_scenario_evidence(evidence, scenarios)
        excluded = name in approved_surfaces
        if verdict["state"] == "passed":
            status = "verified"
        elif excluded:
            status = "excluded"
        elif not scenarios:
            status = "ungrounded"
        else:
            status = "registered"
        actions.append(
            {
                **row,
                "status": status,
                "grounded_scenario": verdict.get("scenario"),
                "run_id": verdict.get("run_id") if status == "verified" else None,
                "result": verdict.get("result"),
                "evidence": verdict,
                "proxy_only": bool(capability["schema_rendered"] and status == "registered"),
            }
        )

    unknown_rows = sorted(set(registry) - {row["walk"] for row in census["routes"]})
    for walk in unknown_rows:
        gaps.append(f"route {walk}: registry row is not in the frozen census")

    known_surfaces = {row["pattern"] for row in census["routes"]} | {
        row["name"] for row in census["actions"]
    } | {row["walk"] for row in census["routes"]}

    # P4 (#1457): every action the console references and the walk's source does not is
    # app-only. It carries a disposition — a walk source reference is the affordance; otherwise
    # the committed exemption record names it with a reason (a §4.2 plan or a deliberate
    # web-only surface). No app-only row stays unclassified.
    walk_names = walk_action_names()
    app_only = sorted(web_action_names(census) - walk_names)
    exempt_surfaces = {ex.get("surface", "") for ex in exemptions}
    for name in app_only:
        if name not in exempt_surfaces:
            gaps.append(f"action {name}: app-only and unclassified")

    # Live drift: the census is the comparator, so a changed source is reported and fails P6,
    # never silently absorbed.
    drift: dict[str, Any] = {}
    try:
        live_views = parse_routes(APP.read_text())
        action_files = sorted(ACTIONS_SRC.rglob("*.rs"))
        live_actions = {r["name"] for r in parse_attrs(action_files) + parse_manual(action_files)}
        census_routes = {row["pattern"] for row in census["routes"]}
        census_actions = {row["name"] for row in census["actions"]}
        live_routes = set(live_views)
        drift = {
            "live_routes": len(live_routes),
            "census_routes": len(census_routes),
            "live_actions": len(live_actions),
            "census_actions": len(census_actions),
            "missing_routes": sorted(live_routes - census_routes),
            "extra_routes": sorted(census_routes - live_routes),
            "missing_actions": sorted(live_actions - census_actions),
            "extra_actions": sorted(census_actions - live_actions),
        }
    except SystemExit as exc:
        drift = {"error": str(exc)}

    summary = {
        "routes_total": len(routes),
        "routes_absent": sum(1 for r in routes if r["status"] == "absent"),
        "routes_registered": sum(1 for r in routes if r["status"] == "registered"),
        "routes_verified": sum(1 for r in routes if r["status"] == "verified"),
        "routes_excluded": sum(1 for r in routes if r["status"] == "excluded"),
        "routes_verified_or_excluded": sum(
            1 for r in routes if r["status"] in ("verified", "excluded")
        ),
        "actions_total": len(actions),
        "actions_ungrounded": sum(1 for a in actions if a["status"] == "ungrounded"),
        "actions_registered": sum(1 for a in actions if a["status"] == "registered"),
        "actions_verified": sum(1 for a in actions if a["status"] == "verified"),
        "actions_excluded": sum(1 for a in actions if a["status"] == "excluded"),
        "actions_verified_or_excluded": sum(
            1 for a in actions if a["status"] in ("verified", "excluded")
        ),
        # P4 (#1457): the console-referenced, walk-absent set and its disposition coverage.
        "actions_app_only": len(app_only),
        "actions_app_only_unclassified": sum(1 for name in app_only if name not in exempt_surfaces),
    }

    evidence_block: dict[str, Any] | None = None
    if evidence is not None:
        rows = evidence.get("raw", {}).get("scenarios")
        rows = rows if isinstance(rows, list) else []
        counts = {
            "scenarios_total": len(rows),
            "scenarios_passed": 0,
            "scenarios_failed": 0,
            "scenarios_unavailable": 0,
            "scenarios_without_run": 0,
        }
        run_ids: dict[str, str] = {}
        for row in rows:
            if not isinstance(row, dict):
                continue
            key = row.get("scenario")
            if not isinstance(key, str) or "::" not in key:
                continue
            canonical = canonical_scenario_key(key)
            outcome = row.get("result")
            if outcome in ("passed", "failed"):
                counts[f"scenarios_{outcome}"] += 1
            elif outcome == "unavailable":
                counts["scenarios_unavailable"] += 1
            run_id = row.get("run_id")
            if isinstance(run_id, str) and run_id.strip():
                run_ids[canonical] = run_id
            elif outcome in ("passed", "failed"):
                counts["scenarios_without_run"] += 1
        evidence_block = {
            "record": evidence.get("path"),
            "mode": evidence.get("mode"),
            "complete": evidence.get("complete") is True,
            "baseline_sha": evidence.get("baseline_sha"),
            "target": evidence.get("target"),
            "counts": counts,
            "run_ids": run_ids,
        }

    proxy_routes = sum(
        1
        for row in census["routes"]
        if registry.get(row["walk"]) is not None
        and (WALK / row["spec"]).is_file()
        and row["spec"] in passed
    )
    proxy_actions = len(census["actions"]) if capability["schema_rendered"] else 0

    record_baseline = dict(census["baseline"])
    if evidence_block and isinstance(evidence_block.get("baseline_sha"), str):
        record_baseline["census_git_sha"] = record_baseline.get("git_sha")
        record_baseline["git_sha"] = evidence_block["baseline_sha"]

    return {
        "schema": 1,
        "baseline": record_baseline,
        "counts": census["counts"],
        "capability": capability,
        "method": {
            "routes": "executed evidence: a route is verified only when the scenario grounding it (@route in apps/walk/features) carries a job-backed run id and a recorded result of passed in walk-evidence.json; an approved exclusion marks it excluded; a passing Playwright spec file is not verification",
            "actions": "executed evidence: an action is verified only when the scenario granted to it in walk-action-map.json carries a job-backed run id and a recorded result of passed; an approved exclusion marks it excluded; the schema-rendered source seam is not verification",
            "verification": "a --gate=P6 --evidence run computes verified from the executed-evidence record; the committed record without executed evidence is the claim snapshot",
            "proxy_baseline": {
                "note": "spec-file and source-seam proxy counts are retained for one baseline only; proxy status no longer marks a route or action verified",
                "baseline_git_sha": census.get("baseline", {}).get("git_sha"),
                # Null, not 0, when no suite report was read (the live corpus runs no suite).
                "routes_proxy_verified": proxy_routes if reported else None,
                "actions_proxy_schema_rendered": proxy_actions,
            },
        },
        "evidence": evidence_block,
        "summary": summary,
        "routes": routes,
        "actions": actions,
        "drift": drift,
        "exemptions": {"count": len(exemptions), "expired": expired},
        "gaps": gaps,
    }


def strict_gaps(coverage: dict[str, Any]) -> list[str]:
    gaps = []
    for row in coverage["routes"]:
        if row["status"] in ("verified", "excluded"):
            continue
        reason = row.get("evidence", {}).get("reason") or "no job-backed run id and result"
        if row["status"] == "absent":
            gaps.append(f"route {row['walk']}: absent at P6; missing executed evidence")
        elif row.get("proxy_only"):
            gaps.append(
                f"route {row['walk']}: only spec-file proxy, missing executed evidence at P6 — {reason}"
            )
        else:
            gaps.append(
                f"route {row['walk']}: {row['status']} at P6; missing executed evidence — {reason}"
            )
    capability = coverage.get("capability") or {}
    if not capability.get("schema_rendered", False):
        gaps.append(
            "action sheet capability: manifest/sheet/form seam missing at P6; every action must be schema-rendered"
        )
    for row in coverage["actions"]:
        if row["status"] in ("verified", "excluded"):
            continue
        reason = row.get("evidence", {}).get("reason") or "no job-backed run id and result"
        if row["status"] == "ungrounded":
            gaps.append(
                f"action {row['name']}: missing executed evidence at P6 — no action-map grant and no approved exclusion"
            )
        elif row.get("proxy_only"):
            gaps.append(
                f"action {row['name']}: only source-seam proxy (schema-rendered), missing executed evidence at P6 — {reason}"
            )
        else:
            gaps.append(
                f"action {row['name']}: {row['status']} at P6; missing executed evidence — {reason}"
            )
    return gaps + drift_gaps(coverage)


def drift_gaps(coverage: dict[str, Any]) -> list[str]:
    """Every difference between the live sources and the frozen census."""
    drift = coverage.get("drift") or {}
    if drift.get("error"):
        return [f"drift check failed: {drift['error']}"]
    return [
        f"{key}: {item}"
        for key in ("missing_routes", "extra_routes", "missing_actions", "extra_actions")
        for item in drift.get(key, [])
    ]


def suite_gaps(coverage: dict[str, Any]) -> list[str]:
    """`--gate=suite`: what a build proves about itself before it is deployed.

    Everything P6 refuses except the executed evidence, which can only come from the deployed
    application (`.github/workflows/walk-live.yml`). In its place every registered route's spec
    must have run and passed in this build's own suite report.
    """
    gaps = []
    for row in coverage["routes"]:
        if row["status"] == "absent":
            gaps.append(f"route {row['walk']}: absent")
        elif row["status"] == "registered" and not row["proxy_only"]:
            gaps.append(
                f"route {row['walk']}: its spec {row['spec']} did not run and pass in this build's suite"
            )
    if not (coverage.get("capability") or {}).get("schema_rendered", False):
        gaps.append("action sheet capability: manifest/sheet/form seam missing")
    for row in coverage["actions"]:
        if row["status"] == "ungrounded":
            gaps.append(f"action {row['name']}: no action-map grant and no approved exclusion")
    return gaps + drift_gaps(coverage)


def unverified_gaps(coverage: dict[str, Any]) -> list[str]:
    """Every route or action not proven by executed scenario evidence and not excluded.

    `--require-verified` rejects a spec-file proxy (`proxy_only` route) and a source-seam proxy
    (`proxy_only` action) exactly as it rejects a missing or failed scenario run.
    """
    gaps: list[str] = []
    for row in coverage["routes"]:
        if row["status"] in ("verified", "excluded", "absent"):
            continue
        reason = row.get("evidence", {}).get("reason") or "no job-backed run id and result"
        if row.get("proxy_only"):
            gaps.append(
                f"route {row['walk']}: only spec-file proxy, missing executed evidence — {reason}"
            )
        else:
            gaps.append(f"route {row['walk']}: missing executed evidence — {reason}")
    for row in coverage["actions"]:
        if row["status"] in ("verified", "excluded"):
            continue
        reason = row.get("evidence", {}).get("reason") or "no job-backed run id and result"
        if row["status"] == "ungrounded":
            gaps.append(
                f"action {row['name']}: missing executed evidence — no action-map grant and no approved exclusion"
            )
        elif row.get("proxy_only"):
            gaps.append(
                f"action {row['name']}: only source-seam proxy (schema-rendered), missing executed evidence — {reason}"
            )
        else:
            gaps.append(f"action {row['name']}: missing executed evidence — {reason}")
    return gaps


def evidence_gaps(coverage: dict[str, Any]) -> list[str]:
    """The executed-evidence record itself: job mode, run ids, and the baseline git sha."""
    evidence = coverage.get("evidence")
    if not isinstance(evidence, dict):
        return []
    gaps: list[str] = []
    if evidence.get("mode") != "job":
        gaps.append(
            f"executed evidence: mode {evidence.get('mode')!r} is not a job-backed media.run_gherkin run"
        )
    if evidence.get("complete") is not True:
        gaps.append("executed evidence: the record is incomplete: the corpus stopped before its end")
    if not evidence.get("run_ids"):
        gaps.append("executed evidence: the record carries no job-backed run ids")
    baseline = evidence.get("baseline_sha")
    if not isinstance(baseline, str) or not re.fullmatch(r"[0-9a-f]{40}", baseline):
        gaps.append("executed evidence: the record carries no baseline git sha")
    return gaps


def write_coverage(coverage: dict[str, Any]) -> None:
    COVERAGE.write_text(json.dumps(coverage, indent=2) + "\n")


def self_test() -> int:
    """The rule matrix, with synthetic fixtures. No repo state, no clock dependence."""
    failures: list[str] = []

    def ok(cond: bool, label: str) -> None:
        if not cond:
            failures.append(label)

    # The parser shapes: an attribute, a direct manual struct, a helper call, a const name.
    attr = """
    #[crate::action(
        name = "lessons.propose", version = 1, kind = "internal",
        scopes = ["lessons:write"], idempotent = false, timeout_ms = 30000,
        effect = "write", confirm = "none", tenancy = "tenant"
    )]
    """
    meta = action_meta_from_attr(ATTR_RE.findall(attr)[0])
    ok(meta["effect"] == "write" and meta["scopes"] == ["lessons:write"], "attr meta")
    manual = """
    fn echo_spec() -> ActionSpec {
        ActionSpec { name: "fixtures.echo", kind: ActionKind::External,
            scopes: &[Scope::ActionsRead], idempotent: true, timeout_ms: 30_000,
            effect: Effect::Read, confirm: Confirm::None, tenancy: Tenancy::Tenant }
    }
    inventory::submit! { ActionRegistration::new(echo_spec) }
    """
    ok(manual_name(manual, manual) == "fixtures.echo", "manual struct name")
    helper = """
    fn check() -> ActionSpec { spec("lean4.check", "/api/check", 125_000, check_input) }
    inventory::submit! { ActionRegistration::new(check) }
    """
    ok(manual_name("spec(\"lean4.check\", \"/api/check\", 125_000, check_input)", helper)
       == "lean4.check", "manual helper name")
    ok(resolve_const('const TOOLS_CALL: &str = "tools.call";', "TOOLS_CALL") == "tools.call",
       "manual const name")
    wrapped = """
    fn tools_dispatch() -> ActionSpec {
        ActionSpec { name: Cow::Borrowed(DISPATCH_ACTION), kind: ActionKind::Internal }
    }
    inventory::submit! { ActionRegistration::new(tools_dispatch) }
    const DISPATCH_ACTION: &str = "tools.dispatch";
    """
    ok(manual_name(wrapped, wrapped) == "tools.dispatch", "manual wrapped const name")

    census = {
        "baseline": {"date": "2026-01-01", "git_sha": "0" * 40},
        "counts": {"routes": 1, "actions": 1, "attrs": 1, "manual": 0},
        "routes": [{"pattern": "/x", "walk": "/x", "view": "X", "room": "portfolio",
                    "owner": "G0", "spec": "e2e/shell/entrance.spec.ts", "status": "absent"}],
        "actions": [{"name": "x.read", "source": "attr", "kind": "internal",
                     "effect": "read", "confirm": "none", "tenancy": "tenant",
                     "idempotent": True, "timeout_ms": 1, "scopes": ["x:read"],
                     "metadata_complete": True, "status": "absent"}],
    }
    registry = {"/x": {"walk": "/x", "app": "/x", "room": "portfolio",
                            "spec": "e2e/shell/entrance.spec.ts", "file": "src/router/routes/core.js"}}
    missing_spec_census = {
        **census,
        "routes": [{**census["routes"][0], "spec": "e2e/x/missing.spec.ts"}],
    }
    def non_drift(gaps: list[str]) -> list[str]:
        return [g for g in gaps if not g.startswith(
            ("missing_routes:", "extra_routes:", "missing_actions:", "extra_actions:",
             "drift check failed:"))]
    no_caps = {"manifest": False, "sheet": False, "form": False}
    all_caps = {"manifest": True, "sheet": True, "form": True}
    scenario_key = "apps/walk/features/x.feature::/x opens"
    route_grounding = {"/x": scenario_key}
    action_grounding = {"x.read": [scenario_key]}
    baseline = "a" * 40

    def make_evidence(rows: list[dict] | None = None, mode: str = "job",
                      baseline_sha: str | None = baseline) -> dict:
        if rows is None:
            rows = [{"scenario": scenario_key, "run_id": "job-1", "result": "passed",
                     "report": "artifacts/report.json"}]
        return {
            "path": "walk-evidence.json",
            "mode": mode,
            "complete": True,
            "baseline_sha": baseline_sha,
            "target": {"origin": "https://walk.example", "identity": "deployed Keycloak login"},
            "rows": {canonical_scenario_key(r["scenario"]): r for r in rows},
            "raw": {"scenarios": rows},
        }

    evidence = make_evidence()
    base = build_coverage(
        census, {}, [], committed=None, modules=no_caps,
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(base["gaps"] == [], "clean baseline has no gaps")
    ok(any("absent at P6" in g for g in strict_gaps(base)), "P6 fails an absent route")

    claim = {"routes": [{"walk": "/x", "status": "registered"}], "actions": []}
    gaps = build_coverage(
        census, {}, [], committed=claim, modules=no_caps,
        route_grounding=route_grounding, action_grounding=action_grounding,
    )["gaps"]
    ok(any("has no registry row" in g for g in gaps), "failure 1: claim without a row")

    gaps = build_coverage(
        missing_spec_census, registry, [], committed=None, modules=no_caps,
        route_grounding=route_grounding, action_grounding=action_grounding,
    )["gaps"]
    ok(any("claims a spec" in g for g in gaps), "failure 3: registered route without its spec")

    action_claim = {"routes": [], "actions": [{"name": "x.read", "status": "reachable"}]}
    gaps = build_coverage(
        census, {}, [], committed=action_claim, modules=no_caps,
        route_grounding=route_grounding, action_grounding=action_grounding,
    )["gaps"]
    ok(any("has no action-sheet module" in g for g in gaps), "failure 2: action claim without a sheet")

    # Executed evidence: a passed job-backed scenario marks the route and action verified.
    verified = build_coverage(
        census, registry, [], passed={"e2e/shell/entrance.spec.ts"}, modules=all_caps,
        evidence=evidence, route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(verified["routes"][0]["status"] == "verified", "evidence: route verified by a passed run")
    ok(verified["routes"][0]["run_id"] == "job-1", "evidence: route carries its run id")
    ok(verified["actions"][0]["status"] == "verified", "evidence: action verified by a passed run")
    ok(verified["actions"][0]["run_id"] == "job-1", "evidence: action carries its run id")
    ok(verified["summary"]["routes_verified"] == 1, "summary: verified route count")
    ok(verified["summary"]["routes_verified_or_excluded"] == 1,
       "summary: route verified-or-excluded count")
    ok(verified["summary"]["actions_verified"] == 1, "summary: verified action count")
    ok(verified["summary"]["actions_verified_or_excluded"] == 1,
       "summary: action verified-or-excluded count")
    ok(verified["evidence"]["baseline_sha"] == baseline, "evidence: baseline sha recorded")
    ok(verified["evidence"]["counts"]["scenarios_passed"] == 1, "evidence: scenario counts recorded")
    ok(verified["evidence"]["run_ids"] == {scenario_key: "job-1"},
       "evidence: run ids recorded per scenario")
    ok(non_drift(strict_gaps(verified)) == [], "evidence: P6 accepts executed evidence")
    ok(unverified_gaps(verified) == [], "evidence: require-verified accepts executed evidence")
    ok(evidence_gaps(verified) == [], "evidence: complete record has no evidence gap")
    for state in (False, None):
        cut = {**verified, "evidence": {**verified["evidence"], "complete": state}}
        ok(any("incomplete" in g for g in evidence_gaps(cut)),
           f"evidence: a record with complete={state} is refused")

    # A spec-file proxy alone is refused by both --require-verified and P6, naming route/action.
    proxy = build_coverage(
        census, registry, [], passed={"e2e/shell/entrance.spec.ts"}, modules=all_caps,
        evidence=None, route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(proxy["routes"][0]["status"] == "registered", "proxy: a passing spec file is not verified")
    ok(proxy["actions"][0]["status"] == "registered", "proxy: a source seam is not verified")
    ok(proxy["routes"][0]["proxy_only"] is True, "proxy: route marked proxy_only")
    ok(proxy["actions"][0]["proxy_only"] is True, "proxy: action marked proxy_only")
    proxy_unverified = unverified_gaps(proxy)
    ok(any("route /x" in g and "only spec-file proxy" in g and "missing executed evidence" in g
           for g in proxy_unverified), "proxy: require-verified refuses proxy route by name")
    ok(any("action x.read" in g and "only source-seam proxy" in g and "missing executed evidence" in g
           for g in proxy_unverified), "proxy: require-verified refuses proxy action by name")
    proxy_strict = strict_gaps(proxy)
    ok(any("route /x" in g and "missing executed evidence" in g for g in proxy_strict),
       "proxy: P6 refuses proxy route by name")
    ok(any("action x.read" in g and "missing executed evidence" in g for g in proxy_strict),
       "proxy: P6 refuses proxy action by name")
    # Proxy counts live only in the method block for one baseline.
    ok(proxy["method"]["proxy_baseline"]["routes_proxy_verified"] == 1,
       "proxy: route proxy count in method block")
    ok(proxy["method"]["proxy_baseline"]["actions_proxy_schema_rendered"] == 1,
       "proxy: action proxy count in method block")
    ok("actions_schema_rendered" not in proxy["summary"],
       "proxy: no proxy count in summary")
    ok("verified" not in [r["status"] for r in proxy["routes"]],
       "proxy: proxy status never verified")

    # The pre-merge gate: this build's own suite, never live evidence, and nothing else loosened.
    ok(non_drift(suite_gaps(proxy)) == [], "suite: a passing spec in this build is accepted")
    unrun = build_coverage(
        census, registry, [], passed=set(), modules=all_caps,
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(any("route /x" in g and "did not run and pass" in g for g in suite_gaps(unrun)),
       "suite: a route whose spec did not pass is refused by name")
    ok(any("route /x: absent" in g for g in suite_gaps(base)), "suite: an absent route is refused")
    ok(any("action sheet capability" in g for g in suite_gaps(base)),
       "suite: a missing action-sheet seam is refused")
    ungrounded = build_coverage(
        census, registry, [], passed={"e2e/shell/entrance.spec.ts"}, modules=all_caps,
        route_grounding=route_grounding, action_grounding={},
    )
    ok(any("action x.read: no action-map grant" in g for g in suite_gaps(ungrounded)),
       "suite: an ungrounded action is refused")
    ok("missing_actions: y" in suite_gaps({**proxy, "drift": {"missing_actions": ["y"]}}),
       "suite: drift from the frozen census is refused")
    no_report = build_coverage(
        census, registry, [], modules=all_caps, evidence=evidence,
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(no_report["method"]["proxy_baseline"]["routes_proxy_verified"] is None,
       "proxy: no suite report reads as null, not as zero")

    # A failed, unavailable, run-id-less, local-mode or mode-local run never verifies.
    failed = build_coverage(
        census, registry, [], passed={"e2e/shell/entrance.spec.ts"}, modules=all_caps,
        evidence=make_evidence([{"scenario": scenario_key, "run_id": "job-2",
                                 "result": "failed", "report": "artifacts/report.json"}]),
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(failed["routes"][0]["status"] == "registered", "evidence: failed run does not verify route")
    ok(any("route /x" in g and "missing executed evidence" in g and "failed" in g
           for g in unverified_gaps(failed)), "evidence: failed run refused naming route and reason")
    ok(any("action x.read" in g and "missing executed evidence" in g
           for g in unverified_gaps(failed)), "evidence: failed run refused naming action")

    unavailable = build_coverage(
        census, registry, [], modules=all_caps,
        evidence=make_evidence([{"scenario": scenario_key, "result": "unavailable",
                                 "reason": "the pod cannot reach the origin"}]),
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(unavailable["routes"][0]["status"] == "registered",
       "evidence: unavailable scenario does not verify")
    ok(any("unavailable" in g and "route /x" in g for g in unverified_gaps(unavailable)),
       "evidence: unavailable reason named")

    no_run = build_coverage(
        census, registry, [], modules=all_caps,
        evidence=make_evidence([{"scenario": scenario_key, "result": "passed"}]),
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(no_run["routes"][0]["status"] == "registered", "evidence: passed row without run id refused")
    ok(any("carries no run id" in g for g in unverified_gaps(no_run)),
       "evidence: missing run id named")

    local_run = build_coverage(
        census, registry, [], modules=all_caps,
        evidence=make_evidence([{"scenario": scenario_key, "run_id": "local-x-1",
                                 "result": "passed"}]),
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(local_run["routes"][0]["status"] == "registered",
       "evidence: a local-mode run id is not job-backed")
    ok(any("not a job-backed" in g for g in unverified_gaps(local_run)),
       "evidence: local run id refusal named")

    mode_local = build_coverage(
        census, registry, [], modules=all_caps,
        evidence=make_evidence(mode="local"),
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(mode_local["routes"][0]["status"] == "registered",
       "evidence: a mode=local record is not job-backed")
    ok(any("not a job-backed" in g for g in unverified_gaps(mode_local)),
       "evidence: mode local refusal named")
    ok(any("mode 'local'" in g for g in evidence_gaps(mode_local)),
       "evidence: evidence gap names the non-job mode")

    no_baseline = build_coverage(
        census, registry, [], modules=all_caps,
        evidence=make_evidence(baseline_sha=None),
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(any("no baseline git sha" in g for g in evidence_gaps(no_baseline)),
       "evidence: missing baseline sha named")

    # An approved exclusion covers the surface without executed evidence; signed and unexpired.
    exclusions = [
        {"surface": "/x", "disposition": "plan", "reason": "fixture plan",
         "signer": "fixture", "expires": "2099-01-01"},
        {"surface": "x.read", "disposition": "exempt", "reason": "fixture exempt",
         "signer": "fixture", "expires": "2099-01-01"},
    ]
    excluded_cov = build_coverage(
        census, registry, exclusions, committed=None, modules=all_caps,
        evidence=None, route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(excluded_cov["routes"][0]["status"] == "excluded", "exclusion: route marked excluded")
    ok(excluded_cov["actions"][0]["status"] == "excluded", "exclusion: action marked excluded")
    ok(excluded_cov["summary"]["routes_excluded"] == 1, "exclusion: route excluded count")
    ok(excluded_cov["summary"]["actions_excluded"] == 1, "exclusion: action excluded count")
    ok(non_drift(strict_gaps(excluded_cov)) == [], "exclusion: P6 accepts an approved exclusion")
    ok(unverified_gaps(excluded_cov) == [], "exclusion: require-verified accepts an exclusion")
    ok(evidence_gaps(excluded_cov) == [], "exclusion: no evidence record needed for exclusion")

    # An expired or unsigned exclusion is not approved.
    expired_ex = [{"surface": "/x", "disposition": "plan", "reason": "r", "signer": "s",
                   "expires": "2000-01-01"},
                  {"surface": "x.read", "disposition": "plan", "reason": "r", "signer": "",
                   "expires": "2999-01-01"}]
    refused_ex = build_coverage(
        census, registry, expired_ex, committed=None, modules=all_caps,
        evidence=None, route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(refused_ex["routes"][0]["status"] == "registered",
       "exclusion: expired exclusion does not exclude route")
    ok(refused_ex["actions"][0]["status"] == "registered",
       "exclusion: unsigned exclusion does not exclude action")
    ok(any("expired" in g for g in refused_ex["gaps"]), "failure 4: expired exemption")
    ok(any("no signer" in g for g in refused_ex["gaps"]), "exclusion: unsigned named")

    # Failure 5 (#1457): an app-only action must carry a disposition. The two source scans are
    # patched to the fixture so the case needs no repo source; the exemption row is the plan.
    global web_action_names, walk_action_names
    saved_web, saved_walk = web_action_names, walk_action_names
    try:
        web_action_names = lambda _census: {"x.read"}
        walk_action_names = lambda: set()
        gaps = build_coverage(census, {}, [], committed=None, modules=no_caps)["gaps"]
        ok(any("x.read: app-only and unclassified" in g for g in gaps),
           "failure 5: app-only action without a disposition")
        dispositioned = [{"surface": "x.read", "disposition": "plan", "reason": "fixture plan",
                          "signer": "fixture", "expires": "2099-01-01"}]
        gaps = build_coverage(census, {}, dispositioned, committed=None, modules=no_caps)["gaps"]
        ok(not any("app-only and unclassified" in g for g in gaps),
           "failure 5: dispositioned action is classified")
    finally:
        web_action_names, walk_action_names = saved_web, saved_walk

    # The scenario key normalisation joins corpus, grants and evidence regardless of path prefix.
    ok(canonical_scenario_key("./features/x.feature::/x opens") == scenario_key,
       "key: features/ prefix normalised")
    ok(canonical_scenario_key("apps/walk/features/x.feature::/x opens") == scenario_key,
       "key: walk-relative path unchanged")
    ok(canonical_scenario_key("x.feature::/x opens") == scenario_key,
       "key: bare feature filename normalised")

    # Capability detection: the seam's capability, wherever the implementation puts it.
    caps = detect_modules({
        "src/api/client.js": "  async manifest() {\n    return this.request(\"/api/actions\");\n  }",
        "src/shell/shell.js": "  async openAction(name, options = {}) {",
        "src/forms/schema.js": "export function renderSchemaForm(schema, options) {",
    })
    ok(caps == all_caps, "capability: the delivered shapes are detected")
    ok(detect_modules({"src/shell/renamed-sheet.js": "openAction(name)"})["sheet"],
       "capability: a renamed module is not a false negative")
    ok(not detect_modules({"src/api/client.js": "function manifestThing() {"})["manifest"],
       "capability: a lookalike token is not a false positive")

    # The measured report shape (Playwright 1.65.0): relative to testDir, not to the config.
    ok(normalize_spec("shell/entrance.spec.ts") == "e2e/shell/entrance.spec.ts",
       "report: a testDir-relative file gains the e2e prefix")
    ok(normalize_spec("e2e/shell/entrance.spec.ts") == "e2e/shell/entrance.spec.ts",
       "report: an already walk-relative file is unchanged")
    ok(normalize_spec("/home/runner/work/conveyor/conveyor/apps/walk/e2e/x/x.spec.ts")
       == "e2e/x/x.spec.ts", "report: an absolute file is made walk-relative")

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "src/destinations").mkdir(parents=True)
        (root / "src/shell").mkdir(parents=True)
        (root / "src/destinations/x.js").write_text("ctx.shell.openAction(name)\n")
        (root / "src/shell/shell.test.js").write_text("openAction(name)\n")
        ok(not detect_modules(walk_sources(root))["sheet"],
           "capability: a destination caller or a test is not the seam")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "src/shell").mkdir(parents=True)
        (root / "src/shell/renamed-sheet.js").write_text("async openAction(name, options = {}) {\n")
        ok(detect_modules(walk_sources(root))["sheet"],
           "capability: a seam module under a new name still is")
    with_caps = build_coverage(
        census, registry, [], modules=all_caps, evidence=evidence,
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(with_caps["actions"][0]["status"] == "verified",
       "capability: executed evidence verifies an action with the sheet present")
    ok(with_caps["capability"]["schema_rendered"] is True,
       "capability: schema-rendered capability is reported")
    without_caps = build_coverage(
        census, registry, [], modules=no_caps, evidence=evidence,
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(any("action sheet capability" in g for g in strict_gaps(without_caps)),
       "capability: P6 refuses a missing action-sheet seam")
    ok(proxy["actions"][0]["proxy_only"] is True, "capability: schema-rendered seam is proxy only")
    no_caps_proxy = build_coverage(
        census, registry, [], modules=no_caps, evidence=None,
        route_grounding=route_grounding, action_grounding=action_grounding,
    )
    ok(no_caps_proxy["actions"][0]["proxy_only"] is False,
       "capability: absent seam is not a proxy pass")

    a = json.dumps(verified, sort_keys=True)
    b = json.dumps(build_coverage(
        census, registry, [], passed={"e2e/shell/entrance.spec.ts"}, modules=all_caps,
        evidence=evidence, route_grounding=route_grounding, action_grounding=action_grounding,
    ), sort_keys=True)
    ok(a == b, "deterministic output")

    for label in failures:
        print(f"FAIL: {label}")
    print(f"{len(failures)} failing")
    return 1 if failures else 0


def check_building(census: dict[str, Any]) -> list[str]:
    """The nine-floor building map's invariants (ECS §5, issue #1283 P2.1).

    Nine levels; every census route has exactly one home room; stairs connect only
    adjacent levels; the lift stops at all nine; one andon cord on every level below
    the highest, and none on the highest (Strategic 2 has no Change Management side).
    """
    if not BUILDING.is_file():
        return [f"{BUILDING.relative_to(ROOT)} is missing"]
    try:
        building = json.loads(BUILDING.read_text())
    except json.JSONDecodeError as exc:
        return [f"{BUILDING.relative_to(ROOT)}: {exc}"]

    gaps: list[str] = []
    floors = building.get("floors") or []
    rooms = building.get("rooms") or []
    links = building.get("links") or []
    cords = building.get("cords") or []

    # The floors: nine, unique, indices contiguous from zero.
    if len(floors) != 9:
        gaps.append(f"building: {len(floors)} floors, expected 9")
    ids = [f.get("id") for f in floors]
    if len(set(ids)) != len(ids):
        gaps.append("building: duplicate floor id")
    indices = sorted(f.get("index") for f in floors)
    if indices != list(range(len(floors))):
        gaps.append(f"building: floor indices {indices} are not contiguous from 0")
    by_id = {f["id"]: f for f in floors if f.get("id")}

    # The rooms: every census home room exists exactly once and is marked home.
    room_ids = [r.get("id") for r in rooms]
    if len(set(room_ids)) != len(room_ids):
        gaps.append("building: duplicate room id")
    home = {r["id"] for r in rooms if r.get("home")}
    for room in rooms:
        if room.get("floor") not in by_id:
            gaps.append(f"building: room {room.get('id')} sits on unknown floor {room.get('floor')}")

    census_rooms = {row["room"] for row in census.get("routes", [])}
    for room in sorted(census_rooms - home):
        gaps.append(f"building: census home room {room!r} is not a home room in the map")
    for room in sorted(home - census_rooms):
        gaps.append(f"building: home room {room!r} is claimed by no census route")

    # The vertical links: a stair joins adjacent floors; the lift stops at all nine.
    lifts = [l for l in links if l.get("kind") == "lift"]
    if not lifts:
        gaps.append("building: no lift")
    for link in lifts:
        served = set(link.get("floors") or [])
        if served != set(by_id):
            missing = sorted(set(by_id) - served)
            gaps.append(f"building: lift {link.get('id')} does not stop at {missing}")
    for link in links:
        if link.get("kind") != "stair":
            continue
        served = link.get("floors") or []
        if len(served) != 2:
            gaps.append(f"building: stair {link.get('id')} joins {len(served)} floors, expected 2")
            continue
        unknown = [f for f in served if f not in by_id]
        if unknown:
            gaps.append(f"building: stair {link.get('id')} names unknown floors {unknown}")
            continue
        a, b = (by_id[f]["index"] for f in served)
        if abs(a - b) != 1:
            gaps.append(f"building: stair {link.get('id')} joins non-adjacent floors {served}")

    # The andon cords: every floor below the highest has exactly one; the highest
    # floor has none (ECS §3, plan F-UI1; Strategic 2 has no Change Management side,
    # SPEC §4.1).
    cord_floors = [c.get("floor") for c in cords]
    if len(set(cord_floors)) != len(cord_floors):
        gaps.append("building: two andon cords on one floor")
    for floor in sorted({c for c in cord_floors if c not in by_id}):
        gaps.append(f"building: andon cord on unknown floor {floor}")
    if by_id:
        top_index = max(f["index"] for f in by_id.values())
        for fid in sorted(by_id, key=lambda f: by_id[f]["index"]):
            count = cord_floors.count(fid)
            if by_id[fid]["index"] < top_index and count == 0:
                gaps.append(f"building: floor {fid} has no andon cord")
            elif by_id[fid]["index"] == top_index and count:
                gaps.append(f"building: top floor {fid} must not have an andon cord")
    return gaps


def check_game(census: dict[str, Any]) -> list[str]:
    """The game's destination registry against the census (P6.1, issue #1283).

    One game row per census route, and no row the census does not carry: the registry is a
    derived copy, so a route added to or removed from the census must move here too. The view
    and room must match the census row — a screen filed under the wrong room is reachable from
    the wrong floor, which the browser specs would not catch for a route they do not open.
    """
    if not DESTINATIONS.is_file():
        return [f"{DESTINATIONS.relative_to(ROOT)} is missing"]
    try:
        document = json.loads(DESTINATIONS.read_text())
    except json.JSONDecodeError as exc:
        return [f"{DESTINATIONS.relative_to(ROOT)}: {exc}"]

    rows = document.get("routes") or []
    gaps: list[str] = []
    by_path: dict[str, dict[str, Any]] = {}
    for row in rows:
        path = row.get("path")
        if not isinstance(path, str) or path == "":
            gaps.append("destinations: a row has no path")
            continue
        if path in by_path:
            gaps.append(f"destinations: duplicate path {path!r}")
        by_path[path] = row

    census_rows = {route["walk"]: route for route in census.get("routes", [])}
    for path in sorted(set(census_rows) - set(by_path)):
        gaps.append(f"destinations: census route {path!r} has no game row")
    for path in sorted(set(by_path) - set(census_rows)):
        gaps.append(f"destinations: game row {path!r} is not a census route")
    for path in sorted(set(census_rows) & set(by_path)):
        want = census_rows[path]
        have = by_path[path]
        for field in ("view", "room", "owner"):
            if have.get(field) != want.get(field):
                gaps.append(
                    f"destinations: {path!r} {field} is {have.get(field)!r}, census says {want.get(field)!r}"
                )
    gaps += check_screens(census)
    return gaps


def check_screens(census: dict[str, Any]) -> list[str]:
    """The game's screen catalog against the census (P6.1, issue #1283).

    Every census route has exactly one screen row, every screen has a floor §4.1 places it
    on, and every action a screen names is an action the frozen census carries — the console
    plus the catalog must not invent a read. A screen with no reads must carry its honest
    gate note, and the manifest console must exist (every granted action describable).
    """
    if not SCREENS.is_file():
        return [f"{SCREENS.relative_to(ROOT)} is missing"]
    try:
        document = json.loads(SCREENS.read_text())
    except json.JSONDecodeError as exc:
        return [f"{SCREENS.relative_to(ROOT)}: {exc}"]

    screens = document.get("screens") or []
    census_paths = {route["walk"] for route in census.get("routes", [])}
    actions = {action["name"] for action in census.get("actions", [])}
    gaps: list[str] = []
    by_path: dict[str, dict[str, Any]] = {}
    for screen in screens:
        path = screen.get("path")
        if not isinstance(path, str) or path == "":
            gaps.append("screens: a row has no path")
            continue
        if path in by_path:
            gaps.append(f"screens: duplicate path {path!r}")
        by_path[path] = screen

    for path in sorted(census_paths - set(by_path)):
        gaps.append(f"screens: census route {path!r} has no screen")
    for path in sorted(set(by_path) - census_paths):
        gaps.append(f"screens: row {path!r} is not a census route")

    console = 0
    for path in sorted(set(by_path) & census_paths):
        screen = by_path[path]
        level = screen.get("level")
        if not isinstance(level, int) or not 0 <= level <= 8:
            gaps.append(f"screens: {path!r} level is {level!r}, expected 0..8")
        reads = list(screen.get("reads") or [])
        for section in screen.get("sections") or []:
            kind = section.get("kind")
            if kind == "board":
                reads.extend([section.get("board") or {}, section.get("cards") or {}])
                for action in (section.get("card_actions") or []) + (
                    section.get("lane_actions") or []
                ):
                    if action.get("action") not in actions:
                        gaps.append(
                            f"screens: {path!r} board action {action.get('action')!r} "
                            "is not a census action"
                        )
            elif kind == "table":
                reads.append(section)
            else:
                gaps.append(f"screens: {path!r} has an unknown section kind {kind!r}")
        for read in reads:
            action = read.get("action")
            get = read.get("get")
            if bool(action) == bool(get):
                gaps.append(f"screens: {path!r} a read is exactly one of action/get")
            if action and action not in actions:
                gaps.append(f"screens: {path!r} read {action!r} is not a census action")
            if get and not str(get).startswith("/api/"):
                gaps.append(f"screens: {path!r} get {get!r} is not an /api path")
        write = screen.get("write")
        if write and write.get("action") not in actions:
            gaps.append(f"screens: {path!r} write {write.get('action')!r} is not a census action")
        if not reads and not screen.get("note"):
            gaps.append(f"screens: {path!r} has no reads and no honest gate note")
        if screen.get("console"):
            console += 1
    if console == 0:
        gaps.append("screens: no screen carries the action console (every action reachable)")
    return gaps


def main(argv: list[str] | None = None) -> int:
    global SCOPE_MAP
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--freeze", action="store_true", help="write the census from sources")
    mode.add_argument("--check", action="store_true", help="validate the committed record")
    mode.add_argument("--write", action="store_true", help="write the coverage record")
    mode.add_argument("--print", action="store_true", help="print the coverage record")
    mode.add_argument("--self-test", action="store_true", help="run the rule matrix")
    parser.add_argument("--gate", choices=["P6", "suite"],
                        help="P6: the strict completeness gate over live evidence; "
                             "suite: the same without it, over this build's --report")
    parser.add_argument(
        "--require-verified",
        action="store_true",
        help="fail when a route or action lacks job-backed executed scenario evidence and no approved exclusion",
    )
    parser.add_argument(
        "--game",
        action="store_true",
        help="with --check: prove the game's destination registry equals the census routes",
    )
    parser.add_argument("--baseline", help="the code baseline sha for --freeze")
    parser.add_argument(
        "--report",
        help="a Playwright JSON report; its spec-file pass count is kept in the method proxy baseline only",
    )
    parser.add_argument(
        "--evidence",
        help="walk-evidence.json (or its directory) recording the executed media.run_gherkin scenarios",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if args.gate == "suite" and (args.evidence or args.require_verified or not args.report):
        parser.error("--gate=suite reads --report only; live evidence is judged by --gate=P6")

    SCOPE_MAP = parse_scope_map(spec_source())

    if args.freeze:
        census = freeze(args.baseline)
        freeze_findings: list[str] = []
        route_grounding = load_route_grounding(FEATURES, freeze_findings)
        action_grounding = load_action_grounding(ACTION_MAP, freeze_findings)
        coverage = build_coverage(
            census,
            parse_registry(),
            load_exemptions(),
            load_report(args.report),
            evidence=load_evidence(args.evidence),
            route_grounding=route_grounding,
            action_grounding=action_grounding,
        )
        write_coverage(coverage)
        print_summary(coverage)
        return 1 if coverage["gaps"] else 0

    evidence = load_evidence(args.evidence)
    grounding_findings: list[str] = []
    route_grounding = load_route_grounding(FEATURES, grounding_findings)
    action_grounding = load_action_grounding(ACTION_MAP, grounding_findings)

    census = load_census()
    if args.check:
        # P2.1: the building map is part of the committed record, so --check proves it.
        building_gaps = check_building(census)
        for gap in building_gaps:
            print(gap)
        if building_gaps:
            print(f"build-walk-coverage: {len(building_gaps)} building failure(s)")
            return 1
        if args.game:
            # P6.1: the game's registry is a derived copy of the census; prove it has not drifted.
            game_gaps = check_game(census)
            for gap in game_gaps:
                print(gap)
            if game_gaps:
                print(f"build-walk-coverage: {len(game_gaps)} game failure(s)")
                return 1
    coverage = build_coverage(
        census,
        parse_registry(),
        load_exemptions(),
        load_report(args.report),
        committed=json.loads(COVERAGE.read_text()) if COVERAGE.is_file() else None,
        evidence=evidence,
        route_grounding=route_grounding,
        action_grounding=action_grounding,
    )
    gaps = list(coverage["gaps"]) + grounding_findings
    if args.gate == "P6":
        gaps += strict_gaps(coverage)
        gaps += evidence_gaps(coverage)
    if args.gate == "suite":
        gaps += suite_gaps(coverage)
    if args.require_verified:
        gaps += unverified_gaps(coverage)
        gaps += evidence_gaps(coverage)
    gaps = list(dict.fromkeys(gaps))

    if args.print:
        print(json.dumps({**coverage, "gaps": gaps}, indent=2))
    elif args.write:
        write_coverage({**coverage, "gaps": gaps})
        print_summary({**coverage, "gaps": gaps})
    else:
        print_summary({**coverage, "gaps": gaps})

    for gap in gaps:
        print(f"gap: {gap}", file=sys.stderr)
    return 1 if gaps else 0


def print_summary(coverage: dict[str, Any]) -> None:
    s = coverage["summary"]
    print(
        "walk coverage: "
        f"routes {s['routes_total']} (absent {s['routes_absent']}, registered {s['routes_registered']}, "
        f"verified {s['routes_verified']}, excluded {s['routes_excluded']}); "
        f"actions {s['actions_total']} (ungrounded {s['actions_ungrounded']}, "
        f"registered {s['actions_registered']}, verified {s['actions_verified']}, "
        f"excluded {s['actions_excluded']}); "
        f"gaps {len(coverage['gaps'])}"
    )


if __name__ == "__main__":
    sys.exit(main())
