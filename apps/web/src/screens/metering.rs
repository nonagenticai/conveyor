//! Metering — every level recomputes from the ledger (SPEC_V2 §10.5.2; T18-4, #565).
//!
//! One read, `metrics.usage`, serves all eight levels. The five roll-ups are the first five
//! tabs of the Roll-ups view; the drill-down is the run/step/call tail. The action's `id` scopes
//! WITHIN a level (its own column), so only the run→step and run→call drill can be offered
//! honestly: both filter `run_id`. Every tile and every row is a sum of the rows this page just
//! read — there is no stored aggregate and no client-side estimate.
//!
//! The page carries the studio's three tabs (`docs/design/v2.js` metering): Roll-ups, Attribution
//! and Metrics & maturity. Attribution renders the internal join rules and the live unattributed
//! share of the rows; Metrics & maturity reads `metrics.maturity` (or names its manifest gate) and
//! reconciles the metering rows against `billing.summary` (or names that gate too). `tab=` is the
//! URL facet, so `/metering?tab=attribution` and `/metering?tab=maturity` are deep links.

use chrono::{Duration, Utc};
use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_navigate, use_query_map};
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, Planned, Tile, fmt_int, short_id};
use crate::screens::walk_reads::WalkReads;
use crate::state::AppCtx;

/// The action's eight levels, in the order the roll-up→drill-down reads.
const LEVELS: [(&str, &str); 8] = [
    ("tenant", "Tenant"),
    ("department", "Department"),
    ("programme", "Programme"),
    ("project", "Project"),
    ("job", "Job"),
    ("run", "Run"),
    ("step", "Step"),
    ("call", "Call"),
];

/// The studio's three metering tabs, in the order the design shows (`docs/design/v2.js`).
const TABS: [(&str, &str); 3] = [
    ("roll-ups", "Roll-ups"),
    ("attribution", "Attribution"),
    ("maturity", "Metrics & maturity"),
];

/// The attribution rules the studio publishes (`docs/design/v2.js` metering, Attribution tab).
/// They are the contract's own prose, not fixture rows: no figure below is invented.
const ATTRIBUTION_RULES: [(&str, &str); 6] = [
    (
        "Call → run → card → project → programme → tenant",
        "the join is internal; no external caller declares it",
    ),
    ("Job attribution", "the run's job_binding_id"),
    (
        "Department attribution",
        "the binding's primary department, with a breakdown by the others",
    ),
    (
        "Unattributed call",
        "caller_kind='other' is reported separately, never silently dropped",
    ),
    (
        "Billing",
        "billing_service remains the charging system; a divergence opens an incident, not a silent difference",
    ),
    ("Licences", "licenses holds entitlement, not usage"),
];

const WINDOW_DAYS: i64 = 7;

/// Normalise the `tab=` facet; an unknown value is the Roll-ups view.
fn metering_tab(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "attribution" => "attribution".to_owned(),
        "maturity" | "metrics" | "metrics-maturity" | "metrics-and-maturity" => {
            "maturity".to_owned()
        }
        _ => "roll-ups".to_owned(),
    }
}

#[derive(Clone, Debug, Default)]
struct Data {
    level: String,
    rows: Vec<Value>,
    since: String,
    until: String,
}

