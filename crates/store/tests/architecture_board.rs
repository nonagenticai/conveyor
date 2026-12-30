//! The board status gate (v1-p81-4): a governance body decides nothing until it is active, a
//! board is convened only by its own approval and only when it carries a real commission, and a
//! contract approval resolves its body from the approval row and requires that body still active.
//!
//! One fresh migrated database per test. Every write runs as `conveyor_runtime` in a
//! [`begin_scoped`] transaction; the project row is superuser SQL, because the fixture is about
//! the board gate, not about `projects.create`.
//!
//! `cargo test -p conveyor-store --test architecture_board -- --nocapture`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::architecture::{
    ArchitectureRule, ArchitectureStoreError, BoardDecider, BoardSubject, BodyPatch, NewBody,
    NewContract, active_architecture_board_problems_tx, approve_contract_tx, create_body_tx,
    decide_board_sitting_tx, decide_board_tx, get_body_tx, get_contract_tx, list_bodies_tx,
    open_board_sitting_tx, open_body_tx, request_contract_tx, update_body_tx,
};
use conveyor_store::begin_scoped;
use conveyor_store::meetings::MeetingActor;
use serde_json::{Value, json};
use uuid::Uuid;

fn body(key: &str, charter: &str, authority: &str, members: Value) -> NewBody {
    NewBody {
        kind: "architecture_board".to_owned(),
        key: key.to_owned(),
        name: "Board".to_owned(),
        charter: charter.to_owned(),
        commissioning_authority: authority.to_owned(),
        decision_limits: json!({ "approval": "contracts" }),
        members,
        meeting_type_key: None,
    }
}

fn commissioned() -> Value {
    json!([{ "role": "chief architect" }])
}

fn decider(user: Uuid) -> BoardDecider<'static> {
    BoardDecider {
        decided_by: user,
        decided_by_kind: "human",
        delegation_ref: None,
    }
}

async fn project(pool: &sqlx::PgPool, tenant: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, meta)
         VALUES ($1, $2, 'Board gate project', 'active', '{}'::jsonb) RETURNING id",
    )
    .bind(tenant)
    .bind(format!("BG-{}", Uuid::now_v7().simple()))
    .fetch_one(pool)
    .await
    .expect("insert the project")
}

fn contract(project_id: Uuid, requested_by: Uuid) -> NewContract {
    NewContract {
        project_id,
        kind: "delivery_contract".to_owned(),
        phase_code: "f".to_owned(),
        title: "Delivery contract".to_owned(),
        purpose: "govern the delivery".to_owned(),
        scope: "the delivery contract".to_owned(),
        review_date: "2027-01-15"
            .parse()
            .expect("the fixture review date parses"),
        body: json!({
            "compliance": "the acceptance manifest at the published SHA",
            // conveyor#1575 P3: an approval requires a declared architecture.* action.
            "enacting_actions": ["architecture.contracts_approve"],
        }),
        requested_by,
        supersedes_id: None,
    }
}

fn is_conflict<T>(result: Result<T, ArchitectureStoreError>) -> bool {
    matches!(result, Err(ArchitectureStoreError::Conflict { .. }))
}

/// A delegated board act leaves the typed decision `approvals.decide` writes.
///
/// The board macro used to write only the approval row, so a delegated act left no record of
/// who decided it or under what authority. The main→lane merge restored that insert in
/// `decide_board_tx`; this proves exactly one row and its fields.
#[tokio::test]
async fn a_delegated_board_decision_writes_one_typed_decision() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "board-gate-delegated").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let board = create_body_tx(
        &mut tx,
        tenant,
        &body(
            "delegated-board",
            "Approve the contracts",
            "P0 board",
            commissioned(),
        ),
    )
    .await
    .expect("a draft board");
    let delegation = Uuid::now_v7();
    let approval = decide_board_tx(
        &mut tx,
        tenant,
        board.id,
        "approved",
        json!({ "charter": "convene" }),
        BoardSubject {
            kind: Some("board"),
            id: None,
        },
        BoardDecider {
            decided_by: seeded.user,
            decided_by_kind: "rule",
            delegation_ref: Some(delegation),
        },
    )
    .await
    .expect("a delegated board decision");

    let rows: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT decided_by_kind, via->>'delegation_ref'
           FROM approval_decision WHERE approval_id = $1",
    )
    .bind(approval)
    .fetch_all(&mut *tx)
    .await
    .expect("read the decision back");
    assert_eq!(
        rows,
        vec![("rule".to_owned(), Some(delegation.to_string()))],
        "a delegated act writes exactly one typed decision with its kind and delegation"
    );
}

