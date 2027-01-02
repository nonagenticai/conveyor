//! The public export lists released capabilities (#4752), agents and processes (#4778).
//!
//! The lists follow the release of each row, a retired row stays on record, and no other exported
//! row names a capability, agent, process or step the lists do not carry.

use std::collections::HashSet;

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::actions::{NewDepartment, department_create};
use conveyor_store::approval::{NewApproval, insert_approval_tx};
use conveyor_store::architecture::{BoardDecider, BoardSubject, decide_board_tx};
use conveyor_store::capability::{
    NewAgent, NewCapability, create_agent_tx, create_capability_tx, publish_capability_tx,
    retire_capability_tx,
};
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use conveyor_store::process::publish_tx as publish_process_tx;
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
    tx.commit().await.expect("commit the capability");
    Capability {
        id: row.id,
        version: row.version,
        agent: agent(f, row.id, agent_key, "active").await,
        code,
        agent_key,
    }
}

async fn agent(f: &Fixture, capability_id: Uuid, key: &str, status: &str) -> Uuid {
    let mut tx = begin_scoped(&f.db.runtime, f.tenant).await.expect("scope");
    let agent = create_agent_tx(
        &mut tx,
        f.tenant,
        &NewAgent {
            capability_id,
            key: key.to_owned(),
            status: status.to_owned(),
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
    tx.commit().await.expect("commit the agent");
    agent.id
}

/// One process version with its step.
struct Process {
    id: Uuid,
    step: Uuid,
}

async fn process(f: &Fixture, key: &str, version: i64, status: &str) -> Process {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title, version, status)
         VALUES ($1, $2, $2, $3, $4) RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(key)
    .bind(version)
    .bind(status)
    .fetch_one(&f.db.super_pool)
    .await
    .expect("insert the process version");
    let step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step (tenant_id, process_id, position, action)
         VALUES ($1, $2, 1, 'cards.get') RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(id)
    .fetch_one(&f.db.super_pool)
    .await
    .expect("insert its step");
    Process { id, step }
}

/// The rows that name one process, its step or its key.
struct ProcessRows {
    call_step: Uuid,
    run: Uuid,
    run_step: Uuid,
    artifact: Uuid,
    approval: Uuid,
}

/// Name one process in every row that can, `named` included.
async fn process_rows(f: &Fixture, process: &Process, key: &str, named: &Named) -> ProcessRows {
    let pool = &f.db.super_pool;
    let call_step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step
             (tenant_id, process_id, position, kind, action, child_process_key)
         VALUES ($1, $2, 2, 'call', 'cards.get', $3) RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(named.process)
    .bind(key)
    .fetch_one(pool)
    .await
    .expect("insert the calling step");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, process_id, step_id, status)
         VALUES ($1, $2, $3, $4, 'succeeded') RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(f.seeded.project)
    .bind(process.id)
    .bind(process.step)
    .fetch_one(pool)
    .await
    .expect("insert the run");
    let run_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, process_step_id, position, action, status)
         VALUES ($1, $2, $3, 1, 'cards.get', 'succeeded') RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(run)
    .bind(process.step)
    .fetch_one(pool)
    .await
    .expect("insert the run step");
    let artifact = artifact(f, json!({"process_id": process.id, "process_key": key})).await;
    sqlx::query("UPDATE job_binding SET process_id = $1 WHERE id = $2")
        .bind(process.id)
        .bind(named.binding)
        .execute(pool)
        .await
        .expect("bind the process");
    sqlx::query("UPDATE card SET meta = meta || $1 WHERE id = $2")
        .bind(json!({"process_key": key}))
        .bind(named.card)
        .execute(pool)
        .await
        .expect("name the process on the card");
    ProcessRows {
        call_step,
        run,
        run_step,
        artifact,
        approval: project_approval(f, "processes.publish", json!({"target": process.id})).await,
    }
}

/// An architecture artefact with this `meta`.
async fn artifact(f: &Fixture, meta: Value) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO architecture_artifact
             (tenant_id, phase_code, plateau, artifact_kind, title, meta)
         VALUES ($1, 'b', 'hld', 'diagram', 'A process diagram', $2) RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(meta)
    .fetch_one(&f.db.super_pool)
    .await
    .expect("insert the artefact")
}

