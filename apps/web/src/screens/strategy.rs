//! The strategy rooms — Business Model Canvas, Operating Model and Go-To-Market.
//!
//! These three rooms were the `not_live` rooms on the S2 floor of the building directory
//! (`status.rs`). Each room is now a real route wired to served reads:
//!
//! * `strategy.set_get` — one strategy set with its positioning, ICP, personas, messaging, claims
//!   and brand identity (a strategy set has no list read at HEAD, so the room offers an honest id
//!   lookup rather than inventing a list or a claim);
//! * `models.list` — the tenant's architecture models, shown as the model artefacts where they
//!   exist;
//! * `campaign.list` — on the Go-To-Market room only, the tenant's campaign anchors.
//!
//! Where no dedicated served read exists (no business-model-canvas, operating-model or
//! go-to-market action is registered at HEAD), the room states the honest absence beside the
//! reads that do exist; no canvas block, operating-model element or GTM row is fabricated. Every
//! read has the four states: loading, happy, empty, error and refusal (the server's sentence).

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, Planned};
use crate::screens::merqi_reads::{field_text, input_value, nested_text, read_error, refusal_text};
use crate::screens::v2_data::{read_all_rows, rows};
use crate::state::AppCtx;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrategyRoom {
    BusinessModelCanvas,
    OperatingModel,
    GoToMarket,
}

impl StrategyRoom {
    fn key(self) -> &'static str {
        match self {
            Self::BusinessModelCanvas => "business-model-canvas",
            Self::OperatingModel => "operating-model",
            Self::GoToMarket => "go-to-market",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::BusinessModelCanvas => "Business Model Canvas",
            Self::OperatingModel => "Operating Model",
            Self::GoToMarket => "Go-To-Market",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::BusinessModelCanvas => {
                "The strategy room for the tenant's business model: the strategy set (positioning, ICP, personas, messaging and claims) read from strategy.set_get, and the architecture models that ground it."
            }
            Self::OperatingModel => {
                "The strategy room for the tenant's operating model: the strategy set and its claims read from strategy.set_get, and the architecture models that ground it."
            }
            Self::GoToMarket => {
                "The strategy room for go-to-market: the strategy set and its brand identity read from strategy.set_get, the architecture models from models.list, and the tenant's campaign anchors from campaign.list."
            }
        }
    }

    fn honest_title(self) -> &'static str {
        match self {
            Self::BusinessModelCanvas => "Business Model Canvas — served reads",
            Self::OperatingModel => "Operating Model — served reads",
            Self::GoToMarket => "Go-To-Market — served reads",
        }
    }

    fn honest_detail(self) -> &'static str {
        match self {
            Self::BusinessModelCanvas => {
                "No dedicated business-model-canvas action or table exists at HEAD. This room renders only the tenant's strategy set (strategy.set_get) and its architecture models (models.list); no canvas block is invented."
            }
            Self::OperatingModel => {
                "No dedicated operating-model action or read exists at HEAD. This room renders only the tenant's strategy set (strategy.set_get) and its architecture models (models.list); no operating-model capability or value stream is invented."
            }
            Self::GoToMarket => {
                "No dedicated go-to-market action exists at HEAD. This room renders the tenant's strategy set (strategy.set_get), its architecture models (models.list) and the campaigns campaign.list returns; the GTM plan, cadence and run surfaces live on /marketing."
            }
        }
    }
}

#[component]
pub fn BusinessModelCanvasScreen() -> impl IntoView {
    view! { <StrategyRoomView room=StrategyRoom::BusinessModelCanvas/> }
}

#[component]
pub fn OperatingModelScreen() -> impl IntoView {
    view! { <StrategyRoomView room=StrategyRoom::OperatingModel/> }
}

#[component]
pub fn GoToMarketScreen() -> impl IntoView {
    view! { <StrategyRoomView room=StrategyRoom::GoToMarket/> }
}

fn json_block(value: Option<&Value>, empty_message: &str) -> AnyView {
    match value.filter(|value| !value.is_null()) {
        None => view! { <Empty message=empty_message.to_owned()/> }.into_any(),
        Some(value) => view! {
            <pre class="mono" style="white-space:pre-wrap">
                {serde_json::to_string_pretty(value).unwrap_or_default()}
            </pre>
        }
        .into_any(),
    }
}

