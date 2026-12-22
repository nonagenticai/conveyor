//! Development — charter a development unit, record its ordered steps, decide its review,
//! merge and deploy gates, and close or roll it back (SPEC_V2 §9.1, §9.3; T18 #3179).
//!
//! The reads are `development_projects.list` and `development_projects.get`; the writes are the
//! existing `development_projects.*` actions and `approvals.decide` for a gate decision. The
//! screen never decides who may approve: the server refuses the implementer and its refusal is
//! shown verbatim.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_navigate, use_query_map};
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, StatusPill};
use crate::screens::v2_data::{read_rows, text};
use crate::state::AppCtx;

/// The §9.1 step order the screen renders; a recorded step is read from the record.
const STEP_ORDER: [&str; 8] = [
    "branch",
    "pull_request",
    "ci",
    "merge",
    "rollback_plan",
    "deploy",
    "live_verify",
    "rollback_exercise",
];

fn input_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

fn area_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
        .map(|area| area.value())
        .unwrap_or_default()
}

fn select_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok())
        .map(|select| select.value())
        .unwrap_or_default()
}

fn open_gate(
    ctx: AppCtx,
    action: &'static str,
    id: String,
    notice: RwSignal<Option<String>>,
    notice_error: RwSignal<bool>,
    refresh: RwSignal<u32>,
) {
    leptos::task::spawn_local(async move {
        match ctx
            .invoke(
                action,
                json!({ "development_project_id": id }),
                InvokeOptions::default(),
            )
            .await
        {
            Ok(invocation) => {
                let status = invocation
                    .output
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or("pending");
                notice_error.set(false);
                notice.set(Some(format!("{action}: gate {status}.")));
                refresh.update(|count| *count += 1);
            }
            Err(error) => {
                notice_error.set(true);
                notice.set(Some(format!("{action} refused: {error}")));
            }
        }
    });
}

fn decide_gate(
    ctx: AppCtx,
    approval_id: String,
    decision: &'static str,
    notice: RwSignal<Option<String>>,
    notice_error: RwSignal<bool>,
    refresh: RwSignal<u32>,
) {
    leptos::task::spawn_local(async move {
        match ctx
            .invoke(
                "approvals.decide",
                json!({"approval_id": approval_id, "decision": decision}),
                InvokeOptions::default(),
            )
            .await
        {
            Ok(_) => {
                notice_error.set(false);
                notice.set(Some(format!("Gate decision recorded ({decision}).")));
                refresh.update(|count| *count += 1);
            }
            Err(error) => {
                notice_error.set(true);
                notice.set(Some(format!("approvals.decide refused: {error}")));
            }
        }
    });
}

fn record_step(
    ctx: AppCtx,
    id: String,
    step: String,
    evidence_text: String,
    notice: RwSignal<Option<String>>,
    notice_error: RwSignal<bool>,
    refresh: RwSignal<u32>,
) {
    if id.is_empty() {
        notice_error.set(true);
        notice.set(Some("Charter or open a development unit first.".to_owned()));
        return;
    }
    let evidence: Value = match serde_json::from_str(&evidence_text) {
        Ok(value) => value,
        Err(error) => {
            notice_error.set(true);
            notice.set(Some(format!("Step evidence is not JSON: {error}")));
            return;
        }
    };
    leptos::task::spawn_local(async move {
        match ctx
            .invoke(
                "development_projects.record_step",
                json!({
                    "development_project_id": id,
                    "step": step,
                    "evidence": evidence,
                }),
                InvokeOptions::default(),
            )
            .await
        {
            Ok(_) => {
                notice_error.set(false);
                notice.set(Some(format!("Step recorded: {step}.")));
                refresh.update(|count| *count += 1);
            }
            Err(error) => {
                notice_error.set(true);
                notice.set(Some(format!(
                    "development_projects.record_step refused: {error}"
                )));
            }
        }
    });
}