/// One entry of an artefact.
async fn artifact_entry(f: &Fixture, artifact: Uuid, axis: &str, value: Value) {
    sqlx::query(
        "INSERT INTO architecture_artifact_entry (tenant_id, artifact_id, axis_a, value)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(f.seeded.tenant)
    .bind(artifact)
    .bind(axis)
    .bind(value)
    .execute(&f.db.super_pool)
    .await
    .expect("insert the entry");
}

/// A published procedure with this key.
async fn procedure(f: &Fixture, key: &str) {
    sqlx::query(
        "INSERT INTO procedure (tenant_id, key, title, status) VALUES ($1, $2, $2, 'published')",
    )
    .bind(f.seeded.tenant)
    .bind(key)
    .execute(&f.db.super_pool)
    .await
    .expect("insert the procedure");
}

/// An approval of the seeded project, with one recorded decision.
async fn project_approval(f: &Fixture, gate: &str, meta: Value) -> Uuid {
    approval(f, gate, meta, Some(f.seeded.project), None).await
}

/// An approval of the seeded card, with one recorded decision.
async fn card_approval(f: &Fixture, gate: &str, meta: Value) -> Uuid {
    approval(f, gate, meta, None, Some(f.seeded.card)).await
}

async fn approval(
    f: &Fixture,
    gate: &str,
    meta: Value,
    project: Option<Uuid>,
    card: Option<Uuid>,
) -> Uuid {
    let mut tx = begin_scoped(&f.db.runtime, f.tenant).await.expect("scope");
    let mut approval = NewApproval::new(gate, "human_approval");
    approval.project_id = project;
    approval.card_id = card;
    approval.meta = meta;
    let approval = insert_approval_tx(&mut tx, f.tenant, &approval)
        .await
        .expect("insert the approval");
    tx.commit().await.expect("commit the approval");
    vote(f, approval.id, "Agreed").await;
    approval.id
}

async fn vote(f: &Fixture, approval: Uuid, note: &str) {
    sqlx::query(
        "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, note)
         VALUES ($1, $2, $3, 'approve', $4)",
    )
    .bind(f.seeded.tenant)
    .bind(approval)
    .bind(f.seeded.user)
    .bind(note)
    .execute(&f.db.super_pool)
    .await
    .expect("insert the vote");
}

/// One row of every section that names a capability. `tag` keeps the rows' own names free of the
/// capability's code, so a match in the export can only be a reference.
async fn named_rows(f: &Fixture, capability: &Capability, tag: &str) -> Named {
    let pool = &f.db.super_pool;
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title, capability_id, status)
         VALUES ($1, $2, $2, $3, 'published') RETURNING id",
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

/// Every section of the export.
fn sections(data: &SnapshotData) -> [&Value; 14] {
    [
        &data.programme,
        &data.organisation,
        &data.config,
        &data.work,
        &data.msp,
        &data.artefacts,
        &data.architecture,
        &data.compliance,
        &data.ops,
        &data.measure,
        &data.delivery,
        &data.proofs,
        &data.programme_health,
        &data.secrets,
    ]
}

fn ids(section: &Value) -> HashSet<&str> {
    section
        .as_array()
        .expect("a section array")
        .iter()
        .filter_map(|row| row["id"].as_str())
        .collect()
}

/// Every process, step and agent a field names is in its list.
fn assert_references_are_listed(data: &SnapshotData) {
    let lists = [
        ("process_id", ids(&data.config["processes"])),
        ("process_step_id", ids(&data.config["process_steps"])),
        ("step_id", ids(&data.config["process_steps"])),
        ("process_agent_id", ids(&data.config["capability_agents"])),
        (
            "capability_agent_id",
            ids(&data.config["capability_agents"]),
        ),
    ];
    let mut pending: Vec<&Value> = sections(data).to_vec();
    while let Some(value) = pending.pop() {
        match value {
            Value::Array(items) => pending.extend(items),
            Value::Object(fields) => {
                for (name, list) in &lists {
                    if let Some(id) = fields.get(*name).and_then(Value::as_str) {
                        assert!(list.contains(id), "{name} {id} is not listed");
                    }
                }
                pending.extend(fields.values());
            }
            _ => {}
        }
    }
}

/// The status a process is listed with; `None` when neither it nor its step is listed.
fn listed_process(data: &SnapshotData, process: &Process) -> Option<String> {
    let step = find(&data.config["process_steps"], process.step);
    let row = find(&data.config["processes"], process.id);
    assert_eq!(row.is_some(), step.is_some(), "a step follows its process");
    row.map(|row| row["status"].as_str().expect("a status").to_owned())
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

/// @verify=EXPREL.1
#[tokio::test]
async fn the_processes_follow_their_release() {
    let f = fixture("exprel-processes").await;
    let published = process(&f, "quayside", 1, "published").await;
    let retired = process(&f, "lighthouse", 1, "retired").await;
    let preparing = process(&f, "airship", 1, "draft").await;
    let data = export(&f).await;
    assert_eq!(
        listed_process(&data, &published).as_deref(),
        Some("published")
    );
    assert_eq!(listed_process(&data, &retired).as_deref(), Some("retired"));
    assert_eq!(listed_process(&data, &preparing), None);
}

/// @verify=EXPREL.2
#[tokio::test]
async fn the_released_version_stays_beside_a_draft() {
    let f = fixture("exprel-versions").await;
    let harbour = capability(&f, "harbour", "harbour-agent", "active", None).await;
    let first = process(&f, "quayside", 1, "published").await;
    let second = process(&f, "quayside", 2, "draft").await;
    let named = named_rows(&f, &harbour, "one").await;
    let rows = process_rows(&f, &second, "quayside", &named).await;
    let data = export(&f).await;
    assert_eq!(listed_process(&data, &first).as_deref(), Some("published"));
    assert_eq!(listed_process(&data, &second), None);

    // The id of version 2 is emptied; the key stays, because version 1 is listed under it.
    assert_eq!(row(&data.work["runs"], rows.run)["process_id"], Value::Null);
    let call = row(&data.config["process_steps"], rows.call_step);
    assert_eq!(call["child_process_key"], "quayside");
    assert_eq!(
        row(&data.work["cards"], named.card)["process_key"],
        "quayside"
    );
    assert_references_are_listed(&data);
}

/// @verify=EXPREL.3
#[tokio::test]
async fn a_process_is_listed_once_published() {
    let f = fixture("exprel-publish").await;
    let harbour = capability(&f, "harbour", "harbour-agent", "active", None).await;
    let preparing = process(&f, "airship", 1, "draft").await;
    let named = named_rows(&f, &harbour, "one").await;
    let rows = process_rows(&f, &preparing, "airship", &named).await;
    assert_eq!(listed_process(&export(&f).await, &preparing), None);

    let mut tx = begin_scoped(&f.db.runtime, f.tenant).await.expect("scope");
    publish_process_tx(&mut tx, f.tenant, preparing.id, None)
        .await
        .expect("publish");
    tx.commit().await.expect("commit");

    let data = export(&f).await;
    assert_eq!(
        listed_process(&data, &preparing).as_deref(),
        Some("published")
    );
    let run = row(&data.work["runs"], rows.run);
    assert_eq!(run["process_id"], json!(preparing.id));
    assert_eq!(run["step_id"], json!(preparing.step));
    row(&data.work["approvals"], rows.approval);
}

/// @verify=EXPREL.4
#[tokio::test]
async fn the_agents_follow_their_own_status() {
    let f = fixture("exprel-agents").await;
    let harbour = capability(&f, "harbour", "harbour-agent", "active", None).await;
    let retired = agent(&f, harbour.id, "lighthouse-agent", "retired").await;
    let preparing = agent(&f, harbour.id, "zeppelin-agent", "draft").await;
    let data = export(&f).await;
    let agents = &data.config["capability_agents"];
    assert_eq!(row(agents, harbour.agent)["status"], "active");
    assert_eq!(row(agents, retired)["status"], "retired");
    assert!(find(agents, preparing).is_none());
}

/// @verify=EXPREL.5
#[tokio::test]
async fn the_exported_rows_agree_with_the_process_and_agent_lists() {
    let f = fixture("exprel-names").await;
    let harbour = capability(&f, "harbour", "harbour-agent", "active", None).await;
    // A second agent of the same published capability, not released.
    let preparing = Capability {
        agent: agent(&f, harbour.id, "zeppelin-agent", "draft").await,
        agent_key: "zeppelin-agent",
        ..harbour
    };
    let released = process(&f, "quayside", 1, "published").await;
    let drafted = process(&f, "airship", 1, "draft").await;
    procedure(&f, "airship").await;
    process(&f, "balloon", 1, "draft").await;
    let without_procedure = artifact(&f, json!({"process_key": "balloon"})).await;
    let roles = artifact(&f, json!({})).await;
    for (axis, runtime_key) in [("one", "harbour-agent"), ("two", "zeppelin-agent")] {
        let value = json!({"role": axis, "runtime_key": runtime_key});
        artifact_entry(&f, roles, axis, value).await;
    }
    let kept = named_rows(&f, &harbour, "one").await;
    let emptied = named_rows(&f, &preparing, "two").await;
    let kept_rows = process_rows(&f, &released, "quayside", &kept).await;
    let emptied_rows = process_rows(&f, &drafted, "airship", &emptied).await;
    let principal: Uuid = sqlx::query_scalar(
        "SELECT id FROM app_user WHERE oidc_subject = 'agent:' || $1::uuid::text || ':' || $2",
    )
    .bind(f.seeded.tenant)
    .bind(preparing.agent_key)
    .fetch_one(&f.db.super_pool)
    .await
    .expect("the agent's principal");
    let data = export(&f).await;

    // Nothing in the whole export names the rows that are not listed.
    let text = format!("{data:?}");
    for name in [
        drafted.id.to_string(),
        drafted.step.to_string(),
        preparing.agent.to_string(),
        principal.to_string(),
        emptied_rows.approval.to_string(),
        preparing.agent_key.to_owned(),
    ] {
        assert!(!text.contains(&name), "the export names {name}");
    }
    assert_references_are_listed(&data);

    // The rows themselves stay, and a listed row keeps every reference.
    let steps = &data.config["process_steps"];
    let runs = &data.work["runs"];
    let run_steps = &data.work["run_steps"];
    let bindings = &data.organisation["bindings"];
    let cards = &data.work["cards"];
    for (section, kept, emptied, field, value) in [
        (
            steps,
            kept.step,
            emptied.step,
            "process_agent_id",
            json!(harbour.agent),
        ),
        (
            steps,
            kept_rows.call_step,
            emptied_rows.call_step,
            "child_process_key",
            json!("quayside"),
        ),
        (
            runs,
            kept.run,
            emptied.run,
            "capability_agent_id",
            json!(harbour.agent),
        ),
        (
            runs,
            kept_rows.run,
            emptied_rows.run,
            "process_id",
            json!(released.id),
        ),
        (
            runs,
            kept_rows.run,
            emptied_rows.run,
            "step_id",
            json!(released.step),
        ),
        (
            run_steps,
            kept_rows.run_step,
            emptied_rows.run_step,
            "process_step_id",
            json!(released.step),
        ),
        (
            bindings,
            kept.binding,
            emptied.binding,
            "process_id",
            json!(released.id),
        ),
        (
            bindings,
            kept.binding,
            emptied.binding,
            "capability_agent_id",
            json!(harbour.agent),
        ),
        (
            cards,
            kept.card,
            emptied.card,
            "process_key",
            json!("quayside"),
        ),
        (
            cards,
            kept.card,
            emptied.card,
            "assignee_name",
            json!("harbour-agent"),
        ),
    ] {
        assert_eq!(row(section, kept)[field], value, "{field} is kept");
        assert_eq!(row(section, emptied)[field], Value::Null, "{field}");
    }
    let artifacts = &data.architecture["artifacts"];
    assert_eq!(
        row(artifacts, kept_rows.artifact)["meta"],
        json!({"process_id": released.id, "process_key": "quayside"})
    );
    // An artefact keeps the key of a listed procedure, and no other unlisted key.
    assert_eq!(
        row(artifacts, emptied_rows.artifact)["meta"],
        json!({"process_id": null, "process_key": "airship"})
    );
    assert_eq!(
        row(artifacts, without_procedure)["meta"],
        json!({"process_key": null})
    );
    let entries = row(artifacts, roles)["entries"]
        .as_array()
        .expect("the entries");
    let values: Vec<&Value> = entries.iter().map(|entry| &entry["value"]).collect();
    assert_eq!(
        values,
        [
            &json!({"role": "one", "runtime_key": "harbour-agent"}),
            &json!({"role": "two", "runtime_key": null}),
        ]
    );

    // An approval follows the row it is about, and its decisions follow the approval.
    let approvals = &data.work["approvals"];
    row(approvals, kept_rows.approval);
    row(approvals, emptied.approval);
    assert!(find(approvals, emptied_rows.approval).is_none());
    let decisions = data.work["approval_decisions"].to_string();
    assert!(decisions.contains(&kept_rows.approval.to_string()));
}

/// @verify=EXPREL.5
#[tokio::test]
async fn the_process_keys_agree_in_every_section() {
    let f = fixture("exprel-keys").await;
    let pool = &f.db.super_pool;
    let harbour = capability(&f, "harbour", "harbour-agent", "active", None).await;
    process(&f, "quayside", 1, "published").await;
    process(&f, "quayside", 2, "draft").await;
    process(&f, "airship", 1, "draft").await;
    agent(&f, harbour.id, "zeppelin-agent", "draft").await;
    capability(&f, "zeppelin", "hangar-agent", "draft", None).await;
    let unit = named_rows(&f, &harbour, "one").await.unit;
    // The same value in every section: each field with a listed and an unlisted name, nested or
    // not, and a changed field as a proposal's diff writes it.
    let meta = json!({"names": {
        "process_key": "airship",
        "child_process_key": "quayside",
        "calls": [{"process_key": "quayside"}, {"child_process_key": "airship"}],
        "agents": [{"agent_key": "harbour-agent"}, {"agent_key": "zeppelin-agent"}],
        "capabilities": [{"capability_code": "harbour"}, {"capability_code": "zeppelin"}],
        "diff": [
            {"path": "/process_key", "to": "quayside"},
            {"path": "/process_key", "to": "airship"},
            {"path": "/title", "to": "airship"},
        ],
        "title": "airship",
    }});
    let expected = json!({"names": {
        "process_key": null,
        "child_process_key": "quayside",
        "calls": [{"process_key": "quayside"}, {"child_process_key": null}],
        "agents": [{"agent_key": "harbour-agent"}, {"agent_key": null}],
        "capabilities": [{"capability_code": "harbour"}, {"capability_code": null}],
        "diff": [
            {"path": "/process_key", "to": "quayside"},
            {"path": "/process_key", "to": null},
            {"path": "/title", "to": "airship"},
        ],
        "title": "airship",
    }});
    sqlx::query("UPDATE project SET meta = meta || $1 WHERE id = $2")
        .bind(&meta)
        .bind(f.seeded.project)
        .execute(pool)
        .await
        .expect("name the keys on the project");
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'demo', 'one', $3) RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(f.seeded.programme)
    .bind(&meta)
    .fetch_one(pool)
    .await
    .expect("insert the cadence");
    sqlx::query("UPDATE development_closure SET live_check = $1 WHERE development_project_id = $2")
        .bind(&meta)
        .bind(unit)
        .execute(pool)
        .await
        .expect("name the keys on the closure");
    let decision = board_decision(&f, "architecture_board", meta, "Agreed").await;
    sqlx::query("UPDATE approval SET project_id = $1 WHERE id = $2")
        .bind(f.seeded.project)
        .bind(decision)
        .execute(pool)
        .await
        .expect("give the decision a project");
    let data = export(&f).await;

    let project = row(&data.programme["projects"], f.seeded.project);
    assert_eq!(project["meta"]["names"], expected["names"]);
    assert_eq!(row(&data.msp["cadences"], cadence)["meta"], expected);
    let unit = row(&data.delivery["units"], unit);
    assert_eq!(unit["closure"]["live_check"], expected);
    // One approval reads the same in both lists that carry it. Its metadata is published by a list
    // of known fields (`public_approval_meta.txt`), and none of these names is on it.
    for list in [
        &data.work["approvals"],
        &data.architecture["board_decisions"],
    ] {
        assert_eq!(row(list, decision)["meta"], json!({}));
    }
}

/// @verify=EXPREL.5
#[tokio::test]
async fn a_recorded_reference_follows_its_row() {
    let f = fixture("exprel-recorded").await;
    let pool = &f.db.super_pool;
    let harbour = capability(&f, "harbour", "harbour-agent", "active", None).await;
    let second = agent(&f, harbour.id, "quay-agent", "active").await;
    capability(&f, "zeppelin", "zeppelin-agent", "draft", None).await;
    process(&f, "quayside", 1, "published").await;
    process(&f, "airship", 1, "draft").await;
    for (agent, prompt) in [
        (harbour.agent, "capability/harbour@v1"),
        (second, "capability/zeppelin@v1"),
    ] {
        sqlx::query("UPDATE capability_agent SET prompt_ref = $1 WHERE id = $2")
            .bind(prompt)
            .bind(agent)
            .execute(pool)
            .await
            .expect("name the prompt");
    }
    let mut steps = Vec::new();
    for (position, action) in [(91, "process:quayside"), (92, "process:airship")] {
        let step: Uuid = sqlx::query_scalar(
            "INSERT INTO run_step (tenant_id, run_id, position, action, status)
             VALUES ($1, $2, $3, $4, 'succeeded') RETURNING id",
        )
        .bind(f.seeded.tenant)
        .bind(f.seeded.run)
        .bind(position)
        .bind(action)
        .fetch_one(pool)
        .await
        .expect("insert the run step");
        steps.push(step);
    }
    let data = export(&f).await;

    let agents = &data.config["capability_agents"];
    assert_eq!(
        row(agents, harbour.agent)["prompt_ref"],
        "capability/harbour@v1"
    );
    assert_eq!(row(agents, second)["prompt_ref"], Value::Null);
    let run_steps = &data.work["run_steps"];
    assert_eq!(row(run_steps, steps[0])["action"], "process:quayside");
    assert_eq!(row(run_steps, steps[1])["action"], "process");
}

/// An active architecture board.
async fn board(f: &Fixture) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO governance_body
            (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
             members, status)
         VALUES ($1, 'architecture_board', 'the-board', 'The board', 'Decides', 'The owner',
                 $2, $3, 'active')
         RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(json!({"approves": ["contract"]}))
    .bind(json!({"positions": ["programme architect"]}))
    .fetch_one(&f.db.super_pool)
    .await
    .expect("insert the board")
}

