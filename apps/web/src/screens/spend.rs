//! Spend — each programme's budget against the billing roll-up (#2377 U2).
//!
//! The budget is read from the programme (`programmes.list`'s `shared_config`, with the value
//! stream's `value_stream_budgets.list` guardrail as the fallback) and the money is the declared
//! `billing.rollup` action grouped by `project`, attributed to programmes through the tenant's
//! projects (`GET /api/projects`). An unavailable roll-up says so with its reason; it is never
//! drawn as a zero.

use std::collections::HashMap;

use chrono::{Duration, Utc};
use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, Tile, fmt_int};
use crate::screens::v2_data::{rows, text};
use crate::state::AppCtx;

#[derive(Clone, Debug)]
struct ProgrammeSpend {
    name: String,
    status: String,
    budget_usd: Option<f64>,
    budget_source: String,
    spent_usd: Option<f64>,
    remaining_usd: Option<f64>,
}

#[derive(Clone, Debug, Default)]
struct SpendData {
    programmes: Vec<ProgrammeSpend>,
    programmes_read: bool,
    rollup_available: bool,
    rollup_error: Option<String>,
    rollup_total: Option<f64>,
    unattributed_usd: Option<f64>,
}

fn fmt_money(value: Option<f64>) -> String {
    match value {
        Some(value) if value >= 0.01 => format!("${value:.2}"),
        Some(value) => format!("${value:.6}"),
        None => "—".to_owned(),
    }
}

fn shared_config_budget(shared_config: &Value) -> Option<f64> {
    let values = shared_config.get("values").unwrap_or(shared_config);
    for key in [
        "budget_usd",
        "budget",
        "cost_budget_usd",
        "spend_budget_usd",
        "monthly_budget_usd",
    ] {
        if let Some(value) = values.get(key) {
            if let Some(number) = value.as_f64() {
                return Some(number);
            }
            if let Some(raw) = value.as_str()
                && let Ok(number) = raw.trim().parse::<f64>()
            {
                return Some(number);
            }
        }
    }
    None
}

fn rollup_row_cost(row: &Value) -> Option<f64> {
    let value = row.get("cost_usd")?;
    value.as_f64().or_else(|| {
        value
            .as_str()
            .and_then(|raw| raw.trim().parse::<f64>().ok())
    })
}

fn rollup_row_project(row: &Value) -> Option<String> {
    let dimensions = row.get("dimensions").and_then(Value::as_object)?;
    for key in ["project", "project_id"] {
        if let Some(Value::String(project)) = dimensions.get(key) {
            return Some(project.clone());
        }
    }
    None
}

async fn load(ctx: AppCtx) -> Result<SpendData, ApiError> {
    let client = ctx.client();
    let mut data = SpendData::default();

    // Programmes carry the budget in shared_config and the value_stream_id that falls back to
    // the value-stream guardrail.
    let mut programmes = Vec::new();
    if ctx.has_action("programmes.list") {
        let output = client
            .invoke(
                "programmes.list",
                json!({ "limit": 200 }),
                InvokeOptions::default(),
            )
            .await?
            .output;
        programmes = rows(&output);
        data.programmes_read = true;
    }

    let mut budgets_by_stream: HashMap<String, f64> = HashMap::new();
    if ctx.has_action("value_stream_budgets.list") {
        if let Ok(invocation) = client
            .invoke(
                "value_stream_budgets.list",
                json!({}),
                InvokeOptions::default(),
            )
            .await
        {
            for budget in rows(&invocation.output) {
                let stream_id = budget
                    .get("value_stream_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                if let Some(cents) = budget.get("amount_cents").and_then(Value::as_i64) {
                    budgets_by_stream.insert(stream_id, cents as f64 / 100.0);
                }
            }
        }
    }

    // Map project id -> programme id through the literal project projection.
    let mut project_to_programme: HashMap<String, String> = HashMap::new();
    if let Ok(projects_value) = client.get("/api/projects?limit=200").await {
        for project in rows(&projects_value) {
            if let (Some(id), Some(programme_id)) = (
                project.get("id").and_then(Value::as_str),
                project.get("programme_id").and_then(Value::as_str),
            ) {
                project_to_programme.insert(id.to_owned(), programme_id.to_owned());
            }
        }
    }

    let mut spent_by_programme: HashMap<String, f64> = HashMap::new();
    let mut unattributed = 0.0_f64;
    if ctx.has_action("billing.rollup") {
        let today = Utc::now().date_naive();
        let since = today - Duration::days(30);
        match client
            .invoke(
                "billing.rollup",
                json!({
                    "since": since.to_string(),
                    "until": today.to_string(),
                    "group_by": ["project"],
                }),
                InvokeOptions::default(),
            )
            .await
        {
            Ok(invocation) => {
                data.rollup_available = true;
                data.rollup_total = invocation.output.get("total_usd").and_then(Value::as_f64);
                for rollup_row in invocation
                    .output
                    .get("rows")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default()
                {
                    let cost = rollup_row_cost(&rollup_row).unwrap_or(0.0);
                    let programme = rollup_row_project(&rollup_row)
                        .and_then(|project| project_to_programme.get(&project).cloned());
                    match programme {
                        Some(programme_id) => {
                            *spent_by_programme.entry(programme_id).or_insert(0.0) += cost;
                        }
                        None => unattributed += cost,
                    }
                }
                data.unattributed_usd = Some(unattributed);
            }
            Err(error) => {
                data.rollup_error = Some(error.to_string());
            }
        }
    } else {
        data.rollup_error = Some("billing.rollup is not in this role's manifest".to_owned());
    }

    for programme in programmes {
        let id = programme
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let name = text(&programme, "name");
        let status = text(&programme, "status");
        let value_stream_id = programme
            .get("value_stream_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let config_budget = programme
            .get("shared_config")
            .and_then(shared_config_budget);
        let (budget_usd, budget_source) = match config_budget {
            Some(value) => (Some(value), "programme shared_config".to_owned()),
            None => match budgets_by_stream.get(&value_stream_id).copied() {
                Some(value) => (Some(value), "value-stream budget".to_owned()),
                None => (None, "not set".to_owned()),
            },
        };
        let spent_usd = if data.rollup_available {
            Some(spent_by_programme.get(&id).copied().unwrap_or(0.0))
        } else {
            None
        };
        let remaining_usd = match (budget_usd, spent_usd) {
            (Some(budget), Some(spent)) => Some(budget - spent),
            _ => None,
        };
        data.programmes.push(ProgrammeSpend {
            name,
            status,
            budget_usd,
            budget_source,
            spent_usd,
            remaining_usd,
        });
    }
    Ok(data)
}

#[component]
pub fn SpendScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let retry = Callback::new(move |_| data.refetch());

    view! {
        <section class="screen" aria-labelledby="spend-title">
            <header class="screen-head">
                <div>
                    <h1 id="spend-title">"Spend"</h1>
                    <p class="muted">
                        "Budget per programme against the billing roll-up (last 30 days)."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading programme budgets…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(data)) => view! { <SpendBody data=data/> }.into_any(),
            }}
        </section>
    }
}

