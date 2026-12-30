//! #303 — the benefit profile's life-cycle: edit under change control, retire with a reason.
//!
//! A draft profile is editable; once approved, its four measurement fields (baseline, target,
//! method, BCM owner) change only through an approved change request, and the profile and the
//! change then cite each other. Retirement is terminal and never a delete: the row leaves the
//! default list and map but remains readable by id.
//!
//! The change row and its pending gate are seeded directly because `changes.request` needs T3's PM
//! job binding, which is not this unit's subject; the gate is then approved through
//! `approvals.decide` as the second principal (`dev:reviewer`), so the approval that authorises
//! the measurement change is the real one.
//!
//! `rbuild -- test -p conveyor-actions --test benefit_lifecycle`.

use crate::support;

use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";
/// The second admin in the primary tenant (`support::seed`), so the change gate is decided by a
/// principal other than the one that would own the profile.
const REVIEWER: &str = "dev:reviewer";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_project(running: &support::Running, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": title, "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// The BCM owner is a real `job_catalogue` row; §8.3 refuses a profile without one.
async fn owner_job(pg: &support::Pg, seeded: &support::Seeded) -> uuid::Uuid {
    let industry: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("industry");
    sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'bcm', $2, 'Benefit owner') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("job")
}

/// Create one complete six-group profile; an `active` profile is approved through its real
/// `benefit_profile` gate before activation.
async fn create_benefit(
    running: &support::Running,
    programme: &str,
    project: Option<&str>,
    reference: &str,
    status: &str,
    owner: uuid::Uuid,
) -> (String, i64) {
    let (status_code, body) = running
        .invoke(
            "benefits.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "project_id": project,
                "reference": reference,
                "description": format!("{reference} benefit"),
                "category": "delivery",
                "objectives": ["deliver the measured improvement"],
                "observable_outcome": "the measured outcome improves",
                "kpis": ["cycle time"],
                "baseline": {"value": 14, "measured_at": "2026-11-01"},
                "target": {"value": 8},
                "measurement_method": "card and run timestamps, weekly",
                "cost": {"realization": "the existing delivery loop"},
                "capabilities": ["delivery"],
                "preconditions": ["the delivery loop keeps running"],
                "risks": ["the measurement stops"],
                "owner_job_id": owner,
                "benefit_owner_job_id": owner,
                "operational_area": "delivery",
                "status": "draft",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status_code, 201, "{body}");
    let out = output(&body);
    let id = text(out, "id");
    let mut version = out["version"].as_i64().expect("a version");
    if status == "active" {
        support::approve_benefit_profile_gate(running, &id).await;
        let etag = format!("\"{version}\"");
        let (code, updated) = running
            .invoke(
                "benefits.update",
                TOKEN,
                json!({"id": id, "status": "active"}),
                Some(etag.as_str()),
                None,
                None,
            )
            .await;
        assert_eq!(code, 200, "{updated}");
        version = output(&updated)["version"]
            .as_i64()
            .expect("the active profile version");
    }
    (id, version)
}