fn personas_block(value: Option<&Value>) -> AnyView {
    let items: Vec<Value> = value.and_then(Value::as_array).cloned().unwrap_or_default();
    if items.is_empty() {
        return view! {
            <div data-testid="strategy-personas-empty">
                <Empty message="No persona recorded on this strategy set.".to_owned()/>
            </div>
        }
        .into_any();
    }
    view! {
        <ul data-testid="strategy-personas">
            {items.iter().map(|item| view! {
                <li class="mono">{serde_json::to_string(item).unwrap_or_default()}</li>
            }).collect_view()}
        </ul>
    }
    .into_any()
}

fn claims_block(claims: &[Value]) -> AnyView {
    if claims.is_empty() {
        return view! {
            <div data-testid="strategy-claims-empty">
                <Empty message="No claim recorded on this strategy set.".to_owned()/>
            </div>
        }
        .into_any();
    }
    view! {
        <div class="tablewrap">
            <table class="table" data-testid="strategy-claims">
                <thead>
                    <tr>
                        <th>"Claim"</th>
                        <th>"Status"</th>
                        <th>"Source"</th>
                        <th>"Source ref"</th>
                        <th>"Approved at"</th>
                    </tr>
                </thead>
                <tbody>
                    {claims.iter().map(|claim| view! {
                        <tr>
                            <td>{field_text(claim, "text")}</td>
                            <td>{field_text(claim, "status")}</td>
                            <td>{nested_text(claim, &["source", "title"])}</td>
                            <td>{field_text(claim, "source_ref")}</td>
                            <td class="muted mono">{field_text(claim, "approved_at")}</td>
                        </tr>
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }
    .into_any()
}

fn brand_block(identity: Option<&Value>) -> AnyView {
    let Some(identity) = identity.filter(|value| !value.is_null()) else {
        return view! {
            <div data-testid="strategy-brand-identity-empty">
                <Empty message="No brand identity recorded on this strategy set.".to_owned()/>
            </div>
        }
        .into_any();
    };
    view! {
        <dl class="kv" data-testid="strategy-brand-identity">
            <dt>"Name"</dt>
            <dd>{field_text(identity, "name")}</dd>
            <dt>"Status"</dt>
            <dd>{field_text(identity, "status")}</dd>
            <dt>"Version"</dt>
            <dd>{field_text(identity, "version")}</dd>
            <dt>"Document"</dt>
            <dd class="mono">{field_text(identity, "document_id")}</dd>
        </dl>
    }
    .into_any()
}

fn strategy_set_view(output: &Value) -> AnyView {
    let claims: Vec<Value> = output
        .get("claims")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let brand = output.get("brand_identity");
    view! {
        <div data-testid="strategy-set-detail">
            <dl class="kv">
                <dt>"Id"</dt>
                <dd class="mono" data-testid="strategy-set-id">{field_text(output, "id")}</dd>
                <dt>"Subject"</dt>
                <dd data-testid="strategy-set-subject">{field_text(output, "subject")}</dd>
                <dt>"Title"</dt>
                <dd data-testid="strategy-set-title">{field_text(output, "title")}</dd>
                <dt>"Document"</dt>
                <dd class="mono">{field_text(output, "document_id")}</dd>
                <dt>"Document version"</dt>
                <dd>{field_text(output, "document_version")}</dd>
                <dt>"Programme"</dt>
                <dd class="mono">{field_text(output, "programme_id")}</dd>
                <dt>"Portfolio"</dt>
                <dd class="mono">{field_text(output, "portfolio_id")}</dd>
                <dt>"Version"</dt>
                <dd>{field_text(output, "version")}</dd>
            </dl>
            <h3>"Positioning"</h3>
            <div data-testid="strategy-positioning">
                {json_block(output.get("positioning"), "No positioning recorded on this strategy set.")}
            </div>
            <h3>"ICP"</h3>
            <div data-testid="strategy-icp">
                {json_block(output.get("icp"), "No ICP recorded on this strategy set.")}
            </div>
            <h3>"Personas"</h3>
            {personas_block(output.get("personas"))}
            <h3>"Messaging"</h3>
            <div data-testid="strategy-messaging">
                {json_block(output.get("messaging"), "No messaging recorded on this strategy set.")}
            </div>
            <h3>"Claims"</h3>
            {claims_block(&claims)}
            <h3>"Brand identity"</h3>
            {brand_block(brand)}
        </div>
    }
    .into_any()
}

#[component]
fn StrategyRoomView(room: StrategyRoom) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let set_id = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let result = RwSignal::new(Option::<Value>::None);
    let refusal = RwSignal::new(Option::<String>::None);
    let error = RwSignal::new(Option::<ApiError>::None);
    let last = RwSignal::new(Option::<String>::None);

    let run = Callback::new(move |id: String| {
        busy.set(true);
        refusal.set(None);
        error.set(None);
        result.set(None);
        let client = ctx.client();
        leptos::task::spawn_local(async move {
            match client
                .invoke(
                    "strategy.set_get",
                    json!({ "strategy_set_id": id }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => result.set(Some(invocation.output)),
                Err(failure) => {
                    if crate::screens::merqi_reads::is_refusal(&failure) {
                        refusal.set(Some(format!(
                            "strategy.set_get refused: {}",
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
        let raw = set_id.get().trim().to_owned();
        if raw.is_empty() {
            busy.set(false);
            result.set(None);
            error.set(None);
            refusal.set(Some("Enter a strategy set id to read.".to_owned()));
            return;
        }
        last.set(Some(raw.clone()));
        run.run(raw);
    };

    let retry = Callback::new(move |_| {
        if let Some(id) = last.get() {
            run.run(id);
        }
    });

    let models_refresh = RwSignal::new(0_u32);
    let models = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = models_refresh.get();
        async move {
            if !ctx.has_action("models.list") {
                return Ok(Vec::new());
            }
            let client = ctx.client();
            read_all_rows(&client, "models.list", json!({ "limit": 100 })).await
        }
    });
    let models_retry = Callback::new(move |_| models_refresh.update(|count| *count += 1));

    let gtm = room == StrategyRoom::GoToMarket;

    view! {
        <section
            class="screen"
            data-testid="strategy-screen"
            data-room=room.key()
            aria-labelledby="strategy-room-title"
        >
            <header class="screen-head">
                <div>
                    <h1 id="strategy-room-title">{room.title()}</h1>
                    <p class="muted">{room.description()}</p>
                </div>
            </header>
            <section class="panel" style="margin-top:12px" data-testid="strategy-set-lookup">
                <div class="ph">
                    <span>"Strategy set"</span>
                    <span class="muted">"strategy.set_get"</span>
                </div>
                {move || {
                    if !ctx.has_action("strategy.set_get") {
                        return view! {
                            <Planned
                                title="Strategy set read is not in this role's manifest".to_owned()
                                detail="strategy.set_get is required to read a strategy set and its claims; no strategy content is invented here.".to_owned()
                            />
                        }
                        .into_any();
                    }
                    view! {
                        <div>
                            <div class="filterbar">
                                <label class="field">
                                    <span>"Strategy set id"</span>
                                    <input
                                        class="inp mono"
                                        aria-label="Strategy set id"
                                        placeholder="uuid"
                                        prop:value=move || set_id.get()
                                        on:input=move |event| set_id.set(input_value(&event))
                                    />
                                </label>
                                <button
                                    class="btn primary"
                                    data-testid="strategy-set-read"
                                    on:click=submit
                                >
                                    "Read strategy set"
                                </button>
                            </div>
                            {move || {
                                if busy.get() {
                                    return view! {
                                        <p class="muted" data-testid="strategy-set-loading">"Reading the strategy set…"</p>
                                    }
                                    .into_any();
                                }
                                if let Some(failure) = error.get() {
                                    return read_error(failure, retry, "strategy-set-error");
                                }
                                if let Some(message) = refusal.get() {
                                    return view! {
                                        <p class="notice" role="alert" data-testid="strategy-set-refusal">{message}</p>
                                    }
                                    .into_any();
                                }
                                match result.get() {
                                    None => view! {
                                        <p class="muted" data-testid="strategy-set-idle">
                                            "Enter a strategy set id to read its positioning, ICP, personas, messaging, claims and brand identity."
                                        </p>
                                    }
                                    .into_any(),
                                    Some(output) => strategy_set_view(&output),
                                }
                            }}
                        </div>
                    }
                    .into_any()
                }}
            </section>
            <section class="panel" style="margin-top:12px" data-testid="strategy-models">
                <div class="ph">
                    <span>"Tenant architecture models"</span>
                    <span class="muted">"models.list"</span>
                </div>
                {move || {
                    if !ctx.has_action("models.list") {
                        return view! {
                            <Planned
                                title="Architecture models are not in this role's manifest".to_owned()
                                detail="models.list is required to read the tenant's architecture models; no model artefact is invented here.".to_owned()
                            />
                        }
                        .into_any();
                    }
                    match models.get() {
                        None => view! {
                            <p class="muted" data-testid="strategy-models-loading">"Reading the tenant's architecture models…"</p>
                        }
                        .into_any(),
                        Some(Err(error)) => read_error(error, models_retry, "strategy-models-error"),
                        Some(Ok(items)) if items.is_empty() => view! {
                            <div data-testid="strategy-models-empty">
                                <Empty message="No architecture model exists in this tenant.".to_owned()/>
                            </div>
                        }
                        .into_any(),
                        Some(Ok(items)) => view! {
                            <div class="tablewrap">
                                <table class="table" data-testid="strategy-models-table">
                                    <thead>
                                        <tr>
                                            <th>"Title"</th>
                                            <th>"Language"</th>
                                            <th class="num">"Head"</th>
                                            <th>"Published"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {items.iter().map(|row| {
                                            let published = row
                                                .get("published_revision_id")
                                                .and_then(Value::as_str)
                                                .map(|_| "published".to_owned())
                                                .unwrap_or_else(|| "draft".to_owned());
                                            view! {
                                                <tr>
                                                    <td><strong>{field_text(row, "title")}</strong></td>
                                                    <td>{format!("{} {}", field_text(row, "language"), field_text(row, "language_version"))}</td>
                                                    <td class="num">{field_text(row, "head_revision")}</td>
                                                    <td>{published}</td>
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
            {gtm.then(|| view! { <GtmCampaignsPanel/> })}
            <section class="panel" style="margin-top:12px" data-testid="strategy-honest">
                <div class="ph">
                    <span>{room.honest_title()}</span>
                    <span class="muted">"honest panel"</span>
                </div>
                <p class="muted">{room.honest_detail()}</p>
            </section>
        </section>
    }
}

#[component]
fn GtmCampaignsPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        async move {
            if !ctx.has_action("campaign.list") {
                return Ok(Vec::new());
            }
            let client = ctx.client();
            let invocation = client
                .invoke(
                    "campaign.list",
                    json!({ "limit": 50 }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok::<Vec<Value>, ApiError>(rows(&invocation.output))
        }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    view! {
        <section class="panel" style="margin-top:12px" data-testid="strategy-gtm-campaigns">
            <div class="ph">
                <span>"Campaign anchors"</span>
                <span class="muted">"campaign.list"</span>
            </div>
            {move || {
                if !ctx.has_action("campaign.list") {
                    return view! {
                        <Planned
                            title="Campaigns are not in this role's manifest".to_owned()
                            detail="campaign.list is required to read the tenant's campaign anchors; no campaign is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                match data.get() {
                    None => view! {
                        <p class="muted" data-testid="strategy-gtm-campaigns-loading">"Reading the campaign anchors…"</p>
                    }
                    .into_any(),
                    Some(Err(error)) => read_error(error, retry, "strategy-gtm-campaigns-error"),
                    Some(Ok(items)) if items.is_empty() => view! {
                        <div data-testid="strategy-gtm-campaigns-empty">
                            <Empty message="No campaign anchors a GTM plan in this tenant.".to_owned()/>
                        </div>
                    }
                    .into_any(),
                    Some(Ok(items)) => view! {
                        <div class="tablewrap">
                            <table class="table" data-testid="strategy-gtm-campaigns-table">
                                <thead>
                                    <tr>
                                        <th>"Name"</th>
                                        <th>"Status"</th>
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
