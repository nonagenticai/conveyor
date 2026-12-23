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

use std::collections::{HashMap, HashSet};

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

/// One editor row; the panel's draft owns the live `met`/`evidence` values.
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

/// The editor's live draft. It lives on the panel, not inside the editor, so a panel refetch
/// that rebuilds the view re-mounts the editor against the draft — never the stale stored spec.
#[derive(Clone, Debug)]
struct SpecDraft {
    persona: String,
    action: String,
    benefit: String,
    feature: String,
    criteria: Vec<CriterionSeed>,
}

/// Seed a draft: the stored spec's fields, or the blank authoring form when no spec exists.
fn draft_from(spec: Option<&WorkPackageSpecOut>) -> SpecDraft {
    match spec {
        Some(spec) => SpecDraft {
            persona: spec.spec.story_persona.clone(),
            action: spec.spec.story_action.clone(),
            benefit: spec.spec.story_benefit.clone(),
            feature: spec.spec.feature.clone(),
            criteria: criteria_from(&spec.spec.dor),
        },
        None => SpecDraft {
            persona: String::new(),
            action: String::new(),
            benefit: String::new(),
            feature: String::new(),
            criteria: blank_criteria(),
        },
    }
}

/// The write form. Its fields read and write the panel's draft, so a re-mount reseeds them from
/// the draft and the typed values survive a panel refetch.
#[component]
fn SpecEditor(
    draft: RwSignal<SpecDraft>,
    on_save: Callback<SpecInput>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    // One row per criterion, built once; each row's inputs read and write the shared draft.
    let rows = draft
        .get_untracked()
        .criteria
        .into_iter()
        .enumerate()
        .map(|(index, seed)| {
            let key = seed.key;
            let label = seed.label;
            view! {
                <tr>
                    <td class="mono">{key}</td>
                    <td>
                        <label class="filter">
                            <input
                                type="checkbox"
                                prop:checked=move || draft.get().criteria[index].met
                                on:change=move |event| draft.update(|state| {
                                    state.criteria[index].met = event_target_checked(&event);
                                })
                            />
                            <span>{format!("{label} met")}</span>
                        </label>
                    </td>
                    <td>
                        <label class="filter">
                            <span>{format!("{label} evidence")}</span>
                            <input
                                type="text"
                                prop:value=move || draft.get().criteria[index].evidence.clone()
                                on:input=move |event| draft.update(|state| {
                                    state.criteria[index].evidence = event_target_value(&event);
                                })
                            />
                        </label>
                    </td>
                </tr>
            }
        })
        .collect_view();

    let save = move |_| {
        let draft = draft.get();
        let mut dor = serde_json::Map::new();
        for seed in &draft.criteria {
            dor.insert(
                seed.key.to_owned(),
                json!({ "met": seed.met, "evidence": seed.evidence }),
            );
        }
        on_save.run((
            draft.persona,
            draft.action,
            draft.benefit,
            draft.feature,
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
                    prop:value=move || draft.get().persona
                    on:input=move |event| draft.update(|state| {
                        state.persona = event_target_value(&event);
                    })
                />
            </label>
            <label class="filter">
                <span>"Capability"</span>
                <input
                    type="text"
                    prop:value=move || draft.get().action
                    on:input=move |event| draft.update(|state| {
                        state.action = event_target_value(&event);
                    })
                />
            </label>
            <label class="filter">
                <span>"Benefit"</span>
                <input
                    type="text"
                    prop:value=move || draft.get().benefit
                    on:input=move |event| draft.update(|state| {
                        state.benefit = event_target_value(&event);
                    })
                />
            </label>
            <label class="filter">
                <span>"Feature (Gherkin)"</span>
                <textarea
                    rows="12"
                    prop:value=move || draft.get().feature
                    on:input=move |event| draft.update(|state| {
                        state.feature = event_target_value(&event);
                    })
                ></textarea>
            </label>
            <table class="table">
                <thead><tr><th>"Criterion"</th><th>"Met"</th><th>"Evidence"</th></tr></thead>
                <tbody>{rows}</tbody>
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
    // The L4 board host names the project and the card's meta, so the panel can render the
    // card's architecture artefacts from `architecture.artifacts_*` (SPEC_V2 §10.5.9).
    #[prop(optional)] project_id: Option<String>,
    #[prop(optional)] card_meta: Option<Value>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let has_put = ctx.has_action("cards.spec_put");
    // The package's artefact key (the materialised rework package writes `meta.artefact`).
    let artefact_key = card_meta
        .as_ref()
        .and_then(|meta| meta.get("artefact"))
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    let artefacts_project = project_id.clone();

    // Outer `None` = not read yet; inner `None` = the card has no spec.
    let loaded = RwSignal::new(initial.map(Some));
    let error = RwSignal::new(None::<ApiError>);
    let notice = RwSignal::new(None::<String>);
    // Whether the editor is open; `draft` below carries its contents.
    let editor_open = RwSignal::new(false);
    // The editor's live draft, held here so a refetch-driven re-render reseeds the form from
    // the draft rather than from the stored spec the user is editing.
    let draft = RwSignal::new(draft_from(None));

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
        let spec = loaded.get().flatten();
        draft.set(draft_from(spec.as_ref()));
        editor_open.set(true);
        notice.set(None);
    });
    let close = Callback::new(move |_| editor_open.set(false));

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
                                editor_open.set(false);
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
                    {artefacts_project.clone().map(|pid| view! {
                        <WorkPackageArtefacts project_id=pid artefact_key=artefact_key.clone()/>
                    })}
                    {move || notice.get().map(|text| view! {
                        <p class="notice" role="alert">{text}</p>
                    })}
                    {move || editor_open.get().then(|| view! {
                        <SpecEditor draft=draft on_save=save on_cancel=close/>
                    })}
                </section>
            }.into_any()
        }}
    }
}

