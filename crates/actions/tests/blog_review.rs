//! B06 (#1718) — a failed review is recorded as a rejection the B10 measure counts.
//!
//! The review rung's editor verdict is the only place B06 knows *which* checklist row failed. This
//! integration test drives the real `blog.review_certify` action against a real run row (started by
//! `blog.start`, so the card/run/approval are genuine rows) and asserts the rejection lands in
//! `approval.meta.checklist_row`, where B10's `rework_by_checklist_row_tx` reads it. There is one
//! ledger: the rejection is the same `review.reject` approval row every other gate writes.

use crate::support;

use crate::blog_claim;

use chrono::{Duration, Utc};
use conveyor_actions::{ActionError, InvokeOutcome, InvokeRequest, invoke_with_build, registry};
use conveyor_auth::Role;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const ROW: &str = "B-042";
const SLUG: &str = "rework-is-the-only-measure-that-matters";
const TAXONOMY: &str = r#"{
  "beats": {
    "order": ["claim", "classical", "transfer", "mechanism", "evidence", "frontier", "action"],
    "labels": {
      "claim": "The claim",
      "classical": "What the classical account says",
      "transfer": "What transfers, and what does not",
      "mechanism": "What conveyor actually does",
      "evidence": "The evidence",
      "frontier": "What is still unproven",
      "action": "What you can do next"
    }
  },
  "series": {"research": {"words": [1000, 1800]}},
  "audience": {"leader": {}, "consultant": {}, "technical": {}},
  "evidence": {"hypothesis": {}, "demonstrated": {}, "measured": {}},
  "stance": {"supports": {}, "complicates": {}, "refutes": {}, "context": {}},
  "relevance": {"primary": {}, "secondary": {}, "context": {}},
  "topics": {"throughput": {}}
}"#;

/// The dossier bytes a certified pass records: the review row derives its content-addressed id
/// and sha256 from these exact bytes (R09.7).
const CERTIFIED_DOSSIER: &str = r#"
[meta]
slug = "rework-is-the-only-measure-that-matters"
title = "Rework is the only measure that matters"
"#;

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: blog_claim::BlogStub,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
    store::process_seed::apply_all(&pg.owner, seeded.tenant)
        .await
        .expect("the blog_article processes publish");
    let stub = blog_claim::BlogStub::start().await;
    stub.set_taxonomy(TAXONOMY);
    Fixture { pg, seeded, stub }
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        credential_alias: None,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn call(fixture: &Fixture, action: &str, input: Value) -> Result<InvokeOutcome, ActionError> {
    invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        request(fixture.seeded.user_id, action, input),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
}

/// The invocation a workflow action node makes: a nil service actor under the engine's
/// `Authority::Internal` (`crates/actions/src/workflow/node.rs`).
async fn service_call(
    fixture: &Fixture,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        InvokeRequest {
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: Uuid::nil(),
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Internal,
            credential_alias: None,
            request_id: Some(format!("rid-svc-{action}")),
            trace_id: Some(format!("trace-svc-{action}")),
            depth: 1,
            app_key: "conveyor-test".to_owned(),
            usage: None::<conveyor_actions::UsageContext>,
        },
        Default::default(),
        fixture.stub.sources(),
    )
    .await
}

/// The B06→B10 seam (not a B06 scenario binding): the editor's failing row is recorded as a
/// counted rework rejection, not a second ledger, and a FAIL from the workflow's nil service
/// actor resolves its decider to the article project's owner. B06.3's own scenario (the fixer's
/// scope) binds in `crates/blog/tests/acceptance.rs::b06_3`; B06.8's binding is
/// `crates/workflow/tests/blog_review.rs`. This test carries no `@verify=B06` tag, so every B06
/// scenario id resolves to exactly one file.
/// @verify=contentwp2.8 — blog review convergence and certification stay unchanged beside the
/// content core.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn b06_3_failed_review_is_counted_as_rework() {
    // The editor's three judgement rows map to their BLOG-SPEC §13 checklist ids.
    assert_eq!(conveyor_blog::Row::Transfer.checklist_row(), "C3");
    assert_eq!(conveyor_blog::Row::Evidence.checklist_row(), "C6");
    assert_eq!(conveyor_blog::Row::FirstFortyWords.checklist_row(), "C12");

    let fixture = fixture().await;
    fixture
        .stub
        .set_backlog(blog_claim::backlog(&[blog_claim::backlog_row(
            ROW,
            SLUG,
            "research",
            "`goldratt-goal`",
            "RQ-1",
            "open",
        )]));

    // A real article run: the authoring run is the one the review returns for rework.
    let started = call(
        &fixture,
        "blog.start",
        json!({
            "backlog_row": ROW,
            "slug": SLUG,
            "series": "research",
            "brief": {
                "claim": "Rework on a card predicts its lead time better than utilisation.",
                "rqs": ["RQ-1:supports"],
                "sources": ["goldratt-goal"],
                "artefacts": ["conveyor/pull/1"],
                "audience": "leader",
                "word_target": 1500
            },
            "claim_batches": 1
        }),
    )
    .await
    .expect("the row starts");
    assert_eq!(started.status, 201, "{}", started.body);
    let started = &started.body["output"];
    let run_id = Uuid::parse_str(started["run_id"].as_str().expect("run id")).expect("run uuid");
    let project_id =
        Uuid::parse_str(started["project_id"].as_str().expect("project id")).expect("project uuid");

    // A fresh editor fails row 3 (the transfer boundary) with the sentence it judged. The
    // review runs as the workflow's nil service actor, exactly as the engine invokes the node.
    let certified = service_call(
        &fixture,
        "blog.review_certify",
        json!({
            "writer_run": run_id.to_string(),
            "verifier_run": Uuid::now_v7().to_string(),
            "verdict": {
                "row": "transfer",
                "verdict": "fail",
                "quote": "the transfer section maps the framework but never states what does not transfer",
                "reason": "the transfer boundary is missing"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1}
        }),
    )
    .await
    .expect("the nil service actor's FAIL verdict is recorded, not a 500");
    assert_eq!(
        certified.body["output"]["accepted"].as_bool(),
        Some(false),
        "{}",
        certified.body
    );
    assert_eq!(
        certified.body["output"]["publication_state"], "fail",
        "{}",
        certified.body
    );

    // The rejection is an approval row carrying the failed checklist row.
    let (status, checklist_row, kind): (String, String, String) = sqlx::query_as(
        "SELECT status, meta ->> 'checklist_row', meta ->> 'kind'
           FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND gate = 'blog.review'
          ORDER BY created_at DESC
          LIMIT 1",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the recorded rejection");
    assert_eq!(status, "rejected", "the review was a rejection");
    assert_eq!(
        checklist_row, "C3",
        "the failed row is recorded, not inferred"
    );
    assert_eq!(kind, "rejection", "it is the review.reject ledger row");

    // The nil service actor is not an `app_user`, so the decider resolves to the article
    // project's owner (the person who commissioned the run). A nil decider would fail the
    // `approval_decision` insert (a 500); deleting `resolve_review_decider_tx` fails here.
    let owner: Option<Uuid> =
        sqlx::query_scalar("SELECT owner_user_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(project_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the article project row");
    let owner = owner.expect("the article project names an owner");
    assert_ne!(owner, Uuid::nil(), "the project's owner is a real app_user");
    let decided_by: Uuid = sqlx::query_scalar(
        "SELECT d.approver_id
           FROM approval a
           JOIN approval_decision d
             ON d.tenant_id = a.tenant_id AND d.approval_id = a.id
          WHERE a.tenant_id = $1 AND a.run_id = $2 AND a.gate = 'blog.review'
          ORDER BY a.created_at DESC
          LIMIT 1",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the recorded decision");
    assert_eq!(
        decided_by, owner,
        "the nil service actor's rejection is decided by the project owner"
    );
    assert_ne!(
        decided_by,
        Uuid::nil(),
        "the decider is never the nil service actor"
    );

    // B10's read sees it: one run returned under C3 in the window, nothing else classed.
    let now = Utc::now();
    let mut tx = store::begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the read");
    let rows = store::metrics::rework_by_checklist_row_tx(
        &mut tx,
        fixture.seeded.tenant,
        Some(project_id),
        now - Duration::hours(1),
        now + Duration::hours(1),
    )
    .await
    .expect("rework by checklist row");
    tx.commit().await.expect("commit the read");
    let c3 = rows
        .iter()
        .find(|row| row.checklist_row == "C3")
        .expect("C3 is a class: the rejection is counted");
    assert_eq!(c3.total, 1, "the article run is the denominator");
    assert_eq!(c3.rework, 1, "the failed run is the numerator under C3");
    assert!(
        rows.iter().all(|row| row.checklist_row == "C3"),
        "only the failed row is classed: {rows:?}"
    );

    // A PASS verdict writes no rejection: the ledger did not grow a second class.
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
        .bind(fixture.seeded.tenant_id)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("count the approvals");
    let passed = call(
        &fixture,
        "blog.review_certify",
        json!({
            "writer_run": run_id.to_string(),
            "verifier_run": Uuid::now_v7().to_string(),
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "the transfer section now states what does not transfer",
                "reason": "the boundary is named"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "dossier_toml": CERTIFIED_DOSSIER
        }),
    )
    .await
    .expect("the PASS verdict is recorded");
    assert_eq!(
        passed.body["output"]["accepted"].as_bool(),
        Some(true),
        "{}",
        passed.body
    );
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
        .bind(fixture.seeded.tenant_id)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("count the approvals");
    assert_eq!(after, before, "a PASS writes no rejection");

    // An absent convergence cannot bypass the fact gate — a PASS verdict without one is refused
    // through the same review.reject path (row C5), never certified.
    let missing = call(
        &fixture,
        "blog.review_certify",
        json!({
            "writer_run": run_id.to_string(),
            "verifier_run": Uuid::now_v7().to_string(),
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "the transfer section now states what does not transfer",
                "reason": "the boundary is named"
            }
        }),
    )
    .await
    .expect("an absent convergence is a recorded rejection, not a 500");
    assert_eq!(
        missing.body["output"]["accepted"].as_bool(),
        Some(false),
        "{}",
        missing.body
    );
    let (absent_row, absent_status): (String, String) = sqlx::query_as(
        "SELECT meta ->> 'checklist_row', status
           FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND gate = 'blog.review'
          ORDER BY created_at DESC
          LIMIT 1",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the absent-convergence rejection");
    assert_eq!(absent_status, "rejected");
    assert_eq!(absent_row, "C5", "the fact gate owns the refusal");
}

