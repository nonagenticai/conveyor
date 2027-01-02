//! #2331 — the §10.4 named verbs, U2: `produce.asset|render|deck|publish_youtube` and
//! `benefits.baseline|transition|close` and `capabilities.design|publish`.
//!
//! Each scenario proves the spec's name is a registered action over the implementation that
//! already does the work — the same transport, the same enqueue, the same renderer, the same
//! store path — and that the family's typed refusals still apply.
//!
//! `cargo test -p conveyor-actions --test named_verbs_u2`.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";
const OTHER: &str = "dev:bob";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(body: &Value, key: &str) -> String {
    output(body)[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key}: {body}"))
        .to_owned()
}

struct Fixture {
    _pg: support::Pg,
    running: support::Running,
    _seeded: support::Seeded,
}

/// A tenant with its principals and a running app.
async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-b", "bob", "Bob").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    // WP-M6 (D3): produce.deck/decks.render enforce the approval-policy gate; this fixture's
    // subject is named-verb parity, so admit both through an earned waiver.
    support::allow_action(&pg, seeded.tenant, "produce.deck").await;
    support::allow_action(&pg, seeded.tenant, "decks.render").await;
    let running = support::Running::start(&pg).await;
    Fixture {
        _pg: pg,
        running,
        _seeded: seeded,
    }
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
    text(&body, "id")
}

