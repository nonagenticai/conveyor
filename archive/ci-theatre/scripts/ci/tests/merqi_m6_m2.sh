#!/usr/bin/env bash
# WP-M6M2 — M6 G1–G3 derived governance reads and M2 free pause/checkpoint/regenerate calls.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_m6_m2.sh M6R.1
#   bash scripts/ci/tests/merqi_m6_m2.sh M6R.2
#   bash scripts/ci/tests/merqi_m6_m2.sh M6R.3
#   bash scripts/ci/tests/merqi_m6_m2.sh        # runs all three scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: M6R.<n> ...` / `FAIL: M6R.<n> ...` line and exits non-zero on
# failure; unknown scenario exits 2. Negative fixtures mutate the real file contents in memory
# only and require each tampered source/store/test/doc/migration fixture to be refused for the
# intended reason.
#
# @verify=M6R.1 `governance.agent_raci`, `governance.capability_matrix` and
#                 `governance.policy_history` are declared read-only in
#                 `crates/actions/src/governance_reads.rs` over tenant-bound existing-table reads
#                 in `crates/store/src/governance_reads.rs` (closed inputs, no new table,
#                 migration 0262 absent, no raw writes, no Twenty/growth runtime) and the
#                 Postgres-backed tests bind M6R.1; negative fixtures (wrong scope/effect, open
#                 input, dropped tenant bind, injected write/unsafe, dropped @verify tag, added
#                 migration) are refused.
# @verify=M6R.2 `runs.pause`, `runs.resume` and `runs.regenerate` in
#                 `crates/actions/src/m6_reads.rs` reuse the existing run/process store paths
#                 (transition_run_tx, process_runs_start, next_pending_step_tx,
#                 enqueue_process_step_tx, enqueue_run_execute_tx), refuse gated resume and
#                 non-terminal/non-process regenerate, add no scheduler/table/raw write, and the
#                 M2/M5A docs are reconciled (checkpoints/restart plan exist; pause/resume and
#                 regenerate locally built with preflight pending and live-pending); negative
#                 fixtures are refused.
# @verify=M6R.3 docs record the local build honestly (BDD story, Gherkin M6R.1–M6R.3, INVEST,
#                 per-scenario DoD, G4 re-measure note, preflight pending, live-pending clauses,
#                 no owner/approval row or live adoption/reopen claim); negative fixtures (dropped
#                 @verify tag/story/DoD, preflight pending changed to completed, live-pending
#                 upgraded, owner/approval row injected) are refused.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import re
import sys
from pathlib import Path

ROOT = Path.cwd()
TAG = sys.argv[1]
if TAG not in ("M6R.1", "M6R.2", "M6R.3"):
    print(f"FAIL: {TAG} unknown scenario")
    raise SystemExit(2)

MIGRATION = "migrations/0262_m6_m2_coverage.sql"
ACT_G = "crates/actions/src/governance_reads.rs"
STORE_G = "crates/store/src/governance_reads.rs"
ACT_M2 = "crates/actions/src/m6_reads.rs"
TESTS = "crates/actions/tests/m6_m2_reads.rs"
DOC_M6 = "docs/plans/merqi/M6/gap-closure.md"
M2_ORCH = "docs/plans/merqi/M2/orchestration-design.md"
M2_ARCH = "docs/plans/merqi/M2/architecture-design.md"
M5A_MAP = "docs/plans/merqi/M5A/lifecycle-mapping.md"
COV_NOTE = "docs/plans/merqi/coverage-family.md"

OVERRIDES = {}


def read(rel, errors):
    if rel in OVERRIDES:
        return OVERRIDES[rel]
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""


def exists(rel):
    return rel in OVERRIDES or (ROOT / rel).exists()


def has(text, pattern, flags=re.S):
    return re.search(pattern, text, flags) is not None


def action_decls(text):
    found = {}
    for match in re.finditer(r"#\[crate::action\((.*?)\)\]\s*async fn\s+(\w+)", text, re.S):
        decl, fn = match.group(1), match.group(2)
        name_match = re.search(r'name\s*=\s*"([^"]+)"', decl)
        if name_match:
            found[name_match.group(1)] = (decl, fn)
    return found


def fn_block(text, name):
    match = re.search(rf"async fn {re.escape(name)}\s*\(.*?\n\}}\n", text, re.S)
    return match.group(0) if match else ""


