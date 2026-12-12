//! Per-tenant content service endpoints (M5T P6) — where each service's calls go.
//!
//! One row per tenant-registrable service (`inference`, `tts`, `asr`, `image_gen`, `video_gen`,
//! `vlm`, `ocr`, `laya`). The destination is ordinary configuration and is shown; the credential
//! is write-only. Saving with a blank credential leaves the sealed `<service>.token` untouched,
//! so a tenant can change the address without re-entering the secret. `video_gen` also carries
//! its provider dialect and model (conveyor#2106). "Use platform default" removes the tenant row
//! and its sealed credential together. The server enforces the role (`tenants:write`); this
//! screen only puts the form in front of it.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, InvokeOptions};
use crate::components::{ErrorPanel, Planned};
use crate::state::AppCtx;

/// One `service_endpoint.get`-shaped row from `service_endpoint.list`.
#[derive(Clone, Debug, Default, Deserialize)]
struct ServiceRow {
    service: String,
    #[serde(default)]
    source: String,
    /// Set for the `tenant` and `env` legs; never invented by the screen.
    #[serde(default)]
    resolved_url: Option<String>,
    #[serde(default)]
    credential_present: bool,
    /// The verified platform default the server advertises; absent where none is verified.
    #[serde(default)]
    platform_default_url: Option<String>,
    /// The closed provider settings registered with the destination (conveyor#2030).
    #[serde(default)]
    settings: Option<Value>,
}

/// The typed answer `service_endpoint.test` returns (conveyor#2030).
#[derive(Clone, Debug, Default)]
struct ProbeResult {
    state: String,
    status_class: Option<String>,
    http_status: Option<u64>,
    latency_ms: Option<i64>,
    detail: Option<String>,
}

impl ProbeResult {
    fn parse(output: &Value) -> ProbeResult {
        ProbeResult {
            state: output["state"].as_str().unwrap_or("unknown").to_owned(),
            status_class: output["status_class"].as_str().map(str::to_owned),
            http_status: output["http_status"].as_u64(),
            latency_ms: output["latency_ms"].as_i64(),
            detail: output["detail"].as_str().map(str::to_owned),
        }
    }

    fn summary(&self) -> String {
        let mut text = self.state.clone();
        if let Some(class) = &self.status_class {
            text.push_str(&format!(" · {class}"));
        }
        if let Some(code) = self.http_status {
            text.push_str(&format!(" · HTTP {code}"));
        }
        if let Some(ms) = self.latency_ms {
            text.push_str(&format!(" · {ms} ms"));
        }
        if let Some(detail) = &self.detail {
            text.push_str(&format!(" — {detail}"));
        }
        text
    }
}

