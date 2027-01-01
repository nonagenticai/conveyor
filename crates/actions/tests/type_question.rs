//! conveyor#4714 — an unsure project or request type asks a person one plain question and
//! continues with the answer.
//!
//! Every call runs through the real HTTP action surface on a fresh Postgres database with the full
//! catalogue; only the decision model is a stub.

use crate::meetings;
use crate::meetings_live_events::{agent_seat, call_as_agent, call_as_human, job_binding};
use crate::support;
use crate::t1_t2_declared_rules::{
    STUBS, full_fixture, laya_choice_with_confidence, seal_laya_token,
};

use conveyor_store::type_question::{Subject, lock_project_tx, open_tx};
use reqwest::Method;
use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";
const IDEA: &str = "A small web page where a household can keep one shared shopping list: \
                    everyone adds items\nand ticks them off in the shop.";

struct Trial {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
    stub: support::LayaStub,
}

/// The ways to withdraw the start that a person asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Withdrawal {
    Decline,
    Cancel,
    Pause,
}

/// One approval as the database holds it.
#[derive(sqlx::FromRow)]
struct Question {
    id: Uuid,
    status: String,
    meta: Value,
}

impl Trial {
    /// A tenant whose decision model answers `choice` far below the threshold.
    async fn unsure(choice: &str) -> Self {
        let (pg, seeded, running) = full_fixture().await;
        conveyor_store::seed_ladder::seed_decision_policies(&pg.owner, Some("dev-a"))
            .await
            .expect("seed the default decision policies");
        seal_laya_token(&pg, seeded.tenant).await;
        let stub = support::LayaStub::start(laya_choice_with_confidence(choice, 0.11)).await;
        support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &stub.base, None)
            .await;
        Self {
            pg,
            seeded,
            running,
            stub,
        }
    }

    async fn call(&self, action: &str, token: &str, input: Value) -> (u16, Value) {
        let (status, body) = self
            .running
            .invoke(action, token, input, None, None, None)
            .await;
        let answer = body.get("output").cloned().unwrap_or(body);
        (status, answer)
    }

    async fn idea(&self, token: &str, idea: &str) -> (u16, Value) {
        self.call("projects.from_intent", token, json!({"intent": idea}))
            .await
    }

    async fn answer(
        &self,
        token: &str,
        question: Uuid,
        decision: &str,
        note: &str,
    ) -> (u16, Value) {
        self.call(
            "approvals.decide",
            token,
            json!({"approval_id": question, "decision": decision, "note": note}),
        )
        .await
    }

    async fn questions(&self, subject: &str) -> Vec<Question> {
        sqlx::query_as(
            "SELECT id, status, meta FROM approval
              WHERE tenant_id = $1 AND meta ? 'question_kind'
                AND (meta->>'project_id' = $2 OR meta->>'project_request_id' = $2)
              ORDER BY created_at, id",
        )
        .bind(self.seeded.tenant_id)
        .bind(subject)
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("read the questions")
    }

    async fn only_question(&self, subject: &str) -> Question {
        let mut found = self.questions(subject).await;
        assert_eq!(found.len(), 1, "one question about {subject}");
        found.remove(0)
    }

    /// Set a project's type by hand.
    async fn set_type(&self, project: &str, code: &str) -> (u16, Value) {
        let version = self.project(project).await["version"].to_string();
        self.running
            .invoke(
                "projects.update",
                ALICE,
                json!({"id": project, "project_type_code": code}),
                Some(&version),
                None,
                None,
            )
            .await
    }

    /// The projects a reader of the project list finds waiting for a type, with what they say.
    async fn waiting_for_a_type(&self) -> Vec<(String, String)> {
        let (status, page) = self
            .running
            .http(
                Method::GET,
                "/api/projects?limit=200",
                Some(ALICE),
                &[],
                None,
            )
            .await;
        assert_eq!(status, 200, "{page}");
        page["items"]
            .as_array()
            .expect("the projects")
            .iter()
            .filter(|project| project["meta"]["start_reason"] == "project_type_required")
            .map(|project| {
                let told = project["meta"]["start_detail"].as_str().expect("a reason");
                (id(project), told.to_owned())
            })
            .collect()
    }

    async fn project(&self, id: &str) -> Value {
        let (status, view) = self.call("projects.get", ALICE, json!({"id": id})).await;
        assert_eq!(status, 200, "{view}");
        view["project"].clone()
    }

    async fn count(&self, sql: &'static str, id: &str) -> i64 {
        sqlx::query_scalar(sql)
            .bind(self.seeded.tenant_id)
            .bind(id)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("count rows")
    }

    async fn ideas_kept(&self, idea: &str) -> i64 {
        self.count(
            "SELECT count(*) FROM project WHERE tenant_id = $1 AND meta->>'intent' = $2",
            idea,
        )
        .await
    }

    async fn start_cards(&self, project: &str) -> i64 {
        self.count(
            "SELECT count(*) FROM card c
               JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
               JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
              WHERE c.tenant_id = $1 AND b.project_id = $2::uuid AND c.archived_at IS NULL
                AND t.code = 'project_start_request_analysis'",
            project,
        )
        .await
    }

    async fn runs(&self, project: &str) -> i64 {
        self.count(
            "SELECT count(*) FROM run r
               JOIN card c ON c.tenant_id = r.tenant_id AND c.id = r.card_id
               JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
              WHERE r.tenant_id = $1 AND b.project_id = $2::uuid",
            project,
        )
        .await
    }

    /// A project as older ones are: its first run failed and it has no type. Returns the project,
    /// its start card and that run.
    async fn failed_without_a_type(&self, title: &str) -> (String, Uuid, Uuid) {
        let (status, created) = self
            .call(
                "projects.create",
                ALICE,
                json!({"title": title, "project_type_code": "delivery"}),
            )
            .await;
        assert_eq!(status, 201, "{created}");
        let project = id(&created);
        let (run, card): (Uuid, Uuid) = sqlx::query_as(
            "UPDATE run SET status = 'failed', finished_at = now()
              WHERE project_id = $1::uuid RETURNING id, card_id",
        )
        .bind(&project)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("its one run fails");
        sqlx::query(
            "UPDATE project
                SET project_type_code = NULL,
                    meta = meta - 'start_state' - 'start_reason' - 'start_detail'
              WHERE id = $1::uuid",
        )
        .bind(&project)
        .execute(&self.pg.super_pool)
        .await
        .expect("it has no type");
        (project, card, run)
    }

    /// The coach's open case about a failed run that may be tried again.
    async fn coach_case(&self, card: Uuid, run: Uuid) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO coach_interruption
                 (tenant_id, coach_card_id, interrupted_card_id, failed_run_id, signature,
                  triage_class, confidence, narrative, window_ends_at)
             VALUES ($1, $2, $2, $3, 'the start failed', 'transient', 0.9, 'It may be tried again.',
                     now() + interval '1 day')
             RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(card)
        .bind(run)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("open the case")
    }

    /// A call that one of conveyor's own principals makes, as its steps and agent runs make it.
    async fn call_as(
        &self,
        kind: &str,
        action: &str,
        input: Value,
    ) -> Result<Value, conveyor_actions::ActionError> {
        let outcome = conveyor_actions::invoke::invoke(
            &self.pg.runtime,
            conveyor_actions::registry(),
            self.seeded.tenant,
            conveyor_actions::InvokeRequest {
                credential_alias: None,
                action: action.to_owned(),
                input,
                precondition: None,
                idempotency_key: None,
                approval_id: None,
                actor_id: Uuid::nil(),
                actor_kind: kind.to_owned(),
                role: conveyor_auth::Role::KataExecutor,
                policy: Default::default(),
                authority: conveyor_actions::Authority::Internal,
                request_id: None,
                trace_id: None,
                depth: 0,
                app_key: "conveyor-test".to_owned(),
                usage: None,
            },
        )
        .await?;
        Ok(outcome.body["output"].clone())
    }

    /// The coach applies its remedy, by its own computed step or by its agent.
    async fn coach_remedies(&self, kind: &str, case: Uuid) -> Value {
        self.call_as(kind, "coach.remedy", json!({"interruption_id": case}))
            .await
            .expect("the remedy is applied")
    }

    /// Somebody fills in the type of a project whose start nobody asks for: nothing starts, now or
    /// by the worker, and the project says what a person can do.
    async fn type_starts_nothing(&self, project: &str) {
        let runs = self.runs(project).await;
        let (status, typed) = self.set_type(project, "delivery").await;
        assert_eq!(status, 200, "{typed}");
        let retried = conveyor_actions::board::projects::retry_pending_project_starts(
            &self.pg.runtime,
            "conveyor-test",
            self.seeded.tenant,
        )
        .await
        .expect("the worker's retry");
        assert!(retried.is_empty(), "{retried:?}");
        assert_eq!(self.runs(project).await, runs, "the type started work");
        let meta = self.project(project).await["meta"].clone();
        let told = meta["start_detail"].as_str().unwrap_or_default();
        assert!(told.contains("is not started yet"), "{meta}");
        assert!(told.contains("pause it and then activate it"), "{meta}");
    }

    /// After a start that no person asked for: a type starts nothing, nobody was asked, and a person
    /// can start it.
    async fn only_a_person_starts(&self, project: &str) {
        self.type_starts_nothing(project).await;
        assert!(self.questions(project).await.is_empty(), "it asked");
        self.pause_and_activate(project).await;
        assert_eq!(self.runs(project).await, 2, "a person starts it");
    }

    /// What the project says a person can do, done: it is paused and activated.
    async fn pause_and_activate(&self, project: &str) {
        for action in ["projects.pause", "projects.activate"] {
            let (status, done) = self.call(action, ALICE, json!({"id": project})).await;
            assert_eq!(status, 200, "{action}: {done}");
        }
    }

    /// An agent starts a project that has no type.
    async fn an_agents_start(&self) {
        let (project, _, _) = self.failed_without_a_type("By an agent").await;
        let refused = self
            .call_as("agent", "projects.execute", json!({"project_id": project}))
            .await
            .expect_err("a start without a type");
        assert_eq!(refused.code, "project_type_required", "{refused:?}");
        self.only_a_person_starts(&project).await;
    }

    /// An agent applies the coach's retry to a project that has no type.
    async fn an_agents_retry(&self) {
        let (project, card, run) = self.failed_without_a_type("By the coach").await;
        let case = self.coach_case(card, run).await;
        let remedied = self.coach_remedies("agent", case).await;
        assert_eq!(remedied["remedy_class"], "retry", "{remedied}");
        self.only_a_person_starts(&project).await;
    }

    /// A project whose start a person asked for and that waits for its type.
    async fn waits_for_its_type(&self, title: &str) -> String {
        let (status, created) = self
            .call("projects.create", ALICE, json!({"title": title}))
            .await;
        assert_eq!(status, 201, "{created}");
        let project = id(&created);
        let meta = self.project(&project).await["meta"].clone();
        assert_eq!(meta["start_asked"], true, "{meta}");
        assert_eq!(self.only_question(&project).await.status, "pending");
        project
    }

    /// Somebody withdraws the start of a new project that waits for its type.
    async fn withdrawn(&self, withdrawal: Withdrawal, title: &str) -> String {
        match withdrawal {
            Withdrawal::Decline => {
                let project = self.waits_for_its_type(title).await;
                let question = self.only_question(&project).await.id;
                let (status, declined) = self.answer(ALICE, question, "reject", "Later").await;
                assert_eq!(status, 200, "{declined}");
                project
            }
            Withdrawal::Pause => {
                let project = self.waits_for_its_type(title).await;
                let (status, paused) = self
                    .call("projects.pause", ALICE, json!({"id": project}))
                    .await;
                assert_eq!(status, 200, "{paused}");
                project
            }
            Withdrawal::Cancel => self.cancelled(title).await,
        }
    }

    /// The task of a project is cancelled while the project waits for its type. A task exists only
    /// for a run that goes on, so the project loses its type after that run began.
    async fn cancelled(&self, title: &str) -> String {
        let (status, created) = self
            .call(
                "projects.create",
                ALICE,
                json!({"title": title, "project_type_code": "delivery"}),
            )
            .await;
        assert_eq!(status, 201, "{created}");
        let project = id(&created);
        let mut mcp = support::Mcp::connect_with_capabilities(
            &self.running,
            ALICE,
            json!({"extensions": {"io.modelcontextprotocol/tasks": {}}}),
        )
        .await;
        let task = mcp
            .call("projects_execute", json!({"project_id": project}), None)
            .await["taskId"]
            .as_str()
            .expect("a task id")
            .to_owned();
        sqlx::query(
            "UPDATE project
                SET project_type_code = NULL,
                    meta = meta || jsonb_build_object('start_state', 'pending',
                        'start_reason', 'project_type_required',
                        'start_detail', 'Answer the question under Approvals.',
                        'start_asked', true)
              WHERE id = $1::uuid",
        )
        .bind(&project)
        .execute(&self.pg.super_pool)
        .await
        .expect("the project waits for its type");
        let mut tx = conveyor_store::begin_scoped(&self.pg.owner, self.seeded.tenant)
            .await
            .expect("scoped tx");
        open_tx(
            &mut tx,
            self.seeded.tenant,
            Subject::Project(uuid(&project)),
            None,
            "What is it?",
            &json!({}),
            &json!([]),
        )
        .await
        .expect("open the question");
        tx.commit().await.expect("commit the question");
        let cancel = mcp.raw("tasks/cancel", json!({"taskId": task})).await;
        assert!(cancel.get("result").is_some(), "{cancel}");
        assert_eq!(self.only_question(&project).await.status, "voided");
        project
    }

    /// After a withdrawn start a type starts nothing, and activating the project asks again.
    async fn a_withdrawn_start(&self, withdrawal: Withdrawal) {
        // The type comes later: it starts nothing, and a person can start the project. A paused
        // project is active again here, but no person asked for that.
        let project = self.withdrawn(withdrawal, "The type comes later").await;
        if withdrawal == Withdrawal::Pause {
            self.call_as("agent", "projects.activate", json!({"id": project}))
                .await
                .expect("an agent activates it");
        }
        let meta = self.project(&project).await["meta"].clone();
        let told = meta["start_detail"].as_str().expect("a reason");
        let runs = self.runs(&project).await;
        self.type_starts_nothing(&project).await;
        // The question of a paused project stays open, and its answer does continue the project.
        if withdrawal != Withdrawal::Pause {
            assert!(!told.contains("by itself"), "{withdrawal:?}: {told}");
        }
        self.pause_and_activate(&project).await;
        assert_eq!(
            self.runs(&project).await,
            runs + 1,
            "{withdrawal:?}: a person starts it"
        );

        // The project is activated first: that asks for its start again, so the type starts it.
        let project = self.withdrawn(withdrawal, "Activated first").await;
        let runs = self.runs(&project).await;
        if withdrawal == Withdrawal::Pause {
            let (status, active) = self
                .call("projects.activate", ALICE, json!({"id": project}))
                .await;
            assert_eq!(status, 200, "{active}");
        } else {
            self.pause_and_activate(&project).await;
        }
        assert_eq!(self.runs(&project).await, runs, "it has no type yet");
        let asked = self.questions(&project).await;
        assert_eq!(
            asked.last().expect("a question").status,
            "pending",
            "{withdrawal:?}: activating asks again"
        );
        let (status, typed) = self.set_type(&project, "delivery").await;
        assert_eq!(status, 200, "{typed}");
        assert_eq!(
            self.runs(&project).await,
            runs + 1,
            "{withdrawal:?}: the type continues the new request"
        );
    }

    async fn request(&self, external_ref: &str, objective: &str) -> Value {
        let (status, request) = self
            .call(
                "project_requests.create",
                ALICE,
                json!({
                    "external_ref": external_ref,
                    "external_origin": "control-plane",
                    "payload": {"title": "Shopping list"},
                    "objective": objective,
                }),
            )
            .await;
        assert_eq!(status, 201, "{request}");
        request
    }
}

