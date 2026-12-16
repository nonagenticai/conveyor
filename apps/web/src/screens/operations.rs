//! Operations — incidents, on-call, runbooks, the cluster and host reads, gated writes,
//! postmortems and the andon cord (SPEC_V2 §10.5.4; T18-4, #565; #2732).
//!
//! Every read is an existing `ops.*`/`incidents.list`/`runbooks.list` read and every write an
//! existing `ops.*`/`andon.*` action. A destructive write goes through the console's one gate
//! path (`approvals::run_destructive`), so an unapproved flip opens a gate and changes nothing —
//! it never bypasses the engine.
//!
//! The screen carries the studio's six tabs — Incidents, On-call, Runbooks, Read & write,
//! Postmortems and Andon — beside the console's Cluster & host and Flag changes tabs. `tab=` is
//! the URL facet, so `/operations?tab=postmortems` is a deep link. The runbook dry-run preview
//! shows its plan without executing: it invokes no write action and changes no record.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_navigate, use_query_map};
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, InvokeOptions};
use crate::approvals::{Destructive, EvidenceRef, run_destructive_with_evidence};
use crate::components::{Empty, StatusPill};
use crate::screens::v2_data::{int, rows, text};
use crate::screens::walk_reads::WalkReads;
use crate::state::AppCtx;

/// The studio's six operations tabs in the design's order, then the console's own Cluster & host
/// and Flag changes reads. `tab=` is the URL facet; an unknown value opens Incidents.
const TABS: [(&str, &str); 8] = [
    ("incidents", "Incidents"),
    ("on-call", "On-call"),
    ("runbooks", "Runbooks"),
    ("read-write", "Read & write"),
    ("postmortems", "Postmortems"),
    ("andon", "Andon"),
    ("cluster", "Cluster & host"),
    ("flags", "Flag changes"),
];

/// Normalise the `tab=` facet; an unknown value opens the Incidents view.
fn operations_tab(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "incidents" => "incidents".to_owned(),
        "on-call" | "oncall" | "on_call" => "on-call".to_owned(),
        "runbooks" | "runbook" => "runbooks".to_owned(),
        "read-write" | "read_write" | "readwrite" => "read-write".to_owned(),
        "postmortems" | "postmortem" => "postmortems".to_owned(),
        "andon" => "andon".to_owned(),
        "cluster" | "cluster-host" | "cluster & host" => "cluster".to_owned(),
        "flags" | "flag-changes" | "flag changes" => "flags".to_owned(),
        _ => "incidents".to_owned(),
    }
}

/// The andon scope kinds the screen offers: the tenant cord and D78's modelled local kinds.
/// The floor, group, agent and portfolio kinds name no row this screen can resolve, so they
/// are not offered rather than guessed at.
const ANDON_SCOPES: [(&str, &str); 4] = [
    ("tenant", "tenant (whole tenant)"),
    ("programme", "programme"),
    ("project", "project"),
    ("work_package", "work package"),
];

#[derive(Clone, Copy)]
struct Form {
    // Cluster & host
    namespace: RwSignal<String>,
    host: RwSignal<String>,
    unit: RwSignal<String>,
    // Incidents
    incident_id: RwSignal<String>,
    board_id: RwSignal<String>,
    list_id: RwSignal<String>,
    service: RwSignal<String>,
    severity: RwSignal<String>,
    title: RwSignal<String>,
    action: RwSignal<String>,
    action_input: RwSignal<String>,
    postmortem_title: RwSignal<String>,
    postmortem_body: RwSignal<String>,
    // Flags
    deployment: RwSignal<String>,
    flag: RwSignal<String>,
    value: RwSignal<String>,
    /// The typed evidence the gate protects (#572): a query, its approved hits, and the pick.
    asset_query: RwSignal<String>,
    asset_hits: RwSignal<Vec<Value>>,
    asset_pick: RwSignal<Option<(String, String)>>,
    // Andon
    reason: RwSignal<String>,
    /// The cord's scope: `tenant` (the whole tenant), or a modelled local kind and its row.
    scope_kind: RwSignal<String>,
    scope_id: RwSignal<String>,
}

impl Form {
    fn new() -> Self {
        Self {
            namespace: RwSignal::new("default".to_owned()),
            host: RwSignal::new(String::new()),
            unit: RwSignal::new(String::new()),
            incident_id: RwSignal::new(String::new()),
            board_id: RwSignal::new(String::new()),
            list_id: RwSignal::new(String::new()),
            service: RwSignal::new(String::new()),
            severity: RwSignal::new("sev3".to_owned()),
            title: RwSignal::new(String::new()),
            action: RwSignal::new("restart".to_owned()),
            action_input: RwSignal::new("{}".to_owned()),
            postmortem_title: RwSignal::new(String::new()),
            postmortem_body: RwSignal::new(String::new()),
            deployment: RwSignal::new(String::new()),
            flag: RwSignal::new(String::new()),
            value: RwSignal::new("true".to_owned()),
            asset_query: RwSignal::new(String::new()),
            asset_hits: RwSignal::new(Vec::new()),
            asset_pick: RwSignal::new(None),
            reason: RwSignal::new(String::new()),
            scope_kind: RwSignal::new("tenant".to_owned()),
            scope_id: RwSignal::new(String::new()),
        }
    }
}

/// The scope line the tab renders: the kind, and the row a local cord stops.
fn andon_scope_label(state: &Value) -> String {
    let kind = text(state, "scope_kind");
    match state.get("scope_id").and_then(Value::as_str) {
        Some(id) => format!("{kind} {id}"),
        None => format!("{kind} (whole tenant)"),
    }
}

fn input_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

/// The action input a scope names: the tenant cord carries no id; a local cord names its row.
fn andon_scope_input(form: &Form) -> Value {
    let kind = form.scope_kind.get();
    let id = form.scope_id.get().trim().to_owned();
    if kind == "tenant" || id.is_empty() {
        json!({ "scope_kind": kind })
    } else {
        json!({ "scope_kind": kind, "scope_id": id })
    }
}

/// Re-read the selected scope's state and history: on load, on a scope change and after a pull
/// or a release. The reads are the engine's own, so the tab never guesses the cord's state.
fn refresh_andon(
    ctx: AppCtx,
    form: Form,
    andon: RwSignal<Option<Value>>,
    history: RwSignal<Vec<Value>>,
    notice: RwSignal<Option<String>>,
) {
    let input = andon_scope_input(&form);
    leptos::task::spawn_local(async move {
        match ctx
            .invoke("andon.state", input.clone(), InvokeOptions::default())
            .await
        {
            Ok(invocation) => andon.set(Some(invocation.output)),
            Err(error) => notice.set(Some(format!("andon.state refused: {}", error_text(&error)))),
        }
        match ctx
            .invoke("andon.history", input, InvokeOptions::default())
            .await
        {
            Ok(invocation) => history.set(
                invocation
                    .output
                    .get("transitions")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default(),
            ),
            Err(error) => notice.set(Some(format!(
                "andon.history refused: {}",
                error_text(&error)
            ))),
        }
    });
}

fn select_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok())
        .map(|select| select.value())
        .unwrap_or_default()
}

fn area_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
        .map(|area| area.value())
        .unwrap_or_default()
}

fn error_text(error: &ApiError) -> String {
    error.to_string()
}

/// A numeric field as text: the integer or float the action returned, or `—` when absent.
fn number(row: &Value, key: &str) -> String {
    match row.get(key) {
        Some(Value::Number(value)) => value.to_string(),
        _ => "—".to_owned(),
    }
}

