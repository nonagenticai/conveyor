#![forbid(unsafe_code)]
//! The prompt compiler's action-layer seam (SPEC D27).
//!
//! Three surfaces resolve their system message here, and all three go through the same catalogue:
//!
//! * **`agent.run`** — the resolved path of [`crate::workflow::agent::resolve`], on a run's step;
//! * **the copilot** — `copilot_system@1`, on a conversation's project;
//! * **the prompt audit** — `prompt_audit@1`, which has no run and only a system section.
//!
//! A missing or retired ref is a **readiness refusal**, not an empty prompt: a run that names a
//! prompt the tenant does not have must fail before it spends a model call, and the error names
//! the ref and the missing section. That is the same fail-closed rule the executor already used
//! when the catalogue did not exist (`prompt_unresolved`).

pub mod eval;
mod prepare;
pub mod recipes;
pub use eval::{eval_input_has_prompt_facts, prompt_facts_from_eval_input};

use conveyor_domain::TenantId;
use conveyor_domain::capability::PromptRef;
use conveyor_domain::organisation::ReleaseAnatomy;
use conveyor_domain::prompt::{
    Block, CompiledPrompt, KnowledgeHit, KnowledgeSelector, MemorySelector, PromptCompileError,
    PromptFacts, PromptSource, cache_hostile_layout, compile_with_layout,
};
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::ActionError;
use crate::knowledge::retrieval;

