//! The work-package spec panel (SPEC_V2 §5.8, D69).
//!
//! A work package carries one spec: the BDD story, the Gherkin `feature` with its acceptance
//! scenarios, the six INVEST criteria and the Definition of Done derived from the approved
//! `card_done` gate's evidence. The panel reads through `cards.spec_get` — a 404 is the honest
//! empty state, never sample data — and writes through `cards.spec_put` against the spec's own
//! version. The parsed scenarios and the DoD are the server's; this screen never parses Gherkin
//! or re-derives a verdict of its own.
//!
//! One panel, two hosts: the card cockpit (`/card/:id`, the board's card road) and the plan's
//! `work_package` node. The host decides whether the card is a work package it should show; the
//! read decides whether a spec exists. `cards.spec_put` emits no card event, so the panel
//! refetches itself after a write.

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, short_id};
use crate::models::WorkPackageSpecOut;
use crate::state::AppCtx;

/// The six INVEST criteria in the specification's order: `(key, display label)`.
const CRITERIA: [(&str, &str); 6] = [
    ("independent", "Independent"),
    ("negotiable", "Negotiable"),
    ("valuable", "Valuable"),
    ("estimable", "Estimable"),
    ("small", "Small"),
    ("testable", "Testable"),
];

/// One editor row's seeds; the editor owns the live signals.
#[derive(Clone, Debug)]
struct CriterionSeed {
    key: &'static str,
    label: &'static str,
    met: bool,
    evidence: String,
}

fn blank_criteria() -> Vec<CriterionSeed> {
    CRITERIA
        .iter()
        .map(|(key, label)| CriterionSeed {
            key,
            label,
            met: false,
            evidence: String::new(),
        })
        .collect()
}

/// Seed the editor from a stored `dor` object; an absent or malformed criterion is blank and
/// not met. The server refuses a blank evidence string, so the form makes the gap visible.
fn criteria_from(dor: &Value) -> Vec<CriterionSeed> {
    CRITERIA
        .iter()
        .map(|(key, label)| {
            let entry = dor.get(*key);
            CriterionSeed {
                key,
                label,
                met: entry
                    .and_then(|entry| entry.get("met"))
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                evidence: entry
                    .and_then(|entry| entry.get("evidence"))
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            }
        })
        .collect()
}

/// The editor's save payload: the three story clauses, the feature text and the INVEST object.
type SpecInput = (String, String, String, String, Value);

