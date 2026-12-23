#![forbid(unsafe_code)]
//! WP-M5B-M4 — campaign-performance governed documents (M5B.3) and the `produce.qc` findings
//! read model reachable from the campaign record (M5B.1).
//!
//! * `campaign.performance_generate` composes a governed performance document from the
//!   campaign's append-only `campaign_diagnostic` rows whose measured window lies inside the
//!   requested period. The input carries only the campaign and the period: no metric, summary
//!   or caller figure exists, so no number can be invented. The document names its data
//!   sources and the window, every figure carries its source, and an absent source is
//!   recorded `unmeasured` with its reason — never estimated. The Markdown body is stored as
//!   a `document` (kind `document`, governed `meta.kind = 'campaign_performance_report'`)
//!   through the existing document store, and an append-only `campaign_performance_report`
//!   row records the same payload and links the stored document.
//! * `campaign.performance_report_get` and `campaign.performance_report_list` read the
//!   append-only report rows back in the caller's tenant.
//! * `campaign.qc_findings_get` makes `produce.qc` verdicts and findings reachable from the
//!   campaign record. `produce.qc` records its verdict, findings and judged evidence on the
//!   procedure run's `run_step.output`; the read model joins the campaign's project anchor
//!   (`campaign.project_id = run.project_id`) to those `produce.qc` steps, reports the linkage
//!   basis honestly and marks the source `unmeasured` when the campaign has no project anchor
//!   or no `produce.qc` step exists. A direct invocation outside a procedure run persists
//!   its verdict, findings, evidence and deck evidence in the append-only `produce_qc_result`
//!   table (migration 0279), and the read model returns those rows beside the run steps with
//!   the same honest shape and a per-row source.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::documents::{DOCUMENT_CREATED, document_error, emit_document_event};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

/// The governed `document.meta.kind` of a campaign-performance report document.
pub const PERFORMANCE_REPORT_DOCUMENT_KIND: &str = "campaign_performance_report";

/// The bounded number of `campaign_diagnostic` rows composed into one report.
const MAX_DIAGNOSTICS: i64 = 200;
/// The bounded number of `produce.qc` run steps returned by the QC findings read.
const MAX_QC_STEPS: i64 = 200;

/// The fixed figure vocabulary, each with the underlying table and basis the diagnostic row
/// measured it from. The figure order is deterministic.
const PERFORMANCE_FIGURES: [(&str, &str, &str, &str); 7] = [
    (
        "leads_count",
        "count",
        "lead",
        "campaign leads created in the diagnostic window",
    ),
    (
        "consented_count",
        "count",
        "lead",
        "campaign leads in the diagnostic window with consent_to_contact true",
    ),
    (
        "qualified_count",
        "count",
        "lead_qualification",
        "campaign leads whose latest qualification band is qualified",
    ),
    (
        "handovers_count",
        "count",
        "lead_handover",
        "handover records for campaign leads in the diagnostic window",
    ),
    (
        "conversions",
        "count",
        "sales_transition",
        "distinct campaign lead cards with a sales transition in the diagnostic window",
    ),
    (
        "inference_calls",
        "count",
        "inference_call",
        "inference calls attributed to the diagnostic's analyse invocation",
    ),
    (
        "cost_usd",
        "usd",
        "commercial_price",
        "priced USD cost of those inference calls, derived at read time",
    ),
];

/// The linkage basis the QC findings read uses, stated in every response.
const QC_LINKAGE_BASIS: &str =
    "campaign.project_id = run.project_id; run_step.action = 'produce.qc'; output on run_step";

/// `campaign.performance_generate` input: one campaign and the requested half-open window.
///
/// There is no caller-supplied metric, count, cost, source or summary field; the schema is
/// closed so an unknown field (including an invented figure) is refused.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignPerformanceGenerateIn {
    /// The campaign whose append-only diagnostics are composed.
    pub campaign_id: Uuid,
    /// Start of the requested window (inclusive, UTC).
    pub period_start: DateTime<Utc>,
    /// End of the requested window (inclusive upper bound for a contained diagnostic window).
    pub period_end: DateTime<Utc>,
}

