//! Marketing & GTM — the served campaign, lead and go-to-market engine surfaces.
//!
//! Every panel reads a real registry action through the one action client: `campaign.list`,
//! `gtm.plan_list`, `gtm.cadence_list`, `gtm.run_list` and `lead.handover_list` render the
//! tenant's pages directly, the record lookup invokes `campaign.get`, `gtm.plan_get`,
//! `gtm.cadence_get`, `gtm.run_get`, `lead.qualification_get` and `lead.handover_get` by id, and
//! the GTM measurements panel states the honest absence of a served measurement read action at
//! HEAD (`gtm.measurement_record` is a write, not a read). The campaign management panel reads a
//! selected campaign's lifecycle (`campaign.lifecycle_get`), targets (`campaign.target_list`),
//! members (`campaign.member_list`), budget (`campaign.budget_get`), usage roll-up
//! (`campaign.usage_get`), performance reports (`campaign.performance_report_list`) and QC
//! findings (`campaign.qc_findings_get`), and offers the lifecycle writes (`campaign.pause`,
//! `campaign.resume`, `campaign.close`, `campaign.archive`, `campaign.schedule_set`,
//! `campaign.budget_set`) with a confirmation prompt on the irreversible `close`/`archive`
//! transitions. Every read is gated by the caller's manifest: an absent action names itself, an
//! empty page is the empty state, a 5xx is the shared error panel with a retry, and a 4xx refusal
//! is the server's own sentence verbatim. No fixture row is rendered and no figure is invented.

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, Planned};
use crate::screens::merqi_reads::{
    detail_table, field_text, input_value, nested_text, read_error, refusal_text, select_value,
};
use crate::screens::v2_data::read_all_rows;
use crate::state::AppCtx;

/// The served get reads the record lookup can invoke, with the input field each names.
const MARKETING_LOOKUPS: [(&str, &str, &str); 6] = [
    ("campaign.get", "Campaign", "campaign_id"),
    ("gtm.plan_get", "GTM plan", "plan_id"),
    ("gtm.cadence_get", "GTM cadence", "cadence_id"),
    ("gtm.run_get", "GTM run", "gtm_run_id"),
    ("lead.qualification_get", "Lead qualification", "card_id"),
    ("lead.handover_get", "Lead handover", "handover_id"),
];

fn lookup_field(action: &str) -> &'static str {
    MARKETING_LOOKUPS
        .iter()
        .find(|(name, _, _)| *name == action)
        .map(|(_, _, field)| *field)
        .unwrap_or("campaign_id")
}

async fn load_page(ctx: AppCtx, action: &str) -> Result<Vec<Value>, ApiError> {
    if !ctx.has_action(action) {
        return Ok(Vec::new());
    }
    let client = ctx.client();
    read_all_rows(&client, action, json!({ "limit": 50 })).await
}

#[component]
pub fn MarketingScreen() -> impl IntoView {
    view! {
        <section class="screen" data-testid="marketing-screen" aria-labelledby="marketing-title">
            <header class="screen-head">
                <div>
                    <h1 id="marketing-title">"Marketing & GTM"</h1>
                    <p class="muted">
                        "Campaigns, campaign management (lifecycle, targets, members, budget and usage, performance reports, QC findings), lead handovers and the governed GTM engine (plans, cadences and loop runs), read through the served campaign.*, lead.* and gtm.* actions. Each read is a real action gated by the manifest; no fixture row is rendered."
                    </p>
                </div>
            </header>
            <CampaignsPanel/>
            <CampaignManagementPanel/>
            <GtmPlansPanel/>
            <GtmCadencesPanel/>
            <GtmRunsPanel/>
            <GtmMeasurementsPanel/>
            <MarketingHandoversPanel/>
            <MarketingLookupPanel/>
        </section>
    }
}

