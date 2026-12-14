#!/usr/bin/env python3
"""The Leptos reach record — every action, route and entity kind, accounted.

This is the UI-completeness instrument behind conveyor#1641 (the studio completeness floor). It
reads the frozen census (`docs/evidence/walk-census.json`) and the web client's own sources, and
writes `docs/evidence/web-coverage.json`: one row per census action, one per route, one per entity
kind, with a per-domain summary and the gaps the floor must close.

Classes
-------
* **control** — a screen names the action at a call site (`invoke(`, `read_rows(`), so the action
  has a contextual control. The match is a source seam, not a browser run: a dynamic
  `ctx.invoke(action, …)` is counted only when the literal that feeds it is in the same window.
* **gate** — the action is named, but only as a gate or a candidate list (`Gate::Action`,
  `has_action(`, `manifest_actions(`), never at a call site.
* **palette** — the action is not named in `apps/web/src` at all. It is still reachable through
  the ⌘K palette, which lists the caller's role-filtered manifest and opens the typed sheet; the
  class measures contextual reach, not API reach.
* **machine-only** — the compiled role table (`Scope::granted_to`) gives none of the action's
  scopes to a human role (Admin, Member, Viewer). Such an action is not a UI gap.

Routes are classed `nav` (a static route in the NAV table), `detail` (a parameterised route), or
`missing-nav` (a static route the shell does not list). Every route must be referenced by a visit
in `apps/web/e2e/`; a route without one is a gap.

The gates (`--check`) are: every action and route has a class; every route has a spec visit; every
static top-level route is in NAV; and the live **route and action** tables do not drift from the
frozen census. Drift is fixed by re-freezing the census in the change that moves the registry
(`python3 scripts/build-walk-coverage.py --freeze`), so the comparator never silently lags what
the server serves. The record itself is a build output (like `walk-coverage.json`), not a
committed baseline: a 709-row file rewritten by every UI PR would be a conflict hotspot, so only
the census is frozen. Entity-kind depth is reported, never gated: the generic Records surface is
the floor, and a dedicated list/detail is a domain increment.

`--self-test` runs the pure rule matrix on fixtures — no repository read, no clock, no network.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import re
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
CENSUS = ROOT / "docs/evidence/walk-census.json"
ACTIONS_JSON = ROOT / "docs/design/data/actions.json"
APP = ROOT / "apps/web/src/app.rs"
WEB = ROOT / "apps/web/src"
E2E = ROOT / "apps/web/e2e"
STATUS = ROOT / "apps/web/src/status.rs"
SPEC_RS = ROOT / "crates/actions/src/spec.rs"
REPORT = ROOT / "docs/evidence/web-coverage.json"
# The role/scope definitions moved to the dependency-free leaf for Aeneas extraction
# (conveyor#2579); `build_from_repo` reads both through `walk.spec_source()`.

HUMAN_ROLES = frozenset({"Admin", "Member", "Viewer"})
CONTROL_CALL = re.compile(r"\b(?:invoke|read_rows)\s*\(")


# ── loading and pure helpers ───────────────────────────────────────────────────────────


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        sys.exit(f"build-web-coverage: cannot load {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def strip_comments(text: str) -> str:
    """Remove Rust comments, keeping line numbering and string literals intact."""
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)
    lines: list[str] = []
    for line in text.splitlines():
        in_string = False
        escaped = False
        cut = len(line)
        for index, char in enumerate(line):
            if in_string:
                if escaped:
                    escaped = False
                elif char == "\\":
                    escaped = True
                elif char == '"':
                    in_string = False
            else:
                if char == '"':
                    in_string = True
                elif char == "/" and index + 1 < len(line) and line[index + 1] == "/":
                    cut = index
                    break
        lines.append(line[:cut])
    return "\n".join(lines)


def read_sources() -> dict[str, str]:
    """Every web source, comment-stripped, keyed by repo-relative path."""
    sources: dict[str, str] = {}
    for path in sorted(WEB.rglob("*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        sources[rel] = strip_comments(path.read_text())
    return sources


def literal_hits(sources: dict[str, str], name: str) -> list[tuple[str, int]]:
    needle = f'"{name}"'
    hits: list[tuple[str, int]] = []
    for rel, text in sources.items():
        for line_number, line in enumerate(text.splitlines(), start=1):
            if needle in line:
                hits.append((rel, line_number))
    return hits


def is_control(sources: dict[str, str], rel: str, line_number: int) -> bool:
    """Whether the literal at this line sits at a call site (a 5-line window)."""
    lines = sources[rel].splitlines()
    low = max(1, line_number - 2)
    high = min(len(lines), line_number + 2)
    return bool(CONTROL_CALL.search("\n".join(lines[low - 1 : high])))


def parse_grants(spec_text: str) -> dict[str, set[str]]:
    """`Scope::Variant -> roles that hold it`, from the `granted_to` match itself.

    Handles both expression arms (`true`, `member`, `admin`, `matches!(role, ...)`) and the
    explicit `match role { ... }` exception arms the leaf uses for `evals:approve`,
    `studio:write`, `studio:propose` and `lessons:review`.
    """
    match = re.search(
        r"pub fn granted_to\(self, role: Role\) -> bool \{(.*?)\n    \}\n\}", spec_text, re.S
    )
    if not match:
        return {}
    grants: dict[str, set[str]] = {}
    arm = re.compile(
        r"((?:Self::\w+(?:\s*\|\s*Self::\w+)*))\s*=>\s*"
        r"(?:(true|member|admin)\b|matches!\(([^)]*)\)|match role \{([^{}]*)\})",
        re.S,
    )
    for found in arm.finditer(match.group(1)):
        names, simple, matched, nested = found.groups()
        if simple == "true":
            roles = {"Admin", "Member", "Viewer", "KataExecutor"}
        elif simple == "member":
            roles = {"Admin", "Member", "KataExecutor"}
        elif simple == "admin":
            roles = {"Admin", "KataExecutor"}
        elif matched:
            roles = set(re.findall(r"Role::(\w+)", matched))
        else:
            roles = set()
            for guards, verdict in re.findall(
                r"((?:Role::\w+(?:\s*\|\s*Role::\w+)*))\s*=>\s*(true|false)", nested
            ):
                if verdict == "true":
                    roles.update(re.findall(r"Role::(\w+)", guards))
        for variant in re.findall(r"Self::(\w+)", names):
            grants[variant] = roles
    return grants


def human_scope_map(grants: dict[str, set[str]], scope_map: dict[str, str]) -> dict[str, bool]:
    """Wire scope -> whether any human role holds it."""
    result: dict[str, bool] = {}
    for variant, wire in scope_map.items():
        roles = grants.get(variant)
        if roles is None:
            continue
        result[wire] = bool(roles & HUMAN_ROLES)
    return result


def classify_action(
    action: dict[str, Any],
    sources: dict[str, str],
    human_scopes: dict[str, bool],
) -> tuple[str | None, list[str]]:
    """The action's reach class and up to three source citations."""
    scopes = action.get("scopes") or []
    decisions = [human_scopes.get(scope) for scope in scopes]
    if any(decision is False for decision in decisions):
        return "machine-only", []
    if any(decision is None for decision in decisions):
        return None, []
    hits = literal_hits(sources, action["name"])
    evidence = [f"{rel}:{line}" for rel, line in hits[:3]]
    if any(is_control(sources, rel, line) for rel, line in hits):
        return "control", evidence
    if hits:
        return "gate", evidence
    return "palette", []


