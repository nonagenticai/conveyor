//! `conveyor admin action invoke --actor-id` — an explicit, validated actor (#511).
//!
//! The operator CLI used to act only as the tenant's first active member, so a governance act
//! could never be performed by a DISTINCT approver — even though the live tenant carries
//! `conveyor-approver` for exactly that. `ActionCaller::new_as` selects the actor and refuses one
//! that is not an active member; this pins both halves down on the real engine.

use crate::card_spec_refusal::{dev_state, spawn_http};
use crate::common;

use conveyor_server::admin::action::{ActionCaller, CallError};
use conveyor_server::admin::install::{InstallArgs, run};
use conveyor_store as store;

fn manifest() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/tenant-install.json")
        .canonicalize()
        .expect("the checked-in install manifest")
}

#[tokio::test]
async fn a_named_actor_creates_as_itself_and_a_stranger_is_refused() {
    let db = common::TestDb::fresh().await;
    let pool = &db.super_pool;

    run(
        pool,
        &InstallArgs {
            slug: "actor-id",
            name: "Actor id test tenant",
            admin_email: "actor-admin@example.test",
            admin_name: "Actor Admin",
            tenant_id: None,
            manifest: Some(manifest()),
        },
        "conveyor",
    )
    .await
    .expect("install the tenant");
    let tenant = store::tenants::id_by_slug(pool, "actor-id")
        .await
        .expect("look up the tenant")
        .expect("the tenant exists");

    // A second ACTIVE member, distinct from the install admin — the approver the CLI lacked.
    let second: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, status)
         VALUES ('actor-id:second', 'actor-second@example.test', 'Second Member', 'active')
         RETURNING id",
    )
    .fetch_one(pool)
    .await
    .expect("insert the second user");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(tenant.as_uuid())
        .bind(second)
        .execute(pool)
        .await
        .expect("insert the second membership");

    // The named actor is who the engine attributes the write to.
    let caller = ActionCaller::new_as(pool, tenant, "conveyor", Some(second))
        .await
        .expect("an active member is a valid actor");
    let created = caller
        .call(
            "projects.create",
            serde_json::json!({"title": "A project owned by the named actor"}),
            None,
        )
        .await
        .expect("projects.create");
    let owner = created
        .get("owner_user_id")
        .and_then(serde_json::Value::as_str)
        .and_then(|raw| raw.parse::<uuid::Uuid>().ok());
    assert_eq!(
        owner,
        Some(second),
        "the named actor owns the project: {created}"
    );

    // The precondition is the CALL's, not the payload's: a stale `If-Match` is refused and the
    // current version writes. This is the path the record harness needs for the actions whose
    // edits are version-guarded (`projects.programme_meta`, `documents.publish`).
    let project_id: uuid::Uuid = created["id"]
        .as_str()
        .expect("the project id")
        .parse()
        .expect("a uuid");
    let version = created["version"].as_i64().expect("the project version");
    let written = caller
        .call_gated(
            "projects.programme_meta",
            serde_json::json!({"id": project_id, "meta": {"viability": "rework"}}),
            Some(version),
            None,
            None,
        )
        .await
        .expect("the current version writes");
    assert_eq!(
        written["project"]["meta"]["viability"], "rework",
        "{written}"
    );
    let stale = caller
        .call_gated(
            "projects.programme_meta",
            serde_json::json!({"id": project_id, "meta": {"viability": "fold"}}),
            Some(version - 1),
            None,
            None,
        )
        .await;
    assert!(
        matches!(&stale, Err(CallError::Action { status: 412, .. })),
        "a stale If-Match is refused: {:?}",
        stale.err().map(|error| error.to_string()),
    );

    // A user with no membership of this tenant can never be the actor.
    let stranger = uuid::Uuid::now_v7();
    let refused = ActionCaller::new_as(pool, tenant, "conveyor", Some(stranger)).await;
    assert!(
        matches!(&refused, Err(CallError::NotMember(id)) if *id == stranger),
        "a user outside the tenant must be refused: {:?}",
        refused.err().map(|error| error.to_string()),
    );

    // conveyor#4616: a command that needs a person takes a member registered as a person.
    // Also proves PERSON.1
    assert!(
        ActionCaller::human_as(pool, tenant, "conveyor", Some(second))
            .await
            .is_ok(),
        "a person may decide"
    );
    for kind in ["agent", "service"] {
        sqlx::query("UPDATE app_user SET kind = $2 WHERE id = $1")
            .bind(second)
            .bind(kind)
            .execute(pool)
            .await
            .expect("register the account's kind");
        let refused = ActionCaller::human_as(pool, tenant, "conveyor", Some(second)).await;
        assert!(
            matches!(&refused, Err(CallError::NotPerson(id)) if *id == second),
            "an account registered as {kind} decides nothing as a person: {:?}",
            refused.err().map(|error| error.to_string()),
        );
    }
}

