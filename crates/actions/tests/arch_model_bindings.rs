//! C-U6 — bind the published programme model to campaigns, benefits and strategy sets, with
//! live authoring, a committed mirror, a binding-completeness check, model-backed Phase A/B
//! artefact advance and `benefits.trace` over B1–B12 (conveyor#3164).
//!
//! `cargo test -p conveyor-actions --test arch_model_bindings`.
//!
//! scenario id CU6.1 `cu6_live_authoring_and_committed_mirror`
//! scenario id CU6.2 `cu6_mirror_hash_mismatch_fails_named`
//! scenario id CU6.3 `cu6_every_binding_is_counted`
//! scenario id CU6.4 `cu6_capability_and_value_stream_rows_have_exactly_one_traces_link`
//! scenario id CU6.5 `cu6_missing_binding_is_listed_unbound`
//! scenario id CU6.6 `cu6_element_counts_and_unique_keys_are_enforced`
//! scenario id CU6.7 `cu6_duplicate_traces_link_fails_named`
//! scenario id CU6.8 `cu6_model_backed_phase_a_b_artefacts_advance`
//! scenario id CU6.9 `cu6_benefits_trace_over_published_model_and_b1_b12`
//! scenario id CU6.10 `cu6_store_carries_model_anchors_and_enforces_at_most_one`
//! scenario id CU6.11 `cu6_models_surface_create_and_output_carry_anchors`
//! scenario id CU6.12 `cu6_models_surface_refuses_double_anchor_and_updates_set_and_clear`

mod support;

