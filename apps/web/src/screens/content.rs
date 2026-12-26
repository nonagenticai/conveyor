//! Content workbench — the CONTENT WP5 read surface (conveyor#2945).
//!
//! Every value on this screen comes from a served registry action through the one action client:
//! `content.page_list` renders the tenant's content page summaries and `content.page_get` renders
//! one page's spec status, check findings, QA artifact references and delivery state or PR link.
//! Both reads are gated by the caller's manifest (`GET /api/actions` through `ctx.has_action`); an
//! absent action is the shared planned state, an empty list is the empty state, a 5xx is the
//! shared error panel with a retry and a 4xx refusal is the server's own sentence verbatim. No
//! hand-written API route is called and no fixture row is rendered.

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, Planned};
use crate::screens::merqi_reads::{cell_text, field_text, nested_text, read_error};
use crate::screens::v2_data::read_all_rows;
use crate::state::AppCtx;

const PAGE_LIST_ACTION: &str = "content.page_list";
const PAGE_GET_ACTION: &str = "content.page_get";

async fn load_pages(ctx: AppCtx) -> Result<Vec<Value>, ApiError> {
    if !ctx.has_action(PAGE_LIST_ACTION) {
        return Ok(Vec::new());
    }
    let client = ctx.client();
    read_all_rows(&client, PAGE_LIST_ACTION, json!({"limit": 50})).await
}

async fn load_page_detail(ctx: AppCtx, document_id: String) -> Result<Value, ApiError> {
    let client = ctx.client();
    let invocation = client
        .invoke(
            PAGE_GET_ACTION,
            json!({"document_id": document_id}),
            InvokeOptions::default(),
        )
        .await?;
    Ok(invocation.output)
}

#[component]
pub fn ContentWorkbenchScreen() -> impl IntoView {
    let selected = RwSignal::new(Option::<String>::None);
    view! {
        <section class="screen" data-testid="content-workbench" aria-labelledby="content-workbench-title">
            <header class="screen-head">
                <div>
                    <h1 id="content-workbench-title">"Content workbench"</h1>
                    <p class="muted">
                        "Content page specs, deterministic check findings, QA artifacts and delivery state or PR link, read through the served content.page_list and content.page_get actions. Every control is gated by GET /api/actions; no fixture row is rendered."
                    </p>
                </div>
            </header>
            <ContentPagesPanel selected=selected/>
            <ContentPageDetail selected=selected/>
        </section>
    }
}