fn close_unit(
    ctx: AppCtx,
    id: String,
    notice: RwSignal<Option<String>>,
    notice_error: RwSignal<bool>,
    refresh: RwSignal<u32>,
) {
    leptos::task::spawn_local(async move {
        match ctx
            .invoke(
                "development_projects.close",
                json!({ "development_project_id": id }),
                InvokeOptions::default(),
            )
            .await
        {
            Ok(_) => {
                notice_error.set(false);
                notice.set(Some("Development unit closed.".to_owned()));
                refresh.update(|count| *count += 1);
            }
            Err(error) => {
                notice_error.set(true);
                notice.set(Some(format!("development_projects.close refused: {error}")));
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn rollback_unit(
    ctx: AppCtx,
    id: String,
    deployed_digest: String,
    restored_digest: String,
    migration_generation: String,
    health_status: String,
    evidence_text: String,
    notice: RwSignal<Option<String>>,
    notice_error: RwSignal<bool>,
    refresh: RwSignal<u32>,
) {
    let migration_generation = match migration_generation.trim().parse::<i64>() {
        Ok(value) => value,
        Err(_) => {
            notice_error.set(true);
            notice.set(Some("Migration generation must be an integer.".to_owned()));
            return;
        }
    };
    let health_status = match health_status.trim().parse::<u16>() {
        Ok(value) => value,
        Err(_) => {
            notice_error.set(true);
            notice.set(Some("Health status must be a number (200).".to_owned()));
            return;
        }
    };
    let evidence: Vec<String> = evidence_text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    leptos::task::spawn_local(async move {
        match ctx
            .invoke(
                "development_projects.rollback",
                json!({
                    "development_project_id": id,
                    "deployed_digest": deployed_digest,
                    "restored_digest": restored_digest,
                    "migration_generation": migration_generation,
                    "health_status": health_status,
                    "evidence": evidence,
                }),
                InvokeOptions::default(),
            )
            .await
        {
            Ok(_) => {
                notice_error.set(false);
                notice.set(Some("Rollback recorded.".to_owned()));
                refresh.update(|count| *count += 1);
            }
            Err(error) => {
                notice_error.set(true);
                notice.set(Some(format!(
                    "development_projects.rollback refused: {error}"
                )));
            }
        }
    });
}

#[component]
pub fn DevelopmentScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = use_query_map();
    let navigate = use_navigate();
    let initial = query.get_untracked();
    let selected = RwSignal::new(initial.get("unit").unwrap_or_default());
    // Keep the URL's `?unit=` and the selected unit in step in both directions.
    Effect::new(move |_| {
        let query = query.get();
        let requested = query.get("unit").unwrap_or_default();
        if requested != selected.get_untracked() {
            selected.set(requested);
        }
    });
    Effect::new(move |_| {
        let value = selected.get();
        let current = query.get_untracked().get("unit").unwrap_or_default();
        if current == value {
            return;
        }
        let target = if value.is_empty() {
            "/development".to_owned()
        } else {
            format!("/development?unit={value}")
        };
        navigate(
            &target,
            NavigateOptions {
                replace: true,
                ..NavigateOptions::default()
            },
        );
    });

    let refresh = RwSignal::new(0u32);
    let notice = RwSignal::new(Option::<String>::None);
    let notice_error = RwSignal::new(false);
    let busy = RwSignal::new(false);

    let title = RwSignal::new(String::new());
    let repo = RwSignal::new(String::new());
    let lane = RwSignal::new(String::new());
    let issue_ref = RwSignal::new(String::new());
    let implementer = RwSignal::new(String::new());
    let acceptance = RwSignal::new(String::new());

    let step = RwSignal::new("branch".to_owned());
    let step_evidence = RwSignal::new("{}".to_owned());

    let rb_deployed = RwSignal::new(String::new());
    let rb_restored = RwSignal::new(String::new());
    let rb_generation = RwSignal::new("0".to_owned());
    let rb_health = RwSignal::new("200".to_owned());
    let rb_evidence = RwSignal::new(String::new());

    let list = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("development_projects.list") {
                return Ok::<Vec<Value>, ApiError>(Vec::new());
            }
            read_rows(&client, "development_projects.list", json!({"limit": 200})).await
        }
    });

    let me = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        async move { client.get("/api/me").await }
    });

    Effect::new(move |_| {
        if let Some(Ok(value)) = me.get()
            && implementer.get_untracked().trim().is_empty()
            && let Some(id) = value
                .get("principal")
                .and_then(|principal| principal.get("id"))
                .and_then(Value::as_str)
        {
            implementer.set(id.to_owned());
        }
    });

    let detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = selected.get();
        let client = ctx.client();
        async move {
            if id.is_empty() || !ctx.has_action("development_projects.get") {
                return Ok::<Option<Value>, ApiError>(None);
            }
            let invocation = client
                .invoke(
                    "development_projects.get",
                    json!({ "development_project_id": id }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok(Some(invocation.output))
        }
    });

    let retry_list = Callback::new(move |_| {
        refresh.update(|count| *count += 1);
        list.refetch();
    });
    let retry_detail = Callback::new(move |_| {
        refresh.update(|count| *count += 1);
        detail.refetch();
    });

    let on_charter = move |event: web_sys::SubmitEvent| {
        event.prevent_default();
        let title_value = title.get_untracked().trim().to_owned();
        let repo_value = repo.get_untracked().trim().to_owned();
        let lane_value = lane.get_untracked().trim().to_owned();
        let issue_value = issue_ref.get_untracked().trim().to_owned();
        let implementer_value = implementer.get_untracked().trim().to_owned();
        let acceptance_value = acceptance.get_untracked().trim().to_owned();
        if title_value.is_empty()
            || repo_value.is_empty()
            || lane_value.is_empty()
            || implementer_value.is_empty()
            || acceptance_value.is_empty()
        {
            notice_error.set(true);
            notice.set(Some(
                "Title, repository, lane, implementer and acceptance command are required."
                    .to_owned(),
            ));
            return;
        }
        busy.set(true);
        notice.set(None);
        leptos::task::spawn_local(async move {
            let mut input = json!({
                "title": title_value,
                "repo": repo_value,
                "lane": lane_value,
                "implementer_id": implementer_value,
                "acceptance_command": acceptance_value,
            });
            if !issue_value.is_empty() {
                input["issue_ref"] = Value::String(issue_value);
            }
            match ctx
                .invoke(
                    "development_projects.charter",
                    input,
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => {
                    let id = invocation
                        .output
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    notice_error.set(false);
                    notice.set(Some(format!("Development unit chartered ({id}).")));
                    if !id.is_empty() {
                        selected.set(id);
                    }
                    title.set(String::new());
                    refresh.update(|count| *count += 1);
                }
                Err(error) => {
                    notice_error.set(true);
                    notice.set(Some(format!(
                        "development_projects.charter refused: {error}"
                    )));
                }
            }
            busy.set(false);
        });
    };

    view! {
        <section class="screen" aria-labelledby="development-title">
            <header class="screen-head">
                <div>
                    <h1 id="development-title">"Development"</h1>
                    <p class="muted">
                        "Charter a development unit for a repository, record its ordered steps, decide its review, merge and deploy gates, and close or roll it back."
                    </p>
                </div>
                <button class="btn" on:click=move |_| refresh.update(|count| *count += 1)>"Refresh"</button>
            </header>
            {move || notice.get().map(|message| {
                if notice_error.get() {
                    view! { <p class="notice" role="alert" data-testid="development-notice">{message}</p> }.into_any()
                } else {
                    view! { <p class="notice" role="status" data-testid="development-notice">{message}</p> }.into_any()
                }
            })}
            {move || if !ctx.has_action("development_projects.list") {
                view! {
                    <p class="muted" role="note" data-testid="development-unavailable">
                        "development_projects.list is not in this role's manifest, so the development units are unavailable."
                    </p>
                }.into_any()
            } else {
                match list.get() {
                    None => view! { <p class="muted">"Reading the development units…"</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <ErrorPanel error=error on_retry=retry_list/>
                    }.into_any(),
                    Some(Ok(units)) => {
                        if units.is_empty() {
                            view! {
                                <Empty message="No development unit is chartered in this tenant yet.".to_owned()/>
                            }.into_any()
                        } else {
                            view! {
                                <table class="table" data-testid="development-list">
                                    <thead>
                                        <tr>
                                            <th>"Project"</th>
                                            <th>"Repository"</th>
                                            <th>"Lane"</th>
                                            <th>"Issue"</th>
                                            <th>"Status"</th>
                                            <th>"Latest step"</th>
                                            <th>""</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {units.into_iter().map(|row| {
                                            let id = text(&row, "id");
                                            let open = id.clone();
                                            view! {
                                                <tr data-testid="development-row" data-unit=id.clone()>
                                                    <td><strong>{text(&row, "project_key")}</strong></td>
                                                    <td class="mono">{text(&row, "repo")}</td>
                                                    <td class="mono">{text(&row, "lane")}</td>
                                                    <td class="mono">{text(&row, "issue_ref")}</td>
                                                    <td><StatusPill status=text(&row, "status")/></td>
                                                    <td>{text(&row, "latest_step")}</td>
                                                    <td>
                                                        <button
                                                            type="button"
                                                            class="btn small"
                                                            data-testid="development-open"
                                                            on:click=move |_| selected.set(open.clone())
                                                        >
                                                            "Open"
                                                        </button>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        }
                    }
                }
            }}

            {ctx.has_action("development_projects.charter").then(move || view! {
                <form class="panel" data-testid="development-charter-form" on:submit=on_charter>
                    <h2>"Charter a development unit"</h2>
                    <div class="formrow">
                        <label class="field">
                            <span>"Title"</span>
                            <input
                                type="text"
                                data-testid="development-title-input"
                                placeholder="the unit's display name"
                                prop:value=move || title.get()
                                on:input=move |event| title.set(input_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Repository"</span>
                            <input
                                type="text"
                                data-testid="development-repo"
                                placeholder="owner/name or repository URL"
                                prop:value=move || repo.get()
                                on:input=move |event| repo.set(input_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Lane"</span>
                            <input
                                type="text"
                                data-testid="development-lane"
                                placeholder="issue/123-slug"
                                prop:value=move || lane.get()
                                on:input=move |event| lane.set(input_value(&event))
                            />
                        </label>
                    </div>
                    <div class="formrow">
                        <label class="field">
                            <span>"Issue reference"</span>
                            <input
                                type="text"
                                data-testid="development-issue-ref"
                                placeholder="owner/name#N"
                                prop:value=move || issue_ref.get()
                                on:input=move |event| issue_ref.set(input_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Implementer id"</span>
                            <input
                                type="text"
                                data-testid="development-implementer"
                                placeholder="the implementing principal's id"
                                prop:value=move || implementer.get()
                                on:input=move |event| implementer.set(input_value(&event))
                            />
                        </label>
                        <label class="field">
                            <span>"Acceptance command"</span>
                            <input
                                type="text"
                                data-testid="development-acceptance"
                                placeholder="the project's own acceptance command"
                                prop:value=move || acceptance.get()
                                on:input=move |event| acceptance.set(input_value(&event))
                            />
                        </label>
                    </div>
                    <button
                        class="btn primary"
                        type="submit"
                        data-testid="development-charter"
                        disabled=move || busy.get()
                    >
                        {move || if busy.get() { "Chartering…" } else { "Charter development project" }}
                    </button>
                </form>
            })}

            {move || {
                let unit_id = selected.get();
                if unit_id.is_empty() {
                    return view! {
                        <p class="muted" data-testid="development-empty-selection">
                            "Choose a development unit, or charter one above."
                        </p>
                    }.into_any();
                }
                match detail.get() {
                    None => view! { <p class="muted">"Reading the development unit…"</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <ErrorPanel error=error on_retry=retry_detail/>
                    }.into_any(),
                    Some(Ok(None)) => view! {
                        <p class="muted" data-testid="development-unit-unavailable">
                            "development_projects.get is not in this role's manifest."
                        </p>
                    }.into_any(),
                    Some(Ok(Some(unit))) => {
                        let unit_key = list
                            .get()
                            .and_then(|result| result.ok())
                            .and_then(|rows| {
                                rows.into_iter()
                                    .find(|row| text(row, "id") == unit_id)
                                    .map(|row| text(&row, "project_key"))
                            })
                            .unwrap_or_else(|| unit_id.clone());
                        let status = text(&unit, "status");
                        let recorded: Vec<Value> = unit
                            .get("steps")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let steps_view = STEP_ORDER
                            .into_iter()
                            .map(|name| {
                                let found = recorded
                                    .iter()
                                    .find(|row| row.get("step").and_then(Value::as_str) == Some(name))
                                    .cloned();
                                match found {
                                    Some(row) => {
                                        let evidence = row
                                            .get("evidence")
                                            .map(|value| serde_json::to_string(value).unwrap_or_default())
                                            .unwrap_or_default();
                                        view! {
                                            <tr data-testid="development-step" data-step=name data-state="recorded">
                                                <td><strong>{name}</strong></td>
                                                <td><StatusPill status="recorded".to_owned()/></td>
                                                <td class="mono">{text(&row, "recorded_at")}</td>
                                                <td class="mono">{text(&row, "recorded_by")}</td>
                                                <td class="mono">{evidence}</td>
                                            </tr>
                                        }.into_any()
                                    }
                                    None => view! {
                                        <tr data-testid="development-step" data-step=name data-state="pending">
                                            <td><strong>{name}</strong></td>
                                            <td><StatusPill status="pending".to_owned()/></td>
                                            <td>"—"</td>
                                            <td>"—"</td>
                                            <td>"—"</td>
                                        </tr>
                                    }.into_any(),
                                }
                            })
                            .collect_view();
                        let gates: Vec<Value> = unit
                            .get("gates")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let gates_view = if gates.is_empty() {
                            view! {
                                <p class="muted" data-testid="development-gates-empty">
                                    "No gate is open for this unit yet."
                                </p>
                            }.into_any()
                        } else {
                            view! {
                                <table class="table" data-testid="development-gates">
                                    <thead>
                                        <tr><th>"Gate"</th><th>"Status"</th><th>"Quorum"</th><th>"Approver"</th><th>"Target"</th><th>"Reasons"</th><th>""</th></tr>
                                    </thead>
                                    <tbody>
                                        {gates.into_iter().map(|gate| {
                                            let gate_name = text(&gate, "gate");
                                            let gate_status = text(&gate, "status");
                                            let approval_id = text(&gate, "approval_id");
                                            let approvals = gate.get("approvals").and_then(Value::as_u64).unwrap_or(0);
                                            let required = gate.get("required_decisions").and_then(Value::as_u64).unwrap_or(0);
                                            let reasons = gate
                                                .get("reasons")
                                                .and_then(Value::as_array)
                                                .map(|items| {
                                                    items
                                                        .iter()
                                                        .filter_map(Value::as_str)
                                                        .collect::<Vec<_>>()
                                                        .join("; ")
                                                })
                                                .unwrap_or_default();
                                            let approve_id = approval_id.clone();
                                            let reject_id = approval_id.clone();
                                            let gate_name_attr = gate_name.clone();
                                            let gate_status_attr = gate_status.clone();
                                            let gate_status_pill = gate_status.clone();
                                            let pending = gate_status == "pending";
                                            view! {
                                                <tr data-testid="development-gate" data-gate=gate_name_attr data-status=gate_status_attr>
                                                    <td><strong>{gate_name}</strong></td>
                                                    <td><StatusPill status=gate_status_pill/></td>
                                                    <td>{format!("{approvals}/{required}")}</td>
                                                    <td>{text(&gate, "approver_kind")}</td>
                                                    <td class="mono">{text(&gate, "target")}</td>
                                                    <td>{reasons}</td>
                                                    <td>
                                                        {pending.then(move || view! {
                                                            <div class="row">
                                                                <button
                                                                    type="button"
                                                                    class="btn small primary"
                                                                    data-testid="development-gate-approve"
                                                                    on:click=move |_| decide_gate(
                                                                        ctx,
                                                                        approve_id.clone(),
                                                                        "approve",
                                                                        notice,
                                                                        notice_error,
                                                                        refresh,
                                                                    )
                                                                >
                                                                    "Approve"
                                                                </button>
                                                                <button
                                                                    type="button"
                                                                    class="btn small"
                                                                    data-testid="development-gate-reject"
                                                                    on:click=move |_| decide_gate(
                                                                        ctx,
                                                                        reject_id.clone(),
                                                                        "reject",
                                                                        notice,
                                                                        notice_error,
                                                                        refresh,
                                                                    )
                                                                >
                                                                    "Reject"
                                                                </button>
                                                            </div>
                                                        })}
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            }.into_any()
                        };
                        let closure_view = unit
                            .get("closure")
                            .filter(|value| !value.is_null())
                            .map(|closure| {
                                view! {
                                    <section class="panel" data-testid="development-closure">
                                        <h3>"Closure"</h3>
                                        <dl class="kv">
                                            <dt>"Pull request"</dt>
                                            <dd class="mono">{text(closure, "pr_url")}</dd>
                                            <dt>"Merge SHA"</dt>
                                            <dd class="mono">{text(closure, "merge_sha")}</dd>
                                            <dt>"Deployed digest"</dt>
                                            <dd class="mono">{text(closure, "deployed_digest")}</dd>
                                            <dt>"CI run"</dt>
                                            <dd class="mono">{text(closure, "ci_run_id")}</dd>
                                            <dt>"Closed"</dt>
                                            <dd class="mono">{text(closure, "closed_at")}</dd>
                                        </dl>
                                    </section>
                                }
                            });
                        let unit_id_close = unit_id.clone();
                        let unit_id_review = unit_id.clone();
                        let unit_id_merge = unit_id.clone();
                        let unit_id_deploy = unit_id.clone();
                        let unit_id_record = unit_id.clone();
                        let unit_id_rollback = unit_id.clone();
                        let gate_set_text = unit
                            .get("gate_set")
                            .cloned()
                            .map(|value| serde_json::to_string(&value).unwrap_or_default())
                            .unwrap_or_else(|| "—".to_owned());
                        view! {
                            <section class="panel" data-testid="development-unit" data-unit=unit_id.clone()>
                                <div class="panel-head">
                                    <h2 id="development-unit-title">{unit_key}</h2>
                                    <StatusPill status=status.clone()/>
                                </div>
                                <div class="panel-body">
                                    <dl class="kv">
                                        <dt>"Repository"</dt>
                                        <dd class="mono">{text(&unit, "repo")}</dd>
                                        <dt>"Lane"</dt>
                                        <dd class="mono">{text(&unit, "lane")}</dd>
                                        <dt>"Issue"</dt>
                                        <dd class="mono">{text(&unit, "issue_ref")}</dd>
                                        <dt>"Implementer"</dt>
                                        <dd class="mono">{text(&unit, "implementer_id")}</dd>
                                        <dt>"Acceptance command"</dt>
                                        <dd class="mono">{text(&unit, "acceptance_command")}</dd>
                                        <dt>"Gates"</dt>
                                        <dd>{gate_set_text}</dd>
                                    </dl>
                                </div>
                            </section>

                            <section class="panel" data-testid="development-steps-panel">
                                <h3>"Ordered steps"</h3>
                                <table class="table" data-testid="development-steps">
                                    <thead>
                                        <tr><th>"Step"</th><th>"State"</th><th>"Recorded at"</th><th>"Recorded by"</th><th>"Evidence"</th></tr>
                                    </thead>
                                    <tbody>{steps_view}</tbody>
                                </table>
                                <div class="formrow">
                                    <label class="field">
                                        <span>"Step"</span>
                                        <select
                                            data-testid="development-step-name"
                                            prop:value=move || step.get()
                                            on:change=move |event| step.set(select_value(&event))
                                        >
                                            {STEP_ORDER.into_iter().map(|name| view! {
                                                <option value=name>{name}</option>
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <label class="field">
                                        <span>"Evidence (JSON)"</span>
                                        <textarea
                                            class="inp"
                                            rows="3"
                                            data-testid="development-step-evidence"
                                            prop:value=move || step_evidence.get()
                                            on:input=move |event| step_evidence.set(area_value(&event))
                                        ></textarea>
                                    </label>
                                </div>
                                <button
                                    type="button"
                                    class="btn"
                                    data-testid="development-record-step"
                                    on:click=move |_| record_step(
                                        ctx,
                                        unit_id_record.clone(),
                                        step.get_untracked(),
                                        step_evidence.get_untracked(),
                                        notice,
                                        notice_error,
                                        refresh,
                                    )
                                >
                                    "Record step"
                                </button>
                            </section>

                            <section class="panel" data-testid="development-gates-panel">
                                <h3>"Review, merge and deploy gates"</h3>
                                <div class="row">
                                    {ctx.has_action("development_projects.review_gate").then(move || view! {
                                        <button
                                            type="button"
                                            class="btn small"
                                            data-testid="development-open-review"
                                            on:click=move |_| open_gate(
                                                ctx,
                                                "development_projects.review_gate",
                                                unit_id_review.clone(),
                                                notice,
                                                notice_error,
                                                refresh,
                                            )
                                        >
                                            "Open review gate"
                                        </button>
                                    })}
                                    {ctx.has_action("development_projects.merge_gate").then(move || view! {
                                        <button
                                            type="button"
                                            class="btn small"
                                            data-testid="development-open-merge"
                                            on:click=move |_| open_gate(
                                                ctx,
                                                "development_projects.merge_gate",
                                                unit_id_merge.clone(),
                                                notice,
                                                notice_error,
                                                refresh,
                                            )
                                        >
                                            "Open merge gate"
                                        </button>
                                    })}
                                    {ctx.has_action("development_projects.deploy_gate").then(move || view! {
                                        <button
                                            type="button"
                                            class="btn small"
                                            data-testid="development-open-deploy"
                                            on:click=move |_| open_gate(
                                                ctx,
                                                "development_projects.deploy_gate",
                                                unit_id_deploy.clone(),
                                                notice,
                                                notice_error,
                                                refresh,
                                            )
                                        >
                                            "Open deploy gate"
                                        </button>
                                    })}
                                </div>
                                {gates_view}
                                <p class="muted">
                                    "The implementing principal cannot decide a gate that judges its own work; the server refuses it and the gate stays pending for a different principal."
                                </p>
                            </section>

                            {closure_view}

                            <section class="panel" data-testid="development-close-panel">
                                <h3>"Close and rollback"</h3>
                                <div class="row">
                                    {ctx.has_action("development_projects.close").then(move || view! {
                                        <button
                                            type="button"
                                            class="btn"
                                            data-testid="development-close"
                                            on:click=move |_| close_unit(
                                                ctx,
                                                unit_id_close.clone(),
                                                notice,
                                                notice_error,
                                                refresh,
                                            )
                                        >
                                            "Close unit"
                                        </button>
                                    })}
                                </div>
                                {ctx.has_action("development_projects.rollback").then(move || view! {
                                    <div data-testid="development-rollback-form">
                                        <div class="formrow">
                                            <label class="field">
                                                <span>"Deployed digest"</span>
                                                <input
                                                    type="text"
                                                    data-testid="development-rollback-deployed"
                                                    prop:value=move || rb_deployed.get()
                                                    on:input=move |event| rb_deployed.set(input_value(&event))
                                                />
                                            </label>
                                            <label class="field">
                                                <span>"Restored digest"</span>
                                                <input
                                                    type="text"
                                                    data-testid="development-rollback-restored"
                                                    prop:value=move || rb_restored.get()
                                                    on:input=move |event| rb_restored.set(input_value(&event))
                                                />
                                            </label>
                                            <label class="field">
                                                <span>"Migration generation"</span>
                                                <input
                                                    type="text"
                                                    data-testid="development-rollback-generation"
                                                    prop:value=move || rb_generation.get()
                                                    on:input=move |event| rb_generation.set(input_value(&event))
                                                />
                                            </label>
                                            <label class="field">
                                                <span>"Health status"</span>
                                                <input
                                                    type="text"
                                                    data-testid="development-rollback-health"
                                                    prop:value=move || rb_health.get()
                                                    on:input=move |event| rb_health.set(input_value(&event))
                                                />
                                            </label>
                                        </div>
                                        <label class="field">
                                            <span>"Rollback evidence (one line each)"</span>
                                            <textarea
                                                class="inp"
                                                rows="3"
                                                data-testid="development-rollback-evidence"
                                                prop:value=move || rb_evidence.get()
                                                on:input=move |event| rb_evidence.set(area_value(&event))
                                            ></textarea>
                                        </label>
                                        <button
                                            type="button"
                                            class="btn"
                                            data-testid="development-rollback"
                                            on:click=move |_| rollback_unit(
                                                ctx,
                                                unit_id_rollback.clone(),
                                                rb_deployed.get_untracked(),
                                                rb_restored.get_untracked(),
                                                rb_generation.get_untracked(),
                                                rb_health.get_untracked(),
                                                rb_evidence.get_untracked(),
                                                notice,
                                                notice_error,
                                                refresh,
                                            )
                                        >
                                            "Roll back"
                                        </button>
                                    </div>
                                })}
                            </section>
                        }.into_any()
                    }
                }
            }}
        </section>
    }
}
