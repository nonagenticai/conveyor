#!/usr/bin/env bash
# WP-M4 — C2 demand-generation sequences local build-out (newsletter/nurture sequences).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_demand_sequences.sh SEQ.1
#   bash scripts/ci/tests/merqi_demand_sequences.sh SEQ.2
#   bash scripts/ci/tests/merqi_demand_sequences.sh SEQ.3
#   bash scripts/ci/tests/merqi_demand_sequences.sh SEQ.4
#   bash scripts/ci/tests/merqi_demand_sequences.sh         # runs all four scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: SEQ.<n> ...` / `FAIL: SEQ.<n> ...` line and exits non-zero on
# failure; unknown scenario exits 2. Negative fixtures mutate the real file contents in-memory
# only and require each tampered migration/store/action/test/doc fixture to be refused.
#
# @verify=SEQ.1 migration 0254 defines the four tenant-scoped demand-sequence tables
#                 (demand_sequence, demand_sequence_step, demand_sequence_enrollment,
#                 demand_sequence_step_execution) with ENABLE+FORCE RLS, one tenant_isolation
#                 policy each, tenant-composite FKs, cap and shape CHECKs, and is expand-only;
#                 every store query binds tenant_id and the test binds SEQ.1.
# @verify=SEQ.2 sequence.rs declares sequence.create/get/list/add_step/enroll/run_step/status;
#                 enrollment and run_step name the shared consent check (lead_consent_required;
#                 source text only, its effect is proven by the tests in CONSENT_TESTS) and
#                 run_step checks email_suppression (recipient_suppressed) before dispatching
#                 through the existing action seam (invoke_with_build, depth+1, email.send or a
#                 registered action), enforces named caps and delays, records refused outcomes
#                 and keeps tenant isolation; the test binds the happy and negative paths.
# @verify=SEQ.3 the M4.2 acceptance record campaign-run.md and the local build note
#                 demand-sequences.md describe the local demand-sequence build with a BDD user
#                 story, Gherkin @verify=SEQ.1..SEQ.4 scenarios, INVEST DoR and per-scenario DoD
#                 while every live clause stays live-pending and no live run is claimed.
# @verify=SEQ.4 negative fixtures tamper with the migration, store, action, test and acceptance
#                 doc contents in memory and require the harness to refuse each tamper for the
#                 expected reason.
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
import re
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
TAG = sys.argv[2]

MIGRATION = "migrations/0254_demand_sequences.sql"
STORE_SRC = "crates/store/src/sequence.rs"
ACTIONS_SRC = "crates/actions/src/sequence.rs"
TEST_SRC = "crates/actions/tests/sequences.rs"
# The behaviour tests of the contact check; a run of them, not this script, is the evidence.
CONSENT_TESTS = (
    "seq_2_unconsented_enrollment_and_withdrawn_consent_are_refused",
    "a_withdrawal_or_new_address_on_the_card_wins_over_the_typed_lead",
    "a_no_in_the_lead_row_or_the_latest_qualification_alone_is_enough",
)
DOC = "docs/plans/merqi/M4/acceptance/campaign-run.md"
NOTE = "docs/plans/merqi/M4/demand-sequences.md"
HARNESS = "scripts/ci/tests/merqi_demand_sequences.sh"

TABLES = [
    "demand_sequence",
    "demand_sequence_step",
    "demand_sequence_enrollment",
    "demand_sequence_step_execution",
]
ACTIONS = [
    "sequence.create",
    "sequence.get",
    "sequence.list",
    "sequence.add_step",
    "sequence.enroll",
    "sequence.run_step",
    "sequence.status",
]

