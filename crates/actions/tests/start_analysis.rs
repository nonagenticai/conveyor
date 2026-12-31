//! conveyor#4592 — a new project's start analysis, run from the SHIPPED start process.
//!
//! The process, its SOP and its agent come from
//! `seed/processes/types/project_start_request_analysis.yaml` and the prompt is the one the engine
//! compiles. The model is a stub, but not a compliant one: it answers from the request it actually
//! receives, the way the live model did. Told "allowed actions: none" and nothing else, it reports
//! that it is blocked; told what it owes, it writes it. A prompt that contradicts the tools
//! therefore fails here as it failed live.

use crate::support;

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const BRIEF: &str = "A small web page where one household keeps a shared shopping list: add an \
                     item, tick it off, clear the ticked items. It must work on a phone. No login \
                     in the first version.";

const PROBLEM: &str = "Two people in one house keep buying the same milk.";
const OUTCOME: &str = "Each of them sees what the other already ticked off.";

/// The answer the live judge accepted at 0.8002: a run in which nothing was done.
const DID_NOTHING: &str = "I'll execute the agent.run step for the project start request \
    analysis.\n\n**Result:** The agent.run step completed with no allowed actions available. The \
    capability section specifies `allowed actions: none`, meaning no tool calls can be made in \
    this step. The step has effectively completed as a no-op — there are no actions to execute.";

const ANALYSIS: &str = "## What the brief states\nOne household keeps one shared shopping list on \
    a web page that works on a phone.\n\n## In scope\nAdd an item, tick it off, clear ticked \
    items.\n\n## Out of scope\nLogin: the brief leaves it out of the first version.\n\n\
    ## Open questions\nHow does a household reach its own list without a login?";

/// The same analysis for a Dutch brief, under the headings the process requires.
const DUTCH_ANALYSIS: &str = "## What the brief states\nEen huishouden deelt één boodschappenlijst \
    op een webpagina die op een telefoon werkt.\n\n## In scope\nEen artikel toevoegen, afvinken en \
    afgevinkte artikelen wissen.\n\n## Out of scope\nInloggen: dat laat de opdracht weg uit de eerste \
    versie.\n\n## Open questions\nHoe opent een huishouden zijn eigen lijst zonder in te loggen?";

/// The requests a stub received.
type Bodies = Arc<Mutex<Vec<Value>>>;

struct Fixture {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
    /// What the agent answers next, when the test decides it; otherwise it reads its prompt.
    says: Arc<Mutex<Option<String>>>,
    /// What the model was sent.
    bodies: Bodies,
    /// What the judge was sent.
    judged: Bodies,
}

fn said(body: &Value, role: &str) -> String {
    let messages = body["messages"].as_array().cloned().unwrap_or_default();
    messages
        .iter()
        .filter(|message| message["role"] == role)
        .filter_map(|message| message["content"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The answer of a model that goes by its prompt, as the live one did.
fn answer(body: &Value) -> &'static str {
    let (system, task) = (said(body, "system"), said(body, "user").to_lowercase());
    let no_tools = body["tools"].as_array().is_none_or(Vec::is_empty);
    let explained = system.contains("the empty list is intended");
    let asked = task.contains("analysis") && task.contains("in scope") && task.contains("open");
    if no_tools && !(explained && asked) {
        DID_NOTHING
    } else if system.contains("shared shopping list") {
        ANALYSIS
    } else {
        "The project gives no brief to analyse."
    }
}

/// Serve `reply` at `path` and keep every request.
async fn stub(
    path: &str,
    reply: impl Fn(&Value) -> Value + Clone + Send + Sync + 'static,
) -> (String, Bodies) {
    let bodies = Bodies::default();
    let state = bodies.clone();
    let app = axum::Router::new().route(
        path,
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let answer = reply(&body);
            state.lock().expect("bodies").push(body);
            async move { axum::Json(answer) }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, bodies)
}

/// A tenant with the shipped start process, its agent without tools (as it is live), and a judge
/// that answers a bare score — the live judge gives no reason.
async fn fixture(score: f64) -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
    sqlx::query(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'project_management', 'Project management', 'active')
         ON CONFLICT (tenant_id, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the capability row");
    conveyor_store::process_seed::apply_type(
        &pg.super_pool,
        seeded.tenant,
        "project_start_request_analysis",
    )
    .await
    .expect("install the shipped start process");
    sqlx::query(
        "UPDATE capability_agent SET allowed_actions = '{}'
          WHERE tenant_id = $1 AND key = 'project_start_request_analysis'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the live executor has no tools");

    let running = support::Running::start(&pg).await;
    let says: Arc<Mutex<Option<String>>> = Arc::default();
    let scripted = says.clone();
    let (base, bodies) = stub("/api/chat/completions", move |body| {
        let content = scripted.lock().expect("says").clone();
        let content = content.unwrap_or_else(|| answer(body).to_owned());
        json!({
            "id": "chatcmpl-start-analysis",
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": content},
                "finish_reason": "stop"
            }],
            "usage": {"total_tokens": 7}
        })
    })
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    let (base, judged) = stub(
        "/v1/systemone",
        move |_| json!({"answers": {"accept": {"score": score}}}),
    )
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &base, None).await;
    support::seal_tenant_secret(
        &pg,
        seeded.tenant,
        "decision_model.token",
        "test-laya-token",
    )
    .await;
    Fixture {
        pg,
        running,
        seeded,
        says,
        bodies,
        judged,
    }
}