async fn get_benefit(running: &support::Running, id: &str) -> Value {
    let (status, body) = running
        .invoke("benefits.get", TOKEN, json!({"id": id}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body).clone()
}

/// The profile's current `If-Match` value. A baseline measurement writes the profile's
/// measurement record, so a test that measures before an update must re-read the row it is
/// about to change — the version it saw at creation is stale by then.
async fn current_etag(running: &support::Running, id: &str) -> String {
    format!("\"{}\"", get_benefit(running, id).await["version"])
}

/// `benefits.measure` — one reading of the benefit: the baseline or the post-transition value.
async fn measure(
    running: &support::Running,
    benefit: &str,
    kind: &str,
    measured_at: &str,
    tranche: Option<&str>,
) -> (u16, Value) {
    let mut input = json!({
        "benefit_id": benefit,
        "kind": kind,
        "target_value": 8.0,
        "actual_value": if kind == "baseline" { 14.0 } else { 9.0 },
        "unit": "hours",
        "method": "median of the weekly run timestamps",
        "measured_at": measured_at,
        "evidence": {"ref": format!("{kind}-reading")},
    });
    if let Some(tranche) = tranche {
        input["tranche_id"] = json!(tranche);
    }
    running
        .invoke("benefits.measure", TOKEN, input, None, None, None)
        .await
}

async fn list_benefits(
    running: &support::Running,
    programme: &str,
    include_retired: bool,
) -> Vec<Value> {
    let (status, body) = running
        .invoke(
            "benefits.list",
            TOKEN,
            json!({"programme_id": programme, "include_retired": include_retired}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body)["items"].as_array().expect("a page").clone()
}

/// An approved change request on `project`: the change row names its baseline and impact (0044's
/// CHECK), and its `change` gate is approved by the second principal through the real action.
async fn approved_change(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
) -> String {
    let (status, wbs) = running
        .invoke(
            "wbs.create",
            TOKEN,
            json!({
                "project_id": project,
                "kind": "deliverable",
                "title": "The deliverable the change protects",
                "business_value": 3,
                "time_criticality": 2,
                "risk_reduction": 1,
                "job_size": 2
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{wbs}");
    let (status, baseline) = running
        .invoke(
            "baselines.take",
            TOKEN,
            json!({"project_id": project, "kind": "scope"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{baseline}");
    let baseline = text(output(&baseline), "id");

    let change: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item
            (tenant_id, project_id, kind, title, impact, baseline_ref, meta)
         VALUES ($1, $2::uuid, 'change', 'Change the baseline', 3, $3::uuid,
                 '{\"impact\": {\"cost\": 3}}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(&baseline)
    .fetch_one(&pg.super_pool)
    .await
    .expect("change row");
    let approval: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, required_decisions, meta)
         VALUES ($1, $2::uuid, 'change', 'pm', 1, $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(json!({"change_id": change.to_string(), "description": "Approve the change"}))
    .fetch_one(&pg.super_pool)
    .await
    .expect("approval row");
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": approval, "decision": "approve", "note": "the measurement change is approved"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    change.to_string()
}

/// P1.1 — a draft profile is editable, and no other row moves.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_draft_profile_is_editable() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Draft programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, version) =
        create_benefit(&running, &programme, None, "BEN-01", "draft", owner).await;
    let (other, _) = create_benefit(&running, &programme, None, "BEN-02", "draft", owner).await;

    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({
                "id": benefit,
                "description": "Edited on a draft",
                "target": {"value": 6},
                "measurement_method": "monthly",
                "benefit_owner_job_id": owner,
            }),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(version, 1);
    assert_eq!(output(&body)["version"], 2, "{body}");
    assert_eq!(output(&body)["description"], "Edited on a draft", "{body}");
    assert_eq!(output(&body)["target"]["value"], 6, "{body}");
    assert_eq!(output(&body)["measurement_method"], "monthly", "{body}");

    let untouched = get_benefit(&running, &other).await;
    assert_eq!(untouched["version"], 1, "no other row moves: {untouched}");
    assert_eq!(
        untouched["description"], "BEN-02 benefit",
        "no other row moves: {untouched}"
    );
}

/// P1.2 — an approved profile's measurement fields need an approved change request; the refusal
/// writes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approved_profile_needs_a_change_request() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Approved programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) = create_benefit(&running, &programme, None, "BEN-01", "active", owner).await;

    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "baseline": {"value": 12}}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "benefit_change_required", "{body}");

    let after = get_benefit(&running, &benefit).await;
    assert_eq!(after["version"], 2, "the refusal wrote a row: {after}");
    assert_eq!(
        after["baseline"]["value"], 14,
        "the refusal moved the baseline: {after}"
    );
}

/// P1.2 (the approval-row reading) — an approved `benefit_profile` gate protects a profile that
/// is still `draft`: the approval primitive is a record of the decision, not only the status.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_benefit_profile_gate_approval_also_protects_the_measurement() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Gate programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) = create_benefit(&running, &programme, None, "BEN-01", "draft", owner).await;
    sqlx::query(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'benefit_profile', 'pm', 'approved', 1, $2)",
    )
    .bind(seeded.tenant_id)
    .bind(json!({"benefit_id": benefit}))
    .execute(&pg.super_pool)
    .await
    .expect("approved profile gate");

    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "baseline": {"value": 12}}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "benefit_change_required", "{body}");
    assert_eq!(
        get_benefit(&running, &benefit).await["version"],
        1,
        "the refusal wrote a row"
    );
}

/// P1.3 — an approved change request advances the measurement, and the profile and the change
/// cite each other.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_request_advances_the_profile() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Change programme").await;
    let project = create_project(&running, "Change project").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) = create_benefit(
        &running,
        &programme,
        Some(&project),
        "BEN-01",
        "active",
        owner,
    )
    .await;
    let change = approved_change(&pg, &running, &seeded, &project).await;

    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "baseline": {"value": 12}, "change_id": change}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["change_ref"], json!(change), "{body}");
    assert_eq!(output(&body)["baseline"]["value"], 12, "{body}");

    let links: Value =
        sqlx::query_scalar("SELECT links FROM project_register_item WHERE id = $1::uuid")
            .bind(&change)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the change row");
    assert!(
        links["requirements"].as_array().is_some_and(|items| items
            .iter()
            .any(|item| item["id"].as_str() == Some(benefit.as_str()))),
        "the change must cite the profile back in the declared requirements array: {links}"
    );
}

