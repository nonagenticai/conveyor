//! Improve — the kata, the coach's path and the lesson lifecycle (SPEC_V2 §10.5.4; T18-4, #565).
//!
//! conveyor#2728: the studio's five tabs — Kata queue, Six Gets, Coach, Lessons and Adoption.
//! The Six Gets render from the kata's recorded Gets and the kata lifecycle is exposed
//! (`kata.observe|analyse|hypothesise|propose|measure|standardise|sustain|stretch|adopt`), with
//! `coach.interrupt` on the Coach tab. The Adoption controls are gated by the manifest: the
//! button renders only when `kata.adopt` is in this role's manifest, and an adopt decision is
//! recorded through `kata.adopt`.
//!
//! Every write is an existing action: `kata.open|get|observe|analyse|hypothesise|propose|measure|
//! standardise|sustain|stretch|adopt`, `coach.interrupt|triage|remedy|escalate` and
//! `lessons.propose|review|promote`. The kata's unmeasurable refusal is the server's own
//! `422 kata_not_measurable`, shown with its sentence — the screen never pre-empts or rewrites it.
//!
//! conveyor#975: a kata opens only in tenant `kata` (the row and every Get live there), and the
//! open form names the tenant the kata coaches as a pinned reference. The panel says both; the
//! operator switches the active tenant in the top bar.
//!
//! Measured gaps, named: the coach queue (`coach.list`), the lessons (`lessons.list|get`) and
//! the kata's live topic are this unit's; before #1308 each panel took the id its action
//! operated on and said so. No row is fabricated to fill a table.

use leptos::prelude::*;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, InvokeOptions};
use crate::components::error_text;
use crate::components::{Empty, StatusPill, short_id};
use crate::screens::v2_data::read_all_rows;
use crate::state::AppCtx;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Kata,
    SixGets,
    Coach,
    Lessons,
    Adoption,
}

const TABS: [(Tab, &str); 5] = [
    (Tab::Kata, "Kata queue"),
    (Tab::SixGets, "Six Gets"),
    (Tab::Coach, "Coach"),
    (Tab::Lessons, "Lessons"),
    (Tab::Adoption, "Adoption"),
];

/// The six Gets in the procedure's order: (recorded key, display label, lifecycle action).
const SIX_GETS: [(&str, &str, &str); 6] = [
    ("observe", "Go to See", "kata.observe"),
    ("analyse", "Grasp the Situation", "kata.analyse"),
    ("solution", "Get to Solution", "kata.propose"),
    (
        "standardisation",
        "Get to Standardization",
        "kata.standardise",
    ),
    ("sustainability", "Get to Sustainability", "kata.sustain"),
    ("stretch", "Get to Stretch", "kata.stretch"),
];

/// The §6.2 flow inputs `coach.interrupt` accepts (a failed run carries its own shape).
const FLOW_TRIGGER_KINDS: [&str; 4] = ["wip_breach", "stale_lease", "gate_timeout", "board_event"];

/// The instrument kinds `kata.open` accepts (conveyor#1187); `eval` is the server default.
const INSTRUMENT_KINDS: [&str; 3] = ["eval", "benchmark", "contract"];

/// The six target surfaces `kata.open` accepts.
const SURFACES: [&str; 6] = [
    "procedure",
    "prompt",
    "knowledge",
    "tool",
    "job_config",
    "code",
];

/// The closed triage classes (`coach.triage`).
const TRIAGE_CLASSES: [&str; 5] = [
    "transient",
    "conveyor_defect",
    "job_defect",
    "project_decision",
    "external",
];

/// What a hypothesis on an eval version can pin, read from that version.
#[derive(Clone, Debug, Default)]
struct ExperimentChoices {
    /// The version's finished runs, as `(run id, label)`.
    baselines: Vec<(String, String)>,
    /// The quality metrics a grader scores, in the version's order.
    metrics: Vec<String>,
    /// The first `v<N>` after the eval's runs that no open kata has pinned.
    next_label: String,
}

#[derive(Clone, Copy)]
struct Form {
    kata_id: RwSignal<String>,
    job_binding_id: RwSignal<String>,
    signature: RwSignal<String>,
    title: RwSignal<String>,
    surface: RwSignal<String>,
    target_ref: RwSignal<String>,
    target_tenant: RwSignal<String>,
    instrument_kind: RwSignal<String>,
    instrument: RwSignal<String>,
    threshold: RwSignal<String>,
    noise_band: RwSignal<String>,
    suite_id: RwSignal<String>,
    instrument_version: RwSignal<String>,
    split_sha256: RwSignal<String>,
    prediction: RwSignal<String>,
    contract_tool_id: RwSignal<String>,
    threshold_text: RwSignal<String>,
    interruption_id: RwSignal<String>,
    triage_class: RwSignal<String>,
    confidence: RwSignal<String>,
    narrative: RwSignal<String>,
    remedy_class: RwSignal<String>,
    remedy_detail: RwSignal<String>,
    escalate_reason: RwSignal<String>,
    statement: RwSignal<String>,
    evidence: RwSignal<String>,
    lesson_id: RwSignal<String>,
    decision: RwSignal<String>,
    note: RwSignal<String>,
    // Six Gets lifecycle (conveyor#2728) and the adoption decision.
    observation: RwSignal<String>,
    problem_statement: RwSignal<String>,
    hypothesis_prediction: RwSignal<String>,
    hypothesis_instrument: RwSignal<String>,
    hypothesis_baseline: RwSignal<String>,
    candidate_variant: RwSignal<String>,
    hypothesis_metric: RwSignal<String>,
    choices: RwSignal<ExperimentChoices>,
    choices_error: RwSignal<Option<String>>,
    /// The kata and version `choices` were read for.
    choices_for: RwSignal<String>,
    /// The pin the measure fields were filled from.
    measure_for: RwSignal<String>,
    candidate_ref: RwSignal<String>,
    candidate_description: RwSignal<String>,
    candidate_run_id: RwSignal<String>,
    baseline_run_id: RwSignal<String>,
    metric_key: RwSignal<String>,
    standard_ref: RwSignal<String>,
    standard_description: RwSignal<String>,
    monitoring: RwSignal<String>,
    regression_guard: RwSignal<String>,
    stretch_targets: RwSignal<String>,
    adopt_note: RwSignal<String>,
    // coach.interrupt.
    coach_run_id: RwSignal<String>,
    coach_card_id: RwSignal<String>,
    coach_trigger_kind: RwSignal<String>,
    coach_signature: RwSignal<String>,
}

impl Form {
    fn new() -> Self {
        Self {
            kata_id: RwSignal::new(String::new()),
            job_binding_id: RwSignal::new(String::new()),
            signature: RwSignal::new(String::new()),
            title: RwSignal::new(String::new()),
            surface: RwSignal::new("procedure".to_owned()),
            target_ref: RwSignal::new(String::new()),
            target_tenant: RwSignal::new(String::new()),
            instrument_kind: RwSignal::new("eval".to_owned()),
            instrument: RwSignal::new(String::new()),
            threshold: RwSignal::new(String::new()),
            noise_band: RwSignal::new(String::new()),
            suite_id: RwSignal::new(String::new()),
            instrument_version: RwSignal::new(String::new()),
            split_sha256: RwSignal::new(String::new()),
            prediction: RwSignal::new("{}".to_owned()),
            contract_tool_id: RwSignal::new(String::new()),
            threshold_text: RwSignal::new(String::new()),
            interruption_id: RwSignal::new(String::new()),
            triage_class: RwSignal::new("transient".to_owned()),
            confidence: RwSignal::new("0.8".to_owned()),
            narrative: RwSignal::new(String::new()),
            remedy_class: RwSignal::new(String::new()),
            remedy_detail: RwSignal::new("{}".to_owned()),
            escalate_reason: RwSignal::new(String::new()),
            statement: RwSignal::new(String::new()),
            evidence: RwSignal::new(String::new()),
            lesson_id: RwSignal::new(String::new()),
            decision: RwSignal::new("approve".to_owned()),
            note: RwSignal::new(String::new()),
            observation: RwSignal::new(String::new()),
            problem_statement: RwSignal::new(String::new()),
            hypothesis_prediction: RwSignal::new(String::new()),
            hypothesis_instrument: RwSignal::new(String::new()),
            hypothesis_baseline: RwSignal::new(String::new()),
            candidate_variant: RwSignal::new(String::new()),
            hypothesis_metric: RwSignal::new(String::new()),
            choices: RwSignal::new(ExperimentChoices::default()),
            choices_error: RwSignal::new(None),
            choices_for: RwSignal::new(String::new()),
            measure_for: RwSignal::new(String::new()),
            candidate_ref: RwSignal::new(String::new()),
            candidate_description: RwSignal::new(String::new()),
            candidate_run_id: RwSignal::new(String::new()),
            baseline_run_id: RwSignal::new(String::new()),
            metric_key: RwSignal::new(String::new()),
            standard_ref: RwSignal::new(String::new()),
            standard_description: RwSignal::new(String::new()),
            monitoring: RwSignal::new(String::new()),
            regression_guard: RwSignal::new(String::new()),
            stretch_targets: RwSignal::new(String::new()),
            adopt_note: RwSignal::new(String::new()),
            coach_run_id: RwSignal::new(String::new()),
            coach_card_id: RwSignal::new(String::new()),
            coach_trigger_kind: RwSignal::new("wip_breach".to_owned()),
            coach_signature: RwSignal::new(String::new()),
        }
    }
}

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

/// Set an optional string field; an empty value is omitted so the server names what is missing.
fn insert_optional(payload: &mut Value, key: &str, raw: String) {
    let raw = raw.trim().to_owned();
    if !raw.is_empty() {
        payload[key] = Value::String(raw);
    }
}

/// Parse the numeric threshold; empty is "not given", and a non-number is refused locally.
fn numeric_threshold(raw: &str) -> Result<Option<f64>, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(None);
    }
    raw.parse::<f64>()
        .map(Some)
        .map_err(|_| "The threshold is not a number".to_owned())
}