/// The stored settings as a stable `key=value, ...` line (keys sorted by the server's object).
fn settings_text(settings: &Option<Value>) -> String {
    match settings {
        Some(Value::Object(map)) if !map.is_empty() => map
            .iter()
            .map(|(key, value)| format!("{key}={}", value.as_str().unwrap_or_default()))
            .collect::<Vec<_>>()
            .join(", "),
        _ => "none".to_owned(),
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.filter(|text| !text.trim().is_empty())
}

/// The screen's label for one service key. The server's list decides membership; this only
/// makes the row readable.
fn service_label(service: &str) -> String {
    match service {
        "inference" => "Inference",
        "tts" => "Text to speech",
        "asr" => "Transcription",
        "image_gen" => "Image generation",
        "video_gen" => "Video generation",
        "vlm" => "Vision",
        "ocr" => "OCR",
        "laya" => "Laya",
        other => other,
    }
    .to_owned()
}

fn source_of(row: &ServiceRow) -> String {
    if row.source.trim().is_empty() {
        "unconfigured".to_owned()
    } else {
        row.source.clone()
    }
}

/// What the row shows as its destination: the tenant/env URL when one resolved, else the
/// server's platform hint, else the typed refusal.
fn current_url(row: &ServiceRow) -> String {
    non_empty(row.resolved_url.clone())
        .or_else(|| non_empty(row.platform_default_url.clone()))
        .unwrap_or_else(|| "unconfigured".to_owned())
}

/// `service_endpoint.list` returns the rows, either as a page (`items`), a `rows` list or a
/// bare array. The fields are the `get` shape the spec fixes.
fn parse_rows(output: Value) -> Result<Vec<ServiceRow>, ApiError> {
    let items = match output {
        Value::Array(items) => items,
        object => ["items", "rows", "services"]
            .iter()
            .find_map(|key| object.get(*key).and_then(Value::as_array).cloned())
            .unwrap_or_default(),
    };
    serde_json::from_value(Value::Array(items))
        .map_err(|error| ApiError::Network(format!("service endpoints: {error}")))
}

fn load(ctx: AppCtx) -> LocalResource<Result<Vec<ServiceRow>, ApiError>> {
    LocalResource::new(move || async move {
        let _tenant = ctx.tenant.get();
        let output = ctx
            .client()
            .invoke("service_endpoint.list", json!({}), InvokeOptions::default())
            .await?
            .output;
        parse_rows(output)
    })
}

fn input_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

#[component]
fn EndpointEditor(
    row: ServiceRow,
    refresh: Callback<()>,
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let service = row.service.clone();
    let label = service_label(&row.service);
    let source = source_of(&row);
    let current = current_url(&row);
    let credential_present = row.credential_present;
    let platform_hint = non_empty(row.platform_default_url.clone());
    let initial = non_empty(row.resolved_url.clone())
        .or_else(|| non_empty(row.platform_default_url.clone()))
        .unwrap_or_default();
    let destination = RwSignal::new(initial);
    let credential = RwSignal::new(String::new());
    let can_write = ctx.has_action("service_endpoint.set");
    let can_reset = ctx.has_action("service_endpoint.delete");
    let can_probe = ctx.has_action("service_endpoint.test");
    let stored_settings = row.settings.clone();
    let settings_shown = settings_text(&stored_settings);
    let probe = RwSignal::new(Option::<ProbeResult>::None);
    let defines_voice = service == "tts";
    let defines_model = service != "laya";
    // The video destination names its provider dialect (conveyor#2106); the server refuses a
    // value outside the closed set by name, so the input lists the accepted values.
    let defines_provider = service == "video_gen";
    let initial_setting = |key: &str| {
        stored_settings
            .as_ref()
            .and_then(|settings| settings.get(key))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let provider = RwSignal::new(initial_setting("provider"));
    let voice = RwSignal::new(initial_setting("voice"));
    let model = RwSignal::new(initial_setting("model"));

    let save = {
        let service = service.clone();
        let refresh = refresh;
        move |_| {
            let ctx = ctx;
            let service = service.clone();
            let refresh = refresh.clone();
            let url = destination.get_untracked().trim().to_owned();
            let secret = credential.get_untracked();
            let mut settings = serde_json::Map::new();
            if defines_provider {
                let value = provider.get_untracked();
                if !value.trim().is_empty() {
                    settings.insert("provider".to_owned(), Value::String(value));
                }
            }
            if defines_voice {
                let value = voice.get_untracked();
                if !value.trim().is_empty() {
                    settings.insert("voice".to_owned(), Value::String(value));
                }
            }
            if defines_model {
                let value = model.get_untracked();
                if !value.trim().is_empty() {
                    settings.insert("model".to_owned(), Value::String(value));
                }
            }
            leptos::task::spawn_local(async move {
                let mut input = json!({ "service": service, "destination_url": url });
                if !secret.trim().is_empty() {
                    input["credential"] = Value::String(secret);
                }
                if !settings.is_empty() {
                    input["settings"] = Value::Object(settings);
                }
                match ctx
                    .invoke("service_endpoint.set", input, InvokeOptions::default())
                    .await
                {
                    Ok(_) => {
                        credential.set(String::new());
                        notice.set(Some(
                            "Saved. The next call to this service uses this destination.".into(),
                        ));
                        refresh.run(());
                    }
                    Err(error) => notice.set(Some(error.to_string())),
                }
            });
        }
    };

    let run_probe = {
        let service = service.clone();
        move |_| {
            let ctx = ctx;
            let service = service.clone();
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke(
                        "service_endpoint.test",
                        json!({ "service": service }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Ok(result) => probe.set(Some(ProbeResult::parse(&result.output))),
                    Err(error) => probe.set(Some(ProbeResult {
                        state: "error".to_owned(),
                        detail: Some(error.to_string()),
                        ..ProbeResult::default()
                    })),
                }
            });
        }
    };

    let clear_credential = {
        let service = service.clone();
        let refresh = refresh;
        move |_| {
            let ctx = ctx;
            let service = service.clone();
            let refresh = refresh.clone();
            let url = destination.get_untracked().trim().to_owned();
            if url.is_empty() {
                return;
            }
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke(
                        "service_endpoint.set",
                        json!({
                            "service": service,
                            "destination_url": url,
                            "clear_credential": true,
                        }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Ok(_) => {
                        notice.set(Some(
                            "Credential cleared. The destination is unchanged.".into(),
                        ));
                        refresh.run(());
                    }
                    Err(error) => notice.set(Some(error.to_string())),
                }
            });
        }
    };

    let reset = {
        let service = service.clone();
        let refresh = refresh;
        move |_| {
            let ctx = ctx;
            let service = service.clone();
            let refresh = refresh.clone();
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke(
                        "service_endpoint.delete",
                        json!({ "service": service }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Ok(_) => {
                        notice.set(Some(
                            "Reset. The tenant row and its sealed credential are gone.".into(),
                        ));
                        refresh.run(());
                    }
                    Err(error) => notice.set(Some(error.to_string())),
                }
            });
        }
    };

    let url_id = format!("service-{service}-url");
    let credential_id = format!("service-{service}-credential");
    let id_url = url_id.clone();
    let id_credential = credential_id.clone();

    view! {
        <div
            class="panel stack"
            data-testid="service-row"
            data-service=service.clone()
            data-source=source.clone()
        >
            <div class="filterbar">
                <h2>{label}</h2>
                <span class="mono" data-testid="source-badge" data-source=source.clone()>
                    {source.clone()}
                </span>
            </div>
            <p class="muted mono" data-testid="resolved-url" data-url=current.clone()>
                {current.clone()}
            </p>
            {platform_hint.map(|url| view! {
                <p class="muted" data-testid="platform-hint">
                    "Platform default: " <span class="mono">{url}</span>
                </p>
            })}
            <p class="muted" data-testid="credential-badge">
                {if credential_present { "credential set" } else { "no credential set" }}
            </p>
            <p class="muted mono" data-testid="settings" data-settings=settings_shown.clone()>
                {format!("Settings: {}", settings_shown.clone())}
            </p>
            {move || probe.get().map(|result| view! {
                <p class="muted" data-testid="probe-result" data-state=result.state.clone()>
                    {result.summary()}
                </p>
            })}
            {can_write.then(|| view! {
                <div class="field">
                    <label for=id_url.clone()>"Destination URL"</label>
                    <input
                        id=id_url
                        data-testid="destination"
                        type="url"
                        autocomplete="off"
                        placeholder="https://service.example/v1"
                        prop:value=move || destination.get()
                        on:input=move |event| destination.set(input_value(&event))
                    />
                </div>
                <div class="field">
                    <label for=id_credential.clone()>"Credential (write-only)"</label>
                    <input
                        id=id_credential
                        data-testid="credential"
                        type="password"
                        autocomplete="off"
                        placeholder=if credential_present {
                            "leave blank to keep the current credential"
                        } else {
                            "the service's token"
                        }
                        prop:value=move || credential.get()
                        on:input=move |event| credential.set(input_value(&event))
                    />
                </div>
                {defines_provider.then(|| view! {
                    <div class="field">
                        <label for=format!("service-{service}-provider")>"Provider"</label>
                        <input
                            id=format!("service-{service}-provider")
                            data-testid="setting-provider"
                            type="text"
                            autocomplete="off"
                            list="video-provider-dialects"
                            placeholder="kling, runway, veo, sora or seedance"
                            prop:value=move || provider.get()
                            on:input=move |event| provider.set(input_value(&event))
                        />
                        <datalist id="video-provider-dialects">
                            <option value="kling"></option>
                            <option value="runway"></option>
                            <option value="veo"></option>
                            <option value="sora"></option>
                            <option value="seedance"></option>
                        </datalist>
                    </div>
                })}
                {defines_voice.then(|| view! {
                    <div class="field">
                        <label for=format!("service-{service}-voice")>"Voice"</label>
                        <input
                            id=format!("service-{service}-voice")
                            data-testid="setting-voice"
                            type="text"
                            autocomplete="off"
                            placeholder="the provider's voice key"
                            prop:value=move || voice.get()
                            on:input=move |event| voice.set(input_value(&event))
                        />
                    </div>
                })}
                {defines_model.then(|| view! {
                    <div class="field">
                        <label for=format!("service-{service}-model")>"Model"</label>
                        <input
                            id=format!("service-{service}-model")
                            data-testid="setting-model"
                            type="text"
                            autocomplete="off"
                            placeholder="the provider's model key"
                            prop:value=move || model.get()
                            on:input=move |event| model.set(input_value(&event))
                        />
                    </div>
                })}
                <div class="filterbar">
                    {can_probe.then(|| view! {
                        <button class="btn" data-testid="probe" on:click=run_probe>
                            "Test"
                        </button>
                    })}
                    <button
                        class="btn primary"
                        data-testid="save"
                        disabled=move || destination.get().trim().is_empty()
                        on:click=save
                    >
                        "Save"
                    </button>
                    {can_reset.then(|| view! {
                        <button class="btn" data-testid="reset" on:click=reset>
                            "Use platform default"
                        </button>
                    })}
                    {credential_present.then(|| view! {
                        <button
                            class="btn"
                            data-testid="clear-credential"
                            disabled=move || destination.get().trim().is_empty()
                            on:click=clear_credential
                        >
                            "Clear credential"
                        </button>
                    })}
                </div>
            })}
        </div>
    }
}

