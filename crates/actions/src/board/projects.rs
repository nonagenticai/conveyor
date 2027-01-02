#![forbid(unsafe_code)]
//! `projects.create` · `.get` · `.close`.
//!
//! `create` is the one action that makes a project usable: it writes the project, its board,
//! the template's five lanes and the **start card** in ONE transaction, and hands the card to
//! the one start seam: starts its **root run** when the tenant's published start process and
//! capability are ready, otherwise records an explicit pending start with the named prerequisite
//! reason (#2609; S5-D5 — there is no `boards.create`, and a board-less project is unusable;
//! S13 §5.8 — a project nobody is analysing is no more usable than a board-less one). The wire
//! vocabulary is fr's (`title`, `problem_statement`, `desired_outcome`);
//! `project_type`/`repository_url` are the signed channel's names for
//! `project_type_code`/`repo_url` and S06a maps them (S05 §5).

use conveyor_domain::project_meta::{self, MetaOwner};
use conveyor_domain::{AssetKind, CatalogueKind, DeciderKind, ListKind};
use conveyor_store as store;
use conveyor_store::governance::NewAsset;
use conveyor_store::project::{NewProject, ProjectPatch};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::board::views::{
    BoardOut, DeliverableCreateIn, DeliverableOut, DeliverableUpdateIn, ProjectCloneIn,
    ProjectCreateIn, ProjectDetailOut, ProjectFromIntentIn, ProjectOut, ProjectReorderChildrenIn,
    ProjectSetParentIn, ProjectView, RepositoryLinkOut, board_out, project_out,
};
use crate::board::{invalid, list_error, parent_error, store_error};
use crate::control::run_error;
use crate::control::runs::{read_record, run_out};
use crate::control::views::RunOut;
use crate::invoke::{ActionError, HandlerCtx};
use crate::process::views::ProcessRunStartIn;
use crate::spec::HandlerOutput;
use crate::views::Page;
use conveyor_store::project_deliverable::{
    DeliverablePatch, DeliverableRecord, DeliverableStoreError, NewDeliverable,
};

use super::{
    ProjectCharterIn, ProjectCharterOut, ProjectCloseIn, ProjectExecuteIn, ProjectProgrammeMetaIn,
    ProjectReopenIn, ProjectUpdateIn, views::IdIn,
};

/// The board every new project gets, and the template it reads its lanes from. Both live in
/// `store` so the seeds give a project exactly the board this action gives it.
pub use conveyor_store::board::{DEFAULT_BOARD_NAME, DEFAULT_TEMPLATE_CODE};

/// The card type of the start card every fresh project is born with (S13 §5.8).
pub(crate) const START_CARD_TYPE_CODE: &str = "project_start_request_analysis";

/// The published process the start card's root run executes (S13 §5.8).
pub(crate) const START_PROCESS_KEY: &str = "project_start_request_analysis.READY";

/// What the start card is called. The name names the work, not the project: one project, one
/// start card, and the reader should not have to open it to know what it is.
const START_CARD_NAME: &str = "Project start request analysis";

/// The default per-run spend ceiling (USD) for the project-start process when the project's
/// `meta.limits.cost_budget_usd` is absent.
///
/// Deliberately finite and small (1.0 USD, matching the coach's bounded-turn ceiling): a
/// model-calling run must declare a spend ceiling (#526 / D45) and is never unlimited. A project
/// may override it through `meta.limits.cost_budget_usd`, which the start seam validates.
pub const DEFAULT_PROJECT_START_COST_BUDGET_USD: f64 = 1.0;

/// Two of the start lifecycle's `meta` keys (#2609): whether the start run began or awaits a
/// prerequisite, and the card it binds. [`project_meta`] lists every key the start owns.
const START_META_STATE: &str = "start_state";
pub(crate) const START_META_CARD_ID: &str = "start_card_id";
const START_STATE_STARTED: &str = "started";
const START_STATE_PENDING: &str = "pending";

/// The validated `meta.limits.cost_budget_usd` override, or `None` when no override is declared.
///
/// `limits` is either `null` (clear back to the default), an object without `cost_budget_usd`
/// (also the default), or an object whose `cost_budget_usd` is a finite positive JSON number.
/// Anything else is a typed `422 invalid_value` naming the key — never silently defaulted.
fn project_start_cost_budget_from_limits(
    limits: &serde_json::Value,
) -> Result<Option<f64>, ActionError> {
    if limits.is_null() {
        return Ok(None);
    }
    let Some(object) = limits.as_object() else {
        return Err(invalid(
            "meta",
            "invalid_value",
            "meta.limits must be an object or null; `limits.cost_budget_usd` must be a finite positive number",
        ));
    };
    let Some(raw) = object.get("cost_budget_usd") else {
        return Ok(None);
    };
    let Some(value) = raw.as_f64() else {
        return Err(invalid(
            "meta",
            "invalid_value",
            "meta.limits.cost_budget_usd must be a finite positive number",
        ));
    };
    if !value.is_finite() || value <= 0.0 {
        return Err(invalid(
            "meta",
            "invalid_value",
            "meta.limits.cost_budget_usd must be a finite positive number",
        ));
    }
    Ok(Some(value))
}

/// Resolve the project-start run's spend ceiling from the project's `meta`, then from the
/// project's effective programme configuration (`values.budget.cost_budget_usd`, SPEC_V2 §5.1).
async fn project_start_cost_budget(
    conn: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    project_id: Uuid,
    meta: &serde_json::Value,
) -> Result<f64, ActionError> {
    if let Some(limits) = meta.get("limits")
        && let Some(value) = project_start_cost_budget_from_limits(limits)?
    {
        return Ok(value);
    }
    if let Some(value) = store::portfolio::budget_effective_config_tx(conn, tenant, project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "resolve the project's effective budget config");
            ActionError::internal()
        })?
        .as_ref()
        .and_then(|document| document.get("values"))
        .and_then(|values| values.get("budget"))
        .and_then(|budget| budget.get("cost_budget_usd"))
        .and_then(serde_json::Value::as_f64)
        .filter(|value| value.is_finite() && *value > 0.0)
    {
        return Ok(value);
    }
    Ok(DEFAULT_PROJECT_START_COST_BUDGET_USD)
}

/// Validate a `projects.update` `meta` payload's `limits` key before storing it, so an invalid
/// ceiling is refused at the edit as well as at the start seam.
fn validate_project_start_limits_update(meta: &serde_json::Value) -> Result<(), ActionError> {
    if let Some(limits) = meta.get("limits") {
        project_start_cost_budget_from_limits(limits)?;
    }
    Ok(())
}

/// The `ProcessRunStartIn.inputs` for a project-start run: the validated spend ceiling under
/// `limits.cost_budget_usd`, the shape `enforce_run_budget` / `run_budget_tx` reads.
async fn project_start_inputs(
    conn: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    project_id: Uuid,
    meta: &serde_json::Value,
) -> Result<serde_json::Value, ActionError> {
    Ok(serde_json::json!({
        "limits": {
            "cost_budget_usd": project_start_cost_budget(conn, tenant, project_id, meta).await?
        }
    }))
}

/// Which caller is asking for the one project-start seam.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StartProjectMode {
    /// `projects.execute`: start or re-attach to the live start run, or refuse with 409 naming
    /// the missing prerequisite.
    Execute,
    /// Creation, activation, cadence materialisation and `wip.pull`: start a pending start once,
    /// or record the named prerequisite on the project instead of failing the handoff.
    Handoff,
}

/// What one call of the project-start seam did.
pub enum StartOutcome {
    /// A new start-process run was created and started.
    Started { run: RunOut, etag: Option<String> },
    /// A live start-process run already existed and was returned.
    Reattached { run: RunOut, etag: Option<String> },
    /// Nothing to do: the project was already started, or has no start card to hand off.
    AlreadyStarted,
    /// A handoff could not start yet; the reason is recorded on the project's `meta`.
    Pending { reason: String, detail: String },
}

/// A key is what a human types; it is short, uppercase and URL-shaped.
fn validate_key(raw: &str) -> Result<String, ActionError> {
    let key = raw.trim().to_ascii_uppercase();
    let valid = !key.is_empty()
        && key.len() <= 64
        && key
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    if !valid {
        return Err(invalid(
            "key",
            "invalid_value",
            "must be 1–64 characters of A-Z, 0-9, '_' or '-'",
        ));
    }
    Ok(key)
}

fn project_view(
    project: &conveyor_domain::Project,
    boards: &[conveyor_domain::Board],
) -> ProjectView {
    ProjectView {
        project: project_out(project),
        boards: boards.iter().map(board_out).collect::<Vec<BoardOut>>(),
    }
}

/// The create path shared by `projects.create`, `projects.draft` and `projects.from_intent`.
struct ProjectCreateSpec {
    title: String,
    project_type_code: Option<String>,
    description: Option<String>,
    meta: serde_json::Map<String, serde_json::Value>,
    repo_url: Option<String>,
    programme_id: Option<Uuid>,
    portfolio_id: Option<Uuid>,
    tranche_id: Option<Uuid>,
    key: Option<String>,
    parent_project_id: Option<Uuid>,
    status: Option<String>,
}

fn project_store_error(error: store::project::ProjectStoreError, action: &str) -> ActionError {
    match error {
        store::project::ProjectStoreError::Parent(parent) => parent_error(parent, action),
        store::project::ProjectStoreError::NotFound => ActionError::resource_not_found("project"),
        store::project::ProjectStoreError::ParentCycle => ActionError::new(
            409,
            "parent_cycle",
            "the parent assignment would form a cycle among projects",
        ),
        store::project::ProjectStoreError::ChildSetMismatch(detail) => {
            invalid("child_ids", "invalid_value", detail)
        }
        store::project::ProjectStoreError::KeyExhausted { .. } => ActionError::new(
            409,
            "conflict",
            "every derived key for this title is taken; supply an explicit `key`",
        ),
        store::project::ProjectStoreError::TrancheWithoutProgramme => invalid(
            "tranche_id",
            "invalid_value",
            "a tranche belongs to a programme; name the programme too",
        ),
        store::project::ProjectStoreError::TrancheNotInProgramme { .. } => invalid(
            "tranche_id",
            "invalid_value",
            "the tranche is not a tranche of the named programme",
        ),
        store::project::ProjectStoreError::PortfolioMismatch {
            explicit,
            programme,
        } => invalid(
            "portfolio_id",
            "invalid_value",
            format!("portfolio {explicit} is not the programme's portfolio {programme}"),
        ),
        store::project::ProjectStoreError::VersionMismatch { current } => {
            ActionError::precondition(format!(
                "{action}: the project is at version {}, not the version the caller supplied",
                current.get()
            ))
        }
        store::project::ProjectStoreError::Portfolio(error) => {
            tracing::error!(%error, action, "project portfolio");
            ActionError::internal()
        }
        store::project::ProjectStoreError::Database(database) => {
            if database
                .as_database_error()
                .is_some_and(sqlx::error::DatabaseError::is_unique_violation)
            {
                ActionError::new(
                    409,
                    "conflict",
                    "a project with this key already exists in this tenant",
                )
            } else {
                tracing::error!(error = %database, action, "project store");
                ActionError::internal()
            }
        }
    }
}

