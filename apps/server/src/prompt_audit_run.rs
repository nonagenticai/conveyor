//! `prompt_audit.run` — the audit's one bounded model call (S16).
//!
//! The job is enqueued by `prompt_audits.start` (manual or kata) or by the capture seam's
//! after-N-executions event. This arm reads the audit's scope, builds the deterministic inventory
//! with [`conveyor_actions::prompt_audit::scan`], calls `completions.create` exactly once, validates
//! and persists the model's findings, and advances `queued → running → succeeded | failed`.
//!
//! **The audit is not a second runtime:** no tool loop, no capability agent, no fourth executor
//! (CONTRACT §17/§18). It is one `completions.create` under the same service principal the
//! process executor uses.
//!
//! A transient upstream failure returns a retryable job failure and leaves the audit `running`;
//! the retry re-enters at the same place. A malformed model answer is recorded as the audit's
//! `error` and dead-letters — a bad answer is not retried into a different one. A permanent
//! context-manifest write refusal is likewise recorded as the audit's `error` and dead-letters; a
//! database failure on that write stays retryable and leaves the audit `running`.

use std::collections::BTreeMap;

use conveyor_actions::invoke::{Authority, InvokeRequest, UsageContext, invoke};
use conveyor_actions::prompt_audit::scan;
use conveyor_actions::registry::registry;
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::capability::PromptRef;
use conveyor_domain::inference::CallerKind;
use conveyor_domain::prompt_audit::{
    AuditScope, AuditStatus, Confidence, FindingAction, FindingDraft, FindingIdentity, Pattern,
    Surface,
};
use conveyor_store as store;
use conveyor_store::prompt_audit::{
    PROMPT_REF_V1, get_audit_tx, insert_finding_with_identity_tx, transition_audit_tx,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::worker::JobFailure;

/// The most surface items one audit sends to the model.
const MAX_ITEMS: usize = 200;
/// The most characters of inventory text one audit sends.
const MAX_INVENTORY_CHARS: usize = 60_000;
/// The most findings one answer may carry; a longer list is a malformed answer, not a discovery.
const MAX_FINDINGS: usize = 200;
/// The most catalogue rows one status query reads when the scope names no explicit recipes.
const RECIPE_LIST_LIMIT: i64 = 500;

/// Run one `prompt_audit.run` job.
pub async fn run(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    payload: &Value,
) -> Result<(), JobFailure> {
    let audit_id = payload
        .get("audit_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| JobFailure::permanent("prompt_audit.run needs an audit_id"))?;
    let audit = {
        let mut tx = store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        let Some(audit) = get_audit_tx(&mut tx, tenant, audit_id)
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?
        else {
            // The tenant was restored or deleted: there is no audit to run.
            return Ok(());
        };
        let status = AuditStatus::parse(&audit.status).ok_or_else(|| {
            JobFailure::permanent(format!("unknown audit status {}", audit.status))
        })?;
        if status.is_terminal() {
            return Ok(());
        }
        let running =
            transition_audit_tx(&mut tx, tenant, audit_id, AuditStatus::Running, None, None)
                .await
                .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        tx.commit()
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        running
    };

    let scope = AuditScope::from_value(&audit.scope)
        .map_err(|error| JobFailure::permanent(format!("audit scope: {error}")))?;
    // W8: the copilot executes the TENANT's `copilot_system@1`, so the audit inventories that
    // recipe's compiled text — not the built-in constant, which a tenant may have edited. The
    // audit has no conversation, so a recipe whose text renders conversation facts is refused
    // (typed) by `compile_for_audit`; a literal recipe compiles to the executed text. The
    // compiled identity rides the surface item, so a finding names the text that ran.
    // Cache-hostile layout is not checked here: `compile_for_audit` compiles an all-System
    // recipe with `PromptFacts::default()`, so every block is stable and the check could never
    // fire. It is recorded where a recipe compiles with run facts (the `agent.run` manifest
    // budget's `cache_hostile` field).
    let copilot = if scope.surfaces.contains(&Surface::Copilot) {
        match conveyor_actions::prompt::compile_for_audit_with_manifest(
            pool,
            tenant,
            conveyor_api::copilot::SYSTEM_PROMPT_REF,
        )
        .await
        {
            Ok(compiled) => Some(compiled),
            Err(error) if matches!(error, conveyor_actions::prompt::PromptError::Store(_)) => {
                return Err(JobFailure::retryable(format!("prompt catalogue: {error}")));
            }
            Err(error) => {
                let detail = error.to_string();
                let failure = JobFailure::permanent(format!("prompt_audit.run: {error}"));
                return Err(fail_with(pool, tenant, audit_id, &detail, failure).await);
            }
        }
    } else {
        None
    };
    // The copilot compile is recorded in the manifest only once inventory has produced at least
    // one item and the audit is about to call the model (below): an inventory failure must not
    // leave a manifest call for a prompt the model never received.
    let copilot_identity = copilot.as_ref().map(|compiled| {
        format!(
            "{}@{} sha256:{}",
            compiled.prompt.key, compiled.prompt.version, compiled.prompt.sha256
        )
    });
    // S16 CCR-7: `ActionSpec` carries no authored description, so the declared `actions`
    // surface has no text to audit. Record that as a typed not-applicable reason instead of
    // finishing a zero-finding audit that reads like a clean surface.
    let mut recorded_scope = audit.scope.clone();
    if scope.surfaces.contains(&Surface::Actions)
        && let Some(object) = recorded_scope.as_object_mut()
    {
        object.insert(
            "not_applicable".to_owned(),
            json!({
                "actions": "ActionSpec carries no authored description (S16 CCR-7); the surface is declared but has no text to audit",
            }),
        );
    }
    let (items, catalogue_truncated) = match inventory(
        pool,
        tenant,
        &scope,
        copilot
            .as_ref()
            .map(|compiled| compiled.prompt.text.as_str())
            .zip(copilot_identity.as_deref()),
    )
    .await
    {
        Ok(result) => result,
        Err(error) => {
            let failure = JobFailure::permanent(error.clone());
            return Err(fail_with(pool, tenant, audit_id, &error, failure).await);
        }
    };
    let (inventory_text, render_truncated) = render_inventory(&items);
    let truncated = render_truncated || catalogue_truncated;
    if truncated && let Some(object) = recorded_scope.as_object_mut() {
        object.insert("inventory_truncated".to_owned(), json!(true));
        if render_truncated {
            object.insert("inventory_max_items".to_owned(), json!(MAX_ITEMS));
            object.insert("inventory_max_chars".to_owned(), json!(MAX_INVENTORY_CHARS));
        }
        if catalogue_truncated {
            object.insert("inventory_max_recipes".to_owned(), json!(RECIPE_LIST_LIMIT));
        }
    }
    let recipe_identities: BTreeMap<String, FindingIdentity> = items
        .iter()
        .filter_map(|item| recipe_identity(item).map(|identity| (item.location.clone(), identity)))
        .collect();
    if items.is_empty() {
        finish_succeeded(
            pool,
            tenant,
            audit_id,
            &[],
            &recipe_identities,
            truncated,
            Some(&recorded_scope),
        )
        .await?;
        return Ok(());
    }
    // SPEC D27: the audit's own instruction is a catalogue row (`prompt_audit@1`), compiled like
    // every other prompt. A missing or retired row is a permanent configuration failure — retrying
    // would never fix it — while a database error is retryable.
    let instruction_compiled = match conveyor_actions::prompt::compile_for_audit_with_manifest(
        pool,
        tenant,
        PROMPT_REF_V1,
    )
    .await
    {
        Ok(compiled) => compiled,
        Err(error) if matches!(error, conveyor_actions::prompt::PromptError::Store(_)) => {
            return Err(JobFailure::retryable(format!("prompt catalogue: {error}")));
        }
        Err(error) => {
            let detail = error.to_string();
            let failure = JobFailure::permanent(format!("prompt_audit.run: {error}"));
            return Err(fail_with(pool, tenant, audit_id, &detail, failure).await);
        }
    };
    // AP-07/AP-08: record the compiled prompts in the audit's context manifest before the model
    // call, in one transaction. A failure is classified like a compiled-prompt failure: permanent
    // refusals record the audit `failed`, while a database failure stays retryable.
    let instruction = match record_audit_manifests(
        pool,
        tenant,
        audit_id,
        copilot,
        instruction_compiled,
        audit.target_model.as_str(),
    )
    .await
    {
        Ok(instruction) => instruction,
        Err(error) => return Err(manifest_failure(pool, tenant, audit_id, error).await),
    };
    let target_model = audit.target_model.clone();
    let user = json!({
        "target_model": target_model,
        "inventory_truncated": truncated,
        "items": inventory_text,
    });
    let usage = Some(UsageContext {
        caller_kind: CallerKind::Other,
        run_id: None,
        run_step_id: None,
        conversation_turn_id: None,
        eval_run_id: None,
        prompt_ref: Some(format!("{}@{}", instruction.key, instruction.version)),
        prompt_version: Some(instruction.version.clone()),
        prompt_sha256: Some(instruction.sha256.clone()),
        call_role: Some("audit".to_owned()),
        correlation_id: Some(format!("prompt_audit:{audit_id}")),
        benchmark_case_id: None,
    });
    let request = InvokeRequest {
        credential_alias: None,
        action: "completions.create".to_owned(),
        input: json!({
            "model": audit.target_model,
            "messages": [                {"role": "system", "content": instruction.text},
                {"role": "user", "content": user.to_string()},
            ],
            "max_tokens": 8_000,
            "response_format": {"type": "json_object"},
        }),
        precondition: None,
        idempotency_key: Some(format!("prompt_audit.run:{audit_id}")),
        approval_id: None,
        actor_id: Uuid::nil(),
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("prompt_audit.run:{audit_id}")),
        trace_id: Some(format!("prompt_audit:{audit_id}")),
        depth: 1,
        app_key: app_key.to_owned(),
        usage,
    };
    let outcome = match invoke(pool, registry(), tenant, request).await {
        Ok(outcome) => outcome,
        Err(error) if error.status >= 500 => {
            return Err(JobFailure::retryable(format!(
                "{}: {}",
                error.code, error.detail
            )));
        }
        Err(error) => {
            let message = format!("{}: {}", error.code, error.detail);
            let failure = JobFailure::permanent(message.clone());
            return Err(fail_with(pool, tenant, audit_id, &message, failure).await);
        }
    };

    let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
    let model_findings = match parse_findings(&output, &items) {
        Ok(findings) => findings,
        Err(error) => {
            let failure = JobFailure::permanent(error.clone());
            return Err(fail_with(pool, tenant, audit_id, &error, failure).await);
        }
    };
    finish_succeeded(
        pool,
        tenant,
        audit_id,
        &model_findings,
        &recipe_identities,
        truncated,
        Some(&recorded_scope),
    )
    .await?;
    Ok(())
}

/// Why recording an audit's context-manifest calls failed.
enum AuditManifestError {
    /// The manifest store refused the write or read.
    Store(store::context_manifest::ContextManifestError),
    /// A call for the same action is already recorded with a different identity.
    Conflict(String),
}

impl From<store::context_manifest::ContextManifestError> for AuditManifestError {
    fn from(error: store::context_manifest::ContextManifestError) -> Self {
        Self::Store(error)
    }
}

impl From<sqlx::Error> for AuditManifestError {
    fn from(error: sqlx::Error) -> Self {
        Self::Store(store::context_manifest::ContextManifestError::Database(
            error,
        ))
    }
}

/// Record the audit's compiled prompts in the audit's context manifest and return the compiled
/// instruction prompt.
///
/// The manifest is anchored to the `prompt_audit` row and recorded before the audit's model call
/// (AP-07/AP-08). The copilot inventory compile (when the scope includes the copilot surface) is
/// recorded first, then the audit's own instruction. Both calls land in one transaction: a failed
/// write leaves no orphan call for a prompt the model never received. A retry that re-enters after
/// the model call failed re-reads the manifest and reuses an existing call with the same action
/// and prompt identity, so a retry never accumulates duplicate calls.
#[allow(clippy::result_large_err)]
async fn record_audit_manifests(
    pool: &PgPool,
    tenant: TenantId,
    audit_id: Uuid,
    copilot: Option<conveyor_actions::prompt::CompiledWithManifest>,
    instruction: conveyor_actions::prompt::CompiledWithManifest,
    target_model: &str,
) -> Result<conveyor_domain::prompt::CompiledPrompt, AuditManifestError> {
    let mut tx = store::begin_scoped(pool, tenant).await?;
    // Serialize manifest recording for this audit so a concurrent retry re-reads the calls the
    // first attempt committed instead of inserting a duplicate set.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
        .bind(format!("prompt_audit_manifest:{}", tenant.as_uuid()))
        .bind(audit_id.to_string())
        .execute(&mut *tx)
        .await?;
    if let Some(compiled) = copilot
        && let Err(error) = record_audit_manifest_tx(
            &mut tx,
            tenant,
            audit_id,
            "prompt_audit.copilot",
            compiled,
            None,
        )
        .await
    {
        let _ = tx.rollback().await;
        return Err(error);
    }
    let instruction = match record_audit_manifest_tx(
        &mut tx,
        tenant,
        audit_id,
        "prompt_audit.run",
        instruction,
        Some(target_model),
    )
    .await
    {
        Ok(instruction) => instruction,
        Err(error) => {
            let _ = tx.rollback().await;
            return Err(error);
        }
    };
    tx.commit().await?;
    Ok(instruction)
}

/// The prompt identity already recorded for one action on an audit's context manifest, when any.
async fn recorded_audit_call_tx(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    audit_id: Uuid,
    action: &str,
) -> Result<Option<(String, String, String, Option<String>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT c.prompt_ref, c.prompt_version, c.prompt_sha256, c.model_ref
           FROM run_context_manifest m
           JOIN run_context_call c
             ON c.manifest_id = m.id AND c.tenant_id = m.tenant_id
          WHERE m.tenant_id = $1
            AND m.prompt_audit_id = $2
            AND c.action = $3
          ORDER BY c.call_index
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(audit_id)
    .bind(action)
    .fetch_optional(&mut *conn)
    .await
}

/// Record one compiled prompt in the audit's context manifest transaction and return the compiled
/// prompt.
///
/// A retry re-enters with the manifest already written by the prior attempt (the model call then
/// failed). An existing call for this action with the same prompt identity is reused rather than
/// inserted a second time; a different identity for the same action is a permanent conflict.
#[allow(clippy::result_large_err)]
async fn record_audit_manifest_tx(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    audit_id: Uuid,
    action: &str,
    compiled: conveyor_actions::prompt::CompiledWithManifest,
    model_ref: Option<&str>,
) -> Result<conveyor_domain::prompt::CompiledPrompt, AuditManifestError> {
    let conveyor_actions::prompt::CompiledWithManifest { prompt, manifest } = compiled;
    let prompt_ref = format!("{}@{}", prompt.key, prompt.version);
    if let Some((recorded_ref, recorded_version, recorded_sha, recorded_model)) =
        recorded_audit_call_tx(&mut *conn, tenant, audit_id, action).await?
    {
        if recorded_ref == prompt_ref
            && recorded_version == prompt.version
            && recorded_sha == prompt.sha256
            && recorded_model.as_deref() == model_ref
        {
            return Ok(prompt);
        }
        return Err(AuditManifestError::Conflict(format!(
            "{action} is already recorded for {recorded_ref} sha256:{recorded_sha} model \
             {recorded_model:?}, not {prompt_ref} sha256:{} model {model_ref:?}",
            prompt.sha256
        )));
    }
    let call = store::context_manifest::NewContextCall {
        run_step_id: None,
        action,
        prompt_ref: &prompt_ref,
        prompt_version: &prompt.version,
        prompt_sha256: &prompt.sha256,
        model_ref,
        eligible_sources: manifest.eligible_sources,
        eligible_memory: manifest.eligible_memory,
        entries: manifest.entries,
        policy: manifest.policy,
        budget: manifest.budget,
        reconstructable: manifest.reconstructable,
        missing: manifest.missing,
        eval_case_id: None,
        eval_rep: None,
        eval_attempt: None,
    };
    store::context_manifest::record_anchor_call_tx(
        conn,
        tenant,
        store::context_manifest::ContextAnchor::PromptAudit(audit_id),
        &call,
    )
    .await?;
    Ok(prompt)
}

/// Classify a context-manifest write failure the way the audit treats a compiled-prompt failure:
/// a database failure is retryable so the job re-enters with the audit still `running`, while
/// any other manifest refusal or identity conflict is permanent.
fn classify_manifest_failure(error: AuditManifestError) -> JobFailure {
    match error {
        AuditManifestError::Store(store::context_manifest::ContextManifestError::Database(
            error,
        )) => JobFailure::retryable(format!("context manifest: database: {error}")),
        AuditManifestError::Store(error) => {
            JobFailure::permanent(format!("context manifest: {error}"))
        }
        AuditManifestError::Conflict(detail) => {
            JobFailure::permanent(format!("context manifest: {detail}"))
        }
    }
}

/// Turn a context-manifest write failure into the job failure the audit returns: a permanent
/// failure marks the audit `failed` with the error recorded, while a retryable failure leaves the
/// audit `running` for the retry and carries the reason on the returned job failure.
async fn manifest_failure(
    pool: &PgPool,
    tenant: TenantId,
    audit_id: Uuid,
    error: AuditManifestError,
) -> JobFailure {
    let failure = classify_manifest_failure(error);
    if failure.permanent {
        let detail = failure.message.clone();
        return fail_with(pool, tenant, audit_id, &detail, failure).await;
    }
    tracing::warn!(
        audit = %audit_id,
        message = %failure.message,
        "retryable prompt audit manifest write failure"
    );
    failure
}

/// The inventory named by the audit's scope, plus whether the recipe catalogue read hit its row
/// cap. The `actions` surface is empty by construction (S16 CCR-7): `ActionSpec` carries no
/// authored description.
///
/// The recipe query is bounded, so the boolean is how the run reports catalogue truncation beside
/// `render_inventory`'s item and character caps.
async fn inventory(
    pool: &PgPool,
    tenant: TenantId,
    scope: &AuditScope,
    copilot: Option<(&str, &str)>,
) -> Result<(Vec<scan::SurfaceItem>, bool), String> {
    let mut items = Vec::new();
    let mut catalogue_truncated = false;
    if scope.surfaces.contains(&Surface::Processes) {
        let mut tx = store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| format!("database: {error}"))?;
        let processes = if scope.process_ids.is_empty() {
            store::process::list_processes_tx(&mut tx, tenant, None, None, None, 500)
                .await
                .map_err(|error| format!("read processes: {error}"))?
        } else {
            let mut rows = Vec::new();
            for id in &scope.process_ids {
                if let Some(row) = store::process::get_process_tx(&mut tx, tenant, *id)
                    .await
                    .map_err(|error| format!("read a process: {error}"))?
                {
                    rows.push(row);
                }
            }
            rows
        };
        let ids: Vec<Uuid> = processes.iter().map(|row| row.id).collect();
        let steps = store::process::list_steps_for_processes_tx(&mut tx, tenant, &ids)
            .await
            .map_err(|error| format!("read process steps: {error}"))?;
        for process in &processes {
            let own: Vec<_> = steps
                .iter()
                .filter(|step| step.process_id == process.id)
                .cloned()
                .collect();
            items.extend(scan::process_items(process, &own));
        }
        tx.commit()
            .await
            .map_err(|error| format!("database: {error}"))?;
    }
    if scope.surfaces.contains(&Surface::Copilot)
        && let Some((text, identity)) = copilot
    {
        items.extend(scan::copilot_items(text, identity));
    }
    if scope.surfaces.contains(&Surface::Recipe) {
        let mut tx = store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| format!("database: {error}"))?;
        let mut records = Vec::new();
        if scope.prompt_refs.is_empty() {
            // No explicit pins: every key's active version plus its latest draft, bounded. Query
            // by status so retired versions cannot crowd out active/draft keys at the row cap;
            // hitting the cap means later keys may be missing, and that is reported.
            let mut active = store::prompt::list_prompts_tx(
                &mut tx,
                tenant,
                None,
                Some("active"),
                None,
                RECIPE_LIST_LIMIT + 1,
            )
            .await
            .map_err(|error| format!("read the active prompt catalogue: {error}"))?;
            let mut draft = store::prompt::list_prompts_tx(
                &mut tx,
                tenant,
                None,
                Some("draft"),
                None,
                RECIPE_LIST_LIMIT + 1,
            )
            .await
            .map_err(|error| format!("read the draft prompt catalogue: {error}"))?;
            if active.len() as i64 > RECIPE_LIST_LIMIT || draft.len() as i64 > RECIPE_LIST_LIMIT {
                catalogue_truncated = true;
                active.truncate(RECIPE_LIST_LIMIT as usize);
                draft.truncate(RECIPE_LIST_LIMIT as usize);
            }
            let mut seen_active = std::collections::BTreeSet::new();
            let mut seen_draft = std::collections::BTreeSet::new();
            for row in active.into_iter().chain(draft) {
                let take = match row.status.as_str() {
                    "active" => seen_active.insert(row.key.clone()),
                    "draft" => seen_draft.insert(row.key.clone()),
                    _ => false,
                };
                if take
                    && let Some(record) =
                        store::prompt::get_prompt_tx(&mut tx, tenant, &row.key, row.version)
                            .await
                            .map_err(|error| format!("read a prompt recipe: {error}"))?
                {
                    records.push(record);
                }
            }
        } else {
            for reference in &scope.prompt_refs {
                let parsed = PromptRef::parse(reference)
                    .map_err(|_| format!("bad prompt ref {reference:?}"))?;
                let version = i32::try_from(parsed.version)
                    .map_err(|_| format!("bad prompt version in {reference:?}"))?;
                if let Some(record) =
                    store::prompt::get_prompt_tx(&mut tx, tenant, &parsed.name, version)
                        .await
                        .map_err(|error| format!("read prompt {reference:?}: {error}"))?
                {
                    records.push(record);
                }
            }
        }
        tx.commit()
            .await
            .map_err(|error| format!("database: {error}"))?;
        for record in &records {
            items.extend(scan::recipe_items(record));
        }
    }
    Ok((items, catalogue_truncated))
}

