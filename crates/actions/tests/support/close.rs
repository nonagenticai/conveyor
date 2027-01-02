//! The close-gate fixtures, shared by `programme_close.rs` and `close_gate.rs`.
//!
//! These build a real programme project, its mandatory artefact set, its closure request and
//! its gate through the product actions and the superuser pool. Moving them here keeps the
//! refusal suites (`close_gate.rs`) on the same fixtures as the conformant suite rather than a
//! second copy that drifts.

use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

pub const TOKEN: &str = "dev:alice";
pub const REVIEWER: &str = "dev:reviewer";

pub fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

pub fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

pub async fn fixture() -> (super::Pg, super::Running, super::Seeded) {
    let pg = super::Pg::fresh().await;
    let seeded = super::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = super::Running::start(&pg).await;
    (pg, running, seeded)
}

/// A programme project in an authorised tranche, active, delivery track, with no output gate.
pub async fn programme_project(
    pg: &super::Pg,
    running: &super::Running,
    seeded: &super::Seeded,
) -> String {
    let key = format!("PC-{}", Uuid::now_v7().simple());
    programme_project_keyed(pg, running, seeded, &key).await
}

/// The same project under a chosen key: the committed findings ledger charges its open P0s to
/// project keys, so the P0 tests need a real one (`S06`, `S14`).
pub async fn programme_project_keyed(
    pg: &super::Pg,
    running: &super::Running,
    seeded: &super::Seeded,
    key: &str,
) -> String {
    // The programme name is unique per tenant; a test may build several closable projects.
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(seeded.tenant_id)
            .bind(format!("Close programme {key}"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert the programme");
    // A tranche is authorised only through its review (T10's MSP order): the state alone is
    // not the authority, so the fixture writes the continue review and links it.
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 1, 'authorised') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the authorised tranche");
    let review: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence,
                                               reviewed_by)
         VALUES ($1, $2, 'continue', '{\"acceptance\": \"fixture\"}'::jsonb, $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the tranche review");
    sqlx::query(
        "UPDATE programme_tranche SET authorisation_review_id = $2 WHERE tenant_id = $1 AND id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(review)
    .bind(tranche)
    .execute(&pg.super_pool)
    .await
    .expect("link the review");
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": "Programme close",
                "key": key,
                "programme_id": programme,
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let id = text(output(&created), "id");
    let version = output(&created)["version"].as_i64().expect("a version");
    let (status, body) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({
                "id": id,
                "meta": {
                    "track": "v2",
                    "tranche": 1,
                    "expected_outputs": [],
                    "closure_outputs": [],
                },
            }),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "projects.activate",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

/// Write programme-owned meta at the row's current version.
pub async fn set_programme_meta(running: &super::Running, project: &str, meta: Value) {
    let (status, body) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let version = output(&body)["project"]["version"]
        .as_i64()
        .expect("a project version");
    let (status, body) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({"id": project, "meta": meta}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

pub async fn approve(running: &super::Running, approval_id: &str) {
    let (status, body) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

pub async fn charter(running: &super::Running, project: &str) {
    let (status, body) = running
        .invoke(
            "projects.charter",
            TOKEN,
            json!({"project_id": project, "charter": "The project's mandate and scope."}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    approve(running, &text(output(&body), "approval_id")).await;
}

/// A card the fixture's work package links to, placed directly in the board's done lane so the
/// open-card rule does not count it: a compliant project has finished its work package.
pub async fn done_card(
    pg: &super::Pg,
    running: &super::Running,
    seeded: &super::Seeded,
    project: &str,
    name: &str,
) -> String {
    done_card_of(pg, running, seeded.tenant_id, project, name).await
}

/// [`done_card`] for a caller that holds only the tenant.
pub async fn done_card_of(
    pg: &super::Pg,
    running: &super::Running,
    tenant_id: Uuid,
    project: &str,
    name: &str,
) -> String {
    let project_id: Uuid = project.parse().expect("the project uuid");
    let (board, lane): (Uuid, Uuid) = sqlx::query_as(
        "SELECT b.id, l.id
           FROM board b
           JOIN list l ON l.tenant_id = b.tenant_id AND l.board_id = b.id
          WHERE b.tenant_id = $1 AND b.project_id = $2
            AND l.kind NOT IN ('done', 'archive')
          ORDER BY l.position, l.id
          LIMIT 1",
    )
    .bind(tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's board and a live lane");
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": name,
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let card = text(output(&created), "id");
    let done: Uuid = sqlx::query_scalar(
        "SELECT id FROM list
          WHERE tenant_id = $1 AND board_id = $2 AND kind IN ('done', 'archive')
          ORDER BY (kind = 'done') DESC, position, id
          LIMIT 1",
    )
    .bind(tenant_id)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the board's done lane");
    let moved = sqlx::query(
        "UPDATE card SET list_id = $3, prev_list_id = list_id, list_changed_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_id)
    .bind(Uuid::parse_str(&card).expect("the card uuid"))
    .bind(done)
    .execute(&pg.super_pool)
    .await
    .expect("move the card to the done lane");
    assert_eq!(moved.rows_affected(), 1, "one card moved");
    card
}

/// The three baselines the closure completeness gate reads. H4 (anchor #4725): an approved
/// baseline must freeze a plan holding at least one work package and one deliverable, so the
/// scope baseline creates both nodes (the work package linked to a finished card) and the
/// schedule and cost baselines freeze the same plan.
pub async fn baseline(
    pg: &super::Pg,
    running: &super::Running,
    seeded: &super::Seeded,
    project: &str,
) {
    let card = done_card(
        pg,
        running,
        seeded,
        project,
        "The work package is delivered",
    )
    .await;
    baseline_kind_wbs(
        running,
        project,
        "scope",
        json!([
            {
                "kind": "work_package",
                "title": "Deliver the work package",
                "card_id": card,
                "business_value": 1,
                "time_criticality": 1,
                "risk_reduction": 1,
                "job_size": 1,
            },
            {
                "kind": "deliverable",
                "title": "Deliver the project",
                "business_value": 1,
                "time_criticality": 1,
                "risk_reduction": 1,
                "job_size": 1,
            },
        ]),
    )
    .await;
    baseline_kind(running, project, "schedule", false).await;
    baseline_kind(running, project, "cost", false).await;
}

pub async fn baseline_kind(running: &super::Running, project: &str, kind: &str, with_wbs: bool) {
    let wbs = if with_wbs {
        json!([{
            // The baseline is fixture for the close gate; the kind is not what it reads,
            // and a `work_package` would owe a card (v1-p5-5).
            "kind": "deliverable",
            "title": "Deliver the project",
            "business_value": 1,
            "time_criticality": 1,
            "risk_reduction": 1,
            "job_size": 1,
        }])
    } else {
        json!([])
    };
    baseline_kind_wbs(running, project, kind, wbs).await;
}

pub async fn baseline_kind_wbs(running: &super::Running, project: &str, kind: &str, wbs: Value) {
    let (status, body) = running
        .invoke(
            "projects.baseline",
            TOKEN,
            json!({
                "project_id": project,
                "baseline_kind": kind,
                "wbs": wbs,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{kind}: {body}");
    approve(running, &text(output(&body), "approval_id")).await;
}

pub async fn board(pg: &super::Pg, tenant: Uuid) -> Uuid {
    if let Some(id) = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM governance_body WHERE tenant_id = $1 AND key = 'board'",
    )
    .bind(tenant)
    .fetch_optional(&pg.super_pool)
    .await
    .expect("read the board")
    {
        return id;
    }
    sqlx::query_scalar(
        "INSERT INTO governance_body
             (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
              members, status)
         VALUES ($1, 'architecture_board', 'board', 'Conveyor Architecture Board',
                 'Approve the delivery contracts', 'P0 programme board',
                 '{\"approval\": \"contracts\"}'::jsonb,
                 '[{\"role\": \"chief architect\"}]'::jsonb, 'active')
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board")
}

pub async fn contract(
    pg: &super::Pg,
    running: &super::Running,
    seeded: &super::Seeded,
    project: &str,
    delegation: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "architecture.contracts_request",
            TOKEN,
            json!({
                "project_id": project,
                "kind": "delivery_contract",
                "phase_code": "f",
                "title": "Delivery contract",
                "purpose": "govern the delivery",
                "scope": "the phase's acceptance",
                "review_date": "2027-01-15",
                "body": {
                    "compliance": "the acceptance manifest at the published SHA",
                    "enacting_actions": ["architecture.contracts_approve"],
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let contract_id = text(output(&body), "id");
    let version = output(&body)["version"]
        .as_i64()
        .expect("a contract version");

    let board = board(pg, seeded.tenant_id).await;
    let (status, body) = running
        .invoke(
            "architecture.board_decide",
            TOKEN,
            json!({
                "body_id": board,
                "decision": "approved",
                "delegation_ref": delegation,
                "evidence": {"delegation_ref": delegation},
                "subject_kind": "contract",
                "subject_id": contract_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let approval_id = text(output(&body), "approval_id");

    let (status, body) = running
        .invoke(
            "architecture.contracts_approve",
            REVIEWER,
            json!({
                "id": contract_id,
                "approval_id": approval_id,
                "delegation_ref": delegation,
            }),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    contract_id
}

pub async fn review(
    running: &super::Running,
    project: &str,
    contract: &str,
    delegation: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "architecture.reviews_record",
            REVIEWER,
            json!({
                "project_id": project,
                "contract_id": contract,
                "level": "compliant",
                "delegation_ref": delegation,
                "findings": [],
                "evidence": {
                    "checks": [{
                        "check": "the project's acceptance manifest",
                        "evidence": "acceptance/programme/T.toml",
                    }],
                    "delegation_ref": delegation,
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

pub async fn close_request(running: &super::Running, project: &str, delegation: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({
                "id": project,
                "closure": "The project delivered its scope; the closure evidence is published.",
                "delegation_ref": delegation,
                "evidence": {"manifest": "acceptance/programme/T.toml"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "approval_id")
}

pub async fn close(
    pg: &super::Pg,
    running: &super::Running,
    seeded: &super::Seeded,
    project: &str,
) -> (u16, Value) {
    running
        .invoke_gated(
            pg,
            seeded.tenant,
            "projects.close",
            TOKEN,
            json!({"id": project}),
            None,
        )
        .await
}

/// `programmes.update` to `closed` at the programme's initial version.
pub async fn update_programme_closed(running: &super::Running, programme: &str) -> (u16, Value) {
    running
        .invoke(
            "programmes.update",
            TOKEN,
            json!({"id": programme, "status": "closed"}),
            Some("\"1\""),
            None,
            None,
        )
        .await
}

/// The published documents the fixture's mandatory set requires: the standard v4 project class
/// (the management set, BDD and the DoR/DoD), PMP's WBS and registers, and — because a programme
/// project is governed — TOGAF's artefact pages. The delivery contract/compliance review are
/// Phase-G rows; baseline and change control are typed rows, mapped to flags by the gate.
pub const MANDATORY_DOCUMENTS: [&str; 18] = [
    "project-brief",
    "evidence",
    "closure-review",
    "project-wbs",
    "project-registers",
    "architecture-artifact",
    "statement-of-architecture-work",
    // The standard v4 management set (the owner's full-set direction, 2026-11-28).
    "inception-analysis",
    "architecture-analysis",
    "architecture-design",
    "user-stories",
    "acceptance-criteria",
    "definition-of-ready",
    "definition-of-done",
    // The TOGAF artefact pages the mandatory set names per §8.1 (A–D deliverables).
    "benefits-diagram",
    "candidate-solutions",
    "gap-analysis",
    "project-context-diagram",
];

/// A published closure review that records no open item.
///
/// The standard's skeleton is authoring guidance under `## Open items`; published verbatim it reads
/// as an open item — correctly, under the 2026-12-11 ruling (a review must state that none
/// remains). A fixture that means "clean" therefore states `None.` in all four required sections.
pub const CLEAN_CLOSURE_REVIEW: &str = "# Closure review\n\n## Outcome vs acceptance\n\nEvery \
    acceptance criterion is met.\n\n## Evidence\n\nThe close fixture's checks and pages.\n\n\
    ## Registers\n\nEvery recorded risk, issue, assumption and dependency is in the project's \
    registers.\n\n## Open items\n\nNone.\n\n## Decision\n\nClose.\n";

/// Compose and publish one output; the standard's skeleton carries its required headings.
pub async fn publish_output(
    pg: &super::Pg,
    tenant: TenantId,
    running: &super::Running,
    project: &str,
    category: &str,
) {
    publish_output_as(pg, tenant, running, project, category, TOKEN).await;
}

/// Compose an output as `compose_login` and publish it as the fixture admin. The author
/// (`created_by`) is the composer, so this is how a fixture gives the closure an independent
/// document (SPEC_V2 §8.3's independent acceptance; conveyor#1460).
pub async fn publish_output_as(
    pg: &super::Pg,
    tenant: TenantId,
    running: &super::Running,
    project: &str,
    category: &str,
    compose_login: &str,
) {
    let body = if category == "closure-review" {
        CLEAN_CLOSURE_REVIEW.to_owned()
    } else {
        conveyor_domain::output_standard::template(category)
            .map(|template| template.skeleton)
            .unwrap_or_else(|| format!("# {category}\n\nWritten by the close gate test.\n"))
    };
    let (status, body) = running
        .invoke(
            "documents.compose",
            compose_login,
            json!({
                "title": format!("{category} of {project}"),
                "project_id": project,
                "body": body,
                "category": category,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let document = text(output(&body), "id");
    let version = output(&body)["version"].as_i64().expect("a version");
    // #2083: the publish is a decision; the fixture's approved gate is for this document.
    super::publish_gate(pg, tenant, &document).await;
    let (status, body) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": document, "publish": true}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// Compose and publish one closure-review document whose `## Open items` section is `open_items`.
///
/// The 2026-12-11 ruling: a review carrying any open item is not a closure. A test that wants the
/// server to see one publishes this second review after the clean set, so the newest published
/// review is the one under test.
pub async fn publish_closure_review(
    pg: &super::Pg,
    tenant: TenantId,
    running: &super::Running,
    project: &str,
    open_items: &str,
) {
    let _ = publish_closure_review_document(pg, tenant, running, project, open_items).await;
}

/// Compose and publish one closure-review document whose `## Open items` section is `open_items`,
/// returning its id and current version so a test can edit the published body later (CLO.3).
pub async fn publish_closure_review_document(
    pg: &super::Pg,
    tenant: TenantId,
    running: &super::Running,
    project: &str,
    open_items: &str,
) -> (String, i64) {
    let body = format!(
        "# Closure review\n\n## Outcome vs acceptance\n\nMet.\n\n## Evidence\n\nThe fixture.\n\n\
         ## Registers\n\nEvery recorded risk, issue, assumption and dependency is in the \
         project's registers.\n\n## Open items\n\n{open_items}\n\n## Decision\n\nClose.\n"
    );
    let (status, body) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({
                "title": format!("closure-review of {project}"),
                "project_id": project,
                "body": body,
                "category": "closure-review",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let document = text(output(&body), "id");
    let version = output(&body)["version"].as_i64().expect("a version");
    // #2083: the publish is a decision; the fixture's approved gate is for this document.
    super::publish_gate(pg, tenant, &document).await;
    let (status, body) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": document, "publish": true}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let version = output(&body)["version"].as_i64().expect("a version");
    (document, version)
}

/// One change register row: `change-control`'s typed evidence. A change names the baseline it
/// changes and carries its impact block (0044's CHECK).
pub async fn change_register_item(pg: &super::Pg, seeded: &super::Seeded, project: &str) {
    let project_id: Uuid = project.parse().expect("the project uuid");
    let baseline: Uuid = sqlx::query_scalar(
        "SELECT id FROM project_baseline
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'scope'
          ORDER BY taken_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's scope baseline");
    sqlx::query(
        "INSERT INTO project_register_item
            (tenant_id, project_id, kind, code, title, body, status, baseline_ref, meta)
         VALUES ($1, $2, 'change', 'CHG-1', 'A requested change', 'A change to the baseline.',
                 'open', $3, '{\"impact\": {\"scope\": \"the accepted scope widens\"}}'::jsonb)",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(baseline)
    .execute(&pg.super_pool)
    .await
    .expect("insert the change register row");
}

/// Every mandatory artefact the standard requires of the fixture project. `skip` leaves one
/// document unpublished for the refusal test. A standalone fixture publishes the programme-only
/// TOGAF pages too; an extra published document is not a defect.
pub async fn satisfy_mandatory_set(
    pg: &super::Pg,
    running: &super::Running,
    seeded: &super::Seeded,
    project: &str,
    skip: Option<&str>,
) {
    for category in MANDATORY_DOCUMENTS {
        if Some(category) == skip {
            continue;
        }
        if category == "project-brief" {
            // One required document is authored by a principal other than the close requester:
            // the closure then carries the independent acceptance the gate requires.
            publish_output_as(pg, seeded.tenant, running, project, category, REVIEWER).await;
        } else {
            publish_output(pg, seeded.tenant, running, project, category).await;
        }
    }
    change_register_item(pg, seeded, project).await;
}

/// PMP §8.4's closure-completeness rows: one accepted deliverable and the four running
/// registers (risk, issue, assumption, dependency).
pub async fn satisfy_closure_completeness(pg: &super::Pg, seeded: &super::Seeded, project: &str) {
    let project_id: Uuid = project.parse().expect("the project uuid");
    let accepted = sqlx::query(
        "UPDATE wbs_node
            SET status = 'accepted',
                evidence = '[{\"kind\": \"document\", \"id\": \"acceptance\"}]'::jsonb,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND project_id = $2 AND kind IN ('work_package', 'deliverable')",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .execute(&pg.super_pool)
    .await
    .expect("accept the deliverable");
    assert!(
        accepted.rows_affected() > 0,
        "project {project} has no work package or deliverable to accept"
    );
    for (index, (kind, status)) in [
        ("risk", "closed"),
        ("issue", "accepted"),
        ("assumption", "accepted"),
        ("dependency", "accepted"),
    ]
    .into_iter()
    .enumerate()
    {
        sqlx::query(
            "INSERT INTO project_register_item
                 (tenant_id, project_id, kind, code, title, body, status)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(seeded.tenant_id)
        .bind(project_id)
        .bind(kind)
        .bind(format!("REG-{index}"))
        .bind(format!("A {kind} entry"))
        .bind(format!(
            "The {kind} entry is recorded with its disposition."
        ))
        .bind(status)
        .execute(&pg.super_pool)
        .await
        .expect("insert a running register row");
    }
}

/// A project that meets every closure requirement, its closure gate already approved.
pub async fn closable_project(
    pg: &super::Pg,
    running: &super::Running,
    seeded: &super::Seeded,
) -> String {
    closable_project_with_delegation(pg, running, seeded)
        .await
        .0
}

/// [`closable_project`] returning the delegation the fixture created, so a test that needs a
/// second close request does not create P0 twice.
pub async fn closable_project_with_delegation(
    pg: &super::Pg,
    running: &super::Running,
    seeded: &super::Seeded,
) -> (String, String) {
    let delegation = super::delegation_ref(running, TOKEN).await;
    let project = programme_project(pg, running, seeded).await;
    charter(running, &project).await;
    baseline(pg, running, seeded, &project).await;
    let contract = contract(pg, running, seeded, &project, &delegation).await;
    review(running, &project, &contract, &delegation).await;
    satisfy_mandatory_set(pg, running, seeded, &project, None).await;
    satisfy_closure_completeness(pg, seeded, &project).await;
    let gate = close_request(running, &project, &delegation).await;
    approve(running, &gate).await;
    (project, delegation)
}

/// An approved closure decision over an approved closure asset, written directly. A standalone
/// project has no `projects.close_request` path (it refuses non-programme projects), so the
/// fixture that needs a standalone close gate writes the two rows the gate reads.
pub async fn approve_closure_gate(pg: &super::Pg, seeded: &super::Seeded, project: &str) {
    let project_id: Uuid = project.parse().expect("the project uuid");
    let asset: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset
             (tenant_id, kind, key, title, body, status, project_id, owner_user_id)
         VALUES ($1, 'closure', $2, 'Closure', 'The closure narrative.', 'approved', $3, $4)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("closure-{}", Uuid::now_v7().simple()))
    .bind(project_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the approved closure asset");
    let gate: Uuid = sqlx::query_scalar(
        "INSERT INTO approval
             (tenant_id, project_id, gate, kind, status, requested_by, meta)
         VALUES ($1, $2, 'closure', 'pm', 'approved', $3,
                 jsonb_build_object('closure_asset_id', $4::text))
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(seeded.user_id)
    .bind(asset.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the closure gate");
    // The decision names the closure-review document and revision it saw, when it already exists.
    #[derive(sqlx::FromRow)]
    struct ClosureReviewRow {
        id: Uuid,
        version: i64,
        content_hash: Option<String>,
        published_at: chrono::DateTime<chrono::Utc>,
        updated_at: chrono::DateTime<chrono::Utc>,
    }
    let document: Option<ClosureReviewRow> = sqlx::query_as(
        "SELECT id, version, content_hash, published_at, updated_at FROM document
          WHERE tenant_id = $1 AND project_id = $2::uuid AND category = 'closure-review'
            AND published_at IS NOT NULL AND status = 'active'
          ORDER BY updated_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_optional(&pg.super_pool)
    .await
    .expect("the project's published closure review");
    let via = match document {
        Some(row) => json!({
            "channel": "web",
            "closure_document": {
                "id": row.id.to_string(),
                "revision": row.version,
                // As the product records it: a document without a hash has none, not "".
                "content_hash": row.content_hash,
                "published_at": row.published_at.to_rfc3339(),
                "updated_at": row.updated_at.to_rfc3339(),
            },
        }),
        None => json!({"channel": "web"}),
    };
    sqlx::query(
        "INSERT INTO approval_decision
             (tenant_id, approval_id, approver_id, decision, decided_by_kind, via)
         VALUES ($1, $2, $3, 'approve', 'human', $4)",
    )
    .bind(seeded.tenant_id)
    .bind(gate)
    .bind(super::reviewer_id(pg).await)
    .bind(via)
    .execute(&pg.super_pool)
    .await
    .expect("insert the closure decision");
}

pub async fn project_status(running: &super::Running, project: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    text(&output(&body)["project"], "status")
}
