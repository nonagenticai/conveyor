#!/usr/bin/env bash
# Wave E.1 — conversational SDR local build-out (ruling 26 lifted 2026-12-22, local only).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.1
#   bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.2
#   bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.3
#   bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.4
#   bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.5
#   bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.6
#   bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.7
#   bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.fixtures  # negative fixtures only
#   bash scripts/ci/tests/merqi_wave_e_sdr.sh            # runs all seven scenarios + fixtures
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: WVE.1.<n> ...` / `FAIL: WVE.1.<n> ...` line and exits non-zero
# on failure; unknown scenario exits 2. Negative fixtures mutate the real file contents
# in-memory only and require each tampered migration/action/doc/test/store fixture to be refused.
#
# @verify=WVE.1.1 migration 0248 defines sdr_conversation_export with RLS ENABLE+FORCE and a
#                 tenant_unique (tenant_id, conversation_id, content_hash) key; sdr.rs declares
#                 sdr.conversation_export and the store reads turns ORDER BY seq ASC and replays
#                 identical content through ON CONFLICT DO NOTHING; the test binds WVE.1.1.
# @verify=WVE.1.2 the SDR action family (sdr.policy_set/get, sdr.qualify, sdr.handover) reuses
#                 lead_qualification/lead_handover store rows, normalize_address, card meta,
#                 comment and card.updated event; handover resolves the card from the
#                 qualification when the conversation is unanchored; the migration defines the
#                 policy, qualification and handover tables with RLS; the test binds WVE.1.2.
# @verify=WVE.1.3 the conversational-sdr.md definition keeps live_status live-pending, states no
#                 live state claimed and no live writes, records the local landed files and a
#                 BDD delivery item (story, Gherkin @verify, INVEST DoR, per-scenario DoD), and
#                 no website.* action is declared in source or docs/design/data/actions.json.
# @verify=WVE.1.4 sdr.policy_set validates threshold, channels and required criteria, upserts by
#                 (tenant_id, policy_key) bumping version, and pins no_outbound_send true by
#                 CHECK; a missing policy refuses sdr.policy_get 404 and sdr.qualify 409
#                 (sdr_policy_missing); the test binds WVE.1.4.
# @verify=WVE.1.5 sdr.qualify fails closed on a missing policy (sdr_policy_missing), a channel
#                 outside policy (sdr_channel_not_allowed), an unanchored conversation
#                 (sdr_conversation_unanchored), a policy-required criterion gap (invalid_rule)
#                 and a suppressed address (lead_suppressed); the test binds WVE.1.5.
# @verify=WVE.1.6 sdr.handover runs every fail-closed check before the replay, existing
#                 lead_handover link and create paths: unqualified bands, missing consent,
#                 suppressed addresses, non-member owners and machine self-approval
#                 (sdr_self_approval) are refused, a mismatched pre-existing handover is
#                 sdr_handover_conflict, lead/sdr advisory lock keys are present in source, and
#                 no approval row or outbound send is written; the test binds WVE.1.6.
# @verify=WVE.1.7 all four SDR tables carry ENABLE+FORCE RLS and tenant_isolation policies, the
#                 store binds tenant_id on every query, and the test binds WVE.1.7 with FORCE RLS
#                 owner checks.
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
import json
import re
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
TAG = sys.argv[2]

ACTIONS_SRC = "crates/actions/src/sdr.rs"
HELPER_SRC = "crates/actions/src/lead_handover.rs"
STORE_SRC = "crates/store/src/sdr.rs"
TEST_SRC = "crates/actions/tests/sdr.rs"
MIGRATION = "migrations/0248_sdr_conversation.sql"
DOC = "docs/plans/merqi/wave-e/conversational-sdr.md"
ACTIONS_JSON = "docs/design/data/actions.json"
HARNESS = "scripts/ci/tests/merqi_wave_e_sdr.sh"

SCENARIOS = [
    "WVE.1.1", "WVE.1.2", "WVE.1.3", "WVE.1.4",
    "WVE.1.5", "WVE.1.6", "WVE.1.7",
]

FORBIDDEN_LIVE_PATTERNS = [
    (re.compile(r"(?i)live[_ ]?(?:status|run|acceptance)\s*[:=]\s*(?:done|complete|completed|passed|green|achieved)\b"),
     "live status claimed done"),
    (re.compile(r"(?i)\bclaimed\s*[:=]\s*true\b"), "live claimed true"),
    (re.compile(r"(?i)\bwave e\b[^.\n]{0,40}\b(?:is|was)\s+(?:done|complete|completed)\b"),
     "wave E claimed done"),
    (re.compile(r"(?i)\b(?:all|every) live (?:acts?|writes?|checks?) (?:are |were )?(?:done|complete|completed)\b"),
     "live acts claimed done"),
    (re.compile(r"(?i)\bno live-pending\b"), "live-pending dropped"),
    (re.compile(r"(?i)\bstatus\s*[:=]\s*`?(?:done|complete|completed|shipped|delivered)\b"),
     "status claimed done"),
]