fn id(value: &Value) -> String {
    value["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no id in {value}"))
        .to_owned()
}

/// The question a person can read: their words, two to four explained choices, no codes and no
/// figures about confidence.
fn assert_plain(question: &Question, words: &str) {
    assert_eq!(question.meta["requires_answer"], true);
    let text = question.meta["description"].as_str().expect("a question");
    assert!(text.contains(words), "{text}");
    let choices = question.meta["choices"].as_array().expect("the choices");
    assert!((2..=4).contains(&choices.len()), "{text}");
    for (index, choice) in choices.iter().enumerate() {
        let line = format!(
            "{}. {} – {}",
            index + 1,
            choice["title"].as_str().expect("a title"),
            choice["explain"].as_str().expect("an explanation"),
        );
        assert!(text.lines().any(|shown| shown == line), "{line}\n{text}");
    }
    for hidden in [
        "delivery",
        "new_feature",
        "confidence",
        "0.11",
        "11",
        "%",
        "laya",
    ] {
        assert!(!text.contains(hidden), "{hidden:?} is shown in {text}");
    }
}

/// @verify=ASKTYPE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unsure_idea_is_kept_and_asked_about_once() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;

    let (status, draft) = trial.idea(ALICE, IDEA).await;
    assert_eq!(status, 201, "{draft}");
    let project = id(&draft);
    assert_eq!(draft["status"], "draft", "{draft}");
    assert_eq!(draft["project_type_code"], Value::Null, "{draft}");
    assert_eq!(draft["meta"]["intent"], IDEA, "the words are kept as typed");
    assert_eq!(draft["description"], IDEA);
    assert_eq!(draft["meta"]["start_reason"], "project_type_required");
    let told = draft["meta"]["start_detail"].as_str().expect("a reason");
    assert!(told.contains("Answer the question"), "{told}");
    assert!(told.contains("then activate the project"), "{told}");
    assert!(
        !told.contains("by itself"),
        "a draft does not start by itself: {told}"
    );

    let question = trial.only_question(&project).await;
    assert_eq!(question.status, "pending");
    assert_plain(
        &question,
        "A small web page where a household can keep one shared shopping list",
    );

    // The person answers in the words of the choice; the project has its type and its start card.
    assert_eq!(trial.start_cards(&project).await, 1);
    let (status, decided) = trial
        .answer(ALICE, question.id, "approve", "Build something new")
        .await;
    assert_eq!(status, 200, "{decided}");
    let known = trial.project(&project).await;
    assert_eq!(known["project_type_code"], "delivery", "{known}");
    assert_eq!(known["status"], "draft", "a person still activates it");
    assert_ne!(known["meta"]["start_reason"], "project_type_required");
    assert_eq!(trial.start_cards(&project).await, 1);
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.11 — the whole path of one idea: question, answer, activation, one run
/// on the project's start card.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_answered_idea_has_its_start_card_and_starts_once() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    support::publish_start_process(&trial.running, ALICE).await;

    let (status, draft) = trial.idea(ALICE, IDEA).await;
    assert_eq!(status, 201, "{draft}");
    let project = id(&draft);
    let question = trial.only_question(&project).await;
    let (status, decided) = trial.answer(ALICE, question.id, "approve", "1").await;
    assert_eq!(status, 200, "{decided}");
    assert_eq!(trial.runs(&project).await, 0, "a draft does not run");

    let (status, active) = trial
        .call("projects.activate", ALICE, json!({"id": project}))
        .await;
    assert_eq!(status, 200, "{active}");
    let started = trial.project(&project).await;
    assert_eq!(started["meta"]["start_state"], "started", "{started}");
    assert_eq!(trial.start_cards(&project).await, 1);
    assert_eq!(trial.runs(&project).await, 1);
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unsure_request_is_kept_and_asked_about_once() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("bug").await;

    let request = trial.request("ask-1", IDEA).await;
    let request_id = id(&request);
    assert_eq!(request["status"], "draft", "{request}");
    let question = trial.only_question(&request_id).await;
    assert_plain(
        &question,
        "A small web page where a household can keep one shared shopping list",
    );

    // A screen gets the same question in parts: the idea and the choices, without a code.
    let (status, page) = trial
        .call("approvals.list", ALICE, json!({"status": "pending"}))
        .await;
    assert_eq!(status, 200, "{page}");
    let listed = page["items"]
        .as_array()
        .expect("the approvals")
        .iter()
        .find(|approval| approval["id"] == question.id.to_string())
        .expect("the question is listed");
    let shown = &listed["question"];
    assert_eq!(shown["question"], "What kind of request is this?");
    assert_eq!(shown["words"], IDEA.replace('\n', " "));
    assert_eq!(shown["choices"][0]["title"], "Something new", "{shown}");
    assert!(shown["choices"][0]["key"].is_null(), "{shown}");
    for part in ["after", "if_none"] {
        assert!(shown[part].as_str().is_some_and(|text| !text.is_empty()));
    }

    // The same request sent again keeps the one question.
    trial.request("ask-1", IDEA).await;
    assert_eq!(trial.only_question(&request_id).await.id, question.id);

    // An ordinary clarification can still be asked next to it.
    let (status, other) = trial
        .call(
            "project_requests.clarify",
            REVIEWER,
            json!({"id": request_id, "missing_fields": ["size_estimate"]}),
        )
        .await;
    assert_eq!(status, 200, "{other}");

    let (status, decided) = trial
        .answer(ALICE, question.id, "approve", "Something new")
        .await;
    assert_eq!(status, 200, "{decided}");
    let kind = |request: &Value| request["payload"]["classification"].clone();
    let (_, answered) = trial
        .call("project_requests.get", ALICE, json!({"id": request_id}))
        .await;
    assert_eq!(kind(&answered), "new_feature", "{answered}");

    // Sent once more, the request keeps the person's answer and the model is not asked.
    let asked = trial.stub.hits.get();
    let again = trial.request("ask-1", IDEA).await;
    assert_eq!(kind(&again), "new_feature", "{again}");
    assert_eq!(trial.stub.hits.get(), asked);
    assert_eq!(trial.questions(&request_id).await.len(), 1);
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_same_idea_sent_again_returns_the_same_draft() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;

    let ((first_status, first), (second_status, second)) =
        tokio::join!(trial.idea(ALICE, IDEA), trial.idea(ALICE, IDEA));
    assert!(
        first_status < 300 && second_status < 300,
        "{first} {second}"
    );
    let project = id(&first);
    assert_eq!(id(&second), project, "two copies of one call, one draft");
    assert_eq!(trial.ideas_kept(IDEA).await, 1);
    let question = trial.only_question(&project).await;

    // After the answer the same idea is still the same project, and nothing is asked again.
    let (status, decided) = trial.answer(ALICE, question.id, "approve", "1").await;
    assert_eq!(status, 200, "{decided}");
    let (status, again) = trial.idea(ALICE, IDEA).await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(id(&again), project);
    assert_eq!(again["project_type_code"], "delivery");
    assert_eq!(trial.questions(&project).await.len(), 1);

    // Another idea, and the same idea of another person, are their own projects.
    let (status, other) = trial.idea(ALICE, "A page with the bus times").await;
    assert_eq!(status, 201, "{other}");
    let (status, theirs) = trial.idea(REVIEWER, IDEA).await;
    assert_eq!(status, 201, "{theirs}");
    assert_eq!(trial.ideas_kept(IDEA).await, 2);
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_first_of_two_answers_stands() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    let (_, draft) = trial.idea(ALICE, IDEA).await;
    let project = id(&draft);
    let question = trial.only_question(&project).await;

    let ((one, first), (two, second)) = tokio::join!(
        trial.answer(ALICE, question.id, "approve", "Build something new"),
        trial.answer(REVIEWER, question.id, "approve", "Improve how work is done"),
    );
    let (winner, loser) = if one == 200 {
        ("delivery", two)
    } else {
        assert_eq!(two, 200, "{first} {second}");
        ("improvement", one)
    };
    assert_eq!(loser, 409, "{first} {second}");
    assert_eq!(trial.project(&project).await["project_type_code"], winner);

    let (status, late) = trial.answer(ALICE, question.id, "approve", "1").await;
    assert_eq!(status, 409, "{late}");
    assert_eq!(trial.project(&project).await["project_type_code"], winner);
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_answer_outside_the_choices_keeps_the_question_open() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    let (_, draft) = trial.idea(ALICE, IDEA).await;
    let project = id(&draft);
    let question = trial.only_question(&project).await;

    for note in ["9", "yes please", "generic"] {
        let (status, refused) = trial.answer(ALICE, question.id, "approve", note).await;
        assert_eq!(status, 422, "{note}: {refused}");
        assert!(
            refused.to_string().contains("1. Build something new"),
            "the refusal repeats the choices: {refused}"
        );
    }
    assert_eq!(trial.only_question(&project).await.status, "pending");
    let (status, decided) = trial.answer(ALICE, question.id, "approve", "1.").await;
    assert_eq!(status, 200, "{decided}");
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.6 — the sweep that expires a request is the one the worker runs; that the worker
/// runs it is `project_request_timeout.rs`, in the server.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unanswered_question_is_never_a_dead_end() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;

    // The type is set by hand: the question is withdrawn and cannot be answered any more.
    let (_, draft) = trial.idea(ALICE, IDEA).await;
    let project = id(&draft);
    let question = trial.only_question(&project).await;
    let version = draft["version"].to_string();
    let (status, updated) = trial
        .running
        .invoke(
            "projects.update",
            ALICE,
            json!({"id": project, "project_type_code": "operations"}),
            Some(&version),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    assert_eq!(trial.only_question(&project).await.status, "voided");
    let (status, late) = trial.answer(ALICE, question.id, "approve", "1").await;
    assert_eq!(status, 409, "{late}");
    assert_eq!(
        trial.project(&project).await["project_type_code"],
        "operations"
    );

    // The question is declined: the draft stays, and the same idea sent again asks once more.
    let idea = "A page with the opening hours";
    let (_, draft) = trial.idea(ALICE, idea).await;
    let project = id(&draft);
    let question = trial.only_question(&project).await;
    let (status, declined) = trial
        .answer(ALICE, question.id, "reject", "None of these")
        .await;
    assert_eq!(status, 200, "{declined}");
    assert_eq!(trial.project(&project).await["status"], "draft");
    let (status, again) = trial.idea(ALICE, idea).await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(id(&again), project);
    let asked = trial.questions(&project).await;
    let states: Vec<&str> = asked.iter().map(|asked| asked.status.as_str()).collect();
    assert_eq!(states, ["rejected", "pending"]);

    // Declining the second one too, the project asks for a choice on its page and no longer sends
    // anybody to a question that is gone; the type chosen there lets the draft be activated.
    let (status, declined) = trial.answer(ALICE, asked[1].id, "reject", "No").await;
    assert_eq!(status, 200, "{declined}");
    let meta = trial.project(&project).await["meta"].clone();
    let told = meta["start_detail"].as_str().expect("a reason");
    assert!(told.contains("Choose its type"), "{told}");
    assert!(!told.contains("Answer the question"), "{told}");
    let (status, typed) = trial.set_type(&project, "delivery").await;
    assert_eq!(status, 200, "{typed}");
    let shown = typed["output"]["project"]["meta"].clone();
    assert_eq!(shown["start_reason"], "project_not_active", "{typed}");
    assert_eq!(trial.project(&project).await["meta"], shown);

    // The project is archived: its question goes with it.
    let (_, draft) = trial.idea(ALICE, "A page with the prices").await;
    let project = id(&draft);
    let (status, archived) = trial
        .call("projects.archive", ALICE, json!({"id": project}))
        .await;
    assert_eq!(status, 200, "{archived}");
    assert_eq!(trial.only_question(&project).await.status, "voided");

    // The request is refused: so does its question.
    trial.stub.set(laya_choice_with_confidence("bug", 0.11));
    let request = id(&trial.request("ask-6", IDEA).await);
    let (status, rejected) = trial
        .call("project_requests.reject", ALICE, json!({"id": request}))
        .await;
    assert_eq!(status, 200, "{rejected}");
    assert_eq!(trial.only_question(&request).await.status, "voided");

    // The request expires: its question goes with it, takes no late answer, and the same wish sent
    // again is asked about like a new one. A request that is not due keeps its question.
    let stale = id(&trial.request("ask-6-stale", IDEA).await);
    let fresh = id(&trial.request("ask-6-fresh", IDEA).await);
    sqlx::query(
        "UPDATE project_request SET created_at = now() - interval '25 hours' WHERE id = $1::uuid",
    )
    .bind(&stale)
    .execute(&trial.pg.super_pool)
    .await
    .expect("nobody answers for 25 hours");
    conveyor_actions::governance::requests::expire_stale(
        &trial.pg.runtime,
        "conveyor-test",
        trial.seeded.tenant,
    )
    .await
    .expect("the worker's sweep");
    let question = trial.only_question(&stale).await;
    assert_eq!(question.status, "voided", "the request expired");
    let (status, late) = trial.answer(ALICE, question.id, "approve", "1").await;
    assert_eq!(status, 409, "{late}");
    assert_eq!(trial.only_question(&fresh).await.status, "pending");
    let again = id(&trial.request("ask-6-again", IDEA).await);
    assert_eq!(trial.only_question(&again).await.status, "pending");
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_cannot_answer_its_own_question() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, kind)
         VALUES ('dev:helper', 'helper@dev.invalid', 'Helper', 'agent') RETURNING id",
    )
    .fetch_one(&trial.pg.super_pool)
    .await
    .expect("insert the agent");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(trial.seeded.tenant_id)
        .bind(agent)
        .execute(&trial.pg.super_pool)
        .await
        .expect("make the agent a member");
    // The tenant lets machines send ideas and decide approvals; the question itself must refuse.
    sqlx::query(
        "INSERT INTO channel_action_grant (tenant_id, channel_kind, action, allowed)
         VALUES ($1, 'mcp', 'projects.from_intent', true), ($1, 'mcp', 'approvals.decide', true)",
    )
    .bind(trial.seeded.tenant_id)
    .execute(&trial.pg.super_pool)
    .await
    .expect("grant the machine channel");

    let (status, draft) = trial.idea("dev:helper", IDEA).await;
    assert_eq!(status, 201, "{draft}");
    let project = id(&draft);
    let question = trial.only_question(&project).await;
    let (status, refused) = trial
        .answer("dev:helper", question.id, "approve", "1")
        .await;
    assert!((400..500).contains(&status), "{status} {refused}");
    assert_ne!(refused["type"], "action-forbidden", "{refused}");
    assert_eq!(trial.only_question(&project).await.status, "pending");
    assert_eq!(
        trial.project(&project).await["project_type_code"],
        Value::Null
    );

    let (status, decided) = trial.answer(ALICE, question.id, "approve", "1").await;
    assert_eq!(status, 200, "a person answers it: {decided}");
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.13 — neither a published delegation nor a policy row that admits agents lets a
/// machine answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_delegation_or_policy_lets_a_machine_answer() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    let (_, draft) = trial.idea(ALICE, IDEA).await;
    let project = id(&draft);
    let request = id(&trial.request("ask-7", IDEA).await);
    let delegation: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, title, kind, status, category, publishable,
                               published_at, published_by)
         VALUES ($1, $2::uuid, 'Standing delegation', 'document', 'active', 'decision', true,
                 now(), $3)
         RETURNING id",
    )
    .bind(trial.seeded.tenant_id)
    .bind(&project)
    .bind(trial.seeded.user_id)
    .fetch_one(&trial.pg.super_pool)
    .await
    .expect("publish the delegation");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, kind)
         VALUES ('dev:seat', 'seat@dev.invalid', 'Seat', 'agent') RETURNING id",
    )
    .fetch_one(&trial.pg.super_pool)
    .await
    .expect("insert the approver seat");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(trial.seeded.tenant_id)
        .bind(agent)
        .execute(&trial.pg.super_pool)
        .await
        .expect("make the seat a member");

    for (subject, gate) in [
        (&project, "project.clarify"),
        (&request, "project_request.clarify"),
    ] {
        let question = trial.only_question(subject).await.id;
        let input = json!({"approval_id": question, "decision": "delegate", "note": "1",
                           "delegation_ref": delegation});
        for token in ["dev:seat", ALICE] {
            let (status, refused) = trial.call("approvals.decide", token, input.clone()).await;
            assert_eq!(status, 403, "{gate} delegated by {token}: {refused}");
            assert_eq!(refused["type"], "human_only_gate", "{refused}");
        }
        sqlx::query(
            "INSERT INTO approval_policy (tenant_id, action, approval, self_approval, approver_kind)
             VALUES ($1, $2, 'required', 'forbidden', 'agent')",
        )
        .bind(trial.seeded.tenant_id)
        .bind(gate)
        .execute(&trial.pg.super_pool)
        .await
        .expect("a policy that admits agents");
        // Through the login of the seat, and as the machine decision the policy row admits.
        let (status, refused) = trial.answer("dev:seat", question, "approve", "1").await;
        assert_eq!(status, 403, "{gate} by policy: {refused}");
        for kind in [
            conveyor_domain::DecisionKind::Approve,
            conveyor_domain::DecisionKind::Reject,
        ] {
            let mut tx = conveyor_store::begin_scoped(&trial.pg.runtime, trial.seeded.tenant)
                .await
                .expect("open a transaction");
            let refused = conveyor_store::approval::record_decision_tx(
                &mut tx,
                trial.seeded.tenant,
                question,
                &conveyor_domain::Decision {
                    approver_id: agent,
                    kind,
                    note: "1".to_owned(),
                    decided_by_kind: conveyor_domain::DeciderKind::Agent,
                    via: None,
                    item_decisions: None,
                },
                false,
            )
            .await
            .expect_err("an agent's decision");
            assert!(refused.to_string().contains("human"), "{refused}");
        }
        assert_eq!(trial.only_question(subject).await.status, "pending");
        let (status, decided) = trial.answer(ALICE, question, "approve", "1").await;
        assert_eq!(status, 200, "a person answers it: {decided}");
    }
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_without_a_type_is_asked_before_its_first_run() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    support::publish_start_process(&trial.running, ALICE).await;

    let (status, created) = trial
        .call("projects.create", ALICE, json!({"title": "Shopping list"}))
        .await;
    assert_eq!(status, 201, "{created}");
    let project = id(&created);
    assert_eq!(created["status"], "active");
    assert_eq!(created["meta"]["start_reason"], "project_type_required");
    assert_eq!(trial.runs(&project).await, 0);
    let question = trial.only_question(&project).await;
    assert_plain(&question, "Shopping list");

    // An explicit start says the same, and neither it nor the worker's retry asks again.
    let (status, refused) = trial
        .call("projects.execute", ALICE, json!({"project_id": project}))
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "project_type_required", "{refused}");
    let retry = || {
        conveyor_actions::board::projects::retry_pending_project_starts(
            &trial.pg.runtime,
            "conveyor-test",
            trial.seeded.tenant,
        )
    };
    assert!(retry().await.expect("the worker's retry").is_empty());
    assert_eq!(trial.only_question(&project).await.id, question.id);

    let (status, decided) = trial.answer(REVIEWER, question.id, "approve", "1").await;
    assert_eq!(status, 200, "{decided}");
    let started = trial.project(&project).await;
    assert_eq!(started["project_type_code"], "delivery");
    assert_eq!(started["meta"]["start_state"], "started", "{started}");
    assert_eq!(trial.runs(&project).await, 1, "the answer starts the run");
    assert!(retry().await.expect("the worker's retry").is_empty());
    assert_eq!(trial.runs(&project).await, 1);

    // A declined question is not repeated by the worker; an explicit start asks once more.
    let (_, created) = trial
        .call("projects.create", ALICE, json!({"title": "Bus times"}))
        .await;
    let project = id(&created);
    let question = trial.only_question(&project).await;
    let (status, declined) = trial.answer(ALICE, question.id, "reject", "Later").await;
    assert_eq!(status, 200, "{declined}");
    assert!(retry().await.expect("the worker's retry").is_empty());
    assert_eq!(trial.questions(&project).await.len(), 1);
    let (status, refused) = trial
        .call("projects.execute", ALICE, json!({"project_id": project}))
        .await;
    assert_eq!(status, 409, "{refused}");
    let asked = trial.questions(&project).await;
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[1].status, "pending", "the refusal kept the question");

    // The worker opens no question of its own: old projects without a type must not flood a
    // person. The project itself says what it needs.
    let (_, created) = trial
        .call("projects.create", ALICE, json!({"title": "Old project"}))
        .await;
    let project = id(&created);
    sqlx::query("DELETE FROM approval WHERE id = $1")
        .bind(trial.only_question(&project).await.id)
        .execute(&trial.pg.super_pool)
        .await
        .expect("make it a project nobody was asked about");
    assert!(retry().await.expect("the worker's retry").is_empty());
    assert_eq!(trial.questions(&project).await.len(), 0);
    let meta = trial.project(&project).await["meta"].clone();
    assert_eq!(meta["start_reason"], "project_type_required", "{meta}");
    let told = meta["start_detail"].as_str().expect("a reason");
    assert!(told.contains("Choose its type"), "{told}");
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.14 — a question announces itself like every approval, and every project that
/// waits for a type is found in one list, also one that was never tried or asked about.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn projects_that_wait_for_a_type_are_visible() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    support::publish_start_process(&trial.running, ALICE).await;

    let (_, draft) = trial.idea(ALICE, IDEA).await;
    let asked = id(&draft);
    let request = id(&trial.request("ask-14", IDEA).await);
    for (subject, gate) in [
        (&asked, "project.clarify"),
        (&request, "project_request.clarify"),
    ] {
        let question = trial.only_question(subject).await.id;
        let announced: Vec<Value> = sqlx::query_scalar(
            "SELECT payload FROM event
              WHERE tenant_id = $1 AND type = 'approval.requested' AND aggregate_id = $2",
        )
        .bind(trial.seeded.tenant_id)
        .bind(question)
        .fetch_all(&trial.pg.super_pool)
        .await
        .expect("read the announcements");
        assert_eq!(announced.len(), 1, "{gate}: {announced:?}");
        assert!(announced[0].to_string().contains(gate), "{announced:?}");
    }

    // An older project: active, no type, and no start was ever tried.
    let (_, created) = trial
        .call("projects.create", ALICE, json!({"title": "Old project"}))
        .await;
    let old = id(&created);
    sqlx::query("DELETE FROM approval WHERE project_id = $1::uuid")
        .bind(&old)
        .execute(&trial.pg.super_pool)
        .await
        .expect("nobody was asked about it");
    let stored = || {
        sqlx::query_scalar::<_, Value>("SELECT meta FROM project WHERE id = $1::uuid")
            .bind(&old)
            .fetch_one(&trial.pg.super_pool)
    };
    sqlx::query(
        "UPDATE project SET meta = meta - 'start_state' - 'start_reason' - 'start_detail'
                                        - 'start_asked'
          WHERE id = $1::uuid",
    )
    .bind(&old)
    .execute(&trial.pg.super_pool)
    .await
    .expect("forget the start record");
    let before = stored().await.expect("read the stored project");
    let (_, typed) = trial
        .call(
            "projects.create",
            ALICE,
            json!({"title": "Typed", "project_type_code": "delivery"}),
        )
        .await;

    let waiting = trial.waiting_for_a_type().await;
    let told = |project: &str| {
        waiting
            .iter()
            .find(|(found, _)| found == project)
            .map(|(_, told)| told.as_str())
    };
    assert!(
        told(&asked)
            .expect("the idea")
            .contains("Answer the question")
    );
    assert!(
        told(&old)
            .expect("the old project")
            .contains("Choose its type")
    );
    assert_eq!(told(&id(&typed)), None);
    assert_eq!(waiting.len(), 2, "{waiting:?}");
    // Reading changed nothing and asked nobody; a type set by hand does not start an old project.
    assert_eq!(stored().await.expect("read it again"), before);
    assert_eq!(trial.questions(&old).await.len(), 0);
    trial.type_starts_nothing(&old).await;
    assert_eq!(trial.runs(&old).await, 0);
    assert!(
        trial
            .waiting_for_a_type()
            .await
            .iter()
            .all(|(id, _)| *id != old)
    );
    // What it says to do starts it.
    trial.pause_and_activate(&old).await;
    assert_eq!(trial.runs(&old).await, 1);

    // One that did start needs no such message, whether its start is on record or only its work.
    for recorded in [true, false] {
        let (_, created) = trial
            .call(
                "projects.create",
                ALICE,
                json!({"title": format!("At work {recorded}"), "project_type_code": "delivery"}),
            )
            .await;
        let working = id(&created);
        assert_eq!(trial.runs(&working).await, 1, "{created}");
        sqlx::query(
            "UPDATE project SET project_type_code = NULL,
                    meta = CASE WHEN $2 THEN meta ELSE meta - 'start_state' END
              WHERE id = $1::uuid",
        )
        .bind(&working)
        .bind(recorded)
        .execute(&trial.pg.super_pool)
        .await
        .expect("it has no type");
        let (status, typed) = trial.set_type(&working, "delivery").await;
        assert_eq!(status, 200, "{typed}");
        let meta = typed["output"]["project"]["meta"].clone();
        assert_eq!(meta.get("start_detail"), None, "{meta}");
        assert_eq!(trial.runs(&working).await, 1);
    }
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.15 — a type that was switched off after the question was asked is no answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_type_that_was_switched_off_is_refused_and_the_question_stays_open() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    let (_, draft) = trial.idea(ALICE, IDEA).await;
    let project = id(&draft);
    let question = trial.only_question(&project).await;
    sqlx::query(
        "UPDATE catalogue_entry SET is_active = false
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'delivery'",
    )
    .bind(trial.seeded.tenant_id)
    .execute(&trial.pg.super_pool)
    .await
    .expect("switch the type off");

    let (status, refused) = trial
        .answer(ALICE, question.id, "approve", "Build something new")
        .await;
    assert_eq!(status, 409, "{refused}");
    let told = refused.to_string();
    assert!(told.contains("Build something new"), "{told}");
    assert!(told.contains("switched off"), "{told}");
    let still = trial.only_question(&project).await;
    assert_eq!(still.status, "pending");
    assert_eq!(still.meta.get("answer_key"), None, "nothing was recorded");
    assert_eq!(
        trial.project(&project).await["project_type_code"],
        Value::Null
    );
    let (status, decided) = trial
        .answer(ALICE, question.id, "approve", "Improve how work is done")
        .await;
    assert_eq!(status, 200, "{decided}");
    assert_eq!(
        trial.project(&project).await["project_type_code"],
        "improvement"
    );
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.16 — an active project continues by itself when its type is set by hand, and a
/// paused one does not say that it will.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_type_set_by_hand_lets_a_waiting_project_continue() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    support::publish_start_process(&trial.running, ALICE).await;
    let told = |project: &Value| {
        project["meta"]["start_detail"]
            .as_str()
            .expect("a reason")
            .to_owned()
    };

    let (_, created) = trial
        .call("projects.create", ALICE, json!({"title": "Opening hours"}))
        .await;
    let project = id(&created);
    assert!(told(&created).contains("continues by itself"));
    let (status, paused) = trial
        .call("projects.pause", ALICE, json!({"id": project}))
        .await;
    assert_eq!(status, 200, "{paused}");
    let idle = told(&paused["project"]);
    assert!(idle.contains("then activate the project"), "{idle}");
    let (status, active) = trial
        .call("projects.activate", ALICE, json!({"id": project}))
        .await;
    assert_eq!(status, 200, "{active}");
    assert!(told(&active["project"]).contains("continues by itself"));

    let (status, typed) = trial.set_type(&project, "delivery").await;
    assert_eq!(status, 200, "{typed}");
    let meta = typed["output"]["project"]["meta"].clone();
    assert_eq!(meta["start_state"], "started", "{typed}");
    assert_eq!(meta.get("start_detail"), None, "{typed}");
    assert_eq!(trial.runs(&project).await, 1);
    assert_eq!(trial.only_question(&project).await.status, "voided");
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.12 — a project whose start card is gone says so, instead of answering that it
/// already started.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_without_a_start_card_says_it_did_not_start() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    let (status, draft) = trial
        .call(
            "projects.draft",
            ALICE,
            json!({"title": "No card", "project_type_code": "delivery"}),
        )
        .await;
    assert_eq!(status, 201, "{draft}");
    let project = id(&draft);
    // The state of the projects that were made without the card: no card and no recorded start.
    sqlx::query(
        "UPDATE card SET archived_at = now()
          WHERE tenant_id = $1 AND board_id IN (SELECT id FROM board WHERE project_id = $2::uuid)",
    )
    .bind(trial.seeded.tenant_id)
    .bind(&project)
    .execute(&trial.pg.super_pool)
    .await
    .expect("remove the start card");
    sqlx::query(
        "UPDATE project SET meta = meta - 'start_state' - 'start_reason' - 'start_detail'
                                        - 'start_card_id'
          WHERE id = $1::uuid",
    )
    .bind(&project)
    .execute(&trial.pg.super_pool)
    .await
    .expect("forget the start record");

    let (status, active) = trial
        .call("projects.activate", ALICE, json!({"id": project}))
        .await;
    assert_eq!(status, 200, "{active}");
    let meta = trial.project(&project).await["meta"].clone();
    assert_eq!(meta["start_state"], "pending", "{meta}");
    assert_eq!(meta["start_reason"], "start_card_missing", "{meta}");
    let told = meta["start_detail"].as_str().expect("a reason");
    assert!(told.contains("not started, because its start card is missing"));
    assert_eq!(trial.start_cards(&project).await, 0, "no card is made");
    assert_eq!(trial.runs(&project).await, 0);

    // An explicit start says the same, and what a person can do about it works.
    let (status, refused) = trial
        .call("projects.execute", ALICE, json!({"project_id": project}))
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "start_card_missing", "{refused}");
    assert_eq!(refused["detail"].as_str(), Some(told), "{refused}");
    assert!(
        told.contains("add a card of the type \"Project start request analysis\""),
        "{told}"
    );
    let (board, lane): (Uuid, Uuid) = sqlx::query_as(
        "SELECT b.id, l.id FROM board b JOIN list l ON l.board_id = b.id
          WHERE b.project_id = $1::uuid AND l.kind = 'intake' LIMIT 1",
    )
    .bind(&project)
    .fetch_one(&trial.pg.super_pool)
    .await
    .expect("the board's intake");
    let (status, card) = trial
        .call(
            "cards.create",
            ALICE,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": "Start",
                "card_type_code": "project_start_request_analysis",
            }),
        )
        .await;
    assert_eq!(status, 201, "{card}");
    support::publish_start_process(&trial.running, ALICE).await;
    let (status, run) = trial
        .call("projects.execute", ALICE, json!({"project_id": project}))
        .await;
    assert_eq!(status, 200, "{run}");
    assert_eq!(trial.runs(&project).await, 1);
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.26 — every other way to start work on the start card takes the same check. The
/// coach's retry asks nobody, so its open cases do not become a question each, and its case says
/// why nothing started. A person who then only fills in the type starts nothing with it; the type
/// continues a start only when a person had asked for that start.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_way_to_start_passes_over_a_missing_type() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    support::publish_start_process(&trial.running, ALICE).await;
    sqlx::query("DELETE FROM decision_policy WHERE kind = 'coach.remedy'")
        .execute(&trial.pg.super_pool)
        .await
        .expect("the coach takes the remedy of its table");

    // By a person: each refuses, and together they ask one question.
    let (project, card, run) = trial.failed_without_a_type("By hand").await;
    let binding = job_binding(&trial.pg, trial.seeded.tenant_id).await;
    let workflow: Uuid = sqlx::query_scalar(
        "INSERT INTO workflow (tenant_id, key, title, status)
         VALUES ($1, 'by.hand', 'By hand', 'published') RETURNING id",
    )
    .bind(trial.seeded.tenant_id)
    .fetch_one(&trial.pg.super_pool)
    .await
    .expect("publish a workflow");
    let artifact: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact (tenant_id, phase_code, plateau, artifact_kind, title)
         VALUES ($1, 'a', 'psa', 'catalog', 'What the receiver needs') RETURNING id",
    )
    .bind(trial.seeded.tenant_id)
    .fetch_one(&trial.pg.super_pool)
    .await
    .expect("an artefact to hand over");
    let version: i64 = sqlx::query_scalar("SELECT version FROM card WHERE id = $1")
        .bind(card)
        .fetch_one(&trial.pg.super_pool)
        .await
        .expect("read the card");
    let version = version.to_string();
    for (action, input) in [
        (
            "process_runs.start",
            json!({"card_id": card, "process_key": "project_start_request_analysis.READY"}),
        ),
        ("runs.regenerate", json!({"run_id": run})),
        ("runs.create", json!({"card_id": card})),
        (
            "cards.assign",
            json!({"card_id": card, "job_binding_id": binding, "note": "Please take it",
                   "acceptance": ["it runs"], "artifact_ids": [artifact]}),
        ),
        (
            "workflow_runs.start",
            json!({"workflow_id": workflow, "project_id": project, "card_id": card}),
        ),
    ] {
        let expected = (action == "cards.assign").then_some(version.as_str());
        let (status, body) = trial
            .running
            .invoke(action, ALICE, input, expected, None, None)
            .await;
        let refused = body.get("output").cloned().unwrap_or(body);
        assert_eq!(status, 409, "{action}: {refused}");
        assert_eq!(
            refused["type"], "project_type_required",
            "{action}: {refused}"
        );
        assert_eq!(trial.runs(&project).await, 1, "{action} started a run");
        assert_eq!(trial.only_question(&project).await.status, "pending");
    }

    // A person asked for that start, so the type continues it.
    let (status, typed) = trial.set_type(&project, "delivery").await;
    assert_eq!(status, 200, "{typed}");
    assert_eq!(trial.runs(&project).await, 2, "{typed}");

    // By the coach, for two old projects: nothing starts, nobody is asked, the case says why. The
    // second one was started in its time, and its record of that stays.
    for (title, was_started) in [("Old one", false), ("Old two", true)] {
        let (project, card, run) = trial.failed_without_a_type(title).await;
        if was_started {
            sqlx::query(
                "UPDATE project SET meta = meta || '{\"start_state\": \"started\"}'
                  WHERE id = $1::uuid",
            )
            .bind(&project)
            .execute(&trial.pg.super_pool)
            .await
            .expect("its start is on record");
        }
        let case = trial.coach_case(card, run).await;
        let remedied = trial.coach_remedies("service", case).await;
        assert_eq!(remedied["remedy_class"], "retry", "{remedied}");
        assert_eq!(trial.runs(&project).await, 1, "the retry started a run");
        assert!(trial.questions(&project).await.is_empty(), "it asked");
        let (status, page) = trial.call("coach.list", ALICE, json!({})).await;
        assert_eq!(status, 200, "{page}");
        let shown = page["items"]
            .as_array()
            .expect("the cases")
            .iter()
            .find(|item| item["id"] == case.to_string())
            .expect("the case is listed");
        let effect = &shown["remedy"]["detail"]["effect"];
        assert_eq!(effect["waits_for"], "project_type_required", "{shown}");
        let why = effect["reason"].as_str().expect("a reason");
        assert!(why.contains("Choose its type."), "{why}");
        let meta = trial.project(&project).await["meta"].clone();
        if was_started {
            assert_eq!(meta["start_state"], "started", "{meta}");
        } else {
            assert_eq!(meta["start_detail"], why, "the project says the same");
        }

        // Nobody asked for a start, so the type alone starts nothing. One that was started in its
        // time does not say that it was not.
        if was_started {
            let (status, typed) = trial.set_type(&project, "delivery").await;
            assert_eq!(status, 200, "{typed}");
            assert_eq!(trial.runs(&project).await, 1, "the type started work");
            let meta = typed["output"]["project"]["meta"].clone();
            assert_eq!(meta.get("start_detail"), None, "{meta}");
        } else {
            trial.type_starts_nothing(&project).await;
        }

        // A person starts it.
        let (status, started) = trial
            .call("projects.execute", ALICE, json!({"project_id": project}))
            .await;
        assert_eq!(status, 200, "{started}");
        assert_eq!(trial.runs(&project).await, 2);
    }
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.27 — an agent is no person: what it starts, and the coach's retry that it
/// applies, asks nobody, and the type that somebody fills in afterwards starts nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_start_that_an_agent_tried_is_not_continued_by_a_type() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    support::publish_start_process(&trial.running, ALICE).await;
    sqlx::query("DELETE FROM decision_policy WHERE kind = 'coach.remedy'")
        .execute(&trial.pg.super_pool)
        .await
        .expect("the coach takes the remedy of its table");
    trial.an_agents_start().await;
    trial.an_agents_retry().await;
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.28 — who declines the question, cancels the task or pauses the project withdraws
/// the start that was asked for: a type starts nothing, and activating the project is a new request.
/// That a cancellation waits for the project's row is `mcp_tasks.rs`, in the API.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_withdrawn_start_is_not_continued_by_a_type() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    support::publish_start_process(&trial.running, ALICE).await;
    for withdrawal in [Withdrawal::Decline, Withdrawal::Cancel, Withdrawal::Pause] {
        trial.a_withdrawn_start(withdrawal).await;
    }
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.29 — an older project that cannot be activated now is not told to pause: its
/// message names what it waits for, and that is what starts it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_that_cannot_be_activated_is_not_told_to_pause() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    support::publish_start_process(&trial.running, ALICE).await;
    let (status, programme) = trial
        .call("programmes.create", ALICE, json!({"name": "Programme"}))
        .await;
    assert_eq!(status, 201, "{programme}");
    let programme = id(&programme);
    let (status, tranche) = trial
        .call(
            "tranches.create",
            ALICE,
            json!({"programme_id": programme, "number": 1, "name": "First"}),
        )
        .await;
    assert_eq!(status, 201, "{tranche}");
    let tranche = id(&tranche);
    let authorising: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence,
                                               reviewed_by)
         VALUES ($1, $2::uuid, 'continue', '{\"acceptance\": \"fixture\"}'::jsonb, $3)
         RETURNING id",
    )
    .bind(trial.seeded.tenant_id)
    .bind(&tranche)
    .bind(trial.seeded.user_id)
    .fetch_one(&trial.pg.super_pool)
    .await
    .expect("the review that authorises the tranche");
    let set_state = async |state: &str| {
        sqlx::query(
            "UPDATE programme_tranche
                SET state = $2, authorisation_review_id = CASE WHEN $2 = 'planned' THEN NULL
                                                               ELSE $3 END
              WHERE id = $1::uuid",
        )
        .bind(&tranche)
        .bind(state)
        .bind(authorising)
        .execute(&trial.pg.super_pool)
        .await
        .expect("set the tranche state");
    };

    let mut planned = String::new();
    for (case, state, in_tranche, says) in [
        ("planned", "planned", true, "once the tranche is authorised"),
        (
            "no tranche",
            "authorised",
            false,
            "a tranche that is authorised",
        ),
        ("in review", "in_review", true, "being reviewed"),
        ("blocked", "authorised", true, "waits for other projects"),
    ] {
        set_state(state).await;
        let (project, _, _) = trial.failed_without_a_type(case).await;
        sqlx::query(
            "UPDATE project SET programme_id = $2::uuid,
                    tranche_id = CASE WHEN $3 THEN $4::uuid END
              WHERE id = $1::uuid",
        )
        .bind(&project)
        .bind(&programme)
        .bind(in_tranche)
        .bind(&tranche)
        .execute(&trial.pg.super_pool)
        .await
        .expect("it belongs to the programme");
        if case == "blocked" {
            sqlx::query(
                "INSERT INTO project_dependency (tenant_id, programme_id, from_project, to_project,
                                                 kind)
                 VALUES ($1, $2::uuid, $3::uuid, $4::uuid, 'blocks')",
            )
            .bind(trial.seeded.tenant_id)
            .bind(&programme)
            .bind(&planned)
            .bind(&project)
            .execute(&trial.pg.super_pool)
            .await
            .expect("it waits for another project");
        }
        let (status, typed) = trial.set_type(&project, "delivery").await;
        assert_eq!(status, 200, "{case}: {typed}");
        let told = typed["output"]["project"]["meta"]["start_detail"]
            .as_str()
            .unwrap_or_default();
        assert!(told.contains("is not started yet"), "{case}: {told}");
        assert!(told.contains(says), "{case}: {told}");
        assert!(!told.contains("To start it, pause it"), "{case}: {told}");
        assert_eq!(trial.runs(&project).await, 1, "{case}");
        if case == "planned" {
            planned = project;
        }
    }

    // What the first one says is true: with its tranche authorised, the tranche driver's own call
    // starts it.
    let start = async || {
        conveyor_actions::board::projects::handoff_project_start(
            &trial.pg.runtime,
            "conveyor-test",
            trial.seeded.tenant,
            uuid(&planned),
        )
        .await
        .expect("the driver's call")
    };
    set_state("planned").await;
    start().await;
    assert_eq!(trial.runs(&planned).await, 1);
    set_state("authorised").await;
    start().await;
    assert_eq!(trial.runs(&planned).await, 2);
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.21 — a meeting's seats, an agent's job seat among them, never answer a type
/// question: the vote would close it without a type.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_meeting_cannot_answer_a_type_question() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    let (_, draft) = trial.idea(ALICE, IDEA).await;
    let project = id(&draft);
    let request = id(&trial.request("ask-21", IDEA).await);
    let questions = [
        trial.only_question(&project).await.id,
        trial.only_question(&request).await.id,
    ];
    let (status, room) = trial
        .call(
            "projects.create",
            ALICE,
            json!({"title": "Board room", "project_type_code": "architecture"}),
        )
        .await;
    assert_eq!(status, 201, "{room}");
    let list_id: Uuid = sqlx::query_scalar(
        "SELECT l.id FROM list l JOIN board b ON b.id = l.board_id
          WHERE b.tenant_id = $1 AND b.project_id = $2::uuid ORDER BY l.position, l.id LIMIT 1",
    )
    .bind(trial.seeded.tenant_id)
    .bind(id(&room))
    .fetch_one(&trial.pg.super_pool)
    .await
    .expect("a lane");
    let f = meetings::Fixture {
        project_id: id(&room),
        list_id,
        pg: trial.pg,
        running: trial.running,
        seeded: trial.seeded,
    };

    let seat = agent_seat(&f).await;
    let meeting = meetings::schedule(&f, "board", Some(meetings::policy()), None).await;
    let meeting_id = id(&meeting);
    meetings::open(&f, &meeting_id).await;
    meetings::invite(&f, &meeting_id, "job_binding", seat.binding, "member", None).await;
    call_as_agent(
        &f,
        seat.agent_principal,
        "meetings.respond",
        json!({"meeting_id": meeting_id, "participant_kind": "job_binding",
               "participant_id": seat.binding, "response": "accepted"}),
    )
    .await
    .expect("the agent takes its seat");

    for (sequence, question) in (1_i32..).zip(questions) {
        // On the agenda directly, so that closing the item is what refuses.
        let item: Uuid = sqlx::query_scalar(
            "INSERT INTO meeting_agenda_item
                 (tenant_id, meeting_id, sequence, resolved_kind, resolved_id, evidence_refs)
             VALUES ($1, $2::uuid, $3, 'approval', $4, '[]'::jsonb) RETURNING id",
        )
        .bind(f.seeded.tenant_id)
        .bind(&meeting_id)
        .bind(sequence)
        .bind(question)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("put the question on the agenda");
        call_as_agent(
            &f,
            seat.agent_principal,
            "meetings.position",
            json!({"meeting_id": meeting_id, "agenda_item_id": item,
                   "participant_kind": "job_binding", "participant_id": seat.binding,
                   "stance": "approve", "rationale": "1", "surface": "mcp"}),
        )
        .await
        .expect("the agent votes");
        let closed = call_as_human(
            &f,
            f.seeded.user_id,
            "meetings.close_item",
            json!({"meeting_id": meeting_id, "agenda_item_id": item}),
        )
        .await;
        let kept: (String, i64) = sqlx::query_as(
            "SELECT status, (SELECT count(*) FROM approval_decision WHERE approval_id = a.id)
               FROM approval a WHERE id = $1",
        )
        .bind(question)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("read the question");
        assert_eq!(
            kept,
            ("pending".to_owned(), 0),
            "the agent's vote closed the question"
        );
        let refused = closed.expect_err("the meeting cannot close the question");
        assert_eq!(refused.status, 422, "{refused:?}");
        assert_eq!(refused.code, "type_question_meeting_unsupported");

        let (status, refused) = meetings::call(
            &f.running,
            "meetings.agenda_add",
            json!({"meeting_id": meeting_id, "resolved_kind": "approval",
                   "resolved_id": question, "evidence_refs": []}),
            None,
        )
        .await;
        assert_eq!(status, 422, "{refused}");
        assert_eq!(refused["type"], "type_question_meeting_unsupported");

        // The writer refuses by itself, also for a person's seat.
        let via = json!({"surface": "meeting", "meeting_id": meeting_id});
        let mut tx = conveyor_store::begin_scoped(&f.pg.runtime, f.seeded.tenant)
            .await
            .expect("open a transaction");
        let refused = conveyor_store::approval::record_meeting_decisions_tx(
            &mut tx,
            f.seeded.tenant,
            question,
            &[conveyor_store::approval::MeetingDecisionRow {
                approver_id: Some(f.seeded.user_id),
                job_binding_id: None,
                participant_kind: "human",
                decision: "approve",
                note: "1",
                via: &via,
                decided_by_kind: "human",
            }],
            true,
        )
        .await
        .expect_err("the meeting writer refuses a type question");
        assert!(refused.to_string().contains("type question"), "{refused}");
        drop(tx);

        let answered = meetings::ok(
            &f.running,
            "approvals.decide",
            json!({"approval_id": question, "decision": "approve", "note": "1"}),
            None,
        )
        .await;
        assert_eq!(answered["status"], "approved", "a person still answers it");
    }
    f.running.shutdown().await;
}

