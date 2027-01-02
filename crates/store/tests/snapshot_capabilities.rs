//! The public export lists published capabilities (#4752).
//!
//! Both capability lists and the agent list follow publication, a retired capability stays on
//! record, and no other exported row names a capability or agent the lists do not carry.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::actions::{NewDepartment, department_create};
use conveyor_store::approval::{NewApproval, insert_approval_tx};
use conveyor_store::capability::{
    NewAgent, NewCapability, create_agent_tx, create_capability_tx, publish_capability_tx,
    retire_capability_tx,
};
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use conveyor_store::snapshot::{SnapshotData, snapshot_tx};
use conveyor_store::{begin_scoped, begin_scoped_read_only};
use serde_json::{Value, json};
use uuid::Uuid;

/// One capability with its agent.
struct Capability {
    id: Uuid,
    version: i64,
    agent: Uuid,
    code: &'static str,
    agent_key: &'static str,
}

/// The rows of the other sections that name one capability.
struct Named {
    process: Uuid,
    step: Uuid,
    run: Uuid,
    binding: Uuid,
    job: Uuid,
    profile: Uuid,
    link: Uuid,
    card: Uuid,
    approval: Uuid,
    review: Uuid,
    unit: Uuid,
}

struct Fixture {
    db: support::TestDb,
    seeded: support::Seeded,
    tenant: TenantId,
}

async fn fixture(slug: &str) -> Fixture {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, slug).await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil tenant");
    Fixture { db, seeded, tenant }
}

async fn capability(
    f: &Fixture,
    code: &'static str,
    agent_key: &'static str,
    status: &str,
    parent_id: Option<Uuid>,
) -> Capability {
    let mut tx = begin_scoped(&f.db.runtime, f.tenant).await.expect("scope");
    // A capability becomes active through its publication only.
    let first_status = if status == "active" { "draft" } else { status };
    let mut row = create_capability_tx(
        &mut tx,
        f.tenant,
        &NewCapability {
            parent_id,
            code: code.to_owned(),
            label: format!("Label of {code}"),
            description: format!("Description of {code}"),
            status: first_status.to_owned(),
            meta: json!({}),
            ..NewCapability::default()
        },
    )
    .await
    .expect("create the capability");
    if status == "active" {
        row = publish_capability_tx(&mut tx, f.tenant, row.id, row.version)
            .await
            .expect("publish the capability");
    }
    let agent = create_agent_tx(
        &mut tx,
        f.tenant,
        &NewAgent {
            capability_id: row.id,
            key: agent_key.to_owned(),
            status: "active".to_owned(),
            model_ref: "router/medium".to_owned(),
            prompt_ref: None,
            params: json!({}),
            allowed_actions: Vec::new(),
            max_iterations: 1,
            timeout_secs: 60,
        },
    )
    .await
    .expect("create the agent");
    tx.commit().await.expect("commit the capability");
    Capability {
        id: row.id,
        version: row.version,
        agent: agent.id,
        code,
        agent_key,
    }
}