/// `metrics.usage` returns `{level, rows}` — not the `{items}` page the shared reader expects.
fn level_rows(output: &Value) -> Vec<Value> {
    output
        .get("rows")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

async fn load(ctx: AppCtx, level: String, scope: Option<String>) -> Result<Data, ApiError> {
    let until = Utc::now();
    let since = until - Duration::days(WINDOW_DAYS);
    let mut input = json!({
        "level": level,
        "since": since.to_rfc3339(),
        "until": until.to_rfc3339(),
    });
    // The action takes the parent's id only where its filter is the parent's column. The run
    // id is the one honest parent: `level_filter` scopes step/call by `run_id`. A non-UUID
    // key (`unattributed`) is not a row the ledger can scope to.
    if let Some(id) = scope.as_deref().filter(|id| id.len() == 36) {
        input["id"] = Value::String(id.to_owned());
    }
    let invocation = ctx
        .invoke("metrics.usage", input, InvokeOptions::default())
        .await?;
    Ok(Data {
        level,
        rows: level_rows(&invocation.output),
        since: since.format("%Y-%m-%d %H:%M UTC").to_string(),
        until: until.format("%Y-%m-%d %H:%M UTC").to_string(),
    })
}

/// `metrics.maturity` — `None` when the action is absent from the manifest, so the view names
/// its gate rather than inventing a level.
async fn load_maturity(ctx: AppCtx, enabled: bool) -> Result<Option<Value>, ApiError> {
    if !enabled {
        return Ok(None);
    }
    let invocation = ctx
        .invoke("metrics.maturity", json!({}), InvokeOptions::default())
        .await?;
    Ok(Some(invocation.output))
}

/// `billing.summary` — the conveyor ledger's window figure for the same seven-day window, so the
/// reconciliation compares the rows this page read with the summary over the same period.
async fn load_billing(ctx: AppCtx, enabled: bool) -> Result<Option<Value>, ApiError> {
    if !enabled {
        return Ok(None);
    }
    let invocation = ctx
        .invoke(
            "billing.summary",
            json!({ "window_days": WINDOW_DAYS }),
            InvokeOptions::default(),
        )
        .await?;
    Ok(Some(invocation.output))
}

fn number(row: &Value, key: &str) -> f64 {
    row.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn integer(row: &Value, key: &str) -> i64 {
    row.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn money(value: f64) -> String {
    format!("${value:.4}")
}

/// A row's key: `tenant`/`unattributed` are named, every id is shortened.
fn key_label(key: &str) -> String {
    match key {
        "tenant" | "unattributed" => key.to_owned(),
        other => short_id(Some(other)),
    }
}

fn is_id(key: &str) -> bool {
    key.len() == 36 && key.contains('-')
}

fn sums(data: &Data) -> (i64, i64, i64, f64, f64) {
    let calls: i64 = data.rows.iter().map(|row| integer(row, "calls")).sum();
    let tool_calls: i64 = data.rows.iter().map(|row| integer(row, "tool_calls")).sum();
    let tokens: i64 = data.rows.iter().map(|row| integer(row, "tokens")).sum();
    let cost: f64 = data.rows.iter().map(|row| number(row, "cost_usd")).sum();
    let tool_cost: f64 = data
        .rows
        .iter()
        .map(|row| number(row, "tool_cost_usd"))
        .sum();
    (calls, tool_calls, tokens, cost, tool_cost)
}

#[component]
pub fn Metering() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let level = RwSignal::new("tenant".to_owned());
    let scope = RwSignal::new(Option::<String>::None);
    let query = use_query_map();
    let navigate = use_navigate();
    let initial = query.get_untracked();
    let tab = RwSignal::new(metering_tab(&initial.get("tab").unwrap_or_default()));
    // The URL is the state in both directions: an external change (back button, a pasted deep
    // link) sets the signal, and the effect below mirrors a tab click back into the URL facet.
    Effect::new(move |_| {
        let query = query.get();
        let requested = metering_tab(&query.get("tab").unwrap_or_default());
        if requested != tab.get_untracked() {
            tab.set(requested);
        }
    });
    Effect::new(move |_| {
        let current_tab = tab.get();
        let query = query.get_untracked();
        let current = metering_tab(&query.get("tab").unwrap_or_default());
        if current == current_tab {
            return;
        }
        let target = format!("/metering?tab={current_tab}");
        navigate(
            &target,
            NavigateOptions {
                replace: true,
                ..NavigateOptions::default()
            },
        );
    });
    let data = LocalResource::new(move || {
        // Read the tenant so a switch refetches under the new role.
        let _tenant = ctx.tenant.get();
        let level = level.get();
        let scope = scope.get();
        async move { load(ctx, level, scope).await }
    });
    let maturity = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        // Read the manifest through `has_action` so the resource reruns when it arrives.
        let enabled = ctx.has_action("metrics.maturity");
        async move { load_maturity(ctx, enabled).await }
    });
    let billing = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let enabled = ctx.has_action("billing.summary");
        async move { load_billing(ctx, enabled).await }
    });
    let refresh = Callback::new(move |_| {
        data.refetch();
        maturity.refetch();
        billing.refetch();
    });

    view! {
        <section class="screen" aria-labelledby="metering-title">
            {move || {
                if !ctx.has_action("metrics.usage") {
                    return view! {
                        <Planned
                            title="Metering is planned".to_owned()
                            detail="metrics.usage is not in this role's manifest; the screen appears when it lands.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <header class="screen-head">
                        <div>
                            <h1 id="metering-title">"Metering"</h1>
                            <p class="muted">
                                "the studio's three views — Roll-ups, Attribution and Metrics & maturity — recomputed from the inference and tool ledgers over the last seven days. Every number below is the sum of the rows this page read — there is no stored roll-up to drift."
                            </p>
                        </div>
                        <div class="filterbar">
                            <button class="btn" on:click=move |_| refresh.run(())>"Refresh"</button>
                        </div>
                    </header>
                    <nav class="tabs" role="tablist" aria-label="Metering tabs" data-testid="metering-tabs">
                        {TABS.into_iter().map(|(key, label)| view! {
                            <button
                                type="button"
                                class="tab"
                                role="tab"
                                class:selected=move || tab.get() == key
                                aria-selected=move || (tab.get() == key).to_string()
                                data-testid=format!("metering-tab-{key}")
                                on:click=move |_| tab.set(key.to_owned())
                            >
                                {label}
                            </button>
                        }).collect_view()}
                    </nav>
                    {move || match tab.get().as_str() {
                        "attribution" => view! {
                            <section class="panel" data-testid="metering-attribution">
                                <div class="ph"><span>"Attribution rules"</span></div>
                                <p class="muted">
                                    "Attribution is the internal join from a call to the tenant: call → run → card → project → programme → tenant. No external caller declares it."
                                </p>
                                <div class="tablewrap">
                                    <table class="table" data-testid="metering-attribution-rules">
                                        <thead><tr><th>"Rule"</th><th>"Behaviour"</th></tr></thead>
                                        <tbody>
                                            {ATTRIBUTION_RULES.into_iter().map(|(rule, behaviour)| view! {
                                                <tr><td>{rule}</td><td>{behaviour}</td></tr>
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                                <p class="muted">
                                    "The conveyor's metering reconciles to billing_service at tenant × day × project × actor × app × provider × model. A divergence is an incident."
                                </p>
                                {move || match data.get() {
                                    None => view! { <p class="muted">"Reading the metering rows…"</p> }.into_any(),
                                    Some(Err(error)) => view! {
                                        <ErrorPanel error=error on_retry=refresh/>
                                    }.into_any(),
                                    Some(Ok(loaded)) => {
                                        let total_calls: i64 = loaded.rows.iter().map(|row| integer(row, "calls")).sum();
                                        let unattributed_calls: i64 = loaded.rows.iter()
                                            .filter(|row| row.get("key").and_then(Value::as_str) == Some("unattributed"))
                                            .map(|row| integer(row, "calls"))
                                            .sum();
                                        let share = if total_calls > 0 {
                                            format!("{:.2}%", (unattributed_calls as f64 / total_calls as f64) * 100.0)
                                        } else {
                                            "no calls in the window".to_owned()
                                        };
                                        view! {
                                            <p class="muted" data-testid="metering-unattributed">
                                                {format!("Unattributed calls at {}: {unattributed_calls} of {total_calls} ({share}) — reported separately, never silently dropped.", loaded.level)}
                                            </p>
                                        }.into_any()
                                    }
                                }}
                            </section>
                        }.into_any(),
                        "maturity" => view! {
                            <section class="panel" data-testid="metering-maturity-panel">
                                <div class="ph">
                                    <span>"Metrics and maturity"</span>
                                </div>
                                <p class="muted">
                                    "Metrics are computed from rows, never stored as opinions. The C0–C5 thresholds are calibrated from real run/approval data and stored as configuration (D50), not hard-coded."
                                </p>
                                {move || match maturity.get() {
                                    None => view! { <p class="muted">"Reading the maturity ladder…"</p> }.into_any(),
                                    Some(Err(error)) => view! {
                                        <ErrorPanel error=error on_retry=refresh/>
                                    }.into_any(),
                                    Some(Ok(None)) => view! {
                                        <p class="muted" data-testid="metering-maturity-gate">
                                            "metrics.maturity is not in this role's manifest; the maturity view appears when the action lands."
                                        </p>
                                    }.into_any(),
                                    Some(Ok(Some(document))) => {
                                        let level_label = document
                                            .get("level")
                                            .and_then(Value::as_str)
                                            .unwrap_or("—")
                                            .to_owned();
                                        let threshold_version = document
                                            .get("threshold_version")
                                            .and_then(Value::as_i64)
                                            .map(|version| format!("v{version}"))
                                            .unwrap_or_else(|| "—".to_owned());
                                        let evidence: Vec<(String, f64)> = document
                                            .get("evidence")
                                            .and_then(Value::as_object)
                                            .map(|map| {
                                                map.iter()
                                                    .filter_map(|(key, value)| {
                                                        value.as_f64().map(|number| (key.clone(), number))
                                                    })
                                                    .collect()
                                            })
                                            .unwrap_or_default();
                                        let levels = document
                                            .get("levels")
                                            .and_then(Value::as_array)
                                            .cloned()
                                            .unwrap_or_default();
                                        view! {
                                            <p class="muted">
                                                "Maturity level "
                                                <span class="badge" data-testid="metering-maturity-level">{level_label.clone()}</span>
                                                " · threshold " <span class="mono">{threshold_version}</span>
                                            </p>
                                            <div class="tiles">
                                                <Tile label="Maturity level".to_owned() value=level_label detail="C0–C5, read from metrics.maturity".to_owned()/>
                                            </div>
                                            <h3>"Levels"</h3>
                                            {if levels.is_empty() {
                                                view! {
                                                    <p class="muted" data-testid="metering-maturity-levels-empty">
                                                        "No C0–C5 threshold is configured in this tenant; metrics.maturity reports no level until one is recorded."
                                                    </p>
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <div class="tablewrap">
                                                        <table class="table" data-testid="metering-maturity-levels">
                                                            <thead><tr>
                                                                <th>"Level"</th><th class="n">"Version"</th><th>"Met"</th><th>"Unmet"</th>
                                                            </tr></thead>
                                                            <tbody>
                                                                {levels.into_iter().map(|row| {
                                                                    let level_name = row.get("level").and_then(Value::as_str).unwrap_or("—").to_owned();
                                                                    let version = row.get("version").and_then(Value::as_i64).map(|version| version.to_string()).unwrap_or_else(|| "—".to_owned());
                                                                    let met = row.get("met").and_then(Value::as_bool).unwrap_or(false);
                                                                    let unmet = row.get("unmet")
                                                                        .and_then(Value::as_array)
                                                                        .map(|values| {
                                                                            values.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")
                                                                        })
                                                                        .filter(|text| !text.is_empty())
                                                                        .unwrap_or_else(|| "—".to_owned());
                                                                    view! {
                                                                        <tr>
                                                                            <td>{level_name}</td>
                                                                            <td class="n">{version}</td>
                                                                            <td>{if met { "yes" } else { "no" }}</td>
                                                                            <td>{unmet}</td>
                                                                        </tr>
                                                                    }
                                                                }).collect_view()}
                                                            </tbody>
                                                        </table>
                                                    </div>
                                                }.into_any()
                                            }}
                                            <h3>"Evidence"</h3>
                                            {if evidence.is_empty() {
                                                view! { <p class="muted">"No metric evidence is recorded in the window."</p> }.into_any()
                                            } else {
                                                view! {
                                                    <div class="tablewrap">
                                                        <table class="table" data-testid="metering-maturity-evidence">
                                                            <thead><tr><th>"Evidence"</th><th class="n">"Value"</th></tr></thead>
                                                            <tbody>
                                                                {evidence.into_iter().map(|(key, value)| view! {
                                                                    <tr><td class="mono">{key}</td><td class="n">{format!("{value:.4}")}</td></tr>
                                                                }).collect_view()}
                                                            </tbody>
                                                        </table>
                                                    </div>
                                                }.into_any()
                                            }}
                                            <p class="muted">
                                                "A gate that has never refused anything in a full programme cycle is flagged by the governance audit — a broken gate, not a healthy one."
                                            </p>
                                        }.into_any()
                                    }
                                }}
                            </section>
                            <section class="panel" data-testid="metering-reconciliation-panel" style="margin-top:12px">
                                <div class="ph"><span>"Reconciliation"</span></div>
                                <p class="muted">
                                    "billing_service remains the charging system (SPEC §12 T11). The conveyor's metering reconciles to it; a divergence opens an incident, never a silent difference."
                                </p>
                                {move || {
                                    let metering = data.get().and_then(|result| result.ok()).map(|loaded| {
                                        let cost: f64 = loaded
                                            .rows
                                            .iter()
                                            .map(|row| number(row, "cost_usd") + number(row, "tool_cost_usd"))
                                            .sum();
                                        (loaded.level, loaded.rows.len(), cost)
                                    });
                                    match billing.get() {
                                        None => view! { <p class="muted">"Reading the billing summary…"</p> }.into_any(),
                                        Some(Err(error)) => view! {
                                            <ErrorPanel error=error on_retry=refresh/>
                                        }.into_any(),
                                        Some(Ok(None)) => view! {
                                            <p class="muted" data-testid="metering-billing-gate">
                                                "billing.summary is not in this role's manifest; the reconciliation appears when the action lands."
                                            </p>
                                        }.into_any(),
                                        Some(Ok(Some(summary))) => {
                                            let billing_total = summary.get("total_usd").and_then(Value::as_f64).unwrap_or(0.0);
                                            let inference_calls = summary.get("inference_calls").and_then(Value::as_i64).unwrap_or(0);
                                            let tool_calls = summary.get("tool_calls").and_then(Value::as_i64).unwrap_or(0);
                                            let unpriced_calls = summary.get("unpriced_calls").and_then(Value::as_i64).unwrap_or(0);
                                            let from = summary.get("from").and_then(Value::as_str).unwrap_or("—").to_owned();
                                            let to = summary.get("to").and_then(Value::as_str).unwrap_or("—").to_owned();
                                            let (metering_total, metering_detail) = match metering {
                                                Some((level_name, rows, cost)) => (
                                                    Some(cost),
                                                    format!("{level_name} · {rows} row(s) from metrics.usage"),
                                                ),
                                                None => (None, "metrics.usage rows not loaded".to_owned()),
                                            };
                                            let delta = metering_total.map(|cost| billing_total - cost);
                                            view! {
                                                <div class="tablewrap">
                                                    <table class="table" data-testid="metering-reconciliation">
                                                        <thead><tr><th>"Figure"</th><th class="n">"Value"</th><th>"Detail"</th></tr></thead>
                                                        <tbody>
                                                            <tr>
                                                                <td>"Conveyor metering rows"</td>
                                                                <td class="n">{metering_total.map(money).unwrap_or_else(|| "—".to_owned())}</td>
                                                                <td>{metering_detail}</td>
                                                            </tr>
                                                            <tr>
                                                                <td>"Billing summary total"</td>
                                                                <td class="n" data-testid="metering-billing-total">{money(billing_total)}</td>
                                                                <td>{format!("billing.summary over {from} → {to}")}</td>
                                                            </tr>
                                                            <tr>
                                                                <td>"Delta (billing − metering)"</td>
                                                                <td class="n">{delta.map(money).unwrap_or_else(|| "—".to_owned())}</td>
                                                                <td>"a nonzero delta is a divergence that opens an incident"</td>
                                                            </tr>
                                                            <tr>
                                                                <td>"Inference calls"</td>
                                                                <td class="n">{fmt_int(inference_calls)}</td>
                                                                <td>"billing.summary window"</td>
                                                            </tr>
                                                            <tr>
                                                                <td>"Tool calls"</td>
                                                                <td class="n">{fmt_int(tool_calls)}</td>
                                                                <td>"billing.summary window"</td>
                                                            </tr>
                                                            <tr>
                                                                <td>"Unpriced calls"</td>
                                                                <td class="n">{fmt_int(unpriced_calls)}</td>
                                                                <td>"counted, never rendered as free"</td>
                                                            </tr>
                                                        </tbody>
                                                    </table>
                                                </div>
                                                <p class="muted">
                                                    "The same derivation feeds the API and the UI; a panel never recomputes cost from a stale cache."
                                                </p>
                                            }.into_any()
                                        }
                                    }
                                }}
                            </section>
                        }.into_any(),
                        _ => view! {
                            <div class="filterbar" role="tablist" data-testid="metering-levels">
                                {LEVELS.into_iter().map(|(entry, label)| view! {
                                    <button
                                        class="btn small"
                                        class:primary=move || level.get() == entry && scope.get().is_none()
                                        role="tab"
                                        aria-selected=move || (level.get() == entry && scope.get().is_none()).to_string()
                                        on:click=move |_| {
                                            scope.set(None);
                                            level.set(entry.to_owned());
                                        }
                                    >
                                        {label}
                                    </button>
                                }).collect_view()}
                            </div>
                            {move || scope.get().map(|id| view! {
                                <div class="callout" data-testid="metering-scope">
                                    <strong>"Scoped to run "</strong>
                                    <span class="mono">{short_id(Some(&id))}</span>
                                    <span class="muted">{format!(" · {} rows", level.get())}</span>
                                    <button class="btn small" on:click=move |_| {
                                        scope.set(None);
                                        level.set("run".to_owned());
                                    }>"Back to all runs"</button>
                                </div>
                            })}
                            {move || match data.get() {
                                None => view! { <p class="muted">"Reading the ledgers…"</p> }.into_any(),
                                Some(Err(error)) => view! {
                                    <ErrorPanel error=error on_retry=refresh/>
                                }.into_any(),
                                Some(Ok(loaded)) => {
                                    let (calls, tool_calls, tokens, cost, tool_cost) = sums(&loaded);
                                    let rows = loaded.rows.clone();
                                    let shown_level = loaded.level.clone();
                                    let window = format!("{} → {}", loaded.since, loaded.until);
                                    view! {
                                        <div class="tiles">
                                            <Tile label="Calls".to_owned() value=fmt_int(calls) detail="inference calls in the window".to_owned()/>
                                            <Tile label="Tool calls".to_owned() value=fmt_int(tool_calls) detail="from the tool ledger".to_owned()/>
                                            <Tile label="Tokens".to_owned() value=fmt_int(tokens) detail="prompt + completion".to_owned()/>
                                            <Tile label="Cost".to_owned() value=money(cost + tool_cost) detail=format!("inference {} · tools {}", money(cost), money(tool_cost))/>
                                        </div>
                                        <p class="muted" data-testid="metering-window">{window}</p>
                                        {if rows.is_empty() {
                                            view! {
                                                <Empty message="No usage at this level in the window; metrics.usage recomputes from the inference and tool ledgers and an empty level writes nothing.".to_owned()/>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <div class="tablewrap">
                                                    <table class="table" data-testid="metering-table">
                                                        <thead><tr>
                                                            <th>"Level"</th><th>"Key"</th><th class="n">"Calls"</th>
                                                            <th class="n">"Tool calls"</th><th class="n">"Tokens"</th>
                                                            <th class="n">"Cost"</th><th class="n">"Runs"</th>
                                                            <th class="n">"Priced"</th><th class="n">"Unpriced"</th>
                                                            <th class="n">"Participant h"</th><th></th>
                                                        </tr></thead>
                                                        <tbody>
                                                            {rows.into_iter().map(|row| {
                                                                let key = row.get("key").and_then(Value::as_str).unwrap_or("—").to_owned();
                                                                let drill = is_id(&key);
                                                                let row_key = key.clone();
                                                                let to_steps = key.clone();
                                                                let to_calls = key.clone();
                                                                view! {
                                                                    // The full key is the row's identity: eight characters are not
                                                                    // unique (UUIDv7's timestamp prefix repeats within a millisecond).
                                                                    <tr data-run=row_key>
                                                                        <td>{shown_level.clone()}</td>
                                                                        <td class="mono">{key_label(&key)}</td>
                                                                        <td class="n">{fmt_int(integer(&row, "calls"))}</td>
                                                                        <td class="n">{fmt_int(integer(&row, "tool_calls"))}</td>
                                                                        <td class="n">{fmt_int(integer(&row, "tokens"))}</td>
                                                                        <td class="n">{money(number(&row, "cost_usd") + number(&row, "tool_cost_usd"))}</td>
                                                                        <td class="n">{fmt_int(integer(&row, "runs"))}</td>
                                                                        <td class="n">{fmt_int(integer(&row, "priced_calls"))}</td>
                                                                        <td class="n">{fmt_int(integer(&row, "unpriced_calls"))}</td>
                                                                        <td class="n">{format!("{:.2}", number(&row, "participant_hours"))}</td>
                                                                        <td>
                                                                            {(drill).then(|| view! {
                                                                                <span class="filterbar">
                                                                                    <button class="btn small" on:click=move |_| {
                                                                                        scope.set(Some(to_steps.clone()));
                                                                                        level.set("step".to_owned());
                                                                                    }>"Drill to steps"</button>
                                                                                    <button class="btn small" on:click=move |_| {
                                                                                        scope.set(Some(to_calls.clone()));
                                                                                        level.set("call".to_owned());
                                                                                    }>"Drill to calls"</button>
                                                                                </span>
                                                                            })}
                                                                        </td>
                                                                    </tr>
                                                                }
                                                            }).collect_view()}
                                                        </tbody>
                                                    </table>
                                                </div>
                                            }.into_any()
                                        }}
                                        <p class="muted">
                                            "The roll-ups name their own key: a department by name (the ledger's attribution), a programme/project/job/run/step/call by id, and `unattributed` where the row carries no attribution. The drill from a run scopes steps and calls by `run_id` — the one parent the action's filter names."
                                        </p>
                                    }.into_any()
                                }
                            }}
                        }.into_any(),
                    }}
                }
                .into_any()
            }}
        <WalkReads title="Metering".to_owned() actions=vec!["billing.summary"]/>
        </section>
    }
}
