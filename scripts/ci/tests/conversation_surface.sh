#!/usr/bin/env bash
# conveyor#3045 — conversation surface acceptance harness (offline only).
#
# The six scenarios CS.1 through CS.6 each run the same command:
#   bash scripts/ci/tests/conversation_surface.sh
#
#   @verify=CS.1  migrations: the migration ledger check passes and the three SQL migrations
#                 0223_conversation_surface.sql, 0224_project_request_intake.sql and
#                 0225_autonomy_ceiling.sql exist with no duplicate 4-digit version numbers.
#   @verify=CS.2  surface catalogue/emitters: crates/actions/src/surface/{catalog,validate,mod}.rs
#                 and the eight emitter sources exist with the 18 Basic Catalog component names,
#                 the 8 emitter kinds, the `surface` module export and the surface tests.
#   @verify=CS.3  scopes: Scope::ConversationsRead has ALL / as_str / granted_to handling in
#                 crates/proof-core/src/lib.rs; topic_scope maps conversation, meeting,
#                 project_request and project with the EventsRead fallback in
#                 crates/api/src/routes/events.rs, and its test module covers them.
#   @verify=CS.4  seat compile: compile_for_seat (crates/actions/src/prompt/mod.rs),
#                 facts_for_conversation_seat_tx (crates/store/src/prompt.rs) and
#                 crates/api/tests/copilot_seat.rs exist, with the test functions that cover them.
#   @verify=CS.5  renderer: apps/web/src/surface/{catalog,bind,actions,mod}.rs exist with the
#                 18 component branches and tests, and web_four_state.sh passes on
#                 apps/web/e2e/surface.spec.ts.
#   @verify=CS.6  compile verdict: early-gate.sh (offline static) passes and
#                 .github/workflows/preflight.yml exists. This script does not compile or run
#                 tests: the compile/test verdict is preflight.yml / CI after push.
#
# Offline only: no cargo compile/test, no network call, no GitHub write.
#
# Usage: bash scripts/ci/tests/conversation_surface.sh
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

refuse() {
  printf 'conversation_surface: REFUSED — %s\n' "$1" >&2
  exit 1
}

ok() { printf 'ok: %s\n' "$1"; }

# --- CS.1 — migration ledger + files + unique versions -------------------------------------
if ! "$py" scripts/check-migration-ledger.py --check; then
  refuse "CS.1 migration ledger check failed"
fi
ok "CS.1 migration ledger check (scripts/check-migration-ledger.py --check)"

# --- Static assertions for CS.1–CS.6 -------------------------------------------------------
"$py" -I - <<'PY'
import re
import sys
from pathlib import Path

ROOT = Path.cwd()

COMPONENTS = [
    "Row", "Column", "List", "Card", "Tabs", "Modal", "Divider", "Text", "Image", "Icon",
    "Video", "AudioPlayer", "Button", "TextField", "CheckBox", "ChoicePicker", "Slider",
    "DateTimeInput",
]
EMITTER_KINDS = [
    "intake", "question", "definition", "meeting", "approval", "outputs", "progress",
    "agent_roster",
]


def read(rel):
    path = ROOT / rel
    if not path.is_file():
        raise AssertionError(f"missing file: {rel}")
    return path.read_text(encoding="utf-8")


def require(cond, message):
    if not cond:
        raise AssertionError(message)


def section(label):
    def run(fn):
        try:
            fn()
        except AssertionError as exc:
            print(f"conversation_surface: REFUSED — {label}: {exc}", file=sys.stderr)
            raise SystemExit(1)
        print(f"ok: {label}")
    return run


