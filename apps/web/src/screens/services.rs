//! Tenant service registration (conveyor#3209 P3; contract `docs/contracts/tenant-services/v1`).
//!
//! Every canonical service is BYO: `llm_small`, `llm_medium`, `llm_large`, `decision_model`,
//! the model services and the two strata rows, grouped in the contract's four groups. There is
//! no platform model fallback and no environment default for a model service — a missing row is
//! the typed `unconfigured` state. A missing `strata_rag`/`strata_ingest` row uses the
//! deployment's `standard_dependency`; its tenant override is optional.
//!
//! The provider/format choices, required fields and closed settings come from the frozen
//! catalogue compiled in by [`crate::services_model`]. The token is write-only end to end: the
//! screen only reads `token_present`, the token input starts blank, a blank save preserves the
//! stored token, Clear token sends `clear_token: true`, and Clear deletes the registration.

use std::collections::{BTreeMap, HashMap};

use leptos::prelude::*;
use serde_json::json;
use wasm_bindgen::JsCast;

use crate::api::{ApiError, InvokeOptions};
use crate::components::{ErrorPanel, Planned};
use crate::services_model::{
    Catalogue, ProbeResult, ServiceDraft, ServiceSpec, ServiceView, can_clear_token, can_save,
    initial_draft, setting_label, settings_summary, test_input, ui_groups, write_input,
};
use crate::state::AppCtx;

fn input_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

fn select_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok())
        .map(|select| select.value())
        .unwrap_or_default()
}

fn draft_untracked(
    destination: RwSignal<String>,
    provider: RwSignal<String>,
    api_format: RwSignal<String>,
    model: RwSignal<String>,
    token: RwSignal<String>,
    settings: &[(String, RwSignal<String>)],
) -> ServiceDraft {
    ServiceDraft {
        destination_url: destination.get_untracked(),
        provider: provider.get_untracked(),
        api_format: api_format.get_untracked(),
        model: model.get_untracked(),
        token: token.get_untracked(),
        settings: settings
            .iter()
            .map(|(key, signal)| (key.clone(), signal.get_untracked()))
            .collect(),
    }
}

fn draft_tracked(
    destination: RwSignal<String>,
    provider: RwSignal<String>,
    api_format: RwSignal<String>,
    model: RwSignal<String>,
    token: RwSignal<String>,
    settings: &[(String, RwSignal<String>)],
) -> ServiceDraft {
    ServiceDraft {
        destination_url: destination.get(),
        provider: provider.get(),
        api_format: api_format.get(),
        model: model.get(),
        token: token.get(),
        settings: settings
            .iter()
            .map(|(key, signal)| (key.clone(), signal.get()))
            .collect(),
    }
}

fn load(ctx: AppCtx) -> LocalResource<Result<Vec<ServiceView>, ApiError>> {
    LocalResource::new(move || async move {
        let _tenant = ctx.tenant.get();
        let output = ctx
            .client()
            .invoke("service_endpoint.list", json!({}), InvokeOptions::default())
            .await?
            .output;
        ServiceView::from_list_output(&output).map_err(ApiError::Network)
    })
}