// ── the work package's architecture artefacts (SPEC_V2 §10.5.9) ─────────────────────────────

fn str_field<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// Fold a key or display name for matching: lower-case, non-alphanumerics collapsed to `_`,
/// the same fold the design reference applies to a rework package's `artefact` key.
fn fold_key(value: &str) -> String {
    let mut out = String::new();
    let mut separator = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            if separator && !out.is_empty() {
                out.push('_');
            }
            separator = false;
            out.push(ch.to_ascii_lowercase());
        } else {
            separator = true;
        }
    }
    out
}

/// The recorded notation, else the notation the viewpoint names, else "notation not recorded".
/// A `diagram_kind` alone never invents a notation.
fn notation_of(meta: &Value) -> (String, bool) {
    if let Some(explicit) = meta
        .get("notation")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return (explicit.to_owned(), true);
    }
    if let Some(viewpoint) = meta
        .get("viewpoint")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let lower = viewpoint.to_ascii_lowercase();
        for prefix in ["archimate", "uml", "bpmn"] {
            if lower.starts_with(prefix) {
                let display = match prefix {
                    "archimate" => "ArchiMate",
                    "uml" => "UML",
                    _ => "BPMN",
                };
                let mut out = display.to_owned();
                let rest = viewpoint[prefix.len()..].trim_start();
                let number: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.')
                    .collect();
                if !number.is_empty() {
                    out.push(' ');
                    out.push_str(&number);
                }
                return (out, true);
            }
        }
    }
    ("notation not recorded".to_owned(), false)
}

/// An entry's description: `axis_b` when recorded, else the sentence carried under a value's
/// named key, else its compact JSON — never invented.
fn entry_description(entry: &Value) -> String {
    let axis_b = str_field(entry, "axis_b").trim();
    if !axis_b.is_empty() {
        return axis_b.to_owned();
    }
    match entry.get("value").cloned().unwrap_or(Value::Null) {
        Value::String(text) => text,
        Value::Number(number) => number.to_string(),
        Value::Null => String::new(),
        other => {
            for key in [
                "note",
                "statement",
                "decision",
                "evidence",
                "description",
                "source",
            ] {
                if let Some(text) = other
                    .get(key)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                {
                    return text.to_owned();
                }
            }
            other.to_string()
        }
    }
}

#[derive(Clone, Debug, Default)]
struct ArtefactData {
    standard: Vec<Value>,
    artefacts: Vec<Value>,
    entries: HashMap<String, Vec<Value>>,
}

