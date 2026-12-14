//! Jobs — the catalogue positions, their published releases and their bindings.
//!
//! A binding pins a release hash; the server refuses a retired binding or a stale pin with
//! `409 job_binding_stale`. The start control sends the caller's expected hash, so the screen
//! never guesses client-side: the server's own refusal is what is shown.

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, StatusPill, Tile, fmt_int};
use crate::screens::v2_data::{int, read_rows, text};
use crate::state::AppCtx;

#[derive(Clone, Debug, Default)]
struct JobsData {
    jobs: Vec<Value>,
}

async fn load(ctx: AppCtx) -> Result<JobsData, ApiError> {
    let client = ctx.client();
    let jobs = if ctx.has_action("job_catalogue.list") {
        read_rows(&client, "job_catalogue.list", json!({})).await?
    } else {
        Vec::new()
    };
    Ok(JobsData { jobs })
}

#[derive(Clone, Debug, Default)]
struct JobDetail {
    releases: Vec<Value>,
    bindings: Vec<Value>,
    agents: Vec<Value>,
    /// One row per binding: the meta-role's authority cells and the executor agent's prompt.
    wiring: Vec<Value>,
}

async fn load_detail(ctx: AppCtx, job_id: String) -> Result<JobDetail, ApiError> {
    let client = ctx.client();
    let mut detail = JobDetail::default();
    if job_id.is_empty() {
        return Ok(detail);
    }
    if ctx.has_action("job_releases.list") {
        detail.releases =
            read_rows(&client, "job_releases.list", json!({ "job_id": job_id })).await?;
    }
    if ctx.has_action("job_bindings.list") {
        detail.bindings =
            read_rows(&client, "job_bindings.list", json!({ "job_id": job_id })).await?;
    }
    if ctx.has_action("capability_agents.list") {
        detail.agents = read_rows(
            &client,
            "capability_agents.list",
            json!({ "page": { "limit": 50 } }),
        )
        .await?;
    }
    // #1921 P5: the operator sees each binding's role wiring — its meta-role's authority cells
    // and its executor agent's ADR 0028 role text — from the actions the surface already serves.
    for binding in &detail.bindings {
        let meta_role = binding
            .get("meta")
            .and_then(|meta| meta.get("meta_role"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let (mut allowed, mut effective) = (0i64, 0i64);
        if !meta_role.is_empty() && ctx.has_action("job_authorities.get") {
            let out = ctx
                .invoke(
                    "job_authorities.get",
                    json!({ "meta_role": meta_role.clone() }),
                    InvokeOptions::default(),
                )
                .await
                .map(|invocation| invocation.output)
                .unwrap_or(Value::Null);
            if let Some(cells) = out.get("effective").and_then(Value::as_array) {
                for cell in cells {
                    effective += 1;
                    if cell
                        .get("allowed")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                    {
                        allowed += 1;
                    }
                }
            }
        }
        let prompt = match binding.get("capability_agent_id").and_then(Value::as_str) {
            Some(agent_id) if ctx.has_action("capability_agents.get") => {
                let out = ctx
                    .invoke(
                        "capability_agents.get",
                        json!({ "agent_id": agent_id }),
                        InvokeOptions::default(),
                    )
                    .await
                    .map(|invocation| invocation.output)
                    .unwrap_or(Value::Null);
                let role = out
                    .get("params")
                    .and_then(|params| params.get("role"))
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                if role.trim().is_empty() {
                    "missing"
                } else {
                    "ready"
                }
            }
            Some(_) => "unknown",
            // A procedure binding's agents are its process steps, not a row this screen reads.
            None => "procedure",
        };
        detail.wiring.push(json!({
            "meta_role": if meta_role.is_empty() { "—".to_owned() } else { meta_role },
            "status": binding.get("status").cloned().unwrap_or(Value::Null),
            "allowed": allowed,
            "effective": effective,
            "prompt": prompt,
        }));
    }
    Ok(detail)
}

/// The action and payload the Start run control sends for one binding.
///
/// A `procedure` binding executes only through `process_runs.start`; the procedure executor
/// refuses a plain `runs.create` run. Every other binding keeps `runs.create`. The operator's
/// expected hash wins when given; otherwise a procedure start carries the binding's own pin.
fn start_request(binding: &Value, card: &str, expected_hash: &str) -> (&'static str, Value) {
    let binding_id = text(binding, "id");
    let procedure = binding.get("executor_kind").and_then(Value::as_str) == Some("procedure");
    if !procedure {
        let mut input = json!({ "card_id": card, "job_binding_id": binding_id });
        if !expected_hash.is_empty() {
            input["release_hash"] = json!(expected_hash);
        }
        return ("runs.create", input);
    }
    let mut input = json!({ "card_id": card, "job_binding_id": binding_id });
    if let Some(process_id) = binding
        .get("process_id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
    {
        input["process_id"] = json!(process_id);
    } else if let Some(process_key) = binding
        .get("process_key")
        .and_then(Value::as_str)
        .filter(|key| !key.is_empty())
    {
        input["process_key"] = json!(process_key);
    }
    let hash = if !expected_hash.is_empty() {
        Some(expected_hash)
    } else {
        binding
            .get("release_hash")
            .and_then(Value::as_str)
            .filter(|hash| !hash.is_empty())
    };
    if let Some(hash) = hash {
        input["release_hash"] = json!(hash);
    }
    ("process_runs.start", input)
}

/// Turn the Start run invocation's result into the operator-facing notice.
///
/// A success names the returned run id; a refusal shows the server's own detail and never
/// reports a run started.
fn start_notice(result: Result<Value, ApiError>) -> String {
    match result {
        Ok(output) => format!("Run {} started.", text(&output, "id")),
        Err(error) => error.to_string(),
    }
}

fn short(value: String) -> String {
    if value == "—" || value.len() <= 14 {
        value
    } else {
        format!("{}…", &value[..14])
    }
}

#[component]
pub fn JobsScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load(ctx).await }
    });
    let selected = RwSignal::new(Option::<String>::None);
    let detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let job = selected.get();
        async move {
            match job {
                None => Ok(JobDetail::default()),
                Some(job) => load_detail(ctx, job).await,
            }
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    let detail_retry = Callback::new(move |_| detail.refetch());

    view! {
        <section class="screen" aria-labelledby="jobs-title">
            <header class="screen-head">
                <div>
                    <h1 id="jobs-title">"Jobs"</h1>
                    <p class="muted">"The catalogue, the published releases, and the bindings that pin them."</p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(data)) => view! { <JobsBody data=data selected=selected/> }.into_any(),
            }}
            {move || match detail.get() {
                None => view! { <p class="muted">"Loading the selected position…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=detail_retry/> }.into_any(),
                Some(Ok(detail)) => view! {
                    <JobDetailBody detail=detail job_id=selected.get().unwrap_or_default() refresh=detail_retry/>
                }.into_any(),
            }}
        </section>
    }
}