/// The server-computed recipe identity of one inventory item: location
/// `recipe:<key>@<version>#<position>` plus the identity `key@version sha256:<section sha>`.
fn recipe_identity(item: &scan::SurfaceItem) -> Option<FindingIdentity> {
    let rest = item.location.strip_prefix("recipe:")?;
    let (pin, position) = rest.rsplit_once('#')?;
    let position = position.parse::<i32>().ok()?;
    let (key, version) = pin.rsplit_once('@')?;
    let version = version.parse::<i32>().ok()?;
    let (identity_pin, sha) = item.identity.as_deref()?.split_once(" sha256:")?;
    if identity_pin != pin {
        return None;
    }
    if sha.len() != 64
        || !sha
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return None;
    }
    Some(FindingIdentity {
        prompt_key: key.to_owned(),
        prompt_version: version,
        section_position: position,
        section_sha256: sha.to_owned(),
    })
}

/// Render the inventory as a JSON array of `{location, text}`, bounded in count and characters
/// (characters, not bytes: the cap is a character budget, and a multi-byte template must not
/// count against it more than a single-byte one).
fn render_inventory(items: &[scan::SurfaceItem]) -> (Value, bool) {
    let mut kept = Vec::new();
    let mut chars = 0usize;
    let mut truncated = items.len() > MAX_ITEMS;
    for item in items.iter().take(MAX_ITEMS) {
        let item_chars = item.text.chars().count();
        if chars + item_chars > MAX_INVENTORY_CHARS {
            truncated = true;
            break;
        }
        chars += item_chars;
        let mut value = json!({"location": item.location, "text": item.text});
        if let Some(identity) = &item.identity {
            value["identity"] = json!(identity);
        }
        kept.push(value);
    }
    (Value::Array(kept), truncated)
}