/// The admin command (`human_as`) still decides a closure gate for a real person member (the
/// closure door rule is on #4717) and records its real route "through the admin command, on
/// behalf of <member>" so the decision is never read as that member's own web-session click.
#[tokio::test]
async fn human_as_decides_a_closure_gate_and_records_its_route() {
    let db = common::TestDb::fresh().await;
    let pool = &db.super_pool;
    run(
        pool,
        &InstallArgs {
            slug: "admin-door",
            name: "Admin door test tenant",
            admin_email: "door-admin@example.test",
            admin_name: "Admin Door",
            tenant_id: None,
            manifest: Some(manifest()),
        },
        "conveyor",
    )
    .await
    .expect("install the tenant");
    let tenant = store::tenants::id_by_slug(pool, "admin-door")
        .await
        .expect("look up the tenant")
        .expect("the tenant exists");
    let admin: uuid::Uuid = sqlx::query_scalar(
        "SELECT id FROM app_user WHERE lower(email) = 'door-admin@example.test' LIMIT 1",
    )
    .fetch_one(pool)
    .await
    .expect("the installed admin user");
    let member: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, kind)
         VALUES ('admin-door:member', 'door-member@example.test', 'Door Member', 'human')
         RETURNING id",
    )
    .fetch_one(pool)
    .await
    .expect("insert a human member");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(tenant.as_uuid())
        .bind(member)
        .execute(pool)
        .await
        .expect("insert the member's membership");

    let closure: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, requested_by)
         VALUES ($1, 'closure', 'pm', 'pending', $2) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(admin)
    .fetch_one(pool)
    .await
    .expect("insert a pending closure gate");
    let caller = ActionCaller::human_as(pool, tenant, "conveyor", Some(member))
        .await
        .expect("a registered person member is accepted as an actor");
    caller
        .call(
            "approvals.decide",
            serde_json::json!({"approval_id": closure, "decision": "approve",
                               "note": "close it from the admin command"}),
            None,
        )
        .await
        .expect("the admin command decides a closure gate for a real person member");
    let (kind, via): (String, serde_json::Value) =
        sqlx::query_as("SELECT decided_by_kind, via FROM approval_decision WHERE approval_id = $1")
            .bind(closure)
            .fetch_one(pool)
            .await
            .expect("read the closure decision");
    assert_eq!(kind, "human");
    assert_eq!(
        via["route"], "through the admin command, on behalf of Door Member",
        "{via}"
    );
    assert_eq!(via["admin_command"], true, "{via}");
    assert_eq!(via["on_behalf_of"], member.to_string(), "{via}");
    let status: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(closure)
        .fetch_one(pool)
        .await
        .expect("read the closure gate");
    assert_eq!(status, "approved");

    // An ordinary gate still works under the admin command, and records its real route.
    let ordinary: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, requested_by)
         VALUES ($1, 'ordinary_choice', 'pm', 'pending', $2) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(admin)
    .fetch_one(pool)
    .await
    .expect("insert an ordinary pending gate");
    caller
        .call(
            "approvals.decide",
            serde_json::json!({"approval_id": ordinary, "decision": "approve",
                               "note": "the evidence was read"}),
            None,
        )
        .await
        .expect("the admin command decides an ordinary gate");
    let (kind, via): (String, serde_json::Value) =
        sqlx::query_as("SELECT decided_by_kind, via FROM approval_decision WHERE approval_id = $1")
            .bind(ordinary)
            .fetch_one(pool)
            .await
            .expect("read the ordinary decision");
    assert_eq!(kind, "human");
    assert_eq!(
        via["route"], "through the admin command, on behalf of Door Member",
        "{via}"
    );
    assert_eq!(via["admin_command"], true, "{via}");
    assert_eq!(via["on_behalf_of"], member.to_string(), "{via}");
}

