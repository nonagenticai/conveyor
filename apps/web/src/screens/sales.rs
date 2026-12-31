//! Sales pipeline & SDR — the served M3 sales records and the conversational SDR surface.
//!
//! Every panel reads a real registry action through the one action client: `lead.held_list` shows
//! the enquiries held for review, a page at a time and either order, with `lead.held_decide` for the
//! selected ones, `sdr.policy_get`
//! and `lead.handover_list` render the tenant's rows directly, the ICP profiles panel surfaces the
//! tenant's evidence-backed ICP profiles (`strategy.icp_list` / `strategy.icp_get`) with a
//! cross-link to the strategy room, and the record lookup invokes the served get reads
//! `pipeline.get`, `company.get`, `contact.get`, `contact.links`, `opportunity.get` and
//! `deal.get` by id or the served list reads `pipeline.list`, `company.list`, `contact.list`,
//! `opportunity.list` and `deal.list` for a picker (each list row can then be opened with its
//! get read). Each read is gated by the caller's manifest: an absent action names itself, an
//! empty result is the empty state, a 5xx is the shared error panel with a retry, and a 4xx
//! refusal is the server's own sentence verbatim. No fixture row is rendered.

use std::collections::BTreeSet;

use leptos::prelude::*;
use leptos_router::components::A;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, Planned};
use crate::screens::merqi_reads::{
    detail_table, field_text, input_value, nested_text, read_error, refusal_text, select_value,
};
use crate::screens::v2_data::{read_all_rows, rows};
use crate::state::AppCtx;

/// The served get/read actions the record lookup can invoke, with the input field each names.
const SALES_LOOKUPS: [(&str, &str, &str); 6] = [
    ("pipeline.get", "Pipeline", "pipeline_id"),
    ("company.get", "Company", "company_id"),
    ("contact.get", "Contact", "contact_id"),
    ("contact.links", "Contact links", "contact_card_id"),
    ("opportunity.get", "Opportunity", "opportunity_id"),
    ("deal.get", "Deal", "deal_id"),
];

/// The served list reads the record picker can invoke, with their label and matching get read.
const SALES_LISTS: [(&str, &str, &str); 5] = [
    ("pipeline.list", "Pipelines (list)", "pipeline.get"),
    ("company.list", "Companies (list)", "company.get"),
    ("contact.list", "Contacts (list)", "contact.get"),
    (
        "opportunity.list",
        "Opportunities (list)",
        "opportunity.get",
    ),
    ("deal.list", "Deals (list)", "deal.get"),
];

fn lookup_field(action: &str) -> &'static str {
    SALES_LOOKUPS
        .iter()
        .find(|(name, _, _)| *name == action)
        .map(|(_, _, field)| *field)
        .unwrap_or("pipeline_id")
}

fn list_get_action(action: &str) -> Option<&'static str> {
    SALES_LISTS
        .iter()
        .find(|(name, _, _)| *name == action)
        .map(|(_, _, get)| *get)
}

fn list_row_name(row: &Value) -> String {
    let name = field_text(row, "name");
    if name == "—" {
        field_text(row, "title")
    } else {
        name
    }
}

fn list_row_detail(action: &str, row: &Value) -> String {
    match action {
        "pipeline.list" => field_text(row, "status"),
        "company.list" => field_text(row, "domain"),
        "contact.list" => field_text(row, "email"),
        "opportunity.list" => format!(
            "{} · {} {}",
            field_text(row, "stage"),
            field_text(row, "amount_cents"),
            field_text(row, "currency")
        ),
        "deal.list" => format!(
            "{} · {} {}",
            field_text(row, "status"),
            field_text(row, "amount_cents"),
            field_text(row, "currency")
        ),
        _ => field_text(row, "status"),
    }
}

async fn load_sdr_policy(ctx: AppCtx) -> Result<Value, ApiError> {
    if !ctx.has_action("sdr.policy_get") {
        return Ok(Value::Null);
    }
    let client = ctx.client();
    match client
        .invoke("sdr.policy_get", json!({}), InvokeOptions::default())
        .await
    {
        Ok(invocation) => Ok(invocation.output),
        // `ActionError::resource_not_found("such policy")` renders the detail verbatim as
        // "no such policy in this tenant"; that is the unset policy's empty state.
        Err(ApiError::NotFound(detail)) if detail == "no such policy in this tenant" => {
            Ok(Value::Null)
        }
        Err(error) => Err(error),
    }
}

async fn load_handovers(ctx: AppCtx) -> Result<Vec<Value>, ApiError> {
    if !ctx.has_action("lead.handover_list") {
        return Ok(Vec::new());
    }
    let client = ctx.client();
    let invocation = client
        .invoke(
            "lead.handover_list",
            json!({ "limit": 50 }),
            InvokeOptions::default(),
        )
        .await?;
    Ok(rows(&invocation.output))
}