/// A decision the board's own writer records, with this evidence.
async fn board_decides(f: &Fixture, body: Uuid, evidence: Value) -> Uuid {
    let mut tx = begin_scoped(&f.db.runtime, f.tenant).await.expect("scope");
    let id = decide_board_tx(
        &mut tx,
        f.tenant,
        body,
        "approved",
        evidence,
        BoardSubject::default(),
        BoardDecider {
            decided_by: f.seeded.user,
            decided_by_kind: "human",
            delegation_ref: None,
        },
    )
    .await
    .expect("decide");
    tx.commit().await.expect("commit the decision");
    id
}

/// A stored board decision with this `meta`, and one recorded vote.
async fn board_decision(f: &Fixture, gate: &str, meta: Value, note: &str) -> Uuid {
    let approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, $2, 'architecture_board', 'approved', 1, $3)
         RETURNING id",
    )
    .bind(f.seeded.tenant)
    .bind(gate)
    .bind(meta)
    .fetch_one(&f.db.super_pool)
    .await
    .expect("insert the board approval");
    vote(f, approval, note).await;
    approval
}

/// @verify=EXPREL.6
#[tokio::test]
async fn the_board_decisions_agree_with_the_lists() {
    let f = fixture("exprel-board").await;
    let published = capability(&f, "harbour", "harbour-agent", "active", None).await;
    let preparing = capability(&f, "zeppelin", "zeppelin-agent", "draft", None).await;
    let drafted = process(&f, "airship", 1, "draft").await;
    process(&f, "quayside", 1, "published").await;
    process(&f, "quayside", 2, "draft").await;
    let body = board(&f).await;
    let shape = |capability: &Capability| {
        json!({
            "body_id": body,
            "evidence": {"minute": "M1"},
            "subject_kind": "capability",
            "subject_id": capability.id,
        })
    };
    // The governance body gives the decision its origin, so its text is published.
    let target = |capability: &Capability, target: String| {
        json!({
            "body_id": body,
            "target": target,
            "description": format!("Decide on {}", capability.code),
        })
    };

    let gate = "architecture_board";
    let note = "Agreed on harbour";
    let kept = board_decision(&f, gate, target(&published, published.id.to_string()), note).await;
    let mut kept_all = vec![
        kept,
        board_decision(&f, "board", target(&published, "harbour".to_owned()), note).await,
        board_decision(&f, gate, shape(&published), note).await,
        board_decides(
            &f,
            body,
            json!({"capability": "harbour", "id": published.id}),
        )
        .await,
        board_decides(&f, body, Value::Null).await,
        board_decides(
            &f,
            body,
            json!({"process": "quayside", "agent": "agent:harbour-agent"}),
        )
        .await,
    ];
    // A process key stays while one version is listed under it.
    for listed in [
        "quayside",
        "process:quayside",
        "harbour-agent",
        "agent:harbour-agent",
    ] {
        let meta = target(&published, listed.to_owned());
        kept_all.push(board_decision(&f, gate, meta, note).await);
    }

    let note = "Agreed on zeppelin";
    for (gate, meta) in [
        (gate, target(&preparing, preparing.id.to_string())),
        (
            gate,
            target(&preparing, format!("capability:{}", preparing.id)),
        ),
        (gate, target(&preparing, "zeppelin".to_owned())),
        ("design_board", target(&preparing, "zeppelin".to_owned())),
        (
            "board",
            target(&preparing, "capability:zeppelin".to_owned()),
        ),
        (gate, shape(&preparing)),
        (gate, target(&preparing, "airship".to_owned())),
        ("board", target(&preparing, "process:airship".to_owned())),
        (gate, target(&preparing, "zeppelin-agent".to_owned())),
        (
            "design_board",
            target(&preparing, "agent:zeppelin-agent".to_owned()),
        ),
    ] {
        board_decision(&f, gate, meta, note).await;
    }
    for evidence in [
        json!({"capability": "zeppelin"}),
        json!({"capability_id": preparing.id}),
        json!({"refs": ["harbour", "capability:zeppelin"]}),
        json!({"minute": format!("The board read {} in full.", preparing.id)}),
        json!([{"process": drafted.id}]),
        json!("zeppelin"),
        json!({"process": "airship"}),
        json!(["process:airship"]),
        json!({"agent": "zeppelin-agent"}),
        json!(["agent:zeppelin-agent"]),
    ] {
        board_decides(&f, body, evidence).await;
    }
    // The same rule holds for the evidence of a demo credit.
    let mut credits_left_out = Vec::new();
    for name in ["zeppelin", "process:airship", "zeppelin-agent"] {
        let meta = json!({"evidence": [name]});
        credits_left_out.push(project_approval(&f, "cadences.demo", meta).await);
    }
    let meta = json!({"evidence": ["harbour", "process:quayside", "harbour-agent"]});
    let kept_credit = project_approval(&f, "cadences.demo", meta).await;
    let data = export(&f).await;

    // The whole list is compared: a row that stayed with an emptied id would not be found by id.
    let decisions = &data.architecture["board_decisions"];
    let rows = decisions.as_array().expect("the board decisions");
    assert_eq!(rows.len(), kept_all.len(), "{decisions}");
    for id in kept_all {
        row(decisions, id);
    }
    assert!(!decisions.to_string().contains(preparing.code));

    let kept = row(decisions, kept);
    assert_eq!(kept["meta"]["target"], json!(published.id));
    assert_eq!(kept["meta"]["description"], "Decide on harbour");
    assert_eq!(kept["decisions"][0]["note"], "Agreed on harbour");

    let credits = &data.msp["demo_credits"];
    assert_eq!(credits.as_array().map(Vec::len), Some(1), "{credits}");
    row(credits, kept_credit);
    row(&data.work["approvals"], kept_credit);
    let text = format!("{data:?}");
    for id in credits_left_out {
        assert!(!text.contains(&id.to_string()), "the export names {id}");
    }
}