async fn load_artefacts(ctx: AppCtx, project_id: &str) -> Result<ArtefactData, ApiError> {
    let client = ctx.client();
    let mut standard = Vec::new();
    if ctx.has_action("architecture.profile_get") {
        let invocation = client
            .invoke(
                "architecture.profile_get",
                json!({}),
                InvokeOptions::default(),
            )
            .await?;
        standard = invocation
            .output
            .get("standard")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
    }
    let mut artefacts = Vec::new();
    if ctx.has_action("architecture.artifacts_list") {
        let invocation = client
            .invoke(
                "architecture.artifacts_list",
                json!({}),
                InvokeOptions::default(),
            )
            .await?;
        artefacts = invocation
            .output
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
    }
    let mut entries: HashMap<String, Vec<Value>> = HashMap::new();
    if ctx.has_action("architecture.artifacts_entries") {
        for art in &artefacts {
            if str_field(art, "artifact_kind") != "diagram" {
                continue;
            }
            if str_field(art, "project_id") != project_id {
                continue;
            }
            let id = str_field(art, "id");
            if id.is_empty() {
                continue;
            }
            if let Ok(invocation) = client
                .invoke(
                    "architecture.artifacts_entries",
                    json!({ "id": id }),
                    InvokeOptions::default(),
                )
                .await
            {
                let rows = invocation
                    .output
                    .get("items")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                entries.insert(id.to_owned(), rows);
            }
        }
    }
    Ok(ArtefactData {
        standard,
        artefacts,
        entries,
    })
}