/// One row of every section that names a capability. `tag` keeps the rows' own names free of the
/// capability's code, so a match in the export can only be a reference.
async fn named_rows(f: &Fixture, capability: &Capability, tag: &str) -> Named {
    let pool = &f.db.super_pool;
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title, capability_id)
         VALUES ($1, $2, $2, $3) RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(format!("process-{tag}"))
    .bind(capability.id)
    .fetch_one(pool)
    .await
    .expect("insert the process");
    let step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step
             (tenant_id, process_id, position, action, capability_id, process_agent_id)
         VALUES ($1, $2, 1, 'cards.get', $3, $4) RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(process)
    .bind(capability.id)
    .bind(capability.agent)
    .fetch_one(pool)
    .await
    .expect("insert the process step");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, process_id, capability_id, capability_agent_id,
                          status)
         VALUES ($1, $2, $3, $4, $5, 'succeeded') RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(f.seeded.project)
    .bind(process)
    .bind(capability.id)
    .bind(capability.agent)
    .fetch_one(pool)
    .await
    .expect("insert the run");
    let profile: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference, capabilities)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(f.seeded.programme)
    .bind(format!("BEN-{tag}"))
    .bind(json!([capability.code, "a phrase of its own"]))
    .fetch_one(pool)
    .await
    .expect("insert the benefit profile");
    let link: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_link (tenant_id, programme_id, output_ref, capability_ref,
                                   operational_outcome, benefit_id, strategic_objective)
         VALUES ($1, $2, 'output', $3, 'outcome', $4, 'objective') RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(f.seeded.programme)
    .bind(capability.code)
    .bind(profile)
    .fetch_one(pool)
    .await
    .expect("insert the benefit link");
    // The agent's own principal, whose display name is the agent's key. A capability agent is a
    // member so `assignee_name` can carry its name; the capability's publication decides whether
    // it stays. The card's author is a human member and its type is public, so the pack describes
    // the card and only the capability rule empties what an unpublished capability owns.
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role)
         SELECT $1::uuid, u.id, 'member' FROM app_user u
          WHERE u.oidc_subject = 'agent:' || $1::uuid::text || ':' || $2::text
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(f.seeded.tenant)
    .bind(capability.agent_key)
    .execute(pool)
    .await
    .expect("make the capability agent a member");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(f.seeded.tenant)
    .bind(f.seeded.user)
    .execute(pool)
    .await
    .expect("make the card author a member");
    let public_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'development_chore', 'Chore')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label RETURNING id",
    )
    .bind(f.seeded.tenant)
    .fetch_one(pool)
    .await
    .expect("upsert the public card type");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position,
                           assignee_id, created_by)
         SELECT $1::uuid, $2::uuid, $3::uuid, $4::uuid, $5::text, 2048, u.id, $7::uuid
           FROM app_user u
          WHERE u.oidc_subject = 'agent:' || $1::uuid::text || ':' || $6::text
         RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(f.seeded.board)
    .bind(f.seeded.list)
    .bind(public_type)
    .bind(format!("Card {tag}"))
    .bind(capability.agent_key)
    .bind(f.seeded.user)
    .fetch_one(pool)
    .await
    .expect("insert the assigned card");

    let mut tx = begin_scoped(&f.db.runtime, f.tenant).await.expect("scope");
    let mut approval = NewApproval::new("capabilities.publish", "human_approval");
    approval.project_id = Some(f.seeded.project);
    approval.meta = json!({
        "target": capability.id.to_string(),
        "description": format!("Publish {}", capability.code),
    });
    let approval = insert_approval_tx(&mut tx, f.tenant, &approval)
        .await
        .expect("insert the approval");
    let industry = industry_create_tx(
        &mut tx,
        f.tenant,
        &NewIndustry {
            key: format!("industry_{tag}"),
            name: format!("Industry {tag}"),
            meta: json!({}),
        },
    )
    .await
    .expect("insert the industry");
    let department = department_create(
        &mut tx,
        f.tenant,
        &NewDepartment {
            name: &format!("department {tag}"),
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("insert the department");
    let job = job_create_tx(
        &mut tx,
        f.tenant,
        &NewJob {
            job_key: format!("job_{tag}"),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: format!("Job {tag}"),
            status: "active".to_owned(),
            definition: json!({"charter": "One bounded task.", "capabilities": [capability.code]}),
            meta: json!({}),
            departments: vec![PlacementIn {
                department_id: department.id,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("insert the job");
    let release = job_release_publish_tx(&mut tx, f.tenant, job.id)
        .await
        .expect("publish the release");
    let binding = job_binding_create_tx(
        &mut tx,
        f.tenant,
        &NewBinding {
            job_id: job.id,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(capability.agent),
            capability_id: Some(capability.id),
            meta: json!({}),
            status: BindingStatus::Active,
        },
        &Registry::builtin(),
    )
    .await
    .expect("insert the binding");
    tx.commit().await.expect("commit the named rows");
    sqlx::query(
        "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision)
         VALUES ($1, $2, $3, 'approve')",
    )
    .bind(f.seeded.tenant)
    .bind(approval.id)
    .bind(f.seeded.user)
    .execute(pool)
    .await
    .expect("insert the decision");
    let (review, unit) = reviewed_rows(f, capability, approval.id, tag).await;
    Named {
        process,
        step,
        run,
        binding: binding.id,
        job: job.id,
        profile,
        link,
        card,
        approval: approval.id,
        review,
        unit,
    }
}

/// A tranche review and a closed delivery unit the capability's agent reviewed. The review names
/// its reviewer beside an id; the closure carries the name alone.
async fn reviewed_rows(
    f: &Fixture,
    capability: &Capability,
    approval: Uuid,
    tag: &str,
) -> (Uuid, Uuid) {
    let pool = &f.db.super_pool;
    let principal: Uuid = sqlx::query_scalar(
        "SELECT id FROM app_user WHERE oidc_subject = 'agent:' || $1::uuid::text || ':' || $2",
    )
    .bind(f.seeded.tenant)
    .bind(capability.agent_key)
    .fetch_one(pool)
    .await
    .expect("the agent's principal");
    let review: Uuid = sqlx::query_scalar(
        "WITH tranche AS (
             INSERT INTO programme_tranche (tenant_id, programme_id, number)
             SELECT $1, $2, count(*)::int + 40 FROM programme_tranche WHERE tenant_id = $1
             RETURNING id)
         INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence, reviewed_by)
         SELECT $1, tranche.id, 'continue', '{\"seen\": true}'::jsonb, $3 FROM tranche
         RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(f.seeded.programme)
    .bind(principal)
    .fetch_one(pool)
    .await
    .expect("insert the tranche review");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, project_type_code, owner_user_id)
         SELECT tenant_id, $2, $2, programme_id, project_type_code, owner_user_id
           FROM project WHERE id = $1
         RETURNING id",
    )
    .bind(f.seeded.project)
    .bind(format!("unit-{tag}"))
    .fetch_one(pool)
    .await
    .expect("insert the unit's project");
    let unit: Uuid = sqlx::query_scalar(
        "INSERT INTO development_project
             (tenant_id, project_id, repo, lane, implementer_id, acceptance_command)
         VALUES ($1, $2, 'nonagenticai/conveyor', $3, $4, 'true') RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(project)
    .bind(format!("issue/{tag}"))
    .bind(f.seeded.user)
    .fetch_one(pool)
    .await
    .expect("insert the unit");
    sqlx::query(
        "INSERT INTO development_closure
             (tenant_id, development_project_id, review_approval_id, merge_approval_id,
              deploy_approval_id, lane, pr_url, ci_run_id, ci_verdict, reviewer_id, merge_sha,
              deployed_digest, live_check, closure)
         VALUES ($1, $2, $3, $3, $3, 'lane', 'https://example.test/pull/1', '1', 'green', $4,
                 'abc123', 'sha256:feed', '{}'::jsonb, '{}'::jsonb)",
    )
    .bind(f.seeded.tenant)
    .bind(unit)
    .bind(approval)
    .bind(principal)
    .execute(pool)
    .await
    .expect("insert the closure");
    (review, unit)
}

async fn export(f: &Fixture) -> SnapshotData {
    let mut tx = begin_scoped_read_only(&f.db.runtime, f.tenant)
        .await
        .expect("scoped read-only tx");
    let data = snapshot_tx(&mut tx, f.tenant).await.expect("the export");
    tx.rollback().await.expect("roll back the read");
    data
}

fn find(section: &Value, id: Uuid) -> Option<&Value> {
    section
        .as_array()
        .expect("a section array")
        .iter()
        .find(|row| row["id"] == json!(id))
}

fn row(section: &Value, id: Uuid) -> &Value {
    find(section, id).unwrap_or_else(|| panic!("{id} is in the section: {section}"))
}

/// The status in both capability lists and whether the agent is listed; `None` in neither list.
fn listed(data: &SnapshotData, capability: &Capability) -> Option<(String, bool)> {
    let config = find(&data.config["capabilities"], capability.id);
    let business = find(&data.msp["business_capabilities"], capability.id);
    let agent = find(&data.config["capability_agents"], capability.agent).is_some();
    match (config, business) {
        (Some(config), Some(business)) => {
            assert_eq!(config["status"], business["status"], "the lists agree");
            Some((
                config["status"].as_str().expect("a status").to_owned(),
                agent,
            ))
        }
        (None, None) => {
            assert!(!agent, "an agent is listed with its capability only");
            None
        }
        (config, business) => panic!("one list only: {config:?} / {business:?}"),
    }
}

/// @verify=EXPCAP.1
#[tokio::test]
async fn the_lists_follow_publication() {
    let f = fixture("expcap-lists").await;
    let published = capability(&f, "harbour", "harbour-agent", "active", None).await;
    let preparing = capability(&f, "zeppelin", "zeppelin-agent", "draft", None).await;
    let data = export(&f).await;
    assert_eq!(listed(&data, &published), Some(("active".to_owned(), true)));
    assert_eq!(listed(&data, &preparing), None);
}

/// @verify=EXPCAP.2
#[tokio::test]
async fn a_capability_is_listed_once_published() {
    let f = fixture("expcap-publish").await;
    let preparing = capability(&f, "zeppelin", "zeppelin-agent", "draft", None).await;
    let named = named_rows(&f, &preparing, "one").await;
    assert_eq!(listed(&export(&f).await, &preparing), None);

    let mut tx = begin_scoped(&f.db.runtime, f.tenant).await.expect("scope");
    publish_capability_tx(&mut tx, f.tenant, preparing.id, preparing.version)
        .await
        .expect("publish");
    tx.commit().await.expect("commit");

    let data = export(&f).await;
    assert_eq!(listed(&data, &preparing), Some(("active".to_owned(), true)));
    let run = row(&data.work["runs"], named.run);
    assert_eq!(run["capability_id"], json!(preparing.id));
    assert_eq!(run["capability_agent_id"], json!(preparing.agent));
    row(&data.work["approvals"], named.approval);
}

/// @verify=EXPCAP.3
#[tokio::test]
async fn a_retired_capability_stays_listed() {
    let f = fixture("expcap-retire").await;
    let published = capability(&f, "harbour", "harbour-agent", "active", None).await;
    let mut tx = begin_scoped(&f.db.runtime, f.tenant).await.expect("scope");
    retire_capability_tx(&mut tx, f.tenant, published.id, published.version)
        .await
        .expect("retire");
    tx.commit().await.expect("commit");
    assert_eq!(
        listed(&export(&f).await, &published),
        Some(("retired".to_owned(), true))
    );
}

/// @verify=EXPCAP.4
#[tokio::test]
async fn the_other_rows_agree_with_the_lists() {
    let f = fixture("expcap-names").await;
    let preparing = capability(&f, "zeppelin", "zeppelin-agent", "draft", None).await;
    let published = capability(&f, "harbour", "harbour-agent", "active", Some(preparing.id)).await;
    let kept = named_rows(&f, &published, "one").await;
    let emptied = named_rows(&f, &preparing, "two").await;
    let data = export(&f).await;

    // Nothing in the whole export names the one that is not listed.
    let text = format!("{data:?}");
    for name in [
        preparing.id.to_string(),
        preparing.agent.to_string(),
        preparing.code.to_owned(),
        emptied.approval.to_string(),
    ] {
        assert!(!text.contains(&name), "the export names {name}");
    }
    let parent = row(&data.msp["business_capabilities"], published.id);
    assert_eq!(parent["parent_id"], Value::Null);

    // The rows themselves stay, and a listed capability keeps every reference.
    for (section, kept, emptied, capability, agent) in [
        (
            &data.config["processes"],
            kept.process,
            emptied.process,
            Some("capability_id"),
            None,
        ),
        (
            &data.config["process_steps"],
            kept.step,
            emptied.step,
            Some("capability_id"),
            Some("process_agent_id"),
        ),
        (
            &data.work["runs"],
            kept.run,
            emptied.run,
            Some("capability_id"),
            Some("capability_agent_id"),
        ),
        (
            &data.organisation["bindings"],
            kept.binding,
            emptied.binding,
            Some("capability_id"),
            Some("capability_agent_id"),
        ),
    ] {
        for (field, id) in [(capability, published.id), (agent, published.agent)] {
            let Some(field) = field else { continue };
            assert_eq!(row(section, kept)[field], json!(id), "{field} is kept");
            assert_eq!(row(section, emptied)[field], Value::Null, "{field}");
        }
    }
    let links = &data.msp["benefit_links"];
    assert_eq!(row(links, kept.link)["capability_ref"], "harbour");
    assert_eq!(row(links, emptied.link)["capability_ref"], Value::Null);
    let profiles = &data.msp["benefit_profiles"];
    assert_eq!(
        row(profiles, kept.profile)["capabilities"],
        json!(["harbour", "a phrase of its own"])
    );
    assert_eq!(
        row(profiles, emptied.profile)["capabilities"],
        json!(["a phrase of its own"])
    );
    let jobs = &data.organisation["jobs"];
    assert_eq!(row(jobs, kept.job)["capabilities"], json!(["harbour"]));
    assert_eq!(row(jobs, emptied.job)["capabilities"], json!([]));
    let cards = &data.work["cards"];
    assert_eq!(row(cards, kept.card)["assignee_name"], "harbour-agent");
    assert_eq!(row(cards, emptied.card)["assignee_name"], Value::Null);
    let reviews = &data.msp["tranche_reviews"];
    assert_eq!(row(reviews, kept.review)["reviewer_name"], "harbour-agent");
    assert_eq!(row(reviews, emptied.review)["reviewer_name"], Value::Null);
    let units = &data.delivery["units"];
    assert_eq!(
        row(units, kept.unit)["closure"]["reviewer"],
        "harbour-agent"
    );
    assert_eq!(row(units, emptied.unit)["closure"]["reviewer"], Value::Null);
    row(&data.work["approvals"], kept.approval);
    let decisions = data.work["approval_decisions"].to_string();
    assert!(decisions.contains(&kept.approval.to_string()));
}

/// @verify=EXPCAP.5
#[tokio::test]
async fn the_stored_rows_do_not_change() {
    let f = fixture("expcap-stored").await;
    let preparing = capability(&f, "zeppelin", "zeppelin-agent", "draft", None).await;
    named_rows(&f, &preparing, "one").await;
    let before = stored(&f).await;
    export(&f).await;
    assert_eq!(stored(&f).await, before);
}

async fn stored(f: &Fixture) -> Vec<Value> {
    let mut tables = Vec::new();
    for table in [
        "capability",
        "capability_agent",
        "process",
        "process_step",
        "run",
        "job_binding",
        "job_release",
        "benefit_link",
        "benefit_profile",
        "approval",
        "approval_decision",
        "card",
    ] {
        let sql = format!(
            "SELECT jsonb_agg(to_jsonb(t) ORDER BY t.id) FROM {table} t WHERE t.tenant_id = $1"
        );
        let rows: Value = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(f.seeded.tenant)
            .fetch_one(&f.db.super_pool)
            .await
            .unwrap_or_else(|error| panic!("{table}: {error}"));
        assert!(rows.as_array().is_some_and(|rows| !rows.is_empty()));
        tables.push(rows);
    }
    tables
}
