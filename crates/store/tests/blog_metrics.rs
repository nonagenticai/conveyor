//! B10 (#1722) — the blog programme's governance measures, change control and review record.
//!
//! The measures are read-time aggregates over the ledgers (D37, SPEC_V2 §7.5): this suite seeds
//! real Postgres rows and asserts the derived figures, then proves the read wrote nothing. The
//! research-question rule is pure; the review and waiver writers are store rows.
//!
//! `cargo test -p conveyor-store --test blog_metrics`.

#[path = "support/mod.rs"]
mod support;

use chrono::{Duration, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::blog::{
    ArticleTerms, BundleItem, RqChange, RqEntry, RqError, SpecBundle, SpecBundleChange,
    SpecBundleError, check_rq_change, check_spec_bundle, is_checklist_row,
};
use conveyor_domain::inference::{CacheStatus, Usage};
use conveyor_store::begin_scoped;
use conveyor_store::inference::NewInferenceCall;
use conveyor_store::metrics::{self, BlogMetricsFilter, MeteringLevel};
use conveyor_store::{approval, inference, spine};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

/// The tables a read must not touch. A metric that writes is an opinion, not a read.
const LEDGERS: &[&str] = &[
    "approval",
    "approval_decision",
    "gate_refusal",
    "programme_tranche",
    "programme_tranche_review",
    "run",
    "event",
    "inference_call",
    "tool_call",
    "card",
    "metric_threshold",
    "metric_reconciliation",
];

async fn row_counts(db: &support::TestDb) -> Vec<(String, i64)> {
    let mut out = Vec::with_capacity(LEDGERS.len());
    for table in LEDGERS {
        let count: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
                .fetch_one(&db.super_pool)
                .await
                .unwrap_or_else(|error| panic!("count {table}: {error}"));
        out.push(((*table).to_owned(), count));
    }
    out
}

async fn seeded(db: &support::TestDb, slug: &str) -> (TenantId, support::Seeded) {
    let seed = support::seed_tenant(&db.super_pool, slug).await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("the seed tenant id");
    (tenant, seed)
}

async fn list(
    db: &support::TestDb,
    tenant: Uuid,
    board: Uuid,
    name: &str,
    position: i32,
    kind: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .bind(name)
    .bind(position)
    .bind(kind)
    .fetch_one(&db.super_pool)
    .await
    .unwrap_or_else(|error| panic!("seed list {name}: {error}"))
}

async fn card(
    db: &support::TestDb,
    seed: &support::Seeded,
    list_id: Uuid,
    feature_id: Option<Uuid>,
    created_at: chrono::DateTime<Utc>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO card
             (tenant_id, board_id, list_id, card_type_id, name, position, feature_id, created_at)
         VALUES ($1, $2, $3, $4, 'blog article', 1024, $5, $6) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.board)
    .bind(list_id)
    .bind(seed.card_type)
    .bind(feature_id)
    .bind(created_at)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed card")
}

async fn moved(
    db: &support::TestDb,
    seed: &support::Seeded,
    card_id: Uuid,
    from: Uuid,
    to: Uuid,
    at: chrono::DateTime<Utc>,
) {
    sqlx::query(
        "INSERT INTO event
             (tenant_id, topic, type, aggregate_type, aggregate_id, payload, created_at)
         VALUES ($1, $2, 'card.moved', 'card', $3, $4, $5)",
    )
    .bind(seed.tenant)
    .bind(format!("board:{}", seed.board))
    .bind(card_id)
    .bind(json!({"to_list_id": to.to_string(), "from_list_id": from.to_string()}))
    .bind(at)
    .execute(&db.super_pool)
    .await
    .expect("seed card.moved");
}

