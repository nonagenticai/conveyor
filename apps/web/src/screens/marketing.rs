//! Marketing & GTM — the served campaign, lead and go-to-market engine surfaces.
//!
//! Every panel reads a real registry action through the one action client: `campaign.list`,
//! `gtm.plan_list`, `gtm.cadence_list`, `gtm.run_list` and `lead.handover_list` render the
//! tenant's pages directly, the record lookup invokes `campaign.get`, `gtm.plan_get`,
//! `gtm.cadence_get`, `gtm.run_get`, `lead.qualification_get` and `lead.handover_get` by id, and
//! the GTM measurements panel states the honest absence of a served measurement read action at
//! HEAD (`gtm.measurement_record` is a write, not a read). Every read is gated by the caller's
//! manifest: an absent action names itself, an empty page is the empty state, a 5xx is the
//! shared error panel with a retry, and a 4xx refusal is the server's own sentence verbatim.
//! No fixture row is rendered.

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
                        "Campaigns, lead handovers and the governed GTM engine (plans, cadences and loop runs), read through the served campaign.*, lead.* and gtm.* actions. Each read is a real action gated by the manifest; no fixture row is rendered."
                    </p>
                </div>
            </header>
            <CampaignsPanel/>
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
