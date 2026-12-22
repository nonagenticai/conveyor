#!/usr/bin/env python3
"""keybind_gap_signup_cases.py — dedicated offline tests for the closed signup unit #2987.

Gap unit #3417 (conveyor#3417). The closed signup slice's four scenario keys were unbound in
the tree: the existing successor harness `scripts/ci/tests/signup_rollup.sh` names the ids in
local variables only and cannot be legacy-tagged under the strict owner ruling of 2026-12-22.
This NEW test file carries the literal tags and asserts the delivered code artefacts for each
scenario: the migration, the route handlers and their auth/approver guards, the store SQL, the
shared provisioning sequence and the registered routes.

Offline and non-compiling: Python 3 stdlib only; no network, no gh, no database, no Rust
compile. Usage: python3 -I scripts/ci/tests/keybind_gap_signup_cases.py [RUP-SIGNUP.N ...]
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

# @verify=RUP-SIGNUP.1
# @verify=RUP-SIGNUP.2
# @verify=RUP-SIGNUP.3
# @verify=RUP-SIGNUP.4

ROOT = Path(__file__).resolve().parents[3]


def read(relative: str) -> str:
    return (ROOT / relative).read_text(encoding="utf-8")


def need(problems: list[str], condition: bool, message: str) -> None:
    if not condition:
        problems.append(message)


def slice_between(text: str, start: str, end: str) -> str:
    first = text.find(start)
    if first < 0:
        return ""
    second = text.find(end, first + len(start))
    return text[first:] if second < 0 else text[first:second]


def check_1() -> list[str]:
    problems: list[str] = []
    migration = read("migrations/0214_signup_approvals.sql")
    api = read("crates/api/src/routes/signup.rs")
    store = read("crates/store/src/signup.rs")
    config = read("crates/api/src/config.rs")
    lib = read("crates/api/src/lib.rs")
    service_token = read("crates/auth/src/service_token.rs")
    intake = slice_between(api, "pub async fn intake(", "pub async fn telegram_decision(")
    payload = slice_between(api, "fn new_signup_payload(", "fn decision_payload(")
    notify = slice_between(api, "fn notify_new_signup(", "fn notify_signup_decision(")

    need(
        problems,
        "CREATE TABLE signup_approvals" in migration,
        "migration 0214 does not create signup_approvals",
    )
    need(
        problems,
        re.search(r"status\s+text\s+NOT NULL\s+DEFAULT\s+'pending'", migration) is not None,
        "signup_approvals.status does not default to pending",
    )
    need(
        problems,
        "ON signup_approvals (lower(email)) WHERE status = 'pending'" in migration,
        "migration lacks the one-pending-row-per-address unique index",
    )
    need(
        problems,
        "decided_at" in migration and "decided_by" in migration,
        "signup_approvals lacks the decision columns",
    )

    need(problems, "pub async fn intake(" in api, "intake handler is absent")
    need(
        problems,
        "/api/signup-approvals/intake" in api,
        "intake route path is not declared",
    )
    need(
        problems,
        "routes::signup::intake" in lib,
        "intake route is not registered in the router",
    )
    need(
        problems,
        "ensure_signup_enabled(&state.config)?" in intake,
        "intake does not refuse when signup is disabled",
    )
    need(
        problems,
        "verify_door(&state, &headers, SignupDoor::Intake)" in intake,
        "intake does not verify the fr-signup-intake service door",
    )
    need(
        problems,
        "parse_json_body::<IntakeBody>" in intake or "let parsed: IntakeBody = parse_json_body(&body)?" in intake,
        "intake does not parse the intake body",
    )
    door_at = intake.find("verify_door")
    parse_at = intake.find("parse_json_body")
    need(
        problems,
        door_at >= 0 and parse_at >= 0 and door_at < parse_at,
        "intake does not verify the service door before parsing the body (unsigned caller)",
    )
    need(
        problems,
        "conveyor_auth::bearer(headers)" in api
        and 'ApiError::unauthorized("A bearer token is required.")' in api,
        "a missing bearer token is not refused as unauthorized",
    )
    need(
        problems,
        "verify_service_token(" in service_token
        and "azp" in service_token
        and "aud" in service_token
        and "realm_access" in service_token
        and "super_admin" in service_token,
        "the service-token verifier does not check azp/aud/role and refuse super_admin",
    )
    need(
        problems,
        '"fr-signup-intake"' in config,
        "the intake door client id fr-signup-intake is not configured",
    )
    need(
        problems,
        "signup::insert_pending" in intake,
        "intake does not insert a pending signup row",
    )
    need(
        problems,
        "signup::pending_count" in intake and "signup_queue_full" in intake,
        "intake does not enforce the pending queue cap",
    )
    need(
        problems,
        '"already_pending"' in intake,
        "a repeated intake request does not answer already_pending",
    )
    need(
        problems,
        '"queued"' in intake,
        "a fresh intake request does not answer queued",
    )
    need(
        problems,
        "ON CONFLICT (lower(email)) WHERE status = 'pending' DO NOTHING" in store,
        "insert_pending is not a silent no-op on a duplicate pending address",
    )
    need(
        problems,
        "notify_new_signup(&state, &row, pending + 1)" in intake,
        "intake does not announce the new signup after inserting the row",
    )
    need(
        problems,
        '"Approve"' in payload and '"Reject"' in payload,
        "the Telegram signup message lacks Approve/Reject buttons",
    )
    need(
        problems,
        "signup_callback_data(notice.id, SignupCallback::Approve)" in payload
        and "signup_callback_data(notice.id, SignupCallback::Reject)" in payload,
        "the Telegram buttons do not carry the signup callback data",
    )
    need(
        problems,
        'const SIGNUP_APP_KEY: &str = "fr";' in api
        and 'format!("ea1:{SIGNUP_APP_KEY}:{suffix}:{id}")' in api,
        "the callback data does not follow the ea1:fr:<a|r>:<id> C1 contract",
    )
    need(
        problems,
        '"message_thread_id": cfg.thread_id' in api
        and "base_payload(cfg, &message)" in payload,
        "the Telegram payload does not carry the configured forum topic",
    )
    need(
        problems,
        "CONVEYOR_SIGNUP_TELEGRAM_THREAD_ID" in config,
        "the Telegram forum topic is not configured from the environment",
    )
    need(
        problems,
        "new_signup_payload(" in notify,
        "notify_new_signup does not build the Telegram payload",
    )
    return problems


def check_2() -> list[str]:
    problems: list[str] = []
    api = read("crates/api/src/routes/signup.rs")
    config = read("crates/api/src/config.rs")
    lib = read("crates/api/src/lib.rs")
    decision = slice_between(api, "pub async fn telegram_decision(", "pub async fn list(")
    mark_approved = slice_between(
        read("crates/store/src/signup.rs"), "pub async fn mark_approved(", "pub async fn mark_rejected("
    )

    need(
        problems,
        "pub async fn telegram_decision(" in api,
        "telegram_decision handler is absent",
    )
    need(
        problems,
        "/api/signup-approvals/{id}/telegram-decision" in api,
        "telegram-decision route path is not declared",
    )
    need(
        problems,
        "routes::signup::telegram_decision" in lib,
        "telegram-decision route is not registered in the router",
    )
    need(
        problems,
        "verify_door(&state, &headers, SignupDoor::Decider)" in decision,
        "telegram_decision does not verify the decider service door",
    )
    need(
        problems,
        "state.config.signup_approver_ids" in decision
        and "contains(&telegram_user_id)" in decision
        and '"signup_approver_required"' in decision,
        "telegram_decision does not refuse an unbound Telegram user with signup_approver_required",
    )
    need(
        problems,
        re.search(
            r"StatusCode::FORBIDDEN,\s*\"signup_approver_required\"", decision
        )
        is not None,
        "an unbound Telegram user is not refused with a typed 403",
    )
    approver_at = decision.find("signup_approver_ids")
    load_at = decision.find("signup::load(&state.pool, id)")
    need(
        problems,
        approver_at >= 0 and load_at >= 0 and approver_at < load_at,
        "the approver binding is not checked before the row is loaded/decided",
    )
    need(
        problems,
        'decided_via: "telegram"' in decision,
        "the Telegram decision does not record decided_via=telegram",
    )
    need(
        problems,
        'format!("telegram:{telegram_user_id}")' in decision,
        "the Telegram decision does not record the Telegram actor",
    )
    need(
        problems,
        "approve_signup_core(&state, id, None, &actor)" in decision,
        "a bound Telegram approve does not run the approve core",
    )
    need(
        problems,
        "reject_signup_core(&state, id, &actor)" in decision,
        "a bound Telegram reject does not run the reject core",
    )
    need(
        problems,
        '"signup_decider_forbidden"' in api,
        "the decider door does not refuse a forbidden service caller with its typed code",
    )
    need(
        problems,
        '"chat-bridge-signup-decider-fr"' in config,
        "the decider door client id chat-bridge-signup-decider-fr is not configured",
    )
    need(
        problems,
        "CONVEYOR_SIGNUP_APPROVER_IDS" in config
        and "TELEGRAM_GEORGE_USER_ID" in config,
        "the bound Telegram approver ids are not configured",
    )
    need(
        problems,
        "decided_by = $3" in mark_approved
        and "decided_via = $4" in mark_approved
        and "decider_actor = $5" in mark_approved,
        "mark_approved does not record decided_by/decided_via/decider_actor",
    )
    return problems


def check_3() -> list[str]:
    problems: list[str] = []
    api = read("crates/api/src/routes/signup.rs")
    store = read("crates/store/src/signup.rs")
    provisioning = read("crates/api/src/provisioning.rs")
    lib = read("crates/api/src/lib.rs")
    approve = slice_between(api, "pub async fn approve(", "pub async fn reject(")
    core = slice_between(api, "async fn approve_signup_core(", "async fn approve_claimed(")
    claimed = slice_between(api, "async fn approve_claimed(", "async fn reject_signup_core(")
    mark_approved = slice_between(
        store, "pub async fn mark_approved(", "pub async fn mark_rejected("
    )

    need(problems, "pub async fn approve(" in api, "approve handler is absent")
    need(
        problems,
        "/api/signup-approvals/{id}/approve" in api,
        "approve route path is not declared",
    )
    need(
        problems,
        "routes::signup::approve" in lib,
        "approve route is not registered in the router",
    )
    need(
        problems,
        "approve_signup_core(&state, id, parsed.tenant_name.as_deref(), &actor)" in approve,
        "the super-admin approve route does not call the shared approve core",
    )
    need(
        problems,
        "provision_tenant(" in claimed and "ProvisionInput {" in claimed,
        "approval does not run the shared provisioning sequence",
    )
    need(
        problems,
        "send_email: true" in claimed and "sync_licence: true" in claimed,
        "approval does not request the one password email and licence sync",
    )
    need(
        problems,
        "approval_steps(&row.steps, &provisioned)" in claimed,
        "approval does not record the provisioning steps",
    )
    need(
        problems,
        "let complete = provisioned.email_sent;" in claimed,
        "approval completion is not tied to the single password email",
    )
    need(
        problems,
        "signup::mark_approved(" in claimed,
        "approval does not record the approved tenant/identity on the row",
    )

    for token, message in (
        ("ensure_user(input.email, input.admin_name)", "provisioning does not ensure the Keycloak user"),
        (
            "ProvisionRequest::new(input.email, input.admin_name, input.slug, user.id)",
            "provisioning does not build the deterministic tenant provision request",
        ),
        (".provision(&request)", "provisioning does not call the provision service"),
        ("conveyor_store::platform::create(", "provisioning does not converge the local rows"),
        (
            "seal_licence_token(state, tenant, &result)",
            "provisioning does not seal the one-time licence bearer",
        ),
        (
            "send_update_password_email(user.id)",
            "provisioning does not send the one password email",
        ),
        ("install_tenant_catalogue(state, tenant)", "provisioning does not install the tenant catalogue"),
    ):
        need(problems, token in provisioning, message)

    need(
        problems,
        'exists_named_tx(&mut tx, tenant, "licence.token")' in provisioning
        and "create_secret_tx(" in provisioning
        and '"licence.token"' in provisioning,
        "the licence bearer is not sealed once as the licence.token secret",
    )
    need(
        problems,
        "LicenceTokenState::AlreadyPresent" in provisioning
        and "LicenceTokenState::NotReturned" in provisioning
        and "LicenceTokenState::Sealed" in provisioning,
        "the provisioning result does not distinguish a sealed/absent returned licence token",
    )
    for token, message in (
        ('LicenceTokenState::Sealed => ("ok"', "a sealed licence bearer is not recorded ok"),
        (
            'LicenceTokenState::AlreadyPresent => ("skipped"',
            "an existing licence token is not an idempotent skipped no-op",
        ),
        (
            'LicenceTokenState::NotReturned => ("skipped"',
            "a replay that returns no licence token is not an idempotent skipped no-op",
        ),
    ):
        need(problems, token in api, message)

    need(
        problems,
        'if row.status.as_str() != "pending"' in core
        and '"approval_not_pending"' in core,
        "a repeat approval of a decided row is not refused as approval_not_pending",
    )
    need(
        problems,
        "signup::claim_approval(&state.pool, id)" in core
        and '"approval_in_progress"' in core,
        "approval does not take the one-approver claim (concurrent repeat is not in progress)",
    )
    need(
        problems,
        "SET status = 'approved'" in mark_approved
        and "status = 'pending'" in mark_approved
        and "approving_claim = NULL" in mark_approved,
        "mark_approved is not guarded on the pending status and clears the claim",
    )
    need(
        problems,
        "decided_by = $3" in mark_approved
        and "tenant_id = $6" in mark_approved
        and "kc_user_id = $9" in mark_approved,
        "mark_approved does not persist the tenant and identity of the approved signup",
    )
    return problems


def check_4() -> list[str]:
    problems: list[str] = []
    api = read("crates/api/src/routes/signup.rs")
    store = read("crates/store/src/signup.rs")
    lib = read("crates/api/src/lib.rs")
    reject = slice_between(api, "pub async fn reject(", "pub async fn retry(")
    core = slice_between(api, "async fn reject_signup_core(", "async fn retry_signup_core(")
    mark_rejected = slice_between(
        store, "pub async fn mark_rejected(", "pub async fn update_after_retry("
    )

    need(problems, "pub async fn reject(" in api, "reject handler is absent")
    need(
        problems,
        "/api/signup-approvals/{id}/reject" in api,
        "reject route path is not declared",
    )
    need(
        problems,
        "routes::signup::reject" in lib,
        "reject route is not registered in the router",
    )
    need(
        problems,
        "reject_signup_core(&state, id, &actor)" in reject,
        "the super-admin reject route does not call the reject core",
    )
    need(
        problems,
        "signup::mark_rejected(" in core,
        "the reject core does not mark the row rejected",
    )
    need(
        problems,
        "RejectDecision {" in core and "decider_actor: &actor.decider_actor" in core,
        "the reject core does not pass the decision actor to the store",
    )
    need(
        problems,
        'if row.status.as_str() != "pending"' in core
        and '"approval_not_pending"' in core,
        "reject does not refuse a row that is not pending",
    )
    need(
        problems,
        "row.approving_until.is_some_and" in core
        and '"approval_in_progress"' in core,
        "reject does not refuse a row that another request is approving",
    )
    need(
        problems,
        "provision_tenant" not in core
        and "platform::create" not in core
        and "INSERT INTO tenant" not in core,
        "the reject path creates a tenant row",
    )
    need(
        problems,
        "notify_signup_decision(state, &updated)" in core,
        "the reject path does not announce the decision",
    )
    need(
        problems,
        "SET status = 'rejected'" in mark_rejected,
        "mark_rejected does not set status=rejected",
    )
    need(
        problems,
        "decided_at = now()" in mark_rejected
        and "decided_by = $2" in mark_rejected
        and "decided_via = $3" in mark_rejected
        and "decider_actor = $4" in mark_rejected,
        "mark_rejected does not record decided_at/decided_by/decided_via/decider_actor",
    )
    need(
        problems,
        "WHERE id = $1" in mark_rejected
        and "status = 'pending'" in mark_rejected,
        "mark_rejected is not guarded on the pending status",
    )
    need(
        problems,
        "INSERT INTO tenant" not in mark_rejected,
        "mark_rejected inserts a tenant",
    )
    return problems


CHECKS = {
    "RUP-SIGNUP.1": check_1,
    "RUP-SIGNUP.2": check_2,
    "RUP-SIGNUP.3": check_3,
    "RUP-SIGNUP.4": check_4,
}


def main(argv: list[str]) -> int:
    selected = argv or list(CHECKS)
    failed = 0
    for scenario in selected:
        check = CHECKS.get(scenario)
        if check is None:
            print(f"FAIL {scenario} unknown scenario", file=sys.stderr)
            failed += 1
            continue
        problems = check()
        if problems:
            failed += 1
            for problem in problems:
                print(f"FAIL {scenario} {problem}", file=sys.stderr)
        else:
            print(f"ok {scenario} signup code artefacts satisfy the scenario")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