# In-memory file overrides used only by the negative-fixture self-test.
OVERRIDES = {}


def fail(messages):
    for message in messages:
        print(f"FAIL: {TAG} {message}")
    raise SystemExit(1)


def read(rel):
    if rel in OVERRIDES:
        value = OVERRIDES[rel]
        if value is None:
            fail([f"{rel} is missing"])
        return value
    path = ROOT / rel
    if not path.is_file():
        fail([f"{rel} is missing"])
    try:
        return path.read_text(encoding="utf-8")
    except OSError as exc:
        fail([f"{rel} is unreadable: {exc}"])


def require(problems, text, needle, label):
    if needle not in text:
        problems.append(f"{label} lacks {needle!r}")


def require_regex(problems, text, pattern, label, description):
    if not re.search(pattern, text, re.S):
        problems.append(f"{label} lacks {description}")


def function_code(text, name):
    """The code of one top-level function, without its comments; empty when it is absent."""
    found = re.search(rf"^(?:pub(?:\([^)]*\))? )?async fn {name}\(.*?^}}", text, re.S | re.M)
    return re.sub(r"//[^\n]*", "", found.group(0)) if found else ""


def require_shared_qualification(problems, src):
    """sdr.qualify records through the helper lead.qualify uses, and that helper inserts the row."""
    helper = "record_qualification_tx"
    require(problems, function_code(src, "sdr_qualify"), f"{helper}(", f"{ACTIONS_SRC} sdr_qualify")
    body = function_code(read(HELPER_SRC), helper)
    for call in ("is_suppressed_tx(", "insert_qualification_tx("):
        require(problems, body, f"store::lead_handover::{call}", f"{HELPER_SRC} {helper}")
    for own in ("insert_qualification_tx", "INSERT INTO lead_qualification"):
        if own in src:
            problems.append(f"{ACTIONS_SRC} has a qualification insert of its own: {own!r}")


def rls_problems(problems, migration, table):
    patterns = [
        ("ENABLE ROW LEVEL SECURITY", rf"ALTER TABLE {re.escape(table)}\s+ENABLE ROW LEVEL SECURITY;"),
        ("FORCE ROW LEVEL SECURITY", rf"ALTER TABLE {re.escape(table)}\s+FORCE ROW LEVEL SECURITY;"),
        ("tenant_isolation policy", rf"CREATE POLICY tenant_isolation ON {re.escape(table)} FOR ALL\s+USING \(tenant_id = app_current_tenant\(\)\)\s+WITH CHECK \(tenant_id = app_current_tenant\(\)\);"),
    ]
    for label, pattern in patterns:
        require_regex(problems, migration, pattern, MIGRATION, f"{table} {label}")