/// Extract and validate the model's findings. Strict on purpose: an unknown code, a missing
/// replacement or a non-array answer fails the audit with a recorded error rather than dropping
/// findings silently. A `recipe:` location must name an item the server actually inventoried;
/// any identity the model claims is ignored — the server computes it from the recipe.
fn parse_findings(
    output: &Value,
    inventory: &[scan::SurfaceItem],
) -> Result<Vec<FindingDraft>, String> {
    // The live model spends reasoning tokens on every call and those count against the cap, so a
    // truncated answer is a real shape. Name it instead of reporting the cut JSON as malformed.
    if output
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("finish_reason"))
        .and_then(Value::as_str)
        == Some("length")
    {
        return Err("the model answer was cut off at max_tokens (finish_reason=length)".to_owned());
    }
    let content = output
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .ok_or_else(|| "the model answer carries no choices[0].message.content".to_owned())?;
    let document: Value = serde_json::from_str(content)
        .map_err(|error| format!("the model answer is not JSON: {error}"))?;
    let rows = document
        .get("findings")
        .and_then(Value::as_array)
        .ok_or_else(|| "the model answer has no findings array".to_owned())?;
    if rows.len() > MAX_FINDINGS {
        return Err(format!("the model returned {} findings", rows.len()));
    }
    let mut findings = Vec::with_capacity(rows.len());
    for row in rows {
        let location = row
            .get("location")
            .and_then(Value::as_str)
            .filter(|value| {
                value.starts_with("process:")
                    || value.starts_with("process_step:")
                    || value.starts_with("copilot:")
                    || value.starts_with("recipe:")
            })
            .ok_or_else(|| format!("bad finding location: {row}"))?;
        if location.starts_with("recipe:")
            && !inventory.iter().any(|item| item.location == location)
        {
            return Err(format!(
                "the finding names a recipe item that was not inventoried: {location:?}"
            ));
        }
        let evidence = row
            .get("evidence")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| format!("bad finding evidence: {row}"))?;
        let why = row
            .get("why_obsolete")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| format!("bad finding why_obsolete: {row}"))?;
        let pattern = Pattern::parse(
            row.get("pattern")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("bad finding pattern: {row}"))?,
        )
        .ok_or_else(|| format!("bad finding pattern: {row}"))?;
        let confidence = Confidence::parse(
            row.get("confidence")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("bad finding confidence: {row}"))?,
        )
        .ok_or_else(|| format!("bad finding confidence: {row}"))?;
        let action = FindingAction::parse(
            row.get("action")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("bad finding action: {row}"))?,
        )
        .ok_or_else(|| format!("bad finding action: {row}"))?;
        let replacement = row
            .get("replacement")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let draft = FindingDraft {
            location: location.to_owned(),
            evidence: evidence.to_owned(),
            pattern,
            why_obsolete: why.to_owned(),
            confidence,
            action,
            replacement,
        };
        draft.validate().map_err(|error| error.to_string())?;
        findings.push(draft);
    }
    Ok(findings)
}

