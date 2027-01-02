//! The published outputs index and pages agree with the export's capability lists (#4809).
//!
//! `crates/pack/src/outputs.rs` applies the same unlisted sets and whole-value matching as
//! `crates/store/src/published_capability.rs`: an author and owner an unlisted agent acts under
//! are emptied, an approval the export leaves out empties the gate, a listed row keeps every
//! field, free text and stored rows stay unchanged, and the live view agrees with the pack.
//!
//! `cargo test -p conveyor-pack --test integration outputs_agreement`.

use crate::common;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use conveyor_domain::TenantId;
use conveyor_pack::live::{SiteArgs, site_view, site_view_page};
use conveyor_pack::outputs::{read_outputs_inputs, render_outputs, write_outputs, write_rendered};
use conveyor_store::approval::{NewApproval, insert_approval_tx};
use conveyor_store::begin_scoped;
use conveyor_store::capability::{
    NewAgent, NewCapability, create_agent_tx, create_capability_tx, publish_capability_tx,
};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool};
use uuid::Uuid;

const GENERATED_AT: &str = "2027-01-02T00:00:00Z";
const DRAFT_CODE: &str = "draftcap";
const DRAFT_AGENT: &str = "draft-agent-one";
const LISTED_CODE: &str = "publishedcap";
const LISTED_AGENT: &str = "listed-agent";
const HUMAN_NAME: &str = "draft-agent-one observer";

/// One tenant with a draft capability and agent, a published capability and agent, two
/// approvals, four published outputs and two attachments.
struct Fixture {
    db: common::TestDb,
    tenant_uuid: Uuid,
    tenant: TenantId,
    project: Uuid,
    dropped_approval: Uuid,
    kept_approval: Uuid,
    draft_doc: Uuid,
    listed_doc: Uuid,
    human_doc: Uuid,
    structured_doc: Uuid,
}

async fn principal(pool: &PgPool, tenant: Uuid, key: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM app_user WHERE oidc_subject = 'agent:' || $1::text || ':' || $2",
    )
    .bind(tenant)
    .bind(key)
    .fetch_one(pool)
    .await
    .expect("the agent's principal")
}

async fn insert_gate(pool: &PgPool, tenant: TenantId, project: Uuid, target: Uuid) -> Uuid {
    let mut tx = begin_scoped(pool, tenant).await.expect("scope");
    let mut approval = NewApproval::new("capabilities.publish", "human_approval");
    approval.project_id = Some(project);
    approval.meta = json!({"target": target.to_string()});
    let approval = insert_approval_tx(&mut tx, tenant, &approval)
        .await
        .expect("insert the approval");
    tx.commit().await.expect("commit the approval");
    approval.id
}

#[allow(clippy::too_many_arguments)]
async fn insert_document(
    pool: &PgPool,
    tenant: Uuid,
    project: Uuid,
    id: Uuid,
    title: &str,
    body: &str,
    created_by: Uuid,
    gate: &str,
) {
    sqlx::query(
        "INSERT INTO document
             (id, tenant_id, project_id, kind, title, status, body, meta, publishable, category,
              unit, created_by, published_at)
         VALUES ($1, $2, $3, 'document', $4, 'active', $5, $6, true, 'evidence', 'S02', $7, now())",
    )
    .bind(id)
    .bind(tenant)
    .bind(project)
    .bind(title)
    .bind(body)
    .bind(json!({"gate": gate}))
    .bind(created_by)
    .execute(pool)
    .await
    .expect("insert the document");
}

async fn insert_attachment(
    pool: &PgPool,
    tenant: Uuid,
    project: Uuid,
    id: Uuid,
    parent: Uuid,
    filename: &str,
) {
    sqlx::query(
        "INSERT INTO document
             (id, tenant_id, project_id, parent_document_id, kind, title, status, meta, publishable)
         VALUES ($1, $2, $3, $4, 'attachment', $5, 'active', $6, true)",
    )
    .bind(id)
    .bind(tenant)
    .bind(project)
    .bind(parent)
    .bind(filename)
    .bind(json!({"content_type": "image/png", "size_bytes": 12}))
    .execute(pool)
    .await
    .expect("insert the attachment");
}