/// `blog.split_refuse` is a real action, not only a graph topology: invoked through the action
/// harness it returns a typed 422 with the named code, so the engine records `Failed` rather than
/// `Succeeded` when the false branch reaches it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn split_refuse_returns_the_named_typed_error() {
    let fixture = fixture().await;

    // The default (absent code) is the authoring plan's split.
    let needs_split = call(
        &fixture,
        "blog.split_refuse",
        json!({"kind": "missing_slice", "sentences": ["a sentence with no slice"]}),
    )
    .await
    .expect_err("blog.split_refuse never succeeds");
    assert_eq!(needs_split.status, 422, "{needs_split:?}");
    assert_eq!(needs_split.code, "needs_split", "{needs_split:?}");

    // The merge guard's false branch names `merge_disqualified` and carries its result as detail.
    let merge = call(
        &fixture,
        "blog.split_refuse",
        json!({"code": "merge_disqualified", "detail": {"ok": false, "reasons": ["boundary_missing"]}}),
    )
    .await
    .expect_err("a merge refusal never succeeds");
    assert_eq!(merge.status, 422, "{merge:?}");
    assert_eq!(merge.code, "merge_disqualified", "{merge:?}");
}

/// `blog.review_target`: the structural beat comes from the actual failure (a failed convergence
/// sentence, the editor's row, or a beat-naming check rule) with its minimal per-beat slice; an
/// unverifiable verdict, an underivable finding or a missing/whole-dossier slice refuses typed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_target_derives_the_failing_beat_and_minimal_slice() {
    let fixture = fixture().await;

    async fn slice_doc(fixture: &Fixture, beat: &str, body: &str) -> String {
        let created = call(
            fixture,
            "documents.compose",
            json!({
                "title": format!("slice {beat}"),
                "body": body,
            }),
        )
        .await
        .expect("the slice document is stored");
        assert_eq!(created.status, 201, "{}", created.body);
        created.body["output"]["id"]
            .as_str()
            .expect("document id")
            .to_owned()
    }

    let evidence_body =
        "[meta]\nslug = \"target\"\ntitle = \"slice evidence\"\n\n[[source]]\nid = \"s\"\n";
    let frontier_body =
        "[meta]\nslug = \"target\"\ntitle = \"slice frontier\"\n\n[[source]]\nid = \"s\"\n";
    let claim_body =
        "[meta]\nslug = \"target\"\ntitle = \"slice claim\"\n\n[[source]]\nid = \"s\"\n";
    let evidence_id = slice_doc(&fixture, "evidence", evidence_body).await;
    let frontier_id = slice_doc(&fixture, "frontier", frontier_body).await;
    let claim_id = slice_doc(&fixture, "claim", claim_body).await;

    let mut beats = std::collections::BTreeMap::new();
    beats.insert("claim".to_owned(), "The claim sentence.".to_owned());
    beats.insert("transfer".to_owned(), "The transfer sentence.".to_owned());
    beats.insert(
        "evidence".to_owned(),
        "The measurement sentence.".to_owned(),
    );
    beats.insert(
        "frontier".to_owned(),
        "A shallower queue that still saturates would prove this wrong.".to_owned(),
    );
    let sections = conveyor_blog::ArticleSections {
        order: vec![
            "claim".to_owned(),
            "transfer".to_owned(),
            "evidence".to_owned(),
            "frontier".to_owned(),
        ],
        beats,
    };
    let mut beat_slices = std::collections::BTreeMap::new();
    beat_slices.insert("evidence".to_owned(), evidence_id);
    beat_slices.insert("frontier".to_owned(), frontier_id);
    beat_slices.insert("claim".to_owned(), claim_id);

    // (1) An editor FAIL on row 6 derives the evidence beat and its slice.
    let target = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "fail",
                "quote": "The measurement sentence.",
                "reason": "row 6 is unmet"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": {"slug": "target", "ok": true, "findings": [], "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}},
            "sections": sections.clone(),
            "beat_slices": beat_slices.clone(),
            "dossier_toml": "[meta]\nslug = \"target\"\ntitle = \"whole dossier\"\n"
        }),
    )
    .await
    .expect("the target derives");
    assert_eq!(target.status, 200, "{}", target.body);
    assert_eq!(target.body["output"]["beat"], json!("evidence"));
    assert_eq!(target.body["output"]["source"], json!("editor_row"));
    assert_eq!(target.body["output"]["dossier_slice"], json!(evidence_body));

    // (2) Row 12 (the first 40 words) resolves to the frozen claim beat, which a fixer may never
    // rewrite: review fails fast with frozen_claim_immutable instead of targeting `claim`.
    let target_claim = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "first_forty_words",
                "verdict": "fail",
                "quote": "The claim sentence.",
                "reason": "row 12 is unmet"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": {"slug": "target", "ok": true, "findings": [], "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}},
            "sections": sections.clone(),
            "beat_slices": beat_slices.clone(),
            "dossier_toml": null
        }),
    )
    .await
    .expect_err("row 12 may not target the frozen claim beat");
    assert_eq!(target_claim.status, 422, "{target_claim:?}");
    assert_eq!(
        target_claim.code, "frozen_claim_immutable",
        "{target_claim:?}"
    );
    assert!(
        target_claim.detail.contains("The claim sentence."),
        "the refusal names the frozen claim: {}",
        target_claim.detail
    );

    // (3) A failed convergence sentence locates the beat that carries it (frontier here).
    let target_convergence = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "The claim sentence.",
                "reason": "pass"
            },
            "convergence": {
                "ok": false,
                "failing": [{
                    "sentence": "A shallower queue that still saturates would prove this wrong.",
                    "reason": "no dated artefact"
                }],
                "resolved": 3
            },
            "check": {"slug": "target", "ok": true, "findings": [], "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}},
            "sections": sections.clone(),
            "beat_slices": beat_slices.clone(),
            "dossier_toml": null
        }),
    )
    .await
    .expect("convergence derives the frontier beat");
    assert_eq!(target_convergence.body["output"]["beat"], json!("frontier"));
    assert_eq!(
        target_convergence.body["output"]["source"],
        json!("convergence")
    );
    assert_eq!(
        target_convergence.body["output"]["dossier_slice"],
        json!(frontier_body)
    );
    assert_eq!(
        target_convergence.body["output"]["evidence"],
        json!("A shallower queue that still saturates would prove this wrong.")
    );
    assert_eq!(
        target_convergence.body["output"]["reason"],
        json!("no dated artefact"),
        "the target carries the verifier's reason to the fixer"
    );
    assert_eq!(
        target_convergence.body["output"]["beat_text"],
        json!("A shallower queue that still saturates would prove this wrong."),
        "the target carries the current failing beat text"
    );
    assert_eq!(target.body["output"]["reason"], json!("row 6 is unmet"));

    // (4) Unverifiable fails closed.
    let unverifiable = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "transfer",
                "verdict": "unverifiable",
                "quote": "The transfer sentence.",
                "reason": "cannot tell"
            },
            "sections": sections.clone(),
            "beat_slices": beat_slices.clone()
        }),
    )
    .await
    .expect_err("unverifiable refuses");
    assert_eq!(unverifiable.status, 422, "{unverifiable:?}");
    assert_eq!(unverifiable.code, "review_unverifiable", "{unverifiable:?}");

    // (5) A check rule naming no single beat fails closed.
    let underivable = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "The transfer sentence.",
                "reason": "pass"
            },
            "check": {
                "slug": "target",
                "ok": false,
                "findings": [{
                    "rule": "title.range",
                    "level": "error",
                    "slug": "target",
                    "message": "title is too short"
                }],
                "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}
            },
            "sections": sections.clone(),
            "beat_slices": beat_slices.clone()
        }),
    )
    .await
    .expect_err("an unmappable finding refuses");
    assert_eq!(underivable.status, 422, "{underivable:?}");
    assert_eq!(
        underivable.code, "review_target_underivable",
        "{underivable:?}"
    );

    // (6) A missing core beat slice fails closed rather than handing over the whole dossier.
    // The fixture supplies no `transfer` slice; an editor row 3 failure on the transfer beat is
    // a mandatory-beat target, so it must refuse.
    let slice_missing = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "transfer",
                "verdict": "fail",
                "quote": "The transfer sentence.",
                "reason": "row 3 is unmet"
            },
            "sections": sections.clone(),
            "beat_slices": beat_slices.clone()
        }),
    )
    .await
    .expect_err("a missing core slice refuses");
    assert_eq!(
        slice_missing.code, "review_slice_missing",
        "{slice_missing:?}"
    );

    // (7) A slice equal to the whole dossier is refused.
    let whole = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "fail",
                "quote": "The measurement sentence.",
                "reason": "row 6 is unmet"
            },
            "sections": sections.clone(),
            "beat_slices": beat_slices.clone(),
            "dossier_toml": evidence_body
        }),
    )
    .await
    .expect_err("a whole-dossier slice refuses");
    assert_eq!(whole.code, "review_slice_whole_dossier", "{whole:?}");
}