def normalize_visit(target: str) -> str:
    """A route visit as a segment pattern: `${…}` becomes `:p`, the query and fragment drop."""
    target = target.split("?", 1)[0].split("#", 1)[0]
    return re.sub(r"\$\{[^}]*\}", ":p", target)


def e2e_visits() -> dict[str, set[str]]:
    """Route visit patterns in the e2e tree -> the files that visit them."""
    visits: dict[str, set[str]] = {}
    for path in sorted(E2E.rglob("*.ts")):
        text = strip_comments(path.read_text())
        for quoted, template in re.findall(
            r"(?:goto|visit)\(\s*(?:\"([^\"]+)\"|`([^`]+)`)", text
        ):
            target = quoted or template or ""
            if not target.startswith("/"):
                continue
            visits.setdefault(normalize_visit(target), set()).add(path.name)
    return visits


def route_specs(
    pattern: str, visits: dict[str, set[str]], static_routes: set[str] | None = None
) -> list[str]:
    """The e2e files that visit a route pattern.

    A static pattern matches its literal. A parameterised pattern matches a visit with the same
    segment count and the same literal segments, where a template's `:p` (or a concrete id) is the
    wildcard; a visit that is itself a declared static route never credits a parameterised route,
    so `/evals/benchmarks` is not an `/evals/:eval_id` visit.
    """
    if ":" not in pattern:
        return sorted(visits.get(pattern, set()))
    static_routes = static_routes or set()
    want = [":p" if segment.startswith(":") else segment for segment in pattern.strip("/").split("/")]
    matched: set[str] = set()
    for target, files in visits.items():
        if target in static_routes:
            continue
        have = target.strip("/").split("/")
        if len(have) != len(want):
            continue
        if all(want_segment == ":p" or want_segment == have_segment
               for want_segment, have_segment in zip(want, have)):
            matched.update(files)
    return sorted(matched)