@section("CS.1 migrations 0223-0225 exist and migration versions are unique")
def cs1():
    for rel in (
        "migrations/0223_conversation_surface.sql",
        "migrations/0224_project_request_intake.sql",
        "migrations/0225_autonomy_ceiling.sql",
    ):
        require((ROOT / rel).is_file(), f"missing migration: {rel}")
    versions = {}
    for path in sorted((ROOT / "migrations").glob("*.sql")):
        match = re.match(r"^(\d{4})_", path.name)
        if match:
            versions.setdefault(match.group(1), []).append(path.name)
    duplicates = {v: names for v, names in versions.items() if len(names) > 1}
    require(not duplicates, f"duplicate 4-digit migration versions: {duplicates}")


@section("CS.2 surface catalogue, emitters, module export and tests")
def cs2():
    sources = [
        "crates/actions/src/surface/catalog.rs",
        "crates/actions/src/surface/validate.rs",
        "crates/actions/src/surface/mod.rs",
        "crates/actions/src/surface/emit/mod.rs",
    ] + [f"crates/actions/src/surface/emit/{kind}.rs" for kind in EMITTER_KINDS]
    for rel in sources:
        require((ROOT / rel).is_file(), f"missing source: {rel}")

    catalog = read("crates/actions/src/surface/catalog.rs")
    match = re.search(r"pub const COMPONENT_NAMES: \[&str; (\d+)\] = \[(.*?)\];", catalog, re.S)
    require(match is not None, "COMPONENT_NAMES constant not found in catalog.rs")
    require(int(match.group(1)) == 18,
            f"COMPONENT_NAMES declares {match.group(1)} components, expected 18")
    names = re.findall(r'"([^"]+)"', match.group(2))
    require(names == COMPONENTS, f"COMPONENT_NAMES mismatch: {names}")

    surface_mod = read("crates/actions/src/surface/mod.rs")
    match = re.search(r"pub const SURFACE_KINDS: \[&str; (\d+)\] = \[(.*?)\];", surface_mod, re.S)
    require(match is not None, "SURFACE_KINDS constant not found in surface/mod.rs")
    require(int(match.group(1)) == 8,
            f"SURFACE_KINDS declares {match.group(1)} kinds, expected 8")
    kinds = re.findall(r'"([^"]+)"', match.group(2))
    require(kinds == EMITTER_KINDS, f"SURFACE_KINDS mismatch: {kinds}")

    emit_mod = read("crates/actions/src/surface/emit/mod.rs")
    for kind in EMITTER_KINDS:
        require(re.search(rf"(?m)^pub mod {kind};", emit_mod),
                f"emit/mod.rs does not declare `pub mod {kind};`")

    lib = read("crates/actions/src/lib.rs")
    require(re.search(r"(?m)^pub mod surface;", lib),
            "crates/actions/src/lib.rs does not export `pub mod surface;`")

    expected_tests = {
        "crates/actions/src/surface/catalog.rs": (
            "the_catalog_lists_the_eighteen_basic_components",
            "every_component_builder_emits_a_valid_document",
        ),
        "crates/actions/src/surface/validate.rs": ("a_well_formed_surface_validates",),
        "crates/actions/src/surface/emit/mod.rs": (
            "intake_surface_is_valid_and_declares_submit",
            "agent_roster_surface_is_valid_and_declares_open",
            "an_invalid_emit_returns_none",
        ),
    }
    for rel, test_names in expected_tests.items():
        text = read(rel)
        require(re.search(r"(?m)^\s*mod tests\s*\{", text), f"{rel} has no test module")
        for test_name in test_names:
            require(re.search(rf"\bfn {test_name}\s*\(", text),
                    f"{rel} is missing test `{test_name}`")


