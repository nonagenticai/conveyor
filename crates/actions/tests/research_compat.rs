//! R9-B (#3423) — the `apps/scientific` evidence-review compatibility actions.
//!
//! @verify=R9.4 the reviewer queue projection action blinds another seat's decision.
//! @verify=R9.5 an import batch imports valid records and quarantines invalid ones with typed
//! refusals on bad input and on denied identifiers.
//! @verify=R9.6 export refuses an unpublished output (`422 output_not_published`) and a missing
//! row is `404`.
//! @verify=R12.3 `research.screen_stages` projects stages and completion and 404s an unknown
//! protocol version; `research.evidence_snapshot` creates and get/list read back;
//! `research.dedupe_run`/`research.dedupe_runs` round-trip; `research.object_revise` opens the
//! observation/claim supersede gate for an accepted pair (nothing written until decided), 404s
//! an unknown target and 409s a non-accepted successor.

use crate::support;

use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl Fixture {
    async fn new(slug: &str) -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, slug, "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, TOKEN, input, None, None, None)
            .await
    }

    async fn seed_project(&self, key: &str) -> Uuid {
        let programme: Uuid = sqlx::query_scalar(
            "INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(format!("Programme {key}"))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed programme");
        sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id)
             VALUES ($1, $2, 'Research project', $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(key)
        .bind(programme)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed project")
    }

    async fn seed_protocol_version(&self, project: Uuid, key: &str) -> Uuid {
        let definition = json!({"question": "Does it work?"});
        self.seed_protocol_version_with_definition(project, key, definition)
            .await
    }

    async fn seed_protocol_version_with_definition(
        &self,
        project: Uuid,
        key: &str,
        definition: Value,
    ) -> Uuid {
        let protocol_id: Uuid = sqlx::query_scalar(
            "INSERT INTO research_protocol (tenant_id, key, title, project_id)
             VALUES ($1, $2, 'Research protocol', $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(key)
        .bind(project)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed protocol");
        let hash = content_hash(&definition);
        sqlx::query_scalar(
            "INSERT INTO research_protocol_version
                 (tenant_id, protocol_id, version_no, definition, content_hash, status)
             VALUES ($1, $2, 1, $3, $4, 'draft') RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(protocol_id)
        .bind(&definition)
        .bind(&hash)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed protocol version")
    }

    /// One evidence row over a seeded research source, with its pinned content hash.
    async fn seed_evidence(&self) -> Uuid {
        let hash = content_hash(&json!({"title": "Trial record"}));
        let source_id: Uuid = sqlx::query_scalar(
            "INSERT INTO research_source (tenant_id, kind, title, content_hash)
             VALUES ($1, 'other', 'Trial record', $2) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(&hash)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed research source");
        sqlx::query_scalar(
            "INSERT INTO research_evidence (tenant_id, research_source_id, locator, content_hash)
             VALUES ($1, $2, 'p. 12', $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(source_id)
        .bind(&hash)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed research evidence")
    }

    async fn seed_approval(&self, gate: &str) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, gate, kind, status)
             VALUES ($1, $2, 'gate', 'approved') RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(gate)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed approval")
    }

    async fn seed_accepted_observation(
        &self,
        version: Uuid,
        evidence: Uuid,
        approval: Uuid,
        value: i64,
    ) -> Uuid {
        let hash = content_hash(&json!({
            "protocol_version_id": version,
            "subject": "intervention:telemonitoring",
            "field": "mean_sbp_mmhg",
            "value": value,
        }));
        sqlx::query_scalar(
            "INSERT INTO research_observation
                 (tenant_id, protocol_version_id, evidence_id, subject, field, value,
                  content_hash, state, proposed_by_kind, accepted_by, accepted_at, approval_id)
             VALUES ($1, $2, $3, 'intervention:telemonitoring', 'mean_sbp_mmhg', $4, $5,
                     'accepted', 'user', $6, now(), $7)
             RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(version)
        .bind(evidence)
        .bind(json!(value))
        .bind(&hash)
        .bind(self.seeded.user_id)
        .bind(approval)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed accepted observation")
    }

    async fn seed_proposed_observation(&self, version: Uuid, evidence: Uuid, value: i64) -> Uuid {
        let hash = content_hash(&json!({
            "protocol_version_id": version,
            "subject": "intervention:telemonitoring",
            "field": "mean_sbp_mmhg",
            "value": value,
        }));
        sqlx::query_scalar(
            "INSERT INTO research_observation
                 (tenant_id, protocol_version_id, evidence_id, subject, field, value,
                  content_hash, state, proposed_by_kind)
             VALUES ($1, $2, $3, 'intervention:telemonitoring', 'mean_sbp_mmhg', $4, $5,
                     'proposed', 'user')
             RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(version)
        .bind(evidence)
        .bind(json!(value))
        .bind(&hash)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed proposed observation")
    }

    async fn seed_accepted_claim(&self, version: Uuid, approval: Uuid, statement: &str) -> Uuid {
        let hash = content_hash(&json!({"statement": statement}));
        sqlx::query_scalar(
            "INSERT INTO research_claim
                 (tenant_id, protocol_version_id, kind, statement, assertion_basis,
                  content_hash, state, proposed_by_kind, accepted_by, accepted_at, approval_id)
             VALUES ($1, $2, 'finding', $3, 'evidence', $4, 'accepted', 'user', $5, now(), $6)
             RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(version)
        .bind(statement)
        .bind(&hash)
        .bind(self.seeded.user_id)
        .bind(approval)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed accepted claim")
    }

    async fn seed_proposed_claim(&self, version: Uuid, statement: &str) -> Uuid {
        let hash = content_hash(&json!({"statement": statement}));
        sqlx::query_scalar(
            "INSERT INTO research_claim
                 (tenant_id, protocol_version_id, kind, statement, assertion_basis,
                  content_hash, state, proposed_by_kind)
             VALUES ($1, $2, 'finding', $3, 'evidence', $4, 'proposed', 'user')
             RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(version)
        .bind(statement)
        .bind(&hash)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed proposed claim")
    }

    async fn seed_prepared_output(&self, project: Uuid, version: Uuid, key: &str) -> Uuid {
        let snapshot = json!({"schema": "conveyor.research.output_snapshot/1", "key": key});
        let snapshot_hash = content_hash(&snapshot);
        sqlx::query_scalar(
            "INSERT INTO research_output
                 (tenant_id, project_id, protocol_version_id, snapshot, snapshot_hash,
                  template_name)
             VALUES ($1, $2, $3, $4, $5, 'default') RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(project)
        .bind(version)
        .bind(&snapshot)
        .bind(&snapshot_hash)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed prepared output")
    }
}

/// R9.5 — a mixed import batch imports valid records, quarantines invalid ones, and refuses
/// bad input and denied identifiers before writing anything.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_import_batch_action_imports_and_quarantines() {
    let fixture = Fixture::new("research-compat-import-action").await;
    let project = fixture.seed_project("import-action").await;
    let version = fixture
        .seed_protocol_version(project, "import-action")
        .await;

    let (status, body) = fixture
        .invoke(
            "research.import_create",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "source_system": "pubmed",
                "records": [
                    {"kind": "journal_article", "title": "Valid record",
                     "meta": {"doi": "10.1000/valid"}},
                    {"kind": "journal_article", "meta": {"doi": "10.1000/no-title"}}
                ]
            }),
        )
        .await;
    assert_eq!(status, 201, "research.import_create: {body}");
    let out = output(&body);
    assert_eq!(out["batch"]["record_count"], 2);
    assert_eq!(out["batch"]["imported_count"], 1);
    assert_eq!(out["batch"]["quarantined_count"], 1);
    assert_eq!(out["batch"]["created_by_kind"], "user");
    let batch_id = out["batch"]["id"].as_str().expect("batch id").to_owned();

    let (status, body) = fixture
        .invoke("research.import_get", json!({"batch_id": batch_id}))
        .await;
    assert_eq!(status, 200, "research.import_get: {body}");
    assert_eq!(
        output(&body)["records"].as_array().expect("records").len(),
        2
    );

    let (status, body) = fixture
        .invoke("research.quarantine_list", json!({"batch_id": batch_id}))
        .await;
    assert_eq!(status, 200, "research.quarantine_list: {body}");
    let quarantined = output(&body)["records"].as_array().expect("quarantine");
    assert_eq!(quarantined.len(), 1);
    assert_eq!(quarantined[0]["quarantine_reason"], "missing_title");

    let (status, body) = fixture.invoke("research.quarantine_list", json!({})).await;
    assert_eq!(
        status, 422,
        "an unscoped quarantine list is refused: {body}"
    );

    // The derive denylist refuses a denied identifier in any research.* input before storage.
    let (status, body) = fixture
        .invoke(
            "research.import_create",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "source_system": "pubmed",
                "records": [
                    {"title": "Denied", "meta": {"note": "research_recommendation"}}
                ]
            }),
        )
        .await;
    assert_eq!(status, 422, "denylist refusal: {body}");
    assert_eq!(body["type"], "regulatory_model_denied", "{body}");
}

/// R9.4 — the reviewer queue action answers the projection and refuses an unknown protocol.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_screening_queue_action_projects_and_blinds() {
    let fixture = Fixture::new("research-compat-queue-action").await;
    let project = fixture.seed_project("queue-action").await;
    let version = fixture.seed_protocol_version(project, "queue-action").await;

    let (status, body) = fixture
        .invoke(
            "research.screen_queue",
            json!({"protocol_version_id": version}),
        )
        .await;
    assert_eq!(status, 200, "research.screen_queue: {body}");
    let out = output(&body);
    assert_eq!(out["completed"], false);
    assert_eq!(out["blinded"], true, "no aggregate while blinded");
    assert_eq!(out["assignments"].as_array().expect("assignments").len(), 0);
    assert_eq!(out["stages"].as_array().expect("stages").len(), 0);

    let (status, body) = fixture
        .invoke(
            "research.screen_queue",
            json!({"protocol_version_id": Uuid::now_v7()}),
        )
        .await;
    assert_eq!(
        status, 404,
        "an unknown protocol version is not found: {body}"
    );

    let (status, body) = fixture
        .invoke(
            "research.screen_queue",
            json!({"protocol_version_id": version, "stage": "full-text"}),
        )
        .await;
    assert_eq!(
        status, 422,
        "a stage outside the vocabulary is refused: {body}"
    );
}

/// R9.6 — export refuses an unpublished output and a missing row; verify refuses a missing row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn export_and_verify_refuse_unpublished_and_missing_rows() {
    let fixture = Fixture::new("research-compat-export-action").await;
    let project = fixture.seed_project("export-action").await;
    let version = fixture
        .seed_protocol_version(project, "export-action")
        .await;
    let prepared = fixture
        .seed_prepared_output(project, version, "prepared")
        .await;

    let (status, body) = fixture
        .invoke("research.output_export", json!({"output_id": prepared}))
        .await;
    assert_eq!(status, 422, "an unpublished output is refused: {body}");
    assert_eq!(body["type"], "output_not_published", "{body}");

    let (status, body) = fixture
        .invoke(
            "research.output_export",
            json!({"output_id": Uuid::now_v7()}),
        )
        .await;
    assert_eq!(status, 404, "an unknown output is not found: {body}");

    let (status, body) = fixture
        .invoke(
            "research.export_verify",
            json!({"export_id": Uuid::now_v7()}),
        )
        .await;
    assert_eq!(status, 404, "an unknown export is not found: {body}");
}

/// R12.3 — `research.screen_stages` returns the protocol version's stages and completion, and
/// refuses an unknown protocol version.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn screen_stages_action_projects_stages_and_refuses_unknown_protocol() {
    let fixture = Fixture::new("research-compat-stages-action").await;
    let project = fixture.seed_project("stages-action").await;
    let definition = json!({
        "question": "Does it work?",
        "screening": {
            "stages": ["title_abstract", "full_text"],
            "reviewers_required": 2
        }
    });
    let version = fixture
        .seed_protocol_version_with_definition(project, "stages-action", definition)
        .await;

    let (status, body) = fixture
        .invoke(
            "research.screen_stages",
            json!({"protocol_version_id": version}),
        )
        .await;
    assert_eq!(status, 200, "research.screen_stages: {body}");
    let out = output(&body);
    assert_eq!(out["completed"], false);
    assert_eq!(out["count"], 2);
    let stages = out["stages"].as_array().expect("stages");
    assert_eq!(stages.len(), 2);
    assert_eq!(stages[0]["stage"], "title_abstract");
    assert_eq!(stages[0]["reviewers_required"], 2);
    assert_eq!(stages[0]["total"], 0);
    assert_eq!(stages[0]["decided"], 0);
    assert_eq!(stages[0]["pending"], 0);
    assert_eq!(stages[1]["stage"], "full_text");
    assert_eq!(stages[1]["reviewers_required"], 2);

    let (status, body) = fixture
        .invoke(
            "research.screen_stages",
            json!({"protocol_version_id": Uuid::now_v7()}),
        )
        .await;
    assert_eq!(
        status, 404,
        "an unknown protocol version is not found: {body}"
    );
}