async fn fixture(slug: &str) -> Fixture {
    let db = common::TestDb::fresh().await;
    let tenant_uuid: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
            .bind(slug)
            .bind(format!("Outputs agreement {slug}"))
            .fetch_one(&db.super_pool)
            .await
            .expect("tenant");
    let tenant = TenantId::from_uuid(tenant_uuid).expect("non-nil tenant");
    let human: Uuid =
        sqlx::query_scalar("INSERT INTO app_user (display_name) VALUES ($1) RETURNING id")
            .bind(HUMAN_NAME)
            .fetch_one(&db.super_pool)
            .await
            .expect("human");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Programme') RETURNING id",
    )
    .bind(tenant_uuid)
    .fetch_one(&db.super_pool)
    .await
    .expect("programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'S02', 'Skeleton', $2) RETURNING id",
    )
    .bind(tenant_uuid)
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("project");

    // One draft capability with an active agent, and one published capability with an active
    // agent. Only the capability's publication decides whether its agent is listed.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let draft = create_capability_tx(
        &mut tx,
        tenant,
        &NewCapability {
            code: DRAFT_CODE.to_owned(),
            label: "Draft capability".to_owned(),
            description: "Draft".to_owned(),
            status: "draft".to_owned(),
            meta: json!({}),
            ..NewCapability::default()
        },
    )
    .await
    .expect("draft capability");
    let agent = |capability_id: Uuid, key: &str| NewAgent {
        capability_id,
        key: key.to_owned(),
        status: "active".to_owned(),
        model_ref: "router/medium".to_owned(),
        prompt_ref: None,
        params: json!({}),
        allowed_actions: Vec::new(),
        max_iterations: 1,
        timeout_secs: 60,
    };
    create_agent_tx(&mut tx, tenant, &agent(draft.id, DRAFT_AGENT))
        .await
        .expect("draft agent");
    let published = create_capability_tx(
        &mut tx,
        tenant,
        &NewCapability {
            code: LISTED_CODE.to_owned(),
            label: "Published capability".to_owned(),
            description: "Published".to_owned(),
            status: "draft".to_owned(),
            meta: json!({}),
            ..NewCapability::default()
        },
    )
    .await
    .expect("published capability");
    let published = publish_capability_tx(&mut tx, tenant, published.id, published.version)
        .await
        .expect("publish capability");
    create_agent_tx(&mut tx, tenant, &agent(published.id, LISTED_AGENT))
        .await
        .expect("listed agent");
    tx.commit().await.expect("commit the capabilities");

    let draft_principal = principal(&db.super_pool, tenant_uuid, DRAFT_AGENT).await;
    let listed_principal = principal(&db.super_pool, tenant_uuid, LISTED_AGENT).await;
    let dropped_approval = insert_gate(&db.super_pool, tenant, project, draft.id).await;
    let kept_approval = insert_gate(&db.super_pool, tenant, project, published.id).await;

    let draft_doc = Uuid::now_v7();
    let listed_doc = Uuid::now_v7();
    let human_doc = Uuid::now_v7();
    let structured_doc = Uuid::now_v7();
    insert_document(
        &db.super_pool,
        tenant_uuid,
        project,
        draft_doc,
        &format!("Draft author output {DRAFT_CODE} {DRAFT_AGENT}"),
        &format!("Body mentioning {DRAFT_CODE} and {DRAFT_AGENT}."),
        draft_principal,
        &dropped_approval.to_string(),
    )
    .await;
    insert_document(
        &db.super_pool,
        tenant_uuid,
        project,
        listed_doc,
        "Listed output",
        "Plain body.",
        listed_principal,
        &kept_approval.to_string(),
    )
    .await;
    // A gate that shares all but the last character of the unlisted approval id, and a human
    // author name that contains the unlisted agent's name.
    let dropped_text = dropped_approval.to_string();
    let similar_gate = format!(
        "{}{}",
        &dropped_text[..35],
        if dropped_text.ends_with('0') {
            '1'
        } else {
            '0'
        }
    );
    insert_document(
        &db.super_pool,
        tenant_uuid,
        project,
        human_doc,
        "Human output",
        "Human body.",
        human,
        &similar_gate,
    )
    .await;
    insert_document(
        &db.super_pool,
        tenant_uuid,
        project,
        structured_doc,
        "Structured gate output",
        "Structured body.",
        human,
        &format!("approval:{dropped_approval}"),
    )
    .await;
    insert_attachment(
        &db.super_pool,
        tenant_uuid,
        project,
        Uuid::now_v7(),
        draft_doc,
        &format!("{DRAFT_CODE}-{DRAFT_AGENT}.png"),
    )
    .await;
    insert_attachment(
        &db.super_pool,
        tenant_uuid,
        project,
        Uuid::now_v7(),
        listed_doc,
        "listed-diagram.png",
    )
    .await;

    Fixture {
        db,
        tenant_uuid,
        tenant,
        project,
        dropped_approval,
        kept_approval,
        draft_doc,
        listed_doc,
        human_doc,
        structured_doc,
    }
}