#[tokio::test]
async fn a_draft_board_cannot_decide_a_contract() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "board-gate-draft").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let project = project(&db.super_pool, seeded.tenant).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let board = create_body_tx(
        &mut tx,
        tenant,
        &body(
            "draft-board",
            "Approve the contracts",
            "P0 board",
            commissioned(),
        ),
    )
    .await
    .expect("a draft board");
    assert_eq!(board.status, "draft");
    let contract = request_contract_tx(&mut tx, tenant, &contract(project, seeded.user))
        .await
        .expect("a draft contract");

    let refused = decide_board_tx(
        &mut tx,
        tenant,
        board.id,
        "approved",
        json!({ "delegation_ref": "gate" }),
        BoardSubject {
            kind: Some("contract"),
            id: Some(contract.id),
        },
        decider(seeded.user),
    )
    .await;
    assert!(
        is_conflict(refused),
        "a draft board must refuse a subject decision"
    );
    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = 'architecture_board'",
    )
    .bind(seeded.tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("count the board approvals");
    assert_eq!(approvals, 0, "a refused decision writes no approval row");
    tx.rollback().await.expect("rollback");
}

#[tokio::test]
async fn a_board_convenes_only_with_its_commission() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "board-gate-commission").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let empty = create_body_tx(&mut tx, tenant, &body("empty-board", "", "", json!([])))
        .await
        .expect("a placeholder board");
    let refused = decide_board_tx(
        &mut tx,
        tenant,
        empty.id,
        "approved",
        json!({ "charter": "convene" }),
        BoardSubject {
            kind: Some("board"),
            id: None,
        },
        decider(seeded.user),
    )
    .await;
    assert!(
        is_conflict(refused),
        "an uncommissioned board cannot convene itself"
    );

    let full = create_body_tx(
        &mut tx,
        tenant,
        &body(
            "commissioned-board",
            "Approve the architecture",
            "P0 programme board",
            commissioned(),
        ),
    )
    .await
    .expect("a commissioned board");
    decide_board_tx(
        &mut tx,
        tenant,
        full.id,
        "approved",
        json!({ "charter": "convene" }),
        BoardSubject {
            kind: Some("board"),
            id: None,
        },
        decider(seeded.user),
    )
    .await
    .expect("a commissioned board convenes itself");
    let activated = get_body_tx(&mut tx, tenant, full.id)
        .await
        .expect("read the board")
        .expect("the board");
    assert_eq!(activated.status, "active");
    tx.rollback().await.expect("rollback");
}