impl Fixture {
    /// Create the project; its start run is the one the engine started on the start card.
    async fn start(&self) -> (Uuid, Uuid) {
        self.start_with(json!({"title": "Shared shopping list", "description": BRIEF}))
            .await
    }

    async fn start_with(&self, mut project: Value) -> (Uuid, Uuid) {
        project["project_type_code"] = json!("delivery");
        let (status, body) = self
            .running
            .invoke("projects.create", TOKEN, project, None, None, None)
            .await;
        assert_eq!(status, 201, "{body}");
        let project = body["output"]["id"].as_str().expect("project id");
        let project = Uuid::parse_str(project).expect("a uuid");
        let run: Uuid =
            sqlx::query_scalar("SELECT id FROM run WHERE tenant_id = $1 AND project_id = $2")
                .bind(self.seeded.tenant_id)
                .bind(project)
                .fetch_one(&self.pg.super_pool)
                .await
                .expect("the start run");
        (project, run)
    }

    async fn execute(&self, run: Uuid, position: i32, attempt: i32) {
        self.try_execute(run, position, attempt)
            .await
            .unwrap_or_else(|message| panic!("step {position}/{attempt}: {message}"));
    }

    async fn try_execute(&self, run: Uuid, position: i32, attempt: i32) -> Result<(), String> {
        conveyor_actions::process::step::execute_step(
            &self.pg.runtime,
            self.seeded.tenant,
            "conveyor",
            run,
            position,
            attempt,
        )
        .await
        .map_err(|failure| failure.message)
    }

    /// The lane the start card is in.
    async fn lane(&self, run: Uuid) -> String {
        sqlx::query_scalar(
            "SELECT list.kind FROM run JOIN card ON card.id = run.card_id
               JOIN list ON list.id = card.list_id WHERE run.tenant_id = $1 AND run.id = $2",
        )
        .bind(self.seeded.tenant_id)
        .bind(run)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("the start card's lane")
    }

    async fn sql(&self, statement: &'static str) {
        sqlx::query(statement)
            .execute(&self.pg.super_pool)
            .await
            .expect("the test's own statement");
    }

    /// Drive the run one step at a time until it stops being live.
    async fn drive(&self, run: Uuid) -> String {
        for _ in 0..10 {
            let status: String =
                sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
                    .bind(self.seeded.tenant_id)
                    .bind(run)
                    .fetch_one(&self.pg.super_pool)
                    .await
                    .expect("the run");
            if matches!(status.as_str(), "succeeded" | "failed" | "cancelled") {
                return status;
            }
            // Nothing completes the jobs here, so the newest one is the next step.
            let (position, attempt): (i32, i32) = sqlx::query_as(
                "SELECT (payload->>'position')::int, (payload->>'attempt')::int FROM job
                  WHERE tenant_id = $1 AND kind = 'process.step' AND payload->>'run_id' = $2
                  ORDER BY (payload->>'position')::int DESC, (payload->>'attempt')::int DESC
                  LIMIT 1",
            )
            .bind(self.seeded.tenant_id)
            .bind(run.to_string())
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("a live run has a queued step");
            self.execute(run, position, attempt).await;
        }
        panic!("the start run did not finish in ten steps");
    }

    async fn documents(&self, project: Uuid) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT body FROM document
              WHERE tenant_id = $1 AND project_id = $2 AND body IS NOT NULL",
        )
        .bind(self.seeded.tenant_id)
        .bind(project)
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("the project's documents")
    }

    /// The agent step's attempt: its status, input and error.
    async fn analysis_step(&self, run: Uuid, attempt: i32) -> (String, Value, String) {
        sqlx::query_as(
            "SELECT status, input, COALESCE(error, '') FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = $3",
        )
        .bind(self.seeded.tenant_id)
        .bind(run)
        .bind(attempt)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("the agent step's attempt")
    }
}