/// One generated performance report as `campaign.performance_generate` and its read actions
/// return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignPerformanceReportOut {
    /// The append-only report row id.
    pub id: String,
    /// The campaign measured.
    pub campaign_id: String,
    /// The stored governed document carrying the report body and metadata.
    pub document_id: String,
    /// Start of the requested window.
    pub period_start: DateTime<Utc>,
    /// End of the requested window.
    pub period_end: DateTime<Utc>,
    /// `measured` when at least one figure carries a measured source, else `unmeasured`.
    pub status: String,
    /// Diagnostics in the window used as sources.
    pub diagnostic_count: i64,
    /// Figures carrying a measured source.
    pub measured_count: i64,
    /// Figures recorded as unmeasured.
    pub unmeasured_count: i64,
    /// Every figure with its status and source (or unmeasured reason).
    pub figures: Value,
    /// The named data sources and their status.
    pub sources: Value,
    /// The unmeasured sources and figures with their reasons.
    pub unmeasured: Value,
    /// Deterministic summary derived from the recorded facts.
    pub summary: String,
    /// The immutable measured payload stored on the report row and document meta.
    pub payload: Value,
    /// The recording user, when known.
    pub created_by: Option<String>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// `campaign.performance_report_get` input: one report of one campaign.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignPerformanceReportGetIn {
    /// The campaign the report belongs to.
    pub campaign_id: Uuid,
    /// The report row id.
    pub report_id: Uuid,
}

/// `campaign.performance_report_list` input: one page of a campaign's reports.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignPerformanceReportListIn {
    /// The campaign whose reports are listed.
    pub campaign_id: Uuid,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `campaign.qc_findings_get` input: one campaign whose recorded QC results are read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignQcFindingsGetIn {
    /// The campaign whose project runs are searched for `produce.qc` steps.
    pub campaign_id: Uuid,
}

/// One `produce.qc` step's recorded verdict, findings and evidence.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignQcFindingStepOut {
    /// The run carrying the QC step.
    pub run_id: String,
    /// The step row id.
    pub run_step_id: String,
    /// The run status.
    pub run_status: String,
    /// The card the run executes, when card-scoped.
    pub card_id: Option<String>,
    /// The step's 1-based position.
    pub position: i32,
    /// The step attempt number.
    pub attempt: i32,
    /// The step status (`succeeded`, `failed`, …).
    pub step_status: String,
    /// The verdict recorded on the step output (`pass` or `fail`), when present.
    pub verdict: Option<String>,
    /// The findings recorded on the step output.
    pub findings: Value,
    /// The judged evidence recorded on the step output.
    pub evidence: Value,
    /// The step failure message, when the step failed.
    pub error: Option<String>,
    /// When the run was created.
    pub run_created_at: DateTime<Utc>,
    /// When the step finished, when recorded.
    pub step_finished_at: Option<DateTime<Utc>>,
    /// The per-step source of the verdict and findings.
    pub source: Value,
}

/// One direct `produce.qc` invocation result (outside a procedure run) recorded in the
/// append-only `produce_qc_result` table, tenant-scoped and project-anchored.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignQcDirectResultOut {
    /// The append-only result row id.
    pub result_id: String,
    /// The project anchor the caller named.
    pub project_id: Option<String>,
    /// The request id recorded for the invocation, when present.
    pub request_id: Option<String>,
    /// The acting user, when recorded.
    pub actor_id: Option<String>,
    /// The verdict (`pass` or `fail`).
    pub verdict: String,
    /// The findings returned to the caller.
    pub findings: Value,
    /// The judged media evidence returned to the caller.
    pub evidence: Value,
    /// The judged deck evidence returned to the caller.
    pub decks: Value,
    /// When the direct result was recorded.
    pub created_at: DateTime<Utc>,
    /// The source of the verdict and findings.
    pub source: Value,
}

/// One source the QC findings read could not measure, with its explicit reason.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignQcUnmeasuredOut {
    /// The source name.
    pub source: String,
    /// Why the source is unmeasured.
    pub reason: String,
}