#[tokio::test]
async fn an_active_board_decides_a_contract_and_a_retired_one_cannot() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "board-gate-decides").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let project = project(&db.super_pool, seeded.tenant).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let board = create_body_tx(
        &mut tx,
        tenant,
        &body(
            "deciding-board",
            "Approve the architecture",
            "P0 programme board",
            commissioned(),
        ),
    )
    .await
    .expect("a board");
    let approval = decide_board_tx(
        &mut tx,
        tenant,
        board.id,
        "approved",
        json!({ "charter": "convene" }),
        BoardSubject {
            kind: Some("board"),
            id: None,
        },
        decider(seeded.user),
    )
    .await
    .expect("convene the board");
    let contract = request_contract_tx(&mut tx, tenant, &contract(project, seeded.user))
        .await
        .expect("a draft contract");
    let decision = decide_board_tx(
        &mut tx,
        tenant,
        board.id,
        "approved",
        json!({ "delegation_ref": "gate" }),
        BoardSubject {
            kind: Some("contract"),
            id: Some(contract.id),
        },
        decider(seeded.user),
    )
    .await
    .expect("an active board decides the contract");
    assert_ne!(decision, approval);

    // The approval row names its body in `meta`; retiring that body revokes what it approved.
    sqlx::query(
        "UPDATE governance_body SET status = 'retired', version = version + 1
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(board.id)
    .execute(&mut *tx)
    .await
    .expect("retire the board");
    let refused = approve_contract_tx(
        &mut tx,
        tenant,
        contract.id,
        contract.version,
        seeded.user,
        Some(decision),
    )
    .await;
    assert!(
        is_conflict(refused),
        "a decision by a retired body approves nothing"
    );
    let unchanged = get_contract_tx(&mut tx, tenant, contract.id)
        .await
        .expect("read the contract")
        .expect("the contract");
    assert_eq!(
        unchanged.status, "draft",
        "a refused approval writes nothing"
    );
    tx.rollback().await.expect("rollback");
}

/// `@verify=GOVP.1` — the Design Board charter path: `architecture.board_open` with kind
/// `design_board` (`open_body_tx`) creates a draft row carrying its charter, commissioning
/// authority, decision limits and members (positions/seats, not named persons);
/// `architecture.board_list` (`list_bodies_tx`) reads it by kind; and a draft board cannot
/// govern or go live without its own approved board decision — `update_body_tx` refuses a
/// direct `status = 'active'` patch (`BodyActivationRequiresBoardDecision`) and
/// `decide_board_tx` refuses a subject decision. Only the body's own approved `board` decision
/// convenes it.
#[tokio::test]
async fn a_design_board_opens_as_draft_and_needs_its_own_approved_decision() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "design-board-charter").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");

    let charter = "Review a Request for Architecture Work with its Lean Canvas and own solution \
                   design and delivery commitments on the delivery_contract; receive the \
                   Architecture Board's approved change before implementation.";
    let authority = "owner-supplied (the adopted governance-baseline §2 hand-off does not name \
                     the Design Board's commissioning authority)";
    let members = json!([{
        "seat": "owner-supplied seat",
        "position": "owner-supplied position",
        "person": null
    }]);
    let limits = json!({
        "from_handoff": [
            "review a request_for_architecture with its Lean Canvas",
            "own solution design and delivery commitments on the delivery_contract"
        ]
    });

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let design = open_body_tx(
        &mut tx,
        tenant,
        &NewBody {
            kind: "design_board".to_owned(),
            key: "conveyor-design-board".to_owned(),
            name: "Design Board".to_owned(),
            charter: charter.to_owned(),
            commissioning_authority: authority.to_owned(),
            decision_limits: limits.clone(),
            members: members.clone(),
            meeting_type_key: None,
        },
    )
    .await
    .expect("architecture.board_open creates the Design Board draft row");
    assert_eq!(design.kind, "design_board");
    assert_eq!(design.key, "conveyor-design-board");
    assert_eq!(
        design.status, "draft",
        "a newly opened body is a draft, never active"
    );
    assert_eq!(design.charter, charter);
    assert_eq!(design.commissioning_authority, authority);
    assert_eq!(design.decision_limits, limits);
    assert_eq!(design.members, members);
    assert_eq!(design.version, 1);

    // architecture.board_list reads the row by kind.
    let listed = list_bodies_tx(&mut tx, tenant, Some("design_board"))
        .await
        .expect("architecture.board_list by kind");
    assert_eq!(listed.len(), 1, "the draft Design Board is listed");
    assert_eq!(listed[0].id, design.id);
    assert_eq!(listed[0].status, "draft");

    // Re-opening by key returns the row; it does not overwrite the charter.
    let reopened = open_body_tx(
        &mut tx,
        tenant,
        &NewBody {
            kind: "design_board".to_owned(),
            key: "conveyor-design-board".to_owned(),
            name: "Other name".to_owned(),
            charter: "other charter".to_owned(),
            commissioning_authority: "other authority".to_owned(),
            decision_limits: json!({ "approval": "contracts" }),
            members: json!([]),
            meeting_type_key: None,
        },
    )
    .await
    .expect("open is idempotent by key");
    assert_eq!(reopened.id, design.id);
    assert_eq!(
        reopened.charter, charter,
        "a second open does not overwrite the charter"
    );
    assert_eq!(reopened.members, members);

    // A direct status patch to active is refused: only the body's own approved board decision
    // activates it.
    let refused_active = update_body_tx(
        &mut tx,
        tenant,
        design.id,
        design.version,
        &BodyPatch {
            status: Some("active".to_owned()),
            ..Default::default()
        },
    )
    .await;
    assert!(
        matches!(
            refused_active,
            Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::BodyActivationRequiresBoardDecision
            ))
        ),
        "a direct activation patch must be refused: {refused_active:?}"
    );

    // A draft board cannot govern a subject.
    let refused_subject = decide_board_tx(
        &mut tx,
        tenant,
        design.id,
        "approved",
        json!({ "charter": "decide a subject" }),
        BoardSubject {
            kind: Some("contract"),
            id: Some(Uuid::now_v7()),
        },
        decider(seeded.user),
    )
    .await;
    assert!(
        is_conflict(refused_subject),
        "a draft Design Board must refuse a subject decision"
    );
    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = 'architecture_board'",
    )
    .bind(seeded.tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("count the board approvals");
    assert_eq!(approvals, 0, "a refused decision writes no approval row");

    // The body's own approved board decision is the one route out of draft.
    decide_board_tx(
        &mut tx,
        tenant,
        design.id,
        "approved",
        json!({ "charter": "convene the Design Board" }),
        BoardSubject {
            kind: Some("board"),
            id: None,
        },
        decider(seeded.user),
    )
    .await
    .expect("the Design Board convenes through its own approved board decision");
    let convened = get_body_tx(&mut tx, tenant, design.id)
        .await
        .expect("read the body back")
        .expect("the body");
    assert_eq!(
        convened.status, "active",
        "its own approved decision activates it"
    );
    tx.rollback().await.expect("rollback");
}

