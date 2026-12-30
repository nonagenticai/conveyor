//! T5 RQ-10 — **a tenant policy decides which kata candidates are allowed**, without a release.
//!
//! `kata.propose` asks the tenant's effective `kata.candidate` policy (SPEC_V2 §7.3). The same
//! proposal is accepted, refused and accepted again here while only the tenant's own policy rows
//! change: first the threshold, then the set of candidate classes.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

fn laya_choice(key: &str, confidence: f64) -> Value {
    json!({"answers": {"decision": {
        "choice": key,
        "confidence": confidence,
        "probabilities": {key: confidence},
    }}})
}

/// A kata of its own signature, driven to `hypothesised`: the next Get is the proposal.
async fn hypothesised(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    instrument_version: Uuid,
) -> String {
    let kata_id = support::kata::open(
        running,
        anchor,
        instrument_version,
        &format!("candidate-{}", Uuid::now_v7().simple()),
        "process:delivery",
        0.1,
    )
    .await;
    for (action, input) in [
        (
            "kata.observe",
            json!({"kata_id": kata_id, "observation": "the work and its evidence"}),
        ),
        (
            "kata.analyse",
            json!({"kata_id": kata_id, "problem_statement": "the problem, with data"}),
        ),
        (
            "kata.hypothesise",
            json!({
                "kata_id": kata_id,
                "prediction": "the candidate raises the held-out mean",
                "instrument_version_id": instrument_version,
            }),
        ),
    ] {
        let (status, body) = running
            .invoke(action, anchor.token, input, None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {body}");
    }
    kata_id
}

async fn propose(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    kata_id: &str,
) -> (u16, Value) {
    running
        .invoke(
            "kata.propose",
            anchor.token,
            json!({"kata_id": kata_id, "candidate_ref": "process:delivery:v2"}),
            None,
            None,
            None,
        )
        .await
}

async fn kata_status(
    running: &support::Running,
    anchor: &support::kata::Anchor,
    kata_id: &str,
) -> Value {
    let (status, body) = running
        .invoke(
            "kata.get",
            anchor.token,
            json!({"id": kata_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    body["output"]["status"].clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tenant_policy_decides_which_kata_candidates_are_allowed() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    conveyor_store::seed_ladder::seed_decision_policies(&pg.owner, Some("kata"))
        .await
        .expect("seed the kata tenant's policies");
    let stub = support::LayaStub::start(laya_choice("prompt", 0.7)).await;
    let tenant = anchor.seeded.tenant;
    support::register_service_endpoint(&pg, tenant, "decision_model", &stub.base, None).await;
    support::seal_tenant_secret(&pg, tenant, "decision_model.token", "test-laya-token").await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.5], &[0.0], &[0.5], &[0.0]).await;
    let running = support::Running::start(&pg).await;

    // The seeded policy accepts a class at 0.5 and above.
    let accepted = hypothesised(&running, &anchor, instrument.version_id).await;
    let (status, body) = propose(&running, &anchor, &accepted).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(stub.calls(), 1, "the policy was asked, not assumed");

    // 1. The tenant raises its threshold: the same candidate with the same answer is refused, and
    //    the kata does not move.
    let (status, listed) = running
        .invoke(
            "decision_policies.list",
            anchor.token,
            json!({"kind": "kata.candidate"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{listed}");
    let policy = listed["output"]["items"][0].clone();
    let set_threshold = async |threshold: f64, version: i64| {
        let (status, body) = running
            .invoke(
                "decision_policies.update",
                anchor.token,
                json!({"id": policy["id"], "threshold": threshold}),
                Some(&version.to_string()),
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
        body["output"]["version"]
            .as_i64()
            .expect("the policy version")
    };
    let version = set_threshold(0.8, policy["version"].as_i64().expect("the policy version")).await;

    let kata_id = hypothesised(&running, &anchor, instrument.version_id).await;
    let before = kata_status(&running, &anchor, &kata_id).await;
    let (status, refused) = propose(&running, &anchor, &kata_id).await;
    assert_eq!(status, 503, "{refused}");
    assert_eq!(refused["type"], "gate_unavailable", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("kata.candidate")),
        "the refusal names the policy that decided: {refused}"
    );
    assert_eq!(
        kata_status(&running, &anchor, &kata_id).await,
        before,
        "a refused candidate leaves the kata where it was"
    );

    // 2. Back under the first threshold, the tenant narrows the classes instead: `code` is a class
    //    of the platform library, and no longer one of this tenant's.
    set_threshold(0.5, version).await;
    let (status, created) = running
        .invoke(
            "decision_options.create",
            anchor.token,
            json!({
                "kind": "kata.candidate",
                "options": [
                    {"key": "procedure", "label": "Procedure",
                     "criteria": "Change a published procedure"},
                    {"key": "prompt", "label": "Prompt", "criteria": "Change a prompt recipe"},
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let (status, published) = running
        .invoke(
            "decision_options.publish",
            anchor.token,
            json!({"id": created["output"]["id"]}),
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");

    stub.set(laya_choice("code", 0.9));
    let (status, refused) = propose(&running, &anchor, &kata_id).await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "laya_answer_not_in_options", "{refused}");
    assert_eq!(kata_status(&running, &anchor, &kata_id).await, before);

    // The class the tenant kept is allowed, on the very kata that was refused twice.
    stub.set(laya_choice("prompt", 0.7));
    let (status, body) = propose(&running, &anchor, &kata_id).await;
    assert_eq!(status, 200, "{body}");
    running.shutdown().await;
}