/// `campaign.qc_findings_get` output: the recorded `produce.qc` results reachable from a
/// campaign, with the linkage basis and every unmeasured source stated.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignQcFindingsOut {
    /// The campaign read.
    pub campaign_id: String,
    /// The campaign's project anchor, when present.
    pub project_id: Option<String>,
    /// The linkage basis used to reach the run steps.
    pub linkage_basis: String,
    /// `measured` when at least one `produce.qc` step is found; otherwise `unmeasured`.
    pub status: String,
    /// Why the source is unmeasured, when it is.
    pub reason: Option<String>,
    /// The recorded `produce.qc` steps, newest run first.
    pub steps: Vec<CampaignQcFindingStepOut>,
    /// How many steps this response carries.
    pub step_count: i64,
    /// The recorded direct `produce.qc` invocation results for the project anchor, newest first.
    pub direct_results: Vec<CampaignQcDirectResultOut>,
    /// How many direct results this response carries.
    pub direct_result_count: i64,
    /// Whether more matching direct results exist beyond the bound.
    pub direct_truncated: bool,
    /// Whether more matching steps exist beyond the bound.
    pub truncated: bool,
    /// The unmeasured source entries and their reasons.
    pub unmeasured: Vec<CampaignQcUnmeasuredOut>,
}