/// @verify=EXPREL.6
#[tokio::test]
async fn an_ordinary_approval_stays_with_its_evidence() {
    let f = fixture("exprel-ordinary").await;
    let preparing = capability(&f, "content", "content-agent", "draft", None).await;
    let drafted = process(&f, "airship", 1, "draft").await;
    let meta = json!({
        "target": "content",
        "evidence": [
            {"kind": "content"},
            "content",
            "process:airship",
            {"title": "content-agent"},
            {"id": preparing.id, "ref": drafted.id},
            preparing.id,
            format!("capability:{}", preparing.id),
        ],
    });
    let stays = project_approval(&f, "projects.close", meta).await;
    let by_key = json!({"target": "process:airship"});
    let stays_by_key = project_approval(&f, "projects.close", by_key.clone()).await;
    // The target rule is the same as before: an id at any gate, a code at a capability gate.
    let by_id = project_approval(&f, "projects.close", json!({"target": preparing.id})).await;
    let by_code = project_approval(&f, "capabilities.publish", json!({"target": "content"})).await;
    let data = export(&f).await;

    let approvals = &data.work["approvals"];
    assert_eq!(
        row(approvals, stays)["meta"],
        json!({
            "target": "content",
            "evidence": [
                {"kind": "content"},
                "content",
                "process:airship",
                {"title": "content-agent"},
                {"id": null, "ref": null},
            ],
        })
    );
    assert_eq!(row(approvals, stays_by_key)["meta"], by_key);
    assert!(find(approvals, by_id).is_none());
    assert!(find(approvals, by_code).is_none());
    let votes = &data.work["approval_decisions"];
    let voted: HashSet<&str> = votes
        .as_array()
        .expect("the votes")
        .iter()
        .filter_map(|vote| vote["approval_id"].as_str())
        .collect();
    for (approval, has_vote) in [
        (stays, true),
        (stays_by_key, true),
        (by_id, false),
        (by_code, false),
    ] {
        assert_eq!(voted.contains(&*approval.to_string()), has_vote);
    }
    let text = format!("{data:?}");
    for id in [preparing.id, drafted.id] {
        assert!(!text.contains(&id.to_string()), "the export names {id}");
    }
}