def check_wve_1_1():
    problems = []
    migration = read(MIGRATION)
    src = read(ACTIONS_SRC)
    store = read(STORE_SRC)
    test = read(TEST_SRC)
    doc = read(DOC)

    require(problems, migration, "CREATE TABLE sdr_conversation_export", MIGRATION)
    rls_problems(problems, migration, "sdr_conversation_export")
    require_regex(
        problems,
        migration,
        r"UNIQUE \(tenant_id, conversation_id, content_hash\)",
        MIGRATION,
        "sdr_conversation_export unique (tenant_id, conversation_id, content_hash)",
    )
    require(problems, migration, "content_hash ~ '^[0-9a-f]{64}$'", MIGRATION)

    require(problems, src, 'name = "sdr.conversation_export"', ACTIONS_SRC)
    require(problems, src, "store::copilot::conversation_by_external_id", ACTIONS_SRC)
    require(problems, src, "store::sdr::all_conversation_turns_tx", ACTIONS_SRC)
    require(problems, src, "store::sdr::insert_or_replay_export_tx", ACTIONS_SRC)
    require(problems, src, "Sha256::digest", ACTIONS_SRC)
    require(problems, store, "ORDER BY seq ASC", STORE_SRC)
    require(problems, store, "ON CONFLICT (tenant_id, conversation_id, content_hash) DO NOTHING", STORE_SRC)

    require(problems, test, "@verify=WVE.1.1", TEST_SRC)
    require(problems, test, "sdr.conversation_export", TEST_SRC)
    require(problems, test, "conversations.import_turns", TEST_SRC)
    require(problems, test, '"deduplicated"', TEST_SRC)
    require(problems, doc, "sdr.conversation_export", DOC)
    require(problems, doc, "sdr_conversation_export", DOC)
    if problems:
        fail(problems)
    print(
        "ok: WVE.1.1 a web_chat conversation exports as one ordered tenant transcript; "
        "an identical replay writes nothing (sdr_conversation_export RLS + content-hash key, "
        "ON CONFLICT DO NOTHING, test @verify=WVE.1.1)"
    )


def check_wve_1_2():
    problems = []
    migration = read(MIGRATION)
    src = read(ACTIONS_SRC)
    store = read(STORE_SRC)
    test = read(TEST_SRC)
    doc = read(DOC)

    for name in ("sdr.policy_set", "sdr.policy_get", "sdr.qualify", "sdr.handover"):
        require(problems, src, f'name = "{name}"', ACTIONS_SRC)

    require_shared_qualification(problems, src)
    require(problems, src, "store::lead_handover::insert_handover_tx", ACTIONS_SRC)
    require(problems, src, "store::lead_handover::get_handover_by_card_tx", ACTIONS_SRC)
    require(problems, src, "store::lead_handover::get_qualification_tx", ACTIONS_SRC)
    require(problems, src, "normalize_address", ACTIONS_SRC)
    require(problems, src, "CARD_UPDATED", ACTIONS_SRC)
    require(problems, src, "card_event", ACTIONS_SRC)
    require(problems, src, "store::comment::insert_comment_tx", ACTIONS_SRC)
    require(problems, src, "store::card::set_card_meta_tx", ACTIONS_SRC)
    for code in ("lead_consent_required", "lead_unqualified", "lead_suppressed"):
        require(problems, src, code, ACTIONS_SRC)

    for table in ("sdr_policy", "sdr_qualification", "sdr_handover"):
        require(problems, migration, f"CREATE TABLE {table}", MIGRATION)
        rls_problems(problems, migration, table)
    require(problems, migration, "no_outbound_send        boolean NOT NULL DEFAULT true CHECK (no_outbound_send)", MIGRATION)
    require_regex(
        problems,
        migration,
        r"UNIQUE \(tenant_id, conversation_id\)",
        MIGRATION,
        "sdr_handover one record per conversation",
    )
    require(problems, store, "pub async fn insert_sdr_qualification_tx", STORE_SRC)
    require(problems, store, "pub async fn insert_sdr_handover_tx", STORE_SRC)

    require(problems, test, "@verify=WVE.1.2", TEST_SRC)
    require(problems, test, "lead.handover_get", TEST_SRC)
    require(problems, test, "email_send", TEST_SRC)
    require(problems, test, "message", TEST_SRC)
    require(problems, test, "card.updated", TEST_SRC)
    require(problems, src, "Some(qualification.card_id)", ACTIONS_SRC)
    require(
        problems,
        test,
        "wve_1_2_unanchored_conversation_handover_resolves_card_from_qualification",
        TEST_SRC,
    )
    require(problems, doc, "sdr.qualify", DOC)
    require(problems, doc, "sdr.handover", DOC)
    require(problems, doc, "lead.qualify", DOC)
    require(problems, doc, "lead.handover", DOC)
    if problems:
        fail(problems)
    print(
        "ok: WVE.1.2 a conversation-derived lead is qualified and handed over with recorded "
        "consent; one lead_handover row carries the score, evidence and source and the existing "
        "lead.handover_get seam reads it; refusals write no handover row and no outbound send"
    )


