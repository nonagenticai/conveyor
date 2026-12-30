//! T7 — the incident lifecycle and the write family's acceptance (issue #78).
//!
//! * P1.1 an incident is triaged with no cluster write;
//! * P1.2 an approved mitigation sets `mitigated_at` with the approver, the verb version and the
//!   read-back;
//! * P1.3 a resolution writes one linked postmortem (and a kata candidate only when systemic);
//! * P2.2 the tenant's quorum decides: one of two decisions stays refused, one of one proceeds;
//! * P3.1 restart, scale, rollback and flag-flip each run, return a read-back and are recorded;
//! * P3.2 a verb outside the four is refused before any request is made;
//! * the T7 work packages' own subjects: the architecture contract against the running registry
//!   and a migrated database (#4125), and the family on the engine's one database (#4126).
//!
//! Runs in `ci-public.yml` (target `conveyor-actions::integration`, module `ops`).

use crate::support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::routing::get;
use conveyor_domain::ListKind;
use conveyor_store as store;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";
const REVIEWER_TWO: &str = "dev:reviewer2";
const KATA_KEY: &str = "kata.open";
const DEPLOYMENT_PATH: &str = "/apis/apps/v1/namespaces/conveyor/deployments/conveyor";

/// The ops client reads its address and token from the process environment, and these tests
/// each run their own stub. Serialise them so one test never writes through another's stub.
/// A `tokio` mutex, because the guard is held across the awaits the test performs.
static ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn env_lock() -> tokio::sync::MutexGuard<'static, ()> {
    ENV.lock().await
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// A project with a board and one active lane.
async fn fixture() -> (
    support::Pg,
    support::Running,
    support::Seeded,
    String,
    String,
) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    // The full export carries the `incident` card type; the light seed above carries only the
    // three types a project needs.
    let export = store::seed::catalogue_export().expect("the catalogue export");
    let incident: Vec<_> = export
        .card_types
        .into_iter()
        .filter(|card_type| card_type.code == "incident")
        .collect();
    assert_eq!(incident.len(), 1, "the catalogue seed carries `incident`");
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    store::catalogue::import_card_types_tx(&mut tx, seeded.tenant, &incident)
        .await
        .expect("import the incident card type");
    tx.commit().await.expect("commit the card type");

    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let project = store::project::insert_project_tx(
        &mut tx,
        seeded.tenant,
        &store::project::NewProject::new(format!("O{}", Uuid::now_v7().simple()), "Ops fixture"),
    )
    .await
    .expect("the project");
    let board = store::board::insert_board_tx(
        &mut tx,
        seeded.tenant,
        &store::board::NewBoard::new(project.id, "Board"),
    )
    .await
    .expect("the board");
    let active = store::list::insert_list_tx(
        &mut tx,
        seeded.tenant,
        &store::list::NewList::new(board.id, "Active", Decimal::ZERO, ListKind::Active),
    )
    .await
    .expect("the active lane");
    tx.commit().await.expect("commit the fixture board");

    let running = support::Running::start(&pg).await;
    (
        pg,
        running,
        seeded,
        board.id.to_string(),
        active.id.to_string(),
    )
}