/// The BCM owner is a real `job_catalogue` row; §8.3 refuses a profile without one.
async fn owner_job(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let industry: Uuid = sqlx::query_scalar(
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

/// A complete six-group active profile approved through its `benefit_profile` gate.
async fn create_benefit(
    running: &support::Running,
    programme: &str,
    reference: &str,
    owner: Uuid,
) -> String {
    let (status, body) = running
        .invoke(
            "benefits.create",
            TOKEN,
            json!({
                "programme_id": programme,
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
    assert_eq!(status, 201, "{body}");
    let id = text(&body, "id");
    let version = output(&body)["version"].as_i64().expect("a version");
    support::approve_benefit_profile_gate(running, &id).await;
    let (status, active) = running
        .invoke(
            "benefits.update",
            TOKEN,
            json!({"id": id, "status": "active"}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{active}");
    id
}

async fn measure_post(running: &support::Running, benefit: &str, measured_at: &str) {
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
                "measured_at": measured_at,
                "evidence": {"ref": "post-reading"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
}

/// Open the gate `gate` and have the reviewer approve it; return the approval id.
async fn approve_gate(running: &support::Running, gate: &str, target: &str) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": gate,
                "kind": "human_approval",
                "target": target,
                "description": format!("{gate} on {target}"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "open the {gate} gate: {body}");
    let id = output(&body)["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("the approval id: {body}"));
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approve the {gate} gate: {decided}");
    id
}

// ── P1: the production family ────────────────────────────────────────────────────────────

/// @verify=named-verbs-u2.1
#[tokio::test]
async fn produce_asset_is_the_asset_search_transport() {
    let registry = conveyor_actions::registry::registry();
    let asset = registry
        .get("produce.asset")
        .expect("produce.asset is registered");
    let search = registry
        .get("media_discovery.search")
        .expect("media_discovery.search is registered");

    // One destination: the same service, method and path, and the same declared contract.
    assert_eq!(asset.kind, search.kind, "both are external actions");
    assert_eq!(asset.effect, search.effect, "both are reads");
    assert_eq!(
        asset.scopes.as_ref(),
        search.scopes.as_ref(),
        "the same scopes"
    );
    assert_eq!(
        asset.input_schema(),
        search.input_schema(),
        "the same input schema"
    );
    match (&asset.handler, &search.handler) {
        (
            conveyor_actions::HandlerRef::External {
                service: asset_service,
                method: asset_method,
                path: asset_path,
                ..
            },
            conveyor_actions::HandlerRef::External {
                service: search_service,
                method: search_method,
                path: search_path,
                ..
            },
        ) => {
            assert_eq!(asset_service, search_service);
            assert_eq!(asset_method, search_method);
            assert_eq!(asset_path, search_path);
            assert_eq!(asset_path.as_ref(), "/api/search");
        }
        _ => panic!("produce.asset and media_discovery.search are external actions"),
    }
}

/// @verify=named-verbs-u2.2
#[tokio::test(flavor = "multi_thread")]
async fn produce_render_enqueues_the_compile_job() {
    let fixture = fixture().await;
    let input = json!({"shots": [{"id": "shot-1", "seconds": 2.0}]});

    let (status, rendered) = fixture
        .running
        .invoke("produce.render", TOKEN, input.clone(), None, None, None)
        .await;
    assert_eq!(status, 200, "{rendered}");
    let (status, compiled) = fixture
        .running
        .invoke("media.compile_video", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{compiled}");

    // One enqueue: the same input is the same idempotent media job.
    assert_eq!(
        output(&rendered)["job_id"],
        output(&compiled)["job_id"],
        "the same shot list is one compile job: {rendered} vs {compiled}"
    );
    assert_eq!(
        output(&rendered)["kind"],
        "media.compile_video",
        "{rendered}"
    );

    // The same validation refuses an empty shot list under both names.
    for action in ["produce.render", "media.compile_video"] {
        let (status, refused) = fixture
            .running
            .invoke(action, TOKEN, json!({"shots": []}), None, None, None)
            .await;
        assert_eq!(status, 422, "{action}: {refused}");
    }
}

/// @verify=named-verbs-u2.3
#[tokio::test(flavor = "multi_thread")]
async fn produce_deck_renders_the_same_artefact_as_decks_render() {
    let fixture = fixture().await;
    let input = json!({
        "deck": {
            "title": "U2",
            "slides": [
                {"layout": "title", "title": "Opening", "subtitle": null},
                {"layout": "bullets", "title": "Points", "bullets": ["one", "two"]}
            ]
        },
        "format": "pdf"
    });

    let (status, named) = fixture
        .running
        .invoke("produce.deck", TOKEN, input.clone(), None, None, None)
        .await;
    assert_eq!(status, 200, "{named}");
    let (status, direct) = fixture
        .running
        .invoke("decks.render", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{direct}");

    // One renderer: the same deck is the same artefact, byte for byte.
    for field in ["format", "media_type", "bytes", "sha256", "pages", "base64"] {
        assert_eq!(
            output(&named)[field],
            output(&direct)[field],
            "produce.deck's {field} is decks.render's: {named} vs {direct}"
        );
    }
}

/// @verify=named-verbs-u2.4
#[tokio::test(flavor = "multi_thread")]
async fn produce_publish_youtube_is_the_upload_path() {
    let fixture = fixture().await;
    let input = json!({
        "document_id": Uuid::now_v7(),
        "title": "U2 upload",
        "privacy": "unlisted",
    });

    // The registry carries the same upload contract under both names.
    let registry = conveyor_actions::registry::registry();
    let named = registry
        .get("produce.publish_youtube")
        .expect("produce.publish_youtube is registered");
    let upload = registry
        .get("youtube.upload")
        .expect("youtube.upload is registered");
    assert_eq!(named.input_schema(), upload.input_schema());
    assert_eq!(named.output_schema(), upload.output_schema());

    // An unconnected tenant is refused by the same gate, never enqueued under a success.
    for action in ["produce.publish_youtube", "youtube.upload"] {
        let (status, refused) = fixture
            .running
            .invoke(action, TOKEN, input.clone(), None, None, None)
            .await;
        assert_eq!(status, 422, "{action}: {refused}");
        assert_eq!(
            refused["type"], "youtube_not_configured",
            "{action}: {refused}"
        );
    }
}

// ── P2: the benefit realization names ───────────────────────────────────────────────────

/// @verify=named-verbs-u2.5
#[tokio::test(flavor = "multi_thread")]
async fn benefits_baseline_records_the_measured_baseline() {
    let fixture = fixture().await;
    let programme = create_programme(&fixture.running, "Baseline programme").await;
    let owner = owner_job(&fixture._pg, &fixture._seeded).await;
    let benefit = create_benefit(&fixture.running, &programme, "BEN-U2-1", owner).await;

    let (status, recorded) = fixture
        .running
        .invoke(
            "benefits.baseline",
            TOKEN,
            json!({
                "benefit_id": benefit,
                "target_value": 8.0,
                "actual_value": 14.0,
                "unit": "hours",
                "method": "median of the weekly run timestamps",
                "measured_at": "2026-11-01T00:00:00Z",
                "evidence": {"ref": "baseline-reading"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{recorded}");
    assert_eq!(output(&recorded)["kind"], "baseline", "{recorded}");

    // The profile is the measurement record: the reading is merged into its baseline.
    let (status, read) = fixture
        .running
        .invoke(
            "benefits.get",
            TOKEN,
            json!({"id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(output(&read)["baseline"]["value"], 14.0, "{read}");
    assert_eq!(output(&read)["baseline"]["unit"], "hours", "{read}");

    // A baseline with no evidence is a slot, not a measurement.
    let (status, refused) = fixture
        .running
        .invoke(
            "benefits.baseline",
            TOKEN,
            json!({
                "benefit_id": benefit,
                "actual_value": 14.0,
                "unit": "hours",
                "measured_at": "2026-11-01T00:00:00Z"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "benefit_measurement_evidence_missing",
        "{refused}"
    );

    // Another tenant's benefit is invisible.
    let (status, foreign) = fixture
        .running
        .invoke(
            "benefits.baseline",
            OTHER,
            json!({
                "benefit_id": benefit,
                "actual_value": 14.0,
                "unit": "hours",
                "measured_at": "2026-11-01T00:00:00Z",
                "evidence": {"ref": "foreign"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{foreign}");
}

/// @verify=named-verbs-u2.6
#[tokio::test(flavor = "multi_thread")]
async fn benefits_transition_carries_the_realization_record() {
    let fixture = fixture().await;
    let programme = create_programme(&fixture.running, "Transition programme").await;
    let owner = owner_job(&fixture._pg, &fixture._seeded).await;
    let benefit = create_benefit(&fixture.running, &programme, "BEN-U2-2", owner).await;

    // The first write creates the record; the family's If-Match discipline follows it.
    let (status, created) = fixture
        .running
        .invoke(
            "benefits.transition",
            TOKEN,
            json!({"benefit_id": benefit, "enacted_at": "2026-11-20T00:00:00Z"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{created}");
    assert_eq!(
        output(&created)["enacted_at"],
        "2026-11-20T00:00:00Z",
        "{created}"
    );
    let version = output(&created)["version"].as_i64().expect("version");

    // A stale If-Match writes nothing.
    let (status, stale) = fixture
        .running
        .invoke(
            "benefits.transition",
            TOKEN,
            json!({"benefit_id": benefit, "baseline_measured_at": "2026-11-01T00:00:00Z"}),
            Some(&format!("\"{}\"", version + 9)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{stale}");

    // A post-transition timestamp with no post reading is refused by the same store validator.
    let (status, refused) = fixture
        .running
        .invoke(
            "benefits.transition",
            TOKEN,
            json!({
                "benefit_id": benefit,
                "baseline_measured_at": "2026-11-01T00:00:00Z",
                "post_measured_at": "2026-11-25T00:00:00Z"
            }),
            Some(&format!("\"{}\"", version)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "benefit_post_measurement_missing",
        "{refused}"
    );
}

/// @verify=named-verbs-u2.7
#[tokio::test(flavor = "multi_thread")]
async fn benefits_close_closes_a_realized_benefit() {
    let fixture = fixture().await;
    let programme = create_programme(&fixture.running, "Close programme").await;
    let owner = owner_job(&fixture._pg, &fixture._seeded).await;

    // The success path: baseline measured, enacted, post-measured, practice retired, then closed.
    let benefit = create_benefit(&fixture.running, &programme, "BEN-U2-3", owner).await;
    let (status, baseline) = fixture
        .running
        .invoke(
            "benefits.baseline",
            TOKEN,
            json!({
                "benefit_id": benefit,
                "target_value": 8.0,
                "actual_value": 14.0,
                "unit": "hours",
                "method": "median of the weekly run timestamps",
                "measured_at": "2026-11-01T00:00:00Z",
                "evidence": {"ref": "baseline-reading"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{baseline}");
    let (status, transition) = fixture
        .running
        .invoke(
            "benefits.transition",
            TOKEN,
            json!({"benefit_id": benefit, "enacted_at": "2026-11-20T00:00:00Z"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{transition}");
    measure_post(&fixture.running, &benefit, "2026-11-21T00:00:00Z").await;
    let version = output(&transition)["version"].as_i64().expect("version");
    let (status, retired) = fixture
        .running
        .invoke(
            "benefits.transition",
            TOKEN,
            json!({"benefit_id": benefit, "retired_at": "2026-11-27T00:00:00Z"}),
            Some(&format!("\"{}\"", version)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{retired}");

    let (status, profile) = fixture
        .running
        .invoke(
            "benefits.get",
            TOKEN,
            json!({"id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{profile}");
    let close_version = output(&profile)["version"].as_i64().expect("version");
    let (status, closed) = fixture
        .running
        .invoke(
            "benefits.close",
            TOKEN,
            json!({"id": benefit}),
            Some(&format!("\"{}\"", close_version)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{closed}");
    assert_eq!(output(&closed)["status"], "closed", "{closed}");

    // A repeated close is the same state, not a second write.
    let closed_version = output(&closed)["version"].as_i64().expect("version");
    let (status, again) = fixture
        .running
        .invoke(
            "benefits.close",
            TOKEN,
            json!({"id": benefit}),
            Some(&format!("\"{}\"", closed_version)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(output(&again)["status"], "closed", "{again}");
    assert_eq!(
        output(&again)["version"],
        output(&closed)["version"],
        "a repeated close does not bump the version: {again}"
    );

    // A benefit in an open transition is refused: close never cuts an in-flight change.
    let open = create_benefit(&fixture.running, &programme, "BEN-U2-4", owner).await;
    let (status, _) = fixture
        .running
        .invoke(
            "benefits.transition",
            TOKEN,
            json!({"benefit_id": open, "enacted_at": "2026-11-20T00:00:00Z"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200);
    let (status, read) = fixture
        .running
        .invoke("benefits.get", TOKEN, json!({"id": open}), None, None, None)
        .await;
    assert_eq!(status, 200, "{read}");
    let open_version = output(&read)["version"].as_i64().expect("version");
    let (status, refused) = fixture
        .running
        .invoke(
            "benefits.close",
            TOKEN,
            json!({"id": open}),
            Some(&format!("\"{}\"", open_version)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");

    // A retired profile is its own terminal path.
    let retired_benefit = create_benefit(&fixture.running, &programme, "BEN-U2-5", owner).await;
    let (status, read) = fixture
        .running
        .invoke(
            "benefits.get",
            TOKEN,
            json!({"id": retired_benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    let retire_version = output(&read)["version"].as_i64().expect("version");
    let (status, retired) = fixture
        .running
        .invoke(
            "benefits.retire",
            TOKEN,
            json!({"id": retired_benefit, "reason": "superseded by BEN-U2-9"}),
            Some(&format!("\"{}\"", retire_version)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{retired}");
    let (status, refused) = fixture
        .running
        .invoke(
            "benefits.close",
            TOKEN,
            json!({"id": retired_benefit}),
            Some(&format!("\"{}\"", retire_version + 1)),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
}

// ── P3: the capability design and publication names ─────────────────────────────────────

/// @verify=named-verbs-u2.8
#[tokio::test(flavor = "multi_thread")]
async fn capabilities_design_creates_the_draft() {
    let fixture = fixture().await;
    let (status, created) = fixture
        .running
        .invoke(
            "capabilities.design",
            TOKEN,
            json!({
                "code": "u2_design",
                "label": "U2 designed capability",
                "description": "drafted through the spec's design verb",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    assert_eq!(output(&created)["status"], "draft", "{created}");
    assert_eq!(output(&created)["code"], "u2_design", "{created}");
    let id = text(&created, "id");

    // The family's one read sees the draft.
    let (status, read) = fixture
        .running
        .invoke(
            "capabilities.get",
            TOKEN,
            json!({"capability_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(output(&read)["status"], "draft", "{read}");

    // A duplicate code is the store's typed conflict, never a second row.
    let (status, duplicate) = fixture
        .running
        .invoke(
            "capabilities.design",
            TOKEN,
            json!({"code": "u2_design", "label": "Duplicate"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{duplicate}");
    assert_eq!(
        duplicate["type"], "capability.duplicate_code",
        "{duplicate}"
    );
}

/// @verify=named-verbs-u2.9
#[tokio::test(flavor = "multi_thread")]
async fn capabilities_publish_needs_the_human_gate() {
    let fixture = fixture().await;
    let (status, designed) = fixture
        .running
        .invoke(
            "capabilities.design",
            TOKEN,
            json!({"code": "u2_publish", "label": "U2 published capability"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{designed}");
    let capability = text(&designed, "id");
    let version = output(&designed)["version"].as_i64().expect("version");

    // No approved human approval: the release is refused, never silently published.
    let (status, refused) = fixture
        .running
        .invoke(
            "capabilities.publish",
            TOKEN,
            json!({"capability_id": capability}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "approval_required", "{refused}");

    // A human approves the gate naming this capability; the release then holds.
    let approval = approve_gate(&fixture.running, "capabilities.publish", &capability).await;
    let (status, published) = fixture
        .running
        .invoke_approved(
            "capabilities.publish",
            TOKEN,
            json!({"capability_id": capability}),
            Some(&format!("\"{}\"", version)),
            approval,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(output(&published)["status"], "active", "{published}");
    assert_eq!(
        output(&published)["version"],
        version + 1,
        "the publish advances the version once: {published}"
    );

    // A second publish returns the same active row rather than a second write.
    let (status, again) = fixture
        .running
        .invoke(
            "capabilities.publish",
            TOKEN,
            json!({"capability_id": capability}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(
        output(&again)["version"],
        output(&published)["version"],
        "{again}"
    );

    // A stale If-Match writes nothing.
    let (status, second) = fixture
        .running
        .invoke(
            "capabilities.design",
            TOKEN,
            json!({"code": "u2_stale", "label": "U2 stale publish"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{second}");
    let stale_capability = text(&second, "id");
    let stale_approval =
        approve_gate(&fixture.running, "capabilities.publish", &stale_capability).await;
    let (status, stale) = fixture
        .running
        .invoke_approved(
            "capabilities.publish",
            TOKEN,
            json!({"capability_id": stale_capability}),
            Some("\"9\""),
            stale_approval,
        )
        .await;
    assert_eq!(status, 412, "{stale}");

    // A capability derived from an archived source publishes only after the source is approved.
    // The source is the governed SOP document `procedures.ingest_sop` records, so the fixture
    // writes it through the store's one asset insert.
    let mut tx = conveyor_store::begin_scoped(&fixture._pg.runtime, fixture._seeded.tenant)
        .await
        .expect("scope");
    let asset = conveyor_store::governance::insert_asset_tx(
        &mut tx,
        fixture._seeded.tenant,
        &conveyor_store::governance::NewAsset::new(
            conveyor_domain::AssetKind::SopSource,
            format!("u2_sop_{}", Uuid::now_v7().simple()),
            "U2 archived SOP",
        ),
    )
    .await
    .expect("the governed source asset");
    tx.commit().await.expect("commit");
    let asset_id = asset.id.to_string();
    let (status, derived) = fixture
        .running
        .invoke(
            "capabilities.design",
            TOKEN,
            json!({
                "code": "derived_capability",
                "label": "Derived capability",
                "meta": {"source_asset_id": asset_id},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{derived}");
    let derived_id = text(&derived, "id");
    let (status, refused) = fixture
        .running
        .invoke(
            "capabilities.publish",
            TOKEN,
            json!({"capability_id": derived_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "source.unapproved", "{refused}");
}

// ── P4: the registry ────────────────────────────────────────────────────────────────────

/// @verify=named-verbs-u2.10
#[tokio::test]
async fn the_nine_named_verbs_are_registered() {
    let registry = conveyor_actions::registry::registry();
    for name in [
        "produce.asset",
        "produce.render",
        "produce.deck",
        "produce.publish_youtube",
        "benefits.baseline",
        "benefits.transition",
        "benefits.close",
        "capabilities.design",
        "capabilities.publish",
    ] {
        assert!(registry.get(name).is_some(), "missing action {name}");
    }
}

// ── a capability's status follows its approval (#4628) ──────────────────────────────────────

/// Draft one capability; returns its id and version.
async fn draft_capability(running: &support::Running, code: &str) -> (String, i64) {
    let (status, body) = running
        .invoke(
            "capabilities.create",
            TOKEN,
            json!({"code": code, "label": code}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["status"], "draft", "{body}");
    let version = output(&body)["version"].as_i64().expect("version");
    (text(&body, "id"), version)
}

/// Call one capability verb under `If-Match`.
async fn capability_verb(
    running: &support::Running,
    action: &str,
    input: Value,
    version: i64,
) -> (u16, Value) {
    running
        .invoke(
            action,
            TOKEN,
            input,
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await
}

/// Publish with one approval.
async fn publish_with(
    running: &support::Running,
    capability: &str,
    version: i64,
    approval: Uuid,
) -> (u16, Value) {
    running
        .invoke_approved(
            "capabilities.publish",
            TOKEN,
            json!({"capability_id": capability}),
            Some(&format!("\"{version}\"")),
            approval,
        )
        .await
}

/// The stored status and version, read past the action surface.
async fn stored(fixture: &Fixture, code: &str) -> Option<(String, i64)> {
    sqlx::query_as("SELECT status, version FROM capability WHERE tenant_id = $1 AND code = $2")
        .bind(fixture._seeded.tenant_id)
        .bind(code)
        .fetch_optional(&fixture._pg.super_pool)
        .await
        .expect("read the capability")
}

/// @verify=CAPST.1
#[tokio::test]
async fn a_new_capability_starts_as_a_draft() {
    let fixture = fixture().await;
    let input = json!({"code": "capst_new", "label": "New", "status": "active"});
    let (status, refused) = fixture
        .running
        .invoke(
            "capabilities.create",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "status", "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "publication_required",
        "{refused}"
    );

    // The MCP tool runs the same handler.
    let mut mcp = support::Mcp::connect(&fixture.running, TOKEN).await;
    let over_mcp = mcp.call("capabilities_create", input, None).await;
    assert_eq!(over_mcp["isError"], true, "{over_mcp}");
    assert!(
        over_mcp.to_string().contains("publication_required"),
        "{over_mcp}"
    );
    assert_eq!(
        stored(&fixture, "capst_new").await,
        None,
        "no row is written"
    );

    draft_capability(&fixture.running, "capst_new").await;
}

/// @verify=CAPST.2
#[tokio::test]
async fn an_edit_keeps_the_capability_status_rule() {
    let fixture = fixture().await;
    let (id, version) = draft_capability(&fixture.running, "capst_edit").await;
    let to_active = json!({"capability_id": id, "status": "active"});

    let (status, refused) = capability_verb(
        &fixture.running,
        "capabilities.update",
        to_active.clone(),
        version,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "status", "{refused}");
    assert_eq!(
        stored(&fixture, "capst_edit").await,
        Some(("draft".to_owned(), version)),
        "the refused edit writes nothing"
    );

    let approval = approve_gate(&fixture.running, "capabilities.publish", &id).await;
    let (status, published) = publish_with(&fixture.running, &id, version, approval).await;
    assert_eq!(status, 200, "{published}");
    let version = output(&published)["version"].as_i64().expect("version");

    // An active capability stays active through an edit that names its status.
    let (status, edited) =
        capability_verb(&fixture.running, "capabilities.update", to_active, version).await;
    assert_eq!(status, 200, "{edited}");
    assert_eq!(output(&edited)["status"], "active", "{edited}");
}

/// @verify=CAPST.3
#[tokio::test]
async fn a_capability_approval_covers_the_current_text() {
    let fixture = fixture().await;
    let (id, version) = draft_capability(&fixture.running, "capst_text").await;
    let earlier = approve_gate(&fixture.running, "capabilities.publish", &id).await;
    let (status, edited) = capability_verb(
        &fixture.running,
        "capabilities.update",
        json!({"capability_id": id, "description": "The text that was not decided yet"}),
        version,
    )
    .await;
    assert_eq!(status, 200, "{edited}");
    let version = output(&edited)["version"].as_i64().expect("version");

    let (status, refused) = publish_with(&fixture.running, &id, version, earlier).await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "approval_outdated", "{refused}");
    assert_eq!(
        stored(&fixture, "capst_text").await,
        Some(("draft".to_owned(), version))
    );

    let current = approve_gate(&fixture.running, "capabilities.publish", &id).await;
    let (status, published) = publish_with(&fixture.running, &id, version, current).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(output(&published)["status"], "active", "{published}");
}

/// @verify=CAPST.4
#[tokio::test]
async fn a_retired_capability_returns_through_a_new_approval() {
    let fixture = fixture().await;
    let (id, version) = draft_capability(&fixture.running, "capst_return").await;
    let first = approve_gate(&fixture.running, "capabilities.publish", &id).await;
    let (status, published) = publish_with(&fixture.running, &id, version, first).await;
    assert_eq!(status, 200, "{published}");
    let version = output(&published)["version"].as_i64().expect("version");
    let (status, retired) = capability_verb(
        &fixture.running,
        "capabilities.retire",
        json!({"capability_id": id}),
        version,
    )
    .await;
    assert_eq!(status, 200, "{retired}");
    let version = output(&retired)["version"].as_i64().expect("version");

    let (status, refused) = capability_verb(
        &fixture.running,
        "capabilities.update",
        json!({"capability_id": id, "status": "active"}),
        version,
    )
    .await;
    assert_eq!(status, 422, "{refused}");

    let (status, returned) = capability_verb(
        &fixture.running,
        "capabilities.update",
        json!({"capability_id": id, "status": "draft"}),
        version,
    )
    .await;
    assert_eq!(status, 200, "{returned}");
    let version = output(&returned)["version"].as_i64().expect("version");

    let (status, refused) = publish_with(&fixture.running, &id, version, first).await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "approval_outdated", "{refused}");

    let second = approve_gate(&fixture.running, "capabilities.publish", &id).await;
    let (status, published) = publish_with(&fixture.running, &id, version, second).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(output(&published)["status"], "active", "{published}");
}

/// @verify=CAPST.9
#[tokio::test]
async fn an_active_capability_changes_through_a_draft() {
    let fixture = fixture().await;
    let (id, version) = draft_capability(&fixture.running, "capst_coverage").await;
    let first = approve_gate(&fixture.running, "capabilities.publish", &id).await;
    let (status, published) = publish_with(&fixture.running, &id, version, first).await;
    assert_eq!(status, 200, "{published}");
    let version = output(&published)["version"].as_i64().expect("version");

    let (status, refused) = capability_verb(
        &fixture.running,
        "capabilities.update",
        json!({"capability_id": id, "action_patterns": ["cards.*"]}),
        version,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"], "action_patterns",
        "{refused}"
    );
    assert_eq!(
        refused["errors"][0]["code"], "publication_required",
        "{refused}"
    );
    assert_eq!(
        stored(&fixture, "capst_coverage").await,
        Some(("active".to_owned(), version)),
        "the refused edit writes nothing"
    );

    let (status, edited) = capability_verb(
        &fixture.running,
        "capabilities.update",
        json!({"capability_id": id, "status": "draft", "action_patterns": ["cards.*"]}),
        version,
    )
    .await;
    assert_eq!(status, 200, "{edited}");
    let version = output(&edited)["version"].as_i64().expect("version");
    let (status, refused) = publish_with(&fixture.running, &id, version, first).await;
    assert_eq!(status, 403, "{refused}");

    let second = approve_gate(&fixture.running, "capabilities.publish", &id).await;
    let (status, published) = publish_with(&fixture.running, &id, version, second).await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(
        output(&published)["action_patterns"],
        json!(["cards.*"]),
        "{published}"
    );
}

/// Start one run on a capability in a project of its own.
async fn start_on(fixture: &Fixture, capability: &str) -> Result<Uuid, String> {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Capability run') RETURNING id",
    )
    .bind(fixture._seeded.tenant_id)
    .bind(format!("CAPRUN-{}", Uuid::now_v7().simple()))
    .fetch_one(&fixture._pg.super_pool)
    .await
    .expect("insert a project");
    let mut tx = conveyor_store::begin_scoped(&fixture._pg.runtime, fixture._seeded.tenant)
        .await
        .expect("scope");
    let mut input = conveyor_store::run::NewRun::new(project, None);
    input.capability_id = Some(Uuid::parse_str(capability).expect("a capability id"));
    match conveyor_store::run::insert_run_tx(&mut tx, fixture._seeded.tenant, &input).await {
        Ok(run) => {
            tx.commit().await.expect("commit the run");
            Ok(run.id)
        }
        Err(error) => Err(error.to_string()),
    }
}

/// @verify=CAPRUN.6
#[tokio::test]
async fn new_work_follows_the_new_publication() {
    let fixture = fixture().await;
    let running = &fixture.running;
    let (id, version) = draft_capability(running, "caprun_return").await;
    let (status, edited) = capability_verb(
        running,
        "capabilities.update",
        json!({"capability_id": id, "action_patterns": ["cards.get"]}),
        version,
    )
    .await;
    assert_eq!(status, 200, "{edited}");
    let version = output(&edited)["version"].as_i64().expect("version");
    let first = approve_gate(running, "capabilities.publish", &id).await;
    let (status, published) = publish_with(running, &id, version, first).await;
    assert_eq!(status, 200, "{published}");
    let version = output(&published)["version"].as_i64().expect("version");
    let run = start_on(&fixture, &id).await.expect("a run on it");

    // The list is not emptied under the unfinished run.
    let emptied = json!({"capability_id": id, "status": "draft", "action_patterns": []});
    let (status, refused) =
        capability_verb(running, "capabilities.update", emptied.clone(), version).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "capability.runs_unfinished", "{refused}");
    assert_eq!(
        stored(&fixture, "caprun_return").await,
        Some(("active".to_owned(), version)),
        "the refused edit writes nothing"
    );

    sqlx::query("UPDATE run SET status = 'cancelled', finished_at = now() WHERE id = $1")
        .bind(run)
        .execute(&fixture._pg.super_pool)
        .await
        .expect("finish the run");
    let (status, returned) =
        capability_verb(running, "capabilities.update", emptied, version).await;
    assert_eq!(status, 200, "{returned}");
    let version = output(&returned)["version"].as_i64().expect("version");

    // No new work until the edited capability is approved again.
    start_on(&fixture, &id)
        .await
        .expect_err("a run on the returned draft");
    let (status, refused) = publish_with(running, &id, version, first).await;
    assert_eq!(status, 403, "{refused}");
    start_on(&fixture, &id)
        .await
        .expect_err("a run after the refused publication");
    let second = approve_gate(running, "capabilities.publish", &id).await;
    let (status, published) = publish_with(running, &id, version, second).await;
    assert_eq!(status, 200, "{published}");
    start_on(&fixture, &id)
        .await
        .expect("a run on the newly published capability");
}

/// @verify=CAPRUN.7
#[tokio::test]
async fn a_publication_names_its_approval() {
    let fixture = fixture().await;
    let (id, version) = draft_capability(&fixture.running, "caprun_named").await;
    support::allow_action(&fixture._pg, fixture._seeded.tenant, "capabilities.publish").await;
    let (status, refused) = capability_verb(
        &fixture.running,
        "capabilities.publish",
        json!({"capability_id": id}),
        version,
    )
    .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "approval_required", "{refused}");
    assert_eq!(
        stored(&fixture, "caprun_named").await,
        Some(("draft".to_owned(), version))
    );
}

/// The two halves are told apart by setting one of them back past the action surface.
/// @verify=CAPRUN.8
#[tokio::test]
async fn an_approval_names_the_version_it_covers() {
    let fixture = fixture().await;
    let running = &fixture.running;
    let pool = &fixture._pg.super_pool;
    let (id, version) = draft_capability(running, "caprun_version").await;
    let capability = Uuid::parse_str(&id).expect("a capability id");
    let approval = approve_gate(running, "capabilities.publish", &id).await;

    // As old as the last change: the approval does not show which text was read.
    sqlx::query(
        "UPDATE capability SET updated_at = (SELECT created_at FROM approval WHERE id = $2)
          WHERE id = $1",
    )
    .bind(capability)
    .bind(approval)
    .execute(pool)
    .await
    .expect("set the time of the last change");
    let (status, refused) = publish_with(running, &id, version, approval).await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "approval_outdated", "{refused}");

    // Newer than the last change by the clock, but for another version.
    sqlx::query(
        "UPDATE capability
            SET version = version + 1, updated_at = updated_at - interval '1 hour'
          WHERE id = $1",
    )
    .bind(capability)
    .execute(pool)
    .await
    .expect("set the version");
    let (status, refused) = publish_with(running, &id, version + 1, approval).await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "approval_outdated", "{refused}");

    let current = approve_gate(running, "capabilities.publish", &id).await;
    let named: Option<i64> =
        sqlx::query_scalar("SELECT (meta->>'target_version')::bigint FROM approval WHERE id = $1")
            .bind(current)
            .fetch_one(pool)
            .await
            .expect("read the approval");
    assert_eq!(named, Some(version + 1));
    let (status, published) = publish_with(running, &id, version + 1, current).await;
    assert_eq!(status, 200, "{published}");
}

// ── a capability is retired only after it was published (#4774) ─────────────────────────────

/// Publish a new capability; returns its id and version.
async fn published_capability(fixture: &Fixture, code: &str) -> (String, i64) {
    let (id, version) = draft_capability(&fixture.running, code).await;
    let approval = approve_gate(&fixture.running, "capabilities.publish", &id).await;
    let (status, body) = publish_with(&fixture.running, &id, version, approval).await;
    assert_eq!(status, 200, "{body}");
    let version = output(&body)["version"].as_i64().expect("version");
    (id, version)
}

/// @verify=CAPRET.8
#[tokio::test]
async fn a_draft_is_published_before_it_is_retired() {
    let fixture = fixture().await;
    let running = &fixture.running;
    let (id, version) = draft_capability(running, "capret_draft").await;

    for (action, input) in [
        ("capabilities.retire", json!({"capability_id": id})),
        (
            "capabilities.update",
            json!({"capability_id": id, "status": "retired"}),
        ),
    ] {
        let (status, refused) = capability_verb(running, action, input, version).await;
        assert_eq!(status, 409, "{action}: {refused}");
        assert_eq!(refused["type"], "capability.not_published", "{refused}");
        assert!(
            refused.to_string().contains("publish the draft first"),
            "{refused}"
        );
    }
    assert_eq!(
        stored(&fixture, "capret_draft").await,
        Some(("draft".to_owned(), version)),
        "the refused calls write nothing"
    );

    let (status, refused) = running
        .invoke(
            "capabilities.create",
            TOKEN,
            json!({"code": "capret_new", "label": "New", "status": "retired"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "capability.not_published", "{refused}");
    assert_eq!(stored(&fixture, "capret_new").await, None);
}

/// @verify=CAPRET.13
#[tokio::test]
async fn a_retired_capability_keeps_its_published_text() {
    let fixture = fixture().await;
    let running = &fixture.running;
    let (id, version) = published_capability(&fixture, "capret_text").await;

    let (status, refused) = capability_verb(
        running,
        "capabilities.update",
        json!({"capability_id": id, "status": "retired", "label": "Another label"}),
        version,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "label", "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "publication_required",
        "{refused}"
    );
    assert_eq!(
        stored(&fixture, "capret_text").await,
        Some(("active".to_owned(), version))
    );

    let (status, retired) = capability_verb(
        running,
        "capabilities.retire",
        json!({"capability_id": id}),
        version,
    )
    .await;
    assert_eq!(status, 200, "{retired}");
    let version = output(&retired)["version"].as_i64().expect("version");

    let (status, refused) = capability_verb(
        running,
        "capabilities.update",
        json!({"capability_id": id, "description": "Another description"}),
        version,
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "description", "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "publication_required",
        "{refused}"
    );
    assert_eq!(
        stored(&fixture, "capret_text").await,
        Some(("retired".to_owned(), version))
    );
}