async fn create_project_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    spec: ProjectCreateSpec,
) -> Result<HandlerOutput<ProjectOut>, ActionError> {
    let action = ctx.action;
    let title = spec.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }

    // A project type that names no live catalogue row would make every move deny, so it is
    // refused at creation rather than at the first drag.
    if let Some(code) = spec.project_type_code.as_deref() {
        let code = conveyor_domain::Code::parse(code)
            .map_err(|error| invalid("project_type_code", "invalid_value", error.to_string()))?;
        let entry = store::catalogue::get_catalogue_entry_tx(
            &mut *tx,
            ctx.tenant,
            CatalogueKind::ProjectType,
            &code,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "read project type");
            ActionError::internal()
        })?;
        if entry.is_none_or(|entry| !entry.is_active) {
            return Err(invalid(
                "project_type_code",
                "invalid_value",
                "no active project_type catalogue row has this code in this tenant",
            ));
        }
    }

    let key = match spec.key.as_deref() {
        Some(raw) => validate_key(raw)?,
        None => store::project::derive_project_key_tx(&mut *tx, ctx.tenant, title)
            .await
            .map_err(|error| project_store_error(error, action))?,
    };

    // A project that belongs to a programme or asks for draft starts in `draft`; otherwise the
    // store's `active` default stands.
    let status = spec
        .status
        .or_else(|| spec.programme_id.map(|_| "draft".to_owned()));

    // An architecture-governed project is born with its ADM phase nodes (T9): a phase gate
    // with no nodes to advance can never pass, so the rows are part of creating the project.
    let project = store::project::insert_project_tx(
        &mut *tx,
        ctx.tenant,
        &NewProject {
            key,
            name: title.to_owned(),
            description: spec.description.unwrap_or_default(),
            status,
            programme_id: spec.programme_id,
            portfolio_id: spec.portfolio_id,
            tranche_id: spec.tranche_id,
            project_type_code: spec.project_type_code,
            phase_code: None,
            owner_user_id: Some(ctx.actor_id),
            repo_url: spec.repo_url,
            meta: serde_json::Value::Object(spec.meta),
        },
    )
    .await
    .map_err(|error| project_store_error(error, action))?;

    if let Some(tranche_id) = spec.tranche_id {
        // The matrix reads `project_tranche_membership` and the start gate reads the `tranche_id`
        // column, so a project born in a tranche opens its active membership in the same
        // transaction; a rollback leaves neither row behind.
        store::portfolio::assign_project_tranche_tx(
            &mut *tx, ctx.tenant, project.id, tranche_id, None,
        )
        .await
        .map_err(|error| crate::portfolio::portfolio_error(error, action))?;
    }

    if let Some(parent_id) = spec.parent_project_id {
        store::project::set_project_parent_tx(&mut *tx, ctx.tenant, project.id, Some(parent_id))
            .await
            .map_err(|error| project_store_error(error, action))?;
    }

    // Materialise the nine ADM phase nodes for project_type_code = "architecture" and for a
    // project declaring meta.adm_phase (the helper is idempotent and never duplicates a phase).
    store::architecture::materialise_adm_phases_for_project_tx(
        &mut *tx,
        ctx.tenant,
        project.id,
        project.project_type_code.as_deref(),
        &project.meta,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "materialise architecture phases");
        ActionError::internal()
    })?;

    insert_board_from_template(&mut *tx, ctx, project.id, None).await?;

    // S13 §5.8: the start card and its root run are part of CREATING the project, so they ride
    // this transaction. The start seam records either the started run or the pending reason on
    // the project's meta.
    insert_start_card_and_run(&mut *tx, ctx, project.id).await?;
    let project = store::project::get_project_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| store_error(error, action))?
        .unwrap_or(project);

    Ok(HandlerOutput::created(project_out(&project)).with_etag(project.version.etag()))
}

fn create_input_meta(input: &ProjectCreateIn) -> serde_json::Map<String, serde_json::Value> {
    let mut meta = serde_json::Map::new();
    for (member, value) in [
        ("problem_statement", input.problem_statement.as_ref()),
        ("desired_outcome", input.desired_outcome.as_ref()),
    ] {
        if let Some(value) = value {
            meta.insert(member.to_owned(), serde_json::Value::String(value.clone()));
        }
    }
    // A test-created project says so at creation (v1-e2e-1); the public snapshot and the audit
    // exclude the row and list it, rather than counting a proof fixture as programme work.
    if input.test_row == Some(true) {
        meta.insert("test_row".to_owned(), serde_json::Value::Bool(true));
    }
    meta
}

/// Create a project, its board, the template's lanes, the start card and the start card's root
/// run.
#[crate::action(
    name = "projects.create",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectCreateIn,
) -> Result<HandlerOutput<ProjectOut>, ActionError> {
    let meta = create_input_meta(&input);
    create_project_tx(
        &mut *tx,
        &ctx,
        ProjectCreateSpec {
            title: input.title,
            project_type_code: input.project_type_code,
            description: input.description,
            meta,
            repo_url: input.repo_url,
            programme_id: input.programme_id,
            portfolio_id: input.portfolio_id,
            tranche_id: input.tranche_id,
            key: input.key,
            parent_project_id: input.parent_project_id,
            status: None,
        },
    )
    .await
}

/// Create an inert draft project. It is retrievable immediately and refuses to start work
/// until `projects.activate` moves it to `active`.
#[crate::action(
    name = "projects.draft",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_draft(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectCreateIn,
) -> Result<HandlerOutput<ProjectOut>, ActionError> {
    let meta = create_input_meta(&input);
    create_project_tx(
        &mut *tx,
        &ctx,
        ProjectCreateSpec {
            title: input.title,
            project_type_code: input.project_type_code,
            description: input.description,
            meta,
            repo_url: input.repo_url,
            programme_id: input.programme_id,
            portfolio_id: input.portfolio_id,
            tranche_id: input.tranche_id,
            key: input.key,
            parent_project_id: input.parent_project_id,
            status: Some("draft".to_owned()),
        },
    )
    .await
}

/// Derive a draft project's display name from its free-text intent: its first non-empty line,
/// trimmed to 80 characters.
fn derive_intent_name(intent: &str) -> String {
    let first = intent
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or(intent);
    let capped: String = first.chars().take(80).collect();
    let name = capped.trim().trim_end_matches(['.', ',', ';']);
    if name.trim().is_empty() {
        "Project from intent".to_owned()
    } else {
        name.trim().to_owned()
    }
}

/// Decide the project type from the free-text intent through laya (SPEC_V2 §7.3).
///
/// The closed option set is the authored `decision_option_set` for `project.type` (seeded for
/// every tenant); the facts name the tenant's active project-type codes. When the tenant has
/// no effective `project.type` policy the deterministic fallback is the tenant's `generic`
/// type, never a keyword substring match on the intent.
async fn derive_intent_project_type_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    intent: &str,
) -> Result<Option<String>, ActionError> {
    let entries =
        store::catalogue::list_entries_tx(&mut *tx, ctx.tenant, Some("project_type"), false, 500)
            .await
            .map_err(|error| {
                tracing::error!(%error, "projects.from_intent: read project types");
                ActionError::internal()
            })?;
    let codes: Vec<&str> = entries.iter().map(|entry| entry.code.as_str()).collect();
    let facts = serde_json::json!({
        "intent": intent,
        "project_types": codes.clone(),
    });
    if let Some(decision) = crate::decision_case::decide(
        &mut *tx,
        ctx,
        crate::decision_case::CaseInput {
            kind: "project.type",
            gate: None,
            question: "Which project type fits this intent?",
            facts: &facts,
            project_id: None,
            card_id: None,
            meta: Some(serde_json::json!({"action": "projects.from_intent"})),
        },
    )
    .await?
    {
        if !decision.accepted() {
            return Err(crate::decision_case::refusal("project.type", &decision));
        }
        let code = decision.answer.trim().to_owned();
        if !entries
            .iter()
            .any(|entry| entry.code.as_str() == code.as_str())
        {
            return Err(ActionError::new(
                503,
                "gate_unavailable",
                format!(
                    "the project.type decision answered {code:?}, which is not an active \
                     project type in this tenant"
                ),
            ));
        }
        return Ok(Some(code));
    }
    if entries.iter().any(|entry| entry.code.as_str() == "generic") {
        return Ok(Some("generic".to_owned()));
    }
    Ok(None)
}

/// Create a draft project from a free-text intent: name, description and project type are
/// derived deterministically and the intent is recorded under `meta.intent`.
#[crate::action(
    name = "projects.from_intent",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_from_intent(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectFromIntentIn,
) -> Result<HandlerOutput<ProjectOut>, ActionError> {
    let intent = input.intent.trim();
    if intent.is_empty() {
        return Err(invalid("intent", "required", "must not be empty"));
    }
    let name = derive_intent_name(intent);
    let project_type_code = derive_intent_project_type_tx(&mut *tx, &ctx, intent).await?;
    let mut meta = serde_json::Map::new();
    meta.insert(
        "intent".to_owned(),
        serde_json::Value::String(intent.to_owned()),
    );
    create_project_tx(
        &mut *tx,
        &ctx,
        ProjectCreateSpec {
            title: name,
            project_type_code,
            description: Some(intent.to_owned()),
            meta,
            repo_url: None,
            programme_id: input.programme_id,
            portfolio_id: input.portfolio_id,
            tranche_id: input.tranche_id,
            key: input.key,
            parent_project_id: input.parent_project_id,
            status: Some("draft".to_owned()),
        },
    )
    .await
}

/// Create the project's start card in the board's intake lane and hand it to the one project
/// start seam (#2609).
///
/// The card rides the caller's transaction. The start attempt is the same seam every handoff
/// uses: when the start process and its capability are ready (and the project may start, #2604)
/// the seam starts exactly one start-process run on the start card; otherwise the project records
/// an explicit pending start with the named prerequisite reason instead of leaving an orphan card
/// with no run and no explanation. Every database failure is fatal.
pub(crate) async fn insert_start_card_and_run(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
) -> Result<(), ActionError> {
    // The board `insert_board_from_template` just wrote: one board per project today, at
    // position 0, so the first row IS the board the lanes were created on.
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, project_id)
        .await
        .map_err(|error| store_error(error, "projects.create"))?;
    let board = boards.first().ok_or_else(|| {
        ActionError::new(
            409,
            "board-template-missing",
            "the project has no board; the board template apply wrote nothing",
        )
    })?;

    let intake = store::list::list_of_kind_tx(&mut *tx, ctx.tenant, board.id, ListKind::Intake)
        .await
        .map_err(|error| list_error(error, "projects.create"))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "board-template-missing",
                format!(
                    "the project's board has no intake lane; the {DEFAULT_TEMPLATE_CODE:?} board \
                     template must list `intake`"
                ),
            )
        })?;

    // A card type is NOT a `catalogue_entry` (data-arch §10 Q1): it lives in its own table, and
    // `project_start_request_analysis` is one of the codes the catalogue seed imports.
    let card_type =
        store::board::get_card_type_by_code_tx(&mut *tx, ctx.tenant, START_CARD_TYPE_CODE)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the start card type");
                ActionError::internal()
            })?
            .filter(|card_type| card_type.is_active)
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "card-type-not-seeded",
                    format!(
                        "no active card_type row has the code {START_CARD_TYPE_CODE:?} in this \
                         tenant; run the catalogue seed (`migrate --seed`)"
                    ),
                )
            })?;

    // The same position arithmetic every other card creation uses, so the start card sits at the
    // end of the intake lane exactly like a card a person filed.
    store::position::lock_board_tx(&mut *tx, ctx.tenant, board.id)
        .await
        .map_err(|error| store_error(error, "projects.create"))?;
    let position =
        store::position::next_card_position_tx(&mut *tx, ctx.tenant, board.id, intake.list.id)
            .await
            .map_err(|error| store_error(error, "projects.create"))?;
    let mut new_card =
        store::card::NewCard::new(intake.list.id, card_type.id, START_CARD_NAME, position);
    new_card.created_by = Some(ctx.actor_id);
    let card = store::card::insert_card_tx(&mut *tx, ctx.tenant, &new_card)
        .await
        .map_err(|error| match error {
            store::card::CardStoreError::Parent(parent) => parent_error(parent, "projects.create"),
            other => {
                tracing::error!(error = %other, "insert the start card");
                ActionError::internal()
            }
        })?;

    // The start card is a card like any other: board subscribers — and `wip.pull` — learn about
    // it from `card.created`, never from a poll. Emitted before the run so the event order is
    // the same a person's `cards.create` then `process_runs.start` produces.
    let record = store::card::get_card_record_tx(&mut *tx, ctx.tenant, card.id)
        .await
        .map_err(|error| store_error(error, "projects.create"))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    crate::board::events::card_event(
        &mut *tx,
        ctx,
        &record,
        crate::board::events::CARD_CREATED,
        serde_json::json!({
            "card_id": record.card.id,
            "list_id": record.card.list_id,
            "position": crate::board::views::position_f64(record.position),
        }),
        serde_json::to_value(crate::board::views::card_out(&record))
            .unwrap_or(serde_json::Value::Null),
        serde_json::Value::Null,
    )
    .await?;

    // Record which card is the start card before handing off, so every later seam call
    // (`projects.execute`, activation, cadence, `wip.pull`) finds the exact card.
    store::project::set_project_start_meta_tx(
        &mut *tx,
        ctx.tenant,
        project_id,
        serde_json::json!({ "start_card_id": card.id.to_string() }),
        false,
    )
    .await
    .map_err(|error| store_error(error, "projects.create"))?;

    // The one start seam: starts the start-process run when the tenant's content and the
    // project's start authority allow it; otherwise records the named prerequisite as a pending
    // start on the project rather than failing the creation or leaving a silent orphan card.
    start_project_tx(
        &mut *tx,
        (*ctx).clone(),
        project_id,
        StartProjectMode::Handoff,
    )
    .await?;
    Ok(())
}