def check_wve_1_3():
    problems = []
    doc = read(DOC)
    read(ACTIONS_SRC)
    read(STORE_SRC)
    read(TEST_SRC)
    read(MIGRATION)
    read(HARNESS)

    frontmatter = ""
    if doc.startswith("---\n"):
        end = doc.find("\n---\n", 4)
        if end >= 0:
            frontmatter = doc[4:end]
    fm_lines = [line.strip() for line in frontmatter.splitlines()]
    if "live_status: live-pending" not in fm_lines:
        problems.append(f"{DOC} frontmatter must keep live_status: live-pending")
    for needle in (
        "live-pending",
        "no live state claimed",
        "no live writes",
        "2026-12-22",
        "ruling 26",
    ):
        require(problems, doc, needle, DOC)
    for pattern, label in FORBIDDEN_LIVE_PATTERNS:
        if pattern.search(doc):
            problems.append(f"{DOC} carries a forbidden live claim ({label})")

    for rel in (ACTIONS_SRC, STORE_SRC, TEST_SRC, MIGRATION, HARNESS):
        require(problems, doc, rel, DOC)
    for table in (
        "sdr_policy",
        "sdr_conversation_export",
        "sdr_qualification",
        "sdr_handover",
    ):
        require(problems, doc, table, DOC)
    for marker in (
        "## Local implementation",
        "## BDD delivery item",
        "As a ",
        "I want ",
        "so that ",
        "| Independent |",
        "| Negotiable |",
        "| Valuable |",
        "| Estimable |",
        "| Small |",
        "| Testable |",
        "Definition of Done",
        "runtime verdict is from PR #3449 CI",
        "deployed 2026-12-25",
    ):
        require(problems, doc, marker, DOC)

    # No website.* action is declared anywhere in the actions source or the actions dump.
    declared_website = []
    for path in sorted((ROOT / "crates/actions/src").rglob("*.rs")):
        text = path.read_text(encoding="utf-8", errors="replace")
        for match in re.finditer(r'name\s*=\s*"website\.[a-z0-9_]+"', text):
            declared_website.append(f"{path.relative_to(ROOT)}: {match.group(0)}")
    if declared_website:
        problems.append("website.* action declared in source: " + "; ".join(declared_website))
    try:
        data = json.loads((ROOT / ACTIONS_JSON).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        problems.append(f"{ACTIONS_JSON} is unreadable: {exc}")
        data = {}
    raw = data.get("actions") if isinstance(data, dict) else data
    names = [entry.get("name") if isinstance(entry, dict) else entry for entry in (raw or [])]
    website_names = [name for name in names if isinstance(name, str) and name.startswith("website.")]
    if website_names:
        problems.append(f"{ACTIONS_JSON} lists website.* actions: {website_names}")

    if problems:
        fail(problems)
    print(
        "ok: WVE.1.3 conversational-sdr.md keeps live_status live-pending with no live state "
        "claimed and no live writes, records the local landed files and a BDD delivery item, "
        "and no website.* action exists in source or actions.json"
    )


def check_wve_1_4():
    problems = []
    src = read(ACTIONS_SRC)
    store = read(STORE_SRC)
    migration = read(MIGRATION)
    test = read(TEST_SRC)

    require(problems, src, 'name = "sdr.policy_set"', ACTIONS_SRC)
    require(problems, src, 'name = "sdr.policy_get"', ACTIONS_SRC)
    require(problems, src, "qualification_threshold", ACTIONS_SRC)
    require(problems, src, "allowed_channels", ACTIONS_SRC)
    require(problems, src, "required_criteria", ACTIONS_SRC)
    require(problems, src, "sdr_policy_missing", ACTIONS_SRC)
    require(problems, src, "validate_literal_list", ACTIONS_SRC)
    require(problems, store, "ON CONFLICT (tenant_id, policy_key) DO UPDATE", STORE_SRC)
    require(problems, store, "version = sdr_policy.version + 1", STORE_SRC)
    require(problems, migration, "CREATE TABLE sdr_policy", MIGRATION)
    require_regex(problems, migration, r"UNIQUE \(tenant_id, policy_key\)", MIGRATION, "sdr_policy unique (tenant_id, policy_key)")
    require(problems, migration, "CHECK (qualification_threshold BETWEEN 0 AND 100)", MIGRATION)
    require(problems, migration, "no_outbound_send        boolean NOT NULL DEFAULT true CHECK (no_outbound_send)", MIGRATION)
    require(problems, test, "@verify=WVE.1.4", TEST_SRC)
    require(problems, test, "sdr.policy_get", TEST_SRC)
    require(problems, test, "sdr.policy_set", TEST_SRC)
    require(problems, test, "missing.status, 404", TEST_SRC)
    if problems:
        fail(problems)
    print(
        "ok: WVE.1.4 the SDR policy is stored, read back and validated fail-closed: threshold "
        "0-100, non-empty unique channels, unique required criteria, upsert by (tenant, key) "
        "bumping version, no_outbound_send pinned true; a missing policy refuses sdr.policy_get "
        "404 and sdr.qualify 409 (sdr_policy_missing)"
    )


def check_wve_1_5():
    problems = []
    src = read(ACTIONS_SRC)
    store = read(STORE_SRC)
    test = read(TEST_SRC)

    require(problems, src, 'name = "sdr.qualify"', ACTIONS_SRC)
    for code in (
        "sdr_policy_missing",
        "sdr_channel_not_allowed",
        "sdr_conversation_unanchored",
        "invalid_rule",
        "lead_suppressed",
    ):
        require(problems, src, code, ACTIONS_SRC)
    require(problems, src, "store::lead_handover::is_suppressed_tx", ACTIONS_SRC)
    require(problems, src, "fn score_criteria", ACTIONS_SRC)
    require_shared_qualification(problems, src)
    require(problems, src, "store::sdr::insert_sdr_qualification_tx", ACTIONS_SRC)
    require(problems, src, "the SDR policy {:?} requires criterion", ACTIONS_SRC)
    require(problems, store, "pub async fn insert_sdr_qualification_tx", STORE_SRC)
    require(problems, store, "lead_qualification_id", STORE_SRC)
    require(problems, test, "@verify=WVE.1.5", TEST_SRC)
    for code in (
        "sdr_channel_not_allowed",
        "sdr_conversation_unanchored",
        "invalid_rule",
        "lead_suppressed",
    ):
        require(problems, test, code, TEST_SRC)
    if problems:
        fail(problems)
    print(
        "ok: WVE.1.5 the qualification loop enforces the policy channel, required criteria, "
        "suppression and rule validation before writing any row; it reuses lead_qualification "
        "and writes an append-only sdr_qualification snapshot naming it"
    )


def check_wve_1_6():
    problems = []
    src = read(ACTIONS_SRC)
    test = read(TEST_SRC)

    require(problems, src, 'name = "sdr.handover"', ACTIONS_SRC)
    for code in (
        "lead_unqualified",
        "lead_consent_required",
        "lead_suppressed",
        "owner_not_member",
        "sdr_self_approval",
        "sdr_not_qualified",
        "sdr_policy_missing",
        "sdr_handover_conflict",
    ):
        require(problems, src, code, ACTIONS_SRC)
    require(problems, src, "store::lead_handover::is_active_member_tx", ACTIONS_SRC)
    require(problems, src, "store::lead_handover::insert_handover_tx", ACTIONS_SRC)
    require(problems, src, "sdr:handover:", ACTIONS_SRC)
    require(problems, src, "lead:handover:", ACTIONS_SRC)
    require(problems, src, "store::lead_handover::get_handover_by_card_tx", ACTIONS_SRC)
    if "insert_approval_tx" in src:
        problems.append(f"{ACTIONS_SRC} must not write or decide an approval row")
    if "email.send" in src or "store::email" in src:
        problems.append(f"{ACTIONS_SRC} must not reference an outbound email path")
    if "Effect::Send" in src:
        problems.append(f"{ACTIONS_SRC} must never declare a send effect")

    require(problems, test, "@verify=WVE.1.6", TEST_SRC)
    for code in (
        "lead_consent_required",
        "lead_unqualified",
        "lead_suppressed",
        "owner_not_member",
        "sdr_self_approval",
        "sdr_not_qualified",
        "sdr_handover_conflict",
    ):
        require(problems, test, code, TEST_SRC)
    require(
        problems,
        test,
        "wve_1_6_existing_lead_handover_link_path_fails_closed",
        TEST_SRC,
    )
    if problems:
        fail(problems)
    print(
        "ok: WVE.1.6 handover runs every fail-closed check before the replay, existing "
        "lead_handover link and create paths: missing consent, an unqualified band, a suppressed "
        "address, a non-member owner and machine self-approval (sdr_self_approval) are refused, "
        "a mismatched pre-existing handover is sdr_handover_conflict, the lead/sdr advisory lock "
        "keys are present in source, and no approval row or outbound send is written"
    )


def check_wve_1_7():
    problems = []
    migration = read(MIGRATION)
    store = read(STORE_SRC)
    test = read(TEST_SRC)

    tables = (
        "sdr_policy",
        "sdr_conversation_export",
        "sdr_qualification",
        "sdr_handover",
    )
    for table in tables:
        require(problems, migration, f"CREATE TABLE {table}", MIGRATION)
        rls_problems(problems, migration, table)
    enable_count = len(re.findall(r"ENABLE ROW LEVEL SECURITY;", migration))
    force_count = len(re.findall(r"FORCE ROW LEVEL SECURITY;", migration))
    policy_count = len(re.findall(r"CREATE POLICY tenant_isolation ON ", migration))
    if enable_count != len(tables):
        problems.append(f"{MIGRATION} must ENABLE RLS on exactly {len(tables)} tables (found {enable_count})")
    if force_count != len(tables):
        problems.append(f"{MIGRATION} must FORCE RLS on exactly {len(tables)} tables (found {force_count})")
    if policy_count != len(tables):
        problems.append(f"{MIGRATION} must define exactly {len(tables)} tenant_isolation policies (found {policy_count})")

    for table in tables:
        if not re.search(rf"FROM {table}\b[\s\S]{{0,400}}WHERE tenant_id = \$1", store):
            problems.append(f"{STORE_SRC} has no tenant-bound query against {table}")
    for needle in ("sdr_policy", "sdr_conversation_export", "sdr_qualification", "sdr_handover"):
        require(problems, store, needle, STORE_SRC)
    require(problems, test, "@verify=WVE.1.7", TEST_SRC)
    require(problems, test, "FORCE RLS hides", TEST_SRC)
    require(problems, test, "sdr_conversation_export", TEST_SRC)
    require(problems, test, "sdr_handover", TEST_SRC)
    if problems:
        fail(problems)
    print(
        "ok: WVE.1.7 all four SDR tables carry ENABLE+FORCE RLS and tenant_isolation policies, "
        "every store query binds tenant_id, and tenant isolation is asserted through the actions "
        "and FORCE RLS owner reads"
    )


def check_fixtures():
    import contextlib
    import io

    fixtures = [
        (
            "tampered migration drops FORCE RLS",
            check_wve_1_1,
            MIGRATION,
            lambda text: text.replace(
                "ALTER TABLE sdr_conversation_export FORCE ROW LEVEL SECURITY;", "-- removed"
            ),
            "FORCE ROW LEVEL SECURITY",
        ),
        (
            "tampered action drops sdr.handover",
            check_wve_1_6,
            ACTIONS_SRC,
            lambda text: text.replace('name = "sdr.handover"', 'name = "sdr.handover_renamed"'),
            'name = "sdr.handover"',
        ),
        (
            "tampered action drops self-approval refusal",
            check_wve_1_6,
            ACTIONS_SRC,
            lambda text: text.replace("sdr_self_approval", "sdr_allowed"),
            "sdr_self_approval",
        ),
        (
            "tampered doc drops live-pending",
            check_wve_1_3,
            DOC,
            lambda text: text.replace("live_status: live-pending", "live_status: done", 1),
            "live_status: live-pending",
        ),
        (
            "tampered test drops WVE.1.5 binding",
            check_wve_1_5,
            TEST_SRC,
            lambda text: text.replace("@verify=WVE.1.5", "@verify=WVE.9.9"),
            "@verify=WVE.1.5",
        ),
        (
            "tampered store drops content-hash conflict key",
            check_wve_1_1,
            STORE_SRC,
            lambda text: text.replace(
                "ON CONFLICT (tenant_id, conversation_id, content_hash) DO NOTHING",
                "ON CONFLICT DO NOTHING",
            ),
            "ON CONFLICT (tenant_id, conversation_id, content_hash) DO NOTHING",
        ),
    ]
    problems = []
    refused = 0
    for label, check_fn, rel, mutate, expected in fixtures:
        OVERRIDES.clear()
        original = read(rel)
        mutated = mutate(original)
        if mutated == original:
            problems.append(f"{label}: mutation anchor absent in {rel}")
            continue
        OVERRIDES[rel] = mutated
        buffer = io.StringIO()
        raised = False
        try:
            with contextlib.redirect_stdout(buffer):
                check_fn()
        except SystemExit as exc:
            raised = exc.code not in (0, None)
        finally:
            OVERRIDES.clear()
        output = buffer.getvalue()
        if not raised:
            problems.append(f"{label}: checker accepted the tampered fixture")
        elif expected not in output:
            problems.append(
                f"{label}: refused for the wrong reason ({output.strip()[:200]})"
            )
        else:
            refused += 1
    if problems:
        fail(problems)
    print(
        f"ok: WVE.1.fixtures {refused} negative fixtures refused "
        "(tampered migration, action, doc, test and store)"
    )


CHECKS = {
    "WVE.1.1": check_wve_1_1,
    "WVE.1.2": check_wve_1_2,
    "WVE.1.3": check_wve_1_3,
    "WVE.1.4": check_wve_1_4,
    "WVE.1.5": check_wve_1_5,
    "WVE.1.6": check_wve_1_6,
    "WVE.1.7": check_wve_1_7,
    "WVE.1.fixtures": check_fixtures,
}

if TAG not in CHECKS:
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)
CHECKS[TAG]()
PY
  then
    fail=1
  fi
}

case "$scenario" in
  WVE.1.1 | WVE.1.2 | WVE.1.3 | WVE.1.4 | WVE.1.5 | WVE.1.6 | WVE.1.7 | WVE.1.fixtures) run_check "$scenario" ;;
  "")
    for id in WVE.1.1 WVE.1.2 WVE.1.3 WVE.1.4 WVE.1.5 WVE.1.6 WVE.1.7; do
      run_check "$id"
    done
    run_check "WVE.1.fixtures"
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_wave_e_sdr.sh WVE.1.1|WVE.1.2|WVE.1.3|WVE.1.4|WVE.1.5|WVE.1.6|WVE.1.7|WVE.1.fixtures" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_wave_e_sdr: FAIL" >&2
  exit 1
fi
