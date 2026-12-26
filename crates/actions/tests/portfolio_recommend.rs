// @verify=REC-TRUTH.1.1 — accepting_a_stale_recommendation_is_refused
// @verify=REC-TRUTH.1.2 — accepting_an_up_to_date_recommendation_succeeds
// @verify=REC-TRUTH.2.1 — unresolvable_accepted_ref_is_refused
// @verify=REC-TRUTH.2.2 — live_accepted_ref_is_accepted
// @verify=REC-TRUTH.3.1 — recommendation_without_registered_followup_is_suppressed
// @verify=REC-TRUTH.3.2 — archived_subjects_are_dismissed_not_recommended
// @verify=REC-TRUTH.4.1 — evidence_fingerprint_is_stored_and_recomputed
// @verify=REC-TRUTH.4.2 — concurrent_accept_is_version_guarded
// @verify=REC-TRUTH.5.1 — recommendation_output_names_registered_followup_and_hint
// @verify=REC-TRUTH.5.2 — accepted_ref_kind_check_and_attribution_recorded
// @verify=REC-TRUTH.5.3 — wrong_kind_accepted_ref_is_refused
// @verify=REC-TRUTH.6.1 — archived_closed_subjects_excluded_from_all_signals
// @verify=REC-TRUTH.6.2 — stale_and_suppressed_counts_are_reported
// @verify=REC-TRUTH.7.1 — concurrent_recommend_passes_upsert_without_unique_violation
// @verify=REC-TRUTH.7.2 — accepted_recommendation_cannot_be_redecided
// @verify=REC-TRUTH.8.1 — recommendations_page_reports_truncation
// @verify=REC-TRUTH.8.2 — legacy_recommendation_without_fingerprint_is_handled
// @verify=REC-TRUTH.8.3 — stale_accept_emits_recommendation_stale_event
// @verify=REC-TRUTH.9.1 — retired_and_draft_capabilities_and_closed_programmes_excluded
// @verify=REC-TRUTH.9.2 — archived_project_runs_and_deliverables_do_not_count
//! #3354 — deterministic portfolio and catalogue recommendations through the action surface.
//!
//! `cargo test -p conveyor-actions --test portfolio_recommend -- --test-threads=1`.
//!
//! @verify=PREC.1.1 `overlap_writes_one_combine_and_changes_nothing`: two programmes whose
//! projects share deliverable kinds above the thresholds produce one open combine
//! recommendation naming both subjects and the shared kinds; no programme, project,
//! deliverable or WBS row changes.
//! @verify=PREC.1.2 `split_and_unbound_reuse_readiness`: one project spanning two capability
//! domains with disjoint deliverables plus one capability whose required knowledge pin resolves
//! to no store produce one split and one unbound_knowledge recommendation; the unbound evidence
//! matches the capabilities.get readiness outcome without a second rule.
//! @verify=PREC.1.3 `low_value_duplicate_and_idempotent_refresh`: two same-type projects with
//! high deliverable similarity where one has near-zero progress produce one
//! low_value_duplicate; a second run with unchanged inputs keeps only one open row; an open
//! recommendation whose evidence disappeared is dismissed, not left open.
//! @verify=PREC.2.1 `near_duplicate_catalogue_assets_unchanged`: two near-identical
//! authoring_asset rows of the same kind produce one open recommendation naming both assets
//! and their shared fields; accepting it leaves both asset rows byte-for-byte unchanged and
//! records only the status/link on the recommendation.
//!
//! #3770 truth scenarios (REC-TRUTH.1.1–9.2): accept-time evidence check, kind-aware
//! accepted_ref resolution, registered follow-up annotations, live-only signals, fixed
//! recommendation rows, terminal acceptance, pagination truth and stale audit events.

use crate::support;

use conveyor_actions::portfolio_recommend::annotate_and_filter;
use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, Registry, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_store::portfolio_recommend::NewRecommendation;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool};
use uuid::Uuid;

fn request(action: &str, input: Value, actor_id: Uuid) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("rid-portfolio-recommend".to_owned()),
        trace_id: Some("trace-portfolio-recommend".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> InvokeOutcome {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(action, input, seeded.user_id),
    )
    .await
    .unwrap_or_else(|error| panic!("{action}: {error:?}"))
}

/// A deterministic digest of every row of one table for one tenant.
async fn table_digest(pool: &PgPool, table: &str, tenant_id: Uuid) -> String {
    let sql = format!(
        "SELECT coalesce(md5(string_agg(row_to_json(t)::text, '|' ORDER BY t.id)), '') \
           FROM public.{table} t WHERE t.tenant_id = $1"
    );
    sqlx::query_scalar::<_, String>(AssertSqlSafe(sql))
        .bind(tenant_id)
        .fetch_one(pool)
        .await
        .unwrap_or_else(|error| panic!("digest {table}: {error}"))
}

async fn insert_programme(pool: &PgPool, tenant_id: Uuid, name: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
        .bind(tenant_id)
        .bind(name)
        .fetch_one(pool)
        .await
        .expect("insert programme")
}

async fn insert_project(
    pool: &PgPool,
    tenant_id: Uuid,
    key: &str,
    name: &str,
    programme_id: Option<Uuid>,
    project_type_code: Option<&str>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, project_type_code)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(tenant_id)
    .bind(key)
    .bind(name)
    .bind(programme_id)
    .bind(project_type_code)
    .fetch_one(pool)
    .await
    .expect("insert project")
}

async fn insert_deliverable(
    pool: &PgPool,
    tenant_id: Uuid,
    project_id: Uuid,
    name: &str,
    kind: &str,
    status: &str,
    meta: Value,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project_deliverable (tenant_id, project_id, name, kind, status, meta)
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(tenant_id)
    .bind(project_id)
    .bind(name)
    .bind(kind)
    .bind(status)
    .bind(meta)
    .fetch_one(pool)
    .await
    .expect("insert deliverable")
}

async fn insert_capability(
    pool: &PgPool,
    tenant_id: Uuid,
    code: &str,
    status: &str,
    domain_id: Option<Uuid>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status, domain_id)
         VALUES ($1, $2, $2, $3, $4) RETURNING id",
    )
    .bind(tenant_id)
    .bind(code)
    .bind(status)
    .bind(domain_id)
    .fetch_one(pool)
    .await
    .expect("insert capability")
}

fn find_open<'a>(output: &'a Value, kind: &str, subject_kind: &str) -> Vec<&'a Value> {
    output["items"]
        .as_array()
        .expect("items array")
        .iter()
        .filter(|item| item["kind"] == kind && item["subject_kind"] == subject_kind)
        .collect()
}