/// Parse the noise band by the server's rule, which JSON cannot carry for a non-number. An empty
/// field is left out, and the server names it with every other missing piece.
fn noise_band(raw: &str) -> Result<Option<f64>, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(None);
    }
    raw.parse::<f64>()
        .ok()
        .filter(|band| band.is_finite() && *band >= 0.0)
        .map(Some)
        .ok_or_else(|| "The noise band must be a finite number >= 0".to_owned())
}

fn text(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| "—".to_owned())
}

fn kata_id(row: &Value) -> String {
    row.get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

fn selected_kata_id(kata: RwSignal<Option<Value>>) -> String {
    kata.get()
        .as_ref()
        .and_then(|row| row.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

/// The kata the Six Gets and Adoption tabs act on: an explicitly selected one, or the first
/// row `kata.list` returned. The Kata queue keeps `kata` empty until the operator opens or
/// reads one, so a refused open never leaves a `kata-view` behind.
fn effective_kata_id(kata: RwSignal<Option<Value>>, katas: RwSignal<Vec<Value>>) -> String {
    let explicit = selected_kata_id(kata);
    if !explicit.is_empty() {
        return explicit;
    }
    katas.get().first().map(kata_id).unwrap_or_default()
}

fn effective_kata(kata: RwSignal<Option<Value>>, katas: RwSignal<Vec<Value>>) -> Option<Value> {
    kata.get().or_else(|| katas.get().into_iter().next())
}

/// Write a kata view back to the tab's selected kata and its list row (inserting when the
/// list has not seen it yet). Every kata write returns the whole `KataView`.
fn apply_kata(katas: RwSignal<Vec<Value>>, kata: RwSignal<Option<Value>>, output: Value) {
    let id = output.get("id").and_then(Value::as_str).map(str::to_owned);
    if let Some(id) = id {
        katas.update(|rows| {
            if let Some(slot) = rows
                .iter_mut()
                .find(|row| row.get("id").and_then(Value::as_str) == Some(id.as_str()))
            {
                *slot = output.clone();
            } else {
                rows.insert(0, output.clone());
            }
        });
    }
    kata.set(Some(output));
}

/// One recorded Get by its wire key.
fn get_record(kata: &Value, key: &str) -> Option<Value> {
    kata.get("gets").and_then(Value::as_array).and_then(|gets| {
        gets.iter()
            .find(|row| row.get("get").and_then(Value::as_str) == Some(key))
            .cloned()
    })
}

/// A field of the experiment the kata's hypothesis pinned; empty when it pinned none.
fn pinned(kata: &Value, key: &str) -> String {
    get_record(kata, "hypothesis")
        .as_ref()
        .and_then(|get| get.pointer("/content/experiment")?.get(key)?.as_str())
        .unwrap_or_default()
        .to_owned()
}

/// The eval version a hypothesis still to be recorded on this kata will pin.
fn version_to_pin(kata: &Value, typed: &str) -> Option<String> {
    if !matches!(
        text(kata, "status").as_str(),
        "open" | "observed" | "analysed"
    ) || is_benchmark(kata)
    {
        return None;
    }
    kata.get("instrument_version_id")
        .and_then(Value::as_str)
        .or_else(|| Some(typed.trim()).filter(|typed| typed.len() == 36))
        .map(str::to_owned)
}

fn is_benchmark(kata: &Value) -> bool {
    kata.get("instrument_kind").and_then(Value::as_str) == Some("benchmark")
}

async fn read_experiment_choices(
    ctx: AppCtx,
    version_id: &str,
) -> Result<ExperimentChoices, String> {
    let client = ctx.client();
    let refused =
        |action: &str, error: ApiError| format!("{action} refused: {}", error_text(&error));
    let version = client
        .invoke(
            "eval_versions.get",
            json!({ "id": version_id }),
            InvokeOptions::default(),
        )
        .await
        .map_err(|error| refused("eval_versions.get", error))?
        .output;
    let on_eval = json!({ "eval_id": text(&version, "eval_id") });
    let versions = read_all_rows(&client, "eval_versions.list", on_eval.clone())
        .await
        .map_err(|error| refused("eval_versions.list", error))?;
    let runs = read_all_rows(&client, "eval_runs.list", on_eval)
        .await
        .map_err(|error| refused("eval_runs.list", error))?;
    let katas = client
        .invoke("kata.list", json!({}), InvokeOptions::default())
        .await
        .map_err(|error| refused("kata.list", error))?
        .output;

    let version_ids: Vec<String> = versions.iter().map(|row| text(row, "id")).collect();
    let taken: Vec<String> = katas
        .as_array()
        .into_iter()
        .flatten()
        .filter(|kata| {
            matches!(text(kata, "status").as_str(), "hypothesised" | "proposed")
                && version_ids.contains(&text(kata, "instrument_version_id"))
        })
        .map(|kata| pinned(kata, "candidate_variant"))
        .collect();
    let mut next = runs
        .iter()
        .filter_map(|run| text(run, "variant").strip_prefix('v')?.parse::<u32>().ok())
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    while taken.contains(&format!("v{next}")) {
        next += 1;
    }
    Ok(ExperimentChoices {
        baselines: runs
            .iter()
            .filter(|run| {
                text(run, "status") == "complete" && text(run, "version_id") == text(&version, "id")
            })
            .map(|run| (text(run, "id"), text(run, "variant")))
            .collect(),
        metrics: version
            .get("metrics")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|metric| {
                text(metric, "role") == "quality"
                    && !matches!(text(metric, "grader_kind").as_str(), "human" | "none")
            })
            .map(|metric| text(metric, "key"))
            .collect(),
        next_label: format!("v{next}"),
    })
}

/// A Get's recorded content as readable text (its fields, not raw JSON).
fn get_content_text(record: &Value) -> String {
    let Some(content) = record.get("content") else {
        return "—".to_owned();
    };
    match content {
        Value::Object(map) => map
            .iter()
            .map(|(key, value)| match value {
                Value::String(text) => format!("{key}: {text}"),
                other => format!("{key}: {other}"),
            })
            .collect::<Vec<_>>()
            .join(" · "),
        Value::Null => "—".to_owned(),
        other => other.to_string(),
    }
}

fn measurement_summary(measurement: &Value) -> String {
    if measurement.is_null() {
        return "—".to_owned();
    }
    let verdict = text(measurement, "verdict");
    let delta = measurement
        .get("delta")
        .and_then(Value::as_f64)
        .map(|value| format!("{value:+.3}"))
        .unwrap_or_else(|| "—".to_owned());
    format!("{verdict} · Δ {delta}")
}

/// What was tried on the eval beside the two measured runs; `None` when nothing else was.
fn earlier_attempts(measurement: &Value) -> Option<String> {
    let attempts = measurement
        .get("earlier_attempts")
        .filter(|attempts| !attempts.is_null())?;
    let names = |list: &str, name: fn(&Value) -> String| {
        attempts
            .get(list)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(name)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let tried: Vec<String> = [
        (
            "katas with this signature closed without a measurement",
            names("unmeasured_katas", |kata| {
                short_id(Some(&text(kata, "kata_id")))
            }),
        ),
        (
            "other finished baseline runs",
            names("other_baselines", |run| text(run, "variant")),
        ),
        (
            "runs under other labels",
            names("other_candidates", |run| text(run, "variant")),
        ),
    ]
    .into_iter()
    .filter(|(_, names)| !names.is_empty())
    .map(|(what, names)| format!("{what}: {names}"))
    .collect();
    (!tried.is_empty()).then(|| format!("Also tried: {}", tried.join("; ")))
}

fn adoption_gate(adoption: &Value, revert: &Value) -> String {
    if let Some(reason) = revert.get("reason").and_then(Value::as_str) {
        return format!("Reverted: {reason}");
    }
    if !adoption.is_null() {
        let by = text(adoption, "adopted_by");
        let note = text(adoption, "note");
        return format!("Adopted by {by}: {note}");
    }
    "Human gate pending".to_owned()
}

/// One mutation: run it, show its outcome, and hand the output back for rendering.
fn run_action(
    ctx: AppCtx,
    action: &'static str,
    input: Value,
    notice: RwSignal<Option<String>>,
    on_ok: impl FnOnce(Value) + 'static,
    done_message: &'static str,
) {
    leptos::task::spawn_local(async move {
        match ctx.invoke(action, input, InvokeOptions::default()).await {
            Ok(invocation) => {
                notice.set(Some(done_message.to_owned()));
                on_ok(invocation.output);
            }
            Err(error) => notice.set(Some(format!("{action} refused: {}", error_text(&error)))),
        }
    });
}

#[component]
pub fn Improve() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let tab = RwSignal::new(Tab::Kata);
    let notice = RwSignal::new(Option::<String>::None);
    let kata = RwSignal::new(Option::<Value>::None);
    let katas = RwSignal::new(Vec::<Value>::new());
    let kata_list_error = RwSignal::new(Option::<String>::None);
    let lesson = RwSignal::new(Option::<Value>::None);
    let interruption = RwSignal::new(Option::<Value>::None);
    let form = Form::new();

    // conveyor#2728: the Six Gets and Adoption tabs read the tenant's katas through `kata.list`.
    // The effect subscribes to the active tenant and the manifest so switching either reloads
    // the list; an absent kata.list leaves each tab to read the kata its own write returned.
    Effect::new(move |_| {
        let _tenant = ctx.tenant.get();
        if !ctx.has_action("kata.list") {
            return;
        }
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("kata.list", json!({}), InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    let items = match invocation.output {
                        Value::Array(items) => items,
                        other => other
                            .get("items")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default(),
                    };
                    katas.set(items);
                    kata_list_error.set(None);
                }
                Err(error) => {
                    kata_list_error.set(Some(format!("kata.list refused: {}", error_text(&error))))
                }
            }
        });
    });

    view! {
        <section class="screen" aria-labelledby="improve-title">
            {move || {
                view! {
                    <header class="screen-head">
                        <div>
                            <h1 id="improve-title">"Improve"</h1>
                            <p class="muted">
                                "the coach's interruption path, the kata that measures a systemic finding, the six Gets it records, its human adoption and the lesson that carries it. A kata opens only with a named instrument and a success threshold; the server's refusal is shown with its own sentence."
                            </p>
                        </div>
                    </header>
                    {move || notice.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="improve-notice">{message}</p>
                    })}
                    <div class="filterbar" role="tablist">
                        {TABS.into_iter().map(|(entry, label)| view! {
                            <button
                                class="btn small"
                                class:primary=move || tab.get() == entry
                                role="tab"
                                aria-selected=move || (tab.get() == entry).to_string()
                                on:click=move |_| tab.set(entry)
                            >
                                {label}
                            </button>
                        }).collect_view()}
                    </div>
                    {move || match tab.get() {
                        Tab::Kata => kata_panel(form, ctx, notice, kata, katas),
                        Tab::SixGets => six_gets_panel(
                            form,
                            ctx,
                            notice,
                            kata,
                            katas,
                            kata_list_error,
                        ),
                        Tab::Coach => coach_panel(form, ctx, notice, interruption),
                        Tab::Lessons => lessons_panel(form, ctx, notice, lesson),
                        Tab::Adoption => adoption_panel(
                            form,
                            ctx,
                            notice,
                            kata,
                            katas,
                            kata_list_error,
                        ),
                    }}
                }
                .into_any()
            }}
        </section>
    }
}