@section("CS.3 ConversationsRead scope and events topic mapping with tests")
def cs3():
    proof = read("crates/proof-core/src/lib.rs")
    enum = re.search(r"(?m)^pub enum Scope\s*\{(.*?)^\}", proof, re.S)
    require(enum is not None, "Scope enum not found in proof-core lib.rs")
    require(re.search(r"(?m)^\s*ConversationsRead,", enum.group(1)),
            "Scope enum is missing the ConversationsRead variant")
    impl = re.search(r"(?m)^impl Scope \{(.*?)^\}", proof, re.S)
    require(impl is not None, "impl Scope not found in proof-core lib.rs")
    body = impl.group(1)
    all_match = re.search(r"pub const ALL: \[Scope; \d+\] = \[(.*?)\];", body, re.S)
    require(all_match is not None, "Scope::ALL not found")
    require("Scope::ConversationsRead" in all_match.group(1),
            "Scope::ALL does not include Scope::ConversationsRead")
    as_str_start = body.find("pub fn as_str")
    granted_start = body.find("pub fn granted_to")
    require(as_str_start >= 0 and granted_start > as_str_start,
            "Scope::as_str or Scope::granted_to not found")
    require('Self::ConversationsRead => "conversations:read"' in body[as_str_start:granted_start],
            'Scope::as_str does not map ConversationsRead to "conversations:read"')
    require(re.search(r"Self::ConversationsRead[^=]*=>\s*true", body[granted_start:]),
            "Scope::granted_to does not grant ConversationsRead to admin/member")

    events = read("crates/api/src/routes/events.rs")
    fn_match = re.search(r"fn topic_scope\(aggregate: &str\) -> Option<[^>]+> \{", events)
    require(fn_match is not None, "topic_scope not found in events.rs")
    start = fn_match.end()
    end = events.find("\n}\n", start)
    require(end > start, "topic_scope body is not terminated")
    fn_body = events[start:end]
    arms = {}
    for arm in re.finditer(r'((?:"[a-z_]+"\s*\|\s*)*"[a-z_]+")\s*=>\s*Scope::(\w+)', fn_body):
        variant = arm.group(2)
        for name in re.findall(r'"([a-z_]+)"', arm.group(1)):
            arms[name] = variant
    expected_arms = {
        "conversation": "ConversationsRead",
        "meeting": "ProjectsRead",
        "project_request": "RequestsRead",
        "project": "ProjectsRead",
    }
    for aggregate, variant in expected_arms.items():
        require(arms.get(aggregate) == variant,
                f"topic_scope({aggregate!r}) -> {arms.get(aggregate)!r}, expected {variant!r}")
    require(re.search(r"unwrap_or\(\s*(?:conveyor_actions::)?Scope::EventsRead\s*\)", events),
            "events.rs has no EventsRead fallback for unmapped topics")
    require(re.search(r"(?m)^\s*mod tests\s*\{", events), "events.rs has no test module")
    require(re.search(r"\bfn the_conversation_surface_topics_map_to_their_read_scopes\s*\(", events),
            "events.rs is missing the conversation surface topic scope test")


@section("CS.4 seat compile sources and covering tests")
def cs4():
    prompt_mod = read("crates/actions/src/prompt/mod.rs")
    require(re.search(r"\bpub async fn compile_for_seat\s*\(", prompt_mod),
            "compile_for_seat not defined in crates/actions/src/prompt/mod.rs")
    require("facts_for_conversation_seat_with_selection_tx" in prompt_mod,
            "compile_for_seat does not call facts_for_conversation_seat_with_selection_tx")
    store_prompt = read("crates/store/src/prompt.rs")
    require(re.search(r"\bpub async fn facts_for_conversation_seat_tx\s*\(", store_prompt),
            "facts_for_conversation_seat_tx not defined in crates/store/src/prompt.rs")

    seat_tests = read("crates/api/tests/copilot_seat.rs")
    require("compile_for_seat" in seat_tests,
            "crates/api/tests/copilot_seat.rs does not call compile_for_seat")
    for name in (
        "a_seat_turn_compiles_from_the_seat_release_and_records_the_identity",
        "a_seat_turn_runs_a_granted_tool_as_the_agent_principal",
        "an_unbound_or_non_conversational_seat_is_refused_with_its_distinct_code",
        "a_tool_outside_the_seat_grants_is_refused_and_never_invoked",
        "a_seat_less_conversation_keeps_the_generic_copilot_compile",
        "a_queued_seat_turn_resolves_its_seat_on_drain",
    ):
        require(re.search(rf"\basync fn {name}\s*\(", seat_tests),
                f"copilot_seat.rs is missing test `{name}`")

    indirect = {
        "crates/api/tests/copilot_intake.rs": (
            "a_seat_intake_flow_submits_updates_approves_and_promotes_to_a_programme",
        ),
        "crates/api/tests/acceptance_journey.rs": (
            "the_conversation_surface_acceptance_journey_runs_from_request_to_promoted_project",
            "the_conversation_surface_acceptance_journey_promotes_a_programme_request",
        ),
    }
    for rel, names in indirect.items():
        text = read(rel)
        for name in names:
            # A test may be a sync wrapper that runs the async body on its own
            # sized thread (acceptance_journey.rs), so accept `fn` or `async fn`.
            require(re.search(rf"\b(?:async\s+)?fn {name}\s*\(", text),
                    f"{rel} is missing test `{name}`")