/// `@verify=B023TGT.1` — a `sources.external_uncited` check finding names its article section in
/// the message; `blog.review_target` routes the fixer to that beat (`classical` or `evidence`)
/// instead of refusing `review_target_underivable`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_target_maps_external_uncited_to_its_section_beat() {
    let fixture = fixture().await;
    let mut beat_slices = std::collections::BTreeMap::new();
    for beat in ["classical", "evidence"] {
        let created = call(
            &fixture,
            "documents.compose",
            json!({
                "title": format!("slice {beat}"),
                "body": format!("[meta]\nslug = \"target\"\ntitle = \"slice {beat}\"\n"),
            }),
        )
        .await
        .expect("the slice document is stored");
        assert_eq!(created.status, 201, "{}", created.body);
        beat_slices.insert(
            beat.to_owned(),
            created.body["output"]["id"]
                .as_str()
                .expect("document id")
                .to_owned(),
        );
    }
    let sections = conveyor_blog::ArticleSections {
        order: vec!["classical".to_owned(), "evidence".to_owned()],
        beats: std::collections::BTreeMap::from([
            (
                "classical".to_owned(),
                "The classical account makes an uncited assertion.".to_owned(),
            ),
            (
                "evidence".to_owned(),
                "The evidence sentence makes another uncited assertion.".to_owned(),
            ),
        ]),
    };
    let editor_pass = json!({
        "row": "evidence",
        "verdict": "pass",
        "quote": "The evidence sentence makes another uncited assertion.",
        "reason": "pass"
    });
    for (section, sentence) in [
        (
            "classical",
            "The classical account makes an uncited assertion.",
        ),
        (
            "evidence",
            "The evidence sentence makes another uncited assertion.",
        ),
    ] {
        let target = call(
            &fixture,
            "blog.review_target",
            json!({
                "verdict": editor_pass.clone(),
                "convergence": {"ok": true, "failing": [], "resolved": 1},
                "check": {
                    "slug": "target",
                    "ok": false,
                    "findings": [{
                        "rule": "sources.external_uncited",
                        "level": "error",
                        "slug": "target",
                        "message": format!("blog/target.html: section '{section}' makes an external assertion without a citation to a dossier source claim: {sentence}")
                    }],
                    "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}
                },
                "sections": sections.clone(),
                "beat_slices": beat_slices.clone()
            }),
        )
        .await
        .unwrap_or_else(|error| {
            panic!("sources.external_uncited for section {section} must derive: {} — {}", error.code, error.detail)
        });
        assert_eq!(target.status, 200, "{}", target.body);
        assert_eq!(
            target.body["output"]["beat"],
            json!(section),
            "the finding's section is the fixer target: {}",
            target.body
        );
        assert_eq!(target.body["output"]["source"], json!("check_finding"));
    }
}

/// `@verify=BRC.2` — a clean check and passing editor never pass the re-check while the re-run
/// fact-verification convergence still fails a sentence; the loop names the sentence and reason
/// and reaches its terminal decision after three attempts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recheck_fails_on_non_ok_convergence() {
    let fixture = fixture().await;
    let check = json!({
        "slug": "target",
        "ok": true,
        "findings": [],
        "evidence": {
            "words": 10,
            "sections": [],
            "first_40_words": "The mechanism is visible.",
            "beats_present": [],
            "claim": "a claim",
            "generated": false
        }
    });
    let editor_pass = json!({
        "row": "transfer",
        "verdict": "pass",
        "quote": "The analogy does not transfer past local speed.",
        "reason": "the boundary is named"
    });
    let failed_sentence = "The mechanism operates in two layers.";
    let failed_reason = "no candidate artefact supports a two-layer mechanism";
    let convergence_fail = json!({
        "ok": false,
        "failing": [{"sentence": failed_sentence, "reason": failed_reason}],
        "resolved": 26
    });

    let first = call(
        &fixture,
        "blog.review_recheck",
        json!({
            "state": {},
            "check": check,
            "verdict": editor_pass,
            "convergence": convergence_fail
        }),
    )
    .await
    .expect("a failed convergence is a recorded attempt, not an action error");
    assert_eq!(first.status, 200, "{}", first.body);
    let first_output = &first.body["output"];
    assert_eq!(first_output["decision"], json!("Recheck"), "{first_output}");
    assert_eq!(first_output["state"]["attempts"], json!(1));
    assert_eq!(
        first_output["state"]["last"],
        json!("fail"),
        "a failed fact gate is recorded as a failing verdict: {first_output}"
    );
    let finding = first_output["state"]["last_finding"]
        .as_str()
        .expect("the state carries the last failure detail");
    assert!(
        finding.contains(failed_sentence) && finding.contains(failed_reason),
        "the failing sentence and reason are named: {finding}"
    );

    let second = call(
        &fixture,
        "blog.review_recheck",
        json!({
            "state": first_output["state"].clone(),
            "check": check,
            "verdict": editor_pass,
            "convergence": convergence_fail
        }),
    )
    .await
    .expect("the second attempt records");
    assert_eq!(second.body["output"]["decision"], json!("Recheck"));
    assert_eq!(second.body["output"]["state"]["attempts"], json!(2));

    let third = call(
        &fixture,
        "blog.review_recheck",
        json!({
            "state": second.body["output"]["state"].clone(),
            "check": check,
            "verdict": editor_pass,
            "convergence": convergence_fail
        }),
    )
    .await
    .expect("the third attempt records");
    let terminal = &third.body["output"]["decision"]["Terminal"];
    assert_eq!(terminal["attempts"], json!(3), "{terminal}");
    assert_eq!(terminal["last_verdict"], json!("fail"), "{terminal}");
    let terminal_finding = terminal["finding"].as_str().expect("terminal finding");
    assert!(
        terminal_finding.contains(failed_sentence) && terminal_finding.contains(failed_reason),
        "the terminal finding names the failed sentence and reason: {terminal_finding}"
    );

    // A check+verdict without the re-run convergence is refused rather than passing.
    let missing_convergence = call(
        &fixture,
        "blog.review_recheck",
        json!({
            "state": {},
            "check": check,
            "verdict": editor_pass
        }),
    )
    .await
    .expect_err("a re-check cannot bypass the fact gate by omitting convergence");
    assert_eq!(missing_convergence.status, 422, "{missing_convergence:?}");
    assert_eq!(
        missing_convergence.code, "convergence_required",
        "{missing_convergence:?}"
    );

    // A passing convergence with a clean check and passing editor still passes.
    let passed = call(
        &fixture,
        "blog.review_recheck",
        json!({
            "state": {},
            "check": check,
            "verdict": editor_pass,
            "convergence": {"ok": true, "failing": [], "resolved": 27}
        }),
    )
    .await
    .expect("a passing convergence passes the attempt");
    assert_eq!(passed.body["output"]["decision"], json!("Passed"));
    assert_eq!(passed.body["output"]["state"]["passed"], json!(true));
}

