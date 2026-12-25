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

use crate::support;

use conveyor_actions::{Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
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
