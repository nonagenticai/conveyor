#!/usr/bin/env bash
# Merqi Wave E C3 — console screens for the served sales, marketing/GTM and strategy surfaces.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_console_screens.sh C3UI.1
#   bash scripts/ci/tests/merqi_console_screens.sh C3UI.2
#   bash scripts/ci/tests/merqi_console_screens.sh C3UI.3
#   bash scripts/ci/tests/merqi_console_screens.sh            # runs every scenario
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: C3UI.<n> ...` / `FAIL: C3UI.<n> ...` line and exits non-zero on
# failure; unknown scenario exits 2. Every scenario validates its own checks with negative
# fixtures.
#
# @verify=C3UI.1 the five new routes are registered in apps/web/src/app.rs (with breadcrumb
#                 labels), the screen modules are declared, and apps/web/src/status.rs carries
#                 the five destinations in NAV and the building directory: the three S2 strategy
#                 rooms are routed rooms (no longer not_live) and Sales pipeline / Marketing & GTM
#                 have rooms on S2; negative fixtures (dropped route, a strategy room back to
#                 not_live, dropped module) are refused.
# @verify=C3UI.2 the screens read only real registered actions: sales.rs names pipeline.get/list,
#                 company.get/list, contact.get/list, contact.links, opportunity.get/list,
#                 deal.get/list, sdr.policy_get and lead.handover_list; marketing.rs names
#                 campaign.list/get, gtm.plan_list/get, gtm.cadence_list/get, gtm.run_list/get,
#                 gtm.measurement_list/get, sequence.list/get/status, discovery.list/get,
#                 lead.handover_list, lead.qualification_get and lead.handover_get; strategy.rs
#                 names strategy.set_list/get, models.list and campaign.list, renders claims from
#                 the set read and states the remaining honest boundary. Every read is gated on
#                 has_action, invokes through the action client, renders no fixture, and quotes no
#                 action token absent from docs/design/data/actions.json; negative fixtures
#                 (dropped action literal, invented action token, static fixture, dropped
#                 has_action) are refused.
# @verify=C3UI.3 the three Playwright specs exist with the four-state titles, the @verify tags
#                 C3UI.1–C3UI.3, route visits and testids implemented by their screens, and the
#                 UI map doc (docs/design/STUDIO-SPEC.md) names the new routes, screen modules
#                 and actions; negative fixtures (dropped refusal state, dropped @verify tag,
#                 dropped route, dropped screen module, unknown testid) are refused.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$ROOT" "$tag" <<'PY'
import copy
import json
import re
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
TAG = sys.argv[2]

APP_REL = "apps/web/src/app.rs"
STATUS_REL = "apps/web/src/status.rs"
MOD_REL = "apps/web/src/screens/mod.rs"
SALES_REL = "apps/web/src/screens/sales.rs"
MARKETING_REL = "apps/web/src/screens/marketing.rs"
STRATEGY_REL = "apps/web/src/screens/strategy.rs"
HELPERS_REL = "apps/web/src/screens/merqi_reads.rs"
SALES_SPEC = "apps/web/e2e/sales.spec.ts"
MARKETING_SPEC = "apps/web/e2e/marketing.spec.ts"
STRATEGY_SPEC = "apps/web/e2e/strategy-rooms.spec.ts"
UI_MAP_DOC = "docs/design/STUDIO-SPEC.md"
ACTIONS_JSON = "docs/design/data/actions.json"

ROUTES = [
    ("/sales", "SalesScreen", SALES_REL, "Sales pipeline"),
    ("/marketing", "MarketingScreen", MARKETING_REL, "Marketing & GTM"),
    (
        "/strategy/business-model-canvas",
        "BusinessModelCanvasScreen",
        STRATEGY_REL,
        "Business Model Canvas",
    ),
    (
        "/strategy/operating-model",
        "OperatingModelScreen",
        STRATEGY_REL,
        "Operating Model",
    ),
    ("/strategy/go-to-market", "GoToMarketScreen", STRATEGY_REL, "Go-To-Market"),
]

MODULES = ["sales", "marketing", "strategy", "merqi_reads"]

SALES_ACTIONS = [
    "pipeline.get",
    "pipeline.list",
    "company.get",
    "company.list",
    "contact.get",
    "contact.list",
    "contact.links",
    "opportunity.get",
    "opportunity.list",
    "deal.get",
    "deal.list",
    "sdr.policy_get",
    "lead.handover_list",
]

MARKETING_ACTIONS = [
    "campaign.list",
    "campaign.get",
    "gtm.plan_list",
    "gtm.plan_get",
    "gtm.cadence_list",
    "gtm.cadence_get",
    "gtm.run_list",
    "gtm.run_get",
    "gtm.measurement_list",
    "gtm.measurement_get",
    "sequence.list",
    "sequence.get",
    "sequence.status",
    "discovery.list",
    "discovery.get",
    "lead.handover_list",
    "lead.qualification_get",
    "lead.handover_get",
]

STRATEGY_ACTIONS = [
    "strategy.set_list",
    "strategy.set_get",
    "models.list",
    "campaign.list",
]

SCREEN_STATES = {
    SALES_REL: [
        "sales-sdr-policy-loading",
        "sales-sdr-policy-error",
        "sales-sdr-policy-empty",
        "sales-sdr-policy-result",
        "sales-handovers-loading",
        "sales-handovers-error",
        "sales-handovers-empty",
        "sales-lookup-loading",
        "sales-lookup-error",
        "sales-lookup-refusal",
        "sales-lookup-idle",
        "sales-lookup-detail",
    ],
    MARKETING_REL: [
        "marketing-campaigns-loading",
        "marketing-campaigns-error",
        "marketing-campaigns-empty",
        "marketing-gtm-plans-loading",
        "marketing-gtm-plans-empty",
        "marketing-gtm-cadences-empty",
        "marketing-gtm-runs-empty",
        "marketing-gtm-measurements",
        "marketing-gtm-measurements-loading",
        "marketing-gtm-measurements-empty",
        "marketing-gtm-measurements-table",
        "marketing-sequences",
        "marketing-sequences-loading",
        "marketing-sequences-empty",
        "marketing-sequences-error",
        "marketing-sequences-table",
        "marketing-discovery",
        "marketing-discovery-idle",
        "marketing-discovery-loading",
        "marketing-discovery-error",
        "marketing-discovery-refusal",
        "marketing-discovery-empty",
        "marketing-discovery-table",
        "marketing-handovers-empty",
        "marketing-lookup-error",
        "marketing-lookup-refusal",
        "marketing-lookup-idle",
        "marketing-lookup-detail",
        "gtm.measurement_record",
    ],
    STRATEGY_REL: [
        "strategy-set-loading",
        "strategy-set-idle",
        "strategy-set-error",
        "strategy-set-refusal",
        "strategy-set-detail",
        "strategy-sets",
        "strategy-sets-loading",
        "strategy-sets-empty",
        "strategy-sets-error",
        "strategy-sets-table",
        "strategy-claims",
        "strategy-models-empty",
        "strategy-models-error",
        "strategy-honest",
        "strategy-gtm-campaigns-empty",
        "strategy.artefact_list",
        "strategy.artefact_get",
        "strategy.icp_list",
        "strategy.icp_match",
        "target-operating-model",
        "remains a human act outside this screen",
    ],
}

SPECS = [
    (
        SALES_SPEC,
        SALES_REL,
        "C3UI.1",
        ["/sales"],
    ),
    (
        MARKETING_SPEC,
        MARKETING_REL,
        "C3UI.2",
        ["/marketing"],
    ),
    (
        STRATEGY_SPEC,
        STRATEGY_REL,
        "C3UI.3",
        [
            "/strategy/business-model-canvas",
            "/strategy/operating-model",
            "/strategy/go-to-market",
        ],
    ),
]

FOUR_STATES = ["empty", "error", "happy", "refusal"]

ACTION_RE = re.compile(r"^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$")
FIXTURE_RE = re.compile(
    r'^[ \t]*(?:pub[ \t]+)?(?:const|static)[ \t]+[A-Z0-9_]*FIXTURE'
    r"|data-fixture="
    r'|include_(?:str|bytes)!\s*\(\s*"[^"]*fixtures?/',
    re.M,
)

DOC_ROUTES = [
    "/sales",
    "/marketing",
    "/strategy/business-model-canvas",
    "/strategy/operating-model",
    "/strategy/go-to-market",
]
DOC_MODULES = [SALES_REL, MARKETING_REL, STRATEGY_REL]
DOC_ACTIONS = [
    "strategy.set_get",
    "campaign.list",
    "pipeline.get",
    "sdr.policy_get",
    "gtm.plan_list",
]


def read_file(rel, errors):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""


def load_actions(errors):
    raw = read_file(ACTIONS_JSON, errors)
    if not raw:
        return set()
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as exc:
        errors.append(f"{ACTIONS_JSON} is not valid JSON: {exc}")
        return set()
    entries = data.get("actions") if isinstance(data, dict) else data
    names = {entry for entry in entries if isinstance(entry, str)}
    if not names:
        errors.append(f"{ACTIONS_JSON} names no actions")
    return names


def route_problems(t):
    problems = []
    app = t[APP_REL]
    status = t[STATUS_REL]
    mod = t[MOD_REL]

    for route, view, screen_rel, label in ROUTES:
        if not re.search(
            rf'<Route\s+path=path!\("{re.escape(route)}"\)\s+view={view}\s*/>', app
        ):
            problems.append(f"{APP_REL}: route {route} is not registered to {view}")
        if f'("{route}", "{label}")' not in app:
            problems.append(f"{APP_REL}: destination_label lacks ({route!r}, {label!r})")
        if not re.search(rf"pub fn {view}\s*\(", t.get(screen_rel, "")):
            problems.append(f"{screen_rel}: missing component pub fn {view}")
        if f'"{label}"' not in status or f'"{route}"' not in status:
            problems.append(f"{STATUS_REL}: destination {label} ({route}) is missing")
        if not re.search(
            rf'gated\(\s*"{re.escape(label)}"\s*,\s*"{re.escape(route)}"', status
        ):
            problems.append(f"{STATUS_REL}: NAV lacks gated destination {label} -> {route}")
        if not re.search(
            rf'room\(\s*"{re.escape(label)}"\s*,\s*"{re.escape(route)}"\)', status
        ):
            problems.append(f"{STATUS_REL}: BUILDING lacks room {label} -> {route}")

    for label in ("Business Model Canvas", "Operating Model", "Go-To-Market"):
        if re.search(rf'not_live\(\s*"{re.escape(label)}"', status):
            problems.append(f"{STATUS_REL}: {label} is still not_live")
    for token in (
        "strategy.set_get",
        "models.list",
        "campaign.list",
        "pipeline.get",
        "sdr.policy_get",
        "lead.handover_list",
    ):
        if f'"{token}"' not in status:
            problems.append(f"{STATUS_REL}: NAV gate lacks action {token}")

    for module in MODULES:
        if f"pub mod {module};" not in mod:
            problems.append(f"{MOD_REL}: missing pub mod {module};")

    if not t.get(HELPERS_REL, "").strip():
        problems.append(f"{HELPERS_REL}: missing or empty shared helper module")

    return problems


def screen_problems(t, actions):
    problems = []
    for rel in (SALES_REL, MARKETING_REL, STRATEGY_REL):
        text = t.get(rel, "")
        if not text.strip():
            problems.append(f"{rel}: missing or empty screen")
            continue
        if ".invoke(" not in text:
            problems.append(f"{rel}: does not call the action client (.invoke()")
        if "InvokeOptions" not in text:
            problems.append(f"{rel}: does not pass InvokeOptions")
        if "has_action(" not in text:
            problems.append(f"{rel}: does not gate reads on ctx.has_action(")
        if "refusal_text(" not in text:
            problems.append(f"{rel}: does not render refusals verbatim via refusal_text(")
        if '"/api/' in text:
            problems.append(f"{rel}: adds a private /api/ endpoint")
        hit = FIXTURE_RE.search(text)
        if hit:
            problems.append(f"{rel}: renders a static fixture ({hit.group(0)!r})")
        for token in sorted(set(re.findall(r'"([a-z][a-z0-9_]*\.[a-z][a-z0-9_]*)"', text))):
            if ACTION_RE.match(token) and token not in actions:
                problems.append(
                    f"{rel}: action token {token!r} is not in {ACTIONS_JSON} (invented action)"
                )
        for marker in SCREEN_STATES.get(rel, []):
            if marker not in text:
                problems.append(f"{rel}: missing state marker {marker!r}")
        if rel == STRATEGY_REL and 'get("claims")' not in text:
            problems.append(f"{rel}: does not read claims from the strategy set output")

    for action in SALES_ACTIONS:
        if f'"{action}"' not in t.get(SALES_REL, ""):
            problems.append(f"{SALES_REL}: missing action literal {action}")
    for action in MARKETING_ACTIONS:
        if f'"{action}"' not in t.get(MARKETING_REL, ""):
            problems.append(f"{MARKETING_REL}: missing action literal {action}")
    for action in STRATEGY_ACTIONS:
        if f'"{action}"' not in t.get(STRATEGY_REL, ""):
            problems.append(f"{STRATEGY_REL}: missing action literal {action}")

    # The screens are the new surfaces; the helper module must stay action-free and fixture-free.
    helpers = t.get(HELPERS_REL, "")
    if helpers and re.search(r'"[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*"', helpers):
        problems.append(f"{HELPERS_REL}: helper module names an action")
    if helpers and FIXTURE_RE.search(helpers):
        problems.append(f"{HELPERS_REL}: renders a static fixture")

    return problems


def spec_problems(t):
    problems = []
    for spec_rel, screen_rel, verify_id, routes in SPECS:
        spec = t.get(spec_rel, "")
        screen = t.get(screen_rel, "")
        if not spec.strip():
            problems.append(f"{spec_rel}: missing or empty Playwright spec")
            continue
        for route in routes:
            if f'"{route}"' not in spec:
                problems.append(f"{spec_rel}: does not visit route {route}")
        for state in FOUR_STATES:
            marker = f"[four-state][{state}]"
            if marker not in spec:
                problems.append(f"{spec_rel}: missing four-state title {marker}")
        if f"@verify={verify_id}" not in spec:
            problems.append(f"{spec_rel}: missing @verify={verify_id}")
        for token in sorted(set(re.findall(r'getByTestId\("([a-z0-9-]+)"\)', spec))):
            if f'"{token}"' not in screen:
                problems.append(f"{spec_rel}: testid {token} is not implemented in {screen_rel}")

    doc = t.get(UI_MAP_DOC, "")
    if not doc.strip():
        problems.append(f"{UI_MAP_DOC}: missing or empty UI map document")
    else:
        for route in DOC_ROUTES:
            if route not in doc:
                problems.append(f"{UI_MAP_DOC}: UI map lacks route {route}")
        for rel in DOC_MODULES:
            if rel not in doc:
                problems.append(f"{UI_MAP_DOC}: UI map lacks screen module {rel}")
        for action in DOC_ACTIONS:
            if action not in doc:
                problems.append(f"{UI_MAP_DOC}: UI map lacks action {action}")

    return problems


def loaded():
    errors = []
    actions = load_actions(errors)
    rels = [
        APP_REL,
        STATUS_REL,
        MOD_REL,
        SALES_REL,
        MARKETING_REL,
        STRATEGY_REL,
        HELPERS_REL,
        SALES_SPEC,
        MARKETING_SPEC,
        STRATEGY_SPEC,
        UI_MAP_DOC,
    ]
    texts = {rel: read_file(rel, errors) for rel in rels}
    return errors, actions, texts


def scenario_problems(tag, t, actions):
    if tag == "C3UI.1":
        return route_problems(t)
    if tag == "C3UI.2":
        return screen_problems(t, actions)
    if tag == "C3UI.3":
        return spec_problems(t)
    raise SystemExit(2)


def fixture_mutations(tag):
    if tag == "C3UI.1":
        return [
            (
                "dropped /sales route",
                lambda t: t.__setitem__(
                    APP_REL,
                    re.sub(
                        r'<Route\s+path=path!\("/sales"\)\s+view=SalesScreen\s*/>',
                        "",
                        t[APP_REL],
                        count=1,
                    ),
                ),
                "route /sales is not registered",
            ),
            (
                "strategy room back to not_live",
                lambda t: t.__setitem__(
                    STATUS_REL,
                    t[STATUS_REL].replace(
                        'room("Business Model Canvas", "/strategy/business-model-canvas")',
                        'not_live("Business Model Canvas", "no route yet — the strategy slices are pending")',
                        1,
                    ),
                ),
                "Business Model Canvas is still not_live",
            ),
            (
                "dropped strategy module",
                lambda t: t.__setitem__(
                    MOD_REL,
                    t[MOD_REL].replace("pub mod strategy;\n", "", 1),
                ),
                "missing pub mod strategy",
            ),
        ]
    if tag == "C3UI.2":
        return [
            (
                "dropped pipeline.get action literal",
                lambda t: t.__setitem__(
                    SALES_REL,
                    t[SALES_REL].replace('"pipeline.get"', '"pipeline.unknown"'),
                ),
                "missing action literal pipeline.get",
            ),
            (
                "invented action token",
                lambda t: t.__setitem__(
                    SALES_REL,
                    t[SALES_REL] + '\nconst _INVENTED: &str = "pipeline.teleport";\n',
                ),
                "invented action",
            ),
            (
                "static fixture in screen",
                lambda t: t.__setitem__(
                    MARKETING_REL,
                    t[MARKETING_REL] + '\nconst FIXTURE_ROWS: &str = "x";\n',
                ),
                "renders a static fixture",
            ),
            (
                "dropped has_action gate",
                lambda t: t.__setitem__(
                    STRATEGY_REL,
                    t[STRATEGY_REL].replace("has_action(", "is_granted("),
                ),
                "has_action",
            ),
        ]
    if tag == "C3UI.3":
        return [
            (
                "dropped refusal state title",
                lambda t: t.__setitem__(
                    SALES_SPEC,
                    t[SALES_SPEC].replace("[four-state][refusal]", "[four-state][other]"),
                ),
                "[four-state][refusal]",
            ),
            (
                "dropped @verify tag",
                lambda t: t.__setitem__(
                    SALES_SPEC,
                    t[SALES_SPEC].replace("@verify=C3UI.1 ", "", 1),
                ),
                "@verify=C3UI.1",
            ),
            (
                "dropped /sales from UI map",
                lambda t: t.__setitem__(
                    UI_MAP_DOC,
                    t[UI_MAP_DOC].replace("/sales", "/sells"),
                ),
                "UI map lacks route /sales",
            ),
            (
                "dropped marketing module from UI map",
                lambda t: t.__setitem__(
                    UI_MAP_DOC,
                    t[UI_MAP_DOC].replace(
                        "apps/web/src/screens/marketing.rs",
                        "apps/web/src/screens/marketing_old.rs",
                    ),
                ),
                "UI map lacks screen module apps/web/src/screens/marketing.rs",
            ),
            (
                "unknown testid in spec",
                lambda t: t.__setitem__(
                    SALES_SPEC,
                    t[SALES_SPEC].replace('getByTestId("sales-screen")', 'getByTestId("sales-ghost")', 1),
                ),
                "testid sales-ghost is not implemented",
            ),
        ]
    return []


def main():
    errors, actions, texts = loaded()
    base = errors + scenario_problems(TAG, texts, actions)
    if base:
        for problem in base:
            print(f"FAIL: {TAG} {problem}")
        return 1
    baseline = "\n".join(base).lower()
    refused = 0
    fixture_errors = []
    for name, mutate, expected in fixture_mutations(TAG):
        mutated = copy.deepcopy(texts)
        mutate(mutated)
        problems = scenario_problems(TAG, mutated, actions)
        joined = "\n".join(problems)
        if not problems:
            fixture_errors.append(f"negative fixture accepted: {name}")
            continue
        if expected.lower() not in joined.lower():
            fixture_errors.append(
                f"negative fixture {name!r} failed for the wrong reason (expected {expected!r}, got: {joined[:240]})"
            )
            continue
        if joined.lower() == baseline:
            fixture_errors.append(f"negative fixture {name!r} added no new problem")
            continue
        refused += 1
    if fixture_errors:
        for problem in fixture_errors:
            print(f"FAIL: {TAG} {problem}")
        return 1
    summaries = {
        "C3UI.1": "console routes and strategy rooms registered (5 routes, NAV/BUILDING gates, no not_live strategy rooms)",
        "C3UI.2": "screens call the served actions (sales, marketing/GTM, strategy; honest absence panels, no fixtures)",
        "C3UI.3": "Playwright specs and UI map cover the new screens (four states, @verify tags, testids implemented)",
    }
    print(f"ok: {TAG} {summaries[TAG]}; {refused} negative fixtures refused")
    return 0


sys.exit(main())
PY
  then
    fail=1
  fi
}

case "$scenario" in
  C3UI.1 | C3UI.2 | C3UI.3)
    run_check "$scenario"
    ;;
  "")
    run_check C3UI.1
    run_check C3UI.2
    run_check C3UI.3
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_console_screens.sh [C3UI.1|C3UI.2|C3UI.3]" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_console_screens: FAIL" >&2
  exit 1
fi
