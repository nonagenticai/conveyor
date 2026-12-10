//! Per-tenant content service endpoints (M5T P6) — where each service's calls go.
//!
//! One row per tenant-registrable service (`inference`, `tts`, `asr`, `image_gen`, `video_gen`,
//! `laya`). The destination is ordinary configuration and is shown; the credential is
//! write-only. Saving with a blank credential leaves the sealed `<service>.token` untouched, so a
//! tenant can change the address without re-entering the secret. "Use platform default" removes
//! the tenant row and its sealed credential together. The server enforces the role
//! (`tenants:write`); this screen only puts the form in front of it.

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

    let save = {
        let service = service.clone();
        let refresh = refresh;
        move |_| {
            let ctx = ctx;
            let service = service.clone();
            let refresh = refresh.clone();
            let url = destination.get_untracked().trim().to_owned();
            let secret = credential.get_untracked();
            leptos::task::spawn_local(async move {
                let mut input = json!({ "service": service, "destination_url": url });
                if !secret.trim().is_empty() {
                    input["credential"] = Value::String(secret);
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
                <div class="filterbar">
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