/// PREC.1.1 — two programmes whose projects share deliverable kinds above the thresholds
/// produce one combine naming both subjects and the shared kinds, changing nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn overlap_writes_one_combine_and_changes_nothing() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let suffix = Uuid::now_v7().simple().to_string();

    let programme_a =
        insert_programme(&pg.super_pool, seeded.tenant_id, &format!("Alpha {suffix}")).await;
    let programme_b =
        insert_programme(&pg.super_pool, seeded.tenant_id, &format!("Beta {suffix}")).await;
    // Different project types so only the shared capability domain supplies the combine
    // context and no same-type low_value_duplicate signal fires.
    let project_a = insert_project(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("PA-{suffix}"),
        "Project A",
        Some(programme_a),
        Some("type_a"),
    )
    .await;
    let project_b = insert_project(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("PB-{suffix}"),
        "Project B",
        Some(programme_b),
        Some("type_b"),
    )
    .await;

    // Both projects are linked (through runs) to capabilities in the same `operations` domain.
    let cap_a = insert_capability(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("cap-a-{suffix}"),
        "active",
        None,
    )
    .await;
    let cap_b = insert_capability(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("cap-b-{suffix}"),
        "active",
        None,
    )
    .await;
    for (project, capability) in [(project_a, cap_a), (project_b, cap_b)] {
        sqlx::query(
            "INSERT INTO run (tenant_id, project_id, capability_id, status)
             VALUES ($1, $2, $3, 'succeeded')",
        )
        .bind(seeded.tenant_id)
        .bind(project)
        .bind(capability)
        .execute(&pg.super_pool)
        .await
        .expect("insert run link");
    }

    // Shared kinds: api, docs, portal, cli (4 shared of 6 union -> Jaccard 0.667 >= 0.6).
    for (index, kind) in ["api", "docs", "portal", "cli", "ops"].iter().enumerate() {
        insert_deliverable(
            &pg.super_pool,
            seeded.tenant_id,
            project_a,
            &format!("A-{index}"),
            kind,
            "planned",
            json!({}),
        )
        .await;
    }
    for (index, kind) in ["api", "docs", "portal", "cli", "mobile"]
        .iter()
        .enumerate()
    {
        insert_deliverable(
            &pg.super_pool,
            seeded.tenant_id,
            project_b,
            &format!("B-{index}"),
            kind,
            "planned",
            json!({}),
        )
        .await;
    }
    sqlx::query(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title)
         VALUES ($1, $2, 'deliverable', 'unchanged WBS row')",
    )
    .bind(seeded.tenant_id)
    .bind(project_a)
    .execute(&pg.super_pool)
    .await
    .expect("insert WBS row");

    let tables = ["programme", "project", "project_deliverable", "wbs_node"];
    let mut before = Vec::new();
    for table in tables {
        before.push(table_digest(&pg.super_pool, table, seeded.tenant_id).await);
    }

    let outcome = call(&pg, &seeded, "portfolio.recommend", json!({})).await;
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let body = output(&outcome.body);

    let combines = find_open(body, "combine", "programme");
    assert_eq!(combines.len(), 1, "one open combine: {body}");
    let combine = combines[0];
    let subject_ids: Vec<String> = combine["subject_ids"]
        .as_array()
        .expect("subject_ids")
        .iter()
        .map(|value| value.as_str().expect("subject id").to_owned())
        .collect();
    let mut expected_subjects = vec![programme_a.to_string(), programme_b.to_string()];
    expected_subjects.sort();
    assert_eq!(
        subject_ids, expected_subjects,
        "both programmes named: {combine}"
    );
    assert_eq!(combine["status"], "open");
    let shared: Vec<&str> = combine["evidence"]["shared_kinds"]
        .as_array()
        .expect("shared_kinds")
        .iter()
        .map(|value| value.as_str().expect("kind"))
        .collect();
    assert_eq!(shared, vec!["api", "cli", "docs", "portal"], "{combine}");
    assert_eq!(
        combine["evidence"]["shared_capability_domains"],
        // migration 0282 remaps the legacy `operations` domain to `organisation_governance`,
        // and the default-domain trigger chooses it for a capability with no domain.
        json!(["organisation_governance"])
    );
    assert_eq!(body["open"], 1, "{body}");

    for (index, table) in tables.iter().enumerate() {
        let after = table_digest(&pg.super_pool, table, seeded.tenant_id).await;
        assert_eq!(after, before[index], "{table} rows changed");
    }
}

/// PREC.1.2 — one project spanning two capability domains with disjoint deliverables plus one
/// capability whose required knowledge pin resolves to no store.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn split_and_unbound_reuse_readiness() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let suffix = Uuid::now_v7().simple().to_string();

    let website: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_domain (tenant_id, code, label)
         VALUES ($1, 'website', 'Website') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("website domain");
    let content: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_domain (tenant_id, code, label)
         VALUES ($1, 'content', 'Content') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("content domain");

    let cap_web = insert_capability(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("web-{suffix}"),
        "active",
        Some(website),
    )
    .await;
    let cap_content = insert_capability(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("content-{suffix}"),
        "active",
        Some(content),
    )
    .await;

    let project = insert_project(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("SPLIT-{suffix}"),
        "Split project",
        None,
        Some("delivery"),
    )
    .await;
    for capability in [cap_web, cap_content] {
        sqlx::query(
            "INSERT INTO run (tenant_id, project_id, capability_id, status)
             VALUES ($1, $2, $3, 'succeeded')",
        )
        .bind(seeded.tenant_id)
        .bind(project)
        .bind(capability)
        .execute(&pg.super_pool)
        .await
        .expect("insert run link");
    }
    let web_deliverable = insert_deliverable(
        &pg.super_pool,
        seeded.tenant_id,
        project,
        "Landing page",
        "landing_page",
        "planned",
        json!({"domain_id": website.to_string()}),
    )
    .await;
    let content_deliverable = insert_deliverable(
        &pg.super_pool,
        seeded.tenant_id,
        project,
        "Article",
        "article",
        "planned",
        json!({"domain_id": content.to_string()}),
    )
    .await;

    // A capability with a required knowledge pin; the tenant has no strata configuration, so
    // the existing readiness derivation yields a knowledge blocker without any pack lookup.
    let unbound_code = format!("unbound-{suffix}");
    let unbound = insert_capability(
        &pg.super_pool,
        seeded.tenant_id,
        &unbound_code,
        "active",
        None,
    )
    .await;
    sqlx::query(
        "INSERT INTO capability_knowledge
             (tenant_id, capability_id, pack_key, pack_version, required)
         VALUES ($1, $2, 'missing-pack', 1, true)",
    )
    .bind(seeded.tenant_id)
    .bind(unbound)
    .execute(&pg.super_pool)
    .await
    .expect("bind required knowledge");

    // The readiness outcome through the public capabilities.get surface — the one rule.
    let detail = call(
        &pg,
        &seeded,
        "capabilities.get",
        json!({"capability_id": unbound}),
    )
    .await;
    assert_eq!(detail.status, 200, "{}", detail.body);
    let readiness_codes: Vec<String> = output(&detail.body)["blocking"]
        .as_array()
        .expect("blocking")
        .iter()
        .map(|row| row["code"].as_str().expect("code").to_owned())
        .collect();
    let knowledge_codes: Vec<String> = readiness_codes
        .iter()
        .filter(|code| {
            matches!(
                code.as_str(),
                "knowledge_not_configured" | "pack_not_published" | "pack_unavailable"
            )
        })
        .cloned()
        .collect();
    assert!(
        knowledge_codes.contains(&"knowledge_not_configured".to_owned()),
        "expected a knowledge readiness blocker, got {readiness_codes:?}"
    );

    let outcome = call(&pg, &seeded, "portfolio.recommend", json!({})).await;
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let body = output(&outcome.body);

    let splits = find_open(body, "split", "project");
    assert_eq!(splits.len(), 1, "one split recommendation: {body}");
    let split = splits[0];
    assert_eq!(split["subject_ids"], json!([project.to_string()]));
    assert_eq!(split["evidence"]["disjoint"], true);
    let sets = split["evidence"]["deliverable_sets"]
        .as_array()
        .expect("deliverable_sets");
    assert_eq!(sets.len(), 2, "{split}");
    let mut ids: Vec<String> = Vec::new();
    for set in sets {
        for id in set["deliverable_ids"].as_array().expect("deliverable ids") {
            ids.push(id.as_str().expect("id").to_owned());
        }
    }
    ids.sort();
    let mut expected_ids = vec![web_deliverable.to_string(), content_deliverable.to_string()];
    expected_ids.sort();
    assert_eq!(
        ids, expected_ids,
        "both disjoint deliverables named: {split}"
    );

    let unbound_rows = find_open(body, "unbound_knowledge", "capability");
    assert_eq!(unbound_rows.len(), 1, "one unbound recommendation: {body}");
    let unbound_row = unbound_rows[0];
    assert_eq!(unbound_row["subject_ids"], json!([unbound.to_string()]));
    assert_eq!(unbound_row["evidence"]["capability_code"], unbound_code);
    assert_eq!(
        unbound_row["evidence"]["knowledge_codes"],
        json!(knowledge_codes),
        "unbound evidence reuses the readiness knowledge blockers: {unbound_row}"
    );
    assert_eq!(
        unbound_row["evidence"]["readiness_codes"],
        json!(readiness_codes),
        "unbound evidence mirrors the whole readiness outcome: {unbound_row}"
    );
    assert_eq!(unbound_row["evidence"]["source"], "capability_readiness");
}