/// Persist the findings, stamp the audit succeeded, and emit `prompt_audit.completed`.
async fn finish_succeeded(
    pool: &PgPool,
    tenant: TenantId,
    audit_id: Uuid,
    findings: &[FindingDraft],
    recipe_identities: &BTreeMap<String, FindingIdentity>,
    inventory_truncated: bool,
    scope: Option<&Value>,
) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    if let Some(scope) = scope {
        store::prompt_audit::set_audit_scope_tx(&mut tx, tenant, audit_id, scope)
            .await
            .map_err(|error| JobFailure::retryable(format!("record the audit scope: {error}")))?;
    }
    for finding in findings {
        let identity = recipe_identities.get(&finding.location);
        if finding.location.starts_with("recipe:") && identity.is_none() {
            return Err(JobFailure::permanent(format!(
                "recipe finding without a server-computed identity: {}",
                finding.location
            )));
        }
        insert_finding_with_identity_tx(&mut tx, tenant, audit_id, finding, identity)
            .await
            .map_err(|error| JobFailure::retryable(format!("persist a finding: {error}")))?;
    }
    let count = i32::try_from(findings.len()).unwrap_or(i32::MAX);
    transition_audit_tx(
        &mut tx,
        tenant,
        audit_id,
        AuditStatus::Succeeded,
        Some(count),
        None,
    )
    .await
    .map_err(|error| JobFailure::retryable(format!("finish the audit: {error}")))?;
    emit_event(
        &mut tx,
        tenant,
        audit_id,
        "prompt_audit.completed",
        json!({
            "id": audit_id,
            "status": "succeeded",
            "finding_count": count,
            "inventory_truncated": inventory_truncated,
        }),
    )
    .await
    .map_err(|error| JobFailure::retryable(format!("emit prompt_audit.completed: {error}")))?;
    tx.commit()
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    Ok(())
}

