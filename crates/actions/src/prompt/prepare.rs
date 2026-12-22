#![forbid(unsafe_code)]
//! Prompt preparation: validate, prune, laya decision and agent compaction (SPEC_V2 §7.7).
//!
//! Every compile surface routes through [`prepare`] (or the deterministic-only
//! [`conveyor_domain::prompt::prepare_facts`] in the store-only `compile_for_run_tx` seam). The
//! stage is part of the one compiler: there is no second prompt compiler.
//!
//! Order of work:
//! 1. **Validate and prune deterministically** (`conveyor_domain::prompt::prepare_facts`):
//!    knowledge hits drop lowest-ranked first, non-current procedure steps drop farthest first,
//!    oldest memory/prior steps drop first. The instruction, capability, role, project and card
//!    text are never edited; a part still over budget is reported `over_budget`.
//! 2. **laya decides** (when the recipe's policy enables it and the tenant authored a
//!    `prompt_prepare` decision policy): the real three-call ladder path
//!    `ladder.prepare` → `laya.classify` → `ladder.evaluate`, with the compact part summary as
//!    data. No policy, no config or an unavailable laya degrades deterministically and is named;
//!    it never fails a compile silently or silently passes.
//! 3. **An agent compacts** (when a part is still over budget, or laya chose `compact`, the
//!    policy allows compaction and a model ref is known): one `completions.create` through the
//!    built-in `prompt_compact@1` recipe, item text escaped as data, strict JSON answer validated
//!    (ids must be a subset of the offered ids, texts non-empty, each item no longer than its input and the total strictly smaller; the prompt instructs the model to add no fact but the validation can only enforce these structural bounds),
//!    applied to the facts and re-measured. At most `max_compactions` calls per compile.
//!
//! If a part is still over budget after compaction the ordinary renderer refuses with the
//! measured `SectionOverBudget` / `PromptOverBudget` size; nothing is ever silently truncated.
//! No prompt text is stored: the manifest records decisions, ids and sizes only, and the
//! compaction call is an ordinary `inference_call` row carrying the `prompt_compact@1` pin.

use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_domain::prompt::{
    PartBudget, PrepareDecision, PrepareMode, PreparePolicy, PromptFacts, PromptPart,
    apply_compaction_keep, compaction_items, part_chars, prepare_facts,
};
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::invoke::{Authority, InvokeRequest, UsageContext, invoke};
use crate::prompt::PromptError;
use crate::registry::registry;

/// The laya case kind and question the prompt preparation decision asks.
pub(crate) const PROMPT_PREPARE_KIND: &str = "prompt_prepare";
/// The laya question for the preparation decision.
pub(crate) const PROMPT_PREPARE_QUESTION: &str =
    "Are the prepared knowledge, procedure and context parts sufficient for the agent's task?";
/// The built-in recipe the agent compaction call uses.
pub(crate) const PROMPT_COMPACT_REF: &str = "prompt_compact@1";

/// The prepared facts and the recorded decisions/part budgets.
#[derive(Clone, Debug)]
pub(crate) struct PreparedRun {
    /// The facts after preparation.
    pub facts: PromptFacts,
    /// Per-part accounting, in part trust order.
    pub parts: Vec<PartBudget>,
    /// Every decision recorded by the stage.
    pub decisions: Vec<PrepareDecision>,
}

impl PreparedRun {
    /// The manifest `budget.parts` document.
    pub fn parts_json(&self) -> Value {
        Value::Array(self.parts.iter().map(PartBudget::to_json).collect())
    }

    /// The manifest `budget.preparation` document.
    pub fn preparation_json(&self, policy: &PreparePolicy) -> Value {
        json!({
            "policy": policy.to_json(),
            "decisions": self.decisions.iter().map(PrepareDecision::to_json).collect::<Vec<_>>(),
            "over_budget": self
                .parts
                .iter()
                .filter(|part| part.over_budget)
                .map(|part| part.part.as_str())
                .collect::<Vec<_>>(),
        })
    }
}