/// PREC.1.3 — low-value duplicate detection and idempotent refresh.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn low_value_duplicate_and_idempotent_refresh() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let suffix = Uuid::now_v7().simple().to_string();

    let low = insert_project(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("LOW-{suffix}"),
        "Near-zero project",
        None,
        Some("delivery"),
    )
    .await;
    let busy = insert_project(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("BUSY-{suffix}"),
        "Progressing project",
        None,
        Some("delivery"),
    )
    .await;

    // Identical deliverable kind sets (Jaccard 1.0, 3 shared kinds). `low` has zero completed
    // deliverables; `busy` has all three completed.
    for (index, kind) in ["api", "docs", "portal"].iter().enumerate() {
        insert_deliverable(
            &pg.super_pool,
            seeded.tenant_id,
            low,
            &format!("low-{index}"),
            kind,
            "planned",
            json!({}),
        )
        .await;
        insert_deliverable(
            &pg.super_pool,
            seeded.tenant_id,
            busy,
            &format!("busy-{index}"),
            kind,
            "completed",
            json!({}),
        )
        .await;
    }

    let first = call(&pg, &seeded, "portfolio.recommend", json!({})).await;
    assert_eq!(first.status, 200, "{}", first.body);
    let first_body = output(&first.body);
    let duplicates = find_open(first_body, "low_value_duplicate", "project");
    assert_eq!(duplicates.len(), 1, "one low_value_duplicate: {first_body}");
    let duplicate = duplicates[0];
    let mut expected_subjects = vec![low.to_string(), busy.to_string()];
    expected_subjects.sort();
    assert_eq!(duplicate["subject_ids"], json!(expected_subjects));
    assert_eq!(
        duplicate["evidence"]["shared_kinds"],
        json!(["api", "docs", "portal"])
    );
    assert_eq!(
        duplicate["evidence"]["low_value_project_ids"],
        json!([low.to_string()])
    );
    assert_eq!(duplicate["evidence"]["project_type_code"], "delivery");
    let recommendation_id = duplicate["id"]
        .as_str()
        .expect("recommendation id")
        .to_owned();

    // Second run, unchanged inputs: still exactly one open row, nothing created or updated.
    let second = call(&pg, &seeded, "portfolio.recommend", json!({})).await;
    assert_eq!(second.status, 200, "{}", second.body);
    let second_body = output(&second.body);
    assert_eq!(second_body["created"], 0, "{second_body}");
    assert_eq!(second_body["updated"], 0, "{second_body}");
    assert_eq!(second_body["open"], 1, "{second_body}");
    assert_eq!(
        find_open(second_body, "low_value_duplicate", "project").len(),
        1,
        "{second_body}"
    );

    let total: i64 =
        sqlx::query_scalar("SELECT count(*) FROM portfolio_recommendation WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count recommendations");
    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portfolio_recommendation WHERE tenant_id = $1 AND status = 'open'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count open recommendations");
    assert_eq!((total, open), (1, 1), "only one open row per subject set");

    // Remove the evidence: the projects no longer share a type, so similarity disappears.
    sqlx::query("UPDATE project SET project_type_code = 'other' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(low)
        .execute(&pg.super_pool)
        .await
        .expect("change project type");

    let third = call(&pg, &seeded, "portfolio.recommend", json!({})).await;
    assert_eq!(third.status, 200, "{}", third.body);
    let third_body = output(&third.body);
    assert_eq!(third_body["open"], 0, "{third_body}");
    assert!(
        third_body["dismissed"].as_u64().unwrap_or(0) >= 1,
        "the stale row was dismissed: {third_body}"
    );
    let status: String = sqlx::query_scalar(
        "SELECT status FROM portfolio_recommendation WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&recommendation_id).expect("id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read recommendation status");
    assert_eq!(
        status, "dismissed",
        "stale recommendation is dismissed, not open"
    );
    let open_after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portfolio_recommendation WHERE tenant_id = $1 AND status = 'open'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count open recommendations");
    assert_eq!(open_after, 0);
}

/// PREC.2.1 — near-duplicate catalogue assets produce a recommendation and accepting it changes
/// nothing else.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn near_duplicate_catalogue_assets_unchanged() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let suffix = Uuid::now_v7().simple().to_string();

    let payload_a = json!({
        "title": "Delivery manager",
        "description": "Runs delivery",
        "skills": ["planning", "coordination"],
        "level": "senior",
    });
    let payload_b = json!({
        "title": "Delivery lead",
        "description": "Runs delivery",
        "skills": ["planning", "coordination"],
        "level": "senior",
    });
    let asset_a: Uuid = sqlx::query_scalar(
        "INSERT INTO authoring_asset (tenant_id, kind, key, payload, status, created_by)
         VALUES ($1, 'job', $2, $3, 'draft', $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("job-a-{suffix}"))
    .bind(&payload_a)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert asset a");
    let asset_b: Uuid = sqlx::query_scalar(
        "INSERT INTO authoring_asset (tenant_id, kind, key, payload, status, created_by)
         VALUES ($1, 'job', $2, $3, 'draft', $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("job-b-{suffix}"))
    .bind(&payload_b)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert asset b");

    let assets_before = table_digest(&pg.super_pool, "authoring_asset", seeded.tenant_id).await;

    let outcome = call(&pg, &seeded, "portfolio.recommend", json!({})).await;
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let body = output(&outcome.body);
    let assets = find_open(body, "low_value_duplicate", "asset");
    assert_eq!(assets.len(), 1, "one asset recommendation: {body}");
    let recommendation = assets[0];
    let mut expected_subjects = vec![asset_a.to_string(), asset_b.to_string()];
    expected_subjects.sort();
    assert_eq!(recommendation["subject_ids"], json!(expected_subjects));
    assert_eq!(
        recommendation["evidence"]["shared_fields"],
        json!(["description", "level", "skills"]),
        "{recommendation}"
    );
    assert_eq!(
        recommendation["evidence"]["differing_fields"],
        json!(["title"])
    );
    let recommendation_id = recommendation["id"]
        .as_str()
        .expect("recommendation id")
        .to_owned();

    let accepted = call(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": recommendation_id,
            "status": "accepted",
            "accepted_ref": "authoring.review",
            "note": "owner will review the pair",
        }),
    )
    .await;
    assert_eq!(accepted.status, 200, "{}", accepted.body);
    let accepted_body = output(&accepted.body);
    assert_eq!(accepted_body["status"], "accepted", "{accepted_body}");
    assert_eq!(accepted_body["accepted_ref"], "authoring.review");
    assert_eq!(accepted_body["version"], 2);

    // Both asset rows are byte-for-byte unchanged; the recommendation is the only row written.
    let assets_after = table_digest(&pg.super_pool, "authoring_asset", seeded.tenant_id).await;
    assert_eq!(assets_after, assets_before, "authoring_asset rows changed");
    let approval_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count approvals");
    assert_eq!(approval_count, 0, "accepting needs no approval row");

    // A later pass does not reopen or mutate the accepted decision.
    let rerun = call(&pg, &seeded, "portfolio.recommend", json!({})).await;
    assert_eq!(rerun.status, 200, "{}", rerun.body);
    let rerun_body = output(&rerun.body);
    assert_eq!(rerun_body["open"], 0, "{rerun_body}");
    let listed = call(
        &pg,
        &seeded,
        "portfolio.recommendations",
        json!({"status": "accepted"}),
    )
    .await;
    assert_eq!(listed.status, 200, "{}", listed.body);
    let items = output(&listed.body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{}", listed.body);
    assert_eq!(items[0]["id"], recommendation_id);
    assert_eq!(items[0]["status"], "accepted");
    assert_eq!(
        items[0]["version"], 2,
        "accepted decision untouched by the rerun"
    );
}

// ── #3770 truth test helpers ────────────────────────────────────────────────────────────

async fn call_err(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> ActionError {
    match invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(action, input, seeded.user_id),
    )
    .await
    {
        Ok(outcome) => panic!(
            "{action} unexpectedly succeeded: status {} body {}",
            outcome.status, outcome.body
        ),
        Err(error) => error,
    }
}

async fn recommend(pg: &support::Pg, seeded: &support::Seeded) -> Value {
    let outcome = call(pg, seeded, "portfolio.recommend", json!({})).await;
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    output(&outcome.body).clone()
}

async fn insert_run(pool: &PgPool, tenant_id: Uuid, project_id: Uuid) {
    sqlx::query("INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'succeeded')")
        .bind(tenant_id)
        .bind(project_id)
        .execute(pool)
        .await
        .expect("insert run");
}

/// Two live programmes whose projects share four deliverable kinds and one capability domain,
/// with distinct project type codes so no low_value_duplicate signal fires.
async fn seed_combine_pair(pg: &support::Pg, tenant_id: Uuid) -> (Uuid, Uuid, Uuid, Uuid) {
    let suffix = Uuid::now_v7().simple().to_string();
    let programme_a = insert_programme(&pg.super_pool, tenant_id, &format!("Alpha {suffix}")).await;
    let programme_b = insert_programme(&pg.super_pool, tenant_id, &format!("Beta {suffix}")).await;
    let project_a = insert_project(
        &pg.super_pool,
        tenant_id,
        &format!("PA-{suffix}"),
        "Project A",
        Some(programme_a),
        Some(&format!("type_a_{suffix}")),
    )
    .await;
    let project_b = insert_project(
        &pg.super_pool,
        tenant_id,
        &format!("PB-{suffix}"),
        "Project B",
        Some(programme_b),
        Some(&format!("type_b_{suffix}")),
    )
    .await;
    let cap_a = insert_capability(
        &pg.super_pool,
        tenant_id,
        &format!("cap-a-{suffix}"),
        "active",
        None,
    )
    .await;
    let cap_b = insert_capability(
        &pg.super_pool,
        tenant_id,
        &format!("cap-b-{suffix}"),
        "active",
        None,
    )
    .await;
    for (project, capability) in [(project_a, cap_a), (project_b, cap_b)] {
        sqlx::query(
            "INSERT INTO run (tenant_id, project_id, capability_id, status)
             VALUES ($1, $2, $3, 'succeeded')",
        )
        .bind(tenant_id)
        .bind(project)
        .bind(capability)
        .execute(&pg.super_pool)
        .await
        .expect("insert run link");
    }
    for (index, kind) in ["api", "docs", "portal", "cli", "ops"].iter().enumerate() {
        insert_deliverable(
            &pg.super_pool,
            tenant_id,
            project_a,
            &format!("A-{index}"),
            kind,
            "planned",
            json!({}),
        )
        .await;
    }
    for (index, kind) in ["api", "docs", "portal", "cli", "mobile"]
        .iter()
        .enumerate()
    {
        insert_deliverable(
            &pg.super_pool,
            tenant_id,
            project_b,
            &format!("B-{index}"),
            kind,
            "planned",
            json!({}),
        )
        .await;
    }
    (programme_a, programme_b, project_a, project_b)
}

/// Two same-type live projects with identical deliverable kinds where one is planned
/// (near-zero progress) and one completed.
async fn seed_low_value_pair(pg: &support::Pg, tenant_id: Uuid, type_code: &str) -> (Uuid, Uuid) {
    let suffix = Uuid::now_v7().simple().to_string();
    let low = insert_project(
        &pg.super_pool,
        tenant_id,
        &format!("LOW-{suffix}"),
        "Near-zero project",
        None,
        Some(type_code),
    )
    .await;
    let busy = insert_project(
        &pg.super_pool,
        tenant_id,
        &format!("BUSY-{suffix}"),
        "Progressing project",
        None,
        Some(type_code),
    )
    .await;
    for (index, kind) in ["api", "docs", "portal"].iter().enumerate() {
        insert_deliverable(
            &pg.super_pool,
            tenant_id,
            low,
            &format!("low-{index}"),
            kind,
            "planned",
            json!({}),
        )
        .await;
        insert_deliverable(
            &pg.super_pool,
            tenant_id,
            busy,
            &format!("busy-{index}"),
            kind,
            "completed",
            json!({}),
        )
        .await;
    }
    (low, busy)
}

async fn insert_open_recommendation(
    pool: &PgPool,
    tenant_id: Uuid,
    kind: &str,
    subject_kind: &str,
    subject_ids: &[Uuid],
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO portfolio_recommendation
             (tenant_id, kind, subject_kind, subject_ids, evidence, status)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, 'open')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(kind)
    .bind(subject_kind)
    .bind(subject_ids)
    .fetch_one(pool)
    .await
    .expect("insert open recommendation")
}