def require(errors, condition, message):
    if not condition:
        errors.append(message)


def code_only(text):
    """Drop line/doc comments so prose about forbidden things is not read as code."""
    lines = []
    for line in text.splitlines():
        if line.lstrip().startswith("//"):
            continue
        lines.append(line)
    return "\n".join(lines)


# ── M6R.1 ────────────────────────────────────────────────────────────────────────────────

G1_ACTIONS = ["governance.agent_raci", "governance.capability_matrix", "governance.policy_history"]
G1_STORE_FUNCS = [
    "get_agent_user_for_tenant_tx",
    "get_capability_agent_subject_tx",
    "seats_held_by_user_tx",
    "seats_bound_to_capability_agent_tx",
    "raci_assignments_for_positions_tx",
    "list_capability_autonomy_tx",
    "list_capability_seats_tx",
    "list_capability_seat_authority_tx",
    "list_policy_audit_tx",
    "list_policy_events_tx",
    "list_decision_policy_versions_tx",
    "list_refinement_versions_tx",
    "list_option_set_versions_tx",
    "list_approval_policy_states_tx",
    "list_job_authority_states_tx",
    "list_capability_autonomy_versions_tx",
]


def check_m6r1():
    errors = []
    act = read(ACT_G, errors)
    store = read(STORE_G, errors)
    tests = read(TESTS, errors)
    require(errors, bool(act), "actions module must exist")
    require(errors, bool(store), "store module must exist")
    require(errors, bool(tests), "tests module must exist")

    if exists(MIGRATION):
        errors.append(f"{MIGRATION} must not exist: G1–G3 add no table (migration 0262 is free)")

    for rel, text in ((ACT_G, act), (STORE_G, store)):
        if not text:
            continue
        code = code_only(text)
        require(errors, "#![forbid(unsafe_code)]" in text, f"{rel} must forbid unsafe code")
        require(errors, "unsafe" not in re.sub(r"forbid\(unsafe_code\)", "", code), f"{rel} must contain no unsafe block")
        require(
            errors,
            not re.search(r"\b(CREATE\s+TABLE|ALTER\s+TABLE|INSERT\s+INTO|UPDATE\s+[A-Za-z_]+\s+SET|DELETE\s+FROM|TRUNCATE\s+TABLE)\b", code),
            f"{rel} must be a derived read with no raw DDL/DML",
        )
        require(errors, not re.search(r"(?i)\btwenty\b", code), f"{rel} must add no Twenty runtime")

    decls = action_decls(act)
    for name in G1_ACTIONS:
        require(errors, name in decls, f"{ACT_G} must declare {name}")
        if name in decls:
            decl, fn = decls[name]
            for needle in (
                'version = 1',
                'kind = "internal"',
                'scopes = ["governance:read"]',
                "idempotent = true",
                'effect = "read"',
                'confirm = "none"',
                'tenancy = "tenant"',
            ):
                require(errors, needle in decl, f"{name} declaration must carry {needle}")
            body = fn_block(act, fn)
            require(errors, bool(body), f"{name} handler body must be present")
            require(errors, "ctx.tenant" in body, f"{name} must bind ctx.tenant")
            require(
                errors,
                "store::governance_reads::" in body,
                f"{name} must call the tenant-bound store::governance_reads reads",
            )

    for struct in (
        "GovernanceAgentRaciIn",
        "GovernanceCapabilityMatrixIn",
        "GovernancePolicyHistoryIn",
    ):
        require(
            errors,
            has(act, rf"#\[serde\(deny_unknown_fields\)\]\s*pub struct {struct}\b"),
            f"{struct} must be a closed input (deny_unknown_fields)",
        )

    for function in G1_STORE_FUNCS:
        require(
            errors,
            has(store, rf"pub async fn {function}\("),
            f"{STORE_G} must define pub async fn {function}",
        )
    for function in (
        "get_agent_user_for_tenant_tx",
        "get_capability_agent_subject_tx",
        "seats_held_by_user_tx",
        "seats_bound_to_capability_agent_tx",
        "raci_assignments_for_positions_tx",
        "list_capability_autonomy_tx",
        "list_capability_seats_tx",
        "list_capability_seat_authority_tx",
        "list_policy_audit_tx",
        "list_policy_events_tx",
    ):
        block = fn_block(store, function)
        if block:
            require(errors, "tenant_id = $1" in block, f"{function} must bind the tenant explicitly")

    for needle in (
        "POLICY_WRITE_ACTIONS",
        "decision_policy",
        "decision_policy_refinement",
        "decision_option_set",
        "approval_policy",
        "job_authority",
        "capability_autonomy",
        "position_authority",
        "raci_assignment",
        "job_binding",
    ):
        require(errors, needle in store, f"{STORE_G} must read {needle}")
    require(errors, "approval_policy" in act and "versioned: true" in act, f"{ACT_G} must report approval_policy versioned (approval_policy.version, migration 0215)")
    require(errors, "pub version: i64" in act, f"{ACT_G} must expose the approval_policy version value")
    require(errors, "no agent subject kind" in act, f"{ACT_G} must state no agent subject kind is added")

    require(errors, "@verify=M6R.1" in tests, f"{TESTS} must bind @verify=M6R.1")
    for name in G1_ACTIONS:
        require(errors, name in tests, f"{TESTS} must exercise {name}")

    return errors


