//! C7 — the tranche/programme driver (`tranche.advance`).
//!
//! The driver sequences the member projects of a programme's unique active tranche: it starts
//! each ready project through the one project-start seam, skips a project whose prerequisite is
//! incomplete, is a no-op when no tranche is in force, is idempotent on a second tick, and once
//! every member project is complete it opens a pending `tranches.review` gate for a distinct
//! approver — never approving it itself.

use crate::common;

use conveyor_actions::InvokeRequest;
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_server::tranche_driver::{ProgrammeOutcome, ReviewOutcome, SkipReason, StartAttempt};
use conveyor_server::{Config, tranche_driver, worker};
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const START_CARD_TYPE: &str = "project_start_request_analysis";
const START_PROCESS_KEY: &str = "project_start_request_analysis.READY";

struct Fixture {
    db: common::TestDb,
    tenant: TenantId,
    user_id: Uuid,
}

impl Fixture {
    async fn new() -> Self {
        let db = common::TestDb::fresh().await;
        let tenant_id: Uuid = sqlx::query_scalar(
            "INSERT INTO tenant (slug, name) VALUES ('dev-a', 'Dev A') RETURNING id",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the tenant");
        let user_id: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (oidc_subject, email, display_name)
             VALUES ('dev:alice', 'alice@dev.invalid', 'Alice') RETURNING id",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the user");
        sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
            .bind(tenant_id)
            .bind(user_id)
            .execute(&db.super_pool)
            .await
            .expect("insert the membership");
        let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
        store::seed::catalogue(&db.owner)
            .await
            .expect("the catalogue seed");
        Self {
            db,
            tenant,
            user_id,
        }
    }

    fn config() -> Config {
        Config::from_lookup(|_| None).expect("a default config")
    }

    /// Invoke one action as the seeded owner and return `(status, body)`.
    async fn call(&self, action: &str, input: Value) -> (u16, Value) {
        self.call_with_approval(action, input, None).await
    }