async fn run_for(db: &support::TestDb, seed: &support::Seeded, card_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(card_id)
    .bind(seed.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed run")
}

async fn inference_call(db: &support::TestDb, tenant: TenantId, run: Uuid) {
    let usage = Usage {
        prompt_tokens: 10,
        total_tokens: 10,
        ..Usage::default()
    };
    let call = NewInferenceCall {
        action_invocation_id: None,
        trace_id: None,
        correlation_id: None,
        caller_kind: "agent_run",
        run_id: Some(run),
        run_step_id: None,
        conversation_turn_id: None,
        eval_run_id: None,
        prompt_ref: None,
        prompt_version: None,
        prompt_sha256: None,
        call_role: None,
        model: "local-llm",
        served_model: None,
        usage: Some(usage),
        cache_status: CacheStatus::of(Some(&usage)).as_str(),
        usage_unit: None,
        usage_units: None,
        latency_ms: 1,
        outcome: "ok",
    };
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    inference::insert_call_tx(&mut tx, tenant, &call)
        .await
        .expect("insert inference call");
    tx.commit().await.expect("commit");
}

async fn tool_call(db: &support::TestDb, tenant: TenantId, run: Uuid) {
    let toolkit: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner)
         VALUES ($1, 'blog_metrics_test', 1, 'Blog metrics test', 'blog_metrics_test', 'test')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed toolkit");
    let tool: Uuid = sqlx::query_scalar(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, handler_action)
         VALUES ($1, $2, 'call', '{}'::jsonb, 'read', 'tools.probe') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tool");
    sqlx::query(
        "INSERT INTO tool_call
             (tenant_id, run_id, tool_id, tool_key, toolkit_key, toolkit_version,
              input_hash, status, latency_ms, cost)
         VALUES ($1, $2, $3, 'blog_metrics_test.call', 'blog_metrics_test', 1,
                 repeat('a', 64), 'ok', 5, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(run)
    .bind(tool)
    .bind(Decimal::new(2_500, 6))
    .execute(&db.super_pool)
    .await
    .expect("seed tool call");
}

/// A done article card with one run whose inference and tool calls have a price.
async fn a_done_article(
    db: &support::TestDb,
    tenant: TenantId,
    seed: &support::Seeded,
) -> (Uuid, Uuid) {
    let intake = list(db, seed.tenant, seed.board, "Intake", 1, "intake").await;
    let active = list(db, seed.tenant, seed.board, "Active", 2, "active").await;
    let done = list(db, seed.tenant, seed.board, "Done", 3, "done").await;
    let now = Utc::now();
    let article = card(db, seed, intake, None, now - Duration::minutes(120)).await;
    moved(
        db,
        seed,
        article,
        intake,
        active,
        now - Duration::minutes(90),
    )
    .await;
    moved(db, seed, article, active, done, now - Duration::minutes(60)).await;
    let run = run_for(db, seed, article).await;
    inference_call(db, tenant, run).await;
    tool_call(db, tenant, run).await;
    (article, run)
}

/// @verify=B10.1 — every measure is an aggregate over the ledger rows and the read writes none.
#[tokio::test]
async fn metrics_derived_at_read() {
    let db = support::TestDb::fresh().await;
    let (tenant, seed) = seeded(&db, "b10-metrics").await;
    let (article, run) = a_done_article(&db, tenant, &seed).await;

    let before = row_counts(&db).await;
    let now = Utc::now();
    let (since, until) = (now - Duration::hours(2), now + Duration::hours(1));
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let metrics = metrics::blog_metrics_tx(
        &mut tx,
        tenant,
        &BlogMetricsFilter {
            project_id: Some(seed.project),
            programme_id: None,
            tranche_id: None,
        },
        since,
        until,
    )
    .await
    .expect("read the blog measures");
    tx.commit().await.expect("commit");
    let after = row_counts(&db).await;

    // Cycle time is done − first active over the card's own event history.
    let cycle = metrics
        .cycle_time_seconds
        .expect("a done article has a cycle");
    assert!(
        (cycle - 1_800.0).abs() < 60.0,
        "cycle {cycle} is not 30 minutes from the card's moves"
    );
    assert_eq!(metrics.articles_done, 1, "one article reached done");
    assert_eq!(
        metrics.tranche_throughput, 1,
        "throughput is the same done set"
    );
    // Cost is the inference price (10 prompt tokens at 0.14/1M) plus the recorded tool price.
    let cost = metrics
        .cost_usd
        .expect("a project-scoped read prices spend");
    assert!(
        (cost - 0.002_501_4).abs() < 1e-6,
        "cost {cost} is not the inference + tool ledger sum"
    );
    let per_article = metrics
        .cost_per_accepted_article_usd
        .expect("cost over one accepted article");
    assert_eq!(per_article, cost, "one accepted article: cost / 1");
    assert_eq!(
        metrics.rework_by_class.len(),
        0,
        "no rejection names a checklist row in this window"
    );
    // The read touched no ledger: the five figures were computed, not recorded.
    assert_eq!(before, after, "blog.metrics wrote a row");
    // The seeded article card and its run are the only ones in the window.
    let _ = (article, run);
}

/// @verify=B10.2 — a status moves only in the publish PR carrying the article and its evidence.
#[test]
fn rq_status_requires_published_article() {
    let base = vec![RqEntry {
        id: "RQ-1".to_owned(),
        status: "open".to_owned(),
        article: None,
        evidence: Vec::new(),
    }];
    let moved = vec![RqEntry {
        id: "RQ-1".to_owned(),
        status: "answered".to_owned(),
        article: Some("the-article".to_owned()),
        evidence: vec!["B05.1".to_owned()],
    }];
    let change = |publish_pr: bool, published: Vec<&str>, head: Vec<RqEntry>| RqChange {
        register_ref: "d8bb574".to_owned(),
        publish_pr,
        published_articles: published.into_iter().map(str::to_owned).collect(),
        base: base.clone(),
        head,
    };

    assert_eq!(
        check_rq_change(&change(false, vec![], moved.clone())),
        Err(RqError::EditOutsidePublishPr),
        "a register edit outside the publish PR is refused"
    );
    assert_eq!(
        check_rq_change(&change(true, vec![], moved.clone())),
        Err(RqError::StatusChangeWithoutPublishedArticle {
            id: "RQ-1".to_owned(),
            status: "answered".to_owned(),
        }),
        "a status move with no published article is refused"
    );
    // The only accepted path: the publish PR carries the article and the register update.
    check_rq_change(&change(true, vec!["the-article"], moved)).expect("the publish PR is accepted");
    assert_eq!(
        check_rq_change(&RqChange {
            register_ref: String::new(),
            ..change(true, vec!["the-article"], base.clone())
        }),
        Err(RqError::MissingPinnedRef),
        "the register is read at a pinned ref"
    );
    assert!(is_checklist_row("C19") && !is_checklist_row("C20") && !is_checklist_row("C04"));
}

/// @verify=B10.3 — the refusal is a gate_refusal row and the waiver an approval with kind waiver.
#[tokio::test]
async fn waiver_counted_refusal_recorded() {
    let db = support::TestDb::fresh().await;
    let (tenant, seed) = seeded(&db, "b10-waiver").await;
    let before = row_counts(&db).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rejection = approval::record_review_outcome_tx(
        &mut tx,
        tenant,
        &approval::NewReviewOutcome {
            run_id: Some(seed.run),
            card_id: Some(seed.card),
            project_id: Some(seed.project),
            gate: "blog-review",
            status: "rejected",
            meta: json!({
                "kind": "rejection",
                "checklist_row": "C4",
                "reason": "the citation does not resolve to a chapter/page",
                "evidence": [],
            }),
            decided_by: seed.user,
            decided_by_kind: "human",
            note: "C4 fails",
        },
    )
    .await
    .expect("record the refusal");
    let waiver = approval::record_review_outcome_tx(
        &mut tx,
        tenant,
        &approval::NewReviewOutcome {
            run_id: Some(seed.run),
            card_id: Some(seed.card),
            project_id: Some(seed.project),
            gate: "blog-review",
            status: "approved",
            meta: json!({
                "kind": "waiver",
                "waived_rule": "C4",
                "checklist_row": "C4",
                "reason": "owner-approved exception",
                "expires_at": null,
            }),
            decided_by: seed.user,
            decided_by_kind: "human",
            note: "waived",
        },
    )
    .await
    .expect("record the waiver");
    metrics::record_gate_refusal_tx(
        &mut tx,
        tenant,
        "blog-review",
        "review.reject",
        "the citation does not resolve to a chapter/page",
    )
    .await
    .expect("record the gate refusal");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let now = Utc::now();
    let gates = metrics::gate_counts_tx(
        &mut tx,
        tenant,
        now - Duration::hours(1),
        now + Duration::hours(1),
    )
    .await
    .expect("gate counts");
    tx.commit().await.expect("commit");
    let gate = gates
        .iter()
        .find(|gate| gate.gate == "blog-review")
        .expect("the review gate is counted");
    assert_eq!(
        gate.rejected, 1,
        "the refusal is a rejected approval: {gate:?}"
    );
    assert_eq!(
        gate.approved, 1,
        "the waiver is a counted approval: {gate:?}"
    );
    assert_eq!(gate.decided, 2, "both outcomes are decisions: {gate:?}");
    assert_eq!(gate.refused, 1, "the gate_refusal row is read: {gate:?}");

    // Nothing else was edited: the two approvals and the refusal are the only new rows.
    let after = row_counts(&db).await;
    for (table, before_count) in &before {
        let after_count = after
            .iter()
            .find(|(name, _)| name == table)
            .map(|(_, count)| *count)
            .expect("every ledger counted");
        let delta = after_count - before_count;
        match table.as_str() {
            "approval" => assert_eq!(delta, 2, "two decided approval rows"),
            "approval_decision" => assert_eq!(delta, 2, "one decision per outcome"),
            "gate_refusal" => assert_eq!(delta, 1, "one refusal row"),
            _ => assert_eq!(delta, 0, "{table} was edited by the outcome writers"),
        }
    }
    // The waiver is the writer's document, not an edit of any existing gate row.
    let kind: String =
        sqlx::query_scalar("SELECT meta ->> 'kind' FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(waiver.id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the waiver meta");
    assert_eq!(kind, "waiver");
    assert_ne!(rejection.id, waiver.id);
}

/// @verify=B10.4 — rework is grouped by the checklist row the rejection names, stored nowhere.
#[tokio::test]
async fn rework_per_checklist_row() {
    let db = support::TestDb::fresh().await;
    let (tenant, seed) = seeded(&db, "b10-rework").await;
    // A second card and run so the denominator is more than the seeded row.
    let other_card = card(&db, &seed, seed.list, None, Utc::now()).await;
    let second = run_for(&db, &seed, other_card).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    for (run, row) in [(seed.run, "C4"), (second, "C4"), (second, "C7")] {
        approval::record_review_outcome_tx(
            &mut tx,
            tenant,
            &approval::NewReviewOutcome {
                run_id: Some(run),
                card_id: Some(seed.card),
                project_id: Some(seed.project),
                gate: "blog-review",
                status: "rejected",
                meta: json!({"kind": "rejection", "checklist_row": row, "reason": "failed"}),
                decided_by: seed.user,
                decided_by_kind: "human",
                note: "rejected",
            },
        )
        .await
        .expect("record the rejection");
    }
    tx.commit().await.expect("commit");

    let before = row_counts(&db).await;
    let now = Utc::now();
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rows = metrics::rework_by_checklist_row_tx(
        &mut tx,
        tenant,
        Some(seed.project),
        now - Duration::hours(1),
        now + Duration::hours(1),
    )
    .await
    .expect("rework by class");
    tx.commit().await.expect("commit");
    let after = row_counts(&db).await;

    let c4 = rows
        .iter()
        .find(|row| row.checklist_row == "C4")
        .expect("C4 is a class");
    let c7 = rows
        .iter()
        .find(|row| row.checklist_row == "C7")
        .expect("C7 is a class");
    assert_eq!(c4.total, 2, "two runs in the window");
    assert_eq!(c4.rework, 2, "both runs were returned on C4");
    assert_eq!(c7.total, 2);
    assert_eq!(c7.rework, 1, "one run was returned on C7");
    assert_eq!(before, after, "the class rate is not stored");
    let counter: Option<String> = sqlx::query_scalar("SELECT to_regclass('rework_class')::text")
        .fetch_one(&db.super_pool)
        .await
        .expect("probe for a per-class counter table");
    assert!(counter.is_none(), "no per-class counter table exists");
}

/// @verify=B10.5 — one review row records the decision and the roll-up shows throughput beside it.
#[tokio::test]
async fn tranche_review_and_throughput() {
    let db = support::TestDb::fresh().await;
    let (tenant, seed) = seeded(&db, "b10-tranche").await;
    let now = Utc::now();
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number)
         VALUES ($1, $2, 1) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tranche");
    // The four evidence classes the review must cite.
    let baseline: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_baseline
             (tenant_id, programme_id, kind, snapshot, taken_by, approved_by)
         VALUES ($1, $2, 'management', '{}'::jsonb, $3, $3) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.programme)
    .bind(seed.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed baseline");
    let benefit: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference, description, status)
         VALUES ($1, $2, 'B-1', 'A measured benefit', 'active') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed benefit");
    let risk: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item (tenant_id, project_id, kind, title, status)
         VALUES ($1, $2, 'risk', 'A delivery risk', 'open') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed risk");
    let contract: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'delivery_contract', 'g', 'Delivery contract', 'live') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed contract");
    let evidence = json!({
        "baselines": [baseline],
        "benefit_status": [benefit],
        "risk_register": [risk],
        "blueprint_alignment": [contract],
    });

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    spine::review_tranche_tx(
        &mut tx, tenant, tranche, "pause", &evidence, None, seed.user,
    )
    .await
    .expect("record the tranche review");
    tx.commit().await.expect("commit");

    let (decision, recorded): (String, Value) = sqlx::query_as(
        "SELECT decision, evidence FROM programme_tranche_review
          WHERE tenant_id = $1 AND tranche_id = $2",
    )
    .bind(seed.tenant)
    .bind(tranche)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the review row");
    assert_eq!(decision, "pause", "one row records the review decision");
    assert_ne!(recorded, json!({}), "the evidence is non-empty");

    // The card that reaches done is a blog article in the tranche.
    let feature: Uuid = sqlx::query_scalar(
        "INSERT INTO feature (tenant_id, tranche_id, key, name)
         VALUES ($1, $2, 'blog-article', 'Blog article') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(tranche)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed feature");
    let intake = list(&db, seed.tenant, seed.board, "Intake", 4, "intake").await;
    let active = list(&db, seed.tenant, seed.board, "Active", 5, "active").await;
    let done = list(&db, seed.tenant, seed.board, "Done", 6, "done").await;
    let article = card(
        &db,
        &seed,
        intake,
        Some(feature),
        now - Duration::minutes(120),
    )
    .await;
    moved(
        &db,
        &seed,
        article,
        intake,
        active,
        now - Duration::minutes(90),
    )
    .await;
    moved(
        &db,
        &seed,
        article,
        active,
        done,
        now - Duration::minutes(60),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let roll_up = metrics::blog_metrics_tx(
        &mut tx,
        tenant,
        &BlogMetricsFilter {
            project_id: Some(seed.project),
            programme_id: Some(seed.programme),
            tranche_id: Some(tranche),
        },
        now - Duration::hours(2),
        now + Duration::hours(1),
    )
    .await
    .expect("roll up the blog measures");
    tx.commit().await.expect("commit");
    let row = roll_up.tranche.expect("the blog tranche is in the roll-up");
    assert_eq!(row.decision.as_deref(), Some("pause"));
    assert_eq!(
        roll_up.tranche_throughput, 1,
        "throughput beside the review"
    );
    assert_eq!(roll_up.articles_done, 1);
}

/// @verify=B10.7 — the pilot reads the measures as queries; no cadence is authorised.
#[tokio::test]
async fn no_cadence_before_trust() {
    let db = support::TestDb::fresh().await;
    let (tenant, seed) = seeded(&db, "b10-pilot").await;
    let now = Utc::now();
    let before = row_counts(&db).await;
    let filter = BlogMetricsFilter {
        project_id: Some(seed.project),
        programme_id: None,
        tranche_id: None,
    };
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let first = metrics::blog_metrics_tx(
        &mut tx,
        tenant,
        &filter,
        now - Duration::days(90),
        now + Duration::hours(1),
    )
    .await
    .expect("pilot read");
    let second = metrics::blog_metrics_tx(
        &mut tx,
        tenant,
        &filter,
        now - Duration::days(90),
        now + Duration::hours(1),
    )
    .await
    .expect("second pilot read");
    tx.commit().await.expect("commit");
    let after = row_counts(&db).await;

    assert!(
        !first.cadence_allowed,
        "the pilot refuses cadence automation"
    );
    assert!(
        first.articles_done <= 1,
        "small-n: {} articles",
        first.articles_done
    );
    assert!(!second.cadence_allowed);
    assert_eq!(first.articles_done, second.articles_done);
    assert_eq!(
        first.cost_per_accepted_article_usd,
        second.cost_per_accepted_article_usd
    );
    assert_eq!(before, after, "two reads wrote a roll-up");
    // The read is available at every scope the pilot names; only scheduled/automatic roll-up is
    // refused. `cadence_allowed = false` is that refusal until the trust threshold is set.
    let _ = MeteringLevel::Project;
}

/// @verify=B10.6 — the bundle is one version, every item carries a definition, and the corpus is
/// migrated with a rename. Hermetic: the fixture bundle is data in this test, not a Python call.
#[test]
fn spec_bundle_is_versioned_and_defined() {
    fn item(id: &str, definition: &str) -> BundleItem {
        BundleItem {
            id: id.to_owned(),
            definition: definition.to_owned(),
            renamed_from: None,
        }
    }
    let base = SpecBundle {
        version: "1".to_owned(),
        series: vec![item(
            "constraint-first",
            "argues from the governing constraint",
        )],
        audiences: vec![item("practitioners", "people who run the system")],
        topics: vec![item("leases", "how a lease fences a worker")],
        roles: vec![item("author", "writes the article")],
    };
    let article = |series: &str| ArticleTerms {
        slug: "the-article".to_owned(),
        series: Some(series.to_owned()),
        audience: Some("practitioners".to_owned()),
        topics: vec!["leases".to_owned()],
        roles: vec!["author".to_owned()],
    };
    let change = |head: SpecBundle, articles: Vec<ArticleTerms>| SpecBundleChange {
        content_ref: "d8bb574".to_owned(),
        base: Some(base.clone()),
        head,
        articles,
    };

    // The accepted path: a new series with a definition, the one version advances with it, and
    // the corpus cites only terms the head bundle defines.
    let mut head = base.clone();
    head.version = "2".to_owned();
    head.series.push(item(
        "measured-mechanism",
        "argues from a measured mechanism",
    ));
    check_spec_bundle(&change(head.clone(), vec![article("measured-mechanism")]))
        .expect("the migrated corpus is accepted");

    // (a) the bundle must carry a version, and the version must move with the vocabulary.
    let mut unversioned = base.clone();
    unversioned.version = String::new();
    assert_eq!(
        check_spec_bundle(&change(unversioned, vec![])),
        Err(SpecBundleError::MissingVersion)
    );
    let mut same_version = base.clone();
    same_version
        .series
        .push(item("measured-mechanism", "a definition"));
    assert_eq!(
        check_spec_bundle(&change(same_version, vec![])),
        Err(SpecBundleError::VersionNotAdvanced {
            base: "1".to_owned(),
            head: "1".to_owned(),
        })
    );

    // (b) a new value with no definition is refused.
    let mut undefined = head.clone();
    undefined.topics.push(BundleItem {
        id: "unthreaded".to_owned(),
        definition: "  ".to_owned(),
        renamed_from: None,
    });
    assert_eq!(
        check_spec_bundle(&change(undefined, vec![])),
        Err(SpecBundleError::UndefinedTerm {
            kind: "topic",
            term: "unthreaded".to_owned(),
        })
    );

    // (c) a rename refuses every article still citing the old label; migrating the corpus clears
    // it, so no article relies on a rule absent from the pinned bundle.
    let mut renamed = base.clone();
    renamed.version = "2".to_owned();
    renamed.series = vec![BundleItem {
        id: "constraint-first-v2".to_owned(),
        definition: "argues from the governing constraint".to_owned(),
        renamed_from: Some("constraint-first".to_owned()),
    }];
    assert_eq!(
        check_spec_bundle(&change(renamed.clone(), vec![article("constraint-first")])),
        Err(SpecBundleError::ArticleCitesUndefinedTerm {
            slug: "the-article".to_owned(),
            kind: "series",
            term: "constraint-first".to_owned(),
        })
    );
    check_spec_bundle(&change(renamed, vec![article("constraint-first-v2")]))
        .expect("the migrated corpus is accepted");
    assert_eq!(
        check_spec_bundle(&SpecBundleChange {
            content_ref: String::new(),
            ..change(base.clone(), vec![])
        }),
        Err(SpecBundleError::MissingContentRef)
    );
}