/// `@verify=B023RL.2` — a sparse research hand-off omitting optional `evidence`/`action` slices
/// never hands the fixer an empty slice: `blog.review_target` derives a non-empty minimal slice
/// from the run's `dossier_toml`, refuses `review_slice_missing` when no dossier is available, a
/// present optional slice is still loaded normally, and a missing core beat still refuses so
/// factual review of mandatory beats is preserved.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_target_derives_non_empty_slice_for_sparse_optional_beats() {
    let fixture = fixture().await;

    async fn slice_doc(fixture: &Fixture, beat: &str, body: &str) -> String {
        let created = call(
            fixture,
            "documents.compose",
            json!({
                "title": format!("slice {beat}"),
                "body": body,
            }),
        )
        .await
        .expect("the slice document is stored");
        assert_eq!(created.status, 201, "{}", created.body);
        created.body["output"]["id"]
            .as_str()
            .expect("document id")
            .to_owned()
    }

    let classical_body =
        "[meta]\nslug = \"sparse\"\ntitle = \"slice classical\"\n\n[[source]]\nid = \"s\"\n";
    let claim_body =
        "[meta]\nslug = \"sparse\"\ntitle = \"slice claim\"\n\n[[source]]\nid = \"s\"\n";
    let classical_id = slice_doc(&fixture, "classical", classical_body).await;
    let claim_id = slice_doc(&fixture, "claim", claim_body).await;

    let mut beats = std::collections::BTreeMap::new();
    beats.insert("claim".to_owned(), "The claim sentence.".to_owned());
    beats.insert(
        "classical".to_owned(),
        "The classical account treats throughput as local speed.".to_owned(),
    );
    beats.insert(
        "transfer".to_owned(),
        "The analogy does not transfer past local speed.".to_owned(),
    );
    beats.insert(
        "mechanism".to_owned(),
        "The queue bounds the work in flight.".to_owned(),
    );
    beats.insert(
        "evidence".to_owned(),
        "The measurement holds for the queue.".to_owned(),
    );
    beats.insert(
        "frontier".to_owned(),
        "A shallower queue would falsify the claim.".to_owned(),
    );
    beats.insert(
        "action".to_owned(),
        "Measure the queue, not the station.".to_owned(),
    );
    let sections = conveyor_blog::ArticleSections {
        order: vec![
            "claim".to_owned(),
            "classical".to_owned(),
            "transfer".to_owned(),
            "mechanism".to_owned(),
            "evidence".to_owned(),
            "frontier".to_owned(),
            "action".to_owned(),
        ],
        beats,
    };
    // The live sparse hand-off shape: core beats + classical, omitting optional evidence and
    // action slices.
    let mut sparse = std::collections::BTreeMap::new();
    for (beat, id) in [
        ("claim", claim_id),
        ("classical", classical_id),
        ("transfer", "slice-transfer".to_owned()),
        ("mechanism", "slice-mechanism".to_owned()),
        ("frontier", "slice-frontier".to_owned()),
    ] {
        sparse.insert(beat.to_owned(), id);
    }
    let check = json!({
        "slug": "sparse",
        "ok": true,
        "findings": [],
        "evidence": {"words": 10, "sections": [], "first_40_words": "The claim sentence.", "beats_present": [], "claim": "a claim", "generated": false}
    });

    // Row 6 (evidence) fails on the sparse hand-off: the absent optional slice is derived from
    // the run's dossier_toml and is never empty.
    let dossier = "[meta]\nslug = \"sparse\"\ntitle = \"sparse dossier\"\n\n[[source]]\nid = \"s\"\n\n[[source.claim]]\ntext = \"The measurement holds for the queue.\"\nchapters = \"ch. 1\"\nstable_id = \"c000000000001\"\n\n[[source.claim]]\ntext = \"A second claim supports the queue.\"\nchapters = \"ch. 2\"\nstable_id = \"c000000000002\"\n";
    let evidence_target = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "fail",
                "quote": "The measurement holds for the queue.",
                "reason": "row 6 is unmet"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": check,
            "sections": sections.clone(),
            "beat_slices": sparse.clone(),
            "dossier_toml": dossier
        }),
    )
    .await
    .expect("an absent optional evidence slice derives from the dossier");
    assert_eq!(evidence_target.status, 200, "{}", evidence_target.body);
    let output = &evidence_target.body["output"];
    assert_eq!(output["beat"], json!("evidence"));
    assert!(
        output["dossier_slice"]
            .as_str()
            .is_some_and(|slice| slice.contains("The measurement holds for the queue.")),
        "the derived evidence slice is non-empty and carries a claim: {output}"
    );
    assert_eq!(output["slice_document_id"], json!(""));
    assert_eq!(
        output["beat_text"],
        json!("The measurement holds for the queue.")
    );

    // A convergence failure in the optional action beat also gets a non-empty derived slice.
    let action_target = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "The analogy does not transfer past local speed.",
                "reason": "pass"
            },
            "convergence": {
                "ok": false,
                "failing": [{
                    "sentence": "Measure the queue, not the station.",
                    "reason": "no dated artefact"
                }],
                "resolved": 2
            },
            "check": check,
            "sections": sections.clone(),
            "beat_slices": sparse.clone(),
            "dossier_toml": dossier
        }),
    )
    .await
    .expect("an absent optional action slice derives from the dossier");
    assert_eq!(action_target.status, 200, "{}", action_target.body);
    assert_eq!(action_target.body["output"]["beat"], json!("action"));
    assert!(
        action_target.body["output"]["dossier_slice"]
            .as_str()
            .is_some_and(|slice| slice.contains("The measurement holds for the queue.")),
        "the derived action slice is non-empty and carries a claim: {}",
        action_target.body
    );
    assert_eq!(action_target.body["output"]["slice_document_id"], json!(""));
    assert_eq!(
        action_target.body["output"]["beat_text"],
        json!("Measure the queue, not the station.")
    );
    assert_eq!(
        action_target.body["output"]["evidence"],
        json!("Measure the queue, not the station.")
    );

    // Without a dossier_toml there is no slice to derive: the target refuses rather than handing
    // the fixer an empty slice.
    let no_dossier = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "fail",
                "quote": "The measurement holds for the queue.",
                "reason": "row 6 is unmet"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": check,
            "sections": sections.clone(),
            "beat_slices": sparse.clone()
        }),
    )
    .await
    .expect_err("an absent optional slice with no dossier is refused");
    assert_eq!(no_dossier.status, 422, "{no_dossier:?}");
    assert_eq!(no_dossier.code, "review_slice_missing", "{no_dossier:?}");

    // A present optional slice (classical) is still loaded and whole-dossier-checked.
    let classical_target = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "The analogy does not transfer past local speed.",
                "reason": "pass"
            },
            "convergence": {
                "ok": false,
                "failing": [{
                    "sentence": "The classical account treats throughput as local speed.",
                    "reason": "no dated artefact"
                }],
                "resolved": 2
            },
            "check": check,
            "sections": sections.clone(),
            "beat_slices": sparse.clone(),
            "dossier_toml": dossier
        }),
    )
    .await
    .expect("a present optional slice is loaded normally");
    assert_eq!(classical_target.status, 200, "{}", classical_target.body);
    assert_eq!(
        classical_target.body["output"]["dossier_slice"],
        json!(classical_body)
    );
    assert!(
        !classical_target.body["output"]["slice_document_id"]
            .as_str()
            .expect("slice id")
            .is_empty()
    );

    // A missing core beat slice still refuses: factual review of mandatory beats is preserved.
    let mut no_core = sparse.clone();
    no_core.remove("frontier");
    let missing_core = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "The analogy does not transfer past local speed.",
                "reason": "pass"
            },
            "convergence": {
                "ok": false,
                "failing": [{
                    "sentence": "A shallower queue would falsify the claim.",
                    "reason": "no dated artefact"
                }],
                "resolved": 2
            },
            "check": check,
            "sections": sections.clone(),
            "beat_slices": no_core
        }),
    )
    .await
    .expect_err("a missing core beat slice refuses");
    assert_eq!(missing_core.status, 422, "{missing_core:?}");
    assert_eq!(
        missing_core.code, "review_slice_missing",
        "{missing_core:?}"
    );
}