    async fn call_with_approval(
        &self,
        action: &str,
        input: Value,
        approval_id: Option<Uuid>,
    ) -> (u16, Value) {
        let request = InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id,
            actor_id: self.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: None,
            trace_id: None,
            depth: 0,
            app_key: "conveyor".to_owned(),
            usage: None,
        };
        match conveyor_actions::invoke(
            &self.db.runtime,
            conveyor_actions::registry(),
            self.tenant,
            request,
        )
        .await
        {
            Ok(outcome) => (outcome.status, outcome.body),
            Err(error) => (error.status, error.problem(None, None)),
        }
    }

    /// A programme with one tranche, set to `state` by the fixture (the driver reads the state
    /// the tranche carries; authorisation itself is A1's gate).
    async fn programme_with_tranche(&self, name: &str, state: &str) -> (Uuid, Uuid) {
        let (status, body) = self.call("programmes.create", json!({"name": name})).await;
        assert_eq!(status, 201, "programmes.create {name}: {body}");
        let programme_id = id_of(&body["output"]["id"]);
        let (status, body) = self
            .call(
                "tranches.create",
                json!({"programme_id": programme_id, "number": 1, "name": name}),
            )
            .await;
        assert_eq!(status, 201, "tranches.create {name}: {body}");
        let tranche_id = id_of(&body["output"]["id"]);
        if state != "planned" {
            sqlx::query("UPDATE programme_tranche SET state = $1 WHERE tenant_id = $2 AND id = $3")
                .bind(state)
                .bind(self.tenant.as_uuid())
                .bind(tranche_id)
                .execute(&self.db.super_pool)
                .await
                .expect("set the tranche state");
        }
        if state == "authorised" {
            // conveyor#3728: an authorised tranche is only an authorisation when its
            // `authorisation_review_id` names the continue review that set it (the start gate
            // reads the link, not the state alone).
            let review: Uuid = sqlx::query_scalar(
                "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence,
                                                       reviewed_by)
                 VALUES ($1, $2, 'continue', '{\"acceptance\": \"fixture\"}'::jsonb, $3)
                 RETURNING id",
            )
            .bind(self.tenant.as_uuid())
            .bind(tranche_id)
            .bind(self.user_id)
            .fetch_one(&self.db.super_pool)
            .await
            .expect("insert the authorising review");
            sqlx::query(
                "UPDATE programme_tranche SET authorisation_review_id = $2
                  WHERE tenant_id = $1 AND id = $3",
            )
            .bind(self.tenant.as_uuid())
            .bind(review)
            .bind(tranche_id)
            .execute(&self.db.super_pool)
            .await
            .expect("link the authorising review");
        }
        (programme_id, tranche_id)
    }

    async fn create_project(&self, programme_id: Uuid, tranche_id: Uuid, key: &str) -> Uuid {
        let (status, body) = self
            .call(
                "projects.create",
                json!({
                    "title": format!("Project {key}"),
                    "project_type_code": "delivery",
                    "key": key,
                    "programme_id": programme_id,
                    "tranche_id": tranche_id,
                }),
            )
            .await;
        assert_eq!(status, 201, "projects.create {key}: {body}");
        id_of(&body["output"]["id"])
    }

    async fn activate(&self, project_id: Uuid) {
        let (status, body) = self
            .call("projects.activate", json!({"id": project_id}))
            .await;
        assert_eq!(status, 200, "projects.activate {project_id}: {body}");
    }

    async fn needs(&self, programme_id: Uuid, from_project: Uuid, to_project: Uuid) {
        let (status, body) = self
            .call(
                "project_dependencies.create",
                json!({
                    "programme_id": programme_id,
                    "from_project": from_project,
                    "to_project": to_project,
                    "kind": "needs",
                }),
            )
            .await;
        assert_eq!(status, 201, "project_dependencies.create: {body}");
    }

    async fn publish_start_process(&self) {
        let sop_key = format!("start-sop-{}", Uuid::now_v7().simple());
        let (status, body) = self
            .call(
                "procedures.create",
                json!({
                    "key": sop_key,
                    "title": sop_key,
                    "definition_of_ready": {},
                    "definition_of_done": {},
                    "acceptance_criteria": ["the output is present"],
                    "inspection": {"kind": "checker", "rule": "non_empty"},
                    "outputs": [],
                }),
            )
            .await;
        assert_eq!(status, 201, "procedures.create {sop_key}: {body}");
        let sop = id_of(&body["output"]["id"]);
        let (status, body) = self
            .call("procedures.publish", json!({"procedure_id": sop}))
            .await;
        assert_eq!(status, 200, "procedures.publish {sop_key}: {body}");
        let (status, body) = self
            .call(
                "processes.create",
                json!({
                    "key": START_PROCESS_KEY,
                    "title": "Project start request analysis",
                    "card_type_code": START_CARD_TYPE,
                    "steps": [{
                        "action": "cards.comment",
                        "procedure_id": sop,
                        "input_template": {"id": "{{card.id}}", "body": "start"},
                    }],
                }),
            )
            .await;
        assert_eq!(status, 201, "processes.create start process: {body}");
        let process_id = id_of(&body["output"]["id"]);
        let (status, body) = self
            .call("processes.publish", json!({"process_id": process_id}))
            .await;
        assert_eq!(status, 200, "processes.publish start process: {body}");
    }

    async fn close_project(&self, project_id: Uuid) {
        sqlx::query("UPDATE project SET status = 'closed' WHERE tenant_id = $1 AND id = $2")
            .bind(self.tenant.as_uuid())
            .bind(project_id)
            .execute(&self.db.super_pool)
            .await
            .expect("close the project");
    }

    async fn runs_for(&self, project_id: Uuid) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND project_id = $2")
            .bind(self.tenant.as_uuid())
            .bind(project_id)
            .fetch_one(&self.db.super_pool)
            .await
            .expect("count the project's runs")
    }

    async fn start_state(&self, project_id: Uuid) -> Option<String> {
        sqlx::query_scalar(
            "SELECT meta->>'start_state' FROM project WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.tenant.as_uuid())
        .bind(project_id)
        .fetch_one(&self.db.super_pool)
        .await
        .expect("the project start state")
    }
}

fn id_of(value: &Value) -> Uuid {
    value
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("not a uuid: {value}"))
}