/// Retry the start card's published start process for a project.
///
/// One handler shared by `projects.execute` and every automatic handoff: creation, activation,
/// cadence materialisation and `wip.pull`. It locates the project's start card, locks it so
/// concurrent starts serialise, re-attaches to its live root run when one exists, otherwise
/// starts a run of the tenant's published `project_start_request_analysis.READY` process through
/// `process_runs_start` — never a second start path. In `Execute` mode every refusal is returned
/// (a missing/unready prerequisite is a `409` naming it); in `Handoff` mode only a genuinely
/// pending prerequisite — missing/unpublished start process, capability not ready, or the
/// project/tranche not startable yet — is recorded on `meta` as a pending start. Any other
/// refusal (a card-type mismatch, an open `blocks` dependency, an inception output gate, an
/// engaged andon cord) and every `500`/database error is surfaced.
pub(crate) async fn start_project_tx(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    project_id: Uuid,
    mode: StartProjectMode,
) -> Result<StartOutcome, ActionError> {
    let action = "projects.start";
    let project = load_project(tx, ctx.tenant, project_id).await?;
    let state = project
        .meta
        .get(START_META_STATE)
        .and_then(serde_json::Value::as_str);
    let preferred = project
        .meta
        .get(START_META_CARD_ID)
        .and_then(serde_json::Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok());
    let card_id = store::project::project_start_card_tx(
        &mut *tx,
        ctx.tenant,
        project_id,
        START_CARD_TYPE_CODE,
        preferred,
    )
    .await
    .map_err(|error| store_error(error, action))?;

    let Some(card_id) = card_id else {
        return missing_start_card(
            tx,
            ctx.tenant,
            project_id,
            &project.key,
            mode,
            state == Some(START_STATE_PENDING),
            action,
        )
        .await;
    };

    // A handoff starts a pending start once: a project the seam already started needs no
    // second automatic run. An explicit `projects.execute` still starts a new run when the
    // prior one is terminal, or re-attaches when it is live.
    if mode == StartProjectMode::Handoff && state == Some(START_STATE_STARTED) {
        return Ok(StartOutcome::AlreadyStarted);
    }

    // Serialise concurrent starts on this start card. The lock is held until this transaction
    // commits, so a concurrent caller waits and then sees the winner's live run below instead
    // of racing to `LiveRunExists` (#2609). Without it two `projects.execute` calls could both
    // see no live run and one would return a 409 conflict.
    if !store::card::lock_card_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return missing_start_card(
            tx,
            ctx.tenant,
            project_id,
            &project.key,
            mode,
            state == Some(START_STATE_PENDING),
            action,
        )
        .await;
    }

    // Re-read the start state under the lock: a concurrent winner may have recorded `started`
    // while this caller waited for the row lock.
    let handoff_started = if mode == StartProjectMode::Handoff {
        let fresh = load_project(&mut *tx, ctx.tenant, project_id).await?;
        fresh
            .meta
            .get(START_META_STATE)
            .and_then(serde_json::Value::as_str)
            == Some(START_STATE_STARTED)
    } else {
        false
    };

    if let Some(live) = store::run::live_run_for_card_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| run_error(error, action))?
    {
        let record = read_record(&mut *tx, &ctx, live.id, action).await?;
        let out = run_out(&record);
        record_started_meta(tx, ctx.tenant, project_id, card_id, live.id, action).await?;
        return Ok(StartOutcome::Reattached {
            run: out,
            etag: Some(live.version.etag()),
        });
    }

    if handoff_started {
        return Ok(StartOutcome::AlreadyStarted);
    }

    // #4677/#4690 one shared automatic-start brake: every Handoff caller (creation,
    // activation, cadence tick/plan, pending retry, wip.pull, driver) reaches this point, and
    // an unattended start is refused to a pending with a named reason unless the project is
    // standalone or its tranche is the closure turn and `authorised`/`in_review`. Explicit
    // `projects.execute` (StartProjectMode::Execute) bypasses only this brake, not the
    // work-authorisation predicate.
    if mode == StartProjectMode::Handoff {
        let gate = store::spine::automatic_project_start_gate_tx(&mut *tx, ctx.tenant, project_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "projects.start: read the automatic-start brake");
                ActionError::internal()
            })?;
        let refusal = match gate {
            store::spine::AutomaticStartGate::Allowed
            | store::spine::AutomaticStartGate::Standalone => None,
            store::spine::AutomaticStartGate::Missing => Some((
                "tranche_not_authorised".to_owned(),
                format!(
                    "project {} belongs to a programme that declares no tranche row",
                    project.id
                ),
            )),
            store::spine::AutomaticStartGate::NotClosureTurn { number, turn } => Some((
                "not_closure_turn".to_owned(),
                format!(
                    "project {} sits in tranche {number}, not the closure turn {}; automatic                      starts wait for the closure turn",
                    project.id,
                    turn.map(|value| value.to_string())
                        .unwrap_or_else(|| "none".to_owned())
                ),
            )),
            store::spine::AutomaticStartGate::TrancheNotAuthorised { state } => Some((
                "tranche_not_authorised".to_owned(),
                format!(
                    "project {} sits in tranche state {state}; automatic starts require                      authorised or in_review",
                    project.id
                ),
            )),
        };
        if let Some((reason, detail)) = refusal {
            record_pending_start(&mut *tx, ctx.tenant, project_id, &reason, &detail, action)
                .await?;
            return Ok(StartOutcome::Pending { reason, detail });
        }
    }

    // Every project-start run declares its spend ceiling (D45 / #526): the start process's first
    // step is `agent.run`, which calls `inference.chat` and `enforce_run_budget` refuses a run
    // with no ceiling. A project override in `meta.limits.cost_budget_usd` is validated; an
    // invalid stored value is a typed 422 refusal, never silently defaulted.
    let inputs = project_start_inputs(&mut *tx, ctx.tenant, project_id, &project.meta).await?;
    // #4593: a handoff follows from something else a person or the engine did, so it never lifts
    // the hold of the coach's question; only an explicit execute may.
    let held = match mode {
        StartProjectMode::Handoff => {
            crate::process::runs::ensure_coach_admits_tx(&mut *tx, ctx.tenant, card_id, action)
                .await
        }
        StartProjectMode::Execute => Ok(()),
    };
    let started = match held {
        Err(error) => Err(error),
        Ok(()) => {
            crate::process::runs::process_runs_start(
                &mut *tx,
                ctx.clone(),
                ProcessRunStartIn {
                    card_id,
                    process_id: None,
                    process_key: Some(START_PROCESS_KEY.to_owned()),
                    inputs,
                    parent_run_id: None,
                    step_id: None,
                    workflow_step_id: None,
                    job_binding_id: None,
                    release_hash: None,
                },
            )
            .await
        }
    };
    match started {
        Ok(output) => {
            let run_id = Uuid::parse_str(&output.value.id).map_err(|error| {
                tracing::error!(%error, "projects.start: the started run carries no uuid");
                ActionError::internal()
            })?;
            record_started_meta(tx, ctx.tenant, project_id, card_id, run_id, action).await?;
            Ok(StartOutcome::Started {
                run: output.value,
                etag: output.etag,
            })
        }
        Err(error) => {
            // A key with no published version is `404 not_found` (no row) or `409
            // process.not_published` (drafts only); both mean the tenant has no usable published
            // start process, so both are surfaced as one `409` naming the missing prerequisite.
            let error = map_start_prerequisite(error);
            match mode {
                StartProjectMode::Execute => Err(error),
                StartProjectMode::Handoff => {
                    if !is_pending_prerequisite(&error) {
                        return Err(error);
                    }
                    let reason = error.code.to_owned();
                    let detail = error.detail.clone();
                    record_pending_start(tx, ctx.tenant, project_id, &reason, &detail, action)
                        .await?;
                    tracing::info!(
                        process_key = START_PROCESS_KEY,
                        reason = %reason,
                        "projects.start: pending start recorded; the project starts once the \
                         prerequisite is ready"
                    );
                    Ok(StartOutcome::Pending { reason, detail })
                }
            }
        }
    }
}

/// The outcome when a project has no live start card: `Execute` refuses `409 start_card_missing`;
/// a `Handoff` keeps a pending start naming the missing card, and otherwise does nothing.
async fn missing_start_card(
    tx: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    project_id: Uuid,
    project_key: &str,
    mode: StartProjectMode,
    pending: bool,
    action: &str,
) -> Result<StartOutcome, ActionError> {
    if mode == StartProjectMode::Execute {
        return Err(ActionError::new(
            409,
            "start_card_missing",
            format!(
                "project {project_key} has no active {START_CARD_TYPE_CODE} start card; create \
                 the project through projects.create or restore its start card"
            ),
        ));
    }
    if pending {
        let reason = "start_card_missing".to_owned();
        let detail =
            format!("project {project_key} has no active {START_CARD_TYPE_CODE} start card");
        record_pending_start(tx, tenant, project_id, &reason, &detail, action).await?;
        return Ok(StartOutcome::Pending { reason, detail });
    }
    Ok(StartOutcome::AlreadyStarted)
}

/// The only start refusals a handoff may hold as a pending start: the tenant's start content is
/// missing or not ready, the project/tranche is not startable yet, or the coach holds the start
/// card (#4593: one held card must not stop the pull of the whole board). A card-type mismatch, an
/// open dependency, an unpublished inception output, an engaged andon cord and every other 4xx are
/// real refusals and are surfaced to the caller.
fn is_pending_prerequisite(error: &ActionError) -> bool {
    error.status == 409
        && matches!(
            error.code,
            "start_process_missing"
                | "capability_not_ready"
                | "project_not_active"
                | "tranche_not_authorised"
                | "coach_blocked"
                | "coach_ask_pending"
                | "coach_answered_no"
        )
}

/// Handoff helper for callers that already hold a transaction (cadence materialisation).
pub(crate) async fn start_project_for_handoff_tx(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    project_id: Uuid,
) -> Result<StartOutcome, ActionError> {
    start_project_tx(tx, ctx, project_id, StartProjectMode::Handoff).await
}

/// Handoff entry point for a server-side caller that owns only the pool (the cadence tick,
/// the tranche driver).
///
/// Opens its own scoped transaction and runs the same seam `wip.pull` and `projects.execute`
/// call. A pending prerequisite is recorded on the project and is not an error; the outcome
/// says which of the four seam results the call produced so the caller can report it without
/// re-reading the project row.
pub async fn handoff_project_start(
    pool: &PgPool,
    app_key: &str,
    tenant: conveyor_store::TenantId,
    project_id: Uuid,
) -> Result<StartOutcome, ActionError> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, "projects.start: open the handoff transaction");
        ActionError::internal()
    })?;
    let ctx = crate::executor::service_ctx(tenant, None, app_key, "projects.start");
    let outcome = start_project_for_handoff_tx(&mut tx, ctx, project_id).await?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, "projects.start: commit the handoff");
        ActionError::internal()
    })?;
    Ok(outcome)
}

/// #4677 brake: at most this many pending projects are started per cadence tick. Only a new run
/// counts; a project that stays pending or is refused does not use up a start. Other eligible
/// pending projects stay pending for a later tick.
pub const MAX_PENDING_START_RETRIES_PER_TICK: usize = 2;

/// The most projects one unattended pass (the pending retry, or the driver for one tranche)
/// tries to start, successful or not. It bounds what a pass costs when many projects are stuck.
pub const MAX_UNATTENDED_START_ATTEMPTS_PER_PASS: usize = 10;

/// Record, in its own transaction, that an unattended pass is about to try `project_id`.
///
/// It commits before the attempt: a refused start rolls its own transaction back, and the pass
/// must still remember that it tried.
pub async fn mark_start_attempt(
    pool: &PgPool,
    tenant: conveyor_store::TenantId,
    project_id: Uuid,
) -> Result<(), sqlx::Error> {
    let mut tx = store::begin_scoped(pool, tenant).await?;
    store::project::mark_project_start_attempt_tx(&mut tx, tenant, project_id).await?;
    tx.commit().await
}