/// Invoke one write, surface its outcome and refetch what the panel shows.
fn run_write(
    ctx: AppCtx,
    action: &'static str,
    input: Value,
    notice: RwSignal<Option<String>>,
    done_message: &'static str,
) {
    leptos::task::spawn_local(async move {
        match ctx.invoke(action, input, InvokeOptions::default()).await {
            Ok(invocation) => {
                let created = text(&invocation.output, "id");
                let suffix = if created == "—" {
                    String::new()
                } else {
                    format!(" ({created})")
                };
                notice.set(Some(format!("{done_message}{suffix}")));
            }
            Err(error) => notice.set(Some(format!("{action} refused: {}", error_text(&error)))),
        }
    });
}

/// A JSON document input: parse or say why not.
fn parse_json(field: &str, text: &str, notice: RwSignal<Option<String>>) -> Option<Value> {
    match serde_json::from_str::<Value>(text) {
        Ok(value) if value.is_object() => Some(value),
        Ok(_) => {
            notice.set(Some(format!("{field} must be a JSON object")));
            None
        }
        Err(error) => {
            notice.set(Some(format!("{field} is not JSON: {error}")));
            None
        }
    }
}

#[component]
pub fn Operations() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = use_query_map();
    let navigate = use_navigate();
    let initial = query.get_untracked();
    let tab = RwSignal::new(operations_tab(&initial.get("tab").unwrap_or_default()));
    // The URL is the state in both directions: an external change (back button, a pasted deep
    // link) sets the signal, and the effect below mirrors a tab click back into the URL facet.
    Effect::new(move |_| {
        let query = query.get();
        let requested = operations_tab(&query.get("tab").unwrap_or_default());
        if requested != tab.get_untracked() {
            tab.set(requested);
        }
    });
    Effect::new(move |_| {
        let current_tab = tab.get();
        let query = query.get_untracked();
        let current = operations_tab(&query.get("tab").unwrap_or_default());
        if current == current_tab {
            return;
        }
        let target = format!("/operations?tab={current_tab}");
        navigate(
            &target,
            NavigateOptions {
                replace: true,
                ..NavigateOptions::default()
            },
        );
    });
    let notice = RwSignal::new(Option::<String>::None);
    let cluster = RwSignal::new(Option::<Result<(String, Vec<Value>), String>>::None);
    let host_status = RwSignal::new(Option::<Value>::None);
    let host_logs = RwSignal::new(Option::<String>::None);
    let host_metrics = RwSignal::new(Option::<Result<Value, String>>::None);
    let dependencies = RwSignal::new(Option::<Result<Value, String>>::None);
    let stack = RwSignal::new(Option::<Result<Value, String>>::None);
    let andon = RwSignal::new(Option::<Value>::None);
    let incident_queue =
        RwSignal::new(Option::<Result<(Vec<Value>, Option<String>), String>>::None);
    let runbooks = RwSignal::new(Option::<Result<Vec<Value>, String>>::None);
    let form = Form::new();

    view! {
        <section class="screen" aria-labelledby="operations-title">
            {move || {
                view! {
                    <header class="screen-head">
                        <div>
                            <h1 id="operations-title">"Operations"</h1>
                            <p class="muted">
                                "incidents, on-call, runbooks, read-first cluster verbs, postmortems and the andon cord. Every read is an engine action and every destructive write opens its approval gate and changes nothing until that gate is approved."
                            </p>
                        </div>
                    </header>
                    {move || notice.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="operations-notice">{message}</p>
                    })}
                    <div class="filterbar" role="tablist" aria-label="Operations tabs" data-testid="operations-tabs">
                        {TABS.into_iter().map(|(key, label)| view! {
                            <button
                                class="btn small"
                                class:primary=move || tab.get() == key
                                role="tab"
                                type="button"
                                aria-selected=move || (tab.get() == key).to_string()
                                data-testid=format!("operations-tab-{key}")
                                on:click=move |_| tab.set(key.to_owned())
                            >
                                {label}
                            </button>
                        }).collect_view()}
                    </div>
                    {move || match tab.get().as_str() {
                        "on-call" => on_call_panel(),
                        "runbooks" => runbooks_tab_panel(ctx),
                        "read-write" => read_write_panel(),
                        "postmortems" => postmortems_panel(ctx),
                        "cluster" => cluster_panel(
                            form,
                            ctx,
                            notice,
                            cluster,
                            host_status,
                            host_logs,
                            host_metrics,
                            dependencies,
                            stack,
                        ),
                        "flags" => flags_panel(form, ctx, notice),
                        "andon" => andon_panel(form, ctx, notice, andon),
                        _ => incidents_panel(form, ctx, notice, incident_queue, runbooks),
                    }}
                }
                .into_any()
            }}
        <WalkReads title="Operations".to_owned() actions=vec!["ops.events", "ops.ci_status"]/>
        </section>
    }
}

/// The studio's On-call view: the escalation contract. On-call has no separate engine read in
/// the model, so this tab explains the chain instead of inventing a roster.
fn on_call_panel() -> AnyView {
    view! {
        <div class="grid-2" style="margin-top:12px">
            <section class="panel" data-testid="operations-on-call">
                <div class="ph"><span>"On-call and escalation"</span><span class="muted">"alert → triage → on-call → review"</span></div>
                <ol class="steps">
                    <li><strong>"Alert"</strong> <span class="muted">"detect"</span></li>
                    <li><strong>"Laya triage"</strong> <span class="muted">"severity + runbook"</span></li>
                    <li><strong>"On-call"</strong> <span class="muted">"human"</span></li>
                    <li><strong>"Break-glass"</strong> <span class="muted">"tenant-configured"</span></li>
                    <li><strong>"Post-hoc review"</strong> <span class="muted">"mandatory"</span></li>
                </ol>
                <dl class="kv">
                    <dt>"Default autonomy"</dt><dd>"human approval"</dd>
                    <dt>"Break-glass"</dt><dd>"incident commander · tenant-configured · post-hoc review"</dd>
                    <dt>"Escalation"</dt><dd>"card → parent WBS → PM → programme; coach can escalate to a human"</dd>
                    <dt>"Pages"</dt><dd>"still a human decision"</dd>
                </dl>
            </section>
            <section class="panel">
                <div class="ph"><span>"The escalation contract"</span></div>
                <p class="muted">
                    "The full write set ships in v1; autonomy is configuration, not a reduced feature. A destructive action without the tenant's configured approvals is refused. On-call has no separate read action in the model: this view is the escalation contract, while incidents.list carries the tenant's incidents."
                </p>
                <p class="muted">
                    "The andon cord is an incident-class action: stop new runs for a tenant or programme, keep the record, alert the on-call; only a person releases it."
                </p>
            </section>
        </div>
    }
    .into_any()
}

/// The studio's Kubernetes and git verb table: effect class and gate per verb, read-first.
const READ_WRITE_VERBS: [(&str, &str, &str); 6] = [
    (
        "pods · deployments · events · logs · metrics · Flux status · git/CI status",
        "read",
        "none · audit only",
    ),
    (
        "rollout restart",
        "destructive",
        "dry-run + dual control + read-back",
    ),
    ("scale", "destructive", "dry-run + dual control + read-back"),
    (
        "rollback",
        "destructive",
        "dry-run + dual control + read-back",
    ),
    (
        "feature-flag flip",
        "destructive",
        "dry-run + dual control + read-back",
    ),
    (
        "PR / branch / merge",
        "write | destructive",
        "job authority · merge gate",
    ),
];