/// @verify=c7-driver-starts-in-order
/// @verify=c7-driver-skips-blocked
/// @verify=c7-driver-idempotent
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_driver_starts_ready_projects_in_dependency_order_and_skips_a_blocked_one() {
    let fixture = Fixture::new().await;
    let (programme_id, tranche_id) = fixture.programme_with_tranche("T0", "authorised").await;

    // AA-DEP sorts before ZZ-PRE by key, yet needs ZZ-PRE: the dependency order must win.
    let dependent = fixture
        .create_project(programme_id, tranche_id, "AA-DEP")
        .await;
    let independent = fixture
        .create_project(programme_id, tranche_id, "MIKE")
        .await;
    let prerequisite = fixture
        .create_project(programme_id, tranche_id, "ZZ-PRE")
        .await;
    fixture.needs(programme_id, prerequisite, dependent).await;
    fixture.activate(dependent).await;
    fixture.activate(independent).await;
    fixture.activate(prerequisite).await;
    fixture.publish_start_process().await;

    let reports = tranche_driver::advance(
        &fixture.db.runtime,
        "conveyor",
        fixture.tenant,
        Some(programme_id),
    )
    .await
    .expect("the driver pass");
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].programme_id, programme_id);
    let ProgrammeOutcome::Advanced(advance) = &reports[0].outcome else {
        panic!("expected an advanced tranche: {:?}", reports[0].outcome);
    };
    assert_eq!(advance.tranche_id, tranche_id);
    assert_eq!(advance.tranche_number, 1);
    assert_eq!(advance.tranche_state, "authorised");

    // The ready members start in the order the driver reached them; AA-DEP waits on ZZ-PRE.
    let started: Vec<(&str, bool)> = advance
        .starts
        .iter()
        .map(|start| {
            (
                start.key.as_str(),
                matches!(start.outcome, StartAttempt::Started { run_id: Some(_) }),
            )
        })
        .collect();
    assert_eq!(
        started,
        vec![("MIKE", true), ("ZZ-PRE", true)],
        "starts: {:?}",
        advance.starts
    );
    assert_eq!(advance.skipped.len(), 1, "skipped: {:?}", advance.skipped);
    assert_eq!(advance.skipped[0].project_id, dependent);
    assert_eq!(advance.skipped[0].key, "AA-DEP");
    assert_eq!(
        advance.skipped[0].reason,
        SkipReason::PrerequisiteIncomplete {
            blockers: vec!["ZZ-PRE".to_owned()],
        }
    );
    assert!(!advance.all_projects_complete);
    assert_eq!(advance.review, ReviewOutcome::NotReady { incomplete: 3 });

    assert_eq!(fixture.runs_for(independent).await, 1);
    assert_eq!(fixture.runs_for(prerequisite).await, 1);
    assert_eq!(
        fixture.runs_for(dependent).await,
        0,
        "a project with an incomplete prerequisite is not started"
    );
    assert_eq!(
        fixture.start_state(dependent).await.as_deref(),
        Some("pending"),
        "the blocked project keeps its pending start"
    );

    // Complete the prerequisite; the next tick, through the worker's dispatch arm, starts the
    // dependent and creates no second run for the projects already started.
    fixture.close_project(prerequisite).await;
    worker::run_kind(
        &fixture.db.runtime,
        &Fixture::config(),
        None,
        fixture.tenant,
        "tranche.advance",
        &json!({"programme_id": programme_id}),
    )
    .await
    .expect("the worker tick");
    assert_eq!(
        fixture.runs_for(dependent).await,
        1,
        "the dependent starts once its prerequisite is complete"
    );
    assert_eq!(
        fixture.runs_for(independent).await,
        1,
        "no second run for an already-started project"
    );
    assert_eq!(fixture.runs_for(prerequisite).await, 1);
    assert_eq!(
        fixture.start_state(dependent).await.as_deref(),
        Some("started")
    );

    // A third pass starts nothing: the pass is idempotent.
    let reports = tranche_driver::advance(
        &fixture.db.runtime,
        "conveyor",
        fixture.tenant,
        Some(programme_id),
    )
    .await
    .expect("the third pass");
    let ProgrammeOutcome::Advanced(advance) = &reports[0].outcome else {
        panic!("expected an advanced tranche: {:?}", reports[0].outcome);
    };
    assert!(advance.starts.is_empty(), "starts: {:?}", advance.starts);
    let reasons: Vec<(&str, &SkipReason)> = advance
        .skipped
        .iter()
        .map(|skip| (skip.key.as_str(), &skip.reason))
        .collect();
    assert_eq!(
        reasons,
        vec![
            ("MIKE", &SkipReason::AlreadyStarted),
            (
                "ZZ-PRE",
                &SkipReason::Complete {
                    status: "closed".to_owned(),
                },
            ),
            ("AA-DEP", &SkipReason::AlreadyStarted),
        ],
        "skipped: {:?}",
        advance.skipped
    );
    assert_eq!(fixture.runs_for(independent).await, 1);
    assert_eq!(fixture.runs_for(dependent).await, 1);
    assert_eq!(fixture.runs_for(prerequisite).await, 1);
}