/// Retry every active project in `tenant` whose start is still pending (#2654 P9, UF9.1).
///
/// `projects.create`, activation, cadence materialisation and `wip.pull` record a pending start
/// when a prerequisite is not ready yet and claim the project "starts once the prerequisite is
/// ready". This is the unattended half of that claim: the worker tick scans the tenant's active
/// pending projects and calls the same handoff seam once per project. A prerequisite that is
/// still missing stays pending (the seam rewrites the named reason); a ready one starts exactly
/// one run (or re-attaches to a live one) and the existing `record_started_meta` clears the
/// pending state. Returns the run ids of the starts this pass created.
///
/// #4677 brake: an unattended pass cannot start work merely because a tranche is live. A
/// programme-bound project is retried only when its tranche is the closure turn (the
/// lowest-numbered non-retired, non-closed tranche of its programme) and that tranche carries
/// the pre-#4677 authorisation state (`authorised` or `in_review`); other programme-bound
/// pending projects stay pending. A standalone project (no programme) keeps its legacy pending
/// retry path. One tick starts at most [`MAX_PENDING_START_RETRIES_PER_TICK`] projects and tries at
/// most [`MAX_UNATTENDED_START_ATTEMPTS_PER_PASS`], the longest untried first, so projects whose
/// start keeps failing neither block the ones behind them nor make a tick more expensive.
///
/// The listing runs in a tenant-scoped transaction because `project` is FORCE-RLS. A failure on
/// one project rolls that project back and is logged; the remaining projects are still retried.
pub async fn retry_pending_project_starts(
    pool: &PgPool,
    app_key: &str,
    tenant: conveyor_store::TenantId,
) -> Result<Vec<Uuid>, ActionError> {
    let pending: Vec<Uuid> = {
        let mut listing = store::begin_scoped(pool, tenant).await.map_err(|error| {
            tracing::error!(%error, "projects.start: open the pending-start scan");
            ActionError::internal()
        })?;
        let rows: Vec<Uuid> = sqlx::query_scalar(
            "SELECT p.id
               FROM project p
              WHERE p.tenant_id = $1
                AND p.status = 'active'
                AND p.meta->>'start_state' = $2
                AND (
                     p.programme_id IS NULL
                     OR EXISTS (
                         SELECT 1
                           FROM programme_tranche t
                          WHERE t.tenant_id = p.tenant_id
                            AND t.programme_id = p.programme_id
                            AND t.state IN ('authorised', 'in_review')
                            AND t.number = (
                                 SELECT MIN(turn.number)
                                   FROM programme_tranche turn
                                  WHERE turn.tenant_id = p.tenant_id
                                    AND turn.programme_id = p.programme_id
                                    AND turn.state NOT IN ('closed', 'retired'))
                            AND t.id = COALESCE(
                                 p.tranche_id,
                                 (SELECT legacy.id
                                    FROM programme_tranche legacy
                                   WHERE legacy.tenant_id = p.tenant_id
                                     AND legacy.programme_id = p.programme_id
                                     AND legacy.number = CASE
                                         WHEN p.meta->>'tranche' ~ '^[0-9]+$'
                                         THEN (p.meta->>'tranche')::int
                                         ELSE NULL
                                     END
                                   LIMIT 1))
                     )
                )
              ORDER BY (p.meta->>'start_attempted_at') COLLATE \"C\" NULLS FIRST,
                       p.created_at, p.id",
        )
        .bind(tenant.as_uuid())
        .bind(START_STATE_PENDING)
        .fetch_all(&mut *listing)
        .await
        .map_err(|error| {
            tracing::error!(%error, "projects.start: list pending-start projects");
            ActionError::internal()
        })?;
        listing.commit().await.map_err(|error| {
            tracing::error!(%error, "projects.start: close the pending-start scan");
            ActionError::internal()
        })?;
        rows
    };

    let mut started = Vec::new();
    // Other eligible pending projects stay pending for a later tick (#4677 brake).
    for project_id in pending
        .into_iter()
        .take(MAX_UNATTENDED_START_ATTEMPTS_PER_PASS)
    {
        if started.len() >= MAX_PENDING_START_RETRIES_PER_TICK {
            break;
        }
        if let Err(error) = mark_start_attempt(pool, tenant, project_id).await {
            tracing::warn!(%error, %project_id, "projects.start: record the retry");
            continue;
        }
        let mut tx = match store::begin_scoped(pool, tenant).await {
            Ok(tx) => tx,
            Err(error) => {
                tracing::warn!(%error, %project_id, "projects.start: open the retry transaction");
                continue;
            }
        };
        let ctx = crate::executor::service_ctx(tenant, None, app_key, "projects.start");
        match start_project_tx(&mut tx, ctx, project_id, StartProjectMode::Handoff).await {
            Ok(StartOutcome::Started { run, .. }) => match Uuid::parse_str(&run.id) {
                Ok(run_id) => {
                    if let Err(error) = tx.commit().await {
                        tracing::warn!(%error, %project_id, "projects.start: commit the retried start");
                        continue;
                    }
                    started.push(run_id);
                }
                Err(error) => {
                    tracing::error!(
                        %error,
                        %project_id,
                        "projects.start: the retried run carries no uuid"
                    );
                    if let Err(rollback) = tx.rollback().await {
                        tracing::warn!(
                            %rollback,
                            %project_id,
                            "projects.start: roll back the retried start"
                        );
                    }
                }
            },
            Ok(StartOutcome::Reattached { .. }) => {
                // A live start run already existed; the seam recorded the started state and
                // cleared the pending reason, so commit that transition.
                if let Err(error) = tx.commit().await {
                    tracing::warn!(
                        %error,
                        %project_id,
                        "projects.start: commit the re-attached start"
                    );
                }
            }
            Ok(StartOutcome::AlreadyStarted) | Ok(StartOutcome::Pending { .. }) => {
                if let Err(error) = tx.commit().await {
                    tracing::warn!(
                        %error,
                        %project_id,
                        "projects.start: commit the pending start retry"
                    );
                }
            }
            Err(error) => {
                tracing::warn!(%error, %project_id, "projects.start: pending start retry failed");
                if let Err(rollback) = tx.rollback().await {
                    tracing::warn!(
                        %rollback,
                        %project_id,
                        "projects.start: roll back the failed retry"
                    );
                }
            }
        }
    }
    Ok(started)
}

/// Re-type a missing/not-published start process as the one `409 start_process_missing` naming
/// the key; any other refusal keeps its own typed answer.
fn map_start_prerequisite(error: ActionError) -> ActionError {
    match (error.status, error.code) {
        (404, "not_found") | (409, "process.not_published") => ActionError::new(
            409,
            "start_process_missing",
            format!(
                "the tenant has no published start process `{START_PROCESS_KEY}`; publish it \
                 before starting the project"
            ),
        ),
        _ => error,
    }
}

async fn record_pending_start(
    tx: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    project_id: Uuid,
    reason: &str,
    detail: &str,
    action: &str,
) -> Result<(), ActionError> {
    store::project::set_project_start_meta_tx(
        &mut *tx,
        tenant,
        project_id,
        serde_json::json!({
            "start_state": START_STATE_PENDING,
            "start_reason": reason,
            "start_detail": detail,
        }),
        false,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(())
}

async fn record_started_meta(
    tx: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    project_id: Uuid,
    card_id: Uuid,
    run_id: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    store::project::set_project_start_meta_tx(
        &mut *tx,
        tenant,
        project_id,
        serde_json::json!({
            "start_state": START_STATE_STARTED,
            "start_card_id": card_id.to_string(),
            "start_run_id": run_id.to_string(),
        }),
        true,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(())
}

/// Create a project's board and its lanes from a `board_template` catalogue row.
///
/// Shared by `projects.create` and `project_requests.promote`: a promoted project that had
/// no board would be unusable, and two implementations of "what lanes does a new project
/// get" is how the two paths drift. A template that is absent, inactive or lists no lane
/// makes the project unusable (S5-D5), so it is a `409 board-template-missing` — never an
/// invented lane list. `template_code` defaults to [`DEFAULT_TEMPLATE_CODE`].
pub(crate) async fn insert_board_from_template(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
    template_code: Option<&str>,
) -> Result<(), ActionError> {
    let raw = template_code.unwrap_or(DEFAULT_TEMPLATE_CODE);
    let code = conveyor_domain::Code::parse(raw)
        .map_err(|error| invalid("board_template_code", "invalid_value", error.to_string()))?;
    let kinds = store::board::template_lanes_tx(&mut *tx, ctx.tenant, &code)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read board template");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "board-template-missing",
                format!(
                    "no active board_template catalogue row (code {raw:?}) lists any lane for this \
                     tenant; run the catalogue seed (`migrate --dev-seed`)"
                ),
            )
        })?;
    // Validate every kind before the first write, so an invalid template leaves no board.
    for raw_kind in &kinds {
        super::parse_kind(raw_kind, "board_template.lists")?;
    }
    store::board::ensure_board_from_template_tx(
        &mut *tx,
        ctx.tenant,
        project_id,
        DEFAULT_BOARD_NAME,
        &kinds,
        serde_json::json!({ "default_card_type_code": "feature" }),
    )
    .await
    .map_err(|error| match error {
        store::board::BoardStoreError::UnknownLane(raw) => {
            invalid("board_template.lists", "invalid_value", raw)
        }
        other => {
            tracing::error!(%other, "insert board from template");
            ActionError::internal()
        }
    })?;
    Ok(())
}

/// One project with its boards and repository links.
#[crate::action(
    name = "projects.get",
    version = 1,
    kind = "internal",
    scopes = ["projects:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<ProjectDetailOut, ActionError> {
    let mut project = load_project(tx, ctx.tenant, input.id).await?;
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| store_error(error, "projects.get"))?;
    // SPEC_V2 §5.1: the project read resolves the programme's `shared_config` against the
    // project's overrides (`meta.shared_config`), keeping locked programme keys, and returns
    // the resolved `{values, locked}` document under `meta.effective_config`.
    if let Some(effective) =
        store::portfolio::project_effective_config_tx(&mut *tx, ctx.tenant, project.id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "projects.get: resolve the effective project config");
                ActionError::internal()
            })?
    {
        let non_empty = effective
            .get("values")
            .and_then(serde_json::Value::as_object)
            .is_some_and(|values| !values.is_empty())
            || effective
                .get("locked")
                .and_then(serde_json::Value::as_array)
                .is_some_and(|locked| !locked.is_empty());
        if non_empty && let serde_json::Value::Object(map) = &mut project.meta {
            map.insert("effective_config".to_owned(), effective);
        }
    }
    let repository_links = store::repository::project_links_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "projects.get: read the repository links");
            ActionError::internal()
        })?
        .into_iter()
        .map(|link| RepositoryLinkOut {
            repository_id: link.repository_id.to_string(),
            url: link.url,
            role: link.role,
            linked_at: link.linked_at,
        })
        .collect();
    Ok(ProjectDetailOut {
        view: project_view(&project, &boards),
        repository_links,
    })
}

/// `projects.close`'s approval target: what the gate authorises, computed from the input alone.
fn target_projects_close(input: &ProjectCloseIn) -> Result<String, String> {
    Ok(format!("project/{}/close", input.id))
}

/// Close a project. Status-guarded, not version-guarded (CONTRACT §3).
#[crate::action(
    name = "projects.close",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_projects_close",
)]
async fn projects_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectCloseIn,
) -> Result<ProjectView, ActionError> {
    // Read first: the closure gate (#302) must refuse before anything is written, and the status
    // guard still answers 404 (absent) or 409 (already terminal) before the gate runs. The row
    // stays locked until the close is written, so the project the gate judges is the project that
    // closes (anchor #4725).
    let current = store::project::lock_project_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| store_error(error, "projects.close"))?
        .ok_or_else(|| ActionError::resource_not_found("project"))?;
    if matches!(current.status.as_str(), "closed" | "archived") {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "project {} is {}; only an open project can be closed",
                current.id, current.status
            ),
        ));
    }
    crate::programme::assert_project_can_close(&mut *tx, ctx.tenant, input.id).await?;
    crate::programme::assert_close_approval_current(&mut *tx, &ctx, &current).await?;
    let closed =
        store::project::close_project_tx(&mut *tx, ctx.tenant, input.id, input.reason.as_deref())
            .await
            .map_err(|error| store_error(error, "projects.close"))?;
    let project = match closed {
        Some(project) => project,
        None => {
            // A concurrent close won between the read and the update: the same conflict the
            // status guard above answers.
            let current = load_project(tx, ctx.tenant, input.id).await?;
            return Err(ActionError::new(
                409,
                "conflict",
                format!(
                    "project {} is {}; only an open project can be closed",
                    current.id, current.status
                ),
            ));
        }
    };
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| store_error(error, "projects.close"))?;
    // The row is not the whole close: a consumer subscribed to the project aggregate must see
    // it, so the event is appended in the same transaction as the status change (v1-project-1).
    let event = store::NewEvent {
        topic: format!("project:{}", project.id),
        event_type: "project.updated".to_owned(),
        aggregate_type: "project".to_owned(),
        aggregate_id: project.id,
        payload: serde_json::json!({"id": project.id, "changed": ["status"]}),
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append_occurrence(&mut *tx, ctx.tenant, &event)
        .await
        .map_err(|error| {
            tracing::error!(%error, "append project event");
            ActionError::internal()
        })?;
    Ok(project_view(&project, &boards))
}

/// `projects.close_request` — the programme's closure request.
///
/// The close is a decision, not a status edit: this writes the draft closure asset and opens the
/// closure gate a distinct delegate decides, then returns. `projects.close` reads that gate and
/// performs the close; the asset is approved by the gate's deciding approver, never by its author.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProjectCloseRequestIn {
    /// The project.
    pub id: Uuid,
    /// The closure narrative written into the draft closure asset.
    pub closure: String,
    /// The published P0 standing-delegation decision output.
    pub delegation_ref: Uuid,
    /// The acceptance manifest the closure gate is decided on.
    #[serde(default)]
    pub evidence: serde_json::Value,
    /// Why the project closes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `projects.close_request`'s result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProjectCloseRequestOut {
    /// The project.
    pub project_id: Uuid,
    /// `requested` — the project is not closed yet.
    pub status: String,
    /// The draft closure asset.
    pub closure_asset_id: Uuid,
    /// The closure gate a distinct approver decides.
    pub approval_id: Uuid,
}