/// The write form. Created when the panel opens it, so its fields are seeded once and never
/// rebuilt under the keyboard; its own signals survive a panel refetch.
#[component]
fn SpecEditor(
    initial_persona: String,
    initial_action: String,
    initial_benefit: String,
    initial_feature: String,
    initial_criteria: Vec<CriterionSeed>,
    on_save: Callback<SpecInput>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let persona = RwSignal::new(initial_persona);
    let action = RwSignal::new(initial_action);
    let benefit = RwSignal::new(initial_benefit);
    let feature = RwSignal::new(initial_feature);
    let rows = initial_criteria
        .into_iter()
        .map(|seed| {
            (
                seed.key,
                seed.label,
                RwSignal::new(seed.met),
                RwSignal::new(seed.evidence),
            )
        })
        .collect::<Vec<_>>();
    let rows_view = rows.clone();

    let save = move |_| {
        let mut dor = serde_json::Map::new();
        for (key, _, met, evidence) in &rows {
            dor.insert(
                (*key).to_owned(),
                json!({ "met": met.get(), "evidence": evidence.get() }),
            );
        }
        on_save.run((
            persona.get(),
            action.get(),
            benefit.get(),
            feature.get(),
            Value::Object(dor),
        ));
    };
    let cancel = move |_| on_cancel.run(());

    view! {
        <div class="form" data-testid="work-package-editor">
            <label class="filter">
                <span>"Role"</span>
                <input
                    type="text"
                    prop:value=move || persona.get()
                    on:input=move |event| persona.set(event_target_value(&event))
                />
            </label>
            <label class="filter">
                <span>"Capability"</span>
                <input
                    type="text"
                    prop:value=move || action.get()
                    on:input=move |event| action.set(event_target_value(&event))
                />
            </label>
            <label class="filter">
                <span>"Benefit"</span>
                <input
                    type="text"
                    prop:value=move || benefit.get()
                    on:input=move |event| benefit.set(event_target_value(&event))
                />
            </label>
            <label class="filter">
                <span>"Feature (Gherkin)"</span>
                <textarea
                    rows="12"
                    prop:value=move || feature.get()
                    on:input=move |event| feature.set(event_target_value(&event))
                ></textarea>
            </label>
            <table class="table">
                <thead><tr><th>"Criterion"</th><th>"Met"</th><th>"Evidence"</th></tr></thead>
                <tbody>
                    {rows_view.into_iter().map(|(key, label, met, evidence)| view! {
                        <tr>
                            <td class="mono">{key}</td>
                            <td>
                                <label class="filter">
                                    <input
                                        type="checkbox"
                                        prop:checked=met.get()
                                        on:change=move |event| met.set(event_target_checked(&event))
                                    />
                                    <span>{format!("{label} met")}</span>
                                </label>
                            </td>
                            <td>
                                <label class="filter">
                                    <span>{format!("{label} evidence")}</span>
                                    <input
                                        type="text"
                                        prop:value=evidence.get()
                                        on:input=move |event| evidence.set(event_target_value(&event))
                                    />
                                </label>
                            </td>
                        </tr>
                    }).collect_view()}
                </tbody>
            </table>
            <div class="actions">
                <button class="btn primary" on:click=save>"Save"</button>
                <button class="btn" on:click=cancel>"Cancel"</button>
            </div>
        </div>
    }
}