/// @verify=EXPREL.6
#[tokio::test]
async fn a_shared_name_follows_the_listed_row() {
    let f = fixture("exprel-shared").await;
    let harbour = capability(&f, "harbour", "harbour-agent", "active", None).await;
    // An agent's key is often the key of its process; here the process alone is listed.
    process(&f, "ask_fr", 1, "published").await;
    agent(&f, harbour.id, "ask_fr", "draft").await;
    let body = board(&f).await;
    let gate = "architecture_board";
    let target = |target: &str| json!({"body_id": body, "target": target});
    let kept = [
        board_decision(&f, gate, target("ask_fr"), "Agreed").await,
        board_decision(&f, gate, target("process:ask_fr"), "Agreed").await,
        board_decides(&f, body, json!({"scope": ["ask_fr"]})).await,
    ];
    let left_out = [
        board_decision(&f, gate, target("agent:ask_fr"), "Agreed").await,
        board_decides(&f, body, json!({"scope": ["agent:ask_fr"]})).await,
    ];
    let data = export(&f).await;

    let decisions = &data.architecture["board_decisions"];
    assert_eq!(row(decisions, kept[0])["meta"], target("ask_fr"));
    assert_eq!(row(decisions, kept[1])["meta"], target("process:ask_fr"));
    assert_eq!(
        row(decisions, kept[2])["meta"]["evidence"],
        json!({"scope": ["ask_fr"]})
    );
    for id in left_out {
        assert!(find(decisions, id).is_none(), "{id} is left out");
    }
}