#[crate::action(
    name = "projects.close_request",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_close_request(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectCloseRequestIn,
) -> Result<HandlerOutput<ProjectCloseRequestOut>, ActionError> {
    if input.closure.trim().is_empty() {
        return Err(invalid("closure", "required", "must not be empty"));
    }
    // Two requests at the same moment open one gate: the second waits here and then reads the
    // first one's pending gate.
    sqlx::query("SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2 FOR NO KEY UPDATE")
        .bind(ctx.tenant.as_uuid())
        .bind(input.id)
        .execute(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, "projects.close_request: lock the project");
            ActionError::internal()
        })?;
    let project = load_project(tx, ctx.tenant, input.id).await?;
    if project.programme_id.is_none() {
        return Err(ActionError::new(
            409,
            "not_a_programme_project",
            "a standalone project closes through projects.close",
        ));
    }
    if matches!(project.status.as_str(), "closed" | "archived") {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "project {} is {}; only an open project can request a close",
                project.id, project.status
            ),
        ));
    }
    // Fail fast: a review that still carries an open item cannot become a closure, so the request
    // refuses before a gate opens or a draft asset is written (owner ruling 2026-12-11). The close
    // gate calls the same check, so a review edited after the request is caught there too.
    crate::programme::assert_closure_reviews_carry_no_open_items(&mut *tx, ctx.tenant, project.id)
        .await?;
    crate::programme::assert_delegation_ref(&mut *tx, ctx.tenant, input.delegation_ref).await?;
    let since = crate::programme::reopened_at(&project)?;
    let mut superseded_gate: Option<Uuid> = None;
    if let Some((gate_id, status)) =
        crate::pm::latest_gate_tx(&mut *tx, ctx.tenant, project.id, "closure", since).await?
    {
        // A pending gate, or an approved gate that already carries the human approve the close
        // guard reads, blocks a second request. An approved gate decided only by a delegated
        // rule/agent act is the pre-#1460 deadlock: `projects.close` refuses
        // `closure_human_decision_required`, and the decision writer refuses a non-pending
        // gate, so a superseding request is the one recovery path (#1830). An approved gate
        // decided before the current scope baseline is the same dead end (#4608), and so is one
        // whose closure review changed after the decision (`closure_document_stale`). A rejected,
        // expired or voided gate cannot be decided again either, so the closure is requested
        // anew; that gate and its decisions stay as they are.
        let human = store::approval::approval_counts_tx(&mut *tx, ctx.tenant, gate_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "projects.close_request: read the closure decisions");
                ActionError::internal()
            })?;
        let stale = status == "approved"
            && (crate::programme::stale_close_approval(&mut *tx, ctx.tenant, &project, gate_id)
                .await?
                .is_some()
                || crate::programme::stale_closure_document_tx(&mut *tx, ctx.tenant, gate_id)
                    .await?
                    .is_some());
        let stands = match status.as_str() {
            "rejected" | "expired" | "voided" => false,
            "approved" => human && !stale,
            _ => true,
        };
        if stands {
            return Err(ActionError::new(
                409,
                "closure_already_requested",
                format!(
                    "the closure gate {gate_id} is {status}{}; decide it and close, do not \
                     request a second",
                    if human {
                        " and carries a human decision"
                    } else {
                        ""
                    }
                ),
            ));
        }
        superseded_gate = Some(gate_id);
    }
    // The key is unique per tenant + kind. A superseding request does not change the project's
    // version, so the version alone would collide with the asset the superseded gate cites; the
    // superseded gate id makes each supersession's asset distinct (#1830).
    let closure_key = match superseded_gate {
        Some(gate_id) => format!(
            "{}-CLOSURE-{}-{}",
            project.key,
            project.version,
            gate_id.simple()
        ),
        None => format!("{}-CLOSURE-{}", project.key, project.version),
    };
    let mut closure = NewAsset::new(
        AssetKind::Closure,
        closure_key,
        format!("Closure — {}", project.name),
    );
    closure.body = input.closure;
    closure.project_id = Some(project.id);
    closure.owner_user_id = Some(ctx.actor_id);
    closure.author_id = Some(ctx.actor_id);
    let asset = store::governance::insert_asset_tx(&mut *tx, ctx.tenant, &closure)
        .await
        .map_err(|error| {
            tracing::error!(%error, "projects.close_request: insert closure");
            ActionError::internal()
        })?;
    let mut description = input
        .reason
        .unwrap_or_else(|| format!("Close {}", project.key));
    let mut meta = serde_json::json!({
        "closure_asset_id": asset.id.to_string(),
        "delegation_ref": input.delegation_ref.to_string(),
        "evidence": input.evidence,
    });
    // The approver reads the description, so an earlier rejection stands in front of what the
    // requester wrote. Its note is not copied: a gate's `meta` is published in the snapshot and
    // a decision's note is not.
    if let Some(earlier) = latest_closure_rejection(&mut *tx, ctx.tenant, project.id, since).await?
    {
        description = format!("{} {description}", earlier.sentence());
        meta["earlier_rejection"] = serde_json::json!({
            "approval_id": earlier.approval_id,
            "rejected_at": earlier.rejected_at,
            "count": earlier.count,
        });
    }
    meta["description"] = serde_json::Value::String(description);
    let approval_id =
        crate::pm::open_gate(&mut *tx, &ctx, project.id, "closure", "pm", None, meta).await?;
    Ok(HandlerOutput::created(ProjectCloseRequestOut {
        project_id: project.id,
        status: "requested".to_owned(),
        closure_asset_id: asset.id,
        approval_id,
    }))
}

/// The newest rejected closure gate of a project in its current lifecycle.
#[derive(sqlx::FromRow)]
struct ClosureRejection {
    approval_id: Uuid,
    rejected_at: chrono::DateTime<chrono::Utc>,
    /// How many closure gates were rejected in this lifecycle.
    count: i64,
}

impl ClosureRejection {
    /// What the approver of the next request reads.
    fn sentence(&self) -> String {
        let when = self.rejected_at.format("%Y-%m-%d");
        let which = if self.count == 1 {
            format!("1 earlier closure request was rejected, on {when}")
        } else {
            format!(
                "{} earlier closure requests were rejected, the last on {when}",
                self.count
            )
        };
        format!(
            "{which} (approval {}); the reason is on that decision.",
            self.approval_id
        )
    }
}

/// Read the newest rejection of a closure since `since`, whatever was requested after it.
async fn latest_closure_rejection(
    conn: &mut PgConnection,
    tenant: store::TenantId,
    project_id: Uuid,
    since: Option<chrono::DateTime<chrono::Utc>>,
) -> Result<Option<ClosureRejection>, ActionError> {
    sqlx::query_as(
        "SELECT a.id AS approval_id, count(*) OVER () AS count,
                COALESCE((SELECT max(d.created_at) FROM approval_decision d
                           WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id
                             AND d.decision = 'reject'), a.updated_at) AS rejected_at
           FROM approval a
          WHERE a.tenant_id = $1 AND a.project_id = $2 AND a.gate = 'closure'
            AND a.status = 'rejected' AND ($3::timestamptz IS NULL OR a.created_at > $3)
          ORDER BY a.created_at DESC, a.id DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(since)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| {
        tracing::error!(%error, "projects.close_request: read the earlier rejections");
        ActionError::internal()
    })
}

/// `projects.charter` — the retrospective rework's charter path: the project already exists.
///
/// `pm.charter` creates the project AND its charter, so it cannot re-charter a project that was
/// closed and is being reworked. This writes the same asset and opens the same gate for an
/// EXISTING project. It refuses once the charter gate is approved: re-chartering a chartered
/// project would open a second gate over the same lifecycle, which is the bypass this action
/// exists to avoid, not repeat.
#[crate::action(
    name = "projects.charter",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_charter(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectCharterIn,
) -> Result<HandlerOutput<ProjectCharterOut>, ActionError> {
    if input.charter.trim().is_empty() {
        return Err(invalid("charter", "required", "must not be empty"));
    }
    let project = load_project(tx, ctx.tenant, input.project_id).await?;
    if let Some(approval_id) =
        crate::pm::standing_charter_gate(&mut *tx, ctx.tenant, project.id).await?
    {
        return Err(ActionError::new(
            409,
            "charter_approved",
            format!(
                "project {} already has an approved charter gate ({approval_id})",
                project.id
            ),
        ));
    }
    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Charter — {}", project.name));
    let mut charter = NewAsset::new(
        AssetKind::Charter,
        format!("{}-CHARTER", project.key),
        title,
    );
    charter.body = input.charter;
    charter.project_id = Some(project.id);
    charter.owner_user_id = Some(ctx.actor_id);
    charter.author_id = Some(ctx.actor_id);
    let asset = store::governance::insert_asset_tx(&mut *tx, ctx.tenant, &charter)
        .await
        .map_err(|error| {
            tracing::error!(%error, "projects.charter: insert charter");
            ActionError::internal()
        })?;
    let approval_id = crate::pm::open_gate(
        &mut *tx,
        &ctx,
        project.id,
        "charter",
        "pm",
        None,
        serde_json::json!({
            "charter_asset_id": asset.id.to_string(),
            "description": format!("Approve the charter for {}", project.key),
        }),
    )
    .await?;
    Ok(HandlerOutput::created(ProjectCharterOut {
        project_id: project.id,
        charter_asset_id: asset.id,
        approval_id,
    }))
}

/// `projects.reopen` — the retrospective rework's one backward transition.
///
/// Only a CLOSED project whose `meta.viability` is exactly `"rework"` moves back to `active`.
/// The verdict is written by `projects.programme_meta` (which now owns the key), and the reason,
/// decision reference, measured cost and scope are recorded on the row, so the reopen is a
/// governance record rather than a status edit.
#[crate::action(
    name = "projects.reopen",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_reopen(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectReopenIn,
) -> Result<ProjectView, ActionError> {
    let action = "projects.reopen";
    if input.reason.trim().is_empty() {
        return Err(invalid("reason", "required", "must not be empty"));
    }
    if input.decision_ref.trim().is_empty() {
        return Err(invalid("decision_ref", "required", "must not be empty"));
    }
    if input.cost.trim().is_empty() {
        return Err(invalid("cost", "required", "must not be empty"));
    }
    if input.scope.trim().is_empty() {
        return Err(invalid("scope", "required", "must not be empty"));
    }
    let current = load_project(tx, ctx.tenant, input.id).await?;
    if current.status != "closed" {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "project {} is {}; only a closed project can be reopened",
                current.id, current.status
            ),
        ));
    }
    let verdict = current.meta.get("viability");
    if verdict.and_then(serde_json::Value::as_str) != Some("rework") {
        let current_verdict = match verdict {
            Some(serde_json::Value::String(value)) => format!("\"{value}\""),
            Some(value) => value.to_string(),
            None => "absent".to_owned(),
        };
        return Err(ActionError::new(
            409,
            "rework_verdict_missing",
            format!(
                "project {} has meta.viability {current_verdict}; only a project the retrospective \
                 judged \"rework\" can be reopened",
                current.id
            ),
        ));
    }
    let reopened = store::project::reopen_project_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        input.reason.trim(),
        input.decision_ref.trim(),
        input.cost.trim(),
        input.scope.trim(),
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let Some(project) = reopened else {
        // A concurrent transition won between the read and the update: the same conflict the
        // status guard above answers.
        let current = load_project(tx, ctx.tenant, input.id).await?;
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "project {} is {}; only a closed project can be reopened",
                current.id, current.status
            ),
        ));
    };
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(project_view(&project, &boards))
}

/// Refuse a `meta` patch that names a protected key `writer` does not own
/// ([`conveyor_domain::project_meta`]). Every gate reads these keys, so an edit that could set or
/// erase one would neuter the gate that depends on it.
fn refuse_foreign_meta(
    patch: &serde_json::Map<String, serde_json::Value>,
    writer: Option<MetaOwner>,
    action: &str,
) -> Result<(), ActionError> {
    match project_meta::foreign_key(patch, writer) {
        Some((key, owner)) => Err(invalid(
            "meta",
            "meta_key_protected",
            format!(
                "`{key}` is {}-owned and cannot be written through {action}",
                owner.as_str()
            ),
        )),
        None => Ok(()),
    }
}

/// A status-guarded transition shared by the transitions that are not `close` (CONTRACT §3).
async fn transition_project(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
    from: &[&str],
    to: &str,
    action: &str,
) -> Result<ProjectView, ActionError> {
    let Some(project) =
        store::project::transition_project_status_tx(&mut *tx, ctx.tenant, id, from, to)
            .await
            .map_err(|error| store_error(error, action))?
    else {
        let current = load_project(tx, ctx.tenant, id).await?;
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "project {} is {}; only a {} project moves to {to}",
                current.id,
                current.status,
                from.join(" or ")
            ),
        ));
    };
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(project_view(&project, &boards))
}