def nav_hrefs(status_text: str) -> set[str]:
    match = re.search(r"pub const NAV:.*?= &\[(.*?)\n\s*\];", status_text, re.S)
    if not match:
        return set()
    return set(re.findall(r'"(/[^"]*)"', match.group(1)))


def action_domains(actions: list[dict[str, Any]]) -> list[dict[str, Any]]:
    domains: dict[str, dict[str, Any]] = {}
    for action in actions:
        prefix = action["name"].split(".", 1)[0]
        row = domains.setdefault(
            prefix,
            {
                "prefix": prefix,
                "actions": 0,
                "control": 0,
                "gate": 0,
                "palette": 0,
                "machine_only": 0,
                "unclassified": 0,
                "read": 0,
                "write": 0,
                "destructive": 0,
                "spend": 0,
            },
        )
        row["actions"] += 1
        reach = action.get("reach")
        # The row keys are snake_case; classify_action's class is `machine-only`.
        row["unclassified" if reach is None else reach.replace("-", "_")] += 1
        effect = action.get("effect")
        if effect in ("read", "write", "destructive", "spend"):
            row[effect] += 1
    return [domains[key] for key in sorted(domains)]


def kind_rows(
    actions: list[dict[str, Any]], sources: dict[str, str], generic_records: bool = False
) -> list[dict[str, Any]]:
    by_name = {action["name"]: action for action in actions}
    prefixes = {
        name.split(".", 1)[0]
        for name in by_name
        if name.endswith(".list") and name[: -len(".list")] + ".get" in by_name
    }
    sheet_kinds = set(re.findall(r'kind\s*=\s*"([a-z][a-z0-9_]*)"', "\n".join(sources.values())))
    sheet_kinds |= set(re.findall(r'kind:\s*Some\("([a-z][a-z0-9_]*)"\)', "\n".join(sources.values())))
    rows: list[dict[str, Any]] = []
    for prefix in sorted(prefixes):
        list_action = by_name.get(f"{prefix}.list", {})
        get_action = by_name.get(f"{prefix}.get", {})
        list_control = list_action.get("reach") == "control"
        get_control = get_action.get("reach") == "control"
        sheet = prefix in sheet_kinds
        if list_control and get_control:
            surface = "full"
        elif list_control:
            surface = "list"
        elif get_control:
            surface = "detail"
        elif sheet:
            surface = "record-sheet"
        else:
            surface = "none"
        evidence = sorted(
            set((list_action.get("evidence") or []) + (get_action.get("evidence") or []))
        )
        rows.append(
            {
                "prefix": prefix,
                "list": "control" if list_control else "none",
                "get": "control" if get_control else "none",
                "record_sheet": sheet,
                "surface": surface,
                "generic_inspector": generic_records and surface == "none",
                "evidence": evidence,
            }
        )
    return rows


# ── the report ────────────────────────────────────────────────────────────────────────