async fn open_incident(
    running: &support::Running,
    board: &str,
    lane: &str,
    severity: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "ops.incident",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "service": "conveyor",
                "severity": severity,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn triage(running: &support::Running, incident: &str, runbook: &str) -> (u16, Value) {
    running
        .invoke(
            "ops.triage",
            TOKEN,
            json!({
                "incident_id": incident,
                "severity": "sev2",
                "runbook_procedure_id": runbook,
                "narrative": "the pod crash-loops after the image roll",
            }),
            None,
            None,
            None,
        )
        .await
}

async fn publish_runbook(running: &support::Running, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "procedures.create",
            TOKEN,
            json!({
                "key": key,
                "title": format!("SOP {key}"),
                "acceptance_criteria": ["the step's output is complete"],
                "inspection": {"kind": "checker", "rule": "always"},
                "outputs": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

async fn publish_kata(running: &support::Running) {
    let sop = publish_runbook(running, "ops.test.kata").await;
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": KATA_KEY,
                "title": "Kata",
                "steps": [{"action": "cards.get", "procedure_id": sop,
                           "input_template": {"id": "{{card.id}}"}}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

// ── the stub Kubernetes API ────────────────────────────────────────────────────────────────

fn initial_deployment() -> Value {
    json!({
        "kind": "Deployment",
        "apiVersion": "apps/v1",
        "metadata": {
            "name": "conveyor",
            "namespace": "conveyor",
            "annotations": {"deployment.kubernetes.io/revision": "2"}
        },
        "spec": {
            "replicas": 3,
            "template": {
                "metadata": {"annotations": {"deployment.kubernetes.io/revision": "2"}},
                "spec": {"containers": [{"name": "serve", "image": "conveyor:test",
                                         "env": [{"name": "FEATURE_X", "value": "off"}]}]}
            }
        }
    })
}

/// A JSON merge-patch, exactly the subset the ops verbs send: objects merge, everything else
/// replaces.
fn merge(target: &mut Value, patch: &Value) {
    match (target, patch) {
        (Value::Object(target), Value::Object(patch)) => {
            for (key, value) in patch {
                match target.get_mut(key) {
                    Some(existing) => merge(existing, value),
                    None => {
                        target.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        (target, patch) => *target = patch.clone(),
    }
}

async fn stub_api() -> (String, Arc<AtomicUsize>) {
    let patches = Arc::new(AtomicUsize::new(0));
    let deployment = Arc::new(Mutex::new(initial_deployment()));
    let app = axum::Router::new()
        .route(
            DEPLOYMENT_PATH,
            get({
                let deployment = deployment.clone();
                move || {
                    let deployment = deployment.clone();
                    async move { axum::Json(deployment.lock().expect("stub lock").clone()) }
                }
            })
            .patch({
                let deployment = deployment.clone();
                let patches = patches.clone();
                move |body: axum::Json<Value>| {
                    let deployment = deployment.clone();
                    let patches = patches.clone();
                    async move {
                        patches.fetch_add(1, Ordering::SeqCst);
                        let mut current = deployment.lock().expect("stub lock");
                        let patch = body.0;
                        merge(&mut current, &patch);
                        axum::Json(current.clone())
                    }
                }
            }),
        )
        .route(
            "/apis/apps/v1/namespaces/conveyor/replicasets",
            get(move || async move {
                axum::Json(json!({
                    "kind": "ReplicaSetList",
                    "items": [{
                        "kind": "ReplicaSet",
                        "metadata": {
                            "name": "conveyor-1",
                            "annotations": {"deployment.kubernetes.io/revision": "1"},
                            "ownerReferences": [{"kind": "Deployment", "name": "conveyor"}]
                        },
                        "spec": {"template": {
                            "metadata": {"annotations": {"deployment.kubernetes.io/revision": "1"}},
                            "spec": {"containers": [{"name": "serve", "image": "conveyor:old"}]}
                        }}
                    }]
                }))
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the API stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, patches)
}

fn scale_input() -> Value {
    json!({"namespace": "conveyor", "deployment": "conveyor", "replicas": 5, "dry_run": false})
}

// ── P1.1 — an incident is triaged with no cluster write ───────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_incident_is_triaged_with_no_write() {
    let _env = env_lock().await;
    let (pg, running, seeded, board, lane) = fixture().await;
    let (base, patches) = stub_api().await;
    support::set_env("OPS_API_URL", &base);
    support::set_env("OPS_TOKEN", "test-token");
    let runbook = publish_runbook(&running, "ops.test.crash_loop").await;
    let incident = open_incident(&running, &board, &lane, "sev3").await;

    let (status, body) = triage(&running, &incident, &runbook).await;
    assert_eq!(status, 200, "{body}");
    let incident_out = output(&body);
    assert_eq!(incident_out["state"], "triaged");
    assert_eq!(incident_out["severity"], "sev2");
    assert_eq!(incident_out["runbook_procedure_id"], runbook);
    assert!(incident_out["triaged_at"].is_string());
    assert!(incident_out["mitigated_at"].is_null());
    assert_eq!(
        patches.load(Ordering::SeqCst),
        0,
        "a triage makes no cluster request"
    );
    let _ = (&pg, &seeded);
}

// ── P1.2 — an approved mitigation sets mitigated_at with the read-back ─────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approved_mitigation_sets_mitigated_at_with_a_read_back() {
    let _env = env_lock().await;
    let (pg, running, seeded, board, lane) = fixture().await;
    let (base, patches) = stub_api().await;
    support::set_env("OPS_API_URL", &base);
    support::set_env("OPS_TOKEN", "test-token");
    let runbook = publish_runbook(&running, "ops.test.crash_loop").await;
    let incident = open_incident(&running, &board, &lane, "sev2").await;
    let (status, body) = triage(&running, &incident, &runbook).await;
    assert_eq!(status, 200, "{body}");

    // A REAL approval: requested by alice, decided by the reviewer — so the record can name the
    // approver from the immutable decision row (a status flipped in SQL has no decider).
    let input = json!({"incident_id": incident, "action": "ops.k8s_scale", "input": scale_input()});
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({"gate": "ops.mitigate", "kind": "action", "action": "ops.mitigate",
                   "input": input.clone(),
                   "required_decisions": 2,
                   // The fixture is about the incident record, not evidence; a destructive
                   // gate now requires evidence or an explicit waiver.
                   "evidence_waiver_reason": "test fixture: the gate's subject is the incident"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let gate = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": gate, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            REVIEWER_TWO,
            json!({"approval_id": gate, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    support::record_dry_run(&pg, seeded.tenant, "ops.k8s_scale", &scale_input()).await;
    let (status, body) = running
        .invoke_approved(
            "ops.mitigate",
            TOKEN,
            input,
            None,
            Uuid::parse_str(&gate).expect("gate id"),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let incident_out = output(&body);
    assert_eq!(incident_out["state"], "mitigated");
    assert!(incident_out["mitigated_at"].is_string());
    assert_eq!(
        patches.load(Ordering::SeqCst),
        1,
        "exactly one cluster write"
    );

    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let card = store::card::get_card_record_tx(
        &mut tx,
        seeded.tenant,
        Uuid::parse_str(&incident).unwrap(),
    )
    .await
    .expect("read the incident")
    .expect("the incident exists");
    let mitigation = &card.meta["mitigation"];
    assert_eq!(mitigation["action"], "ops.k8s_scale");
    assert_eq!(mitigation["action_version"], 1);
    assert!(
        mitigation["approval_id"].is_string(),
        "the record names the approval: {mitigation}"
    );
    assert!(
        mitigation["approvers"]
            .as_array()
            .is_some_and(|a| !a.is_empty()),
        "the record names the approver: {mitigation}"
    );
    assert_eq!(
        mitigation["read_back"]["checks"][0]["name"],
        "spec_replicas"
    );
    assert!(
        mitigation["read_back"]["checks"][0]["ok"]
            .as_bool()
            .unwrap_or(false),
        "the read-back check passed: {mitigation}"
    );
}

// ── P1.3 — one linked postmortem, a kata candidate only when systemic ───────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_incident_resolves_with_a_linked_postmortem() {
    let _env = env_lock().await;
    let (pg, running, seeded, board, lane) = fixture().await;
    let (base, _patches) = stub_api().await;
    support::set_env("OPS_API_URL", &base);
    support::set_env("OPS_TOKEN", "test-token");
    let runbook = publish_runbook(&running, "ops.test.crash_loop").await;
    let incident = open_incident(&running, &board, &lane, "sev2").await;
    let (status, body) = triage(&running, &incident, &runbook).await;
    assert_eq!(status, 200, "{body}");
    let input = json!({"incident_id": incident, "action": "ops.k8s_scale", "input": scale_input()});
    let (status, body) = running
        .invoke_gated(&pg, seeded.tenant, "ops.mitigate", TOKEN, input, None)
        .await;
    assert_eq!(status, 200, "{body}");

    // A non-systemic finding writes the postmortem and opens no kata.
    let (status, body) = running
        .invoke(
            "ops.postmortem",
            TOKEN,
            json!({
                "incident_id": incident,
                "evidence": {"pod": "conveyor-abc", "log_excerpt": "OOMKilled"},
                "postmortem": {"title": "OOM after the roll", "body": "Blameless body.",
                               "systemic": false},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let incident_out = output(&body);
    assert_eq!(incident_out["state"], "mitigated");
    let asset = incident_out["postmortem_asset_id"]
        .as_str()
        .expect("asset")
        .to_owned();
    assert!(incident_out["kata_candidate_id"].is_null());

    // The resolution follows its postmortem.
    let (status, body) = running
        .invoke(
            "ops.resolve",
            TOKEN,
            json!({"incident_id": incident}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "resolved");
    assert!(output(&body)["resolved_at"].is_string());

    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let found =
        store::governance::get_asset_tx(&mut tx, seeded.tenant, Uuid::parse_str(&asset).unwrap())
            .await
            .expect("read the postmortem");
    assert!(found.is_some(), "the postmortem governed asset exists");
    assert!(
        store::card::get_card_record_tx(
            &mut tx,
            seeded.tenant,
            Uuid::parse_str(&incident).unwrap()
        )
        .await
        .expect("read the incident")
        .expect("the incident")
        .meta["resolved_at"]
            .is_string(),
        "the incident carries resolved_at"
    );

    // A second postmortem and a second resolution are both refused.
    let (status, body) = running
        .invoke(
            "ops.postmortem",
            TOKEN,
            json!({
                "incident_id": incident,
                "evidence": {},
                "postmortem": {"title": "Again", "body": "No."},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    let (status, body) = running
        .invoke(
            "ops.resolve",
            TOKEN,
            json!({"incident_id": incident}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_systemic_finding_opens_exactly_one_kata() {
    let _env = env_lock().await;
    let (pg, running, seeded, board, lane) = fixture().await;
    let (base, _patches) = stub_api().await;
    support::set_env("OPS_API_URL", &base);
    support::set_env("OPS_TOKEN", "test-token");
    publish_kata(&running).await;
    let runbook = publish_runbook(&running, "ops.test.crash_loop").await;
    let incident = open_incident(&running, &board, &lane, "sev1").await;
    let (status, body) = triage(&running, &incident, &runbook).await;
    assert_eq!(status, 200, "{body}");
    let input = json!({"incident_id": incident, "action": "ops.k8s_restart",
                       "input": {"namespace": "conveyor", "deployment": "conveyor"}});
    let (status, body) = running
        .invoke_gated(&pg, seeded.tenant, "ops.mitigate", TOKEN, input, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "ops.postmortem",
            TOKEN,
            json!({
                "incident_id": incident,
                "evidence": {"finding": "the image roll removed the readiness probe"},
                "postmortem": {"title": "Systemic", "body": "The roll pattern is unsafe.",
                               "systemic": true},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        output(&body)["kata_candidate_id"].is_string(),
        "a systemic finding opens exactly one kata: {body}"
    );
    let (status, body) = running
        .invoke(
            "ops.resolve",
            TOKEN,
            json!({"incident_id": incident}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// v1-w3a-5 — an incident whose fix happened outside conveyor can still be postmortemed and
/// resolved. The mitigation records that no write was required, and the systemic finding opens
/// exactly one kata.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_zero_write_incident_resolves_with_a_postmortem_and_one_kata() {
    let _env = env_lock().await;
    let (pg, running, seeded, board, lane) = fixture().await;
    let (base, patches) = stub_api().await;
    support::set_env("OPS_API_URL", &base);
    support::set_env("OPS_TOKEN", "test-token");
    publish_kata(&running).await;
    let runbook = publish_runbook(&running, "ops.test.crash_loop").await;
    let incident = open_incident(&running, &board, &lane, "sev2").await;
    let (status, body) = triage(&running, &incident, &runbook).await;
    assert_eq!(status, 200, "{body}");

    // The certificate was renewed with the provider's own tooling: no cluster write exists to
    // run, and running one would be a false record.
    let input = json!({
        "incident_id": incident,
        "action": "none",
        "input": null,
        "no_action_required": true,
        "reason": "the certificate was renewed with the provider's own tooling",
    });
    let (status, body) = running
        .invoke_gated(&pg, seeded.tenant, "ops.mitigate", TOKEN, input, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "mitigated");
    assert!(output(&body)["mitigated_at"].is_string());
    assert_eq!(
        patches.load(Ordering::SeqCst),
        0,
        "a no-action mitigation makes no cluster write"
    );

    let (status, body) = running
        .invoke(
            "ops.postmortem",
            TOKEN,
            json!({
                "incident_id": incident,
                "evidence": {"source": "the provider's certificate console"},
                "postmortem": {"title": "Certificate renewed outside conveyor",
                               "body": "Blameless body: no automated rotation exists.",
                               "systemic": true},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        output(&body)["kata_candidate_id"].is_string(),
        "the systemic finding opens exactly one kata: {body}"
    );

    let (status, body) = running
        .invoke(
            "ops.resolve",
            TOKEN,
            json!({"incident_id": incident}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "resolved");
}

// ── P2.2 — the tenant's quorum decides ───────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_tenant_policy_sets_the_quorum() {
    let _env = env_lock().await;
    let (pg, running, seeded, board, lane) = fixture().await;
    let (base, patches) = stub_api().await;
    support::set_env("OPS_API_URL", &base);
    support::set_env("OPS_TOKEN", "test-token");
    let runbook = publish_runbook(&running, "ops.test.crash_loop").await;
    let incident = open_incident(&running, &board, &lane, "sev2").await;
    let (status, body) = triage(&running, &incident, &runbook).await;
    assert_eq!(status, 200, "{body}");
    let input = json!({"incident_id": incident, "action": "ops.k8s_scale", "input": scale_input()});

    // A two-decision gate with one decision stays pending, so the mitigation is refused.
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": "ops.mitigate",
                "kind": "action",
                "action": "ops.mitigate",
                "input": input,
                "required_decisions": 2,
                // The fixture is about the quorum, not evidence; a destructive gate now
                // requires evidence or an explicit waiver.
                "evidence_waiver_reason": "test fixture: the gate's subject is the incident",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let gate = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": gate, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke_approved(
            "ops.mitigate",
            TOKEN,
            input.clone(),
            None,
            Uuid::parse_str(&gate).expect("gate id"),
        )
        .await;
    assert_eq!(status, 403, "one of two decisions must not admit: {body}");
    assert_eq!(
        patches.load(Ordering::SeqCst),
        0,
        "a refused gate reaches no cluster"
    );

    // A one-decision gate with its one decision proceeds.
    let (status, body) = running
        .invoke_gated(&pg, seeded.tenant, "ops.mitigate", TOKEN, input, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(patches.load(Ordering::SeqCst), 1);
}

// ── P3.1 — the four write verbs run and read back ─────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_four_write_verbs_are_callable_and_read_back() {
    let _env = env_lock().await;
    let (pg, running, seeded, board, _lane) = fixture().await;
    let (base, patches) = stub_api().await;
    support::set_env("OPS_API_URL", &base);
    support::set_env("OPS_TOKEN", "test-token");

    // T7 (#958): the cluster writes are toolkit operations. The operator path is `tools.call`
    // under a run's binding — the binding supplies the namespace, so a caller cannot name one —
    // and the broker forwards the verb's own approval to the destination's gate.
    let (status, body) = running
        .invoke("toolkits.publish", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish the embedded toolkits: {body}");
    let board_id = Uuid::parse_str(&board).expect("board id");
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("a scoped write");
    let project_id: Uuid =
        sqlx::query_scalar("SELECT project_id FROM board WHERE id = $1 AND tenant_id = $2")
            .bind(board_id)
            .bind(seeded.tenant_id)
            .fetch_one(&mut *tx)
            .await
            .expect("the fixture board's project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit the run");
    let (status, body) = running
        .invoke(
            "tool_bindings.create",
            TOKEN,
            json!({
                "run_id": run_id,
                "toolkit_key": "ops",
                "effect_ceiling": "destructive",
                "namespace": "conveyor",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "bind the ops toolkit: {body}");

    // The toolkit's tool keys stay canonical (`ops.restart`, ...) while the destination
    // action is `ops.k8s_restart`; the gate and dry-run record name the action.
    let cases = [
        (
            "ops.restart",
            "ops.k8s_restart",
            json!({"namespace": "conveyor", "deployment": "conveyor", "dry_run": false}),
            "restarted_at_annotation",
        ),
        ("ops.scale", "ops.k8s_scale", scale_input(), "spec_replicas"),
        (
            "ops.rollback",
            "ops.k8s_rollback",
            json!({"namespace": "conveyor", "deployment": "conveyor",
                   "revision": 1, "dry_run": false}),
            "pod_template_restored",
        ),
        (
            "ops.flag_flip",
            "ops.k8s_flag_flip",
            json!({"namespace": "conveyor", "deployment": "conveyor", "container": "serve",
                   "flag": "FEATURE_X", "value": "on", "dry_run": false}),
            "env_value",
        ),
    ];
    for (tool, action, input, check) in cases {
        let gate =
            support::approved_gate(&pg, seeded.tenant, &running, TOKEN, action, &input).await;
        let (status, body) = running
            .invoke_approved_keyed(
                "tools.call",
                TOKEN,
                json!({"run_id": run_id, "tool": tool, "input": input}),
                &format!("four-verbs:{tool}"),
                gate,
            )
            .await;
        assert_eq!(status, 200, "{tool}: {body}");
        let checks = output(&body)["checks"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(
            checks.iter().any(|c| c["name"] == check && c["ok"] == true),
            "{tool}: the read-back {check} did not pass: {body}"
        );
    }
    assert_eq!(
        patches.load(Ordering::SeqCst),
        4,
        "each verb made exactly one cluster write"
    );
}

// ── P3.2 — a verb outside the four is refused ─────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_undeclared_verb_is_refused() {
    let _env = env_lock().await;
    let (_pg, running, _seeded, board, lane) = fixture().await;
    let (base, patches) = stub_api().await;
    support::set_env("OPS_API_URL", &base);
    support::set_env("OPS_TOKEN", "test-token");
    let runbook = publish_runbook(&running, "ops.test.crash_loop").await;
    let incident = open_incident(&running, &board, &lane, "sev2").await;
    let (status, body) = triage(&running, &incident, &runbook).await;
    assert_eq!(status, 200, "{body}");
    let input = json!({
        "incident_id": incident,
        "action": "ops.secret_read",
        "input": {"namespace": "conveyor"},
    });
    // The gate's own target cannot be composed for an undeclared verb, so no approval can even
    // be requested for it — the closed set is enforced before the handler is reachable.
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({"gate": "ops.mitigate", "kind": "action", "action": "ops.mitigate",
                   "input": input}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(body.to_string().contains("not one of"), "{body}");
    // The same refusal happens before any approval check: the target cannot be composed, so the
    // call never reaches the handler and never touches the cluster.
    let (status, body) = running
        .invoke("ops.mitigate", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(patches.load(Ordering::SeqCst), 0);
}

// ── the T7 work packages (#4125, #4126) ───────────────────────────────────────────────────

/// The architecture contract the family is reviewed against.
const CONTRACT: &str =
    include_str!("../../../docs/plans/architecture/services/AS-30-operations.md");

/// The tables the engine writes for every action, whichever family it belongs to.
const ENGINE_TABLES: [&str; 3] = ["action_invocation", "audit_event", "event"];

/// The body rows of the contract's one table with this header, as trimmed cells.
fn contract_rows(header: &str) -> Vec<Vec<String>> {
    let (_, after) = CONTRACT
        .split_once(header)
        .unwrap_or_else(|| panic!("the contract has no table headed {header}"));
    let rows: Vec<Vec<String>> = after
        .lines()
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .map(|line| {
            line.trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().to_owned())
                .collect()
        })
        .collect();
    assert!(!rows.is_empty(), "the table headed {header} is empty");
    rows
}

/// The contract's actions, each with its declared effect.
fn contract_effects() -> std::collections::BTreeMap<String, String> {
    let mut effects = std::collections::BTreeMap::new();
    for row in contract_rows("| Effect | Actions |") {
        for name in row[1].split(',') {
            let name = name.trim().trim_matches('`').to_owned();
            let previous = effects.insert(name.clone(), row[0].clone());
            assert!(previous.is_none(), "the contract lists {name} twice");
        }
    }
    effects
}

/// The tables the contract declares.
fn contract_tables() -> std::collections::BTreeSet<String> {
    contract_rows("| Table | Use |")
        .into_iter()
        .map(|row| row[0].trim_matches('`').to_owned())
        .collect()
}

/// One call straight into the engine on `pool`, in the engine's own lane.
async fn engine_call(
    pool: &sqlx::PgPool,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
    approval_id: Option<Uuid>,
) -> Result<Value, conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        pool,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: conveyor_auth::Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Internal,
            request_id: Some("rid-t7-work-packages".to_owned()),
            trace_id: Some("trace-t7-work-packages".to_owned()),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None::<conveyor_actions::UsageContext>,
        },
    )
    .await
    .map(|outcome| output(&outcome.body).clone())
}

/// What the lifecycle needs before it can run: a lane, a runbook, and a triaged incident with an
/// approved no-action mitigation.
struct Prepared {
    pg: support::Pg,
    seeded: support::Seeded,
    board: String,
    lane: String,
    runbook: String,
    incident: String,
    mitigation: Value,
    gate: Uuid,
}

async fn prepared() -> Prepared {
    let (pg, running, seeded, board, lane) = fixture().await;
    let runbook = publish_runbook(&running, "ops.test.crash_loop").await;
    let incident = open_incident(&running, &board, &lane, "sev2").await;
    let (status, body) = triage(&running, &incident, &runbook).await;
    assert_eq!(status, 200, "{body}");
    let mitigation = json!({
        "incident_id": incident,
        "action": "none",
        "input": null,
        "no_action_required": true,
        "reason": "the provider restored the service",
    });
    let gate = support::approved_gate(
        &pg,
        seeded.tenant,
        &running,
        TOKEN,
        "ops.mitigate",
        &mitigation,
    )
    .await;
    running.shutdown().await;
    Prepared {
        pg,
        seeded,
        board,
        lane,
        runbook,
        incident,
        mitigation,
        gate,
    }
}

/// Every step of the incident lifecycle, on `pool`.
async fn run_lifecycle(pool: &sqlx::PgPool, prepared: &Prepared) {
    let call = |action: &'static str, input: Value, gate: Option<Uuid>| async move {
        engine_call(pool, &prepared.seeded, action, input, gate)
            .await
            .unwrap_or_else(|error| panic!("{action}: {} {}", error.code, error.detail))
    };
    let opened = call(
        "ops.incident",
        json!({"board_id": prepared.board, "list_id": prepared.lane,
               "service": "conveyor", "severity": "sev3"}),
        None,
    )
    .await;
    assert_eq!(opened["state"], "open", "{opened}");
    let triaged = call(
        "ops.triage",
        json!({"incident_id": opened["id"], "severity": "sev2",
               "runbook_procedure_id": prepared.runbook}),
        None,
    )
    .await;
    assert_eq!(triaged["state"], "triaged", "{triaged}");
    let mitigated = call(
        "ops.mitigate",
        prepared.mitigation.clone(),
        Some(prepared.gate),
    )
    .await;
    assert_eq!(mitigated["state"], "mitigated", "{mitigated}");
    let written = call(
        "ops.postmortem",
        json!({
            "incident_id": prepared.incident,
            "evidence": {"source": "the provider's status page"},
            "postmortem": {"title": "Provider outage", "body": "Blameless body.",
                           "systemic": false},
        }),
        None,
    )
    .await;
    assert!(written["postmortem_asset_id"].is_string(), "{written}");
    let resolved = call(
        "ops.resolve",
        json!({"incident_id": prepared.incident}),
        None,
    )
    .await;
    assert_eq!(resolved["state"], "resolved", "{resolved}");
}

/// #4125 — the contract's actions and effects are the running registry's, and the engine refuses
/// each action the contract calls destructive when the call names no approval.
///
/// @verify=t7-wp0.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_running_registry_matches_the_operations_contract() {
    let _env = env_lock().await;
    let declared = contract_effects();
    let registered: std::collections::BTreeMap<String, String> = conveyor_actions::registry()
        .iter()
        .filter(|spec| spec.name.starts_with("ops."))
        .map(|spec| (spec.name.to_string(), spec.effect.as_str().to_owned()))
        .collect();
    assert_eq!(declared, registered, "contract (left) and registry (right)");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let object = json!({"namespace": "conveyor", "deployment": "conveyor"});
    let with = |extra: Value| {
        let mut input = object.clone();
        merge(&mut input, &extra);
        input
    };
    for (action, _) in declared
        .iter()
        .filter(|(_, effect)| *effect == "destructive")
    {
        let input = match action.as_str() {
            "ops.k8s_restart" => object.clone(),
            "ops.k8s_scale" => with(json!({"replicas": 3})),
            "ops.k8s_rollback" => with(json!({"revision": 1})),
            "ops.k8s_flag_flip" => {
                with(json!({"container": "serve", "flag": "FEATURE_X", "value": "on"}))
            }
            "ops.host_restart_unit" => json!({"host": "host-a", "unit": "unit-a"}),
            "ops.mitigate" => json!({
                "incident_id": Uuid::now_v7(), "action": "ops.k8s_restart", "input": object,
            }),
            other => panic!("{other} is destructive in the contract and has no refusal case here"),
        };
        let error = engine_call(&pg.runtime, &seeded, action, input, None)
            .await
            .expect_err("a destructive action without an approval is refused");
        assert_eq!(error.status, 403, "{action}: {}", error.detail);
        assert_eq!(error.code, "approval_required", "{action}");
    }
}

/// #4125 — every table the contract declares exists in a migrated database, and the incident
/// lifecycle writes only declared tables, beside the engine's own ledger and outbox.
///
/// A row this phase inserted or updated carries a transaction id at or after the phase's first
/// one, so the written tables are read from the rows themselves.
///
/// @verify=t7-wp0.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_incident_lifecycle_writes_only_the_contract_tables() {
    let _env = env_lock().await;
    let prepared = prepared().await;
    let pg = &prepared.pg;
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class c
           JOIN pg_namespace n ON n.oid = c.relnamespace
          WHERE n.nspname = 'public' AND c.relkind = 'r' ORDER BY 1",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the catalog");
    let declared = contract_tables();
    let missing: Vec<&String> = declared.iter().filter(|t| !tables.contains(t)).collect();
    assert!(
        missing.is_empty(),
        "declared, but absent from the database: {missing:?}"
    );

    let first: i64 = sqlx::query_scalar("SELECT pg_current_xact_id()::text::bigint")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the phase's first transaction id");
    run_lifecycle(&pg.runtime, &prepared).await;

    let mut written = std::collections::BTreeSet::new();
    for table in tables {
        let touched: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT EXISTS (SELECT 1 FROM public.\"{table}\" WHERE xmin::text::bigint >= $1)"
        )))
        .bind(first)
        .fetch_one(&pg.super_pool)
        .await
        .unwrap_or_else(|error| panic!("read {table}: {error}"));
        if touched {
            written.insert(table);
        }
    }
    for table in ["card", "governed_asset", "revision"] {
        assert!(
            written.contains(table),
            "{table} was not written: {written:?}"
        );
    }
    let undeclared: Vec<&String> = written
        .iter()
        .filter(|t| !declared.contains(*t) && !ENGINE_TABLES.contains(&t.as_str()))
        .collect();
    assert!(
        undeclared.is_empty(),
        "written, but not in the contract: {undeclared:?}"
    );
}

/// #4126 — the family runs on the engine's connections alone. They are opened first; then the
/// database refuses every new connection and the process carries no database address, so an
/// action that opened a connection of its own would fail.
///
/// @verify=t7-wp1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_operations_family_opens_no_connection_of_its_own() {
    let _env = env_lock().await;
    let prepared = prepared().await;
    let pg = &prepared.pg;
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(4)
        .idle_timeout(None)
        .max_lifetime(None)
        .connect(&pg.runtime_url)
        .await
        .expect("the engine's pool");
    let mut held = Vec::new();
    for _ in 0..4 {
        held.push(pool.acquire().await.expect("open every pool connection"));
    }
    drop(held);
    for key in [
        "DATABASE_URL",
        "DATABASE_MIGRATE_URL",
        "DATABASE_LISTEN_URL",
        "OPS_API_URL",
        "OPS_TOKEN",
        "KUBERNETES_SERVICE_HOST",
        "KUBERNETES_SERVICE_PORT",
    ] {
        support::unset_env(key);
    }
    // PostgreSQL refuses this for the session's own database, so it runs from the admin one.
    let admin = sqlx::PgPool::connect(&pg.server_base)
        .await
        .expect("the admin database");
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "ALTER DATABASE \"{}\" WITH ALLOW_CONNECTIONS false",
        pg.name
    )))
    .execute(&admin)
    .await
    .expect("close the database to new connections");
    admin.close().await;
    let refused = <sqlx::PgConnection as sqlx::Connection>::connect(&pg.runtime_url)
        .await
        .expect_err("control: a new connection must be refused");
    assert!(
        refused
            .to_string()
            .contains("not currently accepting connections"),
        "control: refused for another reason: {refused}"
    );

    run_lifecycle(&pool, &prepared).await;
    for read in ["ops.metrics", "ops.stack", "ops.dependency_health"] {
        engine_call(&pool, &prepared.seeded, read, json!({}), None)
            .await
            .unwrap_or_else(|error| panic!("{read}: {} {}", error.code, error.detail));
    }
    // These two reach their own dependency's refusal, not a database error.
    let host = engine_call(
        &pool,
        &prepared.seeded,
        "ops.host_status",
        json!({"host": "host-a", "unit": "unit-a"}),
        None,
    )
    .await
    .expect_err("the host is not registered");
    assert_eq!(host.code, "host_not_registered", "{}", host.detail);
    let pods = engine_call(
        &pool,
        &prepared.seeded,
        "ops.k8s_pods",
        json!({"namespace": "conveyor"}),
        None,
    )
    .await
    .expect_err("no cluster is configured");
    assert_eq!(pods.code, "action-service-unconfigured", "{}", pods.detail);
}