/// `campaign.performance_generate` — compose and store the governed performance document.
///
/// The figures are read from the tenant's append-only `campaign_diagnostic` rows inside the
/// requested window; an absent source is recorded `unmeasured`, never estimated. The report
/// document is stored through `create_document_tx` and registered in the append-only
/// `campaign_performance_report` table in the same transaction.
#[crate::action(
    name = "campaign.performance_generate",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_performance_generate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignPerformanceGenerateIn,
) -> Result<HandlerOutput<CampaignPerformanceReportOut>, ActionError> {
    let action = ctx.action;
    let campaign = store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    if input.period_end < input.period_start {
        return Err(invalid(
            "period_end",
            "performance_period_invalid",
            "period_end must not precede period_start",
        ));
    }
    let mut diagnostics = store::campaign_performance::list_campaign_diagnostics_in_window_tx(
        &mut *tx,
        ctx.tenant,
        campaign.id,
        input.period_start,
        input.period_end,
        MAX_DIAGNOSTICS + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let truncated = diagnostics.len() as i64 > MAX_DIAGNOSTICS;
    if truncated {
        diagnostics.truncate(MAX_DIAGNOSTICS as usize);
    }
    let latest = diagnostics.first();

    let mut figures = Vec::with_capacity(PERFORMANCE_FIGURES.len());
    let mut unmeasured = Vec::new();
    let mut measured_count: i64 = 0;
    let mut unmeasured_count: i64 = 0;
    for (name, unit, measured_table, basis) in PERFORMANCE_FIGURES {
        match latest {
            Some(diagnostic) => {
                measured_count += 1;
                figures.push(json!({
                    "name": name,
                    "status": "measured",
                    "value": diagnostic_metric(diagnostic, name),
                    "unit": unit,
                    "source": {
                        "table": "campaign_diagnostic",
                        "column": name,
                        "diagnostic_id": diagnostic.id.to_string(),
                        "measured_table": measured_table,
                        "measured_basis": basis,
                        "action": diagnostic.action,
                        "analyse_action_invocation_id": diagnostic
                            .analyse_action_invocation_id
                            .map(|id| id.to_string()),
                        "input_hash": diagnostic.input_hash,
                        "measured_window": {
                            "start": diagnostic.period_start,
                            "end": diagnostic.period_end,
                        },
                        "recorded_at": diagnostic.created_at,
                    },
                }));
            }
            None => {
                unmeasured_count += 1;
                let reason = "no campaign_diagnostic row inside the requested window";
                let figure = json!({
                    "name": name,
                    "status": "unmeasured",
                    "value": Value::Null,
                    "unit": unit,
                    "reason": reason,
                    "source": {
                        "table": "campaign_diagnostic",
                        "column": name,
                        "measured_table": measured_table,
                        "measured_basis": basis,
                    },
                });
                unmeasured.push(json!({
                    "kind": "figure",
                    "source": name,
                    "reason": reason,
                }));
                figures.push(figure);
            }
        }
    }

    let diagnostic_ids: Vec<String> = diagnostics
        .iter()
        .map(|diagnostic| diagnostic.id.to_string())
        .collect();
    let diagnostics_json: Vec<Value> = diagnostics
        .iter()
        .map(|diagnostic| {
            json!({
                "id": diagnostic.id.to_string(),
                "action": diagnostic.action,
                "analyse_action_invocation_id": diagnostic
                    .analyse_action_invocation_id
                    .map(|id| id.to_string()),
                "input_hash": diagnostic.input_hash,
                "outcome": diagnostic.outcome,
                "period_start": diagnostic.period_start,
                "period_end": diagnostic.period_end,
                "leads_count": diagnostic.leads_count,
                "consented_count": diagnostic.consented_count,
                "qualified_count": diagnostic.qualified_count,
                "handovers_count": diagnostic.handovers_count,
                "conversions": diagnostic.conversions,
                "inference_calls": diagnostic.inference_calls,
                "cost_usd": diagnostic.cost_usd,
                "created_at": diagnostic.created_at,
            })
        })
        .collect();

    let window_reason = "no campaign_diagnostic row inside the requested window";
    let mut sources = Vec::new();
    if diagnostics.is_empty() {
        sources.push(json!({
            "source": "campaign_diagnostic",
            "table": "campaign_diagnostic",
            "status": "unmeasured",
            "detail": window_reason,
        }));
        unmeasured.push(json!({
            "kind": "source",
            "source": "campaign_diagnostic",
            "reason": window_reason,
        }));
    } else {
        sources.push(json!({
            "source": "campaign_diagnostic",
            "table": "campaign_diagnostic",
            "status": "measured",
            "detail": format!(
                "{} campaign_diagnostic row(s) inside the requested window: {}",
                diagnostics.len(),
                diagnostic_ids.join(", "),
            ),
        }));
    }
    match latest {
        None => {
            sources.push(json!({
                "source": "action_invocation",
                "table": "action_invocation",
                "status": "unmeasured",
                "detail": window_reason,
            }));
            unmeasured.push(json!({
                "kind": "source",
                "source": "action_invocation",
                "reason": window_reason,
            }));
        }
        Some(diagnostic) => match diagnostic.analyse_action_invocation_id {
            Some(invocation_id) => {
                sources.push(json!({
                    "source": "action_invocation",
                    "table": "action_invocation",
                    "status": "measured",
                    "detail": format!(
                        "diagnostic {} pinned to invocation {} ({}, input_hash {})",
                        diagnostic.id,
                        invocation_id,
                        diagnostic.action,
                        diagnostic.input_hash,
                    ),
                }));
            }
            None => {
                let reason = "the analyse invocation was detached from the diagnostic by \
                              retention; action and input_hash remain pinned on the diagnostic row";
                sources.push(json!({
                    "source": "action_invocation",
                    "table": "action_invocation",
                    "status": "unmeasured",
                    "detail": reason,
                }));
                unmeasured.push(json!({
                    "kind": "source",
                    "source": "action_invocation",
                    "reason": reason,
                }));
            }
        },
    }
    for (_, _, measured_table, _) in PERFORMANCE_FIGURES {
        if sources
            .iter()
            .any(|source| source.get("source").and_then(Value::as_str) == Some(measured_table))
        {
            continue;
        }
        match latest {
            Some(diagnostic) => sources.push(json!({
                "source": measured_table,
                "table": measured_table,
                "status": "measured",
                "detail": format!("measured via campaign_diagnostic {}", diagnostic.id),
            })),
            None => {
                sources.push(json!({
                    "source": measured_table,
                    "table": measured_table,
                    "status": "unmeasured",
                    "detail": window_reason,
                }));
                unmeasured.push(json!({
                    "kind": "source",
                    "source": measured_table,
                    "reason": window_reason,
                }));
            }
        }
    }
    let sources_value = Value::Array(sources);
    let figures_value = Value::Array(figures);
    let unmeasured_value = Value::Array(unmeasured);
    let diagnostics_value = Value::Array(diagnostics_json);

    let invocation_label = latest
        .and_then(|diagnostic| diagnostic.analyse_action_invocation_id)
        .map(|id| id.to_string())
        .unwrap_or_else(|| "detached".to_owned());
    let summary = match latest {
        Some(diagnostic) => format!(
            "campaign {}: {} diagnostic(s) in window [{}..{}); latest={} action={} invocation={} \
             input_hash={} leads_count={} consented_count={} qualified_count={} \
             handovers_count={} conversions={} inference_calls={} cost_usd={:.6}; \
             measured_figures={} unmeasured_figures={}",
            campaign.id,
            diagnostics.len(),
            input.period_start.to_rfc3339(),
            input.period_end.to_rfc3339(),
            diagnostic.id,
            diagnostic.action,
            invocation_label,
            diagnostic.input_hash,
            diagnostic.leads_count,
            diagnostic.consented_count,
            diagnostic.qualified_count,
            diagnostic.handovers_count,
            diagnostic.conversions,
            diagnostic.inference_calls,
            diagnostic.cost_usd,
            measured_count,
            unmeasured_count,
        ),
        None => format!(
            "campaign {}: unmeasured; no campaign_diagnostic row inside window [{}..{}); \
             measured_figures={} unmeasured_figures={}",
            campaign.id,
            input.period_start.to_rfc3339(),
            input.period_end.to_rfc3339(),
            measured_count,
            unmeasured_count,
        ),
    };
    let status = if measured_count > 0 {
        "measured"
    } else {
        "unmeasured"
    };

    let payload = json!({
        "kind": PERFORMANCE_REPORT_DOCUMENT_KIND,
        "version": 1,
        "campaign_id": campaign.id.to_string(),
        "campaign_name": campaign.name.clone(),
        "window": {
            "start": input.period_start,
            "end": input.period_end,
            "semantics": "half_open [period_start, period_end)",
            "selection": "diagnostic.period_start >= period_start AND diagnostic.period_end <= period_end",
        },
        "sources": sources_value,
        "figures": figures_value,
        "unmeasured": unmeasured_value,
        "diagnostics": diagnostics_value,
        "latest_diagnostic_id": latest.map(|diagnostic| diagnostic.id.to_string()),
        "diagnostics_truncated": truncated,
        "status": status,
        "measured_count": measured_count,
        "unmeasured_count": unmeasured_count,
        "summary": summary,
        "no_estimation": true,
        "generated_by_action": "campaign.performance_generate",
    });
    let body = render_performance_body(&campaign.name, &payload);
    let content_hash = sha256_hex(&body);
    let document_id = Uuid::now_v7();
    let actor = recorded_actor(ctx.actor_id);
    let title = format!(
        "Campaign performance - {} ({} - {})",
        campaign.name,
        input.period_start.to_rfc3339(),
        input.period_end.to_rfc3339(),
    );
    let document = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &store::document::NewDocument {
            id: document_id,
            project_id: campaign.project_id,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title,
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(content_hash),
            body: Some(body),
            external_ref: None,
            meta: payload.clone(),
            publishable: false,
            category: None,
            unit: None,
            created_by: actor,
            updated_by: actor,
        },
    )
    .await
    .map_err(|error| document_error(error, action))?;
    store::document::write_document_revision_tx(&mut *tx, ctx.tenant, &document, "created", actor)
        .await
        .map_err(|error| document_error(error, action))?;
    emit_document_event(
        &mut *tx,
        &ctx,
        DOCUMENT_CREATED,
        document_id,
        json!({
            "id": document_id,
            "version": document.version.get(),
            "text": true,
            "kind": PERFORMANCE_REPORT_DOCUMENT_KIND,
        }),
    )
    .await?;
    let record = store::campaign_performance::insert_campaign_performance_report_tx(
        &mut *tx,
        ctx.tenant,
        &store::campaign_performance::NewCampaignPerformanceReport {
            campaign_id: campaign.id,
            document_id,
            period_start: input.period_start,
            period_end: input.period_end,
            diagnostic_count: diagnostics.len() as i64,
            measured_count,
            unmeasured_count,
            payload: &payload,
            created_by: actor,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(performance_report_out(record)))
}

/// Read one performance report of one campaign in the caller's tenant.
#[crate::action(
    name = "campaign.performance_report_get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_performance_report_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignPerformanceReportGetIn,
) -> Result<HandlerOutput<CampaignPerformanceReportOut>, ActionError> {
    let action = ctx.action;
    if store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::resource_not_found("such campaign"));
    }
    let row = store::campaign_performance::get_campaign_performance_report_tx(
        &mut *tx,
        ctx.tenant,
        input.campaign_id,
        input.report_id,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| ActionError::resource_not_found("such campaign performance report"))?;
    Ok(HandlerOutput::ok(performance_report_out(row)))
}

