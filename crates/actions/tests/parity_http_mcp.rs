//! Property (a) of S04's gate, extended by S05: HTTP and MCP cannot diverge.
//!
//! **Every registered action** is covered. The sample set is compared against
//! `registry().names()` before the loop, so an action added without a sample fails here
//! rather than silently escaping parity.
//!
//! Each sample runs twice:
//!
//! * round A — HTTP executes, MCP replays the same `Idempotency-Key`;
//! * round B — MCP executes with a fresh key, HTTP replays it.
//!
//! A **deterministic** action (a read, or `fixtures.echo`) instead executes independently on
//! both transports, each with its own key; that is the strongest form of the invariant,
//! because neither side is a stored response.
//!
//! Edits and deletes need a row at `version = 1` in EACH round. [`prepare`] inserts a fresh
//! one per round and the input closure pops it, so round B is a real execution against a real
//! precondition rather than a replay of round A's 412.
//!
//! **S08 Part B's model surface** is anchored on one graph built before the loop
//! (`ctx.model_id`): two elements, a relationship, a view with two drawn objects, a connector
//! and two published revisions. The deterministic reads (`models.get`/`list`/`compare`, the
//! four architecture tools and the three family lists) execute twice against it, so both
//! transports are compared execution-to-execution. Every mutation names a row prepared for
//! THAT round at `version = 1`; `models.validate` gets a fresh model per round because its job
//! is deduped on the graph hash, and `model_views.generate` because it replaces the view's
//! objects.

use crate::support;

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use conveyor_domain::eval::{CaseSplit, split_sha256};
use conveyor_domain::{AssetKind, AssetStatus, RunStatus, TenantId, Version};
use conveyor_store as store;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// Per-test state: the fixture board, the anchor card, and one queue of prepared ids per
/// sample (one id set is pushed before each round).
struct Ctx {
    alice_user: Uuid,
    /// A second member of the fixture tenant: the second recipient of a send, and the other
    /// inbox `notifications.list` must never show to alice.
    bob_user: Uuid,
    tenant: TenantId,
    tenant_id: Uuid,
    project_id: String,
    board_id: String,
    lanes: HashMap<&'static str, String>,
    anchor_card: String,
    /// The external stub's base URL; delivery samples point a webhook at `<base>/echo`.
    stub_base: String,
    /// The stable model every deterministic model sample reads. Its elements, view, view
    /// objects and two published revisions are built once before the loop and never
    /// re-pointed, so each read executes twice against one unchanged graph.
    model_id: String,
    /// The stable model's elements: `serving` joins `[0]` and `[1]`, and `models.impact`
    /// walks from `[0]`.
    element_ids: Vec<String>,
    /// The stable model's view. The `model_views.*` / `view_objects.*` create samples add to
    /// it, so the deterministic reports see a graph that only grows.
    view_id: String,
    /// Two objects on [`Ctx::view_id`]: the ends of `view_connections.create`'s connector.
    object_ids: Vec<String>,
    /// The stable model's two published revisions, `models.compare`'s fixed `from`/`to`.
    revision_ids: Vec<String>,
    /// The one PUBLISHED process every deterministic process read is anchored on:
    /// `processes.get` executes twice against this unchanged row.
    process_id: String,
    /// The stable eval the deterministic eval reads are anchored on: one version holding two
    /// cases and one metric, built once before the loop and never re-pointed.
    eval_id: String,
    /// [`Ctx::eval_id`]'s current version — `eval_versions.get` and `eval_cases.list` read it
    /// from both transports independently.
    eval_version_id: String,
    /// The stable benchmark suite every deterministic benchmark read is anchored on: two
    /// instances, seeded once before the loop and never re-seeded.
    benchmark_suite_id: String,
    /// Two graded runs of that suite — `benchmark_runs.compare`'s fixed pair, and the anchor for
    /// `get`/`cases.list`/`promote`.
    benchmark_run_a: String,
    /// The second graded run.
    benchmark_run_b: String,
    /// S15's capability anchor: `parity`, active, no knowledge bound, so `knowledge.query`
    /// answers empty hits on both transports without a strata call and every deterministic
    /// capability read executes twice against one unchanged row.
    capability_id: String,
    /// One executor spec on that capability, created once and never re-pointed: the
    /// deterministic `capability_agents.get` reads it from both transports.
    capability_agent_id: String,
    /// T0's organisation anchor: one industry, its primary department, a described job, one
    /// published release and one active binding. The deterministic organisation reads execute
    /// twice against these rows; a mutating sample prepares its own fresh row.
    industry_id: Uuid,
    department_id: Uuid,
    org_job_id: Uuid,
    org_release_id: Uuid,
    org_binding_id: Uuid,
    /// T3's PM anchor: an active `job_catalogue(job_key = 'pm')` job, its published release and a
    /// `procedure` binding to the fixture process, seeded once before the loop. Every `pm.*` and
    /// `changes.*` sample names [`Ctx::pm_binding_id`], because the actions refuse unless it
    /// resolves to an active PM job; a mutating sample prepares its own projects per round.
    pm_job_id: Uuid,
    pm_release_id: Uuid,
    pm_binding_id: Uuid,
    job: Mutex<Option<Uuid>>,
    /// The ids a `prepare` step wrote for this round, one queue per sample, popped once per
    /// round. They can never be static literals: every prepared row is created fresh.
    prepared: Mutex<HashMap<String, VecDeque<Uuid>>>,
}

impl Ctx {
    fn push(&self, key: &str, id: Uuid) {
        self.prepared
            .lock()
            .expect("prepared")
            .entry(key.to_owned())
            .or_default()
            .push_back(id);
    }

    fn pop_id(&self, key: &str) -> Uuid {
        self.prepared
            .lock()
            .expect("prepared")
            .get_mut(key)
            .and_then(VecDeque::pop_front)
            .unwrap_or_else(|| panic!("{key} was not prepared before its input was built"))
    }

    fn pop(&self, key: &str) -> Value {
        json!(self.pop_id(key))
    }

    fn stub(&self) -> String {
        self.stub_base.clone()
    }

    fn lane(&self, kind: &str) -> String {
        self.lanes
            .get(kind)
            .unwrap_or_else(|| panic!("the fixture board has no {kind} lane"))
            .clone()
    }
}

struct Sample {
    name: &'static str,
    input: Box<dyn Fn(&Ctx) -> Value + Send + Sync>,
    /// A static precondition: a numeric row `version`, rendered quoted (`"1"`).
    if_match: Option<&'static str>,
    /// True when the row this sample edits is created before each round by `prepare`.
    prepare: bool,
    /// True when two independent executions produce the same body. Those run on BOTH
    /// transports independently (each with its own key), so the comparison is execution
    /// against execution, not execution against a replay.
    deterministic: bool,
    /// The HTTP status the sample must produce, when it asserts one.
    ///
    /// ⛔ `None` means **not asserted**, and this harness compares bodies — so two identical
    /// refusals satisfy parity. A sample whose fixture is wrong can therefore pass forever.
    /// Every sample added from 2026-11-09 on sets this; the 201 older ones are recorded as a
    /// known gap rather than widened silently.
    expect_status: Option<u16>,
}

/// Set the status both transports must produce.
fn expecting(mut sample: Sample, status: u16) -> Sample {
    sample.expect_status = Some(status);
    sample
}

/// Assert the sample's declared status on the HTTP side, and that `/mcp` agreed on the outcome.
///
/// The MCP half is the outcome word, not a status: MCP has `isError` and no status code, so a
/// success and a refusal are what must match. Without this, a sample that 409s on both
/// transports is indistinguishable from one that ran.
fn assert_outcome(sample: &Sample, http: u16, mcp_result: &Value, body: &Value) {
    let Some(expected) = sample.expect_status else {
        return;
    };
    assert_eq!(
        http, expected,
        "{}: HTTP answered {http}, expected {expected}: {body}",
        sample.name
    );
    let is_error = mcp_result
        .get("isError")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if (200..300).contains(&expected) {
        assert!(
            !is_error,
            "{}: /mcp reported an error where HTTP answered {expected}",
            sample.name
        );
    } else {
        assert!(
            is_error,
            "{}: /mcp succeeded where HTTP answered {expected}",
            sample.name
        );
    }
}

impl Sample {
    /// The precondition this round presents, as the header/`_version` value both transports
    /// receive.
    fn precondition(&self, _ctx: &Ctx) -> Option<String> {
        self.if_match.map(str::to_owned)
    }
}

fn plain(name: &'static str, input: Value, if_match: Option<&'static str>) -> Sample {
    Sample {
        name,
        input: Box::new(move |_: &Ctx| input.clone()),
        if_match,
        prepare: false,
        deterministic: false,
        expect_status: None,
    }
}

/// An edit/delete whose row is prepared before each round and named by its own queue.
fn on_prepared(name: &'static str, if_match: Option<&'static str>) -> Sample {
    Sample {
        name,
        input: Box::new(move |ctx: &Ctx| json!({ "id": ctx.pop(name) })),
        if_match,
        prepare: true,
        deterministic: false,
        expect_status: None,
    }
}

/// The same prepared-row contract as [`on_prepared`], for an action whose wire member is not `id`
/// (`processes.*` address `process_id`).
fn prepared_field(
    name: &'static str,
    field: &'static str,
    if_match: Option<&'static str>,
) -> Sample {
    Sample {
        name,
        input: Box::new(move |ctx: &Ctx| {
            let mut input = serde_json::Map::new();
            input.insert(field.to_owned(), json!(ctx.pop(name)));
            Value::Object(input)
        }),
        if_match,
        prepare: true,
        deterministic: false,
        expect_status: None,
    }
}

/// A prepared row named by several fields, popped in the order given.
fn prepared_fields(
    name: &'static str,
    fields: &'static [&'static str],
    if_match: Option<&'static str>,
) -> Sample {
    Sample {
        name,
        input: Box::new(move |ctx: &Ctx| {
            let mut input = serde_json::Map::new();
            for field in fields {
                input.insert((*field).to_owned(), ctx.pop(name));
            }
            Value::Object(input)
        }),
        if_match,
        prepare: true,
        deterministic: false,
        expect_status: None,
    }
}

fn read_of(name: &'static str, field: &'static str) -> Sample {
    Sample {
        name,
        input: Box::new(move |ctx: &Ctx| {
            // The ctx field and the wire member are not always the same word: every board read
            // names `id`, while `processes.get` names `process_id`.
            let (wire, id) = match field {
                "project_id" => ("id", ctx.project_id.clone()),
                "board_id" => ("id", ctx.board_id.clone()),
                "anchor_card" => ("id", ctx.anchor_card.clone()),
                "process_id" => ("process_id", ctx.process_id.clone()),
                other => panic!("unknown fixture field {other}"),
            };
            let mut input = serde_json::Map::new();
            input.insert(wire.to_owned(), json!(id));
            Value::Object(input)
        }),
        if_match: None,
        prepare: false,
        deterministic: true,
        expect_status: None,
    }
}

// ── preparation ───────────────────────────────────────────────────────────────────────

async fn scoped<T>(
    pg: &support::Pg,
    ctx: &Ctx,
    work: impl AsyncFnOnce(&mut sqlx::PgConnection) -> T,
) -> T {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant)
        .await
        .expect("scoped tx");
    let value = work(&mut tx).await;
    tx.commit().await.expect("commit");
    value
}

async fn seed_card(pg: &support::Pg, ctx: &Ctx, lane: &str) -> Uuid {
    let board = Uuid::parse_str(&ctx.board_id).expect("board uuid");
    let list = Uuid::parse_str(&ctx.lane(lane)).expect("list uuid");
    let name = format!("Prepared {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position, created_by)
             SELECT $1, $2, $3, t.id, $4, 2048, $5
               FROM card_type t
              WHERE t.tenant_id = $1 AND t.code = 'feature'
             RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(board)
        .bind(list)
        .bind(name)
        .bind(ctx.alice_user)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared card");
        id
    })
    .await
}

/// A fresh architecture artefact in the tenant: the input `cards.assign` hands over.
async fn seed_architecture_artifact(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let title = format!("Parity artefact {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO architecture_artifact
                 (tenant_id, phase_code, plateau, artifact_kind, title)
             VALUES ($1, 'a', 'psa', 'catalog', $2)
             RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(title)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared artefact")
    })
    .await
}

/// A fresh draft executor spec on the parity capability, at version 1 (the edit sample's
/// `If-Match`). The key is unique per insert, so a round never collides with its predecessor.
async fn seed_capability_agent(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let capability_id: Uuid = ctx
        .capability_id
        .parse()
        .expect("the parity capability id is a uuid");
    sqlx::query_scalar(
        // A process_agent must name its process (0035's CHECK); this editable row is a generic
        // executor, so it declares the tool-agent role.
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, max_iterations,
              timeout_secs)
         VALUES ($1, $2, $3, 'tool_agent', 'draft', 'local-llm', 'prompt_audit@1', 8, 300)
         RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(capability_id)
    .bind(format!("parity-edit-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed a capability agent")
}

/// A workflow row for the S13 samples: a fresh key each round, `draft` at version 1 unless the
/// sample edits a published row (retire).
async fn seed_workflow(pg: &support::Pg, ctx: &Ctx, status: &str) -> Uuid {
    let id = Uuid::now_v7();
    let key = format!("cap.parity.{}", id.simple());
    scoped(pg, ctx, async |conn| {
        sqlx::query(
            "INSERT INTO workflow (id, tenant_id, key, title, status, version, definition)
             VALUES ($1, $2, $3, 'parity', $4, 1,
                     '{\"schema\":1,\"nodes\":[],\"edges\":[]}'::jsonb)",
        )
        .bind(id)
        .bind(ctx.tenant_id)
        .bind(&key)
        .bind(status)
        .execute(&mut *conn)
        .await
        .expect("prepared workflow");
    })
    .await;
    id
}

/// A live run row for the `workflow_runs.*` read and cancel samples.
async fn seed_workflow_run(pg: &support::Pg, ctx: &Ctx, status: &str) -> Uuid {
    let project = seed_project(pg, ctx).await;
    let id = Uuid::now_v7();
    scoped(pg, ctx, async |conn| {
        sqlx::query(
            "INSERT INTO run (id, tenant_id, project_id, status, attempt)
             VALUES ($1, $2, $3, $4, 1)",
        )
        .bind(id)
        .bind(ctx.tenant_id)
        .bind(project)
        .bind(status)
        .execute(&mut *conn)
        .await
        .expect("prepared run");
    })
    .await;
    id
}

/// A workflow-driven run with one succeeded trace row for `workflow_traces.export`.
async fn seed_workflow_trace(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let workflow = seed_workflow(pg, ctx, "published").await;
    let project = seed_project(pg, ctx).await;
    let id = Uuid::now_v7();
    scoped(pg, ctx, async |conn| {
        sqlx::query(
            "INSERT INTO run (id, tenant_id, project_id, workflow_id, status, attempt)
             VALUES ($1, $2, $3, $4, 'succeeded', 1)",
        )
        .bind(id)
        .bind(ctx.tenant_id)
        .bind(project)
        .bind(workflow)
        .execute(&mut *conn)
        .await
        .expect("prepared trace run");
        sqlx::query(
            "INSERT INTO run_step
                 (tenant_id, run_id, position, attempt, action, status, node_id, input, output,
                  duration_ms)
             VALUES ($1, $2, 1, 1, 'cards.get', 'succeeded', 'claim', '{}'::jsonb,
                     '{}'::jsonb, 7)",
        )
        .bind(ctx.tenant_id)
        .bind(id)
        .execute(&mut *conn)
        .await
        .expect("prepared trace row");
    })
    .await;
    id
}

async fn seed_comment(pg: &support::Pg, ctx: &Ctx, card: Uuid) -> Uuid {
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO comment (tenant_id, card_id, author_id, body)
             VALUES ($1, $2, $3, 'prepared') RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(card)
        .bind(ctx.alice_user)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared comment")
    })
    .await
}

async fn seed_task_list(pg: &support::Pg, ctx: &Ctx, card: Uuid) -> Uuid {
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO task_list (tenant_id, card_id, name, position)
             VALUES ($1, $2, 'Prepared', 1024) RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(card)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared task_list")
    })
    .await
}

async fn seed_task(pg: &support::Pg, ctx: &Ctx, task_list: Uuid) -> Uuid {
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO task (tenant_id, task_list_id, name, position)
             VALUES ($1, $2, 'Prepared', 1024) RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(task_list)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared task")
    })
    .await
}

async fn seed_field(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let board = Uuid::parse_str(&ctx.board_id).expect("board uuid");
    let name = format!("Prepared field {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO custom_field (tenant_id, board_id, name, kind, options, position)
             VALUES ($1, $2, $3, 'text', '[]'::jsonb, 1024) RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(board)
        .bind(name)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared field")
    })
    .await
}

async fn seed_value(pg: &support::Pg, ctx: &Ctx, card: Uuid, field: Uuid) {
    scoped(pg, ctx, async |conn| {
        sqlx::query(
            "INSERT INTO custom_field_value (tenant_id, card_id, custom_field_id, content)
             VALUES ($1, $2, $3, '\"prepared\"'::jsonb)",
        )
        .bind(ctx.tenant_id)
        .bind(card)
        .bind(field)
        .execute(&mut *conn)
        .await
        .expect("prepared value");
    })
    .await
}

async fn seed_label(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let board = Uuid::parse_str(&ctx.board_id).expect("board uuid");
    let name = format!("Prepared label {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO label (tenant_id, board_id, name, color, position)
             VALUES ($1, $2, $3, 'red', 1024) RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(board)
        .bind(name)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared label")
    })
    .await
}

async fn seed_card_label(pg: &support::Pg, ctx: &Ctx, card: Uuid, label: Uuid) {
    scoped(pg, ctx, async |conn| {
        sqlx::query("INSERT INTO card_label (tenant_id, card_id, label_id) VALUES ($1, $2, $3)")
            .bind(ctx.tenant_id)
            .bind(card)
            .bind(label)
            .execute(&mut *conn)
            .await
            .expect("prepared card_label");
    })
    .await
}

/// The MCP result's structured body, with an absent value read as `null`.
///
/// MCP requires `structuredContent` to be an object, so rmcp >= 3.11 omits it when an
/// action's body is `null` (measured on `cards.archive`, rmcp 3.9.0 -> 3.11.0). The caller
/// still compares the value against the HTTP body, so a *dropped object* — the regression
/// this test exists to catch — fails on the equality rather than escaping here.
fn structured_content(result: &Value) -> Value {
    result
        .get("structuredContent")
        .cloned()
        .unwrap_or(Value::Null)
}

/// The one answer on which the transports differ on purpose: a decision the person takes
/// themselves is not accepted over `/mcp`, while HTTP executes it. Returns whether this sample is
/// such an action, after checking both halves.
fn person_decides(sample: &Sample, http: u16, body: &Value, structured: &Value) -> bool {
    let refused = structured["type"] == conveyor_actions::person_decision::REFUSED;
    // The sweep's project has no closure gate and closes under the seeded waiver.
    let closed = conveyor_actions::person_decision::MCP_CLOSED_ACTS.contains(&sample.name)
        || sample.name == "projects.close";
    assert_eq!(
        refused, closed,
        "{}: /mcp refuses exactly the person's own decisions: {structured}",
        sample.name
    );
    if closed {
        assert_eq!(structured["status"], 403, "{}: {structured}", sample.name);
        assert!(
            sample
                .expect_status
                .map_or((200..300).contains(&http), |expected| http == expected),
            "{}: HTTP still carries it: {http} {body}",
            sample.name
        );
    }
    closed
}

async fn seed_project(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let key = format!("PR-{}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Prepared') RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(key)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared project")
    })
    .await
}

/// A project prepared for `projects.execute` (#2609): its board, the intake/active lanes and
/// the `project_start_request_analysis` start card the seam starts the tenant's published start
/// process on.
async fn seed_execute_project(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let key = format!("PX-{}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        let project: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Prepared execute') \
             RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(key)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared execute project");
        let board: Uuid = sqlx::query_scalar(
            "INSERT INTO board (tenant_id, project_id, name, position)
             VALUES ($1, $2, 'Board', 0) RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(project)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared execute board");
        let intake: Uuid = sqlx::query_scalar(
            "INSERT INTO list (tenant_id, board_id, name, position, kind)
             VALUES ($1, $2, 'Intake', 0, 'intake') RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(board)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared execute intake");
        sqlx::query(
            "INSERT INTO list (tenant_id, board_id, name, position, kind)
             VALUES ($1, $2, 'Active', 1, 'active')",
        )
        .bind(ctx.tenant_id)
        .bind(board)
        .execute(&mut *conn)
        .await
        .expect("prepared execute active");
        sqlx::query(
            "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, description,
                               position, meta)
             SELECT $1, l.board_id, l.id, t.id, 'Project start request analysis', '', 0,
                    '{}'::jsonb
               FROM list l
               JOIN card_type t ON t.tenant_id = l.tenant_id
              WHERE l.tenant_id = $1 AND l.id = $2
                AND t.code = 'project_start_request_analysis'",
        )
        .bind(ctx.tenant_id)
        .bind(intake)
        .execute(&mut *conn)
        .await
        .expect("prepared execute start card");
        project
    })
    .await
}

/// A chartered development project for the `development_projects.*` samples (T6, #80).
///
/// Each round gets its own project + charter, and the implementer is the fixture's alice (a
/// member), so every sample reaches the rule it is sampling rather than a membership refusal.
/// The gates then assert their own precondition (`ci_missing`, `merge_missing`, `steps_missing`);
/// the successful delivery path has its own suite (`development_project.rs`).
async fn seed_parity_development_project(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let project = seed_project(pg, ctx).await;
    let lane = format!("issue/parity-{}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO development_project
                 (tenant_id, project_id, repo, lane, implementer_id, acceptance_command)
             VALUES ($1, $2, 'nonagenticai/conveyor', $3, $4, 'cargo test')
             RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(project)
        .bind(lane)
        .bind(ctx.alice_user)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared development project")
    })
    .await
}

/// A CLOSED project carrying the retrospective's `rework` verdict, for `projects.reopen`:
/// each round gets its own row, so the reopen is a real transition in both rounds.
async fn seed_reopenable_project(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let key = format!("PR-{}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, status, meta)
             VALUES ($1, $2, 'Prepared rework', 'closed', '{\"viability\":\"rework\"}'::jsonb)
             RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(key)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared reopenable project")
    })
    .await
}

async fn seed_list(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let board = Uuid::parse_str(&ctx.board_id).expect("board uuid");
    let name = format!("Prepared lane {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO list (tenant_id, board_id, name, position, kind)
             VALUES ($1, $2, $3, 999999, 'active') RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(board)
        .bind(name)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared list")
    })
    .await
}

async fn seed_webhook(pg: &support::Pg, ctx: &Ctx, url: &str) -> Uuid {
    let board = Uuid::parse_str(&ctx.board_id).expect("board uuid");
    let secret = format!("{}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO webhook_subscription
                 (tenant_id, board_id, url, secret_ciphertext, events)
             VALUES ($1, $2, $3, $4, ARRAY['card.moved']) RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(board)
        .bind(url)
        .bind(secret.as_bytes().to_vec())
        .fetch_one(&mut *conn)
        .await
        .expect("prepared webhook")
    })
    .await
}

/// Seed a second member of the fixture tenant (`dev:<login>`), WITHOUT touching the tenant.
///
/// [`support::seed`] upserts the tenant row by slug and would rename `dev-a` as a side effect,
/// so a recipient is added with the two rows the resolver actually reads: the global
/// `app_user` and the tenant-scoped `membership`.
async fn seed_member(pg: &support::Pg, seeded: &support::Seeded, login: &str) -> Uuid {
    let subject = format!("dev:{login}");
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name) VALUES ($1, $2, $3)
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .bind(&subject)
    .bind(format!("{login}@dev.invalid"))
    .bind(login)
    .fetch_one(&pg.owner)
    .await
    .expect("insert a recipient");
    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .expect("insert the recipient's membership");
    tx.commit().await.expect("commit");
    user_id
}

/// Seed a machine principal (`kind = service`) holding the synthetic tenant-admin role — the
/// `kata_executor` surface `studio.propose` belongs to. `members.set_role` refuses the role to
/// a human, so the row is written directly (the shape migration 0038 provisions for a
/// connector's service account).
async fn seed_machine_executor(pg: &support::Pg, seeded: &support::Seeded, login: &str) -> Uuid {
    let subject = format!("dev:{login}");
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, kind)
         VALUES ($1, $2, $3, 'service')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET kind = excluded.kind
         RETURNING id",
    )
    .bind(&subject)
    .bind(format!("{login}@dev.invalid"))
    .bind(login)
    .fetch_one(&pg.owner)
    .await
    .expect("insert the machine executor");
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the machine membership");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'kata_executor')
         ON CONFLICT (tenant_id, user_id) DO UPDATE SET role = excluded.role",
    )
    .bind(seeded.tenant_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .expect("insert the machine executor's membership");
    tx.commit().await.expect("commit the machine membership");
    user_id
}

/// Seed one pending delivery for `recipient` — one message, one delivery row.
///
/// The inbox sample needs rows addressed to a SECOND person: without them a
/// `notifications.list` that forgot the caller's own id would return the same (empty) page.
async fn seed_delivery(pg: &support::Pg, tenant: TenantId, sender: Uuid, recipient: Uuid) {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the delivery seed");
    let message = store::delivery::insert_message_tx(
        &mut tx,
        tenant,
        &store::delivery::NewMessage {
            sender_id: Some(sender),
            ..store::delivery::NewMessage::new("web", "prepared")
        },
    )
    .await
    .expect("prepared message");
    store::delivery::insert_delivery_tx(
        &mut tx,
        tenant,
        &store::delivery::NewDelivery::new(message.id, "web", &recipient.to_string()),
    )
    .await
    .expect("prepared delivery");
    tx.commit().await.expect("commit the delivery seed");
}

/// Seed D34's earned waiver for `action` — an `auto` approver, typed conditions and a future
/// expiry — written straight to the policy table because the fixture's subject is not the
/// (itself gated) policy write. A bare `waived` row admits nothing.
async fn seed_earned_waiver(tx: &mut sqlx::PgConnection, tenant: TenantId, action: &str) {
    store::approval_policy::set(
        tx,
        tenant,
        &store::approval_policy::ApprovalPolicy {
            action: action.to_owned(),
            approval: store::approval_policy::ApprovalRequirement::Waived,
            self_approval: store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Auto,
            conditions: json!({"max_reverts": 0}),
            expires_at: Some(chrono::Utc::now() + chrono::Duration::days(1)),
            required_decisions: 1,
        },
        None,
    )
    .await
    .expect("seed the earned waiver");
}

/// Seed a card the caller already holds, at the fence the renew/release samples present.
///
/// `claim_fence = 1` and a live `(lease_token, lease_expires_at)` pair — the CHECK constraint
/// requires the pair together, and only a live token is renewable or releasable.
async fn seed_claimed_card(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let card = seed_card(pg, ctx, "active").await;
    scoped(pg, ctx, async |conn| {
        sqlx::query(
            "UPDATE card
                SET assignee_id = $2, lease_token = uuidv7(),
                    lease_expires_at = now() + interval '900 seconds', claim_fence = 1
              WHERE id = $1",
        )
        .bind(card)
        .bind(ctx.alice_user)
        .execute(&mut *conn)
        .await
        .expect("prepare a claimed card");
    })
    .await;
    card
}

/// Seed a run in the state the sample's action transitions from.
///
/// The run is inserted through the store primitives (never a hand-written status column), so
/// `runs.start`/`.finish`/`.cancel` face the same precondition their own edge demands; it is
/// card-less and job-less, because only the transition, not a worker, is under test.
async fn seed_run(pg: &support::Pg, ctx: &Ctx, status: RunStatus) -> Uuid {
    // Its own project: `uq_run_project_live` (S06c) permits one live card-less run per
    // project, and several samples seed one each.
    let project = seed_project(pg, ctx).await;
    scoped(pg, ctx, async |conn| {
        let run = store::run::insert_run_tx(
            &mut *conn,
            ctx.tenant,
            &store::run::NewRun::new(project, None),
        )
        .await
        .expect("prepared run");
        if status != RunStatus::Queued {
            store::run::transition_run_tx(&mut *conn, ctx.tenant, run.id, status)
                .await
                .expect("prepared run status");
        }
        run.id
    })
    .await
}

/// Seed a run with one checkpoint (`run_step` row) at version 1 for the `runs.*` operability
/// samples: the checkpoint read/edit and the lineage/restart-plan reads.
async fn seed_trace_run(
    pg: &support::Pg,
    ctx: &Ctx,
    status: RunStatus,
    step_status: &str,
) -> (Uuid, Uuid) {
    let project = seed_project(pg, ctx).await;
    scoped(pg, ctx, async |conn| {
        let run = store::run::insert_run_tx(
            &mut *conn,
            ctx.tenant,
            &store::run::NewRun::new(project, None),
        )
        .await
        .expect("prepared run");
        if status != RunStatus::Queued {
            store::run::transition_run_tx(&mut *conn, ctx.tenant, run.id, RunStatus::Running)
                .await
                .expect("prepared running");
            if status != RunStatus::Running {
                store::run::transition_run_tx(&mut *conn, ctx.tenant, run.id, status)
                    .await
                    .expect("prepared run status");
            }
        }
        let step_id: Uuid = sqlx::query_scalar(
            "INSERT INTO run_step
                 (tenant_id, run_id, position, attempt, action, status, output, version)
             VALUES ($1, $2, 1, 1, 'produce.script', $3, '{}'::jsonb, 1)
             RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(run.id)
        .bind(step_status)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared checkpoint");
        (run.id, step_id)
    })
    .await
}

/// Seed a run waiting on a single-approver gate, exactly as a run's gate is opened.
async fn seed_gate(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let project = seed_project(pg, ctx).await;
    scoped(pg, ctx, async |conn| {
        let run = store::run::insert_run_tx(
            &mut *conn,
            ctx.tenant,
            &store::run::NewRun::new(project, None),
        )
        .await
        .expect("prepared run");
        // `open_gate_tx` moves the run to `waiting_approval`, which is reachable from
        // `running` and not from `queued`.
        store::run::transition_run_tx(&mut *conn, ctx.tenant, run.id, RunStatus::Running)
            .await
            .expect("running before the gate");
        store::approval::open_gate_tx(
            &mut *conn,
            ctx.tenant,
            run.id,
            "parity",
            "gate",
            1,
            None,
            Some(ctx.bob_user),
        )
        .await
        .expect("prepared gate")
        .id
    })
    .await
}

/// Seed one governed asset through the store, so the row carries revision 1 and the version
/// the S07 preconditions present.
async fn seed_asset(pg: &support::Pg, ctx: &Ctx, kind: AssetKind) -> Uuid {
    let key = format!("parity_{}", Uuid::now_v7().simple());
    let title = format!("Parity {} {}", kind.as_str(), Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        store::governance::insert_asset_tx(
            conn,
            ctx.tenant,
            &store::governance::NewAsset::new(kind, key, title),
        )
        .await
        .expect("prepared governed asset")
        .id
    })
    .await
}

/// Seed one governed asset with TWO revisions: `compare {from: 1, to: 2}` needs both.
async fn seed_revised_asset(pg: &support::Pg, ctx: &Ctx, kind: AssetKind) -> Uuid {
    let key = format!("parity_{}", Uuid::now_v7().simple());
    let title = format!("Parity {} {}", kind.as_str(), Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        let asset = store::governance::insert_asset_tx(
            conn,
            ctx.tenant,
            &store::governance::NewAsset::new(kind, key, title),
        )
        .await
        .expect("prepared governed asset");
        let patch = store::governance::AssetPatch {
            body: Some("the body the prepared edit wrote".to_owned()),
            ..store::governance::AssetPatch::default()
        };
        store::governance::update_asset_tx(
            conn,
            ctx.tenant,
            asset.id,
            Version::INITIAL,
            &patch,
            None,
        )
        .await
        .expect("prepared the asset's second revision");
        asset.id
    })
    .await
}

/// Seed one intake, `draft` or (when `approve`) `approved`, through the store.
async fn seed_project_request(pg: &support::Pg, ctx: &Ctx, approve: bool) -> Uuid {
    let external_ref = format!("parity-{}", Uuid::now_v7().simple());
    let title = format!("Parity intake {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        let mut intake =
            store::project_request::NewProjectRequest::new(external_ref, "control-plane");
        intake.payload = json!({ "title": title });
        intake.objective = Some("Prepare the parity request".to_owned());
        intake.size_estimate = Some("s".to_owned());
        intake.complexity = Some("low".to_owned());
        intake.autonomy = Some("approval".to_owned());
        intake.outputs = json!(["Parity output"]);
        intake.stage = "proposed".to_owned();
        let request = store::project_request::create_project_request_tx(conn, ctx.tenant, &intake)
            .await
            .expect("prepared project request");
        if approve {
            store::project_request::approve_project_request_tx(conn, ctx.tenant, request.id)
                .await
                .expect("prepared the request's approval");
        }
        request.id
    })
    .await
}

/// Seed a `principle_conflict` verdict between two fresh principles, through the store.
async fn seed_conflict(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let first = format!("parity_a_{}", Uuid::now_v7().simple());
    let second = format!("parity_b_{}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        let a = store::governance::insert_asset_tx(
            conn,
            ctx.tenant,
            &store::governance::NewAsset::new(AssetKind::Principle, first, "Parity principle A"),
        )
        .await
        .expect("prepared principle A");
        let b = store::governance::insert_asset_tx(
            conn,
            ctx.tenant,
            &store::governance::NewAsset::new(AssetKind::Principle, second, "Parity principle B"),
        )
        .await
        .expect("prepared principle B");
        store::quality::insert_principle_conflict_tx(conn, ctx.tenant, a.id, b.id, "contradicts")
            .await
            .expect("prepared conflict verdict")
            .id
    })
    .await
}

/// Seed one trace edge out of a fresh requirement and into the fixture's anchor card.
async fn seed_trace_edge(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let key = format!("parity_{}", Uuid::now_v7().simple());
    let title = format!("Parity trace source {}", Uuid::now_v7().simple());
    let to = Uuid::parse_str(&ctx.anchor_card).expect("anchor card uuid");
    scoped(pg, ctx, async |conn| {
        let asset = store::governance::insert_asset_tx(
            conn,
            ctx.tenant,
            &store::governance::NewAsset::new(AssetKind::Requirement, key, title),
        )
        .await
        .expect("prepared trace source");
        store::trace_link::insert_trace_link_tx(
            conn,
            ctx.tenant,
            &store::trace_link::NewTraceLink::new("governed_asset", asset.id, "card", to),
        )
        .await
        .expect("prepared trace edge")
        .id
    })
    .await
}

/// Seed the revision `quality.score` enqueues against, through the asset store (revision 1).
async fn seed_scored_revision(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let key = format!("parity_{}", Uuid::now_v7().simple());
    let title = format!("Parity scored requirement {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        let asset = store::governance::insert_asset_tx(
            conn,
            ctx.tenant,
            &store::governance::NewAsset::new(AssetKind::Requirement, key, title),
        )
        .await
        .expect("prepared scored asset");
        store::revision::get_revision_by_seq_tx(
            conn,
            ctx.tenant,
            store::governance::GOVERNED_ASSET_ENTITY_TYPE,
            asset.id,
            1,
        )
        .await
        .expect("read the prepared asset's revision")
        .expect("the asset carries revision 1")
        .id
    })
    .await
}

/// Seed one programme through the store (version 1).
async fn seed_programme(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let name = format!("Prepared programme {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        store::portfolio::create_programme_tx(
            conn,
            ctx.tenant,
            &store::portfolio::NewProgrammeRow {
                name,
                status: None,
                owner_user_id: None,
                portfolio_id: None,
                value_stream_id: None,
                shared_config: serde_json::json!({}),
            },
        )
        .await
        .expect("prepared programme")
        .id
    })
    .await
}

/// Seed one stakeholder on the fixture project through the store (version 1).
async fn seed_stakeholder(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let project = Uuid::parse_str(&ctx.project_id).expect("project uuid");
    let name = format!("Prepared stakeholder {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        store::portfolio::create_stakeholder_tx(
            conn,
            ctx.tenant,
            &store::portfolio::NewStakeholder {
                project_id: project,
                user_id: None,
                name,
                email: None,
                role: "sponsor".to_owned(),
            },
        )
        .await
        .expect("prepared stakeholder")
        .id
    })
    .await
}

/// Seed one process version at `status`, optionally with one legal step.
///
/// The key is minted per round: `uq_process_draft` and `uq_process_published` are partial
/// unique indexes on `(tenant_id, key)`, so a fixed key would collide across rounds. `publish`
/// validates the step list (a draft with none is `process.no_steps`, and a step with no published
/// SOP is `process.unknown_procedure`); the other prepared samples do not need one.
async fn seed_process(pg: &support::Pg, ctx: &Ctx, status: &str, with_step: bool) -> Uuid {
    let key = format!("parity-{}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO process (tenant_id, key, title, status, version, lock_version)
             VALUES ($1, $2, 'Prepared process', $3, 1, 1)
             RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(&key)
        .bind(status)
        .fetch_one(&mut *conn)
        .await
        .expect("prepared process");
        if with_step {
            // S13: every step names a PUBLISHED SOP, so the prepared step gets one it can publish
            // against. Minted per process for the same reason the key is.
            let sop: Uuid = sqlx::query_scalar(
                "INSERT INTO procedure
                     (tenant_id, key, title, status, acceptance_criteria, inspection, outputs)
                 VALUES ($1, $2, 'Prepared SOP', 'published',
                         '[\"the output is present\"]'::jsonb,
                         '{\"kind\": \"checker\", \"rule\": \"non_empty\"}'::jsonb,
                         '[]'::jsonb)
                 RETURNING id",
            )
            .bind(ctx.tenant_id)
            .bind(format!("parity-sop-{}", Uuid::now_v7().simple()))
            .fetch_one(&mut *conn)
            .await
            .expect("prepared SOP");
            sqlx::query(
                "INSERT INTO process_step
                     (tenant_id, process_id, position, action, procedure_id, input_template)
                 VALUES ($1, $2, 1, 'cards.claim', $3, $4)",
            )
            .bind(ctx.tenant_id)
            .bind(id)
            .bind(sop)
            .bind(json!({"id": "{{card.id}}"}))
            .execute(&mut *conn)
            .await
            .expect("prepared process step");
        }
        id
    })
    .await
}

/// One draft eval, fresh for one round.
///
/// Every prepared eval is minted per round: `evals.retire` is terminal and `evals.update`
/// renames, so a shared row would make round B a replay of the other transport's refusal rather
/// than an execution.
async fn seed_eval(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let name = format!("Prepared eval {}", Uuid::now_v7().simple());
    let schema = json!({});
    scoped(pg, ctx, async move |conn| {
        store::eval::insert_eval_tx(
            conn,
            ctx.tenant,
            &store::eval::NewEval {
                name: name.as_str(),
                purpose: "parity",
                subject_kind: "completions",
                entry_action: "completions.create",
                model_ref: None,
                prompt_ref: None,
                inputs_schema: &schema,
                trace_source: "synthesized",
                created_by: Some(ctx.alice_user),
            },
        )
        .await
        .expect("prepared eval")
        .id
    })
    .await
}

/// Version 1 of a prepared eval, through the same copy-forward the action performs.
async fn seed_eval_version(pg: &support::Pg, ctx: &Ctx, eval_id: Uuid) -> Uuid {
    scoped(pg, ctx, async move |conn| {
        store::eval::create_version_tx(conn, ctx.tenant, eval_id, Some(ctx.alice_user))
            .await
            .expect("prepared eval version")
            .id
    })
    .await
}

/// One case on a prepared version.
async fn seed_eval_case(pg: &support::Pg, ctx: &Ctx, version_id: Uuid) -> Uuid {
    let tags = vec!["parity".to_owned()];
    let expected = json!({ "label": "parity" });
    let attachments = json!([]);
    let meta = json!({});
    scoped(pg, ctx, async move |conn| {
        store::eval::insert_case_tx(
            conn,
            ctx.tenant,
            &store::eval::NewEvalCase {
                version_id,
                input: "Prepared case",
                tags: &tags,
                expected: Some(&expected),
                attachments: &attachments,
                source: "handwritten",
                gold_provenance: "human_written",
                gold_model: None,
                meta: &meta,
            },
        )
        .await
        .expect("prepared eval case")
        .id
    })
    .await
}

/// One quality/programmatic metric on a prepared version.
async fn seed_eval_metric(pg: &support::Pg, ctx: &Ctx, version_id: Uuid) -> Uuid {
    let grader = json!({ "kind": "exact" });
    scoped(pg, ctx, async move |conn| {
        store::eval::insert_metric_tx(
            conn,
            ctx.tenant,
            &store::eval::NewEvalMetric {
                version_id,
                key: "pass",
                role: "quality",
                kind: "binary",
                better: "higher",
                label: "pass",
                unit: None,
                grader_kind: "programmatic",
                grader: &grader,
                rubric: None,
                ordinal: 0,
            },
        )
        .await
        .expect("prepared eval metric")
        .id
    })
    .await
}

/// One PENDING eval sign-off, carrying the version's digest exactly as
/// `eval_signoffs.request` records it.
///
/// Prepared through the store rather than the action because the action refuses a second
/// pending row for the same `(eval, gate)` — which is the guarantee, not a way to seed a round.
async fn seed_eval_gate(
    pg: &support::Pg,
    ctx: &Ctx,
    eval_id: Uuid,
    version_id: Uuid,
    gate: &'static str,
) -> Uuid {
    let digest = scoped(pg, ctx, async move |conn| {
        store::eval::version_digest_tx(conn, ctx.tenant, version_id)
            .await
            .expect("prepared instrument digest")
    })
    .await;
    scoped(pg, ctx, async move |conn| {
        store::approval::insert_approval_tx(
            conn,
            ctx.tenant,
            &store::approval::NewApproval {
                eval_id: Some(eval_id),
                gate: gate.to_owned(),
                kind: "eval".to_owned(),
                required_decisions: 1,
                requested_by: Some(ctx.alice_user),
                meta: json!({ "artifact_sha256": digest, "ask": "parity" }),
                ..store::approval::NewApproval::new(gate, "eval")
            },
        )
        .await
        .expect("prepared eval gate")
        .id
    })
    .await
}

/// A **ready** eval: one case, one metric, a locked split, and both sign-offs approved.
///
/// This is the half [`seed_eval_gate`] cannot give. That one seeds a **pending** gate, which is
/// what the `eval_signoffs.decide` sample needs and exactly what `eval_runs.start` refuses; a
/// sample written on top of it would prove a `409` and call it parity.
///
/// The order is the point, not a preference: `version_digest_tx` hashes the version's rows as
/// they stand, so the case and the metric must exist before a gate is approved, or readiness
/// reports the signature as stale over an instrument nobody edited.
async fn seed_eval_ready(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let eval_id = seed_eval(pg, ctx).await;
    let version_id = seed_eval_version(pg, ctx, eval_id).await;
    let case_id = seed_eval_case(pg, ctx, version_id).await;
    let _metric = seed_eval_metric(pg, ctx, version_id).await;

    // The split is written, never drawn: `eval_runs.start` is what this fixture exists to
    // exercise, and a draw would make the fixture's determinism a property of the hash.
    let assignments = [(case_id, CaseSplit::Train)];
    let hash = split_sha256(&assignments);
    scoped(pg, ctx, async move |conn| {
        store::eval::lock_split_tx(conn, ctx.tenant, version_id, &hash, &assignments)
            .await
            .expect("prepared split")
    })
    .await;

    for gate in ["eval_inputs", "eval_grading"] {
        let approval = seed_eval_gate(pg, ctx, eval_id, version_id, gate).await;
        scoped(pg, ctx, async move |conn| {
            store::approval::record_decision_tx(
                conn,
                ctx.tenant,
                approval,
                // The gate was requested by alice (§5.4 refuses a requester deciding it).
                &conveyor_domain::Decision::approve(ctx.bob_user),
                true,
            )
            .await
            .expect("prepared approval")
        })
        .await;
    }
    eval_id
}

/// The rows one `eval_runs.*` / `eval_results.*` sample is given for its round.
struct PreparedSlot {
    eval_id: Uuid,
    run_id: Uuid,
    case_id: Uuid,
    result_id: Option<Uuid>,
}

/// One run over a one-case eval, plus (optionally) one filled `(case, 0)` slot and its transcript.
///
/// None of the `eval_results.*` samples needs a *ready* eval — they read and label a slot that
/// already exists — so this fixture stays off the sign-off chain and cannot go stale when a
/// grader changes. `status = None` leaves the slot empty, which is what `eval_runs.cancel` wants.
async fn seed_eval_slot(pg: &support::Pg, ctx: &Ctx, status: Option<&'static str>) -> PreparedSlot {
    let eval_id = seed_eval(pg, ctx).await;
    let version_id = seed_eval_version(pg, ctx, eval_id).await;
    let case_id = seed_eval_case(pg, ctx, version_id).await;
    let environment = json!({});
    let run_id = scoped(pg, ctx, async move |conn| {
        store::eval::insert_run_tx(
            conn,
            ctx.tenant,
            &store::eval::NewRun {
                eval_id,
                version_id,
                variant: "baseline",
                round: 0,
                mode: "full",
                reps: 1,
                case_count: 1,
                environment: &environment,
                cost_ceiling_cents: None,
            },
        )
        .await
        .expect("prepared run")
        .id
    })
    .await;

    let Some(status) = status else {
        return PreparedSlot {
            eval_id,
            run_id,
            case_id,
            result_id: None,
        };
    };
    let grade = json!({ "pass": 1.0 });
    let explanation = json!({});
    let usage = json!({});
    let turns = json!([
        {"role": "user", "content": "Prepared case"},
        {"role": "assistant", "content": "Prepared case"},
    ]);
    let result_id = scoped(pg, ctx, async move |conn| {
        store::eval::insert_trace_tx(
            conn,
            ctx.tenant,
            &store::eval::NewTrace {
                eval_run_id: run_id,
                case_id,
                rep: 0,
                turns: &turns,
            },
        )
        .await
        .expect("prepared trace");
        store::eval::insert_case_result_tx(
            conn,
            ctx.tenant,
            &store::eval::NewCaseResult {
                eval_run_id: run_id,
                case_id,
                rep: 0,
                status,
                stop_reason: None,
                grade: &grade,
                explanation: &explanation,
                model: "stub-model",
                usage: &usage,
                latency_ms: 1,
                tool_calls: 0,
                action_invocation_id: None,
                subject_run_id: None,
                judge_model: None,
                judge_usage: None,
                human_score: None,
            },
        )
        .await
        .expect("prepared result")
    })
    .await;
    PreparedSlot {
        eval_id,
        run_id,
        case_id,
        result_id: Some(result_id),
    }
}

/// The rows one audit sample is given for its round.
struct PreparedAudit {
    audit_id: Uuid,
    finding_id: Option<Uuid>,
}

/// One audit over a fresh eval + version, plus (optionally) one open finding.
///
/// The audit is seeded directly — `eval_audits.start` is what the start sample executes, and a
/// seeded row keeps the read/decide samples off the job queue.
async fn seed_eval_audit(pg: &support::Pg, ctx: &Ctx, finding: bool) -> PreparedAudit {
    let eval_id = seed_eval(pg, ctx).await;
    let version_id = seed_eval_version(pg, ctx, eval_id).await;
    let (audit_id, finding_id) = scoped(pg, ctx, async move |conn| {
        let audit = store::eval::insert_audit_tx(
            conn,
            ctx.tenant,
            &store::eval::NewAudit {
                eval_id,
                version_id,
                target_run_id: None,
                requested_by: None,
            },
        )
        .await
        .expect("prepared audit");
        let finding = if finding {
            Some(
                store::eval::insert_finding_tx(
                    conn,
                    ctx.tenant,
                    audit,
                    &store::eval::NewFinding {
                        section: "4",
                        item: "parity_finding",
                        severity: "noise",
                        evidence: "a prepared finding",
                        suggestion: "a prepared suggestion",
                    },
                )
                .await
                .expect("prepared finding"),
            )
        } else {
            None
        };
        (audit, finding)
    })
    .await;
    PreparedAudit {
        audit_id,
        finding_id,
    }
}

/// The newest version of an eval, for the start sample.
async fn version_of(pg: &support::Pg, ctx: &Ctx, eval_id: Uuid) -> Uuid {
    scoped(pg, ctx, async move |conn| {
        sqlx::query_scalar(
            "SELECT id FROM eval_version WHERE tenant_id = $1 AND eval_id = $2
              ORDER BY version DESC LIMIT 1",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(eval_id)
        .fetch_one(conn)
        .await
        .expect("prepared version")
    })
    .await
}

/// Seed one model (version 1) through the store.
///
/// The model carries no project: a per-round model is a scratch aggregate, and attaching it
/// to the fixture project would put it in `models.list`'s project filter for no gain.
async fn seed_model(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let title = format!("Prepared model {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        store::model::create_model_tx(
            conn,
            ctx.tenant,
            &store::model::NewModel {
                project_id: None,
                programme_id: None,
                portfolio_id: None,
                language: "archimate".to_owned(),
                language_version: "3.2".to_owned(),
                title,
                description: String::new(),
                meta: json!({}),
            },
        )
        .await
        .expect("prepared model")
        .id
    })
    .await
}

/// Seed one element of `model` (version 1) through the store.
async fn seed_element(pg: &support::Pg, ctx: &Ctx, model: Uuid) -> Uuid {
    let name = format!("Prepared element {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        store::model::create_element_tx(
            conn,
            ctx.tenant,
            &store::model::NewElement {
                model_id: model,
                kind: "application_component".to_owned(),
                name,
                documentation: String::new(),
                parent_element_id: None,
                meta: json!({}),
            },
        )
        .await
        .expect("prepared element")
        .id
    })
    .await
}

/// Seed one `serving` relationship between two fresh elements of `model` (version 1).
async fn seed_relationship(pg: &support::Pg, ctx: &Ctx, model: Uuid) -> Uuid {
    let source = seed_element(pg, ctx, model).await;
    let target = seed_element(pg, ctx, model).await;
    scoped(pg, ctx, async |conn| {
        store::model::create_relationship_tx(
            conn,
            ctx.tenant,
            &store::model::NewRelationship {
                model_id: model,
                kind: "serving".to_owned(),
                source_id: source,
                target_id: target,
                meta: json!({}),
            },
        )
        .await
        .expect("prepared relationship")
        .id
    })
    .await
}

/// Seed one view of `model` (version 1) through the store.
async fn seed_view(pg: &support::Pg, ctx: &Ctx, model: Uuid) -> Uuid {
    let name = format!("Prepared view {}", Uuid::now_v7().simple());
    scoped(pg, ctx, async |conn| {
        store::view::create_view_tx(
            conn,
            ctx.tenant,
            &store::view::NewView {
                model_id: model,
                kind: "archimate_view".to_owned(),
                name,
                meta: json!({}),
            },
        )
        .await
        .expect("prepared view")
        .id
    })
    .await
}

/// Seed one object on `view` (version 1) through the store.
async fn seed_object(pg: &support::Pg, ctx: &Ctx, view: Uuid) -> Uuid {
    scoped(pg, ctx, async |conn| {
        store::view::create_object_tx(
            conn,
            ctx.tenant,
            &store::view::NewObject {
                view_id: view,
                element_id: None,
                parent_object_id: None,
                kind: "element".to_owned(),
                bounds: json!({"x": 10, "y": 20, "w": 120, "h": 60}),
                style: json!({}),
                label: None,
                position: 1024.0,
            },
        )
        .await
        .expect("prepared view object")
        .id
    })
    .await
}

/// Seed one connector between two fresh objects of `view` (version 1).
async fn seed_connection(pg: &support::Pg, ctx: &Ctx, view: Uuid) -> Uuid {
    let source = seed_object(pg, ctx, view).await;
    let target = seed_object(pg, ctx, view).await;
    scoped(pg, ctx, async |conn| {
        store::view::create_connection_tx(
            conn,
            ctx.tenant,
            &store::view::NewConnection {
                view_id: view,
                relationship_id: None,
                source_object_id: source,
                target_object_id: target,
                bendpoints: json!([]),
                style: json!({}),
            },
        )
        .await
        .expect("prepared view connection")
        .id
    })
    .await
}

/// A pending invite with a unique address, so each round revokes its own row.
async fn seed_invite(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    scoped(pg, ctx, async |conn| {
        sqlx::query_scalar(
            "INSERT INTO invite (tenant_id, email, role)
             VALUES ($1, $2, 'member') RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(format!(
            "parity-invite-{}@example.com",
            Uuid::now_v7().simple()
        ))
        .fetch_one(&mut *conn)
        .await
        .expect("prepared invite")
    })
    .await
}

/// A fresh human member of the fixture tenant: removable without meeting the last-admin guard.
async fn seed_removable_member(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO app_user (id, oidc_subject, email, display_name, kind)
         VALUES ($1, $2, $3, 'Parity Member', 'human')",
    )
    .bind(id)
    .bind(format!("oidc:parity-{}", id.simple()))
    .bind(format!("parity-{}@example.com", id.simple()))
    .execute(&pg.super_pool)
    .await
    .expect("prepared app_user");
    scoped(pg, ctx, async |conn| {
        sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')")
            .bind(ctx.tenant_id)
            .bind(id)
            .execute(&mut *conn)
            .await
            .expect("prepared membership");
    })
    .await;
    id
}

/// A fresh project for a spine sample (unique key; the tenant's RLS applies to the owner).
async fn seed_parity_project(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Parity spine project')
         RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(format!("PAR-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert project");
    tx.commit().await.expect("commit");
    id
}

async fn seed_parity_programme(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(ctx.tenant_id)
            .bind(format!("Parity programme {}", Uuid::now_v7().simple()))
            .fetch_one(&mut *tx)
            .await
            .expect("insert programme");
    tx.commit().await.expect("commit");
    id
}

async fn seed_parity_portfolio(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let suffix = Uuid::now_v7().simple().to_string();
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO portfolio (tenant_id, key, name)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(format!("parity-{suffix}"))
    .bind(format!("Parity portfolio {suffix}"))
    .fetch_one(&mut *tx)
    .await
    .expect("insert portfolio");
    tx.commit().await.expect("commit");
    id
}

async fn seed_parity_wbs(pg: &support::Pg, ctx: &Ctx, project: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title)
         VALUES ($1, $2, 'deliverable', 'Parity deliverable') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("insert WBS node");
    tx.commit().await.expect("commit");
    id
}

async fn seed_parity_baseline(pg: &support::Pg, ctx: &Ctx, project: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project_baseline (tenant_id, project_id, kind, snapshot, taken_by)
         VALUES ($1, $2, 'scope', '{}'::jsonb, $3) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(project)
    .bind(ctx.alice_user)
    .fetch_one(&mut *tx)
    .await
    .expect("insert baseline");
    tx.commit().await.expect("commit");
    id
}

/// Seed one programme baseline taken by the SECOND member, so the approving caller is distinct.
async fn seed_programme_baseline(pg: &support::Pg, ctx: &Ctx, programme: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_baseline (tenant_id, programme_id, kind, snapshot, taken_by)
         VALUES ($1, $2, 'management', '{}'::jsonb, $3) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(programme)
    .bind(ctx.bob_user)
    .fetch_one(&mut *tx)
    .await
    .expect("insert programme baseline");
    tx.commit().await.expect("commit");
    id
}

async fn seed_parity_register(pg: &support::Pg, ctx: &Ctx, project: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item
             (tenant_id, project_id, kind, title, probability, impact, owner_job_id,
              review_at, links)
         VALUES ($1, $2, 'risk', 'Parity risk', 'medium', 3, $3, '2026-12-01',
                 '{\"cards\": [], \"requirements\": [{\"kind\": \"objective\", \"ref\": \"parity\"}], \"decisions\": []}'::jsonb)
         RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(project)
    .bind(ctx.org_job_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert register item");
    tx.commit().await.expect("commit");
    id
}

/// Approve a project gate through the engine's ONE decision writer.
///
/// `pm.plan` refuses without an approved `charter` gate and `pm.close` without an approved
/// `closure` gate. The gate is requested by alice and decided by bob because
/// `record_decision_tx` refuses the requester's own decision (SPEC_V2 §5.4, T1/#72) — a status
/// UPDATE would seed a state neither principal could have produced, and would stop proving the
/// action's precondition.
async fn seed_pm_approved_gate(pg: &support::Pg, ctx: &Ctx, project: Uuid, gate: &str) {
    let mut meta = json!({ "description": format!("Approve the {gate} gate") });
    if gate == "closure" {
        // A closure gate names its asset. This one does not exist: `pm.close` refuses it.
        meta["closure_asset_id"] = json!(Uuid::now_v7());
    }
    let approval = scoped(pg, ctx, async move |conn| {
        store::approval::insert_approval_tx(
            conn,
            ctx.tenant,
            &store::approval::NewApproval {
                project_id: Some(project),
                gate: gate.to_owned(),
                kind: "pm".to_owned(),
                required_decisions: 1,
                requested_by: Some(ctx.alice_user),
                meta,
                ..store::approval::NewApproval::new(gate, "pm")
            },
        )
        .await
        .expect("prepared PM gate")
        .id
    })
    .await;
    scoped(pg, ctx, async move |conn| {
        store::approval::record_decision_tx(
            conn,
            ctx.tenant,
            approval,
            &conveyor_domain::Decision::approve(ctx.bob_user),
            false,
        )
        .await
        .expect("prepared PM gate decision");
    })
    .await;
}

/// An approved baseline on `project`: `changes.request` resolves the baseline it would replace as
/// typed evidence, and only an `approved_by`-stamped row qualifies.
async fn seed_pm_approved_baseline(pg: &support::Pg, ctx: &Ctx, project: Uuid) -> Uuid {
    let baseline = seed_parity_baseline(pg, ctx, project).await;
    scoped(pg, ctx, async move |conn| {
        let approved = store::spine::approve_baseline_tx(conn, ctx.tenant, baseline, ctx.bob_user)
            .await
            .expect("approve the prepared baseline");
        assert!(
            approved.is_some(),
            "the prepared baseline must still be unapproved when it is approved"
        );
    })
    .await;
    baseline
}

async fn seed_parity_edge(pg: &support::Pg, ctx: &Ctx, from: Uuid, to: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO project_dependency (tenant_id, from_project, to_project, kind)
         VALUES ($1, $2, $3, 'blocks') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(from)
    .bind(to)
    .fetch_one(&mut *tx)
    .await
    .expect("insert dependency");
    tx.commit().await.expect("commit");
    id
}

async fn seed_parity_tranche(pg: &support::Pg, ctx: &Ctx, programme: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number)
         VALUES ($1, $2, 0) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(programme)
    .fetch_one(&mut *tx)
    .await
    .expect("insert tranche");
    tx.commit().await.expect("commit");
    id
}

/// A paused tranche and the approved human `tranche.resume` gate naming it (#526 U5c).
///
/// The resume reads the authorisation off the approval row itself — status `approved`, gate
/// `tranche.resume`, a HUMAN approve decision and `meta.target` naming this tranche — so the
/// fixture builds exactly that through the store's own writers. The refusal paths (wrong gate,
/// pending, wrong target, machine-only) are proved in `spine_gates`;
/// here the sample needs the surface both transports share.
async fn seed_parity_paused_tranche_resume(pg: &support::Pg, ctx: &Ctx) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    // The programme name is unique per (tenant, name), and `prepare` runs once per round, so
    // each round seeds its own row.
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(ctx.tenant_id)
            .bind(format!("Parity resume {}", Uuid::now_v7().simple()))
            .fetch_one(&mut *tx)
            .await
            .expect("insert programme");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 0, 'paused') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(programme)
    .fetch_one(&mut *tx)
    .await
    .expect("insert paused tranche");
    let approval = store::approval::insert_approval_tx(
        &mut tx,
        ctx.tenant,
        &store::approval::NewApproval {
            run_id: None,
            card_id: None,
            project_id: None,
            eval_id: None,
            gate: "tranche.resume".to_owned(),
            kind: "gate".to_owned(),
            required_decisions: 1,
            requested_by: None,
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({"target": tranche.to_string()}),
        },
    )
    .await
    .expect("insert the tranche.resume gate");
    store::approval::record_decision_tx(
        &mut tx,
        ctx.tenant,
        approval.id,
        &conveyor_domain::Decision::approve(ctx.alice_user),
        false,
    )
    .await
    .expect("approve the tranche.resume gate");
    tx.commit().await.expect("commit the resume fixture");
    (tranche, approval.id)
}

/// A closed tranche and the approved human `tranche.reopen` gate naming it (conveyor#3728).
///
/// The reopen reads the authorisation off the approval row itself — status `approved`, gate
/// `tranche.reopen`, a HUMAN approve decision and `meta.target` naming this tranche — so the
/// fixture builds exactly that through the store's own writers. The refusal paths (wrong gate,
/// pending, wrong target, machine-only, non-reopenable state) live in `tranche_reopen`; here
/// the sample needs the surface both transports share.
async fn seed_parity_closed_tranche_reopen(pg: &support::Pg, ctx: &Ctx) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(ctx.tenant_id)
            .bind(format!("Parity reopen {}", Uuid::now_v7().simple()))
            .fetch_one(&mut *tx)
            .await
            .expect("insert programme");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 0, 'closed') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(programme)
    .fetch_one(&mut *tx)
    .await
    .expect("insert closed tranche");
    let approval = store::approval::insert_approval_tx(
        &mut tx,
        ctx.tenant,
        &store::approval::NewApproval {
            run_id: None,
            card_id: None,
            project_id: None,
            eval_id: None,
            gate: "tranche.reopen".to_owned(),
            kind: "gate".to_owned(),
            required_decisions: 1,
            requested_by: None,
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({"target": tranche.to_string()}),
        },
    )
    .await
    .expect("insert the tranche.reopen gate");
    store::approval::record_decision_tx(
        &mut tx,
        ctx.tenant,
        approval.id,
        &conveyor_domain::Decision::approve(ctx.alice_user),
        false,
    )
    .await
    .expect("approve the tranche.reopen gate");
    tx.commit().await.expect("commit the reopen fixture");
    (tranche, approval.id)
}

async fn seed_parity_benefit(pg: &support::Pg, ctx: &Ctx, programme: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference)
         VALUES ($1, $2, 'BEN-PARITY') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(programme)
    .fetch_one(&mut *tx)
    .await
    .expect("insert benefit");
    tx.commit().await.expect("commit");
    id
}

async fn seed_parity_profile(pg: &support::Pg, ctx: &Ctx, programme: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO stakeholder_profile (tenant_id, programme_id, name)
         VALUES ($1, $2, 'Parity stakeholder') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(programme)
    .fetch_one(&mut *tx)
    .await
    .expect("insert stakeholder profile");
    tx.commit().await.expect("commit");
    id
}

async fn seed_parity_benefit_link(
    pg: &support::Pg,
    ctx: &Ctx,
    programme: Uuid,
    benefit: Uuid,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_link
             (tenant_id, programme_id, output_ref, capability_ref, operational_outcome,
              benefit_id, strategic_objective, kind)
         VALUES ($1, $2, 'parity output', 'parity capability', 'parity outcome', $3,
                 'parity objective', 'benefit') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(programme)
    .bind(benefit)
    .fetch_one(&mut *tx)
    .await
    .expect("insert benefit link");
    tx.commit().await.expect("commit");
    id
}

async fn seed_parity_cadence(pg: &support::Pg, ctx: &Ctx, programme: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period)
         VALUES ($1, $2, 'pi', $3) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(programme)
    .bind(format!("PI-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert cadence");
    tx.commit().await.expect("commit");
    id
}

/// A cadence of `kind` on a programme, carrying `meta` — the demo/retro samples' starting row.
///
/// `retros.record_findings` opens the retro's coach card from `meta.board_id` and
/// `meta.card_type_code`, so a retro cadence names the fixture board and a card type it holds.
async fn seed_parity_cadence_kind(
    pg: &support::Pg,
    ctx: &Ctx,
    programme: Uuid,
    kind: &str,
    meta: Value,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(programme)
    .bind(kind)
    .bind(format!("{kind}-{}", Uuid::now_v7().simple()))
    .bind(meta)
    .fetch_one(&mut *tx)
    .await
    .expect("insert cadence");
    tx.commit().await.expect("commit");
    id
}

/// An accepted deliverable carrying one evidence ref — `cadences.credit_demo`'s precondition.
async fn seed_parity_accepted_deliverable(pg: &support::Pg, ctx: &Ctx, project: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status, evidence)
         VALUES ($1, $2, 'deliverable', 'Parity demo deliverable', 'accepted', $3) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(project)
    .bind(json!(["parity:demo:evidence"]))
    .fetch_one(&mut *tx)
    .await
    .expect("insert accepted deliverable");
    tx.commit().await.expect("commit");
    id
}

/// Record a demo credit through the store writer `cadences.credit_demo` uses.
async fn seed_parity_demo_credit(
    pg: &support::Pg,
    ctx: &Ctx,
    cadence: Uuid,
    deliverable: Uuid,
) -> Uuid {
    scoped(pg, ctx, async move |conn| {
        store::spine::credit_demo_tx(conn, ctx.tenant, cadence, deliverable)
            .await
            .expect("seed a demo credit")
    })
    .await
}

/// One lesson row for a retro finding — the organisational-memory record `retros.close` checks.
async fn seed_parity_lesson_for_cadence(
    pg: &support::Pg,
    ctx: &Ctx,
    programme: Uuid,
    cadence: Uuid,
    finding_key: &str,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement, evidence)
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(programme)
    .bind(cadence)
    .bind(finding_key)
    .bind(format!("Parity lesson for {finding_key}"))
    .bind(json!(["parity:lesson:evidence"]))
    .fetch_one(&mut *tx)
    .await
    .expect("insert lesson");
    tx.commit().await.expect("commit");
    id
}

/// A retro whose coach card already carries `finding_key`, and the lesson for that key.
///
/// `retros.close` refuses until every recorded finding key has a lesson, so the fixture holds
/// both halves: the findings live on the card the store looks up by `meta.cadence_id`.
async fn seed_parity_retro_to_close(
    pg: &support::Pg,
    ctx: &Ctx,
    programme: Uuid,
    finding_key: &str,
) -> Uuid {
    let cadence = seed_parity_cadence_kind(
        pg,
        ctx,
        programme,
        "retro",
        json!({"board_id": ctx.board_id, "card_type_code": "feature"}),
    )
    .await;
    let board = Uuid::parse_str(&ctx.board_id).expect("board uuid");
    let list = Uuid::parse_str(&ctx.lane("intake")).expect("list uuid");
    scoped(pg, ctx, async move |conn| {
        sqlx::query(
            "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position, meta)
             SELECT $1, $2, $3, t.id, $4, 0, $5
               FROM card_type t
              WHERE t.tenant_id = $1 AND t.code = 'feature'",
        )
        .bind(ctx.tenant_id)
        .bind(board)
        .bind(list)
        .bind(format!("Parity retro {}", Uuid::now_v7().simple()))
        .bind(json!({
            "cadence_id": cadence,
            "owner_kind": "coach",
            "findings": [{"key": finding_key, "statement": "the parity finding"}],
        }))
        .execute(&mut *conn)
        .await
        .expect("seed the retro card");
    })
    .await;
    seed_parity_lesson_for_cadence(pg, ctx, programme, cadence, finding_key).await;
    cadence
}

/// Seed a decision policy for one (kind, gate) case the T2 samples evaluate and refine.
///
/// The kind embeds the row id, so a sample's input can derive the case from the prepared id and
/// each prepare (and therefore each round) seeds its own case.
async fn seed_parity_policy(pg: &support::Pg, ctx: &Ctx, kind_prefix: &str, gate: &str) -> Uuid {
    let id = Uuid::now_v7();
    let kind = format!("{kind_prefix}.{id}");
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let inserted: Uuid = sqlx::query_scalar(
        "INSERT INTO decision_policy (id, tenant_id, kind, gate, threshold, fail_policy, action)
         VALUES ($1, $2, $3, $4, 0.8, 'closed', 'block') RETURNING id",
    )
    .bind(id)
    .bind(ctx.tenant_id)
    .bind(&kind)
    .bind(gate)
    .fetch_one(&mut *tx)
    .await
    .expect("insert decision policy");
    tx.commit().await.expect("commit");
    inserted
}

/// Seed an authored option set for the `decision_options.*` samples.
///
/// Each sample seeds a stable per-sample `kind`, so `decision_options.get` can name the case
/// directly. `origin = "library"` models the platform base the refine sample needs; `published`
/// makes the set resolvable.
async fn seed_parity_option_set(
    pg: &support::Pg,
    ctx: &Ctx,
    origin: &str,
    published: bool,
    kind: &str,
    unique: bool,
) -> (Uuid, Vec<Uuid>) {
    let seed_id = Uuid::now_v7();
    let kind = if unique {
        format!("{kind}.{seed_id}")
    } else {
        kind.to_owned()
    };
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    // A stable key is re-used by the second round; the mutating samples get a per-round key.
    if !unique {
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM decision_option_set
              WHERE tenant_id = $1 AND kind = $2
                AND gate IS NOT DISTINCT FROM $3::text AND origin = $4",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(&kind)
        .bind(Some("parity_gate"))
        .bind(origin)
        .fetch_optional(&mut *tx)
        .await
        .expect("read the existing option set");
        if let Some(id) = existing {
            let entries = store::ladder::option_entries_tx(&mut tx, ctx.tenant, id)
                .await
                .expect("read the existing entries");
            tx.commit().await.expect("commit the option-set read");
            return (id, entries.into_iter().map(|entry| entry.id).collect());
        }
    }
    let entries = vec![
        store::ladder::NewOptionEntry {
            key: "allow".to_owned(),
            label: "Allow".to_owned(),
            criteria: "the case may proceed".to_owned(),
            position: 1,
        },
        store::ladder::NewOptionEntry {
            key: "review".to_owned(),
            label: "Review".to_owned(),
            criteria: "a person decides".to_owned(),
            position: 2,
        },
        store::ladder::NewOptionEntry {
            key: "refuse".to_owned(),
            label: "Refuse".to_owned(),
            criteria: "the case is refused".to_owned(),
            position: 3,
        },
    ];
    let (set, stored) = store::ladder::insert_option_set_tx(
        &mut tx,
        ctx.tenant,
        &store::ladder::NewOptionSet {
            kind,
            gate: Some("parity_gate".to_owned()),
            origin: origin.to_owned(),
            entries,
        },
    )
    .await
    .expect("insert the option set");
    if published {
        let _ = store::ladder::publish_option_set_tx(&mut tx, ctx.tenant, set.id, None)
            .await
            .expect("publish the option set");
    }
    tx.commit().await.expect("commit the option set");
    (set.id, stored.into_iter().map(|entry| entry.id).collect())
}

/// Seed the approved `refinement.publish` gate the publish sample cites (§7.2).
///
/// `prepare` runs before either transport, so the gate is written through the store — the same
/// rows `approvals.request` and `approvals.decide` produce. It is parentless, which is
/// legitimate only because `meta.target` names the policy it authorises, and the human approve
/// decision is alice's (`requested_by: None` keeps the requester exclusion out).
async fn seed_parity_refinement_gate(pg: &support::Pg, ctx: &Ctx, policy: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let approval = store::approval::insert_approval_tx(
        &mut tx,
        ctx.tenant,
        &store::approval::NewApproval {
            run_id: None,
            card_id: None,
            project_id: None,
            eval_id: None,
            gate: "refinement.publish".to_owned(),
            kind: "decision".to_owned(),
            required_decisions: 1,
            requested_by: None,
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({"target": policy.to_string()}),
        },
    )
    .await
    .expect("insert the refinement.publish gate");
    store::approval::record_decision_tx(
        &mut tx,
        ctx.tenant,
        approval.id,
        &conveyor_domain::Decision::approve(ctx.alice_user),
        false,
    )
    .await
    .expect("approve the refinement.publish gate");
    tx.commit()
        .await
        .expect("commit the refinement.publish gate");
    approval.id
}

/// Seed the laya config the L1 sample pins.
async fn seed_parity_laya(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO laya_inference_config (tenant_id, model_ref)
         VALUES ($1, 'jev-latest') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert laya config");
    tx.commit().await.expect("commit");
    id
}

/// Seed an accepted L1 decision bound to the draft the sample applies.
async fn seed_parity_decision(pg: &support::Pg, ctx: &Ctx, card: Uuid, document: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let approval = store::approval::insert_approval_tx(
        &mut tx,
        ctx.tenant,
        &store::approval::NewApproval {
            run_id: None,
            card_id: Some(card),
            project_id: None,
            eval_id: None,
            gate: "draft.apply".to_owned(),
            kind: "gate".to_owned(),
            required_decisions: 1,
            requested_by: None,
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({"target": card}),
        },
    )
    .await
    .expect("insert the draft.apply gate");
    store::approval::record_decision_tx(
        &mut tx,
        ctx.tenant,
        approval.id,
        &conveyor_domain::Decision::approve(ctx.alice_user),
        false,
    )
    .await
    .expect("approve the draft.apply gate");
    // An L3 decision: the approved gate above IS the provenance. The laya rung would have to
    // cite an `action_invocation` and both hashes (0086's CHECK), and `ladder.apply_draft`
    // accepts either — the person's approval is the honest record for this fixture.
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO decision
             (tenant_id, kind, rung, actor_kind, card_id, outcome, approval_id, meta)
         VALUES ($1, 'gate.precheck', 'human', 'user', $2, 'accepted', $4,
                 jsonb_build_object('draft_document_id', $3::text)) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(card)
    .bind(document.to_string())
    .bind(approval.id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert decision");
    tx.commit().await.expect("commit");
    id
}

/// Seed a generated draft artefact for the application sample.
async fn seed_parity_document(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, kind, title, status, meta)
         VALUES ($1, 'document', 'Parity draft', 'active', '{\"generated\":true}'::jsonb)
         RETURNING id",
    )
    .bind(ctx.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert document");
    tx.commit().await.expect("commit");
    id
}

/// A 16-byte ISO-BMFF header; the `ftyp` box is what a stored `video/mp4` is verified by.
fn parity_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

/// Seed an object-backed, active document so the S11 actions can read verified bytes.
async fn seed_parity_bytes_document(
    pg: &support::Pg,
    ctx: &Ctx,
    content_type: &str,
    bytes: &[u8],
) -> Uuid {
    let id = Uuid::now_v7();
    let hash = conveyor_actions::spec::sha256_hex(bytes);
    let key = conveyor_actions::integrations::objects::key_for(ctx.tenant_id, id, &hash);
    let objects = conveyor_actions::integrations::objects::Objects::from_env()
        .expect("the test object backend");
    objects
        .put(&key, bytes.to_vec().into())
        .await
        .expect("store the document bytes");
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    sqlx::query(
        "INSERT INTO document (id, tenant_id, kind, title, status, object_key, content_hash, meta)
         VALUES ($1, $2, 'document', 'Parity S11 source', 'active', $3, $4, $5)",
    )
    .bind(id)
    .bind(ctx.tenant_id)
    .bind(&key)
    .bind(&hash)
    .bind(json!({"content_type": content_type, "size_bytes": bytes.len() as i64}))
    .execute(&mut *tx)
    .await
    .expect("insert the object-backed document");
    tx.commit().await.expect("commit");
    id
}

/// Seed the rows the sample's input will name, once per round.
/// One artefact row for a T9 sample, at version 1. A link needs both ends in one project.
async fn seed_arch_artifact(
    pg: &support::Pg,
    ctx: &Ctx,
    project: Option<Uuid>,
    artifact_type_id: Option<Uuid>,
) -> Uuid {
    scoped(pg, ctx, async move |conn| {
        let document: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, project_id, title)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(project)
        .bind(format!(
            "Parity artefact document {}",
            Uuid::now_v7().simple()
        ))
        .fetch_one(&mut *conn)
        .await
        .expect("insert a parity artefact document");
        let entries = [store::architecture::NewEntry {
            axis_a: "parity".to_owned(),
            axis_b: "value".to_owned(),
            value: json!("present"),
            position: 0,
        }];
        store::architecture::create_artifact_tx(
            conn,
            ctx.tenant,
            &store::architecture::NewArtifact {
                project_id: project,
                artifact_type_id,
                phase_code: "preliminary".to_owned(),
                plateau: "psa".to_owned(),
                artifact_kind: "catalog".to_owned(),
                title: format!("Parity artefact {}", Uuid::now_v7().simple()),
                change_initiative: Some("the architecture programme".to_owned()),
                purpose: Some("parity".to_owned()),
                stakeholders: Some(json!(["the architecture board"])),
                scope: Some("the delivery programme's architecture repository".to_owned()),
                document_id: Some(document),
                contract_id: None,
                meta: None,
                author_id: Some(ctx.alice_user),
            },
            &entries,
        )
        .await
        .expect("seed an architecture artefact")
        .id
    })
    .await
}

/// One APPROVED artefact row per round, at version 2 (the approval bumps it). The retire
/// action's replacement must be approved and typed; its target may carry no type at all.
async fn seed_arch_approved_artifact(
    pg: &support::Pg,
    ctx: &Ctx,
    project: Option<Uuid>,
    artifact_type_id: Option<Uuid>,
) -> Uuid {
    scoped(pg, ctx, async move |conn| {
        let document: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, project_id, title)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(project)
        .bind(format!(
            "Parity artefact document {}",
            Uuid::now_v7().simple()
        ))
        .fetch_one(&mut *conn)
        .await
        .expect("insert a parity artefact document");
        let entries = [store::architecture::NewEntry {
            axis_a: "parity".to_owned(),
            axis_b: "value".to_owned(),
            value: json!("present"),
            position: 0,
        }];
        let created = store::architecture::create_artifact_tx(
            conn,
            ctx.tenant,
            &store::architecture::NewArtifact {
                project_id: project,
                artifact_type_id,
                phase_code: "preliminary".to_owned(),
                plateau: "psa".to_owned(),
                artifact_kind: "catalog".to_owned(),
                title: format!("Parity artefact {}", Uuid::now_v7().simple()),
                change_initiative: Some("the architecture programme".to_owned()),
                purpose: Some("parity".to_owned()),
                stakeholders: Some(json!(["the architecture board"])),
                scope: Some("the delivery programme's architecture repository".to_owned()),
                document_id: Some(document),
                contract_id: None,
                meta: None,
                author_id: Some(ctx.alice_user),
            },
            &entries,
        )
        .await
        .expect("seed an architecture artefact");
        if artifact_type_id.is_none() {
            // A legacy untyped approved row predates conveyor#1575 P2: the store approval now
            // refuses an untyped artefact, so the pre-gate state is seeded with the same UPDATE
            // `approve_artifact_tx` runs, without the type gate.
            sqlx::query(
                "UPDATE architecture_artifact
                    SET status = 'approved', reviewer_id = $4, reviewed_at = now(),
                        version = version + 1, updated_at = now()
                  WHERE tenant_id = $1 AND id = $2 AND version = $3",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(created.id)
            .bind(created.version)
            .bind(ctx.alice_user)
            .execute(&mut *conn)
            .await
            .expect("approve the legacy untyped artefact");
            created.id
        } else {
            store::architecture::approve_artifact_tx(
                conn,
                ctx.tenant,
                created.id,
                created.version,
                ctx.alice_user,
                None,
            )
            .await
            .expect("approve the seeded artefact")
            .id
        }
    })
    .await
}

/// One seeded standard type of the tenant (`artifacts_create` names its artifact_type).
async fn seed_arch_type(pg: &support::Pg, ctx: &Ctx, key: &str) -> Uuid {
    let key = key.to_owned();
    scoped(pg, ctx, async move |conn| {
        store::architecture::seed_standard_tx(&mut *conn, ctx.tenant)
            .await
            .expect("seed the artefact standard");
        sqlx::query_scalar("SELECT id FROM artifact_type WHERE tenant_id = $1 AND key = $2 LIMIT 1")
            .bind(ctx.tenant.as_uuid())
            .bind(&key)
            .fetch_one(&mut *conn)
            .await
            .expect("read the seeded artifact_type")
    })
    .await
}

/// Two identical maturity assessment groups for the `assessments_remove` sample (#3154 P1).
async fn seed_arch_duplicate_maturity(pg: &support::Pg, ctx: &Ctx) -> (Uuid, Uuid) {
    let duplicate = Uuid::now_v7();
    let retained = Uuid::now_v7();
    let dimensions = [
        ("architecture_process", 2),
        ("architecture_development", 1),
        ("business_linkage", 1),
        ("senior_management", 1),
        ("operating_unit_participation", 1),
        ("architecture_communication", 1),
        ("it_security", 1),
        ("architecture_governance", 1),
        ("investment_strategy", 1),
    ];
    scoped(pg, ctx, async move |conn| {
        for group in [duplicate, retained] {
            for (dimension, score) in dimensions {
                sqlx::query(
                    "INSERT INTO architecture_maturity
                         (tenant_id, assessment_id, stage, dimension, score)
                     VALUES ($1, $2, 'parity', $3, $4)",
                )
                .bind(ctx.tenant.as_uuid())
                .bind(group)
                .bind(dimension)
                .bind(score)
                .execute(&mut *conn)
                .await
                .expect("seed a maturity dimension");
            }
        }
    })
    .await;
    (duplicate, retained)
}

/// One governance body row per round (the key is unique, so two rounds never share a row).
async fn seed_arch_board(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    scoped(pg, ctx, async move |conn| {
        let body = store::architecture::open_body_tx(
            conn,
            ctx.tenant,
            &store::architecture::NewBody {
                kind: "architecture_board".to_owned(),
                key: format!("parity-board-{}", Uuid::now_v7().simple()),
                name: "Parity Board".to_owned(),
                charter: "parity charter".to_owned(),
                commissioning_authority: "parity programme".to_owned(),
                decision_limits: json!({ "approval": "parity" }),
                members: json!([{ "role": "parity architect" }]),
                meeting_type_key: None,
            },
        )
        .await
        .expect("seed a governance body");
        // A contract or artefact decision needs an active board; its own approval convenes it.
        store::architecture::decide_board_tx(
            conn,
            ctx.tenant,
            body.id,
            "approved",
            json!({ "charter": "parity" }),
            store::architecture::BoardSubject {
                kind: Some("board"),
                id: None,
            },
            store::architecture::BoardDecider {
                decided_by: ctx.alice_user,
                decided_by_kind: "human",
                delegation_ref: None,
            },
        )
        .await
        .expect("convene the parity board");
        body.id
    })
    .await
}

/// One draft contract on a project.
async fn seed_arch_contract(pg: &support::Pg, ctx: &Ctx, project: Uuid) -> Uuid {
    scoped(pg, ctx, async move |conn| {
        store::architecture::request_contract_tx(
            conn,
            ctx.tenant,
            &store::architecture::NewContract {
                project_id: project,
                kind: "delivery_contract".to_owned(),
                phase_code: "f".to_owned(),
                title: format!("Parity contract {}", Uuid::now_v7().simple()),
                purpose: "govern the parity delivery".to_owned(),
                scope: "parity delivery contract".to_owned(),
                review_date: "2027-01-15"
                    .parse()
                    .expect("the fixture review date parses"),
                body: json!({ "enacting_actions": ["architecture.contracts_approve"] }),
                // The sweep runs actions as alice; a contract she approves must be one she did
                // not request (#508).
                requested_by: support::reviewer_id(pg).await,
                supersedes_id: None,
            },
        )
        .await
        .expect("seed a contract")
        .id
    })
    .await
}

/// One live contract on a project (the design gate's precondition).
async fn seed_arch_live_contract(pg: &support::Pg, ctx: &Ctx, project: Uuid) -> Uuid {
    let contract = seed_arch_contract(pg, ctx, project).await;
    scoped(pg, ctx, async move |conn| {
        let record = store::architecture::get_contract_tx(conn, ctx.tenant, contract)
            .await
            .expect("read the contract")
            .expect("the prepared contract exists");
        store::architecture::approve_contract_tx(
            conn,
            ctx.tenant,
            contract,
            record.version,
            ctx.alice_user,
            None,
        )
        .await
        .expect("approve the contract");
    })
    .await;
    contract
}

/// One live Statement of Intent on a project (the Phase-G gate's SoI precondition, #3153 P2).
async fn seed_arch_live_statement_of_intent(pg: &support::Pg, ctx: &Ctx, project: Uuid) -> Uuid {
    let contract = scoped(pg, ctx, async move |conn| {
        store::architecture::request_contract_tx(
            conn,
            ctx.tenant,
            &store::architecture::NewContract {
                project_id: project,
                kind: "statement_of_intent".to_owned(),
                phase_code: "g".to_owned(),
                title: format!("Parity statement of intent {}", Uuid::now_v7().simple()),
                purpose: "record the parity statement of intent".to_owned(),
                scope: "parity statement of intent".to_owned(),
                review_date: "2027-01-15"
                    .parse()
                    .expect("the fixture review date parses"),
                body: json!({ "enacting_actions": ["architecture.contracts_approve"] }),
                requested_by: support::reviewer_id(pg).await,
                supersedes_id: None,
            },
        )
        .await
        .expect("seed a statement of intent")
        .id
    })
    .await;
    scoped(pg, ctx, async move |conn| {
        let record = store::architecture::get_contract_tx(conn, ctx.tenant, contract)
            .await
            .expect("read the statement of intent")
            .expect("the prepared statement of intent exists");
        store::architecture::approve_contract_tx(
            conn,
            ctx.tenant,
            contract,
            record.version,
            ctx.alice_user,
            None,
        )
        .await
        .expect("approve the statement of intent");
    })
    .await;
    contract
}

/// One compliance review row on a contract.
async fn seed_arch_review(pg: &support::Pg, ctx: &Ctx, project: Uuid, contract: Uuid) -> Uuid {
    scoped(pg, ctx, async move |conn| {
        store::architecture::record_review_tx(
            conn,
            ctx.tenant,
            &store::architecture::NewReview {
                project_id: project,
                contract_id: contract,
                level: "compliant".to_owned(),
                findings: json!([]),
                evidence: json!([]),
                outcome: None,
                reviewed_by: ctx.alice_user,
            },
        )
        .await
        .expect("seed a compliance review")
        .id
    })
    .await
}

/// A board-adopted ADM profile and the approved Preliminary set that opens its first gate.
///
/// Only an adopted profile governs a phase advance, and the standard's mandatory artefacts join
/// every set, so the sample's fixture holds both: three approved Preliminary artefacts of this
/// project, the profile that names them, and the board decision that adopts it.
async fn seed_arch_profile(pg: &support::Pg, ctx: &Ctx, project: Uuid) {
    let principles_snapshot: Value = serde_json::from_str(include_str!(
        "../../../docs/architecture/principles/catalogue.v5.json"
    ))
    .expect("the PF-1 v5 snapshot");
    let principles_entries: Vec<store::architecture::NewEntry> = principles_snapshot["entries"]
        .as_array()
        .expect("the PF-1 v5 snapshot entries")
        .iter()
        .enumerate()
        .map(|(position, entry)| store::architecture::NewEntry {
            axis_a: entry["id"].as_str().expect("the AP id").to_owned(),
            axis_b: entry["short_name"]
                .as_str()
                .expect("the short name")
                .to_owned(),
            value: json!({
                "statement": entry["statement"],
                "rationale": entry["rationale"],
                "implications": entry["implications"],
                "enforcement": entry["enforcement"],
                "category": entry["category"],
                "origin": entry["origin"],
            }),
            position: i32::try_from(position).unwrap_or(i32::MAX),
        })
        .collect();
    let principles_meta = json!({
        "snapshot_sha256": principles_snapshot["snapshot_sha256"]
            .as_str()
            .expect("the PF-1 v5 snapshot hash"),
    });
    scoped(pg, ctx, async move |conn| {
        store::architecture::seed_standard_tx(&mut *conn, ctx.tenant)
            .await
            .expect("seed the artefact standard");
        for (key, kind) in [
            ("principles_catalog", "principles_catalog"),
            ("principle_derivation", "diagram"),
            ("principle_realization", "diagram"),
        ] {
            let type_id: Uuid = sqlx::query_scalar(
                "SELECT id FROM artifact_type
                  WHERE tenant_id = $1 AND key = $2 AND phase_code = 'preliminary'
                  ORDER BY position, plateau LIMIT 1",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(key)
            .fetch_one(&mut *conn)
            .await
            .expect("read the seeded artifact_type");
            let document_id: Option<Uuid> = Some(
                sqlx::query_scalar(
                    "INSERT INTO document (tenant_id, project_id, title)
                     VALUES ($1, $2, $3) RETURNING id",
                )
                .bind(ctx.tenant.as_uuid())
                .bind(project)
                .bind(format!("Parity {key} document"))
                .fetch_one(&mut *conn)
                .await
                .expect("insert a parity document"),
            );
            let meta = if kind == "diagram" {
                Some(json!({ "viewpoint": "the preliminary gate" }))
            } else if kind == "principles_catalog" {
                Some(principles_meta.clone())
            } else {
                None
            };
            let entries = if kind == "principles_catalog" {
                principles_entries.clone()
            } else if matches!(kind, "catalog" | "matrix") {
                vec![store::architecture::NewEntry {
                    axis_a: key.to_owned(),
                    axis_b: "value".to_owned(),
                    value: json!("present"),
                    position: 0,
                }]
            } else {
                Vec::new()
            };
            let artifact = store::architecture::create_artifact_tx(
                &mut *conn,
                ctx.tenant,
                &store::architecture::NewArtifact {
                    project_id: Some(project),
                    artifact_type_id: Some(type_id),
                    phase_code: "preliminary".to_owned(),
                    plateau: "psa".to_owned(),
                    artifact_kind: kind.to_owned(),
                    title: format!("Parity {key}"),
                    change_initiative: Some("the architecture programme".to_owned()),
                    purpose: Some("the preliminary gate's fixture".to_owned()),
                    stakeholders: Some(json!(["the architecture board"])),
                    scope: Some("the delivery programme's architecture repository".to_owned()),
                    document_id,
                    contract_id: None,
                    meta,
                    author_id: Some(ctx.alice_user),
                },
                &entries,
            )
            .await
            .expect("seed a preliminary artefact");
            if kind == "principles_catalog" {
                // ADMP2.1: a principles catalogue is approved only under an approved, subject-
                // bound architecture-board decision from an active, non-stub board.
                let board: Uuid = sqlx::query_scalar(
                    "INSERT INTO governance_body
                        (tenant_id, kind, key, name, charter, commissioning_authority,
                         decision_limits, members, status)
                     VALUES ($1, 'architecture_board', 'parity-artefact-board',
                             'Parity artefact board', 'parity: approve principles catalogues',
                             'parity programme', $2, $3, 'active')
                     ON CONFLICT (tenant_id, key) DO UPDATE SET status = 'active'
                     RETURNING id",
                )
                .bind(ctx.tenant.as_uuid())
                .bind(json!({ "approvals": ["principles_catalog"] }))
                .bind(json!([{ "role": "parity architect" }]))
                .fetch_one(&mut *conn)
                .await
                .expect("seed the parity artefact board");
                sqlx::query(
                    "INSERT INTO approval
                        (tenant_id, gate, kind, status, required_decisions, meta)
                     VALUES ($1, 'architecture_board', 'architecture_board', 'approved', 1, $2)",
                )
                .bind(ctx.tenant.as_uuid())
                .bind(json!({
                    "body_id": board,
                    "subject_kind": "artifact",
                    "subject_id": artifact.id.to_string(),
                }))
                .execute(&mut *conn)
                .await
                .expect("seed the principles catalogue board decision");
            }
            store::architecture::approve_artifact_tx(
                &mut *conn,
                ctx.tenant,
                artifact.id,
                artifact.version,
                ctx.alice_user,
                None,
            )
            .await
            .expect("approve the preliminary artefact");
        }
        let profile = store::architecture::upsert_profile_tx(
            &mut *conn,
            ctx.tenant,
            &store::architecture::NewProfile {
                key: format!("parity-adm-{}", Uuid::now_v7().simple()),
                name: "Parity ADM".to_owned(),
                phase_set: json!(["preliminary"]),
                artifact_requirements: json!({
                    "preliminary": {
                        "psa": [
                            "principles_catalog",
                            "principle_derivation",
                            "principle_realization"
                        ]
                    }
                }),
                contract_kinds: json!({}),
            },
        )
        .await
        .expect("seed a profile");
        let board = store::architecture::open_body_tx(
            &mut *conn,
            ctx.tenant,
            &store::architecture::NewBody {
                kind: "architecture_board".to_owned(),
                key: format!("parity-profile-board-{}", Uuid::now_v7().simple()),
                name: "Parity profile board".to_owned(),
                charter: "parity: adopt the ADM profile".to_owned(),
                commissioning_authority: "parity programme".to_owned(),
                decision_limits: json!({ "approval": "parity" }),
                members: json!([{ "role": "parity architect" }]),
                meeting_type_key: None,
            },
        )
        .await
        .expect("open the profile board");
        // The ADM profile decision needs an active board; its own approval convenes it.
        store::architecture::decide_board_tx(
            &mut *conn,
            ctx.tenant,
            board.id,
            "approved",
            json!({ "charter": "parity" }),
            store::architecture::BoardSubject {
                kind: Some("board"),
                id: None,
            },
            store::architecture::BoardDecider {
                decided_by: ctx.alice_user,
                decided_by_kind: "human",
                delegation_ref: None,
            },
        )
        .await
        .expect("convene the profile board");
        let decision = store::architecture::decide_board_tx(
            &mut *conn,
            ctx.tenant,
            board.id,
            "approved",
            json!({ "charter": "parity" }),
            store::architecture::BoardSubject {
                kind: Some("adm_profile"),
                id: Some(profile.id),
            },
            store::architecture::BoardDecider {
                decided_by: ctx.alice_user,
                decided_by_kind: "human",
                delegation_ref: None,
            },
        )
        .await
        .expect("record the adoption decision");
        store::architecture::adopt_profile_tx(
            &mut *conn,
            ctx.tenant,
            profile.id,
            profile.version,
            decision,
        )
        .await
        .expect("adopt the profile");
    })
    .await;
}

/// One project with its nine ADM phase nodes.
async fn seed_arch_project(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let project = seed_parity_project(pg, ctx).await;
    scoped(pg, ctx, async move |conn| {
        store::architecture::materialise_adm_phases_tx(conn, ctx.tenant, project)
            .await
            .expect("materialise the phases");
    })
    .await;
    project
}

/// The approved `architecture.phases_advance` gate the parity phase-advance sample resolves for
/// its project and Preliminary phase. The MCP transport cannot carry a call-level approval id, so
/// the store resolves the matching approved approval; both transports then succeed (200) with the
/// same advance response.
async fn seed_arch_phase_advance_approval(pg: &support::Pg, ctx: &Ctx, project: Uuid) -> Uuid {
    scoped(pg, ctx, async move |conn| {
        sqlx::query_scalar(
            "INSERT INTO approval
                (tenant_id, project_id, gate, kind, status, required_decisions, requested_by, meta)
             VALUES ($1, $2, 'architecture.phases_advance', 'architecture', 'approved', 1, $3, $4)
             RETURNING id",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(project)
        .bind(ctx.alice_user)
        .bind(json!({
            "description": "parity: advance Preliminary",
            "proposed_input": {
                "project_id": project.to_string(),
                "phase_code": "preliminary",
            },
        }))
        .fetch_one(&mut *conn)
        .await
        .expect("seed the phase-advance approval")
    })
    .await
}

/// Seed one valid tool draft (T15's parity fixtures): one closed read operation, with a
/// passing recorded replay at its content hash so `tools.publish` admits it.
async fn seed_tool_draft(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let key = format!("parity_tool_{}", Uuid::now_v7().simple());
    let mut meta = json!({
        "toolkit": {
            "key": key,
            "title": "Parity tool",
            "service": key,
            "owner": "tenant",
            "auth_adapter": "bearer",
            "catalog": "tenant"
        },
        "source": {
            "kind": "openapi",
            "key": key,
            "base_url": "http://127.0.0.1:9",
            "credential_alias": null,
            "egress": ["127.0.0.1"]
        },
        "source_id": null,
        "operations": [{
            "key": "ping",
            "method": "POST",
            "path": "/ping",
            "mcp_tool": null,
            "summary": "",
            "input_schema": {
                "type": "object",
                "properties": {"message": {"type": "string"}},
                "required": ["message"],
                "additionalProperties": false
            },
            "output_schema": null,
            "effect": null,
            "idempotency": null,
            "timeout_secs": 30,
            "redact": [],
            "egress": []
        }]
    });
    let content_hash = conveyor_actions::tool_authoring::draft_content_hash(&meta)
        .expect("the seeded draft carries its toolkit content");
    if let Some(object) = meta.as_object_mut() {
        object.insert(
            "contract_tests".to_owned(),
            json!({
                "content_hash": content_hash.clone(),
                "operations": {
                    "ping": {
                        "passed": true,
                        "content_hash": content_hash,
                        "tested_at": "2026-12-20T00:00:00Z",
                        "tested_by": ctx.alice_user,
                        "checks": []
                    }
                }
            }),
        );
    }
    let mut tx = begin_scoped(&pg.owner, ctx.tenant)
        .await
        .expect("scope the tool draft");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, body, status, meta)
         VALUES ($1, 'tool_draft', $2, 'Parity tool draft', '', 'draft', $3) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(&key)
    .bind(meta)
    .fetch_one(&mut *tx)
    .await
    .expect("seed the tool draft");
    tx.commit().await.expect("commit the tool draft");
    id
}

/// Seed a live authoring-job grant binding (ceiling write) for the `tools.publish` sample.
async fn seed_authoring_binding(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant)
        .await
        .expect("scope the authoring binding");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Parity authoring')
         RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(format!("PAR-A-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("seed the authoring project");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running')
         RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("seed the authoring run");
    let key = format!("grant_{}", Uuid::now_v7().simple());
    let toolkit: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status, meta)
         VALUES ($1, $2, 1, 'Authoring grant', $2, 'none', 'tenant', 'published',
                 '{\"catalog\":\"tenant\"}'::jsonb)
         RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(&key)
    .fetch_one(&mut *tx)
    .await
    .expect("seed the authoring toolkit");
    let binding: Uuid = sqlx::query_scalar(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling)
         VALUES ($1, $2, $3, 'write') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(run)
    .bind(toolkit)
    .fetch_one(&mut *tx)
    .await
    .expect("seed the authoring binding");
    tx.commit().await.expect("commit the authoring binding");
    binding
}

/// Seed a registered OpenAPI source — what an MCP discovery refuses by kind.
async fn seed_openapi_source(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let key = format!("parity_source_{}", Uuid::now_v7().simple());
    let mut tx = begin_scoped(&pg.owner, ctx.tenant)
        .await
        .expect("scope the source");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO tool_source (tenant_id, key, title, kind, base_url, auth_adapter, egress)
         VALUES ($1, $2, 'Parity source', 'openapi', 'http://127.0.0.1:9', 'none',
                 '[\"127.0.0.1\"]'::jsonb)
         RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(&key)
    .fetch_one(&mut *tx)
    .await
    .expect("seed the source");
    tx.commit().await.expect("commit the source");
    id
}

/// Seed a published tenant toolkit and a development project with an approved review.
async fn seed_promotion_fixture(pg: &support::Pg, ctx: &Ctx) -> (Uuid, Uuid) {
    let key = format!("parity_promote_{}", Uuid::now_v7().simple());
    let mut tx = begin_scoped(&pg.owner, ctx.tenant)
        .await
        .expect("scope the promotion fixture");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Parity promotion')
         RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(format!("PAR-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("seed the project");
    let development: Uuid = sqlx::query_scalar(
        "INSERT INTO development_project (tenant_id, project_id, repo, lane, implementer_id,
                                          acceptance_command)
         VALUES ($1, $2, 'nonagenticai/conveyor', 'issue/parity', $3, 'cargo test') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(project)
    .bind(ctx.alice_user)
    .fetch_one(&mut *tx)
    .await
    .expect("seed the development project");
    let approver = support::reviewer_id(pg).await;
    sqlx::query(
        "WITH gate AS (
             INSERT INTO approval
                 (tenant_id, project_id, gate, kind, status, required_decisions, meta)
             VALUES ($1, $2, 'development_projects.review', 'development', 'approved', 1, $3)
             RETURNING id)
         INSERT INTO approval_decision
             (tenant_id, approval_id, approver_id, decision, note, decided_by_kind)
         SELECT $1, id, $4, 'approve', 'reviewed', 'human' FROM gate",
    )
    .bind(ctx.tenant_id)
    .bind(project)
    .bind(json!({"development_project_id": development.to_string()}))
    .bind(approver)
    .execute(&mut *tx)
    .await
    .expect("seed the review gate a person approved");
    let toolkit: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner, status, meta)
         VALUES ($1, $2, 1, 'Parity tenant toolkit', $3, 'tenant', 'published', $4) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(&key)
    .bind(&key)
    .bind(json!({"catalog": "tenant"}))
    .fetch_one(&mut *tx)
    .await
    .expect("seed the toolkit");
    tx.commit().await.expect("commit the promotion fixture");
    (toolkit, development)
}

/// How often `action` was executed in the tenant. The record of an execution commits in one
/// transaction with what the action wrote; a refusal is recorded as refused.
async fn executions(pg: &support::Pg, ctx: &Ctx, action: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM audit_event
          WHERE tenant_id = $1 AND action = $2 AND status = 'ok'",
    )
    .bind(ctx.tenant_id)
    .bind(action)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the executions")
}

async fn prepare(sample: &Sample, pg: &support::Pg, ctx: &Ctx) {
    match sample.name {
        // ── #1725 P7 (S9): delivery reads a fresh active document each round ────────────
        "produce.deliver" => {
            let document = seed_parity_document(pg, ctx).await;
            ctx.push("produce.deliver", document);
        }
        // ── #1725 P8 (S11): the analysis/redesign actions read stored bytes ──────────────
        "analyse.assess" | "produce.redesign" => {
            let document = seed_parity_bytes_document(
                pg,
                ctx,
                "text/plain",
                b"<html><head><title>Parity page</title></head>\
                  <body><h1>Parity page</h1><p>A page the stub's rubric can read.</p></body></html>",
            )
            .await;
            ctx.push(sample.name, document);
        }
        "analyse.extract_frames" => {
            let document = seed_parity_bytes_document(pg, ctx, "video/mp4", &parity_mp4()).await;
            ctx.push("analyse.extract_frames", document);
        }
        // ── T15: tool authoring and BYO ───────────────────────────────────────────────────
        "tool_authoring.validate" | "tool_authoring.test" | "tool_authoring.review" => {
            let draft = seed_tool_draft(pg, ctx).await;
            ctx.push(sample.name, draft);
        }
        "tools.publish" => {
            let draft = seed_tool_draft(pg, ctx).await;
            ctx.push("tools.publish", draft);
            let binding = seed_authoring_binding(pg, ctx).await;
            ctx.push("tools.publish.binding", binding);
        }
        "tool_authoring.promote" => {
            let (toolkit, development) = seed_promotion_fixture(pg, ctx).await;
            ctx.push("toolkit_id", toolkit);
            ctx.push("development_project_id", development);
        }
        "toolkits.discover_mcp" => {
            let source = seed_openapi_source(pg, ctx).await;
            ctx.push(sample.name, source);
        }
        // ── T1 plan spine ─────────────────────────────────────────────────────────────────
        "wbs.create" => {
            let p = seed_parity_project(pg, ctx).await;
            ctx.push("wbs.create", p);
        }
        "wbs.get" | "wbs.update" => {
            let p = seed_parity_project(pg, ctx).await;
            let w = seed_parity_wbs(pg, ctx, p).await;
            ctx.push(sample.name, w);
        }
        "wbs.list" => {
            let p = seed_parity_project(pg, ctx).await;
            ctx.push("wbs.list", p);
        }
        "wbs.dependencies_set" => {
            let p = seed_parity_project(pg, ctx).await;
            let from = seed_parity_wbs(pg, ctx, p).await;
            let to = seed_parity_wbs(pg, ctx, p).await;
            ctx.push(sample.name, from);
            ctx.push("wbs.dependencies.set.to", to);
        }
        "wbs.dependencies_list" => {
            let p = seed_parity_project(pg, ctx).await;
            let node = seed_parity_wbs(pg, ctx, p).await;
            ctx.push(sample.name, node);
        }
        "baselines.take" => {
            let p = seed_parity_project(pg, ctx).await;
            ctx.push("baselines.take", p);
        }
        "baselines.get" => {
            let p = seed_parity_project(pg, ctx).await;
            let b = seed_parity_baseline(pg, ctx, p).await;
            ctx.push(sample.name, b);
        }
        "baselines.list" => {
            let p = seed_parity_project(pg, ctx).await;
            ctx.push("baselines.list", p);
        }
        "registers.create" => {
            let p = seed_parity_project(pg, ctx).await;
            ctx.push("registers.create", p);
        }
        "registers.get" | "registers.update" => {
            let p = seed_parity_project(pg, ctx).await;
            let r = seed_parity_register(pg, ctx, p).await;
            ctx.push(sample.name, r);
        }
        "registers.list" => {
            let p = seed_parity_project(pg, ctx).await;
            ctx.push("registers.list", p);
        }
        "risks.dashboard" => {
            let p = seed_parity_project(pg, ctx).await;
            ctx.push("risks.dashboard", p);
        }
        "project_dependencies.create" => {
            let from = seed_parity_project(pg, ctx).await;
            let to = seed_parity_project(pg, ctx).await;
            ctx.push("dep.create.from", from);
            ctx.push("dep.create.to", to);
        }
        "project_dependencies.delete" => {
            let from = seed_parity_project(pg, ctx).await;
            let to = seed_parity_project(pg, ctx).await;
            let e = seed_parity_edge(pg, ctx, from, to).await;
            ctx.push("project_dependencies.delete", e);
        }
        "project_dependencies.list" => {
            let p = seed_parity_project(pg, ctx).await;
            ctx.push("project_dependencies.list", p);
        }
        "portfolios.get" => {
            let p = seed_parity_portfolio(pg, ctx).await;
            ctx.push("portfolios.get", p);
        }
        "portfolios.update" => {
            let p = seed_parity_portfolio(pg, ctx).await;
            ctx.push("portfolios.update", p);
        }
        "portfolio.in_flight" => {
            // An empty set: the tenant's configured in-flight status matches no project, so
            // the computed view is stable across both rounds.
            sqlx::query(
                "UPDATE tenant SET settings = jsonb_set(settings, '{portfolio,in_flight}',
                 '[\"__parity_none__\"]'::jsonb, true) WHERE id = $1",
            )
            .bind(ctx.tenant_id)
            .execute(&pg.owner)
            .await
            .expect("set the in-flight set");
        }
        "tranches.create" => {
            let g = seed_parity_programme(pg, ctx).await;
            ctx.push("tranches.create", g);
        }
        "tranches.review" => {
            let g = seed_parity_programme(pg, ctx).await;
            let t = seed_parity_tranche(pg, ctx, g).await;
            ctx.push("tranches.review", t);
        }
        "tranches.list" => {
            let g = seed_parity_programme(pg, ctx).await;
            ctx.push("tranches.list", g);
        }
        "benefits.create" => {
            let g = seed_parity_programme(pg, ctx).await;
            ctx.push("benefits.create", g);
        }
        "benefits.get" => {
            let g = seed_parity_programme(pg, ctx).await;
            let b = seed_parity_benefit(pg, ctx, g).await;
            ctx.push("benefits.get", b);
        }
        "benefits.accountable_seat" => {
            // T20 U7 (#1194): the fixture tenant has no position or RACI row, so the read
            // exercises the empty-chain arm on both transports — a deterministic
            // `409 no_authority_in_chain` naming the class and a null root.
            let g = seed_parity_programme(pg, ctx).await;
            let b = seed_parity_benefit(pg, ctx, g).await;
            ctx.push(sample.name, b);
        }
        "benefits.list" => {
            let g = seed_parity_programme(pg, ctx).await;
            ctx.push("benefits.list", g);
        }
        "metrics.programme" => {
            let g = seed_parity_programme(pg, ctx).await;
            ctx.push("metrics.programme", g);
        }
        "benefits.link" => {
            let g = seed_parity_programme(pg, ctx).await;
            let b = seed_parity_benefit(pg, ctx, g).await;
            ctx.push("benefits.link.programme", g);
            ctx.push("benefits.link.benefit", b);
        }
        "benefits.measure" => {
            let g = seed_parity_programme(pg, ctx).await;
            let b = seed_parity_benefit(pg, ctx, g).await;
            ctx.push(sample.name, b);
        }
        "benefits.measurement_list" => {
            let g = seed_parity_programme(pg, ctx).await;
            let b = seed_parity_benefit(pg, ctx, g).await;
            ctx.push(sample.name, b);
        }
        "benefits.update" | "benefits.delete" | "benefits.retire" => {
            let g = seed_parity_programme(pg, ctx).await;
            let b = seed_parity_benefit(pg, ctx, g).await;
            ctx.push(sample.name, b);
        }
        "benefits.link_list" => {
            let g = seed_parity_programme(pg, ctx).await;
            ctx.push(sample.name, g);
        }
        "benefits.unlink" => {
            let g = seed_parity_programme(pg, ctx).await;
            let b = seed_parity_benefit(pg, ctx, g).await;
            let l = seed_parity_benefit_link(pg, ctx, g, b).await;
            ctx.push(sample.name, l);
        }
        "benefits.transition_list" => {
            let g = seed_parity_programme(pg, ctx).await;
            ctx.push(sample.name, g);
        }
        "benefits.transition_upsert" => {
            let g = seed_parity_programme(pg, ctx).await;
            let b = seed_parity_benefit(pg, ctx, g).await;
            ctx.push(sample.name, b);
        }
        "tranches.update" | "tranches.delete" => {
            let g = seed_parity_programme(pg, ctx).await;
            let t = seed_parity_tranche(pg, ctx, g).await;
            ctx.push(sample.name, t);
        }
        "tranches.review_list" => {
            let g = seed_parity_programme(pg, ctx).await;
            ctx.push(sample.name, g);
        }
        "cadences.update" | "cadences.delete" => {
            let g = seed_parity_programme(pg, ctx).await;
            let c = seed_parity_cadence(pg, ctx, g).await;
            ctx.push(sample.name, c);
        }
        "wbs.delete" => {
            let p = seed_parity_project(pg, ctx).await;
            let w = seed_parity_wbs(pg, ctx, p).await;
            ctx.push(sample.name, w);
        }
        "registers.delete" => {
            let p = seed_parity_project(pg, ctx).await;
            let r = seed_parity_register(pg, ctx, p).await;
            ctx.push(sample.name, r);
        }
        "stakeholders.profile_delete" => {
            let g = seed_parity_programme(pg, ctx).await;
            let profile = seed_parity_profile(pg, ctx, g).await;
            ctx.push(sample.name, profile);
        }
        "tranches.retire" => {
            let g = seed_parity_programme(pg, ctx).await;
            let t = seed_parity_tranche(pg, ctx, g).await;
            ctx.push("tranches.retire", t);
        }
        "tranches.resume" => {
            let (t, gate) = seed_parity_paused_tranche_resume(pg, ctx).await;
            ctx.push("tranches.resume.tranche", t);
            ctx.push("tranches.resume.approval", gate);
        }
        "tranches.reopen" => {
            let (t, gate) = seed_parity_closed_tranche_reopen(pg, ctx).await;
            ctx.push("tranches.reopen.tranche", t);
            ctx.push("tranches.reopen.approval", gate);
        }
        "cadences.create" => {
            let g = seed_parity_programme(pg, ctx).await;
            // A PI cadence belongs to a tranche (the ART) since #1595 P4; the sample seeds one.
            let t = seed_parity_tranche(pg, ctx, g).await;
            ctx.push("cadences.create", g);
            ctx.push("cadences.create.tranche", t);
        }
        "cadences.list" => {
            let g = seed_parity_programme(pg, ctx).await;
            ctx.push("cadences.list", g);
        }
        "cadences.approve_plan" => {
            let g = seed_parity_programme(pg, ctx).await;
            let c = seed_parity_cadence(pg, ctx, g).await;
            ctx.push("cadences.approve_plan", c);
        }
        // ── #526: the demo credit and the retro/lesson memory ────────────────────────────
        // A credit needs a demo cadence and an ACCEPTED deliverable with its evidence; the
        // cadence and deliverable are fresh per round, so the sample's own call is the insert.
        "cadences.credit_demo" => {
            let g = seed_parity_programme(pg, ctx).await;
            let c = seed_parity_cadence_kind(pg, ctx, g, "demo", json!({})).await;
            let p = seed_parity_project(pg, ctx).await;
            let d = seed_parity_accepted_deliverable(pg, ctx, p).await;
            ctx.push("cadences.credit_demo", c);
            ctx.push("cadences.credit_demo", d);
        }
        "cadences.credit_list" => {
            let g = seed_parity_programme(pg, ctx).await;
            let c = seed_parity_cadence_kind(pg, ctx, g, "demo", json!({})).await;
            let p = seed_parity_project(pg, ctx).await;
            let d = seed_parity_accepted_deliverable(pg, ctx, p).await;
            seed_parity_demo_credit(pg, ctx, c, d).await;
            ctx.push("cadences.credit_list", c);
        }
        // The retro cadence names the fixture board and a card type the tenant holds, because
        // recording findings opens the coach card in that board's intake lane.
        "retros.record_findings" => {
            let g = seed_parity_programme(pg, ctx).await;
            let c = seed_parity_cadence_kind(
                pg,
                ctx,
                g,
                "retro",
                json!({"board_id": ctx.board_id, "card_type_code": "feature"}),
            )
            .await;
            ctx.push("retros.record_findings", c);
        }
        "retros.close" => {
            let g = seed_parity_programme(pg, ctx).await;
            let c = seed_parity_retro_to_close(pg, ctx, g, "parity-close").await;
            ctx.push("retros.close", c);
        }
        "programme_lessons.propose" => {
            let g = seed_parity_programme(pg, ctx).await;
            let c = seed_parity_cadence_kind(pg, ctx, g, "retro", json!({})).await;
            ctx.push("programme_lessons.propose", g);
            ctx.push("programme_lessons.propose", c);
        }
        "programme_lessons.list" => {
            let g = seed_parity_programme(pg, ctx).await;
            let c = seed_parity_cadence_kind(pg, ctx, g, "retro", json!({})).await;
            seed_parity_lesson_for_cadence(pg, ctx, g, c, "parity-list").await;
            ctx.push("programme_lessons.list", g);
        }
        "stakeholders.profile_create" => {
            let g = seed_parity_programme(pg, ctx).await;
            ctx.push("stakeholders.profile_create", g);
        }
        "stakeholders.profile_update" => {
            let g = seed_parity_programme(pg, ctx).await;
            let p = seed_parity_profile(pg, ctx, g).await;
            ctx.push("stakeholders.profile_update", p);
        }
        "stakeholders.profile_list" => {
            let g = seed_parity_programme(pg, ctx).await;
            ctx.push("stakeholders.profile_list", g);
        }
        // ── T2 decision ladder ───────────────────────────────────────────────────────────
        // One policy per (kind, gate) is the table's contract and `prepare` runs once per
        // round, so each round seeds its own case (the kind embeds the row id).
        "decision_policies.update" => {
            let policy = seed_parity_policy(pg, ctx, "parity.update", "parity_gate").await;
            ctx.push("decision_policies.update", policy);
        }
        "refinements.publish" => {
            let policy = seed_parity_policy(pg, ctx, "parity.refine", "parity_gate").await;
            let gate = seed_parity_refinement_gate(pg, ctx, policy).await;
            ctx.push("refinements.publish", policy);
            ctx.push("refinements.publish.approval", gate);
        }
        "ladder.evaluate" => {
            let policy = seed_parity_policy(pg, ctx, "parity.evaluate", "parity_gate").await;
            ctx.push("ladder.evaluate.policy", policy);
            seed_parity_laya(pg, ctx).await;
        }
        "ladder.prepare" => {
            let policy = seed_parity_policy(pg, ctx, "parity.prepare", "parity_gate").await;
            ctx.push("ladder.prepare.policy", policy);
            seed_parity_laya(pg, ctx).await;
        }
        "ladder.record" => {
            let policy = seed_parity_policy(pg, ctx, "parity.record", "parity_gate").await;
            ctx.push("ladder.record.policy", policy);
        }
        "ladder.apply_draft" => {
            let card = seed_card(pg, ctx, "active").await;
            let document = seed_parity_document(pg, ctx).await;
            let decision = seed_parity_decision(pg, ctx, card, document).await;
            ctx.push("ladder.apply_draft.card", card);
            ctx.push("ladder.apply_draft.decision", decision);
            ctx.push("ladder.apply_draft.document", document);
        }
        "decision_options.create" => {}
        "decision_options.update" => {
            let (set, _) =
                seed_parity_option_set(pg, ctx, "tenant", false, "parity.options.update", true)
                    .await;
            ctx.push("decision_options.update", set);
        }
        "decision_options.publish" => {
            let (set, _) =
                seed_parity_option_set(pg, ctx, "tenant", false, "parity.options.publish", true)
                    .await;
            ctx.push("decision_options.publish", set);
        }
        "decision_options.get" => {
            let _ =
                seed_parity_option_set(pg, ctx, "tenant", true, "parity.options.get", false).await;
        }
        "decision_options.refine" => {
            // Hiding the third of three leaves the two-visible floor intact.
            let (_, entries) =
                seed_parity_option_set(pg, ctx, "library", true, "parity.options.refine", true)
                    .await;
            let gate = seed_parity_refinement_gate(pg, ctx, entries[2]).await;
            ctx.push("decision_options.refine.entry", entries[2]);
            ctx.push("decision_options.refine.approval", gate);
        }
        "tenants.update_settings" => {
            sqlx::query("UPDATE tenant SET settings = '{}'::jsonb, version = 1 WHERE id = $1")
                .bind(ctx.tenant_id)
                .execute(&pg.owner)
                .await
                .expect("reset tenant");
        }
        "members.set_role" => {
            // `members:write` is an ADMIN scope: the row must be reset for the edit, but
            // demoting the caller to `member` makes the sample itself a 403 and leaves EVERY
            // later admin-scoped sample (cards.*, webhooks.*, runs.*, the claims) comparing one
            // refusal against the same refusal. `owner` at version 1 is still a real edit
            // (`role` becomes `admin`) with the If-Match the sample presents.
            let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
            sqlx::query("UPDATE membership SET role = 'admin', version = 1 WHERE user_id = $1")
                .bind(ctx.alice_user)
                .execute(&mut *tx)
                .await
                .expect("reset membership");
            tx.commit().await.expect("commit");
        }
        "departments.create" => {
            let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
            sqlx::query("DELETE FROM department")
                .execute(&mut *tx)
                .await
                .expect("clear departments");
            tx.commit().await.expect("commit");
        }
        // T0: the two job mutations and the binding retirement edit a LIVE row, so each round
        // gets a fresh one (a fixed row would make round B a refusal compared with itself).
        "job_catalogue.update" | "job_catalogue.retire" => {
            let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
            let job_id: Uuid = sqlx::query_scalar(
                "INSERT INTO job_catalogue
                     (tenant_id, job_key, industry_id, family, title, status, definition)
                 VALUES ($1, $2, $3, 'engineering', 'Parity job', 'active',
                         '{\"charter\":\"parity\"}'::jsonb)
                 RETURNING id",
            )
            .bind(ctx.tenant_id)
            .bind(format!("parity_{}", Uuid::now_v7().simple()))
            .bind(ctx.industry_id)
            .fetch_one(&mut *tx)
            .await
            .expect("prepare a job");
            sqlx::query(
                "INSERT INTO job_department (tenant_id, job_id, department_id, ordinal, is_primary)
                 VALUES ($1, $2, $3, 1, true)",
            )
            .bind(ctx.tenant_id)
            .bind(job_id)
            .bind(ctx.department_id)
            .execute(&mut *tx)
            .await
            .expect("prepare the job's placement");
            tx.commit().await.expect("commit");
            ctx.push(sample.name, job_id);
        }
        "job_bindings.retire" => {
            let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
            let binding_id: Uuid = sqlx::query_scalar(
                "INSERT INTO job_binding
                     (tenant_id, job_id, release_id, release_hash, release_snapshot,
                      capability_agent_id, executor_kind, status, meta)
                 VALUES ($1, $2, $3, $4, '{\"anatomy\":{}}'::jsonb, $5,
                         'internal_agent', 'active', '{}'::jsonb)
                 RETURNING id",
            )
            .bind(ctx.tenant_id)
            .bind(ctx.org_job_id)
            .bind(ctx.org_release_id)
            .bind("a".repeat(64))
            .bind(Uuid::parse_str(&ctx.capability_agent_id).expect("the agent id is a uuid"))
            .fetch_one(&mut *tx)
            .await
            .expect("prepare a binding");
            tx.commit().await.expect("commit");
            ctx.push(sample.name, binding_id);
        }
        // T5 (#77): each kata step gets a kata already at the stage it requires. The measurement
        // sample's instrument has no locked split, so its refusal is the held-out gate itself —
        // the successful held-out number is `crates/actions/tests/kata_measure.rs`.
        "kata.open" => {
            let instrument = seed_locked_eval_version(pg, ctx).await;
            ctx.push("kata.open.instrument", instrument);
        }
        "kata.get" | "kata.observe" => {
            let kata = seed_parity_kata(pg, ctx, "open", &[], None).await;
            ctx.push(sample.name, kata);
        }
        "kata.analyse" => {
            let kata = seed_parity_kata(
                pg,
                ctx,
                "observed",
                &[("observe", json!({"observation": "parity observation"}))],
                None,
            )
            .await;
            ctx.push(sample.name, kata);
        }
        "kata.hypothesise" => {
            let instrument = seed_locked_eval_version(pg, ctx).await;
            ctx.push("kata.instrument", instrument);
            let kata = seed_parity_kata(
                pg,
                ctx,
                "analysed",
                &[("observe", json!({})), ("analyse", json!({}))],
                None,
            )
            .await;
            ctx.push(sample.name, kata);
        }
        "kata.propose" => {
            let instrument = seed_locked_eval_version(pg, ctx).await;
            let hypothesis = json!({
                "prediction": "parity prediction",
                "instrument_version_id": instrument,
            });
            let kata = seed_parity_kata(
                pg,
                ctx,
                "hypothesised",
                &[
                    ("observe", json!({})),
                    ("analyse", json!({})),
                    ("hypothesis", hypothesis),
                ],
                Some(instrument),
            )
            .await;
            ctx.push(sample.name, kata);
        }
        "kata.measure" => {
            let instrument = seed_unlocked_eval_version(pg, ctx).await;
            let hypothesis = json!({
                "prediction": "parity prediction",
                "instrument_version_id": instrument,
            });
            let kata = seed_parity_kata(
                pg,
                ctx,
                "proposed",
                &[
                    ("observe", json!({})),
                    ("analyse", json!({})),
                    ("hypothesis", hypothesis),
                    ("solution", json!({"candidate_ref": "process:parity:v2"})),
                ],
                Some(instrument),
            )
            .await;
            ctx.push(sample.name, kata);
        }
        // T12 (#88): the kata's last three Gets are recorded after the person's adoption.
        "kata.standardise" => {
            let kata = seed_parity_kata(
                pg,
                ctx,
                "adopted",
                &[
                    ("observe", json!({})),
                    ("analyse", json!({})),
                    ("solution", json!({"candidate_ref": "process:parity:v2"})),
                ],
                None,
            )
            .await;
            ctx.push(sample.name, kata);
        }
        "kata.sustain" => {
            let kata = seed_parity_kata(
                pg,
                ctx,
                "adopted",
                &[
                    ("observe", json!({})),
                    ("analyse", json!({})),
                    ("solution", json!({"candidate_ref": "process:parity:v2"})),
                    (
                        "standardisation",
                        json!({"standard_ref": "process:parity:v2"}),
                    ),
                ],
                None,
            )
            .await;
            ctx.push(sample.name, kata);
        }
        "kata.stretch" => {
            let kata = seed_parity_kata(
                pg,
                ctx,
                "adopted",
                &[
                    ("observe", json!({})),
                    ("analyse", json!({})),
                    ("solution", json!({"candidate_ref": "process:parity:v2"})),
                    (
                        "standardisation",
                        json!({"standard_ref": "process:parity:v2"}),
                    ),
                    (
                        "sustainability",
                        json!({"monitoring": "the eval each cycle"}),
                    ),
                ],
                None,
            )
            .await;
            ctx.push(sample.name, kata);
        }
        // T8 (#79): a proposal needs TWO independent objects, so each round gets a fresh failed
        // run beside the stable anchor card; review/promote get a lesson already at the stage
        // the action requires.
        "lessons.propose" => {
            let card = Uuid::parse_str(&ctx.anchor_card).expect("anchor card uuid");
            let project = Uuid::parse_str(&ctx.project_id).expect("project uuid");
            let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
            let run: Uuid = sqlx::query_scalar(
                "INSERT INTO run (tenant_id, card_id, project_id, status, error_class)
                 VALUES ($1, $2, $3, 'failed', 'tool_error') RETURNING id",
            )
            .bind(ctx.tenant_id)
            .bind(card)
            .bind(project)
            .fetch_one(&mut *tx)
            .await
            .expect("prepare a failed run");
            tx.commit().await.expect("commit");
            ctx.push(sample.name, run);
        }
        "lessons.review" | "lessons.promote" => {
            let state = if sample.name == "lessons.review" {
                "proposed"
            } else {
                "reviewed"
            };
            let lesson = seed_parity_lesson(pg, ctx, state).await;
            ctx.push(sample.name, lesson);
        }
        // T6 (#80): each development-project sample gets its own chartered project per round.
        "development_projects.get"
        | "development_projects.record_step"
        | "development_projects.review_gate"
        | "development_projects.merge_gate"
        | "development_projects.deploy_gate"
        | "development_projects.close"
        | "development_projects.change_judging_surface"
        | "development_projects.rollback" => {
            let development_project = seed_parity_development_project(pg, ctx).await;
            ctx.push(sample.name, development_project);
        }
        "invites.revoke" => {
            let id = seed_invite(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "members.remove" => {
            let id = seed_removable_member(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "jobs.retry" => {
            let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
            let id: Uuid = sqlx::query_scalar(
                "INSERT INTO job (tenant_id, kind, dedupe_key, status, attempts)
                 VALUES ($1, 'event.prune', $2, 'failed', 5) RETURNING id",
            )
            .bind(ctx.tenant_id)
            .bind(Uuid::now_v7().to_string())
            .fetch_one(&mut *tx)
            .await
            .expect("insert failed job");
            tx.commit().await.expect("commit");
            *ctx.job.lock().expect("job cell") = Some(id);
        }
        "prompt_audits.get" | "prompt_findings.decide" => {
            let (audit_id, finding_id) = seed_prompt_audit(pg, ctx).await;
            if sample.name == "prompt_audits.get" {
                ctx.push(sample.name, audit_id);
            } else {
                ctx.push(sample.name, finding_id);
            }
        }
        "projects.execute" => {
            let id = seed_execute_project(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "projects.close" | "projects.update" => {
            let id = seed_project(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "projects.charter" => {
            let id = seed_project(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "projects.reopen" => {
            let id = seed_reopenable_project(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        // S13: an edit, a publish and a read each need a fresh draft; retire needs a published row.
        "workflows.get" | "workflows.update" | "workflows.publish" => {
            let id = seed_workflow(pg, ctx, "draft").await;
            ctx.push(sample.name, id);
        }
        "workflows.retire" => {
            let id = seed_workflow(pg, ctx, "published").await;
            ctx.push(sample.name, id);
        }
        // S13 step 6: `start` needs a published definition and a project; get/cancel a live run.
        "workflow_runs.start" => {
            let workflow = seed_workflow(pg, ctx, "published").await;
            let project = seed_project(pg, ctx).await;
            ctx.push(sample.name, workflow);
            ctx.push(sample.name, project);
        }
        "workflow_runs.get" | "workflow_runs.cancel" => {
            let id = seed_workflow_run(pg, ctx, "running").await;
            ctx.push(sample.name, id);
        }
        "workflow_traces.export" => {
            let id = seed_workflow_trace(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        // S15 step 5: the create sample's fixed key must not survive into the next round, and the
        // edit needs a fresh draft at version 1 each round.
        "capability_agents.create" => {
            // In a TENANT-SCOPED transaction: `capability_agent` is FORCE RLS, so a bare
            // `pg.owner` delete has no `app.current_tenant`, matches nothing, and fails
            // SILENTLY — the row then survives and the next round's create is a 409.
            scoped(pg, ctx, async |conn| {
                sqlx::query(
                    "DELETE FROM capability_agent WHERE tenant_id = $1 AND key = 'parity-agent'",
                )
                .bind(ctx.tenant_id)
                .execute(&mut *conn)
                .await
                .expect("clear the parity agent");
            })
            .await;
        }
        "capability_agents.update" => {
            let id = seed_capability_agent(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "lists.update" | "lists.move" => {
            let id = seed_list(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "cards.update" | "cards.move" | "cards.archive" | "cards.duplicate" | "cards.comment" => {
            let id = seed_card(pg, ctx, "active").await;
            ctx.push(sample.name, id);
        }
        // #526 v1-p66-1: a handoff names the artefacts it hands over, so each round seeds one.
        "cards.assign" => {
            let id = seed_card(pg, ctx, "active").await;
            let artifact = seed_architecture_artifact(pg, ctx).await;
            ctx.push(sample.name, id);
            ctx.push("cards.assign.artifact", artifact);
        }
        // #295: the ledger's write and read address one card; each round gets a fresh one.
        "cards.ledger_append" | "cards.ledger_list" => {
            let id = seed_card(pg, ctx, "active").await;
            ctx.push(sample.name, id);
        }
        "cards.unarchive" => {
            let card = seed_card(pg, ctx, "active").await;
            let archive = Uuid::parse_str(&ctx.lane("archive")).expect("archive uuid");
            let active = Uuid::parse_str(&ctx.lane("active")).expect("active uuid");
            scoped(pg, ctx, async |conn| {
                sqlx::query(
                    "UPDATE card SET list_id = $2, archived_at = now(), prev_list_id = $3,
                                     list_changed_at = now()
                      WHERE id = $1",
                )
                .bind(card)
                .bind(archive)
                .bind(active)
                .execute(&mut *conn)
                .await
                .expect("archive prepared card");
            })
            .await;
            ctx.push(sample.name, card);
        }
        "comments.update" | "comments.delete" => {
            let card = seed_card(pg, ctx, "active").await;
            let comment = seed_comment(pg, ctx, card).await;
            ctx.push(sample.name, comment);
        }
        "task_lists.create" => {
            let card = seed_card(pg, ctx, "active").await;
            ctx.push("task_lists.create.card", card);
        }
        "task_lists.update" | "task_lists.delete" | "tasks.create" => {
            let card = seed_card(pg, ctx, "active").await;
            let list = seed_task_list(pg, ctx, card).await;
            ctx.push(sample.name, list);
            if sample.name == "tasks.create" {
                ctx.push("tasks.create.list", list);
            }
        }
        "tasks.update" | "tasks.delete" => {
            let card = seed_card(pg, ctx, "active").await;
            let list = seed_task_list(pg, ctx, card).await;
            let task = seed_task(pg, ctx, list).await;
            ctx.push(sample.name, task);
        }
        "tasks.move" => {
            let card = seed_card(pg, ctx, "active").await;
            let from = seed_task_list(pg, ctx, card).await;
            let to = {
                scoped(pg, ctx, async |conn| {
                    sqlx::query_scalar(
                        "INSERT INTO task_list (tenant_id, card_id, name, position)
                         VALUES ($1, $2, 'Target', 2048) RETURNING id",
                    )
                    .bind(ctx.tenant_id)
                    .bind(card)
                    .fetch_one(&mut *conn)
                    .await
                    .expect("target list")
                })
                .await
            };
            let task = seed_task(pg, ctx, from).await;
            ctx.push("tasks.move", task);
            ctx.push("tasks.move.list", to);
        }
        "custom_fields.update" | "custom_fields.delete" => {
            let id = seed_field(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "custom_fields.set_value" => {
            let card = seed_card(pg, ctx, "active").await;
            let field = seed_field(pg, ctx).await;
            ctx.push("custom_fields.set_value.card", card);
            ctx.push("custom_fields.set_value.field", field);
        }
        "custom_fields.clear_value" => {
            let card = seed_card(pg, ctx, "active").await;
            let field = seed_field(pg, ctx).await;
            seed_value(pg, ctx, card, field).await;
            ctx.push("custom_fields.clear_value.card", card);
            ctx.push("custom_fields.clear_value.field", field);
        }
        "labels.update" | "labels.delete" => {
            let id = seed_label(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "cards.add_label" => {
            let card = seed_card(pg, ctx, "active").await;
            let label = seed_label(pg, ctx).await;
            ctx.push("cards.add_label.card", card);
            ctx.push("cards.add_label.label", label);
        }
        "cards.remove_label" => {
            let card = seed_card(pg, ctx, "active").await;
            let label = seed_label(pg, ctx).await;
            seed_card_label(pg, ctx, card, label).await;
            ctx.push("cards.remove_label.card", card);
            ctx.push("cards.remove_label.label", label);
        }
        "webhooks.update" | "webhooks.delete" | "webhooks.test" => {
            let url = format!("{}/echo", ctx.stub());
            let id = seed_webhook(pg, ctx, &url).await;
            ctx.push(sample.name, id);
        }
        // ── S06's control plane ─────────────────────────────────────────────────────────
        "cards.claim" => {
            // `cards.claim` takes an `If-Match` of the card's current version, so the
            // prepared row is simply an unclaimed card at version 1.
            let id = seed_card(pg, ctx, "active").await;
            ctx.push("cards.claim", id);
        }
        "cards.renew" | "cards.release" => {
            let id = seed_claimed_card(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "runs.create" => {
            // `uq_run_live` admits one live run per card: a fresh card is what makes the
            // create a real execution in BOTH rounds.
            let id = seed_card(pg, ctx, "active").await;
            ctx.push("runs.create", id);
        }
        "runs.start" => {
            let id = seed_run(pg, ctx, RunStatus::Queued).await;
            ctx.push("runs.start", id);
        }
        "runs.finish" | "runs.cancel" | "runs.get" | "runs.nudge" => {
            let id = seed_run(pg, ctx, RunStatus::Running).await;
            ctx.push(sample.name, id);
        }
        "runs.ancestors" => {
            let (run, _step) = seed_trace_run(pg, ctx, RunStatus::Running, "succeeded").await;
            ctx.push(sample.name, run);
        }
        "runs.checkpoints_get" => {
            let (run, _step) = seed_trace_run(pg, ctx, RunStatus::Running, "succeeded").await;
            ctx.push(sample.name, run);
        }
        "runs.checkpoints_edit" => {
            let (run, step) = seed_trace_run(pg, ctx, RunStatus::Running, "succeeded").await;
            ctx.push(sample.name, run);
            ctx.push(sample.name, step);
        }
        "runs.restart_plan" => {
            let (run, _step) = seed_trace_run(pg, ctx, RunStatus::Failed, "failed").await;
            ctx.push(sample.name, run);
        }
        "approvals.decide" => {
            let id = seed_gate(pg, ctx).await;
            ctx.push("approvals.decide", id);
        }
        "approvals.request" => {
            // The gate is card-scoped, so each round needs a fresh card: the insert is real in
            // both rounds and never trips `uq_appr_pending`.
            let id = seed_card(pg, ctx, "active").await;
            ctx.push("approvals.request", id);
        }
        "approvals.escalate" => {
            // A fresh pending run-scoped gate each round: the escalation approval copies the
            // source's parents and adds its own gate, so round B is a real insert too.
            let id = seed_gate(pg, ctx).await;
            ctx.push("approvals.escalate", id);
        }
        "channels.get" | "channels.test" | "channels.webhook_repair" => {
            // A read/test needs a real binding; one fresh web route per round.
            let key = Uuid::now_v7();
            let mut prepared = None;
            scoped(pg, ctx, async |conn| {
                let binding = store::channel::upsert_binding_tx(
                    &mut *conn,
                    ctx.tenant,
                    &store::channel::NewChannelBinding {
                        channel_kind: "web".to_owned(),
                        route_key: format!("parity-{key}"),
                        config: json!({}),
                        active: true,
                    },
                )
                .await
                .expect("prepared binding");
                prepared = Some(binding.id);
            })
            .await;
            ctx.push(sample.name, prepared.expect("prepared binding id"));
        }
        "channels.unbind" => {
            // `channels.unbind` deletes by `(kind, route_key)` and 404s when absent, so each
            // round needs a fresh binding. The key is derived from the pushed id, which the
            // input closure formats the same way.
            let key = Uuid::now_v7();
            scoped(pg, ctx, async |conn| {
                store::channel::upsert_binding_tx(
                    &mut *conn,
                    ctx.tenant,
                    &store::channel::NewChannelBinding {
                        channel_kind: "web".to_owned(),
                        route_key: format!("parity-{key}"),
                        config: json!({}),
                        active: true,
                    },
                )
                .await
                .expect("prepared binding");
            })
            .await;
            ctx.push("channels.unbind", key);
        }
        "andon.engage" => {
            // Engaging leaves the tenant engaged; the row is removed so the NEXT round's
            // engage is a real first-use execution, not a 409.
            scoped(pg, ctx, async |conn| {
                sqlx::query("DELETE FROM andon_state WHERE tenant_id = $1")
                    .bind(ctx.tenant_id)
                    .execute(&mut *conn)
                    .await
                    .expect("reset andon");
            })
            .await;
        }
        "andon.release" => {
            // Releasing needs a pulled cord, so each round starts engaged at version 1.
            scoped(pg, ctx, async |conn| {
                // 0123 replaced the tenant-only primary key with the scoped unique index
                // (`uq_andon_state_scope`, NULLS NOT DISTINCT); the arbiter names the whole
                // scope so the tenant row's NULL `scope_id` still collides with itself.
                sqlx::query(
                    "INSERT INTO andon_state
                         (tenant_id, scope_kind, scope_id, engaged, engaged_by, engaged_at,
                          reason, version)
                     VALUES ($1, 'tenant', NULL, true, $2, now(), 'parity', 1)
                     ON CONFLICT (tenant_id, scope_kind, scope_id) DO UPDATE
                        SET engaged = true, engaged_by = excluded.engaged_by,
                            engaged_at = now(), released_at = NULL,
                            reason = excluded.reason, version = 1",
                )
                .bind(ctx.tenant_id)
                .bind(ctx.alice_user)
                .execute(&mut *conn)
                .await
                .expect("prepare an engaged cord");
            })
            .await;
        }
        // ── S07's governance surface ─────────────────────────────────────────────────────
        "requirements.get" | "requirements.update" | "requirements.transition" => {
            // Each round needs its own draft requirement at version 1, which is exactly what
            // `insert_asset_tx` writes (revision 1 included).
            let id = seed_asset(pg, ctx, AssetKind::Requirement).await;
            ctx.push(sample.name, id);
        }
        "requirements.compare" => {
            let id = seed_revised_asset(pg, ctx, AssetKind::Requirement).await;
            ctx.push("requirements.compare", id);
        }
        "principles.get" | "principles.update" | "principles.transition" => {
            let id = seed_asset(pg, ctx, AssetKind::Principle).await;
            ctx.push(sample.name, id);
        }
        "principles.dismiss_conflict" => {
            // There is no action that records a verdict in S07, so the row comes from the
            // store — the same primitive a later reviewer would call.
            let id = seed_conflict(pg, ctx).await;
            ctx.push("principles.dismiss_conflict", id);
        }
        "decisions.get" | "decisions.update" | "decisions.transition" => {
            let id = seed_asset(pg, ctx, AssetKind::Adr).await;
            ctx.push(sample.name, id);
        }
        "governed_assets.get" | "governed_assets.submit" => {
            // The generic family takes its kind as an input; the prepared row is one of the MSP
            // artefacts no fixed S07 family owns.
            let id = seed_asset(pg, ctx, AssetKind::Mandate).await;
            ctx.push(sample.name, id);
        }
        "governed_assets.approve" => {
            // Approval is guarded: the row must already be submitted (`in_review`) each round.
            let id = seed_asset(pg, ctx, AssetKind::Mandate).await;
            scoped(pg, ctx, async |conn| {
                store::governance::transition_asset_tx(
                    conn,
                    ctx.tenant,
                    id,
                    AssetStatus::InReview,
                    None,
                )
                .await
                .expect("prepare a submitted governed asset");
            })
            .await;
            ctx.push(sample.name, id);
        }
        "trace_links.create" => {
            // The edge's source is a governed asset in this tenant; the anchor card is the
            // other end in every round.
            let id = seed_asset(pg, ctx, AssetKind::Requirement).await;
            ctx.push("trace_links.create", id);
        }
        "trace_links.view" => {
            // The view's requirement root: a fresh asset per round, so the two transports read
            // the same chain (no cards, runs or evidence yet).
            let id = seed_asset(pg, ctx, AssetKind::Requirement).await;
            ctx.push("trace_links.view", id);
        }
        "trace_links.delete" => {
            let id = seed_trace_edge(pg, ctx).await;
            ctx.push("trace_links.delete", id);
        }
        "project_requests.get"
        | "project_requests.update"
        | "project_requests.approve"
        | "project_requests.reject" => {
            let id = seed_project_request(pg, ctx, false).await;
            ctx.push(sample.name, id);
        }
        "project_requests.promote" => {
            // Promotion is status-guarded: the request must be `approved` in each round.
            let id = seed_project_request(pg, ctx, true).await;
            ctx.push("project_requests.promote", id);
        }
        "quality.score" => {
            let id = seed_scored_revision(pg, ctx).await;
            ctx.push("quality.score", id);
        }
        // ── S08 Part A's portfolio surface ───────────────────────────────────────────────
        "programmes.get" | "programmes.update" => {
            let id = seed_programme(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "programmes.baseline" | "programmes.baselines_list" => {
            let id = seed_programme(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "programmes.baseline_approve" => {
            // Taken by the SECOND member, so the approving caller is a distinct principal.
            let programme = seed_programme(pg, ctx).await;
            let id = seed_programme_baseline(pg, ctx, programme).await;
            ctx.push(sample.name, id);
        }
        "stakeholders.get" | "stakeholders.update" | "stakeholders.delete" => {
            let id = seed_stakeholder(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        // ── S08 Part B's model surface ───────────────────────────────────────────────────
        "models.update" | "models.delete" | "models.publish" | "models.validate" => {
            // One scratch model per round, at the version the sample presents. `validate`
            // gets its own because the job's dedupe key is `model:<id>:<graph hash>`: a
            // second round on the same model would join the live job instead of writing one.
            let id = seed_model(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "model_elements.update" | "model_elements.delete" => {
            let model = seed_model(pg, ctx).await;
            let id = seed_element(pg, ctx, model).await;
            ctx.push(sample.name, id);
        }
        "model_relationships.update" | "model_relationships.delete" => {
            let model = seed_model(pg, ctx).await;
            let id = seed_relationship(pg, ctx, model).await;
            ctx.push(sample.name, id);
        }
        "model_views.update" | "model_views.delete" => {
            let model = seed_model(pg, ctx).await;
            let id = seed_view(pg, ctx, model).await;
            ctx.push(sample.name, id);
        }
        "model_views.generate" => {
            // A view at version 1 over a one-element model: the deterministic layout writes
            // exactly one object and bumps the view, a real replacement in both rounds.
            let model = seed_model(pg, ctx).await;
            seed_element(pg, ctx, model).await;
            let id = seed_view(pg, ctx, model).await;
            ctx.push(sample.name, id);
        }
        "view_objects.update" | "view_objects.delete" => {
            let model = seed_model(pg, ctx).await;
            let view = seed_view(pg, ctx, model).await;
            let id = seed_object(pg, ctx, view).await;
            ctx.push(sample.name, id);
        }
        "view_connections.update" | "view_connections.delete" => {
            let model = seed_model(pg, ctx).await;
            let view = seed_view(pg, ctx, model).await;
            let id = seed_connection(pg, ctx, view).await;
            ctx.push(sample.name, id);
        }
        "documents.get" | "documents.download" | "documents.update" | "documents.delete" => {
            let id = seed_document_bytes(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        // ADR 0007 §5: `analyse.site` reads a stored page, so each round needs its own document
        // with its own object. The four §10.4 actions below read the same kind of prepared page.
        "analyse.site" | "analyse.app" | "analyse.brand" | "analyse.content" | "analyse.report" => {
            let id = seed_site_document(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "documents.publish" => {
            // v1-outputs-1: a published output is rendered from its text body, so the success
            // sample publishes a text row; a bytes-backed row is refused at publish.
            let id = seed_document_history(pg, ctx).await;
            // #2083: the publish transition reads an approved gate for exactly this document.
            seed_publish_gate(pg, ctx, id).await;
            ctx.push(sample.name, id);
        }
        "documents.request_publish" => {
            let id = seed_document_bytes(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        // #245: the preview needs a text body; the return needs an open publish request.
        "documents.preview" => {
            let id = seed_document_history(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "documents.return" => {
            let id = seed_document_bytes(pg, ctx).await;
            sqlx::query(
                "UPDATE document SET publish_requested_at = now()
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(ctx.tenant_id)
            .bind(id)
            .execute(&pg.super_pool)
            .await
            .expect("open the parity publish request");
            ctx.push(sample.name, id);
        }
        "documents.revision_list" | "documents.revision_get" | "documents.revision_restore" => {
            let id = seed_document_history(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "secrets.create" => {
            sqlx::query("DELETE FROM secret WHERE tenant_id = $1 AND name = 'parity-secret'")
                .bind(ctx.tenant_id)
                .execute(&pg.super_pool)
                .await
                .expect("clear the parity secret");
        }
        "secrets.rotate" | "secrets.get" | "secrets.delete" => {
            let id = seed_secret(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "repositories.create" => {
            sqlx::query("DELETE FROM project_repository WHERE tenant_id = $1")
                .bind(ctx.tenant_id)
                .execute(&pg.super_pool)
                .await
                .expect("clear the repository links");
            sqlx::query("DELETE FROM repository WHERE tenant_id = $1 AND url = 'https://example.test/parity.git'")
                .bind(ctx.tenant_id)
                .execute(&pg.super_pool)
                .await
                .expect("clear the parity repository");
        }
        "repositories.get"
        | "repositories.delete"
        | "repositories.link"
        | "repositories.update" => {
            let id = seed_repository(pg, ctx).await;
            ctx.push(sample.name, id);
        }
        "repositories.unlink" => {
            // The unlink must remove a REAL link: seeding the row without the link would make the sample a
            // 404 on both transports, which is a parity check that proves nothing.
            let id = seed_repository(pg, ctx).await;
            sqlx::query(
                "INSERT INTO project_repository (tenant_id, project_id, repository_id, role)
                 VALUES ($1, $2, $3, 'primary')",
            )
            .bind(ctx.tenant_id)
            .bind(Uuid::parse_str(&ctx.project_id).expect("the fixture project id"))
            .bind(id)
            .execute(&pg.super_pool)
            .await
            .expect("link the repository before the unlink sample");
            ctx.push(sample.name, id);
        }
        // ── S11's process surface ─────────────────────────────────────────────────────
        "processes.update" => {
            // Draft only, and a draft's `lock_version` starts at 1 (the sample's `If-Match`).
            let id = seed_process(pg, ctx, "draft", false).await;
            ctx.push(sample.name, id);
        }
        "processes.publish" => {
            // Publish validates the step list, so the draft carries one legal step.
            let id = seed_process(pg, ctx, "draft", true).await;
            ctx.push(sample.name, id);
        }
        "processes.retire" => {
            // Only a published version can be retired.
            let id = seed_process(pg, ctx, "published", true).await;
            ctx.push(sample.name, id);
        }
        "process_runs.start" => {
            // One live run per card (`uq_run_live`) and one published version per key: both rows are
            // fresh for THIS round, so each transport executes rather than replaying the other's 409.
            let card = seed_card(pg, ctx, "active").await;
            let process = seed_process(pg, ctx, "published", true).await;
            ctx.push("process_runs.start.card", card);
            ctx.push("process_runs.start.process", process);
        }
        // ── S19's eval surface ─────────────────────────────────────────────────────────────
        // A prepared eval is fresh for every round. `retire` is terminal, `update` renames and
        // `draw_split` locks the split once, so a shared row would turn round B into a replay of
        // the other transport's refusal instead of an execution.
        "evals.get" | "evals.update" | "evals.retire" | "eval_versions.create" => {
            let eval = seed_eval(pg, ctx).await;
            ctx.push(sample.name, eval);
        }
        "evals.draw_split" => {
            // A draw needs a current version with at least two cases; the lock is one-shot.
            let eval = seed_eval(pg, ctx).await;
            let version = seed_eval_version(pg, ctx, eval).await;
            seed_eval_case(pg, ctx, version).await;
            seed_eval_case(pg, ctx, version).await;
            ctx.push(sample.name, eval);
        }
        "eval_versions.get" => {
            let eval = seed_eval(pg, ctx).await;
            let version = seed_eval_version(pg, ctx, eval).await;
            ctx.push(sample.name, version);
        }
        "eval_versions.list"
        | "eval_cases.create"
        | "eval_cases.import"
        | "eval_metrics.create"
        | "eval_signoffs.request" => {
            // One version to name: the list names the eval, the others name the version.
            let eval = seed_eval(pg, ctx).await;
            let version = seed_eval_version(pg, ctx, eval).await;
            ctx.push(
                sample.name,
                if matches!(sample.name, "eval_versions.list") {
                    eval
                } else {
                    version
                },
            );
        }
        "eval_cases.list" => {
            let eval = seed_eval(pg, ctx).await;
            let version = seed_eval_version(pg, ctx, eval).await;
            seed_eval_case(pg, ctx, version).await;
            seed_eval_case(pg, ctx, version).await;
            ctx.push(sample.name, version);
        }
        "eval_cases.update" => {
            let eval = seed_eval(pg, ctx).await;
            let version = seed_eval_version(pg, ctx, eval).await;
            let case = seed_eval_case(pg, ctx, version).await;
            ctx.push(sample.name, case);
        }
        "eval_cases.delete" => {
            // The version is named by the input as well: it is how the action finds the eval's
            // event topic, and it is popped from its own queue so the case queue stays aligned.
            let eval = seed_eval(pg, ctx).await;
            let version = seed_eval_version(pg, ctx, eval).await;
            let case = seed_eval_case(pg, ctx, version).await;
            ctx.push("eval_cases.delete", case);
            ctx.push("eval_cases.delete.version", version);
        }
        "eval_metrics.update" => {
            let eval = seed_eval(pg, ctx).await;
            let version = seed_eval_version(pg, ctx, eval).await;
            let metric = seed_eval_metric(pg, ctx, version).await;
            ctx.push(sample.name, metric);
        }
        "eval_metrics.delete" => {
            let eval = seed_eval(pg, ctx).await;
            let version = seed_eval_version(pg, ctx, eval).await;
            let metric = seed_eval_metric(pg, ctx, version).await;
            ctx.push("eval_metrics.delete", metric);
            ctx.push("eval_metrics.delete.version", version);
        }
        "eval_signoffs.decide" => {
            // A PENDING gate, on its own eval: the decision resolves it, so round B needs a
            // fresh one to approve rather than a replay of round A's 409.
            let eval = seed_eval(pg, ctx).await;
            let version = seed_eval_version(pg, ctx, eval).await;
            let gate = seed_eval_gate(pg, ctx, eval, version, "eval_grading").await;
            ctx.push(sample.name, gate);
        }
        // ── S19 Part B: the run and the slot under test ─────────────────────────────────────
        "eval_runs.start" => {
            // A READY eval — both gates approved, a metric, a locked split. A pending gate
            // would make the sample a `409 eval_not_ready` on both transports, which is the
            // false parity this fixture exists to prevent.
            ctx.push(sample.name, seed_eval_ready(pg, ctx).await);
        }
        "eval_runs.get" | "eval_runs.cancel" => {
            // Cancel is terminal, so round B needs a fresh run rather than round A's 409.
            let slot = seed_eval_slot(pg, ctx, None).await;
            ctx.push(sample.name, slot.run_id);
        }
        "eval_runs.report" => {
            // A run with one graded slot: the report answers with the declared metric column
            // (the fixture's grade key is `pass`) rather than an empty run, so the sample is a
            // report and not a 200 with nothing in it.
            let slot = seed_eval_slot(pg, ctx, Some("ok")).await;
            ctx.push(sample.name, slot.run_id);
        }
        "eval_runs.list" => {
            let slot = seed_eval_slot(pg, ctx, None).await;
            ctx.push(sample.name, slot.eval_id);
        }
        "eval_results.list" => {
            let slot = seed_eval_slot(pg, ctx, Some("ok")).await;
            ctx.push(sample.name, slot.run_id);
        }
        "eval_results.get" => {
            let slot = seed_eval_slot(pg, ctx, Some("ok")).await;
            ctx.push(sample.name, slot.run_id);
            ctx.push("eval_results.get.case", slot.case_id);
        }
        "eval_results.label" => {
            let slot = seed_eval_slot(pg, ctx, Some("pending_label")).await;
            let result = slot.result_id.expect("a prepared label slot has a result");
            ctx.push(sample.name, result);
        }
        "eval_runs.regrade" => {
            // A FINISHED source run with a stored slot, and a second version to carry it onto.
            // Regrading onto the source's own version is refused (`409 version_unchanged`), which
            // would be a false parity: two identical refusals compare equal.
            let slot = seed_eval_slot(pg, ctx, Some("ok")).await;
            let (run_id, eval_id) = (slot.run_id, slot.eval_id);
            scoped(pg, ctx, async move |conn| {
                store::eval::transition_run_tx(
                    conn,
                    ctx.tenant,
                    run_id,
                    conveyor_domain::eval::RunStatus::Running,
                )
                .await
                .expect("source run to running");
                store::eval::transition_run_tx(
                    conn,
                    ctx.tenant,
                    run_id,
                    conveyor_domain::eval::RunStatus::Complete,
                )
                .await
                .expect("source run to complete");
                store::eval::create_version_tx(conn, ctx.tenant, eval_id, None)
                    .await
                    .expect("the target version");
            })
            .await;
            ctx.push(sample.name, run_id);
        }
        // ── S19 Part C: the audit and the export ─────────────────────────────────────────
        "eval_runs.export" => {
            // A run with one graded slot: the bundle carries a result line and its trace-less
            // shape; the document store is the harness's in-memory backend.
            let slot = seed_eval_slot(pg, ctx, Some("ok")).await;
            ctx.push(sample.name, slot.run_id);
        }
        "eval_audits.start" => {
            // A READY instrument, so the start sample executes against a real version rather
            // than a refusal; the version is the one `seed_eval_ready` created.
            let eval_id = seed_eval_ready(pg, ctx).await;
            let version_id = version_of(pg, ctx, eval_id).await;
            ctx.push("eval_audits.start.eval", eval_id);
            ctx.push("eval_audits.start.version", version_id);
        }
        "eval_audits.get" => {
            let audit = seed_eval_audit(pg, ctx, true).await;
            ctx.push(sample.name, audit.audit_id);
        }
        "eval_findings.decide" => {
            // A fresh audit + open finding each round: a decision is terminal.
            let audit = seed_eval_audit(pg, ctx, true).await;
            ctx.push(sample.name, audit.finding_id.expect("a prepared finding"));
        }
        // ── S17's benchmark surface ─────────────────────────────────────────────────────────
        "benchmark_runs.cancel" => {
            // Cancel is terminal for a queued run, so round B needs a fresh one.
            let suite = Uuid::parse_str(&ctx.benchmark_suite_id).expect("benchmark suite uuid");
            let instance_ids = vec!["repo__a-1".to_owned()];
            let run = scoped(pg, ctx, async move |conn| {
                store::benchmark::create_run_tx(
                    conn,
                    ctx.tenant,
                    &store::benchmark::NewRun {
                        suite_id: suite,
                        arm: "gold",
                        subject_kind: "suite",
                        capability_agent_id: None,
                        process_id: None,
                        subject_version: None,
                        label: "parity-cancel",
                        options: &json!({ "concurrency": 1 }),
                        instance_ids: &instance_ids,
                    },
                )
                .await
                .expect("prepared benchmark run")
                .id
            })
            .await;
            ctx.push(sample.name, run);
        }
        // ── T3: the PM job (#74) ─────────────────────────────────────────────────────────
        // A fresh chartered project per round: `pm.plan` and `pm.route_gate` both name it, and a
        // shared row would make round B a replay of round A's work rather than an execution.
        "pm.get" | "pm.plan" | "pm.baseline" | "pm.route_gate" => {
            let project = seed_parity_project(pg, ctx).await;
            seed_pm_approved_gate(pg, ctx, project, "charter").await;
            if sample.name == "pm.route_gate" {
                // T9 (#81): the sample routes the `design` gate, which resolves only against a
                // live architecture contract, its Phase-G compliance review and (#3153 P2) the
                // project's live Statement of Intent.
                let contract = seed_arch_live_contract(pg, ctx, project).await;
                seed_arch_review(pg, ctx, project, contract).await;
                seed_arch_live_statement_of_intent(pg, ctx, project).await;
            }
            ctx.push(sample.name, project);
        }
        "pm.close" => {
            // Closure is terminal for the project (`close_project_tx` refuses a closed row), so
            // each round needs its own open project with its own approved closure gate.
            let project = seed_parity_project(pg, ctx).await;
            seed_pm_approved_gate(pg, ctx, project, "closure").await;
            ctx.push("pm.close", project);
        }
        "changes.request" => {
            // The change gate cites the approved baseline it would replace (0048, #74).
            let project = seed_parity_project(pg, ctx).await;
            let baseline = seed_pm_approved_baseline(pg, ctx, project).await;
            ctx.push("changes.request", project);
            ctx.push("changes.request.baseline", baseline);
        }
        // ── T9: the architecture capability (#81) ─────────────────────────────────────────
        "architecture.artifacts_create" => {
            // #526: a create names its project and its standard type; both are prepared here.
            let project = seed_parity_project(pg, ctx).await;
            let artifact_type = seed_arch_type(pg, ctx, "data_entity_catalog").await;
            ctx.push("architecture.artifacts_create.project", project);
            ctx.push("architecture.artifacts_create.type", artifact_type);
        }
        "architecture.artifacts_get"
        | "architecture.artifacts_entries"
        | "architecture.artifacts_links"
        | "architecture.artifacts_update"
        | "architecture.artifacts_supersede" => {
            // conveyor#1575 P2: approve refuses an untyped artefact, and these samples share
            // one fixture, so it names the standard type. A non-principles catalogue type keeps
            // this generic fixture out of the principles-board-decision rule.
            let artifact_type = seed_arch_type(pg, ctx, "data_entity_catalog").await;
            let artifact = seed_arch_artifact(pg, ctx, None, Some(artifact_type)).await;
            ctx.push(sample.name, artifact);
        }
        "architecture.artifacts_approve" => {
            // The action refuses the artefact's author as approver (AP-03 dual control). The
            // sample's caller is `dev:alice`, so the prepared row is authored by the second
            // member (`bob`) and alice approves it.
            let artifact_type = seed_arch_type(pg, ctx, "data_entity_catalog").await;
            let artifact = seed_arch_artifact(pg, ctx, None, Some(artifact_type)).await;
            sqlx::query(
                "UPDATE architecture_artifact SET author_id = $3
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(artifact)
            .bind(ctx.bob_user)
            .execute(&pg.super_pool)
            .await
            .expect("re-author the parity artefact for the distinct approver");
            ctx.push(sample.name, artifact);
        }
        "architecture.artifacts_retire" => {
            // The legacy row carries no `artifact_type_id`; its replacement is typed, approved
            // and in the same project. Approval bumps each row to version 2, the sample's
            // precondition.
            let project = seed_parity_project(pg, ctx).await;
            let artifact_type = seed_arch_type(pg, ctx, "data_entity_catalog").await;
            let target = seed_arch_approved_artifact(pg, ctx, Some(project), None).await;
            let replacement =
                seed_arch_approved_artifact(pg, ctx, Some(project), Some(artifact_type)).await;
            ctx.push("architecture.artifacts_retire.target", target);
            ctx.push("architecture.artifacts_retire.replacement", replacement);
        }
        "architecture.artifacts_link" => {
            // A link joins two artefacts of ONE project (#526).
            let project = seed_parity_project(pg, ctx).await;
            let from = seed_arch_artifact(pg, ctx, Some(project), None).await;
            let to = seed_arch_artifact(pg, ctx, Some(project), None).await;
            ctx.push("architecture.artifacts_link", from);
            ctx.push("architecture.artifacts_link", to);
        }
        "architecture.board_get" | "architecture.board_decide" => {
            let body = seed_arch_board(pg, ctx).await;
            ctx.push(sample.name, body);
        }
        "architecture.assessments_remove" => {
            // Two identical groups per round; the sample removes the duplicate and keeps the twin.
            let (duplicate, retained) = seed_arch_duplicate_maturity(pg, ctx).await;
            ctx.push("architecture.assessments_remove.duplicate", duplicate);
            ctx.push("architecture.assessments_remove.retained", retained);
        }
        "architecture.contracts_get"
        | "architecture.contracts_approve"
        | "architecture.contracts_supersede" => {
            let project = seed_parity_project(pg, ctx).await;
            let contract = seed_arch_contract(pg, ctx, project).await;
            ctx.push(sample.name, contract);
        }
        "architecture.contracts_request" => {
            let project = seed_parity_project(pg, ctx).await;
            ctx.push("architecture.contracts_request", project);
        }
        "architecture.phases_advance" => {
            let project = seed_arch_project(pg, ctx).await;
            seed_arch_profile(pg, ctx, project).await;
            seed_arch_phase_advance_approval(pg, ctx, project).await;
            ctx.push("architecture.phases_advance", project);
        }
        "architecture.reviews_record" => {
            let project = seed_parity_project(pg, ctx).await;
            let contract = seed_arch_contract(pg, ctx, project).await;
            ctx.push("architecture.reviews_record", project);
            ctx.push("architecture.reviews_record", contract);
        }
        "architecture.reviews_get" => {
            let project = seed_parity_project(pg, ctx).await;
            let contract = seed_arch_contract(pg, ctx, project).await;
            let review = seed_arch_review(pg, ctx, project, contract).await;
            ctx.push("architecture.reviews_get", review);
        }
        "architecture.reviews_waive" => {
            let project = seed_parity_project(pg, ctx).await;
            let contract = seed_arch_contract(pg, ctx, project).await;
            let review = seed_arch_review(pg, ctx, project, contract).await;
            ctx.push("architecture.reviews_waive", review);
        }
        "architecture.maturity_plan" => {
            let project = seed_parity_project(pg, ctx).await;
            ctx.push("architecture.maturity_plan", project);
        }
        // ── tenant-asset authoring (SPEC_V2 §5.7, T17 #87) ─────────────────────────────
        "authoring.draft" => {
            let intake = seed_parity_authoring_intake(pg, ctx).await;
            ctx.push("authoring.draft", intake);
        }
        "authoring.draft_catalogue" => {
            let intake = seed_parity_authoring_intake(pg, ctx).await;
            ctx.push("authoring.draft_catalogue", intake);
        }
        "authoring.review" => {
            let (asset, approval) = seed_parity_authoring_draft(pg, ctx).await;
            ctx.push("authoring.review.asset", asset);
            ctx.push("authoring.review.approval", approval);
        }
        "authoring.publish" => {
            let (asset, approval) = seed_parity_authoring_draft(pg, ctx).await;
            scoped(pg, ctx, async move |conn| {
                store::authoring::asset_review_tx(conn, ctx.tenant, asset, approval)
                    .await
                    .expect("review the prepared asset");
            })
            .await;
            ctx.push("authoring.publish.asset", asset);
        }
        // ── the union's kata loop: describe a step, propagate it, close it (T5) ────────
        "kata.propagate" | "kata.close" | "kata.list" => {
            let k = seed_parity_kata(pg, ctx, "open", &[], None).await;
            ctx.push(sample.name, k);
        }
        // #1802 P3: `youtube.upload` refuses a tenant with no stored connection. The client is
        // seeded by the `youtube.client_set` sample that runs before this one; this puts a sealed
        // grant beside it. Round B finds round A's row, so an existing name is the expected state,
        // and no provider call is made: the enqueue only reads the envelope.
        "youtube.upload" => {
            let tenant = ctx.tenant;
            let tenant_id = ctx.tenant_id;
            scoped(pg, ctx, async move |conn| {
                // The enqueue validates the document is active and video/mp4. Seed it before
                // the secret: on Round B the secret INSERT hits the unique name and PostgreSQL
                // aborts the transaction, so any statement after it would fail with 25P02.
                let document_key =
                    format!("tenant/{tenant_id}/018f3f7c-0000-7000-8000-000000000001/s");
                sqlx::query(
                    "INSERT INTO document
                         (id, tenant_id, kind, title, status, object_key, content_hash, meta)
                     VALUES ('018f3f7c-0000-7000-8000-000000000001', $1, 'document',
                             'Parity video', 'active', $2, $3,
                             '{\"content_type\":\"video/mp4\",\"size_bytes\":64}'::jsonb)
                     ON CONFLICT (id) DO NOTHING",
                )
                .bind(tenant_id)
                .bind(document_key)
                .bind("a".repeat(64))
                .execute(&mut *conn)
                .await
                .expect("seed the parity video document");
                let envelope = serde_json::to_vec(&json!({
                    "refresh_token": "parity-refresh-token",
                    "expires_at": "2027-01-01T00:00:00Z",
                }))
                .expect("the grant envelope serialises");
                match store::secret::create_secret_tx(
                    conn,
                    tenant,
                    conveyor_actions::youtube::REFRESH_SECRET,
                    &envelope,
                    "tenant",
                )
                .await
                {
                    Ok(_) | Err(store::secret::SecretError::NameTaken(_)) => {}
                    Err(error) => panic!("seed the youtube grant: {error}"),
                }
            })
            .await;
        }
        // ── conveyor#1821: the needs-review queue ────────────────────────────────────────
        "review.request" => {
            let project = seed_parity_project(pg, ctx).await;
            let run = Uuid::now_v7();
            scoped(pg, ctx, async |conn| {
                sqlx::query(
                    "INSERT INTO run (id, tenant_id, project_id, status, attempt)
                     VALUES ($1, $2, $3, 'running', 1)",
                )
                .bind(run)
                .bind(ctx.tenant_id)
                .bind(project)
                .execute(&mut *conn)
                .await
                .expect("prepared review run");
            })
            .await;
            ctx.push("review.request", run);
        }
        "review.dismiss" => {
            let project = seed_parity_project(pg, ctx).await;
            let run = Uuid::now_v7();
            let item = scoped(pg, ctx, async |conn| {
                sqlx::query(
                    "INSERT INTO run (id, tenant_id, project_id, status, attempt)
                     VALUES ($1, $2, $3, 'running', 1)",
                )
                .bind(run)
                .bind(ctx.tenant_id)
                .bind(project)
                .execute(&mut *conn)
                .await
                .expect("prepared review run");
                store::review::request_tx(&mut *conn, ctx.tenant, run, "parity")
                    .await
                    .expect("prepare the open review item")
                    .id
            })
            .await;
            ctx.push("review.dismiss", item);
        }
        _ => {}
    }
}

// ── the samples ──────────────────────────────────────────────────────────────────────

/// T5 (#77): one kata at `status`, with the Gets it has already recorded.
///
/// `instrument` satisfies the hypothesis pair when the row is past `analysed`; the release hash
/// is a shape-valid literal because the binding check is the action's, not this fixture's.
/// A lesson row at the stage a `lessons.review`/`lessons.promote` parity sample needs. Direct
/// SQL is the fixture's right here: the action under test is the transition, not the proposal
/// path (which has its own sample and its own suite).
async fn seed_parity_lesson(pg: &support::Pg, ctx: &Ctx, state: &str) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let evidence = json!([
        {"kind": "card", "id": ctx.anchor_card},
        {"kind": "run", "id": Uuid::now_v7()},
    ]);
    let reviewed_by = if state == "reviewed" {
        Some(ctx.alice_user)
    } else {
        None
    };
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson
             (tenant_id, statement, evidence, independent_count, state, source, proposer_id,
              reviewed_by, reviewed_at)
         VALUES ($1, $2, $3, 2, $4, 'propose', $5, $6,
                 CASE WHEN $6::uuid IS NULL THEN NULL ELSE now() END)
         RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(format!("parity lesson {}", Uuid::now_v7()))
    .bind(&evidence)
    .bind(state)
    .bind(ctx.bob_user)
    .bind(reviewed_by)
    .fetch_one(&mut *tx)
    .await
    .expect("prepare a lesson");
    tx.commit().await.expect("commit");
    id
}

async fn seed_parity_kata(
    pg: &support::Pg,
    ctx: &Ctx,
    status: &str,
    gets: &[(&str, Value)],
    instrument: Option<Uuid>,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let kata_id: Uuid = sqlx::query_scalar(
        "INSERT INTO kata
             (tenant_id, job_binding_id, release_hash, signature, title, target_surface,
              target_ref, status, instrument_version_id, prediction, threshold)
         VALUES ($1, $2, $3, $4, 'Parity kata', 'procedure', 'process:parity', $5, $6, $7, 0.05)
         RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(ctx.org_binding_id)
    .bind("a".repeat(64))
    .bind(format!("parity-kata-{}", Uuid::now_v7()))
    .bind(status)
    .bind(instrument)
    .bind(instrument.map(|_| "parity prediction"))
    .fetch_one(&mut *tx)
    .await
    .expect("prepare a kata");
    for (get_key, content) in gets {
        sqlx::query(
            "INSERT INTO kata_get (tenant_id, kata_id, get_key, content)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(ctx.tenant_id)
        .bind(kata_id)
        .bind(*get_key)
        .bind(content)
        .execute(&mut *tx)
        .await
        .expect("prepare the kata's Gets");
    }
    tx.commit().await.expect("commit");
    kata_id
}

/// A fresh eval version with a LOCKED split and one quality metric — the hypothesis sample's
/// pre-registration target. The stable eval fixture's version has no drawn split, so a kata
/// cannot pre-register it.
async fn seed_locked_eval_version(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let eval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action)
         VALUES ($1, 'Parity kata instrument', 'process', 'eval_runs.start') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("prepare an eval");
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_version
             (tenant_id, eval_id, version, digest, split_sha256, split_locked_at)
         VALUES ($1, $2, 1, 'parity', $3, now()) RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(eval_id)
    .bind("a".repeat(64))
    .fetch_one(&mut *tx)
    .await
    .expect("prepare an eval version");
    sqlx::query(
        "INSERT INTO eval_metric
             (tenant_id, version_id, key, role, kind, better, label, grader_kind, ordinal)
         VALUES ($1, $2, 'pass', 'quality', 'binary', 'higher', 'pass', 'programmatic', 0)",
    )
    .bind(ctx.tenant_id)
    .bind(version_id)
    .execute(&mut *tx)
    .await
    .expect("prepare the instrument's metric");
    tx.commit().await.expect("commit");
    version_id
}

/// A fresh eval version with no drawn split — the `kata.measure` sample's refusal.
async fn seed_unlocked_eval_version(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, ctx.tenant).await.expect("scope");
    let eval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action)
         VALUES ($1, 'Parity kata instrument', 'process', 'eval_runs.start') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("prepare an eval");
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_version (tenant_id, eval_id, version, digest)
         VALUES ($1, $2, 1, 'parity') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(eval_id)
    .fetch_one(&mut *tx)
    .await
    .expect("prepare an eval version");
    tx.commit().await.expect("commit");
    version_id
}

fn samples(ctx: &Ctx) -> Vec<Sample> {
    let alice = serde_json::to_value(ctx.alice_user).expect("uuid");
    let mut out = vec![
        // BEGIN registry-gen: generated samples — replace with a curated sample
        plain("analyse.brand_extract", json!({}), None),
        plain("analyse.compare", json!({}), None),
        plain("analyse.design_tokens", json!({}), None),
        plain("analyse.environment", json!({}), None),
        plain("analyse.fixes_rank", json!({}), None),
        plain("analyse.icp", json!({}), None),
        plain("analyse.report_pdf", json!({}), None),
        plain("annotations.apply", json!({}), None),
        plain("annotations.create", json!({}), None),
        plain("annotations.dismiss", json!({}), None),
        plain("annotations.list", json!({}), None),
        plain("annotations.update", json!({}), None),
        plain("app_review.capture", json!({}), None),
        plain("app_review.report", json!({}), None),
        plain("app_review.start", json!({}), None),
        plain("architecture.artifacts_delete", json!({}), None),
        plain("architecture.types_create", json!({}), None),
        plain("architecture.waivers_close", json!({}), None),
        plain("architecture.waivers_renew", json!({}), None),
        plain("audiobook.direction", json!({}), None),
        plain("audiobook.reroll", json!({}), None),
        plain("authoring.answer", json!({}), None),
        plain("authoring.ask", json!({}), None),
        plain("authoring.asset_get", json!({}), None),
        plain("authoring.classify", json!({}), None),
        plain("authoring.proposal_accept", json!({}), None),
        plain("authoring.questions", json!({}), None),
        plain("authoring.retire", json!({}), None),
        plain("authoring.waive", json!({}), None),
        plain("authority.autonomy", json!({}), None),
        plain("authority.autonomy_set", json!({}), None),
        plain("authority.halt_set", json!({}), None),
        plain("benefits.baseline", json!({}), None),
        plain("benefits.close", json!({}), None),
        plain("benefits.realization_plan", json!({}), None),
        plain("benefits.report", json!({}), None),
        plain("benefits.strategy", json!({}), None),
        plain("benefits.trace", json!({}), None),
        plain("benefits.transition", json!({}), None),
        plain("blog.beat_slices", json!({}), None),
        plain("blog.check", json!({}), None),
        plain("blog.check_merge_plan", json!({}), None),
        plain("blog.check_shape", json!({}), None),
        plain("blog.claim_map", json!({}), None),
        plain("blog.claims_query", json!({}), None),
        plain("blog.commission_check", json!({}), None),
        plain("blog.contract_build", json!({}), None),
        plain("blog.contract_check", json!({}), None),
        plain("blog.cores_compose", json!({}), None),
        plain("blog.dossier_export", json!({}), None),
        plain("blog.dossier_merge", json!({}), None),
        plain("blog.dossier_slice", json!({}), None),
        plain("blog.dossier_validate", json!({}), None),
        plain("blog.framings_plan", json!({}), None),
        plain("blog.index_check", json!({}), None),
        plain("blog.manifest_parse", json!({}), None),
        plain("blog.metrics", json!({}), None),
        plain("blog.og_render", json!({}), None),
        plain("blog.pr_status", json!({}), None),
        plain("blog.publish", json!({}), None),
        plain("blog.render", json!({}), None),
        plain("blog.research_compose", json!({}), None),
        plain("blog.research_plan", json!({}), None),
        plain("blog.review_certify", json!({}), None),
        plain("blog.review_converge", json!({}), None),
        plain("blog.review_fix", json!({}), None),
        plain("blog.review_plan", json!({}), None),
        plain("blog.review_recheck", json!({}), None),
        plain("blog.review_target", json!({}), None),
        plain("blog.rq", json!({}), None),
        plain("blog.spec_bundle", json!({}), None),
        plain("blog.split_refuse", json!({}), None),
        plain("blog.start", json!({}), None),
        plain("blog.verify_retrieval", json!({}), None),
        plain("blog.verify_start", json!({}), None),
        plain("blog.vocabulary_fetch", json!({}), None),
        plain("blog.vocabulary_load", json!({}), None),
        plain("book.asset_import", json!({}), None),
        plain("book.coaching_finalize", json!({}), None),
        plain("book.coaching_get", json!({}), None),
        plain("book.coaching_message", json!({}), None),
        plain("book.coaching_reap", json!({}), None),
        plain("book.coaching_start", json!({}), None),
        plain("book.coaching_stats", json!({}), None),
        plain("book.coaching_transcript_read", json!({}), None),
        plain("book.delivery_read", json!({}), None),
        plain("book.downloads_audio_mint", json!({}), None),
        plain("book.downloads_consume", json!({}), None),
        plain("book.downloads_expire", json!({}), None),
        plain("book.downloads_issue", json!({}), None),
        plain("book.downloads_read", json!({}), None),
        plain("book.editions_ensure", json!({}), None),
        plain("book.editions_list", json!({}), None),
        plain("book.followup_run", json!({}), None),
        plain("book.followup_schedule", json!({}), None),
        plain("book.interview_event", json!({}), None),
        plain("book.request_create", json!({}), None),
        plain("book.waitlist_backfill", json!({}), None),
        plain("cadences.demo", json!({}), None),
        plain("cadences.plan", json!({}), None),
        plain("cadences.refine", json!({}), None),
        plain("cadences.retro", json!({}), None),
        plain("campaign.archive", json!({}), None),
        plain("campaign.budget_approval_request", json!({}), None),
        plain("campaign.budget_get", json!({}), None),
        plain("campaign.budget_list", json!({}), None),
        plain("campaign.budget_set", json!({}), None),
        plain("campaign.close", json!({}), None),
        plain("campaign.create", json!({}), None),
        plain("campaign.diagnose", json!({}), None),
        plain("campaign.diagnostics_get", json!({}), None),
        plain("campaign.diagnostics_list", json!({}), None),
        plain("campaign.get", json!({}), None),
        plain("campaign.lifecycle_get", json!({}), None),
        plain("campaign.list", json!({}), None),
        plain("campaign.member_add", json!({}), None),
        plain("campaign.member_list", json!({}), None),
        plain("campaign.pause", json!({}), None),
        plain("campaign.performance_generate", json!({}), None),
        plain("campaign.performance_report_get", json!({}), None),
        plain("campaign.performance_report_list", json!({}), None),
        plain("campaign.qc_findings_get", json!({}), None),
        plain("campaign.resume", json!({}), None),
        plain("campaign.schedule_set", json!({}), None),
        plain("campaign.target_add", json!({}), None),
        plain("campaign.target_list", json!({}), None),
        plain("campaign.transition_list", json!({}), None),
        plain("campaign.update", json!({}), None),
        plain("campaign.usage_get", json!({}), None),
        plain("capabilities.create", json!({}), None),
        plain("capabilities.design", json!({}), None),
        plain("capabilities.publish", json!({}), None),
        plain("capabilities.retire", json!({}), None),
        plain("capabilities.update", json!({}), None),
        plain("capability_domains.list", json!({}), None),
        plain("capability_domains.update", json!({}), None),
        plain("cards.remove_feature", json!({}), None),
        plain("ci.scenario_attestation", json!({}), None),
        plain("coding_capabilities.get", json!({}), None),
        plain("coding_github.call", json!({}), None),
        plain("coding_jobs.artifacts", json!({}), None),
        plain("coding_jobs.files", json!({}), None),
        plain("coding_jobs.list", json!({}), None),
        plain("coding_workspaces.architecture", json!({}), None),
        plain("coding_workspaces.blob", json!({}), None),
        plain("coding_workspaces.checkpoint", json!({}), None),
        plain("coding_workspaces.diagrams", json!({}), None),
        plain("coding_workspaces.graph", json!({}), None),
        plain("coding_workspaces.impact", json!({}), None),
        plain("coding_workspaces.revisions", json!({}), None),
        plain("coding_workspaces.traceability", json!({}), None),
        plain("company.create", json!({}), None),
        plain("company.get", json!({}), None),
        plain("company.list", json!({}), None),
        plain("compliance.assessments_complete", json!({}), None),
        plain("compliance.assessments_get", json!({}), None),
        plain("compliance.assessments_list", json!({}), None),
        plain("compliance.assessments_record_test", json!({}), None),
        plain("compliance.assessments_start", json!({}), None),
        plain("compliance.capa_create", json!({}), None),
        plain("compliance.capa_get", json!({}), None),
        plain("compliance.capa_list", json!({}), None),
        plain("compliance.capa_update", json!({}), None),
        plain("compliance.controls_create", json!({}), None),
        plain("compliance.controls_get", json!({}), None),
        plain("compliance.controls_link", json!({}), None),
        plain("compliance.controls_list", json!({}), None),
        plain("compliance.controls_update", json!({}), None),
        plain("compliance.dashboard", json!({}), None),
        plain("compliance.exceptions_close", json!({}), None),
        plain("compliance.exceptions_get", json!({}), None),
        plain("compliance.exceptions_list", json!({}), None),
        plain("compliance.exceptions_renew", json!({}), None),
        plain("compliance.exceptions_request", json!({}), None),
        plain("compliance.findings_create", json!({}), None),
        plain("compliance.findings_get", json!({}), None),
        plain("compliance.findings_list", json!({}), None),
        plain("compliance.findings_update", json!({}), None),
        plain("compliance.findings_verify_close", json!({}), None),
        plain("compliance.obligations_create", json!({}), None),
        plain("compliance.obligations_get", json!({}), None),
        plain("compliance.obligations_list", json!({}), None),
        plain("compliance.obligations_update", json!({}), None),
        plain("contact.create", json!({}), None),
        plain("contact.get", json!({}), None),
        plain("contact.lead_links", json!({}), None),
        plain("contact.link_company", json!({}), None),
        plain("contact.link_lead", json!({}), None),
        plain("contact.links", json!({}), None),
        plain("contact.list", json!({}), None),
        plain("content.benchmark_record", json!({}), None),
        plain("content.build_verify", json!({}), None),
        plain("content.copy_check", json!({}), None),
        plain("content.evidence_check", json!({}), None),
        plain("content.evidence_ingest", json!({}), None),
        plain("content.evidence_revise", json!({}), None),
        plain("content.figure_check", json!({}), None),
        plain("content.leaderboard_snapshot", json!({}), None),
        plain("content.newsletter_preview", json!({}), None),
        plain("content.newsletter_send", json!({}), None),
        plain("content.page_cleanup", json!({}), None),
        plain("content.page_commit", json!({}), None),
        plain("content.page_get", json!({}), None),
        plain("content.page_list", json!({}), None),
        plain("content.page_merge", json!({}), None),
        plain("content.page_open_pr", json!({}), None),
        plain("content.page_render", json!({}), None),
        plain("content.page_status", json!({}), None),
        plain("content.public_link_check", json!({}), None),
        plain("content.qa_record", json!({}), None),
        plain("content.render_chart", json!({}), None),
        plain("content.seo_a11y_check", json!({}), None),
        plain("content.video_input_pack", json!({}), None),
        plain("context.manifest_get", json!({}), None),
        plain("contract.accept", json!({}), None),
        plain("contract.acceptance_get", json!({}), None),
        plain("contract.acceptance_list", json!({}), None),
        plain("contract.create", json!({}), None),
        plain("contract.get", json!({}), None),
        plain("contract.list", json!({}), None),
        plain("contract.send", json!({}), None),
        plain("contract.submit", json!({}), None),
        plain("conversations.import_turns", json!({}), None),
        plain("conversations.upsert", json!({}), None),
        plain("coverage.census", json!({}), None),
        plain("coverage.diff", json!({}), None),
        plain("coverage.read", json!({}), None),
        plain("data.catalog_get", json!({}), None),
        plain("data.catalog_list", json!({}), None),
        plain("data.classification_list", json!({}), None),
        plain("data.classification_set", json!({}), None),
        plain("data.crosswalk_get", json!({}), None),
        plain("data.crosswalk_set", json!({}), None),
        plain("data.glossary_get", json!({}), None),
        plain("data.glossary_list", json!({}), None),
        plain("data.incident_close", json!({}), None),
        plain("data.incident_list", json!({}), None),
        plain("data.incident_open", json!({}), None),
        plain("data.lineage_query", json!({}), None),
        plain("data.master_list", json!({}), None),
        plain("data.ownership_list", json!({}), None),
        plain("data.ownership_set", json!({}), None),
        plain("data.quality_rule_list", json!({}), None),
        plain("data.quality_rule_measure", json!({}), None),
        plain("data.quality_rule_set", json!({}), None),
        plain("data.retention_list", json!({}), None),
        plain("data.retention_set", json!({}), None),
        plain("deal.close", json!({}), None),
        plain("deal.get", json!({}), None),
        plain("deal.list", json!({}), None),
        plain("deal.open", json!({}), None),
        plain("decks.animate", json!({}), None),
        plain("decks.slide_preview", json!({}), None),
        plain("decks.templates", json!({}), None),
        plain("development_projects.deploy", json!({}), None),
        plain("development_projects.github_state", json!({}), None),
        plain("development_projects.live_verify", json!({}), None),
        plain("development_projects.pr_merge", json!({}), None),
        plain("development_projects.pr_open", json!({}), None),
        plain("development_projects.sync_github", json!({}), None),
        plain("discovery.citations", json!({}), None),
        plain("discovery.get", json!({}), None),
        plain("discovery.list", json!({}), None),
        plain("discovery.paper", json!({}), None),
        plain("discovery.record", json!({}), None),
        plain("discovery.references", json!({}), None),
        plain("discovery.search", json!({}), None),
        plain("discovery.sources", json!({}), None),
        plain("documents.store_artifact", json!({}), None),
        plain("email.send", json!({}), None),
        plain("epics.create", json!({}), None),
        plain("epics.get", json!({}), None),
        plain("epics.list", json!({}), None),
        plain("epics.transition", json!({}), None),
        plain("epics.update", json!({}), None),
        plain("erp.commitment_cancel", json!({}), None),
        plain("erp.commitment_create", json!({}), None),
        plain("erp.commitment_get", json!({}), None),
        plain("erp.commitment_list", json!({}), None),
        plain("erp.commitment_settle", json!({}), None),
        plain("erp.commitment_update", json!({}), None),
        plain("erp.contract_activate", json!({}), None),
        plain("erp.contract_cancel", json!({}), None),
        plain("erp.contract_close", json!({}), None),
        plain("erp.contract_create", json!({}), None),
        plain("erp.contract_get", json!({}), None),
        plain("erp.contract_list", json!({}), None),
        plain("erp.contract_update", json!({}), None),
        plain("erp.delivery_accept", json!({}), None),
        plain("erp.delivery_create", json!({}), None),
        plain("erp.delivery_get", json!({}), None),
        plain("erp.delivery_list", json!({}), None),
        plain("erp.delivery_problem", json!({}), None),
        plain("erp.delivery_reject", json!({}), None),
        plain("erp.delivery_update", json!({}), None),
        plain("erp.invoice_create", json!({}), None),
        plain("erp.invoice_from_acceptance", json!({}), None),
        plain("erp.invoice_get", json!({}), None),
        plain("erp.invoice_issue", json!({}), None),
        plain("erp.invoice_list", json!({}), None),
        plain("erp.invoice_pay", json!({}), None),
        plain("erp.invoice_update", json!({}), None),
        plain("erp.invoice_void", json!({}), None),
        plain("erp.party_create", json!({}), None),
        plain("erp.party_get", json!({}), None),
        plain("erp.party_list", json!({}), None),
        plain("erp.party_update", json!({}), None),
        plain("erp.payment_cancel", json!({}), None),
        plain("erp.payment_capture", json!({}), None),
        plain("erp.payment_create", json!({}), None),
        plain("erp.payment_get", json!({}), None),
        plain("erp.payment_list", json!({}), None),
        plain("erp.payment_refund", json!({}), None),
        plain("erp.payment_update", json!({}), None),
        plain("features.create", json!({}), None),
        plain("features.get", json!({}), None),
        plain("features.list", json!({}), None),
        plain("features.update", json!({}), None),
        plain("gate_kinds.list", json!({}), None),
        plain("github.actions_runs_cancel", json!({}), None),
        plain("github.actions_runs_get", json!({}), None),
        plain("github.actions_runs_list", json!({}), None),
        plain("github.actions_runs_logs", json!({}), None),
        plain("github.actions_runs_rerun", json!({}), None),
        plain("github.branches_create", json!({}), None),
        plain("github.branches_delete", json!({}), None),
        plain("github.branches_get", json!({}), None),
        plain("github.branches_list", json!({}), None),
        plain("github.commits_compare", json!({}), None),
        plain("github.commits_create_file_changes", json!({}), None),
        plain("github.commits_get", json!({}), None),
        plain("github.issues_assignees_add", json!({}), None),
        plain("github.issues_assignees_remove", json!({}), None),
        plain("github.issues_close", json!({}), None),
        plain("github.issues_comment", json!({}), None),
        plain("github.issues_create", json!({}), None),
        plain("github.issues_get", json!({}), None),
        plain("github.issues_labels_add", json!({}), None),
        plain("github.issues_labels_remove", json!({}), None),
        plain("github.issues_list", json!({}), None),
        plain("github.issues_milestones_create", json!({}), None),
        plain("github.issues_milestones_list", json!({}), None),
        plain("github.issues_update", json!({}), None),
        plain("github.pulls_checks", json!({}), None),
        plain("github.pulls_comment", json!({}), None),
        plain("github.pulls_create", json!({}), None),
        plain("github.pulls_get", json!({}), None),
        plain("github.pulls_list", json!({}), None),
        plain("github.pulls_list_files", json!({}), None),
        plain("github.pulls_merge", json!({}), None),
        plain("github.pulls_review", json!({}), None),
        plain("github.pulls_update", json!({}), None),
        plain("github.workflows_disable", json!({}), None),
        plain("github.workflows_dispatch", json!({}), None),
        plain("github.workflows_enable", json!({}), None),
        plain("github.workflows_list", json!({}), None),
        plain("governance.agent_raci", json!({}), None),
        plain("governance.bodies_update", json!({}), None),
        plain("governance.capability_matrix", json!({}), None),
        plain("governance.dashboard", json!({}), None),
        plain("governance.policies_list", json!({}), None),
        plain("governance.policies_set_review", json!({}), None),
        plain("governance.policy_history", json!({}), None),
        plain("gtm.cadence_get", json!({}), None),
        plain("gtm.cadence_list", json!({}), None),
        plain("gtm.cadence_set", json!({}), None),
        plain("gtm.campaign_create", json!({}), None),
        plain("gtm.measurement_get", json!({}), None),
        plain("gtm.measurement_list", json!({}), None),
        plain("gtm.measurement_record", json!({}), None),
        plain("gtm.plan_create", json!({}), None),
        plain("gtm.plan_get", json!({}), None),
        plain("gtm.plan_list", json!({}), None),
        plain("gtm.run_complete", json!({}), None),
        plain("gtm.run_fail", json!({}), None),
        plain("gtm.run_get", json!({}), None),
        plain("gtm.run_list", json!({}), None),
        plain("gtm.run_start", json!({}), None),
        plain("gtm.run_step", json!({}), None),
        plain("gtm.run_step_get", json!({}), None),
        plain("gtm.run_step_list", json!({}), None),
        plain("i18n.catalog_get", json!({}), None),
        plain("i18n.catalog_list", json!({}), None),
        plain("i18n.catalog_set", json!({}), None),
        plain("i18n.locale_list", json!({}), None),
        plain("improvements.baseline_get", json!({}), None),
        plain("improvements.baseline_list", json!({}), None),
        plain("improvements.baseline_upsert", json!({}), None),
        plain("job_releases.preview_conflicts", json!({}), None),
        plain("job_releases.withdraw", json!({}), None),
        plain("jobs.create", json!({}), None),
        plain("jobs.release", json!({}), None),
        plain("jobs.retire", json!({}), None),
        plain("jobs.update", json!({}), None),
        plain("lead.capture", json!({}), None),
        plain("lead.handover", json!({}), None),
        plain("lead.handover_get", json!({}), None),
        plain("lead.handover_list", json!({}), None),
        plain("lead.intake", json!({}), None),
        plain("lead.qualification_get", json!({}), None),
        plain("lead.qualify", json!({}), None),
        plain("media.captions", json!({}), None),
        plain("media.capture_static_insert", json!({}), None),
        plain("media.export_captions", json!({}), None),
        plain("media.generate_deck", json!({}), None),
        plain("media.inspect_app", json!({}), None),
        plain("media.mux_video", json!({}), None),
        plain("media.prepare_image", json!({}), None),
        plain("media.qa_page", json!({}), None),
        plain("media.render_mermaid", json!({}), None),
        plain("media.render_segment", json!({}), None),
        plain("media.render_static_insert", json!({}), None),
        plain("media.render_timeline", json!({}), None),
        plain("media.verify_recording", json!({}), None),
        plain("media.verify_selectors", json!({}), None),
        plain("media_discovery.collection_create", json!({}), None),
        plain("media_discovery.collections", json!({}), None),
        plain("media_discovery.score", json!({}), None),
        plain("media_discovery.search", json!({}), None),
        plain("media_discovery.sources", json!({}), None),
        plain("metrics.data_maturity", json!({}), None),
        plain("metrics.predictability", json!({}), None),
        plain("models.export_bpmn", json!({}), None),
        plain("music.attach", json!({}), None),
        plain("music.content", json!({}), None),
        plain("music.delete", json!({}), None),
        plain("music.list", json!({}), None),
        plain("music.register", json!({}), None),
        plain("music.update", json!({}), None),
        plain("music.upload", json!({}), None),
        plain("narration.phrases_create", json!({}), None),
        plain("narration.phrases_list", json!({}), None),
        plain("narration.pronunciation_accept", json!({}), None),
        plain("narration.pronunciation_propose", json!({}), None),
        plain("nonfunctional_requirements.create", json!({}), None),
        plain("nonfunctional_requirements.get", json!({}), None),
        plain("nonfunctional_requirements.list", json!({}), None),
        plain("nonfunctional_requirements.update", json!({}), None),
        plain("opportunity.advance", json!({}), None),
        plain("opportunity.create", json!({}), None),
        plain("opportunity.get", json!({}), None),
        plain("opportunity.list", json!({}), None),
        plain("opportunity.paid_step", json!({}), None),
        plain("opportunity.step_document", json!({}), None),
        plain("ops.dependency_health", json!({}), None),
        plain("ops.host_metrics", json!({}), None),
        plain("ops.metrics", json!({}), None),
        plain("ops.stack", json!({}), None),
        plain("pi_confidence_votes.cast", json!({}), None),
        plain("pi_confidence_votes.list", json!({}), None),
        plain("pi_objectives.create", json!({}), None),
        plain("pi_objectives.get", json!({}), None),
        plain("pi_objectives.list", json!({}), None),
        plain("pi_objectives.update", json!({}), None),
        plain("pi_risks.create", json!({}), None),
        plain("pi_risks.get", json!({}), None),
        plain("pi_risks.list", json!({}), None),
        plain("pi_risks.update", json!({}), None),
        plain("pipeline.create", json!({}), None),
        plain("pipeline.get", json!({}), None),
        plain("pipeline.list", json!({}), None),
        plain("portfolio.recommend", json!({}), None),
        plain("portfolio.recommendation_set_status", json!({}), None),
        plain("portfolio.recommendations", json!({}), None),
        plain("pricing.basis_create", json!({}), None),
        plain("pricing.basis_get", json!({}), None),
        plain("pricing.basis_list", json!({}), None),
        plain("pricing.quote_compute", json!({}), None),
        plain("pricing.quote_get", json!({}), None),
        plain("pricing.quote_list", json!({}), None),
        plain("pricing.template_get", json!({}), None),
        plain("pricing.template_list", json!({}), None),
        plain("pricing.template_set", json!({}), None),
        plain("produce.asset", json!({}), None),
        plain("produce.blueprints", json!({}), None),
        plain("produce.deck", json!({}), None),
        plain("produce.demo_film", json!({}), None),
        plain("produce.film_plan", json!({}), None),
        plain("produce.film_storyboard", json!({}), None),
        plain("produce.film_timeline", json!({}), None),
        plain("produce.package", json!({}), None),
        plain("produce.publish_youtube", json!({}), None),
        plain("produce.render", json!({}), None),
        plain("produce.run", json!({}), None),
        plain("produce.scene_plan", json!({}), None),
        plain("produce.vo_pack", json!({}), None),
        plain("produce.walkthrough", json!({}), None),
        plain("programme_config.get", json!({}), None),
        plain("programme_config.set", json!({}), None),
        plain("projects.children", json!({}), None),
        plain("projects.clone", json!({}), None),
        plain("projects.deliverable_create", json!({}), None),
        plain("projects.deliverable_delete", json!({}), None),
        plain("projects.deliverable_get", json!({}), None),
        plain("projects.deliverable_start", json!({}), None),
        plain("projects.deliverable_update", json!({}), None),
        plain("projects.draft", json!({}), None),
        plain("projects.from_intent", json!({}), None),
        plain("projects.reorder_children", json!({}), None),
        plain("projects.set_parent", json!({}), None),
        plain("prompt_budgets.report", json!({}), None),
        plain("prompt_findings.apply", json!({}), None),
        plain("prompt_recipes.diff", json!({}), None),
        plain("prompt_recipes.discard", json!({}), None),
        plain("prompt_recipes.update", json!({}), None),
        plain("proposal.accept", json!({}), None),
        plain("proposal.acceptance_get", json!({}), None),
        plain("proposal.acceptance_list", json!({}), None),
        plain("proposal.create", json!({}), None),
        plain("proposal.get", json!({}), None),
        plain("proposal.list", json!({}), None),
        plain("proposal.send", json!({}), None),
        plain("proposal.submit", json!({}), None),
        plain("research.analysis_decide", json!({}), None),
        plain("research.analysis_get", json!({}), None),
        plain("research.analysis_run", json!({}), None),
        plain("research.analysis_spec", json!({}), None),
        plain("research.appraisal_judge", json!({}), None),
        plain("research.appraise_draft", json!({}), None),
        plain("research.artifact_lookup", json!({}), None),
        plain("research.book_query", json!({}), None),
        plain("research.citation_verify", json!({}), None),
        plain("research.claim_accept", json!({}), None),
        plain("research.claim_link_evidence", json!({}), None),
        plain("research.claim_list", json!({}), None),
        plain("research.claim_propose", json!({}), None),
        plain("research.claim_reject", json!({}), None),
        plain("research.claim_supersede", json!({}), None),
        plain("research.claim_trace", json!({}), None),
        plain("research.contradictions", json!({}), None),
        plain("research.corpus_add", json!({}), None),
        plain("research.corpus_create", json!({}), None),
        plain("research.corpus_get", json!({}), None),
        plain("research.corpus_seal", json!({}), None),
        plain("research.dedupe_cluster", json!({}), None),
        plain("research.dedupe_list", json!({}), None),
        plain("research.dedupe_resolve", json!({}), None),
        plain("research.dedupe_run", json!({}), None),
        plain("research.dedupe_runs", json!({}), None),
        plain("research.evidence_capture", json!({}), None),
        plain("research.evidence_get", json!({}), None),
        plain("research.evidence_list", json!({}), None),
        plain("research.evidence_snapshot", json!({}), None),
        plain("research.evidence_snapshot_get", json!({}), None),
        plain("research.evidence_snapshot_list", json!({}), None),
        plain("research.export_verify", json!({}), None),
        plain("research.extract_propose", json!({}), None),
        plain("research.extraction_accept", json!({}), None),
        plain("research.flow", json!({}), None),
        plain("research.guideline_get", json!({}), None),
        plain("research.guideline_register", json!({}), None),
        plain("research.hash_profile_get", json!({}), None),
        plain("research.hash_profile_verify", json!({}), None),
        plain("research.import_create", json!({}), None),
        plain("research.import_get", json!({}), None),
        plain("research.locator_resolve", json!({}), None),
        plain("research.manifest_build", json!({}), None),
        plain("research.mapping_accept", json!({}), None),
        plain("research.mapping_diff", json!({}), None),
        plain("research.mapping_for_term", json!({}), None),
        plain("research.mapping_get", json!({}), None),
        plain("research.mapping_list", json!({}), None),
        plain("research.mapping_propose", json!({}), None),
        plain("research.media_search", json!({}), None),
        plain("research.media_transcript", json!({}), None),
        plain("research.object_add", json!({}), None),
        plain("research.object_create", json!({}), None),
        plain("research.object_get", json!({}), None),
        plain("research.object_list", json!({}), None),
        plain("research.object_revise", json!({}), None),
        plain("research.observation_accept", json!({}), None),
        plain("research.observation_list", json!({}), None),
        plain("research.observation_propose", json!({}), None),
        plain("research.observation_reject", json!({}), None),
        plain("research.observation_supersede", json!({}), None),
        plain("research.output_compile", json!({}), None),
        plain("research.output_export", json!({}), None),
        plain("research.output_export_list", json!({}), None),
        plain("research.output_get", json!({}), None),
        plain("research.output_prepare", json!({}), None),
        plain("research.output_publish", json!({}), None),
        plain("research.output_signoff", json!({}), None),
        plain("research.output_supersede", json!({}), None),
        plain("research.output_withdraw", json!({}), None),
        plain("research.pack_get", json!({}), None),
        plain("research.pack_install", json!({}), None),
        plain("research.pack_list", json!({}), None),
        plain("research.papers_search", json!({}), None),
        plain("research.profile_activate", json!({}), None),
        plain("research.profile_create", json!({}), None),
        plain("research.profile_get", json!({}), None),
        plain("research.profile_pin", json!({}), None),
        plain("research.profile_version", json!({}), None),
        plain("research.protocol_create", json!({}), None),
        plain("research.protocol_get", json!({}), None),
        plain("research.protocol_list", json!({}), None),
        plain("research.protocol_lock", json!({}), None),
        plain("research.protocol_version", json!({}), None),
        plain("research.provenance_get", json!({}), None),
        plain("research.provenance_set", json!({}), None),
        plain("research.quarantine_list", json!({}), None),
        plain("research.reliability_compute", json!({}), None),
        plain("research.repo_capture", json!({}), None),
        plain("research.repo_read", json!({}), None),
        plain("research.repo_snapshot", json!({}), None),
        plain("research.rights_check", json!({}), None),
        plain("research.rights_get", json!({}), None),
        plain("research.rights_set", json!({}), None),
        plain("research.screen_adjudicate", json!({}), None),
        plain("research.screen_assign", json!({}), None),
        plain("research.screen_complete", json!({}), None),
        plain("research.screen_conflicts", json!({}), None),
        plain("research.screen_decide", json!({}), None),
        plain("research.screen_decisions", json!({}), None),
        plain("research.screen_policy_get", json!({}), None),
        plain("research.screen_policy_set", json!({}), None),
        plain("research.screen_queue", json!({}), None),
        plain("research.screen_score", json!({}), None),
        plain("research.screen_stages", json!({}), None),
        plain("research.screen_unblind", json!({}), None),
        plain("research.search_run", json!({}), None),
        plain("research.search_run_get", json!({}), None),
        plain("research.search_runs", json!({}), None),
        plain("research.search_strategy", json!({}), None),
        plain("research.snapshot_verify", json!({}), None),
        plain("research.source_capture", json!({}), None),
        plain("research.source_get", json!({}), None),
        plain("research.source_register", json!({}), None),
        plain("research.source_resolve", json!({}), None),
        plain("research.surveillance_check", json!({}), None),
        plain("research.verification_run", json!({}), None),
        plain("research.web_capture", json!({}), None),
        plain("review.artifacts", json!({}), None),
        plain("review.reject", json!({}), None),
        plain("review.waive", json!({}), None),
        plain("runs.abandon", json!({}), None),
        plain("runs.context_get", json!({}), None),
        plain("runs.pause", json!({}), None),
        plain("runs.regenerate", json!({}), None),
        plain("runs.resume", json!({}), None),
        plain("sales.advance", json!({}), None),
        plain("sales.approve", json!({}), None),
        plain("sdr.conversation_export", json!({}), None),
        plain("sdr.handover", json!({}), None),
        plain("sdr.policy_get", json!({}), None),
        plain("sdr.policy_set", json!({}), None),
        plain("sdr.qualify", json!({}), None),
        plain("sequence.add_step", json!({}), None),
        plain("sequence.create", json!({}), None),
        plain("sequence.enroll", json!({}), None),
        plain("sequence.get", json!({}), None),
        plain("sequence.list", json!({}), None),
        plain("sequence.run_step", json!({}), None),
        plain("sequence.status", json!({}), None),
        plain("service_endpoint.test", json!({}), None),
        plain("site.inventory_list", json!({}), None),
        plain("site.plan", json!({}), None),
        plain("site.publish", json!({}), None),
        plain("site.publish_page", json!({}), None),
        plain("site.verify", json!({}), None),
        plain("sources.get", json!({}), None),
        plain("sources.list", json!({}), None),
        plain("speech.voices", json!({}), None),
        plain("storyboards.asset_create", json!({}), None),
        plain("storyboards.asset_delete", json!({}), None),
        plain("storyboards.asset_list", json!({}), None),
        plain("storyboards.asset_update", json!({}), None),
        plain("storyboards.branches", json!({}), None),
        plain("storyboards.diff", json!({}), None),
        plain("storyboards.draft", json!({}), None),
        plain("storyboards.events", json!({}), None),
        plain("storyboards.export", json!({}), None),
        plain("storyboards.fork", json!({}), None),
        plain("storyboards.merge", json!({}), None),
        plain("storyboards.panel_image", json!({}), None),
        plain("storyboards.panel_rewrite", json!({}), None),
        plain("storyboards.snapshot_create", json!({}), None),
        plain("storyboards.snapshot_delete", json!({}), None),
        plain("storyboards.snapshot_list", json!({}), None),
        plain("storyboards.snapshot_restore", json!({}), None),
        plain("strategic_themes.create", json!({}), None),
        plain("strategic_themes.get", json!({}), None),
        plain("strategic_themes.list", json!({}), None),
        plain("strategic_themes.update", json!({}), None),
        plain("strategy.artefact_get", json!({}), None),
        plain("strategy.artefact_list", json!({}), None),
        plain("strategy.artefact_set", json!({}), None),
        plain("strategy.brand_fact_by_research", json!({}), None),
        plain("strategy.brand_fact_cite_research", json!({}), None),
        plain("strategy.brand_fact_research", json!({}), None),
        plain("strategy.brand_identity_set", json!({}), None),
        plain("strategy.claim_add", json!({}), None),
        plain("strategy.claim_by_research", json!({}), None),
        plain("strategy.claim_cite_research", json!({}), None),
        plain("strategy.claim_research", json!({}), None),
        plain("strategy.claim_use", json!({}), None),
        plain("strategy.icp_get", json!({}), None),
        plain("strategy.icp_list", json!({}), None),
        plain("strategy.icp_match", json!({}), None),
        plain("strategy.icp_set", json!({}), None),
        plain("strategy.persona_set", json!({}), None),
        plain("strategy.segment_set", json!({}), None),
        plain("strategy.set_create", json!({}), None),
        plain("strategy.set_get", json!({}), None),
        plain("strategy.set_list", json!({}), None),
        plain("studio.caption_transcribe", json!({}), None),
        plain("studio.caption_update", json!({}), None),
        plain("studio.clip_regenerate", json!({}), None),
        plain("studio.clip_renarrate", json!({}), None),
        plain("studio.clip_voiceover", json!({}), None),
        plain("studio.media_generate", json!({}), None),
        plain("studio.media_import", json!({}), None),
        plain("studio.media_list", json!({}), None),
        plain("studio.presence_list", json!({}), None),
        plain("studio.presence_report", json!({}), None),
        plain("studio.preview_render", json!({}), None),
        plain("studio.project_create", json!({}), None),
        plain("studio.project_get", json!({}), None),
        plain("studio.proposal_decide", json!({}), None),
        plain("studio.propose", json!({}), None),
        plain("studio.render_finalize", json!({}), None),
        plain("studio.render_start", json!({}), None),
        plain("studio.render_status", json!({}), None),
        plain("studio.timeline_apply", json!({}), None),
        plain("studio.timeline_create", json!({}), None),
        plain("studio.timeline_get", json!({}), None),
        plain("studio.timeline_restore", json!({}), None),
        plain("studio.timeline_revert", json!({}), None),
        plain("studio.timeline_revisions", json!({}), None),
        plain("teams.create", json!({}), None),
        plain("teams.get", json!({}), None),
        plain("teams.list", json!({}), None),
        plain("teams.update", json!({}), None),
        plain("tenant_services.slot_sync_list", json!({}), None),
        plain("tenant_services.slot_sync_replay", json!({}), None),
        plain("tranche_teams.add", json!({}), None),
        plain("tranche_teams.list", json!({}), None),
        plain("tranche_teams.remove", json!({}), None),
        plain("tranches.standing_project_list", json!({}), None),
        plain("tranches.standing_project_set", json!({}), None),
        plain("value_stream_budgets.create", json!({}), None),
        plain("value_stream_budgets.get", json!({}), None),
        plain("value_stream_budgets.list", json!({}), None),
        plain("value_stream_budgets.update", json!({}), None),
        plain("value_streams.create", json!({}), None),
        plain("value_streams.get", json!({}), None),
        plain("value_streams.list", json!({}), None),
        plain("value_streams.update", json!({}), None),
        plain("wbs.cards_backfill", json!({}), None),
        plain("webdesign.redesign", json!({}), None),
        plain("webdesign.refine", json!({}), None),
        plain("work_package.pr_merge", json!({}), None),
        plain("work_package.pr_open", json!({}), None),
        plain("youtube.caption", json!({}), None),
        plain("youtube.consent_url", json!({}), None),
        plain("youtube.playlist_add", json!({}), None),
        plain("youtube.thumbnail", json!({}), None),
        plain("youtube.token_import", json!({}), None),
        plain("youtube.video_status", json!({}), None),
        plain("youtube.video_update", json!({}), None),
        // END registry-gen
        // The four lifecycle/read-by-id memory verbs carry required fields, so an empty input
        // is a 422 on both transports; the list verb has no required filter and returns a page.
        // These live OUTSIDE the generated block: `check-registry-invariants.py --write`
        // replaces everything between BEGIN and END with `plain(…)`, so an `expecting` sample
        // inside it is a generator red (`scripts/ci/tests/registry_gen.sh`).
        expecting(plain("memory.record_exclude", json!({}), None), 422),
        expecting(plain("memory.record_expire", json!({}), None), 422),
        expecting(plain("memory.record_get", json!({}), None), 422),
        expecting(plain("memory.record_supersede", json!({}), None), 422),
        expecting(plain("memory.records_list", json!({}), None), 200),
        // Session 9: the four conversation-surface actions assert their refusal status on
        // empty input (the schema requires `id`/`kind`/`subject_kind`/`subject_id`), so two
        // identical 422s cannot pass as parity without the declared status.
        expecting(plain("project_requests.clarify", json!({}), None), 422),
        expecting(
            plain("project_requests.definition_start", json!({}), None),
            422,
        ),
        expecting(
            plain("project_requests.definition_synthesize", json!({}), None),
            422,
        ),
        expecting(plain("surfaces.show", json!({}), None), 422),
        // #1725 P7 (S8): the compose family. The stub reads the JSON user turn and answers a
        // complete brief / one frame per shot id, so both transports exercise the local floor
        // (the brief's required fields, the storyboard's binding) rather than the 502 path.
        // These live OUTSIDE the generated block: `check-registry-invariants.py --write`
        // removes everything between BEGIN and END, and the S8 samples were lost once that way.
        expecting(
            plain(
                "produce.brief",
                json!({
                    "topic": "a twelve-second teaser for a talk about stable shot ids",
                    "audience": "first-time editors"
                }),
                None,
            ),
            200,
        ),
        // Idempotent: the render job is enqueued once and the second transport joins it, so both
        // bodies carry the same job id.
        expecting(
            plain(
                "produce.still",
                json!({"title": "Episode one: stable ids", "name": "episode-one"}),
                None,
            ),
            200,
        ),
        expecting(
            plain(
                "produce.storyboard",
                json!({
                    "brief": "a ten-second explainer about stable shot ids",
                    "shots": [
                        {"id": "0a1b2c3d4e5f", "description": "the empty grid", "duration_ms": 4000},
                        {"id": "1a2b3c4d5e6f", "description": "the camera pushes in", "duration_ms": 6000}
                    ]
                }),
                None,
            ),
            200,
        ),
        // #1725 P7 (S9): an unknown job is a 200 verdict of fail with evidence_unavailable, not
        // a transport error; the sample proves execution over both transports.
        expecting(
            plain(
                "produce.qc",
                json!({
                    "jobs": ["00000000-0000-0000-0000-000000000000"],
                    "requirements": {}
                }),
                None,
            ),
            200,
        ),
        // #1725 P7 (S9): delivery reads a document prepared for THIS round and writes one export
        // manifest, so the compared bodies are one execution rather than a canned refusal.
        Sample {
            name: "produce.deliver",
            input: Box::new(|ctx: &Ctx| json!({"documents": [ctx.pop("produce.deliver")]})),
            if_match: None,
            prepare: true,
            deterministic: false,
            expect_status: Some(200),
        },
        // #1725 P8 (S10): the video transport submits and stores a clip; the stub answers a
        // terminal succeeded job so both transports exercise the real document write.
        expecting(
            plain(
                "media.generate_video",
                json!({"prompt": "a parity wave breaking in slow motion"}),
                None,
            ),
            200,
        ),
        // #1725 P8 (S11): the inspection passthrough reaches the scraper's path through the stub.
        expecting(
            plain(
                "analyse.inspect",
                json!({"url": "https://example.com/"}),
                None,
            ),
            200,
        ),
        // @verify=U8.P4.2
        // #2484: no tenant vlm/ocr row and no CONVEYOR_EXTERNAL_VLM_URL / OCR_URL in the parity
        // environment, so both transports answer the SAME typed unconfigured 503 naming the
        // service — the declared-external parity property, never a guessed default host.
        expecting(
            plain(
                "analyse.vision",
                json!({
                    "document_id": "0192f5b0-0000-7000-8000-000000000000",
                    "prompt": "parity"
                }),
                None,
            ),
            503,
        ),
        expecting(
            plain(
                "analyse.ocr",
                json!({"document_id": "0192f5b0-0000-7000-8000-000000000000"}),
                None,
            ),
            503,
        ),
        // The three S11 actions read a document prepared for THIS round, so the compared bodies
        // are one execution rather than a canned refusal.
        Sample {
            name: "analyse.assess",
            input: Box::new(|ctx: &Ctx| {
                json!({
                    "document_id": ctx.pop("analyse.assess"),
                    "url": "https://example.com/",
                    "rubric": "content"
                })
            }),
            if_match: None,
            prepare: true,
            deterministic: false,
            expect_status: Some(200),
        },
        Sample {
            name: "analyse.extract_frames",
            input: Box::new(
                |ctx: &Ctx| json!({"video_document": ctx.pop("analyse.extract_frames"), "count": 2}),
            ),
            if_match: None,
            prepare: true,
            deterministic: false,
            expect_status: Some(200),
        },
        Sample {
            name: "produce.redesign",
            input: Box::new(|ctx: &Ctx| {
                json!({"document_id": ctx.pop("produce.redesign"),
                       "brief": "make the hero say what we do"})
            }),
            if_match: None,
            prepare: true,
            deterministic: false,
            expect_status: Some(200),
        },
        // ── #1804: the storyboard panel board ─────────────────────────────────────────────
        // The empty body is the deterministic 422 boundary for the writes; `storyboards.list`
        // is an empty page. A curated round-trip sample is the family's own test file.
        plain("storyboards.create", json!({}), None),
        plain("storyboards.get", json!({}), None),
        plain("storyboards.list", json!({}), None),
        plain("storyboards.update", json!({}), None),
        plain("storyboards.reorder", json!({}), None),
        plain("storyboards.approve", json!({}), None),
        plain("storyboards.restore", json!({}), None),
        plain("vo_lines.set", json!({}), None),
        // ── RBAC (schema 0028, 2026-11-09) ───────────────────────────────────────────────
        // The policy round-trip. An EMPTY write is deliberate: it still runs the role/scope
        // validation and the delete+insert, and it cannot alter any later sample's authority
        // (every sample runs as the tenant admin, whom the policy never touches).
        expecting(plain("roles.policy_get", json!({}), None), 200),
        expecting(plain("roles.policy_set", json!({"entries": []}), None), 200),
        expecting(plain("roles.policy_reset", json!({}), None), 200),
        // One fixed address: round A creates it and the sibling transport replays by key, so
        // the compared bodies are one execution. Round B re-issues the same pending invite.
        expecting(
            plain(
                "invites.create",
                json!({"email": "parity-invite@example.com", "role": "member"}),
                None,
            ),
            200,
        ),
        expecting(plain("invites.list", json!({}), None), 200),
        // A fresh pending invite each round, revoked by id.
        expecting(on_prepared("invites.revoke", None), 200),
        // A fresh human member each round: removing them cannot meet the last-admin guard.
        expecting(prepared_field("members.remove", "user_id", None), 200),
        plain("actions.list", json!({}), None),
        plain("actions.describe", json!({"name": "me.get"}), None),
        // The per-record action truth, against the anchor card every board sample shares. A
        // deterministic read: both transports execute it independently and compare answers.
        Sample {
            name: "actions.available",
            input: Box::new(|ctx: &Ctx| json!({"kind": "card", "id": ctx.anchor_card})),
            if_match: None,
            prepare: false,
            deterministic: true,
            expect_status: None,
        },
        plain("me.get", json!({}), None),
        plain("tenants.get", json!({}), None),
        plain(
            "tenants.update_settings",
            json!({"settings": {"theme": "dark", "digest": "daily"}}),
            Some("\"1\""),
        ),
        plain("members.list", json!({"limit": 10}), None),
        plain(
            "members.set_role",
            json!({"user_id": alice, "role": "admin"}),
            Some("\"1\""),
        ),
        plain("departments.list", json!({}), None),
        // ── T0: the organisation spine (SPEC_V2 §4) ────────────────────────────────────────
        // Every read is anchored on the rows created once above; the three mutations of a
        // live row prepare a FRESH row per round, because a fixed row would make round B a
        // refusal compared against the same refusal.
        {
            let mut sample = plain("industries.get", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.industry_id}));
            sample
        },
        plain("industries.list", json!({}), None),
        {
            // The key is unique per (tenant, key), so it must be minted per ROUND.
            let mut sample = plain("industries.create", json!({}), None);
            sample.input = Box::new(|_ctx: &Ctx| {
                json!({
                    "key": format!("parity-{}", Uuid::now_v7().simple()),
                    "name": "Parity industry",
                })
            });
            sample
        },
        {
            let mut sample = plain("job_catalogue.get", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.org_job_id}));
            sample
        },
        plain("job_catalogue.list", json!({}), None),
        {
            let mut sample = plain("job_catalogue.create", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "job_key": format!("parity_{}", Uuid::now_v7().simple()),
                    "industry_id": ctx.industry_id,
                    "family": "engineering",
                    "title": "Parity job",
                    "definition": {"charter": "parity"},
                    "departments": [
                        {"department_id": ctx.department_id, "ordinal": 1, "is_primary": true}
                    ],
                })
            });
            sample
        },
        {
            let mut sample = on_prepared("job_catalogue.update", None);
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("job_catalogue.update"), "version": 1, "title": "Parity job updated"}),
            );
            sample
        },
        {
            let mut sample = on_prepared("job_catalogue.retire", None);
            sample.input =
                Box::new(|ctx: &Ctx| json!({"id": ctx.pop("job_catalogue.retire"), "version": 1}));
            sample
        },
        {
            let mut sample = plain("job_releases.list", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| json!({"job_id": ctx.org_job_id}));
            sample
        },
        {
            let mut sample = plain("job_releases.publish", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| json!({"job_id": ctx.org_job_id}));
            sample
        },
        {
            // S21 step 11 (#697): the release knowledge layers are authorable and readable.
            let mut sample = plain("organisation_layers.set", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "level": "industry",
                    "industry_id": ctx.industry_id,
                    "kind": "parity_style",
                    "value": "plain",
                    "required": false
                })
            });
            sample
        },
        plain("organisation_layers.list", json!({}), None),
        {
            let mut sample = plain("job_bindings.list", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| json!({"job_id": ctx.org_job_id}));
            sample
        },
        {
            let mut sample = plain("job_bindings.get", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.org_binding_id}));
            sample
        },
        {
            let mut sample = plain("job_bindings.create", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "job_id": ctx.org_job_id,
                    "release_id": ctx.org_release_id,
                    "executor_kind": "internal_agent",
                    "capability_agent_id": ctx.capability_agent_id,
                })
            });
            sample
        },
        {
            let mut sample = on_prepared("job_bindings.retire", None);
            sample.input =
                Box::new(|ctx: &Ctx| json!({"id": ctx.pop("job_bindings.retire"), "version": 1}));
            sample
        },
        {
            // #3327: the parity anchor's active `parity_job` binding resolves by role name.
            let mut sample = plain("job_bindings.resolve", json!({}), None);
            sample.input = Box::new(|_ctx: &Ctx| json!({"role": "parity_job"}));
            sample.deterministic = true;
            expecting(sample, 200)
        },
        // SPEC_V2 §6.7's authority matrix is tenant data. The read names one of the five
        // roles; the write stores the compiled default's value (`delivery` may already create
        // a card), so no later sample's effective authority changes.
        expecting(
            plain(
                "job_authorities.get",
                json!({"meta_role": "delivery"}),
                None,
            ),
            200,
        ),
        expecting(
            plain(
                "job_authorities.set",
                json!({"meta_role": "delivery", "action": "cards.create", "allowed": true}),
                None,
            ),
            200,
        ),
        {
            let mut sample = plain("job_releases.retire", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.org_release_id}));
            sample
        },
        // ── T20 U1 (#1130): the position graph ────────────────────────────────────────────
        // The writes and the two reads that require an id are sampled at the validation
        // boundary — the empty body is a 422 on both transports; `list` with no filters is the
        // one read every tenant can make.
        plain("positions.create", json!({}), None),
        plain("positions.update", json!({}), None),
        plain("positions.close", json!({}), None),
        plain("positions.get", json!({}), None),
        expecting(plain("positions.list", json!({}), None), 200),
        plain("positions.chart", json!({}), None),
        // ── T20 U2 (#1136): the seat authority and the computed escalation ───────────────
        // The four writes are sampled at the validation boundary; the four reads are the
        // tenant's own rows, so an empty filter lists them and needs no seed.
        plain("positions.chain", json!({}), None),
        plain("positions.escalate_for", json!({}), None),
        plain("positions.delegate", json!({}), None),
        plain("positions.revoke_delegation", json!({}), None),
        plain("authority.grant", json!({}), None),
        expecting(plain("authority.list", json!({}), None), 200),
        plain("authority.resolve", json!({}), None),
        plain("authority.revoke", json!({}), None),
        // ── T20 U3 (#1141): the RACI assignment surface ──────────────────────────────────
        // The two writes are sampled at the validation boundary — the empty body is a 422 on
        // both transports; the two reads take no filter and list the tenant's rows.
        plain("raci.assign", json!({}), None),
        plain("raci.revoke", json!({}), None),
        expecting(plain("raci.list", json!({}), None), 200),
        expecting(plain("raci.matrix", json!({}), None), 200),
        // ── T20 U4 (#1169): the collaboration layer ──────────────────────────────────────
        // The five writes are sampled at the validation boundary — an empty body is a 422 on
        // both transports. The two lists take no required filter, so they read the tenant's
        // own rows; the three queue reads require a seat id, so their empty body is the
        // validation refusal. Each new sample asserts its status (the 2026-11-09 rule).
        expecting(plain("collaboration.request", json!({}), None), 422),
        expecting(plain("collaboration.answer", json!({}), None), 422),
        {
            let mut sample = plain("collaboration.list", json!({}), None);
            sample.deterministic = true;
            expecting(sample, 200)
        },
        expecting(plain("messages.open_thread", json!({}), None), 422),
        expecting(plain("messages.post", json!({}), None), 422),
        {
            let mut sample = plain("messages.list", json!({}), None);
            sample.deterministic = true;
            expecting(sample, 200)
        },
        expecting(plain("messages.resolve", json!({}), None), 422),
        expecting(plain("queues.position", json!({}), None), 422),
        expecting(plain("queues.working_set", json!({}), None), 422),
        expecting(plain("queues.team", json!({}), None), 422),
        // ── conveyor#1821: the needs-review queue (W2V gap U3) ───────────────────────────
        // `request` and `dismiss` name a per-round fixture (a live run; an open item);
        // `inbox` and `remind` take no input. The inbox read is deterministic over the rows the
        // request sample has already opened; remind finds nothing due in a fresh database, so
        // both rounds answer `{"reminded": 0}`.
        expecting(prepared_field("review.request", "run_id", None), 200),
        {
            let mut sample = plain("review.inbox", json!({}), None);
            sample.deterministic = true;
            expecting(sample, 200)
        },
        expecting(
            Sample {
                name: "review.dismiss",
                input: Box::new(
                    |ctx: &Ctx| json!({"item_id": ctx.pop("review.dismiss"), "reason": "parity dismissal"}),
                ),
                if_match: None,
                prepare: true,
                deterministic: false,
                expect_status: None,
            },
            200,
        ),
        expecting(plain("review.remind", json!({}), None), 200),
        // ── T5: the kata on the spine (#77) ──────────────────────────────────────────────
        {
            let mut sample = plain("kata.open", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "job_binding_id": ctx.org_binding_id,
                    "signature": format!("parity-kata-{}", Uuid::now_v7()),
                    "title": "Parity kata",
                    "target_surface": "procedure",
                    "target_ref": "process:parity",
                    "target_tenant_id": ctx.tenant_id,
                    "instrument_version_id": ctx.pop("kata.open.instrument"),
                    "threshold": 0.05,
                })
            });
            // conveyor#975: the kata is its own tenant, so a caller acting in the coached
            // tenant is refused by name — the positive path is
            // crates/actions/tests/kata_tenant.rs::a_systemic_kata_opens_in_the_kata_tenant.
            expecting(sample, 409)
        },
        {
            let mut sample = plain("kata.get", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.pop("kata.get")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("kata.observe", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"kata_id": ctx.pop("kata.observe"), "observation": "the parity work"}),
            );
            expecting(sample, 200)
        },
        {
            let mut sample = plain("kata.analyse", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "kata_id": ctx.pop("kata.analyse"),
                    "problem_statement": "the parity problem, with data",
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("kata.hypothesise", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "kata_id": ctx.pop("kata.hypothesise"),
                    "prediction": "the held-out mean rises",
                    "instrument_version_id": ctx.pop("kata.instrument"),
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("kata.propose", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"kata_id": ctx.pop("kata.propose"), "candidate_ref": "process:parity:v2"}),
            );
            expecting(sample, 200)
        },
        {
            let mut sample = plain("kata.measure", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "kata_id": ctx.pop("kata.measure"),
                    "candidate_run_id": Uuid::now_v7(),
                    "baseline_run_id": Uuid::now_v7(),
                })
            });
            expecting(sample, 422)
        },
        {
            // P3's adoption gate: the sample names no approved gate, so both transports refuse
            // the call with the same `403 approval_required` before the kata is read. The
            // self-approval and human-decision halves have their own suite (`kata_adopt.rs`).
            let mut sample = plain("kata.adopt", json!({}), None);
            sample.input = Box::new(|_ctx: &Ctx| json!({"kata_id": Uuid::nil(), "note": "parity"}));
            expecting(sample, 403)
        },
        // ── T12 (#88): the last three Gets ───────────────────────────────────────────────
        {
            let mut sample = plain("kata.standardise", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "kata_id": ctx.pop("kata.standardise"),
                    "standard_ref": "process:parity:v2",
                    "description": "parity standardisation",
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("kata.sustain", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "kata_id": ctx.pop("kata.sustain"),
                    "monitoring": "the held-out eval each cadence cycle",
                    "regression_guard": "the eval regression reopens the kata",
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("kata.stretch", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "kata_id": ctx.pop("kata.stretch"),
                    "targets": ["delivery", "operations"],
                })
            });
            expecting(sample, 200)
        },
        // ── T8: organisational memory (#79) ──────────────────────────────────────────────
        // The proposal names the stable anchor card plus a fresh failed run each round: two
        // distinct referenced objects, and a statement unique to this execution.
        {
            let mut sample = plain("lessons.propose", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "statement": format!("parity lesson {}", Uuid::now_v7()),
                    "evidence": [
                        {"kind": "card", "id": ctx.anchor_card},
                        {"kind": "run", "id": ctx.pop("lessons.propose")},
                    ],
                })
            });
            expecting(sample, 201)
        },
        // A person (alice, admin) approves a lesson proposed by bob: promotion to a source draft.
        {
            let mut sample = plain("lessons.review", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "lesson_id": ctx.pop("lessons.review"),
                    "decision": "approve",
                    "note": "parity review",
                })
            });
            expecting(sample, 200)
        },
        // The explicit promotion of an already-reviewed lesson; idempotent on the promoted row.
        {
            let mut sample = plain("lessons.promote", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"lesson_id": ctx.pop("lessons.promote")}));
            expecting(sample, 200)
        },
        // ── T6: the development project (#80) ────────────────────────────────────────────
        {
            // A real charter: the implementer is the fixture's alice, and the title/lane carry
            // a fresh UUID so the derived project key cannot collide across the two rounds.
            let mut sample = plain("development_projects.charter", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "title": format!("Parity development {}", Uuid::now_v7().simple()),
                    "repo": "nonagenticai/conveyor",
                    "lane": format!("issue/parity-{}", Uuid::now_v7().simple()),
                    "implementer_id": ctx.alice_user,
                    "acceptance_command": "cargo test -p conveyor-actions --test development_project",
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = plain("development_projects.get", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"development_project_id": ctx.pop("development_projects.get")}),
            );
            expecting(sample, 200)
        },
        // The tenant's units, newest first; every filter is optional, so the sample passes a
        // bound only. A read, so nothing is prepared and the body is compared as served.
        plain("development_projects.list", json!({"limit": 10}), None),
        {
            // The first step has no predecessor, so this is a real write on both transports.
            let mut sample = plain("development_projects.record_step", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "development_project_id": ctx.pop("development_projects.record_step"),
                    "step": "branch",
                    "evidence": {"name": "issue/parity", "base": "main"},
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = plain("development_projects.review_gate", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"development_project_id": ctx.pop("development_projects.review_gate")}),
            );
            expecting(sample, 409)
        },
        {
            let mut sample = plain("development_projects.merge_gate", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"development_project_id": ctx.pop("development_projects.merge_gate")}),
            );
            expecting(sample, 409)
        },
        {
            let mut sample = plain("development_projects.deploy_gate", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"development_project_id": ctx.pop("development_projects.deploy_gate")}),
            );
            expecting(sample, 409)
        },
        {
            let mut sample = plain("development_projects.close", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"development_project_id": ctx.pop("development_projects.close")}),
            );
            expecting(sample, 409)
        },
        {
            // The project's own attempt to change the gates that judge it: the refusal is the
            // feature, and it is the same body over both transports.
            let mut sample = plain(
                "development_projects.change_judging_surface",
                json!({}),
                None,
            );
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "development_project_id": ctx.pop("development_projects.change_judging_surface"),
                    "surface": "gate_set",
                    "change": {"value": "parity"},
                })
            });
            expecting(sample, 403)
        },
        {
            let mut sample = plain("development_projects.rollback", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "development_project_id": ctx.pop("development_projects.rollback"),
                    "deployed_digest": "sha256:parity-deployed",
                    "restored_digest": "sha256:parity-restored",
                    "migration_generation": 70,
                    "health_status": 200,
                    "evidence": ["parity rollback evidence"],
                })
            });
            expecting(sample, 409)
        },
        // ── the dev.* composition family (#1420) ────────────────────────────────────────
        // Each composes a development_projects path under §10.4's names. The empty body is the
        // deterministic validation boundary (422) on both transports; the composition itself is
        // covered by `crates/actions/tests/dev_family.rs`.
        expecting(plain("dev.open", json!({}), None), 422),
        expecting(plain("dev.gate_set_get", json!({}), None), 422),
        expecting(plain("dev.gate_set_set", json!({}), None), 422),
        expecting(plain("dev.implement", json!({}), None), 422),
        expecting(plain("dev.verify", json!({}), None), 422),
        expecting(plain("dev.merge", json!({}), None), 422),
        expecting(plain("dev.release", json!({}), None), 422),
        expecting(plain("dev.rollback", json!({}), None), 422),
        plain("departments.create", json!({"name": "engineering"}), None),
        plain("audit.list", json!({"limit": 10}), None),
        plain(
            "jobs.get",
            json!({"id": "00000000-0000-0000-0000-000000000000"}),
            None,
        ),
        plain("jobs.list", json!({"limit": 10}), None),
        {
            let mut sample = plain("jobs.retry", json!({}), None);
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.job.lock().expect("job cell").expect("prepared job")}),
            );
            sample.prepare = true;
            sample
        },
        plain("schedules.list", json!({}), None),
        plain(
            "schedules.upsert",
            json!({"kind": "event.prune", "cron": "20 3 * * *", "enabled": true}),
            None,
        ),
        plain("events.list", json!({"limit": 10}), None),
        plain("licences.get", json!({}), None),
        // ── #842: the tenant's feedback about the platform ─────────────────────────────────
        plain(
            "feedback.create",
            json!({"kind": "bug", "title": "parity feedback", "body": "the parity body",
                   "route": "/parity"}),
            None,
        ),
        plain("feedback.list", json!({}), None),
        plain("fixtures.echo", json!({"message": "hello"}), None),
        plain("fixtures.slow", json!({"delay_ms": 600}), None),
        plain("fixtures.fail", json!({"status": 422}), None),
        plain("fixtures.timeout", json!({}), None),
        // ── S05a/S05b's board surface ───────────────────────────────────────────────────
        plain(
            "projects.create",
            json!({"title": format!("Parity {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
            None,
        ),
        read_of("projects.get", "project_id"),
        // S06c: create-or-return the project's live execution run. It gets its OWN project
        // per round: the runs.* samples seed card-less runs in `ctx.project_id`, and the
        // partial unique index rightly refuses a second live execution in the same project.
        Sample {
            name: "projects.execute",
            input: Box::new(|ctx: &Ctx| json!({ "project_id": ctx.pop("projects.execute") })),
            if_match: None,
            prepare: true,
            deterministic: false,
            expect_status: None,
        },
        on_prepared("projects.close", None),
        // U4's closure request: a random project id is a uniform 404 on both transports, which
        // is what the parity sweep compares. The real request path has its own suite
        // (`programme_close`).
        expecting(
            plain(
                "projects.close_request",
                json!({
                    "id": Uuid::now_v7(),
                    "closure": "A parity closure request.",
                    "delegation_ref": Uuid::now_v7(),
                }),
                None,
            ),
            404,
        ),
        {
            // #511's rework path: an existing project gains a charter and its gate. `prepare`
            // gives each round its own project, so the 201 is a real write, not a replay.
            let mut sample = plain("projects.charter", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "project_id": ctx.pop("projects.charter"),
                    "charter": "The parity sample charters an existing project.",
                })
            });
            expecting(sample, 201)
        },
        {
            // A closed project with the retrospective's `rework` verdict; a fresh row per round
            // keeps the reopen a real transition rather than a replayed refusal.
            let mut sample = plain("projects.reopen", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("projects.reopen"),
                    "reason": "the retrospective found the delivery must be redone",
                    "decision_ref": "PARITY-REWORK-1",
                    "cost": "the measured cost of the parity rework",
                    "scope": "the parity rework project",
                })
            });
            expecting(sample, 200)
        },
        // #508's write-path actions: each sample is a deterministic refusal (no such row), so
        // the two transports must answer the same thing without any seeded state.
        expecting(
            plain("projects.activate", json!({"id": Uuid::nil()}), None),
            404,
        ),
        expecting(
            plain("projects.pause", json!({"id": Uuid::nil()}), None),
            404,
        ),
        expecting(
            plain("projects.archive", json!({"id": Uuid::nil()}), None),
            404,
        ),
        expecting(
            plain(
                "projects.programme_meta",
                json!({"id": Uuid::nil(), "meta": {"tranche": 1}}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "projects.baseline",
                json!({"project_id": Uuid::nil(), "wbs": []}),
                None,
            ),
            409,
        ),
        expecting(
            plain(
                "tranches.authorise",
                json!({"review_id": Uuid::nil()}),
                None,
            ),
            404,
        ),
        Sample {
            // A fresh project at version 1; the sample edits its own row, so the two transports
            // compare one edit and one replay.
            name: "projects.update",
            input: Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("projects.update"), "name": "Parity project (edited)"}),
            ),
            if_match: Some("\"1\""),
            prepare: true,
            deterministic: false,
            expect_status: Some(200),
        },
        // The publish action's refusal without a configured repository is still one contract on
        // both transports; the configured path is covered by `publish_job` and the live proof.
        expecting(
            plain("publish.start", json!({"repository_id": Uuid::nil()}), None),
            404,
        ),
        expecting(
            plain(
                "publish.status",
                json!({"repository_id": Uuid::nil()}),
                None,
            ),
            200,
        ),
        read_of("boards.get", "board_id"),
        plain(
            "boards.set_member",
            json!({"board_id": ctx.board_id, "user_id": alice, "role": "admin"}),
            None,
        ),
        plain(
            "lists.create",
            json!({
                "board_id": ctx.board_id,
                "name": format!("Parity lane {}", Uuid::now_v7().simple()),
                "kind": "active",
            }),
            None,
        ),
        on_prepared("lists.update", Some("\"1\"")),
        {
            let mut sample = on_prepared("lists.move", Some("\"1\""));
            let after = ctx.lane("intake");
            sample.input =
                Box::new(move |ctx: &Ctx| json!({"id": ctx.pop("lists.move"), "after_id": after}));
            sample
        },
        plain(
            "cards.create",
            json!({
                "board_id": ctx.board_id,
                "list_id": ctx.lane("active"),
                "name": format!("Parity card {}", Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
        ),
        read_of("cards.get", "anchor_card"),
        // The anchor card carries no work-package spec in this fixture, so both transports must
        // answer the same 404.
        expecting(
            plain(
                "cards.spec_get",
                json!({"card_id": ctx.anchor_card.clone()}),
                None,
            ),
            404,
        ),
        // A blank story clause is refused before the spec is read or written, so both transports
        // answer the same 422 and no spec row is created.
        expecting(
            plain(
                "cards.spec_put",
                json!({
                    "card_id": ctx.anchor_card.clone(),
                    "story_persona": "",
                    "story_action": "the spec is written",
                    "story_benefit": "the transports agree",
                    "feature": "Feature: parity\n\n  @verify=P1\n  Scenario: it works\n    Given a card\n    When the spec is put\n    Then the spec is returned\n",
                    "dor": {
                        "independent": {"met": true, "evidence": "the parity fixture"},
                        "negotiable": {"met": true, "evidence": "the body is fixed"},
                        "valuable": {"met": true, "evidence": "transport parity"},
                        "estimable": {"met": true, "evidence": "one sample"},
                        "small": {"met": true, "evidence": "one action"},
                        "testable": {"met": true, "evidence": "the sweep"}
                    }
                }),
                None,
            ),
            422,
        ),
        // The done lane, not the board: the round's created card lives in `active`, and a page
        // that includes it would compare two server-generated ids across the transports.
        plain(
            "cards.list",
            json!({"board_id": ctx.board_id, "list_id": ctx.lane("done"), "limit": 10}),
            None,
        ),
        {
            let mut sample = on_prepared("cards.move", Some("\"1\""));
            let to = ctx.lane("waiting");
            sample.input =
                Box::new(move |ctx: &Ctx| json!({"id": ctx.pop("cards.move"), "list_id": to}));
            sample
        },
        on_prepared("cards.update", Some("\"1\"")),
        {
            // S21 step 9: the handoff binds a fresh card to the active org binding, records
            // its note and starts the bound run — one execution per round, replayed by the
            // other transport under the same key.
            let binding = ctx.org_binding_id;
            let mut sample = on_prepared("cards.assign", Some("\"1\""));
            sample.input = Box::new(move |ctx: &Ctx| {
                json!({
                    "card_id": ctx.pop("cards.assign"),
                    "job_binding_id": binding,
                    "note": "the parity handoff",
                    "acceptance": ["the receiver can tell what done means"],
                    "artifact_ids": [ctx.pop("cards.assign.artifact")],
                })
            });
            expecting(sample, 201)
        },
        on_prepared("cards.archive", Some("\"1\"")),
        on_prepared("cards.unarchive", Some("\"1\"")),
        on_prepared("cards.duplicate", None),
        {
            // #295: one claim with its provenance and verdict, over both transports.
            let mut sample = on_prepared("cards.ledger_append", None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "card_id": ctx.pop("cards.ledger_append"),
                    "kind": "claim",
                    "body": "the hero image sits above the fold",
                    "source": {"list": "research", "node": "n-1", "execution_id": "e-1"},
                    "verdict": {"score": 0.9, "accepted": true, "reason": "observed"}
                })
            });
            sample
        },
        {
            let mut sample = on_prepared("cards.ledger_list", None);
            sample.input =
                Box::new(|ctx: &Ctx| json!({"card_id": ctx.pop("cards.ledger_list"), "limit": 10}));
            sample
        },
        {
            let mut sample = on_prepared("cards.comment", None);
            sample.input =
                Box::new(|ctx: &Ctx| json!({"id": ctx.pop("cards.comment"), "body": "hello"}));
            sample
        },
        {
            let mut sample = on_prepared("comments.update", Some("\"1\""));
            sample.input =
                Box::new(|ctx: &Ctx| json!({"id": ctx.pop("comments.update"), "body": "edited"}));
            sample
        },
        on_prepared("comments.delete", Some("\"1\"")),
        {
            let mut sample = plain("task_lists.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"card_id": ctx.pop("task_lists.create.card"), "name": "Checklist"}),
            );
            sample
        },
        {
            let mut sample = on_prepared("task_lists.update", Some("\"1\""));
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("task_lists.update"), "name": "Renamed"}),
            );
            sample
        },
        on_prepared("task_lists.delete", Some("\"1\"")),
        {
            let mut sample = plain("tasks.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"task_list_id": ctx.pop("tasks.create.list"), "name": "Item"}),
            );
            sample
        },
        {
            let mut sample = on_prepared("tasks.update", Some("\"1\""));
            sample.input =
                Box::new(|ctx: &Ctx| json!({"id": ctx.pop("tasks.update"), "done": true}));
            sample
        },
        {
            let mut sample = on_prepared("tasks.move", Some("\"1\""));
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("tasks.move"), "task_list_id": ctx.pop("tasks.move.list")}),
            );
            sample
        },
        on_prepared("tasks.delete", Some("\"1\"")),
        {
            // The name is unique per (board, name), so it must be minted per ROUND: a fixed
            // value makes round B a 409 compared against the same 409.
            let mut sample = plain("custom_fields.create", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "board_id": ctx.board_id,
                    "name": format!("Parity field {}", Uuid::now_v7().simple()),
                    "kind": "text",
                })
            });
            sample
        },
        {
            let mut sample = on_prepared("custom_fields.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("custom_fields.update"),
                    "name": format!("Renamed {}", Uuid::now_v7().simple()),
                })
            });
            sample
        },
        on_prepared("custom_fields.delete", Some("\"1\"")),
        {
            let mut sample = plain("custom_fields.set_value", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "card_id": ctx.pop("custom_fields.set_value.card"),
                    "custom_field_id": ctx.pop("custom_fields.set_value.field"),
                    "content": "value",
                })
            });
            sample
        },
        {
            let mut sample = plain("custom_fields.clear_value", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "card_id": ctx.pop("custom_fields.clear_value.card"),
                    "custom_field_id": ctx.pop("custom_fields.clear_value.field"),
                })
            });
            sample
        },
        {
            let mut sample = plain("labels.create", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "board_id": ctx.board_id,
                    "name": format!("Parity label {}", Uuid::now_v7().simple()),
                    "color": "red",
                })
            });
            sample
        },
        {
            let mut sample = on_prepared("labels.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("labels.update"),
                    "name": format!("Renamed {}", Uuid::now_v7().simple()),
                })
            });
            sample
        },
        on_prepared("labels.delete", Some("\"1\"")),
        {
            let mut sample = on_prepared("cards.add_label", Some("\"1\""));
            sample.input = Box::new(
                |ctx: &Ctx| json!({"card_id": ctx.pop("cards.add_label.card"), "label_id": ctx.pop("cards.add_label.label")}),
            );
            sample
        },
        {
            let mut sample = on_prepared("cards.remove_label", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "card_id": ctx.pop("cards.remove_label.card"),
                    "label_id": ctx.pop("cards.remove_label.label"),
                })
            });
            sample
        },
        // ── S05c's webhooks ─────────────────────────────────────────────────────────────
        plain(
            "webhooks.create",
            json!({
                "board_id": ctx.board_id,
                "url": format!("{}/echo", ctx.stub()),
                "events": ["card.moved"],
            }),
            None,
        ),
        {
            let mut sample = on_prepared("webhooks.update", Some("\"1\""));
            sample.input =
                Box::new(|ctx: &Ctx| json!({"id": ctx.pop("webhooks.update"), "active": false}));
            sample
        },
        on_prepared("webhooks.delete", Some("\"1\"")),
        on_prepared("webhooks.test", None),
        // ── S06's control plane ─────────────────────────────────────────────────────────
        {
            // The precondition is the prepared card's version (`cards.update` carries its
            // version the same way: `If-Match` over HTTP, `_version` over MCP).
            let mut sample = plain("cards.claim", json!({}), Some("\"1\""));
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"card_id": ctx.pop("cards.claim")}));
            sample
        },
        {
            // Fenced by the claim fence the prepared claim holds, never by the version.
            let mut sample = plain("cards.renew", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"card_id": ctx.pop("cards.renew"), "claim_fence": 1}));
            sample
        },
        {
            let mut sample = plain("cards.release", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"card_id": ctx.pop("cards.release"), "claim_fence": 1}),
            );
            sample
        },
        {
            let mut sample = plain("runs.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"card_id": ctx.pop("runs.create")}));
            sample
        },
        {
            let mut sample = plain("runs.start", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.pop("runs.start")}));
            sample
        },
        {
            let mut sample = plain("runs.finish", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"id": ctx.pop("runs.finish"), "outcome": "succeeded"}));
            sample
        },
        {
            let mut sample = plain("runs.cancel", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"id": ctx.pop("runs.cancel"), "reason": "parity"}));
            sample
        },
        {
            // #1259 P3: a nudge to a live run is stored pending; the executor injects it at the
            // next step or tool boundary. The prepare seeds a fresh `running` run per round.
            let mut sample = plain("runs.nudge", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"run_id": ctx.pop("runs.nudge"), "message": "parity nudge"}),
            );
            expecting(sample, 200)
        },
        plain("runs.list", json!({"limit": 10}), None),
        {
            let mut sample = plain("runs.get", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.pop("runs.get")}));
            sample
        },
        {
            let mut sample = plain("runs.ancestors", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.pop("runs.ancestors")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("runs.checkpoints_get", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"run_id": ctx.pop("runs.checkpoints_get")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("runs.checkpoints_edit", json!({}), Some("\"1\""));
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                let run = ctx.pop("runs.checkpoints_edit");
                let checkpoint = ctx.pop("runs.checkpoints_edit");
                json!({
                    "run_id": run,
                    "checkpoint_id": checkpoint,
                    "fields": {"output": {"edited": true}},
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("runs.restart_plan", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.pop("runs.restart_plan")}));
            expecting(sample, 200)
        },
        // #1259 P2: the tenant's presence read takes no input; it reports the live runs both
        // transports see. Two executions are compared through the round's idempotency replay.
        expecting(plain("presence.list", json!({}), None), 200),
        {
            // A single-approver gate per round: the first approve resolves it.
            let mut sample = plain("approvals.decide", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "approval_id": ctx.pop("approvals.decide"),
                    "decision": "approve",
                    "note": "parity",
                })
            });
            sample
        },
        {
            // S06b's escalation: a question posed on a card, inserted by an authenticated
            // principal (never a body field).
            let mut sample = plain("approvals.request", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "card_id": ctx.pop("approvals.request"),
                    "gate": "review",
                    "kind": "escalation",
                    "description": "parity question",
                })
            });
            sample
        },
        {
            // Escalating a pending run gate opens a linked escalation approval and leaves the
            // source pending; each round prepares its own pending gate.
            let mut sample = plain("approvals.escalate", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "approval_id": ctx.pop("approvals.escalate"),
                    "reason": "parity escalation",
                })
            });
            expecting(sample, 200)
        },
        plain("approvals.list", json!({"limit": 10}), None),
        // ── #282: the tenant's approval policy ───────────────────────────────────────────
        // The list is whatever the round has written so far, so it is read before the `set`
        // below and compared for agreement between transports rather than for contents.
        plain("approval_policies.list", json!({}), None),
        plain(
            "approval_policies.get",
            json!({"action": "ops.k8s_restart"}),
            None,
        ),
        // Writing the STRICT default is the one `set` that cannot affect any other sample: it
        // is what a tenant with no row already gets, so the round stays idempotent.
        plain(
            "approval_policies.set",
            json!({"action": "ops.k8s_restart", "approval": "required", "self_approval": "forbidden"}),
            None,
        ),
        // ── S06's comms surface ─────────────────────────────────────────────────────────
        {
            // Two recipients, so the response carries one delivery id per person. A fresh
            // message id each round means no unique key (`message, channel, recipient`) ever
            // collides, and the fan-out is a real write in both rounds.
            let mut sample = plain("messages.send", json!({}), None);
            sample.input = Box::new(move |ctx: &Ctx| {
                json!({
                    "recipients": [ctx.alice_user.to_string(), ctx.bob_user.to_string()],
                    "channel_kind": "web",
                    "body": "parity send",
                })
            });
            sample
        },
        // The caller's OWN inbox: the seeded rows addressed to bob must never appear here.
        plain("notifications.list", json!({"limit": 10}), None),
        plain(
            "notifications.update",
            json!({"channel_kind": "web", "enabled": false}),
            None,
        ),
        {
            // A per-round `route_key`: the upsert is idempotent on (tenant, kind, key), so a
            // fixed key would make round B a silent re-bind of round A's row.
            let mut sample = plain("channels.bind", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "tenant_id": ctx.tenant_id,
                    "channel_kind": "web",
                    "route_key": format!("parity-{}", Uuid::now_v7().simple()),
                    "config": {},
                })
            });
            sample
        },
        {
            let mut sample = plain("channels.unbind", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "tenant_id": ctx.tenant_id,
                    "channel_kind": "web",
                    "route_key": format!("parity-{}", ctx.pop_id("channels.unbind")),
                })
            });
            sample
        },
        // S06d: the connector catalogue, bindings and grant matrix.
        plain("channels.kinds", json!({}), None),
        plain("channels.list", json!({}), None),
        plain("channels.policy_get", json!({}), None),
        plain(
            "channels.policy_set",
            json!({"channel_kind": "telegram", "entries": []}),
            None,
        ),
        plain(
            "channels.policy_reset",
            json!({"channel_kind": "telegram"}),
            None,
        ),
        prepared_field("channels.get", "binding_id", None),
        prepared_field("channels.test", "binding_id", None),
        // The prepared binding is a `web` route; webhook repair only applies to Telegram and
        // answers 422 on both transports.
        expecting(
            prepared_field("channels.webhook_repair", "binding_id", None),
            422,
        ),
        // ── S07's governance surface ─────────────────────────────────────────────────────
        {
            // The key is derived from the title and unique per (tenant, kind), so it is minted
            // per ROUND: a fixed title makes round B a derived-key collision, not a create.
            let mut sample = plain("requirements.create", json!({}), None);
            sample.input = Box::new(
                |_: &Ctx| json!({"title": format!("Parity requirement {}", Uuid::now_v7().simple())}),
            );
            sample
        },
        on_prepared("requirements.get", None),
        {
            let mut sample = on_prepared("requirements.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("requirements.update"),
                    "body": "the body the parity edit wrote",
                })
            });
            sample
        },
        {
            // No `If-Match`: a transition is status-guarded, and `draft -> in_review` is the
            // legal first move.
            let mut sample = on_prepared("requirements.transition", None);
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("requirements.transition"), "to": "in_review"}),
            );
            sample
        },
        plain("requirements.list", json!({"limit": 10}), None),
        {
            // Revision 2 is written by the prepare, so `{from: 1, to: 2}` is a real diff.
            let mut sample = on_prepared("requirements.compare", None);
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("requirements.compare"), "from": 1, "to": 2}),
            );
            sample
        },
        {
            let mut sample = plain("principles.create", json!({}), None);
            sample.input = Box::new(
                |_: &Ctx| json!({"title": format!("Parity principle {}", Uuid::now_v7().simple())}),
            );
            sample
        },
        on_prepared("principles.get", None),
        {
            let mut sample = on_prepared("principles.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("principles.update"),
                    "body": "the body the parity edit wrote",
                })
            });
            sample
        },
        {
            let mut sample = on_prepared("principles.transition", None);
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("principles.transition"), "to": "in_review"}),
            );
            sample
        },
        plain("principles.list", json!({"limit": 10}), None),
        plain("principles.list_conflicts", json!({"limit": 10}), None),
        {
            // A dismissal is final, so each round prepares a fresh verdict (two fresh
            // principles and the store's conflict row).
            let mut sample = on_prepared("principles.dismiss_conflict", None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("principles.dismiss_conflict"),
                    "reason": "the pair is intentional",
                })
            });
            sample
        },
        {
            let mut sample = plain("decisions.create", json!({}), None);
            sample.input = Box::new(
                |_: &Ctx| json!({"title": format!("Parity decision {}", Uuid::now_v7().simple())}),
            );
            sample
        },
        on_prepared("decisions.get", None),
        {
            let mut sample = on_prepared("decisions.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("decisions.update"),
                    "body": "the body the parity edit wrote",
                })
            });
            sample
        },
        {
            let mut sample = on_prepared("decisions.transition", None);
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("decisions.transition"), "to": "in_review"}),
            );
            sample
        },
        plain("decisions.list", json!({"limit": 10}), None),
        // ── the generic governed-asset family (SPEC_V2 §8.3/§10.4) ──────────────────────
        {
            // `kind` is this family's input; the title is minted per round because the derived
            // key is unique per (tenant, kind).
            let mut sample = plain("governed_assets.compose", json!({}), None);
            sample.input = Box::new(|_: &Ctx| {
                json!({
                    "kind": "mandate",
                    "title": format!("Parity mandate {}", Uuid::now_v7().simple()),
                    "body": "the programme mandate parity wrote",
                    "meta": {"drivers": ["parity"]},
                })
            });
            expecting(sample, 201)
        },
        expecting(on_prepared("governed_assets.get", None), 200),
        expecting(
            plain(
                "governed_assets.list",
                json!({"kind": "mandate", "limit": 10}),
                None,
            ),
            200,
        ),
        expecting(on_prepared("governed_assets.submit", None), 200),
        expecting(on_prepared("governed_assets.approve", None), 200),
        // The plan↔profile binding: the empty body is the deterministic schema boundary.
        expecting(plain("governed_assets.bind_benefit", json!({}), None), 422),
        expecting(
            plain("governed_assets.unbind_benefit", json!({}), None),
            422,
        ),
        // Deterministic: the tenant's seeded card-type catalogue, read whole.
        plain("card_types.list", json!({}), None),
        plain(
            "catalogues.list",
            json!({"kind": "phase", "limit": 10}),
            None,
        ),
        plain("catalogues.import", json!({"dry_run": true}), None),
        // A read over every arm: deterministic, so HTTP and MCP execute it independently and
        // must agree on the ranked page.
        plain("search.query", json!({"q": "parity", "limit": 10}), None),
        {
            // The edge's source is a governed asset prepared in this round; the anchor card
            // is the other end, and a fresh source means the edge is never a duplicate.
            let mut sample = plain("trace_links.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "from_type": "governed_asset",
                    "from_id": ctx.pop("trace_links.create"),
                    "to_type": "card",
                    "to_id": ctx.anchor_card,
                })
            });
            sample
        },
        // A prepared edge per round: the id is the whole precondition (`trace_link` is
        // immutable and carries no version).
        on_prepared("trace_links.delete", None),
        plain("trace_links.list", json!({"to_id": ctx.anchor_card}), None),
        {
            // A requirement root: the prepared asset and its (empty) downward chain.
            let mut sample = plain("trace_links.view", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"requirement_id": ctx.pop("trace_links.view")}));
            expecting(sample, 200)
        },
        {
            // Idempotent on `(tenant, external_ref)`, so the ref is minted per ROUND.
            let mut sample = plain("project_requests.create", json!({}), None);
            sample.input = Box::new(|_: &Ctx| {
                json!({
                    "external_ref": format!("parity-{}", Uuid::now_v7().simple()),
                    "external_origin": "control-plane",
                    "payload": {"title": "Parity intake"},
                })
            });
            sample
        },
        on_prepared("project_requests.get", None),
        {
            let mut sample = on_prepared("project_requests.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("project_requests.update"),
                    "external_origin": "board-application",
                })
            });
            sample
        },
        plain("project_requests.list", json!({"limit": 10}), None),
        on_prepared("project_requests.approve", None),
        {
            let mut sample = on_prepared("project_requests.reject", None);
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("project_requests.reject"), "reason": "parity"}),
            );
            sample
        },
        {
            // The request is prepared `approved` (create + approve through the store); the
            // catalogue's `standard` board template and `delivery` project type are seeded by
            // the fixture's `seed::catalogue`, so the promotion builds a real board.
            let mut sample = on_prepared("project_requests.promote", None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("project_requests.promote"),
                    "project_type_code": "delivery",
                    "board_template_code": "standard",
                })
            });
            sample
        },
        {
            // A fresh governed-asset revision per round: `quality.score` names a revision, not
            // an asset, and the job's dedupe key is `revision:<id>`.
            let mut sample = on_prepared("quality.score", None);
            sample.input = Box::new(|ctx: &Ctx| json!({"revision_id": ctx.pop("quality.score")}));
            sample
        },
        // ── S08 Part A's portfolio surface ───────────────────────────────────────────────
        {
            // `programme.name` is unique per tenant, so it is minted per ROUND.
            let mut sample = plain("programmes.create", json!({}), None);
            sample.input = Box::new(
                |_: &Ctx| json!({"name": format!("Parity programme {}", Uuid::now_v7().simple())}),
            );
            sample
        },
        on_prepared("programmes.get", None),
        {
            let mut sample = on_prepared("programmes.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("programmes.update"),
                    "name": format!("Renamed {}", Uuid::now_v7().simple()),
                })
            });
            sample
        },
        plain("programmes.list", json!({"limit": 10}), None),
        // #1592's stream family: the empty body is the deterministic schema boundary.
        expecting(plain("programmes.project_assign", json!({}), None), 422),
        expecting(plain("programmes.project_unassign", json!({}), None), 422),
        expecting(plain("programmes.stream_create", json!({}), None), 422),
        expecting(plain("programmes.stream_list", json!({}), None), 422),
        expecting(plain("programmes.stream_matrix", json!({}), None), 422),
        expecting(plain("programmes.stream_retire", json!({}), None), 422),
        {
            // The refresh applies the image's seed. The MCP half replays the HTTP half's
            // recorded outcome under the same idempotency key, so the transports compare the
            // same application (a re-execution would report `skipped` where the other ran).
            expecting(plain("programmes.refresh", json!({}), None), 200)
        },
        {
            let mut sample = plain("programmes.baseline", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"programme_id": ctx.pop("programmes.baseline"), "kind": "management"}),
            );
            expecting(sample, 201)
        },
        {
            let mut sample = plain("programmes.baselines_list", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"programme_id": ctx.pop("programmes.baselines_list")}));
            expecting(sample, 200)
        },
        {
            // The baseline is seeded with the SECOND member as its taker, so the caller's
            // approval is the distinct-approver path rather than a `self_approval` refusal.
            let mut sample = plain("programmes.baseline_approve", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"baseline_id": ctx.pop("programmes.baseline_approve")}),
            );
            expecting(sample, 200)
        },
        {
            let mut sample = plain("stakeholders.create", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "project_id": ctx.project_id,
                    "name": format!("Parity stakeholder {}", Uuid::now_v7().simple()),
                    "email": "parity@dev.invalid",
                    "role": "sponsor",
                })
            });
            sample
        },
        on_prepared("stakeholders.get", None),
        {
            let mut sample = on_prepared("stakeholders.update", Some("\"1\""));
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("stakeholders.update"), "role": "owner"}),
            );
            sample
        },
        on_prepared("stakeholders.delete", Some("\"1\"")),
        plain("stakeholders.list", json!({"limit": 10}), None),
        // ── S08 Part B's model surface ───────────────────────────────────────────────────
        {
            // The title is minted per CALL: the create is not idempotent, and a fixed title
            // would make round B a second model with the same name. `archimate`/`3.2` is a
            // curated profile — an unknown pair is a 422, never a default.
            let mut sample = plain("models.create", json!({}), None);
            sample.input = Box::new(|_: &Ctx| {
                json!({
                    "title": format!("Parity model {}", Uuid::now_v7().simple()),
                    "language": "archimate",
                    "language_version": "3.2",
                })
            });
            sample
        },
        // A read of the graph built once before the loop: identical bodies in both rounds,
        // so each transport executes it independently.
        plain("models.get", json!({"id": ctx.model_id}), None),
        {
            let mut sample = on_prepared("models.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("models.update"),
                    "description": "the description the parity edit wrote",
                })
            });
            sample
        },
        on_prepared("models.delete", Some("\"1\"")),
        plain("models.list", json!({"limit": 10}), None),
        on_prepared("models.publish", Some("\"1\"")),
        plain(
            "models.compare",
            json!({
                "model_id": ctx.model_id,
                "from_revision_id": ctx.revision_ids[0],
                "to_revision_id": ctx.revision_ids[1],
            }),
            None,
        ),
        on_prepared("models.validate", None),
        {
            // The kind is judged against the model's profile, so `application_component`
            // (ArchiMate 3.2) is a value the stable model accepts.
            let mut sample = plain("model_elements.create", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "model_id": ctx.model_id,
                    "kind": "application_component",
                    "name": format!("Parity element {}", Uuid::now_v7().simple()),
                })
            });
            sample
        },
        {
            let mut sample = on_prepared("model_elements.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("model_elements.update"),
                    "name": format!("Renamed element {}", Uuid::now_v7().simple()),
                })
            });
            sample
        },
        on_prepared("model_elements.delete", Some("\"1\"")),
        plain(
            "model_elements.list",
            json!({"model_id": ctx.model_id, "limit": 10}),
            None,
        ),
        {
            let mut sample = plain("model_relationships.create", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "model_id": ctx.model_id,
                    "kind": "serving",
                    "source_id": ctx.element_ids[0],
                    "target_id": ctx.element_ids[1],
                })
            });
            sample
        },
        {
            let mut sample = on_prepared("model_relationships.update", Some("\"1\""));
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("model_relationships.update"), "meta": {"edited": true}}),
            );
            sample
        },
        on_prepared("model_relationships.delete", Some("\"1\"")),
        plain(
            "model_relationships.list",
            json!({"model_id": ctx.model_id, "limit": 10}),
            None,
        ),
        {
            let mut sample = plain("model_views.create", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "model_id": ctx.model_id,
                    "kind": "archimate_view",
                    "name": format!("Parity view {}", Uuid::now_v7().simple()),
                })
            });
            sample
        },
        plain("model_views.get", json!({"id": ctx.view_id}), None),
        {
            let mut sample = on_prepared("model_views.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("model_views.update"),
                    "name": format!("Renamed view {}", Uuid::now_v7().simple()),
                })
            });
            sample
        },
        on_prepared("model_views.delete", Some("\"1\"")),
        plain(
            "model_views.list",
            json!({"model_id": ctx.model_id, "limit": 10}),
            None,
        ),
        {
            // `generate` names `view_id`, not `id`, and takes `If-Match` like an update: it
            // replaces the view's objects, so the committed precondition is the view's.
            let mut sample = plain("model_views.generate", json!({}), Some("\"1\""));
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"view_id": ctx.pop("model_views.generate")}));
            sample
        },
        {
            let mut sample = plain("view_objects.create", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "view_id": ctx.view_id,
                    "element_id": ctx.element_ids[0],
                    "bounds": {"x": 30, "y": 40, "w": 120, "h": 60},
                    "position": 2.0,
                })
            });
            sample
        },
        {
            let mut sample = on_prepared("view_objects.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("view_objects.update"),
                    "bounds": {"x": 50, "y": 60, "w": 200, "h": 100},
                })
            });
            sample
        },
        on_prepared("view_objects.delete", Some("\"1\"")),
        {
            let mut sample = plain("view_connections.create", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "view_id": ctx.view_id,
                    "source_object_id": ctx.object_ids[0],
                    "target_object_id": ctx.object_ids[1],
                    "bendpoints": [{"x": 70, "y": 80}],
                })
            });
            sample
        },
        {
            let mut sample = on_prepared("view_connections.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("view_connections.update"),
                    "bendpoints": [{"x": 90, "y": 100}],
                })
            });
            sample
        },
        on_prepared("view_connections.delete", Some("\"1\"")),
        // The four architecture tools and the family lists are pure reads of the stable
        // graph: deterministic, so HTTP and MCP execute them independently.
        plain(
            "models.traceability",
            json!({"model_id": ctx.model_id}),
            None,
        ),
        plain("models.gaps", json!({"model_id": ctx.model_id}), None),
        plain(
            "models.impact",
            json!({"model_id": ctx.model_id, "element_id": ctx.element_ids[0]}),
            None,
        ),
        plain(
            "models.completeness",
            json!({"model_id": ctx.model_id}),
            None,
        ),
        // The three exchange actions (S08 Part B2). `render` and `export_xmi` are pure reads of
        // the stable model, like the four tools above. `import_xmi` creates a model, so it runs
        // through the idempotency replay path: the second transport replays the first one's
        // response rather than creating a second model.
        plain(
            "models.render",
            json!({"model_id": ctx.model_id, "format": "svg"}),
            None,
        ),
        plain("models.export_xmi", json!({"model_id": ctx.model_id}), None),
        {
            let mut sample = plain("models.import_xmi", json!({}), None);
            sample.input = Box::new(|_: &Ctx| json!({"xml": IMPORTED_XMI}));
            sample
        },
        // ── S09 Part B: repositories and the external displays ─────────────────────────────
        {
            // `(tenant, url)` is unique: each round starts without the row.
            let mut sample = plain(
                "repositories.create",
                json!({"url": "https://example.test/parity.git"}),
                None,
            );
            sample.prepare = true;
            sample
        },
        on_prepared("repositories.get", None),
        Sample {
            // A fresh repository at version 1; the edit and its replay compare one change.
            name: "repositories.update",
            input: Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("repositories.update"), "default_branch": "trunk"}),
            ),
            if_match: Some("\"1\""),
            prepare: true,
            deterministic: false,
            expect_status: Some(200),
        },
        plain("repositories.list", json!({}), None),
        on_prepared("repositories.delete", Some("\"1\"")),
        {
            let mut sample = on_prepared("repositories.link", None);
            sample.input = Box::new(
                |ctx: &Ctx| json!({"project_id": ctx.project_id, "repository_id": ctx.pop("repositories.link")}),
            );
            sample
        },
        {
            let mut sample = on_prepared("repositories.unlink", None);
            sample.input = Box::new(
                |ctx: &Ctx| json!({"project_id": ctx.project_id, "repository_id": ctx.pop("repositories.unlink")}),
            );
            sample
        },
        // The external displays resolve their base from `CONVEYOR_EXTERNAL_<SERVICE>_URL`, which the harness
        // points at the stub; the answer is the same small document on both transports.
        plain("workers.list", json!({}), None),
        plain("workers.leases", json!({}), None),
        plain("providers.list", json!({}), None),
        plain("artifacts.list", json!({}), None),
        plain("billing.summary", json!({}), None),
        plain("coding_jobs.cancel", json!({}), None),
        plain("coding_jobs.create", json!({}), None),
        plain("coding_jobs.events", json!({}), None),
        plain("coding_jobs.get", json!({}), None),
        plain("coding_workspaces.apply", json!({}), None),
        plain("coding_workspaces.create", json!({}), None),
        plain("coding_workspaces.delete", json!({}), None),
        plain("coding_workspaces.diff", json!({}), None),
        plain("coding_workspaces.import", json!({}), None),
        plain("coding_workspaces.list", json!({}), None),
        plain("coding_workspaces.read", json!({}), None),
        plain("coding_workspaces.restore", json!({}), None),
        plain("coding_workspaces.search", json!({}), None),
        plain("coding_workspaces.status", json!({}), None),
        plain("coding_workspaces.symbols", json!({}), None),
        plain("coding_workspaces.tree", json!({}), None),
        plain("retrieval.query", json!({}), None),
        // T14 (#560): the scientific reads. An empty body is refused by the closed input schema on
        // both transports (422 / `isError`), which is the parity property a declared external has
        // when its service is a draft and no call should leave the process.
        plain("scientific_stats.meta_analysis", json!({}), None),
        plain("scientific_stats.confidence_interval", json!({}), None),
        plain("scientific_stats.trend", json!({}), None),
        plain("scientific_formal.translate", json!({}), None),
        plain("scientific_formal.verify", json!({}), None),
        // T11 (#526): the billing shim has no host in this harness. `CONVEYOR_EXTERNAL_BILLING_SHIM_URL`
        // is unset here, so both transports must produce the SAME typed refusal (`unconfigured`, 503) —
        // the parity property that matters for a declared external action: a missing address is a
        // visible refusal on every transport, never one transport guessing a default.
        expecting(
            plain(
                "billing.rollup",
                json!({"since": "2099-01-01", "until": "2099-01-31"}),
                None,
            ),
            503,
        ),
        // T14 (#561): the webscraper and Lean reads. An empty body is refused by each closed
        // input schema on both transports (422 / `isError`), so no call leaves the process.
        plain("webscraper.scrape_url", json!({}), None),
        plain("webscraper.scrape_bulk", json!({}), None),
        plain("lean4.check", json!({}), None),
        plain("lean4.elaborate", json!({}), None),
        plain("lean4.prove", json!({}), None),
        // Delivery proofs (#744). Each refusal in `crates/actions/src/proof/mod.rs` is a typed 422,
        // so the nil id is a row that cannot exist and the uninvoked key cannot resolve. `list` is
        // the one read that answers: an empty, tenant-scoped set.
        expecting(plain("proofs.get", json!({"id": Uuid::nil()}), None), 422),
        expecting(
            plain(
                "proofs.list",
                json!({"subject_type": "card", "subject_id": Uuid::nil()}),
                None,
            ),
            200,
        ),
        // #2423: the catalogue is a bounded read of the tenant's certificates plus the installed
        // extraction index. Both transports read the same rows and the same (possibly absent)
        // index, so the bodies must match; a missing index is a named gap, not a refusal.
        expecting(plain("proofs.catalogue", json!({"limit": 10}), None), 200),
        expecting(
            plain(
                "proofs.record",
                json!({
                    "idempotency_key": "parity-record-never-invoked",
                    "invocation_input": {"source": "theorem parity : True := by trivial"},
                    "subject_type": "card",
                    "subject_id": Uuid::nil(),
                    "spec_name": "parity",
                    "spec_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
                    "facts_canonical": "{}",
                    "theorem": "parity",
                    "trust": "kernel",
                }),
                None,
            ),
            422,
        ),
        expecting(
            plain(
                "proofs.reverify",
                json!({
                    "proof_id": Uuid::nil(),
                    "idempotency_key": "parity-reverify-never-invoked",
                    "invocation_input": {},
                }),
                None,
            ),
            422,
        ),
        // #836: the renderer's public face. A valid facts document renders to the same source on
        // both transports; the digests are derived, and the action writes nothing.
        expecting(
            plain(
                "proofs.render",
                json!({
                    "facts_canonical": json!({
                        "kind": "slice",
                        "spec_sha256": "0".repeat(64),
                        "model_sha256": conveyor_actions::proof::render::model_sha256(),
                        "state": "closed",
                        "required": [],
                        "present": [],
                    })
                    .to_string(),
                    "theorem": "parity_render",
                }),
                None,
            ),
            200,
        ),
        // #837: the engine derives the unit's facts and writes nothing. A nil development
        // project is a subject that cannot exist, so both transports refuse with the same typed
        // 422 and neither reads a caller-supplied fact.
        expecting(
            plain(
                "proofs.attest",
                json!({"development_project_id": Uuid::nil()}),
                None,
            ),
            422,
        ),
        // S10: the copilot's model call. The stub's catch-all answers the router's path, so the two
        // transports receive the same document — this proves the declaration, not a model.
        plain(
            "completions.create",
            json!({"messages": [{"role": "user", "content": "ping"}]}),
            None,
        ),
        // #163: `produce.script` is the one model-backed action that is not a passthrough — it binds the
        // answer to shot ids it derived and then enforces the duration budget. The stub answers a valid
        // empty shot list, so this exercises the composition over both transports rather than its 502 path.
        expecting(
            plain(
                "produce.script",
                json!({
                    "brief": "a ten-second explainer about why a shot list needs stable ids",
                    "target_duration_ms": 10000
                }),
                None,
            ),
            200,
        ),
        // S13 step 8: the engine's model call is the same declared external POST as the copilot's,
        // so the stub answers both; the loop's own action is a step primitive and refuses a direct
        // invocation with 409 (CONTRACT §17 — the executor drives it, not the action surface).
        expecting(
            plain(
                "inference.chat",
                json!({"messages": [{"role": "user", "content": "ping"}]}),
                None,
            ),
            200,
        ),
        expecting(
            plain(
                "agent.run",
                json!({"model": "m", "messages": [{"role": "user", "content": "go"}]}),
                None,
            ),
            409,
        ),
        // #2359 P4: the per-step gate is closed by default, so a direct ask is an `allow` with no
        // verdict row written — the same document on both transports.
        expecting(
            plain(
                "run.gate",
                json!({"run_id": Uuid::nil(), "position": 1}),
                None,
            ),
            200,
        ),
        // ── S09: documents and secrets ─────────────────────────────────────────────────────
        // `documents.create` mints a random id each round; the two transports still agree because the second
        // call of a round REPLAYS the first's idempotency key rather than creating a second document.
        plain(
            "documents.create",
            json!({
                "title": "Parity document",
                "content_type": "text/plain",
                "content_base64": "aGVsbG8gcGFyaXR5",
            }),
            None,
        ),
        expecting(
            plain(
                "documents.compose",
                json!({"title": "Parity output", "body": "# Parity\n\nA note from the console."}),
                None,
            ),
            201,
        ),
        plain(
            "documents.report",
            json!({"title": "Parity report", "window_days": 7}),
            None,
        ),
        on_prepared("documents.get", None),
        plain("documents.list", json!({"limit": 10}), None),
        on_prepared("documents.download", None),
        {
            // ADR 0007 §5: the analysis library's one invocable operation. A fresh page each
            // round, so the sample proves a real analysis rather than a replay of an empty
            // fixture — and the report is deterministic, so both transports must agree on every
            // score and every check id.
            let mut sample = on_prepared("analyse.site", None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "document_id": ctx.pop("analyse.site"),
                    "url": "https://example.test/parity",
                })
            });
            sample.expect_status = Some(200);
            sample
        },
        {
            // SPEC §10.4: the app coverage report over a prepared page and a supplied route table.
            let mut sample = on_prepared("analyse.app", None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "document_ids": [ctx.pop("analyse.app")],
                    "routes": [{"path": "/organisation", "served": true}],
                })
            });
            sample.expect_status = Some(200);
            sample
        },
        {
            // SPEC §10.4: the prepared page measured against the caller's brand facts.
            let mut sample = on_prepared("analyse.brand", None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "document_id": ctx.pop("analyse.brand"),
                    "brand": {
                        "palette": ["#ffffff"],
                        "typography": ["Inter"],
                        "voice": {"required_terms": ["plumber"], "forbidden_terms": []},
                    },
                })
            });
            sample.expect_status = Some(200);
            sample
        },
        {
            // SPEC §10.4: one content-quality report per prepared page.
            let mut sample = on_prepared("analyse.content", None);
            sample.input =
                Box::new(|ctx: &Ctx| json!({"document_ids": [ctx.pop("analyse.content")]}));
            sample.expect_status = Some(200);
            sample
        },
        {
            // SPEC §10.4: each claim checked against the prepared page's visible text.
            let mut sample = on_prepared("analyse.report", None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "document_id": ctx.pop("analyse.report"),
                    "claims": [{
                        "claim": "the page names Leeds",
                        "reference": "Parity plumber in Leeds",
                    }],
                })
            });
            sample.expect_status = Some(200);
            sample
        },
        {
            // #164: the video family is a pure function of the supplied executor evidence — both
            // transports must agree on every finding and every score.
            plain(
                "analyse.video",
                json!({
                    "url": "https://example.test/parity.mp4",
                    "container": {
                        "duration_s": 30.0,
                        "width": 1920,
                        "height": 1080,
                        "fps": 30.0,
                        "video_bitrate_kbps": 5000.0
                    },
                    "scenes": [{"start_s": 0.0, "end_s": 30.0, "mean_motion": 2.0}],
                    "ocr": [],
                    "audio": {"loudness_lufs": -16.0, "beat_count": 60}
                }),
                None,
            )
        },
        {
            let mut sample = on_prepared("documents.update", Some("\"1\""));
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("documents.update"), "title": "Parity document (edited)"}),
            );
            sample
        },
        on_prepared("documents.delete", Some("\"1\"")),
        {
            let mut sample = on_prepared("documents.publish", Some("\"1\""));
            sample.input =
                Box::new(|ctx: &Ctx| json!({"id": ctx.pop("documents.publish"), "publish": true}));
            expecting(sample, 200)
        },
        expecting(on_prepared("documents.request_publish", Some("\"1\"")), 200),
        // #245: the preview is a read of a saved text output; the return is the admin's rework
        // order on a requested draft.
        expecting(on_prepared("documents.preview", None), 200),
        {
            let mut sample = on_prepared("documents.return", Some("\"1\""));
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("documents.return"), "note": "Parity return"}),
            );
            expecting(sample, 200)
        },
        expecting(on_prepared("documents.revision_list", None), 200),
        {
            let mut sample = on_prepared("documents.revision_get", None);
            sample.input =
                Box::new(|ctx: &Ctx| json!({"id": ctx.pop("documents.revision_get"), "seq": 1}));
            expecting(sample, 200)
        },
        {
            let mut sample = on_prepared("documents.revision_restore", Some("\"1\""));
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("documents.revision_restore"), "seq": 1}),
            );
            expecting(sample, 200)
        },
        {
            // The document is created before the loop, one per round: a push cannot be repeated (the job id is
            // a fact on the row), so the queue is what makes round A and round B both real executions.
            Sample {
                name: "documents.ingest",
                input: Box::new(|ctx: &Ctx| {
                    json!({
                        "id": ctx.pop("documents.ingest"),
                        "store_id": "0197a0c0-7000-7000-8000-000000000051",
                    })
                }),
                if_match: None,
                prepare: false,
                deterministic: false,
                expect_status: None,
            }
        },
        {
            // `(tenant, name)` is unique, so each round must start without the row.
            let mut sample = plain(
                "secrets.create",
                json!({"name": "parity-secret", "value": "parity-value"}),
                None,
            );
            sample.prepare = true;
            sample
        },
        {
            let mut sample = on_prepared("secrets.rotate", Some("\"1\""));
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("secrets.rotate"), "value": "rotated-value"}),
            );
            sample
        },
        on_prepared("secrets.get", None),
        plain("secrets.list", json!({}), None),
        on_prepared("secrets.delete", Some("\"1\"")),
        // ── S11's process surface ─────────────────────────────────────────────────────
        {
            // A key with no row becomes version 1 as a DRAFT, and a fresh key per round keeps each
            // create a real first-use execution. A draft may hold an empty step list.
            let mut sample = plain("processes.create", json!({}), None);
            sample.input = Box::new(|_: &Ctx| {
                json!({
                    "key": format!("parity-{}", Uuid::now_v7().simple()),
                    "title": "Parity process",
                    "steps": [],
                })
            });
            sample
        },
        // A read of the published process built once before the loop: identical bodies in both
        // rounds, so each transport executes it independently.
        read_of("processes.get", "process_id"),
        // Not deterministic: every other prepared process sample inserts versions between the
        // two executions, so the page legitimately moves.
        plain("processes.list", json!({"limit": 10}), None),
        {
            let mut sample = prepared_field("processes.update", "process_id", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "process_id": ctx.pop("processes.update"),
                    "title": format!("Renamed process {}", Uuid::now_v7().simple()),
                })
            });
            sample
        },
        // No `If-Match`: publishing and retiring are status-guarded state transitions (CONTRACT §3).
        prepared_field("processes.publish", "process_id", None),
        prepared_field("processes.retire", "process_id", None),
        {
            // `uq_run_live` admits one live run per card, so each round gets its own card AND its
            // own published version — otherwise round B would be a 409, not an execution.
            let mut sample = plain("process_runs.start", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "card_id": ctx.pop("process_runs.start.card"),
                    "process_id": ctx.pop("process_runs.start.process"),
                    "inputs": {"ticket": "parity"},
                })
            });
            sample
        },
        // ── S19's eval surface (Part A) ─────────────────────────────────────────────────
        plain(
            "evals.create",
            json!({
                "name": "Parity eval",
                "purpose": "parity",
                "subject_kind": "completions",
                "entry_action": "completions.create",
            }),
            None,
        ),
        // The four reads of the anchor instrument execute independently on both transports.
        {
            let mut sample = plain("evals.get", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| json!({ "id": ctx.eval_id }));
            sample
        },
        {
            let mut sample = plain("evals.list", json!({"limit": 10}), None);
            sample.deterministic = true;
            sample
        },
        {
            let mut sample = plain("evals.update", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("evals.update"),
                    "name": "Parity eval (renamed)",
                    "purpose": "parity",
                })
            });
            sample
        },
        {
            let mut sample = plain("evals.retire", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({ "id": ctx.pop("evals.retire") }));
            sample
        },
        {
            // Stratified by `tags[0]` and seeded, so the two cases prepared for the round are
            // split deterministically; the lock itself is one-shot, which is why the version is
            // minted per round.
            let mut sample = plain("evals.draw_split", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "eval_id": ctx.pop("evals.draw_split"),
                    "train_ratio": 0.5,
                    "seed": "parity",
                })
            });
            sample
        },
        {
            let mut sample = plain("eval_versions.create", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({ "eval_id": ctx.pop("eval_versions.create") }));
            sample
        },
        {
            let mut sample = plain("eval_versions.get", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| json!({ "id": ctx.eval_version_id }));
            sample
        },
        {
            let mut sample = plain("eval_versions.list", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| json!({ "eval_id": ctx.eval_id }));
            sample
        },
        {
            let mut sample = plain("eval_cases.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "version_id": ctx.pop("eval_cases.create"),
                    "input": "Parity case",
                    "tags": ["parity"],
                    "expected": {"label": "parity"},
                })
            });
            sample
        },
        {
            // A full content replacement: `split` is deliberately not on the wire.
            let mut sample = plain("eval_cases.update", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("eval_cases.update"),
                    "input": "Parity case (edited)",
                    "tags": ["parity"],
                    "attachments": [],
                    "source": "handwritten",
                    "gold_provenance": "human_written",
                    "meta": {},
                })
            });
            sample
        },
        {
            let mut sample = plain("eval_cases.delete", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "version_id": ctx.pop("eval_cases.delete.version"),
                    "id": ctx.pop("eval_cases.delete"),
                })
            });
            sample
        },
        {
            let mut sample = plain("eval_cases.list", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| json!({ "version_id": ctx.eval_version_id }));
            sample
        },
        {
            let mut sample = plain("eval_cases.import", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "version_id": ctx.pop("eval_cases.import"),
                    "cases": [
                        {"input": "Imported case one", "tags": ["imported"]},
                        {"input": "Imported case two", "source": "ticket"},
                    ],
                })
            });
            sample
        },
        {
            let mut sample = plain("eval_metrics.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "version_id": ctx.pop("eval_metrics.create"),
                    "key": "pass",
                    "role": "quality",
                    "kind": "binary",
                    "label": "pass",
                    "grader_kind": "programmatic",
                    "grader": {"kind": "exact"},
                })
            });
            sample
        },
        {
            let mut sample = plain("eval_metrics.update", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("eval_metrics.update"),
                    "key": "pass",
                    "role": "quality",
                    "kind": "binary",
                    "label": "passed",
                    "grader_kind": "programmatic",
                    "grader": {"kind": "exact"},
                    "ordinal": 0,
                })
            });
            sample
        },
        {
            let mut sample = plain("eval_metrics.delete", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "version_id": ctx.pop("eval_metrics.delete.version"),
                    "id": ctx.pop("eval_metrics.delete"),
                })
            });
            sample
        },
        {
            // `eval_signoffs.decide` is user-only: the MCP transport connects as `dev:alice`, a
            // human principal, which is exactly the class the scope admits.
            let mut sample = plain("eval_signoffs.request", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "eval_id": ctx.pop("eval_signoffs.request"),
                    "gate": "eval_inputs",
                    "ask": "parity",
                })
            });
            sample
        },
        {
            let mut sample = plain("eval_signoffs.decide", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "approval_id": ctx.pop("eval_signoffs.decide"),
                    "decision": "approve",
                    "note": "parity",
                })
            });
            sample
        },
        // ── S19's eval surface (Part B) ─────────────────────────────────────────────────────
        // Every one of these asserts its status. The harness compares bodies, so a sample whose
        // fixture was wrong would otherwise pass on two identical refusals and call it parity.
        expecting(prepared_field("eval_runs.start", "eval_id", None), 201),
        expecting(prepared_field("eval_runs.get", "id", None), 200),
        // S19 Part C's report: a run over one filled slot, read over both transports.
        expecting(prepared_field("eval_runs.report", "run_id", None), 200),
        {
            let mut sample = plain("eval_runs.list", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({ "eval_id": ctx.pop("eval_runs.list") }));
            expecting(sample, 200)
        },
        expecting(prepared_field("eval_runs.cancel", "id", None), 200),
        // S20's regrade path: a NEW run under a new version, one `eval.regrade` job per slot.
        expecting(
            prepared_field("eval_runs.regrade", "source_run_id", None),
            201,
        ),
        expecting(prepared_field("eval_results.list", "run_id", None), 200),
        {
            let mut sample = plain("eval_results.get", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "run_id": ctx.pop("eval_results.get"),
                    "case_id": ctx.pop("eval_results.get.case"),
                    "rep": 0,
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("eval_results.label", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "result_id": ctx.pop("eval_results.label"),
                    "human_score": 1.0,
                    "note": "parity",
                })
            });
            expecting(sample, 201)
        },
        // ── S19 Part C: interop and the health audit ─────────────────────────────────────
        // The export writes a document through the harness's in-memory object store; the audit
        // start mints a queued row and one job (no worker runs in this test); the reads and the
        // decision are real executions against rows prepared for the round.
        expecting(prepared_field("eval_runs.export", "id", None), 200),
        {
            let mut sample = plain("eval_audits.start", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "eval_id": ctx.pop("eval_audits.start.eval"),
                    "version_id": ctx.pop("eval_audits.start.version"),
                })
            });
            expecting(sample, 200)
        },
        expecting(prepared_field("eval_audits.get", "id", None), 200),
        expecting(plain("eval_audits.list", json!({"limit": 10}), None), 200),
        expecting(plain("eval_findings.list", json!({"limit": 10}), None), 200),
        {
            let mut sample = plain("eval_findings.decide", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "finding_id": ctx.pop("eval_findings.decide"),
                    "decision": "accepted",
                    "note": "parity",
                })
            });
            expecting(sample, 200)
        },
        // ── S20: the eval hillclimb ─────────────────────────────────────────────────────
        //
        // A climb cannot reach a happy path from this fixture: it needs a ready instrument, a
        // decided plan sign-off and a finished baseline before it may create a round, and building
        // that here would duplicate `eval_climb_gate.rs`, which proves the behaviour through the
        // same actions. These six therefore pin the **transport**: the same request must produce
        // the same refusal (or the same empty page) over HTTP and over MCP, with the status
        // asserted so a pair of identical 404s cannot pass as agreement. The ids are absent on
        // purpose — a refusal is deterministic, and a `prepare` that minted a real climb would
        // also mint the second of two rows the list sample then counts.
        expecting(
            plain(
                "eval_climbs.start",
                json!({
                    "eval_id": "00000000-0000-0000-0000-0000000000c1",
                    "goal": {"target": "pass", "direction": "higher"},
                    "delta": 0.2,
                }),
                None,
            ),
            // The eval is absent, so the climb is refused before any budget is set.
            404,
        ),
        {
            let mut sample = plain(
                "eval_climbs.get",
                json!({"id": "00000000-0000-0000-0000-0000000000c2"}),
                None,
            );
            sample.deterministic = true;
            expecting(sample, 404)
        },
        {
            let mut sample = plain("eval_climbs.list", json!({"limit": 10}), None);
            sample.deterministic = true;
            expecting(sample, 200)
        },
        expecting(
            plain(
                "eval_climbs.round",
                json!({
                    "id": "00000000-0000-0000-0000-0000000000c3",
                    "change_md": "parity",
                    "prediction": {
                        "metric": "pass", "direction": "higher",
                        "interval": [0.2, 0.4], "falsifier": "nothing moves"
                    },
                }),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "eval_climbs.stop",
                json!({
                    "id": "00000000-0000-0000-0000-0000000000c4",
                    "reason": "parity",
                }),
                None,
            ),
            404,
        ),
        {
            let mut sample = plain("eval_climbs.compare", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|_ctx: &Ctx| {
                json!({
                    "a_run_id": "00000000-0000-0000-0000-0000000000c5",
                    "b_run_id": "00000000-0000-0000-0000-0000000000c6",
                })
            });
            expecting(sample, 404)
        },
        // ── S16: the inference ledger and the prompt audit ─────────────────────────────────
        plain("inference_calls.list", json!({"limit": 10}), None),
        plain(
            "inference_usage.report",
            json!({
                "since": "2026-01-01T00:00:00Z",
                "until": "2027-01-01T00:00:00Z",
                "group_by": "prompt_sha",
            }),
            None,
        ),
        // ── conveyor#1725 P6: the tenant's registered service endpoints ───────────────────
        // A tenant row must be https. The v2 write body carries the required provider, model
        // and write-only token; the harness's own model stub is a tenant row, never an env
        // fallback.
        {
            let mut sample = plain("service_endpoint.set", json!({}), None);
            sample.input = Box::new(|_ctx: &Ctx| {
                json!({
                    "service": "video_gen",
                    "destination_url": "https://video.parity.invalid/v1",
                    "provider": "kling",
                    "model": "parity-video-model",
                    "token": "parity-video-credential",
                })
            });
            expecting(sample, 200)
        },
        expecting(
            plain(
                "service_endpoint.get",
                json!({"service": "video_gen"}),
                None,
            ),
            200,
        ),
        plain("service_endpoint.list", json!({}), None),
        expecting(
            plain(
                "service_endpoint.delete",
                json!({"service": "video_gen"}),
                None,
            ),
            200,
        ),
        plain("prompt_audits.list", json!({"limit": 10}), None),
        {
            let mut sample = plain("prompt_audits.get", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.pop("prompt_audits.get")}));
            sample
        },
        plain(
            "prompt_audits.check",
            json!({"process_id": ctx.process_id}),
            None,
        ),
        plain(
            "prompt_audits.start",
            json!({
                "scope": {"surfaces": ["processes"], "process_ids": []},
                "target_model": "parity-model",
            }),
            None,
        ),
        plain("prompt_findings.list", json!({"limit": 10}), None),
        {
            let mut sample = plain("prompt_findings.decide", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"finding_id": ctx.pop("prompt_findings.decide"), "decision": "accept"}),
            );
            sample
        },
        // S21 step 3 (#15): the recipe catalogue. Sampled at the validation boundary — an empty
        // create/activate/retire is a 422 on both transports, and the list is a deterministic
        // empty page; the dedicated suite covers the lifecycle.
        plain("prompt_recipes.create", json!({}), None),
        plain("prompt_recipes.get", json!({}), None),
        plain("prompt_recipes.list", json!({"limit": 10}), None),
        plain("prompt_recipes.activate", json!({}), None),
        plain("prompt_recipes.retire", json!({}), None),
        // The andon pair is last and must net to RELEASED: `engage` leaves the cord pulled, which
        // would make every later run-starting sample (`process_runs.start`,
        // `workflow_runs.start`, `projects.execute`) a 409. Each prepare sets the opposite state,
        // so the order is engage-then-release — the reverse left the cord pulled for everything
        // declared after it (measured 2026-11-09: `workflow_runs.start` got 409 andon-engaged).
        {
            let mut sample = plain("andon.engage", json!({"reason": "parity"}), None);
            sample.prepare = true;
            sample
        },
        {
            let mut sample = plain("andon.release", json!({}), None);
            sample.prepare = true;
            sample
        },
        // The scoped cord's reads (#1258): after the pair above the tenant cord is RELEASED,
        // so both independent executions read one unchanged state and its transitions.
        {
            let mut sample = expecting(plain("andon.state", json!({}), None), 200);
            sample.deterministic = true;
            sample
        },
        {
            let mut sample = expecting(plain("andon.history", json!({}), None), 200);
            sample.deterministic = true;
            sample
        },
        // ── S17's benchmark surface ─────────────────────────────────────────────────────────
        {
            let mut sample = plain("benchmark_suites.list", json!({"limit": 10}), None);
            sample.deterministic = true;
            sample
        },
        {
            // Every execution creates a run, so round B is a real execution, not a replay.
            let mut sample = plain("benchmark_runs.start", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "suite_id": ctx.benchmark_suite_id,
                    "arm": "gold",
                    "label": "control-gold",
                    "concurrency": 2,
                })
            });
            sample
        },
        {
            let mut sample = plain("benchmark_runs.get", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| json!({ "id": ctx.benchmark_run_a }));
            sample
        },
        {
            let mut sample = plain("benchmark_runs.list", json!({"limit": 10}), None);
            sample.deterministic = true;
            sample
        },
        {
            // Cancel is terminal for a queued run; `prepare` creates one per round.
            let mut sample = plain("benchmark_runs.cancel", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({ "id": ctx.pop("benchmark_runs.cancel") }));
            sample
        },
        {
            let mut sample = plain("benchmark_runs.compare", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "a_run_id": ctx.benchmark_run_a,
                    "b_run_id": ctx.benchmark_run_b,
                })
            });
            sample
        },
        {
            // Idempotent on the row (the same run becomes the baseline twice) but `updated_at`
            // moves, so each transport executes rather than comparing bodies.
            let mut sample = plain("benchmark_runs.promote", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| json!({ "id": ctx.benchmark_run_a }));
            sample
        },
        {
            // After `promote`, so both rounds read the same promoted baseline (before it, round 2
            // would see what round 1 wrote and the bodies would differ). Both anchor runs are
            // `succeeded`, so the page carries two points: the baseline run itself, and the other
            // arm displayed with a refusal rather than plotted.
            let mut sample = plain("benchmark_runs.trend", json!({"limit": 10}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| json!({ "suite_id": ctx.benchmark_suite_id }));
            sample
        },
        {
            let mut sample = plain("benchmark_cases.list", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| json!({ "run_id": ctx.benchmark_run_a }));
            sample
        },
        // ── S13: the workflow definition's authoring surface ────────────────────────────────
        // `create` forks the next version of a static key on every execution; the second
        // transport replays the first by idempotency key, so the bodies compare.
        plain(
            "workflows.create",
            json!({"key": "cap.parity", "title": "Parity workflow"}),
            None,
        ),
        plain("workflows.list", json!({"limit": 10}), None),
        // Not `deterministic`: a deterministic sample builds its input twice (once per
        // transport) and the prepared queue holds one row — the second build panicked
        // ("workflows.get was not prepared before its input was built", 2026-11-09).
        prepared_field("workflows.get", "workflow_id", None),
        // A fresh draft is at version 1, so the edit presents `If-Match: "1"`.
        prepared_field("workflows.update", "workflow_id", Some("1")),
        prepared_field("workflows.publish", "workflow_id", None),
        prepared_field("workflows.retire", "workflow_id", None),
        // ── S13 step 6: the run surface ─────────────────────────────────────────────────────
        expecting(
            prepared_fields("workflow_runs.start", &["workflow_id", "project_id"], None),
            201,
        ),
        expecting(prepared_field("workflow_runs.get", "run_id", None), 200),
        expecting(prepared_field("workflow_runs.cancel", "run_id", None), 200),
        expecting(
            prepared_field("workflow_traces.export", "run_id", None),
            200,
        ),
        // ── S13: the SOP/map surface, S19's grade, and the external judge ───────────────────
        // Sampled at the validation boundary: the property under test is that BOTH transports
        // return the same body, including a refusal (the dedicated suites cover the success
        // paths, whose state would need a prepared fixture per action).
        expecting(plain("procedures.list", json!({"limit": 10}), None), 200),
        expecting(plain("process_maps.list", json!({"limit": 10}), None), 200),
        plain("procedures.create", json!({}), None),
        plain("procedures.get", json!({}), None),
        plain("procedures.update", json!({}), None),
        plain("procedures.publish", json!({}), None),
        plain("procedures.retire", json!({}), None),
        // T16 (#85): the SOP/process-document intake and its gates. Sampled at the validation
        // boundary like the S13 verbs above — an empty input is a 422 on both transports, and
        // the dedicated suites cover the success paths.
        plain("procedures.ingest_sop", json!({}), None),
        // #958 (v1-p57-1): the SOP conversion's computed step. An empty input is a 422 on both
        // transports — the required `job` member is absent — and `sop_ingestion.rs` covers the
        // success path through the published `procedure.author` run.
        expecting(plain("procedures.convert_source", json!({}), None), 422),
        // The batch intake (v1-p56-2): an empty batch is a 422 on both transports — the
        // required `items` member is absent — and `sop_ingestion.rs` covers the success path.
        expecting(plain("procedures.ingest_batch", json!({}), None), 422),
        plain("procedures.ingest_process", json!({}), None),
        plain("procedures.ingest_rdf", json!({}), None),
        plain("procedures.validate", json!({}), None),
        plain("procedures.review_source", json!({}), None),
        plain("process_maps.get", json!({}), None),
        plain("process_maps.create", json!({}), None),
        plain("process_maps.update", json!({}), None),
        plain("process_maps.publish", json!({}), None),
        plain("process_maps.retire", json!({}), None),
        plain("eval_grades.create", json!({}), None),
        plain("eval_grades.get", json!({}), None),
        plain("laya.judge", json!({}), None),
        // ── S15's capability/memory surface ────────────────────────────────────────────────
        {
            // The anchor capability binds no packs, so this is a deterministic empty-hit read
            // and never calls strata.
            let mut sample = plain("knowledge.query", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(
                |ctx: &Ctx| json!({"capability_id": ctx.capability_id, "query": "parity"}),
            );
            sample
        },
        {
            // Each execution writes a row; the other transport replays it by idempotency key.
            let mut sample = plain("memory.remember", json!({}), None);
            sample.input = Box::new(
                |ctx: &Ctx| json!({"card_id": ctx.anchor_card, "body": "parity memory", "kind": "fact"}),
            );
            sample
        },
        {
            // Read-only against the same anchor card; the row set cannot change between the two
            // back-to-back executions.
            let mut sample = plain("memory.recall", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"card_id": ctx.anchor_card, "limit": 10}));
            sample
        },
        {
            // Dry run by default: the summary is computed and nothing is written, so the body is
            // identical across the two independent executions.
            let mut sample = plain("memory.digest_rebuild", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"card_id": ctx.anchor_card}));
            expecting(sample, 200)
        },
        // ── S15 step 5: the capability aggregate's seven actions ───────────────────────────
        {
            // No action creates a capability, so the page is the seed plus the anchor in both
            // executions.
            let mut sample = plain("capabilities.list", json!({"limit": 10}), None);
            sample.deterministic = true;
            sample
        },
        {
            let mut sample = plain("capabilities.get", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"capability_id": ctx.capability_id}));
            sample
        },
        {
            // A pure read over the catalogue rows: no sample creates a business catalogue
            // capability (the parity anchor has no `catalogue_id`), so the output is the same
            // on both transports and neither invents a link.
            let mut sample = expecting(plain("capabilities.portfolio", json!({}), None), 200);
            sample.deterministic = true;
            sample
        },
        {
            // An upsert on (capability, pack, version): the second transport replays the first by
            // idempotency key, and a re-execution writes the same row.
            let mut sample = plain("capabilities.bind_knowledge", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "capability_id": ctx.capability_id,
                    "pack_key": "parity-pack",
                    "pack_version": 1,
                    "required": true,
                })
            });
            expecting(sample, 200)
        },
        {
            // `prepare` clears the fixed key before each round, so both rounds are a real create.
            let mut sample = plain("capability_agents.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "capability_id": ctx.capability_id,
                    "key": "parity-agent",
                    "model_ref": "local-llm",
                    "prompt_ref": "prompt_audit@1",
                    "allowed_actions": ["cards.get"],
                })
            });
            expecting(sample, 201)
        },
        // A fresh draft spec at version 1 per round, so the static If-Match is true both times.
        expecting(
            prepared_field("capability_agents.update", "agent_id", Some("\"1\"")),
            200,
        ),
        {
            // The anchor agent, plus whatever the create sample left; stable between the page's
            // two executions.
            let mut sample = plain("capability_agents.list", json!({"limit": 10}), None);
            sample.deterministic = true;
            sample
        },
        {
            let mut sample = plain("capability_agents.get", json!({}), None);
            sample.deterministic = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"agent_id": ctx.capability_agent_id}));
            sample
        },
        // #1606 P8: the operator report is a pure read of the ledgers, but its `since` bound is
        // `now - window_days`, so two independent executions differ by microseconds. Like
        // `tools.usage`, the sample compares an execution with the replayed response.
        expecting(
            plain("capability_agents.usage", json!({"window_days": 30}), None),
            200,
        ),
        // ── #139 P3.1: the media toolkit ──────────────────────────────────────────────────
        // Each kind enqueues one job and answers `{job_id, kind}`. The dedupe key is the payload
        // hash, so round B joins round A's still-live job and the two bodies compare; there is no
        // worker in this harness, so nothing executes the capability itself.
        expecting(
            plain("media.render_html", json!({"html": "<p>parity</p>"}), None),
            200,
        ),
        expecting(
            plain(
                "media.compile_video",
                json!({"shots": [{"id": "shot-1", "seconds": 1.0}]}),
                None,
            ),
            200,
        ),
        expecting(
            plain(
                "media.thumbnail",
                json!({"video_url": "inputs/source.mp4"}),
                None,
            ),
            200,
        ),
        expecting(
            plain(
                "media.concat_audio",
                json!({"clips": [{"id": "clip-1", "audio_url": "inputs/clip.wav"}]}),
                None,
            ),
            200,
        ),
        expecting(
            plain(
                "media.probe_video",
                json!({"input": "inputs/source.mp4"}),
                None,
            ),
            200,
        ),
        expecting(
            plain(
                "media.analyze_video",
                json!({"input": "inputs/source.mp4"}),
                None,
            ),
            200,
        ),
        expecting(
            plain(
                "media.analyze_audio",
                json!({"input": "inputs/source.wav"}),
                None,
            ),
            200,
        ),
        expecting(
            plain("media.ocr", json!({"input": "inputs/page.png"}), None),
            200,
        ),
        expecting(
            plain(
                "media.produce_video",
                json!({"title": "parity card", "duration": 1.0}),
                None,
            ),
            200,
        ),
        expecting(
            plain(
                "media.record_browser",
                json!({
                    "html": "<p>parity</p>",
                    "duration_ms": 500,
                    "width": 640,
                    "height": 360
                }),
                None,
            ),
            200,
        ),
        expecting(
            plain(
                "media.run_gherkin",
                json!({
                    "feature": "Feature: parity\n  Scenario: loads\n    Then I expect the title to be \"parity\"",
                    "target_url": "file:///tmp/parity.html"
                }),
                None,
            ),
            200,
        ),
        // #1693: the second scenario executor is an internal runner action. The anchor card has
        // no stored spec, so both transports answer the same typed 422 before anything is
        // enqueued — parity here is the refusal, not a dispatched job.
        expecting(
            plain(
                "verify.command",
                json!({
                    "card_id": ctx.anchor_card.clone(),
                    "scenario": "the first part",
                    "command": ["true"],
                    "timeout_ms": 1000
                }),
                None,
            ),
            422,
        ),
        {
            let mut sample = plain("media.capabilities", json!({}), None);
            sample.deterministic = true;
            expecting(sample, 200)
        },
        // #174: an external action with no test host. This fixture registers no `image_gen`
        // tenant row and the service has no env fallback, so both transports must produce the
        // SAME typed refusal (`unconfigured`, 503) — which is the parity property that matters
        // for a declared external action: a missing address is a visible refusal on every
        // transport, never one transport guessing a default. A sample that rendered would mint a
        // document id per round and could not be compared body-for-body.
        expecting(
            plain(
                "media.generate_image",
                json!({"prompt": "parity", "size": "512x512"}),
                None,
            ),
            503,
        ),
        // ── #173: the two audio capabilities ────────────────────────────────────────────────
        // The same property as the image action: no `CONVEYOR_EXTERNAL_TTS_URL`/
        // `ASR_URL` in the parity environment, so both transports must answer the SAME typed
        // refusal. A sample that reached a host would store a document and could not be compared.
        expecting(
            plain(
                "produce.speech",
                json!({"text": "parity", "speed": 1.0}),
                None,
            ),
            503,
        ),
        expecting(
            plain(
                "media.transcribe",
                json!({"document": "0192f5b0-0000-7000-8000-000000000000"}),
                None,
            ),
            503,
        ),
        // #1746: the same property for the SVG host. The address is resolved BEFORE the document
        // is opened, so an unset `CONVEYOR_EXTERNAL_UNLIMITED_SVG_URL` is the typed refusal on
        // both transports and the sample needs no stored image.
        expecting(
            plain(
                "media.generate_svg",
                json!({"document": "0192f5b0-0000-7000-8000-000000000000"}),
                None,
            ),
            503,
        ),
        // #3200: the same property for the Jeveration model host. It is BYO only (no env
        // fallback), so with no tenant row both transports answer the same typed 503 refusal.
        expecting(
            plain(
                "media.jeveration_text_to_image",
                json!({"prompt": "parity", "seed": 1}),
                None,
            ),
            503,
        ),
        // ── #170/#171/#958: the ops.* cluster verbs (T7) ──────────────────────────────────
        // A cluster verb is a toolkit operation the broker dispatches under a run's binding
        // (#958); a direct HTTP or MCP caller is refused by the shared `invoke` with the SAME
        // typed `403 internal_action` on both transports, before any handler, any credential
        // lookup or any approval gate. That refusal — not a reachable cluster — is the parity
        // property for this family.
        //
        // `ops.git_ci_status` is GitHub, not the cluster, so it keeps its direct read lane and
        // answers the same typed `ci-unconfigured` refusal on both transports (the seeded
        // tenant has no repository binding or sealed credential).
        expecting(
            plain(
                "ops.k8s_pods",
                json!({"namespace": "conveyor", "label_selector": "app=conveyor"}),
                None,
            ),
            403,
        ),
        expecting(
            plain(
                "ops.k8s_deployments",
                json!({"namespace": "conveyor"}),
                None,
            ),
            403,
        ),
        expecting(
            plain(
                "ops.k8s_events",
                json!({"namespace": "conveyor", "limit": 10}),
                None,
            ),
            403,
        ),
        expecting(
            plain(
                "ops.k8s_logs",
                json!({"namespace": "conveyor", "pod": "conveyor-worker", "tail": 50}),
                None,
            ),
            403,
        ),
        expecting(
            plain(
                "ops.k8s_flux_status",
                json!({"namespace": "flux-system"}),
                None,
            ),
            403,
        ),
        expecting(
            plain(
                "ops.git_ci_status",
                json!({"branch": "main", "limit": 5}),
                None,
            ),
            503,
        ),
        // The three gated cluster writes: the direct door is the same `403 internal_action`,
        // not the approval gate — the gate is now the destination's own, reached only through
        // the broker.
        expecting(
            plain(
                "ops.k8s_restart",
                json!({"namespace": "conveyor", "deployment": "conveyor"}),
                None,
            ),
            403,
        ),
        expecting(
            plain(
                "ops.k8s_scale",
                json!({"namespace": "conveyor", "deployment": "conveyor", "replicas": 2}),
                None,
            ),
            403,
        ),
        expecting(
            plain(
                "ops.k8s_rollback",
                json!({"namespace": "conveyor", "deployment": "conveyor"}),
                None,
            ),
            403,
        ),
        // ── #1735 P3: the benchmark sandbox tools ─────────────────────────────────────────
        // Agent-loop only: the shared `invoke` refuses a direct HTTP or MCP caller with the SAME
        // typed `403 internal_action` on both transports, before any case read or session exec.
        expecting(
            plain(
                "benchmark_sandbox.read_file",
                json!({"path": "src/core.py"}),
                None,
            ),
            403,
        ),
        expecting(
            plain(
                "benchmark_sandbox.edit_file",
                json!({"path": "src/core.py", "old": "a", "new": "b"}),
                None,
            ),
            403,
        ),
        expecting(plain("benchmark_sandbox.run_tests", json!({}), None), 403),
        // ── #78: the incident lifecycle (T7, SPEC_V2 §9.2/§10.4) ──────────────────────────
        // The four card-scoped actions name an incident that does not exist, so both transports
        // answer the SAME `card` 404; `ops.mitigate` names no approval, so its destructive gate
        // refuses 403 before anything else.
        expecting(
            plain(
                "ops.incident",
                json!({"board_id": "00000000-0000-0000-0000-000000000000",
                       "list_id": "00000000-0000-0000-0000-000000000000",
                       "service": "conveyor", "severity": "sev2"}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "ops.triage",
                json!({"incident_id": "00000000-0000-0000-0000-000000000000",
                       "severity": "sev2",
                       "runbook_procedure_id": "00000000-0000-0000-0000-000000000000"}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "ops.mitigate",
                json!({"incident_id": "00000000-0000-0000-0000-000000000000",
                       "action": "ops.k8s_scale",
                       "input": {"namespace": "conveyor", "deployment": "conveyor",
                                 "replicas": 2}}),
                None,
            ),
            403,
        ),
        expecting(
            plain(
                "ops.postmortem",
                json!({"incident_id": "00000000-0000-0000-0000-000000000000",
                       "evidence": {},
                       "postmortem": {"title": "t", "body": "b"}}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "ops.resolve",
                json!({"incident_id": "00000000-0000-0000-0000-000000000000"}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "ops.k8s_flag_flip",
                json!({"namespace": "conveyor", "deployment": "conveyor",
                       "flag": "FEATURE_X", "value": "on"}),
                None,
            ),
            403,
        ),
        // ── #1388 (U9): the incident desk and the runbook set ─────────────────────────────
        // The queue and the published-runbook read are tenant-wide, so a seeded tenant answers
        // 200 on both transports; the mark sample sits at the validation boundary (the empty
        // input misses `procedure_id` and `runbook`, a 422 on both).
        expecting(plain("incidents.list", json!({"limit": 10}), None), 200),
        expecting(plain("runbooks.list", json!({"limit": 10}), None), 200),
        expecting(plain("runbooks.mark", json!({}), None), 422),
        // ── #172: the ops.host_* family (T7, SPEC_V2 §10.4.1) ─────────────────────────────
        // No host is registered in the fixture database, so both reads answer the SAME typed
        // `host_not_registered` refusal on both transports — the registry is the action layer's
        // authority, and an unregistered host is never defaulted into a guess.
        expecting(
            plain(
                "ops.host_status",
                json!({"host": "example", "unit": "com.example.unit"}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "ops.host_logs",
                json!({"host": "example", "unit": "com.example.unit", "lines": 50}),
                None,
            ),
            404,
        ),
        // The restart names no approval, so the gate refuses BEFORE the registry is read: the
        // destructive refusal is identical to `ops.k8s_restart`'s on both transports.
        expecting(
            plain(
                "ops.host_restart_unit",
                json!({"host": "example", "unit": "com.example.unit"}),
                None,
            ),
            403,
        ),
        // ── #161 P3: the deck toolkit ─────────────────────────────────────────────────────        // The response is a pure function of the input — the deck writer has no clock, no
        // random id and no hash-map order — so a replay and an execution agree byte for byte.
        expecting(
            plain(
                "decks.render",
                json!({
                    "format": "pptx",
                    "deck": {
                        "title": "Parity",
                        "slides": [
                            {"layout": "title", "title": "Opening", "subtitle": "Synthetic"},
                            {"layout": "bullets", "title": "Findings", "bullets": ["one", "two"]}
                        ]
                    }
                }),
                None,
            ),
            200,
        ),
        // ── #366: the spreadsheet toolkit ─────────────────────────────────────────────────
        // The workbook writer has no clock and no hash-map order, so the artefact is a pure
        // function of the input and both transports carry the same bytes.
        expecting(
            plain(
                "sheets.export",
                json!({
                    "workbook": {
                        "sheets": [{
                            "name": "Parity",
                            "rows": [["region", "total"], ["north", 1200.0]]
                        }]
                    }
                }),
                None,
            ),
            200,
        ),
        {
            use base64::Engine as _;
            let workbook = conveyor_sheets::Workbook {
                sheets: vec![conveyor_sheets::Sheet {
                    name: "Parity".to_string(),
                    rows: vec![
                        vec![
                            conveyor_sheets::Cell::new(conveyor_sheets::CellValue::Text(
                                "region".to_string(),
                            )),
                            conveyor_sheets::Cell::new(conveyor_sheets::CellValue::Text(
                                "total".to_string(),
                            )),
                        ],
                        vec![
                            conveyor_sheets::Cell::new(conveyor_sheets::CellValue::Text(
                                "north".to_string(),
                            )),
                            conveyor_sheets::Cell::new(conveyor_sheets::CellValue::Number(1200.0)),
                        ],
                    ],
                    column_widths: Vec::new(),
                    frozen_rows: 0,
                    merged: Vec::new(),
                }],
            };
            let bytes = conveyor_sheets::to_xlsx(&workbook).expect("the parity workbook writes");
            let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
            expecting(
                plain("sheets.import", json!({ "content_base64": encoded }), None),
                200,
            )
        },
        // ── #182 slice A: the tenant's own YouTube channel ────────────────────────────────
        // `client_set` runs first so both rounds and both transports see a configured client.
        // No sample can reach Google: `connect` is sampled at the validation boundary, which is
        // the one input both transports can refuse without a network call, and nothing here has
        // a stored grant to exchange.
        expecting(
            plain(
                "youtube.client_set",
                json!({
                    "client_id": "parity-client.apps.googleusercontent.com",
                    "client_secret": "parity-client-secret",
                }),
                None,
            ),
            200,
        ),
        {
            let mut sample = plain("youtube.client_get", json!({}), None);
            sample.deterministic = true;
            expecting(sample, 200)
        },
        // Missing `code` and `redirect_uri`: a schema refusal, never a provider call.
        expecting(plain("youtube.connect", json!({}), None), 422),
        {
            let mut sample = plain("youtube.status", json!({}), None);
            sample.deterministic = true;
            expecting(sample, 200)
        },
        // No grant exists after the refused connect, so both executions answer `{connected:
        // false}` — which is also the idempotency property, exercised twice in one round.
        {
            let mut sample = plain("youtube.disconnect", json!({}), None);
            sample.deterministic = true;
            expecting(sample, 200)
        },
        // ── #182 slice B: publishing ────────────────────────────────────────────────────────
        // The enqueue is the whole action and it never calls Google. The prepare step stores the
        // connection the action requires (#1802 P3), so both rounds execute it. Both rounds name
        // the same document and metadata, so the second execution joins the live job and answers
        // the SAME `job_id` as the first — the comparison is over two real executions, not a
        // replay.
        {
            let mut sample = plain(
                "youtube.upload",
                json!({
                    "document_id": "018f3f7c-0000-7000-8000-000000000001",
                    "title": "a parity upload",
                    "privacy": "private",
                }),
                None,
            );
            sample.prepare = true;
            expecting(sample, 200)
        },
        // Both Data API actions are sampled at the validation boundary: the invalid privacy and
        // the malformed video id are refused before any provider call, so neither transport needs
        // a network or a stored grant.
        expecting(
            plain(
                "youtube.privacy",
                json!({"video_id": "dQw4w9WgXcQ", "privacy": "world"}),
                None,
            ),
            422,
        ),
        expecting(
            plain(
                "youtube.retract",
                json!({"video_id": "not a video id"}),
                None,
            ),
            422,
        ),
        // ── T13 (#76): the tool broker's refusal boundary ───────────────────────────────────
        // A run outside the tenant resolves nothing, so both transports must answer the same
        // typed `409 tool_not_ready`. The broker's happy path needs a run, a published toolkit
        // and a binding, which is `tool_platform.rs`'s fixture rather than a parity sample; the
        // invariant this sample protects is that the transport cannot change the refusal.
        expecting(
            plain(
                "tools.call",
                json!({
                    "run_id": "018f3f7c-0000-7000-8000-0000000000ff",
                    "tool": "coding.jobs.create",
                    "input": {}
                }),
                None,
            ),
            409,
        ),
        // ── T14 (#83): the estate import wave and its health ───────────────────────────────
        // The publish is content-addressed, so round A creates the versions and round B finds
        // the same content unchanged; either way both transports replay one execution by key
        // and must answer the same body. The probe is report-only here (`dry_run`): with no
        // `CONVEYOR_EXTERNAL_<SERVICE>_URL` in this harness every published toolkit answers
        // `unconfigured`, which is the engine's deterministic answer without a network call.
        expecting(plain("toolkits.publish", json!({}), None), 200),
        expecting(plain("tools.probe", json!({"dry_run": true}), None), 200),
        expecting(plain("tools.usage", json!({"window_days": 30}), None), 200),
        // #2634 M7: the caller matrix, the drop register, and the typed refusals of the signed
        // drop entry and the live absence probe (their happy paths are `m7.rs`'s fixture).
        expecting(plain("tools.caller_matrix", json!({}), None), 200),
        expecting(plain("tools.drop_register", json!({}), None), 200),
        expecting(
            plain(
                "tools.drop_sign",
                json!({
                    "toolkit_key": "parity_unknown",
                    "decision_ref": "018f3f7c-0000-7000-8000-0000000000ff",
                }),
                None,
            ),
            422,
        ),
        expecting(
            plain(
                "tools.absence_probe",
                json!({"toolkit_key": "parity_unknown"}),
                None,
            ),
            404,
        ),
        // ── the job-storage path and the tool-grant writer ────────────────────────────────
        // `storage.put` resolves the tenant's sealed MinIO profile for the in-memory backend
        // (`{"backend":"memory"}`, sealed in the fixture) and round-trips; `storage.get` samples
        // the typed miss, because the sweep's samples do not share rows. The binding writer and
        // `tools.resume|retire`
        // sample their typed refusals here: their happy paths are `tool_platform.rs`'s
        // fixture, and the transport invariant is that HTTP and MCP answer the same body.
        expecting(
            plain(
                "storage.put",
                json!({"name": "parity-object.txt", "body_base64": "cGFyaXR5"}),
                None,
            ),
            200,
        ),
        expecting(
            plain("storage.get", json!({"name": "parity-missing.txt"}), None),
            404,
        ),
        expecting(plain("architecture.reviews_list", json!({}), None), 200),
        expecting(plain("architecture.waivers_list", json!({}), None), 200),
        expecting(
            plain(
                "tool_bindings.list",
                json!({"run_id": "018f3f7c-0000-7000-8000-0000000000ff"}),
                None,
            ),
            200,
        ),
        // ── T13/T14 (#557): the bindings and the catalogue reads ──────────────────────────
        // The reads answer an empty page; the by-id and by-name refusals are the typed 404.
        expecting(plain("tools.list", json!({}), None), 200),
        // conveyor#2359 P9: the run-scoped progress read answers an empty page for a run with no
        // `tool.progress` events, so both transports return the same document.
        expecting(
            plain(
                "tools.progress",
                json!({"run_id": "018f3f7c-0000-7000-8000-0000000000ff"}),
                None,
            ),
            200,
        ),
        expecting(plain("toolkits.list", json!({}), None), 200),
        expecting(plain("tool_calls.list", json!({}), None), 200),
        expecting(plain("tool_bindings.list", json!({}), None), 200),
        expecting(
            plain(
                "tools.get",
                json!({"toolkit": "missing", "tool": "missing"}),
                None,
            ),
            404,
        ),
        // v1-p119-1 (#976): the contract check names a published tool; an unknown one is the
        // same typed 404 the catalogue reads answer.
        expecting(
            plain(
                "tools.contract_check",
                json!({"tool": "missing.missing", "observed": {}}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "tool_bindings.create",
                json!({
                    "toolkit_key": "parity_unknown",
                    "run_id": "018f3f7c-0000-7000-8000-0000000000ff",
                }),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "tool_bindings.update",
                json!({"id": "018f3f7c-0000-7000-8000-0000000000ff", "enabled": false}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "tool_bindings.retire",
                json!({"id": "018f3f7c-0000-7000-8000-0000000000ff"}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "tools.resume",
                json!({"resume_token": "parity-unknown", "input": {}}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "tools.retire",
                json!({
                    "toolkit_key": "parity_unknown",
                    "decision_ref": "018f3f7c-0000-7000-8000-0000000000ff",
                }),
                None,
            ),
            422,
        ),
        // ── T15 (#86): tool authoring and BYO ──────────────────────────────────────────────
        // The import and the manual draft are closed read operations against a destination
        // that is registered but never called here; both are writes whose rows are unique per
        // tenant. The prepared samples read a draft (or a promotion fixture) written before
        // each round, so a replay and an execution compare the same shape.
        expecting(
            plain(
                "toolkits.import_openapi",
                json!({
                    "key": "parity_import",
                    "title": "Parity import",
                    "base_url": "http://127.0.0.1:9",
                    "document": {
                        "openapi": "3.1.0",
                        "info": {"title": "parity", "version": "1.0.0"},
                        "paths": {
                            "/ping": {
                                "post": {
                                    "operationId": "ping",
                                    "requestBody": {
                                        "content": {
                                            "application/json": {
                                                "schema": {
                                                    "type": "object",
                                                    "properties": {"message": {"type": "string"}},
                                                    "required": ["message"],
                                                    "additionalProperties": false
                                                }
                                            }
                                        }
                                    },
                                    "responses": {"200": {"description": "ok"}}
                                }
                            }
                        }
                    }
                }),
                None,
            ),
            201,
        ),
        expecting(
            plain(
                "toolkits.register_mcp",
                json!({
                    "key": "parity_mcp",
                    "title": "Parity MCP",
                    "url": "http://127.0.0.1:9/mcp",
                    "auth_adapter": "none"
                }),
                None,
            ),
            201,
        ),
        // A registered OpenAPI source is not an MCP endpoint: discovery is a typed refusal.
        expecting(
            prepared_field("toolkits.discover_mcp", "source_id", None),
            422,
        ),
        expecting(
            plain(
                "tool_authoring.draft",
                json!({
                    "key": "parity_manual",
                    "title": "Parity manual",
                    "source": {
                        "kind": "openapi",
                        "key": "parity_manual",
                        "base_url": "http://127.0.0.1:9"
                    },
                    "operations": [{
                        "key": "ping",
                        "method": "POST",
                        "path": "/ping",
                        "input_schema": {
                            "type": "object",
                            "properties": {"message": {"type": "string"}},
                            "required": ["message"],
                            "additionalProperties": false
                        }
                    }]
                }),
                None,
            ),
            201,
        ),
        expecting(
            prepared_field("tool_authoring.validate", "draft_id", None),
            200,
        ),
        {
            let mut sample = plain("tool_authoring.test", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "draft_id": ctx.pop("tool_authoring.test"),
                    "replay": {
                        "operation": "ping",
                        "request": {"message": "hello"},
                        "response": {"status": 200, "body": {}}
                    }
                })
            });
            sample.prepare = true;
            expecting(sample, 200)
        },
        {
            let mut sample = plain("tool_authoring.review", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "draft_id": ctx.pop("tool_authoring.review"),
                    "decision": "approve"
                })
            });
            sample.prepare = true;
            expecting(sample, 200)
        },
        // The default policy opens one human gate; round B opens one for its own fresh draft.
        {
            let mut sample = plain("tools.publish", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "draft_id": ctx.pop("tools.publish"),
                    "binding_id": ctx.pop("tools.publish.binding")
                })
            });
            sample.prepare = true;
            expecting(sample, 200)
        },
        // A promotion names a development project with an approved review; the fixture writes
        // both before each round.
        {
            let mut sample = plain("tool_authoring.promote", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "toolkit_id": ctx.pop("toolkit_id"),
                    "development_project_id": ctx.pop("development_project_id")
                })
            });
            sample.prepare = true;
            expecting(sample, 200)
        },
        // The registered-destination dispatch is the broker's arm: a direct caller is refused.
        expecting(
            plain(
                "tools.dispatch",
                json!({
                    "source_id": "00000000-0000-0000-0000-000000000000",
                    "toolkit_key": "parity",
                    "tool_key": "ping",
                    "destination": {"kind": "openapi", "method": "POST", "path": "/ping"},
                    "arguments": {}
                }),
                None,
            ),
            403,
        ),
        // ── T9: the architecture capability (#81) ─────────────────────────────────────────
        // Reads anchored on rows the fixture/prepare writes; writes on a fresh row per round.
        expecting(plain("architecture.artifacts_list", json!({}), None), 200),
        expecting(on_prepared("architecture.artifacts_get", None), 200),
        expecting(on_prepared("architecture.artifacts_entries", None), 200),
        expecting(on_prepared("architecture.artifacts_links", None), 200),
        expecting(
            plain("architecture.repository_search", json!({}), None),
            200,
        ),
        expecting(plain("architecture.profile_get", json!({}), None), 200),
        expecting(on_prepared("architecture.board_get", None), 200),
        expecting(
            plain(
                "architecture.board_list",
                json!({"kind": "architecture_board"}),
                None,
            ),
            200,
        ),
        expecting(on_prepared("architecture.contracts_get", None), 200),
        expecting(plain("architecture.contracts_list", json!({}), None), 200),
        expecting(plain("architecture.maturity_list", json!({}), None), 200),
        expecting(plain("architecture.skills_list", json!({}), None), 200),
        {
            // #526: an artefact names its project and its standard type; the prepare step seeds
            // both, and the sample carries them.
            let mut sample = plain("architecture.artifacts_create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "project_id": ctx.pop("architecture.artifacts_create.project"),
                    "artifact_type_id": ctx.pop("architecture.artifacts_create.type"),
                    "phase_code": "preliminary",
                    "plateau": "psa",
                    "artifact_kind": "catalog",
                    "title": format!("Parity artefact {}", Uuid::now_v7().simple()),
                    "entries": [{ "axis_a": "parity", "value": "present" }],
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = on_prepared("architecture.artifacts_update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("architecture.artifacts_update"),
                    "title": "Parity artefact updated",
                })
            });
            expecting(sample, 200)
        },
        expecting(
            on_prepared("architecture.artifacts_approve", Some("\"1\"")),
            200,
        ),
        expecting(
            on_prepared("architecture.artifacts_supersede", Some("\"1\"")),
            201,
        ),
        {
            // The legacy row (no type) retires against its approved typed replacement; both
            // were approved by the prepare step, so both rest at version 2.
            let mut sample = plain("architecture.artifacts_retire", json!({}), Some("\"2\""));
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("architecture.artifacts_retire.target"),
                    "replaced_by_id": ctx.pop("architecture.artifacts_retire.replacement"),
                    "reason": "parity: legacy untyped row retired against its typed replacement",
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("architecture.artifacts_link", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "from_artifact_id": ctx.pop("architecture.artifacts_link"),
                    "to_artifact_id": ctx.pop("architecture.artifacts_link"),
                    "kind": "reuse",
                })
            });
            expecting(sample, 200)
        },
        {
            // The key is unique per (tenant, key), so it is minted per ROUND. The payload names
            // a non-empty phase set and keeps every mandatory Preliminary type: `profile_tailor`
            // refuses an empty phase set and a profile that subtracts `artifact_type.mandatory`.
            let mut sample = plain("architecture.profile_tailor", json!({}), None);
            sample.input = Box::new(|_ctx: &Ctx| {
                json!({
                    "key": format!("parity-adm-{}", Uuid::now_v7().simple()),
                    "name": "Parity tailored ADM",
                    "phase_set": ["preliminary"],
                    "artifact_requirements": {
                        "preliminary": {
                            "psa": [
                                "principles_catalog",
                                "principle_derivation",
                                "principle_realization"
                            ]
                        }
                    },
                    "contract_kinds": {},
                })
            });
            expecting(sample, 200)
        },
        // #1593's iteration family: the empty body is the deterministic schema boundary.
        expecting(
            plain("architecture.iterations_create", json!({}), None),
            422,
        ),
        expecting(
            plain("architecture.iterations_focus_clear", json!({}), None),
            422,
        ),
        expecting(
            plain("architecture.iterations_focus_set", json!({}), None),
            422,
        ),
        expecting(plain("architecture.iterations_get", json!({}), None), 422),
        expecting(plain("architecture.iterations_list", json!({}), None), 422),
        {
            let mut sample = plain("architecture.board_open", json!({}), None);
            sample.input = Box::new(|_ctx: &Ctx| {
                json!({
                    "kind": "architecture_board",
                    "key": format!("parity-board-{}", Uuid::now_v7().simple()),
                    "name": "Parity Board",
                    "charter": "parity charter",
                    "commissioning_authority": "parity programme",
                    "decision_limits": { "approval": "parity" },
                    "members": [{ "role": "parity architect" }],
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = plain("architecture.board_decide", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "body_id": ctx.pop("architecture.board_decide"),
                    "decision": "approved",
                })
            });
            expecting(sample, 201)
        },
        // T19F: an unknown body is the deterministic refusal on both transports; the sitting's
        // lifecycle is exercised by the meetings_binding suite.
        expecting(
            plain(
                "architecture.board_sit_open",
                json!({
                    "body_id": uuid::Uuid::nil(),
                    "subject_kind": "contract",
                    "subject_id": uuid::Uuid::nil(),
                    "list_id": uuid::Uuid::nil(),
                }),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "architecture.board_sit_decide",
                json!({
                    "body_id": uuid::Uuid::nil(),
                    "meeting_id": uuid::Uuid::nil(),
                    "agenda_item_id": uuid::Uuid::nil(),
                }),
                None,
            ),
            404,
        ),
        {
            let mut sample = plain("architecture.contracts_request", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "project_id": ctx.pop("architecture.contracts_request"),
                    "kind": "delivery_contract",
                    "phase_code": "f",
                    "title": "Parity delivery contract",
                    "purpose": "parity contract",
                    "scope": "parity delivery",
                    "review_date": "2027-01-15",
                })
            });
            expecting(sample, 201)
        },
        // U4: the act now names the published standing delegation. The sample is the boundary
        // refusal (the field is absent); the full approval has its own suite (`programme_close`).
        expecting(
            on_prepared("architecture.contracts_approve", Some("\"1\"")),
            422,
        ),
        expecting(
            on_prepared("architecture.contracts_supersede", Some("\"1\"")),
            200,
        ),
        {
            let mut sample = plain("architecture.phases_advance", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "project_id": ctx.pop("architecture.phases_advance"),
                    "phase_code": "preliminary",
                })
            });
            // Phase advance is gated by the approved `architecture.phases_advance` approval
            // the prepare step seeds for this project and Preliminary; the store resolves it by
            // project+phase (no call-level id needed by MCP), so both transports compare the
            // real successful advance response.
            expecting(sample, 200)
        },
        {
            let mut sample = plain("architecture.reviews_record", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "project_id": ctx.pop("architecture.reviews_record"),
                    "contract_id": ctx.pop("architecture.reviews_record"),
                    "level": "compliant",
                })
            });
            // U4: the review names the standing delegation; without it the boundary refuses.
            expecting(sample, 422)
        },
        {
            // The read of the review `seed_arch_review` wrote: one row, fresh per round, so the
            // body the two transports compare is a real execution against a real review.
            let mut sample = plain("architecture.reviews_get", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.pop("architecture.reviews_get")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("architecture.reviews_waive", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "review_id": ctx.pop("architecture.reviews_waive"),
                    "owner_user_id": ctx.alice_user,
                    "reason": "parity waiver",
                    "reassessment_at": "2027-01-31T00:00:00Z",
                })
            });
            // U4: the seeded review cites no standing delegation (and its requester is the
            // actor), so the waiver is refused before it is written. The refusal is the parity.
            expecting(sample, 409)
        },
        expecting(
            plain(
                "architecture.maturity_assess",
                json!({
                    "stage": "baseline",
                    "scores": [
                        {"key": "architecture_process", "score": 3},
                        {"key": "architecture_development", "score": 3},
                        {"key": "business_linkage", "score": 3},
                        {"key": "senior_management", "score": 3},
                        {"key": "operating_unit_participation", "score": 3},
                        {"key": "architecture_communication", "score": 3},
                        {"key": "it_security", "score": 3},
                        {"key": "architecture_governance", "score": 3},
                        {"key": "investment_strategy", "score": 3},
                    ],
                }),
                None,
            ),
            201,
        ),
        {
            let mut sample = plain("architecture.maturity_plan", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "project_id": ctx.pop("architecture.maturity_plan"),
                    "milestones": ["M1 — the baseline is measured"],
                })
            });
            expecting(sample, 201)
        },
        {
            // #3154 P1: the duplicate group is removed against its retained twin. Erasing stays
            // with a person, so the sweep runs it on an approval for exactly this group.
            let mut sample = plain("architecture.assessments_remove", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "assessment_id": ctx.pop("architecture.assessments_remove.duplicate"),
                    "reason": "parity: duplicate of the retained group",
                })
            });
            expecting(sample, 200)
        },
        expecting(
            plain(
                "architecture.skills_assess",
                json!({
                    "role": "Architect",
                    "job_key": "architect",
                    "scores": [
                        {"key": "general", "score": 4},
                        {"key": "business", "score": 4},
                        {"key": "architecture", "score": 4},
                        {"key": "programme_management", "score": 4},
                        {"key": "it_knowledge", "score": 4},
                        {"key": "technical", "score": 4},
                        {"key": "legal", "score": 4},
                    ],
                }),
                None,
            ),
            201,
        ),
        // ── T19 (#606): the meetings family ────────────────────────────────────────────────
        // An unknown id is the deterministic refusal on both transports; the meeting tests own
        // the aggregate's lifecycle. `schedule` refuses before the list lookup because the type
        // has no policy to create.
        expecting(plain("meetings.list", json!({"limit": 5}), None), 200),
        expecting(plain("meetings.type_list", json!({}), None), 200),
        expecting(
            plain("meetings.type_get", json!({"id": uuid::Uuid::nil()}), None),
            404,
        ),
        expecting(
            plain(
                "meetings.get",
                json!({"meeting_id": uuid::Uuid::nil()}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "meetings.open",
                json!({"meeting_id": uuid::Uuid::nil()}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "meetings.invite",
                json!({
                    "meeting_id": uuid::Uuid::nil(),
                    "participant_kind": "app_user",
                    "participant_id": alice,
                    "seat": "member"
                }),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "meetings.respond",
                json!({
                    "meeting_id": uuid::Uuid::nil(),
                    "participant_kind": "app_user",
                    "participant_id": alice,
                    "response": "accepted"
                }),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "meetings.agenda_add",
                json!({
                    "meeting_id": uuid::Uuid::nil(),
                    "resolved_kind": "approval",
                    "resolved_id": uuid::Uuid::nil(),
                    "evidence_refs": []
                }),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "meetings.position",
                json!({
                    "meeting_id": uuid::Uuid::nil(),
                    "agenda_item_id": uuid::Uuid::nil(),
                    "participant_kind": "app_user",
                    "participant_id": alice,
                    "stance": "approve",
                    "surface": "web"
                }),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "meetings.defer",
                json!({
                    "meeting_id": uuid::Uuid::nil(),
                    "agenda_item_id": uuid::Uuid::nil(),
                    "reason": "parity"
                }),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "meetings.close_item",
                json!({
                    "meeting_id": uuid::Uuid::nil(),
                    "agenda_item_id": uuid::Uuid::nil()
                }),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "meetings.close",
                json!({"meeting_id": uuid::Uuid::nil()}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "meetings.minutes_publish",
                json!({
                    "meeting_id": uuid::Uuid::nil(),
                    "approval_id": uuid::Uuid::nil(),
                    "title": "Parity",
                    "lines": []
                }),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "meetings.schedule",
                json!({
                    "title": "Parity",
                    "list_id": uuid::Uuid::nil(),
                    "meeting_type_key": "parity_unknown",
                    "convener_kind": "app_user",
                    "convener_id": alice
                }),
                None,
            ),
            422,
        ),
    ];

    out.extend(spine_samples());
    out.extend(ladder_samples());
    out.extend(pm_samples());
    out.extend(authoring_samples());
    out.extend(kata_samples());

    for sample in &mut out {
        if matches!(
            sample.name,
            "tenants.update_settings" | "members.set_role" | "departments.create" | "jobs.retry"
        ) {
            sample.prepare = true;
        }
        if matches!(
            sample.name,
            "actions.list"
                | "actions.describe"
                | "me.get"
                | "tenants.get"
                | "members.list"
                | "departments.list"
                | "jobs.list"
                | "schedules.list"
                | "events.list"
                | "licences.get"
                | "runs.list"
                | "approvals.list"
                | "notifications.list"
                | "requirements.list"
                | "governed_assets.list"
                | "principles.list"
                | "principles.list_conflicts"
                | "decisions.list"
                | "card_types.list"
                | "catalogues.list"
                | "search.query"
                | "trace_links.list"
                | "project_requests.list"
                | "programmes.list"
                | "stakeholders.list"
                | "models.get"
                | "models.list"
                | "models.compare"
                | "models.traceability"
                | "models.gaps"
                | "models.impact"
                | "models.completeness"
                | "models.render"
                | "models.export_xmi"
                | "model_elements.list"
                | "model_relationships.list"
                | "model_views.list"
                | "model_views.get"
                | "fixtures.echo"
                | "inference_calls.list"
                | "inference_usage.report"
                | "service_endpoint.get"
                | "prompt_audits.check"
                | "prompt_findings.list"
                | "analyse.video"
        ) {
            sample.deterministic = true;
        }
    }
    // ── T4: the kanban coach (SPEC_V2 §6.2, issue #75) ────────────────────────────────────
    // The coach's behaviour is proved by `crates/actions/tests/coach.rs`; these four samples
    // prove that both transports answer an unknown run/interruption with the SAME body. A real
    // interruption needs a failed run and a coach card per round, which this sweep's fixture
    // does not carry — and the refusal path still runs the schema, the declared scopes and the
    // /mcp RBAC filter, which is what transport parity means here.
    out.extend([
        expecting(
            plain("coach.interrupt", json!({"run_id": Uuid::now_v7()}), None),
            404,
        ),
        expecting(
            plain(
                "coach.triage",
                json!({
                    "interruption_id": Uuid::now_v7(),
                    "triage_class": "transient",
                    "confidence": 0.9,
                    "narrative": "parity",
                }),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "coach.remedy",
                json!({"interruption_id": Uuid::now_v7()}),
                None,
            ),
            404,
        ),
        expecting(
            plain(
                "coach.escalate",
                json!({"interruption_id": Uuid::now_v7(), "reason": "parity"}),
                None,
            ),
            404,
        ),
    ]);
    out
}

/// T3's PM samples (SPEC_V2 §6.1, §5.4, §8.4; #74), in their own frame for the same stack
/// reason as [`spine_samples`]. The sample contract is unchanged.
///
/// Every sample names the fixture's `pm` binding. The mutating ones create their own project (or
/// read a prepared one) so each round is a real execution rather than a replay of the previous
/// round's refusal; `pm.plan` needs an approved charter gate and `pm.close` an approved closure
/// gate, both prepared as a SECOND principal's decision.
fn pm_samples() -> Vec<Sample> {
    vec![
        {
            // The PM's view of a prepared, chartered project: project, charter, WBS, baselines
            // and gates. A read, but prepared per round because its gates and baselines are.
            let mut sample = plain("pm.get", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({ "project_id": ctx.pop("pm.get") }));
            expecting(sample, 200)
        },
        {
            // The key is unique per (tenant, key), so both it and the title (which derives it
            // when absent) are minted per ROUND.
            let mut sample = plain("pm.charter", json!({}), None);
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "job_binding_id": ctx.pm_binding_id,
                    "key": format!("PMC-{}", Uuid::now_v7().simple()),
                    "title": format!("Parity PM charter {}", Uuid::now_v7().simple()),
                    "charter": "Parity charter body",
                })
            });
            expecting(sample, 201)
        },
        {
            // A prepared project whose charter gate is APPROVED: the WBS and the scope baseline
            // are written, and the baseline gate is opened for a second principal to decide.
            let mut sample = plain("pm.plan", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "job_binding_id": ctx.pm_binding_id,
                    "project_id": ctx.pop("pm.plan"),
                    "wbs": [{ "kind": "phase", "title": "Parity phase" }],
                })
            });
            expecting(sample, 201)
        },
        {
            // The §10.4 `pm.baseline` name shares `plan_project`: a prepared project with an
            // approved charter gate writes the WBS and scope baseline and opens the baseline gate.
            let mut sample = plain("pm.baseline", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "job_binding_id": ctx.pm_binding_id,
                    "project_id": ctx.pop("pm.baseline"),
                    "wbs": [{ "kind": "phase", "title": "Parity baseline phase" }],
                })
            });
            expecting(sample, 201)
        },
        {
            // SPEC_V2 §5.4: an evidence-less gate needs a recorded waiver reason. The prepared
            // project already carries the live delivery contract and its Phase-G review.
            let mut sample = plain("pm.route_gate", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "job_binding_id": ctx.pm_binding_id,
                    "project_id": ctx.pop("pm.route_gate"),
                    "gate": "design",
                    "kind": "pm",
                    "evidence": [],
                    "evidence_waiver": "parity: the live contract is the gate's evidence",
                })
            });
            expecting(sample, 201)
        },
        {
            // A prepared project whose closure gate is APPROVED but names an absent asset:
            // U4's close gate refuses `closure_asset_missing` before the status moves. The
            // refusal is the parity; the conformant close has its own suite (`programme_close`).
            let mut sample = plain("pm.close", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "job_binding_id": ctx.pm_binding_id,
                    "project_id": ctx.pop("pm.close"),
                    "closure": "Parity closure narrative",
                })
            });
            expecting(sample, 409)
        },
        // Sampled at the validation boundary: the report needs the PM's `narrative`, so an
        // empty wire document is the same refusal on both transports.
        plain("pm.status", json!({}), None),
        {
            // A prepared APPROVED baseline on a prepared project: the change register item and
            // its gate are the only path that advances a baseline (D-T1-3).
            let mut sample = plain("changes.request", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "job_binding_id": ctx.pm_binding_id,
                    "project_id": ctx.pop("changes.request"),
                    "baseline_id": ctx.pop("changes.request.baseline"),
                    "title": "Parity change",
                    "body": "Parity change rationale",
                    "impact": {"scope": "the parity change moves one deliverable"},
                })
            });
            expecting(sample, 201)
        },
    ]
}

/// T2's decision-ladder samples, in their own frame for the same stack reason as
/// [`spine_samples`]. The sample contract is unchanged.
/// A T17 authoring intake for the parity samples.
async fn seed_parity_authoring_intake(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    scoped(pg, ctx, async |conn| {
        store::authoring::intake_create_tx(
            conn,
            ctx.tenant,
            ctx.alice_user,
            "We need a Parity department",
            &json!([]),
        )
        .await
        .expect("authoring intake")
        .id
    })
    .await
}

/// A draft department and the approved human `authoring.review` gate naming it.
async fn seed_parity_authoring_draft(pg: &support::Pg, ctx: &Ctx) -> (Uuid, Uuid) {
    let intake = seed_parity_authoring_intake(pg, ctx).await;
    let asset = scoped(pg, ctx, async move |conn| {
        store::authoring::asset_draft_tx(
            conn,
            ctx.tenant,
            ctx.alice_user,
            intake,
            "department",
            &format!("parity-dept-{}", Uuid::now_v7().simple()),
            &json!({"name": format!("Parity department {}", Uuid::now_v7().simple())}),
            &[],
        )
        .await
        .expect("authoring draft")
        .id
    })
    .await;
    let approval = scoped(pg, ctx, async move |conn| {
        let approval = store::approval::insert_approval_tx(
            conn,
            ctx.tenant,
            &store::approval::NewApproval {
                run_id: None,
                card_id: None,
                project_id: None,
                eval_id: None,
                gate: "authoring.review".to_owned(),
                kind: "gate".to_owned(),
                required_decisions: 1,
                requested_by: None,
                expires_at: None,
                callback_url: None,
                correlation_id: None,
                meta: json!({"target": asset.to_string()}),
            },
        )
        .await
        .expect("authoring.review gate");
        store::approval::record_decision_tx(
            conn,
            ctx.tenant,
            approval.id,
            &conveyor_domain::Decision::approve(ctx.alice_user),
            false,
        )
        .await
        .expect("approve the authoring.review gate");
        approval.id
    })
    .await;
    (asset, approval)
}

/// The tenant-asset authoring family (SPEC_V2 §5.7/§10.4, T17 #87): intake → draft → review →
/// publish, plus the asset read. Each prepare builds its own rows per round; the review gate is
/// a fixture, its identity is what the action reads (the refusal paths live in
/// `crates/actions/tests/authoring.rs` and `asset_review.rs`).
fn authoring_samples() -> Vec<Sample> {
    vec![
        expecting(
            plain(
                "authoring.intake",
                json!({"brief": "Parity intake: publish one department"}),
                None,
            ),
            201,
        ),
        expecting(plain("authoring.intakes", json!({"limit": 50}), None), 200),
        {
            let mut sample = plain("authoring.draft", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "intake_id": ctx.pop("authoring.draft"),
                    "kind": "department",
                    "key": format!("parity-dept-{}", Uuid::now_v7().simple()),
                    "payload": {"name": "Parity department"},
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = plain("authoring.review", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "asset_id": ctx.pop("authoring.review.asset"),
                    "approval_id": ctx.pop("authoring.review.approval"),
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("authoring.publish", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"asset_id": ctx.pop("authoring.publish.asset")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("authoring.assets", json!({"limit": 50}), None);
            sample.prepare = true;
            expecting(sample, 200)
        },
        {
            let mut sample = plain("authoring.draft_catalogue", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "intake_id": ctx.pop("authoring.draft_catalogue"),
                    "actor_id": ctx.alice_user,
                })
            });
            expecting(sample, 201)
        },
        // #3771: an unknown artifact is refused 404 on both transports; the promotion branches
        // live in `authoring_assistant.rs`.
        expecting(
            plain(
                "authoring.promote_source",
                json!({"artifact_id": Uuid::now_v7()}),
                None,
            ),
            404,
        ),
    ]
}

/// The kata loop (SPEC_V2 §6.3, §12 T5): open → observe/analyse → propose → measure → adopt →
/// close, plus the two reads. The prepares build the state each action's gate reads (a pinned
/// instrument and split, a pre-registered prediction, a measured candidate, a human adoption
/// gate decided by a SECOND principal); the refusal paths live in kata_gate.rs.
fn kata_samples() -> Vec<Sample> {
    // The union keeps main's six-Gets loop as `kata_samples`' siblings inside `samples()`;
    // these three are the lane's extension of it, so each is sampled exactly once.
    vec![
        {
            let mut sample = plain("kata.propagate", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "kata_id": ctx.pop("kata.propagate"),
                    "target_ref": {"kind": "job", "id": "parity"},
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = plain("kata.close", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "kata_id": ctx.pop("kata.close"),
                    "outcome": "kept",
                    "reason": "the measurement held",
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("kata.list", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|_ctx: &Ctx| json!({"limit": 50}));
            expecting(sample, 200)
        },
    ]
}

fn ladder_samples() -> Vec<Sample> {
    vec![
        // ── T2 decision ladder (SPEC_V2 §7, §10.3–§10.4) ────────────────────────────────
        {
            // The authored option set family (v1-w1c-4): the case is unique per execution,
            // because one tenant set per (kind, gate, origin) is the table's contract.
            let mut sample = plain("decision_options.create", json!({}), None);
            sample.input = Box::new(|_: &Ctx| {
                json!({
                    "kind": format!("parity.options.{}", Uuid::now_v7().simple()),
                    "gate": "parity_gate_options",
                    "options": [
                        {"key": "allow", "label": "Allow"},
                        {"key": "review", "label": "Review", "criteria": "a person decides"},
                        {"key": "refuse", "label": "Refuse"}
                    ]
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = on_prepared("decision_options.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("decision_options.update"),
                    "options": [
                        {"key": "allow", "label": "Allow"},
                        {"key": "refuse", "label": "Refuse"}
                    ]
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = on_prepared("decision_options.publish", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.pop("decision_options.publish")}));
            expecting(sample, 200)
        },
        {
            // The library's third option is hidden; the two-visible floor still holds.
            let mut sample = plain("decision_options.refine", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "entry_id": ctx.pop("decision_options.refine.entry"),
                    "hidden": true,
                    "approval_id": ctx.pop("decision_options.refine.approval")
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("decision_options.get", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|_: &Ctx| json!({"kind": "parity.options.get", "gate": "parity_gate"}));
            expecting(sample, 200)
        },
        {
            // The case is unique per execution: one policy per (kind, gate) is the table's
            // contract, and round B executes rather than replays.
            let mut sample = plain("decision_policies.create", json!({}), None);
            sample.input = Box::new(|_: &Ctx| {
                json!({
                    "kind": format!("parity.create.{}", Uuid::now_v7().simple()),
                    "gate": "parity_gate_create",
                    "threshold": 0.8,
                    "fail_policy": "closed",
                    "action": "block"
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = on_prepared("decision_policies.update", Some("\"1\""));
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("decision_policies.update"), "threshold": 0.7}),
            );
            expecting(sample, 200)
        },
        expecting(plain("decision_policies.list", json!({}), None), 200),
        {
            let mut sample = plain("refinements.publish", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "policy_id": ctx.pop("refinements.publish"),
                    "threshold_override": 0.5,
                    "approval_id": ctx.pop("refinements.publish.approval")
                })
            });
            expecting(sample, 200)
        },
        expecting(plain("refinements.list", json!({}), None), 200),
        expecting(
            plain(
                "laya_configs.create",
                json!({"model_ref": "jev-latest"}),
                None,
            ),
            201,
        ),
        expecting(plain("laya_configs.list", json!({}), None), 200),
        {
            // A read: it resolves the policy/config rows and returns the document and its
            // hash. Each round seeds its own policy (the kind embeds the row id), and the
            // document carries no id, so the two rounds answer identically.
            let mut sample = plain("ladder.prepare", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                let policy = ctx.pop("ladder.prepare.policy");
                json!({
                    "kind": format!("parity.prepare.{}", policy.as_str().unwrap_or_default()),
                    "gate": "parity_gate",
                    "question": "Is the case ready?",
                    "input": {"subject": "parity"}
                })
            });
            expecting(sample, 200)
        },
        // Sampled at the validation boundary: an empty wire document is a 422 on both
        // transports. The success path needs a configured laya and its own suites.
        plain("laya.classify", json!({}), None),
        {
            // No completed replay carries the key, so the L1 path answers
            // `422 laya_call_unverified` and writes nothing — the same body on both transports.
            let mut sample = plain("ladder.evaluate", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                let policy = ctx.pop("ladder.evaluate.policy");
                json!({
                    "kind": format!("parity.evaluate.{}", policy.as_str().unwrap_or_default()),
                    "gate": "parity_gate",
                    "input": {"subject": "parity"},
                    "laya_key": "parity-laya-never-called"
                })
            });
            expecting(sample, 422)
        },
        {
            let mut sample = plain("ladder.record", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                let policy = ctx.pop("ladder.record.policy");
                json!({
                    "rung": "rule",
                    "kind": format!("parity.record.{}", policy.as_str().unwrap_or_default()),
                    "gate": "parity_gate",
                    "answer": "pass",
                    "outcome": "accepted",
                    "confidence": 1.0
                })
            });
            expecting(sample, 201)
        },
        expecting(plain("ladder.list", json!({}), None), 200),
        {
            let mut sample = plain("ladder.apply_draft", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "document_id": ctx.pop("ladder.apply_draft.document"),
                    "card_id": ctx.pop("ladder.apply_draft.card"),
                    "decision_id": ctx.pop("ladder.apply_draft.decision")
                })
            });
            expecting(sample, 200)
        },
    ]
}

/// T1's plan-spine samples, in their own frame: the main `samples` vec literal is already
/// large enough that one more group of closures overflows the test thread's stack in a debug
/// build. The sample contract is unchanged.
fn spine_samples() -> Vec<Sample> {
    vec![
        // ── T1 plan spine (SPEC_V2 §5.1, §5.3–§5.5, §8.2, §8.3) ─────────────────────────
        {
            let mut sample = plain("wbs.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "project_id": ctx.pop("wbs.create"),
                    "kind": "deliverable",
                    "title": format!("Parity node {}", Uuid::now_v7().simple()),
                })
            });
            expecting(sample, 201)
        },
        expecting(on_prepared("wbs.get", None), 200),
        {
            let mut sample = on_prepared("wbs.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("wbs.update"),
                    "title": format!("Renamed {}", Uuid::now_v7().simple()),
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("wbs.list", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"project_id": ctx.pop("wbs.list")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("wbs.dependencies_set", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("wbs.dependencies_set"),
                    "edges": [{"to": ctx.pop("wbs.dependencies.set.to"), "kind": "needs"}],
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("wbs.dependencies_list", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"id": ctx.pop("wbs.dependencies_list")}));
            expecting(sample, 200)
        },
        expecting(
            plain(
                "programme_definition_jobs.set",
                json!({"jobs": [
                    {"key": "parity_sro", "title": "Parity SRO", "family": "programme governance"},
                    {"key": "parity_bcm", "title": "Parity BCM", "family": "programme governance"},
                    {"key": "parity_sponsoring_group", "title": "Parity Sponsoring Group", "family": "programme governance"},
                    {"key": "parity_board", "title": "Parity Board", "family": "programme governance"}
                ]}),
                None,
            ),
            200,
        ),
        {
            let mut sample = plain("baselines.take", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"project_id": ctx.pop("baselines.take")}));
            expecting(sample, 201)
        },
        expecting(on_prepared("baselines.get", None), 200),
        {
            let mut sample = plain("baselines.list", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"project_id": ctx.pop("baselines.list")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("registers.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "project_id": ctx.pop("registers.create"),
                    "kind": "risk",
                    "title": format!("Parity risk {}", Uuid::now_v7().simple()),
                    "probability": "medium",
                    "impact": 3,
                    "owner_job_id": ctx.org_job_id,
                    "review_at": "2026-12-01",
                    "links": {
                        "cards": [],
                        "requirements": [{"kind": "objective", "ref": "parity"}],
                        "decisions": []
                    },
                })
            });
            expecting(sample, 201)
        },
        expecting(on_prepared("registers.get", None), 200),
        {
            let mut sample = on_prepared("registers.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("registers.update"),
                    "status": "mitigated",
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("registers.list", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"project_id": ctx.pop("registers.list")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("risks.dashboard", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"project_id": ctx.pop("risks.dashboard")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("project_dependencies.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "from_project": ctx.pop("dep.create.from"),
                    "to_project": ctx.pop("dep.create.to"),
                    "kind": "blocks",
                })
            });
            expecting(sample, 201)
        },
        expecting(on_prepared("project_dependencies.delete", None), 200),
        {
            let mut sample = plain("project_dependencies.list", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "project_id": ctx.pop("project_dependencies.list")
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("portfolio.in_flight", json!({}), None);
            sample.prepare = true;
            expecting(sample, 200)
        },
        {
            // `portfolio.key` is unique per tenant, so it is minted per ROUND.
            let mut sample = plain("portfolios.create", json!({}), None);
            sample.input = Box::new(|_: &Ctx| {
                let suffix = Uuid::now_v7().simple().to_string();
                json!({
                    "key": format!("parity-{suffix}"),
                    "name": format!("Parity portfolio {suffix}"),
                })
            });
            sample
        },
        on_prepared("portfolios.get", None),
        {
            let mut sample = on_prepared("portfolios.update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("portfolios.update"),
                    "name": format!("Renamed portfolio {}", Uuid::now_v7().simple()),
                })
            });
            sample
        },
        plain("portfolios.list", json!({"limit": 10}), None),
        // #1308 (U10): the coach queue and the lesson reads. The queue and the list are empty
        // pages on this tenant; the get names an absent id and both lanes answer 404 alike.
        plain("coach.list", json!({"limit": 10}), None),
        plain("lessons.list", json!({"limit": 10}), None),
        expecting(
            plain("lessons.get", json!({"lesson_id": Uuid::now_v7()}), None),
            404,
        ),
        {
            let mut sample = plain("tranches.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "programme_id": ctx.pop("tranches.create"),
                    "number": 0,
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = plain("tranches.review", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("tranches.review"),
                    "decision": "continue",
                    "evidence": {},
                })
            });
            expecting(sample, 422)
        },
        {
            let mut sample = plain("tranches.list", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"programme_id": ctx.pop("tranches.list")}));
            expecting(sample, 200)
        },
        {
            let mut sample = on_prepared("tranches.retire", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("tranches.retire"),
                    "reason": "parity retirement",
                })
            });
            expecting(sample, 200)
        },
        {
            // #526 (U5c): a paused tranche resumes ONLY under its approved human
            // `tranche.resume` gate naming it. Prepare builds that gate fresh per round; the
            // refusal paths (wrong gate, pending, machine-only) live in `spine_gates`.
            let mut sample = plain("tranches.resume", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "tranche_id": ctx.pop("tranches.resume.tranche"),
                    "approval_id": ctx.pop("tranches.resume.approval"),
                    "note": "parity resume",
                })
            });
            expecting(sample, 200)
        },
        {
            // conveyor#3728: a closed tranche reopens to planned under its approved
            // `tranche.reopen` gate naming it. Prepare builds the gate fresh per round; the
            // refusal paths live in `tranche_reopen`.
            let mut sample = plain("tranches.reopen", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "tranche_id": ctx.pop("tranches.reopen.tranche"),
                    "approval_id": ctx.pop("tranches.reopen.approval"),
                    "reason": "parity reopen",
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("benefits.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "programme_id": ctx.pop("benefits.create"),
                    "reference": "BEN-PARITY",
                    "capabilities": ["delivery"],
                    "operational_area": "delivery",
                })
            });
            expecting(sample, 422)
        },
        expecting(on_prepared("benefits.get", None), 200),
        // T20 U7 (#1194): a benefit with no RACI `A` and no change-chain seat refuses with the
        // server's own code; the seeded fixture has neither, so both transports agree.
        expecting(on_prepared("benefits.accountable_seat", None), 409),
        {
            let mut sample = plain("benefits.list", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"programme_id": ctx.pop("benefits.list")}));
            expecting(sample, 200)
        },
        {
            // §8.3: the readings a realization cites. The seeded profile is deliberately bare,
            // so this asserts the measurement surface, not the profile's completeness.
            let mut sample = plain("benefits.measure", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "benefit_id": ctx.pop("benefits.measure"),
                    "kind": "baseline",
                    "target_value": 8.0,
                    "actual_value": 14.0,
                    "unit": "hours",
                    "method": "parity baseline reading",
                    "measured_at": "2026-11-01T00:00:00Z",
                    "evidence": {"ref": "parity-baseline-reading"},
                })
            });
            expecting(sample, 201)
        },
        {
            // The read-back `benefits.measure` claims: the same list over both transports.
            let mut sample = plain("benefits.measurement_list", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"benefit_id": ctx.pop("benefits.measurement_list")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("benefits.link", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "programme_id": ctx.pop("benefits.link.programme"),
                    "benefit_id": ctx.pop("benefits.link.benefit"),
                    "output_ref": "parity output",
                    "capability_ref": "parity capability",
                    "operational_outcome": "parity outcome",
                })
            });
            expecting(sample, 422)
        },
        // The benefit-on-benefit edge: the empty body is the deterministic schema boundary.
        expecting(plain("benefits.dependency_add", json!({}), None), 422),
        expecting(plain("benefits.dependency_list", json!({}), None), 422),
        {
            let mut sample = on_prepared("benefits.retire", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("benefits.retire"),
                    "reason": "parity retirement",
                })
            });
            expecting(sample, 200)
        },
        expecting(plain("metrics.threshold_get", json!({}), None), 200),
        expecting(
            plain(
                "metrics.threshold_update",
                json!({"level": "C0", "metrics": {"runs.total": 0.0}}),
                None,
            ),
            200,
        ),
        expecting(plain("metrics.maturity", json!({}), None), 200),
        expecting(plain("metrics.flow", json!({}), None), 200),
        expecting(plain("metrics.reconciliation", json!({}), None), 200),
        expecting(
            plain("metrics.usage", json!({"level": "tenant"}), None),
            200,
        ),
        expecting(plain("metrics.job", json!({}), None), 422),
        expecting(
            plain(
                "metrics.reconcile",
                json!({"period_start": "2099-01-01", "period_end": "2099-01-01", "billing_rollup": {"rows": []}}),
                None,
            ),
            200,
        ),
        {
            let mut sample = plain("metrics.programme", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"programme_id": ctx.pop("metrics.programme")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("cadences.create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "programme_id": ctx.pop("cadences.create"),
                    "kind": "pi",
                    "period": format!("PI-{}", Uuid::now_v7().simple()),
                    "tranche_id": ctx.pop("cadences.create.tranche"),
                    "starts_on": "2026-01-05",
                    "ends_on": "2026-01-16",
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = plain("cadences.list", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"programme_id": ctx.pop("cadences.list")}));
            expecting(sample, 200)
        },
        expecting(
            plain(
                "cadences.materialise",
                json!({"id": uuid::Uuid::nil(), "list_id": uuid::Uuid::nil()}),
                None,
            ),
            404,
        ),
        {
            // The plan gate's opening call: a pending approval on a fresh PI cadence. A decision
            // is a person's second act and is covered by `pi_plan_approval`; parity needs the
            // surface both transports share, not a second decision path.
            let mut sample = plain("cadences.approve_plan", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"cadence_id": ctx.pop("cadences.approve_plan")}));
            expecting(sample, 200)
        },
        // ── #526: the demo credit and the retro/lesson memory ────────────────────────────
        // Each sample prepares its own row per round, so both directions execute against a
        // real precondition rather than replaying the other transport's answer.
        {
            let mut sample = plain("cadences.credit_demo", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "cadence_id": ctx.pop("cadences.credit_demo"),
                    "deliverable_id": ctx.pop("cadences.credit_demo"),
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = plain("cadences.credit_list", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"cadence_id": ctx.pop("cadences.credit_list")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("retros.record_findings", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "cadence_id": ctx.pop("retros.record_findings"),
                    "findings": [
                        {"key": "F-1", "statement": "the parity deploy took four tries"},
                    ],
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("retros.close", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| json!({"cadence_id": ctx.pop("retros.close")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("programme_lessons.propose", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "programme_id": ctx.pop("programme_lessons.propose"),
                    "cadence_id": ctx.pop("programme_lessons.propose"),
                    "finding_key": "F-1",
                    // The lesson now carries a tenant-wide statement fingerprint, so each
                    // round's statement is minted fresh (like the other creating samples).
                    "statement": format!(
                        "accept the increment with its evidence {}",
                        Uuid::now_v7().simple()
                    ),
                    "evidence": ["parity:retro:note", "parity:retro:run"],
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = plain("programme_lessons.list", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"programme_id": ctx.pop("programme_lessons.list")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("stakeholders.profile_create", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "programme_id": ctx.pop("stakeholders.profile_create"),
                    "name": format!("Parity group {}", Uuid::now_v7().simple()),
                })
            });
            expecting(sample, 201)
        },
        {
            let mut sample = on_prepared("stakeholders.profile_update", Some("\"1\""));
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "id": ctx.pop("stakeholders.profile_update"),
                    "support_level": "high",
                })
            });
            expecting(sample, 200)
        },
        {
            let mut sample = plain("stakeholders.profile_list", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "programme_id": ctx.pop("stakeholders.profile_list")
                })
            });
            expecting(sample, 200)
        },
        // ── the MSP edit/delete surface (#305) ──────────────────────────────────────────
        // The seeded benefit has no baseline/target/method/owner, so an edit reaches the
        // completeness rule and both transports must refuse identically.
        {
            let mut sample = on_prepared("benefits.update", Some("\"1\""));
            sample.input = Box::new(
                |ctx: &Ctx| json!({"id": ctx.pop("benefits.update"), "category": "efficiency"}),
            );
            expecting(sample, 422)
        },
        expecting(on_prepared("benefits.delete", Some("\"1\"")), 204),
        {
            let mut sample = plain("benefits.link_list", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"programme_id": ctx.pop("benefits.link_list")}));
            expecting(sample, 200)
        },
        expecting(on_prepared("benefits.unlink", Some("\"1\"")), 204),
        {
            let mut sample = plain("benefits.transition_list", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"programme_id": ctx.pop("benefits.transition_list")}));
            expecting(sample, 200)
        },
        {
            let mut sample = plain("benefits.transition_upsert", json!({}), None);
            sample.prepare = true;
            sample.input = Box::new(|ctx: &Ctx| {
                json!({
                    "benefit_id": ctx.pop("benefits.transition_upsert"),
                    "baseline_measured_at": "2026-11-17T00:00:00Z",
                    "readiness": {"state": "ready"},
                })
            });
            expecting(sample, 200)
        },
        expecting(on_prepared("tranches.update", Some("\"1\"")), 200),
        expecting(on_prepared("tranches.delete", Some("\"1\"")), 204),
        {
            let mut sample = plain("tranches.review_list", json!({}), None);
            sample.prepare = true;
            sample.input =
                Box::new(|ctx: &Ctx| json!({"programme_id": ctx.pop("tranches.review_list")}));
            expecting(sample, 200)
        },
        expecting(on_prepared("cadences.update", Some("\"1\"")), 200),
        expecting(on_prepared("cadences.delete", Some("\"1\"")), 204),
        expecting(on_prepared("wbs.delete", Some("\"1\"")), 204),
        expecting(on_prepared("registers.delete", Some("\"1\"")), 204),
        expecting(
            on_prepared("stakeholders.profile_delete", Some("\"1\"")),
            204,
        ),
    ]
}

/// Seed one audit and one finding for the S16 reads/decision samples, on the caller's tenant.
async fn seed_prompt_audit(pg: &support::Pg, ctx: &Ctx) -> (Uuid, Uuid) {
    scoped(pg, ctx, async |conn| {
        let audit_id: Uuid = sqlx::query_scalar(
            "INSERT INTO prompt_audit (tenant_id, target_model, prompt_ref, status, finding_count)
             VALUES ($1, 'parity-model', 'prompt_audit@1', 'succeeded', 1) RETURNING id",
        )
        .bind(ctx.tenant_id)
        .fetch_one(&mut *conn)
        .await
        .expect("seed prompt audit");
        let finding_id: Uuid = sqlx::query_scalar(
            "INSERT INTO prompt_audit_finding
                 (tenant_id, audit_id, location, evidence, pattern, why_obsolete, confidence, action)
             VALUES ($1, $2, 'copilot:SYSTEM_PROMPT', 'parity evidence', '1a', 'parity', 'low', 'flag')
             RETURNING id",
        )
        .bind(ctx.tenant_id)
        .bind(audit_id)
        .fetch_one(&mut *conn)
        .await
        .expect("seed prompt finding");
        (audit_id, finding_id)
    })
    .await
}

/// The XMI document `models.import_xmi` is sampled with: the smallest ArchiMate exchange
/// document that exercises the codec — two concepts, one relationship, ids that are **not**
/// UUIDs (so the v5 mapping runs) and no out-of-profile construct.
const IMPORTED_XMI: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<model xmlns="http://www.opengroup.org/xsd/archimate/3.0/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" identifier="m-parity">
  <name xml:lang="en">Parity import</name>
  <elements>
    <element identifier="id-actor" xsi:type="BusinessActor"><name xml:lang="en">Imported actor</name></element>
    <element identifier="id-component" xsi:type="ApplicationComponent"><name xml:lang="en">Imported component</name></element>
  </elements>
  <relationships>
    <relationship identifier="id-serving" source="id-actor" target="id-component" xsi:type="ServingRelationship"/>
  </relationships>
</model>
"#;

/// CONTRACT §6: an internal invocation carries the precondition as the reserved `_version`
/// input member (the executor strips it before validation). HTTP uses `If-Match`; the
/// MCP tool has no header per action, so it uses `_version`.
///
/// A numeric value is a row `version`; **any other value is forwarded verbatim as a string**,
/// which the engine reads as `Precondition::Tag` — the path a table with no `version` column
/// requires. No action declares one since migration 0011 dropped the two that did.
fn mcp_input(input: &Value, precondition: Option<&str>) -> Value {
    let Some(raw) = precondition else {
        return input.clone();
    };
    let mut input = input.clone();
    if let Ok(version) = raw.trim_matches('"').parse::<i64>() {
        input["_version"] = json!(version);
    } else {
        input["_version"] = json!(raw);
    }
    input
}

/// Strip the transport's own fields, plus `actions.list.generated_at` (the manifest is
/// generated per call and is not part of the contract).
fn normalise(name: &str, body: Value) -> Value {
    let mut body = support::strip_transport(body);
    if name == "actions.list"
        && let Some(output) = body.get_mut("output").and_then(Value::as_object_mut)
    {
        output.remove("generated_at");
    }
    body
}

/// The fixture board every board sample addresses: one project, its five lanes and one
/// "anchor" card the deterministic `cards.get` reads.
async fn board_fixture(
    running: &support::Running,
    pg: &support::Pg,
) -> (String, String, HashMap<&'static str, String>, String) {
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    // The whole-map clear is safe HERE and only here: no test in this binary asserts on a
    // cached matrix, so emptying it cannot break a concurrent assertion. Any test that does
    // assert on the cache must use `matrix::clear_cache_for(tenant)` instead — the global
    // hook racing a per-tenant assertion is what made `board.rs`'s TTL test flaky.
    conveyor_actions::board::matrix::clear_cache();

    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "Parity board", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = created["output"]["id"]
        .as_str()
        .expect("project id")
        .to_owned();
    let (_, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    let board_id = view["output"]["boards"][0]["id"]
        .as_str()
        .expect("board id")
        .to_owned();
    let (_, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    let mut lanes = HashMap::new();
    for row in board["output"]["lists"].as_array().expect("lists") {
        lanes.insert(
            match row["list"]["kind"].as_str().expect("kind") {
                "intake" => "intake",
                "active" => "active",
                "waiting" => "waiting",
                "done" => "done",
                "archive" => "archive",
                other => panic!("unknown lane kind {other}"),
            },
            row["list"]["id"].as_str().expect("lane id").to_owned(),
        );
    }
    let active = lanes["active"].clone();
    let (status, anchor) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": active,
                "name": "Anchor",
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{anchor}");
    let anchor_card = anchor["output"]["id"].as_str().expect("card id").to_owned();
    (project_id, board_id, lanes, anchor_card)
}

/// The model graph every model sample is anchored on.
struct ModelFixture {
    model_id: String,
    element_ids: Vec<String>,
    view_id: String,
    object_ids: Vec<String>,
    revision_ids: Vec<String>,
}

/// Invoke one fixture action as alice and return its `output`, asserting it was created.
async fn fixture_output(
    running: &support::Running,
    action: &str,
    input: Value,
    if_match: Option<&str>,
) -> Value {
    let (status, body) = running
        .invoke(action, "dev:alice", input, if_match, None, None)
        .await;
    assert_eq!(status, 201, "{action}: {body}");
    body["output"].clone()
}

/// Build one ArchiMate model with three elements, a relationship, a view with two drawn
/// objects, a connector and TWO published revisions — once, before the loop.
///
/// The deterministic samples read this graph from both transports, so it must not change
/// shape between them; the loop's create samples may add rows to it, never remove one. The
/// second publish follows one more element, so `models.compare {from: 1, to: 2}` reports a
/// real addition rather than two identical documents.
async fn model_fixture(running: &support::Running, project_id: &str) -> ModelFixture {
    let model = fixture_output(
        running,
        "models.create",
        json!({
            "project_id": project_id,
            "title": "Parity model",
            "language": "archimate",
            "language_version": "3.2",
        }),
        None,
    )
    .await;
    let model_id = model["id"].as_str().expect("model id").to_owned();

    let mut element_ids = Vec::new();
    for (kind, name) in [
        ("application_component", "Parity component"),
        ("application_service", "Parity service"),
    ] {
        let element = fixture_output(
            running,
            "model_elements.create",
            json!({"model_id": model_id, "kind": kind, "name": name}),
            None,
        )
        .await;
        element_ids.push(element["id"].as_str().expect("element id").to_owned());
    }

    let relationship = fixture_output(
        running,
        "model_relationships.create",
        json!({
            "model_id": model_id,
            "kind": "serving",
            "source_id": element_ids[0],
            "target_id": element_ids[1],
        }),
        None,
    )
    .await;
    let relationship_id = relationship["id"]
        .as_str()
        .expect("relationship id")
        .to_owned();

    let view = fixture_output(
        running,
        "model_views.create",
        json!({"model_id": model_id, "kind": "archimate_view", "name": "Parity view"}),
        None,
    )
    .await;
    let view_id = view["id"].as_str().expect("view id").to_owned();

    let mut object_ids = Vec::new();
    for (index, element) in element_ids.iter().enumerate() {
        let object = fixture_output(
            running,
            "view_objects.create",
            json!({
                "view_id": view_id,
                "element_id": element,
                "bounds": {"x": 20 * index, "y": 20, "w": 120, "h": 60},
                "position": index,
            }),
            None,
        )
        .await;
        object_ids.push(object["id"].as_str().expect("object id").to_owned());
    }
    fixture_output(
        running,
        "view_connections.create",
        json!({
            "view_id": view_id,
            "relationship_id": relationship_id,
            "source_object_id": object_ids[0],
            "target_object_id": object_ids[1],
        }),
        None,
    )
    .await;

    let first = fixture_output(
        running,
        "models.publish",
        json!({"id": model_id}),
        Some("\"1\""),
    )
    .await;
    let element = fixture_output(
        running,
        "model_elements.create",
        json!({"model_id": model_id, "kind": "data_object", "name": "Parity data"}),
        None,
    )
    .await;
    element_ids.push(element["id"].as_str().expect("element id").to_owned());
    let second = fixture_output(
        running,
        "models.publish",
        json!({"id": model_id}),
        Some("\"2\""),
    )
    .await;

    ModelFixture {
        model_id,
        element_ids,
        view_id,
        object_ids,
        revision_ids: vec![
            first["revision_id"]
                .as_str()
                .expect("revision id")
                .to_owned(),
            second["revision_id"]
                .as_str()
                .expect("revision id")
                .to_owned(),
        ],
    }
}

/// The PUBLISHED process `processes.get` reads from both transports, built once before the
/// loop with SQL (a read fixture must not depend on the surface it anchors).
///
/// Its one step is a legal template (`{{card.id}}` is a `card` root), so the frozen shape is the
/// same one a real publish would carry.
async fn process_fixture(pg: &support::Pg, tenant: TenantId, tenant_id: Uuid) -> String {
    let key = format!("parity-published-{}", Uuid::now_v7().simple());
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the process fixture");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title, description, status, version, lock_version)
         VALUES ($1, $2, 'Parity process', 'the parity process', 'published', 1, 1)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(&key)
    .fetch_one(&mut *tx)
    .await
    .expect("the published process fixture");
    sqlx::query(
        "INSERT INTO process_step (tenant_id, process_id, position, action, input_template)
         VALUES ($1, $2, 1, 'cards.claim', $3)",
    )
    .bind(tenant_id)
    .bind(id)
    .bind(json!({"id": "{{card.id}}"}))
    .execute(&mut *tx)
    .await
    .expect("the process fixture's step");
    tx.commit().await.expect("commit the process fixture");
    id.to_string()
}

/// The stable eval the deterministic eval reads are anchored on: one version holding two cases
/// and one metric, built once before the loop through the store.
///
/// It is built with the store and not with the surface it anchors, and it is never re-pointed,
/// so `evals.get`, `eval_versions.get`, `eval_versions.list` and `eval_cases.list` each execute
/// on BOTH transports against one unchanged instrument — execution against execution, not a
/// replay of one stored response.
async fn eval_fixture(pg: &support::Pg, tenant: TenantId) -> (String, String) {
    let name = format!("Parity anchor eval {}", Uuid::now_v7().simple());
    let schema = json!({});
    let tags = vec!["anchor".to_owned()];
    let attachments = json!([]);
    let meta = json!({});
    let grader = json!({ "kind": "exact" });

    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the eval fixture");
    let eval = store::eval::insert_eval_tx(
        &mut tx,
        tenant,
        &store::eval::NewEval {
            name: name.as_str(),
            purpose: "parity anchor",
            subject_kind: "completions",
            entry_action: "completions.create",
            model_ref: None,
            prompt_ref: None,
            inputs_schema: &schema,
            trace_source: "synthesized",
            created_by: None,
        },
    )
    .await
    .expect("the eval fixture");
    let version = store::eval::create_version_tx(&mut tx, tenant, eval.id, None)
        .await
        .expect("the eval fixture's version");
    for index in 0..2 {
        let input = format!("Anchor case {index}");
        store::eval::insert_case_tx(
            &mut tx,
            tenant,
            &store::eval::NewEvalCase {
                version_id: version.id,
                input: &input,
                tags: &tags,
                expected: None,
                attachments: &attachments,
                source: "handwritten",
                gold_provenance: "human_written",
                gold_model: None,
                meta: &meta,
            },
        )
        .await
        .expect("an anchor case");
    }
    store::eval::insert_metric_tx(
        &mut tx,
        tenant,
        &store::eval::NewEvalMetric {
            version_id: version.id,
            key: "pass",
            role: "quality",
            kind: "binary",
            better: "higher",
            label: "pass",
            unit: None,
            grader_kind: "programmatic",
            grader: &grader,
            rubric: None,
            ordinal: 0,
        },
    )
    .await
    .expect("the anchor metric");
    tx.commit().await.expect("commit the eval fixture");
    (eval.id.to_string(), version.id.to_string())
}

/// The stable benchmark suite and two graded runs the deterministic benchmark reads anchor on.
///
/// The suite mirrors the hashed artifact at two instances; the two runs are graded in opposite
/// directions, so `benchmark_runs.compare` sees one discordant pair and returns a real p-value.
async fn benchmark_fixture(pg: &support::Pg, tenant: TenantId) -> (String, String, String) {
    use conveyor_store::benchmark::{CaseOutcome, NewRun, SeedDocument, SeedInstance};

    fn instance(id: &str) -> SeedInstance {
        SeedInstance {
            instance_id: id.to_owned(),
            repo: "django/django".to_owned(),
            base_commit: "0".repeat(40),
            image: format!("registry.example.com:5000/swebench/{id}@sha256:abc"),
            problem_statement: "parity".to_owned(),
            oracle_files: vec!["django/core.py".to_owned()],
            gold_patch: "diff --git a/x b/x\n".to_owned(),
            test_patch: "diff --git a/t b/t\n".to_owned(),
            fail_to_pass: vec!["tests/test_core.py::test_fix".to_owned()],
            pass_to_pass: vec!["tests/test_core.py::test_keep".to_owned()],
            eval_script: "#!/bin/bash\necho parity\n".to_owned(),
            parser: "parse_log_django".to_owned(),
        }
    }

    let doc = SeedDocument {
        schema: 1,
        slug: "parity-bench-v1".to_owned(),
        dataset: "SWE-bench/SWE-bench_Verified".to_owned(),
        dataset_revision: "parity".to_owned(),
        swebench_version: "5.0.2".to_owned(),
        parser_version: "swebench-5.0.2".to_owned(),
        image_lock_sha256: "parity-lock".to_owned(),
        seed_sha256: "parity-seed".to_owned(),
        instances: vec![instance("repo__a-1"), instance("repo__b-2")],
    };
    let ids = vec!["repo__a-1".to_owned(), "repo__b-2".to_owned()];

    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the benchmark fixture");
    let (suite, _) = store::benchmark::seed_suite_tx(&mut tx, tenant, &doc)
        .await
        .expect("an anchor suite");
    let mut runs = Vec::new();
    for (index, (first, second)) in [("resolved", "unresolved"), ("unresolved", "resolved")]
        .into_iter()
        .enumerate()
    {
        let run = store::benchmark::create_run_tx(
            &mut tx,
            tenant,
            &NewRun {
                suite_id: suite.id,
                arm: if index == 0 { "gold" } else { "baseline" },
                subject_kind: "suite",
                capability_agent_id: None,
                process_id: None,
                subject_version: None,
                label: if index == 0 {
                    "control-gold"
                } else {
                    "control-empty"
                },
                options: &json!({ "concurrency": 2 }),
                instance_ids: &ids,
            },
        )
        .await
        .expect("an anchor run");
        let detail = json!({ "anchor": true });
        for (instance, verdict) in [("repo__a-1", first), ("repo__b-2", second)] {
            store::benchmark::finalise_case_tx(
                &mut tx,
                tenant,
                run.id,
                instance,
                &CaseOutcome {
                    produce_status: "ok",
                    patch: Some("diff --git a/x b/x\n"),
                    patch_sha256: None,
                    verdict,
                    attempts: 1,
                    seconds: None,
                    sandbox_ref: None,
                    log_document_id: None,
                    detail: &detail,
                },
            )
            .await
            .expect("a graded anchor case");
        }
        store::benchmark::refresh_run_counts_tx(&mut tx, tenant, run.id)
            .await
            .expect("anchor counts");
        // A graded anchor is a finished run: `benchmark_runs.trend` reads the succeeded page, and
        // a run left `queued` would make that sample an empty page proving nothing. `control_ok`
        // stays NULL — these are not control arms, so no control refusal applies.
        store::benchmark::finish_run_tx(&mut tx, tenant, run.id, "succeeded", None, None)
            .await
            .expect("an anchor run reaches its terminal status");
        runs.push(run.id.to_string());
    }
    tx.commit().await.expect("commit the benchmark fixture");
    (suite.id.to_string(), runs[0].clone(), runs[1].clone())
}

#[test]
fn every_registered_action_returns_the_same_body_over_http_and_mcp() {
    // The registry-wide future is large; `block_on` polls it on the test thread, whose default
    // stack overflows once every action has a sample. Run the whole test on an explicit thread.
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(64 * 1024 * 1024)
        .enable_all()
        .build()
        .expect("parity runtime");
    runtime.block_on(async {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = support::Stub::start().await;
    support::set_env(support::STUB_ENV, &stub.base);
    // S17: `benchmark_runs.start` refuses 503 unless the sandbox namespace is configured. The
    // samples never reach a cluster — the run is only queued.
    support::set_env("SANDBOX_NAMESPACE", "swe-bench");
    // S09's external displays: every service resolves to the same stub, whose catch-all answers any path.
    for service in [
        "coding",
        "strata_rag",
        // #1725 S11: the inspection passthrough.
        "webscraper",
    ] {
        support::set_env(
            &format!("CONVEYOR_EXTERNAL_{}_URL", service.to_ascii_uppercase()),
            &stub.base,
        );
    }
    // The catalogue services are tenant BYO rows: S10's copilot tier (`llm_medium`) and #1725
    // S10's video submit/poll transport resolve from these rows, never from the environment.
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &stub.base, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "video_gen", &stub.base, None).await;
    // #3209 v2: the video transport requires the tenant's sealed `video_gen.token`; the sample
    // exercises the submit -> poll -> result transport against the stub, so seal the credential.
    support::seal_tenant_secret(&pg, seeded.tenant, "video_gen.token", "parity-video-credential")
        .await;
    // `documents.ingest` pushes to `strata_ingest`; the same stub answers its 202 with one queued job.
    support::set_env("CONVEYOR_STRATA_INGEST_URL", &stub.base);
    // `storage.put` round-trips on object_store's in-memory backend; nothing leaves the process.
    support::set_env("CONVEYOR_S3_BACKEND", "memory");
    support::seal_minio_profile(&pg, seeded.tenant).await;
    let running = support::Running::start(&pg).await;
    let mut mcp = support::Mcp::connect(&running, "dev:alice").await;
    // S06c: a task-capable action answers with a task, which rmcp refuses to a client that did
    // not declare the extension at `initialize` (-32021). One extra session, same principal.
    let mut tasks_mcp = support::Mcp::connect_with_capabilities(
        &running,
        "dev:alice",
        json!({"extensions": {"io.modelcontextprotocol/tasks": {}}}),
    )
    .await;

    let (project_id, board_id, lanes, anchor_card) = board_fixture(&running, &pg).await;
    // #2609: `projects.execute` starts the tenant's published start process; give the tenant
    // one so the task-capable sample exercises a real start on both transports.
    support::publish_start_process(&running, "dev:alice").await;

    // S08's portfolio actions validate codes against the tenant's catalogue: a
    // `deliverable_kind`, a `milestone_kind` and a `capability`. `seed::catalogue` seeds the
    // board vocabulary only, so these three are seeded here with an explicit tenant id.
    for (kind, code) in [
        ("deliverable_kind", "report"),
        ("milestone_kind", "milestone"),
        ("capability", "billing"),
    ] {
        sqlx::query(
            "INSERT INTO catalogue_entry (tenant_id, kind, code, label, is_active)
             VALUES ($1, $2, $3, $3, true)
             ON CONFLICT (tenant_id, kind, code) DO NOTHING",
        )
        .bind(seeded.tenant_id)
        .bind(kind)
        .bind(code)
        .execute(&pg.super_pool)
        .await
        .expect("seed a portfolio catalogue entry");
    }

    // S08 Part B's model graph, built once: the deterministic reads below execute it on both
    // transports against this one unchanged model.
    let model = model_fixture(&running, &project_id).await;

    // S11's published process, built once: `processes.get` executes on both transports
    // against this one unchanged row.
    let process_id = process_fixture(&pg, seeded.tenant, seeded.tenant_id).await;

    // S19's anchor instrument, built once: every deterministic eval read executes on both
    // transports against this unchanged eval and version.
    let (eval_id, eval_version_id) = eval_fixture(&pg, seeded.tenant).await;

    // S17's anchor suite and two graded runs, built once: the deterministic benchmark reads
    // execute on both transports against unchanged rows.
    let (benchmark_suite_id, benchmark_run_a, benchmark_run_b) =
        benchmark_fixture(&pg, seeded.tenant).await;

    // S15's capability anchor, built once: an unbound capability makes `knowledge.query` a
    // deterministic empty-hit read on both transports without a strata call.
    let capability_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'parity', 'Parity', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the parity capability");
    // One executor spec on it, stable for the whole run: `capability_agents.get` executes twice
    // against this unchanged row, and the edit sample gets its own fresh row per round.
    let capability_agent_id: Uuid = sqlx::query_scalar(
        // A process_agent must name its process (0035's CHECK); this anchor is a generic
        // executor, so it declares the tool-agent role.
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, max_iterations,
              timeout_secs)
         VALUES ($1, $2, 'parity-anchor', 'tool_agent', 'active', 'local-llm', 'agent@1',
                 8, 300)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the parity capability agent");
    let capability_agent_id = capability_agent_id.to_string();
    let capability_id = capability_id.to_string();

    // T0's organisation anchor (SPEC_V2 §4): rows no sample re-points. Inserted as the superuser
    // with explicit tenant ids, exactly like the other anchors above.
    let org_industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name)
         VALUES ($1, 'software', 'Software') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the parity industry");
    // #3154 P2: the skills assessment sample names the seeded `architect` job_catalogue row.
    sqlx::query(
        "INSERT INTO job_catalogue
             (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, 'architect', $2, 'architecture', 'Architect', 'active', '{}'::jsonb)",
    )
    .bind(seeded.tenant_id)
    .bind(org_industry)
    .execute(&pg.super_pool)
    .await
    .expect("seed the parity architect job");
    let org_department: Uuid = sqlx::query_scalar(
        "INSERT INTO department (tenant_id, name, industry_id, ordinal, is_primary)
         VALUES ($1, 'delivery', $2, 1, true) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(org_industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the parity department");
    let org_job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue
             (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, 'parity_job', $2, 'engineering', 'Parity job', 'active',
                 '{\"charter\":\"parity\"}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(org_industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the parity job");
    sqlx::query(
        "INSERT INTO job_department (tenant_id, job_id, department_id, ordinal, is_primary)
         VALUES ($1, $2, $3, 1, true)",
    )
    .bind(seeded.tenant_id)
    .bind(org_job)
    .bind(org_department)
    .execute(&pg.super_pool)
    .await
    .expect("seed the parity placement");
    let org_release_hash = "a".repeat(64);
    let org_release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3,
                 '{\"anatomy\":{\"charter\":\"parity\",\"limits\":{\"cost_budget_usd\":1.0}}}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(org_job)
    .bind(&org_release_hash)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the parity release");
    let org_binding: Uuid = sqlx::query_scalar(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot,
              capability_agent_id, executor_kind, status, meta)
         VALUES ($1, $2, $3, $4,
                 '{\"anatomy\":{\"charter\":\"parity\",\"limits\":{\"cost_budget_usd\":1.0}}}'::jsonb,
                 $5, 'internal_agent', 'active', '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(org_job)
    .bind(org_release)
    .bind(&org_release_hash)
    .bind(Uuid::parse_str(&capability_agent_id).expect("the capability agent id is a uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the parity binding");

    // T3's PM anchor (SPEC_V2 §6.1): the PM is a JOB, not a code path. An active `pm` catalogue
    // row, its published release and a `procedure` binding to the fixture process are what every
    // `pm.*` sample names; `assert_pm` reads exactly these three rows and refuses anything else.
    let pm_job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue
             (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, 'pm', $2, 'delivery', 'Project manager', 'active',
                 '{\"charter\":\"pm\"}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(org_industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the parity PM job");
    let pm_release_hash = "b".repeat(64);
    let pm_release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(pm_job)
    .bind(&pm_release_hash)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the parity PM release");
    let pm_binding: Uuid = sqlx::query_scalar(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot,
              process_id, executor_kind, status, meta)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'procedure', 'active', '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(pm_job)
    .bind(pm_release)
    .bind(&pm_release_hash)
    .bind(Uuid::parse_str(&process_id).expect("the fixture process id is a uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the parity PM binding");

    let bob_user = seed_member(&pg, &seeded, "bob").await;
    let ctx = Arc::new(Ctx {
        alice_user: seeded.user_id,
        bob_user,
        tenant: seeded.tenant,
        tenant_id: seeded.tenant_id,
        project_id,
        board_id,
        lanes,
        anchor_card,
        stub_base: stub.base.clone(),
        model_id: model.model_id,
        element_ids: model.element_ids,
        view_id: model.view_id,
        object_ids: model.object_ids,
        revision_ids: model.revision_ids,
        process_id,
        eval_id,
        eval_version_id,
        benchmark_suite_id,
        benchmark_run_a,
        benchmark_run_b,
        capability_id,
        capability_agent_id,
        industry_id: org_industry,
        department_id: org_department,
        org_job_id: org_job,
        org_release_id: org_release,
        org_binding_id: org_binding,
        pm_job_id: pm_job,
        pm_release_id: pm_release,
        pm_binding_id: pm_binding,
        job: Mutex::new(None),
        prepared: Mutex::new(HashMap::new()),
    });

    // T3's PM actions resolve the binding, the job and the job's status on EVERY call, and
    // `assert_pm` refuses anything but an active `pm` job with an active binding. Read the anchor
    // back through the same store calls so a wrong fixture shape fails here, once, rather than
    // as six identical 403s that parity would happily report as equal.
    scoped(&pg, &ctx, async |conn| {
        let binding = store::organisation::job_binding_get_tx(conn, ctx.tenant, ctx.pm_binding_id)
            .await
            .expect("the PM binding resolves");
        let job = store::organisation::job_get_tx(conn, ctx.tenant, binding.job_id)
            .await
            .expect("the PM job resolves");
        assert_eq!(job.id, ctx.pm_job_id, "the binding names the PM job");
        assert_eq!(job.job_key, "pm");
        assert_eq!(job.status, "active");
        assert_eq!(binding.release_id, ctx.pm_release_id);
        assert_eq!(binding.status, "active");
        assert_eq!(binding.executor_kind, "procedure");
    })
    .await;

    // S09 §5.6's sample needs a stored document per round, created here rather than in `prepare`: prepare is
    // reachable with SQL alone, and a document with verifiable bytes is not. The tenant's upstream token is a
    // secret like any other.
    fixture_output(
        &running,
        "secrets.create",
        json!({"name": "strata_ingest.token", "value": "parity-ingest-token"}),
        None,
    )
    .await;
    for title in ["Parity ingest A", "Parity ingest B"] {
        let document = fixture_output(
            &running,
            "documents.create",
            json!({
                "title": title,
                "content_type": "text/plain",
                "content_base64": "aGVsbG8gcGFyaXR5",
            }),
            None,
        )
        .await;
        ctx.push(
            "documents.ingest",
            Uuid::parse_str(document["id"].as_str().expect("a document id")).expect("a uuid"),
        );
    }

    // One inbox row for each person BEFORE the loop: `notifications.list` is deterministic,
    // so it is never prepared per round, and a page that forgot the caller would still look
    // plausible without the second address in the table.
    seed_delivery(&pg, ctx.tenant, ctx.alice_user, ctx.alice_user).await;
    seed_delivery(&pg, ctx.tenant, ctx.alice_user, ctx.bob_user).await;

    // The owner sees every tool their role holds (S4-D6: a tool a role cannot call is absent,
    // never listed-then-refused) — the registry's `admin` surface minus the nine cluster verbs:
    // they are the ops toolkit's operations, dispatched only through the broker under a run's
    // binding (#958); listing one would advertise a call the shared `invoke` refuses with
    // `403 internal_action`. It is NOT every registered action: `studio.propose` declares the
    // machine-only `studio:propose` scope (M5V §9.1: an AI job binding proposes, never a tenant
    // viewer), so the owner's list must not carry it.
    let tools = mcp.list_tools().await;
    let listed: BTreeSet<String> = tools["tools"]
        .as_array()
        .expect("tools[]")
        .iter()
        .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
        .collect();
    let owner_surface: BTreeSet<String> = conveyor_actions::registry::registry()
        .iter()
        .filter(|spec| spec.permits(conveyor_auth::Role::Admin))
        .filter(|spec| !conveyor_actions::ops::is_cluster_destination(spec.name.as_ref()))
        .map(|spec| spec.mcp_name())
        .collect();
    assert_eq!(
        listed, owner_surface,
        "the owner's tool list is exactly the admin surface"
    );
    assert!(
        !listed.contains("studio_propose"),
        "studio_propose is a machine binding's tool, never a tenant viewer's"
    );

    // The machine-scope door, positively: a tenant admin grants the MCP connector
    // `studio.propose` (the owner ruling — a stored grant may widen a machine inside the
    // floor), and the `kata_executor` service principal's `tools/list` then carries it. The
    // compiled MCP default deliberately does not include it, so the grant is what proves the
    // action is reachable on its own surface rather than absent from every one.
    let (status, granted) = running
        .invoke(
            "channels.policy_set",
            "dev:alice",
            json!({
                "channel_kind": "mcp",
                "entries": [{"action": "studio.propose", "allowed": true}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "the tenant admin grants studio.propose to the mcp channel: {granted}"
    );
    seed_machine_executor(&pg, &seeded, "svc").await;
    let mut machine_mcp = support::Mcp::connect(&running, "dev:svc").await;
    let machine_tools = machine_mcp.list_tools().await;
    let machine_listed: BTreeSet<String> = machine_tools["tools"]
        .as_array()
        .expect("tools[]")
        .iter()
        .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
        .collect();
    let mut machine_surface: BTreeSet<String> = conveyor_actions::channel::MCP_DEFAULT_ACTIONS
        .iter()
        .map(|name| name.replace('.', "_"))
        .collect();
    machine_surface.insert("studio_propose".to_owned());
    assert_eq!(
        machine_listed, machine_surface,
        "the machine's tools are the compiled MCP defaults plus the granted machine action"
    );
    assert!(
        machine_listed.contains("studio_propose"),
        "studio.propose must be listed for the machine role that holds it"
    );

    let registry_names: BTreeSet<&str> = conveyor_actions::registry::registry()
        .names()
        .into_iter()
        .collect();
    let samples = samples(&ctx);
    let sampled: BTreeSet<&str> = samples.iter().map(|sample| sample.name).collect();
    assert_eq!(
        sampled,
        registry_names,
        "every registered action needs a parity sample; missing {:?}, unknown {:?}",
        registry_names.difference(&sampled).collect::<Vec<_>>(),
        sampled.difference(&registry_names).collect::<Vec<_>>()
    );

    // #282/#283: a destructive action now runs only behind an approved gate, and `/mcp` has no
    // way to carry an approval id (`mcp.rs` passes `approval_id: None`). This sweep tests
    // TRANSPORT parity — the same body over both — and the gate has its own suite
    // (`destructive_gate.rs`), so the fixture seeds D34's earned waiver (an `auto` approver with
    // typed conditions and a future expiry) for every destructive action here. Without this the
    // sweep would compare a 403 (HTTP) with an `isError` (MCP) and prove nothing about the bodies.
    // The `ops.*` verbs are excluded on purpose: their samples assert the refusal a direct call
    // gets (the #958 closure for the cluster verbs, the unconfigured-client refusal for
    // `ops.git_ci_status`), so waiving their gate would prove nothing about the sample's subject.
    // A gate that stays with a person takes no waiver (#4717): the loop runs those samples on an
    // approval by persons instead.
    let mut tx = begin_scoped(&pg.owner, ctx.tenant)
        .await
        .expect("scope the earned waivers");
    for spec in conveyor_actions::registry::registry()
        .iter()
        .filter(|spec| spec.effect == conveyor_actions::Effect::Destructive)
        .filter(|spec| !spec.name.starts_with("ops."))
        .filter(|spec| !store::approval_policy::always_person(&spec.name))
    {
        seed_earned_waiver(&mut tx, ctx.tenant, &spec.name).await;
    }
    // WP-M6 (D3): the deck render pair declares an approval_target and enforces the
    // approval-policy gate itself; the parity sweep's subject is transport parity (the 200
    // body byte for byte), so admit both through the same earned waiver. The gate's own
    // scenarios live in `deck_policy.rs`.
    for action in ["decks.render", "produce.deck"] {
        seed_earned_waiver(&mut tx, ctx.tenant, action).await;
    }
    tx.commit().await.expect("commit the earned waivers");

    let mut checked = 0usize;
    // An action may be sampled more than once with different inputs (`tool_bindings.list`
    // samples the run-filtered and the unfiltered read), so coverage is the set of names
    // exercised, while `checked` counts the samples the loop ran.
    let mut checked_names: BTreeSet<&str> = BTreeSet::new();
    let total = registry_names.len();
    // The index is part of every idempotency key below. Two samples may name the same action
    // with different inputs (`tool_bindings.list` samples both the run-filtered and the
    // unfiltered read); a key built from the action name alone makes the second execution a
    // `409 idempotency-conflict` against the first instead of a sample.
    for (index, sample) in samples.into_iter().enumerate() {
        let spec = conveyor_actions::registry::registry()
            .get(sample.name)
            .unwrap_or_else(|| panic!("{} is not registered", sample.name));
        let tool = spec.mcp_name();

        // S06c: a task-capable action is the ONE deliberate divergence. `/mcp` returns
        // `resultType:"task"` whose taskId is the run, while HTTP returns the run itself; the
        // parity property is that both transports name the SAME run (and create-or-return makes
        // a replay re-attach to it rather than start a second execution).
        if spec.task_capable {
            if sample.prepare {
                prepare(&sample, &pg, &ctx).await;
            }
            let input = (sample.input)(&ctx);
            let precondition = sample.precondition(&ctx);
            let key = format!("task-a-{index}-{}", sample.name);
            let (status_h, http_body) = running
                .invoke(
                    sample.name,
                    "dev:alice",
                    input.clone(),
                    precondition.as_deref(),
                    Some(&key),
                    Some(&format!("rid-a-{index}-{}", sample.name)),
                )
                .await;
            let result = tasks_mcp
                .call(
                    &tool,
                    mcp_input(&input, precondition.as_deref()),
                    Some(&key),
                )
                .await;
            assert_eq!(
                result.get("resultType").and_then(serde_json::Value::as_str),
                Some("task"),
                "{} over MCP: {result}",
                sample.name
            );
            let task_id = result
                .get("taskId")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_else(|| panic!("{} returned no taskId: {result}", sample.name));
            let run_id = http_body["output"]["id"]
                .as_str()
                .unwrap_or_else(|| panic!("{} returned no run id: {http_body}", sample.name));
            assert_eq!(
                task_id, run_id,
                "{}: the task id and the HTTP run id must be the same run (HTTP {status_h})",
                sample.name
            );
            checked += 1;
            checked_names.insert(sample.name);
            continue;
        }

        if sample.deterministic {
            let input = (sample.input)(&ctx);
            let precondition = sample.precondition(&ctx);
            let (status_h, http_body) = running
                .invoke(
                    sample.name,
                    "dev:alice",
                    input.clone(),
                    precondition.as_deref(),
                    Some(&format!("det-http-{index}-{}", sample.name)),
                    Some(&format!("rid-h-{index}-{}", sample.name)),
                )
                .await;
            let result = mcp
                .call(
                    &tool,
                    mcp_input(&input, precondition.as_deref()),
                    Some(&format!("det-mcp-{index}-{}", sample.name)),
                )
                .await;
            let structured = structured_content(&result);
            assert_outcome(&sample, status_h, &result, &http_body);
            assert_eq!(
                normalise(sample.name, structured.clone()),
                normalise(sample.name, http_body.clone()),
                "independent execution: {} diverged (HTTP {status_h}):\nHTTP {http_body}\nMCP  {structured}",
                sample.name
            );
            checked += 1;
            checked_names.insert(sample.name);
            continue;
        }

        // A destructive action whose gate stays with a person runs on an approval that names the
        // exact target. A sample that prepares no row is refused on its input before the gate.
        let on_approval = sample.prepare
            && spec.effect == conveyor_actions::Effect::Destructive
            && store::approval_policy::always_person(sample.name);

        // Round A: HTTP executes, MCP replays.
        if sample.prepare {
            prepare(&sample, &pg, &ctx).await;
        }
        let input = (sample.input)(&ctx);
        let precondition = sample.precondition(&ctx);
        let key_a = format!("parity-a-{index}-{}", sample.name);
        let rid_a = format!("rid-a-{index}-{}", sample.name);
        let (status_a, http_a) = if on_approval {
            let approval = support::approved_gate(
                &pg,
                ctx.tenant,
                &running,
                "dev:alice",
                sample.name,
                &input,
            )
            .await;
            let mut headers = vec![("idempotency-key", key_a.as_str()), ("x-request-id", rid_a.as_str())];
            headers.extend(precondition.as_deref().map(|version| ("if-match", version)));
            running
                .http(
                    reqwest::Method::POST,
                    &format!("/api/actions/{}/invocations", sample.name),
                    Some("dev:alice"),
                    &headers,
                    Some(json!({"input": input, "approval_id": approval})),
                )
                .await
        } else {
            running
                .invoke(
                    sample.name,
                    "dev:alice",
                    input.clone(),
                    precondition.as_deref(),
                    Some(&key_a),
                    Some(&rid_a),
                )
                .await
        };
        let result_a = mcp
            .call(
                &tool,
                mcp_input(&input, precondition.as_deref()),
                Some(&key_a),
            )
            .await;
        let structured_a = structured_content(&result_a);
        if !person_decides(&sample, status_a, &http_a, &structured_a) {
            assert_outcome(&sample, status_a, &result_a, &http_a);
            assert_eq!(
                normalise(sample.name, structured_a.clone()),
                normalise(sample.name, http_a.clone()),
                "round A: {} diverged (HTTP {status_a}):\nHTTP {http_a}\nMCP  {structured_a}",
                sample.name
            );
        }

        // Round B: MCP executes, HTTP replays. An action on a gate that stays with a person cannot
        // be executed over MCP with an approval: the `/mcp` envelope carries no approval id. For
        // those this round compares the refusal without an approval, which writes nothing.
        if sample.prepare {
            prepare(&sample, &pg, &ctx).await;
        }
        let input = (sample.input)(&ctx);
        let precondition = sample.precondition(&ctx);
        let key_b = format!("parity-b-{index}-{}", sample.name);
        let executed_before = executions(&pg, &ctx, sample.name).await;
        let result_b = mcp
            .call(
                &tool,
                mcp_input(&input, precondition.as_deref()),
                Some(&key_b),
            )
            .await;
        let structured_b = structured_content(&result_b);
        let (status_b, http_b) = running
            .invoke(
                sample.name,
                "dev:alice",
                input,
                precondition.as_deref(),
                Some(&key_b),
                Some(&format!("rid-b-{index}-{}", sample.name)),
            )
            .await;
        if on_approval {
            // An act that is itself the person's decision is refused over MCP for that reason.
            let closed = conveyor_actions::person_decision::MCP_CLOSED_ACTS.contains(&sample.name);
            let over_mcp = if closed {
                conveyor_actions::person_decision::REFUSED
            } else {
                "approval_required"
            };
            assert_eq!(status_b, 403, "{} without an approval: {http_b}", sample.name);
            assert_eq!(http_b["type"], "approval_required", "{}: {http_b}", sample.name);
            assert_eq!(result_b["isError"], true, "{}: {result_b}", sample.name);
            assert_eq!(structured_b["type"], over_mcp, "{} over MCP: {result_b}", sample.name);
            assert_eq!(
                executions(&pg, &ctx, sample.name).await,
                executed_before,
                "{} wrote nothing in either call",
                sample.name
            );
            if !closed {
                assert_eq!(
                    normalise(sample.name, structured_b.clone()),
                    normalise(sample.name, http_b.clone()),
                    "round B: {} diverged (HTTP {status_b}):\nMCP  {structured_b}\nHTTP {http_b}",
                    sample.name
                );
            }
        } else if !person_decides(&sample, status_b, &http_b, &structured_b) {
            assert_outcome(&sample, status_b, &result_b, &http_b);
            assert_eq!(
                normalise(sample.name, structured_b.clone()),
                normalise(sample.name, http_b.clone()),
                "round B: {} diverged (HTTP {status_b}):\nMCP  {structured_b}\nHTTP {http_b}",
                sample.name
            );
        }
        checked += 1;
        checked_names.insert(sample.name);
    }
    assert_eq!(
        checked_names.len(),
        total,
        "every registered action must be checked: {} distinct of {total}",
        checked_names.len()
    );
    assert!(
        checked >= total,
        "the loop must run every sample: {checked} of at least {total}"
    );
    println!(
        "parity: {checked} samples over {} actions ({total} registered), both directions, \
         bodies equal after stripping request_id/duration_ms",
        checked_names.len()
    );
    running.shutdown().await;
    });
        })
        .expect("spawn the parity test thread")
        .join()
        .expect("join the parity test thread");
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tool_the_role_cannot_call_is_absent_from_tools_list_and_refused_over_http() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let carol = support::seed(&pg, "dev-a", "carol", "Carol").await;
    {
        let mut tx = begin_scoped(&pg.owner, carol.tenant).await.expect("scope");
        sqlx::query("UPDATE membership SET role = 'viewer' WHERE user_id = $1")
            .bind(carol.user_id)
            .execute(&mut *tx)
            .await
            .expect("demote carol");
        tx.commit().await.expect("commit");
    }
    let running = support::Running::start(&pg).await;
    let mut mcp = support::Mcp::connect(&running, "dev:carol").await;

    let tools = mcp.list_tools().await;
    let listed: Vec<String> = tools["tools"]
        .as_array()
        .expect("tools[]")
        .iter()
        .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
        .collect();
    assert!(
        !listed.contains(&"cards_move".to_owned()),
        "a viewer must not see a write tool: {listed:?}"
    );
    assert!(
        listed.contains(&"boards_get".to_owned()),
        "a viewer sees the reads: {listed:?}"
    );

    let (status, refused) = running
        .invoke(
            "cards.move",
            "dev:carol",
            json!({"id": Uuid::now_v7(), "list_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "action-forbidden");

    let result = mcp
        .raw(
            "tools/call",
            json!({"name": "cards_move", "arguments": {"id": Uuid::now_v7()}}),
        )
        .await;
    assert!(
        result.get("error").is_some() || result["result"]["isError"] == true,
        "the MCP server must refuse a tool the caller cannot hold: {result}"
    );

    running.shutdown().await;
}

/// `messages.send` fans out exactly one delivery per recipient, and an inbox is the CALLER's
/// own rows — a property parity cannot see, because two transports that both leak would agree.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_send_fans_out_one_delivery_per_recipient_and_an_inbox_is_caller_scoped() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = seed_member(&pg, &alice, "bob").await;
    let running = support::Running::start(&pg).await;

    let (status, sent) = running
        .invoke(
            "messages.send",
            "dev:alice",
            json!({
                "recipients": [alice.user_id.to_string(), bob.to_string()],
                "channel_kind": "web",
                "body": "hello",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{sent}");
    let delivery_ids = sent["output"]["delivery_ids"]
        .as_array()
        .expect("delivery_ids[]");
    assert_eq!(delivery_ids.len(), 2, "one delivery per recipient: {sent}");

    for (token, own) in [("dev:alice", alice.user_id), ("dev:bob", bob)] {
        let (status, inbox) = running
            .invoke(
                "notifications.list",
                token,
                json!({"limit": 50}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{inbox}");
        let items = inbox["output"]["items"].as_array().expect("items[]");
        assert_eq!(
            items.len(),
            1,
            "{token} sees only their own delivery: {inbox}"
        );
        assert_eq!(
            items[0]["recipient_ref"],
            own.to_string(),
            "{token}'s inbox carries their own id: {inbox}"
        );
    }

    running.shutdown().await;
}

/// One `channels.bind` invocation, for the assertions below.
async fn bind_channel(
    running: &support::Running,
    tenant_id: Uuid,
    route_key: &str,
) -> (u16, Value) {
    running
        .invoke(
            "channels.bind",
            "dev:alice",
            json!({
                "tenant_id": tenant_id,
                "channel_kind": "web",
                "route_key": route_key,
                "config": {},
            }),
            None,
            None,
            None,
        )
        .await
}

/// One `channels.unbind` invocation, for the assertions below.
async fn unbind_channel(running: &support::Running, tenant_id: Uuid) -> (u16, Value) {
    running
        .invoke(
            "channels.unbind",
            "dev:alice",
            json!({
                "tenant_id": tenant_id,
                "channel_kind": "web",
                "route_key": "parity-route",
            }),
            None,
            None,
            None,
        )
        .await
}

/// A binding is written in the CALLER's tenant, converges on its natural key, and unbind
/// removes it — properties two transports that agree cannot demonstrate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_binding_stays_in_the_callers_tenant_and_unbind_removes_it_once() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, bound) = bind_channel(&running, alice.tenant_id, "parity-route").await;
    assert_eq!(status, 200, "{bound}");
    let id = bound["output"]["id"]
        .as_str()
        .expect("binding id")
        .to_owned();
    assert_eq!(
        bound["output"]["tenant_id"],
        alice.tenant_id.to_string(),
        "the binding belongs to the caller's tenant: {bound}"
    );
    assert_eq!(bound["output"]["active"], true);

    // The upsert converges on (tenant, kind, route_key): one row, the same id.
    let (status, rebound) = bind_channel(&running, alice.tenant_id, "parity-route").await;
    assert_eq!(status, 200, "{rebound}");
    assert_eq!(rebound["output"]["id"], id, "{rebound}");

    // CONTRACT §9: no cross-tenant write path exists.
    let (status, refused) = bind_channel(&running, Uuid::now_v7(), "parity-route").await;
    assert_eq!(status, 403, "{refused}");

    // #283: unbinding is destructive, so the fixture seeds D34's earned waiver for it — this test
    // is about the binding's tenant scoping and idempotence, not about the approval.
    let mut tx = begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the earned waiver");
    seed_earned_waiver(&mut tx, alice.tenant, "channels.unbind").await;
    tx.commit().await.expect("commit the earned waiver");

    let (status, removed) = unbind_channel(&running, alice.tenant_id).await;
    assert_eq!(status, 204, "{removed}");
    let (status, gone) = unbind_channel(&running, alice.tenant_id).await;
    assert_eq!(status, 404, "{gone}");

    running.shutdown().await;
}

/// One document row WITH its object, for the read/download/edit samples.
///
/// The row and the object must agree: `documents.download` re-hashes the bytes and refuses a mismatch, so a
/// fixture that wrote only one of the two would prove the refusal rather than the path.
async fn seed_document_bytes(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    use conveyor_actions::integrations::objects::{Objects, key_for};
    use sha2::{Digest, Sha256};

    let id = Uuid::now_v7();
    let bytes = b"hello parity".to_vec();
    let hash: String = Sha256::digest(&bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let key = key_for(ctx.tenant_id, id, &hash);
    let objects = Objects::from_env().expect("the test object backend is configured");
    objects
        .put(&key, bytes.into())
        .await
        .expect("store the sample object");
    sqlx::query(
        "INSERT INTO document (id, tenant_id, kind, title, status, object_key, content_hash, meta)
         VALUES ($1, $2, 'document', 'Parity document', 'active', $3, $4, $5)",
    )
    .bind(id)
    .bind(ctx.tenant_id)
    .bind(&key)
    .bind(&hash)
    .bind(json!({"content_type": "text/plain", "size_bytes": 12}))
    .execute(&pg.super_pool)
    .await
    .expect("seed a document");
    id
}

/// One HTML page WITH its object, for the `analyse.site` sample.
///
/// Same contract as [`seed_document_bytes`]: `fetch_bytes` re-hashes the bytes against the row's
/// `content_hash` and refuses a mismatch, so a fixture that wrote only one of the two would prove
/// the refusal rather than the analysis.
async fn seed_site_document(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    use conveyor_actions::integrations::objects::{Objects, key_for};
    use sha2::{Digest, Sha256};

    let id = Uuid::now_v7();
    let bytes = br#"<html><head>
        <title>Parity plumber in Leeds today</title>
        <meta name="description" content="A local plumber covering Leeds and Wakefield with same-day call outs and fixed prices for every job we take on.">
        <link rel="canonical" href="https://example.test/parity">
        </head><body><h1>Parity plumber in Leeds</h1><img src="/van.jpg" alt=""></body></html>"#
        .to_vec();
    let hash: String = Sha256::digest(&bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let key = key_for(ctx.tenant_id, id, &hash);
    let objects = Objects::from_env().expect("the test object backend is configured");
    objects
        .put(&key, bytes.clone().into())
        .await
        .expect("store the sample page");
    sqlx::query(
        "INSERT INTO document (id, tenant_id, kind, title, status, object_key, content_hash, meta)
         VALUES ($1, $2, 'document', 'Parity page', 'active', $3, $4, $5)",
    )
    .bind(id)
    .bind(ctx.tenant_id)
    .bind(&key)
    .bind(&hash)
    .bind(json!({"content_type": "text/html", "size_bytes": bytes.len()}))
    .execute(&pg.super_pool)
    .await
    .expect("seed a page");
    id
}

/// The approved `documents.publish` gate the sample's transition reads (#2083): the gate is for
/// exactly this document (`meta.target = "document/<id>"`) and carries one approving decision by
/// the fixture's second principal, so the admin who publishes is not the approver.
///
/// This fixture does not run `support::seed` (its tenant is built by hand), so the gate is
/// written here rather than through the shared helper.
async fn seed_publish_gate(pg: &support::Pg, ctx: &Ctx, document: Uuid) {
    let gate = Uuid::now_v7();
    scoped(pg, ctx, async |conn| {
        sqlx::query(
            "INSERT INTO approval (id, tenant_id, gate, kind, status, required_decisions, meta)
             VALUES ($1, $2, 'documents.publish', 'gate', 'approved', 1, $3)",
        )
        .bind(gate)
        .bind(ctx.tenant_id)
        .bind(json!({"target": format!("document/{document}")}))
        .execute(&mut *conn)
        .await
        .expect("seed the publish gate");
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, decided_by_kind)
             VALUES ($1, $2, $3, 'approve', 'human')",
        )
        .bind(ctx.tenant_id)
        .bind(gate)
        .bind(ctx.bob_user)
        .execute(&mut *conn)
        .await
        .expect("seed the approving decision");
    })
    .await;
}

/// A text output at version 1 plus its `created` revision: the history samples' fixture.
async fn seed_document_history(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    use sha2::{Digest, Sha256};

    let id = Uuid::now_v7();
    let body = "# Parity history\n\nA note.";
    let hash: String = Sha256::digest(body.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let meta = json!({"content_type": "text/markdown", "size_bytes": body.len() as i64});
    sqlx::query(
        "INSERT INTO document (id, tenant_id, kind, title, status, body, content_hash, meta,
                               version)
         VALUES ($1, $2, 'document', 'Parity history', 'active', $3, $4, $5, 1)",
    )
    .bind(id)
    .bind(ctx.tenant_id)
    .bind(body)
    .bind(&hash)
    .bind(&meta)
    .execute(&pg.super_pool)
    .await
    .expect("seed a text document");
    let content = json!({
        "id": id.to_string(),
        "title": "Parity history",
        "body": body,
        "meta": meta.clone(),
        "publishable": false,
        "category": null,
        "unit": null,
        "version": 1,
        "object_key": null,
        "status": "active",
    });
    sqlx::query(
        "INSERT INTO revision (tenant_id, entity_type, entity_id, seq, label, content,
                               content_hash, status)
         VALUES ($1, 'document', $2, 1, 'created', $3, 'h', 'draft')",
    )
    .bind(ctx.tenant_id)
    .bind(id)
    .bind(content)
    .execute(&pg.super_pool)
    .await
    .expect("seed the document revision");
    id
}

/// One sealed secret, written through the store so `key_id` and the ciphertext are the real thing.
async fn seed_secret(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, ctx.tenant).await.expect("scope");
    let name = format!("parity-{}", Uuid::now_v7().simple());
    let record = conveyor_store::secret::create_secret_tx(
        &mut tx,
        ctx.tenant,
        &name,
        b"parity-value",
        "tenant",
    )
    .await
    .expect("seed a secret");
    tx.commit().await.expect("commit");
    record.id
}

/// One repository for the read/edit/link samples. `url` is unique per tenant, so each round gets its own.
async fn seed_repository(pg: &support::Pg, ctx: &Ctx) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO repository (tenant_id, provider, url, default_branch)
         VALUES ($1, 'github', $2, 'main') RETURNING id",
    )
    .bind(ctx.tenant_id)
    .bind(format!(
        "https://example.test/{}.git",
        Uuid::now_v7().simple()
    ))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed a repository")
}