/// The editor's status/date and process-leak rows carry their checklist ids, and
/// `blog.review_target` locates the quoted leak sentence in the beat that actually carries it
/// (supporting evidence for B023INT.5; the contract-binding test is in conveyor-workflow).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_rows_include_status_and_process_leak() {
    assert_eq!(conveyor_blog::Row::StatusFidelity.checklist_row(), "C5");
    assert_eq!(conveyor_blog::Row::ProcessLeak.checklist_row(), "C32");

    let fixture = fixture().await;
    let mechanism_slice_body =
        "[meta]\nslug = \"integrity\"\ntitle = \"slice mechanism\"\n\n[[source]]\nid = \"s\"\n";
    let created = call(
        &fixture,
        "documents.compose",
        json!({"title": "slice mechanism", "body": mechanism_slice_body}),
    )
    .await
    .expect("the slice document is stored");
    let mechanism_slice = created.body["output"]["id"]
        .as_str()
        .expect("document id")
        .to_owned();

    let mut beats = std::collections::BTreeMap::new();
    beats.insert(
        "claim".to_owned(),
        "Conveyor makes work visible.".to_owned(),
    );
    beats.insert(
        "mechanism".to_owned(),
        "The mechanism works as designed. The open question remains unverified due to document truncation."
            .to_owned(),
    );
    beats.insert(
        "evidence".to_owned(),
        "The evidence is architectural.".to_owned(),
    );
    let sections = conveyor_blog::ArticleSections {
        order: vec![
            "claim".to_owned(),
            "mechanism".to_owned(),
            "evidence".to_owned(),
        ],
        beats,
    };
    let mut beat_slices = std::collections::BTreeMap::new();
    beat_slices.insert("mechanism".to_owned(), mechanism_slice);

    let target = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "process_leak",
                "verdict": "fail",
                "quote": "The open question remains unverified due to document truncation.",
                "reason": "process commentary in the prose"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": {"slug": "integrity", "ok": true, "findings": [], "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}},
            "sections": sections,
            "beat_slices": beat_slices,
            "dossier_toml": null
        }),
    )
    .await
    .expect("the process-leak target derives");
    assert_eq!(target.status, 200, "{}", target.body);
    assert_eq!(target.body["output"]["beat"], json!("mechanism"));
    assert_eq!(target.body["output"]["source"], json!("editor_row"));
    assert_eq!(
        target.body["output"]["evidence"],
        json!("The open question remains unverified due to document truncation.")
    );
}

/// B023INT.1 action path — `blog.dossier_merge` extracts the capture body's own status/date
/// metadata and attaches it to the merged artefact note deterministically.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dossier_merge_attaches_capture_status_and_date() {
    let fixture = fixture().await;
    let document_id = Uuid::now_v7();
    let capture_body = "# Presence — the design record\n\nStatus: design, 2026-12-02. Owner requirement: x\n\nIt records nothing as built; the parts land on the unit's own branch.\n";
    let mut tx = store::begin_scoped(&fixture.pg.owner, fixture.seeded.tenant)
        .await
        .expect("begin a tenant-scoped write");
    store::document::create_document_tx(
        &mut tx,
        fixture.seeded.tenant,
        &store::document::NewDocument {
            id: document_id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: "captured design record".to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(conveyor_blog::sha256_hex(capture_body.as_bytes())),
            body: Some(capture_body.to_owned()),
            external_ref: Some("https://example.test/presence".to_owned()),
            meta: json!({"url": "https://example.test/presence"}),
            publishable: false,
            category: Some("evidence".to_owned()),
            unit: None,
            created_by: Some(fixture.seeded.user_id),
            updated_by: Some(fixture.seeded.user_id),
        },
    )
    .await
    .expect("store the capture document");
    tx.commit().await.expect("commit the capture document");

    let text = "Presence reports working:true only for a running run with an unexpired lease.";
    let locator = "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence";
    let capture_claim = "It records nothing as built; the parts land on the unit's own branch.";
    let merged = call(
        &fixture,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [{
                "source_id": "msp-5",
                "kind": "secondary",
                "capture": {"document_id": document_id.to_string(), "url": "https://example.test/presence"},
                "claims": [
                    {"text": text, "locator": locator},
                    {"text": capture_claim, "locator": "§ Presence"}
                ],
                "artefacts": [
                    {
                        "claim": text,
                        "kind": "repo_path",
                        "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
                        "date": "2026-12-19"
                    },
                    {
                        "claim": capture_claim,
                        "kind": "repo_path",
                        "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
                        "date": "2026-12-19"
                    }
                ]
            }]
        }),
    )
    .await
    .expect("the research reference merges");
    assert_eq!(merged.status, 201, "{}", merged.body);
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("merged dossier toml");
    let dossier = conveyor_blog::model::Dossier::parse_toml(toml).expect("merged dossier parses");
    let note = dossier
        .artefact
        .iter()
        .filter_map(|artefact| artefact.note.as_deref())
        .find(|note| note.contains("capture_status=design"))
        .expect("the merged artefact carries the capture metadata note");
    assert!(note.contains("capture_status=design"), "{note}");
    assert!(note.contains("capture_date=2026-12-02"), "{note}");
}

/// The live B-023 legacy dossier: `imai-gemba-kaizen` carries repository-path claim sections
/// plus the captured external lean.org URL, and one leaking open question.
const LIVE_REVIEW_DOSSIER: &str = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Visual management visible without asking"
rqs = ["RQ-8:supports"]

[[source]]
id = "imai-gemba-kaizen"
kind = "secondary"
url = "https://www.lean.org/lexicon-terms/visual-management/"

[[source.claim]]
text = "The conveyor's presence system is a computed read derived from run and lease state."
kind = "secondary"
sections = "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"
url = "https://www.lean.org/lexicon-terms/visual-management/"
stable_id = "c11d8be919a96"

[[source.claim]]
text = "Presence is published on a tenant-wide SSE topic on every run transition."
kind = "secondary"
sections = "docs/design/GEMBA-WALK-PRESENCE.md §2 The stream"
url = "https://www.lean.org/lexicon-terms/visual-management/"
stable_id = "c084f1164bd56"

[[artefact]]
claim = "c11d8be919a96"
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-19"

[[open_question]]
text = "The SPEC_V2.md §4.7 computed queues section was truncated in the document read and could not be fully verified for its specific content about visual management alignment with Gemba Kaizen principles."
"#;

fn live_review_sections() -> conveyor_blog::ArticleSections {
    let mut beats = std::collections::BTreeMap::new();
    beats.insert(
        "claim".to_owned(),
        "Conveyor makes AI work visible on its boards without asking.".to_owned(),
    );
    beats.insert(
        "mechanism".to_owned(),
        "The stream publishes presence events on every run transition.".to_owned(),
    );
    beats.insert(
        "evidence".to_owned(),
        "The evidence available today is a design record.".to_owned(),
    );
    conveyor_blog::ArticleSections {
        order: vec![
            "claim".to_owned(),
            "mechanism".to_owned(),
            "evidence".to_owned(),
        ],
        beats,
    }
}