/// @verify=EXPREL.6
#[tokio::test]
async fn a_structured_reference_names_its_row() {
    let f = fixture("exprel-structured").await;
    let harbour = capability(&f, "harbour", "harbour-agent", "active", None).await;
    let preparing = capability(&f, "zeppelin", "zeppelin-agent", "draft", None).await;
    let autonomy = |capability: &Capability| format!("capability/{}/autonomy", capability.id);
    let gate = "authority.autonomy_set";
    let meta = json!({"target": autonomy(&harbour)});
    let kept = card_approval(&f, gate, meta.clone()).await;
    let left_out = card_approval(&f, gate, json!({"target": autonomy(&preparing)})).await;
    // The same shape beside an ordinary target; a sentence is no reference.
    let sentence = format!("Read {} first.", autonomy(&preparing));
    let ordinary = json!({
        "evidence": {
            "scope": autonomy(&preparing),
            "follow_ons": [autonomy(&harbour), autonomy(&preparing)],
        },
        "description": sentence,
    });
    let ordinary = project_approval(&f, "projects.close", ordinary).await;
    let data = export(&f).await;

    let approvals = &data.work["approvals"];
    assert_eq!(row(approvals, kept)["meta"], meta);
    assert!(find(approvals, left_out).is_none());
    let votes = data.work["approval_decisions"].to_string();
    assert!(votes.contains(&kept.to_string()));
    assert!(!votes.contains(&left_out.to_string()));
    assert_eq!(
        row(approvals, ordinary)["meta"],
        json!({
            "evidence": {"scope": null, "follow_ons": [autonomy(&harbour)]},
            "description": sentence,
        })
    );
}

