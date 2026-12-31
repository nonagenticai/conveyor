#![forbid(unsafe_code)]
//! The prompt catalogue's reads (SPEC D27).
//!
//! Two things live here: a recipe read by exact `(key, version)` pin, and the **facts** a compile
//! draws from — the run's process or workflow, its step, the capability/agent row, the project,
//! the card and the capability's bound knowledge packs. Everything a surface without a run needs
//! (the copilot's conversation) has its own fact reader here too.
//!
//! ⚠️ Facts are read, never stored: the compiled text is derived on every compile, so changing a
//! card changes the next prompt rather than leaving a stored copy that disagrees with the board.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::memory::StepMemoryLine;
use conveyor_domain::organisation::ReleaseAnatomy;
use conveyor_domain::prompt::{
    CapabilityFacts, CardFacts, KnowledgeFacts, KnowledgeSelector, MemorySelector, PreparePolicy,
    ProcessFacts, ProjectFacts, PromptDefinition, PromptFacts, PromptSection, PromptSource,
    SelectorError, StepFacts, cap_manifest_history, step_manifest_entries,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::copilot::ConversationSeat;
use crate::memory::MemoryStoreError;

/// One stored recipe: the definition plus the status the caller checks before using it.
#[derive(Clone, Debug)]
pub struct PromptRecord {
    /// The row id (sections point at it).
    pub id: Uuid,
    /// Key, version, title and the ordered sections.
    pub definition: PromptDefinition,
    /// `active` or `retired`.
    pub status: String,
    /// The version that replaced this retired row, set only when a successor activated over it.
    pub superseded_by: Option<Uuid>,
    /// Why this version was retired, recorded when a successor superseded it.
    pub deprecation_note: Option<String>,
    /// The recipe-level preparation policy (`prompt.prepare`), defaulting to the auto policy.
    pub prepare: PreparePolicy,
}

/// A catalogue read failure.
#[derive(Debug, thiserror::Error)]
pub enum PromptStoreError {
    /// The database.
    #[error(transparent)]
    Db(#[from] sqlx::Error),
    /// A stored `source_kind` the domain does not know — a schema violation, not a default.
    #[error("prompt section {position} names unknown source kind {kind:?}")]
    UnknownSource {
        /// The stored spelling.
        kind: String,
        /// Where it sat.
        position: i32,
    },
    /// The selector a caller supplied is not a valid selection config.
    #[error(transparent)]
    Selector(#[from] SelectorError),
    /// A recipe must carry at least one section.
    #[error("a recipe needs at least one section")]
    NoSections,
    /// A budget does not fit the stored `int` (the domain's `u32` ceiling is wider than the SQL
    /// column). A stored value below zero is also outside the domain's range.
    #[error("prompt budget {value} is outside the supported range")]
    BudgetOutOfRange {
        /// The offending value.
        value: i64,
    },
    /// A recipe repeats a source kind that the compiler reads only once (`memory`, `knowledge`).
    #[error("prompt section {position} repeats a {kind} section")]
    DuplicateSection {
        /// The source kind, as stored (`memory` or `knowledge`).
        kind: &'static str,
        /// Where the duplicate sat.
        position: i32,
    },
    /// The card's memory could not be read.
    #[error(transparent)]
    Memory(#[from] MemoryStoreError),
    /// No such version (or key) in this tenant.
    #[error("the prompt does not exist in this tenant")]
    NotFound,
    /// The version is already active; activating it again is a refusal, not a no-op.
    #[error("the prompt version is already active")]
    AlreadyActive,
    /// The version is already retired.
    #[error("the prompt version is already retired")]
    AlreadyRetired,
    /// A draft version already exists for the key; activate or discard it first.
    #[error("a draft of {key:?} already exists at version {version}")]
    DraftExists {
        /// The recipe key.
        key: String,
        /// The existing draft's version.
        version: i32,
    },
    /// Only a draft version can be discarded.
    #[error("the prompt version is {0}, not a draft")]
    NotDraft(String),
    /// A concurrent write took the version or the active slot.
    #[error("a concurrent prompt write won the race")]
    Conflict,
}

/// Read one recipe by its exact pin. A retired version is returned (`status` says so) so the
/// caller can refuse it with the ref in hand; an absent one is `None`.
pub async fn get_prompt_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
    version: i32,
) -> Result<Option<PromptRecord>, PromptStoreError> {
    #[allow(clippy::type_complexity)]
    let row: Option<(
        Uuid,
        String,
        i32,
        String,
        String,
        Option<i32>,
        Option<Uuid>,
        Option<String>,
        Value,
    )> = sqlx::query_as(
        "SELECT id, key, version, status, title, budget_chars, superseded_by, deprecation_note,
                prepare
           FROM prompt
          WHERE tenant_id = $1 AND key = $2 AND version = $3",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(version)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((
        id,
        key,
        version,
        status,
        title,
        budget_chars,
        superseded_by,
        deprecation_note,
        prepare,
    )) = row
    else {
        return Ok(None);
    };
    let prepare = PreparePolicy::parse(&prepare)?;

    let sections: Vec<(i32, String, bool, String, Value, Option<i32>)> = sqlx::query_as(
        "SELECT position, source_kind, required, template, selector, budget_chars
           FROM prompt_section
          WHERE tenant_id = $1 AND prompt_id = $2
          ORDER BY position",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;

    let mut parsed = Vec::with_capacity(sections.len());
    for (position, kind, required, template, selector, budget_chars) in sections {
        let source = PromptSource::parse(&kind).ok_or_else(|| PromptStoreError::UnknownSource {
            kind: kind.clone(),
            position,
        })?;
        let section_budget = budget_chars.map(domain_budget).transpose()?;
        parsed.push(PromptSection {
            position,
            source,
            required,
            template,
            selector,
            budget_chars: section_budget,
        });
    }
    let prompt_budget = budget_chars.map(domain_budget).transpose()?;

    Ok(Some(PromptRecord {
        id,
        definition: PromptDefinition {
            key,
            version,
            title,
            sections: parsed,
            budget_chars: prompt_budget,
        },
        status,
        superseded_by,
        deprecation_note,
        prepare,
    }))
}

/// The `run` columns a compile needs, in one row.
#[derive(sqlx::FromRow)]
struct RunFactRow {
    project_id: Uuid,
    card_id: Option<Uuid>,
    process_id: Option<Uuid>,
    workflow_id: Option<Uuid>,
    capability_id: Option<Uuid>,
    capability_agent_id: Option<Uuid>,
}

/// The manifest selection a compile records beside its facts.
#[derive(Clone, Debug, Default)]
pub struct PromptSelection {
    /// The eligible capability knowledge pins.
    pub eligible_sources: Vec<Value>,
    /// The eligible memory selector policies.
    pub eligible_memory: Vec<Value>,
    /// The per-entry memory manifest decisions, history-capped.
    pub memory_entries: Vec<Value>,
    /// The prior-step manifest entries (`kind: "step"`), including any `step_limit` truncation.
    pub step_entries: Vec<Value>,
}

/// The facts a run-scoped compile draws from. An absent run yields empty facts (a required
/// section then refuses by name); a run whose step row is not visible yet renders the process
/// without a "current step".
///
/// `memory_selector` is the recipe's declared memory selection, or `None` when the recipe has no
/// `Memory` section: without that section no card memory or prior-step memory is selected or
/// recorded in the selection manifest. Passing a `&MemorySelector` still selects memory (the
/// default `agent@1`/`agent@2` behavior).
pub async fn facts_for_run_tx<'a, S>(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Option<Uuid>,
    memory_selector: S,
    release: Option<&ReleaseAnatomy>,
) -> Result<PromptFacts, PromptStoreError>
where
    S: Into<Option<&'a MemorySelector>>,
{
    let memory_selector: Option<&MemorySelector> = memory_selector.into();
    Ok(
        facts_for_run_with_selection_tx(
            conn,
            tenant,
            run_id,
            run_step_id,
            memory_selector,
            release,
        )
        .await?
        .0,
    )
}

/// The facts plus the selection manifest the context manifest records at call time.
///
/// `memory_selector` accepts either `Option<&MemorySelector>` (the recipe compiler passes `None`
/// when there is no `Memory` section) or a `&MemorySelector` (select memory with that policy).
pub async fn facts_for_run_with_selection_tx<'a, S>(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Option<Uuid>,
    memory_selector: S,
    release: Option<&ReleaseAnatomy>,
) -> Result<(PromptFacts, PromptSelection), PromptStoreError>
where
    S: Into<Option<&'a MemorySelector>>,
{
    let memory_selector: Option<&MemorySelector> = memory_selector.into();
    let mut facts = PromptFacts::default();
    let mut selection = PromptSelection::default();
    let run: Option<RunFactRow> = sqlx::query_as(
        "SELECT project_id, card_id, process_id, workflow_id, capability_id, capability_agent_id
           FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(run) = run else {
        return Ok((facts, selection));
    };
    let RunFactRow {
        project_id,
        card_id,
        process_id,
        workflow_id,
        capability_id,
        capability_agent_id,
    } = run;

    facts.step = read_step(conn, tenant, run_step_id).await?;
    // The run's own earlier steps: the Memory source's episodic class (S21 step 7). A plain run
    // with no current step selects none, a child run reads only its own `run_step` rows, and a
    // recipe without a Memory section selects no prior steps at all.
    if let Some(selector) = memory_selector
        && selector.include_steps
        && let Some(step) = &facts.step
    {
        let prior = read_prior_steps(
            conn,
            tenant,
            run_id,
            step.position,
            step.attempt,
            selector.step_limit,
        )
        .await?;
        facts.prior_steps = prior.lines;
        selection.step_entries = prior.entries;
    }
    facts.process = match process_id {
        Some(id) => read_process(conn, tenant, id).await?,
        None => match workflow_id {
            Some(id) => read_workflow(conn, tenant, id).await?,
            None => None,
        },
    };
    // A plain run has no published procedure, so the release's own request renders in the one
    // `process` section: the job's charter, procedure reference and authority (SPEC_V2 §4.5's
    // Request source), with the run-level step as the plan. No new section kind, no stored PDDL.
    if facts.process.is_none()
        && let Some(anatomy) = release
    {
        facts.process = Some(request_facts(anatomy));
    }
    facts.project = read_project(conn, tenant, project_id).await?;
    facts.card = match card_id {
        Some(id) => read_card(conn, tenant, id).await?,
        None => None,
    };
    if let Some(capability_id) = capability_id {
        // A run whose process binds one agent records it on the run; a process that binds a
        // DIFFERENT agent per step records none, so the step's own binding is the executor whose
        // role, actions and params compile into this prompt. Without this fallback such a
        // process's prompt had no capability source at all and the step failed `prompt_unresolved`.
        let agent_id = match capability_agent_id {
            Some(id) => Some(id),
            None => read_step_agent(conn, tenant, run_step_id).await?,
        };
        facts.capability = read_capability(conn, tenant, capability_id, agent_id).await?;
        // The release is the execution authority (ADR 0010): the compiled capability section
        // names the same model and the same caps the loop will actually use, never the row's
        // values when the release pins lower ones.
        if let Some(anatomy) = release
            && let Some(capability) = facts.capability.as_mut()
        {
            capability.model_ref = anatomy
                .effective_model_ref(&capability.model_ref)
                .to_owned();
            capability.max_iterations =
                i32::from(anatomy.effective_max_iterations(capability.max_iterations));
            capability.timeout_secs =
                i32::try_from(anatomy.effective_timeout_ms(capability.timeout_secs) / 1000)
                    .unwrap_or(capability.timeout_secs);
        }
        let packs: Vec<(String, i32, bool)> = sqlx::query_as(
            "SELECT pack_key, pack_version, required FROM capability_knowledge
              WHERE tenant_id = $1 AND capability_id = $2
              ORDER BY pack_key, pack_version",
        )
        .bind(tenant.as_uuid())
        .bind(capability_id)
        .fetch_all(&mut *conn)
        .await?;
        let mut pins = Vec::with_capacity(packs.len());
        for (key, version, required) in packs {
            let pin = format!("{key}@{version}");
            selection.eligible_sources.push(serde_json::json!({
                "kind": "pack",
                "pin": pin,
                "pack_key": key,
                "pack_version": version,
                "required": required,
            }));
            pins.push(pin);
        }
        facts.knowledge = KnowledgeFacts {
            packs: pins,
            hits: Vec::new(),
        };
    }
    if let (Some(card_id), Some(selector)) = (card_id, memory_selector) {
        let memory = crate::memory::select_for_prompt_with_manifest_tx(
            &mut *conn, tenant, card_id, selector,
        )
        .await?;
        facts.memory = memory.lines;
        // A card accumulates history over its life; the manifest keeps the prompt's included rows
        // and a bounded window of excluded/truncated history, collapsing the rest into one
        // `history_cap` entry instead of one entry per historical row.
        selection.memory_entries = cap_manifest_history(memory.entries, "memory");
        selection.eligible_memory.push(memory.eligible_memory);
    }
    Ok((facts, selection))
}

/// The Request source for a run with no published procedure: the release's own definition.
///
/// The facts come from the one `release_request` builder the run-level judge also uses
/// (S21 step 8, ADR 0016), so the prompt and the judge render the same request.
fn request_facts(anatomy: &ReleaseAnatomy) -> ProcessFacts {
    let request = conveyor_domain::prompt::release_request(anatomy);
    let member = |name: &str| {
        request
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let mut description = member("charter");
    let procedure = member("procedure_ref");
    if !procedure.is_empty() {
        if !description.is_empty() {
            description.push('\n');
        }
        description.push_str(&format!("request: {procedure}"));
    }
    let authority = member("authority");
    if !authority.is_empty() {
        if !description.is_empty() {
            description.push('\n');
        }
        description.push_str(&format!("authority: {authority}"));
    }
    ProcessFacts {
        key: member("job_key"),
        title: member("title"),
        description,
        version: 0,
        steps: vec![(1, "agent.run".to_owned(), anatomy.gate.clone())],
    }
}

/// The facts a copilot conversation can supply: its project, and nothing run-scoped.
pub async fn facts_for_conversation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
) -> Result<PromptFacts, PromptStoreError> {
    let project: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT project_id FROM conversation WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(conversation_id)
            .fetch_optional(&mut *conn)
            .await?;
    let mut facts = PromptFacts::default();
    if let Some(Some(project_id)) = project {
        facts.project = read_project(conn, tenant, project_id).await?;
    }
    Ok(facts)
}

/// The facts a seat-bound conversation compiles from: the seat's release and agent (as the
/// process, capability and role sources) and the conversation's subject rows, with **no `run`
/// row**.
///
/// What is included:
/// - `process` — the release anatomy's own Request source (`request_facts`: job key, title,
///   charter, procedure ref, authority, gate), exactly as a plain run with no published procedure
///   renders it;
/// - `capability` — the seat's effective capability (the binding's narrowed capability when it
///   names one, else the agent row's own capability) plus the agent configuration, with the
///   release's model pin and limits applied as the run compiler applies them; `capability_agent.intended_role`
///   carries `seat.agent_role` so the `role` section renders;
/// - `project` — the conversation's `project` subject row, else its `project_id` when set; a
///   `project_request` subject renders its live intake row through the same project block
///   (`key = "project_request:<id>"`: objective, size_estimate, complexity, autonomy, outputs,
///   stage), since the facts model carries no separate request block;
/// - `card` — the conversation's `card` subject row, plus that card's prompt memory;
/// - `knowledge` — the capability's pinned packs (`capability_knowledge`).
///
/// The facts model's typed subject blocks are project (also used for a `project_request`
/// subject) and card, beside process, capability, knowledge and the seat's position. Subject
/// kinds `programme`, `portfolio`, `approval` and `meeting` contribute no typed block here; the
/// conversation keeps the subject reference and the seat's charter still renders through
/// `process`.
pub async fn facts_for_conversation_seat_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    seat: &ConversationSeat,
) -> Result<PromptFacts, PromptStoreError> {
    Ok(facts_for_conversation_seat_with_selection_tx(
        conn,
        tenant,
        conversation_id,
        seat,
        &MemorySelector::default(),
    )
    .await?
    .0)
}

/// [`facts_for_conversation_seat_tx`] with the recipe's memory selector and the selection manifest
/// the context manifest records.
pub async fn facts_for_conversation_seat_with_selection_tx<'a, S>(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    seat: &ConversationSeat,
    memory_selector: S,
) -> Result<(PromptFacts, PromptSelection), PromptStoreError>
where
    S: Into<Option<&'a MemorySelector>>,
{
    let memory_selector: Option<&MemorySelector> = memory_selector.into();
    let mut facts = PromptFacts::default();
    let mut selection = PromptSelection::default();

    let subject: Option<(Option<Uuid>, Option<String>, Option<Uuid>)> = sqlx::query_as(
        "SELECT project_id, subject_kind, subject_id FROM conversation
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .fetch_optional(&mut *conn)
    .await?;
    let (conversation_project, subject_kind, subject_id) = subject.unwrap_or((None, None, None));

    // The seat's release is the execution authority (ADR 0010): the Request source renders the
    // job's charter, procedure reference and authority just as a plain run's compile does.
    facts.process = Some(request_facts(&seat.release_anatomy));

    // Capability facts from the seat: the effective capability row supplies code/label; the
    // agent row's configuration supplies the rest, narrowed by the release's model pin/limits.
    let capability_id = seat.capability_id.unwrap_or(seat.agent_capability_id);
    let capability: Option<(String, String)> =
        sqlx::query_as("SELECT code, label FROM capability WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(capability_id)
            .fetch_optional(&mut *conn)
            .await?;
    if let Some((key, title)) = capability {
        facts.capability = Some(CapabilityFacts {
            id: capability_id,
            key,
            title,
            agent_key: seat.agent_key.clone(),
            model_ref: seat.effective_model_ref().to_owned(),
            intended_role: seat.agent_role.clone().unwrap_or_default(),
            allowed_actions: seat.allowed_actions.clone(),
            max_iterations: i32::from(
                seat.release_anatomy
                    .effective_max_iterations(seat.max_iterations),
            ),
            timeout_secs: i32::try_from(
                seat.release_anatomy.effective_timeout_ms(seat.timeout_secs) / 1000,
            )
            .unwrap_or(seat.timeout_secs),
        });
        let packs: Vec<(String, i32, bool)> = sqlx::query_as(
            "SELECT pack_key, pack_version, required FROM capability_knowledge
              WHERE tenant_id = $1 AND capability_id = $2
              ORDER BY pack_key, pack_version",
        )
        .bind(tenant.as_uuid())
        .bind(capability_id)
        .fetch_all(&mut *conn)
        .await?;
        let mut pins = Vec::with_capacity(packs.len());
        for (key, version, required) in packs {
            let pin = format!("{key}@{version}");
            selection.eligible_sources.push(serde_json::json!({
                "kind": "pack",
                "pin": pin,
                "pack_key": key,
                "pack_version": version,
                "required": required,
            }));
            pins.push(pin);
        }
        facts.knowledge = KnowledgeFacts {
            packs: pins,
            hits: Vec::new(),
        };
    }

    // Subject facts: `project` and `card` are the typed subjects. A project subject wins over
    // the conversation's `project_id`; a card subject may still carry a `project_id` alongside.
    let project_id = match (subject_kind.as_deref(), subject_id) {
        (Some("project"), Some(id)) => Some(id),
        _ => conversation_project,
    };
    if let Some(project_id) = project_id {
        facts.project = read_project(conn, tenant, project_id).await?;
    }
    if let (Some("project_request"), Some(request_id)) = (subject_kind.as_deref(), subject_id) {
        let row = crate::surface::read_intake_tx(&mut *conn, tenant, request_id)
            .await
            .map_err(|error| match error {
                crate::surface::SurfaceStoreError::Database(error) => PromptStoreError::Db(error),
                other => PromptStoreError::Db(sqlx::Error::Protocol(other.to_string())),
            })?;
        if let Some(row) = row {
            let description = project_request_facts(&row);
            match facts.project.take() {
                Some(mut project) => {
                    if !project.description.trim().is_empty() {
                        project.description.push('\n');
                    }
                    project
                        .description
                        .push_str(&format!("project_request: {request_id}\n{description}"));
                    facts.project = Some(project);
                }
                None => {
                    facts.project = Some(ProjectFacts {
                        key: format!("project_request:{request_id}"),
                        title: "Project request".to_owned(),
                        description,
                        problem_statement: String::new(),
                        desired_outcome: String::new(),
                    });
                }
            }
        }
    }
    if let (Some("card"), Some(card_id)) = (subject_kind.as_deref(), subject_id) {
        facts.card = read_card(conn, tenant, card_id).await?;
        if let Some(selector) = memory_selector {
            let memory = crate::memory::select_for_prompt_with_manifest_tx(
                &mut *conn, tenant, card_id, selector,
            )
            .await?;
            facts.memory = memory.lines;
            selection.memory_entries = cap_manifest_history(memory.entries, "memory");
            selection.eligible_memory.push(memory.eligible_memory);
        }
    }
    Ok((facts, selection))
}

/// The live `project_request` subject row as the project block's text: the six intake fields
/// the manager conversation works with, one `key: value` line each, deterministically ordered.
fn project_request_facts(row: &crate::surface::IntakeRow) -> String {
    let unset = |value: Option<&str>| match value.map(str::trim) {
        Some(text) if !text.is_empty() => text.to_owned(),
        _ => "(unset)".to_owned(),
    };
    let objective = match row.objective.trim() {
        "" => "(unset)".to_owned(),
        text => text.to_owned(),
    };
    let outputs = if row.outputs.is_empty() {
        "(none)".to_owned()
    } else {
        row.outputs.join(", ")
    };
    format!(
        "objective: {objective}\nsize_estimate: {}\ncomplexity: {}\nautonomy: {}\noutputs: {outputs}\nstage: {}",
        unset(row.size_estimate.as_deref()),
        unset(row.complexity.as_deref()),
        unset(row.autonomy.as_deref()),
        unset(Some(row.stage.as_str())),
    )
}

/// The agent a process step binds, when the run itself records none (a process that names a
/// different executor per step).
async fn read_step_agent(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_step_id: Option<Uuid>,
) -> Result<Option<Uuid>, PromptStoreError> {
    let Some(id) = run_step_id else {
        return Ok(None);
    };
    let agent: Option<Option<Uuid>> = sqlx::query_scalar(
        "SELECT s.process_agent_id FROM run_step r
           JOIN process_step s ON s.id = r.process_step_id AND s.tenant_id = r.tenant_id
          WHERE r.tenant_id = $1 AND r.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(agent.flatten())
}

async fn read_step(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_step_id: Option<Uuid>,
) -> Result<Option<StepFacts>, PromptStoreError> {
    let Some(id) = run_step_id else {
        return Ok(None);
    };
    // One read: the run's row plus the frozen process step's declaration when the row came from
    // a published procedure. `process_step_id IS NULL` (a synthetic run-level `agent.run` step)
    // means no declared request — its `run_step.input` is the executor envelope, never a request
    // (S21 step 8, ADR 0016). The join is a primary-key lookup; no index is added.
    #[allow(clippy::type_complexity)]
    let row: Option<(
        i32,
        i32,
        String,
        Option<String>,
        Option<Uuid>,
        Value,
        Option<Value>,
        Option<String>,
        Option<String>,
        Option<String>,
    )> = sqlx::query_as(
        "SELECT r.position, r.attempt, r.action, r.node_id, r.process_step_id, r.input,
                s.outputs, s.action_text, s.gate_kind, s.on_result
           FROM run_step r
           LEFT JOIN process_step s
             ON s.id = r.process_step_id AND s.tenant_id = r.tenant_id
          WHERE r.tenant_id = $1 AND r.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((
        position,
        attempt,
        action,
        node_id,
        process_step_id,
        input,
        outputs,
        action_text,
        gate,
        on_result,
    )) = row
    else {
        return Ok(None);
    };
    let declared = process_step_id.is_some();
    let outputs: Vec<String> = outputs
        .and_then(|value| value.as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|value| value.as_str().map(str::to_owned))
        .collect();
    Ok(Some(StepFacts {
        position,
        attempt,
        action,
        node_id,
        on_result: declared.then_some(on_result).flatten(),
        action_text: declared.then_some(action_text).flatten(),
        input: declared.then_some(input),
        outputs: if declared { outputs } else { Vec::new() },
        gate: declared.then_some(gate).flatten(),
    }))
}

/// The prior steps read plus the manifest entries that record the selection.
struct PriorStepsSelection {
    /// The selected lines, oldest first.
    lines: Vec<StepMemoryLine>,
    /// The per-step manifest entries and any `step_limit` truncation entry.
    entries: Vec<Value>,
}

/// The run's own earlier steps, oldest first — the Memory section's episodic class (S21 step 7).
///
/// Same `run_id` only: a child run's trace is its own. Terminal statuses only — a `queued` or
/// `running` row is future work and a `skipped` row did not execute. A row qualifies when its
/// `(position, attempt)` is lexicographically before the current step's, so a retry sees its own
/// earlier failed attempt as well as every earlier position. The newest `limit` qualify, then the
/// selection is re-ordered oldest first. The body is the output's text when it carries one, else
/// the compact output JSON; a failed attempt's body is its error. A `{"text": null}` output is not
/// a string body (`jsonb_typeof` keeps the compact JSON instead of decoding SQL NULL into
/// `String`). Nothing is truncated here: the section budget refuses with the measured size
/// instead. The selection also emits its manifest entries — ids, actions and statuses, never
/// bodies — recording `step_limit` and the `selected` count.
async fn read_prior_steps(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    position: i32,
    attempt: i32,
    limit: u32,
) -> Result<PriorStepsSelection, PromptStoreError> {
    let rows: Vec<(i32, i32, String, String, String, i64)> = sqlx::query_as(
        "SELECT position, attempt, action, status, body, total
           FROM (
                 SELECT position, attempt, action, status, body, total
                   FROM (
                         SELECT position, attempt, action, status, body,
                                count(*) OVER () AS total
                           FROM (
                                 SELECT position, attempt, action, status,
                                        CASE WHEN status = 'failed' THEN coalesce(error, '')
                                             WHEN jsonb_typeof(output->'text') = 'string'
                                                  THEN output->>'text'
                                             ELSE coalesce(output::text, '') END AS body
                                   FROM run_step
                                  WHERE tenant_id = $1 AND run_id = $2
                                    AND status IN ('succeeded', 'failed')
                                    AND (position, attempt) < ($3, $4)
                                ) qualifying
                        ) counted
                  ORDER BY position DESC, attempt DESC
                  LIMIT $5
                ) recent
          ORDER BY position, attempt",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(position)
    .bind(attempt)
    .bind(i64::from(limit))
    .fetch_all(&mut *conn)
    .await?;
    let qualifying = rows
        .first()
        .map(|row| usize::try_from(row.5).unwrap_or(usize::MAX))
        .unwrap_or(0);
    let lines: Vec<StepMemoryLine> = rows
        .into_iter()
        .map(
            |(position, attempt, action, status, body, _)| StepMemoryLine {
                id: format!("{position}.{attempt}"),
                action,
                status,
                body,
            },
        )
        .collect();
    let entries = step_manifest_entries(&lines, limit, qualifying);
    Ok(PriorStepsSelection { lines, entries })
}

async fn read_process(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ProcessFacts>, PromptStoreError> {
    let row: Option<(String, String, String, i64)> = sqlx::query_as(
        "SELECT key, title, description, version FROM process
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((key, title, description, version)) = row else {
        return Ok(None);
    };
    // `action` is NULL for a gate or a call step (only `computed` invokes an action), so it is
    // read as nullable and rendered empty. Decoding it as `String` failed the whole prompt
    // compile with a 500 for any process that carries a gate — which is every `ask_fr` run.
    let steps: Vec<(i32, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT position, action, gate_kind FROM process_step
          WHERE tenant_id = $1 AND process_id = $2
          ORDER BY position",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    let steps = steps
        .into_iter()
        .map(|(position, action, gate_kind)| (position, action.unwrap_or_default(), gate_kind))
        .collect();
    Ok(Some(ProcessFacts {
        key,
        title,
        description,
        version,
        steps,
    }))
}

/// A workflow run's procedural component: the workflow's identity plus its nodes, in definition
/// order, as `node: action` steps. There is no description column on `workflow`, so the
/// description is empty rather than invented.
async fn read_workflow(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ProcessFacts>, PromptStoreError> {
    let row: Option<(String, String, i64, Value)> = sqlx::query_as(
        "SELECT key, title, version, definition FROM workflow
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((key, title, version, definition)) = row else {
        return Ok(None);
    };
    let mut steps = Vec::new();
    if let Some(nodes) = definition.get("nodes").and_then(Value::as_array) {
        for (index, node) in nodes.iter().enumerate() {
            let node_id = node.get("id").and_then(Value::as_str).unwrap_or("?");
            let action = node
                .get("action")
                .and_then(Value::as_str)
                .unwrap_or("(no action)");
            steps.push((
                i32::try_from(index).unwrap_or(i32::MAX) + 1,
                format!("{node_id}: {action}"),
                None,
            ));
        }
    }
    Ok(Some(ProcessFacts {
        key,
        title,
        description: String::new(),
        version,
        steps,
    }))
}

async fn read_project(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ProjectFacts>, PromptStoreError> {
    let row: Option<(String, String, String, String, String)> = sqlx::query_as(
        "SELECT key, name, description,
                COALESCE(meta->>'problem_statement', ''), COALESCE(meta->>'desired_outcome', '')
           FROM project WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(
        |(key, title, description, problem_statement, desired_outcome)| ProjectFacts {
            key,
            title,
            description,
            problem_statement,
            desired_outcome,
        },
    ))
}

async fn read_card(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<CardFacts>, PromptStoreError> {
    let row: Option<(String, String, Option<Uuid>)> = sqlx::query_as(
        "SELECT name, description, list_id FROM card WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((name, description, list_id)) = row else {
        return Ok(None);
    };
    let list_name: Option<String> =
        sqlx::query_scalar("SELECT name FROM list WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(list_id)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(Some(CardFacts {
        id: id.to_string(),
        name,
        description,
        list_name,
    }))
}

/// The `capability_agent` columns a compile needs.
#[derive(sqlx::FromRow)]
struct AgentFactRow {
    key: String,
    model_ref: String,
    allowed_actions: Vec<String>,
    max_iterations: i32,
    timeout_secs: i32,
    params: Value,
}

async fn read_capability(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
    agent_id: Option<Uuid>,
) -> Result<Option<CapabilityFacts>, PromptStoreError> {
    let capability: Option<(String, String)> =
        sqlx::query_as("SELECT code, label FROM capability WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(capability_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some((key, title)) = capability else {
        return Ok(None);
    };
    let Some(agent_id) = agent_id else {
        return Ok(None);
    };
    let agent: Option<AgentFactRow> = sqlx::query_as(
        "SELECT key, model_ref, allowed_actions, max_iterations, timeout_secs, params
           FROM capability_agent WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(agent_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(agent.map(|agent| CapabilityFacts {
        id: capability_id,
        key,
        title,
        agent_key: agent.key,
        model_ref: agent.model_ref,
        // The binding's declared perspective (slice S21 §3.2). `params` is the existing editable
        // config on `capability_agents.create|update`; a first-class column would change those
        // action schemas and the served spec, which S21 step 1 deliberately does not touch.
        intended_role: agent
            .params
            .get("role")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        allowed_actions: agent.allowed_actions,
        max_iterations: agent.max_iterations,
        timeout_secs: agent.timeout_secs,
    }))
}

/// One section an author supplies to `prompt_recipes.create`.
#[derive(Clone, Debug)]
pub struct NewPromptSection {
    /// 1-based position; unique within the recipe.
    pub position: i32,
    /// What it renders from.
    pub source: PromptSource,
    /// A required section refuses a compile with no source.
    pub required: bool,
    /// The literal text, for a `system` section.
    pub template: String,
    /// The selection config for a rendered kind.
    pub selector: Value,
    /// Its own character ceiling.
    pub budget_chars: Option<u32>,
}

/// A new recipe version, before it is stored.
#[derive(Clone, Debug)]
pub struct NewPrompt {
    /// The recipe key.
    pub key: String,
    /// Human title.
    pub title: String,
    /// The whole-prompt character ceiling; `None` means unbounded.
    pub budget_chars: Option<u32>,
    /// In order.
    pub sections: Vec<NewPromptSection>,
    /// The preparation policy object; `{}` is the default auto policy.
    pub prepare: Value,
}

/// One catalogue row without its sections, for `prompt_recipes.list`.
#[derive(Clone, Debug)]
pub struct PromptSummary {
    /// The recipe key.
    pub key: String,
    /// Dense from 1.
    pub version: i32,
    /// Human title.
    pub title: String,
    /// `draft`, `active` or `retired`.
    pub status: String,
    /// When the version was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
    /// The row id of the version that replaced this retired row, when a successor superseded it.
    pub superseded_by: Option<Uuid>,
    /// Why this version was retired, recorded when a successor superseded it.
    pub deprecation_note: Option<String>,
}

/// True when the database refused a duplicate (the version or the active slot).
fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(database) if database.code().as_deref() == Some("23505"))
}

/// A stored `int` budget as the domain's `u32`; a value outside the representable range is a
/// typed error rather than a silent `None` (which would make a bounded prompt look unbounded).
fn domain_budget(value: i32) -> Result<u32, PromptStoreError> {
    u32::try_from(value).map_err(|_| PromptStoreError::BudgetOutOfRange {
        value: i64::from(value),
    })
}

/// A requested budget that must fit the stored `int` column and be positive: `1..=i32::MAX`.
/// Over `i32::MAX` Postgres would raise `22003`, and zero violates the `budget_chars > 0` CHECK
/// (`23514`); either would surface as a raw Db error (500) instead of a typed refusal.
fn stored_budget(value: u32) -> Result<i32, PromptStoreError> {
    if value == 0 {
        return Err(PromptStoreError::BudgetOutOfRange {
            value: i64::from(value),
        });
    }
    i32::try_from(value).map_err(|_| PromptStoreError::BudgetOutOfRange {
        value: i64::from(value),
    })
}

/// Validate a new recipe before any row is written: a recipe has at least one section, every
/// budget fits the stored `int`, each selector parses for its source kind (and a
/// non-knowledge/memory section carries none), and a recipe has at most one `memory` and one
/// `knowledge` section — the compiler reads only the first of each kind, so a duplicate would
/// silently collapse.
///
/// This is the canonical selector validation: every selector error names the 0-based section
/// index it came from so the action layer can report `sections[<index>].selector`.
fn validate_new_prompt(prompt: &NewPrompt) -> Result<(), PromptStoreError> {
    if prompt.sections.is_empty() {
        return Err(PromptStoreError::NoSections);
    }
    if let Some(budget) = prompt.budget_chars {
        stored_budget(budget)?;
    }
    let _prepare = PreparePolicy::parse(&prompt.prepare)?;
    let mut memory_seen = false;
    let mut knowledge_seen = false;
    for (index, section) in prompt.sections.iter().enumerate() {
        if let Some(budget) = section.budget_chars {
            stored_budget(budget)?;
        }
        match section.source {
            PromptSource::Memory => {
                MemorySelector::parse(&section.selector)
                    .map_err(|error| error.at_section(index))?;
                if std::mem::replace(&mut memory_seen, true) {
                    return Err(PromptStoreError::DuplicateSection {
                        kind: "memory",
                        position: section.position,
                    });
                }
            }
            PromptSource::Knowledge => {
                KnowledgeSelector::parse(&section.selector)
                    .map_err(|error| error.at_section(index))?;
                if std::mem::replace(&mut knowledge_seen, true) {
                    return Err(PromptStoreError::DuplicateSection {
                        kind: "knowledge",
                        position: section.position,
                    });
                }
            }
            _ => {
                let selector = &section.selector;
                if !selector.is_object() {
                    return Err(PromptStoreError::Selector(SelectorError {
                        message: "the selector must be an object".to_owned(),
                        section_index: Some(index),
                    }));
                }
                if !selector.as_object().is_some_and(|object| object.is_empty()) {
                    return Err(PromptStoreError::Selector(SelectorError {
                        message: "only knowledge and memory sections have a selector".to_owned(),
                        section_index: Some(index),
                    }));
                }
            }
        }
    }
    Ok(())
}

/// Serialize every write for one `(tenant, key)` for the rest of the transaction.
///
/// `create`, `activate`, `retire` and `discard` take the same advisory lock so the version
/// sequence and the single-draft/single-active indexes are decided by one serial order per key.
async fn lock_prompt_key(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<(), PromptStoreError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext('prompt:' || $2))")
        .bind(tenant.as_uuid().to_string())
        .bind(key)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Create the next version of a key as a `draft`.
///
/// The version number is computed in the INSERT itself, so a missing key starts at 1. The
/// per-key advisory lock serializes concurrent creates; the one-draft-per-key index
/// `uq_prompt_draft` is the final authority, and a second create is a typed `DraftExists`
/// naming the existing draft rather than a generic conflict.
pub async fn create_prompt_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    prompt: &NewPrompt,
) -> Result<PromptRecord, PromptStoreError> {
    validate_new_prompt(prompt)?;
    lock_prompt_key(&mut *conn, tenant, &prompt.key).await?;
    // `ON CONFLICT DO NOTHING` keeps the transaction healthy so the refusal can read and name
    // the existing draft; a bare 23505 would abort it before the SELECT. Every unique
    // violation (the version key or `uq_prompt_draft`) yields no row here.
    let inserted: Option<(Uuid, i32)> = sqlx::query_as(
        "INSERT INTO prompt (tenant_id, key, version, status, title, budget_chars, prepare)
         SELECT $1, $2, COALESCE(MAX(version), 0) + 1, 'draft', $3, $4, $5
           FROM prompt
          WHERE tenant_id = $1 AND key = $2
         ON CONFLICT DO NOTHING
         RETURNING id, version",
    )
    .bind(tenant.as_uuid())
    .bind(&prompt.key)
    .bind(&prompt.title)
    .bind(prompt.budget_chars.map(i64::from))
    .bind(&prompt.prepare)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((id, version)) = inserted else {
        let existing: Option<i32> = sqlx::query_scalar(
            "SELECT version FROM prompt
              WHERE tenant_id = $1 AND key = $2 AND status = 'draft'",
        )
        .bind(tenant.as_uuid())
        .bind(&prompt.key)
        .fetch_optional(&mut *conn)
        .await?;
        return match existing {
            Some(version) => Err(PromptStoreError::DraftExists {
                key: prompt.key.clone(),
                version,
            }),
            None => Err(PromptStoreError::Conflict),
        };
    };

    for section in &prompt.sections {
        sqlx::query(
            "INSERT INTO prompt_section
                 (tenant_id, prompt_id, position, source_kind, required, template, selector,
                  budget_chars)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(section.position)
        .bind(section.source.as_str())
        .bind(section.required)
        .bind(&section.template)
        .bind(&section.selector)
        .bind(section.budget_chars.map(i64::from))
        .execute(&mut *conn)
        .await?;
    }

    get_prompt_tx(&mut *conn, tenant, &prompt.key, version)
        .await?
        .ok_or(PromptStoreError::NotFound)
}

/// One version by key: exact when `version` is named, otherwise the key's active version.
pub async fn get_prompt_by_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
    version: Option<i32>,
) -> Result<Option<PromptRecord>, PromptStoreError> {
    if let Some(version) = version {
        return get_prompt_tx(&mut *conn, tenant, key, version).await;
    }
    let active: Option<i32> = sqlx::query_scalar(
        "SELECT version FROM prompt
          WHERE tenant_id = $1 AND key = $2 AND status = 'active'",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .fetch_optional(&mut *conn)
    .await?;
    match active {
        Some(version) => get_prompt_tx(&mut *conn, tenant, key, version).await,
        None => Ok(None),
    }
}

/// The columns `list_prompts_tx` reads; a row type rather than a six-tuple, which clippy refuses.
#[derive(sqlx::FromRow)]
struct PromptSummaryRow {
    key: String,
    version: i32,
    title: String,
    status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    superseded_by: Option<Uuid>,
    deprecation_note: Option<String>,
}

/// One page of catalogue rows, newest version first within a key.
///
/// Keyset pagination over `(key ASC, version DESC)`: `cursor` is the `(key, version)` of the last
/// row on the previous page, and every row at or before it in that order is skipped.
pub async fn list_prompts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: Option<&str>,
    status: Option<&str>,
    cursor: Option<(&str, i32)>,
    limit: i64,
) -> Result<Vec<PromptSummary>, PromptStoreError> {
    let rows: Vec<PromptSummaryRow> = sqlx::query_as(
        "SELECT key, version, title, status, created_at, updated_at, superseded_by, deprecation_note
           FROM prompt
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR key = $2)
            AND ($3::text IS NULL OR status = $3)
            AND ($4::text IS NULL OR key > $4 OR (key = $4 AND version < $5))
          ORDER BY key, version DESC
          LIMIT $6",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(status)
    .bind(cursor.map(|cursor| cursor.0))
    .bind(cursor.map(|cursor| cursor.1).unwrap_or(0))
    .bind(limit)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| PromptSummary {
            key: row.key,
            version: row.version,
            title: row.title,
            status: row.status,
            created_at: row.created_at,
            updated_at: row.updated_at,
            superseded_by: row.superseded_by,
            deprecation_note: row.deprecation_note,
        })
        .collect())
}

/// Activate one version: the key's current active row is retired in the same transaction.
///
/// The target row is locked first, and `uq_prompt_active` is the final authority: two
/// activations of the same version race to `AlreadyActive`, and two different versions cannot
/// leave the key with two active rows. The retired prior active row records the target's id as
/// `superseded_by` and `deprecation_note` (trimmed; blank is treated as absent). Activating a
/// previously retired target clears its own `superseded_by` and `deprecation_note` so stale
/// lineage does not survive re-activation. A target with zero sections is refused with
/// `NoSections` before any status change — the non-empty-sections invariant holds beyond
/// `create`, after the missing-row and status refusals keep precedence.
pub async fn activate_prompt_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
    version: i32,
    deprecation_note: Option<&str>,
) -> Result<PromptRecord, PromptStoreError> {
    let deprecation_note = deprecation_note
        .map(str::trim)
        .filter(|note| !note.is_empty());
    lock_prompt_key(&mut *conn, tenant, key).await?;
    // Tenant-scoped read (predicate + RLS) loads the target row; its id is the lineage written
    // onto the version this activation retires. The FK check itself bypasses RLS, so the
    // in-tenant read is what proves the target belongs to this tenant.
    let target: Option<(String, Uuid)> = sqlx::query_as(
        "SELECT status, id FROM prompt
          WHERE tenant_id = $1 AND key = $2 AND version = $3
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(version)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((status, target_id)) = target else {
        return Err(PromptStoreError::NotFound);
    };
    match status.as_str() {
        "active" => return Err(PromptStoreError::AlreadyActive),
        "draft" | "retired" => {}
        _ => return Err(PromptStoreError::Conflict),
    }
    // A recipe must keep at least one section through its whole life: `create` enforces it, and
    // activation refuses a row whose sections were never written or were deleted, before any
    // status update. The read is tenant-scoped like the target lookup.
    let has_sections: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM prompt_section
              WHERE tenant_id = $1 AND prompt_id = $2
         )",
    )
    .bind(tenant.as_uuid())
    .bind(target_id)
    .fetch_one(&mut *conn)
    .await?;
    if !has_sections {
        return Err(PromptStoreError::NoSections);
    }
    sqlx::query(
        "UPDATE prompt
            SET status = 'retired',
                updated_at = now(),
                superseded_by = $4,
                deprecation_note = $5
          WHERE tenant_id = $1 AND key = $2 AND status = 'active' AND version <> $3",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(version)
    .bind(target_id)
    .bind(deprecation_note)
    .execute(&mut *conn)
    .await?;
    // Re-activating a previously retired version clears its stale `superseded_by` and
    // `deprecation_note`: leaving them would point the now-active version at the version it just
    // retired (a two-row cycle) and keep the old retirement reason on an active row.
    sqlx::query(
        "UPDATE prompt
            SET status = 'active',
                updated_at = now(),
                superseded_by = NULL,
                deprecation_note = NULL
          WHERE tenant_id = $1 AND key = $2 AND version = $3",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(version)
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            PromptStoreError::Conflict
        } else {
            PromptStoreError::Db(error)
        }
    })?;
    get_prompt_tx(&mut *conn, tenant, key, version)
        .await?
        .ok_or(PromptStoreError::NotFound)
}

/// Retire one version. A retired row stays readable by exact pin.
pub async fn retire_prompt_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
    version: i32,
) -> Result<PromptRecord, PromptStoreError> {
    lock_prompt_key(&mut *conn, tenant, key).await?;
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM prompt
          WHERE tenant_id = $1 AND key = $2 AND version = $3
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(version)
    .fetch_optional(&mut *conn)
    .await?;
    match status.as_deref() {
        None => return Err(PromptStoreError::NotFound),
        Some("retired") => return Err(PromptStoreError::AlreadyRetired),
        Some(_) => {}
    }
    sqlx::query(
        "UPDATE prompt SET status = 'retired', updated_at = now()
          WHERE tenant_id = $1 AND key = $2 AND version = $3",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(version)
    .execute(&mut *conn)
    .await?;
    get_prompt_tx(&mut *conn, tenant, key, version)
        .await?
        .ok_or(PromptStoreError::NotFound)
}

/// Delete one `draft` version. Active and retired versions are refused — history stays readable
/// by exact pin — so a key is never stuck with a draft blocking `create` or `apply`.
pub async fn discard_prompt_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
    version: i32,
) -> Result<PromptRecord, PromptStoreError> {
    lock_prompt_key(&mut *conn, tenant, key).await?;
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM prompt
          WHERE tenant_id = $1 AND key = $2 AND version = $3
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(version)
    .fetch_optional(&mut *conn)
    .await?;
    match status.as_deref() {
        None => return Err(PromptStoreError::NotFound),
        Some("draft") => {}
        Some(other) => return Err(PromptStoreError::NotDraft(other.to_owned())),
    }
    let record = get_prompt_tx(&mut *conn, tenant, key, version)
        .await?
        .ok_or(PromptStoreError::NotFound)?;
    sqlx::query(
        "DELETE FROM prompt
          WHERE tenant_id = $1 AND key = $2 AND version = $3 AND status = 'draft'",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(version)
    .execute(&mut *conn)
    .await?;
    Ok(record)
}