/// `@verify=B023REV.1`, `@verify=B023REV.2` — a repository-path claim with a captured external
/// URL gives the fixer the URL locator (never a `§` derived from the repository path), the URL
/// citation satisfies the ledger, and a legacy source with only repository-path claims fails fast
/// with `dossier_source_misattributed` instead of looping the fixer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repo_path_claim_citation_guidance_and_fail_fast() {
    let fixture = fixture().await;
    let sections = live_review_sections();
    let check = json!({
        "slug": "visual-management-visible-without-asking",
        "ok": false,
        "findings": [{
            "rule": "sources.declared_not_cited",
            "level": "error",
            "slug": "visual-management-visible-without-asking",
            "message": "lists 'imai-gemba-kaizen' in sources: but never cites it (a book list is not a citation)"
        }],
        "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}
    });
    let target = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {"row": "transfer", "verdict": "pass", "quote": "The stream publishes presence events.", "reason": "pass"},
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": check,
            "sections": sections.clone(),
            "beat_slices": {},
            "dossier_toml": LIVE_REVIEW_DOSSIER
        }),
    )
    .await
    .expect("the repository-path citation advice derives");
    assert_eq!(target.status, 200, "{}", target.body);
    assert_eq!(target.body["output"]["beat"], json!("evidence"));
    let reason = target.body["output"]["reason"]
        .as_str()
        .expect("target reason");
    assert!(
        reason.contains("repository-path") && reason.contains("never write a § heading citation"),
        "the target forbids a section citation derived from the repository path: {reason}"
    );
    assert!(
        reason.contains(
            "{{cite:imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/}}"
        ),
        "the target names the captured external URL locator: {reason}"
    );

    // The capture URL citation is accepted by the ledger while the old § citation stays refused.
    let declared: std::collections::BTreeSet<String> =
        ["imai-gemba-kaizen".to_owned()].into_iter().collect();
    let sources_toml = "[imai-gemba-kaizen]\nkind = \"secondary\"\nform = \"book\"\n";
    let vocabulary_sources = std::collections::BTreeSet::new();
    let vocabulary_metadata = std::collections::BTreeMap::new();
    let cited = "<main><p>The stream publishes presences <span class=\"cite\">(imai-gemba-kaizen, https://www.lean.org/lexicon-terms/visual-management/)</span>.</p></main>";
    let accepted = conveyor_blog::ledger::check_dossier(&conveyor_blog::ledger::LedgerInput {
        slug: "visual-management-visible-without-asking",
        research_path: "research/visual-management-visible-without-asking.toml",
        article_source: cited,
        dossier_toml: LIVE_REVIEW_DOSSIER,
        declared_sources: &declared,
        sources_toml: Some(sources_toml),
        vocabulary_sources: &vocabulary_sources,
        vocabulary_metadata: &vocabulary_metadata,
    });
    assert!(
        accepted.is_empty(),
        "the captured external URL citation is accepted: {accepted:?}"
    );
    let section_cited = "<main><p>The stream publishes presences <span class=\"cite\">(imai-gemba-kaizen, §1 Presence)</span>.</p></main>";
    let refused = conveyor_blog::ledger::check_dossier(&conveyor_blog::ledger::LedgerInput {
        slug: "visual-management-visible-without-asking",
        research_path: "research/visual-management-visible-without-asking.toml",
        article_source: section_cited,
        dossier_toml: LIVE_REVIEW_DOSSIER,
        declared_sources: &declared,
        sources_toml: Some(sources_toml),
        vocabulary_sources: &vocabulary_sources,
        vocabulary_metadata: &vocabulary_metadata,
    });
    assert!(
        refused
            .iter()
            .any(|finding| finding.rule == "sources.cited_not_declared"),
        "a § citation derived from a repository-path section is still refused: {refused:?}"
    );

    // A legacy source with only repository-path claims and no captured external locator fails
    // fast instead of sending the fixer an impossible citation repair.
    let repo_only = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Visual management visible without asking"

[[source]]
id = "imai-gemba-kaizen"
kind = "secondary"

[[source.claim]]
text = "The conveyor's presence system is a computed read derived from run and lease state."
kind = "secondary"
sections = "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"
stable_id = "c11d8be919a96"
"#;
    let fail_fast = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {"row": "transfer", "verdict": "pass", "quote": "The stream publishes presence events.", "reason": "pass"},
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": {
                "slug": "visual-management-visible-without-asking",
                "ok": false,
                "findings": [{
                    "rule": "sources.declared_not_cited",
                    "level": "error",
                    "slug": "visual-management-visible-without-asking",
                    "message": "lists 'imai-gemba-kaizen' in sources: but never cites it (a book list is not a citation)"
                }],
                "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}
            },
            "sections": sections,
            "beat_slices": {},
            "dossier_toml": repo_only
        }),
    )
    .await
    .expect_err("a repository-path-only source fails fast");
    assert_eq!(fail_fast.status, 422, "{fail_fast:?}");
    assert_eq!(
        fail_fast.code, "dossier_source_misattributed",
        "{fail_fast:?}"
    );
    assert!(
        fail_fast.detail.contains("imai-gemba-kaizen")
            && fail_fast
                .detail
                .contains("docs/design/GEMBA-WALK-PRESENCE.md"),
        "the refusal names the source and repository path: {}",
        fail_fast.detail
    );
}

/// `@verify=B023REV.4` — a frozen-manifest evidence/RQ failure fails fast with
/// `contract_evidence_incoherence`, while a generic evidence-row failure and a citation-row
/// failure still derive the evidence beat for the fixer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn manifest_frozen_evidence_failure_fails_fast() {
    let fixture = fixture().await;
    let sections = live_review_sections();
    let incoherent = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "fail",
                "quote": "The evidence available today is a design record, not a measurement.",
                "reason": "manifest evidence demonstrated and RQ-8 supports are incoherent with the design-only article"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": {"slug": "target", "ok": true, "findings": [], "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}},
            "sections": sections.clone(),
            "beat_slices": {}
        }),
    )
    .await
    .expect_err("frozen manifest incoherence fails fast");
    assert_eq!(incoherent.status, 422, "{incoherent:?}");
    assert_eq!(
        incoherent.code, "contract_evidence_incoherence",
        "{incoherent:?}"
    );
    assert!(
        incoherent.detail.contains("demonstrated")
            && incoherent.detail.contains("RQ-8")
            && incoherent
                .detail
                .contains("design record, not a measurement"),
        "the contract error names the frozen manifest fields and the editor quote: {}",
        incoherent.detail
    );

    // The existing generic row-6 failure with no manifest wording still derives the beat.
    let generic = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "fail",
                "quote": "The evidence available today is a design record, not a measurement.",
                "reason": "row 6 is unmet"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": {"slug": "target", "ok": true, "findings": [], "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}},
            "sections": sections.clone(),
            "beat_slices": {},
            "dossier_toml": "[meta]\nslug = \"target\"\ntitle = \"dossier\"\n\n[[source]]\nid = \"s\"\n\n[[source.claim]]\ntext = \"The evidence available today is a design record, not a measurement.\"\nchapters = \"ch. 1\"\nstable_id = \"c000000000001\"\n\n[[source.claim]]\ntext = \"A second claim backs the design record.\"\nchapters = \"ch. 2\"\nstable_id = \"c000000000002\"\n"
        }),
    )
    .await
    .expect("a generic row-6 failure still derives a beat");
    assert_eq!(generic.body["output"]["beat"], json!("evidence"));

    // A citation row-evidence failure still derives the evidence beat for the fixer.
    let citation = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "fail",
                "quote": "The evidence available today is a design record.",
                "reason": "missing citation for imai-gemba-kaizen"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": {"slug": "target", "ok": true, "findings": [], "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}},
            "sections": sections,
            "beat_slices": {},
            "dossier_toml": "[meta]\nslug = \"target\"\ntitle = \"dossier\"\n\n[[source]]\nid = \"s\"\n\n[[source.claim]]\ntext = \"The evidence available today is a design record.\"\nchapters = \"ch. 1\"\nstable_id = \"c000000000001\"\n\n[[source.claim]]\ntext = \"A second claim backs the design record.\"\nchapters = \"ch. 2\"\nstable_id = \"c000000000002\"\n"
        }),
    )
    .await
    .expect("a row-evidence citation failure still derives the evidence beat");
    assert_eq!(citation.body["output"]["beat"], json!("evidence"));
}