fn kata_panel(
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    kata: RwSignal<Option<Value>>,
    katas: RwSignal<Vec<Value>>,
) -> AnyView {
    // #1308 (U10): the kata's own topic keeps the panel live. A frame refetches the row it
    // names; the effect re-subscribes only when the looked-up kata changes, and cleanup aborts.
    //
    // `subscribed_id` is read UNTRACKED: it is bookkeeping, not a dependency. A tracked read
    // made this effect its own trigger — the empty branch's `set("")` notifies unconditionally
    // (reactive_graph 0.3 `Set::set` has no equality check), so the effect re-ran forever and
    // starved the main thread, freezing every /improve test (#1311's web-gate red).
    let subscription = RwSignal::new(Option::<crate::sse::Subscription>::None);
    let subscribed_id = RwSignal::new(String::new());
    Effect::new(move |_| {
        let current = kata
            .get()
            .as_ref()
            .and_then(|row| row.get("id"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let previous = subscribed_id.get_untracked();
        if current.as_deref() == Some(previous.as_str()) {
            return;
        }
        subscription.update(|slot| {
            if let Some(old) = slot.take() {
                old.abort();
            }
        });
        let Some(id) = current else {
            if !previous.is_empty() {
                subscribed_id.set(String::new());
            }
            return;
        };
        subscribed_id.set(id.clone());
        let target = kata;
        let sse_ctx = ctx;
        match crate::sse::subscribe(ctx.client(), format!("kata:{id}"), None, move |frame| {
            let Ok(frame) = frame else { return };
            if frame.event != "resync" && !frame.event.starts_with("kata.") {
                return;
            }
            let ctx = sse_ctx;
            let topic_id = id.clone();
            leptos::task::spawn_local(async move {
                if let Ok(invocation) = ctx
                    .invoke(
                        "kata.get",
                        json!({ "id": topic_id }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    target.set(Some(invocation.output));
                }
            });
        }) {
            Ok(sub) => subscription.set(Some(sub)),
            Err(error) => sse_ctx.report(&error),
        }
    });
    on_cleanup(move || {
        subscription.update(|slot| {
            if let Some(old) = slot.take() {
                old.abort();
            }
        });
    });
    let open = move |_event: web_sys::MouseEvent| {
        let binding = form.job_binding_id.get().trim().to_owned();
        let signature = form.signature.get().trim().to_owned();
        let title = form.title.get().trim().to_owned();
        let target_ref = form.target_ref.get().trim().to_owned();
        let target_tenant = form.target_tenant.get().trim().to_owned();
        if binding.is_empty()
            || signature.is_empty()
            || title.is_empty()
            || target_ref.is_empty()
            || target_tenant.is_empty()
        {
            notice.set(Some(
                "A kata needs its job binding, signature, title, target reference and the target \
                 tenant it coaches"
                    .to_owned(),
            ));
            return;
        }
        let mut payload = json!({
            "job_binding_id": binding,
            "signature": signature,
            "title": title,
            "target_surface": form.surface.get(),
            "target_ref": target_ref,
            // conveyor#975: the kata row lives in tenant `kata`; the tenant it coaches is a
            // pinned reference, never a write scope.
            "target_tenant_id": target_tenant,
        });
        match form.instrument_kind.get().as_str() {
            "benchmark" => {
                payload["instrument_kind"] = json!("benchmark");
                insert_optional(&mut payload, "instrument_id", form.suite_id.get());
                insert_optional(
                    &mut payload,
                    "instrument_version",
                    form.instrument_version.get(),
                );
                // S18 §9.4: a benchmark kata measures the held-out test split only.
                payload["split"] = json!("test");
                insert_optional(
                    &mut payload,
                    "split_sha256",
                    form.split_sha256.get().to_ascii_lowercase(),
                );
                let prediction = form.prediction.get().trim().to_owned();
                if !prediction.is_empty() {
                    match serde_json::from_str::<Value>(&prediction) {
                        Ok(value) if value.is_object() => payload["prediction"] = value,
                        Ok(_) => {
                            notice.set(Some("The prediction must be a JSON object".to_owned()));
                            return;
                        }
                        Err(error) => {
                            notice.set(Some(format!("The prediction is not valid JSON: {error}")));
                            return;
                        }
                    }
                }
                match numeric_threshold(&form.threshold.get()) {
                    Ok(Some(value)) => payload["threshold"] = json!(value),
                    Ok(None) => {}
                    Err(message) => {
                        notice.set(Some(message));
                        return;
                    }
                }
            }
            "contract" => {
                payload["instrument_kind"] = json!("contract");
                insert_optional(&mut payload, "instrument_id", form.contract_tool_id.get());
                insert_optional(&mut payload, "threshold_text", form.threshold_text.get());
            }
            _ => {
                // eval — the pre-#1187 payload plus the noise band: the server defaults the kind.
                insert_optional(&mut payload, "instrument_version_id", form.instrument.get());
                match noise_band(&form.noise_band.get()) {
                    Ok(Some(value)) => payload["noise_band"] = json!(value),
                    Ok(None) => {}
                    Err(message) => {
                        notice.set(Some(message));
                        return;
                    }
                }
                match numeric_threshold(&form.threshold.get()) {
                    Ok(Some(value)) => payload["threshold"] = json!(value),
                    Ok(None) => {}
                    Err(message) => {
                        notice.set(Some(message));
                        return;
                    }
                }
            }
        }
        run_action(
            ctx,
            "kata.open",
            payload,
            notice,
            move |output| apply_kata(katas, kata, output),
            "Kata opened; its Gets and measurement follow.",
        );
    };

    let lookup = move |_event: web_sys::MouseEvent| {
        let id = form.kata_id.get().trim().to_owned();
        if id.is_empty() {
            notice.set(Some("Name the kata id".to_owned()));
            return;
        }
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("kata.get", json!({ "id": id }), InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    notice.set(Some("Kata read.".to_owned()));
                    apply_kata(katas, kata, invocation.output);
                }
                Err(error) => notice.set(Some(format!("kata.get refused: {}", error_text(&error)))),
            }
        });
    };

    view! {
        <div class="grid-2" style="margin-top:12px">
            <section class="panel" data-testid="improve-kata">
                <div class="ph"><span>"Open a kata"</span><span class="muted">"T5 · the instrument, threshold and noise band are required"</span></div>
                <label class="field"><span>"Job binding id"</span>
                    <input class="inp" aria-label="Job binding id" prop:value=move || form.job_binding_id.get()
                        on:input=move |event| form.job_binding_id.set(input_value(&event))/></label>
                <div class="grid-2">
                    <label class="field"><span>"Signature"</span>
                        <input class="inp" aria-label="Signature" prop:value=move || form.signature.get()
                            on:input=move |event| form.signature.set(input_value(&event))/></label>
                    <label class="field"><span>"Title"</span>
                        <input class="inp" aria-label="Kata title" prop:value=move || form.title.get()
                            on:input=move |event| form.title.set(input_value(&event))/></label>
                </div>
                <div class="grid-2">
                    <label class="field"><span>"Target surface"</span>
                        <select aria-label="Target surface" prop:value=move || form.surface.get()
                            on:change=move |event| form.surface.set(select_value(&event))>
                            {SURFACES.iter().map(|surface| view! {
                                <option value=*surface>{*surface}</option>
                            }).collect_view()}
                        </select></label>
                    <label class="field"><span>"Target reference"</span>
                        <input class="inp" aria-label="Target reference" prop:value=move || form.target_ref.get()
                            on:input=move |event| form.target_ref.set(input_value(&event))/></label>
                </div>
                <label class="field"><span>"Target tenant id — the tenant this kata coaches"</span>
                    <input class="inp" aria-label="Target tenant id" prop:value=move || form.target_tenant.get()
                        on:input=move |event| form.target_tenant.set(input_value(&event))/></label>
                <label class="field"><span>"Instrument kind"</span>
                    <select aria-label="Instrument kind" prop:value=move || form.instrument_kind.get()
                        on:change=move |event| form.instrument_kind.set(select_value(&event))>
                        {INSTRUMENT_KINDS.iter().map(|kind| view! {
                            <option value=*kind>{*kind}</option>
                        }).collect_view()}
                    </select></label>
                {move || match form.instrument_kind.get().as_str() {
                    "benchmark" => view! {
                        <div class="grid-2">
                            <label class="field"><span>"Benchmark suite id"</span>
                                <input class="inp" aria-label="Benchmark suite id" prop:value=move || form.suite_id.get()
                                    on:input=move |event| form.suite_id.set(input_value(&event))/></label>
                            <label class="field"><span>"Dataset revision"</span>
                                <input class="inp" aria-label="Dataset revision" prop:value=move || form.instrument_version.get()
                                    on:input=move |event| form.instrument_version.set(input_value(&event))/></label>
                        </div>
                        <div class="grid-2">
                            <label class="field"><span>"Split sha256 (the test split)"</span>
                                <input class="inp" aria-label="Split sha256" prop:value=move || form.split_sha256.get()
                                    on:input=move |event| form.split_sha256.set(input_value(&event))/></label>
                            <label class="field"><span>"Success threshold"</span>
                                <input class="inp" aria-label="Threshold" prop:value=move || form.threshold.get()
                                    on:input=move |event| form.threshold.set(input_value(&event))/></label>
                        </div>
                        <label class="field"><span>"Prediction (a JSON object)"</span>
                            <textarea class="inp" aria-label="Prediction" prop:value=move || form.prediction.get()
                                on:input=move |event| form.prediction.set(area_value(&event))></textarea></label>
                        <p class="muted">
                            "Split: test — pinned; a benchmark kata measures the held-out split only."
                        </p>
                    }.into_any(),
                    "contract" => view! {
                        <label class="field"><span>"Contract tool id"</span>
                            <input class="inp" aria-label="Contract tool id" prop:value=move || form.contract_tool_id.get()
                                on:input=move |event| form.contract_tool_id.set(input_value(&event))/></label>
                        <label class="field"><span>"Threshold text"</span>
                            <input class="inp" aria-label="Threshold text" prop:value=move || form.threshold_text.get()
                                on:input=move |event| form.threshold_text.set(input_value(&event))/></label>
                    }.into_any(),
                    _ => view! {
                        <div class="grid-2">
                            <label class="field"><span>"Instrument version id (required to open)"</span>
                                <input class="inp" aria-label="Instrument version id" prop:value=move || form.instrument.get()
                                    on:input=move |event| form.instrument.set(input_value(&event))/></label>
                            <label class="field"><span>"Success threshold (required to open)"</span>
                                <input class="inp" aria-label="Threshold" prop:value=move || form.threshold.get()
                                    on:input=move |event| form.threshold.set(input_value(&event))/></label>
                        </div>
                        <label class="field"><span>"Noise band (required to open)"</span>
                            <input class="inp" aria-label="Noise band" prop:value=move || form.noise_band.get()
                                on:input=move |event| form.noise_band.set(input_value(&event))/></label>
                        <p class="muted" data-testid="noise-band-help">
                            "The normal variation of the score: run the unchanged version several times and enter the largest difference between its scores. A gain inside it cannot be adopted."
                        </p>
                    }.into_any(),
                }}
                {(ctx.has_action("kata.open")).then(|| view! {
                    <button class="btn primary" on:click=open>"Open the kata"</button>
                })}
                {(!ctx.has_action("kata.open")).then(|| view! {
                    <p class="muted" role="note" data-testid="permission-absent">
                        "kata.open is not in this role's manifest, so the kata cannot be opened from here."
                    </p>
                })}
                <p class="muted">
                    "The instrument kind selects the fields: an eval version with its threshold and noise band, a benchmark suite pin on the test split, or a contract tool and its threshold text."
                </p>
                <p class="muted">
                    "Switch the active tenant to kata first: the kata row and every Get are written there, and the caller must hold that tenant's membership. The target tenant is the tenant it coaches — a pinned reference the kata never writes in."
                </p>
                <p class="muted">
                    "Without a named instrument, a success threshold and, for an eval version, a noise band the server refuses with 422 kata_not_measurable and names every missing piece; nothing is written."
                </p>
            </section>
            <section class="panel">
                <div class="ph"><span>"Read a kata"</span><span class="muted">"kata.get"</span></div>
                <label class="field"><span>"Kata id"</span>
                    <input class="inp" aria-label="Kata id" prop:value=move || form.kata_id.get()
                        on:input=move |event| form.kata_id.set(input_value(&event))/></label>
                <button class="btn small" on:click=lookup>"Read the kata"</button>
                {move || match kata.get() {
                    None => view! {
                        <Empty message="No kata read in this session. kata.list feeds the Six Gets and Adoption tabs; open or read a kata to show it here.".to_owned()/>
                    }.into_any(),
                    Some(view) => view! {
                        <div data-testid="kata-view">
                            <dl class="kv">
                                <dt>"Kata"</dt><dd class="mono">{short_id(Some(&text(&view, "id")))}</dd>
                                <dt>"Signature"</dt><dd class="mono">{text(&view, "signature")}</dd>
                                <dt>"Title"</dt><dd>{text(&view, "title")}</dd>
                                <dt>"Status"</dt><dd><StatusPill status=text(&view, "status")/></dd>
                                <dt>"Job binding"</dt><dd class="mono">{short_id(Some(&text(&view, "job_binding_id")))}</dd>
                                <dt>"Release pin"</dt><dd class="mono">{short_id(Some(&text(&view, "release_hash")))}</dd>
                                <dt>"Threshold"</dt><dd>{view.get("threshold").and_then(Value::as_f64).map(|value| format!("{value}")).unwrap_or_else(|| "—".to_owned())}</dd>
                                <dt>"Gets"</dt><dd>{view.get("gets").and_then(Value::as_array).map(Vec::len).unwrap_or(0).to_string()}</dd>
                            </dl>
                            {view.get("measurement").filter(|value| !value.is_null()).map(|measurement| {
                                let score = |key: &str| measurement.get(key).and_then(Value::as_f64).map(|value| format!("{value:.3}")).unwrap_or_else(|| "—".to_owned());
                                view! {
                                    <div class="callout">
                                        <strong>"Measurement"</strong>
                                        <div class="mono">{format!("{} · {} → {} · {}", text(measurement, "verdict"), score("baseline_score"), score("candidate_score"), text(measurement, "metric_key"))}</div>
                                    </div>
                                }
                            })}
                        </div>
                    }.into_any(),
                }}
            </section>
        </div>
    }
    .into_any()
}