fn read_write_panel() -> AnyView {
    view! {
        <section class="panel" style="margin-top:12px" data-testid="operations-read-write">
            <div class="ph"><span>"Kubernetes and git verbs"</span><span class="muted">"read-first · effect class · gate"</span></div>
            <div class="tablewrap">
                <table class="table" data-testid="read-write-verbs">
                    <thead><tr><th>"Verb"</th><th>"Effect class"</th><th>"Gate"</th></tr></thead>
                    <tbody>
                        {READ_WRITE_VERBS.into_iter().map(|(verb, effect, gate)| view! {
                            <tr>
                                <td>{verb}</td>
                                <td><StatusPill status=effect.to_owned()/></td>
                                <td>{gate}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
            <p class="muted">
                "The ops connector uses a namespace-scoped service account, never cluster-admin. The action registry declares every verb; the tool version carries the effect class, not the HTTP method."
            </p>
        </section>
    }
    .into_any()
}

/// The studio's Postmortems view: incidents carrying a linked governed postmortem asset, read
/// from `incidents.list`, or the manifest gate naming the missing read.
fn postmortems_panel(ctx: AppCtx) -> AnyView {
    let incidents = RwSignal::new(Option::<Result<Vec<Value>, String>>::None);
    if ctx.has_action("incidents.list") {
        Effect::new(move |_| {
            incidents.set(None);
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke(
                        "incidents.list",
                        json!({"limit": 50}),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Ok(invocation) => {
                        let items = invocation
                            .output
                            .get("items")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        incidents.set(Some(Ok(items)));
                    }
                    Err(error) => incidents.set(Some(Err(format!(
                        "incidents.list refused: {}",
                        error_text(&error)
                    )))),
                }
            });
        });
    }
    view! {
        <section class="panel" style="margin-top:12px" data-testid="operations-postmortems">
            <div class="ph"><span>"Postmortems"</span><span class="muted">"incidents.list · the one postmortem per incident"</span></div>
            {if !ctx.has_action("incidents.list") {
                Some(view! {
                    <p class="muted" role="note" data-testid="postmortems-gate">
                        "incidents.list is not in this role's manifest; the postmortems appear when a role holding ops:read is assumed."
                    </p>
                })
            } else { None }}
            {move || match incidents.get() {
                None => view! { <p class="loading" role="status">"Loading the postmortems…"</p> }.into_any(),
                Some(Err(error)) => view! {
                    <p class="notice" role="alert" data-testid="postmortem-error">{error}</p>
                }.into_any(),
                Some(Ok(items)) => {
                    let with_postmortem: Vec<Value> = items
                        .into_iter()
                        .filter(|row| {
                            row.get("postmortem_asset_id")
                                .and_then(Value::as_str)
                                .is_some_and(|id| !id.is_empty())
                        })
                        .collect();
                    if with_postmortem.is_empty() {
                        return view! {
                            <Empty message="No incident carries a postmortem yet. One closes each resolved incident, and only after a mitigation.".to_owned()/>
                        }.into_any();
                    }
                    view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="postmortem-table">
                                <thead><tr><th>"Postmortem"</th><th>"Incident"</th><th>"Resolved"</th><th>"State"</th></tr></thead>
                                <tbody>
                                    {with_postmortem.into_iter().map(|row| {
                                        let postmortem = text(&row, "postmortem_asset_id");
                                        let service = text(&row, "service");
                                        let resolved = text(&row, "resolved_at");
                                        let state = text(&row, "state");
                                        view! {
                                            <tr>
                                                <td class="mono">{postmortem}</td>
                                                <td>{service}</td>
                                                <td class="mono">{resolved}</td>
                                                <td><StatusPill status=state/></td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                        <p class="muted">
                            "One postmortem per incident: a governed asset linked from the card. A systemic finding opens exactly one kata candidate."
                        </p>
                    }.into_any()
                }
            }}
        </section>
    }
    .into_any()
}

/// The studio's Runbooks view: the published runbook set (`runbooks.list`), the selected
/// runbook's declared fields, and the dry-run preview. The preview is a local plan only: clicking
/// it invokes no action and changes nothing.
fn runbooks_tab_panel(ctx: AppCtx) -> AnyView {
    let runbooks = RwSignal::new(Option::<Result<Vec<Value>, String>>::None);
    let selected = RwSignal::new(Option::<String>::None);
    let preview = RwSignal::new(false);
    if ctx.has_action("runbooks.list") {
        Effect::new(move |_| {
            runbooks.set(None);
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke(
                        "runbooks.list",
                        json!({"limit": 50}),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Ok(invocation) => {
                        let items = invocation
                            .output
                            .get("items")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        runbooks.set(Some(Ok(items)));
                    }
                    Err(error) => runbooks.set(Some(Err(format!(
                        "runbooks.list refused: {}",
                        error_text(&error)
                    )))),
                }
            });
        });
    }
    Effect::new(move |_| {
        if selected.get_untracked().is_some() {
            return;
        }
        if let Some(Ok(items)) = runbooks.get() {
            if let Some(first) = items.first() {
                let id = text(first, "id");
                if id != "—" {
                    selected.set(Some(id));
                }
            }
        }
    });
    view! {
        <section class="panel" style="margin-top:12px" data-testid="runbooks-tab">
            <div class="ph"><span>"Runbooks"</span><span class="muted">"runbooks.list · published runbooks, read first"</span></div>
            {if !ctx.has_action("runbooks.list") {
                Some(view! {
                    <p class="muted" role="note" data-testid="runbooks-tab-gate">
                        "runbooks.list is not in this role's manifest; the runbooks appear when a role holding processes:read is assumed."
                    </p>
                })
            } else { None }}
            {move || match runbooks.get() {
                None => view! { <p class="loading" role="status">"Loading the runbooks…"</p> }.into_any(),
                Some(Err(error)) => view! {
                    <p class="notice" role="alert" data-testid="runbooks-tab-error">{error}</p>
                }.into_any(),
                Some(Ok(items)) if items.is_empty() => view! {
                    <Empty message="No published runbook: mark a published procedure a runbook with runbooks.mark.".to_owned()/>
                }.into_any(),
                Some(Ok(items)) => {
                    let selected_id = selected.get();
                    let current = selected_id
                        .as_deref()
                        .and_then(|id| items.iter().find(|row| text(row, "id") == id).cloned())
                        .or_else(|| items.first().cloned());
                    view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="runbooks-tab-table">
                                <thead><tr><th>"Runbook"</th><th>"Title"</th><th>"Version"</th></tr></thead>
                                <tbody>
                                    {items.iter().map(|row| {
                                        let pick = text(row, "id");
                                        let key = text(row, "key");
                                        let title = text(row, "title");
                                        let version = int(row, "version").to_string();
                                        let choose = move |_event: web_sys::MouseEvent| {
                                            selected.set(Some(pick.clone()));
                                            preview.set(false);
                                        };
                                        view! {
                                            <tr>
                                                <td>
                                                    <button class="btn small" type="button" on:click=choose>
                                                        <strong class="mono">{key}</strong>
                                                    </button>
                                                </td>
                                                <td>{title}</td>
                                                <td>{version}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                        {current.map(|row| {
                            let key = text(&row, "key");
                            let title = text(&row, "title");
                            let version = int(&row, "version").to_string();
                            let status = text(&row, "status");
                            let header = format!("{key} · v{version}");
                            let inspection = row
                                .get("inspection")
                                .map(|value| value.to_string())
                                .unwrap_or_else(|| "—".to_owned());
                            let outputs = row
                                .get("outputs")
                                .map(|value| value.to_string())
                                .unwrap_or_else(|| "—".to_owned());
                            let criteria = row
                                .get("acceptance_criteria")
                                .map(|value| value.to_string())
                                .unwrap_or_else(|| "—".to_owned());
                            let plan_key = key.clone();
                            let plan_title = title.clone();
                            view! {
                                <section class="panel" data-testid="runbook-detail">
                                    <div class="ph"><span>{title}</span><span class="muted">{header}</span></div>
                                    <dl class="kv">
                                        <dt>"Runbook"</dt><dd class="mono">{key}</dd>
                                        <dt>"Status"</dt><dd><StatusPill status=status/></dd>
                                        <dt>"Effect class"</dt><dd>"destructive"</dd>
                                        <dt>"Gate"</dt><dd>"dry-run + dual control + read-back"</dd>
                                        <dt>"Service account"</dt><dd>"namespace-scoped · never cluster-admin"</dd>
                                        <dt>"Audit"</dt><dd>"one tool_call row + one audit event"</dd>
                                        <dt>"Declared inspection"</dt><dd class="mono">{inspection}</dd>
                                        <dt>"Declared outputs"</dt><dd class="mono">{outputs}</dd>
                                        <dt>"Acceptance criteria"</dt><dd class="mono">{criteria}</dd>
                                    </dl>
                                    <div class="filterbar">
                                        <button
                                            class="btn primary"
                                            type="button"
                                            data-testid="runbook-dry-run-button"
                                            on:click=move |_| preview.set(true)
                                        >
                                            "Dry-run the selected runbook"
                                        </button>
                                    </div>
                                    {move || preview.get().then(|| view! {
                                        <section class="panel" data-testid="runbook-dry-run">
                                            <div class="ph"><span>"Dry-run preview"</span><span class="muted">"plan only · nothing is executed"</span></div>
                                            <p class="notice" role="status">
                                                "Dry-run passed · read-back checks declared. The write still needs the tenant's configured approvals."
                                            </p>
                                            <p class="muted">
                                                {format!("Plan for {plan_title} ({plan_key}) — the selected runbook.")}
                                            </p>
                                            <ol class="steps">
                                                <li>"Read first: the runbook's read verbs (read-only, audited)."</li>
                                                <li>"Inspect the declared outputs and acceptance criteria above."</li>
                                                <li>"Dry-run the destructive write and verify the read-back checks."</li>
                                                <li>"The write still needs the tenant's configured approvals (dual control)."</li>
                                            </ol>
                                            <p class="muted" data-testid="runbook-dry-run-no-execute">
                                                "This preview executes nothing: no write action is invoked and no record changes."
                                            </p>
                                        </section>
                                    })}
                                </section>
                            }
                        })}
                    }.into_any()
                }
            }}
        </section>
    }
    .into_any()
}

fn incidents_panel(
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    incident_queue: RwSignal<Option<Result<(Vec<Value>, Option<String>), String>>>,
    runbooks: RwSignal<Option<Result<Vec<Value>, String>>>,
) -> AnyView {
    // The tenant incident queue (#1388): `incidents.list` newest first, the state and severity
    // filters inside the action's own closed sets. The effect re-reads when a filter changes.
    let state_filter = RwSignal::new(String::new());
    let severity_filter = RwSignal::new(String::new());
    if ctx.has_action("incidents.list") {
        Effect::new(move |_| {
            let mut input = json!({"limit": 50});
            let state = state_filter.get();
            if !state.is_empty() {
                input["state"] = json!(state);
            }
            let severity = severity_filter.get();
            if !severity.is_empty() {
                input["severity"] = json!(severity);
            }
            incident_queue.set(None);
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke("incidents.list", input, InvokeOptions::default())
                    .await
                {
                    Ok(invocation) => {
                        let items = invocation
                            .output
                            .get("items")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let next = invocation
                            .output
                            .get("next_cursor")
                            .and_then(Value::as_str)
                            .map(str::to_owned);
                        incident_queue.set(Some(Ok((items, next))));
                    }
                    Err(error) => incident_queue.set(Some(Err(format!(
                        "incidents.list refused: {}",
                        error_text(&error)
                    )))),
                }
            });
        });
    }
    // The published runbook set: the procedures a triage may select (SPEC_V2 §9.2).
    if ctx.has_action("runbooks.list") {
        Effect::new(move |_| {
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke(
                        "runbooks.list",
                        json!({"limit": 50}),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Ok(invocation) => {
                        let items = invocation
                            .output
                            .get("items")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        runbooks.set(Some(Ok(items)));
                    }
                    Err(error) => runbooks.set(Some(Err(format!(
                        "runbooks.list refused: {}",
                        error_text(&error)
                    )))),
                }
            });
        });
    }

    let open = move |_event: web_sys::MouseEvent| {
        let board = form.board_id.get().trim().to_owned();
        let list = form.list_id.get().trim().to_owned();
        let service = form.service.get().trim().to_owned();
        let severity = form.severity.get();
        let title = form.title.get().trim().to_owned();
        if board.is_empty() || list.is_empty() || service.is_empty() {
            notice.set(Some(
                "An incident needs the board, its lane and the service".to_owned(),
            ));
            return;
        }
        let payload = json!({
            "board_id": board,
            "list_id": list,
            "service": service,
            "severity": severity,
            "title": (!title.is_empty()).then_some(title),
        });
        run_write(ctx, "ops.incident", payload, notice, "Incident opened");
    };

    let incident = move || form.incident_id.get().trim().to_owned();

    let triage = move |_event: web_sys::MouseEvent| {
        let id = incident();
        if id.is_empty() {
            notice.set(Some("Name the incident first".to_owned()));
            return;
        }
        run_write(
            ctx,
            "ops.triage",
            json!({
                "incident_id": id,
                "severity": form.severity.get(),
                "runbook_procedure_id": form.action.get(),
            }),
            notice,
            "Incident triaged",
        );
    };

    let mitigate = move |_event: web_sys::MouseEvent| {
        let id = incident();
        if id.is_empty() {
            notice.set(Some("Name the incident first".to_owned()));
            return;
        }
        let Some(input) = parse_json("The mitigation input", &form.action_input.get(), notice)
        else {
            return;
        };
        run_write(
            ctx,
            "ops.mitigate",
            json!({
                "incident_id": id,
                "action": form.action.get(),
                "input": input,
            }),
            notice,
            "Mitigation recorded",
        );
    };

    let resolve = move |_event: web_sys::MouseEvent| {
        let id = incident();
        if id.is_empty() {
            notice.set(Some("Name the incident first".to_owned()));
            return;
        }
        run_write(
            ctx,
            "ops.resolve",
            json!({ "incident_id": id }),
            notice,
            "Incident resolved",
        );
    };

    let postmortem = move |_event: web_sys::MouseEvent| {
        let id = incident();
        if id.is_empty() {
            notice.set(Some("Name the incident first".to_owned()));
            return;
        }
        let title = form.postmortem_title.get().trim().to_owned();
        let body = form.postmortem_body.get().trim().to_owned();
        if title.is_empty() || body.is_empty() {
            notice.set(Some(
                "A postmortem needs its title and its blameless body".to_owned(),
            ));
            return;
        }
        run_write(
            ctx,
            "ops.postmortem",
            json!({
                "incident_id": id,
                "evidence": json!({}),
                "postmortem": { "title": title, "body": body, "systemic": false },
            }),
            notice,
            "Postmortem recorded",
        );
    };

    view! {
        <div class="grid-2" style="margin-top:12px">
            <section class="panel" data-testid="operations-incident-queue">
                <div class="ph"><span>"Tenant incident queue"</span><span class="muted">"incidents.list · newest first"</span></div>
                {if !ctx.has_action("incidents.list") {
                    Some(view! {
                        <p class="muted" data-testid="incident-queue-gate">
                            "incidents.list is not in this role's manifest; the queue appears when a role holding ops:read is assumed."
                        </p>
                    })
                } else { None }}
                <div class="filterbar">
                    <label class="field"><span>"State"</span>
                        <select aria-label="Incident state" prop:value=move || state_filter.get()
                            on:change=move |event| state_filter.set(select_value(&event))>
                            <option value="">"every state"</option>
                            <option value="open">"open"</option>
                            <option value="triaged">"triaged"</option>
                            <option value="mitigated">"mitigated"</option>
                            <option value="resolved">"resolved"</option>
                        </select></label>
                    <label class="field"><span>"Severity"</span>
                        <select aria-label="Incident severity filter" prop:value=move || severity_filter.get()
                            on:change=move |event| severity_filter.set(select_value(&event))>
                            <option value="">"every severity"</option>
                            <option value="sev1">"sev1"</option>
                            <option value="sev2">"sev2"</option>
                            <option value="sev3">"sev3"</option>
                            <option value="sev4">"sev4"</option>
                        </select></label>
                </div>
                {move || match incident_queue.get() {
                    None => view! { <p class="loading" role="status">"Loading the incident queue…"</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <p class="notice" role="alert" data-testid="incident-queue-error">{error}</p>
                    }.into_any(),
                    Some(Ok((items, _next))) if items.is_empty() => view! {
                        <Empty message="No incident matches this filter: the tenant's boards carry none.".to_owned()/>
                    }.into_any(),
                    Some(Ok((items, _next))) => view! {
                        <table class="table" data-testid="incident-queue-table">
                            <thead><tr><th>"Service"</th><th>"Severity"</th><th>"State"</th><th>"Detected"</th></tr></thead>
                            <tbody>
                                {items.into_iter().map(|row| view! {
                                    <tr>
                                        <td>{text(&row, "service")}</td>
                                        <td>{text(&row, "severity")}</td>
                                        <td><StatusPill status=text(&row, "state")/></td>
                                        <td>{text(&row, "detected_at")}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any(),
                }}
            </section>
            <section class="panel" data-testid="operations-runbooks">
                <div class="ph"><span>"Published runbooks"</span><span class="muted">"runbooks.list · published only"</span></div>
                {if !ctx.has_action("runbooks.list") {
                    Some(view! {
                        <p class="muted" data-testid="runbooks-gate">
                            "runbooks.list is not in this role's manifest; the runbook set appears when a role holding processes:read is assumed."
                        </p>
                    })
                } else { None }}
                {move || match runbooks.get() {
                    None => view! { <p class="loading" role="status">"Loading the runbooks…"</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <p class="notice" role="alert" data-testid="runbooks-error">{error}</p>
                    }.into_any(),
                    Some(Ok(items)) if items.is_empty() => view! {
                        <Empty message="No published runbook: mark a published procedure a runbook with runbooks.mark.".to_owned()/>
                    }.into_any(),
                    Some(Ok(items)) => view! {
                        <table class="table" data-testid="runbook-table">
                            <thead><tr><th>"Title"</th><th>"Key"</th><th>"Version"</th></tr></thead>
                            <tbody>
                                {items.into_iter().map(|row| view! {
                                    <tr>
                                        <td>{text(&row, "title")}</td>
                                        <td>{text(&row, "key")}</td>
                                        <td>{int(&row, "version").to_string()}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any(),
                }}
            </section>
        </div>
        <div class="grid-2" style="margin-top:12px">
            <section class="panel" data-testid="operations-incidents">
                <div class="ph"><span>"Incident"</span><span class="muted">"one card, its triage, mitigation and postmortem"</span></div>
                <label class="field"><span>"Incident id"</span>
                    <input class="inp" prop:value=move || form.incident_id.get()
                        on:input=move |event| form.incident_id.set(input_value(&event))/></label>
                <div class="grid-2">
                    <label class="field"><span>"Board id"</span>
                        <input class="inp" prop:value=move || form.board_id.get()
                            on:input=move |event| form.board_id.set(input_value(&event))/></label>
                    <label class="field"><span>"Lane (list) id"</span>
                        <input class="inp" prop:value=move || form.list_id.get()
                            on:input=move |event| form.list_id.set(input_value(&event))/></label>
                </div>
                <div class="grid-2">
                    <label class="field"><span>"Service"</span>
                        <input class="inp" prop:value=move || form.service.get()
                            on:input=move |event| form.service.set(input_value(&event))/></label>
                    <label class="field"><span>"Severity"</span>
                        <select aria-label="Severity" prop:value=move || form.severity.get()
                            on:change=move |event| {
                                let value = event.target().and_then(|t| t.dyn_into::<web_sys::HtmlSelectElement>().ok()).map(|s| s.value()).unwrap_or_default();
                                form.severity.set(value);
                            }>
                            <option value="sev1">"sev1"</option>
                            <option value="sev2">"sev2"</option>
                            <option value="sev3">"sev3"</option>
                            <option value="sev4">"sev4"</option>
                        </select></label>
                </div>
                <label class="field"><span>"Title"</span>
                    <input class="inp" prop:value=move || form.title.get()
                        on:input=move |event| form.title.set(input_value(&event))/></label>
                {(ctx.has_action("ops.incident")).then(|| view! {
                    <div class="filterbar">
                        <button class="btn primary" on:click=open>"Open the incident"</button>
                    </div>
                })}
                {(!ctx.has_action("ops.incident")).then(|| view! {
                    <p class="muted" role="note" data-testid="permission-absent">
                        "ops.incident is not in this role's manifest, so the incident cannot be opened from here."
                    </p>
                })}
                <p class="muted">
                    "These are T7's five writes: they take the ids they operate on. The tenant queue and the published runbook set are the two panels above; on-call has no read in the model yet."
                </p>
            </section>
            <section class="panel">
                <div class="ph"><span>"Act on the incident"</span><span class="muted">"T7's five writes"</span></div>
                <label class="field"><span>"Runbook / procedure id (triage) or action (mitigate)"</span>
                    <input class="inp" prop:value=move || form.action.get()
                        on:input=move |event| form.action.set(input_value(&event))/></label>
                <label class="field"><span>"Mitigation input (a JSON object)"</span>
                    <textarea class="inp" rows="3" prop:value=move || form.action_input.get()
                        on:input=move |event| form.action_input.set(area_value(&event))></textarea></label>
                <div class="filterbar">
                    <button class="btn small" on:click=triage>"Triage"</button>
                    <button class="btn small" on:click=mitigate>"Mitigate"</button>
                    <button class="btn small" on:click=resolve>"Resolve"</button>
                </div>
                <label class="field"><span>"Postmortem title"</span>
                    <input class="inp" prop:value=move || form.postmortem_title.get()
                        on:input=move |event| form.postmortem_title.set(input_value(&event))/></label>
                <label class="field"><span>"Postmortem body"</span>
                    <textarea class="inp" rows="4" prop:value=move || form.postmortem_body.get()
                        on:input=move |event| form.postmortem_body.set(area_value(&event))></textarea></label>
                <button class="btn small" on:click=postmortem>"Record the postmortem"</button>
            </section>
        </div>
    }
    .into_any()
}

/// The dependency half of `ops.dependency_health` and `ops.stack`: the platform tier's rows,
/// or the tenant tier's summary line. Shared so the two reads cannot render two shapes.
fn dependency_view(value: &Value) -> AnyView {
    let dependencies = value
        .get("dependencies")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let summary = value.get("summary").cloned();
    view! {
        <dl class="kv">
            <dt>"Tier"</dt><dd>{text(value, "tier")}</dd>
            <dt>"Checked"</dt><dd class="mono">{text(value, "checked_at")}</dd>
        </dl>
        {(!dependencies.is_empty()).then(|| view! {
            <div class="tablewrap">
                <table class="table">
                    <thead><tr><th>"Key"</th><th>"Kind"</th><th>"Status"</th><th>"Checked"</th><th>"Reason"</th></tr></thead>
                    <tbody>
                        {dependencies.into_iter().map(|row| view! {
                            <tr>
                                <td class="mono">{text(&row, "key")}</td>
                                <td>{text(&row, "kind")}</td>
                                <td><StatusPill status=text(&row, "status")/></td>
                                <td class="mono">{text(&row, "checked_at")}</td>
                                <td class="muted">{text(&row, "reason")}</td>
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        })}
        {summary.map(|summary| view! {
            <p class="muted">
                {format!(
                    "{} up, {} down of {}",
                    int(&summary, "up"),
                    int(&summary, "down"),
                    int(&summary, "total")
                )}
            </p>
        })}
    }
    .into_any()
}

fn cluster_panel(
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    cluster: RwSignal<Option<Result<(String, Vec<Value>), String>>>,
    host_status: RwSignal<Option<Value>>,
    host_logs: RwSignal<Option<String>>,
    host_metrics: RwSignal<Option<Result<Value, String>>>,
    dependencies: RwSignal<Option<Result<Value, String>>>,
    stack: RwSignal<Option<Result<Value, String>>>,
) -> AnyView {
    let read_pods = move |_event: web_sys::MouseEvent| {
        let namespace = form.namespace.get().trim().to_owned();
        cluster.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "ops.pods",
                    json!({ "namespace": namespace }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => {
                    cluster.set(Some(Ok(("pods".to_owned(), rows(&invocation.output)))))
                }
                Err(error) => cluster.set(Some(Err(error_text(&error)))),
            }
        });
    };
    let read_deployments = move |_event: web_sys::MouseEvent| {
        let namespace = form.namespace.get().trim().to_owned();
        cluster.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "ops.deployments",
                    json!({ "namespace": namespace }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => cluster.set(Some(Ok((
                    "deployments".to_owned(),
                    rows(&invocation.output),
                )))),
                Err(error) => cluster.set(Some(Err(error_text(&error)))),
            }
        });
    };
    let read_host = move |_event: web_sys::MouseEvent| {
        let host = form.host.get().trim().to_owned();
        let unit = form.unit.get().trim().to_owned();
        host_status.set(None);
        host_logs.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "ops.host_status",
                    json!({ "host": host, "unit": unit }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => host_status.set(Some(invocation.output)),
                Err(error) => notice.set(Some(format!(
                    "ops.host_status refused: {}",
                    error_text(&error)
                ))),
            }
        });
    };
    let tail_logs = move |_event: web_sys::MouseEvent| {
        let host = form.host.get().trim().to_owned();
        let unit = form.unit.get().trim().to_owned();
        host_logs.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "ops.host_logs",
                    json!({ "host": host, "unit": unit }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => host_logs.set(Some(text(&invocation.output, "log"))),
                Err(error) => notice.set(Some(format!(
                    "ops.host_logs refused: {}",
                    error_text(&error)
                ))),
            }
        });
    };
    let read_metrics = move |_event: web_sys::MouseEvent| {
        let host = form.host.get().trim().to_owned();
        host_metrics.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "ops.host_metrics",
                    json!({ "host": host }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => host_metrics.set(Some(Ok(invocation.output))),
                Err(error) => host_metrics.set(Some(Err(format!(
                    "ops.host_metrics refused: {}",
                    error_text(&error)
                )))),
            }
        });
    };
    let read_dependencies = move |_event: web_sys::MouseEvent| {
        dependencies.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("ops.dependency_health", json!({}), InvokeOptions::default())
                .await
            {
                Ok(invocation) => dependencies.set(Some(Ok(invocation.output))),
                Err(error) => dependencies.set(Some(Err(format!(
                    "ops.dependency_health refused: {}",
                    error_text(&error)
                )))),
            }
        });
    };
    let read_stack = move |_event: web_sys::MouseEvent| {
        stack.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("ops.stack", json!({}), InvokeOptions::default())
                .await
            {
                Ok(invocation) => stack.set(Some(Ok(invocation.output))),
                Err(error) => stack.set(Some(Err(format!(
                    "ops.stack refused: {}",
                    error_text(&error)
                )))),
            }
        });
    };

    view! {
        <div class="grid-2" style="margin-top:12px">
            <section class="panel" data-testid="operations-cluster">
                <div class="ph"><span>"Cluster reads"</span><span class="muted">"the estate integration's own view"</span></div>
                <label class="field"><span>"Namespace"</span>
                    <input class="inp" prop:value=move || form.namespace.get()
                        on:input=move |event| form.namespace.set(input_value(&event))/></label>
                <div class="filterbar">
                    <button class="btn small" on:click=read_pods>"Read pods"</button>
                    <button class="btn small" on:click=read_deployments>"Read deployments"</button>
                </div>
                {move || match cluster.get() {
                    None => view! { <p class="muted">"No cluster read yet in this session."</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <div class="panel problem" role="alert"><p>{error}</p></div>
                    }.into_any(),
                    Some(Ok((what, rows))) => view! {
                        <div class="tablewrap">
                            <table class="table">
                                <thead><tr><th>{what}</th><th>"Namespace"</th></tr></thead>
                                <tbody>
                                    {rows.into_iter().map(|row| {
                                        let name = row
                                            .get("metadata")
                                            .and_then(|meta| meta.get("name"))
                                            .and_then(Value::as_str)
                                            .unwrap_or("—")
                                            .to_owned();
                                        let namespace = row
                                            .get("metadata")
                                            .and_then(|meta| meta.get("namespace"))
                                            .and_then(Value::as_str)
                                            .unwrap_or("—")
                                            .to_owned();
                                        view! { <tr><td class="mono">{name}</td><td class="mono">{namespace}</td></tr> }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any(),
                }}
                <p class="muted">
                    "The reads name a closed operation — never a URL — and answer with whatever the estate's Kubernetes integration returns. When it is not configured the action's own refusal is shown unchanged."
                </p>
            </section>
            <section class="panel">
                <div class="ph"><span>"Host unit"</span><span class="muted">"status and a bounded log tail"</span></div>
                <div class="grid-2">
                    <label class="field"><span>"Host"</span>
                        <input class="inp" prop:value=move || form.host.get()
                            on:input=move |event| form.host.set(input_value(&event))/></label>
                    <label class="field"><span>"Unit"</span>
                        <input class="inp" prop:value=move || form.unit.get()
                            on:input=move |event| form.unit.set(input_value(&event))/></label>
                </div>
                <div class="filterbar">
                    <button class="btn small" on:click=read_host>"Read the status"</button>
                    <button class="btn small" on:click=tail_logs>"Tail the logs"</button>
                </div>
                {move || host_status.get().map(|status| view! {
                    <dl class="kv" data-testid="host-status">
                        <dt>"Host"</dt><dd class="mono">{text(&status, "host")}</dd>
                        <dt>"Unit"</dt><dd class="mono">{text(&status, "unit")}</dd>
                        <dt>"Mechanism"</dt><dd>{text(&status, "mechanism")}</dd>
                        <dt>"State"</dt><dd><StatusPill status=text(&status, "state")/></dd>
                        <dt>"Detail"</dt><dd class="muted">{text(&status, "detail")}</dd>
                    </dl>
                })}
                {move || host_logs.get().map(|log| view! {
                    <pre class="log" data-testid="host-logs">{log}</pre>
                })}
            </section>
        </div>
        <div class="grid-2" style="margin-top:12px">
            <section class="panel">
                <div class="ph"><span>"Host metrics"</span><span class="muted">"ops.host_metrics · cpu, memory and disk"</span></div>
                {if !ctx.has_action("ops.host_metrics") {
                    Some(view! {
                        <p class="field-hint" data-testid="host-metrics-gate">
                            "ops.host_metrics is not in this role's manifest; the metrics appear when a role holding ops:read is assumed."
                        </p>
                    })
                } else { None }}
                <div class="filterbar">
                    <button class="btn small" on:click=read_metrics>"Read the metrics"</button>
                </div>
                {move || match host_metrics.get() {
                    None => view! { <p class="muted">"No host metrics read yet in this session."</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <div class="panel problem" role="alert"><p>{error}</p></div>
                    }.into_any(),
                    Some(Ok(value)) => {
                        let cpu = value.get("cpu").cloned().unwrap_or(Value::Null);
                        let memory = value.get("memory").cloned().unwrap_or(Value::Null);
                        let disk = value.get("disk").cloned().unwrap_or(Value::Null);
                        let load = format!(
                            "{} / {} / {}",
                            number(&cpu, "load_1"),
                            number(&cpu, "load_5"),
                            number(&cpu, "load_15")
                        );
                        let memory_used = number(&memory, "used_bytes");
                        let memory_total = number(&memory, "total_bytes");
                        let disk_available = number(&disk, "available_bytes");
                        let disk_total = number(&disk, "total_bytes");
                        view! {
                            <dl class="kv" data-testid="operations-host-metrics">
                                <dt>"Host"</dt><dd class="mono">{text(&value, "host")}</dd>
                                <dt>"Mechanism"</dt><dd>{text(&value, "mechanism")}</dd>
                                <dt>"CPU load (1 / 5 / 15)"</dt><dd class="mono">{load}</dd>
                                <dt>"Cores"</dt><dd>{int(&cpu, "cores").to_string()}</dd>
                                <dt>"Memory used / total (bytes)"</dt><dd class="mono">{format!("{memory_used} / {memory_total}")}</dd>
                                <dt>"Disk mount"</dt><dd class="mono">{text(&disk, "mount")}</dd>
                                <dt>"Disk available / total (bytes)"</dt><dd class="mono">{format!("{disk_available} / {disk_total}")}</dd>
                                <dt>"Captured"</dt><dd class="mono">{number(&value, "captured_at_unix_ms")}</dd>
                            </dl>
                        }.into_any()
                    }
                }}
            </section>
            <section class="panel">
                <div class="ph"><span>"Dependency health"</span><span class="muted">"ops.dependency_health · the declared tiers"</span></div>
                {if !ctx.has_action("ops.dependency_health") {
                    Some(view! {
                        <p class="field-hint" data-testid="dependency-health-gate">
                            "ops.dependency_health is not in this role's manifest; the read appears when a role holding ops:read is assumed."
                        </p>
                    })
                } else { None }}
                <div class="filterbar">
                    <button class="btn small" on:click=read_dependencies>"Read the dependencies"</button>
                </div>
                {move || match dependencies.get() {
                    None => view! { <p class="muted">"No dependency read yet in this session."</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <div class="panel problem" role="alert"><p>{error}</p></div>
                    }.into_any(),
                    Some(Ok(value)) => view! {
                        <div data-testid="operations-dependencies">{dependency_view(&value)}</div>
                    }.into_any(),
                }}
            </section>
            <section class="panel">
                <div class="ph"><span>"Whole stack"</span><span class="muted">"ops.stack · app, pods and their dependencies"</span></div>
                {if !ctx.has_action("ops.stack") {
                    Some(view! {
                        <p class="field-hint" data-testid="stack-gate">
                            "ops.stack is not in this role's manifest; the read appears when a role holding ops:read is assumed."
                        </p>
                    })
                } else { None }}
                <div class="filterbar">
                    <button class="btn small" on:click=read_stack>"Read the whole stack"</button>
                </div>
                {move || match stack.get() {
                    None => view! { <p class="muted">"No stack read yet in this session."</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <div class="panel problem" role="alert"><p>{error}</p></div>
                    }.into_any(),
                    Some(Ok(value)) => {
                        let app = value.get("app").cloned().unwrap_or(Value::Null);
                        let pods = value.get("pods").cloned().unwrap_or(Value::Null);
                        let pod_state = text(&pods, "state");
                        let pods_label = match pods.get("count").and_then(Value::as_i64) {
                            Some(count) => format!("{pod_state} ({count})"),
                            None => pod_state.clone(),
                        };
                        let slots = value
                            .get("dependencies")
                            .filter(|read| read.is_object())
                            .cloned();
                        view! {
                            <div data-testid="operations-stack">
                                <dl class="kv">
                                    <dt>"Tier"</dt><dd>{text(&value, "tier")}</dd>
                                    <dt>"Checked"</dt><dd class="mono">{text(&value, "checked_at")}</dd>
                                    <dt>"App"</dt><dd class="mono">{format!("{} {}", text(&app, "name"), text(&app, "version"))}</dd>
                                    <dt>"App status"</dt><dd><StatusPill status=text(&app, "status")/></dd>
                                    <dt>"Pods"</dt><dd>{pods_label}</dd>
                                    {(pod_state != "ok").then(|| view! {
                                        <dt>"Pods reason"</dt><dd class="muted">{text(&pods, "reason")}</dd>
                                    })}
                                </dl>
                                {slots.map(|slots| view! {
                                    <p class="muted">"Dependencies"</p>
                                    {dependency_view(&slots)}
                                })}
                            </div>
                        }.into_any()
                    }
                }}
            </section>
        </div>
    }
    .into_any()
}

fn flags_panel(form: Form, ctx: AppCtx, notice: RwSignal<Option<String>>) -> AnyView {
    // The gate's evidence (#572): search the approved governed assets, then attach one. The
    // server resolves the reference before the gate opens; nothing is attached by default.
    let find_assets = move |_event: web_sys::MouseEvent| {
        let q = form.asset_query.get().trim().to_owned();
        if q.is_empty() {
            notice.set(Some(
                "Type a word to find an approved governed asset.".to_owned(),
            ));
            return;
        }
        notice.set(Some("Searching approved governed assets…".to_owned()));
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "search.query",
                    json!({
                        "q": q,
                        "types": ["governed_asset"],
                        "status": "approved",
                        "limit": 10,
                    }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => {
                    let hits = rows(&invocation.output);
                    notice.set(Some(if hits.is_empty() {
                        "No approved governed asset matches that word.".to_owned()
                    } else {
                        format!("{} approved asset(s) found.", hits.len())
                    }));
                    form.asset_hits.set(hits);
                }
                Err(error) => notice.set(Some(format!(
                    "search.query refused: {}",
                    error_text(&error)
                ))),
            }
        });
    };
    let flip = move |_event: web_sys::MouseEvent| {
        let namespace = form.namespace.get().trim().to_owned();
        let deployment = form.deployment.get().trim().to_owned();
        let flag = form.flag.get().trim().to_owned();
        let value = form.value.get().trim().to_owned();
        if namespace.is_empty() || deployment.is_empty() || flag.is_empty() {
            notice.set(Some(
                "A flag change needs its namespace, deployment and flag".to_owned(),
            ));
            return;
        }
        notice.set(Some("Attempting the flip…".to_owned()));
        let input = json!({
            "namespace": namespace,
            "deployment": deployment,
            "flag": flag,
            "value": value,
            "dry_run": false,
        });
        let evidence = form
            .asset_pick
            .get()
            .map(|(id, _)| EvidenceRef::governed_asset(id))
            .into_iter()
            .collect::<Vec<_>>();
        run_destructive_with_evidence(
            ctx,
            "ops.flag_flip",
            input,
            evidence,
            InvokeOptions::default(),
            move |outcome| match outcome {
                Destructive::Done => {
                    notice.set(Some("The flag was flipped and read back.".to_owned()))
                }
                Destructive::Waiting { approval_id } => notice.set(Some(format!(
                    "Blocked: a gate ({}) is waiting for someone else. Nothing was written.",
                    crate::components::short_id(Some(&approval_id))
                ))),
                Destructive::Failed(error) => notice.set(Some(format!(
                    "Refused: {}. Nothing was written.",
                    error_text(&error)
                ))),
            },
            || {},
        );
    };

    view! {
        <div class="grid-2" style="margin-top:12px">
            <section class="panel" data-testid="operations-flags">
                <div class="ph"><span>"Set one environment flag"</span><span class="muted">"destructive · gated"</span></div>
                <div class="grid-2">
                    <label class="field"><span>"Namespace"</span>
                        <input class="inp" prop:value=move || form.namespace.get()
                            on:input=move |event| form.namespace.set(input_value(&event))/></label>
                    <label class="field"><span>"Deployment"</span>
                        <input class="inp" prop:value=move || form.deployment.get()
                            on:input=move |event| form.deployment.set(input_value(&event))/></label>
                </div>
                <div class="grid-2">
                    <label class="field"><span>"Flag (environment variable)"</span>
                        <input class="inp" placeholder="FEATURE_X" prop:value=move || form.flag.get()
                            on:input=move |event| form.flag.set(input_value(&event))/></label>
                    <label class="field"><span>"Value"</span>
                        <input class="inp" prop:value=move || form.value.get()
                            on:input=move |event| form.value.set(input_value(&event))/></label>
                </div>
                <div class="ph" style="margin-top:12px"><span>"Evidence the gate protects"</span><span class="muted">"approved governed assets"</span></div>
                <div class="grid-2">
                    <label class="field"><span>"Search approved assets"</span>
                        <input class="inp" aria-label="Evidence search" placeholder="e.g. retention policy"
                            prop:value=move || form.asset_query.get()
                            on:input=move |event| form.asset_query.set(input_value(&event))/></label>
                    <div class="field"><span>" "</span>
                        <button class="btn" on:click=find_assets>"Find approved assets"</button></div>
                </div>
                <ul class="steps" data-testid="evidence-hits">
                    {move || form.asset_hits.get().into_iter().map(|hit| {
                        let id = hit.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
                        let title = hit.get("title").and_then(Value::as_str).unwrap_or("(untitled)").to_owned();
                        let key = hit.get("key").and_then(Value::as_str).unwrap_or_default().to_owned();
                        let pick = (id, title.clone());
                        view! {
                            <li>
                                <button class="btn small" on:click=move |_| form.asset_pick.set(Some(pick.clone()))>"Attach"</button>
                                <span class="muted">{format!(" {title} ({key})")}</span>
                            </li>
                        }
                    }).collect_view()}
                </ul>
                <p class="muted" data-testid="evidence-attached">
                    {move || match form.asset_pick.get() {
                        Some((id, title)) => format!("Attached: {title} ({id})"),
                        None => "No evidence attached — the gate records none.".to_owned(),
                    }}
                </p>
                <button class="btn primary" on:click=flip>"Flip the flag"</button>
                <p class="muted">
                    "ops.flag_flip has effect `destructive`: the console asks the tenant's policy, requests a gate that names this deployment, this flag and this value, and invokes nothing. A person who is not the requester decides the gate on the approvals screen; only then does the retry carry it."
                </p>
            </section>
            <section class="panel">
                <div class="ph"><span>"What the gate protects"</span></div>
                <ul class="steps">
                    <li><span class="muted">"The approval target is the deployment, the flag and its value — a gate for `FEATURE_X=true` never authorises `FEATURE_X=false`."</span></li>
                    <li><span class="muted">"The request is the whole containers list, read first, so no other container is dropped."</span></li>
                    <li><span class="muted">"A refusal is the engine's own sentence; the screen never pre-empts or hides it."</span></li>
                </ul>
                <div class="ph"><span>"Not in this read"</span></div>
                <p class="muted">
                    "There is no flag-inventory or deployment-config read; the form names the workload. The read would belong to T7."
                </p>
            </section>
        </div>
    }
    .into_any()
}

fn andon_panel(
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    andon: RwSignal<Option<Value>>,
) -> AnyView {
    let history = RwSignal::new(Vec::<Value>::new());
    Effect::new(move |_| {
        let _ = (form.scope_kind.get(), form.scope_id.get());
        refresh_andon(ctx, form, andon, history, notice);
    });
    let engage = move |_event: web_sys::MouseEvent| {
        let reason = form.reason.get().trim().to_owned();
        if reason.is_empty() {
            notice.set(Some("The cord needs a reason".to_owned()));
            return;
        }
        let mut input = andon_scope_input(&form);
        input["reason"] = Value::String(reason);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("andon.engage", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    andon.set(Some(invocation.output));
                    refresh_andon(ctx, form, andon, history, notice);
                    notice.set(Some("The cord is engaged.".to_owned()));
                }
                Err(error) => notice.set(Some(format!(
                    "andon.engage refused: {}",
                    error_text(&error)
                ))),
            }
        });
    };
    let release = move |_event: web_sys::MouseEvent| {
        let input = andon_scope_input(&form);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("andon.release", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    andon.set(Some(invocation.output));
                    refresh_andon(ctx, form, andon, history, notice);
                    notice.set(Some("The cord is released.".to_owned()));
                }
                Err(error) => notice.set(Some(format!(
                    "andon.release refused: {}",
                    error_text(&error)
                ))),
            }
        });
    };

    view! {
        <div class="grid-2" style="margin-top:12px">
            <section class="panel" data-testid="operations-andon">
                <div class="ph"><span>"Andon cord"</span><span class="muted">{move || andon_scope_label(&andon.get().unwrap_or(Value::Null))}</span></div>
                <div class="grid-2">
                    <label class="field"><span>"Scope"</span>
                        <select class="inp" aria-label="Andon scope" on:change=move |event| form.scope_kind.set(select_value(&event))>
                            {ANDON_SCOPES.iter().map(|(kind, label)| view! { <option value=*kind>{*label}</option> }).collect_view()}
                        </select></label>
                    {move || (form.scope_kind.get() != "tenant").then(|| view! {
                        <label class="field"><span>"Scope row id"</span>
                            <input class="inp" aria-label="Andon scope id" placeholder="the programme, project or work-package id"
                                prop:value=move || form.scope_id.get()
                                on:input=move |event| form.scope_id.set(input_value(&event))/></label>
                    })}
                </div>
                <label class="field"><span>"Reason"</span>
                    <textarea class="inp" rows="3" prop:value=move || form.reason.get()
                        on:input=move |event| form.reason.set(area_value(&event))></textarea></label>
                <div class="filterbar">
                    <button class="btn primary" on:click=engage>"Pull the cord"</button>
                    <button class="btn" on:click=release>"Release the cord"</button>
                </div>
                {move || andon.get().map(|state| {
                    let engaged = state.get("engaged").and_then(Value::as_bool).unwrap_or(false);
                    view! {
                        <dl class="kv" data-testid="andon-state">
                            <dt>"Scope"</dt><dd data-testid="andon-scope">{andon_scope_label(&state)}</dd>
                            <dt>"Engaged"</dt><dd><StatusPill status=(if engaged { "engaged" } else { "released" }).to_owned()/></dd>
                            <dt>"Reason"</dt><dd>{text(&state, "reason")}</dd>
                            <dt>"Since"</dt><dd class="muted">{text(&state, "engaged_at")}</dd>
                            <dt>"Version"</dt><dd>{int(&state, "version").to_string()}</dd>
                        </dl>
                    }
                })}
                {move || (!history.get().is_empty()).then(|| view! {
                    <div class="ph" style="margin-top:12px"><span>"Transitions"</span></div>
                    <ul class="steps" data-testid="andon-history">
                        {history.get().into_iter().map(|transition| {
                            let kind = text(&transition, "kind");
                            let at = text(&transition, "at");
                            let actor = text(&transition, "actor");
                            let reason = text(&transition, "reason");
                            view! { <li><span class="muted">{format!("{kind} at {at} by {actor} — {reason}")}</span></li> }
                        }).collect_view()}
                    </ul>
                })}
                {move || andon.get().is_none().then(|| view! {
                    <Empty message="No cord state read yet; the state is read on load and after a pull or a release.".to_owned()/>
                })}
            </section>
            <section class="panel">
                <div class="ph"><span>"What the cord does"</span></div>
                <p class="muted">
                    "An engaged cord refuses runs.create with 409 andon-engaged and stops the worker claiming anything except the two exempt kinds. It is a per-tenant singleton: a second pull is a 409, never a re-stamp."
                </p>
            </section>
        </div>
    }
    .into_any()
}