#[component]
fn SpendBody(data: SpendData) -> impl IntoView {
    let programmes_read = data.programmes_read;
    let rollup_available = data.rollup_available;
    let rollup_error = data.rollup_error;
    let rollup_total = data.rollup_total;
    let unattributed_usd = data.unattributed_usd;
    let programmes = data.programmes;
    let programme_count = programmes.len();
    let budgeted = programmes
        .iter()
        .filter(|programme| programme.budget_usd.is_some())
        .count();
    view! {
        <div class="grid-3">
            <Tile label="Programmes".to_owned() value=fmt_int(programme_count as i64) detail="with a scope".to_owned()/>
            <Tile label="Budgeted".to_owned() value=fmt_int(budgeted as i64) detail="budget set".to_owned()/>
            <Tile
                label="Billed (30 d)".to_owned()
                value=fmt_money(rollup_total)
                detail="billing.rollup total".to_owned()
            />
        </div>
        {rollup_error.map(|error| view! {
            <div class="callout warn" role="status" data-testid="spend-rollup-error">
                <p>{format!("billing.rollup is unavailable: {error}")}</p>
            </div>
        })}
        <section class="panel" data-testid="spend-programmes">
            <div class="ph">
                <span>"Budget per programme"</span>
                <span class="muted">
                    {if rollup_available {
                        "billing.rollup".to_owned()
                    } else {
                        "billing.rollup unavailable".to_owned()
                    }}
                </span>
            </div>
            {if !programmes_read {
                view! { <Empty message="programmes.list is not in this role's manifest.".to_owned()/> }.into_any()
            } else if programmes.is_empty() {
                view! { <Empty message="This tenant has no programme yet, so there is no programme budget to show.".to_owned()/> }.into_any()
            } else {
                view! {
                    <div style="overflow-x:auto">
                        <table class="table" data-testid="spend-table">
                            <thead>
                                <tr>
                                    <th>"Programme"</th>
                                    <th>"Status"</th>
                                    <th>"Budget"</th>
                                    <th>"Budget source"</th>
                                    <th>"Spent (30 d)"</th>
                                    <th>"Remaining"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {programmes.into_iter().map(|programme| view! {
                                    <tr>
                                        <td>{programme.name}</td>
                                        <td>{programme.status}</td>
                                        <td class="num mono">{fmt_money(programme.budget_usd)}</td>
                                        <td class="muted">{programme.budget_source}</td>
                                        <td class="num mono">{fmt_money(programme.spent_usd)}</td>
                                        <td class="num mono">{fmt_money(programme.remaining_usd)}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }.into_any()
            }}
            {unattributed_usd.map(|cost| view! {
                <p class="muted">
                    {format!("Unattributed to a programme: {}", fmt_money(Some(cost)))}
                </p>
            })}
            <p class="muted">
                "The roll-up is grouped by project and attributed through each project's programme_id. A programme with no budget in shared_config falls back to its value stream's guardrail; when neither is set the budget shows as not set, never zero."
            </p>
        </section>
    }
}