/// `@verify=live-contract-cites-rule-decision` — a contract approved by the active board under
/// the published delegation cites an approval whose `approval_decision` row is `rule` and whose
/// `via.delegation_ref` names that delegation (the #1385 repair's write path, read back).
///
/// `@verify=live-contract-zero-missing` — after that repair the #1385 count query returns zero:
/// no live contract in the tenant cites an approval with no rule decision.
#[tokio::test]
async fn a_live_contract_cites_a_rule_delegation_and_none_are_missing() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "contract-rule-decision").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let project = project(&db.super_pool, seeded.tenant).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let board = create_body_tx(
        &mut tx,
        tenant,
        &body(
            "delegated-contract-board",
            "Approve the architecture",
            "P0 programme board",
            commissioned(),
        ),
    )
    .await
    .expect("a board");
    decide_board_tx(
        &mut tx,
        tenant,
        board.id,
        "approved",
        json!({ "charter": "convene" }),
        BoardSubject {
            kind: Some("board"),
            id: None,
        },
        decider(seeded.user),
    )
    .await
    .expect("convene the board");

    let delegation = Uuid::now_v7();
    let contract = request_contract_tx(&mut tx, tenant, &contract(project, seeded.user))
        .await
        .expect("a draft contract");
    let decision = decide_board_tx(
        &mut tx,
        tenant,
        board.id,
        "approved",
        json!({ "delegation_ref": delegation }),
        BoardSubject {
            kind: Some("contract"),
            id: Some(contract.id),
        },
        BoardDecider {
            decided_by: seeded.user,
            decided_by_kind: "rule",
            delegation_ref: Some(delegation),
        },
    )
    .await
    .expect("the board decides the contract under the delegation");
    let live = approve_contract_tx(
        &mut tx,
        tenant,
        contract.id,
        contract.version,
        seeded.user,
        Some(decision),
    )
    .await
    .expect("the contract is approved");

    // The live contract's cited approval carries exactly one rule decision naming the delegation.
    assert_eq!(live.status, "live", "an approved contract is live");
    let cited = live
        .approval_id
        .expect("the live contract cites the board decision");
    assert_eq!(
        cited, decision,
        "the cited approval is the board's decision"
    );
    let rows: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT decided_by_kind, via->>'delegation_ref'
           FROM approval_decision WHERE approval_id = $1",
    )
    .bind(cited)
    .fetch_all(&mut *tx)
    .await
    .expect("read the cited decision");
    assert_eq!(
        rows,
        vec![("rule".to_owned(), Some(delegation.to_string()))],
        "the cited approval records the rule decision and the delegation it names"
    );

    // The #1385 count query: no live contract of the tenant cites an approval without a rule
    // decision.
    let missing: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM architecture_contract c
          WHERE c.tenant_id = $1 AND c.status = 'live' AND c.approval_id IS NOT NULL
            AND NOT EXISTS (SELECT 1 FROM approval_decision d
                             WHERE d.approval_id = c.approval_id
                               AND d.decided_by_kind = 'rule')",
    )
    .bind(seeded.tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("count the live contracts with no rule decision");
    assert_eq!(missing, 0, "no live contract is missing its rule decision");

    tx.rollback().await.expect("rollback");
}

