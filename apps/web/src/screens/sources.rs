//! Sources & retrieval — the capability-bound knowledge packs and the intake catalogue
//! (T18-5, #566; SPEC_V2 §10.5.2).
//!
//! Retrieval is `knowledge.query`: the capability's pinned packs are searched through the one
//! retrieval path, and the upstream's hits are returned unchanged — a required pack that is
//! missing is `409 knowledge_degraded`, an optional one is a warning on an answer, never a silent
//! empty set. The source-transformation side is the authoring catalogue (`authoring.assets`) and
//! the recorded source model: `authoring.intake` records an SOP/RDF/OWL/BPMN intake,
//! `authoring.draft` writes the asset draft citing it, `authoring.review` records the human
//! decision and `authoring.publish` releases the reviewed asset, while `sources.list` exposes
//! each imported source with its extracted passages and derived seven-state chain.
//!
//! conveyor#2736: the source transformation inspector renders the seven-state chain
//! (`imported → extracted → reviewed → published → eligible → retrieved → included`) and the
//! extracted passages from `sources.list` (the record model served by `sources.list` /
//! `sources.get`). An absent action is a named fail-closed gate, never an invented chain. The
//! retrieval test sits beside the content: the operator supplies the expected evidence, inspects
//! the returned hits with locator/score/layer, and can save a miss as an evaluation candidate
//! through the existing `eval_cases.create` action (gated by the manifest).

use leptos::prelude::*;
use serde_json::Value;

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, Planned, StatusPill};
use crate::screens::v2_data::{read_all_rows, text};
use crate::state::AppCtx;

/// The seven achievements of the source transformation chain, in the studio's order. Each is
/// derived from the source/passage rows, the published pack membership, the capability pin and the
/// run context manifest — never stored as a mutable flag.
const CHAIN_STATES: [(&str, &str); 7] = [
    ("imported", "Imported"),
    ("extracted", "Extracted"),
    ("reviewed", "Reviewed"),
    ("published", "Published"),
    ("eligible", "Eligible (any capability pin)"),
    ("retrieved", "Retrieved (any recorded call)"),
    ("included", "Included (any recorded call)"),
];

/// One field on a retrieval hit, top-level first and then under `metadata`.
fn hit_field(hit: &Value, keys: &[&str]) -> String {
    for key in keys {
        if let Some(value) = hit.get(*key).and_then(Value::as_str) {
            return value.to_owned();
        }
    }
    for key in keys {
        if let Some(value) = hit
            .get("metadata")
            .and_then(|metadata| metadata.get(*key))
            .and_then(Value::as_str)
        {
            return value.to_owned();
        }
    }
    "—".to_owned()
}