/// `@verify=B023INCO.1` — the run-7 shape: an editor row-`evidence` reason naming the declared
/// manifest `sources` list ("requires a citation to a declared manifest source ...") is a fixable
/// citation defect, not frozen-manifest incoherence, so `blog.review_target` returns the five
/// convergence beat targets and never `contract_evidence_incoherence`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_target_citation_manifest_reason_returns_convergence_targets() {
    let fixture = fixture().await;
    let beat_order = [
        "claim",
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ];
    let sentences = [
        (
            "classical",
            "The lean tradition has long recognised visual management as a way to make work visible.",
        ),
        (
            "transfer",
            "Standardized work in lean manufacturing does not transfer unchanged.",
        ),
        (
            "mechanism",
            "The board reflects presence from live run state.",
        ),
        (
            "evidence",
            "The lean literature describes visual management at a glance.",
        ),
        (
            "action",
            "Teams can start a gemba walk and visual management review.",
        ),
    ];
    let mut beats = std::collections::BTreeMap::new();
    beats.insert(
        "claim".to_owned(),
        "Conveyor makes AI work visible on its boards without asking.".to_owned(),
    );
    beats.insert(
        "frontier".to_owned(),
        "A shallower queue that still saturates would prove the claim wrong.".to_owned(),
    );
    for (beat, sentence) in sentences {
        beats.insert(beat.to_owned(), sentence.to_owned());
    }
    let sections = conveyor_blog::ArticleSections {
        order: beat_order.iter().map(|beat| (*beat).to_owned()).collect(),
        beats,
    };
    let mut beat_slices = std::collections::BTreeMap::new();
    for beat in beat_order {
        let created = call(
            &fixture,
            "documents.compose",
            json!({
                "title": format!("slice {beat}"),
                "body": format!(
                    "[meta]\nslug = \"target\"\ntitle = \"slice {beat}\"\n\n[[source]]\nid = \"imai-gemba-kaizen\"\n"
                ),
            }),
        )
        .await
        .expect("the slice document is stored");
        assert_eq!(created.status, 201, "{}", created.body);
        beat_slices.insert(
            beat.to_owned(),
            created.body["output"]["id"]
                .as_str()
                .expect("document id")
                .to_owned(),
        );
    }
    let failing: Vec<Value> = sentences
        .iter()
        .map(|(beat, sentence)| {
            json!({
                "sentence": sentence,
                "reason": format!("uncited_external: the {beat} external assertion carries no citation")
            })
        })
        .collect();
    let editor_reason = "The lean tradition has long recognised ... requires a citation to a \
        declared manifest source (imai-gemba-kaizen) but carries none.";
    let target = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "fail",
                "quote": "The lean tradition has long recognised ...",
                "reason": editor_reason
            },
            "convergence": {"ok": false, "failing": failing, "resolved": 1},
            "check": {
                "slug": "target",
                "ok": false,
                "findings": [{
                    "rule": "sources.external_uncited",
                    "level": "error",
                    "slug": "target",
                    "message": "blog/target.html: section 'classical' makes an external assertion without a citation to a dossier source claim: The lean tradition has long recognised visual management as a way to make work visible."
                }],
                "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}
            },
            "sections": sections.clone(),
            "beat_slices": beat_slices.clone(),
            "dossier_toml": "[meta]\nslug = \"target\"\ntitle = \"whole dossier\"\n"
        }),
    )
    .await
    .expect("a citation-shaped manifest reason must not fail fast");
    assert_eq!(target.status, 200, "{}", target.body);
    let targets = target.body["output"]["targets"]
        .as_array()
        .expect("targets carries the per-beat list");
    let target_beats: Vec<&str> = targets
        .iter()
        .map(|item| item["beat"].as_str().expect("target beat"))
        .collect();
    assert_eq!(
        target_beats,
        vec!["classical", "transfer", "mechanism", "evidence", "action"],
        "the five convergence beats are returned deterministically: {}",
        target.body["output"]
    );

    // A bare "declared manifest source" reason (no word "citation") with a citation check finding
    // also derives the evidence beat instead of failing fast.
    let citation = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "fail",
                "quote": "The lean literature describes visual management at a glance.",
                "reason": "requires a declared manifest source (imai-gemba-kaizen) but carries none"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": {
                "slug": "target",
                "ok": false,
                "findings": [{
                    "rule": "sources.declared_not_cited",
                    "level": "error",
                    "slug": "target",
                    "message": "lists 'imai-gemba-kaizen' in sources: but never cites it (a book list is not a citation)"
                }],
                "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}
            },
            "sections": sections,
            "beat_slices": beat_slices,
            "dossier_toml": "[meta]\nslug = \"target\"\ntitle = \"whole dossier\"\n"
        }),
    )
    .await
    .expect("a declared manifest source citation failure derives the evidence beat");
    assert_eq!(citation.body["output"]["beat"], json!("evidence"));
}

/// `@verify=B023INCO.2` — an explicit evidence-level / RQ-stance incoherence keeps failing fast
/// with `contract_evidence_incoherence` even when the deterministic check also reports a
/// citation finding.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn hypothesis_evidence_rq_incoherence_fails_fast_even_with_citation_finding() {
    let fixture = fixture().await;
    let sections = live_review_sections();
    let failed = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "fail",
                "quote": "The evidence available today is a design record.",
                "reason": "Evidence level is hypothesis but the dossier declares RQ-8:supports"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": {
                "slug": "target",
                "ok": false,
                "findings": [{
                    "rule": "sources.declared_not_cited",
                    "level": "error",
                    "slug": "target",
                    "message": "lists 'imai-gemba-kaizen' in sources: but never cites it (a book list is not a citation)"
                }],
                "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}
            },
            "sections": sections,
            "beat_slices": {}
        }),
    )
    .await
    .expect_err("explicit evidence-level and RQ incoherence remains a contract error");
    assert_eq!(failed.status, 422, "{failed:?}");
    assert_eq!(failed.code, "contract_evidence_incoherence", "{failed:?}");
    assert!(
        failed.detail.contains("frozen manifest evidence/RQ fields")
            && failed.detail.contains("hypothesis")
            && failed.detail.contains("RQ-8:supports"),
        "the contract error names the frozen fields and the editor reason: {}",
        failed.detail
    );
}

/// `@verify=B023REV.5` — a leaking dossier open question fails fast with
/// `dossier_process_leak`; a process-leak article sentence with a clean dossier still targets
/// its containing beat and names `process_leak`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dossier_process_leak_fails_fast_and_clean_dossier_targets_beat() {
    let fixture = fixture().await;
    let sections = live_review_sections();
    let leaking = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "process_leak",
                "verdict": "fail",
                "quote": "The open question remains unverified due to document truncation.",
                "reason": "process commentary in the prose"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": {"slug": "target", "ok": true, "findings": [], "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}},
            "sections": sections.clone(),
            "beat_slices": {},
            "dossier_toml": LIVE_REVIEW_DOSSIER
        }),
    )
    .await
    .expect_err("a leaking dossier open question fails fast");
    assert_eq!(leaking.status, 422, "{leaking:?}");
    assert_eq!(leaking.code, "dossier_process_leak", "{leaking:?}");
    assert!(
        leaking.detail.contains("SPEC_V2.md") && leaking.detail.contains("truncat"),
        "the refusal names the leaking dossier text and label: {}",
        leaking.detail
    );

    // A clean dossier: the article prose leak still targets its containing mechanism beat.
    let clean_dossier = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Visual management visible without asking"

[[source]]
id = "imai-gemba-kaizen"

[[source.claim]]
text = "Presence is a computed read."
chapters = "ch. 1"
pages = "pp. 1-2"
"#;
    let mechanism_slice =
        "[meta]\nslug = \"target\"\ntitle = \"slice mechanism\"\n\n[[source]]\nid = \"s\"\n";
    let created = call(
        &fixture,
        "documents.compose",
        json!({"title": "slice mechanism", "body": mechanism_slice}),
    )
    .await
    .expect("the mechanism slice is stored");
    let slice_id = created.body["output"]["id"]
        .as_str()
        .expect("slice id")
        .to_owned();
    let mut beat_slices = std::collections::BTreeMap::new();
    beat_slices.insert("mechanism".to_owned(), slice_id);
    let clean = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {"row": "transfer", "verdict": "pass", "quote": "The stream publishes presence events.", "reason": "pass"},
            "convergence": {
                "ok": false,
                "failing": [{
                    "sentence": "The stream publishes presence events on every run transition.",
                    "reason": "process_leak: document truncation"
                }],
                "resolved": 1
            },
            "check": {"slug": "target", "ok": true, "findings": [], "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}},
            "sections": sections,
            "beat_slices": beat_slices,
            "dossier_toml": clean_dossier
        }),
    )
    .await
    .expect("a clean dossier keeps the article-prose target");
    assert_eq!(clean.body["output"]["beat"], json!("mechanism"));
    assert_eq!(clean.body["output"]["source"], json!("convergence"));
    assert!(
        clean.body["output"]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("process_leak")),
        "the target reason names process_leak: {}",
        clean.body
    );
}