async fn recommendation_row(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
) -> (
    String,
    i64,
    Option<String>,
    Option<String>,
    Option<Uuid>,
    Option<chrono::DateTime<chrono::Utc>>,
    Option<chrono::DateTime<chrono::Utc>>,
) {
    sqlx::query_as(
        "SELECT status, version, accepted_ref, evidence_fingerprint, accepted_by, accepted_at,
                computed_at
           FROM portfolio_recommendation WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_id)
    .bind(id)
    .fetch_one(pool)
    .await
    .expect("read recommendation row")
}

fn open_id(item: &Value) -> String {
    item["id"].as_str().expect("recommendation id").to_owned()
}

fn item_subject_ids(item: &Value) -> Vec<String> {
    item["subject_ids"]
        .as_array()
        .expect("subject_ids")
        .iter()
        .map(|value| value.as_str().expect("subject id").to_owned())
        .collect()
}

/// REC-TRUTH.1.1 — accepting a stale recommendation is refused 409 and the row is dismissed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn accepting_a_stale_recommendation_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (low, busy) = seed_low_value_pair(&pg, seeded.tenant_id, "delivery").await;

    let body = recommend(&pg, &seeded).await;
    let duplicates = find_open(&body, "low_value_duplicate", "project");
    assert_eq!(duplicates.len(), 1, "one low_value_duplicate: {body}");
    let recommendation_id = open_id(duplicates[0]);

    // Change the live evidence without removing the signal: a run bumps the stored run_count.
    insert_run(&pg.super_pool, seeded.tenant_id, low).await;

    let error = call_err(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": recommendation_id,
            "status": "accepted",
            "accepted_ref": busy.to_string(),
        }),
    )
    .await;
    assert_eq!(error.status, 409, "{error:?}");
    assert_eq!(error.code, "recommendation_stale", "{error:?}");

    let id = Uuid::parse_str(&recommendation_id).expect("id");
    let (status, version, _, _, _, _, _) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, id).await;
    assert_eq!(status, "dismissed", "stale row is dismissed, not accepted");
    assert_eq!(version, 2, "the dismissal advanced the version");
}

/// REC-TRUTH.1.2 — accepting an up-to-date recommendation succeeds and advances its version.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn accepting_an_up_to_date_recommendation_succeeds() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (programme_a, _, _, _) = seed_combine_pair(&pg, seeded.tenant_id).await;

    let body = recommend(&pg, &seeded).await;
    let combines = find_open(&body, "combine", "programme");
    assert_eq!(combines.len(), 1, "one open combine: {body}");
    let recommendation_id = open_id(combines[0]);

    let accepted = call(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": recommendation_id,
            "status": "accepted",
            "accepted_ref": programme_a.to_string(),
            "note": "owner accepts the combine",
        }),
    )
    .await;
    assert_eq!(accepted.status, 200, "{}", accepted.body);
    let accepted_body = output(&accepted.body);
    assert_eq!(accepted_body["status"], "accepted", "{accepted_body}");
    assert_eq!(accepted_body["version"], 2, "{accepted_body}");
    assert_eq!(accepted_body["accepted_ref"], programme_a.to_string());
}