fn index_value(js: &str) -> Value {
    let body = js
        .strip_prefix("window.CONVEYOR_OUTPUTS = ")
        .and_then(|rest| rest.strip_suffix(";\n"))
        .expect("the outputs.js shape");
    serde_json::from_str(body).expect("the index is JSON")
}

fn row<'a>(index: &'a Value, id: Uuid) -> &'a Value {
    index["outputs"]
        .as_array()
        .expect("an outputs array")
        .iter()
        .find(|row| row["id"] == id.to_string())
        .unwrap_or_else(|| panic!("the index carries {id}"))
}

async fn write_pack(f: &Fixture) -> (PathBuf, String) {
    let out = std::env::temp_dir().join(format!("conveyor-outagr-{}", Uuid::now_v7()));
    let count = write_outputs(&f.db.runtime, f.tenant, GENERATED_AT, &out)
        .await
        .expect("write the outputs");
    assert_eq!(count, 4, "four published outputs");
    let index = std::fs::read_to_string(out.join("outputs.js")).expect("outputs.js");
    (out, index)
}

fn page(out: &Path, id: Uuid) -> String {
    std::fs::read_to_string(out.join(format!("output-{id}.html"))).expect("the output page")
}

async fn stored(pool: &PgPool, tenant: Uuid) -> Vec<(String, Value)> {
    let mut tables = Vec::new();
    for table in ["document", "capability", "capability_agent", "approval"] {
        let sql = format!(
            "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.id), '[]'::jsonb)
               FROM {table} t WHERE t.tenant_id = $1"
        );
        let rows: Value = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(tenant)
            .fetch_one(pool)
            .await
            .unwrap_or_else(|error| panic!("{table}: {error}"));
        tables.push((table.to_owned(), rows));
    }
    let users: Value = sqlx::query_scalar(
        "SELECT COALESCE(jsonb_agg(to_jsonb(t) ORDER BY t.id), '[]'::jsonb) FROM app_user t",
    )
    .fetch_one(pool)
    .await
    .expect("app_user");
    tables.push(("app_user".to_owned(), users));
    tables
}

/// @verify=OUTAGR.1
#[tokio::test]
async fn the_outputs_empty_an_unlisted_agents_author() {
    let f = fixture("outagr-one").await;
    let (out, js) = write_pack(&f).await;
    let index = index_value(&js);

    let draft = row(&index, f.draft_doc);
    assert!(
        draft["author"].is_null(),
        "an unlisted agent's name is emptied: {draft}"
    );
    assert!(
        draft["provenance"]["owner"].is_null(),
        "the provenance owner is emptied too: {draft}"
    );
    let draft_page = page(&out, f.draft_doc);
    assert!(
        draft_page.contains("data-provenance-owner=\"unrecorded\""),
        "the page records no owner: {draft_page}"
    );

    let listed = row(&index, f.listed_doc);
    assert_eq!(listed["author"], LISTED_AGENT, "{listed}");
    assert_eq!(listed["provenance"]["owner"], LISTED_AGENT, "{listed}");
    let listed_page = page(&out, f.listed_doc);
    assert!(
        listed_page.contains(&format!("data-provenance-owner=\"{LISTED_AGENT}\"")),
        "the listed agent keeps its credit: {listed_page}"
    );
    assert!(listed_page.contains(LISTED_AGENT), "{listed_page}");
}

