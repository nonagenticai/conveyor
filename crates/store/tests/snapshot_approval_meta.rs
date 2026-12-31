//! Approval metadata is published by reviewed field (#4720).
//!
//! `crates/store/src/public_approval_meta.txt` lists the fields and the form of each value. Every
//! value in these fixtures is made up.

use std::collections::BTreeSet;

use crate::common;

use conveyor_domain::{ListKind, TenantId};
use conveyor_store as store;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

const LIST: &str = include_str!("../src/public_approval_meta.txt");
const SENTENCE: &str = "a made-up sentence nobody reviewed";
const SENDER: &str = "made-up-sender";
const FEATURE: &str = "Feature: a reviewed list

  @verify=FIXTURE.1
  Scenario: the list decides
    Given a list
    When it is read
    Then it decides
";

struct Fixture {
    db: common::TestDb,
    tenant: TenantId,
    project: Uuid,
    card: Uuid,
    approver: Uuid,
}

async fn fixture() -> Fixture {
    let db = common::TestDb::fresh().await;
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('reviewed-fields', 'Reviewed fields') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Example programme') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the programme");
    let approver: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ('example-approver', 'approver@dev.invalid', 'Approver') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the approver");
    let mut tx = store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scoped tx");
    let mut project = store::project::NewProject::new("EXAMPLE", "Example project");
    project.programme_id = Some(programme);
    let project = store::project::insert_project_tx(&mut tx, tenant, &project)
        .await
        .expect("insert the project");
    let board = store::board::insert_board_tx(
        &mut tx,
        tenant,
        &store::board::NewBoard::new(project.id, "Example board"),
    )
    .await
    .expect("insert the board");
    let lane = store::list::insert_list_tx(
        &mut tx,
        tenant,
        &store::list::NewList::new(board.id, "Active", Decimal::ZERO, ListKind::Active),
    )
    .await
    .expect("insert the lane");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'feature', 'Feature')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("upsert the card type");
    let card = store::card::insert_card_tx(
        &mut tx,
        tenant,
        &store::card::NewCard {
            list_id: lane.id,
            card_type_id: card_type,
            name: "Example card".to_owned(),
            description: String::new(),
            position: Decimal::ZERO,
            parent_card_id: None,
            due_at: None,
            start_at: None,
            assignee_id: None,
            created_by: None,
            job_binding_id: None,
            feature_id: None,
            meta: json!({}),
        },
    )
    .await
    .expect("insert the card");
    tx.commit().await.expect("commit the fixture");
    Fixture {
        db,
        tenant,
        project: project.id,
        card: card.id,
        approver,
    }
}

impl Fixture {
    async fn approval(&self, gate: &str, meta: &Value) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, project_id, card_id, gate, kind, status, meta)
             VALUES ($1, $2, $3, $4, 'gate', 'approved', $5) RETURNING id",
        )
        .bind(self.tenant.as_uuid())
        .bind(self.project)
        .bind(self.card)
        .bind(gate)
        .bind(meta)
        .fetch_one(&self.db.super_pool)
        .await
        .expect("insert the approval")
    }

    async fn decision(&self, approval: Uuid, via: &Value) {
        sqlx::query(
            "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, note, via)
             VALUES ($1, $2, $3, 'approve', $4, $5)",
        )
        .bind(self.tenant.as_uuid())
        .bind(approval)
        .bind(self.approver)
        .bind(SENTENCE)
        .bind(via)
        .execute(&self.db.super_pool)
        .await
        .expect("insert the decision");
    }

    async fn snapshot(&self) -> store::snapshot::SnapshotData {
        let mut tx = store::begin_scoped_read_only(&self.db.runtime, self.tenant)
            .await
            .expect("scoped read-only tx");
        let data = store::snapshot::snapshot_tx(&mut tx, self.tenant)
            .await
            .expect("the snapshot");
        tx.rollback().await.expect("rollback");
        data
    }
}

/// The published row of `rows` whose `field` is `id`.
fn row<'a>(rows: &'a Value, field: &str, id: Uuid) -> &'a Value {
    rows.as_array()
        .into_iter()
        .flatten()
        .find(|row| row[field] == id.to_string())
        .unwrap_or_else(|| panic!("the row of {id} is published"))
}