/// REC-TRUTH.2.1 — an accepted_ref naming no live record is refused 422 and nothing changes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unresolvable_accepted_ref_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    let recommendation_id = open_id(find_open(&body, "combine", "programme")[0]);

    let error = call_err(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": recommendation_id,
            "status": "accepted",
            "accepted_ref": "not-a-record",
        }),
    )
    .await;
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "accepted_ref_unresolvable", "{error:?}");
    let id = Uuid::parse_str(&recommendation_id).expect("id");
    let (status, version, _, _, _, _, _) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, id).await;
    assert_eq!((status.as_str(), version), ("open", 1));
}

/// REC-TRUTH.2.2 — an accepted_ref naming a live record is accepted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn live_accepted_ref_is_accepted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    let recommendation_id = open_id(find_open(&body, "combine", "programme")[0]);
    let live = insert_programme(&pg.super_pool, seeded.tenant_id, "Combined programme").await;

    let accepted = call(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": recommendation_id,
            "status": "accepted",
            "accepted_ref": live.to_string(),
        }),
    )
    .await;
    assert_eq!(accepted.status, 200, "{}", accepted.body);
    let accepted_body = output(&accepted.body);
    assert_eq!(accepted_body["status"], "accepted", "{accepted_body}");
    assert_eq!(accepted_body["accepted_ref"], live.to_string());
}

/// REC-TRUTH.3.1 — a signal whose follow-up action is not registered is suppressed, and any
/// previously open row for it is dismissed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recommendation_without_registered_followup_is_suppressed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The guard itself: a combine signal whose follow-up action is absent from the registry.
    let reduced = Registry::new(
        registry()
            .iter()
            .filter(|spec| spec.name.as_ref() != "programmes.update")
            .cloned()
            .collect(),
    );
    let signal = NewRecommendation::new(
        "combine",
        "programme",
        vec![Uuid::now_v7(), Uuid::now_v7()],
        json!({"shared_kinds": ["api"]}),
        json!({}),
    );
    let (emitted, suppressed) = annotate_and_filter(vec![signal], &reduced);
    assert!(
        emitted.is_empty(),
        "an unregistered follow-up action must suppress the signal"
    );
    assert_eq!(suppressed, 1);

    // And an open row whose follow-up cannot be resolved is dismissed, never left open.
    let orphan = insert_open_recommendation(
        &pg.super_pool,
        seeded.tenant_id,
        "combine",
        "asset",
        &[Uuid::now_v7()],
    )
    .await;
    let body = recommend(&pg, &seeded).await;
    assert_eq!(body["open"], 0, "{body}");
    assert!(body["suppressed"].as_u64().unwrap_or(0) >= 1, "{body}");
    let (status, _, _, _, _, _, _) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, orphan).await;
    assert_eq!(status, "dismissed", "unactionable open row dismissed");
}

/// REC-TRUTH.3.2 — archived or deleted subjects are not counted and stale open rows dismissed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn archived_subjects_are_dismissed_not_recommended() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // Archived project: the combine pair loses one project's deliverables.
    let (_, _, project_a, _) = seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    let combine_id = open_id(find_open(&body, "combine", "programme")[0]);
    sqlx::query("UPDATE project SET status = 'archived' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(project_a)
        .execute(&pg.super_pool)
        .await
        .expect("archive project");
    let after_archive = recommend(&pg, &seeded).await;
    assert_eq!(after_archive["open"], 0, "{after_archive}");
    let (status, _, _, _, _, _, _) = recommendation_row(
        &pg.super_pool,
        seeded.tenant_id,
        Uuid::parse_str(&combine_id).expect("id"),
    )
    .await;
    assert_eq!(status, "dismissed");

    // Deleted project: the low_value_duplicate pair's subject row is gone.
    let (low, _) = seed_low_value_pair(&pg, seeded.tenant_id, "delivery-delete").await;
    let body = recommend(&pg, &seeded).await;
    let duplicates = find_open(&body, "low_value_duplicate", "project");
    assert_eq!(duplicates.len(), 1, "{body}");
    let duplicate_id = open_id(duplicates[0]);
    sqlx::query("DELETE FROM project_deliverable WHERE tenant_id = $1 AND project_id = $2")
        .bind(seeded.tenant_id)
        .bind(low)
        .execute(&pg.super_pool)
        .await
        .expect("delete deliverables");
    sqlx::query("DELETE FROM project WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(low)
        .execute(&pg.super_pool)
        .await
        .expect("delete project");
    let after_delete = recommend(&pg, &seeded).await;
    assert_eq!(after_delete["open"], 0, "{after_delete}");
    let (status, _, _, _, _, _, _) = recommendation_row(
        &pg.super_pool,
        seeded.tenant_id,
        Uuid::parse_str(&duplicate_id).expect("id"),
    )
    .await;
    assert_eq!(status, "dismissed");
}

/// REC-TRUTH.4.1 — the evidence fingerprint is stored at emission and recomputed at accept.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn evidence_fingerprint_is_stored_and_recomputed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (programme_a, _, _, _) = seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    let combine_id = open_id(find_open(&body, "combine", "programme")[0]);
    let combine_uuid = Uuid::parse_str(&combine_id).expect("id");
    let (status, _, _, stored_fp, _, _, computed_at) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, combine_uuid).await;
    assert_eq!(status, "open");
    let stored_fp = stored_fp.expect("emission stored an evidence fingerprint");
    assert!(!stored_fp.is_empty());
    assert!(computed_at.is_some(), "emission stored computed_at");

    // Unchanged live evidence: accept succeeds with the same fingerprint.
    let accepted = call(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": combine_id,
            "status": "accepted",
            "accepted_ref": programme_a.to_string(),
        }),
    )
    .await;
    assert_eq!(accepted.status, 200, "{}", accepted.body);
    let accepted_body = output(&accepted.body);
    assert_eq!(accepted_body["evidence_fingerprint"], stored_fp.as_str());
    let (_, _, _, after_fp, _, _, _) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, combine_uuid).await;
    assert_eq!(after_fp.as_deref(), Some(stored_fp.as_str()));

    // Changed live evidence: the recomputed fingerprint differs and the accept is refused stale.
    let (low, busy) = seed_low_value_pair(&pg, seeded.tenant_id, "delivery-fp").await;
    let body = recommend(&pg, &seeded).await;
    let duplicates = find_open(&body, "low_value_duplicate", "project");
    assert_eq!(duplicates.len(), 1, "{body}");
    let duplicate_id = open_id(duplicates[0]);
    let duplicate_uuid = Uuid::parse_str(&duplicate_id).expect("id");
    let (_, _, _, before_fp, _, _, _) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, duplicate_uuid).await;
    let before_fp = before_fp.expect("fingerprint");
    insert_run(&pg.super_pool, seeded.tenant_id, low).await;
    let error = call_err(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": duplicate_id,
            "status": "accepted",
            "accepted_ref": busy.to_string(),
        }),
    )
    .await;
    assert_eq!(error.status, 409, "{error:?}");
    assert_eq!(error.code, "recommendation_stale", "{error:?}");
    let (status, _, _, after_fp, _, _, _) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, duplicate_uuid).await;
    assert_eq!(status, "dismissed");
    assert_eq!(after_fp.as_deref(), Some(before_fp.as_str()));
}