/// P2.1 — retirement is terminal and leaves the default map; the row stays readable.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_retired_profile_leaves_the_map() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Retire programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) = create_benefit(&running, &programme, None, "BEN-01", "active", owner).await;

    let (status, body) = running
        .invoke(
            "benefits.retire",
            TOKEN,
            json!({"id": benefit, "reason": "superseded by BEN-02"}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "retired", "{body}");
    assert_eq!(
        output(&body)["retired_reason"],
        "superseded by BEN-02",
        "{body}"
    );

    let listed = list_benefits(&running, &programme, false).await;
    assert!(
        !listed.iter().any(|item| item["id"] == json!(benefit)),
        "a retired profile is in the default map: {listed:?}"
    );
    let all = list_benefits(&running, &programme, true).await;
    assert!(
        all.iter().any(|item| item["id"] == json!(benefit)),
        "include_retired must return it: {all:?}"
    );
    let read = get_benefit(&running, &benefit).await;
    assert_eq!(read["status"], "retired", "{read}");
    assert_eq!(read["retired_reason"], "superseded by BEN-02", "{read}");
}

/// P2.2 — a profile in an open transition cannot be retired; once the transition retires, it can.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_profile_in_transition_cannot_retire() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Transition programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) = create_benefit(&running, &programme, None, "BEN-01", "active", owner).await;
    let transition: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_transition (tenant_id, benefit_id) VALUES ($1, $2::uuid) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(&benefit)
    .fetch_one(&pg.super_pool)
    .await
    .expect("transition row");

    let (status, body) = running
        .invoke(
            "benefits.retire",
            TOKEN,
            json!({"id": benefit, "reason": "superseded"}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "benefit_in_transition", "{body}");
    assert_eq!(get_benefit(&running, &benefit).await["status"], "active");

    sqlx::query("UPDATE benefit_transition SET retired_at = now() WHERE id = $1::uuid")
        .bind(transition)
        .execute(&pg.super_pool)
        .await
        .expect("retire the transition");
    let (status, body) = running
        .invoke(
            "benefits.retire",
            TOKEN,
            json!({"id": benefit, "reason": "superseded"}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "retired", "{body}");
}

/// P1.1/P1.2 — `realized` is gated on the measurements the evaluation cites: a `baseline`
/// reading and a `post` reading taken after the transition was enacted must both exist, and a
/// refused update leaves the row untouched.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_realized_status_needs_a_complete_transition() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Realization programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, version) =
        create_benefit(&running, &programme, None, "BEN-01", "active", owner).await;

    // No reading and no transition: the claim names no improvement.
    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "realized"}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["errors"][0]["code"], "benefit_baseline_missing",
        "{body}"
    );
    let unchanged = get_benefit(&running, &benefit).await;
    assert_eq!(unchanged["status"], "active", "{unchanged}");
    assert_eq!(unchanged["version"].as_i64(), Some(version), "{unchanged}");

    // The transition is enacted, but no baseline reading exists yet.
    let (status, body) = running
        .invoke(
            "benefits.transition_upsert",
            TOKEN,
            json!({"benefit_id": benefit, "enacted_at": "2026-11-20T00:00:00Z"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "realized"}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["errors"][0]["code"], "benefit_baseline_missing",
        "{body}"
    );

    // The baseline reading alone cannot claim realization: the post reading is missing.
    let (status, body) =
        measure(&running, &benefit, "baseline", "2026-11-01T00:00:00Z", None).await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "realized"}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "a baseline alone cannot claim realization: {body}"
    );
    assert_eq!(
        body["errors"][0]["code"], "benefit_post_measurement_missing",
        "{body}"
    );

    // A post reading taken before the enactment is not the post-transition measurement.
    let (status, body) = measure(&running, &benefit, "post", "2026-11-19T00:00:00Z", None).await;
    assert_eq!(status, 201, "{body}");

    let before_refusal = get_benefit(&running, &benefit).await["version"]
        .as_i64()
        .expect("a version");
    let etag = format!("\"{before_refusal}\"");
    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "realized"}),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "a post reading before the enactment cannot claim realization: {body}"
    );
    assert_eq!(
        body["errors"][0]["code"], "benefit_post_measurement_missing",
        "{body}"
    );
    let unchanged = get_benefit(&running, &benefit).await;
    assert_eq!(unchanged["status"], "active", "{unchanged}");
    assert_eq!(
        unchanged["version"].as_i64(),
        Some(before_refusal),
        "the refusal wrote a row: {unchanged}"
    );

    // A post reading taken after the enactment realises the benefit.
    let (status, body) = measure(&running, &benefit, "post", "2026-11-21T00:00:00Z", None).await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "realized"}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "realized", "{body}");
}