/// R12.3 — `research.evidence_snapshot` pins the accepted spine and get/list read it back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn evidence_snapshot_actions_create_and_read_back() {
    let fixture = Fixture::new("research-compat-snapshot-action").await;
    let project = fixture.seed_project("snapshot-action").await;
    let version = fixture
        .seed_protocol_version(project, "snapshot-action")
        .await;
    let evidence = fixture.seed_evidence().await;
    let approval = fixture.seed_approval("research.observation.accept").await;
    let observation = fixture
        .seed_accepted_observation(version, evidence, approval, 1)
        .await;

    let (status, body) = fixture
        .invoke(
            "research.evidence_snapshot",
            json!({"protocol_version_id": version, "intended_use": "submission"}),
        )
        .await;
    assert_eq!(status, 201, "research.evidence_snapshot: {body}");
    let out = output(&body);
    let snapshot_id = out["id"].as_str().expect("snapshot id").to_owned();
    let snapshot_hash = out["content_hash"].clone();
    assert_eq!(out["protocol_version_id"], json!(version));
    assert_eq!(
        out["manifest"]["schema"],
        "conveyor.research.evidence_snapshot/1"
    );
    assert_eq!(out["manifest"]["intended_use"], "submission");
    assert_eq!(out["manifest"]["observations"][0]["id"], json!(observation));
    assert_eq!(out["member_count"], 2);
    assert_eq!(out["created_by_kind"], "user");
    assert_eq!(out["content_hash"], json!(content_hash(&out["manifest"])));

    let (status, body) = fixture
        .invoke(
            "research.evidence_snapshot_get",
            json!({"snapshot_id": snapshot_id}),
        )
        .await;
    assert_eq!(status, 200, "research.evidence_snapshot_get: {body}");
    assert_eq!(output(&body)["id"], snapshot_id.as_str());
    assert_eq!(output(&body)["content_hash"], snapshot_hash);
    assert_eq!(output(&body)["member_count"], 2);

    let (status, body) = fixture
        .invoke(
            "research.evidence_snapshot_list",
            json!({"protocol_version_id": version}),
        )
        .await;
    assert_eq!(status, 200, "research.evidence_snapshot_list: {body}");
    let items = output(&body)["items"].as_array().expect("snapshot items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], snapshot_id.as_str());
    assert_eq!(items[0]["content_hash"], snapshot_hash);

    let (status, body) = fixture
        .invoke(
            "research.evidence_snapshot_get",
            json!({"snapshot_id": Uuid::now_v7()}),
        )
        .await;
    assert_eq!(status, 404, "an unknown snapshot is not found: {body}");
}