/// @verify=OUTAGR.2
#[tokio::test]
async fn the_outputs_empty_a_gate_the_export_leaves_out() {
    let f = fixture("outagr-two").await;
    let (out, js) = write_pack(&f).await;
    let index = index_value(&js);

    let draft = row(&index, f.draft_doc);
    assert!(
        draft["provenance"]["gate"].is_null(),
        "the dropped approval's gate is emptied: {draft}"
    );
    let draft_page = page(&out, f.draft_doc);
    assert!(
        draft_page.contains("data-provenance-gate=\"unrecorded\""),
        "the page records no gate: {draft_page}"
    );
    assert!(
        !js.contains(&f.dropped_approval.to_string()),
        "the index names no dropped approval: {js}"
    );
    assert!(
        !draft_page.contains(&f.dropped_approval.to_string()),
        "the page names no dropped approval: {draft_page}"
    );

    let structured = row(&index, f.structured_doc);
    assert!(
        structured["provenance"]["gate"].is_null(),
        "a structured reference to the dropped approval is emptied: {structured}"
    );
    let structured_page = page(&out, f.structured_doc);
    assert!(
        structured_page.contains("data-provenance-gate=\"unrecorded\""),
        "{structured_page}"
    );

    let listed = row(&index, f.listed_doc);
    assert_eq!(
        listed["provenance"]["gate"],
        f.kept_approval.to_string(),
        "the kept approval stays: {listed}"
    );
    let listed_page = page(&out, f.listed_doc);
    assert!(
        listed_page.contains(&format!("data-provenance-gate=\"{}\"", f.kept_approval)),
        "{listed_page}"
    );
}

/// @verify=OUTAGR.3
#[tokio::test]
async fn similar_names_and_ids_stay_unchanged() {
    let f = fixture("outagr-three").await;
    let (out, js) = write_pack(&f).await;
    let index = index_value(&js);

    let human = row(&index, f.human_doc);
    assert_eq!(
        human["author"], HUMAN_NAME,
        "a name that only contains an unlisted agent's name stays: {human}"
    );
    assert_eq!(human["provenance"]["owner"], HUMAN_NAME, "{human}");
    let dropped = f.dropped_approval.to_string();
    let similar = format!(
        "{}{}",
        &dropped[..35],
        if dropped.ends_with('0') { '1' } else { '0' }
    );
    assert_eq!(
        human["provenance"]["gate"], similar,
        "an id that only shares part of the unlisted id stays: {human}"
    );
    let human_page = page(&out, f.human_doc);
    assert!(human_page.contains(HUMAN_NAME), "{human_page}");
    assert!(
        human_page.contains(&format!("data-provenance-gate=\"{similar}\"")),
        "{human_page}"
    );

    // A row about listed rows keeps every field.
    let listed = row(&index, f.listed_doc);
    assert_eq!(listed["title"], "Listed output", "{listed}");
    assert_eq!(listed["project_id"], f.project.to_string(), "{listed}");
    assert_eq!(listed["project_key"], "S02", "{listed}");
    assert_eq!(listed["project_name"], "Skeleton", "{listed}");
    assert_eq!(listed["category"], "evidence", "{listed}");
    assert_eq!(listed["unit"], "S02", "{listed}");
    assert_eq!(listed["author"], LISTED_AGENT, "{listed}");
    assert_eq!(
        listed["path"],
        format!("docs/output-{}.html", f.listed_doc),
        "{listed}"
    );
    assert_eq!(listed["provenance"]["kind"], "evidence", "{listed}");
    assert_eq!(listed["provenance"]["status"], "active", "{listed}");
    assert_eq!(listed["provenance"]["owner"], LISTED_AGENT, "{listed}");
    assert_eq!(
        listed["provenance"]["gate"],
        f.kept_approval.to_string(),
        "{listed}"
    );
    let attachments = listed["attachments"].as_array().expect("attachments");
    assert_eq!(attachments.len(), 1, "{listed}");
    assert_eq!(attachments[0]["filename"], "listed-diagram.png", "{listed}");
    assert_eq!(attachments[0]["content_type"], "image/png", "{listed}");
    assert_eq!(attachments[0]["size_bytes"], json!(12), "{listed}");
    let listed_page = page(&out, f.listed_doc);
    assert!(listed_page.contains("listed-diagram.png"), "{listed_page}");
    assert!(
        listed_page.contains("data-provenance-kind=\"evidence\""),
        "{listed_page}"
    );
}