/// Run the full preparation stage for one compile.
///
/// `model_ref` is the model the caller resolved for this call (a capability agent's or a
/// release's model); `None` means no compaction model is known and an over-budget part is left to
/// the renderer's measured refusal with the skip recorded.
pub(crate) async fn prepare(
    pool: &PgPool,
    tenant: TenantId,
    record: &store::prompt::PromptRecord,
    reference: &str,
    model_ref: Option<&str>,
    facts: PromptFacts,
) -> Result<PreparedRun, PromptError> {
    let policy = record.prepare.clone();
    let initial = prepare_facts(&record.definition, &facts, &policy);
    let mut facts = initial.facts;
    let mut decisions = initial.decisions;
    let mut parts = initial.parts;
    let mut over_budget = initial.over_budget;

    let mut laya_answer: Option<String> = None;
    if policy.mode == PrepareMode::Auto && policy.laya && !parts.is_empty() {
        let outcome = laya_decide(pool, tenant, reference, record, &facts, &parts).await;
        match outcome {
            LayaOutcome::Skipped(reason) => {
                for part in &parts {
                    decisions.push(PrepareDecision {
                        part: part.part,
                        step: "laya".to_owned(),
                        decision: "skipped".to_owned(),
                        reason_code: Some(reason.clone()),
                        before_chars: part.after_chars,
                        after_chars: part.after_chars,
                        pruned_count: 0,
                        kept_ids: Vec::new(),
                        dropped_ids: Vec::new(),
                    });
                }
            }
            LayaOutcome::Decided {
                decision_id,
                answer,
            } => {
                let normalized = normalize_laya_answer(&answer);
                for part in &parts {
                    decisions.push(PrepareDecision {
                        part: part.part,
                        step: "laya".to_owned(),
                        decision: normalized.clone(),
                        reason_code: Some(format!("laya_decision:{decision_id}")),
                        before_chars: part.after_chars,
                        after_chars: part.after_chars,
                        pruned_count: 0,
                        kept_ids: Vec::new(),
                        dropped_ids: Vec::new(),
                    });
                }
                if normalized == "refuse" {
                    return Err(PromptError::PrepareRefused {
                        reference: reference.to_owned(),
                        reason: format!("laya decision {decision_id} refused the prepared prompt"),
                    });
                }
                laya_answer = Some(normalized);
            }
        }
    }

    if laya_answer.as_deref() == Some("prune") {
        // laya asked for a tighter deterministic prune: cap each part at three quarters of its
        // current rendered size (never widening an already tighter explicit cap).
        let mut tighter = policy.clone();
        for (part, chars) in part_chars(&record.definition, &facts) {
            if chars == 0 {
                continue;
            }
            let cap = (chars.saturating_mul(3) / 4).max(1);
            let slot = match part {
                PromptPart::Knowledge => &mut tighter.knowledge_budget_chars,
                PromptPart::Procedure => &mut tighter.procedure_budget_chars,
                PromptPart::Context => &mut tighter.context_budget_chars,
            };
            *slot = Some(match *slot {
                Some(existing) => existing.min(cap),
                None => cap,
            });
        }
        let tightened = prepare_facts(&record.definition, &facts, &tighter);
        facts = tightened.facts;
        parts = tightened.parts;
        over_budget = tightened.over_budget;
        decisions.extend(tightened.decisions);
    }

    let mut budget_left = if policy.mode == PrepareMode::Auto {
        policy.max_compactions
    } else {
        0
    };
    let mut attempted: Vec<PromptPart> = Vec::new();
    loop {
        let total_after: u32 = parts.iter().map(|part| part.after_chars).sum();
        let whole_over = record
            .definition
            .budget_chars
            .is_some_and(|budget| total_after > budget);
        let candidates: Vec<PromptPart> = parts
            .iter()
            .filter(|part| {
                part.over_budget || whole_over || laya_answer.as_deref() == Some("compact")
            })
            .filter(|part| !attempted.contains(&part.part))
            .map(|part| part.part)
            .filter(|part| !compaction_items(&facts, *part).is_empty())
            .collect();
        let Some(part) = candidates.first().copied() else {
            break;
        };
        if budget_left == 0 {
            break;
        }
        attempted.push(part);
        let before = parts
            .iter()
            .find(|budget| budget.part == part)
            .map(|budget| budget.after_chars)
            .unwrap_or(0);
        let part_cap = parts
            .iter()
            .find(|budget| budget.part == part)
            .and_then(|budget| budget.budget_chars);
        let items = compaction_items(&facts, part);
        if !policy.compact {
            decisions.push(skip_decision(
                part,
                before,
                "skipped",
                "compaction_disabled",
            ));
            continue;
        }
        let Some(model) = model_ref.filter(|model| !model.trim().is_empty()) else {
            decisions.push(skip_decision(part, before, "skipped", "no_model_ref"));
            continue;
        };
        budget_left = budget_left.saturating_sub(1);
        match compact_part(pool, tenant, reference, model, part, part_cap, &items).await {
            CompactionResult::Skipped(reason) => {
                decisions.push(skip_decision(part, before, "skipped", &reason));
            }
            CompactionResult::Updated {
                updates,
                input_chars,
            } => {
                let output_chars: usize =
                    updates.iter().map(|(_, text)| text.chars().count()).sum();
                if output_chars >= input_chars {
                    decisions.push(skip_decision(
                        part,
                        before,
                        "refused",
                        "compaction_not_smaller",
                    ));
                    continue;
                }
                let kept_ids: Vec<String> = updates.iter().map(|(id, _)| id.clone()).collect();
                let dropped_ids: Vec<String> = items
                    .iter()
                    .filter(|item| !kept_ids.contains(&item.id))
                    .map(|item| item.id.clone())
                    .collect();
                let pruned_count = u32::try_from(dropped_ids.len()).unwrap_or(u32::MAX);
                let updated = apply_compaction_keep(&facts, part, &updates, &kept_ids);
                facts = updated;
                let chars = part_chars(&record.definition, &facts);
                for budget in &mut parts {
                    if let Some((_, after_chars)) = chars.iter().find(|(p, _)| *p == budget.part) {
                        budget.after_chars = *after_chars;
                        budget.over_budget = budget
                            .budget_chars
                            .is_some_and(|limit| *after_chars > limit);
                    }
                    if budget.part == part {
                        budget.compacted = true;
                    }
                }
                over_budget = parts
                    .iter()
                    .filter(|budget| budget.over_budget)
                    .map(|budget| budget.part)
                    .collect();
                let after = parts
                    .iter()
                    .find(|budget| budget.part == part)
                    .map(|budget| budget.after_chars)
                    .unwrap_or(before);
                decisions.push(PrepareDecision {
                    part,
                    step: "compact".to_owned(),
                    decision: "compacted".to_owned(),
                    reason_code: Some("agent_compaction".to_owned()),
                    before_chars: before,
                    after_chars: after,
                    pruned_count,
                    kept_ids,
                    dropped_ids,
                });
            }
        }
    }

    // A part that needed compaction but never got it is recorded rather than hidden.
    for part in &over_budget {
        if !attempted.contains(part) {
            let chars = parts
                .iter()
                .find(|budget| budget.part == *part)
                .map(|budget| budget.after_chars)
                .unwrap_or(0);
            decisions.push(skip_decision(*part, chars, "over_budget", "over_budget"));
        }
    }

    // An explicitly authored per-part ceiling is a readiness refusal once deterministic pruning
    // and compaction have both had their turn; a derived share of the whole-prompt ceiling is
    // only a pruning target and the renderer's whole-prompt ceiling remains the refusal.
    for part in &over_budget {
        let explicit = match part {
            PromptPart::Knowledge => policy.knowledge_budget_chars,
            PromptPart::Procedure => policy.procedure_budget_chars,
            PromptPart::Context => policy.context_budget_chars,
        };
        let Some(limit) = explicit else {
            continue;
        };
        let measured = parts
            .iter()
            .find(|budget| budget.part == *part)
            .map(|budget| budget.after_chars)
            .unwrap_or(0);
        if measured > limit {
            let section = record
                .definition
                .sections
                .iter()
                .find(|section| section.source.part() == *part)
                .map(|section| section.source);
            return Err(PromptError::BudgetExceeded {
                reference: reference.to_owned(),
                section,
                measured,
                limit,
            });
        }
    }

    Ok(PreparedRun {
        facts,
        parts,
        decisions,
    })
}