/// Why a prompt could not be compiled.
#[derive(Debug, thiserror::Error)]
pub enum PromptError {
    /// `prompt_ref` does not parse as `<name>@<version>`.
    #[error("prompt ref {0:?} is not <name>@<version>")]
    InvalidRef(String),
    /// No catalogue row with that exact pin.
    #[error("prompt {0:?} is not in this tenant's catalogue")]
    Unresolved(String),
    /// The row exists but is retired: a new run may not pin it.
    #[error("prompt {reference:?} is {status}, so a new run may not pin it")]
    Retired {
        /// The pinned ref.
        reference: String,
        /// The stored status.
        status: String,
    },
    /// A section the recipe requires has no source on this surface.
    #[error("prompt {reference:?}: {kind:?} is required and this surface has no such source")]
    MissingSource {
        /// The pinned ref.
        reference: String,
        /// The missing kind.
        kind: PromptSource,
    },
    /// The recipe renders run or conversation facts the audit has no conversation to supply.
    ///
    /// The audit is tenant-level, so a fact-bearing recipe cannot be audited in the form a
    /// conversation executes. Refusing with a typed reason is the honest answer; auditing the
    /// default-facts text would certify a prompt that never ran.
    #[error(
        "prompt {reference:?}: the {kind:?} section needs run facts, and the audit has no conversation to compile them from"
    )]
    AuditNeedsRunFacts {
        /// The pinned ref.
        reference: String,
        /// The first fact-bearing section.
        kind: PromptSource,
    },
    /// The recipe produced no text.
    #[error("prompt {0:?} rendered no section")]
    Empty(String),
    /// A seat resolves no prompt recipe: neither the release anatomy's `prompt_recipe` nor the
    /// bound agent's `prompt_ref` names one. A seat turn never falls back to the generic copilot.
    #[error(
        "seat position {position_id} resolves no prompt recipe (neither the release nor the agent names one)"
    )]
    SeatNoPromptRef {
        /// The seat's position.
        position_id: Uuid,
    },
    /// A section (or the whole prompt) exceeded its recipe budget. Refused, never truncated.
    #[error("prompt {reference:?}: {measured} chars over a {limit}-char budget")]
    BudgetExceeded {
        /// The pinned ref.
        reference: String,
        /// `Some(kind)` for one section, `None` for the whole prompt.
        section: Option<PromptSource>,
        /// The rendered size, in characters.
        measured: u32,
        /// The recipe's ceiling.
        limit: u32,
    },
    /// The preparation stage's laya decision refused the prepared prompt.
    #[error("prompt {reference:?}: preparation refused: {reason}")]
    PrepareRefused {
        /// The pinned ref.
        reference: String,
        /// Why the preparation decision refused it.
        reason: String,
    },
    /// The catalogue read failed.
    #[error(transparent)]
    Store(#[from] store::prompt::PromptStoreError),
    /// Knowledge retrieval refused (a required pack is missing or unreachable).
    #[error(transparent)]
    Knowledge(#[from] ActionError),
}

impl PromptError {
    /// Map onto the action surface: a readiness refusal is `409 capability_not_ready` naming the
    /// field; a database failure is an internal error, never a client fault.
    pub fn into_action_error(self, action: &str) -> ActionError {
        match self {
            Self::Store(error) => {
                tracing::error!(%error, action, "the prompt catalogue read failed");
                ActionError::internal()
            }
            Self::Knowledge(error) => error,
            Self::PrepareRefused { reference, reason } => {
                let detail = format!("{reference}: preparation refused: {reason}");
                ActionError::new(
                    409,
                    "capability_not_ready",
                    format!("{action}: the run's prompt is not ready"),
                )
                .with_errors(vec![crate::spec::FieldError {
                    field: "prompt_ref".to_owned(),
                    code: "prompt_prepare_refused".to_owned(),
                    detail,
                }])
            }
            Self::BudgetExceeded {
                reference,
                section,
                measured,
                limit,
            } => {
                let scope = match section {
                    Some(kind) => format!("the {} section", kind.as_str()),
                    None => "the compiled prompt".to_owned(),
                };
                let detail = format!(
                    "{reference}: {scope} rendered {measured} chars, over its {limit}-char budget"
                );
                ActionError::new(
                    409,
                    "capability_not_ready",
                    format!("{action}: the run's prompt is not ready"),
                )
                .with_errors(vec![crate::spec::FieldError {
                    field: "prompt_ref".to_owned(),
                    code: "prompt_over_budget".to_owned(),
                    detail,
                }])
            }
            failure => {
                let detail = failure.to_string();
                ActionError::new(
                    409,
                    "capability_not_ready",
                    format!("{action}: the run's prompt is not ready"),
                )
                .with_errors(vec![crate::spec::FieldError {
                    field: "prompt_ref".to_owned(),
                    code: "prompt_unresolved".to_owned(),
                    detail,
                }])
            }
        }
    }
}

/// The manifest one compiled call produces (never the compiled prompt text).
#[derive(Clone, Debug)]
pub struct CompiledContextManifest {
    /// Eligible source pins.
    pub eligible_sources: Value,
    /// Eligible memory selection policies.
    pub eligible_memory: Value,
    /// Every included, excluded or truncated entry with its reason and budget.
    pub entries: Value,
    /// The governing policy versions.
    pub policy: Value,
    /// The budget accounting.
    pub budget: Value,
    /// Whether exact reconstruction from retained inputs is possible.
    pub reconstructable: bool,
    /// What is missing when reconstruction is not possible.
    pub missing: Vec<String>,
}

/// The compiled prompt and the manifest recorded beside it.
#[derive(Clone, Debug)]
pub struct CompiledWithManifest {
    /// The compiled prompt.
    pub prompt: CompiledPrompt,
    /// The manifest the executor records at call time.
    pub manifest: CompiledContextManifest,
}

/// Compile a run's prompt on its own connection (the resolved `agent.run` path, which has already
/// committed its capability read).
pub async fn compile_for_run(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Option<Uuid>,
    reference: &str,
) -> Result<CompiledPrompt, PromptError> {
    compile_for_run_with_pins(pool, tenant, run_id, run_step_id, reference, None).await
}

/// [`compile_for_run`] with the run's pinned release in force (S21 step 4).
///
/// The release supplies the model and caps the compiled capability section names, and the
/// Request source for a plain run that has no published procedure. It is still the ONE compiler:
/// there is no second render path, and the compiled text is still never stored.
pub async fn compile_for_run_with_pins(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Option<Uuid>,
    reference: &str,
    release: Option<&ReleaseAnatomy>,
) -> Result<CompiledPrompt, PromptError> {
    Ok(
        compile_for_run_with_manifest(pool, tenant, run_id, run_step_id, reference, release)
            .await?
            .prompt,
    )
}

/// Compile a run's prompt and build the manifest the executor records for the call.
pub async fn compile_for_run_with_manifest(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Option<Uuid>,
    reference: &str,
    release: Option<&ReleaseAnatomy>,
) -> Result<CompiledWithManifest, PromptError> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    let (key, version) = parse_ref(reference)?;
    let record = resolve(&mut tx, tenant, &key, version, reference).await?;
    let memory_selector = memory_selector_of(&record.definition)?;
    let knowledge_selector = knowledge_selector_of(&record.definition)?;
    let (mut facts, mut selection) = store::prompt::facts_for_run_with_selection_tx(
        &mut tx,
        tenant,
        run_id,
        run_step_id,
        memory_selector.as_ref(),
        release,
    )
    .await?;
    if memory_selector.is_none() {
        // The recipe has no Memory section: neither memory rows nor prior steps enter the
        // compiled prompt or the manifest.
        facts.memory.clear();
        facts.prior_steps.clear();
        selection.memory_entries.clear();
        selection.eligible_memory.clear();
    }
    // Resolve the knowledge targets in the transaction; retrieve after it commits, so no
    // network call is ever made while a database transaction is open (S21 §4, ADR 0009).
    let targets =
        resolve_knowledge_targets(&mut tx, tenant, knowledge_selector.as_ref(), &facts).await?;
    tx.commit()
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    Ok(finish_compile(
        pool,
        tenant,
        record,
        reference,
        memory_selector,
        knowledge_selector,
        facts,
        selection,
        targets,
        release,
    )
    .await?
    .0)
}

