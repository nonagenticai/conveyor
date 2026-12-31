#!/usr/bin/env bash
# WP-WEB — web console wiring for the strategy, campaign management, budget/usage, performance
# and ICP reads (session 23 product actions).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_web_strategy_reads.sh WEBREAD.1
#   bash scripts/ci/tests/merqi_web_strategy_reads.sh WEBREAD.2
#   bash scripts/ci/tests/merqi_web_strategy_reads.sh WEBREAD.3
#   bash scripts/ci/tests/merqi_web_strategy_reads.sh            # runs every scenario
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: WEBREAD.<n> ...` / `FAIL: WEBREAD.<n> ...` line and exits non-zero
# on failure; unknown scenario exits 2. Every scenario validates its own checks with in-memory
# negative fixtures and fails closed when a tampered copy is accepted or refused for the wrong
# reason.
#
# @verify=WEBREAD.1 apps/web/src/screens/strategy.rs wires strategy.set_list for the strategy-set
#                   picker, strategy.artefact_list (filtered by the room category) /
#                   strategy.artefact_get on selection and strategy.icp_list / strategy.icp_get /
#                   strategy.icp_match, with four-state reads (loading / empty / error /
#                   refusal), the explicit measured:false unmeasured state and no caller-supplied
#                   or invented score/metric; the old dedicated-action honest absence is gone and
#                   the honest note states the remaining boundary (claim/brand approval stay
#                   human acts). Negative fixtures (dropped action literal, missing category
#                   filter, dropped measured:false display, restored honest absence, dropped
#                   icp_match gate, invented action token, static fixture, caller metric key) are
#                   refused.
# @verify=WEBREAD.2 apps/web/src/screens/marketing.rs wires campaign.lifecycle_get,
#                   campaign.target_list, campaign.member_list, campaign.budget_get,
#                   campaign.usage_get, campaign.performance_report_list,
#                   campaign.qc_findings_get, gtm.measurement_list/get, sequence.list/get/status
#                   and discovery.list/get, plus pause/resume/close/archive/schedule_set/
#                   budget_set controls (confirmation prompts on close/archive) with the server
#                   refusal sentence verbatim and four-state reads; negative fixtures (dropped
#                   lifecycle/qc/sequence literal, dropped refusal handling, dropped pause gate,
#                   dropped confirm prompt, invented action token, static fixture) are refused.
# @verify=WEBREAD.3 the three Playwright specs (strategy-rooms, marketing, sales) keep their
#                   four-state titles, @verify tags and routes, assert the new reads/states and
#                   name only testids implemented by their screens; the merqi web note states
#                   local source wired, preflight/build pending, Playwright execution pending and
#                   live-pending, and claims no approval or owner row. Negative fixtures (dropped
#                   refusal title, dropped strategy state assertion, unknown testid, dropped
#                   live-pending, added owner row, dropped route, dropped @verify tag) are
#                   refused.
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

STRATEGY_REL = "apps/web/src/screens/strategy.rs"
MARKETING_REL = "apps/web/src/screens/marketing.rs"
SALES_REL = "apps/web/src/screens/sales.rs"
STRATEGY_SPEC = "apps/web/e2e/strategy-rooms.spec.ts"
MARKETING_SPEC = "apps/web/e2e/marketing.spec.ts"
SALES_SPEC = "apps/web/e2e/sales.spec.ts"
DOC_NOTE = "docs/plans/merqi/wave-e/web-console-wiring.md"
ACTIONS_JSON = "docs/design/data/actions.json"

STRATEGY_ACTIONS = [
    "strategy.set_list",
    "strategy.set_get",
    "models.list",
    "campaign.list",
    "strategy.artefact_list",
    "strategy.artefact_get",
    "strategy.icp_list",
    "strategy.icp_get",
    "strategy.icp_match",
]
STRATEGY_GATES = [
    "strategy.set_list",
    "strategy.artefact_list",
    "strategy.artefact_get",
    "strategy.icp_list",
    "strategy.icp_get",
    "strategy.icp_match",
]
STRATEGY_CATEGORIES = [
    "business-model-canvas",
    "target-operating-model",
    "go-to-market",
]
STRATEGY_STATES = [
    "strategy-sets",
    "strategy-sets-loading",
    "strategy-sets-empty",
    "strategy-sets-error",
    "strategy-sets-table",
    "strategy-set-pick",
    "strategy-artefacts",
    "strategy-artefacts-loading",
    "strategy-artefacts-empty",
    "strategy-artefacts-error",
    "strategy-artefacts-table",
    "strategy-artefact-loading",
    "strategy-artefact-error",
    "strategy-artefact-refusal",
    "strategy-artefact-detail",
    "strategy-artefact-read",
    "strategy-artefact-structure",
    "strategy-icp-profiles",
    "strategy-icp-profiles-loading",
    "strategy-icp-profiles-empty",
    "strategy-icp-profiles-error",
    "strategy-icp-profiles-table",
    "strategy-icp-detail-loading",
    "strategy-icp-detail-error",
    "strategy-icp-detail-refusal",
    "strategy-icp-detail",
    "strategy-icp-personas",
    "strategy-icp-personas-empty",
    "strategy-icp-segments",
    "strategy-icp-segments-empty",
    "strategy-icp-match-idle",
    "strategy-icp-match-loading",
    "strategy-icp-match-error",
    "strategy-icp-match-refusal",
    "strategy-icp-match-unmeasured",
    "strategy-icp-match-measured",
    "strategy-icp-open",
    "strategy-icp-match-read",
    "strategy-icp-list-read",
    "measured: false",
    "measured: true",
    "unmeasured_reason",
    "evidence_state",
]
STRATEGY_OLD_HONEST = [
    "No dedicated business-model-canvas action",
    "No dedicated operating-model action",
    "No dedicated go-to-market action",
]

MARKETING_ACTIONS = [
    "campaign.list",
    "campaign.get",
    "campaign.lifecycle_get",
    "campaign.target_list",
    "campaign.member_list",
    "campaign.budget_get",
    "campaign.usage_get",
    "campaign.performance_report_list",
    "campaign.qc_findings_get",
    "campaign.pause",
    "campaign.resume",
    "campaign.close",
    "campaign.archive",
    "campaign.schedule_set",
    "campaign.budget_set",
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
MARKETING_GATES = [
    "campaign.lifecycle_get",
    "campaign.target_list",
    "campaign.member_list",
    "campaign.budget_get",
    "campaign.usage_get",
    "campaign.performance_report_list",
    "campaign.qc_findings_get",
    "campaign.pause",
    "campaign.resume",
    "campaign.close",
    "campaign.archive",
    "campaign.schedule_set",
    "campaign.budget_set",
]
MARKETING_STATES = [
    "marketing-campaign-management",
    "marketing-management-idle",
    "marketing-management-read",
    "marketing-lifecycle-loading",
    "marketing-lifecycle-error",
    "marketing-lifecycle-detail",
    "marketing-lifecycle-status",
    "marketing-targets-loading",
    "marketing-targets-error",
    "marketing-targets-empty",
    "marketing-targets-table",
    "marketing-members-loading",
    "marketing-members-error",
    "marketing-members-empty",
    "marketing-members-table",
    "marketing-budget-loading",
    "marketing-budget-error",
    "marketing-budget-empty",
    "marketing-budget-detail",
    "marketing-usage-loading",
    "marketing-usage-error",
    "marketing-usage-detail",
    "marketing-reports-loading",
    "marketing-reports-error",
    "marketing-reports-empty",
    "marketing-reports-table",
    "marketing-qc-loading",
    "marketing-qc-error",
    "marketing-qc-unmeasured",
    "marketing-qc-detail",
    "marketing-qc-steps",
    "marketing-gtm-measurements-loading",
    "marketing-gtm-measurements-empty",
    "marketing-gtm-measurements-table",
    "marketing-measurement-detail",
    "marketing-sequences",
    "marketing-sequences-loading",
    "marketing-sequences-empty",
    "marketing-sequences-error",
    "marketing-sequences-table",
    "marketing-sequence-detail",
    "marketing-sequence-steps-empty",
    "marketing-sequence-status-control",
    "marketing-discovery",
    "marketing-discovery-idle",
    "marketing-discovery-loading",
    "marketing-discovery-error",
    "marketing-discovery-refusal",
    "marketing-discovery-empty",
    "marketing-discovery-table",
    "marketing-discovery-detail",
    "marketing-management-controls",
    "marketing-control-pause",
    "marketing-control-resume",
    "marketing-control-close",
    "marketing-control-archive",
    "marketing-schedule-set",
    "marketing-budget-set",
    "marketing-management-notice",
    "marketing-management-refusal",
]
MARKETING_SCHEMA_INPUTS = [
    '"campaign_id": id',
    '"starts_at"',
    '"ends_at"',
    '"ceiling_usd"',
    '"approval_threshold_usd"',
    '"approval_id"',
    '"reason"',
]

SPECS = [
    (
        STRATEGY_SPEC,
        STRATEGY_REL,
        "C3UI.3",
        [
            "/strategy/business-model-canvas",
            "/strategy/operating-model",
            "/strategy/go-to-market",
        ],
        [
            "strategy-artefacts-empty",
            "strategy-artefact-detail",
            "strategy-icp-profiles-empty",
            "strategy-icp-match-unmeasured",
            "strategy.icp_match",
        ],
    ),
    (
        MARKETING_SPEC,
        MARKETING_REL,
        "C3UI.2",
        ["/marketing"],
        [
            "marketing-campaign-management",
            "marketing-lifecycle-detail",
            "marketing-budget-detail",
            "marketing-qc-steps",
            "marketing-qc-unmeasured",
            "marketing-management-refusal",
        ],
    ),
    (
        SALES_SPEC,
        SALES_REL,
        "C3UI.1",
        ["/sales"],
        [
            "sales-icp-profiles-table",
            "sales-icp-detail",
            "sales-icp-profiles-error",
            "strategy.icp_list",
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
METRIC_KEY_RE = re.compile(r'"[a-z_]*(?:score|metric|match_count)[a-z_]*"\s*:')
OWNER_ROW_RE = re.compile(r"^\s*\|?\s*(approved_by|approved_at|owner)\s*[|:]", re.M)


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
    names = {entry if isinstance(entry, str) else entry.get("name") for entry in entries}
    if not names:
        errors.append(f"{ACTIONS_JSON} names no actions")
    return names


def common_screen_problems(rel, text, actions):
    problems = []
    if not text.strip():
        return [f"{rel}: missing or empty screen"]
    if ".invoke(" not in text:
        problems.append(f"{rel}: does not call the action client (.invoke()")
    if "InvokeOptions" not in text:
        problems.append(f"{rel}: does not pass InvokeOptions")
    if "has_action(" not in text:
        problems.append(f"{rel}: does not gate reads on ctx.has_action(")
    if "refusal_text(" not in text:
        problems.append(f"{rel}: does not render refusals verbatim via refusal_text(")
    if "read_error(" not in text:
        problems.append(f"{rel}: does not render the shared four-state read error/refusal helper")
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
    return problems


def strategy_problems(t, actions):
    problems = []
    text = t.get(STRATEGY_REL, "")
    problems.extend(common_screen_problems(STRATEGY_REL, text, actions))
    if not text.strip():
        return problems

    for action in STRATEGY_ACTIONS:
        if f'"{action}"' not in text:
            problems.append(f"{STRATEGY_REL}: missing action literal {action}")
    for category in STRATEGY_CATEGORIES:
        if f'"{category}"' not in text:
            problems.append(f"{STRATEGY_REL}: missing strategic category {category}")
    if '"category": category' not in text:
        problems.append(
            f"{STRATEGY_REL}: strategy.artefact_list is not filtered by the room category "
            "(missing '\"category\": category' input)"
        )
    if '"artefact_id": id' not in text:
        problems.append(
            f"{STRATEGY_REL}: strategy.artefact_get does not send the closed artefact_id input"
        )
    if text.count('"icp_profile_id": id') < 2:
        problems.append(
            f"{STRATEGY_REL}: strategy.icp_get and strategy.icp_match do not both send the "
            "closed icp_profile_id input"
        )
    if METRIC_KEY_RE.search(text):
        problems.append(
            f"{STRATEGY_REL}: strategy.icp_match accepts or sends a caller-supplied score/metric key"
        )
    for marker in STRATEGY_STATES:
        if marker not in text:
            problems.append(f"{STRATEGY_REL}: missing state marker {marker!r}")
    if '"measured: false"' not in text:
        problems.append(
            f"{STRATEGY_REL}: does not display the explicit measured: false / unmeasured state"
        )
    for gate in STRATEGY_GATES:
        if f'has_action("{gate}")' not in text:
            problems.append(f"{STRATEGY_REL}: read is not gated on has_action(\"{gate}\")")
    for phrase in STRATEGY_OLD_HONEST:
        if phrase in text:
            problems.append(
                f"{STRATEGY_REL}: old honest-absence statement {phrase!r} is still present"
            )
    if '"strategy-honest"' not in text:
        problems.append(f"{STRATEGY_REL}: missing strategy-honest panel marker")
    if "remains a human act outside this screen" not in text:
        problems.append(
            f"{STRATEGY_REL}: does not state the honest boundary (claim/brand approval remains a human act)"
        )
    if "is_refusal(" not in text:
        problems.append(f"{STRATEGY_REL}: does not classify refusals via is_refusal(")
    return problems


def marketing_problems(t, actions):
    problems = []
    text = t.get(MARKETING_REL, "")
    problems.extend(common_screen_problems(MARKETING_REL, text, actions))
    if not text.strip():
        return problems

    for action in MARKETING_ACTIONS:
        if f'"{action}"' not in text:
            problems.append(f"{MARKETING_REL}: missing action literal {action}")
    for gate in MARKETING_GATES:
        if f'has_action("{gate}")' not in text:
            problems.append(f"{MARKETING_REL}: control/read is not gated on has_action(\"{gate}\")")
    for marker in MARKETING_STATES:
        if marker not in text:
            problems.append(f"{MARKETING_REL}: missing state marker {marker!r}")
    if "is_refusal(" not in text:
        problems.append(f"{MARKETING_REL}: does not classify write refusals via is_refusal(")
    if '"{action} refused: {}"' not in text:
        problems.append(
            f"{MARKETING_REL}: a write refusal does not show the server sentence verbatim"
        )
    if "confirm_with_message" not in text or text.count("confirm_with_message") < 2:
        problems.append(
            f"{MARKETING_REL}: close/archive are not guarded by confirmation prompts "
            "(confirm_with_message)"
        )
    if "Close this campaign" not in text:
        problems.append(f"{MARKETING_REL}: close confirmation prompt is missing")
    if "Archiving is terminal" not in text:
        problems.append(f"{MARKETING_REL}: archive confirmation prompt is missing")
    for field in MARKETING_SCHEMA_INPUTS:
        if field not in text:
            problems.append(f"{MARKETING_REL}: missing closed-schema input field {field}")
    return problems


def spec_problems(t):
    problems = []
    for spec_rel, screen_rel, verify_id, routes, markers in SPECS:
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
        for marker in markers:
            if marker not in spec:
                problems.append(
                    f"{spec_rel}: does not assert new read state marker {marker!r}"
                )

    doc = t.get(DOC_NOTE, "")
    if not doc.strip():
        problems.append(f"{DOC_NOTE}: missing or empty web wiring note")
    else:
        for phrase in (
            "local source wired",
            "merged in PR #3449",
            "deployed 2026-12-25",
            "Playwright execution pending",
            "live-pending",
        ):
            if phrase not in doc:
                problems.append(f"{DOC_NOTE}: does not state {phrase}")
        if OWNER_ROW_RE.search(doc):
            problems.append(f"{DOC_NOTE}: claims an approval or owner row")
    return problems


def loaded():
    errors = []
    actions = load_actions(errors)
    rels = [
        STRATEGY_REL,
        MARKETING_REL,
        SALES_REL,
        STRATEGY_SPEC,
        MARKETING_SPEC,
        SALES_SPEC,
        DOC_NOTE,
    ]
    texts = {rel: read_file(rel, errors) for rel in rels}
    return errors, actions, texts


def scenario_problems(tag, t, actions):
    if tag == "WEBREAD.1":
        return strategy_problems(t, actions)
    if tag == "WEBREAD.2":
        return marketing_problems(t, actions)
    if tag == "WEBREAD.3":
        return spec_problems(t)
    raise SystemExit(2)


def fixture_mutations(tag):
    if tag == "WEBREAD.1":
        return [
            (
                "dropped strategy.artefact_list literal",
                lambda t: t.__setitem__(
                    STRATEGY_REL,
                    t[STRATEGY_REL].replace(
                        '"strategy.artefact_list"', '"strategy.artefact_unknown"'
                    ),
                ),
                "missing action literal strategy.artefact_list",
            ),
            (
                "dropped strategy.set_list literal",
                lambda t: t.__setitem__(
                    STRATEGY_REL,
                    t[STRATEGY_REL].replace(
                        '"strategy.set_list"', '"strategy.set_unknown"'
                    ),
                ),
                "missing action literal strategy.set_list",
            ),
            (
                "missing category filter on artefact_list",
                lambda t: t.__setitem__(
                    STRATEGY_REL,
                    t[STRATEGY_REL].replace(
                        '"category": category', '"uncategorised": category'
                    ),
                ),
                "not filtered by the room category",
            ),
            (
                "fabricated measured display",
                lambda t: t.__setitem__(
                    STRATEGY_REL,
                    t[STRATEGY_REL].replace('"measured: false"', '"measured: true"'),
                ),
                "measured: false",
            ),
            (
                "restored honest absence",
                lambda t: t.__setitem__(
                    STRATEGY_REL,
                    t[STRATEGY_REL]
                    + '\nconst _OLD: &str = "No dedicated business-model-canvas action or table exists at HEAD.";\n',
                ),
                "old honest-absence statement",
            ),
            (
                "dropped icp_match has_action gate",
                lambda t: t.__setitem__(
                    STRATEGY_REL,
                    t[STRATEGY_REL].replace(
                        'has_action("strategy.icp_match")',
                        'has_action("strategy.icp_match_x")',
                    ),
                ),
                "strategy.icp_match",
            ),
            (
                "invented action token",
                lambda t: t.__setitem__(
                    STRATEGY_REL,
                    t[STRATEGY_REL]
                    + '\nconst _INVENTED: &str = "strategy.artefact_publish";\n',
                ),
                "invented action",
            ),
            (
                "static fixture in strategy screen",
                lambda t: t.__setitem__(
                    STRATEGY_REL,
                    t[STRATEGY_REL] + '\nconst FIXTURE_ROWS: &str = "x";\n',
                ),
                "renders a static fixture",
            ),
            (
                "caller-supplied metric key",
                lambda t: t.__setitem__(
                    STRATEGY_REL,
                    t[STRATEGY_REL] + '\nconst _BAD: &str = "x"; let _m = json!({ "metric": 1 });\n',
                ),
                "caller-supplied score/metric",
            ),
        ]
    if tag == "WEBREAD.2":
        return [
            (
                "dropped campaign.lifecycle_get literal",
                lambda t: t.__setitem__(
                    MARKETING_REL,
                    t[MARKETING_REL].replace(
                        '"campaign.lifecycle_get"', '"campaign.lifecycle_unknown"'
                    ),
                ),
                "missing action literal campaign.lifecycle_get",
            ),
            (
                "dropped campaign.qc_findings_get literal",
                lambda t: t.__setitem__(
                    MARKETING_REL,
                    t[MARKETING_REL].replace(
                        '"campaign.qc_findings_get"', '"campaign.qc_unknown"'
                    ),
                ),
                "missing action literal campaign.qc_findings_get",
            ),
            (
                "dropped sequence.list literal",
                lambda t: t.__setitem__(
                    MARKETING_REL,
                    t[MARKETING_REL].replace(
                        '"sequence.list"', '"sequence.unknown"'
                    ),
                ),
                "missing action literal sequence.list",
            ),
            (
                "dropped refusal handling",
                lambda t: t.__setitem__(
                    MARKETING_REL,
                    t[MARKETING_REL].replace("refusal_text(", "plain_text("),
                ),
                "refusal_text",
            ),
            (
                "dropped campaign.pause gate",
                lambda t: t.__setitem__(
                    MARKETING_REL,
                    t[MARKETING_REL].replace(
                        'has_action("campaign.pause")', 'has_action("campaign.pausx")'
                    ),
                ),
                "campaign.pause",
            ),
            (
                "dropped close/archive confirmation",
                lambda t: t.__setitem__(
                    MARKETING_REL,
                    t[MARKETING_REL].replace("confirm_with_message", "plain_prompt"),
                ),
                "confirm_with_message",
            ),
            (
                "invented action token",
                lambda t: t.__setitem__(
                    MARKETING_REL,
                    t[MARKETING_REL]
                    + '\nconst _INVENTED: &str = "campaign.teleport";\n',
                ),
                "invented action",
            ),
            (
                "static fixture in marketing screen",
                lambda t: t.__setitem__(
                    MARKETING_REL,
                    t[MARKETING_REL] + '\nconst FIXTURE_ROWS: &str = "x";\n',
                ),
                "renders a static fixture",
            ),
        ]
    if tag == "WEBREAD.3":
        return [
            (
                "dropped refusal state title",
                lambda t: t.__setitem__(
                    MARKETING_SPEC,
                    t[MARKETING_SPEC].replace("[four-state][refusal]", "[four-state][other]"),
                ),
                "[four-state][refusal]",
            ),
            (
                "dropped strategy read state assertion",
                lambda t: t.__setitem__(
                    STRATEGY_SPEC,
                    t[STRATEGY_SPEC].replace(
                        "strategy-icp-match-unmeasured", "strategy-icp-match-result"
                    ),
                ),
                "strategy-icp-match-unmeasured",
            ),
            (
                "unknown testid in sales spec",
                lambda t: t.__setitem__(
                    SALES_SPEC,
                    t[SALES_SPEC].replace(
                        'getByTestId("sales-icp-profiles-table")',
                        'getByTestId("sales-icp-ghost")',
                        1,
                    ),
                ),
                "testid sales-icp-ghost is not implemented",
            ),
            (
                "dropped live-pending from note",
                lambda t: t.__setitem__(
                    DOC_NOTE,
                    t[DOC_NOTE].replace("live-pending", "live-ready"),
                ),
                "live-pending",
            ),
            (
                "added owner row to note",
                lambda t: t.__setitem__(
                    DOC_NOTE,
                    t[DOC_NOTE] + "\n| owner | someone |\n",
                ),
                "claims an approval or owner row",
            ),
            (
                "dropped go-to-market route",
                lambda t: t.__setitem__(
                    STRATEGY_SPEC,
                    t[STRATEGY_SPEC].replace("/strategy/go-to-market", "/strategy/gtm"),
                ),
                "does not visit route /strategy/go-to-market",
            ),
            (
                "dropped @verify tag",
                lambda t: t.__setitem__(
                    MARKETING_SPEC,
                    t[MARKETING_SPEC].replace("@verify=C3UI.2 ", "", 1),
                ),
                "@verify=C3UI.2",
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
        "WEBREAD.1": "strategy screen wires strategy.artefact_list/get + strategy.icp_list/get/icp_match with four-state reads and no fabricated figures; honest absence removed only where wired",
        "WEBREAD.2": "marketing screen wires campaign management reads and pause/resume/close/archive/schedule_set/budget_set with refusal states",
        "WEBREAD.3": "Playwright specs and honest web note cover the wired reads (four states, @verify tags, testids implemented, live-pending)",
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
  WEBREAD.1 | WEBREAD.2 | WEBREAD.3)
    run_check "$scenario"
    ;;
  "")
    run_check WEBREAD.1
    run_check WEBREAD.2
    run_check WEBREAD.3
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_web_strategy_reads.sh [WEBREAD.1|WEBREAD.2|WEBREAD.3]" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_web_strategy_reads: FAIL" >&2
  exit 1
fi