/// Activate a draft (or paused) project. Every planned/authorised/in_review/closed tranche is
/// work-authorised automatically (#4677); a programme project activates there and is refused
/// in a paused, stopped, retired or undeclared tranche. The automatic start after activation
/// still obeys the shared closure-turn/authorisation brake (Handoff mode).
#[crate::action(
    name = "projects.activate",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_activate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<ProjectView, ActionError> {
    let project = load_project(tx, ctx.tenant, input.id).await?;
    if project.status != "draft" && project.status != "paused" {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "project {} is {}; only a draft or paused project can be activated",
                project.id, project.status
            ),
        ));
    }
    if project.programme_id.is_some() {
        let state = store::spine::project_tranche_state_tx(&mut *tx, ctx.tenant, project.id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "projects.activate: read the project's tranche");
                ActionError::internal()
            })?;
        // Fail closed: a programme project with no tranche row is a data defect, not an
        // ungoverned project. Every non-retired tranche is work-authorised automatically
        // (#4677); only a retired tranche refuses activation.
        match state {
            store::spine::ProjectTrancheState::Missing => {
                return Err(ActionError::new(
                    409,
                    "tranche_not_authorised",
                    format!(
                        "project {} belongs to a programme that declares no tranche; it cannot start",
                        project.id
                    ),
                ));
            }
            store::spine::ProjectTrancheState::State { number, state } => {
                if !matches!(
                    state.as_str(),
                    "planned" | "authorised" | "in_review" | "closed"
                ) {
                    return Err(ActionError::new(
                        409,
                        "tranche_not_authorised",
                        format!(
                            "project {} sits in {state} tranche {number}; paused, stopped and retired tranches are not work-authorised",
                            project.id
                        ),
                    ));
                }
            }
            // Unreachable: the branch is guarded by `programme_id.is_some()`.
            store::spine::ProjectTrancheState::Standalone => {}
        }
    }
    let _ = transition_project(
        tx,
        &ctx,
        input.id,
        &["draft", "paused"],
        "active",
        "projects.activate",
    )
    .await?;
    // #2609: activation is a handoff — retry the pending start through the one seam. A missing
    // start process or unready capability is recorded as a pending reason on the project, not
    // a failed activation; the project starts once when the content is ready.
    start_project_tx(&mut *tx, ctx.clone(), input.id, StartProjectMode::Handoff).await?;
    let project = load_project(tx, ctx.tenant, input.id).await?;
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| store_error(error, "projects.activate"))?;
    Ok(project_view(&project, &boards))
}

/// Pause an active project. Pausing is reversible through `projects.activate`.
#[crate::action(
    name = "projects.pause",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_pause(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<ProjectView, ActionError> {
    transition_project(tx, &ctx, input.id, &["active"], "paused", "projects.pause").await
}

/// Archive a project. Archiving is terminal for the row; the archive *decision* is a governance
/// record (the rework's retirement record), not a second approval here.
///
/// A `closed` project archives on the status guard alone (unchanged). A `draft`, `active` or
/// `paused` non-programme project archives through the close gate
/// (`assert_project_can_close`: declared closure outputs published, closure reviews closed, any
/// closure gate approved by a distinct person, or by an agent role the tenant gave the closure
/// to), and an active/paused project must still be unstarted — no start recorded, no run, no card
/// beyond its start card, no WBS node (`store::project::project_is_unstarted_tx`). An agent may
/// archive a draft; an active or paused project is archived by a person (`403` otherwise). A
/// started project, a programme project
/// (which closes through its closure gate), and any other status are refused `409`; an absent
/// project is `404`.
#[crate::action(
    name = "projects.archive",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_archive(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<ProjectView, ActionError> {
    let action = "projects.archive";
    let current = load_project(tx, ctx.tenant, input.id).await?;
    match current.status.as_str() {
        // The closed -> archived path is unchanged: the close gate already ran.
        "closed" => {
            transition_project(
                tx,
                &ctx,
                input.id,
                &["closed"],
                "archived",
                "projects.archive",
            )
            .await
        }
        "draft" | "active" | "paused" => {
            if current.programme_id.is_some() {
                return Err(ActionError::new(
                    409,
                    "programme_project_archive_requires_close",
                    format!(
                        "project {} belongs to a programme; it closes through its closure gate and \
                         archives from closed",
                        current.id
                    ),
                ));
            }
            crate::pm::refuse_pending_closure_gate_tx(&mut *tx, ctx.tenant, current.id, None)
                .await?;
            // A non-programme project archives through the one close gate (declared closure
            // outputs published, closure reviews closed, any closure gate approved); a
            // standalone project with no closure gate passes it unchanged.
            crate::programme::assert_project_can_close(&mut *tx, ctx.tenant, current.id).await?;
            // #4282: an active (or paused) project that has already started carries recorded
            // work and is refused; only an unstarted row has no closure gate to earn.
            if current.status != "draft" {
                let unstarted =
                    store::project::project_is_unstarted_tx(&mut *tx, ctx.tenant, current.id)
                        .await
                        .map_err(|error| store_error(error, action))?;
                if !unstarted {
                    return Err(ActionError::new(
                        409,
                        "project_started",
                        format!(
                            "project {} is {} and has started; only a closed project, or an \
                             unstarted non-programme project, moves to archived",
                            current.id, current.status
                        ),
                    ));
                }
                // conveyor#4616: this ends an open project without a closure approval, so a
                // person does it.
                if crate::control::approvals::decider_kind_tx(&mut *tx, &ctx).await?
                    != DeciderKind::Human
                {
                    return Err(crate::control::approvals::closure_person_required(format!(
                        "project {} is {}; an open project is archived by a person",
                        current.id, current.status
                    )));
                }
            }
            // Only from the status the checks above read: a draft activated meanwhile is refused.
            transition_project(
                tx,
                &ctx,
                input.id,
                &[current.status.as_str()],
                "archived",
                "projects.archive",
            )
            .await
        }
        status => Err(ActionError::new(
            409,
            "conflict",
            format!(
                "project {} is {status}; only a draft, active, paused or closed project moves to \
                 archived",
                current.id
            ),
        )),
    }
}

/// Edit a project's own fields. Version-guarded: a stale `If-Match` writes nothing.
#[crate::action(
    name = "projects.update",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectUpdateIn,
) -> Result<HandlerOutput<ProjectView>, ActionError> {
    let action = "projects.update";
    // Status is not an edit: the transitions are `projects.activate`, `projects.pause`,
    // `projects.close` and `projects.archive`, each with its own gate and approval target.
    if input.status.is_some() {
        return Err(invalid(
            "status",
            "status_not_editable",
            "status changes through projects.activate, projects.pause, projects.close or projects.archive",
        ));
    }
    if let Some(serde_json::Value::Object(extra)) = input.meta.as_ref() {
        refuse_foreign_meta(extra, None, action)?;
    }
    // `meta.limits` is a project-editable setting; validate it at the edit so an invalid spend
    // ceiling is refused before it is stored as well as when the start seam reads it.
    if let Some(extra) = input.meta.as_ref() {
        validate_project_start_limits_update(extra)?;
    }
    let project = load_project(tx, ctx.tenant, input.id).await?;
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let expected = crate::control::require_precondition_with(
        &ctx,
        action,
        serde_json::to_value(project_view(&project, &boards)).unwrap_or(serde_json::Value::Null),
    )?;
    if let Some(name) = input.name.as_deref()
        && name.trim().is_empty()
    {
        return Err(invalid("name", "required", "must not be empty"));
    }
    // A type that names no live catalogue row would make every move deny, so it is refused
    // here exactly as `projects.create` refuses it (#206).
    if let Some(code) = input.project_type_code.as_deref() {
        let code = conveyor_domain::Code::parse(code)
            .map_err(|error| invalid("project_type_code", "invalid_value", error.to_string()))?;
        let entry = store::catalogue::get_catalogue_entry_tx(
            &mut *tx,
            ctx.tenant,
            conveyor_domain::CatalogueKind::ProjectType,
            &code,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "read project type");
            ActionError::internal()
        })?;
        if entry.is_none_or(|entry| !entry.is_active) {
            return Err(invalid(
                "project_type_code",
                "invalid_value",
                "no active project_type catalogue row has this code in this tenant",
            ));
        }
    }
    let mut changed = Vec::new();
    if input.name.is_some() {
        changed.push("name");
    }
    if input.description.is_some() {
        changed.push("description");
    }
    if input.project_type_code.is_some() {
        changed.push("project_type_code");
    }
    if input.repo_url.is_some() {
        changed.push("repo_url");
    }
    if input.programme_stage.is_some() {
        changed.push("programme_stage");
    }
    if input.meta.is_some() {
        changed.push("meta");
    }
    if changed.is_empty() {
        return Err(invalid(
            "name",
            "invalid_value",
            "nothing to update: supply name, description, project_type_code, repo_url, \
             programme_stage or meta",
        ));
    }
    // The stage vocabulary is closed (0138): a value outside it would fail the column CHECK as
    // a 500, so it is a named 422 here.
    if let Some(stage) = input.programme_stage.as_deref()
        && !matches!(stage, "definition" | "capability" | "delivery")
    {
        return Err(invalid(
            "programme_stage",
            "unknown_stage",
            "programme_stage must be definition, capability or delivery",
        ));
    }
    // Metadata is merged, not replaced: the seed owns keys this action does not (`issues`,
    // `depends_on`, `plan_status`), and an edit must not erase them.
    let meta = input.meta.map(|extra| {
        let mut merged = project.meta.clone();
        if let (serde_json::Value::Object(target), serde_json::Value::Object(source)) =
            (&mut merged, extra)
        {
            for (key, value) in source {
                target.insert(key, value);
            }
        }
        merged
    });
    let patch = ProjectPatch {
        name: input.name.map(|name| name.trim().to_owned()),
        description: input.description,
        // Always None: a supplied status was refused above.
        status: None,
        project_type_code: input.project_type_code,
        repo_url: input.repo_url,
        programme_stage: input.programme_stage,
        programme_id: None,
        portfolio_id: None,
        meta,
    };
    let updated = store::project::update_project_tx(
        &mut *tx, ctx.tenant, input.id, expected, &patch,
    )
    .await
    .map_err(|error| match error {
        store::project::ProjectStoreError::NotFound => ActionError::resource_not_found("project"),
        store::project::ProjectStoreError::VersionMismatch { current } => {
            ActionError::precondition(format!(
                "{action}: the project is at version {}, not the version the caller supplied",
                current.get()
            ))
        }
        other => {
            tracing::error!(error = %other, "update project");
            ActionError::internal()
        }
    })?;
    // Reconcile the ADM phase nodes when a project is or becomes architecture-governed (its
    // type is architecture, or its meta declares adm_phase).
    store::architecture::materialise_adm_phases_for_project_tx(
        &mut *tx,
        ctx.tenant,
        updated.id,
        updated.project_type_code.as_deref(),
        &updated.meta,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "projects.update: materialise ADM phases");
        ActionError::internal()
    })?;
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, updated.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let event = store::NewEvent {
        topic: format!("project:{}", updated.id),
        event_type: "project.updated".to_owned(),
        aggregate_type: "project".to_owned(),
        aggregate_id: updated.id,
        payload: serde_json::json!({"id": updated.id, "changed": changed}),
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append_occurrence(&mut *tx, ctx.tenant, &event)
        .await
        .map_err(|error| {
            tracing::error!(%error, "append project event");
            ActionError::internal()
        })?;
    let etag = crate::control::etag_of(i64::try_from(updated.version.get()).unwrap_or(i64::MAX));
    Ok(HandlerOutput::ok(project_view(&updated, &boards)).with_etag(etag))
}

/// The tranche number a `meta.tranche` value names: a JSON integer or a string of digits.
fn programme_tranche_number(value: &serde_json::Value) -> Option<i32> {
    match value {
        serde_json::Value::Number(number) => number.as_i64().and_then(|n| i32::try_from(n).ok()),
        serde_json::Value::String(raw) => raw.trim().parse::<i32>().ok(),
        _ => None,
    }
}

/// Read a project's `tranche_id` column inside the caller's transaction.
async fn project_tranche_id_tx(
    tx: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    project_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT tranche_id FROM project WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await
}

/// Resolve the `tranche_id` column a `projects.programme_meta` `meta.tranche` write assigns.
///
/// The start gate (`project_tranche_state_tx`) prefers the `tranche_id` column over the legacy
/// `meta.tranche`, so the column follows the edit. `null` clears the assignment. When the
/// project belongs to a programme and the number names a row of that programme's plan, the
/// column points at that row; a number with no row, or a standalone project, writes no
/// `tranche_id` (NULL), so the gate reads `meta.tranche` and fails closed (`Missing`) instead
/// of silently keeping an earlier tranche.
async fn resolve_programme_meta_tranche(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
    programme_id: Option<Uuid>,
    raw: &serde_json::Value,
) -> Result<Option<Uuid>, ActionError> {
    if raw.is_null() {
        return Ok(None);
    }
    let number = programme_tranche_number(raw).ok_or_else(|| {
        invalid(
            "tranche",
            "invalid_value",
            "meta.tranche must be a tranche number",
        )
    })?;
    let Some(programme_id) = programme_id else {
        // A standalone project has no tranche assignment; the gate ignores `meta.tranche`.
        return Ok(None);
    };
    let tranches = store::spine::list_tranches_tx(&mut *tx, ctx.tenant, programme_id, true)
        .await
        .map_err(|error| crate::spine::spine_error(error, action))?;
    Ok(tranches
        .into_iter()
        .find(|tranche| tranche.number == number)
        .map(|tranche| tranche.id))
}