/// @verify=c7-driver-no-active-tranche
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_driver_is_a_no_op_without_a_unique_active_tranche() {
    let fixture = Fixture::new().await;

    // A programme whose only tranche is still `planned`: nothing is in force.
    let (planned_programme, planned_tranche) =
        fixture.programme_with_tranche("T0", "planned").await;
    let project = fixture
        .create_project(planned_programme, planned_tranche, "ALPHA")
        .await;
    fixture.publish_start_process().await;
    // The project is active (the fixture writes the status; activation itself refuses a planned
    // tranche), so a driver that wrongly started projects would start this one.
    sqlx::query("UPDATE project SET status = 'active' WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.tenant.as_uuid())
        .bind(project)
        .execute(&fixture.db.super_pool)
        .await
        .expect("activate the project for the fixture");

    let reports = tranche_driver::advance(
        &fixture.db.runtime,
        "conveyor",
        fixture.tenant,
        Some(planned_programme),
    )
    .await
    .expect("the driver pass");
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].outcome, ProgrammeOutcome::NoActiveTranche);
    assert_eq!(fixture.runs_for(project).await, 0, "nothing starts");

    // Two active tranches: the sequencing gate is not in force; nothing is done.
    let (two_programme, first_tranche) = fixture.programme_with_tranche("T1", "authorised").await;
    let (status, body) = fixture
        .call(
            "tranches.create",
            json!({"programme_id": two_programme, "number": 2, "name": "T1.2"}),
        )
        .await;
    assert_eq!(status, 201, "tranches.create second: {body}");
    let second_tranche = id_of(&body["output"]["id"]);
    sqlx::query(
        "UPDATE programme_tranche SET state = 'authorised' WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(second_tranche)
    .execute(&fixture.db.super_pool)
    .await
    .expect("authorise the second tranche");
    let second_project = fixture
        .create_project(two_programme, first_tranche, "BRAVO")
        .await;
    sqlx::query("UPDATE project SET status = 'active' WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.tenant.as_uuid())
        .bind(second_project)
        .execute(&fixture.db.super_pool)
        .await
        .expect("activate the second project for the fixture");

    let reports = tranche_driver::advance(
        &fixture.db.runtime,
        "conveyor",
        fixture.tenant,
        Some(two_programme),
    )
    .await
    .expect("the driver pass");
    assert_eq!(
        reports[0].outcome,
        ProgrammeOutcome::MultipleActiveTranches {
            numbers: vec![1, 2]
        }
    );
    assert_eq!(fixture.runs_for(second_project).await, 0, "nothing starts");

    // A malformed payload and an unknown programme are both permanent refusals.
    let failure = worker::run_kind(
        &fixture.db.runtime,
        &Fixture::config(),
        None,
        fixture.tenant,
        "tranche.advance",
        &json!({"programme_id": "not-a-uuid"}),
    )
    .await
    .expect_err("a malformed programme_id is refused");
    assert!(failure.permanent, "{failure:?}");
    assert!(failure.message.contains("not a uuid"), "{failure:?}");

    let unknown = Uuid::now_v7();
    match tranche_driver::advance(
        &fixture.db.runtime,
        "conveyor",
        fixture.tenant,
        Some(unknown),
    )
    .await
    {
        Err(tranche_driver::DriverError::ProgrammeNotFound(id)) => assert_eq!(id, unknown),
        other => panic!("expected ProgrammeNotFound, got {other:?}"),
    }
    let failure = worker::run_kind(
        &fixture.db.runtime,
        &Fixture::config(),
        None,
        fixture.tenant,
        "tranche.advance",
        &json!({"programme_id": unknown}),
    )
    .await
    .expect_err("an unknown programme is refused");
    assert!(failure.permanent, "{failure:?}");
    assert!(failure.message.contains("no programme"), "{failure:?}");
}

/// @verify=c7-driver-requests-review
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_driver_requests_the_tranche_review_and_never_approves_it() {
    let fixture = Fixture::new().await;
    let (programme_id, tranche_id) = fixture.programme_with_tranche("T0", "authorised").await;
    let alpha = fixture
        .create_project(programme_id, tranche_id, "ALPHA")
        .await;
    let bravo = fixture
        .create_project(programme_id, tranche_id, "BRAVO")
        .await;
    fixture.activate(alpha).await;
    fixture.activate(bravo).await;
    fixture.publish_start_process().await;

    let reports = tranche_driver::advance(
        &fixture.db.runtime,
        "conveyor",
        fixture.tenant,
        Some(programme_id),
    )
    .await
    .expect("the start pass");
    let ProgrammeOutcome::Advanced(advance) = &reports[0].outcome else {
        panic!("expected an advanced tranche: {:?}", reports[0].outcome);
    };
    assert_eq!(advance.starts.len(), 2, "both ready projects start");
    assert_eq!(advance.review, ReviewOutcome::NotReady { incomplete: 2 });

    fixture.close_project(alpha).await;
    fixture.close_project(bravo).await;

    let reports = tranche_driver::advance(
        &fixture.db.runtime,
        "conveyor",
        fixture.tenant,
        Some(programme_id),
    )
    .await
    .expect("the review pass");
    let ProgrammeOutcome::Advanced(advance) = &reports[0].outcome else {
        panic!("expected an advanced tranche: {:?}", reports[0].outcome);
    };
    assert!(advance.all_projects_complete);
    let ReviewOutcome::Requested { approval_id } = &advance.review else {
        panic!("expected a review request, got {:?}", advance.review);
    };
    let approval_id = *approval_id;

    // The gate is pending, targets the exact tranche review, carries the evidence the driver
    // evaluated, and has no decision row: the driver requested it, a distinct approver decides.
    let (gate, kind, status, requested_by, target, evidence): (
        String,
        String,
        String,
        Option<Uuid>,
        Option<String>,
        Value,
    ) = sqlx::query_as(
        "SELECT gate, kind, status, requested_by, meta->>'target',
                meta->'tranche_review_evidence'
           FROM approval
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(approval_id)
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("the review gate row");
    assert_eq!(gate, "tranches.review");
    assert_eq!(kind, "gate");
    assert_eq!(status, "pending");
    assert_eq!(requested_by, None, "the driver is not a human requester");
    assert_eq!(
        target.as_deref(),
        Some(format!("tranche/{tranche_id}/review").as_str())
    );
    assert_eq!(evidence["all_projects_complete"], json!(true));
    assert_eq!(evidence["exit_criteria_evaluated"], json!(false));
    assert_eq!(evidence["projects"].as_array().map(Vec::len), Some(2));

    let decisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(approval_id)
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("count the gate's decisions");
    assert_eq!(decisions, 0, "the driver writes no approval decision");

    // A second pass does not open a second gate.
    let reports = tranche_driver::advance(
        &fixture.db.runtime,
        "conveyor",
        fixture.tenant,
        Some(programme_id),
    )
    .await
    .expect("the second review pass");
    let ProgrammeOutcome::Advanced(advance) = &reports[0].outcome else {
        panic!("expected an advanced tranche: {:?}", reports[0].outcome);
    };
    assert_eq!(
        advance.review,
        ReviewOutcome::AlreadyRequested {
            approval_id,
            status: "pending".to_owned(),
        }
    );
    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND gate = 'tranches.review' AND meta->>'target' = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(format!("tranche/{tranche_id}/review"))
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("count the review gates");
    assert_eq!(gates, 1, "one tranche, one review request");

    // The review action refuses the pending gate: it is not approved, and the driver did not
    // approve it.
    let (status, body) = fixture
        .call_with_approval(
            "tranches.review",
            json!({
                "id": tranche_id,
                "decision": "continue",
                "evidence": {},
                "delegation_ref": Uuid::now_v7(),
            }),
            Some(approval_id),
        )
        .await;
    assert_eq!(status, 403, "tranches.review with the pending gate: {body}");
    assert_eq!(body["type"], "approval_not_approved", "{body}");
}

/// @verify=TRREV.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_driver_requests_a_new_review_after_a_reopening() {
    let fixture = Fixture::new().await;
    let (programme_id, tranche_id) = fixture.programme_with_tranche("T0", "authorised").await;
    let project = fixture
        .create_project(programme_id, tranche_id, "ALPHA")
        .await;
    fixture.close_project(project).await;
    let review_pass = async || {
        let reports = tranche_driver::advance(
            &fixture.db.runtime,
            "conveyor",
            fixture.tenant,
            Some(programme_id),
        )
        .await
        .expect("the review pass");
        match &reports[0].outcome {
            ProgrammeOutcome::Advanced(advance) => advance.review.clone(),
            other => panic!("expected an advanced tranche: {other:?}"),
        }
    };
    let ReviewOutcome::Requested { approval_id: first } = review_pass().await else {
        panic!("the first round requests its review");
    };

    let reopen_gate: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'tranche.reopen', 'gate', 'approved', jsonb_build_object('target', $2::text))
         RETURNING id",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(tranche_id.to_string())
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("insert the reopen gate");
    sqlx::query(
        "INSERT INTO approval_decision
             (tenant_id, approval_id, approver_id, decision, decided_by_kind)
         VALUES ($1, $2, $3, 'approve', 'human')",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(reopen_gate)
    .bind(fixture.user_id)
    .execute(&fixture.db.super_pool)
    .await
    .expect("approve the reopen gate");
    let (status, body) = fixture
        .call(
            "tranches.reopen",
            json!({
                "tranche_id": tranche_id,
                "approval_id": reopen_gate,
                "to_state": "authorised",
                "reason": "the tranche starts again",
            }),
        )
        .await;
    assert_eq!(status, 200, "tranches.reopen: {body}");

    // The first round's request does not stand in for this round's.
    let ReviewOutcome::Requested {
        approval_id: second,
    } = review_pass().await
    else {
        panic!("the second round requests its own review");
    };
    assert_ne!(first, second);
    // Within the round the request is still made once.
    assert_eq!(
        review_pass().await,
        ReviewOutcome::AlreadyRequested {
            approval_id: second,
            status: "pending".to_owned(),
        }
    );
}

/// @verify=ASKTYPE.24 — a project without a type does not start, says why, and does not stop the
/// projects after it. The driver asks nobody.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_driver_passes_over_a_project_without_a_type() {
    let fixture = Fixture::new().await;
    let (programme_id, tranche_id) = fixture.programme_with_tranche("T0", "authorised").await;
    let (status, body) = fixture
        .call(
            "projects.create",
            json!({"title": "No type", "key": "AA-NEW", "programme_id": programme_id,
                   "tranche_id": tranche_id}),
        )
        .await;
    assert_eq!(status, 201, "projects.create: {body}");
    let untyped = id_of(&body["output"]["id"]);
    let typed = fixture
        .create_project(programme_id, tranche_id, "ZZ-READY")
        .await;
    fixture.activate(untyped).await;
    fixture.activate(typed).await;
    fixture.publish_start_process().await;

    let reports = tranche_driver::advance(
        &fixture.db.runtime,
        "conveyor",
        fixture.tenant,
        Some(programme_id),
    )
    .await
    .expect("the pass goes on");
    let ProgrammeOutcome::Advanced(advance) = &reports[0].outcome else {
        panic!("expected an advanced tranche: {:?}", reports[0].outcome);
    };
    assert_eq!(advance.starts.len(), 2, "{:?}", advance.starts);
    assert_eq!(advance.starts[0].project_id, untyped);
    assert_eq!(
        advance.starts[0].outcome,
        StartAttempt::Pending {
            reason: "project_type_required".to_owned()
        }
    );
    assert_eq!(advance.starts[1].project_id, typed);
    assert!(
        matches!(
            advance.starts[1].outcome,
            StartAttempt::Started { run_id: Some(_) }
        ),
        "{:?}",
        advance.starts
    );
    assert_eq!(fixture.runs_for(untyped).await, 0);
    assert_eq!(fixture.runs_for(typed).await, 1);
    assert_eq!(
        fixture.start_state(untyped).await.as_deref(),
        Some("pending")
    );
    let asked: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE kind = 'project.clarify'")
            .fetch_one(&fixture.db.super_pool)
            .await
            .expect("count the questions");
    assert_eq!(asked, 0, "the driver asks nobody");
}