#[component]
fn JobsBody(data: JobsData, selected: RwSignal<Option<String>>) -> impl IntoView {
    let jobs = data.jobs;
    view! {
        <div class="grid-3">
            <Tile label="Positions".to_owned() value=fmt_int(jobs.len() as i64) detail="catalogue rows".to_owned()/>
        </div>
        <h2 id="catalogue">"Catalogue"</h2>
        {if jobs.is_empty() {
            view! { <Empty message="No catalogue positions in this tenant yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="jobs-catalogue">
                    <thead><tr><th>"Key"</th><th>"Title"</th><th>"Family"</th><th>"Status"</th><th></th></tr></thead>
                    <tbody>
                        {jobs.into_iter().map(|row| {
                            let id = text(&row, "id");
                            let open = id.clone();
                            view! {
                                <tr>
                                    <td class="mono">{text(&row, "key")}</td>
                                    <td>{text(&row, "title")}</td>
                                    <td>{text(&row, "family")}</td>
                                    <td><StatusPill status=text(&row, "status")/></td>
                                    <td>
                                        <button class="btn small" on:click=move |_| selected.set(Some(open.clone()))>
                                            "Open"
                                        </button>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}
    }
}

#[component]
fn JobDetailBody(detail: JobDetail, job_id: String, refresh: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let releases = detail.releases;
    let bindings = detail.bindings;
    let agents = detail.agents;
    let wiring = detail.wiring;
    let release_options = releases.clone();
    let card_id = RwSignal::new(String::new());
    let expected_hash = RwSignal::new(String::new());
    let release_id = RwSignal::new(String::new());
    let agent_id = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);

    let publish = {
        let job_id = job_id.clone();
        move |_| {
            let ctx = ctx;
            let job_id = job_id.clone();
            let refresh = refresh;
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke(
                        "job_releases.publish",
                        json!({ "job_id": job_id }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Ok(_) => {
                        notice.set(Some("Release published.".to_owned()));
                        refresh.run(());
                    }
                    Err(error) => notice.set(Some(error.to_string())),
                }
            });
        }
    };
    let bind = {
        let job_id = job_id.clone();
        move |_| {
            let ctx = ctx;
            let job_id = job_id.clone();
            let release = release_id.get();
            let agent = agent_id.get();
            let refresh = refresh;
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke(
                        "job_bindings.create",
                        json!({
                            "job_id": job_id,
                            "release_id": release,
                            "executor_kind": "internal_agent",
                            "capability_agent_id": agent,
                        }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Ok(_) => {
                        notice.set(Some("Binding created.".to_owned()));
                        refresh.run(());
                    }
                    Err(error) => notice.set(Some(error.to_string())),
                }
            });
        }
    };

    let start = move |binding: Value| {
        let ctx = ctx;
        let card = card_id.get();
        let hash = expected_hash.get();
        let (action, input) = start_request(&binding, &card, &hash);
        leptos::task::spawn_local(async move {
            let result = ctx
                .invoke(action, input, InvokeOptions::default())
                .await
                .map(|invocation| invocation.output);
            notice.set(Some(start_notice(result)));
        });
    };

    view! {
        <h2 id="releases">"Releases"</h2>
        <button class="btn small" disabled=move || job_id.is_empty() on:click=publish>
            "Publish release"
        </button>
        {if releases.is_empty() {
            view! { <Empty message="No release has been published for this position.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="jobs-releases">
                    <thead><tr><th>"Hash"</th><th>"Status"</th><th>"Version"</th></tr></thead>
                    <tbody>
                        {releases.into_iter().map(|row| view! {
                            <tr>
                                <td class="mono" title=text(&row, "release_hash")>{short(text(&row, "release_hash"))}</td>
                                <td><StatusPill status=text(&row, "status")/></td>
                                <td class="mono">{int(&row, "version").to_string()}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}

        <h2 id="bindings">"Bindings"</h2>
        {if bindings.is_empty() {
            view! { <Empty message="No binding pins this position yet.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="jobs-bindings">
                    <thead><tr><th>"Pinned release"</th><th>"Executor"</th><th>"Status"</th><th>"Start a run"</th></tr></thead>
                    <tbody>
                        {bindings.into_iter().map(|row| {
                            let start_row = row.clone();
                            view! {
                                <tr>
                                    <td class="mono" title=text(&row, "release_hash")>{short(text(&row, "release_hash"))}</td>
                                    <td>{text(&row, "executor_kind")}</td>
                                    <td><StatusPill status=text(&row, "status")/></td>
                                    <td>
                                        <button class="btn small" on:click=move |_| start(start_row.clone())>
                                            "Start run"
                                        </button>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
                <div class="panel">
                    <h3>"Start a run against a binding"</h3>
                    <p class="muted">"The card must be assigned to this binding. Leave the expected hash empty to accept the binding's own pin; name a different hash to prove the server's 409."</p>
                    <label class="field">
                        <span>"Card id"</span>
                        <input class="input mono" placeholder="00000000-0000-0000-0000-000000000000"
                            on:input=move |event| card_id.set(event_target_value(&event))/></label>
                    <label class="field">
                        <span>"Expected release hash (optional)"</span>
                        <input class="input mono" placeholder="the hash the caller expects"
                            on:input=move |event| expected_hash.set(event_target_value(&event))/></label>
                    <p class="muted">"Choose Start run on the binding above after filling the card id."</p>
                </div>
            }.into_any()
        }}

        <h2 id="wiring">"Role wiring"</h2>
        {if wiring.is_empty() {
            view! { <Empty message="No binding pins this position; no role wiring to report.".to_owned()/> }.into_any()
        } else {
            view! {
                <table class="table" data-testid="jobs-wiring">
                    <thead><tr><th>"Role"</th><th>"Binding"</th><th>"Authorities"</th><th>"Role prompt"</th></tr></thead>
                    <tbody>
                        {wiring.into_iter().map(|row| {
                            let authorities = format!(
                                "{} of {} allowed",
                                int(&row, "allowed"),
                                int(&row, "effective")
                            );
                            view! {
                                <tr>
                                    <td class="mono">{text(&row, "meta_role")}</td>
                                    <td><StatusPill status=text(&row, "status")/></td>
                                    <td>{authorities}</td>
                                    <td data-testid="job-prompt">{text(&row, "prompt")}</td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            }.into_any()
        }}

        <h2 id="create-binding">"Create a binding"</h2>
        <div class="panel">
            <label class="field">
                <span>"Release"</span>
                <select class="input" on:change=move |event| release_id.set(event_target_value(&event))>
                    <option value="">"Choose a published release"</option>
                    {release_options.iter().map(|row| {
                        let id = text(row, "id");
                        let label = format!("{} · {}", short(text(row, "release_hash")), text(row, "status"));
                        view! { <option value=id>{label}</option> }
                    }).collect_view()}
                </select></label>
            <label class="field">
                <span>"Capability agent"</span>
                <select class="input" on:change=move |event| agent_id.set(event_target_value(&event))>
                    <option value="">"Choose a capability agent"</option>
                    {agents.iter().map(|row| {
                        let id = text(row, "id");
                        let label = format!("{} · {}", text(row, "key"), text(row, "status"));
                        view! { <option value=id>{label}</option> }
                    }).collect_view()}
                </select></label>
            <p class="muted">"The binding pins the release and executes the agent; the run path is the one below."</p>
            <button class="btn"
                disabled=move || release_id.get().is_empty() || agent_id.get().is_empty()
                on:click=bind>"Create binding"</button>
        </div>
        {move || notice.get().map(|text| view! {
            <p class="notice" role="alert">{text}</p>
        })}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @verify=JB3.1 — a procedure binding starts through `process_runs.start` carrying the
    /// card, the binding's process and the release hash, and names the returned run id.
    #[test]
    fn start_run_uses_process_runs_start() {
        let binding = json!({
            "id": "11111111-1111-1111-1111-111111111111",
            "executor_kind": "procedure",
            "process_id": "22222222-2222-2222-2222-222222222222",
            "release_hash": "a".repeat(64),
        });
        let (action, input) = start_request(&binding, "card-1", "");
        assert_eq!(action, "process_runs.start");
        assert_eq!(input["card_id"], "card-1");
        assert_eq!(
            input["job_binding_id"],
            "11111111-1111-1111-1111-111111111111"
        );
        assert_eq!(input["process_id"], "22222222-2222-2222-2222-222222222222");
        assert_eq!(input["release_hash"], json!("a".repeat(64)));
        let notice = start_notice(Ok(json!({ "id": "run-77" })));
        assert_eq!(notice, "Run run-77 started.");
    }

    /// @verify=JB3.2 — a non-procedure binding still starts through `runs.create` with the
    /// card and binding id.
    #[test]
    fn start_run_keeps_runs_create_for_plain_binding() {
        let binding = json!({
            "id": "33333333-3333-3333-3333-333333333333",
            "executor_kind": "internal_agent",
            "capability_agent_id": "44444444-4444-4444-4444-444444444444",
            "release_hash": "b".repeat(64),
        });
        let (action, input) = start_request(&binding, "card-2", "");
        assert_eq!(action, "runs.create");
        assert_eq!(input["card_id"], "card-2");
        assert_eq!(
            input["job_binding_id"],
            "33333333-3333-3333-3333-333333333333"
        );
        assert!(input.get("process_id").is_none());
    }

    /// @verify=JB3.3 — a 409 refusal from `process_runs.start` shows the server's detail and
    /// never reports a run started.
    #[test]
    fn start_run_shows_refusal() {
        let error = crate::api::problem(
            409,
            r#"{"type":"job_binding_stale","detail":"the binding pins another release"}"#,
        );
        let notice = start_notice(Err(error));
        assert!(
            notice.contains("the binding pins another release"),
            "{notice}"
        );
        assert!(!notice.contains("started"), "{notice}");
        assert!(!notice.starts_with("Run "), "{notice}");
    }
}