/// One decision names at most 50 enquiries, so one page is one decision.
const HELD_PAGE: u32 = 50;

async fn load_held_enquiries(
    ctx: AppCtx,
    order: String,
    cursor: Option<String>,
) -> Result<Value, ApiError> {
    if !ctx.has_action("lead.held_list") {
        return Ok(Value::Null);
    }
    let mut input = json!({ "limit": HELD_PAGE, "order": order });
    if let Some(cursor) = cursor {
        input["cursor"] = json!(cursor);
    }
    let client = ctx.client();
    let invocation = client
        .invoke("lead.held_list", input, InvokeOptions::default())
        .await?;
    Ok(invocation.output)
}

async fn load_icp_profiles(ctx: AppCtx) -> Result<Vec<Value>, ApiError> {
    if !ctx.has_action("strategy.icp_list") {
        return Ok(Vec::new());
    }
    let client = ctx.client();
    read_all_rows(&client, "strategy.icp_list", json!({ "limit": 50 })).await
}

#[component]
pub fn SalesScreen() -> impl IntoView {
    view! {
        <section class="screen" data-testid="sales-screen" aria-labelledby="sales-title">
            <header class="screen-head">
                <div>
                    <h1 id="sales-title">"Sales pipeline & SDR"</h1>
                    <p class="muted">
                        "The M3 sales records (pipelines, companies, contacts, opportunities and deals), the ICP profiles surfaced from the strategy actions with a cross-link to the strategy room, and the conversational SDR policy and handovers, read through the served sales actions. Each read is a real action gated by the manifest; no fixture row is rendered."
                    </p>
                </div>
            </header>
            <HeldEnquiriesPanel/>
            <SdrPolicyPanel/>
            <SalesIcpPanel/>
            <SalesHandoversPanel/>
            <SalesLookupPanel/>
        </section>
    }
}

/// Why an enquiry was held, in the words a sales person reads.
fn held_reason(row: &Value) -> &'static str {
    match row.get("reason").and_then(Value::as_str) {
        Some("address_limit") => "Many from this address",
        Some("source_limit") => "Many from this source",
        Some("tenant_limit") => "Many today",
        _ => "—",
    }
}

/// The daily limits in force, and that the shipped numbers are estimates. This is the only screen
/// that names them; they are edited in the tenant settings.
fn limits_note(output: &Value) -> String {
    let limit = |key: &str| {
        output
            .pointer(&format!("/limits/{key}"))
            .and_then(Value::as_u64)
            .map_or_else(|| "—".to_owned(), |number| number.to_string())
    };
    format!(
        "Limits in 24 hours: {} per address, {} per source, {} in total. The default numbers are estimates, not measurements; an administrator can change them under lead_intake in the tenant settings. An enquiry nobody decides is kept for 90 days; from day 60 this screen and the inbox announce it. It is deleted after 90 days only when automatic deletion is switched on (CONVEYOR_LEAD_RETENTION_APPLY), at least 7 days after a dated notice; while the switch is off (the default) nothing is deleted automatically.",
        limit("per_address_daily"),
        limit("per_source_daily"),
        limit("per_tenant_daily"),
    )
}

/// The website's extra fields, one `name: value` per entry. Rendered as text, never as markup.
fn held_details(row: &Value) -> Vec<String> {
    row.get("details")
        .and_then(Value::as_object)
        .map(|details| {
            details
                .iter()
                .map(|(key, value)| format!("{key}: {}", value.as_str().unwrap_or_default()))
                .collect()
        })
        .unwrap_or_default()
}

/// The warning about undecided enquiries that have waited the retention period; `None` when none
/// has. The server omits `expires_from` (and sends no date anywhere) while automatic deletion is
/// switched off: then the screen says so instead of promising a deletion. With the switch on the
/// server sends the first deletion date and the notice names it.
fn expiry_notice(output: &Value) -> Option<String> {
    let count = output
        .get("expiring_total")
        .and_then(Value::as_u64)
        .filter(|count| *count > 0)?;
    Some(
        match output
            .get("expires_from")
            .and_then(Value::as_str)
            .and_then(|time| time.get(..10))
        {
            Some(day) => format!(
                "{count} of these have waited 60 days or longer and will be deleted automatically, the first on {day} (UTC). Release the ones you want to keep."
            ),
            None => format!(
                "{count} of these have waited 60 days or longer. Nothing is deleted automatically."
            ),
        },
    )
}

