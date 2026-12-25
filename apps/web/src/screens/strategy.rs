//! The strategy rooms — Business Model Canvas, Operating Model and Go-To-Market.
//!
//! These three rooms were the `not_live` rooms on the S2 floor of the building directory
//! (`status.rs`). Each room is now a real route wired to served reads:
//!
//! * `strategy.set_list` / `strategy.set_get` — the tenant's strategy sets listed for a picker
//!   and one strategy set read by id with its positioning, ICP, personas, messaging, claims and
//!   brand identity (the id input stays as an honest fallback);
//! * `strategy.artefact_list` / `strategy.artefact_get` — the room's strategic artefact category
//!   (`business-model-canvas`, `target-operating-model` or `go-to-market`) read from the closed
//!   list schema, with the selected artefact's structure, governed document id, document version
//!   and body;
//! * `strategy.icp_list` / `strategy.icp_get` / `strategy.icp_match` — evidence-backed ICP
//!   profiles (optionally filtered by strategy set), their personas and segments, and the
//!   deterministic profiling read whose `measured: false` / `unmeasured` answer is shown
//!   verbatim — the console never invents a score or a metric;
//! * `models.list` — the tenant's architecture models, shown as the model artefacts where they
//!   exist;
//! * `campaign.list` — on the Go-To-Market room only, the tenant's campaign anchors.
//!
//! The honest panel states what remains outside this read-only screen (claim and brand approval
//! stay human acts); no canvas block, operating-model element, GTM row or ICP score is
//! fabricated. Every read has the four states: loading, happy, empty, error and refusal (the
//! server's sentence).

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

    /// The closed strategic output-standard category the artefact actions read and write.
    fn category(self) -> &'static str {
        match self {
            Self::BusinessModelCanvas => "business-model-canvas",
            Self::OperatingModel => "target-operating-model",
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
                "The strategy room for the tenant's business model: the tenant's strategy sets listed by strategy.set_list and one strategy set (positioning, ICP, personas, messaging and claims) read from strategy.set_get, the business-model-canvas artefacts read from strategy.artefact_list and strategy.artefact_get, the ICP profiles and profiling read from strategy.icp_list, strategy.icp_get and strategy.icp_match, and the architecture models from models.list."
            }
            Self::OperatingModel => {
                "The strategy room for the tenant's operating model: the tenant's strategy sets listed by strategy.set_list and one strategy set with its claims read from strategy.set_get, the target-operating-model artefacts read from strategy.artefact_list and strategy.artefact_get, the ICP profiles and profiling read from strategy.icp_list, strategy.icp_get and strategy.icp_match, and the architecture models from models.list."
            }
            Self::GoToMarket => {
                "The strategy room for go-to-market: the tenant's strategy sets listed by strategy.set_list and one set with its brand identity read from strategy.set_get, the go-to-market artefacts read from strategy.artefact_list and strategy.artefact_get, the ICP profiles and profiling read from strategy.icp_list, strategy.icp_get and strategy.icp_match, the architecture models from models.list and the tenant's campaign anchors from campaign.list."
            }
        }
    }

    fn honest_title(self) -> &'static str {
        match self {
            Self::BusinessModelCanvas => "Business Model Canvas — honest notes",
            Self::OperatingModel => "Operating Model — honest notes",
            Self::GoToMarket => "Go-To-Market — honest notes",
        }
    }

    fn honest_detail(self) -> &'static str {
        match self {
            Self::BusinessModelCanvas => {
                "The business-model-canvas artefact is served by strategy.artefact_list and strategy.artefact_get, ICP profiles by strategy.icp_list, strategy.icp_get and strategy.icp_match, and the tenant's strategy sets by strategy.set_list and strategy.set_get. No canvas block, element or metric is fabricated; approving a claim or the brand identity remains a human act outside this screen."
            }
            Self::OperatingModel => {
                "The target-operating-model artefact is served by strategy.artefact_list and strategy.artefact_get, ICP profiles by strategy.icp_list, strategy.icp_get and strategy.icp_match, and the tenant's strategy sets by strategy.set_list and strategy.set_get. No operating-model capability or value stream is fabricated; approving a claim or the brand identity remains a human act outside this screen."
            }
            Self::GoToMarket => {
                "The go-to-market artefact is served by strategy.artefact_list and strategy.artefact_get, ICP profiles by strategy.icp_list, strategy.icp_get and strategy.icp_match, campaign anchors by campaign.list, and the tenant's strategy sets by strategy.set_list and strategy.set_get. The GTM plan, cadence and run surfaces live on /marketing; no GTM row is fabricated and approving a claim or the brand identity remains a human act outside this screen."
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

fn artefact_detail_view(output: &Value) -> AnyView {
    let body = output
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    view! {
        <div data-testid="strategy-artefact-detail">
            <dl class="kv">
                <dt>"Id"</dt>
                <dd class="mono">{field_text(output, "id")}</dd>
                <dt>"Strategy set"</dt>
                <dd class="mono">{field_text(output, "strategy_set_id")}</dd>
                <dt>"Category"</dt>
                <dd>{field_text(output, "category")}</dd>
                <dt>"Title"</dt>
                <dd>{field_text(output, "title")}</dd>
                <dt>"Document"</dt>
                <dd class="mono" data-testid="strategy-artefact-document-id">
                    {field_text(output, "document_id")}
                </dd>
                <dt>"Document version"</dt>
                <dd data-testid="strategy-artefact-document-version">
                    {field_text(output, "document_version")}
                </dd>
                <dt>"Version"</dt>
                <dd>{field_text(output, "version")}</dd>
            </dl>
            <h3>"Structure"</h3>
            <div data-testid="strategy-artefact-structure">
                {json_block(output.get("structure"), "No structure recorded on this artefact.")}
            </div>
            <h3>"Document body"</h3>
            {if body.trim().is_empty() {
                view! {
                    <div data-testid="strategy-artefact-body-empty">
                        <Empty message="No document body returned for this artefact.".to_owned()/>
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <pre class="mono" data-testid="strategy-artefact-body" style="white-space:pre-wrap">
                        {body}
                    </pre>
                }
                .into_any()
            }}
        </div>
    }
    .into_any()
}

fn icp_detail_view(output: &Value) -> AnyView {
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
        <div data-testid="strategy-icp-detail">
            <dl class="kv">
                <dt>"Id"</dt>
                <dd class="mono">{field_text(output, "id")}</dd>
                <dt>"Strategy set"</dt>
                <dd class="mono">{field_text(output, "strategy_set_id")}</dd>
                <dt>"Name"</dt>
                <dd>{field_text(output, "name")}</dd>
                <dt>"Summary"</dt>
                <dd>{field_text(output, "summary")}</dd>
                <dt>"Source"</dt>
                <dd>{nested_text(output, &["source", "title"])}</dd>
                <dt>"Source ref"</dt>
                <dd class="mono">{field_text(output, "source_ref")}</dd>
                <dt>"Claims"</dt>
                <dd class="mono">{field_text(output, "claim_ids")}</dd>
                <dt>"Version"</dt>
                <dd>{field_text(output, "version")}</dd>
            </dl>
            <h3>"Firmographics"</h3>
            <div data-testid="strategy-icp-firmographics">
                {json_block(output.get("firmographics"), "No firmographics recorded on this ICP profile.")}
            </div>
            <h3>"Criteria"</h3>
            <div data-testid="strategy-icp-criteria">
                {json_block(output.get("criteria"), "No criteria recorded on this ICP profile.")}
            </div>
            <h3>"Personas"</h3>
            {if personas.is_empty() {
                view! {
                    <div data-testid="strategy-icp-personas-empty">
                        <Empty message="No persona recorded on this ICP profile.".to_owned()/>
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table" data-testid="strategy-icp-personas">
                            <thead>
                                <tr>
                                    <th>"Name"</th>
                                    <th>"Role"</th>
                                    <th>"Needs"</th>
                                    <th>"Pains"</th>
                                    <th>"Triggers"</th>
                                    <th class="num">"Version"</th>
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
                                        <td class="num">{field_text(persona, "version")}</td>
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
                    <div data-testid="strategy-icp-segments-empty">
                        <Empty message="No segment recorded on this ICP profile.".to_owned()/>
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table" data-testid="strategy-icp-segments">
                            <thead>
                                <tr>
                                    <th>"Name"</th>
                                    <th>"Description"</th>
                                    <th>"Criteria"</th>
                                    <th class="num">"Version"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {segments.iter().map(|segment| view! {
                                    <tr>
                                        <td><strong>{field_text(segment, "name")}</strong></td>
                                        <td>{field_text(segment, "description")}</td>
                                        <td>{field_text(segment, "criteria")}</td>
                                        <td class="num">{field_text(segment, "version")}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </div>
    }
    .into_any()
}

fn icp_match_view(output: &Value) -> AnyView {
    let measured = output
        .get("measured")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    // The server's own state; never defaulted to a score.
    let evidence_state = field_text(output, "evidence_state");
    if !measured {
        let measured_flag = "measured: false";
        view! {
            <div data-testid="strategy-icp-match-unmeasured">
                <dl class="kv">
                    <dt>"Result"</dt>
                    <dd data-testid="strategy-icp-match-measured-flag">{measured_flag}</dd>
                    <dt>"Evidence state"</dt>
                    <dd data-testid="strategy-icp-match-evidence-state">{evidence_state}</dd>
                    <dt>"Reason"</dt>
                    <dd data-testid="strategy-icp-match-reason">
                        {field_text(output, "unmeasured_reason")}
                    </dd>
                    <dt>"Personas"</dt>
                    <dd>{field_text(output, "persona_count")}</dd>
                    <dt>"Segments"</dt>
                    <dd>{field_text(output, "segment_count")}</dd>
                </dl>
            </div>
        }
        .into_any()
    } else {
        let measured_flag = "measured: true";
        view! {
            <div data-testid="strategy-icp-match-measured">
                <dl class="kv">
                    <dt>"Result"</dt>
                    <dd data-testid="strategy-icp-match-measured-flag">{measured_flag}</dd>
                    <dt>"Evidence state"</dt>
                    <dd data-testid="strategy-icp-match-evidence-state">{evidence_state}</dd>
                    <dt>"Evidence document"</dt>
                    <dd class="mono">{field_text(output, "evidence_document_id")}</dd>
                    <dt>"Evidence title"</dt>
                    <dd>{field_text(output, "evidence_title")}</dd>
                    <dt>"Evidence segments"</dt>
                    <dd>{field_text(output, "evidence_segments")}</dd>
                    <dt>"Evidence fit signals"</dt>
                    <dd>{field_text(output, "evidence_fit_signals")}</dd>
                    <dt>"Matched segments"</dt>
                    <dd>{field_text(output, "matched_segment_names")}</dd>
                    <dt>"Matched fit signals"</dt>
                    <dd>{field_text(output, "matched_fit_signals")}</dd>
                    <dt>"Personas"</dt>
                    <dd>{field_text(output, "persona_count")}</dd>
                    <dt>"Segments"</dt>
                    <dd>{field_text(output, "segment_count")}</dd>
                </dl>
            </div>
        }
        .into_any()
    }
}

#[component]
fn ArtefactsPanel(room: StrategyRoom) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let artefacts = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let category = room.category();
        let permitted = ctx.has_action("strategy.artefact_list");
        async move {
            if !permitted {
                return Ok(Vec::new());
            }
            let client = ctx.client();
            // The closed `StrategyArtefactListIn` schema: the pagination envelope and this
            // room's strategic category (the optional strategy_set_id filter is omitted).
            read_all_rows(
                &client,
                "strategy.artefact_list",
                json!({ "limit": 50, "category": category }),
            )
            .await
        }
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
                    "strategy.artefact_get",
                    json!({ "artefact_id": id }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => detail.set(Some(invocation.output)),
                Err(failure) => {
                    if crate::screens::merqi_reads::is_refusal(&failure) {
                        refusal.set(Some(format!(
                            "strategy.artefact_get refused: {}",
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

    let category = room.category();

    view! {
        <section class="panel" style="margin-top:12px" data-testid="strategy-artefacts">
            <div class="ph">
                <span>"Strategy artefacts"</span>
                <span class="muted">"strategy.artefact_list · strategy.artefact_get"</span>
            </div>
            {move || {
                if !ctx.has_action("strategy.artefact_list") {
                    return view! {
                        <Planned
                            title="Strategy artefacts are not in this role's manifest".to_owned()
                            detail="strategy.artefact_list is required to read the strategic artefact for this room; no block, element or row is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <div>
                        {move || match artefacts.get() {
                            None => view! {
                                <p class="muted" data-testid="strategy-artefacts-loading">"Reading the strategy artefacts…"</p>
                            }
                            .into_any(),
                            Some(Err(error)) => read_error(error, retry, "strategy-artefacts-error"),
                            Some(Ok(items)) if items.is_empty() => view! {
                                <div data-testid="strategy-artefacts-empty">
                                    <Empty message=format!("No {category} artefact exists in this tenant.")/>
                                </div>
                            }
                            .into_any(),
                            Some(Ok(items)) => view! {
                                <div class="tablewrap">
                                    <table class="table" data-testid="strategy-artefacts-table">
                                        <thead>
                                            <tr>
                                                <th>"Title"</th>
                                                <th>"Category"</th>
                                                <th>"Strategy set"</th>
                                                <th>"Structure"</th>
                                                <th>"Document"</th>
                                                <th class="num">"Doc version"</th>
                                                <th class="num">"Version"</th>
                                                <th></th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {items.iter().map(|row| {
                                                let open_id = field_text(row, "id");
                                                view! {
                                                    <tr>
                                                        <td><strong>{field_text(row, "title")}</strong></td>
                                                        <td>{field_text(row, "category")}</td>
                                                        <td class="mono">{field_text(row, "strategy_set_id")}</td>
                                                        <td class="mono">{field_text(row, "structure")}</td>
                                                        <td class="mono">{field_text(row, "document_id")}</td>
                                                        <td class="num">{field_text(row, "document_version")}</td>
                                                        <td class="num">{field_text(row, "version")}</td>
                                                        <td>
                                                            {ctx.has_action("strategy.artefact_get").then(|| view! {
                                                                <button
                                                                    class="btn small"
                                                                    data-testid="strategy-artefact-read"
                                                                    on:click=move |_| {
                                                                        last.set(Some(open_id.clone()));
                                                                        run.run(open_id.clone());
                                                                    }
                                                                >
                                                                    "Read artefact"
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
                        <div data-testid="strategy-artefact-detail-region">
                            {move || {
                                if busy.get() {
                                    return view! {
                                        <p class="muted" data-testid="strategy-artefact-loading">"Reading the strategy artefact…"</p>
                                    }
                                    .into_any();
                                }
                                if let Some(failure) = error.get() {
                                    return read_error(failure, retry_detail, "strategy-artefact-error");
                                }
                                if let Some(message) = refusal.get() {
                                    return view! {
                                        <p class="notice" role="alert" data-testid="strategy-artefact-refusal">{message}</p>
                                    }
                                    .into_any();
                                }
                                match detail.get() {
                                    None => view! {
                                        <p class="muted" data-testid="strategy-artefact-idle">
                                            "Choose an artefact and read its structure, document id, document version and body."
                                        </p>
                                    }
                                    .into_any(),
                                    Some(output) => artefact_detail_view(&output),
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
fn IcpProfilesPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let set_filter = RwSignal::new(String::new());
    let applied_set = RwSignal::new(String::new());
    let refresh = RwSignal::new(0_u32);
    let profiles = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let set_id = applied_set.get().trim().to_owned();
        let permitted = ctx.has_action("strategy.icp_list");
        async move {
            if !permitted {
                return Ok(Vec::new());
            }
            let client = ctx.client();
            let mut input = json!({ "limit": 50 });
            if !set_id.is_empty() {
                input["strategy_set_id"] = json!(set_id);
            }
            read_all_rows(&client, "strategy.icp_list", input).await
        }
    });
    let retry = Callback::new(move |_| refresh.update(|count| *count += 1));

    let apply_filter = move |_| {
        applied_set.set(set_filter.get().trim().to_owned());
        refresh.update(|count| *count += 1);
    };

    let detail_busy = RwSignal::new(false);
    let detail = RwSignal::new(Option::<Value>::None);
    let detail_refusal = RwSignal::new(Option::<String>::None);
    let detail_error = RwSignal::new(Option::<ApiError>::None);
    let detail_last = RwSignal::new(Option::<String>::None);
    let detail_run = Callback::new(move |id: String| {
        detail_last.set(Some(id.clone()));
        detail_busy.set(true);
        detail_refusal.set(None);
        detail_error.set(None);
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
                        detail_refusal.set(Some(format!(
                            "strategy.icp_get refused: {}",
                            refusal_text(&failure)
                        )));
                    } else {
                        detail_error.set(Some(failure));
                    }
                }
            }
            detail_busy.set(false);
        });
    });
    let detail_retry = Callback::new(move |_| {
        if let Some(id) = detail_last.get() {
            detail_run.run(id);
        }
    });

    let match_busy = RwSignal::new(false);
    let match_result = RwSignal::new(Option::<Value>::None);
    let match_refusal = RwSignal::new(Option::<String>::None);
    let match_error = RwSignal::new(Option::<ApiError>::None);
    let match_last = RwSignal::new(Option::<String>::None);
    let match_run = Callback::new(move |id: String| {
        match_last.set(Some(id.clone()));
        match_busy.set(true);
        match_refusal.set(None);
        match_error.set(None);
        match_result.set(None);
        let client = ctx.client();
        leptos::task::spawn_local(async move {
            // The closed `StrategyIcpMatchIn` schema carries no score or metric: only the
            // profile (and an optional evidence document) is sent.
            match client
                .invoke(
                    "strategy.icp_match",
                    json!({ "icp_profile_id": id }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => match_result.set(Some(invocation.output)),
                Err(failure) => {
                    if crate::screens::merqi_reads::is_refusal(&failure) {
                        match_refusal.set(Some(format!(
                            "strategy.icp_match refused: {}",
                            refusal_text(&failure)
                        )));
                    } else {
                        match_error.set(Some(failure));
                    }
                }
            }
            match_busy.set(false);
        });
    });
    let match_retry = Callback::new(move |_| {
        if let Some(id) = match_last.get() {
            match_run.run(id);
        }
    });

    view! {
        <section class="panel" style="margin-top:12px" data-testid="strategy-icp-profiles">
            <div class="ph">
                <span>"ICP profiles"</span>
                <span class="muted">"strategy.icp_list · strategy.icp_get · strategy.icp_match"</span>
            </div>
            {move || {
                if !ctx.has_action("strategy.icp_list") {
                    return view! {
                        <Planned
                            title="ICP profiles are not in this role's manifest".to_owned()
                            detail="strategy.icp_list is required to read the tenant's ICP profiles; no profile, persona or segment is invented here.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <div>
                        <div class="filterbar">
                            <label class="field">
                                <span>"Strategy set filter (optional)"</span>
                                <input
                                    class="inp mono"
                                    aria-label="ICP strategy set id"
                                    data-testid="strategy-icp-set-filter"
                                    placeholder="uuid"
                                    prop:value=move || set_filter.get()
                                    on:input=move |event| set_filter.set(input_value(&event))
                                />
                            </label>
                            <button
                                class="btn"
                                data-testid="strategy-icp-list-read"
                                on:click=apply_filter
                            >
                                "Read ICP profiles"
                            </button>
                        </div>
                        {move || match profiles.get() {
                            None => view! {
                                <p class="muted" data-testid="strategy-icp-profiles-loading">"Reading the ICP profiles…"</p>
                            }
                            .into_any(),
                            Some(Err(error)) => read_error(error, retry, "strategy-icp-profiles-error"),
                            Some(Ok(items)) if items.is_empty() => view! {
                                <div data-testid="strategy-icp-profiles-empty">
                                    <Empty message="No ICP profile exists in this tenant.".to_owned()/>
                                </div>
                            }
                            .into_any(),
                            Some(Ok(items)) => view! {
                                <div class="tablewrap">
                                    <table class="table" data-testid="strategy-icp-profiles-table">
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
                                                                    data-testid="strategy-icp-open"
                                                                    on:click=move |_| {
                                                                        match_result.set(None);
                                                                        match_refusal.set(None);
                                                                        match_error.set(None);
                                                                        detail_run.run(open_id.clone());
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
                        <div data-testid="strategy-icp-detail-region">
                            {move || {
                                if detail_busy.get() {
                                    return view! {
                                        <p class="muted" data-testid="strategy-icp-detail-loading">"Reading the ICP profile…"</p>
                                    }
                                    .into_any();
                                }
                                if let Some(failure) = detail_error.get() {
                                    return read_error(failure, detail_retry, "strategy-icp-detail-error");
                                }
                                if let Some(message) = detail_refusal.get() {
                                    return view! {
                                        <p class="notice" role="alert" data-testid="strategy-icp-detail-refusal">{message}</p>
                                    }
                                    .into_any();
                                }
                                match detail.get() {
                                    None => view! {
                                        <p class="muted" data-testid="strategy-icp-detail-idle">
                                            "Choose an ICP profile and read its personas and segments."
                                        </p>
                                    }
                                    .into_any(),
                                    Some(output) => {
                                        let profile_id = field_text(&output, "id");
                                        view! {
                                            <div>
                                                {icp_detail_view(&output)}
                                                <h3>"ICP match"</h3>
                                                {move || {
                                                    if !ctx.has_action("strategy.icp_match") {
                                                        return view! {
                                                            <Planned
                                                                title="ICP profiling is not in this role's manifest".to_owned()
                                                                detail="strategy.icp_match is required to read the ICP profiling result; no score is invented here.".to_owned()
                                                            />
                                                        }
                                                        .into_any();
                                                    }
                                                    let match_id = profile_id.clone();
                                                    view! {
                                                        <div>
                                                            <button
                                                                class="btn"
                                                                data-testid="strategy-icp-match-read"
                                                                on:click=move |_| match_run.run(match_id.clone())
                                                            >
                                                                "Run ICP match"
                                                            </button>
                                                            {move || {
                                                                if match_busy.get() {
                                                                    return view! {
                                                                        <p class="muted" data-testid="strategy-icp-match-loading">"Reading the ICP match…"</p>
                                                                    }
                                                                    .into_any();
                                                                }
                                                                if let Some(failure) = match_error.get() {
                                                                    return read_error(failure, match_retry, "strategy-icp-match-error");
                                                                }
                                                                if let Some(message) = match_refusal.get() {
                                                                    return view! {
                                                                        <p class="notice" role="alert" data-testid="strategy-icp-match-refusal">{message}</p>
                                                                    }
                                                                    .into_any();
                                                                }
                                                                match match_result.get() {
                                                                    None => view! {
                                                                        <p class="muted" data-testid="strategy-icp-match-idle">
                                                                            "Run the profiling read against the tenant's analyse.icp evidence; the console computes no score and invents no metric."
                                                                        </p>
                                                                    }
                                                                    .into_any(),
                                                                    Some(output) => icp_match_view(&output),
                                                                }
                                                            }}
                                                        </div>
                                                    }
                                                    .into_any()
                                                }}
                                            </div>
                                        }
                                        .into_any()
                                    }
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

    let sets_refresh = RwSignal::new(0_u32);
    let sets = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = sets_refresh.get();
        async move {
            if !ctx.has_action("strategy.set_list") {
                return Ok(Vec::new());
            }
            let client = ctx.client();
            read_all_rows(&client, "strategy.set_list", json!({ "limit": 100 })).await
        }
    });
    let sets_retry = Callback::new(move |_| sets_refresh.update(|count| *count += 1));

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
                    <span class="muted">"strategy.set_list · strategy.set_get"</span>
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
                            {move || {
                                if !ctx.has_action("strategy.set_list") {
                                    return view! {
                                        <p class="muted" data-testid="strategy-sets-absent">
                                            "strategy.set_list is not in this role's manifest; enter a strategy set id below."
                                        </p>
                                    }
                                    .into_any();
                                }
                                view! {
                                    <div data-testid="strategy-sets">
                                        {move || match sets.get() {
                                            None => view! {
                                                <p class="muted" data-testid="strategy-sets-loading">"Reading the strategy sets…"</p>
                                            }
                                            .into_any(),
                                            Some(Err(error)) => read_error(error, sets_retry, "strategy-sets-error"),
                                            Some(Ok(items)) if items.is_empty() => view! {
                                                <div data-testid="strategy-sets-empty">
                                                    <Empty message="No strategy set exists in this tenant.".to_owned()/>
                                                </div>
                                            }
                                            .into_any(),
                                            Some(Ok(items)) => view! {
                                                <div class="tablewrap">
                                                    <table class="table" data-testid="strategy-sets-table">
                                                        <thead>
                                                            <tr>
                                                                <th>"Title"</th>
                                                                <th>"Subject"</th>
                                                                <th>"Document"</th>
                                                                <th class="num">"Version"</th>
                                                                <th></th>
                                                            </tr>
                                                        </thead>
                                                        <tbody>
                                                            {items.iter().map(|row| {
                                                                let pick_id = field_text(row, "id");
                                                                view! {
                                                                    <tr>
                                                                        <td><strong>{field_text(row, "title")}</strong></td>
                                                                        <td>{field_text(row, "subject")}</td>
                                                                        <td class="mono">{field_text(row, "document_id")}</td>
                                                                        <td class="num">{field_text(row, "version")}</td>
                                                                        <td>
                                                                            <button
                                                                                class="btn small"
                                                                                data-testid="strategy-set-pick"
                                                                                on:click=move |_| {
                                                                                    set_id.set(pick_id.clone());
                                                                                    last.set(Some(pick_id.clone()));
                                                                                    run.run(pick_id.clone());
                                                                                }
                                                                            >
                                                                                "Read set"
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
                                        }}
                                    </div>
                                }
                                .into_any()
                            }}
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
            <ArtefactsPanel room=room/>
            <IcpProfilesPanel/>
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