def build_report(
    census: dict[str, Any],
    live_actions: set[str],
    live_views: dict[str, str],
    sources: dict[str, str],
    status_text: str,
    visits: dict[str, set[str]],
    grants: dict[str, set[str]],
    scope_map: dict[str, str],
    census_sha256: str | None = None,
) -> dict[str, Any]:
    human_scopes = human_scope_map(grants, scope_map)
    actions: list[dict[str, Any]] = []
    gaps: list[str] = []
    for row in census["actions"]:
        reach, evidence = classify_action(row, sources, human_scopes)
        if reach is None:
            gaps.append(f"action {row['name']}: unclassified (a scope is not in the role table)")
        actions.append({**row, "reach": reach, "evidence": evidence})

    nav = nav_hrefs(status_text)
    static_routes = {row["pattern"] for row in census["routes"] if ":" not in row["pattern"]}
    routes: list[dict[str, Any]] = []
    for row in census["routes"]:
        pattern = row["pattern"]
        specs = route_specs(pattern, visits, static_routes)
        detail = ":" in pattern
        if detail:
            route_class = "detail"
        elif pattern in nav:
            route_class = "nav"
        elif live_views.get(pattern) == "LegacyInferenceRoute":
            # The legacy alias redirects to /settings/services; it is not a destination, so it
            # must not carry a NAV entry (conveyor#1725 P6).
            route_class = "redirect"
        else:
            route_class = "missing-nav"
        if not specs:
            gaps.append(f"route {pattern}: no e2e visit")
        if route_class == "missing-nav":
            gaps.append(f"route {pattern}: top-level and not in NAV")
        if row.get("view") != live_views.get(pattern):
            gaps.append(
                f"route {pattern}: census view {row.get('view')!r} != live {live_views.get(pattern)!r}"
            )
        routes.append(
            {
                "pattern": pattern,
                "view": row.get("view"),
                "room": row.get("room"),
                "owner": row.get("owner"),
                "walk_spec": row.get("spec"),
                "web_specs": specs,
                "nav": pattern in nav,
                "class": route_class,
            }
        )

    census_actions = {row["name"] for row in census["actions"]}
    drift: list[str] = []
    for name in sorted(census_actions - live_actions):
        drift.append(f"action {name}: in the census, not in the live registry")
    for name in sorted(live_actions - census_actions):
        drift.append(f"action {name}: live, not in the frozen census")
    census_routes = {row["pattern"] for row in census["routes"]}
    for pattern in sorted(census_routes - set(live_views)):
        gaps.append(f"route {pattern}: in the census, not in apps/web/src/app.rs")
    for pattern in sorted(set(live_views) - census_routes):
        gaps.append(f"route {pattern}: live, not in the frozen census")

    # The generic Records inspector (conveyor#1641 P2) derives its kinds at runtime; a source
    # that builds both names marks every kind as inspected even without a dedicated screen.
    generic_records = any(
        "{kind}.list" in text and "{kind}.get" in text for text in sources.values()
    )
    kinds = kind_rows(actions, sources, generic_records)
    domains = action_domains(actions)

    summary = {
        "actions": len(actions),
        "control": sum(1 for row in actions if row["reach"] == "control"),
        "gate": sum(1 for row in actions if row["reach"] == "gate"),
        "palette": sum(1 for row in actions if row["reach"] == "palette"),
        "machine_only": sum(1 for row in actions if row["reach"] == "machine-only"),
        "unclassified": sum(1 for row in actions if row["reach"] is None),
        "routes": len(routes),
        "routes_with_spec": sum(1 for row in routes if row["web_specs"]),
        "routes_without_spec": sum(1 for row in routes if not row["web_specs"]),
        "routes_nav": sum(1 for row in routes if row["class"] == "nav"),
        "routes_detail": sum(1 for row in routes if row["class"] == "detail"),
        "routes_missing_nav": sum(1 for row in routes if row["class"] == "missing-nav"),
        "kinds": len(kinds),
        "kinds_full": sum(1 for row in kinds if row["surface"] == "full"),
        "kinds_list": sum(1 for row in kinds if row["surface"] == "list"),
        "kinds_detail": sum(1 for row in kinds if row["surface"] == "detail"),
        "kinds_record_sheet": sum(1 for row in kinds if row["surface"] == "record-sheet"),
        "kinds_none": sum(1 for row in kinds if row["surface"] == "none"),
        "kinds_generic_inspector": sum(
            1 for row in kinds if row.get("generic_inspector")
        ),
    }
    return {
        "schema": "web-coverage/v1",
        "baseline": {
            "git_sha": census["baseline"]["git_sha"],
            "date": census["baseline"]["date"],
            "census_sha256": census_sha256,
        },
        "method": {
            "actions": "source seam: a literal in a 5-line window around invoke(/read_rows( is a control; any other literal is a gate; an unreferenced action is palette-reachable",
            "routes": "an e2e file that visits the pattern (a parameterised route by same-segment template; a static sibling never credits it); NAV from status.rs; static + absent = missing-nav",
            "kinds": "a prefix with .list and .get; dedicated list/detail from the action classes, record-sheet from a literal kind= argument, generic_inspector from the records module runtime derivation",
            "machine_only": "the compiled role table grants Admin every tenant scope, so the live machine-only set is empty; the class is exercised by the self-test's KataExecutor-only arm",
            "limits": "a dynamic ctx.invoke(action, …) counts only when the literal that feeds it is in the window; the ±2-line window is looser than a call-site count (an adjacent literal can be credited), so the baseline's earlier 186 call-site figure and this class's count measure different seams; the record is a source proof, not a browser run",
        },
        "summary": summary,
        "actions": actions,
        "routes": routes,
        "kinds": kinds,
        "domains": domains,
        "gaps": sorted(gaps),
        "drift": sorted(drift),
    }


