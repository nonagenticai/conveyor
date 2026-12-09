//! Agents — the capability agents the organisation can bind, their use and their grants.

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::ApiError;
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, fmt_int};
use crate::screens::v2_data::{count, int, read_rows, text};
use crate::state::AppCtx;

#[derive(Clone, Debug, Default)]
struct AgentsData {
    agents: Vec<Value>,
    usage: Vec<Value>,
}

async fn load(ctx: AppCtx) -> Result<AgentsData, ApiError> {
    let client = ctx.client();
    let agents = if ctx.has_action("capability_agents.list") {
        read_rows(
            &client,
            "capability_agents.list",
            json!({ "page": { "limit": 50 } }),
        )
        .await?
    } else {
        Vec::new()
    };
    // #1921 P5: the operator sees the use, not only the configuration. The usage report is the
    // same action the capability surface already serves; no new action is added.
    let usage = if ctx.has_action("capability_agents.usage") {
        read_rows(
            &client,
            "capability_agents.usage",
            json!({ "window_days": 30 }),
        )
        .await?
    } else {
        Vec::new()
    };
    Ok(AgentsData { agents, usage })
}

/// The usage row for one agent, by id and then by key (the report carries both).
fn usage_for<'a>(usage: &'a [Value], agent: &Value) -> Option<&'a Value> {
    let id = agent.get("id").and_then(Value::as_str);
    let key = agent.get("key").and_then(Value::as_str);
    usage.iter().find(|row| {
        let row_id = row.get("agent_id").and_then(Value::as_str);
        let row_key = row.get("key").and_then(Value::as_str);
        (id.is_some() && row_id == id) || (key.is_some() && row_key == key)
    })
}

fn run_counts(row: Option<&Value>) -> String {
    let Some(row) = row else {
        return "—".to_owned();
    };
    let ok = int(row, "succeeded");
    let failed = int(row, "failed");
    let running = int(row, "running");
    let cancelled = int(row, "cancelled");
    if running + cancelled > 0 {
        format!("{ok} ok · {failed} failed · {running} running · {cancelled} cancelled")
    } else {
        format!("{ok} ok · {failed} failed")
    }
}

fn last_run(row: Option<&Value>) -> String {
    let Some(row) = row else {
        return "—".to_owned();
    };
    let status = text(row, "last_run_status");
    let at = text(row, "last_run_at");
    if status.is_empty() || status == "—" {
        "—".to_owned()
    } else if at.len() >= 10 {
        format!("{status} · {}", &at[..10])
    } else {
        status
    }
}

#[component]
pub fn AgentsScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let retry = Callback::new(move |_| data.refetch());

    view! {
        <section class="screen" aria-labelledby="agents-title">
            <header class="screen-head">
                <div>
                    <h1 id="agents-title">"Agents"</h1>
                    <p class="muted">"The capability agents a binding can execute, their use and the tools each may call."</p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(data)) => view! { <AgentsBody data=data/> }.into_any(),
            }}
        </section>
    }
}

#[component]
fn AgentsBody(data: AgentsData) -> impl IntoView {
    let agents = data.agents;
    let usage = data.usage;
    let window_runs: i64 = usage
        .iter()
        .map(|row| {
            int(row, "succeeded") + int(row, "failed") + int(row, "cancelled") + int(row, "running")
        })
        .sum();
    view! {
        <div class="grid-3">
            <Tile label="Agents".to_owned() value=fmt_int(agents.len() as i64) detail="capability agents".to_owned()/>
            <Tile label="Runs (30 d)".to_owned() value=fmt_int(window_runs) detail="recorded runs by outcome".to_owned()/>
        </div>
        {if agents.is_empty() {
            view! { <Empty message="No capability agents in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="agents-table">
                    <thead><tr>
                        <th>"Key"</th><th>"Status"</th><th>"Model"</th><th>"Prompt"</th>
                        <th>"Allowed actions"</th><th>"Runs (30 d)"</th><th>"Last run"</th>
                        <th>"Bound tools"</th><th>"Principal"</th>
                    </tr></thead>
                    <tbody>
                        {agents.into_iter().map(|row| {
                            let usage_row = usage_for(&usage, &row);
                            let runs = run_counts(usage_row);
                            let last = last_run(usage_row);
                            let tools = usage_row
                                .map(|view| fmt_int(int(view, "bound_tools")))
                                .unwrap_or_else(|| "—".to_owned());
                            let principal = usage_row
                                .map(|view| text(view, "principal_subject"))
                                .unwrap_or_else(|| "—".to_owned());
                            view! {
                                <tr>
                                    <td class="mono">{text(&row, "key")}</td>
                                    <td><StatusPill status=text(&row, "status")/></td>
                                    <td class="mono">{text(&row, "model_ref")}</td>
                                    <td class="mono">{text(&row, "prompt_ref")}</td>
                                    <td>{fmt_int(count(&row, "allowed_actions") as i64)}</td>
                                    <td data-testid="agent-runs">{runs}</td>
                                    <td>{last}</td>
                                    <td data-testid="agent-tools">{tools}</td>
                                    <td class="mono">{principal}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}
    }
}