/// R12.3 — `research.dedupe_run` records a hashed pass and `research.dedupe_runs` lists it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dedupe_run_actions_round_trip() {
    let fixture = Fixture::new("research-compat-dedupe-action").await;
    let project = fixture.seed_project("dedupe-action").await;
    let version = fixture
        .seed_protocol_version(project, "dedupe-action")
        .await;
    let config = json!({"threshold": 0.9, "fields": ["title", "doi"]});

    let (status, body) = fixture
        .invoke(
            "research.dedupe_run",
            json!({"protocol_version_id": version, "config": config.clone()}),
        )
        .await;
    assert_eq!(status, 201, "research.dedupe_run: {body}");
    let out = output(&body);
    let run_id = out["id"].as_str().expect("run id").to_owned();
    assert_eq!(out["protocol_version_id"], json!(version));
    assert_eq!(out["config"], config);
    assert_eq!(out["config_hash"], json!(content_hash(&config)));
    assert_eq!(out["candidate_count"], 0);
    assert_eq!(out["cluster_count"], 0);
    assert_eq!(out["created_by_kind"], "user");

    let (status, body) = fixture
        .invoke(
            "research.dedupe_runs",
            json!({"protocol_version_id": version}),
        )
        .await;
    assert_eq!(status, 200, "research.dedupe_runs: {body}");
    let items = output(&body)["items"].as_array().expect("dedupe runs");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], run_id.as_str());
    assert_eq!(items[0]["config_hash"], json!(content_hash(&config)));

    let (status, body) = fixture
        .invoke(
            "research.dedupe_run",
            json!({"protocol_version_id": version, "config": "not an object"}),
        )
        .await;
    assert_eq!(status, 422, "a non-object config is refused: {body}");
}