def build_from_repo() -> dict[str, Any]:
    census = json.loads(CENSUS.read_text())
    live_actions = set(json.loads(ACTIONS_JSON.read_text())["actions"])
    app_text = APP.read_text()
    walk = load_module("build_walk_coverage", ROOT / "scripts/build-walk-coverage.py")
    live_views = walk.parse_routes(app_text)
    spec_text = walk.spec_source()
    scope_map = walk.parse_scope_map(spec_text)
    grants = parse_grants(spec_text)
    return build_report(
        census,
        live_actions,
        live_views,
        read_sources(),
        STATUS.read_text(),
        e2e_visits(),
        grants,
        scope_map,
        hashlib.sha256(CENSUS.read_bytes()).hexdigest(),
    )


# ── command line ─────────────────────────────────────────────────────────────────────


def gated(report: dict[str, Any]) -> bool:
    """Whether `--check` exits non-zero: a UI gap or census drift."""
    return bool(report["gaps"] or report.get("drift"))


def read_gaps(report: dict[str, Any]) -> int:
    for gap in report["gaps"]:
        print(gap)
    for warning in report.get("drift") or []:
        print(f"drift: {warning}")
    if report.get("drift"):
        print(
            "build-web-coverage: the live registry and the frozen census disagree; re-freeze the "
            "census in this change: python3 scripts/build-walk-coverage.py --freeze"
        )
    print(
        "build-web-coverage: "
        f"{report['summary']['actions']} actions "
        f"({report['summary']['control']} control, {report['summary']['gate']} gate, "
        f"{report['summary']['palette']} palette, {report['summary']['machine_only']} machine-only); "
        f"{report['summary']['routes']} routes "
        f"({report['summary']['routes_without_spec']} without a spec, "
        f"{report['summary']['routes_missing_nav']} missing NAV); "
        f"{report['summary']['kinds']} kinds"
    )
    return 1 if gated(report) else 0