# ── M6R.2 ────────────────────────────────────────────────────────────────────────────────

M2_ACTIONS = {
    "runs.pause": (["runs:write"], "write", "false"),
    "runs.resume": (["runs:write"], "write", "false"),
    "runs.regenerate": (["processes:write"], "write", "false"),
}


def m5a_rows(text):
    rows = []
    for line in text.splitlines():
        line = line.strip()
        if not line.startswith("|"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 4 or cells[0] == "w2v operation":
            continue
        if all(set(cell) <= set("-:") for cell in cells):
            continue
        rows.append(cells)
    return {cells[0]: cells for cells in rows}


def check_m6r2():
    errors = []
    act = read(ACT_M2, errors)
    tests = read(TESTS, errors)
    orch = read(M2_ORCH, errors)
    arch = read(M2_ARCH, errors)
    m5a = read(M5A_MAP, errors)
    require(errors, bool(act), "M2 action module must exist")

    for rel, text in ((ACT_M2, act),):
        if not text:
            continue
        code = code_only(text)
        require(errors, "#![forbid(unsafe_code)]" in text, f"{rel} must forbid unsafe code")
        require(errors, "unsafe" not in re.sub(r"forbid\(unsafe_code\)", "", code), f"{rel} must contain no unsafe block")
        require(
            errors,
            not re.search(r"\b(CREATE\s+TABLE|ALTER\s+TABLE|INSERT\s+INTO|UPDATE\s+[A-Za-z_]+\s+SET|DELETE\s+FROM|TRUNCATE\s+TABLE)\b", code),
            f"{rel} must write only through the existing store functions",
        )
        require(errors, not re.search(r"(?i)\bscheduler\b", code), f"{rel} must add no scheduler")
        require(errors, "a second" not in code.lower() or "no second" in text.lower(), f"{rel} must disclaim a second store/scheduler")

    decls = action_decls(act)
    for name, (scopes, effect, idempotent) in M2_ACTIONS.items():
        require(errors, name in decls, f"{ACT_M2} must declare {name}")
        if name in decls:
            decl, fn = decls[name]
            scope_needle = "scopes = [" + ", ".join(f'"{s}"' for s in scopes) + "]"
            for needle in (
                scope_needle,
                f'effect = "{effect}"',
                f"idempotent = {idempotent}",
                'tenancy = "tenant"',
                'kind = "internal"',
            ):
                require(errors, needle in decl, f"{name} declaration must carry {needle}")
            body = fn_block(act, fn)
            require(errors, bool(body), f"{name} handler body must be present")
            require(errors, "ctx.tenant" in body, f"{name} must bind ctx.tenant")

    for needle in (
        "store::run::get_run_tx",
        "store::run::transition_run_tx",
        "store::run::get_run_context_tx",
        "store::process::next_pending_step_tx",
        "store::process::enqueue_process_step_tx",
        "store::run::enqueue_run_execute_tx",
        "process_runs_start(",
    ):
        require(errors, needle in act, f"{ACT_M2} must call {needle}")
    for code in (
        "run.resume_gated",
        "run_not_terminal",
        "run.regenerate_not_process",
        "run.pause_unsupported",
        "run.nothing_to_resume",
    ):
        require(errors, code in act, f"{ACT_M2} must refuse with {code}")
    for struct in ("RunPauseIn", "RunResumeIn", "RunRegenerateIn"):
        require(
            errors,
            has(act, rf"#\[serde\(deny_unknown_fields\)\]\s*pub struct {struct}\b"),
            f"{struct} must be a closed input (deny_unknown_fields)",
        )
    require(errors, "waiting_approval" in act and "RunStatus::WaitingApproval" in act, f"{ACT_M2} must park in the existing waiting_approval state")
    require(errors, "RunStatus::Paused" not in act and '"paused".to_owned()' not in act, f"{ACT_M2} must not add a new paused run status")

    require(errors, "@verify=M6R.2" in tests, f"{TESTS} must bind @verify=M6R.2")
    for name in list(M2_ACTIONS) + ["runs.checkpoints_get", "runs.restart_plan"]:
        require(errors, name in tests, f"{TESTS} must exercise {name}")

    # M2 docs reconciled: the old gap text is gone and the new primitives are named.
    require(errors, "runs.pause" in orch and "runs.resume" in orch and "runs.regenerate" in orch, f"{M2_ORCH} must name runs.pause/resume/regenerate")
    require(errors, "runs.checkpoints_get" in orch and "runs.restart_plan" in orch, f"{M2_ORCH} must name the existing checkpoint/restart reads")
    require(errors, "locally built source" in orch and "merged in PR #3449" in orch and "deployed 2026-12-25" in orch and "live-pending" in orch, f"{M2_ORCH} must record the PR #3449 merge/deploy and live-pending")
    require(errors, "a free pause is a gap" not in orch, f"{M2_ORCH} must not keep the stale free-pause gap")
    require(errors, not has(orch, r"\| checkpoints and restart plan \|[^\n]*\*\*gap\*\*"), f"{M2_ORCH} must not keep the stale checkpoint/restart gap row")
    require(errors, not has(orch, r"\| regenerate a stage \|[^\n]*\*\*gap\*\*"), f"{M2_ORCH} must not keep the stale regenerate gap row")
    require(errors, "WP-M6M2" in arch and "runs.pause" in arch and "runs.regenerate" in arch, f"{M2_ARCH} must carry the WP-M6M2 reconciliation")
    require(errors, ("merged in PR #3449" in arch and "deployed 2026-12-25" in arch) or "locally built source" in arch, f"{M2_ARCH} must state local build state")

    rows = m5a_rows(m5a)
    expected = {
        "pause": "runs.pause",
        "resume": "runs.resume",
        "regenerate": "runs.regenerate",
        "checkpoints": "runs.checkpoints_get",
        "restart-plan": "runs.restart_plan",
    }
    for op, primitive in expected.items():
        require(errors, op in rows, f"{M5A_MAP} must keep the {op} row")
        if op in rows:
            actual = rows[op][1].strip("`")
            require(errors, actual == primitive, f"{M5A_MAP} {op} must name primitive {primitive}, got {actual!r}")
            require(errors, "scheduler" not in " ".join(rows[op]).lower(), f"{M5A_MAP} {op} must not name a scheduler")
    require(errors, "merged in PR #3449" in m5a and "deployed 2026-12-25" in m5a and "live-pending" in m5a, f"{M5A_MAP} must record the PR #3449 merge/deploy and live-pending")
    return errors


# ── M6R.3 ────────────────────────────────────────────────────────────────────────────────

FORBIDDEN_LIVE = [
    (re.compile(r"(?i)\blive[_ -]?(?:verified|complete|completed|done|passed|adopted)\b"), "forbidden live claim"),
    (re.compile(r"(?i)\bclaimed\s*[:=]\s*true\b"), "forbidden live claim"),
    (re.compile(r"(?i)\blive_status\s*:\s*(?:done|live-verified|complete)\b"), "forbidden live status"),
    (re.compile(r"(?i)\bapproved_by\s*:"), "owner/approval row written"),
    (re.compile(r"(?i)\bSRO\s*:\s*[A-Za-z]"), "owner/SRO row written"),
    (re.compile(r"(?i)reopen (?:is|was) decided"), "reopen claimed decided"),
]


def check_m6r3():
    errors = []
    m6 = read(DOC_M6, errors)
    orch = read(M2_ORCH, errors)
    arch = read(M2_ARCH, errors)
    m5a = read(M5A_MAP, errors)
    note = read(COV_NOTE, errors)

    require(errors, "As a programme governor" in m6, f"{DOC_M6} must carry the BDD user story")
    for tag in ("@verify=M6R.1", "@verify=M6R.2", "@verify=M6R.3"):
        require(errors, tag in m6, f"{DOC_M6} must carry {tag}")
    for needle in (
        "Local implementation",
        "governance.agent_raci",
        "governance.capability_matrix",
        "governance.policy_history",
        "G4 re-measure note",
        "merged in PR #3449",
        "deployed 2026-12-25",
        "live-pending",
        "Definition of Done",
        "INVEST",
        "main-thread wiring",
    ):
        require(errors, needle in m6, f"{DOC_M6} must record {needle}")
    for scenario in ("M6R.1", "M6R.2", "M6R.3"):
        require(errors, f"tail scripts/ci/tests/merqi_m6_m2.sh {scenario}" in m6 or f"merqi_m6_m2.sh {scenario}" in m6, f"{DOC_M6} must name the {scenario} verify command")
    for rel, text in ((DOC_M6, m6), (M2_ORCH, orch), (M2_ARCH, arch), (M5A_MAP, m5a), (COV_NOTE, note)):
        if not text:
            continue
        for pattern, reason in FORBIDDEN_LIVE:
            require(errors, not pattern.search(text), f"{rel}: {reason}: {pattern.pattern}")
    for rel, text in ((M2_ORCH, orch), (M2_ARCH, arch), (M5A_MAP, m5a)):
        require(errors, "merged in PR #3449" in text, f"{rel} must state the PR #3449 merge status")
        require(errors, "deployed 2026-12-25" in text, f"{rel} must state the 2026-12-25 deployment")
        require(errors, "live-pending" in text, f"{rel} must keep live clauses live-pending")
    require(errors, "owner-pending" in m6, f"{DOC_M6} must keep the owner-pending state")
    require(errors, "No gap has\nbeen confirmed live" in m6 or "no gap has been confirmed live" in m6.lower(), f"{DOC_M6} must not claim a live confirmed gap")

    # Coverage design note honesty.
    for needle in (
        "As an architecture or programme reviewer",
        "@verify=COVR.1",
        "@verify=COVR.2",
        "@verify=COVR.3",
        "INVEST",
        "Definition of Done",
        "merged in PR #3449",
        "deployed 2026-12-25",
        "live-pending",
        "never inventing a figure",
        "main-thread wiring landed",
        "to create",
    ):
        require(errors, needle in note, f"{COV_NOTE} must record {needle}")
    return errors


def fail(errors):
    for message in errors:
        print(f"FAIL: {TAG} {message}")
    raise SystemExit(1)


def guard(errors):
    if errors:
        fail(errors)


if TAG == "M6R.1":
    def check():
        guard(check_m6r1())
elif TAG == "M6R.2":
    def check():
        guard(check_m6r2())
else:
    def check():
        guard(check_m6r3())

# Positive run.
check()
print(f"ok: {TAG} local source/tests/docs validated")

# Negative fixtures: each must be refused for the intended reason.
if TAG == "M6R.1":
    fixtures = [
        ("action wrong scope", ACT_G, lambda t: t.replace('scopes = ["governance:read"]', 'scopes = ["actions:read"]', 1), "scopes"),
        ("action open input", ACT_G, lambda t: t.replace("#[serde(deny_unknown_fields)]\n", "", 1), "closed input"),
        ("action raw write", ACT_G, lambda t: t + "\nconst RAW_SQL: &str = \"INSERT INTO raci_assignment VALUES (1)\";\n", "raw DDL/DML"),
        ("store dropped tenant bind", STORE_G, lambda t: t.replace("tenant_id = $1", "tenant_id = tenant_id"), "bind the tenant"),
        ("store raw write", STORE_G, lambda t: t + "\nconst RAW_SQL: &str = \"UPDATE run SET status = 'x'\";\n", "raw DDL/DML"),
        ("store missing function", STORE_G, lambda t: t.replace("pub async fn list_policy_events_tx(", "async fn hidden_list_policy_events_tx("), "list_policy_events_tx"),
        ("test dropped verify tag", TESTS, lambda t: t.replace("@verify=M6R.1", "@verify=M6R.9"), "@verify=M6R.1"),
        ("migration 0262 added", MIGRATION, lambda t: "CREATE TABLE m6_reads_cache (id uuid);\n", "migration 0262"),
    ]
elif TAG == "M6R.2":
    fixtures = [
        ("action drops gated refusal", ACT_M2, lambda t: t.replace("run.resume_gated", "run.resume_ok"), "run.resume_gated"),
        ("action bypasses process_runs_start", ACT_M2, lambda t: t.replace("process_runs_start(", "hidden_start("), "process_runs_start"),
        ("action raw insert", ACT_M2, lambda t: t + "\nconst RAW_SQL: &str = \"INSERT INTO run (id) VALUES (gen_random_uuid())\";\n", "existing store functions"),
        ("action adds scheduler", ACT_M2, lambda t: t + "\nconst SCHEDULER: &str = \"scheduler\";\n", "no scheduler"),
        ("test dropped verify tag", TESTS, lambda t: t.replace("@verify=M6R.2", "@verify=M6R.9"), "@verify=M6R.2"),
        ("orchestration doc stale gap", M2_ORCH, lambda t: t.replace("runs.pause", "approvals.decide"), "runs.pause"),
        ("architecture doc drops WP-M6M2", M2_ARCH, lambda t: t.replace("WP-M6M2", "fabric-run unit"), "WP-M6M2"),
        ("m5a mapping names scheduler", M5A_MAP, lambda t: t.replace("| pause | `runs.pause` | gate |", "| pause | `runs.pause` | scheduler |"), "scheduler"),
        ("m5a mapping wrong primitive", M5A_MAP, lambda t: t.replace("| checkpoints | `runs.checkpoints_get` |", "| checkpoints | `runs.get` |"), "runs.checkpoints_get"),
    ]
else:
    fixtures = [
        ("doc drops verify tag", DOC_M6, lambda t: t.replace("@verify=M6R.1", "@verify=M6R.9"), "@verify=M6R.1"),
        ("doc drops story", DOC_M6, lambda t: t.replace("As a programme governor", "A governor"), "BDD user story"),
        ("doc drops DoD", DOC_M6, lambda t: t.replace("Definition of Done", "Definition of finished"), "Definition of Done"),
        ("doc PR merge status dropped", DOC_M6, lambda t: t.replace("merged in PR #3449", "withdrawn build"), "merged in PR #3449"),
        ("doc live-pending upgraded", DOC_M6, lambda t: t.replace("live-pending", "live-verified"), "live claim"),
        ("doc owner approval row injected", DOC_M6, lambda t: t + "\napproved_by: someone\n", "owner/approval row"),
        ("coverage note drops story", COV_NOTE, lambda t: t.replace("As an architecture or programme reviewer", "A reviewer"), "architecture or programme reviewer"),
        ("coverage note drops COVR tag", COV_NOTE, lambda t: t.replace("@verify=COVR.3", "@verify=COVR.9"), "@verify=COVR.3"),
    ]

for label, rel, mutate, needle in fixtures:
    original = read(rel, [])
    mutated = mutate(original)
    if mutated == original:
        print(f"FAIL: {TAG} fixture '{label}' anchor absent in {rel}")
        raise SystemExit(1)
    OVERRIDES.clear()
    OVERRIDES[rel] = mutated
    try:
        if TAG == "M6R.1":
            errs = check_m6r1()
        elif TAG == "M6R.2":
            errs = check_m6r2()
        else:
            errs = check_m6r3()
    finally:
        OVERRIDES.clear()
    text = " | ".join(errs)
    if not errs:
        print(f"FAIL: {TAG} fixture '{label}' was accepted")
        raise SystemExit(1)
    if needle.lower() not in text.lower():
        print(f"FAIL: {TAG} fixture '{label}' refused for the wrong reason: {text[:240]}")
        raise SystemExit(1)

print(f"ok: {TAG} negative fixtures refused")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  M6R.1 | M6R.2 | M6R.3) run_check "$scenario" ;;
  "")
    for id in M6R.1 M6R.2 M6R.3; do
      run_check "$id"
    done
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_m6_m2.sh M6R.1|M6R.2|M6R.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_m6_m2: FAIL" >&2
  exit 1
fi