/// @verify=EXPREL.6
#[tokio::test]
async fn a_proposal_and_an_escalation_follow_their_row() {
    let f = fixture("exprel-proposals").await;
    let harbour = capability(&f, "harbour", "harbour-agent", "active", None).await;
    let preparing = capability(&f, "zeppelin", "zeppelin-agent", "draft", None).await;
    let released = process(&f, "quayside", 1, "published").await;
    let drafted = process(&f, "airship", 1, "draft").await;
    let escalation = |source: Uuid| json!({"source_approval_id": source, "reason": "Late"});
    for (gate, field, listed, unlisted) in [
        (
            "capabilities.update",
            "capability_id",
            json!(harbour.id),
            json!(preparing.id),
        ),
        (
            "capabilities.create",
            "code",
            json!("harbour"),
            json!("zeppelin"),
        ),
        (
            "capability_agents.update",
            "agent_id",
            json!(harbour.agent),
            json!(preparing.agent),
        ),
        (
            "capability_agents.create",
            "key",
            json!("harbour-agent"),
            json!("zeppelin-agent"),
        ),
        (
            "processes.update",
            "process_id",
            json!(released.id),
            json!(drafted.id),
        ),
        (
            "processes.create",
            "key",
            json!("quayside"),
            json!("airship"),
        ),
    ] {
        let kept = project_approval(&f, gate, json!({"input": {field: listed}})).await;
        let left_out = project_approval(&f, gate, json!({"input": {field: unlisted}})).await;
        let proposed = json!({"proposed_input": {field: unlisted}});
        let proposed = project_approval(&f, gate, proposed).await;
        let follows = format!("escalation:{kept}");
        let follows = project_approval(&f, &follows, escalation(kept)).await;
        let left_out_too = format!("escalation:{left_out}");
        let left_out_too = project_approval(&f, &left_out_too, escalation(left_out)).await;
        let data = export(&f).await;

        let approvals = &data.work["approvals"];
        row(approvals, kept);
        // The id of the escalated approval is no public field; the rule still reads it.
        assert_eq!(row(approvals, follows)["meta"], json!({"reason": "Late"}));
        for id in [left_out, proposed, left_out_too] {
            assert!(find(approvals, id).is_none(), "{gate}: {id} is left out");
        }
    }
}