/// @verify=ASKTYPE.22 — another tenant neither sees nor answers a type question.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_tenant_neither_reads_nor_answers_a_question() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    let other = support::seed(&trial.pg, "dev-b", "bob", "Bob").await;
    let bob = "dev:bob";
    let (_, draft) = trial.idea(ALICE, IDEA).await;
    let project = id(&draft);
    let request = id(&trial.request("ask-22", IDEA).await);

    for (action, subject) in [
        ("projects.get", &project),
        ("project_requests.get", &request),
    ] {
        let (status, refused) = trial.call(action, bob, json!({"id": subject})).await;
        assert_eq!(status, 404, "{action}: {refused}");
    }
    let (status, page) = trial.call("approvals.list", bob, json!({})).await;
    assert_eq!(status, 200, "{page}");
    assert_eq!(page["items"], json!([]), "{page}");

    let subjects = [
        (&project, Subject::Project(uuid(&project))),
        (&request, Subject::Request(uuid(&request))),
    ];
    for (subject, about) in subjects {
        let question = trial.only_question(subject).await;
        let mut tx = conveyor_store::begin_scoped(&trial.pg.runtime, other.tenant)
            .await
            .expect("open the other tenant's transaction");
        // The caller names the right tenant, and the database still shows its rows to nobody else.
        for tenant in [other.tenant, trial.seeded.tenant] {
            let seen = conveyor_store::type_question::latest_tx(&mut tx, tenant, about)
                .await
                .expect("look for the question");
            assert!(seen.is_none(), "{seen:?}");
        }
        drop(tx);
        for decision in ["approve", "reject"] {
            let (status, refused) = trial.answer(bob, question.id, decision, "1").await;
            assert_eq!(status, 404, "{decision}: {refused}");
        }
        let kept = trial.only_question(subject).await;
        assert_eq!(kept.status, "pending");
        assert_eq!(kept.meta, question.meta);
    }
    assert_eq!(
        trial.project(&project).await["project_type_code"],
        Value::Null
    );
    trial.running.shutdown().await;
}