/// One page of a campaign's performance reports in the caller's tenant, newest first.
#[crate::action(
    name = "campaign.performance_report_list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_performance_report_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignPerformanceReportListIn,
) -> Result<Page<CampaignPerformanceReportOut>, ActionError> {
    let action = ctx.action;
    if store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::resource_not_found("such campaign"));
    }
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows = store::campaign_performance::list_campaign_performance_reports_tx(
        &mut *tx,
        ctx.tenant,
        input.campaign_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(performance_report_out).collect(),
        next_cursor,
    })
}

/// Read the `produce.qc` verdicts and findings reachable from a campaign's project runs.
///
/// `produce.qc` records its verdict/findings on the procedure run's `run_step.output`, and a
/// direct invocation outside a procedure run writes the append-only `produce_qc_result` row
/// (migration 0279). The read joins the campaign's project anchor to both, states the linkage
/// basis, and records a source `unmeasured` when the campaign has no project anchor or that
/// source has no rows. Tenant-scoped; foreign campaigns are refused 404.
#[crate::action(
    name = "campaign.qc_findings_get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_qc_findings_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignQcFindingsGetIn,
) -> Result<HandlerOutput<CampaignQcFindingsOut>, ActionError> {
    let action = ctx.action;
    let campaign = store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    let mut unmeasured: Vec<CampaignQcUnmeasuredOut> = Vec::new();
    let Some(project_id) = campaign.project_id else {
        let reason =
            "campaign has no project anchor; no project runs can be linked to produce.qc steps";
        unmeasured.push(CampaignQcUnmeasuredOut {
            source: "run_step.output".to_owned(),
            reason: reason.to_owned(),
        });
        return Ok(HandlerOutput::ok(CampaignQcFindingsOut {
            campaign_id: campaign.id.to_string(),
            project_id: None,
            linkage_basis: QC_LINKAGE_BASIS.to_owned(),
            status: "unmeasured".to_owned(),
            reason: Some(reason.to_owned()),
            steps: Vec::new(),
            step_count: 0,
            direct_results: Vec::new(),
            direct_result_count: 0,
            direct_truncated: false,
            truncated: false,
            unmeasured,
        }));
    };
    let mut rows = store::qc_read::list_project_qc_steps_tx(
        &mut *tx,
        ctx.tenant,
        project_id,
        MAX_QC_STEPS + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let truncated = rows.len() as i64 > MAX_QC_STEPS;
    if truncated {
        rows.truncate(MAX_QC_STEPS as usize);
    }
    let mut direct = store::qc_read::list_direct_qc_results_tx(
        &mut *tx,
        ctx.tenant,
        Some(project_id),
        MAX_QC_STEPS + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let direct_truncated = direct.len() as i64 > MAX_QC_STEPS;
    if direct_truncated {
        direct.truncate(MAX_QC_STEPS as usize);
    }
    if rows.is_empty() {
        unmeasured.push(CampaignQcUnmeasuredOut {
            source: "run_step.output".to_owned(),
            reason:
                "no produce.qc run_step exists in the campaign project's runs; nothing to report"
                    .to_owned(),
        });
    }
    if direct.is_empty() {
        unmeasured.push(CampaignQcUnmeasuredOut {
            source: "produce_qc_result".to_owned(),
            reason: "no direct produce.qc result is recorded for the campaign project".to_owned(),
        });
    }
    let (status, reason) = if rows.is_empty() && direct.is_empty() {
        let reason =
            "no produce.qc run_step exists in the campaign project's runs; nothing to report";
        ("unmeasured".to_owned(), Some(reason.to_owned()))
    } else {
        ("measured".to_owned(), None)
    };
    let step_count = rows.len() as i64;
    let steps = rows
        .into_iter()
        .map(|row| CampaignQcFindingStepOut {
            source: json!({
                "table": "run_step",
                "column": "output",
                "run_step_id": row.run_step_id.to_string(),
                "run_id": row.run_id.to_string(),
                "action": "produce.qc",
            }),
            run_id: row.run_id.to_string(),
            run_step_id: row.run_step_id.to_string(),
            run_status: row.run_status,
            card_id: row.card_id.map(|id| id.to_string()),
            position: row.position,
            attempt: row.attempt,
            step_status: row.step_status,
            verdict: row.verdict,
            findings: row.findings,
            evidence: row.evidence,
            error: row.step_error,
            run_created_at: row.run_created_at,
            step_finished_at: row.step_finished_at,
        })
        .collect();
    let direct_result_count = direct.len() as i64;
    let direct_results = direct
        .into_iter()
        .map(|row| CampaignQcDirectResultOut {
            source: json!({
                "table": "produce_qc_result",
                "column": "verdict",
                "result_id": row.id.to_string(),
                "action": "produce.qc",
            }),
            result_id: row.id.to_string(),
            project_id: row.project_id.map(|id| id.to_string()),
            request_id: row.request_id,
            actor_id: row.actor_id.map(|id| id.to_string()),
            verdict: row.verdict,
            findings: row.findings,
            evidence: row.evidence,
            decks: row.decks,
            created_at: row.created_at,
        })
        .collect();
    Ok(HandlerOutput::ok(CampaignQcFindingsOut {
        campaign_id: campaign.id.to_string(),
        project_id: Some(project_id.to_string()),
        linkage_basis: QC_LINKAGE_BASIS.to_owned(),
        status,
        reason,
        steps,
        step_count,
        direct_results,
        direct_result_count,
        direct_truncated,
        truncated,
        unmeasured,
    }))
}

/// Map one stored report row to the action output.
fn performance_report_out(
    record: store::campaign_performance::CampaignPerformanceReportRecord,
) -> CampaignPerformanceReportOut {
    let figures = record
        .payload
        .get("figures")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let sources = record
        .payload
        .get("sources")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let unmeasured = record
        .payload
        .get("unmeasured")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let summary = record
        .payload
        .get("summary")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let status = record
        .payload
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("unmeasured")
        .to_owned();
    CampaignPerformanceReportOut {
        id: record.id.to_string(),
        campaign_id: record.campaign_id.to_string(),
        document_id: record.document_id.to_string(),
        period_start: record.period_start,
        period_end: record.period_end,
        status,
        diagnostic_count: record.diagnostic_count,
        measured_count: record.measured_count,
        unmeasured_count: record.unmeasured_count,
        figures,
        sources,
        unmeasured,
        summary,
        payload: record.payload,
        created_by: record.created_by.map(|id| id.to_string()),
        created_at: record.created_at,
    }
}

/// Read one measured figure from a diagnostic row.
fn diagnostic_metric(diagnostic: &store::campaign::CampaignDiagnosticRecord, name: &str) -> Value {
    match name {
        "leads_count" => json!(diagnostic.leads_count),
        "consented_count" => json!(diagnostic.consented_count),
        "qualified_count" => json!(diagnostic.qualified_count),
        "handovers_count" => json!(diagnostic.handovers_count),
        "conversions" => json!(diagnostic.conversions),
        "inference_calls" => json!(diagnostic.inference_calls),
        "cost_usd" => json!(diagnostic.cost_usd),
        _ => Value::Null,
    }
}

/// Render the deterministic Markdown body from the measured payload.
fn render_performance_body(campaign_name: &str, payload: &Value) -> String {
    let mut body = String::new();
    body.push_str(&format!("# Campaign performance - {campaign_name}\n\n"));
    let campaign_id = payload
        .get("campaign_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let window = payload.get("window").cloned().unwrap_or_else(|| json!({}));
    let status = payload
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("unmeasured");
    body.push_str(&format!("- Campaign: {campaign_id}\n"));
    body.push_str(&format!(
        "- Requested window: {} .. {} (UTC, half-open)\n",
        field_str(&window, "start"),
        field_str(&window, "end"),
    ));
    body.push_str(&format!(
        "- Selection: {}\n",
        field_str(&window, "selection")
    ));
    body.push_str(&format!("- Status: {status}\n"));
    body.push_str(&format!(
        "- Generated: {}\n",
        field_str(payload, "generated_by_action")
    ));
    body.push_str(
        "\nNo figure is estimated; an absent source is recorded as `unmeasured` with its \
         reason. Every figure carries the recorded `campaign_diagnostic` row it came from.\n\n",
    );
    body.push_str("## Data sources\n\n");
    body.push_str("| source | table | status | detail |\n|---|---|---|---|\n");
    for source in payload
        .get("sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        body.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            field_str(source, "source"),
            field_str(source, "table"),
            field_str(source, "status"),
            field_str(source, "detail"),
        ));
    }
    body.push_str("\n## Figures\n\n");
    body.push_str("| figure | value | unit | status | source |\n|---|---|---|---|---|\n");
    for figure in payload
        .get("figures")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let source = figure.get("source").cloned().unwrap_or_else(|| json!({}));
        let source_text = match figure.get("status").and_then(Value::as_str) {
            Some("measured") => format!(
                "{}:{} diagnostic={} measured_table={} action={} invocation={} input_hash={}",
                field_str(&source, "table"),
                field_str(&source, "column"),
                field_str(&source, "diagnostic_id"),
                field_str(&source, "measured_table"),
                field_str(&source, "action"),
                field_str(&source, "analyse_action_invocation_id"),
                field_str(&source, "input_hash"),
            ),
            _ => format!(
                "{}:{} measured_table={} reason={}",
                field_str(&source, "table"),
                field_str(&source, "column"),
                field_str(&source, "measured_table"),
                field_str(figure, "reason"),
            ),
        };
        let value = match figure.get("value") {
            Some(Value::Null) | None => "unmeasured".to_owned(),
            Some(value) => value.to_string(),
        };
        body.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            field_str(figure, "name"),
            value,
            field_str(figure, "unit"),
            field_str(figure, "status"),
            source_text,
        ));
    }
    body.push_str("\n## Diagnostics in window\n\n");
    let diagnostics = payload
        .get("diagnostics")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if diagnostics.is_empty() {
        body.push_str("No `campaign_diagnostic` row lies inside the requested window.\n");
    } else {
        body.push_str(
            "| diagnostic | window | action | invocation | input_hash |\n|---|---|---|---|---|\n",
        );
        for diagnostic in &diagnostics {
            body.push_str(&format!(
                "| {} | {} .. {} | {} | {} | {} |\n",
                field_str(diagnostic, "id"),
                field_str(diagnostic, "period_start"),
                field_str(diagnostic, "period_end"),
                field_str(diagnostic, "action"),
                field_str(diagnostic, "analyse_action_invocation_id"),
                field_str(diagnostic, "input_hash"),
            ));
        }
    }
    body.push_str("\n## Unmeasured\n\n");
    let unmeasured = payload
        .get("unmeasured")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if unmeasured.is_empty() {
        body.push_str("None.\n");
    } else {
        for entry in &unmeasured {
            body.push_str(&format!(
                "- {} {}: {}\n",
                field_str(entry, "kind"),
                field_str(entry, "source"),
                field_str(entry, "reason"),
            ));
        }
    }
    body.push_str("\n## Summary\n\n");
    body.push_str(&field_str(payload, "summary"));
    body.push('\n');
    body
}

fn field_str(value: &Value, key: &str) -> String {
    value
        .get(key)
        .map(|field| match field {
            Value::String(text) => text.clone(),
            Value::Null => "unmeasured".to_owned(),
            other => other.to_string(),
        })
        .unwrap_or_else(|| "unmeasured".to_owned())
}

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}