fn skip_decision(part: PromptPart, chars: u32, decision: &str, reason: &str) -> PrepareDecision {
    PrepareDecision {
        part,
        step: "compact".to_owned(),
        decision: decision.to_owned(),
        reason_code: Some(reason.to_owned()),
        before_chars: chars,
        after_chars: chars,
        pruned_count: 0,
        kept_ids: Vec::new(),
        dropped_ids: Vec::new(),
    }
}

/// Normalise a laya answer (or score outcome) to one of the four preparation choices.
fn normalize_laya_answer(answer: &str) -> String {
    match answer.trim() {
        "sufficient" | "accepted" => "sufficient".to_owned(),
        "prune" => "prune".to_owned(),
        "compact" => "compact".to_owned(),
        "refuse" | "refused" => "refuse".to_owned(),
        other => {
            // A score question answers a number: an accepted score means sufficient, a rejected
            // one asks for compaction so the parts are made smaller before a refusal is spent.
            if other == "1" || other == "1.0" {
                "sufficient".to_owned()
            } else {
                "compact".to_owned()
            }
        }
    }
}

enum LayaOutcome {
    Skipped(String),
    Decided { decision_id: String, answer: String },
}

async fn laya_decide(
    pool: &PgPool,
    tenant: TenantId,
    reference: &str,
    record: &store::prompt::PromptRecord,
    facts: &PromptFacts,
    parts: &[PartBudget],
) -> LayaOutcome {
    // Only a tenant that authored a `prompt_prepare` decision policy gets a laya call; reading
    // the policy first keeps every other compile free of an audit row and a network hop.
    let has_policy = match store::begin_scoped(pool, tenant).await {
        Ok(mut tx) => matches!(
            store::ladder::effective_policy_tx(&mut *tx, tenant, PROMPT_PREPARE_KIND, None).await,
            Ok(Some(_))
        ),
        Err(_) => false,
    };
    if !has_policy {
        return LayaOutcome::Skipped("laya_no_policy".to_owned());
    }
    let case_facts = json!({
        "prompt_ref": reference,
        "recipe": {"key": record.definition.key, "version": record.definition.version},
        "parts": parts.iter().map(PartBudget::to_json).collect::<Vec<_>>(),
        "knowledge_hits": facts.knowledge.hits.len(),
        "memory_rows": facts.memory.len(),
        "prior_steps": facts.prior_steps.len(),
    });
    let prepare_input = json!({
        "kind": PROMPT_PREPARE_KIND,
        "question": PROMPT_PREPARE_QUESTION,
        "input": case_facts,
    });
    let prepared = invoke(
        pool,
        registry(),
        tenant,
        service_request("ladder.prepare", prepare_input, None, "prompt_prepare"),
    )
    .await;
    let (wire, request_hash) = match prepared {
        Ok(outcome) if (200..300).contains(&outcome.status) => {
            let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
            let request = output.get("request").cloned();
            let hash = output
                .get("request_hash")
                .and_then(Value::as_str)
                .map(str::to_owned);
            match (request, hash) {
                (Some(request), Some(hash)) => (request, hash),
                _ => return LayaOutcome::Skipped("laya_prepare_unreadable".to_owned()),
            }
        }
        Ok(outcome) => {
            let reason = match outcome.status {
                404 => "laya_no_policy",
                409 | 422 => "laya_policy_incomplete",
                _ => "laya_unavailable",
            };
            return LayaOutcome::Skipped(reason.to_owned());
        }
        Err(error) => {
            let reason = match error.status {
                404 | 409 | 422 => "laya_no_policy",
                _ => "laya_unavailable",
            };
            return LayaOutcome::Skipped(reason.to_owned());
        }
    };
    let key = format!("prompt_prepare:{request_hash}");
    let classified = invoke(
        pool,
        registry(),
        tenant,
        service_request("laya.classify", wire, Some(key.clone()), "prompt_prepare"),
    )
    .await;
    match classified {
        Ok(outcome) if (200..300).contains(&outcome.status) => {}
        _ => return LayaOutcome::Skipped("laya_unavailable".to_owned()),
    }
    let evaluate_input = json!({
        "kind": PROMPT_PREPARE_KIND,
        "question": PROMPT_PREPARE_QUESTION,
        "input": case_facts,
        "laya_key": key,
    });
    let evaluated = invoke(
        pool,
        registry(),
        tenant,
        service_request("ladder.evaluate", evaluate_input, None, "prompt_prepare"),
    )
    .await;
    match evaluated {
        Ok(outcome) if (200..300).contains(&outcome.status) => {
            let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
            let decision_id = output
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_owned();
            let outcome_name = output.get("outcome").and_then(Value::as_str).unwrap_or("");
            let answer = output
                .get("answer")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or_else(|| match outcome_name {
                    "accepted" => Some("sufficient".to_owned()),
                    "refused" => Some("compact".to_owned()),
                    _ => None,
                });
            match answer {
                Some(answer) => LayaOutcome::Decided {
                    decision_id,
                    answer,
                },
                None => LayaOutcome::Skipped("laya_unreadable".to_owned()),
            }
        }
        _ => LayaOutcome::Skipped("laya_unavailable".to_owned()),
    }
}