/// The fields the reviewed list gives one group.
fn listed(group: &str) -> BTreeSet<&'static str> {
    LIST.lines()
        .filter_map(|line| line.strip_prefix(group)?.strip_prefix(' '))
        .filter_map(|line| line.split_whitespace().next())
        .collect()
}

fn fields(value: &Value) -> BTreeSet<&str> {
    value
        .as_object()
        .into_iter()
        .flatten()
        .map(|(field, _)| field.as_str())
        .collect()
}

/// One valid value for every reviewed field of `approval.meta`.
fn listed_meta(project: Uuid) -> Value {
    let id = Uuid::now_v7().to_string();
    json!({
        "target": format!("project/{project}/close"),
        "subject_kind": "contract",
        "subject_id": id,
        "charter_asset_id": id,
        "closure_asset_id": id,
        "delegation_ref": id,
        "change_id": id,
        "taken_by": id,
        "evidence": [{"kind": "baseline", "id": id}],
    })
}

/// `meta` with free text beside the reviewed fields.
fn with_free_text(meta: &Value) -> Value {
    let mut meta = meta.clone();
    for field in [
        "description",
        "reason",
        "evidence_waiver",
        "proposed_answer",
    ] {
        meta[field] = json!(SENTENCE);
    }
    meta["proposed_input"] = json!({"body": SENTENCE});
    meta
}

/// @verify=APPMETA.1
#[tokio::test]
async fn only_listed_fields_are_published() {
    let f = fixture().await;
    let public = listed_meta(f.project);
    let delegation = Uuid::now_v7().to_string();
    let via = json!({"channel": "mcp", "delegation_ref": delegation, "sender_ref": SENDER});
    let closure = f.approval("closure", &with_free_text(&public)).await;
    f.decision(closure, &via).await;
    let board = f
        .approval("architecture_board", &with_free_text(&public))
        .await;
    f.decision(board, &via).await;

    let data = f.snapshot().await;
    for rows in [
        &data.work["approvals"],
        &data.architecture["board_decisions"],
    ] {
        assert_eq!(row(rows, "id", board)["meta"], public);
    }
    assert_eq!(row(&data.work["approvals"], "id", closure)["meta"], public);
    let decision = row(&data.work["approval_decisions"], "approval_id", closure);
    assert_eq!(
        decision["via"],
        json!({"channel": "mcp", "delegation_ref": delegation})
    );
    let decisions = &row(&data.architecture["board_decisions"], "id", board)["decisions"];
    assert_eq!(decisions[0]["decision"], "approve");
    assert!(decisions[0].get("note").is_none(), "{decisions}");
    for section in [&data.work, &data.architecture] {
        let text = section.to_string();
        assert!(!text.contains(SENTENCE), "free text is withheld");
        assert!(
            !text.contains(SENDER),
            "the transport reference is withheld"
        );
    }
}

/// @verify=APPMETA.2
#[tokio::test]
async fn an_unlisted_field_is_off() {
    let f = fixture().await;
    let id = Uuid::now_v7().to_string();
    let mut meta = listed_meta(f.project);
    // Values of a public form: only the field name decides here.
    meta["field_of_tomorrow"] = json!(id);
    meta["evidence"][0]["field_of_tomorrow"] = json!(id);
    meta["evidence"][0]["evidence"] = json!({"ref": id, "field_of_tomorrow": [id]});
    let approval = f.approval("closure", &meta).await;
    f.decision(
        approval,
        &json!({"channel": "web", "delegation_ref": id, "field_of_tomorrow": id}),
    )
    .await;

    let data = f.snapshot().await;
    let published = &row(&data.work["approvals"], "id", approval)["meta"];
    assert_eq!(fields(published), listed("meta"));
    let via = &row(&data.work["approval_decisions"], "approval_id", approval)["via"];
    assert_eq!(fields(via), listed("via"));
    assert_eq!(
        published["evidence"],
        json!([{"kind": "baseline", "id": meta["evidence"][0]["id"], "evidence": {"ref": id}}])
    );
    assert!(!data.work.to_string().contains("field_of_tomorrow"));
}