fn uuid(id: &str) -> Uuid {
    id.parse().expect("a uuid")
}

impl Trial {
    /// Wait until a statement of this database waits for a row that another transaction holds.
    async fn someone_waits(&self) {
        for _ in 0..200 {
            let waiting: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                                 WHERE datname = current_database() AND wait_event_type = 'Lock')",
            )
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("read the waiting statements");
            if waiting {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        panic!("nothing waited for the row");
    }

    async fn lock_subject(&self, tx: &mut sqlx::PgConnection, about: Subject) {
        let tenant = self.seeded.tenant;
        match about {
            Subject::Project(id) => lock_project_tx(tx, tenant, id).await.expect("lock it"),
            Subject::Request(id) => {
                conveyor_store::project_request::lock_project_request_tx(tx, tenant, id)
                    .await
                    .expect("lock it")
                    .expect("the request");
            }
        }
    }
}

/// @verify=ASKTYPE.23 — a question that is being opened while its subject changes by hand is
/// withdrawn with it, and is not left open without a purpose.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_question_opened_during_a_change_by_hand_is_withdrawn() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    for action in [
        "projects.update",
        "projects.archive",
        "project_requests.reject",
    ] {
        let (subject, about) = if action == "project_requests.reject" {
            let request = id(&trial.request("ask-23", IDEA).await);
            let about = Subject::Request(uuid(&request));
            (request, about)
        } else {
            let (_, created) = trial
                .call("projects.draft", ALICE, json!({"title": action}))
                .await;
            let about = Subject::Project(uuid(&id(&created)));
            (id(&created), about)
        };
        sqlx::query(
            "DELETE FROM approval
              WHERE meta->>'project_id' = $1 OR meta->>'project_request_id' = $1",
        )
        .bind(&subject)
        .execute(&trial.pg.super_pool)
        .await
        .expect("nobody was asked yet");

        let mut asking = conveyor_store::begin_scoped(&trial.pg.runtime, trial.seeded.tenant)
            .await
            .expect("open a transaction");
        trial.lock_subject(&mut asking, about).await;
        open_tx(
            &mut asking,
            trial.seeded.tenant,
            about,
            None,
            "What kind?",
            &json!({}),
            &json!([]),
        )
        .await
        .expect("open the question");
        let change = async {
            match action {
                "projects.update" => trial.set_type(&subject, "delivery").await,
                "projects.archive" => trial.call(action, ALICE, json!({"id": subject})).await,
                _ => {
                    trial
                        .call(action, ALICE, json!({"id": subject, "reason": "No"}))
                        .await
                }
            }
        };
        let ((status, changed), ()) = tokio::join!(change, async {
            trial.someone_waits().await;
            asking.commit().await.expect("the question is asked");
        });
        assert_eq!(status, 200, "{action}: {changed}");
        assert_eq!(
            trial.only_question(&subject).await.status,
            "voided",
            "{action} left a question that nobody needs"
        );
    }
    trial.running.shutdown().await;
}