/// @verify=STARTAN.1 — a plain idea ends as a stored analysis, a moved card and a finished run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_project_gets_its_start_analysis_as_a_document() {
    let fixture = fixture(0.88).await;
    let (project, run) = fixture.start().await;
    assert_eq!(fixture.lane(run).await, "intake");
    let status = fixture.drive(run).await;
    let (_, _, error) = fixture.analysis_step(run, 1).await;
    assert_eq!(status, "succeeded", "{error}");
    assert_eq!(
        fixture.documents(project).await,
        [ANALYSIS],
        "the analysis the agent wrote is stored word for word, once"
    );
    assert_eq!(fixture.lane(run).await, "active", "the card moved on");
    assert_eq!(
        fixture.bodies.lock().expect("bodies").len(),
        1,
        "one answer was enough"
    );
}

/// @verify=STARTAN.2 — an answer without the promised sections is refused in any language, however
/// high the judge would score it: nothing is stored and the card stays.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_answer_without_the_promised_sections_is_not_a_success() {
    let fixture = fixture(0.8002).await;
    let empty =
        "## What the brief states\n\n## In scope\n-\n\n## Out of scope\n\n## Open questions\n";
    let partial = ANALYSIS.split("## Out of scope").next().expect("two parts");
    for (index, text) in [
        DID_NOTHING,
        "This step has no tools, so no analysis was produced.",
        "Deze stap heeft geen hulpmiddelen, dus er is geen analyse gemaakt.",
        empty,
        partial,
    ]
    .into_iter()
    .enumerate()
    {
        *fixture.says.lock().expect("says") = Some(text.to_owned());
        let (project, run) = fixture
            .start_with(json!({"title": format!("Shopping list {index}"), "description": BRIEF}))
            .await;
        assert_eq!(fixture.drive(run).await, "failed", "{text}");
        assert!(fixture.documents(project).await.is_empty(), "{text}");
        assert_eq!(fixture.lane(run).await, "intake", "{text}");
        let (_, input, _) = fixture.analysis_step(run, 2).await;
        let reason = input["_judge_reason"].as_str().unwrap_or_default();
        assert!(reason.contains("Out of scope"), "{text}: {reason}");
    }
    assert!(
        fixture.judged.lock().expect("judged").is_empty(),
        "no score can overrule it"
    );
}

/// @verify=STARTAN.3 — a rejection the judge does not explain tells the agent, in a message it may
/// act on, what the answer has to meet; no score reaches the agent or the next judgement.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rejection_tells_the_agent_what_to_meet_and_the_judge_nothing() {
    let fixture = fixture(0.4321).await;
    let (_, run) = fixture.start().await;
    fixture.execute(run, 1, 1).await;
    let (status, _, error) = fixture.analysis_step(run, 1).await;
    assert_eq!(status, "failed");
    let criterion = "The analysis names what is in scope and what is not.";
    assert!(error.contains(criterion), "{error}");
    fixture.execute(run, 1, 2).await;

    let bodies = fixture.bodies.lock().expect("bodies").clone();
    assert!(
        !said(&bodies[0], "user").contains(criterion),
        "a first attempt has nothing to correct"
    );
    assert!(
        said(&bodies[1], "user").contains(criterion),
        "the reason is part of the task: {}",
        said(&bodies[1], "user")
    );
    let judged = fixture.judged.lock().expect("judged").clone();
    assert_eq!(judged.len(), 2);
    for body in [&bodies[1], &judged[1]] {
        let text = body.to_string();
        for number in ["0.432", "0.700"] {
            assert!(!text.contains(number), "{number} leaked: {text}");
        }
    }
    let state = judged[1]["state"].as_str().expect("the judge's state");
    assert!(
        !state.contains("_judge_reason"),
        "the judge is not told the last verdict: {state}"
    );
}

/// @verify=STARTAN.4 — an analysis with every section passes, in Dutch too, and also when it ends by
/// saying which action was not done, as the prompt asks.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_complete_analysis_passes_in_any_language() {
    let fixture = fixture(0.88).await;
    let honest = format!(
        "{ANALYSIS}\n\nCard not moved: no tool access, so I cannot perform that action here."
    );
    for (index, text) in [DUTCH_ANALYSIS, honest.as_str()].into_iter().enumerate() {
        *fixture.says.lock().expect("says") = Some(text.to_owned());
        let (project, run) = fixture
            .start_with(json!({"title": format!("Shopping list {index}"), "description": BRIEF}))
            .await;
        let status = fixture.drive(run).await;
        let (_, _, error) = fixture.analysis_step(run, 1).await;
        assert_eq!(status, "succeeded", "{error}");
        assert_eq!(fixture.documents(project).await, [text]);
    }
}