#[path = "../../api/tests/architecture_support/mod.rs"]
mod arch;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use conveyor_store::begin_scoped;
use conveyor_store::model::{
    ModelPatch, ModelStoreError, NewModel, create_model_tx, get_model_tx, update_model_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// An unset anchor is omitted from `ModelOut` (`skip_serializing_if`), not serialized as
/// `null`; assert the member is absent rather than relying on `Value::is_null` (which also
/// passes for a missing key).
fn assert_absent(value: &Value, field: &str) {
    assert!(
        value.get(field).is_none(),
        "{field} must be omitted when unset: {value}"
    );
}

/// A named `model-anchor-conflict` refusal whose `errors[]` names exactly the conflicting
/// anchors.
fn assert_anchor_conflict(body: &Value, expected: &[&str]) {
    assert_eq!(
        body["type"].as_str(),
        Some("model-anchor-conflict"),
        "not the named anchor conflict: {body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("at most one of project_id")),
        "the conflict detail is not named: {body}"
    );
    let errors = body["errors"]
        .as_array()
        .unwrap_or_else(|| panic!("anchor conflict must carry errors[]: {body}"));
    let fields: Vec<&str> = errors
        .iter()
        .map(|error| {
            error["field"]
                .as_str()
                .unwrap_or_else(|| panic!("field error without a field: {body}"))
        })
        .collect();
    assert_eq!(fields, expected, "conflicting anchor fields: {body}");
    assert!(
        errors
            .iter()
            .all(|error| error["code"] == "at_most_one_anchor"),
        "every conflicting field must carry at_most_one_anchor: {body}"
    );
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn active_capability_codes() -> Vec<String> {
    (1..=24).map(|n| format!("C-{n:02}")).collect()
}

async fn agent_fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

// ── CU6.1 / CU6.2 — live authoring + the committed mirror ────────────────────────────────

/// Exercise live authoring (`models.create`, `model_elements.*`, `model_relationships.*`,
/// `model_views.*`), validate and publish; return the published content_hash.
async fn live_authored_published_model(running: &support::Running) -> String {
    let (status, created) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": format!("C-U6 live authoring {}", Uuid::now_v7().simple()),
                "language": "archimate",
                "language_version": "3.2"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create: {created}");
    let model_id = text(output(&created), "id");
    let version = output(&created)["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("the model version in {created}"));

    let (status, driver) = running
        .invoke(
            "model_elements.create",
            TOKEN,
            json!({
                "model_id": model_id,
                "kind": "driver",
                "name": "Traceable decisions",
                "meta": {"key": "dr-01"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_elements.create driver: {driver}");
    let driver_id = text(output(&driver), "id");

    let (status, goal) = running
        .invoke(
            "model_elements.create",
            TOKEN,
            json!({
                "model_id": model_id,
                "kind": "goal",
                "name": "Every binding counted",
                "meta": {"key": "go-01"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_elements.create goal: {goal}");
    let goal_id = text(output(&goal), "id");

    let (status, relationship) = running
        .invoke(
            "model_relationships.create",
            TOKEN,
            json!({
                "model_id": model_id,
                "kind": "influence",
                "source_id": driver_id,
                "target_id": goal_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_relationships.create: {relationship}");

    let (status, view) = running
        .invoke(
            "model_views.create",
            TOKEN,
            json!({
                "model_id": model_id,
                "kind": "archimate_view",
                "name": "Overview",
                "meta": {"viewpoint": "Motivation", "metamodel": "ArchiMate 3.2"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_views.create: {view}");

    let (status, validate) = running
        .invoke(
            "models.validate",
            TOKEN,
            json!({"id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.validate: {validate}");
    let validated_hash = text(output(&validate), "content_hash");
    assert_eq!(
        validated_hash.len(),
        64,
        "a content_hash is returned: {validate}"
    );

    let (status, published) = running
        .invoke(
            "models.publish",
            TOKEN,
            json!({"id": model_id}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.publish: {published}");
    let published_hash = text(output(&published), "content_hash");
    assert_eq!(
        published_hash, validated_hash,
        "publish content_hash: {published}"
    );
    published_hash
}

/// Copy the committed mirror manifest + model into a temp dir and set `content_hash`.
fn temp_mirror(content_hash: Option<&str>) -> PathBuf {
    let root = repo_root();
    let tmp = std::env::temp_dir().join(format!("programme-mirror-{}", Uuid::now_v7().simple()));
    std::fs::create_dir_all(tmp.join("models")).expect("create temp models dir");
    let manifest_path = root.join("docs/architecture/programme/manifest.json");
    std::fs::copy(
        root.join("docs/architecture/programme/models/programme_strategy.archimate.json"),
        tmp.join("models/programme_strategy.archimate.json"),
    )
    .expect("copy programme model");
    let mut manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path).expect("read manifest"))
            .expect("manifest JSON");
    manifest["content_hash"] = match content_hash {
        Some(hash) => json!(hash),
        None => Value::Null,
    };
    std::fs::write(
        tmp.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).expect("serialise manifest"),
    )
    .expect("write temp manifest");
    tmp.join("manifest.json")
}

fn run_mirror_check(manifest: &Path, published: Option<&str>) -> std::process::Output {
    let root = repo_root();
    let mut command = Command::new("python3");
    command
        .arg("-I")
        .arg(root.join("scripts/check-programme-model-mirror.py"))
        .arg("--manifest")
        .arg(manifest);
    if let Some(hash) = published {
        command.arg("--published-hash").arg(hash);
    }
    command
        .current_dir(&root)
        .output()
        .expect("run check-programme-model-mirror.py")
}

/// @verify=CU6.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_live_authoring_and_committed_mirror() {
    let (_pg, running, _seeded) = agent_fixture().await;
    let published_hash = live_authored_published_model(&running).await;

    // A mirror manifest whose content_hash is the published revision hash passes the check.
    let manifest = temp_mirror(Some(&published_hash));
    let output = run_mirror_check(&manifest, Some(&published_hash));
    assert!(
        output.status.success(),
        "matching mirror failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let _ = std::fs::remove_dir_all(manifest.parent().expect("temp dir"));
}

/// @verify=CU6.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_mirror_hash_mismatch_fails_named() {
    let wrong = "0".repeat(64);
    let published = "f".repeat(64);
    let manifest = temp_mirror(Some(&wrong));
    let output = run_mirror_check(&manifest, Some(&published));
    assert!(
        !output.status.success(),
        "a hash mismatch passed the mirror check"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("does not equal the published revision content_hash"),
        "the mismatch is not named: {stderr}"
    );
    let _ = std::fs::remove_dir_all(manifest.parent().expect("temp dir"));
}

// ── CU6.3–CU6.7 — binding completeness, uniqueness, unbound reporting ───────────────────

struct BindingFixture {
    model_id: Uuid,
    programme_id: Uuid,
    capability_rows: BTreeMap<String, Uuid>,
    capability_elements: BTreeMap<String, Uuid>,
    value_stream_rows: BTreeMap<String, Uuid>,
    value_stream_elements: BTreeMap<String, Uuid>,
    campaign_id: Uuid,
    benefit_id: Uuid,
    strategy_set_id: Uuid,
}

async fn insert_element(
    pg: &support::Pg,
    tenant: Uuid,
    model: Uuid,
    kind: &str,
    key: &str,
    name: &str,
    extra: Value,
) -> Uuid {
    let mut meta = serde_json::Map::new();
    meta.insert("key".to_owned(), json!(key));
    if let Value::Object(extra) = extra {
        for (field, value) in extra {
            meta.insert(field, value);
        }
    }
    sqlx::query_scalar(
        "INSERT INTO model_element (tenant_id, model_id, kind, name, meta)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(tenant)
    .bind(model)
    .bind(kind)
    .bind(name)
    .bind(Value::Object(meta))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert model_element")
}

async fn insert_link(
    pg: &support::Pg,
    tenant: Uuid,
    from_type: &str,
    from_id: Uuid,
    to_type: &str,
    to_id: Uuid,
    kind: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO trace_link (tenant_id, from_type, from_id, to_type, to_id, kind)
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(tenant)
    .bind(from_type)
    .bind(from_id)
    .bind(to_type)
    .bind(to_id)
    .bind(kind)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert trace_link")
}

/// Seed the 24 active capabilities, 3 value streams, 14 stages, 7 COAs, 33 principles, one
/// outcome and one goal, and bind every capability, value stream, campaign, benefit and
/// strategy set to the model.
async fn binding_fixture(pg: &support::Pg, seeded: &support::Seeded) -> BindingFixture {
    let tenant = seeded.tenant_id;
    let portfolio_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portfolio (tenant_id, key, name)
         VALUES ($1, 'default', 'Default portfolio')
         ON CONFLICT (tenant_id, key) DO UPDATE SET name = EXCLUDED.name
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("default portfolio");

    let programme_id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(format!("Programme binding {}", Uuid::now_v7().simple()))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("programme row");
    let model_id: Uuid = sqlx::query_scalar(
        "INSERT INTO model (tenant_id, language, language_version, title, programme_id, meta)
         VALUES ($1, 'archimate', '3.2', 'Programme binding model', $2, '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant)
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("model row");

    let mut capability_elements = BTreeMap::new();
    let mut capability_rows = BTreeMap::new();
    for code in active_capability_codes() {
        let key = code.to_ascii_lowercase();
        let element = insert_element(
            pg,
            tenant,
            model_id,
            "capability",
            &key,
            &format!("Capability {code}"),
            json!({}),
        )
        .await;
        capability_elements.insert(code.clone(), element);
        let row: Uuid = sqlx::query_scalar(
            "INSERT INTO capability (tenant_id, portfolio_id, code, label, status, meta)
             VALUES ($1, $2, $3, $4, 'active', '{\"catalogue_id\": \"business\"}'::jsonb)
             RETURNING id",
        )
        .bind(tenant)
        .bind(portfolio_id)
        .bind(&code)
        .bind(format!("Capability {code}"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("capability row");
        capability_rows.insert(code, row);
    }

    let mut value_stream_elements = BTreeMap::new();
    let mut value_stream_rows = BTreeMap::new();
    for key in ["vs-01", "vs-02", "vs-03"] {
        let element = insert_element(
            pg,
            tenant,
            model_id,
            "value_stream",
            key,
            &format!("Value stream {key}"),
            json!({}),
        )
        .await;
        value_stream_elements.insert(key.to_owned(), element);
        let row: Uuid = sqlx::query_scalar(
            "INSERT INTO value_stream (tenant_id, portfolio_id, key, name, status)
             VALUES ($1, $2, $3, $4, 'active') RETURNING id",
        )
        .bind(tenant)
        .bind(portfolio_id)
        .bind(key)
        .bind(format!("Value stream {key}"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("value_stream row");
        value_stream_rows.insert(key.to_owned(), row);
    }
    for n in 1..=14 {
        let key = format!("st-{n:02}");
        insert_element(
            pg,
            tenant,
            model_id,
            "value_stream",
            &key,
            &format!("Stage {key}"),
            json!({"type": "stage"}),
        )
        .await;
    }
    let mut coa_id = Uuid::nil();
    for n in 1..=7 {
        let key = format!("coa-{n:02}");
        let element = insert_element(
            pg,
            tenant,
            model_id,
            "course_of_action",
            &key,
            &format!("Course of action {key}"),
            json!({}),
        )
        .await;
        if n == 1 {
            coa_id = element;
        }
    }
    for n in 1..=33 {
        let key = format!("ap-{n:02}");
        insert_element(
            pg,
            tenant,
            model_id,
            "principle",
            &key,
            &format!("Principle {key}"),
            json!({}),
        )
        .await;
    }
    let outcome_id = insert_element(
        pg,
        tenant,
        model_id,
        "outcome",
        "out-04",
        "Outcome 04",
        json!({}),
    )
    .await;
    let goal_id = insert_element(pg, tenant, model_id, "goal", "go-01", "Goal 01", json!({})).await;

    // Bind every active capability and value-stream row to its element.
    for (code, row) in &capability_rows {
        let element = capability_elements[code];
        insert_link(
            pg,
            tenant,
            "capability",
            *row,
            "model_element",
            element,
            "traces",
        )
        .await;
    }
    for (key, row) in &value_stream_rows {
        let element = value_stream_elements[key];
        insert_link(
            pg,
            tenant,
            "value_stream",
            *row,
            "model_element",
            element,
            "traces",
        )
        .await;
    }

    // Strategy set anchored to the programme, bound to the goal by `derives`.
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, kind, status)
         VALUES ($1, 'Strategy set document', 'document', 'active') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("strategy document");
    let strategy_set_id: Uuid = sqlx::query_scalar(
        "INSERT INTO strategy_set (tenant_id, subject, title, document_id, programme_id)
         VALUES ($1, 'conveyor', 'Programme strategy set', $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(document_id)
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("strategy_set row");
    insert_link(
        pg,
        tenant,
        "strategy_set",
        strategy_set_id,
        "model_element",
        goal_id,
        "derives",
    )
    .await;

    // Campaign anchored to the programme, a project of it and the strategy set, realising COA-01.
    let campaign_project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Bound campaign project', $3) RETURNING id",
    )
    .bind(tenant)
    .bind(format!("BOUND-{}", Uuid::now_v7().simple()))
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign project row");
    let campaign_id: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign
             (tenant_id, name, brief, accountable_seat, status, programme_id, strategy_set_id,
              project_id)
         VALUES ($1, 'Bound campaign', '{}'::jsonb, $2, 'active', $3, $4, $5) RETURNING id",
    )
    .bind(tenant)
    .bind(seeded.user_id)
    .bind(programme_id)
    .bind(strategy_set_id)
    .bind(campaign_project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign row");
    insert_link(
        pg,
        tenant,
        "campaign",
        campaign_id,
        "model_element",
        coa_id,
        "realises",
    )
    .await;

    // Benefit profile in the programme, traced from the outcome element.
    let benefit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference, description, status)
         VALUES ($1, $2, 'B1', 'Benefit B1', 'active') RETURNING id",
    )
    .bind(tenant)
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("benefit_profile row");
    insert_link(
        pg,
        tenant,
        "model_element",
        outcome_id,
        "benefit_profile",
        benefit_id,
        "realises",
    )
    .await;

    BindingFixture {
        model_id,
        programme_id,
        capability_rows,
        capability_elements,
        value_stream_rows,
        value_stream_elements,
        campaign_id,
        benefit_id,
        strategy_set_id,
    }
}

async fn traceability(running: &support::Running, model_id: Uuid) -> Value {
    let (status, body) = running
        .invoke(
            "models.traceability",
            TOKEN,
            json!({"model_id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.traceability: {body}");
    output(&body).clone()
}

/// @verify=CU6.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_every_binding_is_counted() {
    let (pg, running, seeded) = agent_fixture().await;
    let fixture = binding_fixture(&pg, &seeded).await;
    let trace = traceability(&running, fixture.model_id).await;
    let bindings = &trace["bindings"];
    assert_eq!(bindings["complete"], json!(true), "{trace}");
    assert_eq!(
        bindings["unbound"].as_array().map(Vec::len),
        Some(0),
        "{trace}"
    );
    assert_eq!(
        bindings["duplicates"].as_array().map(Vec::len),
        Some(0),
        "{trace}"
    );
    assert_eq!(
        bindings["counts"]["capabilities_active"],
        json!(24),
        "{trace}"
    );
    assert_eq!(
        bindings["counts"]["capabilities_bound"],
        json!(24),
        "{trace}"
    );
    assert_eq!(
        bindings["counts"]["value_streams_active"],
        json!(3),
        "{trace}"
    );
    assert_eq!(
        bindings["counts"]["value_streams_bound"],
        json!(3),
        "{trace}"
    );
    assert_eq!(bindings["counts"]["campaigns_total"], json!(1), "{trace}");
    assert_eq!(bindings["counts"]["campaigns_bound"], json!(1), "{trace}");
    assert_eq!(bindings["counts"]["benefits_total"], json!(1), "{trace}");
    assert_eq!(bindings["counts"]["benefits_bound"], json!(1), "{trace}");
    assert_eq!(
        bindings["counts"]["strategy_sets_total"],
        json!(1),
        "{trace}"
    );
    assert_eq!(
        bindings["counts"]["strategy_sets_bound"],
        json!(1),
        "{trace}"
    );
    let _ = (
        fixture.programme_id,
        fixture.campaign_id,
        fixture.benefit_id,
        fixture.strategy_set_id,
    );
}

/// An active agent capability (no `meta.catalogue_id`) is not part of the business catalogue, so
/// it is neither counted nor listed as unbound; a catalogue code outside the catalogue is missing.
///
/// @verify=ARCHPK.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_agent_capabilities_are_outside_the_binding_check() {
    let (pg, running, seeded) = agent_fixture().await;
    let fixture = binding_fixture(&pg, &seeded).await;

    sqlx::query(
        "INSERT INTO capability (tenant_id, portfolio_id, code, label, status)
         SELECT tenant_id, portfolio_id, 'binding.agent_probe', 'Agent probe', 'active'
           FROM capability WHERE id = $1",
    )
    .bind(fixture.capability_rows["C-01"])
    .execute(&pg.super_pool)
    .await
    .expect("agent capability row");
    let trace = traceability(&running, fixture.model_id).await;
    let bindings = &trace["bindings"];
    assert_eq!(bindings["complete"], json!(true), "{trace}");
    assert_eq!(
        bindings["counts"]["capabilities_active"],
        json!(24),
        "{trace}"
    );
    assert_eq!(bindings["unbound"], json!([]), "{trace}");

    // C-21 loses its catalogue id: the row no longer stands for the catalogue capability.
    sqlx::query("UPDATE capability SET meta = meta - 'catalogue_id' WHERE id = $1")
        .bind(fixture.capability_rows["C-21"])
        .execute(&pg.super_pool)
        .await
        .expect("clear the C-21 catalogue id");
    let trace = traceability(&running, fixture.model_id).await;
    let bindings = &trace["bindings"];
    assert_eq!(bindings["complete"], json!(false), "{trace}");
    assert_eq!(
        bindings["counts"]["capabilities_active"],
        json!(23),
        "{trace}"
    );
    let unbound = bindings["unbound"].as_array().expect("unbound array");
    assert_eq!(unbound.len(), 1, "{trace}");
    assert_eq!(unbound[0]["key"], json!("C-21"), "{trace}");
}

/// @verify=CU6.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_capability_and_value_stream_rows_have_exactly_one_traces_link() {
    let (pg, running, seeded) = agent_fixture().await;
    let fixture = binding_fixture(&pg, &seeded).await;

    // Every capability row and value stream row has exactly one active `traces` link to its
    // element, checked directly and through the report.
    let multi: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM (
             SELECT from_type, from_id, to_type, to_id, count(*) AS n
               FROM trace_link
              WHERE tenant_id = $1 AND kind = 'traces'
                AND from_type IN ('capability', 'value_stream')
                AND to_type = 'model_element'
              GROUP BY from_type, from_id, to_type, to_id
             HAVING count(*) > 1
         ) duplicates",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("duplicate traces count");
    assert_eq!(
        multi, 0,
        "a capability/value_stream has more than one traces link"
    );

    let linked: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM trace_link
          WHERE tenant_id = $1 AND kind = 'traces'
            AND from_type = 'capability' AND to_type = 'model_element'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability traces count");
    assert_eq!(
        linked, 24,
        "expected exactly one traces link per active capability"
    );

    let trace = traceability(&running, fixture.model_id).await;
    let bindings = &trace["bindings"];
    assert_eq!(
        bindings["counts"]["capabilities_bound"],
        json!(24),
        "{trace}"
    );
    assert_eq!(
        bindings["counts"]["value_streams_bound"],
        json!(3),
        "{trace}"
    );
    assert_eq!(
        bindings["unbound"].as_array().map(Vec::len),
        Some(0),
        "{trace}"
    );
    assert_eq!(bindings["complete"], json!(true), "{trace}");
}

/// @verify=CU6.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_missing_binding_is_listed_unbound() {
    let (pg, running, seeded) = agent_fixture().await;
    let fixture = binding_fixture(&pg, &seeded).await;

    // Remove C-21's traces link.
    let row = fixture.capability_rows["C-21"];
    sqlx::query(
        "DELETE FROM trace_link
          WHERE tenant_id = $1 AND from_type = 'capability' AND from_id = $2 AND kind = 'traces'",
    )
    .bind(seeded.tenant_id)
    .bind(row)
    .execute(&pg.super_pool)
    .await
    .expect("delete C-21 trace link");
    let links_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM trace_link WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("trace_link count");

    let trace = traceability(&running, fixture.model_id).await;
    let bindings = &trace["bindings"];
    assert_eq!(bindings["complete"], json!(false), "{trace}");
    let unbound = bindings["unbound"].as_array().expect("unbound array");
    assert!(
        unbound
            .iter()
            .any(|item| { item["kind"] == json!("capability") && item["key"] == json!("C-21") }),
        "C-21 is not listed unbound: {trace}"
    );
    // Nothing is invented: no trace link was written by the read.
    let links_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM trace_link WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("trace_link count after");
    assert_eq!(
        links_before, links_after,
        "the binding check wrote a trace link"
    );
}

/// @verify=CU6.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_element_counts_and_unique_keys_are_enforced() {
    let (pg, running, seeded) = agent_fixture().await;
    let fixture = binding_fixture(&pg, &seeded).await;

    let clean = traceability(&running, fixture.model_id).await;
    let counts = &clean["bindings"]["element_counts"];
    assert_eq!(counts["capability"], json!(24), "{clean}");
    assert_eq!(counts["value_stream"], json!(3), "{clean}");
    assert_eq!(counts["stage"], json!(14), "{clean}");
    assert_eq!(counts["course_of_action"], json!(7), "{clean}");
    assert_eq!(counts["principle"], json!(33), "{clean}");
    assert_eq!(counts["complete"], json!(true), "{clean}");

    // A duplicate canonical key fails named and breaks the count.
    insert_element(
        &pg,
        seeded.tenant_id,
        fixture.model_id,
        "capability",
        "c-01",
        "Duplicate C-01",
        json!({}),
    )
    .await;
    let duplicate = traceability(&running, fixture.model_id).await;
    let bindings = &duplicate["bindings"];
    assert_eq!(bindings["complete"], json!(false), "{duplicate}");
    assert_eq!(
        bindings["element_counts"]["capability"],
        json!(25),
        "{duplicate}"
    );
    assert_eq!(
        bindings["element_counts"]["capability_expected"],
        json!(24),
        "{duplicate}"
    );
    let dupes = bindings["duplicates"].as_array().expect("duplicates array");
    assert!(
        dupes.iter().any(|item| {
            item["kind"] == json!("model_element.meta.key") && item["key"] == json!("c-01")
        }),
        "duplicate canonical key c-01 is not named: {duplicate}"
    );
    let _ = fixture.value_stream_elements;
}

/// @verify=CU6.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_duplicate_traces_link_fails_named() {
    let (pg, running, seeded) = agent_fixture().await;
    let fixture = binding_fixture(&pg, &seeded).await;

    // A second active `traces` link for the C-01 row element pair, in the opposite direction.
    let row = fixture.capability_rows["C-01"];
    let element = fixture.capability_elements["C-01"];
    insert_link(
        &pg,
        seeded.tenant_id,
        "model_element",
        element,
        "capability",
        row,
        "traces",
    )
    .await;

    let trace = traceability(&running, fixture.model_id).await;
    let bindings = &trace["bindings"];
    assert_eq!(bindings["complete"], json!(false), "{trace}");
    let dupes = bindings["duplicates"].as_array().expect("duplicates array");
    assert!(
        dupes.iter().any(|item| {
            item["kind"] == json!("trace_link.traces") && item["key"] == json!("C-01")
        }),
        "duplicate C-01 traces edge is not named: {trace}"
    );
    let _ = (
        fixture.programme_id,
        fixture.campaign_id,
        fixture.benefit_id,
        fixture.strategy_set_id,
        fixture.value_stream_rows,
        fixture.value_stream_elements,
    );
}

// ── CU6.8 — model-backed Phase A/B artefact advance ─────────────────────────────────────

struct PublishedModel {
    model_id: String,
    view_id: String,
    content_hash: String,
}

async fn published_model(f: &arch::Fixture, title: &str) -> PublishedModel {
    let created = arch::created(
        &f.running,
        "models.create",
        json!({"title": title, "language": "archimate", "language_version": "3.2"}),
        None,
    )
    .await;
    let model_id = arch::id_of(&created);
    arch::created(
        &f.running,
        "model_elements.create",
        json!({"model_id": model_id, "kind": "goal", "name": "Keep artefacts bound"}),
        None,
    )
    .await;
    let view = arch::created(
        &f.running,
        "model_views.create",
        json!({
            "model_id": model_id,
            "kind": "archimate_view",
            "name": "Overview",
            "meta": {"viewpoint": "Motivation", "metamodel": "ArchiMate 3.2"},
        }),
        None,
    )
    .await;
    let view_id = arch::id_of(&view);
    let publish = arch::created(
        &f.running,
        "models.publish",
        json!({"id": model_id}),
        Some(&format!("\"{}\"", created["version"])),
    )
    .await;
    PublishedModel {
        model_id,
        view_id,
        content_hash: publish["content_hash"]
            .as_str()
            .unwrap_or_else(|| panic!("the published content hash: {publish}"))
            .to_owned(),
    }
}

fn binding_meta(model: &PublishedModel) -> Value {
    json!({
        "model_id": model.model_id,
        "view_id": model.view_id,
        "graph_hash": model.content_hash,
    })
}

async fn approved_bound_artefact(
    f: &arch::Fixture,
    project: &str,
    key: &str,
    phase: &str,
    plateau: &str,
    kind: &str,
    model: &PublishedModel,
) {
    let artifact_type_id = arch::type_id(&f.running, key).await;
    let mut extra = arch::artifact_extra(f, project, key, kind, artifact_type_id).await;
    let mut meta = binding_meta(model);
    if let Some(existing) = extra.get("meta").and_then(Value::as_object) {
        for (field, value) in existing {
            meta[field.as_str()] = value.clone();
        }
    }
    extra["meta"] = meta;
    let created = arch::artifact(&f.running, phase, plateau, kind, key, extra).await;
    arch::approve_artifact(f, &arch::id_of(&created)).await;
}

async fn approved_artefact(
    f: &arch::Fixture,
    project: &str,
    key: &str,
    phase: &str,
    plateau: &str,
    kind: &str,
) {
    let artifact_type_id = arch::type_id(&f.running, key).await;
    let extra = arch::artifact_extra(f, project, key, kind, artifact_type_id).await;
    let created = arch::artifact(&f.running, phase, plateau, kind, key, extra).await;
    arch::approve_artifact(f, &arch::id_of(&created)).await;
}

async fn phase_status(f: &arch::Fixture, project: &str, phase: &str) -> String {
    sqlx::query_scalar(
        "SELECT status FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
            AND meta->>'phase_code' = $3",
    )
    .bind(f.seeded.tenant_id)
    .bind(project.parse::<Uuid>().expect("project id"))
    .bind(phase)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the phase row")
}

/// @verify=CU6.8
#[tokio::test]
async fn cu6_model_backed_phase_a_b_artefacts_advance() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    let model = published_model(&f, "Programme phase model").await;

    // Preliminary: the three mandatory artefacts, approved.
    approved_artefact(
        &f,
        &project,
        "principles_catalog",
        "preliminary",
        "psa",
        "principles_catalog",
    )
    .await;
    approved_artefact(
        &f,
        &project,
        "principle_derivation",
        "preliminary",
        "psa",
        "diagram",
    )
    .await;
    approved_artefact(
        &f,
        &project,
        "principle_realization",
        "preliminary",
        "psa",
        "diagram",
    )
    .await;
    let (status, out) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 200, "Preliminary advance: {out}");

    // Phase A: the three model-backed catalogues at the published hash, plus solution_concept.
    approved_bound_artefact(
        &f,
        &project,
        "stakeholder_map",
        "a",
        "psa",
        "matrix",
        &model,
    )
    .await;
    approved_bound_artefact(
        &f,
        &project,
        "driver_goal_objective",
        "a",
        "psa",
        "catalog",
        &model,
    )
    .await;
    approved_bound_artefact(
        &f,
        &project,
        "requirements_catalog",
        "a",
        "psa",
        "catalog",
        &model,
    )
    .await;
    approved_artefact(&f, &project, "solution_concept", "a", "psa", "diagram").await;
    let (status, out) = arch::advance(&f, &project, "a").await;
    assert_eq!(status, 200, "Phase A advance: {out}");
    assert_eq!(phase_status(&f, &project, "a").await, "accepted");

    // Phase B: the model-backed business_capability_map at the same published hash.
    approved_bound_artefact(
        &f,
        &project,
        "business_capability_map",
        "b",
        "hld",
        "diagram",
        &model,
    )
    .await;
    let (status, out) = arch::advance(&f, &project, "b").await;
    assert_eq!(status, 200, "Phase B advance: {out}");
    assert_eq!(phase_status(&f, &project, "b").await, "accepted");
}

// ── CU6.9 — benefits.trace over the published model and B1–B12 ─────────────────────────

struct PathModel {
    outcome: String,
    goal: String,
    driver: String,
    course_of_action: String,
}

async fn create_element(
    running: &support::Running,
    model_id: &str,
    kind: &str,
    key: &str,
    name: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "model_elements.create",
            TOKEN,
            json!({
                "model_id": model_id,
                "kind": kind,
                "name": name,
                "meta": {"key": key.to_ascii_lowercase(), "id": key.to_ascii_uppercase()}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_elements.create {kind}: {body}");
    text(output(&body), "id")
}

async fn create_relationship(
    running: &support::Running,
    model_id: &str,
    kind: &str,
    source_id: &str,
    target_id: &str,
) {
    let (status, body) = running
        .invoke(
            "model_relationships.create",
            TOKEN,
            json!({
                "model_id": model_id,
                "kind": kind,
                "source_id": source_id,
                "target_id": target_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_relationships.create {kind}: {body}");
}

async fn published_path_model(running: &support::Running) -> PathModel {
    let suffix = Uuid::now_v7().simple().to_string();
    let (status, model) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": format!("C-U6 benefits trace {suffix}"),
                "language": "archimate",
                "language_version": "3.2"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create: {model}");
    let model_id = text(output(&model), "id");
    let version = output(&model)["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("model version in {model}"));

    let outcome = create_element(running, &model_id, "outcome", "OUT-04", "Outcome 04").await;
    let goal = create_element(running, &model_id, "goal", "GO-01", "Goal 01").await;
    let driver = create_element(running, &model_id, "driver", "DR-01", "Driver 01").await;
    let capability =
        create_element(running, &model_id, "capability", "C-21", "Capability 21").await;
    let value_stream = create_element(
        running,
        &model_id,
        "value_stream",
        "VS-01",
        "Value stream 01",
    )
    .await;
    let course_of_action = create_element(
        running,
        &model_id,
        "course_of_action",
        "COA-01",
        "Course of action 01",
    )
    .await;

    create_relationship(running, &model_id, "realization", &outcome, &goal).await;
    create_relationship(running, &model_id, "influence", &driver, &goal).await;
    create_relationship(running, &model_id, "realization", &value_stream, &outcome).await;
    create_relationship(running, &model_id, "serving", &capability, &value_stream).await;
    create_relationship(
        running,
        &model_id,
        "realization",
        &capability,
        &course_of_action,
    )
    .await;
    create_relationship(running, &model_id, "realization", &course_of_action, &goal).await;

    let (status, published) = running
        .invoke(
            "models.publish",
            TOKEN,
            json!({"id": model_id}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.publish: {published}");
    PathModel {
        outcome,
        goal,
        driver,
        course_of_action,
    }
}

/// @verify=CU6.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_benefits_trace_over_published_model_and_b1_b12() {
    let (pg, running, seeded) = agent_fixture().await;
    let programme_id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!(
        "Programme benefits trace {}",
        Uuid::now_v7().simple()
    ))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("programme row");

    // The 12 benefits are B1..B12 from seed/programme-definition.json.
    let seed_path = repo_root().join("seed/programme-definition.json");
    let seed: Value =
        serde_json::from_str(&std::fs::read_to_string(&seed_path).expect("read seed"))
            .expect("seed JSON");
    let references: Vec<String> = seed["benefits"]
        .as_array()
        .expect("seed benefits")
        .iter()
        .map(|benefit| text(benefit, "reference"))
        .collect();
    for n in 1..=12 {
        assert!(references.contains(&format!("B{n}")), "seed lacks B{n}");
    }

    let model = published_path_model(&running).await;
    let mut benefits: BTreeMap<String, Uuid> = BTreeMap::new();
    for (index, reference) in references.iter().enumerate() {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO benefit_profile (tenant_id, programme_id, reference, description, status)
             VALUES ($1, $2, $3, $4, 'active') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(programme_id)
        .bind(reference)
        .bind(format!("Benefit {reference} ({index})"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("benefit_profile row");
        benefits.insert(reference.clone(), id);
    }
    // B1 is linked from the published model's outcome; B2..B12 are left unlinked.
    insert_link(
        &pg,
        seeded.tenant_id,
        "model_element",
        Uuid::parse_str(&model.outcome).expect("outcome id"),
        "benefit_profile",
        benefits["B1"],
        "realises",
    )
    .await;

    for reference in &references {
        let (status, body) = running
            .invoke(
                "benefits.trace",
                TOKEN,
                json!({"benefit_profile_id": benefits[reference]}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "benefits.trace {reference}: {body}");
        let out = output(&body);
        if reference == "B1" {
            assert_eq!(out["status"], json!("linked"), "{reference}: {body}");
            let paths = out["paths"].as_array().expect("paths array");
            assert_eq!(paths.len(), 1, "{reference}: {body}");
            assert_eq!(paths[0]["outcome"]["id"], json!(model.outcome), "{body}");
            assert_eq!(paths[0]["goals"][0]["id"], json!(model.goal), "{body}");
            assert_eq!(paths[0]["drivers"][0]["id"], json!(model.driver), "{body}");
        } else {
            assert_eq!(out["status"], json!("unlinked"), "{reference}: {body}");
            assert_eq!(
                out["paths"].as_array().map(Vec::len),
                Some(0),
                "no path is invented for {reference}: {body}"
            );
        }
    }
    let _ = model.course_of_action;
}

// ── CU6.10–CU6.12 — model programme / portfolio anchors (C-U6 residual) ──────────────────

async fn anchor_programme(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!(
        "Model anchor programme {}",
        Uuid::now_v7().simple()
    ))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert programme")
}

async fn anchor_portfolio(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let suffix = Uuid::now_v7().simple().to_string();
    sqlx::query_scalar(
        "INSERT INTO portfolio (tenant_id, key, name)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("anchor-{suffix}"))
    .bind(format!("Model anchor portfolio {suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert portfolio")
}

async fn anchor_project(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Model anchor project') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("MA-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project")
}

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .map(|code| code.into_owned())
}

fn new_model(
    title: &str,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
    portfolio_id: Option<Uuid>,
) -> NewModel {
    NewModel {
        project_id,
        programme_id,
        portfolio_id,
        language: "archimate".to_owned(),
        language_version: "3.2".to_owned(),
        title: title.to_owned(),
        description: String::new(),
        meta: json!({}),
    }
}

async fn model_count(pg: &support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*)::bigint FROM model WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count model rows")
}

/// @verify=CU6.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_store_carries_model_anchors_and_enforces_at_most_one() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let programme_id = anchor_programme(&pg, &seeded).await;
    let portfolio_id = anchor_portfolio(&pg, &seeded).await;
    let project_id = anchor_project(&pg, &seeded).await;
    let tenant = seeded.tenant;

    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let on_programme = create_model_tx(
        &mut tx,
        tenant,
        &new_model("Programme-anchored model", None, Some(programme_id), None),
    )
    .await
    .expect("create model anchored to a programme");
    assert_eq!(on_programme.programme_id, Some(programme_id));
    assert_eq!(on_programme.portfolio_id, None);
    assert_eq!(on_programme.project_id, None);

    let on_portfolio = create_model_tx(
        &mut tx,
        tenant,
        &new_model("Portfolio-anchored model", None, None, Some(portfolio_id)),
    )
    .await
    .expect("create model anchored to a portfolio");
    assert_eq!(on_portfolio.portfolio_id, Some(portfolio_id));
    assert_eq!(on_portfolio.programme_id, None);
    assert_eq!(on_portfolio.project_id, None);

    // The store refuses two anchors before the statement runs.
    let conflict = create_model_tx(
        &mut tx,
        tenant,
        &new_model(
            "Double-anchored model",
            Some(project_id),
            Some(programme_id),
            None,
        ),
    )
    .await;
    assert!(
        matches!(conflict, Err(ModelStoreError::MultipleAnchors)),
        "create with two anchors: {conflict:?}"
    );

    // Update clears an anchor, then sets it again.
    let cleared = update_model_tx(
        &mut tx,
        tenant,
        on_programme.id,
        on_programme.version,
        &ModelPatch {
            programme_id: Some(None),
            ..ModelPatch::default()
        },
    )
    .await
    .expect("clear the programme anchor");
    assert_eq!(cleared.programme_id, None);
    let reset = update_model_tx(
        &mut tx,
        tenant,
        on_programme.id,
        cleared.version,
        &ModelPatch {
            programme_id: Some(Some(programme_id)),
            ..ModelPatch::default()
        },
    )
    .await
    .expect("set the programme anchor again");
    assert_eq!(reset.programme_id, Some(programme_id));

    // Setting project while programme remains set is refused and writes nothing.
    let refused = update_model_tx(
        &mut tx,
        tenant,
        on_programme.id,
        reset.version,
        &ModelPatch {
            project_id: Some(Some(project_id)),
            ..ModelPatch::default()
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ModelStoreError::MultipleAnchors)),
        "update to two anchors: {refused:?}"
    );
    let unchanged = get_model_tx(&mut tx, tenant, on_programme.id)
        .await
        .expect("read after refusal")
        .expect("model exists");
    assert_eq!(unchanged.version, reset.version);
    assert_eq!(unchanged.project_id, None);
    assert_eq!(unchanged.programme_id, Some(programme_id));

    // One patch may clear the programme anchor and set the project anchor together.
    let switched = update_model_tx(
        &mut tx,
        tenant,
        on_programme.id,
        reset.version,
        &ModelPatch {
            project_id: Some(Some(project_id)),
            programme_id: Some(None),
            ..ModelPatch::default()
        },
    )
    .await
    .expect("move the anchor from programme to project");
    assert_eq!(switched.project_id, Some(project_id));
    assert_eq!(switched.programme_id, None);
    let detached = update_model_tx(
        &mut tx,
        tenant,
        on_programme.id,
        switched.version,
        &ModelPatch {
            project_id: Some(None),
            ..ModelPatch::default()
        },
    )
    .await
    .expect("clear the project anchor");
    assert_eq!(detached.project_id, None);
    tx.rollback().await.expect("rollback");

    // 0270's model_scope_anchor_check refuses two anchors even with RLS bypassed.
    let error = sqlx::query(
        "INSERT INTO model
             (tenant_id, language, language_version, title, programme_id, portfolio_id)
         VALUES ($1, 'archimate', '3.2', 'Direct double anchor', $2, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(programme_id)
    .bind(portfolio_id)
    .execute(&pg.super_pool)
    .await
    .expect_err("model_scope_anchor_check refuses programme_id and portfolio_id together");
    assert_eq!(sqlstate(&error).as_deref(), Some("23514"), "{error}");
}

/// @verify=CU6.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_models_surface_create_and_output_carry_anchors() {
    let (pg, running, seeded) = agent_fixture().await;
    let programme_id = anchor_programme(&pg, &seeded).await;
    let portfolio_id = anchor_portfolio(&pg, &seeded).await;

    // Create anchored to a programme; create, get and list all carry the anchor.
    let (status, created) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": format!("Programme anchor {}", Uuid::now_v7().simple()),
                "language": "archimate",
                "language_version": "3.2",
                "programme_id": programme_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create with programme_id: {created}");
    let programme_model_id = text(output(&created), "id");
    assert_eq!(
        output(&created)["programme_id"],
        json!(programme_id.to_string()),
        "{created}"
    );
    assert_absent(output(&created), "portfolio_id");
    assert_absent(output(&created), "project_id");

    let (status, read) = running
        .invoke(
            "models.get",
            TOKEN,
            json!({"id": programme_model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.get programme anchor: {read}");
    assert_eq!(
        output(&read)["programme_id"],
        json!(programme_id.to_string()),
        "{read}"
    );
    assert_absent(output(&read), "portfolio_id");
    assert_absent(output(&read), "project_id");

    // Create anchored to a portfolio; the output carries it and no programme anchor.
    let (status, created) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": format!("Portfolio anchor {}", Uuid::now_v7().simple()),
                "language": "archimate",
                "language_version": "3.2",
                "portfolio_id": portfolio_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create with portfolio_id: {created}");
    let portfolio_model_id = text(output(&created), "id");
    assert_eq!(
        output(&created)["portfolio_id"],
        json!(portfolio_id.to_string()),
        "{created}"
    );
    assert_absent(output(&created), "programme_id");
    assert_absent(output(&created), "project_id");

    let (status, read) = running
        .invoke(
            "models.get",
            TOKEN,
            json!({"id": portfolio_model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.get portfolio anchor: {read}");
    assert_eq!(
        output(&read)["portfolio_id"],
        json!(portfolio_id.to_string()),
        "{read}"
    );
    assert_absent(output(&read), "programme_id");
    assert_absent(output(&read), "project_id");

    // models.list returns ModelOut items carrying the anchors too.
    let (status, listed) = running
        .invoke("models.list", TOKEN, json!({"limit": 50}), None, None, None)
        .await;
    assert_eq!(status, 200, "models.list: {listed}");
    let items = output(&listed)["items"]
        .as_array()
        .expect("models.list returns items");
    let program_item = items
        .iter()
        .find(|item| item["id"] == json!(programme_model_id))
        .unwrap_or_else(|| panic!("programme-anchored model missing from list: {listed}"));
    assert_eq!(
        program_item["programme_id"],
        json!(programme_id.to_string()),
        "{program_item}"
    );
    assert_absent(program_item, "portfolio_id");
    assert_absent(program_item, "project_id");
    let portfolio_item = items
        .iter()
        .find(|item| item["id"] == json!(portfolio_model_id))
        .unwrap_or_else(|| panic!("portfolio-anchored model missing from list: {listed}"));
    assert_eq!(
        portfolio_item["portfolio_id"],
        json!(portfolio_id.to_string()),
        "{portfolio_item}"
    );
    assert_absent(portfolio_item, "programme_id");
    assert_absent(portfolio_item, "project_id");
}

/// @verify=CU6.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu6_models_surface_refuses_double_anchor_and_updates_set_and_clear() {
    let (pg, running, seeded) = agent_fixture().await;
    let programme_id = anchor_programme(&pg, &seeded).await;
    let portfolio_id = anchor_portfolio(&pg, &seeded).await;
    let project_id = anchor_project(&pg, &seeded).await;

    // Two anchors on create are refused named, name the conflicting fields, and write no row.
    let before = model_count(&pg, seeded.tenant_id).await;
    for (input, conflicting) in [
        (
            json!({
                "title": format!("Double project/programme {}", Uuid::now_v7().simple()),
                "language": "archimate",
                "language_version": "3.2",
                "project_id": project_id,
                "programme_id": programme_id
            }),
            ["project_id", "programme_id"],
        ),
        (
            json!({
                "title": format!("Double programme/portfolio {}", Uuid::now_v7().simple()),
                "language": "archimate",
                "language_version": "3.2",
                "programme_id": programme_id,
                "portfolio_id": portfolio_id
            }),
            ["programme_id", "portfolio_id"],
        ),
    ] {
        let (status, refused) = running
            .invoke("models.create", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 422, "two anchors must be refused 422: {refused}");
        assert_anchor_conflict(&refused, &conflicting);
    }
    assert_eq!(
        model_count(&pg, seeded.tenant_id).await,
        before,
        "refused double-anchor creates write no model row"
    );

    // A foreign tenant's programme or portfolio is refused and writes no row.
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let other_programme = anchor_programme(&pg, &other).await;
    let other_portfolio = anchor_portfolio(&pg, &other).await;
    for (field, foreign_id) in [
        ("programme_id", other_programme),
        ("portfolio_id", other_portfolio),
    ] {
        let mut input = json!({
            "title": format!("Foreign {field} model {}", Uuid::now_v7().simple()),
            "language": "archimate",
            "language_version": "3.2"
        });
        input[field] = json!(foreign_id);
        let (status, refused) = running
            .invoke("models.create", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 404, "foreign {field} must refuse 404: {refused}");
    }
    assert_eq!(
        model_count(&pg, seeded.tenant_id).await,
        before,
        "refused foreign-anchor creates write no model row"
    );

    // Create unanchored, then update sets, clears, refuses a double anchor and switches.
    let (status, created) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": format!("Anchor update {}", Uuid::now_v7().simple()),
                "language": "archimate",
                "language_version": "3.2"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create: {created}");
    let model_id = text(output(&created), "id");
    let version = output(&created)["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("model version in {created}"));

    // A foreign tenant's anchor is refused on update too and changes nothing.
    for (field, foreign_id) in [
        ("programme_id", other_programme),
        ("portfolio_id", other_portfolio),
    ] {
        let mut input = json!({"id": model_id});
        input[field] = json!(foreign_id);
        let (status, refused) = running
            .invoke(
                "models.update",
                TOKEN,
                input,
                Some(&format!("\"{version}\"")),
                None,
                None,
            )
            .await;
        assert_eq!(
            status, 404,
            "foreign {field} update must refuse 404: {refused}"
        );
    }
    let (status, read) = running
        .invoke(
            "models.get",
            TOKEN,
            json!({"id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.get after foreign updates: {read}");
    assert_eq!(
        output(&read)["version"],
        json!(version),
        "refused foreign updates must not change the model: {read}"
    );
    assert_absent(output(&read), "project_id");
    assert_absent(output(&read), "programme_id");
    assert_absent(output(&read), "portfolio_id");

    let (status, set) = running
        .invoke(
            "models.update",
            TOKEN,
            json!({"id": model_id, "programme_id": programme_id}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.update set programme: {set}");
    assert_eq!(
        output(&set)["programme_id"],
        json!(programme_id.to_string()),
        "{set}"
    );
    let version = output(&set)["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("version after set: {set}"));

    // Explicit JSON null clears the anchor.
    let (status, cleared) = running
        .invoke(
            "models.update",
            TOKEN,
            json!({"id": model_id, "programme_id": Value::Null}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.update clear programme: {cleared}");
    assert_absent(output(&cleared), "programme_id");
    assert_absent(output(&cleared), "project_id");
    assert_absent(output(&cleared), "portfolio_id");
    let version = output(&cleared)["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("version after clear: {cleared}"));

    let (status, portfolio_set) = running
        .invoke(
            "models.update",
            TOKEN,
            json!({"id": model_id, "portfolio_id": portfolio_id}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.update set portfolio: {portfolio_set}");
    assert_eq!(
        output(&portfolio_set)["portfolio_id"],
        json!(portfolio_id.to_string()),
        "{portfolio_set}"
    );
    let version = output(&portfolio_set)["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("version after portfolio set: {portfolio_set}"));

    // Setting a second anchor without clearing the first is refused named and writes nothing.
    let (status, refused) = running
        .invoke(
            "models.update",
            TOKEN,
            json!({"id": model_id, "programme_id": programme_id}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "update to two anchors: {refused}");
    assert_anchor_conflict(&refused, &["programme_id", "portfolio_id"]);
    let (status, read) = running
        .invoke(
            "models.get",
            TOKEN,
            json!({"id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.get after refused update: {read}");
    assert_eq!(
        output(&read)["portfolio_id"],
        json!(portfolio_id.to_string()),
        "refused update must not change the anchor: {read}"
    );
    assert_absent(output(&read), "programme_id");
    assert_absent(output(&read), "project_id");
    assert_eq!(output(&read)["version"], json!(version), "{read}");

    // A single patch can clear portfolio and set project.
    let (status, switched) = running
        .invoke(
            "models.update",
            TOKEN,
            json!({
                "id": model_id,
                "portfolio_id": Value::Null,
                "project_id": project_id
            }),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.update switch to project: {switched}");
    assert_eq!(
        output(&switched)["project_id"],
        json!(project_id.to_string()),
        "{switched}"
    );
    assert_absent(output(&switched), "programme_id");
    assert_absent(output(&switched), "portfolio_id");

    // 0270's CHECK is still the backstop for a direct write.
    let error = sqlx::query(
        "INSERT INTO model
             (tenant_id, language, language_version, title, programme_id, portfolio_id)
         VALUES ($1, 'archimate', '3.2', 'Direct double anchor', $2, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(programme_id)
    .bind(portfolio_id)
    .execute(&pg.super_pool)
    .await
    .expect_err("model_scope_anchor_check refuses programme_id and portfolio_id together");
    assert_eq!(sqlstate(&error).as_deref(), Some("23514"), "{error}");
}
