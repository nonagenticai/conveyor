//! v1-p93-1 (#962): a completed run records the instrument it measured.
//!
//! `eval_version.digest` is frozen when the version is created, so a case edited after a run
//! completed used to leave the run with **no** record of the instrument it measured: readiness
//! compares a sign-off against the digest of the rows as they stand now, but the run row carried
//! only its `version_id`.
//!
//! `eval_run.instrument_digest` is written at insert from the rows as they stood then
//! ([`conveyor_store::eval::version_digest_tx`], the same value readiness compares a sign-off
//! against), so the edit cannot silently re-point the completed measurement. This file is that
//! proof: it completes a run, edits a case the run cited, and asserts the run still carries the
//! digest of what it measured while the recomputed instrument no longer matches it.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_domain::eval::RunStatus;
use conveyor_store as store;
use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

/// The instrument digest over the version's rows as they stand now.
async fn digest(pg: &support::Pg, tenant: TenantId, version_id: &str) -> String {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let digest = store::eval::version_digest_tx(
        &mut tx,
        tenant,
        Uuid::parse_str(version_id).expect("version uuid"),
    )
    .await
    .expect("digest");
    tx.commit().await.expect("commit");
    digest
}

/// Request a gate and approve it as the owner (a human).
async fn sign_off(running: &support::Running, eval_id: &str, gate: &str) -> String {
    let (status, body) = running
        .invoke(
            "eval_signoffs.request",
            support::REVIEWER,
            json!({ "eval_id": eval_id, "gate": gate, "ask": "review the instrument" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let approval_id = body["output"]["id"]
        .as_str()
        .expect("approval id")
        .to_owned();
    let (status, body) = running
        .invoke(
            "eval_signoffs.decide",
            TOKEN,
            json!({ "approval_id": approval_id, "decision": "approve" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["status"], "approved");
    approval_id
}

#[tokio::test]
async fn a_completed_run_pins_the_instrument_it_measured() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // ── an eval → v1 with two cases, a metric, both sign-offs and a locked split ──
    let (status, body) = running
        .invoke(
            "evals.create",
            TOKEN,
            json!({
                "name": "run provenance",
                "purpose": "does a completed run name the instrument it measured",
                "subject_kind": "completions",
                "entry_action": "completions.create",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let eval_id = body["output"]["id"].as_str().expect("eval id").to_owned();

    let (status, body) = running
        .invoke(
            "eval_versions.create",
            TOKEN,
            json!({ "eval_id": eval_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let version_id = body["output"]["id"]
        .as_str()
        .expect("version id")
        .to_owned();

    let mut case_ids = Vec::new();
    for input in ["classify: refund", "classify: bug report"] {
        let (status, body) = running
            .invoke(
                "eval_cases.create",
                TOKEN,
                json!({
                    "version_id": version_id,
                    "input": input,
                    "tags": ["triage"],
                    "expected": { "label": "billing" },
                    "gold_provenance": "human_written",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        case_ids.push(body["output"]["id"].as_str().expect("case id").to_owned());
    }

    let (status, body) = running
        .invoke(
            "eval_metrics.create",
            TOKEN,
            json!({
                "version_id": version_id,
                "key": "label_accuracy",
                "role": "quality",
                "kind": "binary",
                "label": "label acc",
                "grader_kind": "programmatic",
                "grader": { "kind": "exact", "field": "label" },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    sign_off(&running, &eval_id, "eval_inputs").await;
    sign_off(&running, &eval_id, "eval_grading").await;
    let (status, body) = running
        .invoke(
            "evals.draw_split",
            TOKEN,
            json!({ "eval_id": eval_id, "train_ratio": 0.5 }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    // ── the instrument as the run is about to measure it ──
    let measured = digest(&pg, seeded.tenant, &version_id).await;
    assert_eq!(measured.len(), 64);

    let (status, body) = running
        .invoke(
            "eval_runs.start",
            TOKEN,
            json!({ "eval_id": eval_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = body["output"]["run"]["id"]
        .as_str()
        .expect("run id")
        .to_owned();
    assert_eq!(
        body["output"]["run"]["instrument_digest"], measured,
        "a started run records the instrument it measures, not the version's frozen creation digest"
    );

    // ── complete it (queued → running → complete), then edit a case it cited ──
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        store::eval::transition_run_tx(
            &mut tx,
            seeded.tenant,
            Uuid::parse_str(&run_id).expect("run uuid"),
            RunStatus::Running,
        )
        .await
        .expect("running");
        store::eval::transition_run_tx(
            &mut tx,
            seeded.tenant,
            Uuid::parse_str(&run_id).expect("run uuid"),
            RunStatus::Complete,
        )
        .await
        .expect("complete");
        tx.commit().await.expect("commit");
    }

    let (status, body) = running
        .invoke(
            "eval_cases.update",
            TOKEN,
            json!({
                "id": case_ids[0],
                "input": "classify: refund (edited after the run)",
                "tags": ["triage"],
                "attachments": [],
                "source": "handwritten",
                "gold_provenance": "human_written",
                "meta": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    // ── the edit moves the instrument; the completed run still names what it measured ──
    let after = digest(&pg, seeded.tenant, &version_id).await;
    assert_ne!(measured, after, "an edit must change the instrument");

    let (status, body) = running
        .invoke(
            "eval_runs.get",
            TOKEN,
            json!({ "id": run_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["status"], "complete");
    assert_eq!(
        body["output"]["instrument_digest"], measured,
        "the completed run still carries the digest of the instrument it measured"
    );
    assert_ne!(
        body["output"]["instrument_digest"], after,
        "the completed run must not silently adopt an instrument edited after it ran"
    );
}