/// Enquiries that arrived over a limit. Nothing runs for them until a person decides.
#[component]
fn HeldEnquiriesPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let busy = RwSignal::new(false);
    let refusal = RwSignal::new(None::<String>);
    let order = RwSignal::new("oldest".to_owned());
    // The cursors that led here; empty on the first page.
    let pages = RwSignal::new(Vec::<String>::new());
    let selected = RwSignal::new(BTreeSet::<String>::new());
    let held = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let order = order.get();
        let cursor = pages.with(|pages| pages.last().cloned());
        async move { load_held_enquiries(ctx, order, cursor).await }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));
    let first_page = move || {
        selected.set(BTreeSet::new());
        pages.set(Vec::new());
    };
    let decide = move |decision: &'static str| {
        let ids = selected.get_untracked();
        if ids.is_empty() {
            return;
        }
        if decision == "dismiss" {
            let question = format!(
                "Erase {} selected? They cannot be brought back. Two kinds of copy stay: database backups made earlier, until they are replaced, and text the copilot already quoted, in its conversation, its proposals and the notices that ask for approval.",
                ids.len()
            );
            let confirmed = web_sys::window()
                .is_some_and(|window| window.confirm_with_message(&question).unwrap_or(false));
            if !confirmed {
                return;
            }
        }
        busy.set(true);
        refusal.set(None);
        let client = ctx.client();
        leptos::task::spawn_local(async move {
            let input = json!({ "ids": ids, "decision": decision });
            match client
                .invoke("lead.held_decide", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    let earlier = rows(&invocation.output)
                        .iter()
                        .filter(|row| row["already_decided"] == json!(true))
                        .count();
                    if earlier > 0 {
                        refusal.set(Some(format!(
                            "{earlier} had already been decided or deleted, and did not change."
                        )));
                    }
                    first_page();
                }
                Err(error) => refusal.set(Some(refusal_text(&error))),
            }
            busy.set(false);
            refresh.update(|count| *count += 1);
        });
    };
    let idle = move || busy.get() || selected.with(BTreeSet::is_empty);

    view! {
        <section class="panel" style="margin-top:12px" data-testid="sales-held">
            <div class="ph">
                <span>"Enquiries held for review"</span>
                <span class="muted">"lead.held_list"</span>
            </div>
            {move || refusal.get().map(|text| view! {
                <p role="alert" data-testid="sales-held-refusal">{text}</p>
            })}
            {move || {
                if !ctx.has_action("lead.held_list") {
                    return view! {
                        <Planned
                            title="Held enquiries are not in this role's manifest".to_owned()
                            detail="lead.held_list is required to read the enquiries held for review.".to_owned()
                        />
                    }
                    .into_any();
                }
                let output = match held.get() {
                    None => {
                        return view! {
                            <p class="muted" data-testid="sales-held-loading">"Reading the held enquiries…"</p>
                        }
                        .into_any();
                    }
                    Some(Err(error)) => return read_error(error, retry, "sales-held-error"),
                    Some(Ok(output)) => output,
                };
                let items = rows(&output);
                if items.is_empty() && pages.with_untracked(Vec::is_empty) {
                    return view! {
                        <div data-testid="sales-held-empty">
                            <Empty message="No enquiry is waiting for review.".to_owned()/>
                            <p class="muted" data-testid="sales-held-limits">{limits_note(&output)}</p>
                        </div>
                    }
                    .into_any();
                }
                let page_ids: BTreeSet<String> =
                    items.iter().map(|row| field_text(row, "id")).collect();
                let all_ids = page_ids.clone();
                let next = output
                    .get("next_cursor")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let last_page = next.is_none();
                let may_decide = ctx.has_action("lead.held_decide");
                view! {
                    <p class="muted" data-testid="sales-held-total">
                        {format!(
                            "{} waiting. These arrived over a daily limit, so nothing has been done with them yet. Release the real ones to make them leads, or dismiss the rest to erase them.",
                            field_text(&output, "held_total"),
                        )}
                    </p>
                    <p class="muted" data-testid="sales-held-limits">{limits_note(&output)}</p>
                    {expiry_notice(&output).map(|text| view! {
                        <p role="status" data-testid="sales-held-expiry"><strong>{text}</strong></p>
                    })}
                    <div class="formrow" style="flex-wrap:wrap;align-items:flex-end">
                        <label class="filter">
                            <span>"Order"</span>
                            <select
                                data-testid="sales-held-order"
                                prop:value=move || order.get()
                                on:change=move |event| {
                                    first_page();
                                    order.set(select_value(&event));
                                }
                            >
                                <option value="oldest" selected=move || order.get() == "oldest">"Oldest first"</option>
                                <option value="newest" selected=move || order.get() == "newest">"Newest first"</option>
                            </select>
                        </label>
                        <button
                            type="button"
                            class="btn"
                            data-testid="sales-held-first"
                            disabled=move || pages.with(Vec::is_empty)
                            on:click=move |_| first_page()
                        >
                            "First page"
                        </button>
                        <button
                            type="button"
                            class="btn"
                            data-testid="sales-held-next"
                            disabled=last_page
                            on:click=move |_| {
                                if let Some(next) = next.clone() {
                                    selected.set(BTreeSet::new());
                                    pages.update(|pages| pages.push(next));
                                }
                            }
                        >
                            "Next page"
                        </button>
                        {may_decide.then(|| view! {
                            <button
                                type="button"
                                class="btn"
                                data-testid="sales-held-release"
                                disabled=idle
                                on:click=move |_| decide("release")
                            >
                                {move || format!("Release {} selected", selected.with(BTreeSet::len))}
                            </button>
                            <button
                                type="button"
                                class="btn"
                                data-testid="sales-held-dismiss"
                                disabled=idle
                                on:click=move |_| decide("dismiss")
                            >
                                {move || format!("Dismiss {} selected", selected.with(BTreeSet::len))}
                            </button>
                        })}
                    </div>
                    <div class="tablewrap">
                        <table class="table" data-testid="sales-held-table">
                            <thead>
                                <tr>
                                    <th>
                                        <input
                                            type="checkbox"
                                            aria-label="Select every enquiry on this page"
                                            data-testid="sales-held-select-all"
                                            prop:checked=move || {
                                                selected.with(|selected| !selected.is_empty() && *selected == all_ids)
                                            }
                                            on:change=move |event| selected.set(
                                                if event_target_checked(&event) {
                                                    page_ids.clone()
                                                } else {
                                                    BTreeSet::new()
                                                },
                                            )
                                        />
                                    </th>
                                    <th>"Name"</th>
                                    <th>"Address"</th>
                                    <th>"Message"</th>
                                    <th>"Source"</th>
                                    <th>"Held because"</th>
                                    <th>"Received"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {items.iter().map(|row| {
                                    let id = field_text(row, "id");
                                    let checked_id = id.clone();
                                    let name = field_text(row, "name");
                                    view! {
                                        <tr>
                                            <td>
                                                <input
                                                    type="checkbox"
                                                    aria-label=format!("Select the enquiry from {name}")
                                                    data-testid="sales-held-select"
                                                    prop:checked=move || selected.with(|selected| selected.contains(&checked_id))
                                                    on:change=move |event| {
                                                        let checked = event_target_checked(&event);
                                                        selected.update(|selected| {
                                                            if checked {
                                                                selected.insert(id.clone());
                                                            } else {
                                                                selected.remove(&id);
                                                            }
                                                        });
                                                    }
                                                />
                                            </td>
                                            <td>{name}</td>
                                            <td>{field_text(row, "address")}</td>
                                            <td>
                                                {field_text(row, "message")}
                                                <div class="muted mono" data-testid="sales-held-reference">
                                                    "Reference: "{field_text(row, "reference")}
                                                </div>
                                                {held_details(row)
                                                    .into_iter()
                                                    .map(|line| view! {
                                                        <div class="muted" data-testid="sales-held-detail">{line}</div>
                                                    })
                                                    .collect_view()}
                                            </td>
                                            <td>{field_text(row, "source")}</td>
                                            <td>{held_reason(row)}</td>
                                            <td class="muted mono">{field_text(row, "created_at")}</td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
    }
}

#[component]
fn SdrPolicyPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let policy = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        async move { load_sdr_policy(ctx).await }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    view! {
        <section class="panel" style="margin-top:12px" data-testid="sales-sdr-policy">
            <div class="ph">
                <span>"SDR conversation policy"</span>
                <span class="muted">"sdr.policy_get"</span>
            </div>
            {move || {
                if !ctx.has_action("sdr.policy_get") {
                    return view! {
                        <Planned
                            title="SDR policy read is not in this role's manifest".to_owned()
                            detail="sdr.policy_get is required to read the tenant's SDR conversation policy; no policy is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                match policy.get() {
                    None => view! {
                        <p class="muted" data-testid="sales-sdr-policy-loading">"Reading the SDR policy…"</p>
                    }
                    .into_any(),
                    Some(Err(error)) => read_error(error, retry, "sales-sdr-policy-error"),
                    Some(Ok(output)) if output.is_null() => view! {
                        <div data-testid="sales-sdr-policy-empty">
                            <Empty message="No SDR policy row was returned for this tenant.".to_owned()/>
                        </div>
                    }
                    .into_any(),
                    Some(Ok(output)) => view! {
                        <dl class="kv" data-testid="sales-sdr-policy-result">
                            <dt>"Policy key"</dt>
                            <dd class="mono" data-testid="sales-sdr-policy-key">
                                {field_text(&output, "policy_key")}
                            </dd>
                            <dt>"Threshold"</dt>
                            <dd data-testid="sales-sdr-policy-threshold">
                                {field_text(&output, "qualification_threshold")}
                            </dd>
                            <dt>"Allowed channels"</dt>
                            <dd data-testid="sales-sdr-policy-channels">
                                {field_text(&output, "allowed_channels")}
                            </dd>
                            <dt>"Required criteria"</dt>
                            <dd data-testid="sales-sdr-policy-required">
                                {field_text(&output, "required_criteria")}
                            </dd>
                            <dt>"No outbound send"</dt>
                            <dd data-testid="sales-sdr-policy-no-outbound">
                                {field_text(&output, "no_outbound_send")}
                            </dd>
                            <dt>"Version"</dt>
                            <dd class="mono">{field_text(&output, "version")}</dd>
                        </dl>
                    }
                    .into_any(),
                }
            }}
        </section>
    }
}

fn icp_sales_detail(output: &Value) -> AnyView {
    let personas: Vec<Value> = output
        .get("personas")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let segments: Vec<Value> = output
        .get("segments")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    view! {
        <div data-testid="sales-icp-detail">
            <dl class="kv">
                <dt>"Id"</dt>
                <dd class="mono">{field_text(output, "id")}</dd>
                <dt>"Name"</dt>
                <dd>{field_text(output, "name")}</dd>
                <dt>"Strategy set"</dt>
                <dd class="mono">{field_text(output, "strategy_set_id")}</dd>
                <dt>"Summary"</dt>
                <dd>{field_text(output, "summary")}</dd>
                <dt>"Source"</dt>
                <dd>{nested_text(output, &["source", "title"])}</dd>
                <dt>"Version"</dt>
                <dd>{field_text(output, "version")}</dd>
            </dl>
            <h3>"Personas"</h3>
            {if personas.is_empty() {
                view! {
                    <div data-testid="sales-icp-personas-empty">
                        <Empty message="No persona recorded on this ICP profile.".to_owned()/>
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table" data-testid="sales-icp-personas">
                            <thead>
                                <tr>
                                    <th>"Name"</th>
                                    <th>"Role"</th>
                                    <th>"Needs"</th>
                                    <th>"Pains"</th>
                                    <th>"Triggers"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {personas.iter().map(|persona| view! {
                                    <tr>
                                        <td><strong>{field_text(persona, "name")}</strong></td>
                                        <td>{field_text(persona, "role_title")}</td>
                                        <td>{field_text(persona, "needs")}</td>
                                        <td>{field_text(persona, "pains")}</td>
                                        <td>{field_text(persona, "triggers")}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
            <h3>"Segments"</h3>
            {if segments.is_empty() {
                view! {
                    <div data-testid="sales-icp-segments-empty">
                        <Empty message="No segment recorded on this ICP profile.".to_owned()/>
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table" data-testid="sales-icp-segments">
                            <thead>
                                <tr>
                                    <th>"Name"</th>
                                    <th>"Description"</th>
                                    <th>"Criteria"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {segments.iter().map(|segment| view! {
                                    <tr>
                                        <td><strong>{field_text(segment, "name")}</strong></td>
                                        <td>{field_text(segment, "description")}</td>
                                        <td>{field_text(segment, "criteria")}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
            <p class="muted">
                <A href="/strategy/business-model-canvas">
                    "Open the strategy room for the artefact and ICP match reads ↗"
                </A>
            </p>
        </div>
    }
    .into_any()
}

#[component]
fn SalesIcpPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let profiles = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        async move { load_icp_profiles(ctx).await }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    let busy = RwSignal::new(false);
    let detail = RwSignal::new(Option::<Value>::None);
    let refusal = RwSignal::new(Option::<String>::None);
    let error = RwSignal::new(Option::<ApiError>::None);
    let last = RwSignal::new(Option::<String>::None);
    let run = Callback::new(move |id: String| {
        busy.set(true);
        refusal.set(None);
        error.set(None);
        detail.set(None);
        let client = ctx.client();
        leptos::task::spawn_local(async move {
            match client
                .invoke(
                    "strategy.icp_get",
                    json!({ "icp_profile_id": id }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => detail.set(Some(invocation.output)),
                Err(failure) => {
                    if crate::screens::merqi_reads::is_refusal(&failure) {
                        refusal.set(Some(format!(
                            "strategy.icp_get refused: {}",
                            refusal_text(&failure)
                        )));
                    } else {
                        error.set(Some(failure));
                    }
                }
            }
            busy.set(false);
        });
    });
    let retry_detail = Callback::new(move |_| {
        if let Some(id) = last.get() {
            run.run(id);
        }
    });

    view! {
        <section class="panel" style="margin-top:12px" data-testid="sales-icp-profiles">
            <div class="ph">
                <span>"ICP profiles"</span>
                <span class="muted">"strategy.icp_list · strategy.icp_get"</span>
            </div>
            <p class="muted">
                "The tenant's evidence-backed ICP profiles, personas and segments are read from the strategy actions; the strategy room carries the governed artefact and profiling reads. "
                <A href="/strategy/business-model-canvas">"Open the strategy room ↗"</A>
            </p>
            {move || {
                if !ctx.has_action("strategy.icp_list") {
                    return view! {
                        <Planned
                            title="ICP profiles are not in this role's manifest".to_owned()
                            detail="strategy.icp_list is required to read the tenant's ICP profiles; no profile is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <div>
                        {move || match profiles.get() {
                            None => view! {
                                <p class="muted" data-testid="sales-icp-profiles-loading">"Reading the ICP profiles…"</p>
                            }
                            .into_any(),
                            Some(Err(error)) => read_error(error, retry, "sales-icp-profiles-error"),
                            Some(Ok(items)) if items.is_empty() => view! {
                                <div data-testid="sales-icp-profiles-empty">
                                    <Empty message="No ICP profile exists in this tenant.".to_owned()/>
                                </div>
                            }
                            .into_any(),
                            Some(Ok(items)) => view! {
                                <div class="tablewrap">
                                    <table class="table" data-testid="sales-icp-profiles-table">
                                        <thead>
                                            <tr>
                                                <th>"Name"</th>
                                                <th>"Strategy set"</th>
                                                <th>"Summary"</th>
                                                <th class="num">"Version"</th>
                                                <th></th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {items.iter().map(|row| {
                                                let open_id = field_text(row, "id");
                                                view! {
                                                    <tr>
                                                        <td><strong>{field_text(row, "name")}</strong></td>
                                                        <td class="mono">{field_text(row, "strategy_set_id")}</td>
                                                        <td>{field_text(row, "summary")}</td>
                                                        <td class="num">{field_text(row, "version")}</td>
                                                        <td>
                                                            {ctx.has_action("strategy.icp_get").then(|| view! {
                                                                <button
                                                                    class="btn small"
                                                                    data-testid="sales-icp-open"
                                                                    on:click=move |_| {
                                                                        last.set(Some(open_id.clone()));
                                                                        run.run(open_id.clone());
                                                                    }
                                                                >
                                                                    "Read ICP"
                                                                </button>
                                                            })}
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }
                            .into_any(),
                        }}
                        <div data-testid="sales-icp-detail-region">
                            {move || {
                                if busy.get() {
                                    return view! {
                                        <p class="muted" data-testid="sales-icp-detail-loading">"Reading the ICP profile…"</p>
                                    }
                                    .into_any();
                                }
                                if let Some(failure) = error.get() {
                                    return read_error(failure, retry_detail, "sales-icp-detail-error");
                                }
                                if let Some(message) = refusal.get() {
                                    return view! {
                                        <p class="notice" role="alert" data-testid="sales-icp-detail-refusal">{message}</p>
                                    }
                                    .into_any();
                                }
                                match detail.get() {
                                    None => view! {
                                        <p class="muted" data-testid="sales-icp-detail-idle">
                                            "Choose an ICP profile and read its personas and segments."
                                        </p>
                                    }
                                    .into_any(),
                                    Some(output) => icp_sales_detail(&output),
                                }
                            }}
                        </div>
                    </div>
                }
                .into_any()
            }}
        </section>
    }
}

#[component]
fn SalesHandoversPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let handovers = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        async move { load_handovers(ctx).await }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    view! {
        <section class="panel" style="margin-top:12px" data-testid="sales-handovers">
            <div class="ph">
                <span>"Lead handovers"</span>
                <span class="muted">"lead.handover_list"</span>
            </div>
            {move || {
                if !ctx.has_action("lead.handover_list") {
                    return view! {
                        <Planned
                            title="Lead handovers are not in this role's manifest".to_owned()
                            detail="lead.handover_list is required to read the tenant's handover rows; no handover is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                match handovers.get() {
                    None => view! {
                        <p class="muted" data-testid="sales-handovers-loading">"Reading the lead handovers…"</p>
                    }
                    .into_any(),
                    Some(Err(error)) => read_error(error, retry, "sales-handovers-error"),
                    Some(Ok(items)) if items.is_empty() => view! {
                        <div data-testid="sales-handovers-empty">
                            <Empty message="No lead handover row in this tenant.".to_owned()/>
                        </div>
                    }
                    .into_any(),
                    Some(Ok(items)) => view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="sales-handovers-table">
                                <thead>
                                    <tr>
                                        <th>"Handover"</th>
                                        <th>"Card"</th>
                                        <th class="num">"Score"</th>
                                        <th>"Band"</th>
                                        <th>"Address"</th>
                                        <th>"Owner"</th>
                                        <th>"Created"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {items.iter().map(|row| view! {
                                        <tr>
                                            <td class="mono">{field_text(row, "handover_id")}</td>
                                            <td class="mono">{field_text(row, "card_id")}</td>
                                            <td class="num">{field_text(row, "score")}</td>
                                            <td>{field_text(row, "band")}</td>
                                            <td>{field_text(row, "address")}</td>
                                            <td class="mono">{field_text(row, "owner_id")}</td>
                                            <td class="muted mono">{field_text(row, "created_at")}</td>
                                        </tr>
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

#[component]
fn SalesLookupPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let mut initial = String::new();
    for (action, _, _) in SALES_LOOKUPS {
        if ctx.has_action(action) {
            initial = action.to_owned();
            break;
        }
    }
    let selected = RwSignal::new(initial);
    let id_input = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let result = RwSignal::new(Option::<(String, Value)>::None);
    let refusal = RwSignal::new(Option::<String>::None);
    let error = RwSignal::new(Option::<ApiError>::None);
    let last = RwSignal::new(Option::<(String, Value)>::None);

    let run = Callback::new(move |(action, input): (String, Value)| {
        busy.set(true);
        refusal.set(None);
        error.set(None);
        result.set(None);
        let client = ctx.client();
        leptos::task::spawn_local(async move {
            match client
                .invoke(&action, input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    result.set(Some((action.clone(), invocation.output)));
                }
                Err(failure) => {
                    if crate::screens::merqi_reads::is_refusal(&failure) {
                        refusal.set(Some(format!(
                            "{action} refused: {}",
                            refusal_text(&failure)
                        )));
                    } else {
                        error.set(Some(failure));
                    }
                }
            }
            busy.set(false);
        });
    });

    let submit = move |_| {
        let action = selected.get();
        if action.is_empty() {
            return;
        }
        if list_get_action(&action).is_some() {
            let input = json!({ "limit": 50 });
            last.set(Some((action.clone(), input.clone())));
            run.run((action, input));
            return;
        }
        let raw = id_input.get().trim().to_owned();
        if raw.is_empty() {
            busy.set(false);
            result.set(None);
            error.set(None);
            refusal.set(Some("Enter the record id to read.".to_owned()));
            return;
        }
        let input = if action == "contact.links" {
            json!({ "contact_card_id": raw, "limit": 50 })
        } else {
            let mut body = serde_json::Map::new();
            body.insert(lookup_field(&action).to_owned(), json!(raw));
            Value::Object(body)
        };
        last.set(Some((action.clone(), input.clone())));
        run.run((action, input));
    };

    let retry = Callback::new(move |_| {
        if let Some((action, input)) = last.get() {
            run.run((action, input));
        }
    });

    view! {
        <section class="panel" style="margin-top:12px" data-testid="sales-lookup">
            <div class="ph">
                <span>"Sales record lookup"</span>
                <span class="muted">"pipeline.get · pipeline.list · company.list · contact.list · opportunity.list · deal.list · contact.links"</span>
            </div>
            {move || {
                let mut permitted: Vec<(String, String)> = Vec::new();
                for (action, label, _) in SALES_LOOKUPS {
                    if ctx.has_action(action) {
                        permitted.push((action.to_owned(), label.to_owned()));
                    }
                }
                for (action, label, _) in SALES_LISTS {
                    if ctx.has_action(action) {
                        permitted.push((action.to_owned(), label.to_owned()));
                    }
                }
                if permitted.is_empty() {
                    return view! {
                        <Planned
                            title="Sales record reads are not in this role's manifest".to_owned()
                            detail="No pipeline, company, contact, opportunity or deal read is granted to this role; no record is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <div>
                        <div class="filterbar">
                            <label class="field">
                                <span>"Record action"</span>
                                <select
                                    aria-label="Sales record action"
                                    prop:value=move || selected.get()
                                    on:change=move |event| selected.set(select_value(&event))
                                >
                                    {permitted.iter().map(|(action, label)| view! {
                                        <option value=action.clone()>{label.clone()}</option>
                                    }).collect_view()}
                                </select>
                            </label>
                            <label class="field">
                                <span>"Record id"</span>
                                <input
                                    class="inp mono"
                                    aria-label="Sales record id"
                                    placeholder="uuid"
                                    prop:value=move || id_input.get()
                                    on:input=move |event| id_input.set(input_value(&event))
                                />
                            </label>
                            <button
                                class="btn primary"
                                data-testid="sales-lookup-read"
                                on:click=submit
                            >
                                "Read record"
                            </button>
                        </div>
                        {move || {
                            if busy.get() {
                                return view! {
                                    <p class="muted" data-testid="sales-lookup-loading">"Reading the record…"</p>
                                }
                                .into_any();
                            }
                            if let Some(failure) = error.get() {
                                return read_error(failure, retry, "sales-lookup-error");
                            }
                            if let Some(message) = refusal.get() {
                                return view! {
                                    <p class="notice" role="alert" data-testid="sales-lookup-refusal">{message}</p>
                                }
                                .into_any();
                            }
                            match result.get() {
                                None => view! {
                                    <p class="muted" data-testid="sales-lookup-idle">
                                        "Choose a sales record action, enter its id and read it."
                                    </p>
                                }
                                .into_any(),
                                Some((action, output)) if list_get_action(&action).is_some() => {
                                    let items = rows(&output);
                                    if items.is_empty() {
                                        view! {
                                            <div data-testid="sales-lookup-empty">
                                                <Empty message="No matching sales record in this tenant.".to_owned()/>
                                            </div>
                                        }
                                        .into_any()
                                    } else {
                                        let open_action = list_get_action(&action).unwrap_or_default().to_owned();
                                        view! {
                                            <div class="tablewrap">
                                                <table class="table" data-testid="sales-list-table">
                                                    <thead>
                                                        <tr>
                                                            <th>"Id"</th>
                                                            <th>"Name"</th>
                                                            <th>"Detail"</th>
                                                            <th class="num">"Version"</th>
                                                            <th></th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {items.iter().map(|row| {
                                                            let row_id = field_text(row, "id");
                                                            let get_id = row_id.clone();
                                                            let row_name = list_row_name(row);
                                                            let row_detail = list_row_detail(&action, row);
                                                            let row_version = field_text(row, "version");
                                                            let button_open = open_action.clone();
                                                            view! {
                                                                <tr>
                                                                    <td class="mono">{row_id}</td>
                                                                    <td><strong>{row_name}</strong></td>
                                                                    <td>{row_detail}</td>
                                                                    <td class="num">{row_version}</td>
                                                                    <td>
                                                                        {(!open_action.is_empty() && ctx.has_action(&open_action)).then(|| view! {
                                                                            <button
                                                                                class="btn small"
                                                                                data-testid="sales-list-open"
                                                                                on:click=move |_| {
                                                                                    let mut body = serde_json::Map::new();
                                                                                    body.insert(
                                                                                        lookup_field(&button_open).to_owned(),
                                                                                        json!(get_id.clone()),
                                                                                    );
                                                                                    let input = Value::Object(body);
                                                                                    last.set(Some((button_open.clone(), input.clone())));
                                                                                    run.run((button_open.clone(), input));
                                                                                }
                                                                            >
                                                                                "Read record"
                                                                            </button>
                                                                        })}
                                                                    </td>
                                                                </tr>
                                                            }
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        }
                                        .into_any()
                                    }
                                }
                                Some((action, output)) if action == "contact.links" => {
                                    let links = rows(&output);
                                    if links.is_empty() {
                                        view! {
                                            <div data-testid="sales-lookup-empty">
                                                <Empty message="No contact link returned for this card.".to_owned()/>
                                            </div>
                                        }
                                        .into_any()
                                    } else {
                                        view! {
                                            <div class="tablewrap">
                                                <table class="table" data-testid="sales-lookup-links">
                                                    <thead>
                                                        <tr>
                                                            <th>"Contact card"</th>
                                                            <th>"Company card"</th>
                                                            <th>"Relation"</th>
                                                            <th>"Role"</th>
                                                            <th>"Primary"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {links.iter().map(|row| view! {
                                                            <tr>
                                                                <td class="mono">{field_text(row, "contact_card_id")}</td>
                                                                <td class="mono">{field_text(row, "company_card_id")}</td>
                                                                <td>{field_text(row, "relation")}</td>
                                                                <td>{field_text(row, "role_title")}</td>
                                                                <td>{field_text(row, "is_primary")}</td>
                                                            </tr>
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        }
                                        .into_any()
                                    }
                                }
                                Some((_, output)) => detail_table(&output, "sales-lookup-detail"),
                            }
                        }}
                    </div>
                }
                .into_any()
            }}
        </section>
    }
}