/// The project key one `meta.depends_on` entry names: a bare key string, or the `to`/`project`
/// field of an object (the shapes the 0183 backfill reads).
fn depends_on_key(item: &serde_json::Value) -> Option<String> {
    let raw = match item {
        serde_json::Value::String(key) => key.trim().to_owned(),
        serde_json::Value::Object(object) => object
            .get("to")
            .and_then(serde_json::Value::as_str)
            .or_else(|| object.get("project").and_then(serde_json::Value::as_str))
            .map(str::trim)
            .unwrap_or_default()
            .to_owned(),
        _ => String::new(),
    };
    (!raw.is_empty()).then_some(raw)
}

/// Replace the typed `blocks` edges a project's `meta.depends_on` declares.
///
/// The edges are the dependency authority every start gate reads (`assert_dependencies_met`),
/// so a `projects.programme_meta` write of `meta.depends_on` must maintain them, not just the
/// meta key. The declared list replaces the project's earlier `meta.depends_on`-derived `blocks`
/// edges (source `meta.depends_on`); edges from any other source are left intact. Each entry
/// resolves to a project in this tenant — a bare key or `{to|project}` — and an unknown key,
/// self-reference or cycle is refused by name rather than silently dropped.
async fn replace_meta_depends_on_blocks_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
    project_id: Uuid,
    programme_id: Option<Uuid>,
    raw: &serde_json::Value,
) -> Result<(), ActionError> {
    let items = raw.as_array().ok_or_else(|| {
        invalid(
            "depends_on",
            "invalid_value",
            "meta.depends_on must be an array of project keys or {to|project} objects",
        )
    })?;
    let mut blockers: Vec<Uuid> = Vec::new();
    for item in items {
        let key = depends_on_key(item).ok_or_else(|| {
            invalid(
                "depends_on",
                "invalid_value",
                "each depends_on entry must be a project key string or an object with `to`/`project`",
            )
        })?;
        let blocker = store::project::get_project_by_key_tx(&mut *tx, ctx.tenant, &key)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| {
                invalid(
                    "depends_on",
                    "unknown_project",
                    format!("depends_on names unknown project key `{key}`"),
                )
            })?;
        if blocker.id == project_id {
            return Err(invalid(
                "depends_on",
                "self_dependency",
                "a project cannot depend on itself",
            ));
        }
        if !blockers.contains(&blocker.id) {
            blockers.push(blocker.id);
        }
    }
    store::spine::delete_meta_depends_on_blocks_tx(&mut *tx, ctx.tenant, project_id)
        .await
        .map_err(|error| crate::spine::spine_error(error, action))?;
    // An edge from another source may already name the same blocker; keep it and do not
    // insert a duplicate (the edge key would refuse it).
    let existing: Vec<Uuid> = store::spine::list_dependencies_tx(&mut *tx, ctx.tenant, project_id)
        .await
        .map_err(|error| crate::spine::spine_error(error, action))?
        .into_iter()
        .filter(|edge| edge.kind == "blocks" && edge.to_project == project_id)
        .map(|edge| edge.from_project)
        .collect();
    for blocker_id in blockers {
        if existing.contains(&blocker_id) {
            continue;
        }
        store::spine::insert_dependency_tx(
            &mut *tx,
            ctx.tenant,
            programme_id,
            blocker_id,
            project_id,
            "blocks",
            &serde_json::json!({"source": "meta.depends_on"}),
        )
        .await
        .map_err(|error| crate::spine::spine_error(error, action))?;
    }
    Ok(())
}

/// `projects.programme_meta` — the programme's own write path for the keys it owns.
///
/// `projects.update` refuses these keys; the seed and this action are the two writers. The
/// console uses it to set a project's class, tranche and plan path under the programme's
/// `portfolio:write` authority.
///
/// Two programme-owned keys feed gates, so the write maintains the typed rows those gates read:
/// `meta.depends_on` replaces the project's `meta.depends_on`-derived `blocks` edges with the
/// supplied list (edges from other sources stay), and `meta.tranche` keeps the `tranche_id`
/// column and the active `project_tranche_membership` in step with the programme's tranche row
/// of that number (or clears both when no row matches) while keeping the meta key for display.
#[crate::action(
    name = "projects.programme_meta",
    version = 1,
    kind = "internal",
    scopes = ["portfolio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_programme_meta(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectProgrammeMetaIn,
) -> Result<HandlerOutput<ProjectView>, ActionError> {
    let action = "projects.programme_meta";
    // #2191: the call may merge programme-owned meta, place the project under a programme, or
    // both. A placement is programme work, so it rides the same `portfolio:write` action rather
    // than the general edit (`projects.update`) whose write scope is narrower.
    let meta_extra = match input.meta.as_ref() {
        None => None,
        Some(serde_json::Value::Object(extra)) if extra.is_empty() => None,
        Some(serde_json::Value::Object(extra)) => Some(extra),
        Some(_) => return Err(invalid("meta", "invalid_value", "meta must be an object")),
    };
    if meta_extra.is_none() && input.programme_id.is_none() {
        return Err(invalid(
            "meta",
            "required",
            "supply at least one programme-owned key or a programme_id",
        ));
    }
    if let Some(extra) = meta_extra {
        if extra.contains_key("plateau") {
            return Err(invalid(
                "plateau",
                "meta_key_retired",
                "the programme stage is the project.programme_stage column; meta.plateau was \
                 removed in 0137",
            ));
        }
        refuse_foreign_meta(extra, Some(MetaOwner::Programme), action)?;
        if let Some(key) = extra.keys().find(|key| project_meta::owner(key).is_none()) {
            return Err(invalid(
                "meta",
                "meta_key_not_programme",
                format!("`{key}` is not programme-owned; edit it through projects.update"),
            ));
        }
        // A declaration that cannot be read would count as "nothing declared".
        if let Some(key) = project_meta::OUTPUT_DECLARATIONS.into_iter().find(|key| {
            extra
                .get(*key)
                .is_some_and(|value| !project_meta::is_output_declaration(value))
        }) {
            return Err(invalid(
                key,
                "invalid_value",
                format!("{key} must be a list of output names, or null"),
            ));
        }
    }
    let project = load_project(tx, ctx.tenant, input.id).await?;
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let expected = crate::control::require_precondition_with(
        &ctx,
        action,
        serde_json::to_value(project_view(&project, &boards)).unwrap_or(serde_json::Value::Null),
    )?;
    // A placement names a programme in this tenant; its portfolio is the programme's portfolio.
    let placement = match input.programme_id {
        Some(programme_id) => {
            let record = store::portfolio::get_programme_tx(&mut *tx, ctx.tenant, programme_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "read programme for placement");
                    ActionError::internal()
                })?;
            Some(record.ok_or_else(|| ActionError::resource_not_found("programme"))?)
        }
        None => None,
    };
    let meta = if let Some(extra) = meta_extra {
        let mut merged = project.meta.clone();
        if let serde_json::Value::Object(target) = &mut merged {
            for (key, value) in extra {
                // The ADM phase vocabulary is lowercase on write and case-insensitive on read.
                let value = if key == "adm_phase" {
                    let Some(raw) = value.as_str() else {
                        return Err(invalid(
                            "adm_phase",
                            "invalid_value",
                            "adm_phase must be an ADM phase code",
                        ));
                    };
                    let phase = raw.trim().to_ascii_lowercase();
                    if !conveyor_domain::architecture::is_phase(&phase) {
                        return Err(invalid(
                            "adm_phase",
                            "invalid_value",
                            "adm_phase must be preliminary or a..h",
                        ));
                    }
                    serde_json::Value::String(phase)
                } else {
                    value.clone()
                };
                target.insert(key.clone(), value);
            }
        }
        Some(merged)
    } else {
        None
    };
    // The programme whose tranche plan the gate reads: a placement names it, otherwise the
    // project's existing programme.
    let effective_programme = placement
        .as_ref()
        .map(|programme| programme.id)
        .or(project.programme_id);
    let tranche_change = match meta_extra.and_then(|extra| extra.get("tranche")) {
        Some(raw) => Some(
            resolve_programme_meta_tranche(&mut *tx, &ctx, action, effective_programme, raw)
                .await?,
        ),
        None => None,
    };
    let mut changed = Vec::new();
    if meta.is_some() {
        changed.push("meta");
    }
    if tranche_change.is_some() {
        changed.push("tranche_id");
    }
    if placement.is_some() {
        changed.push("programme_id");
        // The portfolio moves with the programme, so the event names both columns.
        changed.push("portfolio_id");
    }
    let patch = ProjectPatch {
        name: None,
        description: None,
        status: None,
        project_type_code: None,
        repo_url: None,
        programme_stage: None,
        programme_id: placement.as_ref().map(|programme| programme.id),
        portfolio_id: placement.as_ref().map(|programme| programme.portfolio_id),
        meta,
    };
    let updated = store::project::update_project_tx(
        &mut *tx, ctx.tenant, input.id, expected, &patch,
    )
    .await
    .map_err(|error| match error {
        store::project::ProjectStoreError::NotFound => ActionError::resource_not_found("project"),
        store::project::ProjectStoreError::VersionMismatch { current } => {
            ActionError::precondition(format!(
                "{action}: the project is at version {}, not the version the caller supplied",
                current.get()
            ))
        }
        other => {
            tracing::error!(error = %other, "programme project meta");
            ActionError::internal()
        }
    })?;
    if let Some(tranche_id) = tranche_change {
        let current_tranche = project_tranche_id_tx(&mut *tx, ctx.tenant, updated.id)
            .await
            .map_err(|error| store_error(error, action))?;
        match tranche_id {
            // `assign_project_tranche_tx` closes any open membership into history, opens the
            // new one and syncs the `tranche_id` column the start gate reads.
            Some(tranche_id) if current_tranche != Some(tranche_id) => {
                store::portfolio::assign_project_tranche_tx(
                    &mut *tx, ctx.tenant, updated.id, tranche_id, None,
                )
                .await
                .map_err(|error| crate::portfolio::portfolio_error(error, action))?;
            }
            // Unchanged: no new membership history row, no column write.
            Some(_) => {}
            // `null`, or a tranche number with no matching row: close the active membership
            // (which also clears the column), and clear a stray column when none was open.
            None => match store::portfolio::unassign_project_tranche_tx(
                &mut *tx, ctx.tenant, updated.id,
            )
            .await
            {
                Ok(()) => {}
                Err(store::portfolio::PortfolioStoreError::NoActiveMembership { .. }) => {
                    if current_tranche.is_some() {
                        store::project::set_project_tranche_tx(
                            &mut *tx, ctx.tenant, updated.id, None,
                        )
                        .await
                        .map_err(|error| store_error(error, action))?;
                    }
                }
                Err(error) => return Err(crate::portfolio::portfolio_error(error, action)),
            },
        }
    }
    if let Some(extra) = meta_extra
        && let Some(raw) = extra.get("depends_on")
    {
        replace_meta_depends_on_blocks_tx(
            &mut *tx,
            &ctx,
            action,
            updated.id,
            effective_programme,
            raw,
        )
        .await?;
    }
    // Reconcile the ADM phase nodes for a project that declares meta.adm_phase (or is type
    // architecture): the programme-owned phase write gets the nine nodes exactly once.
    store::architecture::materialise_adm_phases_for_project_tx(
        &mut *tx,
        ctx.tenant,
        updated.id,
        updated.project_type_code.as_deref(),
        &updated.meta,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "projects.programme_meta: materialise ADM phases");
        ActionError::internal()
    })?;
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, updated.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let event = store::NewEvent {
        topic: format!("project:{}", updated.id),
        event_type: "project.updated".to_owned(),
        aggregate_type: "project".to_owned(),
        aggregate_id: updated.id,
        payload: serde_json::json!({"id": updated.id, "changed": changed}),
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append_occurrence(&mut *tx, ctx.tenant, &event)
        .await
        .map_err(|error| {
            tracing::error!(%error, "append project event");
            ActionError::internal()
        })?;
    let etag = crate::control::etag_of(i64::try_from(updated.version.get()).unwrap_or(i64::MAX));
    Ok(HandlerOutput::ok(project_view(&updated, &boards)).with_etag(etag))
}