#[component]
fn ContentPagesPanel(selected: RwSignal<Option<String>>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let pages = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        async move { load_pages(ctx).await }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    view! {
        <section class="panel" style="margin-top:12px" data-testid="content-pages">
            <div class="ph">
                <span>"Content pages"</span>
                <span class="muted">"content.page_list"</span>
            </div>
            {move || {
                if !ctx.has_action(PAGE_LIST_ACTION) {
                    return view! {
                        <Planned
                            title="Content pages are not in this role's manifest".to_owned()
                            detail="content.page_list is required to read the tenant's content pages; no page is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                match pages.get() {
                    None => view! {
                        <p class="muted" data-testid="content-pages-loading">"Reading the content pages…"</p>
                    }
                    .into_any(),
                    Some(Err(error)) => read_error(error, retry, "content-pages-error"),
                    Some(Ok(items)) if items.is_empty() => view! {
                        <div data-testid="content-pages-empty">
                            <Empty message="No content page spec exists in this tenant.".to_owned()/>
                        </div>
                    }
                    .into_any(),
                    Some(Ok(items)) => view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="content-pages-table">
                                <thead>
                                    <tr>
                                        <th>"Title"</th>
                                        <th>"Channel"</th>
                                        <th>"Route"</th>
                                        <th>"Spec status"</th>
                                        <th>"Plan"</th>
                                        <th>"Checks"</th>
                                        <th>"QA"</th>
                                        <th>"Delivery"</th>
                                        <th>"PR"</th>
                                        <th>""</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {items.iter().map(|row| {
                                        let id = field_text(row, "document_id");
                                        let select_id = id.clone();
                                        let pr_url = row.get("pr_url").and_then(Value::as_str).map(str::to_owned);
                                        view! {
                                            <tr data-testid="content-page-row">
                                                <td><strong>{field_text(row, "title")}</strong></td>
                                                <td>{field_text(row, "channel")}</td>
                                                <td>{field_text(row, "route")}</td>
                                                <td>
                                                    {format!(
                                                        "{} · {}",
                                                        field_text(row, "review_status"),
                                                        field_text(row, "document_status"),
                                                    )}
                                                </td>
                                                <td class="mono">{field_text(row, "page_plan_sha")}</td>
                                                <td>{checks_text(row.get("checks_ok"))}</td>
                                                <td>{field_text(row, "qa_status")}</td>
                                                <td>{field_text(row, "delivery_status")}</td>
                                                <td>
                                                    {match pr_url {
                                                        Some(url) => view! {
                                                            <a href=url target="_blank" rel="noopener noreferrer">{field_text(row, "pr_number")}</a>
                                                        }.into_any(),
                                                        None => view! { <span>"—"</span> }.into_any(),
                                                    }}
                                                </td>
                                                <td>
                                                    <button
                                                        type="button"
                                                        data-testid="content-page-read"
                                                        on:click=move |_| selected.set(Some(select_id.clone()))
                                                    >
                                                        "Read page"
                                                    </button>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }
                    .into_any(),
                }
            }}
        </section>
    }
}

fn checks_text(checks_ok: Option<&Value>) -> String {
    match checks_ok.and_then(Value::as_bool) {
        Some(true) => "pass".to_owned(),
        Some(false) => "fail".to_owned(),
        None => "—".to_owned(),
    }
}

#[component]
fn ContentPageDetail(selected: RwSignal<Option<String>>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let chosen = selected.get();
        async move {
            match chosen {
                None => Ok(None),
                Some(id) => {
                    if !ctx.has_action(PAGE_GET_ACTION) {
                        return Ok(None);
                    }
                    load_page_detail(ctx, id).await.map(Some)
                }
            }
        }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    view! {
        <section class="panel" style="margin-top:12px" data-testid="content-detail">
            <div class="ph">
                <span>"Page detail"</span>
                <span class="muted">"content.page_get"</span>
            </div>
            {move || {
                if !ctx.has_action(PAGE_GET_ACTION) {
                    return view! {
                        <Planned
                            title="Page detail is not in this role's manifest".to_owned()
                            detail="content.page_get is required to read a page's spec status, findings, QA artifacts and delivery state.".to_owned()
                        />
                    }
                    .into_any();
                }
                match detail.get() {
                    None => view! {
                        <p class="muted" data-testid="content-detail-loading">"Reading the page…"</p>
                    }
                    .into_any(),
                    Some(Err(error)) => read_error(error, retry, "content-detail-error"),
                    Some(Ok(None)) => view! {
                        <p class="muted" data-testid="content-detail-idle">
                            "Select a page to read its spec status, check findings, QA artifacts and delivery state."
                        </p>
                    }
                    .into_any(),
                    Some(Ok(Some(page))) => render_page_detail(page),
                }
            }}
        </section>
    }
}

fn render_page_detail(page: Value) -> AnyView {
    let spec = page.get("spec_status").cloned().unwrap_or(Value::Null);
    let plan = page.get("plan").cloned().unwrap_or(Value::Null);
    let findings = page
        .get("check_findings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let qa_refs = page
        .get("qa_artifacts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let delivery = page.get("delivery").cloned();
    let pr_link = page
        .get("pr_link")
        .and_then(Value::as_str)
        .map(str::to_owned);

    view! {
        <div data-testid="content-detail-body">
            <section data-testid="content-detail-spec-status">
                <h3>"Spec status"</h3>
                <table class="table">
                    <tbody>
                        <tr><th>"Document"</th><td class="mono">{field_text(&spec, "document_id")}</td></tr>
                        <tr><th>"Title"</th><td>{field_text(&spec, "title")}</td></tr>
                        <tr><th>"Status"</th><td>{format!("{} · review {} · schema {}", field_text(&spec, "document_status"), field_text(&spec, "review_status"), field_text(&spec, "schema"))}</td></tr>
                        <tr><th>"Channel"</th><td>{format!("{} · {}", field_text(&spec, "channel"), field_text(&spec, "locale"))}</td></tr>
                        <tr><th>"Route"</th><td>{field_text(&spec, "route")}</td></tr>
                        <tr><th>"Blocks"</th><td>{field_text(&spec, "block_count")}</td></tr>
                        <tr><th>"Version"</th><td>{field_text(&spec, "version")}</td></tr>
                    </tbody>
                </table>
            </section>

            <section data-testid="content-detail-plan" style="margin-top:12px">
                <h3>"Page plan"</h3>
                {if plan.is_null() {
                    view! { <p class="muted">"No page plan rendered for this spec yet."</p> }.into_any()
                } else {
                    view! {
                        <table class="table">
                            <tbody>
                                <tr><th>"Plan document"</th><td class="mono">{field_text(&plan, "document_id")}</td></tr>
                                <tr><th>"Plan sha"</th><td class="mono">{field_text(&plan, "page_plan_sha")}</td></tr>
                                <tr><th>"Branch"</th><td class="mono">{field_text(&plan, "branch")}</td></tr>
                                <tr><th>"Page path"</th><td class="mono">{field_text(&plan, "page_path")}</td></tr>
                            </tbody>
                        </table>
                    }.into_any()
                }}
            </section>

            <section data-testid="content-detail-check-findings" style="margin-top:12px">
                <h3>"Check findings"</h3>
                {if findings.is_empty() {
                    view! { <p class="muted">"No deterministic check finding is recorded for this page."</p> }.into_any()
                } else {
                    view! {
                        <div class="tablewrap">
                            <table class="table">
                                <thead>
                                    <tr><th>"Check"</th><th>"Result"</th><th>"Checklist"</th><th>"Findings"</th></tr>
                                </thead>
                                <tbody>
                                    {findings.iter().map(|finding| view! {
                                        <tr>
                                            <td>{field_text(finding, "check")}</td>
                                            <td>{if finding.get("ok").and_then(Value::as_bool) == Some(true) { "ok" } else { "fail" }}</td>
                                            <td class="mono">{field_text(finding, "checklist_version")}</td>
                                            <td>{format!("{} finding(s) {}", finding.get("findings").and_then(Value::as_array).map(Vec::len).unwrap_or(0), nested_text(finding, &["findings", "0", "detail"]))}</td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any()
                }}
            </section>

            <section data-testid="content-detail-qa-artifacts" style="margin-top:12px">
                <h3>"QA artifacts"</h3>
                {if qa_refs.is_empty() {
                    view! { <p class="muted">"No QA report is recorded for this page."</p> }.into_any()
                } else {
                    view! {
                        <div class="tablewrap">
                            <table class="table">
                                <thead>
                                    <tr><th>"QA report"</th><th>"Status"</th><th>"Schema"</th><th>"Plan sha"</th><th>"Artifacts"</th></tr>
                                </thead>
                                <tbody>
                                    {qa_refs.iter().map(|reference| view! {
                                        <tr>
                                            <td class="mono">{field_text(reference, "document_id")}</td>
                                            <td>{field_text(reference, "status")}</td>
                                            <td class="mono">{field_text(reference, "schema")}</td>
                                            <td class="mono">{field_text(reference, "page_plan_sha")}</td>
                                            <td>{artifact_text(reference.get("artifacts"))}</td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any()
                }}
            </section>

            <section data-testid="content-detail-delivery" style="margin-top:12px">
                <h3>"Delivery"</h3>
                {match delivery {
                    None => view! { <p class="muted">"No delivery record for this page yet."</p> }.into_any(),
                    Some(state) => view! {
                        <table class="table">
                            <tbody>
                                <tr><th>"Delivery document"</th><td class="mono">{field_text(&state, "document_id")}</td></tr>
                                <tr><th>"Status"</th><td>{field_text(&state, "status")}</td></tr>
                                <tr><th>"Branch"</th><td class="mono">{field_text(&state, "branch")}</td></tr>
                                <tr><th>"Commit"</th><td class="mono">{field_text(&state, "commit_sha")}</td></tr>
                                <tr><th>"PR"</th><td>{pr_cell(&state, pr_link.clone())}</td></tr>
                            </tbody>
                        </table>
                    }.into_any(),
                }}
            </section>
        </div>
    }
    .into_any()
}

fn artifact_text(artifacts: Option<&Value>) -> String {
    let Some(items) = artifacts.and_then(Value::as_array) else {
        return "—".to_owned();
    };
    if items.is_empty() {
        return "—".to_owned();
    }
    items
        .iter()
        .map(|artifact| {
            let kind = artifact
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("artifact");
            let document = artifact
                .get("document_id")
                .and_then(Value::as_str)
                .unwrap_or("—");
            format!("{kind}: {document}")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn pr_cell(delivery: &Value, pr_link: Option<String>) -> AnyView {
    match pr_link {
        Some(url) => {
            let number = cell_text(delivery.get("pr_number").unwrap_or(&Value::Null));
            view! {
                <a href=url.clone() target="_blank" rel="noopener noreferrer" data-testid="content-detail-pr-link">
                    {format!("PR #{number} · {url}")}
                </a>
            }
            .into_any()
        }
        None => view! { <span data-testid="content-detail-pr-link">"—"</span> }.into_any(),
    }
}