/// @verify=ASKTYPE.25 — an answer takes its subject before the question, as opening and
/// withdrawing do, so that the three cannot block each other.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_answer_waits_for_its_subject_without_holding_the_question() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    let (_, draft) = trial.idea(ALICE, IDEA).await;
    let project = id(&draft);
    let request = id(&trial.request("ask-23b", IDEA).await);
    for (subject, about) in [
        (&project, Subject::Project(uuid(&project))),
        (&request, Subject::Request(uuid(&request))),
    ] {
        let question = trial.only_question(subject).await.id;
        let mut holding = conveyor_store::begin_scoped(&trial.pg.runtime, trial.seeded.tenant)
            .await
            .expect("open a transaction");
        trial.lock_subject(&mut holding, about).await;
        let ((status, answered), free) =
            tokio::join!(trial.answer(ALICE, question, "approve", "1"), async {
                trial.someone_waits().await;
                let free = sqlx::query("SELECT 1 FROM approval WHERE id = $1 FOR UPDATE NOWAIT")
                    .bind(question)
                    .execute(&mut *holding)
                    .await;
                holding.rollback().await.expect("let the answer go on");
                free
            });
        free.expect("the waiting answer holds the question");
        assert_eq!(status, 200, "{answered}");
    }
    trial.running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn red_declined() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    support::publish_start_process(&trial.running, ALICE).await;
    sqlx::query("DELETE FROM decision_policy WHERE kind = 'coach.remedy'")
        .execute(&trial.pg.super_pool)
        .await
        .expect("the coach takes the remedy of its table");
    trial.a_withdrawn_start(Withdrawal::Decline).await;
    trial.running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn red_cancelled() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    support::publish_start_process(&trial.running, ALICE).await;
    sqlx::query("DELETE FROM decision_policy WHERE kind = 'coach.remedy'")
        .execute(&trial.pg.super_pool)
        .await
        .expect("the coach takes the remedy of its table");
    trial.a_withdrawn_start(Withdrawal::Cancel).await;
    trial.running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn red_paused() {
    let _guard = STUBS.lock().await;
    let trial = Trial::unsure("improvement").await;
    support::publish_start_process(&trial.running, ALICE).await;
    sqlx::query("DELETE FROM decision_policy WHERE kind = 'coach.remedy'")
        .execute(&trial.pg.super_pool)
        .await
        .expect("the coach takes the remedy of its table");
    trial.a_withdrawn_start(Withdrawal::Pause).await;
    trial.running.shutdown().await;
}
