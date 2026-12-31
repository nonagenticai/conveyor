//! The `strategy-architect` role as a machine session: it holds exactly the actions its playbook
//! declares, authors the strategy chain and an architecture artefact with them, and cannot approve
//! that artefact, which a second person then can (conveyor#3162).

use std::collections::{BTreeMap, BTreeSet};

use crate::arch;
use crate::support;

use conveyor_actions::{ActionError, Authority, InvokeRequest, Precondition, invoke, registry};
use conveyor_auth::{ChannelAuthority, Role};
use serde_json::{Value, json};
use uuid::Uuid;

const PLAYBOOK: &str = include_str!("../../../.claude/skills/strategy-architect/SKILL.md");
const TOKEN: &str = "dev:alice";

/// The `allowed-actions` list of the playbook's frontmatter.
fn declared_actions() -> BTreeSet<String> {
    let frontmatter = PLAYBOOK
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---"))
        .expect("the playbook's frontmatter")
        .0;
    let value: Value = serde_saphyr::from_str(frontmatter).expect("YAML frontmatter");
    value["allowed-actions"]
        .as_array()
        .expect("the declared actions")
        .iter()
        .map(|action| action.as_str().expect("an action name").to_owned())
        .collect()
}

struct Session<'a> {
    pg: &'a support::Pg,
    seeded: &'a support::Seeded,
    grants: BTreeMap<String, bool>,
}

impl Session<'_> {
    async fn invoke(
        &self,
        action: &str,
        input: Value,
        version: Option<i64>,
    ) -> Result<Value, ActionError> {
        invoke(
            &self.pg.runtime,
            registry(),
            self.seeded.tenant,
            InvokeRequest {
                credential_alias: None,
                action: action.to_owned(),
                input,
                precondition: version.map(Precondition::Version),
                idempotency_key: None,
                approval_id: None,
                actor_id: self.seeded.user_id,
                actor_kind: "agent".to_owned(),
                role: Role::KataExecutor,
                policy: Default::default(),
                authority: Authority::Channel(ChannelAuthority::new(
                    "mcp",
                    None,
                    self.grants.clone(),
                )),
                request_id: None,
                trace_id: None,
                depth: 0,
                app_key: "conveyor".to_owned(),
                usage: None,
            },
        )
        .await
        .map(|outcome| outcome.body["output"].clone())
    }

    async fn author(&self, action: &str, input: Value, version: Option<i64>) -> Value {
        self.invoke(action, input, version)
            .await
            .unwrap_or_else(|error| panic!("{action}: {} {}", error.code, error.detail))
    }
}