/// Compile a seat-bound conversation's prompt from the seat's release.
///
/// The seat counterpart of [`compile_for_run_with_manifest`], reusing the same resolver,
/// knowledge retrieval, manifest shape and renderer — only the facts source differs: a seat
/// conversation has no `run` row, so facts come from the conversation's subject rows and the
/// resolved seat ([`store::prompt::facts_for_conversation_seat_with_selection_tx`]).
///
/// The recipe is `seat.effective_prompt_ref()` (the release's `prompt_recipe`, else the bound
/// agent's `prompt_ref`); a seat resolving no recipe is [`PromptError::SeatNoPromptRef`], never a
/// fallback to the generic copilot. The release anatomy pins the model and ceilings — the caller
/// passes `seat.effective_model_ref()` as the model call's `CompletionIn.model` — and supplies
/// the Request facts rendered in the `process` section.
pub async fn compile_for_seat(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    conversation_id: Uuid,
    seat: &store::copilot::ConversationSeat,
) -> Result<CompiledWithManifest, PromptError> {
    let reference = seat
        .effective_prompt_ref()
        .ok_or(PromptError::SeatNoPromptRef {
            position_id: seat.position_id,
        })?;
    let (key, version) = parse_ref(reference)?;
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    let record = resolve(&mut tx, tenant, &key, version, reference).await?;
    let memory_selector = memory_selector_of(&record.definition)?;
    let knowledge_selector = knowledge_selector_of(&record.definition)?;
    let (mut facts, mut selection) = store::prompt::facts_for_conversation_seat_with_selection_tx(
        &mut tx,
        tenant,
        conversation_id,
        seat,
        memory_selector.as_ref(),
    )
    .await?;
    if memory_selector.is_none() {
        // The recipe has no Memory section: neither memory rows nor prior steps enter the
        // compiled prompt or the manifest.
        facts.memory.clear();
        facts.prior_steps.clear();
        selection.memory_entries.clear();
        selection.eligible_memory.clear();
    }
    let targets =
        resolve_knowledge_targets(&mut tx, tenant, knowledge_selector.as_ref(), &facts).await?;
    tx.commit()
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    Ok(finish_compile(
        pool,
        tenant,
        record,
        reference,
        memory_selector,
        knowledge_selector,
        facts,
        selection,
        targets,
        Some(&seat.release_anatomy),
    )
    .await?
    .0)
}

/// Resolve the knowledge targets inside the compile transaction; retrieval itself runs after
/// the commit (S21 §4, ADR 0009).
async fn resolve_knowledge_targets(
    conn: &mut PgConnection,
    tenant: TenantId,
    knowledge_selector: Option<&KnowledgeSelector>,
    facts: &PromptFacts,
) -> Result<Option<retrieval::RetrievalTargets>, PromptError> {
    match (knowledge_selector, facts.capability.as_ref()) {
        (Some(_), Some(capability)) => Ok(Some(
            retrieval::resolve_targets_tx(&mut *conn, tenant, capability.id, "agent.run")
                .await
                .map_err(PromptError::Knowledge)?,
        )),
        _ => Ok(None),
    }
}