/// @verify=OUTAGR.4
#[tokio::test]
async fn free_text_and_the_stored_rows_stay_unchanged() {
    let f = fixture("outagr-four").await;
    let before = stored(&f.db.super_pool, f.tenant_uuid).await;
    let (out, js) = write_pack(&f).await;
    let index = index_value(&js);

    let draft = row(&index, f.draft_doc);
    assert_eq!(
        draft["title"],
        format!("Draft author output {DRAFT_CODE} {DRAFT_AGENT}"),
        "free text keeps its words: {draft}"
    );
    let attachments = draft["attachments"].as_array().expect("attachments");
    assert_eq!(
        attachments[0]["filename"],
        format!("{DRAFT_CODE}-{DRAFT_AGENT}.png"),
        "an attachment's name is free text: {draft}"
    );
    let draft_page = page(&out, f.draft_doc);
    assert!(draft_page.contains(DRAFT_CODE), "{draft_page}");
    assert!(draft_page.contains(DRAFT_AGENT), "{draft_page}");
    assert!(
        draft_page.contains(&format!("{DRAFT_CODE}-{DRAFT_AGENT}.png")),
        "{draft_page}"
    );

    let after = stored(&f.db.super_pool, f.tenant_uuid).await;
    assert_eq!(
        after, before,
        "the render changes no stored document, capability, agent, approval or user row"
    );
}

/// @verify=OUTAGR.5
#[tokio::test]
async fn the_live_view_agrees_like_the_written_pack() {
    let f = fixture("outagr-five").await;
    let view = site_view(
        &f.db.runtime,
        SiteArgs {
            tenant: f.tenant,
            tenant_slug: "outagr-five",
            issues: json!({
                "schema": "issue-registry/v1",
                "provenance": {"tenant": "outagr-five", "source": "github:nonagenticai/conveyor"},
                "issues": [],
            }),
            rework: None,
            feedback_url: "https://example.test/feedback",
            git_sha: "unknown",
            build_time: "2027-01-02T00:00:00Z",
        },
    )
    .await
    .expect("the live view");

    let inputs = read_outputs_inputs(&f.db.runtime, f.tenant)
        .await
        .expect("the outputs inputs");
    let (index, pages) = render_outputs(
        &inputs.records,
        &inputs.projects,
        &inputs.attachments,
        &inputs.names,
        &inputs.unlisted,
        &view.generated_at,
        None,
    )
    .expect("the written render");
    let out = std::env::temp_dir().join(format!("conveyor-outagr-live-{}", Uuid::now_v7()));
    let written: HashMap<Uuid, String> = pages.clone();
    write_rendered(&out, &index, &pages).expect("write the rendered pack");

    assert_eq!(
        view.outputs_js, index,
        "the live index is byte-identical to the written index"
    );
    let written_index = index_value(&index);
    let draft = row(&written_index, f.draft_doc);
    assert!(draft["author"].is_null(), "{draft}");
    assert!(draft["provenance"]["gate"].is_null(), "{draft}");
    assert!(
        !index.contains(&f.dropped_approval.to_string()),
        "the written index names no dropped approval: {index}"
    );
    for id in [f.draft_doc, f.listed_doc, f.human_doc, f.structured_doc] {
        let live_page = site_view_page(&f.db.runtime, &view, id)
            .await
            .expect("the live page")
            .expect("a page for the published output");
        assert_eq!(
            Some(&live_page),
            written.get(&id),
            "the live page for {id} is byte-identical to the written page"
        );
        assert_eq!(
            live_page,
            std::fs::read_to_string(out.join(format!("output-{id}.html"))).expect("the page"),
            "the written page is on disk"
        );
    }
}
