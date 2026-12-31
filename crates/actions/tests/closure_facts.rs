//! The project facts a closure relies on are written only by the action that owns them, a copy
//! does not inherit them, and a closure refuses a malformed one (conveyor#4627).

use crate::support;

use serde_json::{Value, json};
use support::close::*;

/// What `projects.close` and `projects.reopen` record.
const CLOSURE_KEYS: [&str; 6] = [
    "close_reason",
    "reopen_reason",
    "reopen_decision_ref",
    "reopen_cost",
    "reopen_scope",
    "reopened_at",
];

async fn invoke(running: &support::Running, action: &str, input: Value) -> (u16, Value) {
    running.invoke(action, TOKEN, input, None, None, None).await
}

fn error_code(body: &Value) -> &str {
    body["errors"][0]["code"].as_str().unwrap_or_default()
}

async fn project_of(running: &support::Running, project: &str) -> Value {
    let (status, body) = invoke(running, "projects.get", json!({"id": project})).await;
    assert_eq!(status, 200, "{body}");
    output(&body)["project"].clone()
}

async fn meta_of(running: &support::Running, project: &str) -> Value {
    project_of(running, project).await["meta"].clone()
}

/// Merge `patch` into the stored metadata directly, as a row written before this rule could be.
async fn store_meta(pg: &support::Pg, seeded: &support::Seeded, project: &str, patch: Value) {
    let written =
        sqlx::query("UPDATE project SET meta = meta || $3 WHERE tenant_id = $1 AND id = $2::uuid")
            .bind(seeded.tenant_id)
            .bind(project)
            .bind(patch)
            .execute(&pg.super_pool)
            .await
            .expect("write the metadata")
            .rows_affected();
    assert_eq!(written, 1);
}

