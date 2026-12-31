//! conveyor#4714 — an unsure project or request type asks a person one plain question and
//! continues with the answer.
//!
//! Every call runs through the real HTTP action surface on a fresh Postgres database with the full
//! catalogue; only the decision model is a stub.

use crate::support;
use crate::t1_t2_declared_rules::{
    STUBS, full_fixture, laya_choice_with_confidence, seal_laya_token,
};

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

/// The whole path of one idea: question, answer, activation, one run on the project's start card.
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

/// @verify=ASKTYPE.6 — the expiry of a request is `project_request_timeout.rs`, in the worker.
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

/// Neither a published delegation nor a policy row that admits agents lets a machine answer.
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
    let (status, updated) = trial.set_type(&old, "delivery").await;
    assert_eq!(status, 200, "{updated}");
    assert_eq!(trial.runs(&old).await, 0);
    assert!(
        trial
            .waiting_for_a_type()
            .await
            .iter()
            .all(|(id, _)| *id != old)
    );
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

/// A project whose start card is gone says so, instead of answering that it already started.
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
    trial.running.shutdown().await;
}