/// The shared tail of every compile: knowledge retrieval/admission, policy and budget echo,
/// manifest, render and the rendered block layout. `release` is the anatomy the caller pinned
/// (a run's release or a seat's release), echoed into the manifest policy.
#[allow(clippy::too_many_arguments)]
async fn finish_compile(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    record: store::prompt::PromptRecord,
    reference: &str,
    memory_selector: Option<MemorySelector>,
    knowledge_selector: Option<KnowledgeSelector>,
    mut facts: PromptFacts,
    selection: store::prompt::PromptSelection,
    targets: Option<retrieval::RetrievalTargets>,
    release: Option<&ReleaseAnatomy>,
) -> Result<(CompiledWithManifest, Vec<Block>), PromptError> {
    let knowledge_top_k = knowledge_selector.as_ref().map(|selector| selector.top_k);
    let prompt_key = record.definition.key.clone();
    let recipe_version = record.definition.version;
    let prompt_status = record.status.clone();
    let prompt_budget = record.definition.budget_chars;
    let section_budgets: Vec<Value> = record
        .definition
        .sections
        .iter()
        .map(|section| {
            json!({
                "position": section.position,
                "source_kind": section.source.as_str(),
                "required": section.required,
                "budget_chars": section.budget_chars,
            })
        })
        .collect();
    let mut knowledge_entries: Vec<Value> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    let mut knowledge_query_truncated = false;
    if let (Some(selector), Some(targets)) = (knowledge_selector, targets) {
        let (query, truncated_query) = knowledge_query(&selector, &facts);
        knowledge_query_truncated = truncated_query;
        if truncated_query {
            missing.push("knowledge_query_truncated".to_owned());
            knowledge_entries.push(json!({
                "kind": "knowledge",
                "id": "query",
                "decision": "truncated",
                "code": "knowledge_query_chars",
                "reason": "knowledge_query_chars",
                "budget": {"unit": "chars", "limit": 2_000, "used": 2_000},
            }));
        }
        if let Some(query) = query {
            let retrieved = retrieval::retrieve("agent.run", &targets, &query, selector.top_k)
                .await
                .map_err(PromptError::Knowledge)?;
            if retrieved.dropped > 0 {
                missing.push("knowledge_hits_truncated".to_owned());
                knowledge_entries.push(json!({
                    "kind": "knowledge",
                    "id": "hits",
                    "decision": "truncated",
                    "code": "knowledge_hits_truncated",
                    "reason": "knowledge_hits_truncated",
                    "omitted": retrieved.dropped,
                    "budget": {
                        "unit": "hits",
                        "limit": selector.top_k,
                        "used": retrieved.hits.len(),
                    },
                }));
            }
            if !retrieved.packs.is_empty() {
                facts.knowledge.packs = retrieved.packs;
            }
            // Resolve each hit against the local source/passage state (if it names one) in a short
            // transaction after the network call. A disabled or unreviewed passage is excluded with
            // its reason and never reaches the rendered prompt.
            let mut decisions: Vec<(String, Option<String>, store::source::HitAdmission)> =
                Vec::with_capacity(retrieved.hits.len());
            let mut check = store::begin_scoped(pool, tenant)
                .await
                .map_err(store::prompt::PromptStoreError::Db)?;
            for (index, hit) in retrieved.hits.iter().enumerate() {
                let id = hit_id(hit, index);
                let text = hit_text(hit);
                let source_id = hit_uuid(hit, "source_id");
                let passage_id = hit_uuid(hit, "passage_id");
                let admission =
                    store::source::admit_hit_tx(&mut check, tenant, source_id, passage_id)
                        .await
                        .map_err(store::prompt::PromptStoreError::Db)?;
                decisions.push((id, text, admission));
            }
            check
                .commit()
                .await
                .map_err(store::prompt::PromptStoreError::Db)?;

            let included_count = decisions
                .iter()
                .filter(|(_, text, admission)| text.is_some() && admission.decision == "included")
                .count();
            let mut included_hits: Vec<KnowledgeHit> = Vec::new();
            for (id, text, admission) in decisions {
                let budget = json!({
                    "unit": "hits",
                    "limit": selector.top_k,
                    "used": included_count,
                });
                let (decision, reason) = if text.is_none() {
                    ("excluded", "empty_hit_text".to_owned())
                } else {
                    (admission.decision.as_str(), admission.reason.clone())
                };
                let mut entry = json!({
                    "kind": "source",
                    "id": id,
                    "decision": decision,
                    "code": reason,
                    "reason": reason,
                    "budget": budget,
                    "retained": admission.retained && decision == "included",
                });
                if let Some(source_id) = admission.source_id {
                    entry["source_id"] = json!(source_id);
                }
                if let Some(passage_id) = admission.passage_id {
                    entry["passage_id"] = json!(passage_id);
                }
                knowledge_entries.push(entry);
                if decision == "included" {
                    if let Some(text) = text {
                        included_hits.push(KnowledgeHit {
                            id: id.clone(),
                            text,
                        });
                    }
                    if !admission.retained {
                        missing.push(format!("retrieved_source_content:{id}"));
                    }
                }
            }
            facts.knowledge.hits = included_hits;
        }
    }

    let prepare_model = facts
        .capability
        .as_ref()
        .map(|capability| capability.model_ref.clone())
        .or_else(|| release.and_then(|anatomy| anatomy.model_ref.clone()));
    let prepare_policy = record.prepare.clone();
    let prepared = prepare::prepare(
        pool,
        tenant,
        &record,
        reference,
        prepare_model.as_deref(),
        facts,
    )
    .await?;
    let prepared_parts = prepared.parts_json();
    let prepared_preparation = prepared.preparation_json(&prepare_policy);
    let facts = prepared.facts;
    let policy = json!({
        "prompt_key": prompt_key,
        "prompt_ref": reference,
        "prompt_version": recipe_version.to_string(),
        "prompt_status": prompt_status,
        "release": release.map(|anatomy| json!({
            "job_key": &anatomy.job_key,
            "title": &anatomy.title,
            "model_ref": &anatomy.model_ref,
            "prompt_recipe": &anatomy.prompt_recipe,
            "procedure_ref": &anatomy.procedure_ref,
            "gate": &anatomy.gate,
            "grants": anatomy.grants.len(),
        })),
        "model_ref": facts.capability.as_ref().map(|capability| capability.model_ref.as_str()),
        "capability_id": facts.capability.as_ref().map(|capability| capability.id),
    });
    let mut budget = json!({
        "prompt_budget_chars": prompt_budget,
        "sections": section_budgets,
        "memory_limit": memory_selector.as_ref().map(|selector| selector.limit),
        "memory_step_limit": memory_selector.as_ref().map(|selector| selector.step_limit),
        "memory_steps_selected": facts.prior_steps.len(),
        "knowledge_top_k": knowledge_top_k,
        "knowledge_query_truncated": knowledge_query_truncated,
    });

    budget["parts"] = prepared_parts;
    budget["preparation"] = prepared_preparation;
    let (prompt, layout) = compile_layout(record, facts, reference)?;
    let rendered_chars = u32::try_from(prompt.text.chars().count()).unwrap_or(u32::MAX);
    budget["rendered_chars"] = json!(rendered_chars);
    // Per-section rendered sizes (rendered order) and the cache-hostile layout verdict, so the
    // manifest records the measured layout beside the authored budgets.
    let cache_hostile = cache_hostile_layout(&layout, rendered_chars);
    budget["blocks"] = json!(&layout);
    budget["cache_hostile"] = json!(cache_hostile);

    // Prior-step entries come first, then the memory rows. Policy exclusions (kind_filter,
    // digest_disabled, superseded, expired, not_yet_valid, excluded_from_recall, digest_stale)
    // are ordinary manifest explanations for rows never selected into the compiled prompt; they
    // stay in `entries` with their decisions/reasons but do not make the manifest
    // non-reconstructable. A truncated selection — eligible memory dropped by the selector
    // limit, eligible prior steps dropped by `step_limit`, or knowledge hits/content truncated
    // above — means content is missing, and it is named in `missing`.
    let mut entries: Vec<Value> = selection.step_entries;
    // A prior-step selection beyond `step_limit` is a truncated selection, like memory and
    // knowledge truncation: the selector omitted eligible steps, so the manifest is not
    // reconstructable and names the omission. The store's own `step_limit` entry stays in
    // `entries` with its `omitted` count beside this reason.
    if entries.iter().any(|entry| {
        entry.get("kind").and_then(Value::as_str) == Some("step")
            && entry.get("decision").and_then(Value::as_str) == Some("truncated")
    }) {
        missing.push("prior_steps_step_limit".to_owned());
    }
    for entry in &selection.memory_entries {
        if entry.get("decision").and_then(Value::as_str) == Some("truncated") {
            let id = entry.get("id").and_then(Value::as_str).unwrap_or("unknown");
            missing.push(format!("memory_truncated:{id}"));
        }
    }
    entries.extend(selection.memory_entries);
    entries.extend(knowledge_entries);
    let reconstructable = missing.is_empty();
    let manifest = CompiledContextManifest {
        eligible_sources: Value::Array(selection.eligible_sources),
        eligible_memory: Value::Array(selection.eligible_memory),
        entries: Value::Array(entries),
        policy,
        budget,
        reconstructable,
        missing,
    };
    Ok((CompiledWithManifest { prompt, manifest }, layout))
}