#[component]
fn CampaignsPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        async move { load_page(ctx, "campaign.list").await }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    view! {
        <section class="panel" style="margin-top:12px" data-testid="marketing-campaigns">
            <div class="ph">
                <span>"Campaigns"</span>
                <span class="muted">"campaign.list"</span>
            </div>
            {move || {
                if !ctx.has_action("campaign.list") {
                    return view! {
                        <Planned
                            title="Campaigns are not in this role's manifest".to_owned()
                            detail="campaign.list is required to read the tenant's campaigns; no campaign is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                match data.get() {
                    None => view! {
                        <p class="muted" data-testid="marketing-campaigns-loading">"Reading the campaigns…"</p>
                    }
                    .into_any(),
                    Some(Err(error)) => read_error(error, retry, "marketing-campaigns-error"),
                    Some(Ok(items)) if items.is_empty() => view! {
                        <div data-testid="marketing-campaigns-empty">
                            <Empty message="No campaign row in this tenant.".to_owned()/>
                        </div>
                    }
                    .into_any(),
                    Some(Ok(items)) => view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="marketing-campaigns-table">
                                <thead>
                                    <tr>
                                        <th>"Name"</th>
                                        <th>"Status"</th>
                                        <th>"Strategy set"</th>
                                        <th>"Programme"</th>
                                        <th class="num">"Captured"</th>
                                        <th class="num">"Qualified"</th>
                                        <th class="num">"Handed over"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {items.iter().map(|row| view! {
                                        <tr>
                                            <td><strong>{field_text(row, "name")}</strong></td>
                                            <td>{field_text(row, "status")}</td>
                                            <td>{nested_text(row, &["strategy_set", "title"])}</td>
                                            <td>{nested_text(row, &["programme", "name"])}</td>
                                            <td class="num">{nested_text(row, &["lead_counts", "captured"])}</td>
                                            <td class="num">{nested_text(row, &["lead_counts", "qualified"])}</td>
                                            <td class="num">{nested_text(row, &["lead_counts", "handed_over"])}</td>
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

/// Run one campaign management write through the action client and surface the server's
/// refusal sentence verbatim (a non-refusal transport/server failure is shown as its message).
fn run_campaign_write(
    ctx: AppCtx,
    action: &'static str,
    input: Value,
    refresh: RwSignal<u32>,
    notice: RwSignal<Option<String>>,
    refusal: RwSignal<Option<String>>,
    success: &'static str,
) {
    notice.set(None);
    refusal.set(None);
    let client = ctx.client();
    leptos::task::spawn_local(async move {
        match client.invoke(action, input, InvokeOptions::default()).await {
            Ok(_) => {
                notice.set(Some(success.to_owned()));
                refresh.update(|count| *count += 1);
            }
            Err(error) => {
                if crate::screens::merqi_reads::is_refusal(&error) {
                    refusal.set(Some(format!("{action} refused: {}", refusal_text(&error))));
                } else {
                    refusal.set(Some(error.to_string()));
                }
            }
        }
    });
}

/// Writes `value` only when it differs from the current value. `RwSignal::set` notifies its
/// subscribers on every call (even for an equal value), so an effect that writes a signal it
/// also reads would otherwise re-queue itself forever.
fn set_if_changed<T>(signal: RwSignal<T>, value: T)
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    if signal.get_untracked() != value {
        signal.set(value);
    }
}

fn unmeasured_sources(items: &[Value]) -> AnyView {
    if items.is_empty() {
        return view! { <span></span> }.into_any();
    }
    view! {
        <ul data-testid="marketing-qc-unmeasured-sources">
            {items.iter().map(|item| view! {
                <li>
                    <span class="mono">{field_text(item, "source")}</span>
                    ": "
                    {field_text(item, "reason")}
                </li>
            }).collect_view()}
        </ul>
    }
    .into_any()
}

#[component]
fn CampaignManagementPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let campaigns = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        async move { load_page(ctx, "campaign.list").await }
    });

    let id_draft = RwSignal::new(String::new());
    let selected_id = RwSignal::new(String::new());
    let refresh = RwSignal::new(0_u32);
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    let lifecycle = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = selected_id.get().trim().to_owned();
        let permitted = ctx.has_action("campaign.lifecycle_get");
        async move {
            if id.is_empty() || !permitted {
                return Ok(None);
            }
            let client = ctx.client();
            let invocation = client
                .invoke(
                    "campaign.lifecycle_get",
                    json!({ "campaign_id": id }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok::<Option<Value>, ApiError>(Some(invocation.output))
        }
    });
    let targets = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = selected_id.get().trim().to_owned();
        let permitted = ctx.has_action("campaign.target_list");
        async move {
            if id.is_empty() || !permitted {
                return Ok(Vec::new());
            }
            let client = ctx.client();
            read_all_rows(
                &client,
                "campaign.target_list",
                json!({ "campaign_id": id, "limit": 50 }),
            )
            .await
        }
    });
    let members = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = selected_id.get().trim().to_owned();
        let permitted = ctx.has_action("campaign.member_list");
        async move {
            if id.is_empty() || !permitted {
                return Ok(Vec::new());
            }
            let client = ctx.client();
            read_all_rows(
                &client,
                "campaign.member_list",
                json!({ "campaign_id": id, "limit": 50 }),
            )
            .await
        }
    });
    let budget = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = selected_id.get().trim().to_owned();
        let permitted = ctx.has_action("campaign.budget_get");
        async move {
            if id.is_empty() || !permitted {
                return Ok(None);
            }
            let client = ctx.client();
            match client
                .invoke(
                    "campaign.budget_get",
                    json!({ "campaign_id": id }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => Ok(Some(invocation.output)),
                // `ActionError::resource_not_found("such campaign budget")` renders the detail
                // verbatim as "no such campaign budget in this tenant".
                Err(ApiError::NotFound(detail))
                    if detail == "no such campaign budget in this tenant" =>
                {
                    Ok(None)
                }
                Err(error) => Err(error),
            }
        }
    });
    let usage = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = selected_id.get().trim().to_owned();
        let permitted = ctx.has_action("campaign.usage_get");
        async move {
            if id.is_empty() || !permitted {
                return Ok(None);
            }
            let client = ctx.client();
            let invocation = client
                .invoke(
                    "campaign.usage_get",
                    json!({ "campaign_id": id }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok::<Option<Value>, ApiError>(Some(invocation.output))
        }
    });
    let reports = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = selected_id.get().trim().to_owned();
        let permitted = ctx.has_action("campaign.performance_report_list");
        async move {
            if id.is_empty() || !permitted {
                return Ok(Vec::new());
            }
            let client = ctx.client();
            read_all_rows(
                &client,
                "campaign.performance_report_list",
                json!({ "campaign_id": id, "limit": 50 }),
            )
            .await
        }
    });
    let qc = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = selected_id.get().trim().to_owned();
        let permitted = ctx.has_action("campaign.qc_findings_get");
        async move {
            if id.is_empty() || !permitted {
                return Ok(None);
            }
            let client = ctx.client();
            let invocation = client
                .invoke(
                    "campaign.qc_findings_get",
                    json!({ "campaign_id": id }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok::<Option<Value>, ApiError>(Some(invocation.output))
        }
    });

    let reason = RwSignal::new(String::new());
    let schedule_start = RwSignal::new(String::new());
    let schedule_end = RwSignal::new(String::new());
    let budget_ceiling = RwSignal::new(String::new());
    let budget_threshold = RwSignal::new(String::new());
    let budget_approval = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);
    let refusal = RwSignal::new(Option::<String>::None);
    let schedule_seeded_for = RwSignal::new(Option::<String>::None);

    // Prefill the schedule form with the selected campaign's current window. `campaign.schedule_set`
    // replaces both bounds on every call (an absent field clears the stored bound, see
    // `CampaignScheduleSetIn`), so showing the current values is what lets an edit to one bound
    // preserve the other; emptying a field explicitly clears that bound. Seed once per selected
    // campaign: a refresh of the same row must not overwrite unsaved edits, and a row belonging
    // to the previous selection is cleared rather than posted to the new campaign.
    Effect::new(move |_| {
        let id = selected_id.get().trim().to_owned();
        if id.is_empty() {
            set_if_changed(schedule_seeded_for, None);
            set_if_changed(schedule_start, String::new());
            set_if_changed(schedule_end, String::new());
            return;
        }
        if schedule_seeded_for.get_untracked().as_deref() == Some(id.as_str()) {
            return;
        }
        match lifecycle.get() {
            Some(Ok(Some(output)))
                if output.get("id").and_then(Value::as_str) == Some(id.as_str()) =>
            {
                set_if_changed(
                    schedule_start,
                    output
                        .get("schedule_start_at")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                );
                set_if_changed(
                    schedule_end,
                    output
                        .get("schedule_end_at")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                );
                set_if_changed(schedule_seeded_for, Some(id));
            }
            // Loading, the previous campaign's row, a refusal and a non-permitted read all
            // clear the fields until the selected campaign's own row arrives.
            _ => {
                set_if_changed(schedule_seeded_for, None);
                set_if_changed(schedule_start, String::new());
                set_if_changed(schedule_end, String::new());
            }
        }
    });

    view! {
        <section class="panel" style="margin-top:12px" data-testid="marketing-campaign-management">
            <div class="ph">
                <span>"Campaign management"</span>
                <span class="muted">"campaign.lifecycle_get · campaign.target_list · campaign.member_list · campaign.budget_get · campaign.usage_get · campaign.performance_report_list · campaign.qc_findings_get"</span>
            </div>
            {move || {
                if !ctx.has_action("campaign.lifecycle_get") {
                    return view! {
                        <Planned
                            title="Campaign management is not in this role's manifest".to_owned()
                            detail="campaign.lifecycle_get is required to read a campaign's management state; no lifecycle, budget, usage, report or finding is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <div>
                        <div class="filterbar">
                            <label class="field">
                                <span>"Managed campaign"</span>
                                <select
                                    aria-label="Managed campaign"
                                    data-testid="marketing-management-select"
                                    on:change=move |event| {
                                        let value = select_value(&event);
                                        id_draft.set(value.clone());
                                        selected_id.set(value);
                                    }
                                >
                                    <option value="" selected=move || id_draft.get().is_empty()>"Choose a campaign"</option>
                                    {move || match campaigns.get() {
                                        Some(Ok(items)) => items.iter().map(|row| {
                                            let id = field_text(row, "id");
                                            let id_selected = id.clone();
                                            let name = field_text(row, "name");
                                            view! {
                                                <option
                                                    value=id.clone()
                                                    selected=move || id_draft.get() == id_selected
                                                >
                                                    {format!("{name} ({id})")}
                                                </option>
                                            }
                                        }).collect_view().into_any(),
                                        Some(Err(error)) => view! {
                                            <option>{format!("Unavailable: {error}")}</option>
                                        }.into_any(),
                                        None => view! {
                                            <option>"Loading campaigns…"</option>
                                        }.into_any(),
                                    }}
                                </select>
                            </label>
                            <label class="field">
                                <span>"Campaign management id"</span>
                                <input
                                    class="inp mono"
                                    aria-label="Campaign management id"
                                    data-testid="marketing-management-id"
                                    placeholder="uuid"
                                    prop:value=move || id_draft.get()
                                    on:input=move |event| id_draft.set(input_value(&event))
                                />
                            </label>
                            <button
                                class="btn primary"
                                data-testid="marketing-management-read"
                                on:click=move |_| {
                                    selected_id.set(id_draft.get().trim().to_owned());
                                }
                            >
                                "Read campaign management"
                            </button>
                        </div>
                        {move || notice.get().map(|message| view! {
                            <p class="notice" role="status" data-testid="marketing-management-notice">{message}</p>
                        })}
                        {move || refusal.get().map(|message| view! {
                            <p class="notice" role="alert" data-testid="marketing-management-refusal">{message}</p>
                        })}
                        {move || {
                            if selected_id.get().trim().is_empty() {
                                return view! {
                                    <p class="muted" data-testid="marketing-management-idle">
                                        "Choose a campaign and read its lifecycle, targets, members, budget, usage, performance reports and QC findings."
                                    </p>
                                }
                                .into_any();
                            }
                            view! {
                                <div>
                                    <h3>"Lifecycle"</h3>
                                    {move || match lifecycle.get() {
                                        None => view! {
                                            <p class="muted" data-testid="marketing-lifecycle-loading">"Reading the campaign lifecycle…"</p>
                                        }
                                        .into_any(),
                                        Some(Err(error)) => read_error(error, retry, "marketing-lifecycle-error"),
                                        Some(Ok(None)) => view! {
                                            <p class="muted" data-testid="marketing-lifecycle-loading">"Reading the campaign lifecycle…"</p>
                                        }
                                        .into_any(),
                                        Some(Ok(Some(output))) => view! {
                                            <dl class="kv" data-testid="marketing-lifecycle-detail">
                                                <dt>"Id"</dt>
                                                <dd class="mono">{field_text(&output, "id")}</dd>
                                                <dt>"Name"</dt>
                                                <dd>{field_text(&output, "name")}</dd>
                                                <dt>"Lifecycle status"</dt>
                                                <dd data-testid="marketing-lifecycle-status">{field_text(&output, "lifecycle_status")}</dd>
                                                <dt>"Legacy status"</dt>
                                                <dd>{field_text(&output, "status")}</dd>
                                                <dt>"Schedule start"</dt>
                                                <dd class="muted mono">{field_text(&output, "schedule_start_at")}</dd>
                                                <dt>"Schedule end"</dt>
                                                <dd class="muted mono">{field_text(&output, "schedule_end_at")}</dd>
                                                <dt>"Budget"</dt>
                                                <dd class="mono">{field_text(&output, "budget_id")}</dd>
                                                <dt>"ICP profile"</dt>
                                                <dd class="mono">{field_text(&output, "icp_profile_id")}</dd>
                                                <dt>"Version"</dt>
                                                <dd>{field_text(&output, "version")}</dd>
                                            </dl>
                                        }
                                        .into_any(),
                                    }}
                                    <h3>"Lifecycle controls"</h3>
                                    <div class="filterbar" data-testid="marketing-management-controls">
                                        <label class="field">
                                            <span>"Transition reason"</span>
                                            <input
                                                class="inp"
                                                aria-label="Transition reason"
                                                data-testid="marketing-transition-reason"
                                                placeholder="optional"
                                                prop:value=move || reason.get()
                                                on:input=move |event| reason.set(input_value(&event))
                                            />
                                        </label>
                                        {ctx.has_action("campaign.pause").then(|| view! {
                                            <button
                                                class="btn small"
                                                data-testid="marketing-control-pause"
                                                on:click=move |_| {
                                                    let id = selected_id.get();
                                                    let mut input = json!({ "campaign_id": id });
                                                    let why = reason.get().trim().to_owned();
                                                    if !why.is_empty() {
                                                        input["reason"] = Value::String(why);
                                                    }
                                                    run_campaign_write(
                                                        ctx,
                                                        "campaign.pause",
                                                        input,
                                                        refresh,
                                                        notice,
                                                        refusal,
                                                        "Campaign paused.",
                                                    );
                                                }
                                            >
                                                "Pause"
                                            </button>
                                        })}
                                        {ctx.has_action("campaign.resume").then(|| view! {
                                            <button
                                                class="btn small"
                                                data-testid="marketing-control-resume"
                                                on:click=move |_| {
                                                    let id = selected_id.get();
                                                    let mut input = json!({ "campaign_id": id });
                                                    let why = reason.get().trim().to_owned();
                                                    if !why.is_empty() {
                                                        input["reason"] = Value::String(why);
                                                    }
                                                    run_campaign_write(
                                                        ctx,
                                                        "campaign.resume",
                                                        input,
                                                        refresh,
                                                        notice,
                                                        refusal,
                                                        "Campaign resumed.",
                                                    );
                                                }
                                            >
                                                "Resume"
                                            </button>
                                        })}
                                        {ctx.has_action("campaign.close").then(|| view! {
                                            <button
                                                class="btn small"
                                                data-testid="marketing-control-close"
                                                on:click=move |_| {
                                                    let confirmed = web_sys::window()
                                                        .and_then(|window| {
                                                            window
                                                                .confirm_with_message(
                                                                    "Close this campaign? A closed campaign leaves the active lifecycle.",
                                                                )
                                                                .ok()
                                                        })
                                                        .unwrap_or(false);
                                                    if !confirmed {
                                                        return;
                                                    }
                                                    let id = selected_id.get();
                                                    let mut input = json!({ "campaign_id": id });
                                                    let why = reason.get().trim().to_owned();
                                                    if !why.is_empty() {
                                                        input["reason"] = Value::String(why);
                                                    }
                                                    run_campaign_write(
                                                        ctx,
                                                        "campaign.close",
                                                        input,
                                                        refresh,
                                                        notice,
                                                        refusal,
                                                        "Campaign closed.",
                                                    );
                                                }
                                            >
                                                "Close"
                                            </button>
                                        })}
                                        {ctx.has_action("campaign.archive").then(|| view! {
                                            <button
                                                class="btn small"
                                                data-testid="marketing-control-archive"
                                                on:click=move |_| {
                                                    let confirmed = web_sys::window()
                                                        .and_then(|window| {
                                                            window
                                                                .confirm_with_message(
                                                                    "Archive this campaign? Archiving is terminal and cannot be undone.",
                                                                )
                                                                .ok()
                                                        })
                                                        .unwrap_or(false);
                                                    if !confirmed {
                                                        return;
                                                    }
                                                    let id = selected_id.get();
                                                    let mut input = json!({ "campaign_id": id });
                                                    let why = reason.get().trim().to_owned();
                                                    if !why.is_empty() {
                                                        input["reason"] = Value::String(why);
                                                    }
                                                    run_campaign_write(
                                                        ctx,
                                                        "campaign.archive",
                                                        input,
                                                        refresh,
                                                        notice,
                                                        refusal,
                                                        "Campaign archived.",
                                                    );
                                                }
                                            >
                                                "Archive"
                                            </button>
                                        })}
                                    </div>
                                    {ctx.has_action("campaign.schedule_set").then(|| view! {
                                        <div class="filterbar" data-testid="marketing-schedule-form">
                                            <label class="field">
                                                <span>"Schedule start (RFC 3339)"</span>
                                                <input
                                                    class="inp mono"
                                                    aria-label="Schedule start"
                                                    data-testid="marketing-schedule-start"
                                                    placeholder="2026-12-22T00:00:00Z"
                                                    prop:value=move || schedule_start.get()
                                                    on:input=move |event| schedule_start.set(input_value(&event))
                                                />
                                            </label>
                                            <label class="field">
                                                <span>"Schedule end (RFC 3339)"</span>
                                                <input
                                                    class="inp mono"
                                                    aria-label="Schedule end"
                                                    data-testid="marketing-schedule-end"
                                                    placeholder="2026-12-31T00:00:00Z"
                                                    prop:value=move || schedule_end.get()
                                                    on:input=move |event| schedule_end.set(input_value(&event))
                                                />
                                            </label>
                                            <button
                                                class="btn small"
                                                data-testid="marketing-schedule-set"
                                                on:click=move |_| {
                                                    let id = selected_id.get();
                                                    let mut input = json!({ "campaign_id": id });
                                                    let start = schedule_start.get().trim().to_owned();
                                                    let end = schedule_end.get().trim().to_owned();
                                                    if !start.is_empty() {
                                                        input["starts_at"] = Value::String(start);
                                                    }
                                                    if !end.is_empty() {
                                                        input["ends_at"] = Value::String(end);
                                                    }
                                                    run_campaign_write(
                                                        ctx,
                                                        "campaign.schedule_set",
                                                        input,
                                                        refresh,
                                                        notice,
                                                        refusal,
                                                        "Campaign schedule saved.",
                                                    );
                                                }
                                            >
                                                "Set schedule"
                                            </button>
                                        </div>
                                    })}
                                    {ctx.has_action("campaign.schedule_set").then(|| view! {
                                        <p class="field-hint" data-testid="marketing-schedule-hint">
                                            "Prefilled from the campaign's current schedule; an empty field clears that bound because the server replaces both bounds on every call."
                                        </p>
                                    })}
                                    {ctx.has_action("campaign.budget_set").then(|| view! {
                                        <div class="filterbar" data-testid="marketing-budget-form">
                                            <label class="field">
                                                <span>"Budget ceiling USD"</span>
                                                <input
                                                    class="inp mono"
                                                    aria-label="Budget ceiling USD"
                                                    data-testid="marketing-budget-ceiling"
                                                    placeholder="100"
                                                    prop:value=move || budget_ceiling.get()
                                                    on:input=move |event| budget_ceiling.set(input_value(&event))
                                                />
                                            </label>
                                            <label class="field">
                                                <span>"Approval threshold USD"</span>
                                                <input
                                                    class="inp mono"
                                                    aria-label="Approval threshold USD"
                                                    data-testid="marketing-budget-threshold"
                                                    placeholder="80"
                                                    prop:value=move || budget_threshold.get()
                                                    on:input=move |event| budget_threshold.set(input_value(&event))
                                                />
                                            </label>
                                            <label class="field">
                                                <span>"Budget approval id"</span>
                                                <input
                                                    class="inp mono"
                                                    aria-label="Budget approval id"
                                                    data-testid="marketing-budget-approval"
                                                    placeholder="uuid (needed to raise a ceiling)"
                                                    prop:value=move || budget_approval.get()
                                                    on:input=move |event| budget_approval.set(input_value(&event))
                                                />
                                            </label>
                                            <button
                                                class="btn small"
                                                data-testid="marketing-budget-set"
                                                on:click=move |_| {
                                                    let id = selected_id.get();
                                                    let ceiling_raw = budget_ceiling.get().trim().to_owned();
                                                    let ceiling: f64 = match ceiling_raw.parse() {
                                                        Ok(value) => value,
                                                        Err(_) => {
                                                            notice.set(None);
                                                            refusal.set(Some(
                                                                "Enter a numeric budget ceiling in USD.".to_owned(),
                                                            ));
                                                            return;
                                                        }
                                                    };
                                                    let mut input = json!({
                                                        "campaign_id": id,
                                                        "ceiling_usd": ceiling,
                                                    });
                                                    let threshold_raw = budget_threshold.get().trim().to_owned();
                                                    if !threshold_raw.is_empty() {
                                                        match threshold_raw.parse::<f64>() {
                                                            Ok(value) => {
                                                                input["approval_threshold_usd"] = json!(value);
                                                            }
                                                            Err(_) => {
                                                                notice.set(None);
                                                                refusal.set(Some(
                                                                    "Enter a numeric approval threshold in USD.".to_owned(),
                                                                ));
                                                                return;
                                                            }
                                                        }
                                                    }
                                                    let approval = budget_approval.get().trim().to_owned();
                                                    if !approval.is_empty() {
                                                        input["approval_id"] = Value::String(approval);
                                                    }
                                                    run_campaign_write(
                                                        ctx,
                                                        "campaign.budget_set",
                                                        input,
                                                        refresh,
                                                        notice,
                                                        refusal,
                                                        "Campaign budget saved.",
                                                    );
                                                }
                                            >
                                                "Set budget"
                                            </button>
                                        </div>
                                    })}
                                    <h3>"Targets"</h3>
                                    {move || match targets.get() {
                                        None => view! {
                                            <p class="muted" data-testid="marketing-targets-loading">"Reading the campaign targets…"</p>
                                        }
                                        .into_any(),
                                        Some(Err(error)) => read_error(error, retry, "marketing-targets-error"),
                                        Some(Ok(items)) if items.is_empty() => view! {
                                            <div data-testid="marketing-targets-empty">
                                                <Empty message="No target is assigned to this campaign.".to_owned()/>
                                            </div>
                                        }
                                        .into_any(),
                                        Some(Ok(items)) => view! {
                                            <div class="tablewrap">
                                                <table class="table" data-testid="marketing-targets-table">
                                                    <thead>
                                                        <tr>
                                                            <th>"Kind"</th>
                                                            <th>"Target"</th>
                                                            <th>"Ref"</th>
                                                            <th>"Label"</th>
                                                            <th>"Source"</th>
                                                            <th>"Created"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {items.iter().map(|row| view! {
                                                            <tr>
                                                                <td>{field_text(row, "target_kind")}</td>
                                                                <td class="mono">{field_text(row, "target_id")}</td>
                                                                <td class="mono">{field_text(row, "target_ref")}</td>
                                                                <td>{field_text(row, "label")}</td>
                                                                <td>{field_text(row, "source")}</td>
                                                                <td class="muted mono">{field_text(row, "created_at")}</td>
                                                            </tr>
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        }
                                        .into_any(),
                                    }}
                                    <h3>"Members"</h3>
                                    {move || match members.get() {
                                        None => view! {
                                            <p class="muted" data-testid="marketing-members-loading">"Reading the campaign members…"</p>
                                        }
                                        .into_any(),
                                        Some(Err(error)) => read_error(error, retry, "marketing-members-error"),
                                        Some(Ok(items)) if items.is_empty() => view! {
                                            <div data-testid="marketing-members-empty">
                                                <Empty message="No member is assigned to this campaign.".to_owned()/>
                                            </div>
                                        }
                                        .into_any(),
                                        Some(Ok(items)) => view! {
                                            <div class="tablewrap">
                                                <table class="table" data-testid="marketing-members-table">
                                                    <thead>
                                                        <tr>
                                                            <th>"User"</th>
                                                            <th>"Role"</th>
                                                            <th>"Created"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {items.iter().map(|row| view! {
                                                            <tr>
                                                                <td class="mono">{field_text(row, "user_id")}</td>
                                                                <td>{field_text(row, "role")}</td>
                                                                <td class="muted mono">{field_text(row, "created_at")}</td>
                                                            </tr>
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        }
                                        .into_any(),
                                    }}
                                    <h3>"Budget"</h3>
                                    {move || match budget.get() {
                                        None => view! {
                                            <p class="muted" data-testid="marketing-budget-loading">"Reading the campaign budget…"</p>
                                        }
                                        .into_any(),
                                        Some(Err(error)) => read_error(error, retry, "marketing-budget-error"),
                                        Some(Ok(None)) => view! {
                                            <div data-testid="marketing-budget-empty">
                                                <Empty message="No budget is set for this campaign.".to_owned()/>
                                            </div>
                                        }
                                        .into_any(),
                                        Some(Ok(Some(output))) => view! {
                                            <dl class="kv" data-testid="marketing-budget-detail">
                                                <dt>"Ceiling USD"</dt>
                                                <dd>{field_text(&output, "ceiling_usd")}</dd>
                                                <dt>"Effective ceiling USD"</dt>
                                                <dd>{field_text(&output, "effective_ceiling_usd")}</dd>
                                                <dt>"Approval threshold USD"</dt>
                                                <dd>{field_text(&output, "approval_threshold_usd")}</dd>
                                                <dt>"Spent USD"</dt>
                                                <dd>{field_text(&output, "spent_usd")}</dd>
                                                <dt>"Remaining USD"</dt>
                                                <dd>{field_text(&output, "remaining_usd")}</dd>
                                                <dt>"State"</dt>
                                                <dd data-testid="marketing-budget-state">{field_text(&output, "state")}</dd>
                                                <dt>"Pending approval"</dt>
                                                <dd class="mono">{field_text(&output, "pending_approval_id")}</dd>
                                                <dt>"Approved approval"</dt>
                                                <dd class="mono">{field_text(&output, "approved_approval_id")}</dd>
                                                <dt>"Version"</dt>
                                                <dd>{field_text(&output, "version")}</dd>
                                            </dl>
                                        }
                                        .into_any(),
                                    }}
                                    <h3>"Usage"</h3>
                                    {move || match usage.get() {
                                        None => view! {
                                            <p class="muted" data-testid="marketing-usage-loading">"Reading the campaign usage…"</p>
                                        }
                                        .into_any(),
                                        Some(Err(error)) => read_error(error, retry, "marketing-usage-error"),
                                        Some(Ok(None)) => view! {
                                            <p class="muted" data-testid="marketing-usage-loading">"Reading the campaign usage…"</p>
                                        }
                                        .into_any(),
                                        Some(Ok(Some(output))) => view! {
                                            <dl class="kv" data-testid="marketing-usage-detail">
                                                <dt>"State"</dt>
                                                <dd data-testid="marketing-usage-state">{field_text(&output, "state")}</dd>
                                                <dt>"Spent USD"</dt>
                                                <dd>{field_text(&output, "spent_usd")}</dd>
                                                <dt>"Inference cost USD"</dt>
                                                <dd>{field_text(&output, "inference_cost_usd")}</dd>
                                                <dt>"Tool cost USD"</dt>
                                                <dd>{field_text(&output, "tool_cost_usd")}</dd>
                                                <dt>"Inference calls"</dt>
                                                <dd>{field_text(&output, "inference_calls")}</dd>
                                                <dt>"Priced inference calls"</dt>
                                                <dd>{field_text(&output, "priced_inference_calls")}</dd>
                                                <dt>"Tool calls"</dt>
                                                <dd>{field_text(&output, "tool_calls")}</dd>
                                                <dt>"Priced tool calls"</dt>
                                                <dd>{field_text(&output, "priced_tool_calls")}</dd>
                                                <dt>"Usage events"</dt>
                                                <dd>{field_text(&output, "usage_events")}</dd>
                                                <dt>"Runs"</dt>
                                                <dd>{field_text(&output, "runs")}</dd>
                                                <dt>"Budget"</dt>
                                                <dd class="mono">{field_text(&output, "budget_id")}</dd>
                                                <dt>"Ceiling USD"</dt>
                                                <dd>{field_text(&output, "ceiling_usd")}</dd>
                                                <dt>"Effective ceiling USD"</dt>
                                                <dd>{field_text(&output, "effective_ceiling_usd")}</dd>
                                                <dt>"Remaining USD"</dt>
                                                <dd>{field_text(&output, "remaining_usd")}</dd>
                                            </dl>
                                        }
                                        .into_any(),
                                    }}
                                    <h3>"Performance reports"</h3>
                                    {move || match reports.get() {
                                        None => view! {
                                            <p class="muted" data-testid="marketing-reports-loading">"Reading the performance reports…"</p>
                                        }
                                        .into_any(),
                                        Some(Err(error)) => read_error(error, retry, "marketing-reports-error"),
                                        Some(Ok(items)) if items.is_empty() => view! {
                                            <div data-testid="marketing-reports-empty">
                                                <Empty message="No performance report exists for this campaign.".to_owned()/>
                                            </div>
                                        }
                                        .into_any(),
                                        Some(Ok(items)) => view! {
                                            <div class="tablewrap">
                                                <table class="table" data-testid="marketing-reports-table">
                                                    <thead>
                                                        <tr>
                                                            <th>"Period start"</th>
                                                            <th>"Period end"</th>
                                                            <th>"Status"</th>
                                                            <th class="num">"Diagnostics"</th>
                                                            <th class="num">"Measured"</th>
                                                            <th class="num">"Unmeasured"</th>
                                                            <th>"Summary"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {items.iter().map(|row| view! {
                                                            <tr>
                                                                <td class="muted mono">{field_text(row, "period_start")}</td>
                                                                <td class="muted mono">{field_text(row, "period_end")}</td>
                                                                <td>{field_text(row, "status")}</td>
                                                                <td class="num">{field_text(row, "diagnostic_count")}</td>
                                                                <td class="num">{field_text(row, "measured_count")}</td>
                                                                <td class="num">{field_text(row, "unmeasured_count")}</td>
                                                                <td>{field_text(row, "summary")}</td>
                                                            </tr>
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        }
                                        .into_any(),
                                    }}
                                    <h3>"QC findings"</h3>
                                    {move || match qc.get() {
                                        None => view! {
                                            <p class="muted" data-testid="marketing-qc-loading">"Reading the QC findings…"</p>
                                        }
                                        .into_any(),
                                        Some(Err(error)) => read_error(error, retry, "marketing-qc-error"),
                                        Some(Ok(None)) => view! {
                                            <p class="muted" data-testid="marketing-qc-loading">"Reading the QC findings…"</p>
                                        }
                                        .into_any(),
                                        Some(Ok(Some(output))) => {
                                            let status = field_text(&output, "status");
                                            let steps: Vec<Value> = output
                                                .get("steps")
                                                .and_then(Value::as_array)
                                                .cloned()
                                                .unwrap_or_default();
                                            let unmeasured: Vec<Value> = output
                                                .get("unmeasured")
                                                .and_then(Value::as_array)
                                                .cloned()
                                                .unwrap_or_default();
                                            if status == "unmeasured" {
                                                view! {
                                                    <div data-testid="marketing-qc-unmeasured">
                                                        <dl class="kv">
                                                            <dt>"Status"</dt>
                                                            <dd>{status}</dd>
                                                            <dt>"Reason"</dt>
                                                            <dd>{field_text(&output, "reason")}</dd>
                                                            <dt>"Linkage basis"</dt>
                                                            <dd class="mono">{field_text(&output, "linkage_basis")}</dd>
                                                        </dl>
                                                        {unmeasured_sources(&unmeasured)}
                                                    </div>
                                                }
                                                .into_any()
                                            } else {
                                                view! {
                                                    <div data-testid="marketing-qc-detail">
                                                        <dl class="kv">
                                                            <dt>"Status"</dt>
                                                            <dd>{status}</dd>
                                                            <dt>"Linkage basis"</dt>
                                                            <dd class="mono">{field_text(&output, "linkage_basis")}</dd>
                                                            <dt>"Steps"</dt>
                                                            <dd>{field_text(&output, "step_count")}</dd>
                                                            <dt>"Truncated"</dt>
                                                            <dd>{field_text(&output, "truncated")}</dd>
                                                        </dl>
                                                        {if steps.is_empty() {
                                                            view! {
                                                                <div data-testid="marketing-qc-steps-empty">
                                                                    <Empty message="No QC step recorded for this campaign.".to_owned()/>
                                                                </div>
                                                            }
                                                            .into_any()
                                                        } else {
                                                            view! {
                                                                <div class="tablewrap">
                                                                    <table class="table" data-testid="marketing-qc-steps">
                                                                        <thead>
                                                                            <tr>
                                                                                <th>"Run"</th>
                                                                                <th>"Step status"</th>
                                                                                <th>"Verdict"</th>
                                                                                <th>"Findings"</th>
                                                                                <th>"Error"</th>
                                                                                <th>"Finished"</th>
                                                                            </tr>
                                                                        </thead>
                                                                        <tbody>
                                                                            {steps.iter().map(|step| view! {
                                                                                <tr>
                                                                                    <td class="mono">{field_text(step, "run_id")}</td>
                                                                                    <td>{field_text(step, "step_status")}</td>
                                                                                    <td>{field_text(step, "verdict")}</td>
                                                                                    <td>{field_text(step, "findings")}</td>
                                                                                    <td>{field_text(step, "error")}</td>
                                                                                    <td class="muted mono">{field_text(step, "step_finished_at")}</td>
                                                                                </tr>
                                                                            }).collect_view()}
                                                                        </tbody>
                                                                    </table>
                                                                </div>
                                                            }
                                                            .into_any()
                                                        }}
                                                        {unmeasured_sources(&unmeasured)}
                                                    </div>
                                                }
                                                .into_any()
                                            }
                                        }
                                    }}
                                </div>
                            }
                            .into_any()
                        }}
                    </div>
                }
                .into_any()
            }}
        </section>
    }
}

#[component]
fn GtmPlansPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        async move { load_page(ctx, "gtm.plan_list").await }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    view! {
        <section class="panel" style="margin-top:12px" data-testid="marketing-gtm-plans">
            <div class="ph">
                <span>"GTM plans"</span>
                <span class="muted">"gtm.plan_list"</span>
            </div>
            {move || {
                if !ctx.has_action("gtm.plan_list") {
                    return view! {
                        <Planned
                            title="GTM plans are not in this role's manifest".to_owned()
                            detail="gtm.plan_list is required to read the tenant's GTM plans; no plan is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                match data.get() {
                    None => view! {
                        <p class="muted" data-testid="marketing-gtm-plans-loading">"Reading the GTM plans…"</p>
                    }
                    .into_any(),
                    Some(Err(error)) => read_error(error, retry, "marketing-gtm-plans-error"),
                    Some(Ok(items)) if items.is_empty() => view! {
                        <div data-testid="marketing-gtm-plans-empty">
                            <Empty message="No GTM plan in this tenant.".to_owned()/>
                        </div>
                    }
                    .into_any(),
                    Some(Ok(items)) => view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="marketing-gtm-plans-table">
                                <thead>
                                    <tr>
                                        <th>"Title"</th>
                                        <th>"Subject"</th>
                                        <th>"Status"</th>
                                        <th>"Strategy set"</th>
                                        <th>"Programme"</th>
                                        <th>"Project"</th>
                                        <th class="num">"Version"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {items.iter().map(|row| view! {
                                        <tr>
                                            <td><strong>{field_text(row, "title")}</strong></td>
                                            <td>{field_text(row, "subject")}</td>
                                            <td>{field_text(row, "status")}</td>
                                            <td class="mono">{field_text(row, "strategy_set_id")}</td>
                                            <td class="mono">{field_text(row, "programme_id")}</td>
                                            <td class="mono">{field_text(row, "project_id")}</td>
                                            <td class="num">{field_text(row, "version")}</td>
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
fn GtmCadencesPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        async move { load_page(ctx, "gtm.cadence_list").await }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    view! {
        <section class="panel" style="margin-top:12px" data-testid="marketing-gtm-cadences">
            <div class="ph">
                <span>"GTM cadences"</span>
                <span class="muted">"gtm.cadence_list"</span>
            </div>
            {move || {
                if !ctx.has_action("gtm.cadence_list") {
                    return view! {
                        <Planned
                            title="GTM cadences are not in this role's manifest".to_owned()
                            detail="gtm.cadence_list is required to read the tenant's GTM cadences; no cadence is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                match data.get() {
                    None => view! {
                        <p class="muted" data-testid="marketing-gtm-cadences-loading">"Reading the GTM cadences…"</p>
                    }
                    .into_any(),
                    Some(Err(error)) => read_error(error, retry, "marketing-gtm-cadences-error"),
                    Some(Ok(items)) if items.is_empty() => view! {
                        <div data-testid="marketing-gtm-cadences-empty">
                            <Empty message="No GTM cadence in this tenant.".to_owned()/>
                        </div>
                    }
                    .into_any(),
                    Some(Ok(items)) => view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="marketing-gtm-cadences-table">
                                <thead>
                                    <tr>
                                        <th>"Name"</th>
                                        <th>"Plan"</th>
                                        <th>"Cron"</th>
                                        <th>"Enabled"</th>
                                        <th>"Next run"</th>
                                        <th>"Last run"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {items.iter().map(|row| view! {
                                        <tr>
                                            <td><strong>{field_text(row, "name")}</strong></td>
                                            <td class="mono">{field_text(row, "plan_id")}</td>
                                            <td class="mono">{field_text(row, "cron")}</td>
                                            <td>{field_text(row, "enabled")}</td>
                                            <td class="muted mono">{field_text(row, "next_run_at")}</td>
                                            <td class="muted mono">{field_text(row, "last_run_at")}</td>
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
fn GtmRunsPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        async move { load_page(ctx, "gtm.run_list").await }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    view! {
        <section class="panel" style="margin-top:12px" data-testid="marketing-gtm-runs">
            <div class="ph">
                <span>"GTM loop runs"</span>
                <span class="muted">"gtm.run_list"</span>
            </div>
            {move || {
                if !ctx.has_action("gtm.run_list") {
                    return view! {
                        <Planned
                            title="GTM runs are not in this role's manifest".to_owned()
                            detail="gtm.run_list is required to read the tenant's GTM loop runs; no run is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                match data.get() {
                    None => view! {
                        <p class="muted" data-testid="marketing-gtm-runs-loading">"Reading the GTM runs…"</p>
                    }
                    .into_any(),
                    Some(Err(error)) => read_error(error, retry, "marketing-gtm-runs-error"),
                    Some(Ok(items)) if items.is_empty() => view! {
                        <div data-testid="marketing-gtm-runs-empty">
                            <Empty message="No GTM run in this tenant.".to_owned()/>
                        </div>
                    }
                    .into_any(),
                    Some(Ok(items)) => view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="marketing-gtm-runs-table">
                                <thead>
                                    <tr>
                                        <th>"Status"</th>
                                        <th>"Stage"</th>
                                        <th>"Procedure"</th>
                                        <th>"Plan"</th>
                                        <th>"Campaign"</th>
                                        <th>"Started"</th>
                                        <th>"Completed"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {items.iter().map(|row| view! {
                                        <tr>
                                            <td>{field_text(row, "status")}</td>
                                            <td>{field_text(row, "current_stage")}</td>
                                            <td class="mono">{field_text(row, "procedure_key")}</td>
                                            <td class="mono">{field_text(row, "plan_id")}</td>
                                            <td class="mono">{field_text(row, "campaign_id")}</td>
                                            <td class="muted mono">{field_text(row, "started_at")}</td>
                                            <td class="muted mono">{field_text(row, "completed_at")}</td>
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
fn GtmMeasurementsPanel() -> impl IntoView {
    view! {
        <section class="panel" style="margin-top:12px" data-testid="marketing-gtm-measurements">
            <div class="ph">
                <span>"GTM measurements"</span>
                <span class="muted">"no read action at HEAD"</span>
            </div>
            <Planned
                title="GTM measurements have no read action at HEAD".to_owned()
                detail="gtm.measurement_record records a diagnostics measurement from a real analyse.* invocation, but no served gtm measurement list or get action exists at HEAD. This panel states the honest absence and invents no measurement rows.".to_owned()
            />
        </section>
    }
}

#[component]
fn MarketingHandoversPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        async move { load_page(ctx, "lead.handover_list").await }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    view! {
        <section class="panel" style="margin-top:12px" data-testid="marketing-handovers">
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
                match data.get() {
                    None => view! {
                        <p class="muted" data-testid="marketing-handovers-loading">"Reading the lead handovers…"</p>
                    }
                    .into_any(),
                    Some(Err(error)) => read_error(error, retry, "marketing-handovers-error"),
                    Some(Ok(items)) if items.is_empty() => view! {
                        <div data-testid="marketing-handovers-empty">
                            <Empty message="No lead handover row in this tenant.".to_owned()/>
                        </div>
                    }
                    .into_any(),
                    Some(Ok(items)) => view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="marketing-handovers-table">
                                <thead>
                                    <tr>
                                        <th>"Handover"</th>
                                        <th>"Card"</th>
                                        <th class="num">"Score"</th>
                                        <th>"Band"</th>
                                        <th>"Address"</th>
                                        <th>"Source"</th>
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
                                            <td>{field_text(row, "source")}</td>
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
fn MarketingLookupPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let mut initial = String::new();
    for (action, _, _) in MARKETING_LOOKUPS {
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
        let raw = id_input.get().trim().to_owned();
        if raw.is_empty() {
            busy.set(false);
            result.set(None);
            error.set(None);
            refusal.set(Some("Enter the record id to read.".to_owned()));
            return;
        }
        let mut body = serde_json::Map::new();
        body.insert(lookup_field(&action).to_owned(), json!(raw));
        let input = Value::Object(body);
        last.set(Some((action.clone(), input.clone())));
        run.run((action, input));
    };

    let retry = Callback::new(move |_| {
        if let Some((action, input)) = last.get() {
            run.run((action, input));
        }
    });

    view! {
        <section class="panel" style="margin-top:12px" data-testid="marketing-lookup">
            <div class="ph">
                <span>"Marketing record lookup"</span>
                <span class="muted">"campaign.get · gtm.plan_get · gtm.cadence_get · gtm.run_get · lead.qualification_get · lead.handover_get"</span>
            </div>
            {move || {
                let mut permitted: Vec<(String, String)> = Vec::new();
                for (action, label, _) in MARKETING_LOOKUPS {
                    if ctx.has_action(action) {
                        permitted.push((action.to_owned(), label.to_owned()));
                    }
                }
                if permitted.is_empty() {
                    return view! {
                        <Planned
                            title="Marketing record reads are not in this role's manifest".to_owned()
                            detail="No campaign, GTM plan, cadence, run, qualification or handover read is granted to this role; no record is invented here.".to_owned()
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
                                    aria-label="Marketing record action"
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
                                    aria-label="Marketing record id"
                                    placeholder="uuid"
                                    prop:value=move || id_input.get()
                                    on:input=move |event| id_input.set(input_value(&event))
                                />
                            </label>
                            <button
                                class="btn primary"
                                data-testid="marketing-lookup-read"
                                on:click=submit
                            >
                                "Read record"
                            </button>
                        </div>
                        {move || {
                            if busy.get() {
                                return view! {
                                    <p class="muted" data-testid="marketing-lookup-loading">"Reading the record…"</p>
                                }
                                .into_any();
                            }
                            if let Some(failure) = error.get() {
                                return read_error(failure, retry, "marketing-lookup-error");
                            }
                            if let Some(message) = refusal.get() {
                                return view! {
                                    <p class="notice" role="alert" data-testid="marketing-lookup-refusal">{message}</p>
                                }
                                .into_any();
                            }
                            match result.get() {
                                None => view! {
                                    <p class="muted" data-testid="marketing-lookup-idle">
                                        "Choose a marketing record action, enter its id and read it."
                                    </p>
                                }
                                .into_any(),
                                Some((_, output)) => detail_table(&output, "marketing-lookup-detail"),
                            }
                        }}
                    </div>
                }
                .into_any()
            }}
        </section>
    }
}