/// The work package's architecture artefacts by type: the package's standard diagram type card
/// (or the honest "not a diagram type" line), the project's diagram artefacts drawn from their
/// own entries with a caption, and the Artefact repository view (standard diagram-type counts
/// including untyped, and the three notations). Reads `architecture.artifacts_*`; no fixture.
#[component]
fn WorkPackageArtefacts(project_id: String, artefact_key: String) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let repo_open = RwSignal::new(false);
    let project_for_load = project_id.clone();
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let project_id = project_for_load.clone();
        async move { load_artefacts(ctx, &project_id).await }
    });
    let retry = Callback::new(move |_| data.refetch());

    view! {
        <section class="panel" data-testid="work-package-artefacts">
            <div class="panel-head">
                <h2>"Architecture artefacts"</h2>
                <button
                    type="button"
                    class="btn small"
                    data-testid="wp-artefact-repository-toggle"
                    on:click=move |_| repo_open.update(|open| *open = !*open)
                >
                    {move || if repo_open.get() { "Hide artefact repository" } else { "Artefact repository" }}
                </button>
            </div>
            {move || match data.get() {
                None => view! { <p class="muted">"Reading architecture artefacts…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(data)) => {
                    let standard = data.standard.clone();
                    let entries = data.entries.clone();
                    let package_key = artefact_key.trim().to_owned();
                    let folded = fold_key(&package_key);
                    let package_row = standard
                        .iter()
                        .find(|row| {
                            let key = str_field(row, "key");
                            let name = str_field(row, "name");
                            !key.is_empty()
                                && (fold_key(key) == folded || fold_key(name) == folded)
                        })
                        .cloned();
                    let package_view = if package_key.is_empty() {
                        view! {
                            <p class="muted" data-testid="diagram-package-none">
                                "This work package names no package artefact key."
                            </p>
                        }
                        .into_any()
                    } else if let Some(row) = package_row {
                        if str_field(&row, "artifact_kind") == "diagram" {
                            view! {
                                <div
                                    class="diagram-package-card"
                                    data-testid="diagram-package-card"
                                    data-type=str_field(&row, "key").to_owned()
                                >
                                    <span class="rail-label">"Diagram artefact"</span>
                                    <article class="diagram-type-card">
                                        <h4>{str_field(&row, "name").to_owned()}</h4>
                                        <p class="mono">{str_field(&row, "key").to_owned()}</p>
                                        <p class="muted">
                                            {format!(
                                                "phase {} · plateau {}",
                                                str_field(&row, "phase_code"),
                                                str_field(&row, "plateau"),
                                            )}
                                        </p>
                                    </article>
                                </div>
                            }
                            .into_any()
                        } else {
                            let kind = str_field(&row, "artifact_kind").to_owned();
                            view! {
                                <p class="diagram-package-none muted" data-testid="diagram-package-none">
                                    "This package's artefact "
                                    <span class="mono">{package_key.clone()}</span>
                                    {format!(
                                        " is not a standard diagram type ({kind}); it produces no diagram artefact."
                                    )}
                                </p>
                            }
                            .into_any()
                        }
                    } else {
                        view! {
                            <p class="diagram-package-none muted" data-testid="diagram-package-none">
                                "This package's artefact "
                                <span class="mono">{package_key.clone()}</span>
                                " is not a standard diagram type; it produces no diagram artefact."
                            </p>
                        }
                        .into_any()
                    };

                    let project_diagrams: Vec<Value> = data
                        .artefacts
                        .iter()
                        .filter(|art| {
                            str_field(art, "artifact_kind") == "diagram"
                                && str_field(art, "project_id") == project_id.as_str()
                        })
                        .cloned()
                        .collect();
                    let project_view = if project_diagrams.is_empty() {
                        view! {
                            <p class="muted" data-testid="diagram-artefacts-empty">
                                "No diagram artefact is recorded for this project."
                            </p>
                        }
                        .into_any()
                    } else {
                        view! {
                            <div data-testid="diagram-artefacts">
                                {project_diagrams.into_iter().map(|art| {
                                    let id = str_field(&art, "id").to_owned();
                                    let title = str_field(&art, "title").to_owned();
                                    let type_name = art
                                        .get("artifact_type_id")
                                        .and_then(Value::as_str)
                                        .and_then(|tid| {
                                            standard.iter().find(|row| {
                                                row.get("id").and_then(Value::as_str) == Some(tid)
                                            })
                                        })
                                        .map(|row| str_field(row, "name").to_owned())
                                        .filter(|name| !name.is_empty())
                                        .unwrap_or_else(|| "untyped (no standard row)".to_owned());
                                    let meta = art.get("meta").cloned().unwrap_or(Value::Null);
                                    let (notation, notation_recorded) = notation_of(&meta);
                                    let viewpoint = meta
                                        .get("viewpoint")
                                        .and_then(Value::as_str)
                                        .map(str::trim)
                                        .unwrap_or_default()
                                        .to_owned();
                                    let diagram_kind = meta
                                        .get("diagram_kind")
                                        .and_then(Value::as_str)
                                        .map(str::trim)
                                        .unwrap_or_default()
                                        .to_owned();
                                    let document = art
                                        .get("document_id")
                                        .and_then(Value::as_str)
                                        .map(|value| format!("document {}", short_id(Some(value))))
                                        .unwrap_or_else(|| "no document linked".to_owned());
                                    let mut parts = vec![
                                        format!("Type {type_name}"),
                                        format!("phase {}", str_field(&art, "phase_code")),
                                        format!("plateau {}", str_field(&art, "plateau")),
                                        format!("notation {notation}"),
                                    ];
                                    if !viewpoint.is_empty() {
                                        parts.push(format!("viewpoint {viewpoint}"));
                                    }
                                    if !diagram_kind.is_empty() {
                                        parts.push(format!("diagram kind {diagram_kind}"));
                                    }
                                    parts.push(document);
                                    let caption = parts.join(" · ");
                                    let rows = entries.get(&id).cloned().unwrap_or_default();
                                    let drawing = if rows.is_empty() {
                                        view! {
                                            <p class="muted" data-testid="diagram-no-entries">
                                                "This diagram records no entries, so there is nothing to draw; its row and metadata remain below."
                                            </p>
                                        }
                                        .into_any()
                                    } else {
                                        view! {
                                            <div
                                                class="diagram-view"
                                                data-testid="diagram-drawing"
                                                role="img"
                                                aria-label=title.clone()
                                            >
                                                {rows.into_iter().map(|entry| {
                                                    let element = str_field(&entry, "axis_a").trim().to_owned();
                                                    let description = entry_description(&entry);
                                                    view! {
                                                        <div class="diagram-row">
                                                            <span class="diagram-node">{element}</span>
                                                            <span class="diagram-edge">"→"</span>
                                                            <span class="diagram-node detail">{description}</span>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }
                                        .into_any()
                                    };
                                    view! {
                                        <article
                                            class="diagram-artefact"
                                            data-testid="diagram-artefact"
                                            data-artifact-id=id.clone()
                                            data-artifact-type=type_name.clone()
                                            data-notation-recorded=notation_recorded.to_string()
                                        >
                                            <h4>{title.clone()}</h4>
                                            {drawing}
                                            <p class="muted diagram-caption" data-testid="diagram-caption">
                                                {caption}
                                            </p>
                                        </article>
                                    }
                                }).collect_view()}
                            </div>
                        }
                        .into_any()
                    };

                    // The Artefact repository view counts the standard's diagram types over the
                    // tenant's diagram artefacts, with the untyped count and the three notations.
                    let standard_ids: HashSet<String> = standard
                        .iter()
                        .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
                        .collect();
                    let diagrams: Vec<&Value> = data
                        .artefacts
                        .iter()
                        .filter(|art| str_field(art, "artifact_kind") == "diagram")
                        .collect();
                    let diagram_count = diagrams.len();
                    let untyped_count = diagrams
                        .iter()
                        .filter(|art| match art.get("artifact_type_id").and_then(Value::as_str) {
                            Some(tid) => !standard_ids.contains(tid),
                            None => true,
                        })
                        .count() as i64;
                    let diagram_types: Vec<Value> = standard
                        .iter()
                        .filter(|row| str_field(row, "artifact_kind") == "diagram")
                        .cloned()
                        .collect();
                    let type_counts: Vec<(String, String, String, String, i64)> = diagram_types
                        .iter()
                        .map(|row| {
                            let id = str_field(row, "id").to_owned();
                            let count = diagrams
                                .iter()
                                .filter(|art| {
                                    art.get("artifact_type_id").and_then(Value::as_str)
                                        == Some(id.as_str())
                                })
                                .count() as i64;
                            (
                                id,
                                str_field(row, "name").to_owned(),
                                str_field(row, "key").to_owned(),
                                format!(
                                    "phase {} · plateau {}",
                                    str_field(row, "phase_code"),
                                    str_field(row, "plateau"),
                                ),
                                count,
                            )
                        })
                        .collect();
                    let standard_present = !diagram_types.is_empty();
                    let repository_view = move || {
                        if !repo_open.get() {
                            return ().into_any();
                        }
                        let counts = type_counts.clone();
                        view! {
                            <section class="panel" data-testid="wp-artefact-repository">
                                <h3>"Artefact repository"</h3>
                                {if diagram_count == 0 {
                                    view! {
                                        <p class="muted" data-testid="artefact-repository-empty">
                                            "No diagram artefact exists in this tenant yet."
                                        </p>
                                    }
                                    .into_any()
                                } else {
                                    ().into_any()
                                }}
                                {if standard_present {
                                    view! {
                                        <div class="diagram-gallery" data-testid="diagram-type-gallery">
                                            {counts.into_iter().map(|(_id, name, type_key, meta, count)| {
                                                let type_attr = type_key.clone();
                                                let noun = if count == 1 { " artefact" } else { " artefacts" };
                                                view! {
                                                    <article
                                                        class="diagram-type-card"
                                                        data-testid="diagram-type-card"
                                                        data-type=type_attr
                                                    >
                                                        <h4>{name}</h4>
                                                        <p class="mono">{type_key}</p>
                                                        <p class="muted">{meta}</p>
                                                        <p>
                                                            <strong>{count.to_string()}</strong>
                                                            {noun}
                                                        </p>
                                                    </article>
                                                }
                                            }).collect_view()}
                                            <article
                                                class="diagram-type-card untyped"
                                                data-testid="diagram-type-untyped"
                                            >
                                                <h4>"Untyped"</h4>
                                                <p class="muted">"diagrams with no standard type"</p>
                                                <p>
                                                    <strong>{untyped_count.to_string()}</strong>
                                                    {if untyped_count == 1 { " artefact" } else { " artefacts" }}
                                                </p>
                                            </article>
                                        </div>
                                    }
                                    .into_any()
                                } else {
                                    view! {
                                        <p class="muted" data-testid="artefact-standard-empty">
                                            "No adopted artefact standard is recorded for this tenant."
                                        </p>
                                    }
                                    .into_any()
                                }}
                                <p class="rail-label">"Notations the skills model in"</p>
                                <ul class="diagram-legend" data-testid="diagram-legend">
                                    <li>
                                        <strong>"ArchiMate 3.2"</strong>
                                        <span class="muted">" — capability → outcome, one layer at a time"</span>
                                    </li>
                                    <li>
                                        <strong>"UML 2.5.1"</strong>
                                        <span class="muted">" — class, package, component, use case and sequence"</span>
                                    </li>
                                    <li>
                                        <strong>"BPMN 2.0"</strong>
                                        <span class="muted">" — start event → task → gateway → end event"</span>
                                    </li>
                                </ul>
                            </section>
                        }
                        .into_any()
                    };

                    view! {
                        <div>
                            <h3>"Package artefact type"</h3>
                            {package_view}
                            <h3>"Project diagram artefacts"</h3>
                            {project_view}
                            {repository_view}
                        </div>
                    }
                    .into_any()
                }
            }}
        </section>
    }
}