#[component]
fn EndpointEditor(
    spec: ServiceSpec,
    row: ServiceView,
    probe_definitions: BTreeMap<String, String>,
    refresh: Callback<()>,
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let service = spec.key.clone();
    let label = spec.label.clone();
    let strata = spec.is_strata();
    let source = row.source_value(&spec);
    let source_is_standard = source == "standard_dependency";
    let token_present = row.token_present;
    let settings_shown = settings_summary(row.settings.as_ref());
    let initial = initial_draft(&spec, &row);
    let destination_initial = initial.destination_url.clone();

    let destination = RwSignal::new(initial.destination_url.clone());
    let provider = RwSignal::new(initial.provider.clone());
    let api_format = RwSignal::new(initial.api_format.clone());
    let model = RwSignal::new(initial.model.clone());
    let token = RwSignal::new(String::new());

    let setting_fields: Vec<(String, RwSignal<String>, bool)> = spec
        .settings_schema
        .properties
        .iter()
        .map(|(key, property)| {
            let initial_value = initial.settings.get(key).cloned().unwrap_or_default();
            (
                key.clone(),
                RwSignal::new(initial_value),
                property.kind == "integer",
            )
        })
        .collect();
    let setting_signals: Vec<(String, RwSignal<String>)> = setting_fields
        .iter()
        .map(|(key, signal, _)| (key.clone(), *signal))
        .collect();

    let has_provider = spec.has_provider();
    let provider_is_closed = spec.provider_is_closed();
    let provider_choices = spec.provider_choices().to_vec();
    let provider_label = spec
        .provider_label
        .clone()
        .unwrap_or_else(|| "Provider".to_owned());
    let formats = spec.formats.clone();
    let has_model = spec.has_model();
    let token_required = spec.token_required();
    let token_placeholder = if token_present {
        "token present — leave blank to keep".to_owned()
    } else if token_required {
        "token required on first save".to_owned()
    } else {
        "token (optional)".to_owned()
    };

    let can_write = ctx.has_action("service_endpoint.set");
    let can_reset = ctx.has_action("service_endpoint.delete");
    let can_probe = ctx.has_action("service_endpoint.test");
    let probe = RwSignal::new(Option::<ProbeResult>::None);

    let settings_save = setting_signals.clone();
    let spec_save = spec.clone();
    let save = move |_| {
        let ctx = ctx;
        let spec = spec_save.clone();
        let draft = draft_untracked(
            destination,
            provider,
            api_format,
            model,
            token,
            &settings_save,
        );
        let input = write_input(&spec, &draft, false);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("service_endpoint.set", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    token.set(String::new());
                    notice.set(Some(
                        "Saved. The next call to this service uses this registration.".into(),
                    ));
                    refresh.run(());
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };

    let settings_probe = setting_signals.clone();
    let spec_probe = spec.clone();
    let run_probe = move |_| {
        let ctx = ctx;
        let spec = spec_probe.clone();
        let draft = draft_untracked(
            destination,
            provider,
            api_format,
            model,
            token,
            &settings_probe,
        );
        let input = test_input(&spec, &draft);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("service_endpoint.test", input, InvokeOptions::default())
                .await
            {
                Ok(result) => probe.set(Some(ProbeResult::parse(&result.output))),
                Err(error) => probe.set(Some(ProbeResult::error(error.to_string()))),
            }
        });
    };

    let settings_clear_token = setting_signals.clone();
    let spec_clear_token = spec.clone();
    let clear_token_click = move |_| {
        let ctx = ctx;
        let spec = spec_clear_token.clone();
        let draft = draft_untracked(
            destination,
            provider,
            api_format,
            model,
            token,
            &settings_clear_token,
        );
        let input = write_input(&spec, &draft, true);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("service_endpoint.set", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    token.set(String::new());
                    notice.set(Some(
                        "Stored token cleared. The destination is unchanged.".into(),
                    ));
                    refresh.run(());
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };

    let clear = {
        let service = service.clone();
        move |_| {
            let ctx = ctx;
            let service = service.clone();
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
                        token.set(String::new());
                        notice.set(Some("Cleared. The tenant registration is removed.".into()));
                        refresh.run(());
                    }
                    Err(error) => notice.set(Some(error.to_string())),
                }
            });
        }
    };

    let settings_save_disabled = setting_signals.clone();
    let spec_save_disabled = spec.clone();
    let save_disabled = move || {
        let draft = draft_tracked(
            destination,
            provider,
            api_format,
            model,
            token,
            &settings_save_disabled,
        );
        !can_save(&spec_save_disabled, &draft)
    };

    let settings_clear_disabled = setting_signals.clone();
    let spec_clear_disabled = spec.clone();
    let row_clear_disabled = row.clone();
    let clear_token_disabled = move || {
        let draft = draft_tracked(
            destination,
            provider,
            api_format,
            model,
            token,
            &settings_clear_disabled,
        );
        !can_clear_token(&spec_clear_disabled, &row_clear_disabled, &draft)
    };

    let destination_id = format!("service-{service}-destination");
    let provider_id = format!("service-{service}-provider");
    let format_id = format!("service-{service}-format");
    let model_id = format!("service-{service}-model");
    let token_id = format!("service-{service}-token");

    view! {
        <div
            class="panel stack"
            data-testid="service-row"
            data-service=service.clone()
            data-source=source.clone()
        >
            <div class="filterbar">
                <h3>{label.clone()}</h3>
                <span class="mono" data-testid="source-badge" data-source=source.clone()>
                    {source.clone()}
                </span>
            </div>
            {strata.then(|| view! {
                <p class="muted" data-testid="standard-dependency-note">
                    {if source_is_standard {
                        "Standard dependency — no tenant override is registered; the deployment's standard dependency is used."
                    } else {
                        "Tenant override active; Clear removes it and restores the standard dependency."
                    }}
                </p>
            })}
            <p
                class="muted"
                data-testid="token-status"
                data-token-present=if token_present { "true" } else { "false" }
            >
                {if token_present { "token present" } else { "no token present" }}
            </p>
            <p class="muted mono" data-testid="settings" data-settings=settings_shown.clone()>
                {format!("Settings: {}", settings_shown.clone())}
            </p>
            {move || probe.get().map(|result| {
                let state = result.state.clone();
                let summary = result.summary();
                let probe_source = result.source.clone();
                let definition = probe_definitions.get(&result.state).cloned();
                view! {
                    <p
                        class="muted"
                        data-testid="probe-result"
                        data-state=state
                        data-source=probe_source
                    >
                        <span class="mono">{summary}</span>
                        {definition.map(|text| view! { <span>{format!(" — {text}")}</span> })}
                    </p>
                }
            })}

            {can_write.then(|| {
                let settings_view = setting_fields.clone();
                let provider_choices_view = provider_choices.clone();
                let formats_view = formats.clone();
                let provider_label_view = provider_label.clone();
                let service_for_settings = service.clone();
                view! {
                    <div class="field">
                        <label for=destination_id.clone()>
                            {if strata { "Destination URL (optional override)" } else { "Destination URL" }}
                        </label>
                        <input
                            id=destination_id.clone()
                            data-testid="destination"
                            type="url"
                            autocomplete="off"
                            placeholder="https://provider.example/v1"
                            prop:value=move || destination.get()
                            on:input=move |event| destination.set(input_value(&event))
                        />
                    </div>
                    {has_provider.then(|| {
                        let id = provider_id.clone();
                        let label_text = provider_label_view.clone();
                        if provider_is_closed {
                            let choices = provider_choices_view.clone();
                            view! {
                                <div class="field">
                                    <label for=id.clone()>{label_text}</label>
                                    <select
                                        id=id
                                        data-testid="provider"
                                        prop:value=move || provider.get()
                                        on:change=move |event| provider.set(select_value(&event))
                                    >
                                        <option value="">"Choose provider"</option>
                                        {choices.iter().map(|choice| view! {
                                            <option value=choice.clone()>{choice.clone()}</option>
                                        }).collect_view()}
                                    </select>
                                </div>
                            }
                            .into_any()
                        } else {
                            view! {
                                <div class="field">
                                    <label for=id.clone()>{label_text.clone()}</label>
                                    <input
                                        id=id
                                        data-testid="provider"
                                        type="text"
                                        autocomplete="off"
                                        placeholder=label_text
                                        prop:value=move || provider.get()
                                        on:input=move |event| provider.set(input_value(&event))
                                    />
                                </div>
                            }
                            .into_any()
                        }
                    })}
                    <div class="field">
                        <label for=format_id.clone()>"API format"</label>
                        <select
                            id=format_id.clone()
                            data-testid="format"
                            prop:value=move || api_format.get()
                            on:change=move |event| api_format.set(select_value(&event))
                        >
                            {formats_view.iter().map(|format| view! {
                                <option value=format.clone()>{format.clone()}</option>
                            }).collect_view()}
                        </select>
                    </div>
                    {has_model.then(|| view! {
                        <div class="field">
                            <label for=model_id.clone()>"Model"</label>
                            <input
                                id=model_id.clone()
                                data-testid="model"
                                type="text"
                                autocomplete="off"
                                placeholder="the provider's model key"
                                prop:value=move || model.get()
                                on:input=move |event| model.set(input_value(&event))
                            />
                        </div>
                    })}
                    {settings_view.iter().map(|(key, signal, integer)| {
                        let key = key.clone();
                        let signal = *signal;
                        let input_id = format!("service-{service_for_settings}-setting-{key}");
                        let test_id = format!("setting-{key}");
                        let field_label = setting_label(&key);
                        let input_type = if *integer { "number" } else { "text" };
                        view! {
                            <div class="field">
                                <label for=input_id.clone()>{field_label}</label>
                                <input
                                    id=input_id
                                    data-testid=test_id
                                    type=input_type
                                    autocomplete="off"
                                    prop:value=move || signal.get()
                                    on:input=move |event| signal.set(input_value(&event))
                                />
                            </div>
                        }
                    }).collect_view()}
                    <div class="field">
                        <label for=token_id.clone()>"Token (write-only)"</label>
                        <input
                            id=token_id.clone()
                            data-testid="token"
                            type="password"
                            autocomplete="off"
                            placeholder=token_placeholder.clone()
                            prop:value=move || token.get()
                            on:input=move |event| token.set(input_value(&event))
                        />
                    </div>
                }
                .into_any()
            })}

            {(!can_write).then(|| view! {
                <div class="stack" data-testid="readonly-summary">
                    <p class="muted" data-testid="destination-current">
                        "Destination: "
                        <span class="mono">
                            {if destination_initial.is_empty() {
                                "unconfigured".to_owned()
                            } else {
                                destination_initial.clone()
                            }}
                        </span>
                    </p>
                    {has_provider.then(|| view! {
                        <p class="muted">"Provider: " <span class="mono">{provider_label.clone()}</span></p>
                    })}
                    {has_model.then(|| view! {
                        <p class="muted">"Model: " <span class="mono">{model.get()}</span></p>
                    })}
                </div>
            })}

            {(can_probe || can_write || can_reset).then(|| view! {
                <div class="filterbar">
                    {can_probe.then(|| view! {
                        <button class="btn" data-testid="probe" on:click=run_probe>
                            "Test"
                        </button>
                    })}
                    {can_write.then(|| view! {
                        <button
                            class="btn primary"
                            data-testid="save"
                            disabled=move || save_disabled()
                            on:click=save
                        >
                            "Save"
                        </button>
                    })}
                    {(can_write && token_present).then(|| view! {
                        <button
                            class="btn"
                            data-testid="clear-token"
                            disabled=move || clear_token_disabled()
                            on:click=clear_token_click
                        >
                            "Clear token"
                        </button>
                    })}
                    {can_reset.then(|| view! {
                        <button class="btn" data-testid="clear" on:click=clear>
                            "Clear"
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
    let catalogue = std::sync::Arc::new(Catalogue::load());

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
                let catalogue = catalogue.clone();
                view! {
                    <header class="screen-head">
                        <div>
                            <h1>"Services"</h1>
                            <p class="muted">
                                "Register where this tenant's model and tool calls go. Every service is BYO: calls use only the registration you save here. Tokens are write-only and are never shown again."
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
                            let mut by_key: HashMap<String, ServiceView> = rows
                                .into_iter()
                                .map(|row| (row.service.clone(), row))
                                .collect();
                            let probe_definitions = catalogue.probe_state_definitions.clone();
                            let groups = ui_groups(catalogue.as_ref()).into_iter().map(|group| {
                                let items = group
                                    .services
                                    .into_iter()
                                    .map(|spec| {
                                        let view_row = by_key
                                            .remove(&spec.key)
                                            .unwrap_or_else(|| ServiceView::default_for(&spec));
                                        (spec, view_row)
                                    })
                                    .collect::<Vec<_>>();
                                (group.id, group.title, items)
                            }).collect::<Vec<_>>();
                            view! {
                                <div class="stack" data-testid="service-groups">
                                    {groups.into_iter().map(|(group_id, title, items)| {
                                        let probe_definitions = probe_definitions.clone();
                                        view! {
                                            <section
                                                class="stack"
                                                data-testid="service-group"
                                                data-group=group_id
                                            >
                                                <h2>{title}</h2>
                                                {items.into_iter().map(|(spec, row)| {
                                                    let refresh = refresh;
                                                    view! {
                                                        <EndpointEditor
                                                            spec=spec
                                                            row=row
                                                            probe_definitions=probe_definitions.clone()
                                                            refresh=refresh
                                                            notice=notice
                                                        />
                                                    }
                                                }).collect_view()}
                                            </section>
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