/// @verify=APPMETA.3
#[tokio::test]
async fn the_stored_approval_is_unchanged() {
    let f = fixture().await;
    let meta = with_free_text(&listed_meta(f.project));
    let approval = f.approval("closure", &meta).await;

    let data = f.snapshot().await;
    let stored: Value = sqlx::query_scalar("SELECT meta FROM approval WHERE id = $1")
        .bind(approval)
        .fetch_one(&f.db.super_pool)
        .await
        .expect("the stored metadata");
    assert_eq!(stored, meta, "the server still decides on the whole record");
    let published = &row(&data.work["approvals"], "id", approval)["meta"];
    assert_ne!(
        *published, stored,
        "the projection is what the rule changes"
    );
}

/// @verify=APPMETA.4
#[tokio::test]
async fn evidence_keeps_references_only() {
    let f = fixture().await;
    let id = Uuid::now_v7().to_string();
    let sha = "0123456789abcdef0123456789abcdef01234567";
    let raw = json!([
        {"kind": "baseline", "id": id, "note": SENTENCE},
        {"ref": SENTENCE, "path": "docs/example/file.md"},
        {"evidence": [{"sha": sha, "ref": SENTENCE}, [SENTENCE, "#12"]]},
        {"run_id": SENTENCE},
        SENTENCE,
    ]);
    let public = json!([
        {"kind": "baseline", "id": id},
        {"path": "docs/example/file.md"},
        {"evidence": [{"sha": sha}, ["#12"]]},
        "withheld",
        "withheld",
    ]);
    let board = f
        .approval("architecture_board", &json!({"evidence": raw}))
        .await;
    let demo = f.approval("cadences.demo", &json!({"evidence": raw})).await;

    let data = f.snapshot().await;
    for rows in [
        &data.work["approvals"],
        &data.architecture["board_decisions"],
    ] {
        assert_eq!(row(rows, "id", board)["meta"]["evidence"], public);
    }
    assert_eq!(
        row(&data.msp["demo_credits"], "id", demo)["evidence"],
        public
    );
    for section in [&data.work, &data.architecture, &data.msp] {
        assert!(!section.to_string().contains(SENTENCE));
    }
}

/// @verify=APPMETA.5
#[tokio::test]
async fn a_verified_dod_row_stays_verified() {
    let f = fixture().await;
    let mut tx = store::begin_scoped(&f.db.owner, f.tenant)
        .await
        .expect("scoped tx");
    let met = json!({"met": true, "evidence": "a made-up reason"});
    store::work_package_spec::upsert_tx(
        &mut tx,
        f.tenant,
        f.card,
        &store::work_package_spec::NewWorkPackageSpec {
            story_persona: "a reader".to_owned(),
            story_action: "read the list".to_owned(),
            story_benefit: "the list is known".to_owned(),
            feature: FEATURE.to_owned(),
            dor: json!({
                "independent": met, "negotiable": met, "valuable": met,
                "estimable": met, "small": met, "testable": met,
            }),
        },
    )
    .await
    .expect("insert the specification");
    tx.commit().await.expect("commit the specification");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status, scenario_keys,
                          work_package_spec_version)
         VALUES ($1, $2, $3, 'succeeded', ARRAY['the-list-decides']::text[],
                 (SELECT version FROM work_package_spec WHERE tenant_id = $1 AND card_id = $2))
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.card)
    .bind(f.project)
    .fetch_one(&f.db.super_pool)
    .await
    .expect("insert the succeeded run");
    f.approval(
        "card_done",
        &json!({
            "evidence": [
                {"scenario": "the-list-decides", "run_id": run, "note": SENTENCE},
                {"scenario": "FIXTURE.1", "run_id": run, "ref": SENTENCE},
            ],
            "evidence_source": "executed",
        }),
    )
    .await;

    let data = f.snapshot().await;
    let card = row(&data.work["cards"], "id", f.card);
    assert_eq!(
        card["spec"]["dod"],
        json!([{
            "scenario": "the-list-decides",
            "verified": true,
            "source": "executed",
            "evidence": [
                {"scenario": "the-list-decides", "run_id": run},
                {"scenario": "FIXTURE.1", "run_id": run},
            ],
        }])
    );
    assert!(!data.work.to_string().contains(SENTENCE));
}