/// The tenant's policy row for a closure, as stored.
async fn closure_policy(
    db: &common::TestDb,
    tenant: conveyor_domain::TenantId,
) -> Option<serde_json::Value> {
    sqlx::query_scalar(
        "SELECT to_jsonb(p) FROM approval_policy p WHERE p.tenant_id = $1 AND p.action = 'closure'",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&db.super_pool)
    .await
    .expect("read the stored policy")
}

/// The admin command acts for a person. It neither gives a gate to an agent role nor takes it back,
/// and the setting stays as it was. The same person does both in their own session.
/// @verify=AUTONOMY.15
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_gives_a_gate_to_an_agent_role_in_their_own_session() {
    let db = common::TestDb::fresh().await;
    conveyor_server::seed::dev(&db.owner)
        .await
        .expect("seed dev");
    let tenant = store::tenants::id_by_slug(&db.super_pool, "dev-a")
        .await
        .expect("look up the tenant")
        .expect("the tenant exists");
    let person: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:alice'")
            .fetch_one(&db.super_pool)
            .await
            .expect("the person");
    let command = ActionCaller::human_as(&db.super_pool, tenant, "conveyor", Some(person))
        .await
        .expect("the command acts for the person");
    let base = spawn_http(dev_state(&db).await).await;

    let policy = |gate: &str, role: Option<&str>| match role {
        Some(role) => serde_json::json!({
            "action": gate, "approval": "required", "self_approval": "forbidden",
            "approver_kind": "agent", "conditions": {"agent_role": role},
        }),
        None => serde_json::json!({
            "action": gate, "approval": "required", "self_approval": "forbidden",
            "approver_kind": "human",
        }),
    };
    let in_their_session = async |role: Option<&str>| {
        let response = reqwest::Client::new()
            .post(format!(
                "{base}/api/actions/approval_policies.set/invocations"
            ))
            .header("authorization", "Bearer dev:alice")
            .json(&serde_json::json!({"input": policy("closure", role)}))
            .send()
            .await
            .expect("the person's own call");
        let status = response.status().as_u16();
        let body = response.text().await.expect("the answer");
        assert_eq!(status, 200, "{role:?}: {body}");
    };
    let refused_by_the_command = async |what: &str, role: Option<&str>| {
        let before = closure_policy(&db, tenant).await;
        let answer = command
            .call("approval_policies.set", policy("closure", role), None)
            .await;
        assert!(
            matches!(&answer, Err(CallError::Action { status: 403, detail, .. })
                if detail.contains("in their own session")),
            "{what}: {:?}",
            answer.map_err(|error| error.to_string()),
        );
        assert_eq!(closure_policy(&db, tenant).await, before, "{what}");
    };

    // The command does set a policy that leaves its gate with a person.
    command
        .call("approval_policies.set", policy("baseline", None), None)
        .await
        .expect("a policy that names a person");

    assert_eq!(closure_policy(&db, tenant).await, None);
    refused_by_the_command("giving the gate", Some("quality")).await;

    in_their_session(Some("quality")).await;
    let given = closure_policy(&db, tenant).await.expect("the setting");
    assert_eq!(given["approver_kind"], "agent", "{given}");
    assert_eq!(given["conditions"]["agent_role"], "quality", "{given}");

    refused_by_the_command("taking the gate back", None).await;
    refused_by_the_command("giving the gate to another role", Some("release")).await;

    in_their_session(None).await;
    let taken_back = closure_policy(&db, tenant).await.expect("the setting");
    assert_eq!(taken_back["approver_kind"], "human", "{taken_back}");
}