#[tokio::test]
async fn a_supersede_across_projects_is_refused_and_writes_neither_row() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "contract-supersede").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let home = project(&db.super_pool, seeded.tenant).await;
    let other = project(&db.super_pool, seeded.tenant).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let old = request_contract_tx(&mut tx, tenant, &contract(home, seeded.user))
        .await
        .expect("the project's contract");

    let mut foreign = contract(other, seeded.user);
    foreign.supersedes_id = Some(old.id);
    let refused = request_contract_tx(&mut tx, tenant, &foreign).await;
    assert!(
        is_conflict(refused),
        "a contract of another project may not supersede this one"
    );
    let unchanged = get_contract_tx(&mut tx, tenant, old.id)
        .await
        .expect("read the contract")
        .expect("the contract");
    assert_eq!(
        unchanged.status, "draft",
        "the refusal retired the old contract"
    );
    assert!(
        unchanged.superseded_by_id.is_none(),
        "the refusal wrote the reverse link: {unchanged:?}"
    );
    assert_eq!(unchanged.version, 1, "the refusal bumped the old contract");
    let replacement_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM architecture_contract WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant)
    .bind(other)
    .fetch_one(&mut *tx)
    .await
    .expect("count the other project's contracts");
    assert_eq!(
        replacement_rows, 0,
        "the refused supersede wrote the replacement row"
    );

    // The same project's supersede still writes both ends of the chain.
    let mut same_project = contract(home, seeded.user);
    same_project.supersedes_id = Some(old.id);
    let replacement = request_contract_tx(&mut tx, tenant, &same_project)
        .await
        .expect("a same-project supersede");
    let retired = get_contract_tx(&mut tx, tenant, old.id)
        .await
        .expect("read the contract")
        .expect("the contract");
    assert_eq!(retired.status, "superseded", "the old contract is retired");
    assert_eq!(
        retired.superseded_by_id,
        Some(replacement.id),
        "the old contract names its successor"
    );
    tx.rollback().await.expect("rollback");
}