/// Compile a run's prompt inside the caller's transaction, without knowledge retrieval.
///
/// This is the store-only seam for a caller that already holds a transaction; the executor path
/// is [`compile_for_run`], which resolves the targets, commits, and then retrieves.
pub async fn compile_for_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Option<Uuid>,
    reference: &str,
) -> Result<CompiledPrompt, PromptError> {
    compile_for_run_tx_with_pins(conn, tenant, run_id, run_step_id, reference, None).await
}

/// [`compile_for_run_tx`] with the run's pinned release in force (S21 step 4).
pub async fn compile_for_run_tx_with_pins(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    run_step_id: Option<Uuid>,
    reference: &str,
    release: Option<&ReleaseAnatomy>,
) -> Result<CompiledPrompt, PromptError> {
    let (key, version) = parse_ref(reference)?;
    let record = resolve(conn, tenant, &key, version, reference).await?;
    let memory_selector = memory_selector_of(&record.definition)?;
    let mut facts = store::prompt::facts_for_run_tx(
        &mut *conn,
        tenant,
        run_id,
        run_step_id,
        memory_selector.as_ref(),
        release,
    )
    .await?;
    if memory_selector.is_none() {
        facts.memory.clear();
        facts.prior_steps.clear();
    }
    let prepared =
        conveyor_domain::prompt::prepare_facts(&record.definition, &facts, &record.prepare);
    compile(record, prepared.facts, reference)
}