/// v1-p83-2 — two timestamps are not a measurement. A transition carrying
/// `baseline_measured_at` and `post_measured_at` but no readings cannot claim realization; the
/// refusal is the lane's named measurement code, never a silent acceptance.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_realized_status_is_refused_on_timestamps_alone() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Timestamp programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, version) =
        create_benefit(&running, &programme, None, "BEN-01", "active", owner).await;
    // Written directly: the action's own gate refuses a post timestamp with no reading, so this
    // reproduces the legacy row the finding names.
    sqlx::query(
        "INSERT INTO benefit_transition
             (tenant_id, benefit_id, baseline_measured_at, enacted_at, post_measured_at)
         VALUES ($1, $2::uuid, now() - interval '2 days', now() - interval '1 day', now())",
    )
    .bind(seeded.tenant_id)
    .bind(&benefit)
    .execute(&pg.super_pool)
    .await
    .expect("transition row");

    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "realized"}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["errors"][0]["code"], "benefit_baseline_missing",
        "timestamps alone never realise a benefit: {body}"
    );
    let unchanged = get_benefit(&running, &benefit).await;
    assert_eq!(unchanged["status"], "active", "{unchanged}");
    assert_eq!(unchanged["version"].as_i64(), Some(version), "{unchanged}");
}

/// v1-p83-2 — a baseline or post reading is a number and a unit: a missing value, a blank unit
/// and a placeholder unit are refused with the named code, and the refusals write no reading.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_placeholder_measurement_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Placeholder programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) = create_benefit(&running, &programme, None, "BEN-01", "active", owner).await;

    for (value, unit, field) in [
        (Value::Null, "hours", "actual_value"),
        (json!(14.0), "   ", "unit"),
        (json!(14.0), "not measured", "unit"),
    ] {
        let (status, body) = running
            .invoke(
                "benefits.measure",
                TOKEN,
                json!({
                    "benefit_id": benefit,
                    "kind": "baseline",
                    "target_value": 8.0,
                    "actual_value": value,
                    "unit": unit,
                    "method": "median of the weekly run timestamps",
                    "measured_at": "2026-11-01T00:00:00Z",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(
            body["errors"][0]["code"], "benefit_measurement_invalid",
            "{body}"
        );
        assert_eq!(body["errors"][0]["field"], field, "{body}");
    }

    let (status, body) = running
        .invoke(
            "benefits.measurement_list",
            TOKEN,
            json!({"benefit_id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        output(&body)["items"].as_array().is_some_and(Vec::is_empty),
        "refused readings must not be stored: {body}"
    );
}

/// v1-p83-2 — values are necessary, evidence is too: the readings a realized claim cites must
/// each carry the evidence behind them. Once the latest baseline and post readings carry
/// evidence, the same claim succeeds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_realized_status_needs_evidence_behind_the_readings() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Evidence programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) = create_benefit(&running, &programme, None, "BEN-01", "active", owner).await;
    let (status, body) = running
        .invoke(
            "benefits.transition_upsert",
            TOKEN,
            json!({"benefit_id": benefit, "enacted_at": "2026-11-20T00:00:00Z"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    // The baseline is the profile's measurement record, so it carries its evidence from the
    // start; the post reading is taken without evidence to prove the realization claim refuses it.
    measure(&running, &benefit, "baseline", "2026-11-01T00:00:00Z", None).await;
    let (status, body) = running
        .invoke(
            "benefits.measure",
            TOKEN,
            json!({
                "benefit_id": benefit,
                "kind": "post",
                "target_value": 8.0,
                "actual_value": 9.0,
                "unit": "hours",
                "method": "median of the weekly run timestamps",
                "measured_at": "2026-11-21T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "realized"}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["errors"][0]["code"], "benefit_measurement_evidence_missing",
        "a reading with no evidence cannot realise a benefit: {body}"
    );

    // The same readings, re-taken with evidence behind them, realise the benefit.
    measure(&running, &benefit, "baseline", "2026-11-02T00:00:00Z", None).await;
    let (status, body) = measure(&running, &benefit, "post", "2026-11-22T00:00:00Z", None).await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": benefit, "status": "realized"}),
            Some(current_etag(&running, &benefit).await.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "realized", "{body}");
}

/// P1.3 — a reading names the tranche it is attributed to, and the read-back lists the
/// measurements by benefit and by programme.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_measurement_names_its_tranche_and_is_listed() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Measurement programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) = create_benefit(&running, &programme, None, "BEN-M1", "draft", owner).await;

    let (status, body) = running
        .invoke(
            "tranches.create",
            TOKEN,
            json!({"programme_id": programme, "number": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let tranche = text(output(&body), "id");

    let (status, body) = measure(
        &running,
        &benefit,
        "baseline",
        "2026-11-01T00:00:00Z",
        Some(&tranche),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["tranche_id"], json!(tranche), "{body}");

    let (status, body) = running
        .invoke(
            "benefits.measurement_list",
            TOKEN,
            json!({"benefit_id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("a page");
    assert_eq!(items.len(), 1, "{body}");
    assert_eq!(items[0]["benefit_id"], json!(benefit), "{body}");
    assert_eq!(items[0]["tranche_id"], json!(tranche), "{body}");
    assert_eq!(items[0]["kind"], "baseline", "{body}");

    // A programme read returns the same reading, narrowed by the optional benefit.
    let (status, body) = running
        .invoke(
            "benefits.measurement_list",
            TOKEN,
            json!({"programme_id": programme, "benefit_id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("a page");
    assert_eq!(items.len(), 1, "{body}");
    assert_eq!(items[0]["tranche_id"], json!(tranche), "{body}");

    // Another benefit in the same programme narrows the page to nothing.
    let other = uuid::Uuid::new_v4();
    let (status, body) = running
        .invoke(
            "benefits.measurement_list",
            TOKEN,
            json!({"programme_id": programme, "benefit_id": other}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        output(&body)["items"].as_array().is_some_and(Vec::is_empty),
        "a foreign benefit must not see this reading: {body}"
    );

    // Neither scope names a row: the schema states the handler's rule and refuses it.
    let (status, body) = running
        .invoke(
            "benefits.measurement_list",
            TOKEN,
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");
    assert_eq!(body["errors"][0]["field"], "body", "{body}");
}

/// P2.1 — a profile is never born realized: the realization record can only reference a row that
/// already exists, so creation refuses the status outright.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_created_benefit_cannot_start_realized() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Born-realized programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (status, body) = running
        .invoke(
            "benefits.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "reference": "BEN-01",
                "description": "BEN-01 benefit",
                "category": "delivery",
                "objectives": ["deliver the measured improvement"],
                "observable_outcome": "the measured outcome improves",
                "kpis": ["cycle time"],
                "baseline": {"value": 14, "measured_at": "2026-11-01"},
                "target": {"value": 8},
                "measurement_method": "card and run timestamps, weekly",
                "cost": {"realization": "the existing delivery loop"},
                "capabilities": ["delivery"],
                "preconditions": ["the delivery loop keeps running"],
                "risks": ["the measurement stops"],
                "owner_job_id": owner,
                "benefit_owner_job_id": owner,
                "operational_area": "delivery",
                "status": "realized",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["errors"][0]["code"], "benefit_baseline_missing",
        "{body}"
    );
    let listed = list_benefits(&running, &programme, true).await;
    assert!(
        listed.is_empty(),
        "a profile must not exist after the refusal: {listed:?}"
    );
}

/// §8.3 — a profile with a complete measurement but no capabilities and no operational area is
/// refused as incomplete, and the refusal names both gaps.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_benefit_without_capabilities_or_an_area_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Incomplete programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (status, body) = running
        .invoke(
            "benefits.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "reference": "BEN-01",
                "description": "BEN-01 benefit",
                "baseline": {"value": 14},
                "target": {"value": 8},
                "measurement_method": "card and run timestamps, weekly",
                "benefit_owner_job_id": owner,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["errors"][0]["code"], "benefit_profile_incomplete",
        "{body}"
    );
    let detail = text(&body["errors"][0], "detail");
    assert!(detail.contains("capabilities"), "{body}");
    assert!(detail.contains("operational_area"), "{body}");
    let listed = list_benefits(&running, &programme, true).await;
    assert!(
        listed.is_empty(),
        "a refused profile left a row: {listed:?}"
    );
}

/// §8.3 — the six field groups are mandatory, each on its own. Every group is removed whole from a
/// complete profile, then every field by itself; each refusal names what is missing and nothing
/// else, and leaves no row. `reference` belongs to the first group too, but the input check refuses
/// a blank one before the profile rule runs, so it is asserted apart. The complete profile is
/// accepted at the end, so no refusal came from another fault in the fixture.
// @verify=T11-RQ03.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_benefit_profile_without_any_one_of_the_six_field_groups_is_refused() {
    static GROUPS: [(&str, &[&str]); 6] = [
        (
            "identification_and_purpose",
            &[
                "description",
                "category",
                "objectives",
                "observable_outcome",
            ],
        ),
        (
            "performance",
            &["kpis", "baseline", "target", "measurement_method"],
        ),
        ("cost", &["cost"]),
        ("conditions", &["capabilities", "preconditions"]),
        ("uncertainty_and_dependencies", &["risks"]),
        (
            "responsibility_and_attribution",
            &["owner_job_id", "benefit_owner_job_id", "operational_area"],
        ),
    ];

    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Six field groups programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let complete = json!({
        "programme_id": programme,
        "reference": "BEN-01",
        "description": "BEN-01 benefit",
        "category": "delivery",
        "objectives": ["deliver the measured improvement"],
        "observable_outcome": "the measured outcome improves",
        "kpis": ["cycle time"],
        "baseline": {"value": 14, "measured_at": "2026-11-01"},
        "target": {"value": 8},
        "measurement_method": "card and run timestamps, weekly",
        "cost": {"realization": "the existing delivery loop"},
        "capabilities": ["delivery"],
        "preconditions": ["the delivery loop keeps running"],
        "risks": ["the measurement stops"],
        "owner_job_id": owner,
        "benefit_owner_job_id": owner,
        "operational_area": "delivery",
        "status": "draft",
    });

    let whole_groups = GROUPS
        .iter()
        .map(|(group, fields)| (*group, fields.to_vec()));
    let single_fields = GROUPS
        .iter()
        .flat_map(|(group, fields)| fields.iter().map(move |field| (*group, vec![*field])));
    for (group, removed) in whole_groups.chain(single_fields) {
        let mut profile = complete.clone();
        for field in &removed {
            profile
                .as_object_mut()
                .expect("the profile is an object")
                .remove(*field)
                .unwrap_or_else(|| panic!("the complete profile has no {field}"));
        }
        let (status, body) = running
            .invoke("benefits.create", TOKEN, profile, None, None, None)
            .await;
        assert_eq!(status, 422, "without {removed:?}: {body}");
        assert_eq!(
            body["errors"][0]["code"], "benefit_profile_incomplete",
            "without {removed:?}: {body}"
        );
        let detail = text(&body["errors"][0], "detail");
        for (other, fields) in GROUPS {
            for field in fields {
                assert_eq!(
                    detail.contains(&format!("{other}: {field}")),
                    other == group && removed.contains(field),
                    "without {removed:?}, on {other}: {field}: {detail}"
                );
            }
        }
        let listed = list_benefits(&running, &programme, true).await;
        assert!(
            listed.is_empty(),
            "a profile refused without {removed:?} left a row: {listed:?}"
        );
    }

    let mut unnamed = complete.clone();
    unnamed["reference"] = json!(" ");
    let (status, body) = running
        .invoke("benefits.create", TOKEN, unnamed, None, None, None)
        .await;
    assert_eq!(status, 422, "a blank reference: {body}");
    assert!(
        body.to_string().contains("a benefit reference is required"),
        "a blank reference is refused by name: {body}"
    );
    let listed = list_benefits(&running, &programme, true).await;
    assert!(
        listed.is_empty(),
        "a blank reference left a row: {listed:?}"
    );

    let (status, body) = running
        .invoke("benefits.create", TOKEN, complete, None, None, None)
        .await;
    assert_eq!(status, 201, "the complete profile: {body}");
    let listed = list_benefits(&running, &programme, true).await;
    assert_eq!(listed.len(), 1, "{listed:?}");
}

/// §8.3 — a placeholder baseline ("not measured") is not a measurement: creation refuses it and
/// the refusal names the baseline.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_placeholder_baseline_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Placeholder programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (status, body) = running
        .invoke(
            "benefits.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "reference": "BEN-01",
                "description": "BEN-01 benefit",
                "baseline": "not measured",
                "target": {"value": 8},
                "measurement_method": "card and run timestamps, weekly",
                "benefit_owner_job_id": owner,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["errors"][0]["code"], "benefit_profile_incomplete",
        "{body}"
    );
    let detail = text(&body["errors"][0], "detail");
    assert!(detail.contains("baseline"), "{body}");
}

/// SPEC_V2 §8.3 — the profile is the measurement record. A baseline reading writes the profile's
/// baseline with its value, unit, date, method and evidence, completing an incomplete record.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_baseline_reading_completes_the_profile_record() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Baseline record programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) = create_benefit(&running, &programme, None, "BEN-01", "active", owner).await;

    let (status, body) =
        measure(&running, &benefit, "baseline", "2026-11-02T00:00:00Z", None).await;
    assert_eq!(status, 201, "{body}");

    let profile = get_benefit(&running, &benefit).await;
    let baseline = &profile["baseline"];
    assert_eq!(baseline["value"], 14.0, "{profile}");
    assert_eq!(baseline["unit"], "hours", "{profile}");
    assert_eq!(
        baseline["measured_at"], "2026-11-02T00:00:00+00:00",
        "{profile}"
    );
    assert_eq!(
        baseline["method"], "median of the weekly run timestamps",
        "{profile}"
    );
    assert_eq!(baseline["evidence"]["ref"], "baseline-reading", "{profile}");
}

/// SPEC_V2 §8.3 — a baseline with no evidence is a slot, not a measurement: the reading is
/// refused and the transaction stores nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_baseline_reading_without_evidence_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Evidence-free baseline programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) = create_benefit(&running, &programme, None, "BEN-01", "active", owner).await;

    let (status, body) = running
        .invoke(
            "benefits.measure",
            TOKEN,
            json!({
                "benefit_id": benefit,
                "kind": "baseline",
                "target_value": 8.0,
                "actual_value": 14.0,
                "unit": "hours",
                "method": "median of the weekly run timestamps",
                "measured_at": "2026-11-02T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["errors"][0]["code"], "benefit_measurement_evidence_missing",
        "{body}"
    );

    let (status, body) = running
        .invoke(
            "benefits.measurement_list",
            TOKEN,
            json!({"benefit_id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        output(&body)["items"].as_array().is_some_and(Vec::is_empty),
        "a refused baseline reading must not be stored: {body}"
    );
}

/// SPEC_V2 §8.3 — a complete baseline on an approved profile is protected: re-recording the same
/// reading is allowed, a different value is a re-baseline and needs an approved change request.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_complete_baseline_changes_only_through_a_change() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Protected baseline programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) = create_benefit(&running, &programme, None, "BEN-01", "active", owner).await;

    let (status, body) =
        measure(&running, &benefit, "baseline", "2026-11-02T00:00:00Z", None).await;
    assert_eq!(
        status, 201,
        "completing an incomplete baseline is allowed: {body}"
    );
    let (status, body) =
        measure(&running, &benefit, "baseline", "2026-11-03T00:00:00Z", None).await;
    assert_eq!(
        status, 201,
        "re-recording the same reading is allowed: {body}"
    );

    let (status, body) = running
        .invoke(
            "benefits.measure",
            TOKEN,
            json!({
                "benefit_id": benefit,
                "kind": "baseline",
                "target_value": 8.0,
                "actual_value": 12.0,
                "unit": "hours",
                "method": "median of the weekly run timestamps",
                "measured_at": "2026-11-04T00:00:00Z",
                "evidence": {"ref": "re-baseline"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "benefit_change_required", "{body}");

    let profile = get_benefit(&running, &benefit).await;
    assert_eq!(
        profile["baseline"]["value"], 14.0,
        "the protected baseline is unchanged: {profile}"
    );
}

/// @verify=LIFE.2 — a measurement is a typed number, and the benefit's transition record keeps
/// the typed baseline and post values, not only the timestamps of the readings.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_measurement_requires_typed_baseline_and_post() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Typed values programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let (benefit, _) =
        create_benefit(&running, &programme, None, "BEN-TYPES", "active", owner).await;

    // The transition row must exist before the readings can land on it.
    let (status, body) = running
        .invoke(
            "benefits.transition_upsert",
            TOKEN,
            json!({"benefit_id": benefit, "enacted_at": "2026-11-20T00:00:00Z"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    // Free text where a number belongs is not a measurement.
    let (status, body) = running
        .invoke(
            "benefits.measure",
            TOKEN,
            json!({
                "benefit_id": benefit,
                "kind": "baseline",
                "actual_value": "fourteen",
                "unit": "hours",
                "method": "median of the weekly run timestamps",
                "measured_at": "2026-11-01T00:00:00Z",
                "evidence": {"ref": "typed-baseline"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(
        status == 400 || status == 422,
        "a prose value is not a typed measurement: {status} {body}"
    );

    let (status, body) =
        measure(&running, &benefit, "baseline", "2026-11-02T00:00:00Z", None).await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = measure(&running, &benefit, "post", "2026-11-21T00:00:00Z", None).await;
    assert_eq!(status, 201, "{body}");

    let baseline: Option<f64> = sqlx::query_scalar(
        "SELECT baseline_value::float8 FROM benefit_transition
          WHERE tenant_id = $1 AND benefit_id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&benefit)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the typed baseline value");
    let post: Option<f64> = sqlx::query_scalar(
        "SELECT post_value::float8 FROM benefit_transition
          WHERE tenant_id = $1 AND benefit_id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&benefit)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the typed post value");
    assert_eq!(baseline, Some(14.0), "the typed baseline value is stored");
    assert_eq!(post, Some(9.0), "the typed post value is stored");
}