/// How many times the failure-recording transaction is attempted.
const RECORD_ATTEMPTS: u32 = 3;

/// The base delay between failure-recording attempts (`attempt ×` this).
const RECORD_RETRY_DELAY: std::time::Duration = std::time::Duration::from_millis(50);

/// Fold a recording error into the original job failure while keeping its permanence and retry
/// policy: a failed record must never change how the original failure is retried.
fn fold_recording(failure: JobFailure, recording: String) -> JobFailure {
    JobFailure {
        message: format!("{}; recording failed: {recording}", failure.message),
        permanent: failure.permanent,
        deferred: failure.deferred,
        retry_after: failure.retry_after,
    }
}

/// Record the failure and fold any recording error into the returned job failure, so the
/// worker's `last_error` carries both the original failure and why it could not be written.
async fn fail_with(
    pool: &PgPool,
    tenant: TenantId,
    audit_id: Uuid,
    recorded: &str,
    failure: JobFailure,
) -> JobFailure {
    match fail_audit(pool, tenant, audit_id, recorded).await {
        Ok(()) => failure,
        Err(recording) => {
            let original = failure.message.clone();
            tracing::error!(
                audit = %audit_id,
                %recording,
                original = %original,
                "recording the prompt audit failure did not land; folding it into the job failure"
            );
            fold_recording(failure, recording)
        }
    }
}