def self_test() -> int:
    """The rule matrix on fixtures. No repository read, clock, network or git."""
    failures: list[str] = []

    def ok(condition: bool, label: str) -> None:
        if not condition:
            failures.append(label)

    sources = {
        rel: strip_comments(text)
        for rel, text in {
            "screens/a.rs": 'fn a() { ctx.invoke("cards.list", json!({})).await; }',
            "screens/b.rs": 'if ctx.has_action("reports.list") { }',
            "screens/c.rs": 'let action = "dyn.list";\n    ctx.invoke(action, json!({})).await;',
            "screens/d.rs": '// "ghost.list" is not a call\nfn d() {}',
            "status.rs": 'gated("Reports", "/reports", Gate::Action("reports.list"));',
            "screens/e.rs": 'let candidates = manifest_actions(&ctx, &["cards.update"]);',
        }.items()
    }
    human = {"cards:read": True, "reports:read": True, "ghost:read": True, "dyn:read": True,
             "machine:write": False}
    actions = [
        {"name": "cards.list", "scopes": ["cards:read"], "effect": "read"},
        {"name": "reports.list", "scopes": ["reports:read"], "effect": "read"},
        {"name": "ghost.list", "scopes": ["ghost:read"], "effect": "read"},
        {"name": "dyn.list", "scopes": ["dyn:read"], "effect": "read"},
        {"name": "machine.claim", "scopes": ["machine:write"], "effect": "write"},
        {"name": "cards.update", "scopes": ["cards:read"], "effect": "write"},
    ]
    for row in actions:
        row["reach"], row["evidence"] = classify_action(row, sources, human)
    by_name = {row["name"]: row for row in actions}
    ok(by_name["cards.list"]["reach"] == "control", "a literal at a call site is control")
    ok(by_name["dyn.list"]["reach"] == "control", "a dynamic literal feeding invoke is control")
    ok(by_name["reports.list"]["reach"] == "gate", "a has_action literal is gate")
    ok(by_name["ghost.list"]["reach"] == "palette", "a comment is not a reference")
    ok(by_name["machine.claim"]["reach"] == "machine-only", "a non-human scope is machine-only")
    ok(by_name["cards.update"]["reach"] == "gate", "a candidate list is gate")

    spec = """
impl Scope {
    pub fn granted_to(self, role: Role) -> bool {
        let admin = matches!(role, Role::Admin | Role::KataExecutor);
        let member = matches!(role, Role::Admin | Role::Member | Role::KataExecutor);
        match self {
            Self::Read => true,
            Self::Write => member,
            Self::AdminWrite => admin,
            Self::Machine => matches!(role, Role::KataExecutor),
        }
    }
}
"""
    grants = parse_grants(spec)
    ok(grants.get("Read") == {"Admin", "Member", "Viewer", "KataExecutor"}, "true grants all roles")
    ok(grants.get("Write") == {"Admin", "Member", "KataExecutor"}, "member grants three roles")
    ok(grants.get("AdminWrite") == {"Admin", "KataExecutor"}, "admin grants two roles")
    ok(grants.get("Machine") == {"KataExecutor"}, "a machine arm is parsed")

    visits = {"/": {"today.spec.ts"}, "/portfolio/:p": {"portfolio.spec.ts"},
              "/settings/admin": {"admin.spec.ts"}}
    ok(route_specs("/", visits) == ["today.spec.ts"], "a static route matches exactly")
    ok(route_specs("/portfolio/:programme_id", visits) == ["portfolio.spec.ts"],
       "a parameter matches a same-segment template")
    ok(route_specs("/agents", visits) == [], "an unvisited route has no spec")
    ok(normalize_visit("/evals/${id}/${tab}") == "/evals/:p/:p", "a two-parameter template")
    ok(normalize_visit("/portfolio/${id}?tab=x") == "/portfolio/:p", "the query drops")
    parameterised = {
        "/evals/:p": {"one.spec.ts"},
        "/evals/benchmarks": {"sibling.spec.ts"},
        "/evals/:p/:p": {"tab.spec.ts"},
    }
    statics = {"/evals/benchmarks"}
    ok(route_specs("/evals/:eval_id", parameterised, statics) == ["one.spec.ts"],
       "a static sibling never credits a parameter")
    ok(route_specs("/evals/:eval_id/:tab", parameterised, statics) == ["tab.spec.ts"],
       "a tab route needs its own segment count")

    status = """pub const NAV: &[Group] = &[
        open("Today", "/"),
        gated("Admin", "/settings/admin", Gate::Action("x")),
    ];"""
    ok(nav_hrefs(status) == {"/", "/settings/admin"}, "the NAV hrefs are parsed")

    kinds = kind_rows(
        [
            {"name": "cards.list", "reach": "control", "evidence": ["screens/a.rs:1"]},
            {"name": "cards.get", "reach": "control", "evidence": ["screens/a.rs:2"]},
            {"name": "jobs.list", "reach": "control", "evidence": ["screens/j.rs:1"]},
            {"name": "jobs.get", "reach": "gate", "evidence": []},
            {"name": "secrets.list", "reach": "palette", "evidence": []},
            {"name": "secrets.get", "reach": "palette", "evidence": []},
        ],
        {
            "screens/a.rs": 'kind="card"',
            "records.rs": 'format!("{kind}.list"); format!("{kind}.get");',
        },
        True,
    )
    surfaces = {row["prefix"]: row["surface"] for row in kinds}
    ok(surfaces.get("cards") == "full", "a list+detail kind is full")
    ok(surfaces.get("jobs") == "list", "a list-only kind is list")
    ok(surfaces.get("secrets") == "none", "a kind with no control is none")
    ok(
        next(row for row in kinds if row["prefix"] == "secrets")["generic_inspector"],
        "a none kind is covered by the generic inspector",
    )

    ok(is_control({"f.rs": 'x.invoke("a.b", y)'}, "f.rs", 1), "invoke is a control")
    ok(not is_control({"f.rs": 'x.has_action("a.b")'}, "f.rs", 1), "has_action is not")

    census = {
        "baseline": {"git_sha": "0" * 40, "date": "2026-01-01"},
        "actions": [
            {"name": "cards.list", "scopes": ["cards:read"], "effect": "read", "kind": "internal"},
            {"name": "cards.get", "scopes": ["cards:read"], "effect": "read", "kind": "internal"},
        ],
        "routes": [
            {"pattern": "/", "view": "Today", "room": "portfolio", "owner": "G0", "spec": "x"},
        ],
    }
    clean_sources = {
        "screens/a.rs": 'ctx.invoke("cards.list", x()); ctx.invoke("cards.get", x());'
    }
    clean_status = 'pub const NAV: &[Group] = &[\n    open("Today", "/"),\n];'
    grants = {"CardsRead": {"Admin", "Member", "Viewer"}}
    scope_map = {"CardsRead": "cards:read"}
    clean = build_report(
        census, {"cards.list", "cards.get"}, {"/": "Today"}, clean_sources, clean_status,
        {"/": {"today.spec.ts"}}, grants, scope_map,
    )
    ok(clean["gaps"] == [], "a clean fixture has no gaps")
    ok(not gated(clean), "a clean fixture passes the check")
    new_route = build_report(
        census, {"cards.list", "cards.get"}, {"/": "Today", "/new": "New"}, clean_sources,
        clean_status, {"/": {"today.spec.ts"}}, grants, scope_map,
    )
    ok(any("/new: live, not in the frozen census" in gap for gap in new_route["gaps"]),
       "a new route is a gap")
    unspec = build_report(
        census, {"cards.list", "cards.get"}, {"/": "Today"}, clean_sources, clean_status, {},
        grants, scope_map,
    )
    ok(any("/: no e2e visit" in gap for gap in unspec["gaps"]), "an unvisited route is a gap")
    new_action = build_report(
        census, {"cards.list", "cards.get", "new.action"}, {"/": "Today"}, clean_sources,
        clean_status, {"/": {"today.spec.ts"}}, grants, scope_map,
    )
    ok(any("new.action: live, not in the frozen census" in row for row in new_action["drift"]),
       "a new action is drift")
    ok(gated(new_action), "a new action fails the check")
    removed_action = build_report(
        census, {"cards.list"}, {"/": "Today"}, clean_sources, clean_status,
        {"/": {"today.spec.ts"}}, grants, scope_map,
    )
    ok(any("cards.get: in the census, not in the live registry" in row
           for row in removed_action["drift"]), "a removed action is drift")
    ok(gated(removed_action), "a removed action fails the check")
    missing_nav = build_report(
        census, {"cards.list", "cards.get"}, {"/": "Today"}, clean_sources,
        'pub const NAV: &[Group] = &[\n    open("Other", "/other"),\n];',
        {"/": {"today.spec.ts"}}, grants, scope_map,
    )
    ok(any("route /: top-level and not in NAV" in gap for gap in missing_nav["gaps"]),
       "a static route absent from NAV is a gap")
    unclassified = build_report(
        {
            "baseline": {"git_sha": "0" * 40, "date": "2026-01-01"},
            "actions": [{"name": "ghost.act", "scopes": ["ghost:read"], "effect": "read"}],
            "routes": [],
        },
        {"ghost.act"}, {}, {}, "", {}, {}, {},
    )
    ok(any("ghost.act: unclassified" in gap for gap in unclassified["gaps"]),
       "an action without a role grant is unclassified")

    if failures:
        for failure in failures:
            print(f"FAIL: {failure}")
        print(f"build-web-coverage self-test: {len(failures)} failing")
        return 1
    print("build-web-coverage self-test: 0 failing (34 checks)")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--write", action="store_true", help="write docs/evidence/web-coverage.json")
    mode.add_argument("--check", action="store_true", help="fail on a gap or census drift")
    mode.add_argument("--print", action="store_true", help="print the report")
    mode.add_argument("--self-test", action="store_true", help="run the fixture matrix")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    report = build_from_repo()
    if args.print:
        print(json.dumps(report, indent=2))
        return 0
    if args.write:
        REPORT.write_text(json.dumps(report, indent=2) + "\n")
        print(f"build-web-coverage: wrote {REPORT.relative_to(ROOT)}")
        return read_gaps(report)
    if args.check:
        # The record is a build output, like the walk coverage: the gate is the live gaps and
        # the census drift, never a committed copy of a 709-row file (which every UI PR would
        # rewrite and every concurrent PR would conflict on).
        return read_gaps(report)
    parser.error("one of --write, --check, --print or --self-test is required")
    return 2


if __name__ == "__main__":
    sys.exit(main())