/// R12.3 — `research.object_revise` opens only the observation/claim supersede gate for an
/// accepted pair, writes nothing until decided, 404s an unknown target and 409s a non-accepted
/// successor.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn object_revise_opens_the_supersede_gate_and_refuses_bad_pairs() {
    let fixture = Fixture::new("research-compat-object-revise-action").await;
    let project = fixture.seed_project("object-revise-action").await;
    let version = fixture
        .seed_protocol_version(project, "object-revise-action")
        .await;
    let evidence = fixture.seed_evidence().await;
    let observation_approval = fixture.seed_approval("research.observation.accept").await;
    let observation = fixture
        .seed_accepted_observation(version, evidence, observation_approval, 1)
        .await;
    let observation_successor = fixture
        .seed_accepted_observation(version, evidence, observation_approval, 2)
        .await;
    let proposed_observation = fixture
        .seed_proposed_observation(version, evidence, 3)
        .await;
    let claim_approval = fixture.seed_approval("research.claim.accept").await;
    let claim = fixture
        .seed_accepted_claim(version, claim_approval, "Version one finding.")
        .await;
    let claim_successor = fixture
        .seed_accepted_claim(version, claim_approval, "Version two finding.")
        .await;
    let proposed_claim = fixture
        .seed_proposed_claim(version, "Version three finding.")
        .await;

    // An accepted observation pair opens the observation supersede gate; nothing moves yet.
    let (status, body) = fixture
        .invoke(
            "research.object_revise",
            json!({
                "target_id": observation,
                "successor_id": observation_successor,
                "reason": "corrected value"
            }),
        )
        .await;
    assert_eq!(status, 200, "observation revise: {body}");
    let out = output(&body);
    assert_eq!(out["gate"], "research.observation.supersede");
    assert_eq!(out["status"], "pending");
    assert_eq!(
        out["target"],
        json!(format!("research_observation/{observation}"))
    );
    let approval_id = out["approval_id"].as_str().expect("approval id").to_owned();
    let (gate, approval_status): (String, String) =
        sqlx::query_as("SELECT gate, status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(Uuid::parse_str(&approval_id).expect("approval uuid"))
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("read the observation supersede gate");
    assert_eq!(gate, "research.observation.supersede");
    assert_eq!(approval_status, "pending");
    let (observation_state, observation_superseded_by): (String, Option<Uuid>) = sqlx::query_as(
        "SELECT state, superseded_by FROM research_observation
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(observation)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("read the target observation");
    assert_eq!(
        observation_state, "accepted",
        "the target stays accepted until the gate is decided"
    );
    assert!(observation_superseded_by.is_none());

    // An accepted claim pair opens the claim supersede gate; nothing moves yet.
    let (status, body) = fixture
        .invoke(
            "research.object_revise",
            json!({
                "target_id": claim,
                "successor_id": claim_successor,
                "reason": "corrected finding"
            }),
        )
        .await;
    assert_eq!(status, 200, "claim revise: {body}");
    let out = output(&body);
    assert_eq!(out["gate"], "research.claim.supersede");
    assert_eq!(out["status"], "pending");
    assert_eq!(out["target"], json!(format!("research_claim/{claim}")));
    let (claim_state, claim_superseded_by): (String, Option<Uuid>) = sqlx::query_as(
        "SELECT state, superseded_by FROM research_claim WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(claim)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("read the target claim");
    assert_eq!(
        claim_state, "accepted",
        "the target stays accepted until the gate is decided"
    );
    assert!(claim_superseded_by.is_none());

    // An unknown target id is not found.
    let (status, body) = fixture
        .invoke(
            "research.object_revise",
            json!({
                "target_id": Uuid::now_v7(),
                "successor_id": observation_successor
            }),
        )
        .await;
    assert_eq!(status, 404, "an unknown target is not found: {body}");

    // A non-accepted successor is refused by both kinds.
    let (status, body) = fixture
        .invoke(
            "research.object_revise",
            json!({
                "target_id": observation,
                "successor_id": proposed_observation
            }),
        )
        .await;
    assert_eq!(status, 409, "a non-accepted observation successor: {body}");
    assert_eq!(
        body["type"], "observation_supersede_requires_accepted",
        "{body}"
    );
    let (status, body) = fixture
        .invoke(
            "research.object_revise",
            json!({
                "target_id": claim,
                "successor_id": proposed_claim
            }),
        )
        .await;
    assert_eq!(status, 409, "a non-accepted claim successor: {body}");
    assert_eq!(body["type"], "claim_supersede_requires_accepted", "{body}");
}

/// R15.1 — `research.evidence_get` and `research.source_get` refuse display of an explicit
/// `display: false` rights snapshot with `409 rights_denied` while the `restricted` display
/// class stays readable on the gated read surface; `research.output_export` refuses
/// `409 rights_denied` when a referenced evidence snapshot refuses export.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rights_refuse_display_and_export_with_typed_errors() {
    let fixture = Fixture::new("research-rights-action").await;
    let project = fixture.seed_project("rights-action").await;
    let version = fixture
        .seed_protocol_version(project, "rights-action")
        .await;

    // An unrestricted source and evidence read back normally.
    let source_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash, rights)
         VALUES ($1, 'other', 'Open source', $2, $3) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(content_hash(&json!({"title": "Open source"})))
    .bind(json!({"default_display": "internal", "export": true}))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed open source");
    let open_evidence: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, research_source_id, locator, content_hash, rights)
         VALUES ($1, $2, 'p. 1', $3, $4) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(source_id)
    .bind(content_hash(&json!({"evidence": "open"})))
    .bind(json!({"default_display": "internal", "export": true}))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed open evidence");
    let (status, body) = fixture
        .invoke("research.source_get", json!({"source_id": source_id}))
        .await;
    assert_eq!(status, 200, "an open source reads: {body}");
    let (status, body) = fixture
        .invoke(
            "research.evidence_get",
            json!({"evidence_id": open_evidence}),
        )
        .await;
    assert_eq!(status, 200, "open evidence reads: {body}");

    // A source and evidence whose rights hard-deny display refuse the read.
    let hidden_source: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash, rights)
         VALUES ($1, 'other', 'Hidden source', $2, $3) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(content_hash(&json!({"title": "Hidden source"})))
    .bind(json!({"display": false}))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed hidden source");
    let hidden_evidence: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, research_source_id, locator, content_hash, rights)
         VALUES ($1, $2, 'p. 2', $3, $4) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(hidden_source)
    .bind(content_hash(&json!({"evidence": "hidden"})))
    .bind(json!({"display": false}))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed hidden evidence");
    let (status, body) = fixture
        .invoke("research.source_get", json!({"source_id": hidden_source}))
        .await;
    assert_eq!(status, 409, "a display-denied source is refused: {body}");
    assert_eq!(body["type"], "rights_denied", "{body}");
    let (status, body) = fixture
        .invoke(
            "research.evidence_get",
            json!({"evidence_id": hidden_evidence}),
        )
        .await;
    assert_eq!(status, 409, "display-denied evidence is refused: {body}");
    assert_eq!(body["type"], "rights_denied", "{body}");

    // A restricted-class evidence stays readable on the gated read surface.
    let restricted_evidence: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, research_source_id, locator, content_hash, rights)
         VALUES ($1, $2, 'p. 3', $3, $4) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(source_id)
    .bind(content_hash(&json!({"evidence": "restricted"})))
    .bind(json!({"default_display": "restricted", "export": false}))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed restricted evidence");
    let (status, body) = fixture
        .invoke(
            "research.evidence_get",
            json!({"evidence_id": restricted_evidence}),
        )
        .await;
    assert_eq!(status, 200, "restricted class stays readable: {body}");
    assert_eq!(
        output(&body)["rights"]["default_display"],
        json!("restricted")
    );

    // A published output citing the restricted evidence refuses export with 409 rights_denied.
    let claim_approval = fixture.seed_approval("research.claim.accept").await;
    let claim_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_claim
             (tenant_id, protocol_version_id, kind, statement, assertion_basis, content_hash,
              state)
         VALUES ($1, $2, 'finding', 'Restricted claim', 'evidence', $3, 'proposed')
         RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(version)
    .bind(content_hash(&json!({"statement": "Restricted claim"})))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed claim");
    sqlx::query(
        "INSERT INTO research_claim_evidence (tenant_id, claim_id, evidence_id, relation)
         VALUES ($1, $2, $3, 'supports')",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(claim_id)
    .bind(restricted_evidence)
    .execute(&fixture.pg.super_pool)
    .await
    .expect("link evidence");
    sqlx::query(
        "UPDATE research_claim
            SET state = 'accepted', accepted_by = $3, accepted_at = now(), approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(claim_id)
    .bind(fixture.seeded.user_id)
    .bind(claim_approval)
    .execute(&fixture.pg.super_pool)
    .await
    .expect("accept claim");

    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, 'Restricted output artifact', $2) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(content_hash(&json!({"artifact": "restricted"})))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed output document");
    let asset_id: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title)
         VALUES ($1, 'publication', 'rights-action-artifact', 'Restricted output') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed governed asset");
    let publication_approval = fixture.seed_approval("research.output.publish").await;
    let snapshot = json!({"schema": "conveyor.research.output_snapshot/1", "key": "rights"});
    let snapshot_hash = content_hash(&snapshot);
    let artifact_hash = content_hash(&json!({"artifact": "restricted"}));
    let documents = json!({
        "json": {"document_id": document_id, "content_hash": artifact_hash},
        "html": {"document_id": document_id, "content_hash": artifact_hash},
        "csv": {"document_id": document_id, "content_hash": artifact_hash},
    });
    let manifest = json!({
        "schema": "conveyor.research.output_manifest/1",
        "snapshot_hash": snapshot_hash,
        "artifact_hash": artifact_hash,
        "documents": {"json": artifact_hash, "html": artifact_hash, "csv": artifact_hash},
    });
    let manifest_hash = content_hash(&manifest);
    let output_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_output
             (tenant_id, project_id, protocol_version_id, claim_ids, snapshot, snapshot_hash,
              template_name, status, documents, artifact_hash, manifest, manifest_hash,
              governed_asset_id, publication_approval_id, published_by, published_at,
              created_by_kind)
         VALUES ($1, $2, $3, ARRAY[$4]::uuid[], $5, $6, 'default', 'published', $7, $8, $9,
                 $10, $11, $12, $13, now(), 'user')
         RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(project)
    .bind(version)
    .bind(claim_id)
    .bind(&snapshot)
    .bind(&snapshot_hash)
    .bind(&documents)
    .bind(&artifact_hash)
    .bind(&manifest)
    .bind(&manifest_hash)
    .bind(asset_id)
    .bind(publication_approval)
    .bind(fixture.seeded.user_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed published output");

    let (status, body) = fixture
        .invoke("research.output_export", json!({"output_id": output_id}))
        .await;
    assert_eq!(status, 409, "export refuses restricted evidence: {body}");
    assert_eq!(body["type"], "rights_denied", "{body}");
}