/// Record a failure on the audit row and announce `prompt_audit.completed` (`status: failed`),
/// bounded: each stage failure is logged and the transaction is retried up to
/// [`RECORD_ATTEMPTS`] times. Returns the last stage error when every attempt failed; the job's
/// caller folds it into the returned [`JobFailure`] rather than discarding it.
async fn fail_audit(
    pool: &PgPool,
    tenant: TenantId,
    audit_id: Uuid,
    error: &str,
) -> Result<(), String> {
    let short: String = error.chars().take(2_000).collect();
    let mut last = String::new();
    for attempt in 1..=RECORD_ATTEMPTS {
        match record_failed_once(pool, tenant, audit_id, &short).await {
            Ok(()) => return Ok(()),
            Err(stage_error) => {
                tracing::error!(
                    audit = %audit_id,
                    attempt,
                    %stage_error,
                    "recording the prompt audit failure did not land"
                );
                last = stage_error;
            }
        }
        if attempt < RECORD_ATTEMPTS {
            tokio::time::sleep(RECORD_RETRY_DELAY * attempt).await;
        }
    }
    Err(last)
}

async fn record_failed_once(
    pool: &PgPool,
    tenant: TenantId,
    audit_id: Uuid,
    short: &str,
) -> Result<(), String> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(audit = %audit_id, %error, "beginning the prompt-audit failure transaction failed");
        format!("database: {error}")
    })?;
    if let Err(error) = transition_audit_tx(
        &mut tx,
        tenant,
        audit_id,
        AuditStatus::Failed,
        None,
        Some(short),
    )
    .await
    {
        tracing::error!(audit = %audit_id, %error, "transitioning the prompt audit to failed failed");
        let _ = tx.rollback().await;
        return Err(format!("transition: {error}"));
    }
    if let Err(error) = emit_event(
        &mut tx,
        tenant,
        audit_id,
        "prompt_audit.completed",
        json!({"id": audit_id, "status": "failed"}),
    )
    .await
    {
        tracing::error!(audit = %audit_id, %error, "emitting prompt_audit.completed failed");
        let _ = tx.rollback().await;
        return Err(format!("emit prompt_audit.completed: {error}"));
    }
    if let Err(error) = tx.commit().await {
        tracing::error!(audit = %audit_id, %error, "committing the prompt-audit failure transaction failed");
        return Err(format!("commit: {error}"));
    }
    Ok(())
}