/// @verify=EXPREL.7
#[tokio::test]
async fn a_similar_code_stays() {
    let f = fixture("exprel-similar").await;
    capability(&f, "zeppelin", "zeppelin-agent", "draft", None).await;
    let similar = capability(&f, "zeppelin-dock", "dock-agent", "active", None).await;
    process(&f, "airship", 1, "draft").await;
    let body = board(&f).await;
    let evidence = json!({
        "package": similar.code,
        "scope": [
            "capability:zeppelin-dock",
            "zeppelin_dock",
            "process:airship-two",
            "agent:zeppelin-agent-two",
        ],
        "note": "The zeppelin dock opens for the airship in May.",
    });
    let decided = board_decides(&f, body, evidence.clone()).await;
    let target = json!({"body_id": body, "target": "zeppelin-dock"});
    let targeted = board_decision(&f, "architecture_board", target.clone(), "Agreed").await;
    let meta = json!({"target": "zeppelin-dock", "evidence": evidence});
    let approval = project_approval(&f, "capabilities.publish", meta.clone()).await;
    let data = export(&f).await;

    let decisions = &data.architecture["board_decisions"];
    assert_eq!(row(decisions, decided)["meta"]["evidence"], evidence);
    assert_eq!(row(decisions, targeted)["meta"], target);
    assert_eq!(row(&data.work["approvals"], approval)["meta"], meta);
}

/// @verify=EXPCAP.5
/// @verify=EXPREL.8
#[tokio::test]
async fn the_stored_rows_do_not_change() {
    let f = fixture("expcap-stored").await;
    let preparing = capability(&f, "zeppelin", "zeppelin-agent", "draft", None).await;
    let named = named_rows(&f, &preparing, "one").await;
    let drafted = process(&f, "airship", 1, "draft").await;
    process_rows(&f, &drafted, "airship", &named).await;
    agent(&f, preparing.id, "airship-agent", "draft").await;
    let body = board(&f).await;
    board_decides(&f, body, json!({"capability": "zeppelin"})).await;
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
        "run_step",
        "architecture_artifact",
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