/// Clone a project's configuration as a new draft project: phases, work packages and programme
/// metadata are copied; runs and deliverables are not, and the source is untouched.
#[crate::action(
    name = "projects.clone",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_clone(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectCloneIn,
) -> Result<HandlerOutput<ProjectOut>, ActionError> {
    let action = "projects.clone";
    let source = load_project(tx, ctx.tenant, input.id).await?;
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let key = match input.key.as_deref() {
        Some(raw) => validate_key(raw)?,
        None => store::project::derive_project_key_tx(&mut *tx, ctx.tenant, name)
            .await
            .map_err(|error| project_store_error(error, action))?,
    };
    let cloned = store::project::clone_project_tx(
        &mut *tx,
        ctx.tenant,
        source.id,
        &key,
        name,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| project_store_error(error, action))?;
    // A cloned architecture-governed project reconciles the nine ADM phase nodes exactly once.
    store::architecture::materialise_adm_phases_for_project_tx(
        &mut *tx,
        ctx.tenant,
        cloned.id,
        cloned.project_type_code.as_deref(),
        &cloned.meta,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "projects.clone: materialise ADM phases");
        ActionError::internal()
    })?;
    let cloned_tranche = project_tranche_id_tx(&mut *tx, ctx.tenant, cloned.id)
        .await
        .map_err(|error| store_error(error, action))?;
    if let Some(tranche_id) = cloned_tranche {
        // `clone_project_tx` copies the source's `tranche_id` column; open the matching active
        // membership in this transaction so the matrix and the column agree on the clone.
        store::portfolio::assign_project_tranche_tx(
            &mut *tx, ctx.tenant, cloned.id, tranche_id, None,
        )
        .await
        .map_err(|error| crate::portfolio::portfolio_error(error, action))?;
    }
    insert_board_from_template(&mut *tx, &ctx, cloned.id, None).await?;
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, cloned.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let board = boards.first().ok_or_else(|| {
        ActionError::new(
            409,
            "board-template-missing",
            "the cloned project has no board; the board template apply wrote nothing",
        )
    })?;
    let intake = store::list::list_of_kind_tx(&mut *tx, ctx.tenant, board.id, ListKind::Intake)
        .await
        .map_err(|error| list_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "board-template-missing",
                "the cloned project's board has no intake lane; the board template must list `intake`",
            )
        })?;
    let fallback_card_type = store::board::list_card_types_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the card types for the clone");
            ActionError::internal()
        })?
        .into_iter()
        .find(|card_type| card_type.is_active)
        .ok_or_else(|| {
            ActionError::new(
                409,
                "card-type-not-seeded",
                "no active card_type row exists in this tenant; run the catalogue seed (`migrate --seed`)",
            )
        })?;
    store::project::copy_project_wbs_tx(
        &mut *tx,
        ctx.tenant,
        source.id,
        cloned.id,
        intake.list.id,
        fallback_card_type.id,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| project_store_error(error, action))?;
    insert_start_card_and_run(&mut *tx, &ctx, cloned.id).await?;
    let project = store::project::get_project_tx(&mut *tx, ctx.tenant, cloned.id)
        .await
        .map_err(|error| store_error(error, action))?
        .unwrap_or(cloned);
    Ok(HandlerOutput::created(project_out(&project)).with_etag(project.version.etag()))
}

/// List a parent project's children in their persisted order.
#[crate::action(
    name = "projects.children",
    version = 1,
    kind = "internal",
    scopes = ["projects:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_children(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<Page<ProjectOut>, ActionError> {
    let parent = load_project(tx, ctx.tenant, input.id).await?;
    let children = store::project::list_children_tx(&mut *tx, ctx.tenant, parent.id)
        .await
        .map_err(|error| store_error(error, "projects.children"))?;
    Ok(Page {
        items: children.iter().map(project_out).collect(),
        next_cursor: None,
    })
}

/// Reorder a parent's children to exactly the supplied order.
#[crate::action(
    name = "projects.reorder_children",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_reorder_children(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectReorderChildrenIn,
) -> Result<Page<ProjectOut>, ActionError> {
    let action = "projects.reorder_children";
    let parent = load_project(tx, ctx.tenant, input.parent_project_id).await?;
    let children =
        store::project::reorder_children_tx(&mut *tx, ctx.tenant, parent.id, &input.child_ids)
            .await
            .map_err(|error| project_store_error(error, action))?;
    Ok(Page {
        items: children.iter().map(project_out).collect(),
        next_cursor: None,
    })
}

/// Set or clear a project's parent; a cycle is refused and the existing order is unchanged.
#[crate::action(
    name = "projects.set_parent",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_set_parent(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectSetParentIn,
) -> Result<ProjectView, ActionError> {
    let action = "projects.set_parent";
    let updated = store::project::set_project_parent_tx(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        input.parent_project_id,
    )
    .await
    .map_err(|error| project_store_error(error, action))?;
    let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, updated.id)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(project_view(&updated, &boards))
}

fn deliverable_error(error: DeliverableStoreError, action: &str) -> ActionError {
    match error {
        DeliverableStoreError::Parent(parent) => parent_error(parent, action),
        DeliverableStoreError::NotFound => ActionError::resource_not_found("deliverable"),
        DeliverableStoreError::NameConflict => ActionError::new(
            409,
            "name_conflict",
            "a deliverable with this name already exists in this project",
        ),
        DeliverableStoreError::CapReached { limit } => ActionError::new(
            409,
            "deliverable_cap_reached",
            format!("a project holds at most {limit} deliverables"),
        ),
        DeliverableStoreError::VersionMismatch { current } => ActionError::precondition(format!(
            "{action}: the deliverable is at version {}, not the version the caller supplied",
            current.get()
        )),
        DeliverableStoreError::Database(database) => store_error(database, action),
    }
}

fn deliverable_out(record: &DeliverableRecord) -> DeliverableOut {
    DeliverableOut {
        id: record.id.to_string(),
        project_id: record.project_id.to_string(),
        name: record.name.clone(),
        kind: record.kind.clone(),
        status: record.status.clone(),
        description: record.description.clone(),
        meta: record.meta.clone(),
        version: record.version,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

fn validate_deliverable_name(raw: &str) -> Result<String, ActionError> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    if name.chars().count() > 200 {
        return Err(invalid(
            "name",
            "invalid_value",
            "must be at most 200 characters",
        ));
    }
    Ok(name.to_owned())
}

fn validate_deliverable_kind(raw: &str) -> Result<String, ActionError> {
    let kind = raw.trim();
    if kind.is_empty() {
        return Err(invalid("kind", "required", "must not be empty"));
    }
    if kind.chars().count() > 64 {
        return Err(invalid(
            "kind",
            "invalid_value",
            "must be at most 64 characters",
        ));
    }
    Ok(kind.to_owned())
}

/// Create one deliverable attached to a project.
#[crate::action(
    name = "projects.deliverable_create",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_deliverable_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeliverableCreateIn,
) -> Result<HandlerOutput<DeliverableOut>, ActionError> {
    let action = "projects.deliverable_create";
    let name = validate_deliverable_name(&input.name)?;
    let kind = validate_deliverable_kind(&input.kind)?;
    let meta = match input.meta {
        Some(value) => {
            if !value.is_object() {
                return Err(invalid("meta", "invalid_value", "meta must be an object"));
            }
            value
        }
        None => serde_json::json!({}),
    };
    let record = store::project_deliverable::insert_deliverable_tx(
        &mut *tx,
        ctx.tenant,
        &NewDeliverable {
            project_id: input.project_id,
            name,
            kind,
            description: input.description.unwrap_or_default(),
            meta,
        },
    )
    .await
    .map_err(|error| deliverable_error(error, action))?;
    Ok(HandlerOutput::created(deliverable_out(&record))
        .with_etag(crate::control::etag_of(record.version)))
}

/// Read one project deliverable.
#[crate::action(
    name = "projects.deliverable_get",
    version = 1,
    kind = "internal",
    scopes = ["projects:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_deliverable_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<DeliverableOut, ActionError> {
    let record = store::project_deliverable::get_deliverable_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| store_error(error, "projects.deliverable_get"))?
        .ok_or_else(|| ActionError::resource_not_found("deliverable"))?;
    Ok(deliverable_out(&record))
}

/// Edit a deliverable; `If-Match` (or `_version`) is required.
#[crate::action(
    name = "projects.deliverable_update",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_deliverable_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DeliverableUpdateIn,
) -> Result<HandlerOutput<DeliverableOut>, ActionError> {
    let action = "projects.deliverable_update";
    let current = store::project_deliverable::get_deliverable_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("deliverable"))?;
    let expected = crate::control::require_precondition_with(
        &ctx,
        action,
        serde_json::to_value(deliverable_out(&current)).unwrap_or(serde_json::Value::Null),
    )?;
    let mut changed = Vec::new();
    let name = match input.name {
        Some(raw) => {
            changed.push("name");
            Some(validate_deliverable_name(&raw)?)
        }
        None => None,
    };
    let kind = match input.kind {
        Some(raw) => {
            changed.push("kind");
            Some(validate_deliverable_kind(&raw)?)
        }
        None => None,
    };
    if input.description.is_some() {
        changed.push("description");
    }
    let description = input.description;
    let meta = match input.meta {
        Some(extra) => {
            if !extra.is_object() {
                return Err(invalid("meta", "invalid_value", "meta must be an object"));
            }
            changed.push("meta");
            let mut merged = current.meta.clone();
            if let (serde_json::Value::Object(target), serde_json::Value::Object(source)) =
                (&mut merged, extra)
            {
                for (key, value) in source {
                    target.insert(key, value);
                }
            }
            Some(merged)
        }
        None => None,
    };
    if changed.is_empty() {
        return Err(invalid(
            "name",
            "invalid_value",
            "nothing to update: supply name, kind, description or meta",
        ));
    }
    let updated = store::project_deliverable::update_deliverable_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        expected,
        &DeliverablePatch {
            name,
            kind,
            description,
            meta,
        },
    )
    .await
    .map_err(|error| deliverable_error(error, action))?;
    Ok(HandlerOutput::ok(deliverable_out(&updated))
        .with_etag(crate::control::etag_of(updated.version)))
}

/// `projects.deliverable_delete`'s approval target: the deliverable this call deletes.
fn target_deliverable_delete(input: &IdIn) -> Result<String, String> {
    Ok(format!("project_deliverable/{}", input.id))
}

/// Delete a deliverable; `If-Match` (or `_version`) is required.
#[crate::action(
    name = "projects.deliverable_delete",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "destructive",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_deliverable_delete"
)]
async fn projects_deliverable_delete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<()>, ActionError> {
    let action = "projects.deliverable_delete";
    let current = store::project_deliverable::get_deliverable_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("deliverable"))?;
    let expected = crate::control::require_precondition_with(
        &ctx,
        action,
        serde_json::to_value(deliverable_out(&current)).unwrap_or(serde_json::Value::Null),
    )?;
    store::project_deliverable::delete_deliverable_tx(&mut *tx, ctx.tenant, input.id, expected)
        .await
        .map_err(|error| deliverable_error(error, action))?;
    Ok(HandlerOutput::no_content(()))
}

/// Start a deliverable, moving its status to `started`.
#[crate::action(
    name = "projects.deliverable_start",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn projects_deliverable_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<DeliverableOut>, ActionError> {
    let record = store::project_deliverable::start_deliverable_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| deliverable_error(error, "projects.deliverable_start"))?;
    Ok(HandlerOutput::ok(deliverable_out(&record))
        .with_etag(crate::control::etag_of(record.version)))
}

async fn load_project(
    tx: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    id: Uuid,
) -> Result<conveyor_domain::Project, ActionError> {
    store::project::get_project_tx(&mut *tx, tenant, id)
        .await
        .map_err(|error| store_error(error, "projects.get"))?
        .ok_or_else(|| ActionError::resource_not_found("project"))
}

/// Start — or re-attach to — the project's start process on its start card (S06c, #2609).
///
/// The task id IS the run id. `projects.execute` dispatches real work: it starts the tenant's
/// published `project_start_request_analysis.READY` process on the project's start card through
/// `process_runs_start` (materialised steps, first `process.step` job), or re-attaches to the
/// live run. When the start process is missing/not published or its capability is not ready it
/// returns `409` naming the prerequisite and creates no run; the project-start authority (#2604)
/// still runs first, so blocked, inactive, unauthorised or inception-gated projects refuse with
/// their own codes.
#[crate::action(
    name = "projects.execute",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    task = true
)]
async fn projects_execute(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProjectExecuteIn,
) -> Result<HandlerOutput<RunOut>, ActionError> {
    // The single project-start authority (#2604): active status, authorised tranche, typed
    // `blocks` dependencies and inception outputs, shared with every other launch path.
    crate::programme::assert_project_can_start(&mut *tx, ctx.tenant, input.project_id).await?;
    match start_project_tx(
        &mut *tx,
        ctx.clone(),
        input.project_id,
        StartProjectMode::Execute,
    )
    .await?
    {
        // Always 200: one representation whether this call created the start run or re-attached
        // to the live one. The ETag is the run's version either way.
        StartOutcome::Started { run, etag } | StartOutcome::Reattached { run, etag } => {
            let mut output = HandlerOutput::ok(run);
            output.etag = etag;
            Ok(output)
        }
        // Unreachable in `Execute` mode: a missing start card is a refusal above, a live run is
        // re-attached, and the already-started no-op belongs to handoffs only.
        StartOutcome::AlreadyStarted => Err(ActionError::internal()),
        StartOutcome::Pending { reason, detail } => Err(ActionError::new(
            409,
            "start_process_missing",
            format!("{reason}: {detail}"),
        )),
    }
}