enum CompactionResult {
    Skipped(String),
    Updated {
        updates: Vec<(String, String)>,
        input_chars: usize,
    },
}

async fn compact_part(
    pool: &PgPool,
    tenant: TenantId,
    reference: &str,
    model_ref: &str,
    part: PromptPart,
    budget_chars: Option<u32>,
    items: &[conveyor_domain::prompt::CompactionItem],
) -> CompactionResult {
    // Compile the built-in compaction recipe through the catalogue and the one renderer.
    let compiled = match compaction_prompt(pool, tenant).await {
        Ok(compiled) => compiled,
        Err(_) => return CompactionResult::Skipped("compaction_prompt_unavailable".to_owned()),
    };
    let input_chars: usize = items.iter().map(|item| item.text.chars().count()).sum();
    let user = json!({
        "part": part.as_str(),
        "budget_chars": budget_chars,
        "items": items.iter().map(|item| json!({"id": item.id, "text": item.text})).collect::<Vec<_>>(),
    });
    // The model sees the system recipe plus the tenant part as a user message; the prompt hash
    // pins the whole messages payload actually sent, not only the static recipe text.
    let messages = json!([
        {"role": "system", "content": compiled.text},
        {"role": "user", "content": user.to_string()},
    ]);
    let prompt_sha256 = crate::spec::sha256_hex(messages.to_string().as_bytes());
    let usage = Some(UsageContext {
        caller_kind: CallerKind::Other,
        run_id: None,
        run_step_id: None,
        conversation_turn_id: None,
        eval_run_id: None,
        prompt_ref: Some(PROMPT_COMPACT_REF.to_owned()),
        prompt_version: Some(compiled.version.clone()),
        prompt_sha256: Some(prompt_sha256),
        call_role: Some("compaction".to_owned()),
        correlation_id: Some(format!("prompt_prepare:{reference}")),
        benchmark_case_id: None,
    });
    let request = InvokeRequest {
        credential_alias: None,
        action: "completions.create".to_owned(),
        input: json!({
            "model": model_ref,
            "messages": messages,
            "max_tokens": 4_000,
            "response_format": {"type": "json_object"},
        }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: Uuid::nil(),
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("prompt_prepare:compact:{}", part.as_str())),
        trace_id: None,
        depth: 1,
        app_key: "conveyor".to_owned(),
        usage,
    };
    let outcome = match invoke(pool, registry(), tenant, request).await {
        Ok(outcome) if (200..300).contains(&outcome.status) => outcome,
        Ok(_) => return CompactionResult::Skipped("compaction_refused".to_owned()),
        Err(_) => return CompactionResult::Skipped("compaction_unavailable".to_owned()),
    };
    let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
    let content = output
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str);
    let Some(content) = content else {
        return CompactionResult::Skipped("compaction_unreadable".to_owned());
    };
    let document: Value = match serde_json::from_str(content) {
        Ok(value) => value,
        Err(_) => return CompactionResult::Skipped("compaction_not_json".to_owned()),
    };
    let Some(rows) = document.get("items").and_then(Value::as_array) else {
        return CompactionResult::Skipped("compaction_no_items".to_owned());
    };
    let offered: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
    let mut updates: Vec<(String, String)> = Vec::new();
    for row in rows {
        let Some(id) = row.get("id").and_then(Value::as_str) else {
            return CompactionResult::Skipped("compaction_bad_item".to_owned());
        };
        let Some(text) = row.get("text").and_then(Value::as_str) else {
            return CompactionResult::Skipped("compaction_bad_item".to_owned());
        };
        if !offered.contains(&id) || text.trim().is_empty() {
            return CompactionResult::Skipped("compaction_bad_item".to_owned());
        }
        let original_chars = items
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.text.chars().count())
            .unwrap_or(0);
        if text.trim().chars().count() > original_chars {
            return CompactionResult::Skipped("compaction_item_grew".to_owned());
        }
        if updates.iter().any(|(existing, _)| existing == id) {
            return CompactionResult::Skipped("compaction_duplicate_id".to_owned());
        }
        updates.push((id.to_owned(), text.trim().to_owned()));
    }
    if updates.is_empty() {
        return CompactionResult::Skipped("compaction_empty".to_owned());
    }
    CompactionResult::Updated {
        updates,
        input_chars,
    }
}

/// Compile the built-in compaction prompt: resolve the active `prompt_compact@1` row and render
/// it through the same domain renderer (a system-only recipe needs no run facts).
async fn compaction_prompt(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<conveyor_domain::prompt::CompiledPrompt, PromptError> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    let record = store::prompt::get_prompt_tx(&mut *tx, tenant, "prompt_compact", 1)
        .await?
        .ok_or_else(|| PromptError::Unresolved(PROMPT_COMPACT_REF.to_owned()))?;
    tx.commit()
        .await
        .map_err(store::prompt::PromptStoreError::Db)?;
    if record.status != "active" {
        return Err(PromptError::Retired {
            reference: PROMPT_COMPACT_REF.to_owned(),
            status: record.status.clone(),
        });
    }
    conveyor_domain::prompt::compile(&record.definition, &PromptFacts::default())
        .map_err(|_| PromptError::Empty(PROMPT_COMPACT_REF.to_owned()))
}

fn service_request(
    action: &str,
    input: Value,
    idempotency_key: Option<String>,
    request_id: &str,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key,
        approval_id: None,
        actor_id: Uuid::nil(),
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(request_id.to_owned()),
        trace_id: None,
        depth: 1,
        app_key: "conveyor".to_owned(),
        usage: None,
    }
}