/// @verify=STARTAN.5 — the agent reads the brief and the exact headings its answer is held to, and
/// those headings are the ones the shipped process declares.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_agent_reads_the_whole_brief_and_the_required_headings() {
    let fixture = fixture(0.88).await;
    let (_, run) = fixture
        .start_with(
            json!({"title": "Shared shopping list", "description": BRIEF,
                           "problem_statement": PROBLEM, "desired_outcome": OUTCOME}),
        )
        .await;
    fixture.execute(run, 1, 1).await;
    let body = fixture.bodies.lock().expect("bodies")[0].clone();
    let system = said(&body, "system");
    for part in [BRIEF, PROBLEM, OUTCOME] {
        assert!(system.contains(part), "{part:?} is missing from {system}");
    }
    let (_, input, _) = fixture.analysis_step(run, 1).await;
    let sections = input["required_sections"]
        .as_array()
        .expect("the shipped step declares its sections");
    assert_eq!(sections.len(), 4);
    let task = said(&body, "user");
    for section in sections {
        let heading = format!("## {}", section.as_str().expect("a heading"));
        assert!(
            task.contains(&heading),
            "{heading:?} is missing from {task}"
        );
    }
}

/// @verify=STARTAN.6 — while the analysis cannot be stored the card does not move; once it can, the
/// same step stores it and the card moves.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_does_not_move_while_its_analysis_is_not_stored() {
    let fixture = fixture(0.88).await;
    fixture
        .sql(
            "CREATE FUNCTION no_documents() RETURNS trigger LANGUAGE plpgsql AS
             $$ BEGIN RAISE EXCEPTION 'the store is down'; END $$",
        )
        .await;
    fixture
        .sql(
            "CREATE TRIGGER no_documents BEFORE INSERT ON document
             FOR EACH ROW EXECUTE FUNCTION no_documents()",
        )
        .await;
    let (project, run) = fixture.start().await;
    fixture.execute(run, 1, 1).await;
    fixture
        .try_execute(run, 2, 1)
        .await
        .expect_err("a store that is down is not a stored document");
    assert!(fixture.documents(project).await.is_empty());
    assert_eq!(fixture.lane(run).await, "intake");

    fixture.sql("DROP TRIGGER no_documents ON document").await;
    assert_eq!(fixture.drive(run).await, "succeeded");
    assert_eq!(fixture.documents(project).await, [ANALYSIS]);
    assert_eq!(fixture.lane(run).await, "active");
}

/// @verify=STARTAN.7 — a store the action refuses for good fails the run and leaves the card.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_store_fails_the_run_and_leaves_the_card() {
    let fixture = fixture(0.88).await;
    let (project, run) = fixture.start().await;
    fixture.execute(run, 1, 1).await;
    sqlx::query(
        "UPDATE run_step SET output = jsonb_set(output, '{output}', '\"\"')
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run)
    .execute(&fixture.pg.super_pool)
    .await
    .expect("lose the text");
    fixture.execute(run, 2, 1).await;
    assert_eq!(fixture.drive(run).await, "failed");
    assert!(fixture.documents(project).await.is_empty());
    assert_eq!(fixture.lane(run).await, "intake");
}

/// @verify=STARTAN.8 — a worker that dies after storing the analysis, before it recorded the step,
/// starts the step again: there is still one document, and the card moves once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_half_way_stores_no_second_analysis() {
    let fixture = fixture(0.88).await;
    let (project, run) = fixture.start().await;
    fixture.execute(run, 1, 1).await;
    fixture.execute(run, 2, 1).await;
    assert_eq!(fixture.documents(project).await, [ANALYSIS]);
    let lost = sqlx::query(
        "UPDATE run_step SET status = 'running', output = '{}', judge = NULL, finished_at = NULL
          WHERE tenant_id = $1 AND run_id = $2 AND position = 2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run)
    .execute(&fixture.pg.super_pool)
    .await
    .expect("lose the step's record");
    assert_eq!(lost.rows_affected(), 1);
    fixture.execute(run, 2, 1).await;
    assert_eq!(fixture.drive(run).await, "succeeded");
    assert_eq!(fixture.documents(project).await, [ANALYSIS], "stored once");
    assert_eq!(fixture.lane(run).await, "active");
}