/// A CRM board and its intake lane, prepared by a person.
async fn crm_board(running: &support::Running) -> (Value, Value) {
    let (status, project) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({ "title": "Strategy session pipeline", "project_type_code": "crm" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let input = json!({ "id": project["output"]["id"] });
    let (status, view) = running
        .invoke("projects.get", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = view["output"]["boards"][0]["id"].clone();
    let input = json!({ "id": board_id });
    let (status, board) = running
        .invoke("boards.get", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{board}");
    let intake = board["output"]["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "intake")
        .expect("an intake lane")["list"]["id"]
        .clone();
    (board_id, intake)
}

/// @verify=ARCHPK.14
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_strategy_architect_session_authors_and_cannot_approve() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let (pg, seeded) = (&f.pg, &f.seeded);
    let (board_id, list_id) = crm_board(&f.running).await;
    let programme_id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'Strategy session', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the programme");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'STRATSESSION', 'Strategy session', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    // A new campaign needs an open work package in its project.
    support::campaign::open_work_package(pg, seeded, project_id).await;
    sqlx::query(
        "INSERT INTO document
             (tenant_id, title, kind, status, meta, publishable, published_at, published_by)
         VALUES ($1, 'Campaign contract', 'document', 'active',
                 '{\"kind\": \"campaign_contract\", \"version\": \"1\"}'::jsonb,
                 true, now(), $2)",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("publish the campaign contract");

    // Store the declared list as the tenant's channel grant: everything else is off.
    let declared = declared_actions();
    let entries: Vec<(&str, bool)> = registry()
        .iter()
        .map(|spec| (spec.name.as_ref(), declared.contains(spec.name.as_ref())))
        .collect();
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the grant");
    conveyor_store::rbac::set_channel_policy_tx(&mut tx, seeded.tenant, "mcp", &entries)
        .await
        .expect("store the grant");
    tx.commit().await.expect("commit the grant");
    let grants = conveyor_store::rbac::channel_policy_for(&pg.runtime, seeded.tenant, "mcp")
        .await
        .expect("read the grant");
    let session = Session { pg, seeded, grants };

    let model = session
        .author(
            "models.create",
            json!({
                "title": "Strategy session",
                "language": "archimate",
                "language_version": "3.2",
            }),
            None,
        )
        .await;
    let mut elements = Vec::new();
    for kind in ["course_of_action", "capability"] {
        let input = json!({ "model_id": model["id"], "kind": kind, "name": kind });
        elements.push(session.author("model_elements.create", input, None).await);
    }
    session
        .author(
            "models.publish",
            json!({ "id": model["id"] }),
            model["version"].as_i64(),
        )
        .await;
    let set = session
        .author(
            "strategy.set_create",
            json!({
                "subject": "conveyor",
                "title": "Strategy session set",
                "programme_id": programme_id,
            }),
            None,
        )
        .await;
    let campaign = session
        .author(
            "campaign.create",
            json!({
                "name": "Strategy session campaign",
                "brief": { "reviewed": true, "objective": "session acceptance" },
                "accountable_seat": session.seeded.user_id,
                "strategy_set_id": set["id"],
                "course_of_action_element_id": elements[0]["id"],
                "programme_id": programme_id,
                "project_id": project_id,
                "board_id": board_id,
                "list_id": list_id,
                "lead_name": "Session lead",
                "lead_email": "session-lead@example.test",
                "lead_consent": true,
            }),
            None,
        )
        .await;
    assert!(campaign["campaign_id"].is_string(), "{campaign}");
    let capability = session
        .author(
            "capabilities.create",
            json!({ "code": "strategy-session", "label": "Strategy session" }),
            None,
        )
        .await;
    let link = session
        .author(
            "trace_links.create",
            json!({
                "from_type": "model_element",
                "from_id": elements[1]["id"],
                "to_type": "capability",
                "to_id": capability["id"],
                "kind": "realises",
            }),
            None,
        )
        .await;
    assert_eq!(link["to_id"], capability["id"], "{link}");

    // Its own complete artefact: the session may not approve it, and it stays a draft.
    let project = arch::project(&f.running, "architecture").await;
    let type_id = arch::type_id(&f.running, "stakeholder_map").await;
    let mut input = arch::artifact_extra(&f, &project, "stakeholder_map", "matrix", type_id).await;
    input["phase_code"] = json!("a");
    input["plateau"] = json!("psa");
    input["artifact_kind"] = json!("matrix");
    input["title"] = json!("Strategy session stakeholders");
    let artefact = session
        .author("architecture.artifacts_create", input, None)
        .await;
    let id = arch::id_of(&artefact);
    let refused = session
        .invoke(
            "architecture.artifacts_approve",
            json!({ "id": id }),
            artefact["version"].as_i64(),
        )
        .await
        .expect_err("the session approved its own artefact");
    assert_eq!(
        (refused.status, refused.code),
        (403, "action-forbidden"),
        "{}",
        refused.detail
    );
    let read = session
        .author("architecture.artifacts_get", json!({ "id": id }), None)
        .await;
    assert_eq!(read["status"], "draft", "{read}");
    // The same row is ready for approval: another person approves it unchanged.
    let approved = arch::approve_artifact(&f, &id).await;
    assert_eq!(approved["status"], "approved", "{approved}");

    // The other approval actions are refused at the grant, before any row is looked up, so the
    // id names nothing.
    for action in [
        "architecture.contracts_approve",
        "architecture.board_decide",
        "approvals.decide",
        "governed_assets.approve",
    ] {
        assert!(registry().get(action).is_some(), "{action} is not served");
        let refused = session
            .invoke(action, json!({ "id": Uuid::now_v7() }), Some(1))
            .await
            .expect_err("a strategy-architect session approved");
        assert_eq!(
            (refused.status, refused.code),
            (403, "action-forbidden"),
            "{action}: {}",
            refused.detail
        );
    }
}