/// A replacement is a revision of the same instrument: another kind or another phase is refused
/// and writes neither the retirement nor the new row.
#[tokio::test]
async fn a_supersede_across_kinds_or_phases_is_refused_and_writes_neither_row() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "contract-supersede-kind").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let home = project(&db.super_pool, seeded.tenant).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let old = request_contract_tx(&mut tx, tenant, &contract(home, seeded.user))
        .await
        .expect("the project's delivery contract for phase f");

    let mut other_kind = contract(home, seeded.user);
    other_kind.kind = "statement_of_intent".to_owned();
    let mut other_phase = contract(home, seeded.user);
    other_phase.phase_code = "g".to_owned();
    for (label, mut foreign) in [("kind", other_kind), ("phase", other_phase)] {
        foreign.supersedes_id = Some(old.id);
        let refused = request_contract_tx(&mut tx, tenant, &foreign).await;
        assert!(
            is_conflict(refused),
            "a contract of another {label} may not supersede this one"
        );
        let unchanged = get_contract_tx(&mut tx, tenant, old.id)
            .await
            .expect("read the contract")
            .expect("the contract");
        assert_eq!(
            (unchanged.status.as_str(), unchanged.version),
            ("draft", 1),
            "the refused {label} change retired the old contract"
        );
        assert!(
            unchanged.superseded_by_id.is_none(),
            "the refused {label} change wrote the reverse link: {unchanged:?}"
        );
    }
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM architecture_contract WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant)
    .bind(home)
    .fetch_one(&mut *tx)
    .await
    .expect("count the project's contracts");
    assert_eq!(rows, 1, "a refused supersede wrote a replacement row");
    tx.rollback().await.expect("rollback");
}

#[tokio::test]
async fn an_adopted_profile_needs_an_existing_board_decision() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "adm-adoption-constraint").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let profile: Uuid = sqlx::query_scalar(
        "INSERT INTO adm_profile (tenant_id, key, name) VALUES ($1, 'adm', 'ADM') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a draft profile");

    // A random uuid names no approval row: the FK refuses the adoption.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = sqlx::query(
        "UPDATE adm_profile
            SET status = 'adopted', adopted_at = now(), board_decision_id = $3
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(profile)
    .bind(Uuid::now_v7())
    .execute(&mut *tx)
    .await
    .expect_err("an adoption citing no approval row must be refused");
    let constraint = refused
        .as_database_error()
        .and_then(|database| database.constraint())
        .map(str::to_owned);
    assert_eq!(
        constraint.as_deref(),
        Some("adm_profile_board_decision_fk"),
        "the refusal must name the adoption FK: {refused}"
    );
    tx.rollback().await.expect("rollback");

    // An adoption with no decision at all is refused by the CHECK.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = sqlx::query(
        "UPDATE adm_profile SET status = 'adopted', adopted_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(profile)
    .execute(&mut *tx)
    .await
    .expect_err("an adoption citing no decision must be refused");
    let constraint = refused
        .as_database_error()
        .and_then(|database| database.constraint())
        .map(str::to_owned);
    assert_eq!(
        constraint.as_deref(),
        Some("adm_profile_adopted_needs_decision"),
        "the refusal must name the adoption CHECK: {refused}"
    );
    tx.rollback().await.expect("rollback");

    let status: String =
        sqlx::query_scalar("SELECT status FROM adm_profile WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant)
            .bind(profile)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the profile");
    assert_eq!(status, "draft", "a refused adoption changed the profile");
}