/// The memory selection the recipe declares, or `None` when it has no memory section.
fn memory_selector_of(
    definition: &conveyor_domain::prompt::PromptDefinition,
) -> Result<Option<MemorySelector>, PromptError> {
    for section in &definition.sections {
        if section.source == PromptSource::Memory {
            return MemorySelector::parse(&section.selector)
                .map(Some)
                .map_err(|error| {
                    PromptError::Store(store::prompt::PromptStoreError::Selector(error))
                });
        }
    }
    Ok(None)
}

/// The knowledge selection the recipe declares, if it has a knowledge section.
fn knowledge_selector_of(
    definition: &conveyor_domain::prompt::PromptDefinition,
) -> Result<Option<KnowledgeSelector>, PromptError> {
    for section in &definition.sections {
        if section.source == PromptSource::Knowledge {
            return KnowledgeSelector::parse(&section.selector)
                .map(Some)
                .map_err(|error| {
                    PromptError::Store(store::prompt::PromptStoreError::Selector(error))
                });
        }
    }
    Ok(None)
}

/// The query a knowledge section asks: the selector's literal, else the card name and description.
///
/// Returns the character-capped query and whether the original exceeded the 2,000-character cap,
/// so the caller records the truncation instead of dropping the excess silently.
fn knowledge_query(selector: &KnowledgeSelector, facts: &PromptFacts) -> (Option<String>, bool) {
    let text = selector.query.clone().or_else(|| {
        let card = facts.card.as_ref()?;
        let mut text = card.name.clone();
        if !card.description.trim().is_empty() {
            text.push('\n');
            text.push_str(card.description.trim());
        }
        (!text.trim().is_empty()).then_some(text)
    });
    let Some(text) = text else {
        return (None, false);
    };
    let truncated = text.chars().count() > 2_000;
    let capped: String = text.chars().take(2_000).collect();
    ((!capped.trim().is_empty()).then_some(capped), truncated)
}