fn coach_panel(
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    interruption: RwSignal<Option<Value>>,
) -> AnyView {
    let can_queue = ctx.has_action("coach.list");
    let queue = RwSignal::new(Vec::<Value>::new());
    let queue_error = RwSignal::new(Option::<String>::None);
    if can_queue {
        Effect::new(move |_| {
            queue.set(Vec::new());
            queue_error.set(None);
            leptos::task::spawn_local(async move {
                let client = ctx.client();
                match read_all_rows(&client, "coach.list", json!({"limit": 50})).await {
                    Ok(items) => queue.set(items),
                    Err(error) => {
                        queue_error.set(Some(format!("coach.list refused: {}", error_text(&error))))
                    }
                }
            });
        });
    }
    let triage = move |_event: web_sys::MouseEvent| {
        let id = form.interruption_id.get().trim().to_owned();
        if id.is_empty() {
            notice.set(Some("Name the interruption".to_owned()));
            return;
        }
        let confidence = form.confidence.get().trim().parse::<f64>().unwrap_or(0.0);
        run_action(
            ctx,
            "coach.triage",
            json!({
                "interruption_id": id,
                "triage_class": form.triage_class.get(),
                "confidence": confidence,
                "narrative": form.narrative.get(),
            }),
            notice,
            move |output| interruption.set(Some(output)),
            "Triage recorded.",
        );
    };
    let remedy = move |_event: web_sys::MouseEvent| {
        let id = form.interruption_id.get().trim().to_owned();
        if id.is_empty() {
            notice.set(Some("Name the interruption".to_owned()));
            return;
        }
        let detail = form.remedy_detail.get();
        let detail = match serde_json::from_str::<Value>(&detail) {
            Ok(value) if value.is_object() => value,
            _ => {
                notice.set(Some("The remedy detail must be a JSON object".to_owned()));
                return;
            }
        };
        let mut payload = json!({ "interruption_id": id, "detail": detail });
        let class = form.remedy_class.get().trim().to_owned();
        if !class.is_empty() {
            payload["remedy_class"] = Value::String(class);
        }
        run_action(
            ctx,
            "coach.remedy",
            payload,
            notice,
            move |output| interruption.set(Some(output)),
            "Remedy recorded.",
        );
    };
    let escalate = move |_event: web_sys::MouseEvent| {
        let id = form.interruption_id.get().trim().to_owned();
        let reason = form.escalate_reason.get().trim().to_owned();
        if id.is_empty() || reason.is_empty() {
            notice.set(Some(
                "An escalation needs the interruption and a reason".to_owned(),
            ));
            return;
        }
        run_action(
            ctx,
            "coach.escalate",
            json!({ "interruption_id": id, "reason": reason }),
            notice,
            move |output| interruption.set(Some(output)),
            "Escalated to a human approval.",
        );
    };
    let interrupt = move |_event: web_sys::MouseEvent| {
        let run_id = form.coach_run_id.get().trim().to_owned();
        let payload = if !run_id.is_empty() {
            json!({ "run_id": run_id })
        } else {
            let card_id = form.coach_card_id.get().trim().to_owned();
            let signature = form.coach_signature.get().trim().to_owned();
            if card_id.is_empty() || signature.is_empty() {
                notice.set(Some(
                    "A flow interruption needs its card id, trigger kind and signature".to_owned(),
                ));
                return;
            }
            json!({
                "card_id": card_id,
                "trigger_kind": form.coach_trigger_kind.get(),
                "signature": signature,
            })
        };
        run_action(
            ctx,
            "coach.interrupt",
            payload,
            notice,
            move |output| interruption.set(Some(output)),
            "Interruption recorded.",
        );
    };

    view! {
        <div class="grid-2" style="margin-top:12px">
            <section class="panel" data-testid="improve-coach">
                <div class="ph"><span>"The coach path"</span><span class="muted">"T4 · triage, remedy, escalate"</span></div>
                <label class="field"><span>"Interruption id"</span>
                    <input class="inp" aria-label="Interruption id" prop:value=move || form.interruption_id.get()
                        on:input=move |event| form.interruption_id.set(input_value(&event))/></label>
                <div class="grid-2">
                    <label class="field"><span>"Triage class"</span>
                        <select aria-label="Triage class" prop:value=move || form.triage_class.get()
                            on:change=move |event| form.triage_class.set(select_value(&event))>
                            {TRIAGE_CLASSES.iter().map(|class| view! {
                                <option value=*class>{*class}</option>
                            }).collect_view()}
                        </select></label>
                    <label class="field"><span>"Confidence (0..=1)"</span>
                        <input class="inp" aria-label="Confidence" prop:value=move || form.confidence.get()
                            on:input=move |event| form.confidence.set(input_value(&event))/></label>
                </div>
                <label class="field"><span>"Diagnosis narrative"</span>
                    <textarea class="inp" rows="3" prop:value=move || form.narrative.get()
                        on:input=move |event| form.narrative.set(area_value(&event))></textarea></label>
                {(ctx.has_action("coach.triage")).then(|| view! {
                    <button class="btn small" on:click=triage>"Triage"</button>
                })}
                {(!ctx.has_action("coach.triage")).then(|| view! {
                    <p class="muted" role="note" data-testid="permission-absent">
                        "coach.triage is not in this role's manifest, so the interruption cannot be triaged from here."
                    </p>
                })}
                <div class="grid-2">
                    <label class="field"><span>"Remedy class (optional)"</span>
                        <input class="inp" aria-label="Remedy class" prop:value=move || form.remedy_class.get()
                            on:input=move |event| form.remedy_class.set(input_value(&event))/></label>
                    <label class="field"><span>"Remedy detail (JSON)"</span>
                        <input class="inp" aria-label="Remedy detail" prop:value=move || form.remedy_detail.get()
                            on:input=move |event| form.remedy_detail.set(input_value(&event))/></label>
                </div>
                {(ctx.has_action("coach.triage")).then(|| view! {
                    <button class="btn small" on:click=remedy>"Remedy"</button>
                })}
                <label class="field"><span>"Why a human is needed"</span>
                    <input class="inp" aria-label="Escalation reason" prop:value=move || form.escalate_reason.get()
                        on:input=move |event| form.escalate_reason.set(input_value(&event))/></label>
                {(ctx.has_action("coach.triage")).then(|| view! {
                    <button class="btn small" on:click=escalate>"Escalate"</button>
                })}
                <div class="ph" style="margin-top:12px"><span>"Open an interruption"</span><span class="muted">"coach.interrupt"</span></div>
                <label class="field"><span>"Failed run id (optional)"</span>
                    <input class="inp" aria-label="Failed run id" prop:value=move || form.coach_run_id.get()
                        on:input=move |event| form.coach_run_id.set(input_value(&event))/></label>
                <div class="grid-2">
                    <label class="field"><span>"Card id (for a flow trigger)"</span>
                        <input class="inp" aria-label="Interruption card id" prop:value=move || form.coach_card_id.get()
                            on:input=move |event| form.coach_card_id.set(input_value(&event))/></label>
                    <label class="field"><span>"Flow trigger kind"</span>
                        <select aria-label="Flow trigger kind" prop:value=move || form.coach_trigger_kind.get()
                            on:change=move |event| form.coach_trigger_kind.set(select_value(&event))>
                            {FLOW_TRIGGER_KINDS.iter().map(|kind| view! {
                                <option value=*kind>{*kind}</option>
                            }).collect_view()}
                        </select></label>
                </div>
                <label class="field"><span>"Signature"</span>
                    <input class="inp" aria-label="Interruption signature" prop:value=move || form.coach_signature.get()
                        on:input=move |event| form.coach_signature.set(input_value(&event))/></label>
                {(ctx.has_action("coach.interrupt")).then(|| view! {
                    <button class="btn small" on:click=interrupt>"Record the interruption"</button>
                })}
                {(!ctx.has_action("coach.interrupt")).then(|| view! {
                    <p class="muted" role="note" data-testid="permission-absent">
                        "coach.interrupt is not in this role's manifest, so an interruption cannot be opened from here."
                    </p>
                })}
                {if !can_queue {
                    Some(view! {
                        <p class="muted">
                            "coach.list is not in this role's manifest; the interruption is the coach card `coach.interrupt` opened on the failed card's board, and its id is what the card carries."
                        </p>
                    })
                } else { None }}
            </section>
            <section class="panel" data-testid="coach-queue">
                <div class="ph"><span>"Coach queue"</span><span class="muted">"coach.list · newest first"</span></div>
                {move || match (queue_error.get(), queue.get()) {
                    (Some(error), _) => view! { <p class="notice" role="alert">{error}</p> }.into_any(),
                    (None, items) if items.is_empty() => view! {
                        <Empty message="The coach queue is empty: no flow interruption is recorded.".to_owned()/>
                    }.into_any(),
                    (None, items) => view! {
                        <table class="table" data-testid="coach-queue-table">
                            <thead><tr><th>"State"</th><th>"Signature"</th><th>"Triaged"</th><th>"Remedy"</th></tr></thead>
                            <tbody>
                                {items.into_iter().map(|row| view! {
                                    <tr>
                                        <td><StatusPill status=text(&row, "state")/></td>
                                        <td>{text(&row, "signature")}</td>
                                        <td>{text(&row, "triage_class")}</td>
                                        <td>{row.get("remedy").map(|remedy| text(remedy, "remedy_class")).unwrap_or_else(|| "—".to_owned())}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any(),
                }}
            </section>
            <section class="panel">
                <div class="ph"><span>"Last response"</span></div>
                {move || match interruption.get() {
                    None => view! { <Empty message="No coach action in this session; the form's action returns the interruption row it wrote.".to_owned()/> }.into_any(),
                    Some(row) => {
                        let id = row
                            .get("id")
                            .or_else(|| row.get("interruption_id"))
                            .and_then(Value::as_str)
                            .map(str::to_owned);
                        let state = if let Some(state) = row.get("state").and_then(Value::as_str) {
                            state.to_owned()
                        } else if row.get("escalated").and_then(Value::as_bool).unwrap_or(false) {
                            "escalated".to_owned()
                        } else if row.get("created").and_then(Value::as_bool).unwrap_or(false) {
                            "open".to_owned()
                        } else {
                            "—".to_owned()
                        };
                        view! {
                            <dl class="kv" data-testid="interruption-view">
                                <dt>"Interruption"</dt><dd class="mono">{short_id(id.as_deref())}</dd>
                                <dt>"Coach card"</dt><dd class="mono">{short_id(row.get("coach_card_id").and_then(Value::as_str))}</dd>
                                <dt>"Class"</dt><dd>{text(&row, "triage_class")}</dd>
                                <dt>"State"</dt><dd><StatusPill status=state/></dd>
                            </dl>
                        }.into_any()
                    }
                }}
            </section>
        </div>
    }
    .into_any()
}

fn six_gets_panel(
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    kata: RwSignal<Option<Value>>,
    katas: RwSignal<Vec<Value>>,
    kata_list_error: RwSignal<Option<String>>,
) -> AnyView {
    let select_kata = move |event: web_sys::Event| {
        let id = select_value(&event);
        if let Some(row) = katas
            .get_untracked()
            .into_iter()
            .find(|row| kata_id(row) == id)
        {
            form.kata_id.set(id);
            kata.set(Some(row));
        }
    };
    let lookup = move |_event: web_sys::MouseEvent| {
        let id = form.kata_id.get().trim().to_owned();
        if id.is_empty() {
            notice.set(Some("Name the kata id".to_owned()));
            return;
        }
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("kata.get", json!({ "id": id }), InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    notice.set(Some("Kata read.".to_owned()));
                    apply_kata(katas, kata, invocation.output);
                }
                Err(error) => notice.set(Some(format!("kata.get refused: {}", error_text(&error)))),
            }
        });
    };
    let hypothesis_on = Memo::new(move |_| {
        let row = effective_kata(kata, katas)?;
        let version = version_to_pin(&row, &form.hypothesis_instrument.get())?;
        Some((kata_id(&row), version))
    });
    Effect::new(move |_| {
        let Some((id, version)) = hypothesis_on.get() else {
            return;
        };
        let key = format!("{id}/{version}");
        if form.choices_for.get_untracked() != key {
            form.choices_for.set(key.clone());
            form.choices.set(ExperimentChoices::default());
            form.choices_error.set(None);
            form.hypothesis_baseline.set(String::new());
            form.candidate_variant.set(String::new());
            form.hypothesis_metric.set(String::new());
        }
        leptos::task::spawn_local(async move {
            let read = read_experiment_choices(ctx, &version).await;
            if form.choices_for.get_untracked() != key {
                return;
            }
            match read {
                Ok(choices) => {
                    if form.candidate_variant.get_untracked().is_empty() {
                        form.candidate_variant.set(choices.next_label.clone());
                    }
                    if form.hypothesis_metric.get_untracked().is_empty() {
                        let first = choices.metrics.first().cloned().unwrap_or_default();
                        form.hypothesis_metric.set(first);
                    }
                    form.choices.set(choices);
                    form.choices_error.set(None);
                }
                Err(error) => form.choices_error.set(Some(error)),
            }
        });
    });
    Effect::new(move |_| {
        let Some(row) = effective_kata(kata, katas) else {
            return;
        };
        let baseline = pinned(&row, "baseline_run_id");
        let key = format!("{}/{baseline}", kata_id(&row));
        if form.measure_for.get_untracked() != key {
            form.measure_for.set(key);
            form.baseline_run_id.set(baseline);
            form.metric_key.set(pinned(&row, "metric_key"));
        }
    });
    let pins_experiment =
        Memo::new(move |_| !effective_kata(kata, katas).is_some_and(|row| is_benchmark(&row)));
    let observe = move |_event: web_sys::MouseEvent| {
        let id = effective_kata_id(kata, katas);
        let observation = form.observation.get().trim().to_owned();
        if id.is_empty() || observation.is_empty() {
            notice.set(Some(
                "An observation needs a selected kata and its observation text".to_owned(),
            ));
            return;
        }
        run_action(
            ctx,
            "kata.observe",
            json!({ "kata_id": id, "observation": observation }),
            notice,
            move |output| apply_kata(katas, kata, output),
            "Observation recorded.",
        );
    };
    let analyse = move |_event: web_sys::MouseEvent| {
        let id = effective_kata_id(kata, katas);
        let problem_statement = form.problem_statement.get().trim().to_owned();
        if id.is_empty() || problem_statement.is_empty() {
            notice.set(Some(
                "An analysis needs a selected kata and its problem statement".to_owned(),
            ));
            return;
        }
        run_action(
            ctx,
            "kata.analyse",
            json!({ "kata_id": id, "problem_statement": problem_statement }),
            notice,
            move |output| apply_kata(katas, kata, output),
            "Problem statement recorded.",
        );
    };
    let hypothesise = move |_event: web_sys::MouseEvent| {
        let id = effective_kata_id(kata, katas);
        let prediction = form.hypothesis_prediction.get().trim().to_owned();
        if id.is_empty() || prediction.is_empty() {
            notice.set(Some(
                "A hypothesis needs a selected kata and its prediction".to_owned(),
            ));
            return;
        }
        let mut payload = json!({ "kata_id": id, "prediction": prediction });
        insert_optional(
            &mut payload,
            "instrument_version_id",
            form.hypothesis_instrument.get(),
        );
        if pins_experiment.get() {
            for (key, value) in [
                ("baseline_run_id", form.hypothesis_baseline),
                ("candidate_variant", form.candidate_variant),
                ("metric_key", form.hypothesis_metric),
            ] {
                insert_optional(&mut payload, key, value.get());
            }
        }
        run_action(
            ctx,
            "kata.hypothesise",
            payload,
            notice,
            move |output| apply_kata(katas, kata, output),
            "Hypothesis pre-registered.",
        );
    };
    let propose = move |_event: web_sys::MouseEvent| {
        let id = effective_kata_id(kata, katas);
        let candidate_ref = form.candidate_ref.get().trim().to_owned();
        if id.is_empty() || candidate_ref.is_empty() {
            notice.set(Some(
                "A candidate needs a selected kata and its candidate reference".to_owned(),
            ));
            return;
        }
        let mut payload = json!({ "kata_id": id, "candidate_ref": candidate_ref });
        insert_optional(
            &mut payload,
            "description",
            form.candidate_description.get(),
        );
        run_action(
            ctx,
            "kata.propose",
            payload,
            notice,
            move |output| apply_kata(katas, kata, output),
            "Candidate proposed.",
        );
    };
    let measure = move |_event: web_sys::MouseEvent| {
        let id = effective_kata_id(kata, katas);
        let candidate_run_id = form.candidate_run_id.get().trim().to_owned();
        let baseline_run_id = form.baseline_run_id.get().trim().to_owned();
        if id.is_empty() || candidate_run_id.is_empty() || baseline_run_id.is_empty() {
            notice.set(Some(
                "A measurement needs a selected kata, the candidate run and the baseline run"
                    .to_owned(),
            ));
            return;
        }
        let mut payload = json!({
            "kata_id": id,
            "candidate_run_id": candidate_run_id,
            "baseline_run_id": baseline_run_id,
        });
        insert_optional(&mut payload, "metric_key", form.metric_key.get());
        run_action(
            ctx,
            "kata.measure",
            payload,
            notice,
            move |output| apply_kata(katas, kata, output),
            "Measurement recorded on the held-out split.",
        );
    };
    let standardise = move |_event: web_sys::MouseEvent| {
        let id = effective_kata_id(kata, katas);
        let standard_ref = form.standard_ref.get().trim().to_owned();
        if id.is_empty() || standard_ref.is_empty() {
            notice.set(Some(
                "Standardisation needs a selected kata and the standard reference".to_owned(),
            ));
            return;
        }
        let mut payload = json!({ "kata_id": id, "standard_ref": standard_ref });
        insert_optional(&mut payload, "description", form.standard_description.get());
        run_action(
            ctx,
            "kata.standardise",
            payload,
            notice,
            move |output| apply_kata(katas, kata, output),
            "Standardisation recorded.",
        );
    };
    let sustain = move |_event: web_sys::MouseEvent| {
        let id = effective_kata_id(kata, katas);
        let monitoring = form.monitoring.get().trim().to_owned();
        let regression_guard = form.regression_guard.get().trim().to_owned();
        if id.is_empty() || monitoring.is_empty() || regression_guard.is_empty() {
            notice.set(Some(
                "Sustainability needs a selected kata, its monitoring and its regression guard"
                    .to_owned(),
            ));
            return;
        }
        run_action(
            ctx,
            "kata.sustain",
            json!({
                "kata_id": id,
                "monitoring": monitoring,
                "regression_guard": regression_guard,
            }),
            notice,
            move |output| apply_kata(katas, kata, output),
            "Sustainability recorded.",
        );
    };
    let stretch = move |_event: web_sys::MouseEvent| {
        let id = effective_kata_id(kata, katas);
        let targets: Vec<String> = form
            .stretch_targets
            .get()
            .split(['\n', ','])
            .map(str::trim)
            .filter(|target| !target.is_empty())
            .map(str::to_owned)
            .collect();
        if id.is_empty() || targets.is_empty() {
            notice.set(Some(
                "A stretch needs a selected kata and at least one target".to_owned(),
            ));
            return;
        }
        run_action(
            ctx,
            "kata.stretch",
            json!({ "kata_id": id, "targets": targets }),
            notice,
            move |output| apply_kata(katas, kata, output),
            "Stretch (yokoten) recorded.",
        );
    };

    view! {
        <div class="grid-2" style="margin-top:12px" data-testid="six-gets">
            <section class="panel">
                <div class="ph"><span>"Six Gets"</span><span class="muted">"T5 · evidence in the procedure's order"</span></div>
                {move || kata_list_error.get().map(|error| view! {
                    <p class="notice" role="alert">{error}</p>
                })}
                <label class="field"><span>"Kata"</span>
                    <select aria-label="Kata" prop:value=move || effective_kata_id(kata, katas) on:change=select_kata>
                        {move || {
                            let mut rows = katas.get();
                            if let Some(one) = kata.get()
                                && rows.is_empty()
                            {
                                rows.push(one);
                            }
                            rows.into_iter().map(|row| {
                                let id = kata_id(&row);
                                let title = text(&row, "title");
                                view! {
                                    <option value=id.clone()>{format!("{title} · {}", short_id(Some(&id)))}</option>
                                }
                            }).collect_view()
                        }}
                    </select></label>
                {move || {
                    if katas.get().is_empty() && kata.get().is_none() && kata_list_error.get().is_none() {
                        Some(view! {
                            <Empty message="No kata is in this tenant yet; open one in Kata queue, or name a kata id below.".to_owned()/>
                        })
                    } else {
                        None
                    }
                }}
                <div class="grid-2">
                    <label class="field"><span>"Kata id"</span>
                        <input class="inp" aria-label="Kata id" prop:value=move || form.kata_id.get()
                            on:input=move |event| form.kata_id.set(input_value(&event))/></label>
                    <div class="field"><span>" "</span><button class="btn small" on:click=lookup>"Read the kata"</button></div>
                </div>
                {move || match effective_kata(kata, katas) {
                    None => view! {
                        <Empty message="Select a kata to see its six Gets.".to_owned()/>
                    }.into_any(),
                    Some(view) => {
                        let id = short_id(view.get("id").and_then(Value::as_str));
                        let title = text(&view, "title");
                        let status = text(&view, "status");
                        let prediction = view
                            .get("prediction")
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                            .unwrap_or_else(|| "—".to_owned());
                        let preregistration = get_record(&view, "hypothesis")
                            .map(|record| get_content_text(&record));
                        view! {
                            <div data-testid="six-gets-view">
                                <div class="ph"><span>{format!("Six Gets · {id}")}</span><StatusPill status=status/></div>
                                <p class="muted">{title}</p>
                                <p class="muted">
                                    "Go to See → Grasp the Situation → Get to Solution → Get to Standardization → Get to Sustainability → Get to Stretch."
                                </p>
                                {SIX_GETS.into_iter().map(|(key, label, action)| {
                                    let record = get_record(&view, key);
                                    let recorded = record.is_some();
                                    let evidence = record
                                        .as_ref()
                                        .map(get_content_text)
                                        .unwrap_or_else(|| "Pending".to_owned());
                                    let state = if recorded { "recorded".to_owned() } else { "pending".to_owned() };
                                    view! {
                                        <div class="callout" data-testid=format!("six-get-{key}")>
                                            <div class="hd">{label}</div>
                                            <div>{evidence}</div>
                                            <div class="mono muted">{action}</div>
                                            <StatusPill status=state/>
                                        </div>
                                    }
                                }).collect_view()}
                                <p class="muted" data-testid="six-gets-preregistration">
                                    {format!("Pre-registration prediction: {prediction}")}
                                    {preregistration.map(|text| view! {
                                        <span>{format!(" · hypothesis evidence: {text}")}</span>
                                    })}
                                </p>
                            </div>
                        }.into_any()
                    }
                }}
            </section>
            <section class="panel">
                <div class="ph"><span>"Kata lifecycle"</span><span class="muted">"each write is an existing action"</span></div>
                <label class="field"><span>"Observation (Go to See)"</span>
                    <textarea class="inp" rows="2" aria-label="Observation" prop:value=move || form.observation.get()
                        on:input=move |event| form.observation.set(area_value(&event))></textarea></label>
                {(ctx.has_action("kata.observe")).then(|| view! {
                    <button class="btn small" on:click=observe>"Record the observation"</button>
                })}
                <label class="field"><span>"Problem statement (Grasp the Situation)"</span>
                    <textarea class="inp" rows="2" aria-label="Problem statement" prop:value=move || form.problem_statement.get()
                        on:input=move |event| form.problem_statement.set(area_value(&event))></textarea></label>
                {(ctx.has_action("kata.analyse")).then(|| view! {
                    <button class="btn small" on:click=analyse>"Record the analysis"</button>
                })}
                <div class="grid-2">
                    <label class="field"><span>"Pre-registered prediction"</span>
                        <input class="inp" aria-label="Hypothesis prediction" prop:value=move || form.hypothesis_prediction.get()
                            on:input=move |event| form.hypothesis_prediction.set(input_value(&event))/></label>
                    <label class="field"><span>"Instrument version id (optional)"</span>
                        <input class="inp" aria-label="Hypothesis instrument version id" prop:value=move || form.hypothesis_instrument.get()
                            on:input=move |event| form.hypothesis_instrument.set(input_value(&event))/></label>
                </div>
                {move || pins_experiment.get().then(|| experiment_fields(form))}
                {(ctx.has_action("kata.hypothesise")).then(|| view! {
                    <button class="btn small" on:click=hypothesise>"Pre-register the hypothesis"</button>
                })}
                <div class="grid-2">
                    <label class="field"><span>"Candidate reference (Get to Solution)"</span>
                        <input class="inp" aria-label="Candidate reference" prop:value=move || form.candidate_ref.get()
                            on:input=move |event| form.candidate_ref.set(input_value(&event))/></label>
                    <label class="field"><span>"Candidate description (optional)"</span>
                        <input class="inp" aria-label="Candidate description" prop:value=move || form.candidate_description.get()
                            on:input=move |event| form.candidate_description.set(input_value(&event))/></label>
                </div>
                {(ctx.has_action("kata.propose")).then(|| view! {
                    <button class="btn small" on:click=propose>"Propose the candidate"</button>
                })}
                <div class="grid-2">
                    <label class="field"><span>"Candidate run id"</span>
                        <input class="inp" aria-label="Candidate run id" prop:value=move || form.candidate_run_id.get()
                            on:input=move |event| form.candidate_run_id.set(input_value(&event))/></label>
                    <label class="field"><span>"Baseline run id"</span>
                        <input class="inp" aria-label="Baseline run id" prop:value=move || form.baseline_run_id.get()
                            on:input=move |event| form.baseline_run_id.set(input_value(&event))/></label>
                </div>
                <label class="field"><span>"Metric key (optional)"</span>
                    <input class="inp" aria-label="Metric key" prop:value=move || form.metric_key.get()
                        on:input=move |event| form.metric_key.set(input_value(&event))/></label>
                {(ctx.has_action("kata.measure")).then(|| view! {
                    <button class="btn small" on:click=measure>"Measure the candidate"</button>
                })}
                <div class="grid-2">
                    <label class="field"><span>"Standard reference (Get to Standardization)"</span>
                        <input class="inp" aria-label="Standard reference" prop:value=move || form.standard_ref.get()
                            on:input=move |event| form.standard_ref.set(input_value(&event))/></label>
                    <label class="field"><span>"Standard description (optional)"</span>
                        <input class="inp" aria-label="Standard description" prop:value=move || form.standard_description.get()
                            on:input=move |event| form.standard_description.set(input_value(&event))/></label>
                </div>
                {(ctx.has_action("kata.standardise")).then(|| view! {
                    <button class="btn small" on:click=standardise>"Standardise"</button>
                })}
                <div class="grid-2">
                    <label class="field"><span>"Monitoring (Get to Sustainability)"</span>
                        <input class="inp" aria-label="Monitoring" prop:value=move || form.monitoring.get()
                            on:input=move |event| form.monitoring.set(input_value(&event))/></label>
                    <label class="field"><span>"Regression guard"</span>
                        <input class="inp" aria-label="Regression guard" prop:value=move || form.regression_guard.get()
                            on:input=move |event| form.regression_guard.set(input_value(&event))/></label>
                </div>
                {(ctx.has_action("kata.sustain")).then(|| view! {
                    <button class="btn small" on:click=sustain>"Record sustainability"</button>
                })}
                <label class="field"><span>"Stretch targets (Get to Stretch — one per line or comma-separated)"</span>
                    <textarea class="inp" rows="2" aria-label="Stretch targets" prop:value=move || form.stretch_targets.get()
                        on:input=move |event| form.stretch_targets.set(area_value(&event))></textarea></label>
                {(ctx.has_action("kata.stretch")).then(|| view! {
                    <button class="btn small" on:click=stretch>"Record the stretch"</button>
                })}
                {(!ctx.has_action("kata.observe") || !ctx.has_action("kata.measure")).then(|| view! {
                    <p class="muted" role="note" data-testid="lifecycle-permission-absent">
                        "A lifecycle action absent from this role's manifest is not offered here."
                    </p>
                })}
                <p class="muted">
                    "A Get is recorded only in the procedure's order: Go to See, Grasp the Situation, the pre-registered hypothesis, Get to Solution, the held-out measurement, then adoption opens Standardization, Sustainability and Stretch."
                </p>
            </section>
        </div>
    }
    .into_any()
}

/// The three fields that pin a hypothesis's experiment. Without the version's runs and metrics the
/// baseline and the metric are typed, and the server judges them.
fn experiment_fields(form: Form) -> AnyView {
    let typed = move |label: &'static str, field: RwSignal<String>| {
        view! {
            <input class="inp" aria-label=label prop:value=move || field.get()
                on:input=move |event| field.set(input_value(&event))/>
        }
    };
    let chosen = move |label: &'static str,
                       field: RwSignal<String>,
                       options: Vec<(String, String)>| {
        view! {
            <select aria-label=label on:change=move |event| field.set(select_value(&event))>
                <option value="" prop:selected=move || field.get().is_empty()>"Choose one"</option>
                {options.into_iter().map(|(value, shown)| {
                    let own = value.clone();
                    view! { <option value=value prop:selected=move || field.get() == own>{shown}</option> }
                }).collect_view()}
            </select>
        }
    };
    let choices = form.choices.get();
    let error = form.choices_error.get();
    let (baseline, metric) = if error.is_some() {
        (
            typed("Hypothesis baseline run", form.hypothesis_baseline).into_any(),
            typed("Hypothesis metric", form.hypothesis_metric).into_any(),
        )
    } else {
        let baselines = choices
            .baselines
            .into_iter()
            .map(|(id, label)| {
                let shown = format!("{label} · {}", short_id(Some(&id)));
                (id, shown)
            })
            .collect();
        let metrics = choices
            .metrics
            .into_iter()
            .map(|key| (key.clone(), key))
            .collect();
        (
            chosen(
                "Hypothesis baseline run",
                form.hypothesis_baseline,
                baselines,
            )
            .into_any(),
            chosen("Hypothesis metric", form.hypothesis_metric, metrics).into_any(),
        )
    };
    view! {
        <div class="grid-2">
            <label class="field"><span>"Baseline run — a finished run of the version"</span>{baseline}</label>
            <label class="field"><span>"Candidate label — start the candidate run under it"</span>
                {typed("Candidate label", form.candidate_variant)}</label>
        </div>
        <label class="field"><span>"Metric that decides"</span>{metric}</label>
        {error.map(|error| view! { <p class="muted" role="note" data-testid="experiment-choices-error">{error}</p> })}
    }
    .into_any()
}

