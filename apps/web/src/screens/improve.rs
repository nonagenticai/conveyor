//! Improve — the kata, the coach's path and the lesson lifecycle (SPEC_V2 §10.5.4; T18-4, #565).
//!
//! Every write is an existing action: `kata.open|get|observe|analyse|hypothesise|propose|measure|
//! adopt`, `coach.triage|remedy|escalate` and `lessons.propose|review|promote`. The kata's
//! unmeasurable refusal is the server's own `422 kata_not_measurable`, shown with its sentence —
//! the screen never pre-empts or rewrites it.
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
use crate::components::{Empty, StatusPill, short_id};
use crate::state::AppCtx;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Kata,
    Coach,
    Lessons,
}

const TABS: [(Tab, &str); 3] = [
    (Tab::Kata, "Kata"),
    (Tab::Coach, "Coach"),
    (Tab::Lessons, "Lessons"),
];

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

fn text(row: &Value, key: &str) -> String {
    row.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| "—".to_owned())
}

fn error_text(error: &ApiError) -> String {
    match error {
        ApiError::Invalid { detail, errors } if !errors.is_empty() => {
            let fields: Vec<String> = errors
                .iter()
                .map(|error| format!("{}: {} [{}]", error.field, error.detail, error.code))
                .collect();
            format!("{detail} · {}", fields.join(" · "))
        }
        other => other.to_string(),
    }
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
    let lesson = RwSignal::new(Option::<Value>::None);
    let interruption = RwSignal::new(Option::<Value>::None);
    let form = Form::new();

    view! {
        <section class="screen" aria-labelledby="improve-title">
            {move || {
                view! {
                    <header class="screen-head">
                        <div>
                            <h1 id="improve-title">"Improve"</h1>
                            <p class="muted">
                                "the coach's interruption path, the kata that measures a systemic finding, and the lesson that carries it. A kata opens only with a named instrument and a success threshold; the server's refusal is shown with its own sentence."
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
                        Tab::Kata => kata_panel(form, ctx, notice, kata),
                        Tab::Coach => coach_panel(form, ctx, notice, interruption),
                        Tab::Lessons => lessons_panel(form, ctx, notice, lesson),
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
                // eval — the pre-#1187 payload, byte for byte: the server defaults the kind.
                insert_optional(&mut payload, "instrument_version_id", form.instrument.get());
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
            move |output| kata.set(Some(output)),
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
                    kata.set(Some(invocation.output));
                }
                Err(error) => notice.set(Some(format!("kata.get refused: {}", error_text(&error)))),
            }
        });
    };

    view! {
        <div class="grid-2" style="margin-top:12px">
            <section class="panel" data-testid="improve-kata">
                <div class="ph"><span>"Open a kata"</span><span class="muted">"T5 · the instrument and threshold are required"</span></div>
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
                    }.into_any(),
                }}
                {if ctx.has_action("kata.open") {
                    Some(view! {
                        <button class="btn primary" on:click=open>"Open the kata"</button>
                    })
                } else {
                    Some(view! {
                        <p class="muted" role="note" data-testid="permission-absent">
                            "kata.open is not in this role's manifest, so the kata cannot be opened from here."
                        </p>
                    })
                }}
                <p class="muted">
                    "The instrument kind selects the fields: an eval version and its threshold, a benchmark suite pin on the test split, or a contract tool and its threshold text."
                </p>
                <p class="muted">
                    "Switch the active tenant to kata first: the kata row and every Get are written there, and the caller must hold that tenant's membership. The target tenant is the tenant it coaches — a pinned reference the kata never writes in."
                </p>
                <p class="muted">
                    "Without a named instrument and a success threshold the server refuses with 422 kata_not_measurable and names every missing piece; nothing is written."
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
                        <Empty message="No kata read in this session. kata.list exists but is not wired into this panel, so the screen takes the id the open response or the board names.".to_owned()/>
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
                match ctx
                    .invoke("coach.list", json!({"limit": 50}), InvokeOptions::default())
                    .await
                {
                    Ok(invocation) => {
                        let items = invocation
                            .output
                            .get("items")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        queue.set(items);
                    }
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
                {if ctx.has_action("coach.triage") {
                    Some(view! {
                        <button class="btn small" on:click=triage>"Triage"</button>
                    })
                } else {
                    Some(view! {
                        <p class="muted" role="note" data-testid="permission-absent">
                            "coach.triage is not in this role's manifest, so the interruption cannot be triaged from here."
                        </p>
                    })
                }}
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
                    Some(row) => view! {
                        <dl class="kv" data-testid="interruption-view">
                            <dt>"Interruption"</dt><dd class="mono">{short_id(Some(&text(&row, "id")))}</dd>
                            <dt>"Coach card"</dt><dd class="mono">{short_id(Some(&text(&row, "coach_card_id")))}</dd>
                            <dt>"Class"</dt><dd>{text(&row, "triage_class")}</dd>
                            <dt>"State"</dt><dd><StatusPill status=text(&row, "state")/></dd>
                        </dl>
                    }.into_any(),
                }}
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
                match ctx
                    .invoke(
                        "lessons.list",
                        json!({"limit": 50}),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Ok(invocation) => {
                        let items = invocation
                            .output
                            .get("items")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        lessons.set(items);
                    }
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