#[component]
pub fn SourcesScreen(#[prop(default = false)] embedded: bool) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let (capability, set_capability) = signal(String::new());
    let (question, set_question) = signal(String::new());
    let (expected, set_expected) = signal(String::new());
    let (last_expected, set_last_expected) = signal(String::new());
    let (busy, set_busy) = signal(false);
    let (result, set_result) = signal(Option::<Result<Value, ApiError>>::None);
    let selected_source = RwSignal::new(Option::<String>::None);
    let (eval_version, set_eval_version) = signal(String::new());
    let (eval_busy, set_eval_busy) = signal(false);
    let (eval_notice, set_eval_notice) = signal(Option::<String>::None);

    let capabilities = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("capabilities.list") {
                return Ok(Vec::new());
            }
            read_all_rows(
                &client,
                "capabilities.list",
                serde_json::json!({ "limit": 100 }),
            )
            .await
        }
    });

    let assets = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("authoring.assets") {
                return Ok(Vec::new());
            }
            read_all_rows(&client, "authoring.assets", serde_json::json!({})).await
        }
    });

    // The source transformation record model (served by `sources.list` / `sources.get`):
    // `sources.list` returns each source with its passages and its derived seven-state chain.
    let sources = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let enabled = ctx.has_action("sources.list");
        let client = ctx.client();
        async move {
            if !enabled {
                return Ok(Vec::new());
            }
            read_all_rows(&client, "sources.list", serde_json::json!({})).await
        }
    });

    Effect::new(move |_| {
        let Some(Ok(rows)) = sources.get() else {
            return;
        };
        let current = selected_source.get_untracked();
        let still_there = current
            .as_deref()
            .is_some_and(|id| rows.iter().any(|row| text(row, "id") == id));
        if !still_there {
            selected_source.set(rows.first().map(|row| text(row, "id")));
        }
    });

    let retry = Callback::new(move |_| refresh.update(|n| *n += 1));

    let ask = move |_| {
        let capability = capability.get_untracked();
        let question = question.get_untracked();
        set_last_expected.set(expected.get_untracked());
        let client = ctx.client();
        set_busy.set(true);
        leptos::task::spawn_local(async move {
            let outcome = client
                .invoke(
                    "knowledge.query",
                    serde_json::json!({ "capability_id": capability, "query": question }),
                    InvokeOptions::default(),
                )
                .await
                .map(|invocation| invocation.output);
            set_result.set(Some(outcome));
            set_busy.set(false);
        });
    };

    let save_case = move |_| {
        let version_id = eval_version.get_untracked().trim().to_owned();
        if version_id.is_empty() {
            set_eval_notice.set(Some(
                "Name the evaluation version id to record the candidate case.".to_owned(),
            ));
            return;
        }
        let question_text = question.get_untracked();
        let expected_text = expected.get_untracked();
        let mut input = serde_json::json!({
            "version_id": version_id,
            "input": question_text,
            "tags": ["retrieval", "candidate"],
            "source": "production",
            "attachments": [],
            "meta": {
                "subject": "retrieval",
                "candidate": true,
                "split": "unassigned",
            },
        });
        if !expected_text.trim().is_empty() {
            input["expected"] = Value::String(expected_text);
        }
        let client = ctx.client();
        set_eval_busy.set(true);
        leptos::task::spawn_local(async move {
            match client
                .invoke("eval_cases.create", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    set_eval_notice.set(Some(format!(
                        "Candidate case recorded · {}",
                        text(&invocation.output, "id")
                    )));
                }
                Err(error) => set_eval_notice.set(Some(format!("Refused · {error}"))),
            }
            set_eval_busy.set(false);
        });
    };

    view! {
        <section class="screen" data-testid="sources-retrieval">
            {(!embedded).then(|| view! {
                <div class="screen-head">
                    <h1>"Sources & retrieval"</h1>
                    <p class="muted">
                        "Retrieval is capability-bound: the conveyor owns the binding, strata owns the
                        packs. A source becomes an asset only through authoring.intake,
                        authoring.draft and the authoring.review → authoring.publish gate; the
                        catalogue below is the drafts those gates produced."
                    </p>
                </div>
            })}

            <div class="grid two">
                <div class="panel" data-testid="sources-retrieval-query">
                    <h2>"Ask a capability"</h2>
                    {move || {
                        if !ctx.has_action("knowledge.query") {
                            return view! {
                                <Planned title="Retrieval".to_owned() detail="knowledge.query is not in this role's manifest.".to_owned()/>
                            }.into_any();
                        }
                        view! {
                            <form class="toolbar" on:submit=move |event| {
                                event.prevent_default();
                                ask(());
                            }>
                                <label class="field">
                                    <span>"Capability"</span>
                                    <select on:change=move |event| set_capability.set(event_target_value(&event))>
                                        <option value="">"Choose a capability"</option>
                                        {move || match capabilities.get() {
                                            Some(Ok(rows)) => rows.into_iter().map(|row| {
                                                let id = text(&row, "id");
                                                view! {
                                                    <option value=id>{format!("{} · {}", text(&row, "code"), text(&row, "label"))}</option>
                                                }
                                            }).collect_view().into_any(),
                                            _ => view! { <option value="">"Reading capabilities…"</option> }.into_any(),
                                        }}
                                    </select>
                                </label>
                                <label class="field">
                                    <span>"Question"</span>
                                    <input
                                        type="text"
                                        placeholder="What does the delivery capability say about rollback?"
                                        prop:value=move || question.get()
                                        on:input=move |event| set_question.set(event_target_value(&event))
                                    />
                                </label>
                                <label class="field">
                                    <span>"Expected evidence"</span>
                                    <input
                                        type="text"
                                        placeholder="the passage, locator or phrase this question should retrieve"
                                        prop:value=move || expected.get()
                                        on:input=move |event| set_expected.set(event_target_value(&event))
                                    />
                                </label>
                                <button class="btn" type="submit" disabled=move || busy.get()>
                                    "Ask the packs"
                                </button>
                            </form>
                            <p class="muted" data-testid="sources-retrieval-separation">
                                "Test retrieval sits beside the content: finding the right passage and
                                generating a correct answer are separate results."
                            </p>
                            {move || match result.get() {
                                None => view! { <p class="muted">"An answer names the packs that contributed and every warning; an empty answer is a fact, not a silent success."</p> }.into_any(),
                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                Some(Ok(body)) => {
                                    let packs = body.get("packs").and_then(Value::as_array).cloned().unwrap_or_default();
                                    let hits = body.get("hits").and_then(Value::as_array).cloned().unwrap_or_default();
                                    let warnings = body.get("warnings").and_then(Value::as_array).cloned().unwrap_or_default();
                                    let degraded = body.get("degraded").and_then(Value::as_bool).unwrap_or(false);
                                    let wanted = last_expected.get().trim().to_owned();
                                    let found = !wanted.is_empty()
                                        && hits.iter().any(|hit| hit.to_string().contains(&wanted));
                                    let expected_line = if wanted.is_empty() {
                                        "No expected evidence named; the hits below are still the retrieval result.".to_owned()
                                    } else if found {
                                        "Expected evidence found in the returned hits.".to_owned()
                                    } else {
                                        "Expected evidence missed: the returned hits do not contain the named evidence.".to_owned()
                                    };
                                    view! {
                                        <p class="muted" data-testid="sources-packs">
                                            {format!("{} pack(s) · {} hit(s)", packs.len(), hits.len())}
                                            {if degraded { " · degraded" } else { "" }}
                                        </p>
                                        {(!warnings.is_empty()).then(|| view! {
                                            <ul class="muted">{warnings.into_iter().map(|warning| view! { <li>{warning.to_string()}</li> }).collect_view()}</ul>
                                        })}
                                        {(!wanted.is_empty()).then(|| view! {
                                            <p class="muted" data-testid="sources-expected-evidence">{expected_line}</p>
                                        })}
                                        {(!wanted.is_empty() && !found).then(|| view! {
                                            <div data-testid="sources-save-eval">
                                                {(ctx.has_action("eval_cases.create")).then(|| view! {
                                                    <h3>"Save as evaluation case"</h3>
                                                    <p class="muted">"Records a candidate with the question as input and the expected evidence as its answer key; a person reviews it, and a model's assessment never becomes the acceptance criterion."</p>
                                                    <form class="toolbar" on:submit=move |event| {
                                                        event.prevent_default();
                                                        save_case(());
                                                    }>
                                                        <label class="field">
                                                            <span>"Evaluation version id"</span>
                                                            <input
                                                                type="text"
                                                                placeholder="the eval version UUID"
                                                                prop:value=move || eval_version.get()
                                                                on:input=move |event| set_eval_version.set(event_target_value(&event))
                                                            />
                                                        </label>
                                                        <button class="btn" type="submit" disabled=move || eval_busy.get()>
                                                            "Save as evaluation case"
                                                        </button>
                                                    </form>
                                                    {move || eval_notice.get().map(|message| view! {
                                                        <p class="muted" data-testid="sources-eval-notice">{message}</p>
                                                    })}
                                                })}
                                                {(!ctx.has_action("eval_cases.create")).then(|| view! {
                                                    <p class="muted" data-testid="sources-eval-gate">
                                                        "eval_cases.create is not in this role's manifest; a missed expected evidence cannot be recorded as a candidate case for this role."
                                                    </p>
                                                })}
                                            </div>
                                        })}
                                        {if hits.is_empty() {
                                            view! { <Empty message="No hit: the packs answered with an empty set. That is a result, not an error.".to_owned()/> }.into_any()
                                        } else {
                                            view! {
                                                <table class="table" data-testid="sources-hits">
                                                    <thead><tr><th>"Locator"</th><th>"Score"</th><th>"Layer"</th><th>"Hit"</th></tr></thead>
                                                    <tbody>
                                                        {hits.into_iter().map(|hit| {
                                                            let locator = hit_field(&hit, &["locator", "page", "section"]);
                                                            let score = hit.get("score").map(|value| value.to_string()).unwrap_or_else(|| "—".to_owned());
                                                            let layer = hit_field(&hit, &["layer", "source_layer"]);
                                                            let raw = hit.to_string();
                                                            view! {
                                                                <tr>
                                                                    <td>{locator}</td>
                                                                    <td class="num">{score}</td>
                                                                    <td>{layer}</td>
                                                                    <td class="mono">{raw}</td>
                                                                </tr>
                                                            }
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            }.into_any()
                                        }}
                                    }.into_any()
                                }
                            }}
                        }.into_any()
                    }}
                </div>

                <div class="panel" data-testid="sources-catalogue">
                    <h2>"The source catalogue"</h2>
                    {move || {
                        if !ctx.has_action("authoring.assets") {
                            return view! {
                                <div data-testid="sources-catalogue-gate">
                                    <Planned
                                        title="Source catalogue".to_owned()
                                        detail="authoring.assets is not in this role's manifest; the authored-asset catalogue is unavailable for this role.".to_owned()
                                    />
                                </div>
                            }.into_any();
                        }
                        match assets.get() {
                        None => view! { <p class="muted">"Reading the intake catalogue…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                        Some(Ok(rows)) if rows.is_empty() => view! {
                            <Empty message="No authored asset yet. An SOP/RDF/OWL/BPMN intake is recorded through authoring.intake, authoring.draft writes the draft, and authoring.review and authoring.publish release it.".to_owned()/>
                        }.into_any(),
                        Some(Ok(rows)) => view! {
                            <table class="table">
                                <thead><tr><th>"Key"</th><th>"Kind"</th><th>"Status"</th><th>"Intake"</th><th></th></tr></thead>
                                <tbody>
                                    {rows.into_iter().map(|row| {
                                        view! {
                                            <tr>
                                                <td><strong>{text(&row, "key")}</strong></td>
                                                <td>{text(&row, "kind")}</td>
                                                <td><StatusPill status=text(&row, "status")/></td>
                                                <td class="mono">{short(&text(&row, "intake_id"))}</td>
                                                <td>
                                                    <span class="muted" data-testid="source-asset-eval-none">
                                                        "No eval subject kind covers authored assets yet."
                                                    </span>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any(),
                        }
                    }}
                    <p class="muted">
                        "The source transformation starts with authoring.intake; authoring.draft
                        writes the asset draft, and the review and publication gate is
                        authoring.review → authoring.publish on the authoring screen. This
                        catalogue is the read side."
                    </p>
                </div>
            </div>

            <div class="panel" data-testid="source-inspector">
                <h2>"Source transformation inspector"</h2>
                <p class="muted">
                    "A source record connects the whole chain: source record → extracted content →
                    passages → reviewed knowledge → published pack → consuming context manifests. An
                    imported source is not necessarily extracted correctly, and a published source is
                    not necessarily eligible under any capability pin."
                </p>
                {move || {
                    if !ctx.has_action("sources.list") {
                        return view! {
                            <div data-testid="source-inspector-gate">
                                <Planned
                                    title="Source inspector".to_owned()
                                    detail="sources.list is not in this role's manifest; the source inspector is unavailable for this role.".to_owned()
                                />
                            </div>
                        }.into_any();
                    }
                    view! {
                        {move || match sources.get() {
                            None => view! { <p class="muted">"Reading sources…"</p> }.into_any(),
                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                            Some(Ok(rows)) if rows.is_empty() => view! {
                                <Empty message="No source is recorded. A source row records the source's origin/provenance metadata; its extracted passages and seven-state chain are derived from it and appear here once the row exists.".to_owned()/>
                            }.into_any(),
                            Some(Ok(rows)) => {
                                let chosen_id = selected_source.get();
                                let chosen = chosen_id
                                    .as_deref()
                                    .and_then(|id| rows.iter().find(|row| text(row, "id") == id))
                                    .cloned()
                                    .or_else(|| rows.first().cloned());
                                let list_rows = rows.into_iter().map(|row| {
                                    let id = text(&row, "id");
                                    let id_for_click = id.clone();
                                    let key = text(&row, "key");
                                    let title = text(&row, "title");
                                    let kind = text(&row, "kind");
                                    let extraction = text(&row, "extraction_state");
                                    let passages = row.get("passages").and_then(Value::as_array).map(Vec::len).unwrap_or(0);
                                    view! {
                                        <tr>
                                            <td class="mono">{key}</td>
                                            <td>{title}</td>
                                            <td>{kind}</td>
                                            <td><StatusPill status=extraction/></td>
                                            <td class="num">{passages}</td>
                                            <td>
                                                <button class="btn small" type="button"
                                                    on:click=move |_| selected_source.set(Some(id_for_click.clone()))>
                                                    "Inspect"
                                                </button>
                                            </td>
                                        </tr>
                                    }
                                }).collect_view();
                                let inspector = match chosen {
                                    None => view! { <Empty message="That source is not in the tenant's source list.".to_owned()/> }.into_any(),
                                    Some(source) => {
                                        let title = text(&source, "title");
                                        let key = text(&source, "key");
                                        let kind = text(&source, "kind");
                                        let extraction = text(&source, "extraction_state");
                                        let extraction_error = text(&source, "extraction_error");
                                        let verifier = text(&source, "verifier");
                                        let next_review = text(&source, "next_review_at");
                                        let licence = text(&source, "licence");
                                        let origin = source.get("origin").map(|value| value.to_string()).unwrap_or_else(|| "—".to_owned());
                                        let chain = source.get("chain").cloned().unwrap_or(Value::Null);
                                        let passages = source.get("passages").and_then(Value::as_array).cloned().unwrap_or_default();
                                        let chain_rows = CHAIN_STATES.into_iter().map(|(state_key, label)| {
                                            let reached = chain.get(state_key).and_then(Value::as_bool).unwrap_or(false);
                                            let state = if reached { "reached" } else { "not reached" };
                                            let pill = if reached { "pill ok" } else { "pill muted" };
                                            view! {
                                                <li data-testid=format!("source-chain-{state_key}")>
                                                    <span class=pill>{state}</span> " " <strong>{label}</strong>
                                                </li>
                                            }
                                        }).collect_view();
                                        let passage_view = if passages.is_empty() {
                                            view! { <Empty message="No passage is recorded for this source: extraction has not preserved content yet.".to_owned()/> }.into_any()
                                        } else {
                                            view! {
                                                <div class="tablewrap">
                                                    <table class="table" data-testid="source-passages">
                                                        <thead><tr><th>"#"</th><th>"Locator"</th><th>"Content"</th><th>"Extraction"</th><th>"Review"</th><th>"Enabled"</th></tr></thead>
                                                        <tbody>
                                                            {passages.into_iter().map(|passage| {
                                                                let ordinal = passage.get("ordinal").and_then(Value::as_i64).map(|value| value.to_string()).unwrap_or_else(|| "—".to_owned());
                                                                let locator = text(&passage, "locator");
                                                                let content = text(&passage, "content");
                                                                let extract_state = text(&passage, "extract_state");
                                                                let review_state = text(&passage, "review_state");
                                                                let enabled = if passage.get("enabled").and_then(Value::as_bool).unwrap_or(false) { "enabled" } else { "disabled" };
                                                                view! {
                                                                    <tr>
                                                                        <td class="num">{ordinal}</td>
                                                                        <td>{locator}</td>
                                                                        <td>{content}</td>
                                                                        <td><StatusPill status=extract_state/></td>
                                                                        <td><StatusPill status=review_state/></td>
                                                                        <td>{enabled}</td>
                                                                    </tr>
                                                                }
                                                            }).collect_view()}
                                                        </tbody>
                                                    </table>
                                                </div>
                                            }.into_any()
                                        };
                                        view! {
                                            <h3>{format!("{key} · {title}")}</h3>
                                            <p class="muted" data-testid="source-record">
                                                {format!(
                                                    "kind: {kind} · extraction: {extraction} · extraction error: {extraction_error} · verifier: {verifier} · next review: {next_review} · licence: {licence}"
                                                )}
                                            </p>
                                            <p class="muted">"Origin: "{origin}</p>
                                            <h4>"Seven-state transformation chain"</h4>
                                            <ul data-testid="source-chain">{chain_rows}</ul>
                                            <h4>"Extracted passages"</h4>
                                            {passage_view}
                                        }.into_any()
                                    }
                                };
                                view! {
                                    <div class="tablewrap">
                                        <table class="table" data-testid="source-list">
                                            <thead><tr><th>"Key"</th><th>"Title"</th><th>"Kind"</th><th>"Extraction"</th><th class="num">"Passages"</th><th>"Action"</th></tr></thead>
                                            <tbody>{list_rows}</tbody>
                                        </table>
                                    </div>
                                    <div data-testid="source-inspector-record">{inspector}</div>
                                }.into_any()
                            }
                        }}
                    }.into_any()
                }}
            </div>
        </section>
    }
}

fn short(value: &str) -> String {
    if value == "—" || value.is_empty() {
        return "—".to_owned();
    }
    value.chars().take(8).collect()
}