#[component]
pub fn Services() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let data = load(ctx);
    let retry = Callback::new(move |_| data.refetch());
    let refresh = Callback::new(move |_| data.refetch());
    let notice = RwSignal::new(Option::<String>::None);

    view! {
        <section class="screen">
            {move || {
                if !ctx.has_action("service_endpoint.list") {
                    return view! {
                        <Planned
                            title="Services are planned".to_owned()
                            detail="service_endpoint.list is not in this role's manifest.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <header class="screen-head">
                        <div>
                            <h1>"Services"</h1>
                            <p class="muted">
                                "Where this tenant's content tool calls go. Each destination is ordinary configuration; credentials are sealed and never shown again."
                            </p>
                        </div>
                        <div class="filterbar">
                            <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
                        </div>
                    </header>
                    {move || notice.get().map(|message| view! {
                        <div class="panel notice" role="status" data-testid="notice">
                            <p>{message}</p>
                        </div>
                    })}
                    {move || match data.get() {
                        None => view! { <p class="muted">"Loading the services…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                        Some(Ok(rows)) => {
                            if rows.is_empty() {
                                return view! {
                                    <p class="muted">"No registrable services are available to this tenant."</p>
                                }
                                .into_any();
                            }
                            view! {
                                <div class="stack">
                                    {rows.into_iter().map(|row| {
                                        let refresh = refresh.clone();
                                        view! {
                                            <EndpointEditor row=row refresh=refresh notice=notice/>
                                        }
                                    }).collect_view()}
                                </div>
                            }
                            .into_any()
                        }
                    }}
                }
                .into_any()
            }}
        </section>
    }
}