#[tokio::test]
async fn a_second_phase_h_outcome_is_refused_by_its_index() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "phase-h-one-outcome").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let project = project(&db.super_pool, seeded.tenant).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let first = request_contract_tx(&mut tx, tenant, &contract(project, seeded.user))
        .await
        .expect("the first contract");
    let mut second_new = contract(project, seeded.user);
    second_new.kind = "request_for_architecture".to_owned();
    second_new.phase_code = "h".to_owned();
    let second = request_contract_tx(&mut tx, tenant, &second_new)
        .await
        .expect("a second contract of the project");

    let outcome = json!({ "kind": "change" });
    sqlx::query(
        "INSERT INTO architecture_compliance_review
             (tenant_id, project_id, contract_id, level, outcome, reviewed_by)
         VALUES ($1, $2, $3, 'compliant', $4, $5)",
    )
    .bind(seeded.tenant)
    .bind(project)
    .bind(first.id)
    .bind(&outcome)
    .bind(seeded.user)
    .execute(&mut *tx)
    .await
    .expect("the project's one outcome review");
    let outcomes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM architecture_compliance_review
          WHERE tenant_id = $1 AND project_id = $2 AND outcome IS NOT NULL",
    )
    .bind(seeded.tenant)
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("count the project's outcomes");
    assert_eq!(outcomes, 1, "the first outcome review exists");

    let refused = sqlx::query(
        "INSERT INTO architecture_compliance_review
             (tenant_id, project_id, contract_id, level, outcome, reviewed_by)
         VALUES ($1, $2, $3, 'compliant', $4, $5)",
    )
    .bind(seeded.tenant)
    .bind(project)
    .bind(second.id)
    .bind(&outcome)
    .bind(seeded.user)
    .execute(&mut *tx)
    .await
    .expect_err("a second phase-H outcome must be refused");
    let constraint = refused
        .as_database_error()
        .and_then(|database| database.constraint())
        .map(str::to_owned);
    assert_eq!(
        constraint.as_deref(),
        Some("architecture_compliance_review_one_outcome"),
        "the refusal must name the one-outcome index: {refused}"
    );
    tx.rollback().await.expect("rollback");
}

/// ADMP2.2 — every active architecture board has a non-empty charter, commissioning authority,
/// members and decision limits, and a board decision cannot cite an empty/stub board.
#[tokio::test]
async fn no_active_architecture_board_is_a_stub() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "board-stub").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let stub: Uuid = sqlx::query_scalar(
        "INSERT INTO governance_body
            (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
             members, status)
         VALUES ($1, 'architecture_board', 't19f-live-gate-board', 'T19F live-gate board',
                 'Decides the T19F live-gate subject in a sitting.', '', '{}'::jsonb,
                 '[]'::jsonb, 'active')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the stub board");
    let complete: Uuid = sqlx::query_scalar(
        "INSERT INTO governance_body
            (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
             members, status)
         VALUES ($1, 'architecture_board', 'conveyor-architecture-board',
                 'Conveyor Architecture Board', 'Governs the architecture', 'Programme owner',
                 $2, $3, 'active')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(json!({ "approves": ["principles_catalog", "adm_profile"] }))
    .bind(json!({ "positions": ["programme architect", "domain architect"] }))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the complete board");

    let project_id = project(&db.super_pool, seeded.tenant).await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let problems = active_architecture_board_problems_tx(&mut tx, tenant)
        .await
        .expect("validate the active architecture boards");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].0, stub, "{problems:?}");
    assert_eq!(problems[0].1, "t19f-live-gate-board", "{problems:?}");
    for field in ["commissioning_authority", "members", "decision_limits"] {
        assert!(
            problems[0].2.iter().any(|missing| missing == field),
            "the stub board is not reported missing {field}: {problems:?}"
        );
    }
    assert!(
        !problems[0].2.iter().any(|missing| missing == "charter"),
        "the stub has a non-empty charter: {problems:?}"
    );
    assert!(problems.iter().all(|(id, _, _)| *id != complete));

    // A decision cannot cite the active stub board — neither convening itself nor deciding a
    // subject.
    let self_refused = decide_board_tx(
        &mut tx,
        tenant,
        stub,
        "approved",
        json!({ "charter": "convene" }),
        BoardSubject {
            kind: Some("board"),
            id: None,
        },
        decider(seeded.user),
    )
    .await;
    assert!(
        matches!(&self_refused, Err(ArchitectureStoreError::Conflict { .. })),
        "a stub board convened itself: {self_refused:?}"
    );
    let contract = request_contract_tx(&mut tx, tenant, &contract(project_id, seeded.user))
        .await
        .expect("a draft contract");
    let subject_refused = decide_board_tx(
        &mut tx,
        tenant,
        stub,
        "approved",
        json!({ "charter": "decide the contract" }),
        BoardSubject {
            kind: Some("contract"),
            id: Some(contract.id),
        },
        decider(seeded.user),
    )
    .await;
    assert!(
        matches!(
            &subject_refused,
            Err(ArchitectureStoreError::Conflict { .. })
        ),
        "a stub board decided a subject: {subject_refused:?}"
    );
    tx.rollback().await.expect("rollback");
}