@section("CS.5 renderer sources, 18 component branches and tests")
def cs5():
    files = [
        "apps/web/src/surface/catalog.rs",
        "apps/web/src/surface/bind.rs",
        "apps/web/src/surface/actions.rs",
        "apps/web/src/surface/mod.rs",
    ]
    for rel in files:
        require((ROOT / rel).is_file(), f"missing renderer source: {rel}")

    catalog = read("apps/web/src/surface/catalog.rs")
    branches = set(re.findall(r'"([A-Za-z]+)"\s*=>\s*render_[a-z_]+\(', catalog))
    require(branches == set(COMPONENTS),
            f"renderer catalog branches mismatch: missing={sorted(set(COMPONENTS) - branches)} "
            f"extra={sorted(branches - set(COMPONENTS))}")

    expected_tests = {
        "apps/web/src/surface/catalog.rs": ("catalog_lists_the_eighteen_basic_components",),
        "apps/web/src/surface/bind.rs": ("resolves_nested_objects_arrays_and_escaped_tokens",),
        "apps/web/src/surface/actions.rs": ("builds_the_exact_wire_payload",),
        "apps/web/src/surface/mod.rs": (
            "parses_a_create_surface_document",
            "metadata_accepts_the_canonical_and_legacy_dialects",
        ),
    }
    for rel, test_names in expected_tests.items():
        text = read(rel)
        require(re.search(r"(?m)^\s*mod tests\s*\{", text), f"{rel} has no test module")
        for test_name in test_names:
            require(re.search(rf"\bfn {test_name}\s*\(", text),
                    f"{rel} is missing test `{test_name}`")
    require((ROOT / "apps/web/e2e/surface.spec.ts").is_file(),
            "missing apps/web/e2e/surface.spec.ts")


@section("CS.6 preflight workflow present (compile/test verdict is CI, not this script)")
def cs6():
    preflight = ROOT / ".github/workflows/preflight.yml"
    require(preflight.is_file(), "missing .github/workflows/preflight.yml")
    require(preflight.read_text(encoding="utf-8").strip(), "preflight.yml is empty")
PY

# --- CS.5 — four-state spec gate -----------------------------------------------------------
if ! bash scripts/ci/tests/web_four_state.sh apps/web/e2e/surface.spec.ts; then
  refuse "CS.5 web_four_state.sh failed on apps/web/e2e/surface.spec.ts"
fi
ok "CS.5 web_four_state.sh apps/web/e2e/surface.spec.ts"

# --- CS.6 — offline static gate; compile verdict is CI -------------------------------------
if ! bash scripts/ci/early-gate.sh; then
  refuse "CS.6 early-gate.sh failed"
fi
ok "CS.6 early-gate.sh"

printf 'conversation_surface: compile/test verdict is .github/workflows/preflight.yml / CI after push; this script does not compile or run tests.\n'
printf 'conversation_surface: OK — CS.1–CS.6 offline acceptance assertions passed.\n'