async fn standalone(running: &support::Running, title: &str) -> String {
    let (status, body) = invoke(
        running,
        "projects.create",
        json!({"title": title, "project_type_code": "delivery"}),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// A standalone project closed with a reason and reopened under a rework verdict.
async fn reopened(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    title: &str,
) -> String {
    let project = standalone(running, title).await;
    let input = json!({"id": project, "reason": "delivered"});
    let approval =
        support::approved_gate(pg, seeded.tenant, running, TOKEN, "projects.close", &input).await;
    let (status, body) = running
        .invoke_approved("projects.close", TOKEN, input, None, approval)
        .await;
    assert_eq!(status, 200, "{body}");
    set_programme_meta(running, &project, json!({"viability": "rework"})).await;
    let (status, body) = invoke(
        running,
        "projects.reopen",
        json!({
            "id": project,
            "reason": "the scope is delivered again",
            "decision_ref": "DR-1",
            "cost": "one day",
            "scope": "the delivery",
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let meta = meta_of(running, &project).await;
    for key in CLOSURE_KEYS {
        assert!(meta[key].is_string(), "{key} is recorded: {meta}");
    }
    project
}

/// @verify=CLOSEFACT.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_general_edit_refuses_every_closure_fact() {
    let (pg, running, seeded) = fixture().await;
    let project = reopened(&pg, &running, &seeded, "General edit").await;
    let before = project_of(&running, &project).await;

    for key in CLOSURE_KEYS.into_iter().chain(["adm_profile"]) {
        for value in [json!("changed"), Value::Null] {
            let (status, body) = invoke(
                &running,
                "projects.update",
                json!({"id": project, "meta": {"note": "ordinary", key: value}}),
            )
            .await;
            assert_eq!(status, 422, "{key}: {body}");
            assert_eq!(error_code(&body), "meta_key_protected", "{key}: {body}");
            assert!(body.to_string().contains(&format!("`{key}`")), "{body}");
        }
    }
    assert_eq!(project_of(&running, &project).await, before);
}

/// @verify=CLOSEFACT.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_programme_edit_refuses_keys_it_does_not_own() {
    let (_pg, running, _seeded) = fixture().await;
    let project = standalone(&running, "Programme edit").await;
    let before = project_of(&running, &project).await;

    let owned = CLOSURE_KEYS
        .into_iter()
        .map(|key| (key, "closure-owned"))
        .chain([
            ("start_state", "start-owned"),
            ("start_card_id", "start-owned"),
        ]);
    for (key, owner) in owned {
        let (status, body) = invoke(
            &running,
            "projects.programme_meta",
            json!({"id": project, "meta": {key: "changed"}}),
        )
        .await;
        assert_eq!(status, 422, "{key}: {body}");
        assert_eq!(error_code(&body), "meta_key_protected", "{key}: {body}");
        assert!(
            body.to_string().contains(&format!("`{key}` is {owner}")),
            "the refusal names the key and its owner: {body}"
        );
    }
    assert_eq!(project_of(&running, &project).await, before);
}

/// @verify=CLOSEFACT.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_programme_sets_the_adm_profile() {
    let (_pg, running, _seeded) = fixture().await;
    let project = standalone(&running, "ADM profile").await;
    set_programme_meta(&running, &project, json!({"adm_profile": "a-h"})).await;
    assert_eq!(meta_of(&running, &project).await["adm_profile"], "a-h");
}

/// @verify=CLOSEFACT.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ordinary_edit_keeps_the_closure_facts() {
    let (pg, running, seeded) = fixture().await;
    let project = reopened(&pg, &running, &seeded, "Ordinary edit").await;
    let before = project_of(&running, &project).await;
    let version = before["version"].as_i64().expect("a project version");

    let (status, body) = running
        .invoke(
            "projects.update",
            TOKEN,
            json!({"id": project, "meta": {"note": "ordinary"}}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let mut expected = before["meta"].clone();
    expected["note"] = json!("ordinary");
    assert_eq!(meta_of(&running, &project).await, expected);
}

/// @verify=CLOSEFACT.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_copy_does_not_inherit_the_closure_or_the_verdict() {
    let (pg, running, seeded) = fixture().await;
    let source = reopened(&pg, &running, &seeded, "Copied project").await;
    let kept = json!({
        "tranche": 1,
        "track": "v2",
        "expected_outputs": ["evidence"],
        "closure_outputs": ["closure-review"],
        "note": "ordinary",
    });
    store_meta(&pg, &seeded, &source, kept.clone()).await;
    store_meta(
        &pg,
        &seeded,
        &source,
        json!({"measured_status": "archived"}),
    )
    .await;
    let before = project_of(&running, &source).await;

    let (status, body) = invoke(
        &running,
        "projects.clone",
        json!({"id": source, "name": "The copy"}),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let copy = meta_of(&running, &text(output(&body), "id")).await;
    for key in CLOSURE_KEYS
        .into_iter()
        .chain(["viability", "measured_status"])
    {
        assert!(copy.get(key).is_none(), "{key} is not copied: {copy}");
    }
    // The copy is bound to a start card of its own, never to the source's.
    let source_card = &before["meta"]["start_card_id"];
    assert!(
        source_card.is_string(),
        "the source has a start card: {before}"
    );
    assert!(copy["start_card_id"].is_string(), "{copy}");
    assert_ne!(&copy["start_card_id"], source_card);
    for (key, value) in kept.as_object().expect("an object") {
        assert_eq!(&copy[key], value, "{key} is copied: {copy}");
    }
    assert_eq!(project_of(&running, &source).await, before);
}

fn assert_malformed(status: u16, body: &Value, key: &str) {
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_fact_malformed", "{body}");
    assert!(body.to_string().contains(&format!("`{key}`")), "{body}");
}

/// @verify=CLOSEFACT.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_malformed_reopening_time_refuses_the_closure() {
    let (pg, running, seeded) = fixture().await;
    let (project, delegation) = closable_project_with_delegation(&pg, &running, &seeded).await;
    let plain = standalone(&running, "Plain archive").await;

    for value in [json!("yesterday"), json!(""), json!(20261230), Value::Null] {
        for id in [&project, &plain] {
            store_meta(&pg, &seeded, id, json!({"reopened_at": value})).await;
        }

        let (status, body) = close(&pg, &running, &seeded, &project).await;
        assert_malformed(status, &body, "reopened_at");
        let (status, body) = invoke(
            &running,
            "projects.close_request",
            json!({
                "id": project,
                "closure": "Another closure request.",
                "delegation_ref": delegation,
                "evidence": {},
            }),
        )
        .await;
        assert_malformed(status, &body, "reopened_at");
        let (status, body) = invoke(&running, "projects.archive", json!({"id": plain})).await;
        assert_malformed(status, &body, "reopened_at");
    }
    assert_eq!(project_status(&running, &project).await, "active");
    assert_eq!(project_status(&running, &plain).await, "active");

    sqlx::query("UPDATE project SET meta = meta - 'reopened_at' WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("remove the value");
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "a project never reopened closes: {body}");
}

/// @verify=CLOSEFACT.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_malformed_output_declaration_refuses_the_closure() {
    let (pg, running, seeded) = fixture().await;
    let project = standalone(&running, "Malformed declaration").await;
    for key in ["expected_outputs", "closure_outputs"] {
        for value in [
            json!("evidence"),
            json!({"evidence": true}),
            json!([7]),
            json!([" "]),
        ] {
            store_meta(&pg, &seeded, &project, json!({key: value})).await;
            let (status, body) = close(&pg, &running, &seeded, &project).await;
            assert_malformed(status, &body, key);
            assert_eq!(project_status(&running, &project).await, "active");
        }
        store_meta(&pg, &seeded, &project, json!({key: null})).await;
    }
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "no declaration, no output gate: {body}");
}

/// @verify=CLOSEFACT.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_programme_edit_stores_only_a_readable_output_declaration() {
    let (_pg, running, _seeded) = fixture().await;
    let project = standalone(&running, "Output declaration").await;
    let before = project_of(&running, &project).await;
    for key in ["expected_outputs", "closure_outputs"] {
        for value in [json!("evidence"), json!({}), json!([7]), json!([""])] {
            let (status, body) = invoke(
                &running,
                "projects.programme_meta",
                json!({"id": project, "meta": {key: value}}),
            )
            .await;
            assert_eq!(status, 422, "{key}: {body}");
            assert_eq!(error_code(&body), "invalid_value", "{key}: {body}");
            assert_eq!(body["errors"][0]["field"], key, "{body}");
        }
    }
    assert_eq!(project_of(&running, &project).await, before);

    for value in [json!(["evidence"]), json!([]), Value::Null] {
        set_programme_meta(&running, &project, json!({"closure_outputs": value})).await;
        assert_eq!(meta_of(&running, &project).await["closure_outputs"], value);
    }
}