/// REC-TRUTH.4.2 — a concurrent accept is version-guarded and never double-accepted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_accept_is_version_guarded() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (programme_a, _, _, _) = seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    let combine = find_open(&body, "combine", "programme");
    assert_eq!(combine.len(), 1, "{body}");
    let recommendation_id = open_id(combine[0]);
    let id = Uuid::parse_str(&recommendation_id).expect("id");
    let input = json!({
        "id": recommendation_id,
        "status": "accepted",
        "accepted_ref": programme_a.to_string(),
    });

    let pool_one = pg.runtime.clone();
    let pool_two = pg.runtime.clone();
    let tenant = seeded.tenant;
    let user = seeded.user_id;
    let first_input = input.clone();
    let second_input = input.clone();
    let first = tokio::spawn(async move {
        invoke(
            &pool_one,
            registry(),
            tenant,
            request("portfolio.recommendation_set_status", first_input, user),
        )
        .await
    });
    let second = tokio::spawn(async move {
        invoke(
            &pool_two,
            registry(),
            tenant,
            request("portfolio.recommendation_set_status", second_input, user),
        )
        .await
    });
    let (first, second) = tokio::join!(first, second);
    let first = first.expect("first task joined");
    let second = second.expect("second task joined");
    let outcomes = [first, second];
    let successes = outcomes.iter().filter(|result| result.is_ok()).count();
    let errors: Vec<&ActionError> = outcomes
        .iter()
        .filter_map(|result| result.as_ref().err())
        .collect();
    assert_eq!(successes, 1, "exactly one acceptance is stored");
    assert_eq!(errors.len(), 1, "the loser is refused");
    assert_eq!(errors[0].status, 409, "{:?}", errors[0]);
    assert!(
        errors[0].code == "recommendation_stale"
            || errors[0].code == "recommendation_already_decided",
        "loser refused with a terminal-accept conflict: {:?}",
        errors[0]
    );

    let (status, version, accepted_ref, _, _, _, _) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, id).await;
    assert_eq!(status, "accepted");
    assert_eq!(version, 2, "the version advanced exactly once");
    assert_eq!(accepted_ref, Some(programme_a.to_string()));
}

/// REC-TRUTH.5.1 — the recommendation output names a registered follow-up action and hint.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recommendation_output_names_registered_followup_and_hint() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    let combine = find_open(&body, "combine", "programme");
    assert_eq!(combine.len(), 1, "{body}");
    let action = combine[0]["follow_up_action"]
        .as_str()
        .expect("follow_up_action");
    let hint = combine[0]["follow_up_hint"]
        .as_str()
        .expect("follow_up_hint");
    assert!(!hint.is_empty(), "a route hint is named");
    assert!(
        registry().get(action).is_some(),
        "follow-up action {action:?} must be registered"
    );
    assert_eq!(
        combine[0]["evidence"]["follow_up_action"], action,
        "the evidence carries the named follow-up action"
    );

    let listed = call(
        &pg,
        &seeded,
        "portfolio.recommendations",
        json!({"status": "open"}),
    )
    .await;
    assert_eq!(listed.status, 200, "{}", listed.body);
    let items = output(&listed.body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{}", listed.body);
    assert_eq!(items[0]["follow_up_action"], action);
    assert_eq!(items[0]["follow_up_hint"], hint);
    assert!(
        registry()
            .get(items[0]["follow_up_action"].as_str().expect("action"))
            .is_some()
    );
}

/// REC-TRUTH.5.2 — an accepted_ref of the expected kind resolves and records attribution.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn accepted_ref_kind_check_and_attribution_recorded() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    let combine_id = open_id(find_open(&body, "combine", "programme")[0]);
    let live = insert_programme(&pg.super_pool, seeded.tenant_id, "Target programme").await;

    let accepted = call(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": combine_id,
            "status": "accepted",
            "accepted_ref": live.to_string(),
        }),
    )
    .await;
    assert_eq!(accepted.status, 200, "{}", accepted.body);
    let accepted_body = output(&accepted.body);
    assert_eq!(accepted_body["accepted_ref"], live.to_string());
    assert_eq!(accepted_body["follow_up_action"], "programmes.update");
    assert_eq!(accepted_body["accepted_by"], seeded.user_id.to_string());
    assert!(accepted_body["accepted_at"].is_string());

    let (status, version, accepted_ref, _, accepted_by, accepted_at, _) = recommendation_row(
        &pg.super_pool,
        seeded.tenant_id,
        Uuid::parse_str(&combine_id).expect("id"),
    )
    .await;
    assert_eq!(status, "accepted");
    assert_eq!(version, 2);
    assert_eq!(accepted_ref, Some(live.to_string()));
    assert_eq!(accepted_by, Some(seeded.user_id));
    assert!(accepted_at.is_some());
}

/// REC-TRUTH.5.3 — an accepted_ref of the wrong kind is refused 422 and nothing changes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wrong_kind_accepted_ref_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    let combine_id = open_id(find_open(&body, "combine", "programme")[0]);
    let suffix = Uuid::now_v7().simple().to_string();
    let project = insert_project(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("WRONG-{suffix}"),
        "Not a programme",
        None,
        Some("delivery"),
    )
    .await;

    let error = call_err(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": combine_id,
            "status": "accepted",
            "accepted_ref": project.to_string(),
        }),
    )
    .await;
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "accepted_ref_unresolvable", "{error:?}");
    let (status, version, _, _, _, _, _) = recommendation_row(
        &pg.super_pool,
        seeded.tenant_id,
        Uuid::parse_str(&combine_id).expect("id"),
    )
    .await;
    assert_eq!((status.as_str(), version), ("open", 1));
}

/// REC-TRUTH.6.1 — archived, deleted and closed subjects are excluded from signals and their
/// open rows dismissed on re-run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn archived_closed_subjects_excluded_from_all_signals() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // Closed programme.
    let (_, programme_b, _, _) = seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    assert_eq!(find_open(&body, "combine", "programme").len(), 1, "{body}");
    sqlx::query("UPDATE programme SET status = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(programme_b)
        .execute(&pg.super_pool)
        .await
        .expect("close programme");
    let body = recommend(&pg, &seeded).await;
    assert_eq!(find_open(&body, "combine", "programme").len(), 0, "{body}");
    assert_eq!(body["open"], 0, "{body}");

    // Archived project.
    let (low, _) = seed_low_value_pair(&pg, seeded.tenant_id, "delivery-archived").await;
    let body = recommend(&pg, &seeded).await;
    assert_eq!(
        find_open(&body, "low_value_duplicate", "project").len(),
        1,
        "{body}"
    );
    sqlx::query("UPDATE project SET status = 'archived' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(low)
        .execute(&pg.super_pool)
        .await
        .expect("archive project");
    let body = recommend(&pg, &seeded).await;
    assert_eq!(body["open"], 0, "{body}");

    // Deleted project.
    let (deleted, _) = seed_low_value_pair(&pg, seeded.tenant_id, "delivery-deleted").await;
    let body = recommend(&pg, &seeded).await;
    assert_eq!(
        find_open(&body, "low_value_duplicate", "project").len(),
        1,
        "{body}"
    );
    sqlx::query("DELETE FROM project_deliverable WHERE tenant_id = $1 AND project_id = $2")
        .bind(seeded.tenant_id)
        .bind(deleted)
        .execute(&pg.super_pool)
        .await
        .expect("delete deliverables");
    sqlx::query("DELETE FROM project WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(deleted)
        .execute(&pg.super_pool)
        .await
        .expect("delete project");
    let body = recommend(&pg, &seeded).await;
    assert_eq!(body["open"], 0, "{body}");
    let remaining: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portfolio_recommendation
          WHERE tenant_id = $1 AND status = 'open'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count open");
    assert_eq!(remaining, 0);
}

/// REC-TRUTH.6.2 — the emit reports stale-dismissed and suppressed counts for the run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stale_and_suppressed_counts_are_reported() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (low, _) = seed_low_value_pair(&pg, seeded.tenant_id, "delivery-counts").await;
    let body = recommend(&pg, &seeded).await;
    let duplicate_id = open_id(find_open(&body, "low_value_duplicate", "project")[0]);

    // One unactionable open row (no follow-up entry for combine/asset).
    let unactionable = insert_open_recommendation(
        &pg.super_pool,
        seeded.tenant_id,
        "combine",
        "asset",
        &[Uuid::now_v7()],
    )
    .await;

    // The stale row's subject goes non-live so its evidence disappears on the next run.
    sqlx::query("UPDATE project SET status = 'archived' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(low)
        .execute(&pg.super_pool)
        .await
        .expect("archive project");

    let body = recommend(&pg, &seeded).await;
    assert_eq!(body["stale_dismissed"], 1, "{body}");
    assert_eq!(body["suppressed"], 1, "{body}");
    assert_eq!(body["dismissed"], 2, "{body}");
    assert_eq!(body["open"], 0, "{body}");
    let (status, _, _, _, _, _, _) = recommendation_row(
        &pg.super_pool,
        seeded.tenant_id,
        Uuid::parse_str(&duplicate_id).expect("id"),
    )
    .await;
    assert_eq!(status, "dismissed");
    let (status, _, _, _, _, _, _) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, unactionable).await;
    assert_eq!(status, "dismissed");
}

/// REC-TRUTH.7.1 — concurrent recommend passes upsert without a unique violation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_recommend_passes_upsert_without_unique_violation() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    seed_combine_pair(&pg, seeded.tenant_id).await;

    let pool_one = pg.runtime.clone();
    let pool_two = pg.runtime.clone();
    let tenant = seeded.tenant;
    let user = seeded.user_id;
    let first = tokio::spawn(async move {
        invoke(
            &pool_one,
            registry(),
            tenant,
            request("portfolio.recommend", json!({}), user),
        )
        .await
    });
    let second = tokio::spawn(async move {
        invoke(
            &pool_two,
            registry(),
            tenant,
            request("portfolio.recommend", json!({}), user),
        )
        .await
    });
    let (first, second) = tokio::join!(first, second);
    let first = first.expect("first joined");
    let second = second.expect("second joined");
    assert!(first.is_ok(), "first recommend failed: {first:?}");
    assert!(second.is_ok(), "second recommend failed: {second:?}");
    for outcome in [first, second] {
        let outcome = outcome.expect("outcome");
        assert_eq!(outcome.status, 200, "{}", outcome.body);
    }

    let open_combines: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portfolio_recommendation
          WHERE tenant_id = $1 AND kind = 'combine' AND status = 'open'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count open combines");
    assert_eq!(open_combines, 1, "exactly one open row per subject set");
}