/// The exact B-023 run-2 design dossier: the presence claim's artefact carries the captured
/// design status/date, so a present-tense mandatory claim cannot pass `unbuilt_as_built`.
const RUN2_DESIGN_DOSSIER: &str = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Visual management visible without asking"
rqs = ["RQ-8:context"]

[[source]]
id = "imai-gemba-kaizen"
kind = "secondary"

[[conveyor_claim]]
text = "Presence is a computed read projected from live run and lease state, never a stored heartbeat."
stable_id = "c222222222222"

[[artefact]]
claim = "c222222222222"
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-19"
note = "capture_status=design; capture_date=2026-12-02"
"#;

fn run2_sections() -> conveyor_blog::ArticleSections {
    let mut beats = std::collections::BTreeMap::new();
    beats.insert(
        "claim".to_owned(),
        "Conveyor makes the state of AI work visible on its boards without asking anyone, but no measurement yet shows that visibility shortens feedback or reduces rework.".to_owned(),
    );
    beats.insert(
        "mechanism".to_owned(),
        "The conveyor's presence system is designed as a computed read projected from live run and lease state.".to_owned(),
    );
    conveyor_blog::ArticleSections {
        order: vec!["claim".to_owned(), "mechanism".to_owned()],
        beats,
    }
}

/// `@verify=B023RUN2.1` — the exact run-2 case: design-only artefacts + the frozen present-tense
/// claim sentence flagged `unbuilt_as_built` fails fast with `contract_claim_incoherence` naming
/// the frozen claim and capture_status=design, never returning a fixer target beat.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_target_fails_fast_on_frozen_design_only_claim() {
    let fixture = fixture().await;
    let sections = run2_sections();
    let claim = sections.beats["claim"].clone();
    let refused = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "pass",
                "quote": claim,
                "reason": "pass"
            },
            "convergence": {
                "ok": false,
                "failing": [{
                    "sentence": claim,
                    "reason": "unbuilt_as_built: the supporting source has capture_status=design; describe it as design/proposed and attribute it, never as built or working"
                }],
                "resolved": 1
            },
            "check": {
                "slug": "visual-management-visible-without-asking",
                "ok": true,
                "findings": [],
                "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}
            },
            "sections": sections,
            "beat_slices": {},
            "dossier_toml": RUN2_DESIGN_DOSSIER
        }),
    )
    .await
    .expect_err("a present-tense frozen claim against design-only artefacts fails fast");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "contract_claim_incoherence", "{refused:?}");
    assert!(
        refused
            .detail
            .contains("Conveyor makes the state of AI work visible")
            && refused.detail.contains("capture_status=design"),
        "the contract error names the frozen claim and the design capture status: {}",
        refused.detail
    );
    assert!(
        refused.detail.contains("frozen manifest claim")
            && refused
                .detail
                .contains("cannot rewrite the frozen claim beat"),
        "the error explains the frozen claim is immutable: {}",
        refused.detail
    );
}

/// `@verify=B023RUN2.2` — an editor row-12 failure on the claim beat also fails fast
/// `frozen_claim_immutable`; `blog.review_target` never returns beat `claim`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_target_refuses_frozen_claim_beat() {
    let fixture = fixture().await;
    let sections = run2_sections();
    let claim = sections.beats["claim"].clone();
    let refused = call(
        &fixture,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "first_forty_words",
                "verdict": "fail",
                "quote": claim,
                "reason": "the first 40 words do not answer the title"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": {
                "slug": "visual-management-visible-without-asking",
                "ok": true,
                "findings": [],
                "evidence": {"words": 10, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}
            },
            "sections": sections,
            "beat_slices": {},
            "dossier_toml": RUN2_DESIGN_DOSSIER
        }),
    )
    .await
    .expect_err("the frozen claim beat is never a fixer target");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "frozen_claim_immutable", "{refused:?}");
    assert!(
        refused
            .detail
            .contains("Conveyor makes the state of AI work visible")
            && refused.detail.contains("frozen manifest claim"),
        "the refusal names the frozen claim: {}",
        refused.detail
    );
}

/// `@verify=B023RUN2.3` — `blog.review_fix` refuses a patch whose `failing_beat` is `claim`
/// (`frozen_claim_immutable`) while a patch to the mechanism beat still applies.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_fix_refuses_frozen_claim_beat() {
    let fixture = fixture().await;
    let sections = run2_sections();
    let refused = call(
        &fixture,
        "blog.review_fix",
        json!({
            "sections": sections.clone(),
            "request": {
                "failing_beat": "claim",
                "replacement": "Conveyor makes design proposals visible.",
                "slice_claim_ids": []
            }
        }),
    )
    .await
    .expect_err("the fixer may not rewrite the frozen claim beat");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused.errors.iter().any(|error| {
            error.field == "request.failing_beat" && error.code == "frozen_claim_immutable"
        }),
        "the refusal names frozen_claim_immutable: {:?}",
        refused.errors
    );
    let detail = refused
        .errors
        .iter()
        .find(|error| error.code == "frozen_claim_immutable")
        .map(|error| error.detail.as_str())
        .unwrap_or("");
    assert!(
        detail.contains("frozen manifest claim"),
        "the refusal explains the frozen claim: {detail}"
    );

    let fixed = call(
        &fixture,
        "blog.review_fix",
        json!({
            "sections": sections.clone(),
            "request": {
                "failing_beat": "mechanism",
                "replacement": "A design document dated 2026-12-02 proposes a computed read.",
                "slice_claim_ids": []
            }
        }),
    )
    .await
    .expect("a non-claim beat still applies");
    assert_eq!(fixed.status, 200, "{}", fixed.body);
    assert_eq!(
        fixed.body["output"]["changed_beats"],
        json!(["mechanism"]),
        "{}",
        fixed.body
    );
}

/// `@verify=B023RL.6` — the final round's editor findings fail fast cleanly: the terminal recheck
/// finding names the editor's quoted sentence as well as the reason.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recheck_terminal_finding_names_editor_quote() {
    let fixture = fixture().await;
    let check = json!({
        "slug": "target",
        "ok": true,
        "findings": [],
        "evidence": {
            "words": 10,
            "sections": [],
            "first_40_words": "The claim sentence.",
            "beats_present": [],
            "claim": "a claim",
            "generated": false
        }
    });
    let quote = "The duplicated design-only sentence survives in two beats.";
    let editor_fail = json!({
        "row": "status_fidelity",
        "verdict": "fail",
        "quote": quote,
        "reason": "present-tense design-only sentence"
    });
    let convergence_ok = json!({"ok": true, "failing": [], "resolved": 27});

    let mut state = json!({});
    let mut terminal = Value::Null;
    for attempt in 1..=3 {
        let response = call(
            &fixture,
            "blog.review_recheck",
            json!({
                "state": state,
                "check": check,
                "verdict": editor_fail,
                "convergence": convergence_ok
            }),
        )
        .await
        .expect("the attempt records");
        assert_eq!(response.status, 200, "{}", response.body);
        assert_eq!(response.body["output"]["state"]["attempts"], json!(attempt));
        state = response.body["output"]["state"].clone();
        if attempt < 3 {
            assert_eq!(response.body["output"]["decision"], json!("Recheck"));
        } else {
            terminal = response.body["output"]["decision"]["Terminal"].clone();
        }
    }
    assert_eq!(terminal["attempts"], json!(3), "{terminal}");
    assert_eq!(terminal["last_verdict"], json!("fail"), "{terminal}");
    let finding = terminal["finding"].as_str().expect("terminal finding");
    assert!(
        finding.contains(quote) && finding.contains("present-tense design-only sentence"),
        "the terminal finding names the editor quote and reason: {finding}"
    );
}