/// The work-package panel. The host says whether the card is a work package it should show
/// (`applicable`); a stored spec shows it too, because authoring may precede the link.
#[component]
pub fn WorkPackagePanel(
    // The work package's card.
    card_id: String,
    // The host's applicability test: the cockpit's card-type/spec rule, the plan node's kind.
    applicable: Signal<bool>,
    // A document the host already read (`cards.get`); the panel's own read still runs.
    initial: Option<WorkPackageSpecOut>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let has_put = ctx.has_action("cards.spec_put");

    // Outer `None` = not read yet; inner `None` = the card has no spec.
    let loaded = RwSignal::new(initial.map(Some));
    let error = RwSignal::new(None::<ApiError>);
    let notice = RwSignal::new(None::<String>);
    // The editor's seed while it is open; `None` means closed.
    let editor_seed = RwSignal::new(None::<Option<WorkPackageSpecOut>>);

    let read = {
        let card_id = card_id.clone();
        LocalResource::new(move || {
            let card_id = card_id.clone();
            let ctx = ctx;
            async move {
                match ctx
                    .invoke(
                        "cards.spec_get",
                        json!({ "card_id": card_id }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Err(ApiError::NotFound(_)) => Ok(None),
                    Err(other) => Err(other),
                    Ok(invocation) => {
                        serde_json::from_value::<WorkPackageSpecOut>(invocation.output)
                            .map(Some)
                            .map_err(|error| ApiError::Network(format!("spec: {error}")))
                    }
                }
            }
        })
    };
    Effect::new(move |_| match read.get() {
        None => {}
        Some(Ok(next)) => {
            loaded.set(Some(next));
            error.set(None);
        }
        Some(Err(err)) => {
            if loaded.get_untracked().is_none() {
                error.set(Some(err));
            } else {
                ctx.report(&err);
            }
        }
    });

    let retry = Callback::new(move |_| read.refetch());
    let open = Callback::new(move |_| {
        editor_seed.set(Some(loaded.get().flatten()));
        notice.set(None);
    });
    let close = Callback::new(move |_| editor_seed.set(None));

    let save = {
        let card_id = card_id.clone();
        Callback::new(move |(persona, action, benefit, feature, dor): SpecInput| {
            let ctx = ctx;
            let card_id = card_id.clone();
            let version = loaded.get().flatten().map(|spec| spec.spec.version);
            let input = json!({
                "card_id": card_id,
                "story_persona": persona,
                "story_action": action,
                "story_benefit": benefit,
                "feature": feature,
                "dor": dor,
            });
            leptos::task::spawn_local(async move {
                let result = ctx
                    .invoke(
                        "cards.spec_put",
                        input,
                        InvokeOptions {
                            if_match: version,
                            ..Default::default()
                        },
                    )
                    .await;
                match result {
                    Ok(invocation) => {
                        match serde_json::from_value::<WorkPackageSpecOut>(invocation.output) {
                            Ok(spec) => {
                                loaded.set(Some(Some(spec)));
                                notice.set(None);
                                editor_seed.set(None);
                                read.refetch();
                            }
                            Err(error) => notice
                                .set(Some(format!("the saved spec did not read back: {error}"))),
                        }
                    }
                    Err(error) => {
                        notice.set(Some(error.to_string()));
                        if matches!(error, ApiError::Precondition { .. }) {
                            read.refetch();
                        }
                    }
                }
            });
        })
    };

    view! {
        {move || {
            let value = loaded.get();
            let spec = value.clone().flatten();
            if !(applicable.get() || spec.is_some()) {
                return ().into_any();
            }
            let body = match (&value, error.get()) {
                (None, Some(err)) => view! { <ErrorPanel error=err on_retry=retry/> }.into_any(),
                (None, None) => view! { <p class="muted">"Reading the work-package spec…"</p> }.into_any(),
                (Some(None), _) => view! {
                    <Empty message="No work-package spec is authored for this card yet.".to_owned()/>
                }.into_any(),
                (Some(Some(spec)), _) => {
                    let story = format!(
                        "As a {}, I want {}, so that {}.",
                        spec.spec.story_persona, spec.spec.story_action, spec.spec.story_benefit
                    );
                    let dor = spec.spec.dor.clone();
                    let invest = CRITERIA.iter().map(|(key, label)| {
                        let met = dor
                            .get(*key)
                            .and_then(|entry| entry.get("met"))
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        let evidence = dor
                            .get(*key)
                            .and_then(|entry| entry.get("evidence"))
                            .and_then(Value::as_str)
                            .unwrap_or("—")
                            .to_owned();
                        view! {
                            <tr>
                                <td>{*label}</td>
                                <td>
                                    <span class=if met { "pill ok" } else { "pill bad" }>
                                        {if met { "met" } else { "unmet" }}
                                    </span>
                                </td>
                                <td>{evidence}</td>
                            </tr>
                        }
                    }).collect_view();
                    let scenarios = spec.scenarios.clone().into_iter().map(|scenario| view! {
                        <article class="row-card">
                            <div class="row-main">
                                <div class="row-title">{scenario.name.clone()}</div>
                                <div class="row-sub">
                                    <span class="mono">{scenario.key.clone()}</span>
                                    <span class="pill">{format!("@verify={}", scenario.verify)}</span>
                                </div>
                            </div>
                            <div class="row-sub" style="flex-basis:100%">
                                {scenario.given.into_iter().map(|step| view! {
                                    <span class="pill">{format!("Given {step}")}</span>
                                }).collect_view()}
                                {scenario.when.into_iter().map(|step| view! {
                                    <span class="pill">{format!("When {step}")}</span>
                                }).collect_view()}
                                {scenario.then.into_iter().map(|step| view! {
                                    <span class="pill">{format!("Then {step}")}</span>
                                }).collect_view()}
                            </div>
                        </article>
                    }).collect_view();
                    let dod = spec.dod.clone().into_iter().map(|row| {
                        let verified = row.verified;
                        // §5.8 (conveyor#1099): every DoD row names the run — or the step that
                        // carried the scenario — so a reviewer can walk from the verdict to its
                        // proof. A step is listed by its id: the run screen shows it in the trace.
                        let evidence = row.evidence.clone().into_iter().map(|item| {
                            let run = item.get("run_id").and_then(Value::as_str).map(str::to_owned);
                            let step = item.get("step_id").and_then(Value::as_str).map(str::to_owned);
                            view! {
                                {run.map(|id| view! {
                                    <a class="mono" href=format!("/runs/{id}")>
                                        {format!("run {}", short_id(Some(&id)))}
                                    </a>
                                })}
                                {step.map(|id| view! {
                                    <span class="mono">"step " {short_id(Some(&id))}</span>
                                })}
                                {(item.get("run_id").is_none() && item.get("step_id").is_none())
                                    .then(|| view! { <span class="muted">"unnamed evidence"</span> })}
                            }
                        }).collect_view();
                        view! {
                            <tr data-testid="work-package-dod-row">
                                <td class="mono">{row.scenario.clone()}</td>
                                <td>
                                    <span class=if verified { "pill ok" } else { "pill bad" }>
                                        {if verified { "verified" } else { "unverified" }}
                                    </span>
                                </td>
                                <td>{evidence}</td>
                            </tr>
                        }
                    }).collect_view();
                    let waiver = spec.evidence_waiver.clone();
                    let feature = spec.spec.feature.clone();
                    view! {
                        <h3>"User story"</h3>
                        <p class="card-description">{story}</p>
                        <h3>"Acceptance scenarios"</h3>
                        <div data-testid="work-package-scenarios">{scenarios}</div>
                        <h3>"Definition of ready — INVEST"</h3>
                        <table class="table" data-testid="work-package-invest">
                            <thead><tr><th>"Criterion"</th><th>"Met"</th><th>"Evidence"</th></tr></thead>
                            <tbody>{invest}</tbody>
                        </table>
                        <h3>"Definition of done"</h3>
                        <table class="table" data-testid="work-package-dod">
                            <thead><tr><th>"Scenario"</th><th>"Verified"</th><th>"Evidence"</th></tr></thead>
                            <tbody>{dod}</tbody>
                        </table>
                        {waiver.map(|reason| view! {
                            <p class="muted">"The done gate recorded a waiver: " {reason}</p>
                        })}
                        <details>
                            <summary>"The Gherkin feature"</summary>
                            <pre class="mono">{feature}</pre>
                        </details>
                    }.into_any()
                }
            };
            let empty = spec.is_none() && matches!(value, Some(None));
            view! {
                <section class="panel" data-testid="work-package-spec">
                    <div class="panel-head">
                        <h2>"Work package — the §5.8 spec"</h2>
                        {has_put.then(|| view! {
                            <button class="btn small" on:click=move |_| open.run(())>
                                {if empty { "Author spec" } else { "Edit spec" }}
                            </button>
                        })}
                    </div>
                    {body}
                    {move || notice.get().map(|text| view! {
                        <p class="notice" role="alert">{text}</p>
                    })}
                    {move || editor_seed.get().map(|seed| {
                        let (persona, action, benefit, feature, criteria) = match seed {
                            Some(spec) => (
                                spec.spec.story_persona.clone(),
                                spec.spec.story_action.clone(),
                                spec.spec.story_benefit.clone(),
                                spec.spec.feature.clone(),
                                criteria_from(&spec.spec.dor),
                            ),
                            None => (
                                String::new(),
                                String::new(),
                                String::new(),
                                String::new(),
                                blank_criteria(),
                            ),
                        };
                        view! {
                            <SpecEditor
                                initial_persona=persona
                                initial_action=action
                                initial_benefit=benefit
                                initial_feature=feature
                                initial_criteria=criteria
                                on_save=save
                                on_cancel=close
                            />
                        }
                    })}
                </section>
            }.into_any()
        }}
    }
}