/// v1-p81-4 (sitting path): an active row that is still a stub (empty commissioning
/// authority, members and decision limits) cannot sit over a subject — the same commission
/// the decision path requires holds for a sitting.
#[tokio::test]
async fn an_active_stub_board_cannot_sit() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "board-stub-sit").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let project_id = project(&db.super_pool, seeded.tenant).await;
    let stub: Uuid = sqlx::query_scalar(
        "INSERT INTO governance_body
            (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
             members, status)
         VALUES ($1, 'architecture_board', 'stub-sitting-board', 'Stub sitting board',
                 'Decides the subject in a sitting.', '', '{}'::jsonb, '[]'::jsonb, 'active')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the active stub board");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let contract = request_contract_tx(&mut tx, tenant, &contract(project_id, seeded.user))
        .await
        .expect("a draft contract");
    let refused = open_board_sitting_tx(
        &mut tx,
        tenant,
        MeetingActor {
            id: seeded.user,
            role: "programme architect",
        },
        stub,
        "contract",
        contract.id,
        seeded.list,
        &json!([]),
    )
    .await;
    assert!(
        matches!(&refused, Err(ArchitectureStoreError::Conflict { .. })),
        "an active stub board opened a sitting: {refused:?}"
    );
    let meetings: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM meeting WHERE tenant_id = $1 AND convener_governance_body_id = $2",
    )
    .bind(seeded.tenant)
    .bind(stub)
    .fetch_one(&mut *tx)
    .await
    .expect("count the sittings");
    assert_eq!(meetings, 0, "a refused sitting writes no meeting");
    tx.rollback().await.expect("rollback");
}

/// v1-p81-4 (sitting decision path): a meeting convened by a stub (or retired) body cannot
/// close its item — `board_sit_decide` requires an active, commissioned board.
#[tokio::test]
async fn a_stub_board_cannot_decide_its_sitting() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "board-stub-decide").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let stub: Uuid = sqlx::query_scalar(
        "INSERT INTO governance_body
            (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
             members, status)
         VALUES ($1, 'architecture_board', 'stub-deciding-board', 'Stub deciding board',
                 'Decides the subject in a sitting.', '', '{}'::jsonb, '[]'::jsonb, 'active')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the active stub board");
    let meeting_type: Uuid = sqlx::query_scalar(
        "INSERT INTO meeting_type (tenant_id, key, name)
         VALUES ($1, 'stub-deciding-board', 'Stub deciding board') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("a meeting type");
    let meeting: Uuid = sqlx::query_scalar(
        "INSERT INTO meeting
            (tenant_id, card_id, convener_kind, convener_id, convener_governance_body_id,
             meeting_type_id, meeting_type_version, status)
         VALUES ($1, $2, 'governance_body', $3, $3, $4, 1, 'live') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.card)
    .bind(stub)
    .bind(meeting_type)
    .fetch_one(&db.super_pool)
    .await
    .expect("a meeting convened by the stub body");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = decide_board_sitting_tx(&mut tx, tenant, stub, meeting, Uuid::now_v7()).await;
    assert!(
        matches!(&refused, Err(ArchitectureStoreError::Conflict { .. })),
        "a stub board decided its sitting: {refused:?}"
    );
    tx.rollback().await.expect("rollback");
}