/// REC-TRUTH.7.2 — an accepted recommendation cannot be re-decided.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn accepted_recommendation_cannot_be_redecided() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (programme_a, _, _, _) = seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    let combine_id = open_id(find_open(&body, "combine", "programme")[0]);

    let accepted = call(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": combine_id,
            "status": "accepted",
            "accepted_ref": programme_a.to_string(),
        }),
    )
    .await;
    assert_eq!(accepted.status, 200, "{}", accepted.body);

    let second_accept = call_err(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": combine_id,
            "status": "accepted",
            "accepted_ref": programme_a.to_string(),
        }),
    )
    .await;
    assert_eq!(second_accept.status, 409, "{second_accept:?}");
    assert_eq!(second_accept.code, "recommendation_already_decided");

    let dismiss = call_err(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({"id": combine_id, "status": "dismissed"}),
    )
    .await;
    assert_eq!(dismiss.status, 409, "{dismiss:?}");
    assert_eq!(dismiss.code, "recommendation_already_decided");

    let (status, version, accepted_ref, _, _, _, _) = recommendation_row(
        &pg.super_pool,
        seeded.tenant_id,
        Uuid::parse_str(&combine_id).expect("id"),
    )
    .await;
    assert_eq!(status, "accepted");
    assert_eq!(version, 2);
    assert_eq!(accepted_ref, Some(programme_a.to_string()));
}

/// REC-TRUTH.8.1 — recommendations page reports truncation, a cursor and the open count.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recommendations_page_reports_truncation() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    for _ in 0..5 {
        insert_open_recommendation(
            &pg.super_pool,
            seeded.tenant_id,
            "combine",
            "programme",
            &[Uuid::now_v7()],
        )
        .await;
    }

    let first = call(
        &pg,
        &seeded,
        "portfolio.recommendations",
        json!({"limit": 2}),
    )
    .await;
    assert_eq!(first.status, 200, "{}", first.body);
    let first_body = output(&first.body);
    assert_eq!(
        first_body["items"].as_array().expect("items").len(),
        2,
        "{first_body}"
    );
    assert_eq!(first_body["truncated"], true, "{first_body}");
    assert_eq!(first_body["open_count"], 5, "{first_body}");
    assert!(
        first_body["open_count"].as_u64().expect("open_count")
            > first_body["items"].as_array().expect("items").len() as u64
    );
    let cursor = first_body["next_cursor"]
        .as_str()
        .expect("next_cursor when truncated");

    let second = call(
        &pg,
        &seeded,
        "portfolio.recommendations",
        json!({"limit": 2, "cursor": cursor}),
    )
    .await;
    assert_eq!(second.status, 200, "{}", second.body);
    let second_body = output(&second.body);
    assert_eq!(
        second_body["items"].as_array().expect("items").len(),
        2,
        "{second_body}"
    );
    assert_eq!(second_body["truncated"], true, "{second_body}");
    assert_eq!(second_body["open_count"], 5, "{second_body}");
}

/// REC-TRUTH.8.2 — a legacy row with a NULL fingerprint is recomputed-and-stored once then
/// accepted; a stale legacy row is dismissed and never accepted with a NULL fingerprint.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn legacy_recommendation_without_fingerprint_is_handled() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (programme_a, _, _, _) = seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    let combine_id = open_id(find_open(&body, "combine", "programme")[0]);
    let combine_uuid = Uuid::parse_str(&combine_id).expect("id");
    // Simulate a pre-0332 row: no stored fingerprint, no computed_at.
    sqlx::query(
        "UPDATE portfolio_recommendation
            SET evidence_fingerprint = NULL, computed_at = NULL
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(combine_uuid)
    .execute(&pg.super_pool)
    .await
    .expect("null fingerprint");
    let (_, _, _, null_fp, _, _, _) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, combine_uuid).await;
    assert!(null_fp.is_none());

    let accepted = call(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": combine_id,
            "status": "accepted",
            "accepted_ref": programme_a.to_string(),
        }),
    )
    .await;
    assert_eq!(accepted.status, 200, "{}", accepted.body);
    let (status, version, _, fp, _, _, computed_at) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, combine_uuid).await;
    assert_eq!(status, "accepted");
    assert_eq!(version, 2);
    assert!(
        fp.is_some(),
        "no row is accepted with an unverified NULL fingerprint"
    );
    assert!(computed_at.is_some());

    // A stale legacy row is dismissed, never accepted with a NULL fingerprint.
    let (low, busy) = seed_low_value_pair(&pg, seeded.tenant_id, "delivery-legacy").await;
    let body = recommend(&pg, &seeded).await;
    let duplicate_id = open_id(find_open(&body, "low_value_duplicate", "project")[0]);
    let duplicate_uuid = Uuid::parse_str(&duplicate_id).expect("id");
    sqlx::query(
        "UPDATE portfolio_recommendation
            SET evidence_fingerprint = NULL, computed_at = NULL
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(duplicate_uuid)
    .execute(&pg.super_pool)
    .await
    .expect("null fingerprint");
    sqlx::query("UPDATE project SET status = 'archived' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(low)
        .execute(&pg.super_pool)
        .await
        .expect("archive project");
    let error = call_err(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": duplicate_id,
            "status": "accepted",
            "accepted_ref": busy.to_string(),
        }),
    )
    .await;
    assert_eq!(error.status, 409, "{error:?}");
    assert_eq!(error.code, "recommendation_stale");
    let (status, _, _, fp, _, _, _) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, duplicate_uuid).await;
    assert_eq!(status, "dismissed");
    assert!(fp.is_none(), "stale legacy row was never accepted");
}