FORBIDDEN_LIVE_PATTERNS = [
    (re.compile(r"(?i)live[_ ]?(?:status|run|acceptance)\s*[:=]\s*(?:done|complete|completed|passed|green|achieved)\b"),
     "live status claimed done"),
    (re.compile(r"(?i)\bclaimed\s*[:=]\s*true\b"), "live claimed true"),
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


def rls_problems(problems, migration, table):
    patterns = [
        ("ENABLE ROW LEVEL SECURITY", rf"ALTER TABLE {re.escape(table)}\s+ENABLE ROW LEVEL SECURITY;"),
        ("FORCE ROW LEVEL SECURITY", rf"ALTER TABLE {re.escape(table)}\s+FORCE ROW LEVEL SECURITY;"),
        ("tenant_isolation policy", rf"CREATE POLICY tenant_isolation ON {re.escape(table)} FOR ALL\s+USING \(tenant_id = app_current_tenant\(\)\)\s+WITH CHECK \(tenant_id = app_current_tenant\(\)\);"),
    ]
    for label, pattern in patterns:
        require_regex(problems, migration, pattern, MIGRATION, f"{table} {label}")


def check_seq_1():
    problems = []
    migration = read(MIGRATION)
    store = read(STORE_SRC)
    test = read(TEST_SRC)

    for table in TABLES:
        require(problems, migration, f"CREATE TABLE {table}", MIGRATION)
        rls_problems(problems, migration, table)
    enable_count = len(re.findall(r"ENABLE ROW LEVEL SECURITY;", migration))
    force_count = len(re.findall(r"FORCE ROW LEVEL SECURITY;", migration))
    policy_count = len(re.findall(r"CREATE POLICY tenant_isolation ON ", migration))
    if enable_count != len(TABLES):
        problems.append(f"{MIGRATION} must ENABLE RLS on exactly {len(TABLES)} tables (found {enable_count})")
    if force_count != len(TABLES):
        problems.append(f"{MIGRATION} must FORCE RLS on exactly {len(TABLES)} tables (found {force_count})")
    if policy_count != len(TABLES):
        problems.append(f"{MIGRATION} must define exactly {len(TABLES)} tenant_isolation policies (found {policy_count})")

    for needle in (
        "CONSTRAINT demand_sequence_tenant_id_key UNIQUE (tenant_id, id)",
        "CONSTRAINT demand_sequence_step_tenant_id_key UNIQUE (tenant_id, id)",
        "CONSTRAINT demand_sequence_enrollment_tenant_id_key UNIQUE (tenant_id, id)",
        "CONSTRAINT demand_sequence_step_execution_tenant_id_key UNIQUE (tenant_id, id)",
        "FOREIGN KEY (tenant_id, sequence_id)",
        "FOREIGN KEY (tenant_id, enrollment_id)",
        "FOREIGN KEY (tenant_id, step_id)",
        "max_steps                integer NOT NULL DEFAULT 10",
        "max_sends_per_enrollment integer NOT NULL DEFAULT 3",
        "max_sends_per_day        integer NOT NULL DEFAULT 100",
        "min_hours_between_steps  integer NOT NULL DEFAULT 0",
        "CHECK (max_steps BETWEEN 1 AND 50)",
        "CHECK (max_sends_per_enrollment BETWEEN 1 AND 50)",
        "CHECK (max_sends_per_day BETWEEN 1 AND 100000)",
        "CHECK (min_hours_between_steps BETWEEN 0 AND 8760)",
        "step_kind          text NOT NULL CHECK (step_kind IN ('email', 'action'))",
        "CONSTRAINT demand_sequence_step_shape CHECK",
        "email              text NOT NULL",
        "CHECK (email <> '' AND email = lower(email))",
        "state              text NOT NULL DEFAULT 'active'",
        "outcome              text NOT NULL",
        "CHECK (outcome IN ('succeeded', 'refused', 'failed'))",
        "CONSTRAINT demand_sequence_step_execution_outcome_code_shape CHECK",
        "ON DELETE CASCADE",
    ):
        require(problems, migration, needle, MIGRATION)

    for table in TABLES:
        if not re.search(rf"(?:FROM|UPDATE) {table}\b[\s\S]{{0,300}}WHERE tenant_id = \$1", store):
            problems.append(f"{STORE_SRC} has no tenant-bound query against {table}")
        require(problems, store, table, STORE_SRC)
    for needle in (
        "pub async fn insert_sequence_tx",
        "pub async fn get_sequence_tx",
        "pub async fn list_sequences_tx",
        "pub async fn insert_sequence_step_tx",
        "pub async fn list_sequence_steps_tx",
        "pub async fn insert_sequence_enrollment_tx",
        "pub async fn advance_enrollment_tx",
        "pub async fn insert_step_execution_tx",
        "pub async fn find_email_template_tx",
        "pub async fn lock_enrollment_tx",
    ):
        require(problems, store, needle, STORE_SRC)

    # Expand-only: the only ALTER TABLE statements target the four new tables.
    for line in migration.splitlines():
        stripped = line.strip()
        if stripped.startswith("ALTER TABLE "):
            table = stripped.split()[2]
            if table not in TABLES:
                problems.append(f"{MIGRATION} alters existing table {table}")

    require(problems, test, "@verify=SEQ.1", TEST_SRC)
    require(problems, test, "FORCE RLS hides", TEST_SRC)
    for table in TABLES:
        require(problems, test, table, TEST_SRC)
    if problems:
        fail(problems)
    print(
        "ok: SEQ.1 migration 0254 defines the four tenant-scoped demand-sequence tables with "
        "ENABLE+FORCE RLS, tenant_composite FKs, cap/shape CHECKs and expand-only shape; every "
        "store query binds tenant_id and the test binds @verify=SEQ.1"
    )


def check_seq_2():
    problems = []
    actions = read(ACTIONS_SRC)
    store = read(STORE_SRC)
    migration = read(MIGRATION)
    test = read(TEST_SRC)

    for name in ACTIONS:
        require(problems, actions, f'name = "{name}"', ACTIONS_SRC)
    require(problems, actions, "effect = \"send\"", ACTIONS_SRC)
    require(problems, actions, 'scopes = ["cards:write", "messages:write"]', ACTIONS_SRC)
    for code in (
        "lead_consent_required",
        "recipient_suppressed",
        "sequence_max_steps_exceeded",
        "sequence_enrollment_send_cap",
        "sequence_daily_send_cap",
        "sequence_step_frequency_cap",
        "sequence_step_delay_pending",
        "sequence_no_pending_step",
        "sequence_enrollment_not_active",
        "sequence_not_active",
        "sequence_name_conflict",
        "sequence_already_enrolled",
        "sequence_step_position_taken",
        "sequence_archived",
        "sequence_status_transition_refused",
        "action_unknown",
        "action_not_allowed",
        "email_template_missing",
        "email_template_invalid",
        "not_a_lead",
        "lead_email_required",
    ):
        require(problems, actions, code, ACTIONS_SRC)

    # This reads source text only: the shared contact check queries the card, the lead row and the
    # latest qualification. It does not prove that a "no" found there counts, or that run_step
    # acts on the answer. The tests named in CONSENT_TESTS prove that, and they must exist (#4769).
    for needle in CONSENT_TESTS:
        require(problems, test, f"async fn {needle}(", TEST_SRC)
    require_regex(
        problems,
        read("crates/store/src/lead_handover.rs"),
        r"pub async fn lead_contact_tx\((?:(?!\n}\n).)*lead_facts_tx\(&mut \*conn"
        r"(?:(?!\n}\n).)*FROM lead\n(?:(?!\n}\n).)*NOT consent_to_contact"
        r"(?:(?!\n}\n).)*FROM lead_qualification\n",
        "crates/store/src/lead_handover.rs",
        "lead_contact_tx reading the card, the lead row and the latest qualification",
    )
    for needle in (
        "store::sequence::find_email_template_tx",
        "store::sequence::insert_step_execution_tx",
        "store::sequence::lock_enrollment_tx",
        "store::sequence::get_lead_for_enrollment_tx",
        "store::lead_handover::lead_contact_tx",
        "store::lead_handover::is_suppressed_tx",
        "store::campaign::get_lead_by_card_tx",
        "normalize_address",
        "crate::invoke::invoke_with_build",
        "crate::registry::registry()",
        "depth: ctx.depth.saturating_add(1)",
        '"email.send".to_owned()',
        "record_refusal_outcome",
        'outcome: "refused"',
        "outcome_code: Some(outcome_code)",
        'ActionError::resource_not_found("such sequence")',
        'ActionError::resource_not_found("such enrollment")',
    ):
        require(problems, actions, needle, ACTIONS_SRC)

    for needle in (
        "pub async fn find_email_template_tx",
        "meta->>'kind' = 'email_template'",
        "meta->>'key' = $2",
        "pg_advisory_xact_lock(hashtextextended($1, 0))",
        "count_recent_succeeded_executions_tx",
        "outcome = 'succeeded'",
    ):
        require(problems, store, needle, STORE_SRC)

    require(problems, migration, "FOREIGN KEY (lead_id) REFERENCES lead (id)", MIGRATION)
    require(problems, migration, "CONSTRAINT demand_sequence_enrollment_tenant_sequence_card_key", MIGRATION)

    require(problems, test, "@verify=SEQ.2", TEST_SRC)
    for needle in (
        "seq_1_demand_sequence_tables_are_tenant_isolated_under_force_rls",
        "seq_2_sequence_creates_adds_steps_enrolls_and_runs_email_and_action_steps",
        "seq_2_unconsented_enrollment_and_withdrawn_consent_are_refused",
        "seq_2_suppressed_email_is_refused_recorded_and_never_sent",
        "seq_2_caps_delay_and_unknown_ids_are_refused_with_named_codes",
        "seq_2_enroll_accepts_a_lead_row_and_refuses_a_duplicate_card",
        "lead_consent_required",
        "recipient_suppressed",
        "sequence_max_steps_exceeded",
        "sequence_enrollment_send_cap",
        "sequence_daily_send_cap",
        "sequence_step_frequency_cap",
        "sequence_step_delay_pending",
        "sequence_already_enrolled",
        "action_unknown",
        "sequence_enrollment_not_active",
        "email_send",
        "one Graph sendMail call",
    ):
        require(problems, test, needle, TEST_SRC)

    if problems:
        fail(problems)
    print(
        "ok: SEQ.2 the seven sequence actions name the shared consent check and its refusal (source "
        "text only; the behaviour tests in sequences.rs prove the effect), check "
        "email_suppression before dispatching through invoke_with_build (email.send or a "
        "registered action at depth+1), refuse named caps/delays and unknown/cross-tenant ids, "
        "record refused step outcomes, and the test binds the happy and negative paths"
    )


def check_seq_3():
    problems = []
    doc = read(DOC)
    note = read(NOTE)
    read(MIGRATION)
    read(STORE_SRC)
    read(ACTIONS_SRC)
    read(TEST_SRC)
    read(HARNESS)

    for pattern, label in FORBIDDEN_LIVE_PATTERNS:
        if pattern.search(doc):
            problems.append(f"{DOC} carries a forbidden live claim ({label})")

    for marker in (
        "Local implementation — demand sequences (WP-M4)",
        "## BDD delivery item",
        "As a marketing operator",
        "I want ",
        "so that ",
        "Feature: demand-generation sequences",
        "@verify=SEQ.1",
        "@verify=SEQ.2",
        "@verify=SEQ.3",
        "@verify=SEQ.4",
        "| Independent |",
        "| Negotiable |",
        "| Valuable |",
        "| Estimable |",
        "| Small |",
        "| Testable |",
        "Definition of Done",
        "live-pending",
        "No live engagement is claimed",
        "merged in PR #3449",
        "deployed 2026-12-25",
    ):
        require(problems, doc, marker, DOC)
    lower_doc = doc.lower()
    if "runtime verdict is from pr #3449 ci" not in lower_doc or "deployed 2026-12-25" not in lower_doc:
        problems.append(f"{DOC} lacks the PR #3449 CI runtime-verdict / deployed honesty marker")
    if "pr #3449 ci" not in note.lower() or "deployed 2026-12-25" not in note.lower():
        problems.append(f"{NOTE} lacks the PR #3449 CI / deployed honesty marker")

    for rel in (
        MIGRATION,
        STORE_SRC,
        ACTIONS_SRC,
        TEST_SRC,
        HARNESS,
        NOTE,
    ):
        require(problems, doc, rel, DOC)
    for table in TABLES:
        require(problems, doc, table, DOC)
    for name in ACTIONS:
        require(problems, doc, name, DOC)
    for code in (
        "lead_consent_required",
        "recipient_suppressed",
        "sequence_max_steps_exceeded",
        "sequence_enrollment_send_cap",
        "sequence_daily_send_cap",
        "sequence_step_frequency_cap",
        "sequence_step_delay_pending",
    ):
        require(problems, doc, code, DOC)

    frontmatter = ""
    if note.startswith("---\n"):
        end = note.find("\n---\n", 4)
        if end >= 0:
            frontmatter = note[4:end]
    fm_lines = [line.strip() for line in frontmatter.splitlines()]
    if "live_status: live-pending" not in fm_lines:
        problems.append(f"{NOTE} frontmatter must keep live_status: live-pending")
    for needle in ("Non-claims", "no live run", "live-pending", MIGRATION, STORE_SRC, ACTIONS_SRC, TEST_SRC, HARNESS):
        require(problems, note, needle, NOTE)
    for pattern, label in FORBIDDEN_LIVE_PATTERNS:
        if pattern.search(note):
            problems.append(f"{NOTE} carries a forbidden live claim ({label})")

    if problems:
        fail(problems)
    print(
        "ok: SEQ.3 campaign-run.md and demand-sequences.md record the local demand-sequence "
        "build with a BDD story, Gherkin @verify=SEQ.1..SEQ.4 scenarios, INVEST DoR and "
        "per-scenario DoD while every live clause stays live-pending and no live run is claimed"
    )


def check_fixtures():
    import contextlib
    import io

    fixtures = [
        (
            "tampered migration drops FORCE RLS",
            check_seq_1,
            MIGRATION,
            lambda text: text.replace(
                "ALTER TABLE demand_sequence_enrollment FORCE ROW LEVEL SECURITY;", "-- removed"
            ),
            "FORCE ROW LEVEL SECURITY",
        ),
        (
            "tampered migration drops composite enrollment FK",
            check_seq_1,
            MIGRATION,
            lambda text: text.replace(
                "FOREIGN KEY (tenant_id, enrollment_id)", "FOREIGN KEY (enrollment_id)"
            ),
            "FOREIGN KEY (tenant_id, enrollment_id)",
        ),
        (
            "tampered migration alters an existing table",
            check_seq_1,
            MIGRATION,
            lambda text: text + "\nALTER TABLE campaign ADD COLUMN sneaky int;\n",
            "alters existing table campaign",
        ),
        (
            "tampered store drops tenant-bound enrollment query",
            check_seq_1,
            STORE_SRC,
            lambda text: text.replace("WHERE tenant_id = $1", "WHERE true"),
            "tenant-bound query against demand_sequence_enrollment",
        ),
        (
            "tampered action drops consent refusal",
            check_seq_2,
            ACTIONS_SRC,
            lambda text: text.replace("lead_consent_required", "lead_consent_removed"),
            "lead_consent_required",
        ),
        (
            "tampered action drops suppression refusal",
            check_seq_2,
            ACTIONS_SRC,
            lambda text: text.replace("recipient_suppressed", "recipient_blocked"),
            "recipient_suppressed",
        ),
        (
            "tampered action drops invoke_with_build seam",
            check_seq_2,
            ACTIONS_SRC,
            lambda text: text.replace("crate::invoke::invoke_with_build", "crate::invoke::direct"),
            "crate::invoke::invoke_with_build",
        ),
        (
            "tampered test drops SEQ.2 binding",
            check_seq_2,
            TEST_SRC,
            lambda text: text.replace("@verify=SEQ.2", "@verify=SEQ.9"),
            "@verify=SEQ.2",
        ),
        (
            "tampered doc drops the user story",
            check_seq_3,
            DOC,
            lambda text: text.replace("As a marketing operator", "The operator"),
            "As a marketing operator",
        ),
        (
            "tampered doc claims live done",
            check_seq_3,
            DOC,
            lambda text: text.replace("Status: acceptance", "status: complete", 1),
            "forbidden live claim",
        ),
        (
            "tampered doc drops live-pending",
            check_seq_3,
            DOC,
            lambda text: text.replace("live-pending", "live-ready"),
            "live-pending",
        ),
        (
            "tampered note drops live_status live-pending",
            check_seq_3,
            NOTE,
            lambda text: text.replace("live_status: live-pending", "live_status: done", 1),
            "live_status: live-pending",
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
            problems.append(f"{label}: refused for the wrong reason ({output.strip()[:220]})")
        else:
            refused += 1
    if problems:
        fail(problems)
    print(
        f"ok: SEQ.4 {refused} negative fixtures refused "
        "(tampered migration, store, action, test, acceptance record and build note)"
    )


CHECKS = {
    "SEQ.1": check_seq_1,
    "SEQ.2": check_seq_2,
    "SEQ.3": check_seq_3,
    "SEQ.4": check_fixtures,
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
  SEQ.1 | SEQ.2 | SEQ.3 | SEQ.4) run_check "$scenario" ;;
  "")
    for id in SEQ.1 SEQ.2 SEQ.3 SEQ.4; do
      run_check "$id"
    done
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_demand_sequences.sh SEQ.1|SEQ.2|SEQ.3|SEQ.4" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_demand_sequences: FAIL" >&2
  exit 1
fi