fn adoption_panel(
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    kata: RwSignal<Option<Value>>,
    katas: RwSignal<Vec<Value>>,
    kata_list_error: RwSignal<Option<String>>,
) -> AnyView {
    let select_kata = move |event: web_sys::Event| {
        let id = select_value(&event);
        form.kata_id.set(id.clone());
        if let Some(row) = katas
            .get_untracked()
            .into_iter()
            .find(|row| kata_id(row) == id)
        {
            kata.set(Some(row));
        }
    };
    let adopt = move |_event: web_sys::MouseEvent| {
        let mut id = form.kata_id.get().trim().to_owned();
        if id.is_empty() {
            id = effective_kata_id(kata, katas);
        }
        if id.is_empty() {
            notice.set(Some("Name the kata to adopt".to_owned()));
            return;
        }
        let note = form.adopt_note.get().trim().to_owned();
        let mut payload = json!({ "kata_id": id });
        if !note.is_empty() {
            payload["note"] = Value::String(note);
        }
        // The gate's canonical target is `kata/<id>`; the approved gate id travels beside the
        // input (every action input is deny_unknown_fields, so it cannot ride in the payload).
        // Read the approved gates at click time so a gate decided after page load is honoured.
        let target = format!("kata/{id}");
        leptos::task::spawn_local(async move {
            let client = ctx.client();
            let approval = match read_all_rows(
                &client,
                "approvals.list",
                json!({ "status": "approved", "limit": 200 }),
            )
            .await
            {
                Ok(rows) => rows
                    .into_iter()
                    .find(|row| {
                        text(row, "gate") == "kata.adopt"
                            && text(row, "status") == "approved"
                            && row.get("target").and_then(Value::as_str) == Some(target.as_str())
                    })
                    .map(|row| text(&row, "id")),
                Err(_) => None,
            };
            let options = InvokeOptions {
                approval_id: approval,
                ..Default::default()
            };
            match ctx.invoke("kata.adopt", payload, options).await {
                Ok(invocation) => {
                    notice.set(Some(
                        "Adoption decision recorded through kata.adopt.".to_owned(),
                    ));
                    apply_kata(katas, kata, invocation.output);
                }
                Err(error) => {
                    notice.set(Some(format!("kata.adopt refused: {}", error_text(&error))))
                }
            }
        });
    };

    view! {
        <div class="grid-2" style="margin-top:12px" data-testid="improve-adoption">
            <section class="panel" data-testid="adoption-panel">
                <div class="ph"><span>"Adoption"</span><span class="muted">"T5 · a person's gate"</span></div>
                {move || {
                    if let Some(error) = kata_list_error.get() {
                        return view! { <p class="notice" role="alert">{error}</p> }.into_any();
                    }
                    let mut rows = katas.get();
                    if let Some(one) = kata.get()
                        && rows.is_empty()
                    {
                        rows.push(one);
                    }
                    if rows.is_empty() {
                        return view! {
                            <Empty message="No kata is in this tenant yet; open one in Kata queue.".to_owned()/>
                        }.into_any();
                    }
                    view! {
                        <table class="table" data-testid="adoption-table">
                            <thead><tr><th>"Kata"</th><th>"Change"</th><th>"Measurement"</th><th>"Gate"</th><th>"State"</th></tr></thead>
                            <tbody>
                                {rows.into_iter().map(|row| {
                                    let measurement = row.get("measurement").cloned().unwrap_or(Value::Null);
                                    let adoption = row.get("adoption").cloned().unwrap_or(Value::Null);
                                    let revert = row.get("revert").cloned().unwrap_or(Value::Null);
                                    let state = if !revert.is_null() {
                                        "reverted".to_owned()
                                    } else if !adoption.is_null() {
                                        "adopted".to_owned()
                                    } else {
                                        text(&row, "status")
                                    };
                                    let id = kata_id(&row);
                                    view! {
                                        <tr>
                                            <td><span class="mono">{short_id(Some(&id))}</span> <span>{text(&row, "title")}</span></td>
                                            <td>{text(&row, "target_ref")}</td>
                                            <td>
                                                {measurement_summary(&measurement)}
                                                {earlier_attempts(&measurement).map(|tried| view! {
                                                    <div class="muted" data-testid="earlier-attempts">{tried}</div>
                                                })}
                                            </td>
                                            <td>{adoption_gate(&adoption, &revert)}</td>
                                            <td><StatusPill status=state/></td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any()
                }}
                <p class="muted">
                    "Measurement is held-out; a training-only gain is reverted and a regression triggers a revert. Adoption prepares a procedure/prompt/job version; it does not publish it or change live runs."
                </p>
                <p class="muted">
                    "The kata proposes; a person adopts. An adoption needs the human gate and a dual-control approver set where the tenant configures it."
                </p>
            </section>
            <section class="panel">
                <div class="ph"><span>"Adoption decision"</span><span class="muted">"kata.adopt"</span></div>
                <label class="field"><span>"Kata"</span>
                    <select aria-label="Adoption kata" prop:value=move || effective_kata_id(kata, katas) on:change=select_kata>
                        <option value="">"Selected kata"</option>
                        {move || katas.get().into_iter().map(|row| {
                            let id = kata_id(&row);
                            let title = text(&row, "title");
                            view! {
                                <option value=id.clone()>{format!("{title} · {}", short_id(Some(&id)))}</option>
                            }
                        }).collect_view()}
                    </select></label>
                <label class="field"><span>"Kata id"</span>
                    <input class="inp" aria-label="Adoption kata id" prop:value=move || form.kata_id.get()
                        on:input=move |event| form.kata_id.set(input_value(&event))/></label>
                <label class="field"><span>"Adoption note"</span>
                    <input class="inp" aria-label="Adoption note" prop:value=move || form.adopt_note.get()
                        on:input=move |event| form.adopt_note.set(input_value(&event))/></label>
                {(ctx.has_action("kata.adopt")).then(|| view! {
                    <button class="btn primary" on:click=adopt>"Adopt the kata"</button>
                })}
                {(!ctx.has_action("kata.adopt")).then(|| view! {
                    <p class="muted" role="note" data-testid="permission-absent">
                        "kata.adopt is not in this role's manifest, so an adoption decision cannot be recorded from here."
                    </p>
                })}
                <p class="muted">
                    "An adoption is recorded through kata.adopt and names the kata it decides; the server refuses a call that names no approved adoption gate."
                </p>
            </section>
        </div>
    }
    .into_any()
}

fn lessons_panel(
    form: Form,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    lesson: RwSignal<Option<Value>>,
) -> AnyView {
    let can_list = ctx.has_action("lessons.list");
    let lessons = RwSignal::new(Vec::<Value>::new());
    let lessons_error = RwSignal::new(Option::<String>::None);
    if can_list {
        Effect::new(move |_| {
            lessons.set(Vec::new());
            lessons_error.set(None);
            leptos::task::spawn_local(async move {
                let client = ctx.client();
                match read_all_rows(&client, "lessons.list", json!({"limit": 50})).await {
                    Ok(items) => lessons.set(items),
                    Err(error) => lessons_error.set(Some(format!(
                        "lessons.list refused: {}",
                        error_text(&error)
                    ))),
                }
            });
        });
    }
    let propose = move |_event: web_sys::MouseEvent| {
        let statement = form.statement.get().trim().to_owned();
        if statement.is_empty() {
            notice.set(Some("A lesson needs its statement".to_owned()));
            return;
        }
        let evidence: Vec<Value> = form
            .evidence
            .get()
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .filter_map(|line| {
                let (kind, id) = line.split_once(':')?;
                Some(json!({ "kind": kind.trim(), "id": id.trim() }))
            })
            .collect();
        if evidence.len() < 2 {
            notice.set(Some(
                "A lesson needs at least two distinct evidence refs (`kind:id` per line)"
                    .to_owned(),
            ));
            return;
        }
        run_action(
            ctx,
            "lessons.propose",
            json!({ "statement": statement, "evidence": evidence }),
            notice,
            move |output| lesson.set(Some(output)),
            "Lesson proposed.",
        );
    };
    let review = move |_event: web_sys::MouseEvent| {
        let id = form.lesson_id.get().trim().to_owned();
        if id.is_empty() {
            notice.set(Some("Name the lesson".to_owned()));
            return;
        }
        run_action(
            ctx,
            "lessons.review",
            json!({
                "lesson_id": id,
                "decision": form.decision.get(),
                "note": form.note.get(),
            }),
            notice,
            move |output| lesson.set(Some(output)),
            "Review recorded.",
        );
    };
    let promote = move |_event: web_sys::MouseEvent| {
        let id = form.lesson_id.get().trim().to_owned();
        if id.is_empty() {
            notice.set(Some("Name the lesson".to_owned()));
            return;
        }
        run_action(
            ctx,
            "lessons.promote",
            json!({ "lesson_id": id }),
            notice,
            move |output| lesson.set(Some(output)),
            "Lesson promoted to a source draft.",
        );
    };

    view! {
        <div class="grid-2" style="margin-top:12px">
            <section class="panel" data-testid="improve-lessons">
                <div class="ph"><span>"Propose a lesson"</span><span class="muted">"T8 · two independent refs"</span></div>
                <label class="field"><span>"Statement"</span>
                    <textarea class="inp" rows="3" aria-label="Lesson statement" prop:value=move || form.statement.get()
                        on:input=move |event| form.statement.set(area_value(&event))></textarea></label>
                <label class="field"><span>"Evidence — one `kind:id` per line (at least two)"</span>
                    <textarea class="inp" rows="3" aria-label="Lesson evidence" placeholder="card:00000000-0000-0000-0000-000000000000"
                        prop:value=move || form.evidence.get()
                        on:input=move |event| form.evidence.set(area_value(&event))></textarea></label>
                <button class="btn primary" on:click=propose>"Propose the lesson"</button>
                <div class="grid-2">
                    <label class="field"><span>"Lesson id"</span>
                        <input class="inp" aria-label="Lesson id" prop:value=move || form.lesson_id.get()
                            on:input=move |event| form.lesson_id.set(input_value(&event))/></label>
                    <label class="field"><span>"Decision"</span>
                        <select aria-label="Lesson decision" prop:value=move || form.decision.get()
                            on:change=move |event| form.decision.set(select_value(&event))>
                            <option value="approve">"approve"</option>
                            <option value="reject">"reject"</option>
                        </select></label>
                </div>
                <label class="field"><span>"Review note"</span>
                    <input class="inp" aria-label="Review note" prop:value=move || form.note.get()
                        on:input=move |event| form.note.set(input_value(&event))/></label>
                <div class="filterbar">
                    <button class="btn small" on:click=review>"Record the review"</button>
                    <button class="btn small" on:click=promote>"Promote"</button>
                </div>
                {if !can_list {
                    Some(view! {
                        <p class="muted">
                            "lessons.list is not in this role's manifest; the response of the write is the row this panel renders."
                        </p>
                    })
                } else { None }}
            </section>
            <section class="panel" data-testid="lessons-queue">
                <div class="ph"><span>"Lessons"</span><span class="muted">"lessons.list · newest first"</span></div>
                {move || match (lessons_error.get(), lessons.get()) {
                    (Some(error), _) => view! { <p class="notice" role="alert">{error}</p> }.into_any(),
                    (None, items) if items.is_empty() => view! {
                        <Empty message="No lesson is proposed or promoted yet.".to_owned()/>
                    }.into_any(),
                    (None, items) => view! {
                        <table class="table" data-testid="lessons-table">
                            <thead><tr><th>"Statement"</th><th>"State"</th><th class="n">"Independent"</th><th class="n">"Version"</th></tr></thead>
                            <tbody>
                                {items.into_iter().map(|row| view! {
                                    <tr>
                                        <td>{text(&row, "statement")}</td>
                                        <td><StatusPill status=text(&row, "state")/></td>
                                        <td class="n">{row.get("independent_count").and_then(Value::as_i64).unwrap_or(0).to_string()}</td>
                                        <td class="n">{row.get("version").and_then(Value::as_i64).unwrap_or(0).to_string()}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any(),
                }}
            </section>
            <section class="panel">
                <div class="ph"><span>"Last response"</span></div>
                {move || match lesson.get() {
                    None => view! { <Empty message="No lesson action in this session; propose one, or name an id to review or promote.".to_owned()/> }.into_any(),
                    Some(row) => view! {
                        <dl class="kv" data-testid="lesson-view">
                            <dt>"Lesson"</dt><dd class="mono">{short_id(Some(&text(&row, "id")))}</dd>
                            <dt>"Statement"</dt><dd>{text(&row, "statement")}</dd>
                            <dt>"State"</dt><dd><StatusPill status=text(&row, "state")/></dd>
                            <dt>"Independent refs"</dt><dd>{row.get("independent_count").and_then(Value::as_i64).unwrap_or(0).to_string()}</dd>
                        </dl>
                    }.into_any(),
                }}
            </section>
        </div>
    }
    .into_any()
}