/// REC-TRUTH.8.3 — a stale accept refusal is audited with the recommendation id and no raw
/// evidence values.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stale_accept_emits_recommendation_stale_event() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (low, busy) = seed_low_value_pair(&pg, seeded.tenant_id, "delivery-event").await;
    let body = recommend(&pg, &seeded).await;
    let duplicate_id = open_id(find_open(&body, "low_value_duplicate", "project")[0]);
    insert_run(&pg.super_pool, seeded.tenant_id, low).await;

    let error = call_err(
        &pg,
        &seeded,
        "portfolio.recommendation_set_status",
        json!({
            "id": duplicate_id,
            "status": "accepted",
            "accepted_ref": busy.to_string(),
        }),
    )
    .await;
    assert_eq!(error.status, 409, "{error:?}");
    assert_eq!(error.code, "recommendation_stale");

    let id = Uuid::parse_str(&duplicate_id).expect("id");
    let row: (String, String, Value) = sqlx::query_as(
        "SELECT topic, type, payload FROM event
          WHERE tenant_id = $1 AND aggregate_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("stale refusal event row");
    assert_eq!(row.0, format!("portfolio_recommendation:{id}"));
    assert_eq!(row.1, "portfolio_recommendation.stale_refused");
    assert_eq!(row.2, json!({"recommendation_id": duplicate_id}));
    assert!(
        row.2.get("evidence").is_none() && row.2.get("shared_kinds").is_none(),
        "no raw evidence values in the event payload: {}",
        row.2
    );
}

/// REC-TRUTH.9.1 — retired/draft capabilities and closed programmes are excluded from signals
/// and their existing open rows are dismissed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retired_and_draft_capabilities_and_closed_programmes_excluded() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let suffix = Uuid::now_v7().simple().to_string();

    // Retired capability with a required knowledge pin that would emit unbound_knowledge.
    let retired = insert_capability(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("retired-{suffix}"),
        "active",
        None,
    )
    .await;
    sqlx::query(
        "INSERT INTO capability_knowledge
             (tenant_id, capability_id, pack_key, pack_version, required)
         VALUES ($1, $2, 'missing-pack', 1, true)",
    )
    .bind(seeded.tenant_id)
    .bind(retired)
    .execute(&pg.super_pool)
    .await
    .expect("bind knowledge");
    let body = recommend(&pg, &seeded).await;
    assert_eq!(
        find_open(&body, "unbound_knowledge", "capability").len(),
        1,
        "{body}"
    );
    sqlx::query("UPDATE capability SET status = 'retired' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(retired)
        .execute(&pg.super_pool)
        .await
        .expect("retire capability");
    let body = recommend(&pg, &seeded).await;
    assert_eq!(
        find_open(&body, "unbound_knowledge", "capability").len(),
        0,
        "{body}"
    );

    // Draft capability with the same evidence.
    let draft = insert_capability(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("draft-{suffix}"),
        "active",
        None,
    )
    .await;
    sqlx::query(
        "INSERT INTO capability_knowledge
             (tenant_id, capability_id, pack_key, pack_version, required)
         VALUES ($1, $2, 'missing-pack', 1, true)",
    )
    .bind(seeded.tenant_id)
    .bind(draft)
    .execute(&pg.super_pool)
    .await
    .expect("bind knowledge");
    let body = recommend(&pg, &seeded).await;
    assert_eq!(
        find_open(&body, "unbound_knowledge", "capability").len(),
        1,
        "{body}"
    );
    sqlx::query("UPDATE capability SET status = 'draft' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(draft)
        .execute(&pg.super_pool)
        .await
        .expect("draft capability");
    let body = recommend(&pg, &seeded).await;
    assert_eq!(
        find_open(&body, "unbound_knowledge", "capability").len(),
        0,
        "{body}"
    );

    // Closed programme pair.
    let (_, programme_b, _, _) = seed_combine_pair(&pg, seeded.tenant_id).await;
    let body = recommend(&pg, &seeded).await;
    assert_eq!(find_open(&body, "combine", "programme").len(), 1, "{body}");
    sqlx::query("UPDATE programme SET status = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(programme_b)
        .execute(&pg.super_pool)
        .await
        .expect("close programme");
    let body = recommend(&pg, &seeded).await;
    assert_eq!(find_open(&body, "combine", "programme").len(), 0, "{body}");
    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM portfolio_recommendation WHERE tenant_id = $1 AND status = 'open'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count open");
    assert_eq!(open, 0);
}

/// REC-TRUTH.9.2 — runs and deliverables of archived projects do not count toward signals and
/// the archived project's open recommendation is dismissed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn archived_project_runs_and_deliverables_do_not_count() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (low, busy) = seed_low_value_pair(&pg, seeded.tenant_id, "delivery-liveness").await;
    let body = recommend(&pg, &seeded).await;
    let duplicate_id = open_id(find_open(&body, "low_value_duplicate", "project")[0]);
    let duplicate_uuid = Uuid::parse_str(&duplicate_id).expect("id");

    // Live project runs count (3 on low, 1 on busy).
    for _ in 0..3 {
        insert_run(&pg.super_pool, seeded.tenant_id, low).await;
    }
    insert_run(&pg.super_pool, seeded.tenant_id, busy).await;
    let body = recommend(&pg, &seeded).await;
    let duplicates = find_open(&body, "low_value_duplicate", "project");
    assert_eq!(duplicates.len(), 1, "{body}");
    let progress = duplicates[0]["evidence"]["progress"]
        .as_array()
        .expect("progress");
    for row in progress {
        let id = row["project_id"].as_str().expect("project id");
        if id == low.to_string() {
            assert_eq!(row["run_count"], 3, "{row}");
        } else if id == busy.to_string() {
            assert_eq!(row["run_count"], 1, "{row}");
        }
    }

    // Archive the low-value project: its uncancelled deliverables and runs no longer count,
    // and its open recommendation is dismissed.
    sqlx::query("UPDATE project SET status = 'archived' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(low)
        .execute(&pg.super_pool)
        .await
        .expect("archive project");
    let body = recommend(&pg, &seeded).await;
    assert_eq!(
        find_open(&body, "low_value_duplicate", "project").len(),
        0,
        "{body}"
    );
    assert_eq!(body["open"], 0, "{body}");
    let (status, _, _, _, _, _, _) =
        recommendation_row(&pg.super_pool, seeded.tenant_id, duplicate_uuid).await;
    assert_eq!(status, "dismissed");

    // A new live project with the same shape pairs with `busy`; the archived project and its
    // runs/deliverables are absent from the emitted subjects and evidence.
    let suffix = Uuid::now_v7().simple().to_string();
    let fresh = insert_project(
        &pg.super_pool,
        seeded.tenant_id,
        &format!("FRESH-{suffix}"),
        "Fresh near-zero project",
        None,
        Some("delivery-liveness"),
    )
    .await;
    for (index, kind) in ["api", "docs", "portal"].iter().enumerate() {
        insert_deliverable(
            &pg.super_pool,
            seeded.tenant_id,
            fresh,
            &format!("fresh-{index}"),
            kind,
            "planned",
            json!({}),
        )
        .await;
    }
    let body = recommend(&pg, &seeded).await;
    let duplicates = find_open(&body, "low_value_duplicate", "project");
    assert_eq!(duplicates.len(), 1, "{body}");
    let ids = item_subject_ids(duplicates[0]);
    let mut expected = vec![busy.to_string(), fresh.to_string()];
    expected.sort();
    assert_eq!(
        ids, expected,
        "only the live pair is recommended: {}",
        duplicates[0]
    );
    assert!(
        !ids.contains(&low.to_string()),
        "archived project excluded from subjects"
    );
    for row in duplicates[0]["evidence"]["progress"]
        .as_array()
        .expect("progress")
    {
        if row["project_id"] == busy.to_string() {
            assert_eq!(row["run_count"], 1, "busy's live run counted: {row}");
        }
        if row["project_id"] == fresh.to_string() {
            assert_eq!(row["run_count"], 0, "fresh has no runs: {row}");
        }
    }
}
