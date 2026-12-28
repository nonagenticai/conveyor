#!/usr/bin/env python3
"""Build `docs/design/data/coverage.json` — the measured programme coverage.

Every status is measured from a committed artefact, never guessed:

* a V1 slice (`S##`) from its plan frontmatter — `adds_tables` against `migrations/*.sql`
  (rename-aware: `procedure` -> `process`, `procedure_step` -> `process_step`), `adds_actions`
  against the compiled registry dump `docs/design/data/actions.json`, `adds_modules` against
  the tree (with an explicit, evidenced alias table for a module absorbed under another name);
* a V2 slice (`T##`) from `scripts/v2-slice-artefacts.json` — the same table/action/module
  measurement as V1, with an explicit curated row for a slice whose deliverable is behaviour;
  a curated row claims `built` only through a non-empty `delivered` path list (its routes and
  specs), which `check-coverage.cjs` resolves;
* a screen from `docs/design/v2.js` — the page map, the render body's `ribbon`/`wrapLegacy`,
  and every `C.action(...)` call;
* a tranche from `seed/programme.json` `meta.depends_on` (longest path), with `blocked_by`
  measured against the dependency's own coverage status;
* a project's units from the frozen seed's `meta.issues` unioned with the open registry issues
  carrying the project-key label — the freeze means a new unit attaches by label (#782 P4).

The output is deterministic: sorted arrays, no wall-clock values. `--check` recomputes and
compares both committed files without writing; a drift is exit 1. `--self-test` asserts the unit
union on fixtures and exits.

The document also carries a `claims` feed (#2495): every non-PROVEN ledger row, the issue that
will finish its gap, and the per-kind verdict counts. The issue resolves from the row's own
`remediation_issue`, else the committed class map at `scripts/claims/remediation-map.json` (a
per-row issue the registry shows CLOSED yields to the class's live unit); a non-PROVEN row that
resolves to nothing fails the build, named. The feed's `generated_at` is the ledger's newest
observation, not build time, so two builds of one ledger stay byte-identical.

Regenerate the action dump first, then the coverage:

    conveyor admin actions dump --json --out docs/design/data/actions.json
    python3 scripts/build-coverage.py

The programme seed (`seed/programme.json`) is frozen: it is the bootstrap of record, and the
coverage reads it without ever writing it back.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import pathlib
import re
import sys

STATUSES = ("built", "partial", "planned", "absent", "proposed", "archived", "standing", "unproven")
SCREEN_STATUSES = ("live", "mixed", "proposed", "legacy", "unproven")
# The ledger's own default; `claims.json` carries the authoritative value and build() reads it.
EVIDENCE_WINDOW_DAYS = 30
# The claim feed's vocabulary (#2495). The ledger fixes the kind and verdict names; the feed
# carries them verbatim so the studio pages render one document, not a new served data file.
CLAIM_KINDS = ("output", "output-category", "action", "project", "screen", "instrument")
CLAIM_VERDICTS = ("PROVEN", "FALSE", "UNPROVEN", "MISSING", "HONEST-EMPTY")
REMEDIATION_MAP = pathlib.PurePosixPath("scripts/claims/remediation-map.json")

# A declared module absorbed under another name. The evidence is the code that carries it;
# the gate verifies every path exists.
MODULE_ALIASES = {
    "realtime": ["crates/api/src/routes/events.rs", "apps/web/src/sse.rs"],
}

# A slice with no `adds_*` declarations: its deliverable is a named artefact, so presence is
# measured directly and the evidence path is checked. No status here is inferred from prose.
SLICE_EVIDENCE = {
    # P0 is the programme-definition project: its plan declares no tables/actions/modules, so its
    # status is the plan's existence plus the definition set's publication (#121/#122). All three
    # units are closed (#120, #121, #122) and the set is published, so the row is `built`; leaving
    # it `planned` made `validate` fail its "a non-built project has no open unit" assertion on
    # main, which turned `design-pack` red on every branch (measured 2026-11-17).
    "P0": {
        "status": "built",
        # Evidence is the tracked source, never its render: `build-docs.py` writes the HTML into
        # the gitignored `docs/design/docs/`, so citing the page reds the checker (and the
        # `--self-test` ahead of it) on any checkout where the pack has not been built —
        # measured 2026-12-11.
        "evidence": [
            "docs/plans/P0-programme-definition.md",
            "seed/programme.json",
        ],
        "gap": None,
    },
    "M0": {
        # The merqi M0 definition project: its pack landed (#1513 closed, PR #1517) and the
        # definition set is published; it declares no tables/actions/modules of its own. The row
        # was `planned` only because the closed unit left it with no open unit — measured
        # 2026-12-06 when the M5T registration refreshed the design pack.
        # Evidence is the tracked source, never its render (see P0): the gitignored page
        # `docs/design/docs/plans/merqi/M0-programme-registration.html` is a build output.
        "status": "built",
        "evidence": [
            "docs/plans/merqi/M0-programme-registration.md",
            "docs/plans/merqi/M0/projects-dossier.md",
        ],
        "gap": None,
    },
    # The merqi projects that predate this registration: M1 (audit) and M2 (target design)
    # were delivered as #2079/#2104 and left the seed unregistered, so the generator called them
    # "unknown project shape". Evidence is the tracked source, never its render (see P0).
    "M1": {
        "status": "built",
        "evidence": [
            "docs/plans/merqi/M1/capability-inventory.md",
            "docs/plans/merqi/M1/procedure-inventory.md",
        ],
        "gap": None,
    },
    "M2": {
        "status": "built",
        "evidence": [
            "docs/plans/merqi/M2/architecture-design.md",
            "docs/plans/merqi/M2/capability-map.md",
        ],
        "gap": None,
    },
    # The agent layer is conveyor's own capability, delivered as #1921; the agent platform stays
    # a separate MCP consumer (D81).
    "A1": {
        "status": "built",
        "evidence": [
            "docs/plans/inception/agent-layer/2026-12-08-agent-layer-state.md",
            "docs/plans/inception/agent-layer/2026-12-05-agent-layer-measurement.md",
        ],
        "gap": None,
    },
    # Content creation/analysis/redesign are in flight as the M5A-M5C units; a partial row keeps
    # the measured truth without claiming the tranche.
    "M3": {
        "status": "planned",
        "evidence": ["docs/plans/merqi/M0/briefs/M3-sales-capability.md"],
        "gap": "deferred (ruling 26: sales is deferred); closure deferred to tranche 15; first unit #2453 is closed",
    },
    "M4": {
        "status": "planned",
        "evidence": ["docs/plans/merqi/M0/briefs/M4-marketing-capability.md"],
        "gap": "registered; the first unit is being opened with this lane",
    },
    "M6": {
        "status": "planned",
        "evidence": ["docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md"],
        "gap": "deferred; reopens only on a measured M1 case (D4)",
    },
    "M7": {
        "status": "planned",
        "evidence": ["docs/plans/merqi/M0/briefs/M7-cutover-decommission.md"],
        "gap": "tranche 16; not started",
    },
    "M8": {
        "status": "partial",
        "tables": [
            "strategy_set",
            "strategy_claim",
            "strategy_brand_fact",
            "strategy_brand_identity",
        ],
        "actions": [
            "strategy.set_create",
            "strategy.set_get",
            "strategy.claim_add",
            "strategy.claim_use",
            "strategy.brand_identity_set",
        ],
        "evidence": [
            "docs/plans/merqi/M8/strategy-capability.md",
            "migrations/0200_strategy_capability.sql",
            "crates/actions/src/strategy.rs",
        ],
        "gap": "strategy capability shipped on #2779/PR #2849; the acceptance receipt is not green yet",
    },
    # M5T and M5V delivered their declared tool/studio actions (#1725/#1749 closed); the
    # acceptance receipts are red until the deployed snapshot carries the project rows, so the
    # proof rule downgrades the measured row to `unproven` rather than leaving it `planned`.
    "M5T": {
        "status": "partial",
        "tables": ["tenant_service_endpoint", "tool_credential_health"],
        "actions": [
            "produce.script",
            "produce.speech",
            "media.generate_video",
            "media.generate_image",
            "analyse.inspect",
            "analyse.vision",
            "analyse.ocr",
            "produce.qc",
            "produce.deliver",
            "webscraper.scrape_bulk",
            "media_discovery.search",
            "service_endpoint.get",
            "service_endpoint.set",
            "service_endpoint.list",
            "service_endpoint.delete",
        ],
        "evidence": [
            "docs/plans/merqi/M5T/tool-estate-spec.md",
            "migrations/0157_tenant_service_endpoint.sql",
            "migrations/0177_tool_credential_health.sql",
        ],
        "gap": "the tool estate is delivered (#1725 closed); #2441 remains open and the acceptance receipt is red until the snapshot carries M5T",
    },
    "M5V": {
        "status": "partial",
        "actions": [
            "studio.project_create",
            "studio.project_get",
            "studio.timeline_create",
            "studio.timeline_get",
            "studio.timeline_apply",
            "studio.timeline_revert",
            "studio.timeline_revisions",
            "studio.timeline_restore",
            "studio.media_import",
            "studio.media_list",
            "studio.media_generate",
            "studio.preview_render",
            "studio.render_start",
            "studio.render_status",
            "studio.render_finalize",
            "studio.caption_transcribe",
            "studio.caption_update",
            "studio.propose",
            "studio.proposal_decide",
            "studio.presence_report",
            "studio.presence_list",
        ],
        "modules": ["crates/actions/src/studio"],
        "evidence": [
            "docs/plans/merqi/M5V/video-editor-design.md",
            "crates/actions/src/studio",
        ],
        "gap": "the video editing studio is delivered (#1749/#2418 closed); the acceptance receipt is red until the snapshot carries M5V",
    },
    "CONTENT": {
        "status": "planned",
        "evidence": [
            "docs/plans/content-production.md",
            "docs/plans/inception/CONTENT/00-project-brief.md",
            "docs/plans/inception/CONTENT/01-inception-analysis.md",
            "docs/plans/inception/CONTENT/02-architecture-design.md",
        ],
        "gap": "registered; the channel-neutral content core is not built yet; WP1 (#2941) is the open first unit",
    },
    "M5A": {
        "status": "partial",
        "evidence": ["docs/plans/merqi/M0/briefs/M5A-content-creation.md"],
        "gap": "units open; the tranche-15 acceptance is not met",
    },
    "M5B": {
        "status": "partial",
        "evidence": ["docs/plans/merqi/M0/briefs/M5B-content-analysis.md"],
        "gap": "units open; the tranche-15 acceptance is not met",
    },
    "M5C": {
        "status": "partial",
        "evidence": ["docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md"],
        "gap": "units open; the tranche-15 acceptance is not met",
    },
    "W1": {
        "status": "partial",
        "evidence": [
            "docs/plans/web-presence.md",
            "docs/plans/inception/W1/00-project-brief.md",
        ],
        "gap": "the inventory is the only open unit; the publish seam is not built",
    },
    "C1": {
        "status": "planned",
        "evidence": ["docs/plans/maturity/C1-measurement-and-improvement.md"],
        "gap": "registered; the first unit is being opened with this lane",
    },
    "C2": {
        "status": "planned",
        "evidence": ["docs/plans/maturity/C2-data-governance-and-management.md"],
        "gap": "registered; the four data units (#2781-#2784) and the application-surface unit (#2796) are open",
    },
    "BLOG-PROGRAMME": {
        "status": "partial",
        "evidence": ["docs/plans/blog/00-INDEX.md"],
        "gap": "phase 2 units open; the production seam is not closed",
    },
    "ASSET": {
        "status": "partial",
        "evidence": ["docs/plans/asset-authoring-synthesis.md"],
        "gap": "the register's units are open; publication is not complete",
    },
    "S00": {
        "status": "built",
        "evidence": ["parity/parity.yaml", "parity/SUMMARY.md"],
        "gap": None,
    },
    "S01": {
        "status": "built",
        "evidence": ["docs/decisions/0001-ui-stack.md"],
        "gap": None,
    },
    "S06a": {
        "status": "archived",
        "evidence": ["docs/plans/slices/S06a-mcp-server-channel.md"],
        "gap": "superseded by S06c/S06d",
    },
    "S12": {
        "status": "built",
        "evidence": ["docs/design/v2.js", "apps/web/src"],
        "gap": "the eight V2 destinations are their own projects, not S12 work",
    },
    "S14": {
        # The decommission is not a deliverable: the plan was rewritten (2026-11-29, #29) to
        # independent deployment and coexistence, and both units are closed (#8, #29). Leaving
        # the row `partial` made `validate` fail its "a non-built project has no open unit"
        # assertion once those units closed — measured 2026-11-30.
        "status": "built",
        "evidence": [
            "docs/plans/slices/S14-cutover.md",
            "docs/evidence/2026-11-10-plan-audit.md",
        ],
        "gap": None,
    },
    "GEMBA-WALK": {
        # The walk client is deployed (the game host), its parity record is measured and its S4
        # acceptance is credited; the project row is closed on the live record. The row was
        # `planned` only because it declares no tables/actions/modules of its own — measured
        # 2026-11-30, when the closed unit left it with no open unit.
        "status": "built",
        "evidence": [
            "docs/plans/GEMBA-WALK.md",
            "apps/walk/src",
            ".github/workflows/walk.yml",
            "seed/programme.json",
        ],
        "gap": None,
    },
}

# A page whose status is not a single ribbon/no-ribbon fact. Every non-obvious claim carries
# the evidence and the gap; the eight ribboned destinations and the legacy wrappers are
# derived from the source, not from this table.
SCREEN_OVERRIDES = {
    "portfolio": {
        "status": "live",
        "evidence": ["docs/design/v2.js"],
        "gap": None,
    },
    "plan": {
        "status": "live",
        "evidence": ["docs/design/v2.js"],
        "gap": None,
    },
    "projects": {"status": "live", "evidence": ["docs/design/v2.js"], "gap": None},
    "contribute": {
        "status": "live",
        "evidence": ["docs/design/v2.js"],
        "gap": "read-only; claims and code stay on GitHub (#93)",
    },
    "execution": {
        "status": "live",
        "evidence": ["docs/design/v2.js"],
        "gap": None,
    },
    "documents": {
        "status": "live",
        "evidence": ["docs/design/docs.js"],
        "gap": "Markdown rendered at build time",
    },
    "architecture": {
        "status": "live",
        "evidence": ["docs/design/architecture.js"],
        "gap": "a drawn study, not a V2 aggregate",
    },
    # The capability envelope page: a static statement of the programme's scope (SPEC_V2 §0,
    # D80–D86). It renders the coverage record's statuses when the pack carries one and says so
    # when it does not; the page itself claims no delivery.
    "scope": {
        "status": "live",
        "evidence": ["docs/design/scope.js"],
        "gap": "a drawn capability map, not a V2 aggregate",
    },
    # The Metering destination reads the published snapshot's `measure.inference` (T11):
    # calls, tokens and cache hits by caller and by model, with the snapshot's own cost note.
    # A snapshot without the section says so; the fixture roll-up stays in the no-snapshot
    # design study only (#458).
    "metering": {
        "status": "live",
        "evidence": ["docs/design/v2.js"],
        "gap": None,
    },
    # The Risk destination (#2965) computes the risk dashboard on the client from the published
    # snapshot's `msp.register_items` (kind risk) and `msp.wbs_nodes`, mirroring the app's
    # `risks.dashboard`: totals, 5×5 inherent heatmap, top risks, mitigation plans and linked
    # work-package progress. No fixture renders on the public path; the status is explicit
    # because the page function is `riskPage`, which the generic body scan resolves the same way
    # but the override names the source.
    "risk": {
        "status": "live",
        "evidence": ["docs/design/v2.js"],
        "gap": None,
    },
    # The Governance & compliance destination (#2983) computes the governance and compliance
    # posture on the client from the published snapshot only — architecture boards/decisions,
    # approvals, policies (when published), compliance reviews/waivers, the compliance register
    # (obligations, controls, assessments, tests, findings, CAPA, exceptions) and the commitments
    # calendar — mirroring `governance.dashboard` / `compliance.dashboard`. No fixture renders on
    # the public path; the override names the source because the page function is camelCase.
    "governance": {
        "status": "live",
        "evidence": ["docs/design/v2.js"],
        "gap": None,
    },
    # The MSP destination is live: signed in its five tabs read/write the programme store, and
    # signed out it renders the published `msp` snapshot read-only (issue #305). The status is
    # explicit because the page function is camelCase, which the generic body scan does not
    # resolve — an implicit "live" would be an accident, not a measurement.
    "programme": {
        "status": "live",
        "evidence": ["docs/design/v2.js"],
        "gap": None,
    },
    # The Procedures destination is live (issue #448): signed in it drives the T16 intake, the
    # source review and the two human publication gates; signed out it renders the published
    # `config.procedures/processes/process_steps` rows read-only.
    "procedures": {
        "status": "live",
        "evidence": ["docs/design/v2.js"],
        "gap": None,
    },
    # The Architecture capability destination is live (issue #385): signed in its four tabs
    # read the architecture aggregates through the registered actions and write through them;
    # signed out it renders the published `architecture` snapshot read-only, and the design
    # study stays behind `?design=1`.
    "adm": {
        "status": "live",
        "evidence": ["docs/design/v2.js"],
        "gap": None,
    },
    # The Operations destination is live (issue #434): the published snapshot's `ops` section
    # carries the incident cards T7 writes — service, severity, the four lifecycle timestamps,
    # the runbook procedure and the postmortem asset — and the screen renders them read-only.
    # The on-call, read/write and andon tabs are reference text; no browser write path exists.
    "operations": {
        "status": "live",
        "evidence": ["docs/design/v2.js"],
        "gap": None,
    },
}

# The production app's contract for a design-pack screen: the route the console serves, the
# screen module that implements it, and the Playwright spec that drives it. A row here is not a
# status: `screen_contract` resolves every leg against the tree. A design-pack page is a study
# (SPEC_V2 §10.5.3) and may render the published snapshot while the production screen reads the
# record; the live UI is `apps/web`. A row is added only with all three legs resolving, and the
# probe rule remains for every other `live` claim — no screen is live without a route and a spec.
SCREEN_APP_CONTRACTS = {
    "meetings": {
        "route": "/meetings",
        "module": "apps/web/src/screens/meetings.rs",
        "spec": "apps/web/e2e/meetings.spec.ts",
    },
}

# The module must show a real panel, not a fixture: at least one manifest-gated control and one
# action call (a literal GET is a read too). A module with no marker is a static mock and cannot
# carry a live claim.
APP_ACTION_WIRING = re.compile(
    r"has_action\(|manifest_actions\(|\.invoke\(|read_rows\(|client\.get\("
)

FRONT = re.compile(r"^---\n(.*?)\n---\n", re.S)
CREATE_TABLE = re.compile(
    r"CREATE TABLE\s+(?:IF NOT EXISTS\s+)?([a-z_][a-z0-9_]*)", re.I
)
RENAME_TABLE = re.compile(
    r"ALTER TABLE\s+(?:IF EXISTS\s+)?([a-z_][a-z0-9_]*)\s+RENAME TO\s+([a-z_][a-z0-9_]*)",
    re.I,
)
ACTION_CALL = re.compile(r'C\.action\("([a-z][a-z0-9_]*(?:\.[a-z0-9_]+)+)"')
PAGE_KEY = re.compile(r"^    ([a-z][a-z0-9_]*)\s*[:,]")


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def load_record_freshness():
    """The seed/live comparison module (`scripts/ci/record-freshness.py`).

    The live-status rule has one implementation (FRESH.5): the seed and live snapshot statuses
    are compared there and reused here rather than copied into a second heuristic.
    """
    import importlib.util

    path = pathlib.Path(__file__).resolve().parent / "ci" / "record-freshness.py"
    spec = importlib.util.spec_from_file_location("record_freshness", path)
    if spec is None or spec.loader is None:
        raise SystemExit(f"coverage: cannot load {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def programme_projects(root: pathlib.Path) -> tuple[list[dict], dict[str, str], bool]:
    """The project rows coverage measures, with live snapshot status winning over the seed.

    The seed is frozen; the live snapshot (`docs/design/data/programme.json`) carries the
    current status, any `meta.reopen_reason` and projects that never entered the seed. When the
    snapshot is present its rows are merged over the seed rows (its meta wins key by key),
    live-only projects are included, and the comparison rule is `record-freshness.py`'s
    `seed_live_statuses`. Without a snapshot the frozen seed is used unchanged.
    """
    seed_document = json.loads(read(root / "seed" / "programme.json"))
    seed_rows = [
        row for row in seed_document.get("projects") or []
        if isinstance(row, dict) and row.get("key")
    ]
    seed_by = {str(row["key"]): row for row in seed_rows}
    live_path = root / "docs" / "design" / "data" / "programme.json"
    if not live_path.exists():
        return seed_rows, {}, False
    live_document = json.loads(read(live_path))
    live_rows = [
        row for row in live_document.get("projects") or []
        if isinstance(row, dict) and row.get("key")
    ]
    live_by = {str(row["key"]): row for row in live_rows}
    merged_status, _errors, _warnings = load_record_freshness().seed_live_statuses(
        seed_document, live_document
    )
    projects: list[dict] = []
    for key in sorted(merged_status):
        base = dict(seed_by.get(key) or {})
        live = live_by.get(key)
        if live is not None:
            merged = {**base}
            for field, value in live.items():
                if field == "meta":
                    continue
                if value is not None or field not in base:
                    merged[field] = value
            merged["meta"] = {
                **(base.get("meta") or {}),
                **(live.get("meta") or {}),
            }
            merged["status"] = merged_status[key]
            merged["_live_only"] = key not in seed_by
            merged["_seed_status"] = (seed_by.get(key) or {}).get("status")
            projects.append(merged)
        else:
            merged = dict(base)
            merged["status"] = merged_status[key]
            merged["_live_only"] = False
            merged["_seed_status"] = base.get("status")
            projects.append(merged)
    return projects, seed_by, True


def parse_frontmatter(text: str) -> dict[str, object]:
    match = FRONT.match(text)
    if not match:
        return {}
    fields: dict[str, object] = {}
    key: str | None = None
    items: list[str] | None = None
    for raw in match.group(1).splitlines():
        line = raw.rstrip()
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        head = re.match(r"^([A-Za-z_][\w-]*):\s*(.*)$", line)
        if head:
            if key is not None and items is not None:
                fields[key] = items
            name, value = head.group(1), re.sub(r"\s+#.*$", "", head.group(2)).strip()
            if value.startswith("[") and value.endswith("]"):
                fields[name] = [
                    part.strip().strip('"').strip("'")
                    for part in value[1:-1].split(",")
                    if part.strip()
                ]
                key, items = None, None
            elif value == "":
                key, items = name, []
            else:
                fields[name] = value.strip('"').strip("'")
                key, items = None, None
        elif line.lstrip().startswith("- ") and items is not None:
            items.append(line.lstrip()[2:].strip().strip('"').strip("'"))
    if key is not None and items is not None:
        fields[key] = items
    return fields


def field_list(fields: dict[str, object], name: str) -> list[str]:
    value = fields.get(name, [])
    if isinstance(value, str):
        return [part.strip() for part in value.strip("[]").split(",") if part.strip()]
    return list(value or [])


def table_index(root: pathlib.Path) -> dict[str, str]:
    """Every table name -> the migration that created or renamed it."""
    index: dict[str, str] = {}
    for path in sorted((root / "migrations").glob("*.sql")):
        text = read(path)
        rel = path.relative_to(root).as_posix()
        for match in CREATE_TABLE.finditer(text):
            index.setdefault(match.group(1), rel)
        for match in RENAME_TABLE.finditer(text):
            index.setdefault(match.group(1), rel)
            index.setdefault(match.group(2), rel)
    return index


def module_path(root: pathlib.Path, name: str) -> str | None:
    """The first `src` tree that carries the declared module, as a repo-relative path.

    Declared modules live in any crate or app (`jobs`/`search`/`copilot` are store modules,
    `interaction` is store, `board` is actions), so the search walks every `src` tree rather
    than guessing one crate. The path it returns is the evidence the gate checks.
    """
    # An exact repo-relative path is itself the evidence (V2 slice declarations name files),
    # inside a crate or app's `src` or `tests` tree: `README.md` is not a module, and an
    # acceptance harness under `tests/` is a slice's real deliverable (T12).
    exact = root / name
    parts = pathlib.PurePosixPath(name).parts
    if (
        len(parts) >= 3
        and parts[0] in ("crates", "apps")
        and parts[2] in ("src", "tests")
        and (exact.is_file() or exact.is_dir())
    ):
        return exact.relative_to(root).as_posix()
    # A crate or app whose NAME is the module (`domain`, `store`): the crate root is the
    # evidence, not a directory under some other crate's `src`.
    for parent in (root / "crates", root / "apps"):
        candidate = parent / name
        if candidate.is_dir() and (candidate / "Cargo.toml").exists():
            return candidate.relative_to(root).as_posix()
    relative = pathlib.Path(*name.split("::"))
    bases = sorted((root / "crates").glob("*/src")) + sorted(
        (root / "apps").glob("*/src")
    )
    for base in bases:
        candidate = base / relative
        if candidate.is_dir():
            return candidate.relative_to(root).as_posix()
        file = base / (relative.as_posix() + ".rs")
        if file.exists():
            return file.relative_to(root).as_posix()
    for alias in MODULE_ALIASES.get(name, []):
        if (root / alias).exists():
            return alias
    return None


def extract_object(text: str, marker: str) -> str | None:
    start = text.find(marker)
    if start < 0:
        return None
    brace = text.find("{", start)
    if brace < 0:
        return None
    depth = 0
    for index in range(brace, len(text)):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                return text[brace : index + 1]
    return None


def function_body(text: str, name: str) -> str:
    match = re.search(rf"function {re.escape(name)}\s*\(", text)
    if match is None:
        match = re.search(rf"const {re.escape(name)}\s*=", text)
        if match is None:
            return ""
    brace = text.find("{", match.end())
    if brace < 0:
        return ""
    depth = 0
    for index in range(brace, len(text)):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                return text[brace : index + 1]
    return ""


def page_map(text: str) -> dict[str, str]:
    block = extract_object(text, "const pages = {")
    if block is None:
        raise SystemExit("coverage: v2.js has no `const pages = {` map")
    pages: dict[str, str] = {}
    lines = block.splitlines()
    for number, line in enumerate(lines):
        match = PAGE_KEY.match(line)
        if match is None:
            continue
        key = match.group(1)
        rest = line.split(":", 1)[1].strip() if ":" in line else ""
        if rest:
            pages[key] = rest.rstrip(",").strip()
        else:
            pages[key] = key
    return pages


def titles_map(text: str) -> dict[str, str]:
    block = extract_object(text, "const titles = {")
    if block is None:
        return {}
    titles: dict[str, str] = {}
    for match in re.finditer(r'^\s*([a-z][a-z0-9_]*):\s*"([^"]+)"', block, re.M):
        titles[match.group(1)] = match.group(2)
    return titles


def claim_proofs(root: pathlib.Path) -> tuple[dict[str, dict], int]:
    """The claim ledger's observations by id, and the ledger's evidence window.

    No ledger means no proof for anything. The direction is one-way:
    `docs/evidence/claims.json` records what an agent observed, and a delivered status
    (`live`, `built`) survives only on a `PROVEN` row whose probe is inside the window. A status
    can therefore be lost here by a missing or stale probe, never gained by a committed file.
    """
    path = root / "docs" / "evidence" / "claims.json"
    if not path.exists():
        return {}, EVIDENCE_WINDOW_DAYS
    try:
        document = json.loads(read(path))
    except (json.JSONDecodeError, OSError):
        return {}, EVIDENCE_WINDOW_DAYS
    try:
        window = int(document.get("evidence_window_days", EVIDENCE_WINDOW_DAYS))
    except (TypeError, ValueError):
        window = EVIDENCE_WINDOW_DAYS
    proofs = {
        row["id"]: row
        for row in document.get("rows", [])
        if isinstance(row, dict) and row.get("id")
    }
    return proofs, window


def proven(
    proofs: dict[str, dict],
    row_id: str,
    claimed: str,
    *,
    window: int = EVIDENCE_WINDOW_DAYS,
    now: dt.datetime | None = None,
) -> tuple[str, str | None, str]:
    """Return `(status, gap, proof)` for a claim the record would otherwise call delivered.

    The proof is the probe's own timestamp, so it ages out on the date it ran, not on the date
    the row was recorded: a green 2026-11-29 receipt recorded today is no younger for it. A
    `PROVEN` row outside the window is published `unproven` with the age, so a delivered status
    never outlives its evidence.
    """
    row = proofs.get(row_id) or {}
    verdict = row.get("verdict")
    if verdict != "PROVEN":
        reason = row.get("reason") or "no probe recorded"
        return "unproven", f"not proven live: {reason}", verdict or "NONE"
    recorded = (row.get("evidence") or {}).get("recorded_at")
    try:
        at = dt.datetime.fromisoformat(str(recorded).replace("Z", "+00:00"))
        if at.tzinfo is None:
            at = at.replace(tzinfo=dt.timezone.utc)
    except (TypeError, ValueError):
        return (
            "unproven",
            "not proven live: the PROVEN row carries no valid recorded_at",
            verdict,
        )
    now = now or dt.datetime.now(dt.timezone.utc)
    age = (now - at).days
    if age > window:
        return (
            "unproven",
            f"not proven live: the probe is {age} days old (window {window}); re-probe",
            verdict,
        )
    return claimed, None, "PROVEN"


DISPOSITION_REASON = re.compile(r'output: "(.*?)"; gate: (.*)', re.S)


def zero_measured_disposition(
    claim: dict | None, open_units: list[int]
) -> tuple[str, str]:
    """The explicit disposition a project that measures nothing owes (#2167 P3).

    A project with open work is behavioural and names its unit; a project whose plan declares
    no executable acceptance is document-only and names the governed output and gate the claim
    ledger recorded; anything else is unproven and says so. No zero-measured project is left
    `built` on a document's assertion.
    """
    if open_units:
        units = ", ".join(f"#{number}" for number in open_units)
        return (
            "planned",
            f"behavioural; open unit {units}; no tables, actions or modules measured",
        )
    claim = claim or {}
    match = DISPOSITION_REASON.search(claim.get("reason") or "")
    if claim.get("verdict") == "HONEST-EMPTY" and match:
        gate = match.group(2).strip().rstrip(".")
        return (
            "unproven",
            f'document-only; output: "{match.group(1)}"; gate: {gate}; '
            "gate pending (#2083); no tables, actions or modules measured",
        )
    if claim.get("probe"):
        return (
            "unproven",
            f'behavioural; plan declares acceptance in "{claim.get("plan", "the plan")}"; '
            "no execution receipt; no tables, actions or modules measured",
        )
    return (
        "unproven",
        "no disposition recorded; no tables, actions or modules measured; add a behavioural "
        "unit or a document-only output and gate",
    )


def screen_contract(root: pathlib.Path, contract: dict) -> tuple[bool, list[str], str]:
    """Resolve a screen's production contract: route, action-wired module, tested by a spec.

    Returns `(ok, evidence, missing)`. Every leg is a read of the tree, never an assertion about
    it: the route literal must be declared in `apps/web/src/app.rs`, the screen module must carry
    a real read/write path (`has_action`, `manifest_actions`, `.invoke`, `read_rows` or a literal
    `client.get`), and the Playwright spec must contain a test that references the route literal.
    The evidence is the three file paths, because `check-coverage.cjs` resolves every evidence
    entry; a failed leg names the missing element and never yields a live claim.
    """
    route = contract["route"]
    app = root / "apps/web" / "src" / "app.rs"
    app_text = read(app) if app.exists() else ""
    if f'path!("{route}")' not in app_text:
        return False, [], f"apps/web/src/app.rs has no route {route!r}"
    evidence = ["apps/web/src/app.rs"]
    module = root / contract["module"]
    module_text = read(module) if module.exists() else ""
    if not module_text:
        return False, evidence, f"{contract['module']} is absent"
    if not APP_ACTION_WIRING.search(module_text):
        return False, evidence, (
            f"{contract['module']} has no action wiring "
            "(has_action/manifest_actions/invoke/read_rows/client.get)"
        )
    evidence.append(contract["module"])
    spec = root / contract["spec"]
    spec_text = read(spec) if spec.exists() else ""
    if not spec_text:
        return False, evidence, f"{contract['spec']} is absent"
    # The route literal needs a boundary so `/plan` does not match `/platform`; the same rule as
    # `build-v2-coverage.py:destination_verdict`.
    matched = bool(
        re.search(re.escape(route) + r"""(?=["'/?]|$)""", spec_text)
    ) and "test(" in spec_text
    if not matched:
        return False, evidence, f"{contract['spec']} has no test referencing {route!r}"
    evidence.append(contract["spec"])
    return True, evidence, ""


def screens(
    root: pathlib.Path,
    proofs: dict[str, dict] | None = None,
    window: int = EVIDENCE_WINDOW_DAYS,
    apply_proofs: bool = True,
) -> tuple[list[dict], list[dict]]:
    proofs = proofs or {}
    text = read(root / "docs" / "design" / "v2.js")
    pages = page_map(text)
    titles = titles_map(text)
    rows: list[dict] = []
    for key in sorted(pages):
        expr = pages[key]
        identifier = re.match(r"^([a-z_][a-z0-9_]*)$", expr)
        body = function_body(text, identifier.group(1)) if identifier else ""
        override = SCREEN_OVERRIDES.get(key)
        if override is not None:
            status = override["status"]
            evidence = list(override["evidence"])
            gap = override["gap"]
        elif expr.startswith("wrapLegacy") or "wrapLegacy(" in body:
            status, evidence, gap = "legacy", ["docs/design/v2.js"], "V1 surface retained behind a banner"
        elif "ribbon(" in body or "consoleRibbon(" in body:
            status, evidence, gap = "proposed", ["docs/design/v2.js"], "V2 destination; no backend call"
        else:
            status, evidence, gap = "live", ["docs/design/v2.js"], None
        if status not in SCREEN_STATUSES:
            raise SystemExit(f"coverage: screen {key} has unknown status {status}")
        proof = "NONE"
        if apply_proofs and status == "live":
            contract = SCREEN_APP_CONTRACTS.get(key)
            if contract is not None:
                contract_ok, contract_evidence, contract_missing = screen_contract(root, contract)
            else:
                contract_ok, contract_evidence, contract_missing = False, [], ""
            if contract_ok:
                # The production route, action-wired module and tested spec are the live proof;
                # the design pack stays cited as design evidence.
                evidence = contract_evidence + evidence
                proof = "REAL-APP"
            else:
                status, gap, proof = proven(proofs, f"screen:{key}", status, window=window)
                if contract is not None and status == "unproven":
                    gap = (
                        "not proven live: the real-app contract is incomplete — "
                        f"{contract_missing}"
                    )
        rows.append(
            {
                "key": key,
                "title": titles.get(key, key.replace("_", " ").title()),
                "status": status,
                "proof": proof,
                "evidence": evidence,
                "gap": gap,
            }
        )
    invoked = [
        {"name": match.group(1), "line": text[: match.start()].count("\n") + 1}
        for match in ACTION_CALL.finditer(text)
    ]
    return rows, invoked


def units(project: dict, registry: dict[int, dict]) -> dict:
    """A project's units: the frozen seed's issue list plus the live attachments.

    The seed is the bootstrap of record and stops being regenerated (#782 P4), so an issue
    created after the freeze attaches to its project by carrying the project-key label in
    the registry. Without the union, a project whose seed issues have all closed while its
    successor is open reports zero open units, and `check-coverage.cjs` calls it uncovered.
    """
    key = project.get("key")
    numbers = set(project.get("meta", {}).get("issues", []) or [])
    for number, issue in registry.items():
        if issue.get("state") != "OPEN":
            continue
        if key in {label.get("name") for label in issue.get("labels", [])}:
            numbers.add(number)
    numbers = sorted(numbers)
    counts = {"open": 0, "claimed": 0, "blocked": 0, "ready": 0, "unknown": 0}
    open_numbers = []
    for number in numbers:
        issue = registry.get(number)
        if issue is None:
            counts["unknown"] += 1
            continue
        if issue.get("state") != "OPEN":
            continue
        labels = {label["name"] for label in issue.get("labels", [])}
        # #3040: a `rollup` label marks a container, never a unit of work. The historical union
        # `numbers` keeps it for provenance; the open-unit set and every count derive from the
        # filtered list, so a closed seed issue or a container never reads as open work.
        if "rollup" in labels:
            continue
        open_numbers.append(number)
        counts["open"] += 1
        for label, key in (
            ("status:claimed", "claimed"),
            ("status:blocked", "blocked"),
            ("status:ready", "ready"),
        ):
            if label in labels:
                counts[key] += 1
    counts["numbers"] = numbers
    counts["open_numbers"] = open_numbers
    return counts


def v2_artefacts(root: pathlib.Path) -> dict[str, dict]:
    """The declared deliverable of every V2 slice, from `scripts/v2-slice-artefacts.json`."""
    path = root / "scripts" / "v2-slice-artefacts.json"
    document = json.loads(read(path))
    slices = document.get("slices")
    if not isinstance(slices, dict) or not slices:
        raise SystemExit("coverage: scripts/v2-slice-artefacts.json has no `slices` object")
    return slices


def v1_credited(projects: list[dict], root: pathlib.Path) -> dict[str, str]:
    """Every artefact a V1 slice declares, mapped to the slice that first delivers it."""
    credited: dict[str, str] = {}
    for project in projects:
        if project.get("meta", {}).get("track") != "v1":
            continue
        plan = project.get("meta", {}).get("plan", "")
        plan_path = root / plan if plan else None
        fields = parse_frontmatter(read(plan_path)) if plan_path and plan_path.exists() else {}
        for kind, names in (
            ("table", field_list(fields, "adds_tables")),
            ("action", field_list(fields, "adds_actions")),
            ("module", field_list(fields, "adds_modules")),
        ):
            for name in names:
                credited.setdefault(f"{kind}:{name}", project["key"])
    return credited


def refuse_cross_track_credits(
    v2: dict[str, dict], projects: list[dict], root: pathlib.Path
) -> None:
    """A V2 slice may not credit an artefact a V1 slice already declared as its own."""
    owned = v1_credited(projects, root)
    for key in sorted(v2):
        declaration = v2[key]
        for kind, names in (
            ("table", declaration.get("tables", []) or []),
            ("action", declaration.get("actions", []) or []),
            ("module", declaration.get("modules", []) or []),
        ):
            for name in names:
                artefact = f"{kind}:{name}"
                if artefact in owned:
                    raise SystemExit(
                        f"coverage: {key} credits {artefact}, already delivered by V1 "
                        f"{owned[artefact]}; credit only what the slice first delivers"
                    )


def measure_declared(
    root: pathlib.Path,
    tables: dict[str, str],
    actions: set[str],
    declared_tables: list[str],
    declared_actions: list[str],
    declared_modules: list[str],
    empty_status: str,
) -> dict:
    """Measure declared tables/actions/modules. `empty_status` is V1's `absent`, V2's `proposed`."""
    total = len(declared_tables) + len(declared_actions) + len(declared_modules)
    evidence: list[str] = []
    missing: list[str] = []
    present = 0
    for table in declared_tables:
        if table in tables:
            present += 1
            evidence.append(tables[table])
        else:
            missing.append(f"table {table}")
    for action in declared_actions:
        if action in actions:
            present += 1
        else:
            missing.append(f"action {action}")
    for module in declared_modules:
        found = module_path(root, module)
        if found is not None:
            present += 1
            evidence.append(found)
        else:
            missing.append(f"module {module}")
    status = "built" if present == total else ("partial" if present else empty_status)
    return {
        "total": total,
        "present": present,
        "status": status,
        "measured": {
            "tables": [sum(1 for t in declared_tables if t in tables), len(declared_tables)],
            "actions": [sum(1 for a in declared_actions if a in actions), len(declared_actions)],
            "modules": [
                sum(1 for m in declared_modules if module_path(root, m) is not None),
                len(declared_modules),
            ],
        },
        "evidence": sorted(set(evidence))[:6],
        "missing": missing,
    }


def measure_slice(
    root: pathlib.Path,
    project: dict,
    tables: dict[str, str],
    actions: set[str],
) -> dict:
    key = project["key"]
    plan = project.get("meta", {}).get("plan", "")
    plan_path = root / plan if plan else None
    fields = parse_frontmatter(read(plan_path)) if plan_path and plan_path.exists() else {}
    result = measure_declared(
        root,
        tables,
        actions,
        field_list(fields, "adds_tables"),
        field_list(fields, "adds_actions"),
        field_list(fields, "adds_modules"),
        empty_status="absent",
    )
    if result["total"] == 0:
        override = SLICE_EVIDENCE.get(key)
        if override is None:
            return {
                "status": "planned",
                "measured": {"tables": [0, 0], "actions": [0, 0], "modules": [0, 0]},
                "evidence": [plan] if plan else [],
                "gap": "no declared artefacts and no evidence row; add one",
            }
        return {
            "status": override["status"],
            "measured": {"tables": [0, 0], "actions": [0, 0], "modules": [0, 0]},
            "evidence": list(override["evidence"]),
            "gap": override["gap"],
        }
    return {
        "status": result["status"],
        "measured": result["measured"],
        "evidence": result["evidence"],
        "gap": ", ".join(result["missing"][:6]) if result["missing"] else None,
    }


def measure_v2(
    root: pathlib.Path,
    declaration: dict,
    tables: dict[str, str],
    actions: set[str],
) -> dict:
    """Measure one V2 slice's declared deliverable; a behavioural slice stays a curated row."""
    result = measure_declared(
        root,
        tables,
        actions,
        list(declaration.get("tables", []) or []),
        list(declaration.get("actions", []) or []),
        list(declaration.get("modules", []) or []),
        empty_status="proposed",
    )
    if result["total"] == 0:
        # A behavioural slice declares paths instead of rows. `delivered` proves the behaviour
        # (routes and specs); the checker resolves every path, so a bare status flip cannot
        # claim `built`. A non-built curated row still owes a gap to name what is missing.
        status = declaration.get("status", "proposed")
        evidence = list(declaration.get("evidence") or [])
        for path in declaration.get("delivered") or []:
            if path not in evidence:
                evidence.append(path)
        gap = declaration.get("gap")
        if gap is None and status not in ("built", "archived", "standing"):
            gap = "no declared artefacts and no evidence row; add one"
        return {
            "status": status,
            "measured": {"tables": [0, 0], "actions": [0, 0], "modules": [0, 0]},
            "evidence": evidence or ["docs/SPEC_V2.md"],
            "gap": gap,
        }
    return {
        "status": result["status"],
        "measured": result["measured"],
        "evidence": result["evidence"] or ["docs/SPEC_V2.md"],
        "gap": ", ".join(result["missing"][:6]) if result["missing"] else None,
    }


def dependency_key(dep) -> str | None:
    """The project key a declared dependency names.

    The programme records a dependency as a bare key (the historical seed) or as a typed edge
    `{"to": <KEY>, "kind": <blocks|needs|supersedes|informs>}` (the typed register, #1389).
    """
    if isinstance(dep, str):
        key = dep.strip()
        return key or None
    if isinstance(dep, dict):
        target = dep.get("to") or dep.get("project")
        if isinstance(target, str):
            key = target.strip()
            return key or None
    return None


def tranches(projects: list[dict]) -> tuple[dict[str, int], list[list[str]]]:
    keys = {project["key"] for project in projects}
    deps = {
        project["key"]: [
            key
            for dep in project.get("meta", {}).get("depends_on", []) or []
            if (key := dependency_key(dep)) in keys
        ]
        for project in projects
    }
    level: dict[str, int] = {}
    visiting: list[str] = []
    cycles: list[list[str]] = []

    def visit(key: str) -> int:
        if key in level:
            return level[key]
        if key in visiting:
            cycles.append(visiting[visiting.index(key) :] + [key])
            return 0
        visiting.append(key)
        value = 0 if not deps[key] else 1 + max(visit(dep) for dep in deps[key])
        visiting.pop()
        level[key] = value
        return value

    for key in sorted(keys):
        visit(key)
    return level, cycles


def normalise_issue(value) -> str | None:
    """An issue reference as `#N`; an int, `N` or `#N` all normalise. Empty is `None`."""
    if value is None:
        return None
    text = str(value).strip()
    if not text:
        return None
    digits = text.lstrip("#").strip()
    if not digits.isdigit():
        raise SystemExit(f"coverage.claims: {value!r} is not an issue number")
    return f"#{int(digits)}"


def read_ledger(root: pathlib.Path) -> tuple[dict, str]:
    """The claim ledger and the sha256 of its exact bytes (the feed names its source)."""
    path = root / "docs" / "evidence" / "claims.json"
    raw = path.read_bytes() if path.exists() else b""
    try:
        document = json.loads(raw.decode("utf-8")) if raw else {"rows": []}
    except (json.JSONDecodeError, UnicodeDecodeError):
        document = {"rows": []}
    return document, hashlib.sha256(raw).hexdigest()


def load_remediation_map(root: pathlib.Path) -> dict:
    """The committed class→issue map; absent means every row must carry its own issue."""
    path = root / REMEDIATION_MAP
    if not path.exists():
        return {}
    try:
        document = json.loads(read(path))
    except json.JSONDecodeError as error:
        raise SystemExit(f"coverage.claims: {REMEDIATION_MAP} is not valid JSON: {error}")
    return document if isinstance(document, dict) else {}


def load_registry(root: pathlib.Path) -> dict[int, dict]:
    """The issue registry the gate validates against, keyed by number.

    The standalone committed registry was retired in conveyor#4369; the live-published
    snapshot embeds its own issue_registry in programme.json, the same shape the live GitHub
    reader publishes.
    """
    programme_path = root / "docs" / "design" / "data" / "programme.json"
    if programme_path.exists():
        document = json.loads(read(programme_path))
        registry = document.get("issue_registry") if isinstance(document, dict) else None
        rows = registry.get("issues") if isinstance(registry, dict) else None
        if isinstance(rows, list):
            return {issue["number"]: issue for issue in rows if isinstance(issue, dict) and "number" in issue}
    return {}


def resolve_kind_issue(mapping: dict, kind: str, verdict: str) -> str | None:
    """The class default for a `(kind, verdict)`; a verdict-specific row wins over the kind."""
    by_verdict = mapping.get("by_kind_verdict") or {}
    specific = (by_verdict.get(kind) or {}).get(verdict)
    if specific is not None:
        return normalise_issue(specific)
    return normalise_issue((mapping.get("by_kind") or {}).get(kind))


def resolve_row_issue(row: dict, mapping: dict, registry: dict[int, dict]) -> str | None:
    """The owning issue for a non-PROVEN row.

    A row's own `remediation_issue` is honoured unless the committed registry shows it CLOSED — a
    closed issue cannot finish an open gap, so the class's live unit takes over. An issue the
    registry does not yet know is still honoured: the open-check in `check-claims-feed` then names
    the absence, so a lagging registry reds the gate rather than silently reassigning the gap.
    """
    candidate = normalise_issue(row.get("remediation_issue"))
    if candidate is not None:
        known = registry.get(int(candidate.lstrip("#")))
        if known is None or known.get("state") == "OPEN":
            return candidate
    return resolve_kind_issue(mapping, row.get("kind"), row.get("verdict"))


def category_sample(row: dict, members: list[dict]) -> dict | None:
    """A category's sample, from its evidence detail or its member output rows.

    The evidence sample wins when present. Otherwise the ledger's own `output` rows of the
    category give `{size, proven, source: "ledger members"}`. With neither, the sample is `None`
    — never `{0,0}`, which reads as "nothing sampled" and outranks nothing.
    """
    evidence = row.get("evidence")
    if isinstance(evidence, dict):
        detail = evidence.get("detail")
        if isinstance(detail, dict):
            sample = detail.get("sample")
            if isinstance(sample, dict):
                size = sample.get("size", sample.get("total"))
                proven = sample.get("proven", sample.get("proven_count"))
            else:
                size = detail.get("sample_size")
                proven = detail.get("sample_proven")
            try:
                if size is not None and proven is not None:
                    return {
                        "size": int(size),
                        "proven": int(proven),
                        "source": "evidence",
                    }
            except (TypeError, ValueError):
                pass
    if members:
        return {
            "size": len(members),
            "proven": sum(1 for member in members if member.get("verdict") == "PROVEN"),
            "source": "ledger members",
        }
    return None


def claims_feed(root: pathlib.Path, registry: dict[int, dict] | None = None) -> dict:
    """The `claims-feed/v1` block: counts, every non-PROVEN row with its owner, and the PROVEN ids.

    A row's own `remediation_issue` wins over the class default unless the registry shows it
    CLOSED (see `resolve_row_issue`); when it does, `issue` is the live class unit,
    `recorded_issue` preserves the row's own pointer, and `issue_overridden` is true — the
    override is visible, never silent. A non-PROVEN row that resolves to no issue fails the
    build, named. `proven` carries every PROVEN row as `{id, kind}` so the Outputs page can render
    a proven claim, not a blank; `rows` stays non-PROVEN only. `sample` is carried only for a
    category (see `category_sample`).
    """
    document, sha = read_ledger(root)
    mapping = load_remediation_map(root)
    if registry is None:
        registry = load_registry(root)
    ledger_rows = [
        row
        for row in document.get("rows", [])
        if isinstance(row, dict) and row.get("id")
    ]
    members_by_category: dict[str, list[dict]] = {}
    for row in ledger_rows:
        if row.get("kind") == "output" and row.get("category"):
            members_by_category.setdefault(row["category"], []).append(row)

    counts: dict[str, dict] = {}
    for kind in sorted({row.get("kind") for row in ledger_rows}):
        rows = [row for row in ledger_rows if row.get("kind") == kind]
        entry = {verdict: 0 for verdict in CLAIM_VERDICTS}
        for row in rows:
            verdict = row.get("verdict") or "UNPROVEN"
            entry[verdict] = entry.get(verdict, 0) + 1
        entry["total"] = len(rows)
        entry["issue"] = normalise_issue((mapping.get("by_kind") or {}).get(kind))
        counts[kind] = entry

    feed_rows: list[dict] = []
    proven_rows: list[dict] = []
    for row in sorted(ledger_rows, key=lambda item: item["id"]):
        kind = row.get("kind")
        verdict = row.get("verdict")
        if verdict == "PROVEN":
            proven_rows.append({"id": row["id"], "kind": kind})
            continue
        recorded = normalise_issue(row.get("remediation_issue"))
        issue = resolve_row_issue(row, mapping, registry)
        if issue is None:
            raise SystemExit(
                f"coverage.claims: {row['id']} ({kind}:{verdict}) resolves to no issue; "
                f"add it to {REMEDIATION_MAP}"
            )
        category = row.get("category") or row.get("subject")
        feed_rows.append(
            {
                "id": row["id"],
                "kind": kind,
                "verdict": verdict if verdict in CLAIM_VERDICTS else "UNPROVEN",
                "reason": row.get("reason") or "",
                "issue": issue,
                "recorded_issue": recorded,
                "issue_overridden": recorded is not None and issue != recorded,
                "title": row.get("title") or row.get("subject") or row["id"],
                "category": row.get("category"),
                "project_id": row.get("project_id") or row.get("project"),
                "sample": (
                    category_sample(row, members_by_category.get(category, []))
                    if kind == "output-category"
                    else None
                ),
            }
        )

    generated_at = max(
        (
            str(evidence["recorded_at"])
            for row in ledger_rows
            if isinstance(row.get("evidence"), dict)
            and (evidence := row["evidence"]).get("recorded_at")
        ),
        default=None,
    )
    return {
        "schema": "claims-feed/v1",
        "generated_at": generated_at,
        "ledger_sha256": sha,
        "counts": counts,
        "rows": feed_rows,
        "proven": proven_rows,
    }


def build(root: pathlib.Path, apply_proofs: bool = True) -> dict:
    """The measured coverage record, with the claim ledger's proof rule applied by default.

    `apply_proofs=False` stops before the proof rule and returns the static measurement; the
    claim ledger reads those statuses as `claimed_status`, so a downgrade stays visible beside
    the verdict that caused it.
    """
    seed = json.loads(read(root / "seed" / "programme.json"))
    # The committed issue registry was retired in conveyor#4369; an absent file reads as no
    # registry (load_registry returns {}).
    registry = load_registry(root)
    actions_path = root / "docs" / "design" / "data" / "actions.json"
    if not actions_path.exists():
        raise SystemExit(
            "coverage: docs/design/data/actions.json is missing; run "
            "`conveyor admin actions dump --json --out docs/design/data/actions.json`"
        )
    actions = set(json.loads(read(actions_path))["actions"])
    tables = table_index(root)
    projects, seed_by_key, has_live_snapshot = programme_projects(root)
    v2 = v2_artefacts(root)
    refuse_cross_track_credits(v2, projects, root)
    levels, cycles = tranches(projects)

    rows: list[dict] = []
    for project in sorted(projects, key=lambda p: p["key"]):
        meta = project.get("meta", {})
        track = meta.get("track", "")
        key = project["key"]
        if track == "v1" and re.match(r"^S\d{2}[a-z]?$", key):
            measured = measure_slice(root, project, tables, actions)
        elif track == "v2":
            declaration = v2.get(key)
            if declaration is None:
                raise SystemExit(
                    f"coverage: V2 slice {key} has no declaration in "
                    "scripts/v2-slice-artefacts.json"
                )
            measured = measure_v2(root, declaration, tables, actions)
        elif key == "SPEC-V2":
            measured = {
                "status": "built",
                "measured": {"tables": [0, 0], "actions": [0, 0], "modules": [0, 0]},
                "evidence": ["docs/SPEC_V2.md"],
                "gap": None,
            }
        elif key == "DESIGN-PUBLISH":
            measured = {
                "status": "built",
                "measured": {"tables": [0, 0], "actions": [0, 0], "modules": [0, 0]},
                "evidence": ["docs/design/README.md", "docs/design/studio.html"],
                "gap": "published by PR today; P4 makes it live from the tenant rows",
            }
        elif key == "PLATFORM":
            measured = {
                "status": "standing",
                "measured": {"tables": [0, 0], "actions": [0, 0], "modules": [0, 0]},
                "evidence": [".github/workflows/ci-public.yml", "Dockerfile"],
                "gap": "standing project; CI and platform work continues",
            }
        elif key in SLICE_EVIDENCE:
            # A cross-cutting project whose deliverable is a named artefact and whose plan
            # declares no tables/actions/modules (P0 today). A shipped capability may declare
            # its own tables/actions/modules; presence is measured against the tree so a
            # delivered capability is never left reading `planned` on a document's assertion.
            override = SLICE_EVIDENCE[key]
            declared_tables = list(override.get("tables", []))
            declared_actions = list(override.get("actions", []))
            declared_modules = list(override.get("modules", []))
            if declared_tables or declared_actions or declared_modules:
                result = measure_declared(
                    root,
                    tables,
                    actions,
                    declared_tables,
                    declared_actions,
                    declared_modules,
                    empty_status=override["status"],
                )
                measured = {
                    "status": result["status"],
                    "measured": result["measured"],
                    "evidence": list(
                        dict.fromkeys(list(override["evidence"]) + result["evidence"])
                    ),
                    "gap": (
                        ", ".join(result["missing"][:6])
                        if result["missing"]
                        else override.get("gap")
                    ),
                }
            else:
                measured = {
                    "status": override["status"],
                    "measured": {"tables": [0, 0], "actions": [0, 0], "modules": [0, 0]},
                    "evidence": list(override["evidence"]),
                    "gap": override["gap"],
                }
        else:
            fallback_evidence = (
                [meta.get("plan", "")]
                if meta.get("plan")
                else (["docs/design/data/programme.json"] if project.get("_live_only") else [])
            )
            measured = {
                "status": "planned",
                "measured": {"tables": [0, 0], "actions": [0, 0], "modules": [0, 0]},
                "evidence": fallback_evidence,
                "gap": "unknown project shape; add an evidence row",
            }
        deferred = bool(
            meta.get("deferred")
            or meta.get("closure_deferred_to_tranche")
            or meta.get("deferred_to_tranche")
            or "deferred" in str(meta.get("plan_status", "")).lower()
            or "deferred" in str(meta.get("measured_status", "")).lower()
            or "deferred" in str(meta.get("status", "")).lower()
        )
        deferred_to = meta.get("closure_deferred_to_tranche") or meta.get("deferred_to_tranche")
        row = {
            "key": key,
            "name": project.get("name", key),
            "track": track,
            "plan": meta.get("plan"),
            "status": measured["status"],
            "measured": measured["measured"],
            "evidence": [item for item in measured["evidence"] if item],
            "gap": measured["gap"],
            "tranche": levels.get(key, 0),
            "deferred": deferred,
            "units": units(project, registry),
            # The live programme status from the snapshot wins over the frozen seed's status;
            # the seed status is kept beside it so a reopened project is visible as a change.
            "project_status": str(project.get("status") or ""),
        }
        if project.get("_seed_status") is not None:
            row["seed_status"] = str(project.get("_seed_status") or "")
        if project.get("_live_only"):
            row["live_only"] = True
        if meta.get("reopen_reason"):
            row["reopen_reason"] = str(meta["reopen_reason"])
        if deferred_to:
            row["deferred_to_tranche"] = deferred_to
        if meta.get("roadmap"):
            row["roadmap"] = meta["roadmap"]
        rows.append(row)

    by_key = {row["key"]: row for row in rows}
    for row in rows:
        project = next(p for p in projects if p["key"] == row["key"])
        deps = [
            key
            for dep in project.get("meta", {}).get("depends_on", []) or []
            if (key := dependency_key(dep))
        ]
        row["blocked_by"] = sorted(
            dep
            for dep in deps
            if dep in by_key and by_key[dep]["status"] not in ("built", "archived", "standing")
        )
        row["parallel_with"] = sorted(
            other["key"]
            for other in rows
            if other["key"] != row["key"] and other["tranche"] == row["tranche"]
        )

    # The proof rule runs after the dependency edges are computed: `blocked_by` asks whether the
    # dependency delivered, which is the measured fact, not the proof state of this record.
    proofs: dict[str, dict] = {}
    window = EVIDENCE_WINDOW_DAYS
    for row in rows:
        row["proof"] = "NONE"
    if apply_proofs:
        proofs, window = claim_proofs(root)
        for row in rows:
            if row["status"] == "built":
                row["status"], row["gap"], row["proof"] = proven(
                    proofs, f"project:{row['key']}", "built", window=window
                )

    # A project that measures no tables, actions or modules does not earn `built` from a
    # committed document: it carries the disposition the record supports (#2167 P3) —
    # behavioural with its open unit, document-only with the output and gate its plan declares,
    # or archived. `standing` and `archived` rows already name their disposition in the gap.
    for row in rows:
        if any(total for _, total in row["measured"].values()):
            continue
        if row["status"] in ("archived", "standing"):
            continue
        open_units = list(row["units"]["open_numbers"])
        row["status"], row["gap"] = zero_measured_disposition(
            proofs.get(f"project:{row['key']}"), open_units
        )

    page_rows, invoked = screens(root, proofs, window, apply_proofs)
    action_names = {item["name"] for item in invoked}
    project_status_counts: dict[str, int] = {}
    for row in rows:
        status = row.get("project_status") or ""
        if status:
            project_status_counts[status] = project_status_counts.get(status, 0) + 1
    summary_projects = {
        "total": len(rows),
        "live_snapshot": has_live_snapshot,
        "seed_total": len(seed_by_key),
        "by_project_status": dict(sorted(project_status_counts.items())),
        "by_status": {
            status: sum(1 for row in rows if row["status"] == status)
            for status in STATUSES
        },
        "with_open_units": sum(1 for row in rows if row["units"]["open"] > 0),
        "without_open_units": sum(1 for row in rows if row["units"]["open"] == 0),
        # A proof gap is not an unowned delivery gap: `unproven` says the evidence is missing,
        # and the claim ledger owns that fact. `uncovered` keeps its original meaning — work
        # that nobody is doing.
        "uncovered": sorted(
            row["key"]
            for row in rows
            if row["status"] in ("partial", "planned", "absent", "proposed")
            and row["units"]["open"] == 0
        ),
    }
    summary_screens = {
        "total": len(page_rows),
        "by_status": {
            status: sum(1 for row in page_rows if row["status"] == status)
            for status in SCREEN_STATUSES
        },
        "actions_invoked": len(action_names),
    }
    document = {
        "version": 1,
        "summary": {"projects": summary_projects, "screens": summary_screens},
        "cycles": cycles,
        "projects": rows,
        "screens": page_rows,
        "actions_invoked": sorted(invoked, key=lambda item: (item["name"], item["line"])),
    }
    document["claims"] = claims_feed(root, registry)
    return document


def measured_statuses(root: pathlib.Path) -> dict[str, str]:
    """Every screen and project's status before the proof rule, keyed by claim id.

    The claim ledger records these as `claimed_status`. That is the claim the static record makes
    (`built` from a plan's declared artefacts, `live` from a page), so a project the ledger
    downgrades shows `claimed_status: built` beside `verdict: UNPROVEN` — the downgrade and its
    cause, rather than a row that only says `unproven`.
    """
    document = build(root, apply_proofs=False)
    statuses = {f"screen:{row['key']}": row["status"] for row in document["screens"]}
    statuses.update({f"project:{row['key']}": row["status"] for row in document["projects"]})
    return statuses


def self_test() -> None:
    """The live-attachment union, the orphan control, and the probe window, on fixtures."""
    project = {"key": "T99", "meta": {"issues": [1]}}
    registry = {
        1: {"state": "CLOSED", "labels": [{"name": "T99"}]},
        2: {"state": "OPEN", "labels": [{"name": "T99"}, {"name": "status:claimed"}]},
        3: {"state": "OPEN", "labels": [{"name": "other"}]},
        4: {"state": "CLOSED", "labels": [{"name": "T99"}]},
    }
    registry[5] = {
        "state": "OPEN",
        "labels": [{"name": "T99"}, {"name": "rollup"}],
    }
    covered = units(project, registry)
    assert covered["numbers"] == [1, 2, 5], covered["numbers"]
    assert covered["open_numbers"] == [2], covered["open_numbers"]
    assert covered["open"] == 1 and covered["claimed"] == 1, covered
    assert 3 not in covered["numbers"], "an open issue without the key label must not attach"
    assert 4 not in covered["numbers"], "a closed labelled issue must not attach"
    assert 5 not in covered["open_numbers"], "a rollup container is never an open unit"
    assert 1 in covered["numbers"], "the historical union keeps a closed seed issue"

    orphan = units({"key": "T98", "meta": {"issues": [1]}}, registry)
    assert orphan["numbers"] == [1] and orphan["open"] == 0, orphan
    assert orphan["open_numbers"] == [], orphan["open_numbers"]

    claim = {"verdict": "HONEST-EMPTY", "reason": 'empty; output: "The output"; gate: signed off'}
    status, gap = zero_measured_disposition(claim, [])
    assert status == "unproven" and gap.startswith("document-only"), gap
    assert '"The output"' in gap and "signed off" in gap and "gate pending (#2083)" in gap, gap
    status, gap = zero_measured_disposition(
        {"verdict": "UNPROVEN", "probe": "cargo test -p conveyor-domain", "plan": "S03.md"}, []
    )
    assert status == "unproven" and gap.startswith("behavioural") and "S03.md" in gap, gap
    status, gap = zero_measured_disposition(claim, [1725])
    assert status == "planned" and "behavioural" in gap and "#1725" in gap, gap
    status, gap = zero_measured_disposition({"verdict": "UNPROVEN"}, [])
    assert status == "unproven" and gap.startswith("no disposition recorded"), gap

    # The real-app screen contract: three legs, each independently required. A module with no
    # wiring is a mock; a spec that never names the route does not prove it.
    import tempfile

    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        for relative in ("apps/web/src/screens", "apps/web/e2e"):
            (root / relative).mkdir(parents=True)
        app = root / "apps/web/src/app.rs"
        module = root / "apps/web/src/screens/alpha.rs"
        spec = root / "apps/web/e2e/alpha.spec.ts"
        contract = {
            "route": "/alpha",
            "module": "apps/web/src/screens/alpha.rs",
            "spec": "apps/web/e2e/alpha.spec.ts",
        }
        app.write_text('<Route path=path!("/alpha") view=Alpha/>\n')
        module.write_text(
            'let can = ctx.has_action("alpha.list");\n'
            'let rows = client.invoke("alpha.list", input, options).await?;\n'
        )
        spec.write_text('test("alpha", async ({ page }) => { await page.goto("/alpha"); });\n')
        ok, evidence, missing = screen_contract(root, contract)
        assert ok and not missing, (ok, evidence, missing)
        assert any("apps/web/src/screens/alpha.rs" in line for line in evidence), evidence

        app.write_text("")
        assert screen_contract(root, contract)[0] is False, "a contract without its route is not live"
        assert "route" in screen_contract(root, contract)[2], screen_contract(root, contract)

        app.write_text('<Route path=path!("/alpha") view=Alpha/>\n')
        module.write_text("// a static mock\n")
        assert screen_contract(root, contract)[0] is False, (
            "a module with no action wiring is a mock, not a live panel"
        )

        module.write_text('let can = ctx.has_action("alpha.list");\n')
        spec.write_text('test("alpha", async ({ page }) => { await page.goto("/alphabet"); });\n')
        assert screen_contract(root, contract)[0] is False, (
            "a spec that never names the route does not prove it"
        )

    now = dt.datetime(2026, 12, 10, tzinfo=dt.timezone.utc)
    fresh = {
        "id": "project:X",
        "verdict": "PROVEN",
        "evidence": {"sha256": "0" * 64, "recorded_at": "2026-12-09T10:00:00+00:00"},
    }
    assert proven({fresh["id"]: fresh}, "project:X", "built", window=30, now=now) == (
        "built",
        None,
        "PROVEN",
    )
    stale = {**fresh, "evidence": {**fresh["evidence"], "recorded_at": "2026-11-01T10:00:00+00:00"}}
    status, gap, proof = proven({stale["id"]: stale}, "project:X", "built", window=30, now=now)
    assert status == "unproven" and "re-probe" in (gap or "") and proof == "PROVEN", (status, gap)
    missing = proven({}, "project:X", "built", window=30, now=now)
    assert missing == ("unproven", "not proven live: no probe recorded", "NONE"), missing
    print(
        "build-coverage: self-test OK — the seed+label union, the orphan control, "
        "the zero-measured disposition, the real-app screen contract and the probe window"
    )


def parse_committed_document(actual: str, suffix: str) -> dict:
    """Parse a committed coverage file: JSON directly, or the `coverage.js` wrapper.

    `coverage.js` is `window.CONVEYOR_COVERAGE = <json>;`; stripping that prefix and trailing
    semicolon gives the real committed document, so `--check` reports the committed status
    instead of `committed=None` (STUD.1, conveyor#3344).
    """
    text = actual.strip()
    if suffix == ".js":
        prefix = "window.CONVEYOR_COVERAGE = "
        if text.startswith(prefix):
            text = text[len(prefix):].strip()
        elif text:
            return {}
    if text.endswith(";"):
        text = text[:-1].rstrip()
    try:
        document = json.loads(text)
    except json.JSONDecodeError:
        return {}
    return document if isinstance(document, dict) else {}


def stale_project_lines(document: dict, committed: dict) -> list[str]:
    """The first stale project line per status/module difference, naming the real committed row."""
    for row in document.get("projects", []):
        old = next(
            (p for p in committed.get("projects", []) if p.get("key") == row.get("key")),
            None,
        )
        if old is None or old.get("status") != row.get("status"):
            old_status = old.get("status") if old is not None else None
            old_module = old.get("module") if old is not None else None
            return [
                f"  {row['key']}: committed={old_status} measured={row['status']} "
                f"(committed_module={old_module}, measured_module={row.get('module')})"
            ]
    return []


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", default=pathlib.Path(__file__).resolve().parents[1])
    parser.add_argument(
        "--check",
        action="store_true",
        help="recompute and compare both committed files; write nothing",
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="assert the seed+label union, the orphan control and the real-app screen contract on fixtures and exit",
    )
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    root = pathlib.Path(args.root).resolve()
    document = build(root)
    pretty = json.dumps(document, indent=2, sort_keys=True) + "\n"
    wrapper = "window.CONVEYOR_COVERAGE = " + json.dumps(
        document, sort_keys=True, separators=(",", ":")
    ) + ";\n"
    data_dir = root / "docs" / "design" / "data"
    json_path = data_dir / "coverage.json"
    js_path = data_dir / "coverage.js"
    if args.check:
        failures = 0
        for path, expected in ((json_path, pretty), (js_path, wrapper)):
            actual = read(path) if path.exists() else ""
            if actual == expected:
                print(f"coverage: {path.relative_to(root)} is current")
                continue
            failures += 1
            print(f"coverage: {path.relative_to(root)} is STALE", file=sys.stderr)
            committed = parse_committed_document(actual, path.suffix)
            for line in stale_project_lines(document, committed):
                print(line, file=sys.stderr)
            print(
                "  regenerate with `python3 scripts/build-coverage.py`",
                file=sys.stderr,
            )
        sys.exit(1 if failures else 0)
    data_dir.mkdir(parents=True, exist_ok=True)
    # Atomic per-file replace: concurrent test processes in one shard derive this build output
    # from the same tracked sources and must never observe a truncated file mid-write.
    for target, content in ((json_path, pretty), (js_path, wrapper)):
        temp = target.with_name(f".{target.name}.{os.getpid()}.tmp")
        temp.write_text(content, encoding="utf-8")
        os.replace(temp, target)
    summary = document["summary"]
    print(
        f"coverage: {summary['projects']['total']} projects "
        f"({summary['projects']['by_status']}), "
        f"{summary['screens']['total']} screens "
        f"({summary['screens']['by_status']}), "
        f"cycles={len(document['cycles'])}, "
        f"uncovered={len(summary['projects']['uncovered'])}"
    )


if __name__ == "__main__":
    main()