/// The stable id of one upstream hit document.
fn hit_id(hit: &Value, index: usize) -> String {
    hit.get("id")
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| value.to_string())
        })
        .or_else(|| {
            hit.get("document_id")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_else(|| format!("hit-{index}"))
}

/// The trimmed text of one upstream hit document, when it carries any.
fn hit_text(hit: &Value) -> Option<String> {
    let text = hit
        .get("text")
        .and_then(Value::as_str)
        .or_else(|| hit.get("content").and_then(Value::as_str))
        .or_else(|| hit.get("body").and_then(Value::as_str))
        .map(str::to_owned)
        .unwrap_or_else(|| hit.to_string());
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// A local uuid reference a hit carries at the top level or under `metadata`.
fn hit_uuid(hit: &Value, key: &str) -> Option<Uuid> {
    hit.get(key)
        .or_else(|| hit.get("metadata").and_then(|metadata| metadata.get(key)))
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
}

/// Compile the copilot's system message for one conversation (its project facts; no run).
pub async fn compile_for_copilot(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    conversation_id: Uuid,
    reference: &str,
) -> Result<CompiledPrompt, PromptError> {
    Ok(
        compile_for_copilot_with_manifest(pool, tenant, conversation_id, reference)
            .await?
            .prompt,
    )
}

/// [`compile_for_copilot`] with the manifest the copilot turn records before its model call.
///
/// The generic copilot has no run and no capability, so no knowledge targets or memory/card
/// selection exist: the selection manifest is empty and the shared compiler tail records the
/// same closed policy/budget vocabulary as every other caller.
pub async fn compile_for_copilot_with_manifest(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    conversation_id: Uuid,
    reference: &str,
) -> Result<CompiledWithManifest, PromptError> {
    let (key, version) = parse_ref(reference)?;
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    let record = resolve(&mut tx, tenant, &key, version, reference).await?;
    let facts = store::prompt::facts_for_conversation_tx(&mut tx, tenant, conversation_id).await?;
    tx.commit()
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    Ok(finish_compile(
        pool,
        tenant,
        record,
        reference,
        None,
        None,
        facts,
        store::prompt::PromptSelection::default(),
        None,
        None,
    )
    .await?
    .0)
}

/// Compile a prompt with no run facts (the prompt audit's own instruction).
pub async fn compile_for_audit(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    reference: &str,
) -> Result<CompiledPrompt, PromptError> {
    Ok(compile_for_audit_with_manifest(pool, tenant, reference)
        .await?
        .prompt)
}

/// [`compile_for_audit`] with the manifest the prompt audit records before its model call.
pub async fn compile_for_audit_with_manifest(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    reference: &str,
) -> Result<CompiledWithManifest, PromptError> {
    Ok(
        compile_for_audit_with_layout_and_manifest(pool, tenant, reference)
            .await?
            .0,
    )
}

/// [`compile_for_audit`] with the rendered block layout. Only literal all-`System` recipes
/// compile without run facts, so every block here is non-volatile: cache-hostile ordering is
/// evaluated where a recipe compiles with run facts ([`compile_for_run_with_manifest`]).
pub async fn compile_for_audit_with_layout(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    reference: &str,
) -> Result<(CompiledPrompt, Vec<Block>), PromptError> {
    let (compiled, layout) =
        compile_for_audit_with_layout_and_manifest(pool, tenant, reference).await?;
    Ok((compiled.prompt, layout))
}

/// [`compile_for_audit_with_manifest`] with the rendered block layout.
pub async fn compile_for_audit_with_layout_and_manifest(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    reference: &str,
) -> Result<(CompiledWithManifest, Vec<Block>), PromptError> {
    let (key, version) = parse_ref(reference)?;
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    let record = resolve(&mut tx, tenant, &key, version, reference).await?;
    tx.commit()
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    // The audit has no conversation: a section that renders from run/conversation facts would
    // be audited with default facts, a form the copilot never executes. Refuse, typed.
    if let Some(section) = record
        .definition
        .sections
        .iter()
        .find(|section| section.source != PromptSource::System)
    {
        return Err(PromptError::AuditNeedsRunFacts {
            reference: reference.to_owned(),
            kind: section.source,
        });
    }
    finish_compile(
        pool,
        tenant,
        record,
        reference,
        None,
        None,
        PromptFacts::default(),
        store::prompt::PromptSelection::default(),
        None,
        None,
    )
    .await
}

/// Compile a recipe for evaluation from explicitly supplied facts.
///
/// Unlike the audit compiler this accepts a `draft` version as well as an `active` one — a
/// hillclimb candidate is measured before activation — while a `retired` version is still
/// refused with [`PromptError::Retired`]. Facts are used exactly as supplied: the eval case
/// carries its own knowledge hits and prior steps, so no network retrieval runs. The shared
/// [`finish_compile`] tail then runs the preparation stage with the capability's `model_ref` (or
/// none) and records the same manifest as every other compile; the caller anchors it to the eval
/// slot as before.
pub async fn compile_for_eval_with_manifest(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    reference: &str,
    facts: PromptFacts,
) -> Result<CompiledWithManifest, PromptError> {
    let (key, version) = parse_ref(reference)?;
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    let record = resolve_for_eval(&mut tx, tenant, &key, version, reference).await?;
    let memory_selector = memory_selector_of(&record.definition)?;
    let knowledge_selector = knowledge_selector_of(&record.definition)?;
    tx.commit()
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    Ok(finish_compile(
        pool,
        tenant,
        record,
        reference,
        memory_selector,
        knowledge_selector,
        facts,
        store::prompt::PromptSelection::default(),
        None,
        None,
    )
    .await?
    .0)
}

/// Whether a recipe version (active or draft) carries any section that is not literal `System`
/// text, so a caller without run facts knows it may not compile it with empty defaults.
pub async fn prompt_has_non_system_sections(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    reference: &str,
) -> Result<bool, PromptError> {
    let (key, version) = parse_ref(reference)?;
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    let record = store::prompt::get_prompt_tx(&mut tx, tenant, &key, version)
        .await?
        .ok_or_else(|| PromptError::Unresolved(reference.to_owned()))?;
    tx.commit()
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    Ok(record
        .definition
        .sections
        .iter()
        .any(|section| section.source != PromptSource::System))
}

/// Parse `<name>@<version>` with the catalogue's grammar (the same one `capability_agents.create`
/// enforces, so a stored ref always parses).
fn parse_ref(reference: &str) -> Result<(String, i32), PromptError> {
    let parsed =
        PromptRef::parse(reference).map_err(|_| PromptError::InvalidRef(reference.to_owned()))?;
    let version =
        i32::try_from(parsed.version).map_err(|_| PromptError::InvalidRef(reference.to_owned()))?;
    Ok((parsed.name, version))
}

/// Read the exact pin and refuse an absent or retired one before rendering anything.
async fn resolve(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
    version: i32,
    reference: &str,
) -> Result<store::prompt::PromptRecord, PromptError> {
    let record = store::prompt::get_prompt_tx(&mut *conn, tenant, key, version)
        .await?
        .ok_or_else(|| PromptError::Unresolved(reference.to_owned()))?;
    if record.status != "active" {
        return Err(PromptError::Retired {
            reference: reference.to_owned(),
            status: record.status.clone(),
        });
    }
    Ok(record)
}

/// Read the exact pin for evaluation: `active` or `draft` are both permitted (a candidate is
/// measured before activation); `retired` (or any other status) is refused with
/// [`PromptError::Retired`].
async fn resolve_for_eval(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
    version: i32,
    reference: &str,
) -> Result<store::prompt::PromptRecord, PromptError> {
    let record = store::prompt::get_prompt_tx(&mut *conn, tenant, key, version)
        .await?
        .ok_or_else(|| PromptError::Unresolved(reference.to_owned()))?;
    if record.status != "active" && record.status != "draft" {
        return Err(PromptError::Retired {
            reference: reference.to_owned(),
            status: record.status.clone(),
        });
    }
    Ok(record)
}

/// Render and map the domain's two refusals onto the catalogue's vocabulary.
fn compile(
    record: store::prompt::PromptRecord,
    facts: PromptFacts,
    reference: &str,
) -> Result<CompiledPrompt, PromptError> {
    compile_layout(record, facts, reference).map(|(compiled, _)| compiled)
}

/// [`compile`], also returning the rendered block layout (one entry per rendered section, in
/// rendered order).
fn compile_layout(
    record: store::prompt::PromptRecord,
    facts: PromptFacts,
    reference: &str,
) -> Result<(CompiledPrompt, Vec<Block>), PromptError> {
    compile_with_layout(&record.definition, &facts).map_err(|error| match error {
        PromptCompileError::MissingRequired { kind } => PromptError::MissingSource {
            reference: reference.to_owned(),
            kind,
        },
        PromptCompileError::Empty => PromptError::Empty(reference.to_owned()),
        PromptCompileError::SectionOverBudget {
            kind,
            measured,
            limit,
        } => PromptError::BudgetExceeded {
            reference: reference.to_owned(),
            section: Some(kind),
            measured,
            limit,
        },
        PromptCompileError::PromptOverBudget { measured, limit } => PromptError::BudgetExceeded {
            reference: reference.to_owned(),
            section: None,
            measured,
            limit,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use conveyor_domain::memory::MemoryKind;
    use conveyor_domain::prompt::{PromptDefinition, PromptSection};
    use serde_json::json;

    fn definition(sections: Vec<PromptSection>) -> PromptDefinition {
        PromptDefinition {
            key: "demo".to_owned(),
            version: 1,
            title: "Demo".to_owned(),
            sections,
            budget_chars: None,
        }
    }

    fn section(position: i32, source: PromptSource, selector: Value) -> PromptSection {
        PromptSection {
            position,
            source,
            required: false,
            template: String::new(),
            selector,
            budget_chars: None,
        }
    }

    #[test]
    fn a_recipe_without_a_memory_section_declares_no_memory_selector() {
        let recipe = definition(vec![
            section(1, PromptSource::System, json!({})),
            section(2, PromptSource::Knowledge, json!({})),
        ]);
        assert_eq!(
            memory_selector_of(&recipe).expect("no memory section"),
            None
        );
    }

    #[test]
    fn a_memory_section_declares_its_selector_and_the_default_is_unchanged() {
        let empty_selector = definition(vec![
            section(1, PromptSource::System, json!({})),
            section(2, PromptSource::Memory, json!({})),
        ]);
        assert_eq!(
            memory_selector_of(&empty_selector).expect("default selector"),
            Some(MemorySelector::default())
        );

        let explicit = definition(vec![section(
            1,
            PromptSource::Memory,
            json!({"kinds": ["fact"], "limit": 4, "include_steps": false, "step_limit": 2}),
        )]);
        assert_eq!(
            memory_selector_of(&explicit).expect("explicit selector"),
            Some(MemorySelector {
                kinds: vec![MemoryKind::Fact],
                limit: 4,
                include_digest: true,
                include_steps: false,
                step_limit: 2,
            })
        );
    }

    #[test]
    fn a_malformed_memory_selector_is_refused() {
        let recipe = definition(vec![section(1, PromptSource::Memory, json!({"limit": 0}))]);
        assert!(matches!(
            memory_selector_of(&recipe),
            Err(PromptError::Store(
                store::prompt::PromptStoreError::Selector(_)
            ))
        ));
    }
}