async fn emit_event(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    audit_id: Uuid,
    event_type: &str,
    payload: Value,
) -> Result<(), store::outbox::OutboxError> {
    let event = store::NewEvent {
        topic: format!("prompt_audit:{audit_id}"),
        event_type: event_type.to_owned(),
        aggregate_type: "prompt_audit".to_owned(),
        aggregate_id: audit_id,
        payload,
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append(conn, tenant, &event)
        .await
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use conveyor_domain::TenantId;
    use conveyor_store::context_manifest::ContextManifestError;

    use super::{
        AuditManifestError, classify_manifest_failure, manifest_failure, parse_findings,
        recipe_identity, render_inventory, scan,
    };

    /// A database failure while writing the manifest is retryable; any other manifest refusal or
    /// identity conflict is permanent, and none drops the reason from the job failure.
    #[test]
    fn manifest_write_failures_are_classified_retryable_or_permanent() {
        let retryable = classify_manifest_failure(AuditManifestError::Store(
            ContextManifestError::Database(sqlx::Error::Protocol("db down".to_owned())),
        ));
        assert!(!retryable.permanent, "{retryable:?}");
        assert!(
            retryable.message.contains("context manifest") && retryable.message.contains("db down"),
            "the database reason is carried: {}",
            retryable.message
        );

        let permanent = classify_manifest_failure(AuditManifestError::Store(
            ContextManifestError::AnchorNotFound {
                kind: "prompt_audit",
                id: uuid::Uuid::nil(),
            },
        ));
        assert!(permanent.permanent, "{permanent:?}");
        assert!(
            permanent.message.contains("context manifest")
                && permanent.message.contains("does not exist in this tenant"),
            "the manifest refusal reason is carried: {}",
            permanent.message
        );

        let conflict = classify_manifest_failure(AuditManifestError::Conflict(
            "prompt_audit.run already recorded".to_owned(),
        ));
        assert!(conflict.permanent, "{conflict:?}");
        assert!(
            conflict.message.contains("context manifest")
                && conflict.message.contains("already recorded"),
            "the conflict reason is carried: {}",
            conflict.message
        );
    }

    /// A permanent manifest failure attempts to record the audit `failed` through `fail_with`
    /// (folding the recording error when the database is unreachable), while a retryable failure
    /// never attempts to mark the audit failed.
    #[tokio::test]
    async fn a_permanent_manifest_failure_is_recorded_but_a_retryable_one_is_not() {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy("postgres://unused:unused@127.0.0.1:1/unused")
            .expect("lazy pool");
        let tenant = TenantId::from_uuid(uuid::Uuid::from_u128(1)).expect("non-nil tenant");
        let audit_id = uuid::Uuid::from_u128(2);

        let retryable = manifest_failure(
            &pool,
            tenant,
            audit_id,
            AuditManifestError::Store(ContextManifestError::Database(sqlx::Error::Protocol(
                "db down".to_owned(),
            ))),
        )
        .await;
        assert!(!retryable.permanent, "{retryable:?}");
        assert!(retryable.message.contains("db down"));
        assert!(
            !retryable.message.contains("recording failed"),
            "a retryable failure does not try to mark the audit failed: {}",
            retryable.message
        );

        let permanent = manifest_failure(
            &pool,
            tenant,
            audit_id,
            AuditManifestError::Store(ContextManifestError::AnchorNotFound {
                kind: "prompt_audit",
                id: audit_id,
            }),
        )
        .await;
        assert!(permanent.permanent, "{permanent:?}");
        assert!(permanent.message.contains("does not exist in this tenant"));
        assert!(
            permanent.message.contains("recording failed"),
            "the permanent path attempted to record the audit failure: {}",
            permanent.message
        );
    }

    /// The report names the resolved recipe identity, not only the surface label: a finding can
    /// then be traced to the text that ran.
    #[test]
    fn the_inventory_carries_the_recipe_identity() {
        let items = vec![scan::SurfaceItem {
            location: "copilot:SYSTEM_PROMPT".to_owned(),
            text: "You are terse.".to_owned(),
            identity: Some("copilot_system@1 sha256:abc123".to_owned()),
            descriptor: false,
        }];
        let (inventory, truncated) = render_inventory(&items);
        assert!(!truncated);
        assert_eq!(
            inventory[0]["identity"],
            json!("copilot_system@1 sha256:abc123"),
            "the emitted item carries the resolved identity: {inventory}"
        );
        assert_eq!(inventory[0]["location"], json!("copilot:SYSTEM_PROMPT"));
    }

    #[test]
    fn the_inventory_budget_counts_characters_and_records_truncation() {
        // 70_000 multi-byte characters: over MAX_INVENTORY_CHARS (60_000) in characters even
        // though its byte length is larger; the character budget is what counts.
        let items = vec![scan::SurfaceItem {
            location: "process_step:abc".to_owned(),
            text: "é".repeat(60_001),
            identity: None,
            descriptor: false,
        }];
        let (inventory, truncated) = render_inventory(&items);
        assert!(truncated, "an over-budget item truncates the inventory");
        assert_eq!(inventory.as_array().map(Vec::len), Some(0));

        let fits = vec![scan::SurfaceItem {
            location: "process_step:abc".to_owned(),
            text: "é".repeat(60_000),
            identity: None,
            descriptor: false,
        }];
        let (inventory, truncated) = render_inventory(&fits);
        assert!(!truncated, "60_000 characters fits the character budget");
        assert_eq!(inventory.as_array().map(Vec::len), Some(1));
    }

    #[test]
    fn a_recipe_item_yields_its_server_computed_identity() {
        let sha = "a".repeat(64);
        let item = scan::SurfaceItem {
            location: "recipe:agent_custom@2#3".to_owned(),
            text: "Think step by step.".to_owned(),
            identity: Some(format!("agent_custom@2 sha256:{sha}")),
            descriptor: false,
        };
        let identity = recipe_identity(&item).expect("parsed identity");
        assert_eq!(identity.prompt_key, "agent_custom");
        assert_eq!(identity.prompt_version, 2);
        assert_eq!(identity.section_position, 3);
        assert_eq!(identity.section_sha256, sha);
        assert!(
            recipe_identity(&scan::SurfaceItem {
                location: "process:abc".to_owned(),
                text: "x".to_owned(),
                identity: None,
                descriptor: false,
            })
            .is_none()
        );
    }

    #[test]
    fn parse_findings_accepts_a_recipe_location_only_when_it_was_inventoried() {
        let sha = "b".repeat(64);
        let inventory = vec![scan::SurfaceItem {
            location: "recipe:agent_custom@1#1".to_owned(),
            text: "Think step by step.".to_owned(),
            identity: Some(format!("agent_custom@1 sha256:{sha}")),
            descriptor: false,
        }];
        let output = json!({
            "choices": [{
                "message": {"content": json!({
                    "findings": [{
                        "location": "recipe:agent_custom@1#1",
                        "evidence": "Think step by step.",
                        "pattern": "1d",
                        "why_obsolete": "incantation",
                        "confidence": "high",
                        "action": "remove",
                        "section_sha256": "f".repeat(64)
                    }]
                }).to_string()}
            }]
        });
        let findings = parse_findings(&output, &inventory).expect("recipe finding parses");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].location, "recipe:agent_custom@1#1");
        // The model's claimed identity is ignored: FindingDraft carries none.
        assert_eq!(findings[0].replacement, None);

        let unknown = json!({
            "choices": [{
                "message": {"content": json!({
                    "findings": [{
                        "location": "recipe:other@1#1",
                        "evidence": "x",
                        "pattern": "1d",
                        "why_obsolete": "y",
                        "confidence": "high",
                        "action": "flag"
                    }]
                }).to_string()}
            }]
        });
        assert!(parse_findings(&unknown, &inventory).is_err());
    }
}
