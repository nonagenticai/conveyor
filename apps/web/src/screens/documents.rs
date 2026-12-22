//! Documents — the tenant's output library (conveyor#1702 D3; SPEC_V2 §10.5.1).
//!
//! One destination, two reads and the typed sheets: the filterable list, the detail with its
//! Markdown body, and the revision history. Every write opens the action's own sheet, the
//! If-Match version is the record's, and the server's refusal is shown verbatim. No fixture
//! row: an empty list names what would create a document.
//!
//! `documents.publish` and `documents.return` are admin-only by role on the server, not by
//! scope; the controls render for a writer and the server's `403 publish_forbidden` is the
//! answer that is shown, never a client-side guess at the principal's role.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_navigate, use_query_map};
use serde::Deserialize;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, StatusPill};
use crate::screens::v2_data::read_all_items;
use crate::sheet::{ActionSheet, RecordBinding, manifest_actions};
use crate::state::AppCtx;

/// One document as `documents.list` / `documents.get` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
struct DocumentRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    unit: Option<String>,
    #[serde(default)]
    publishable: bool,
    #[serde(default)]
    content_type: Option<String>,
    #[serde(default)]
    size_bytes: Option<i64>,
    #[serde(default)]
    content_hash: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    publish_requested_at: Option<String>,
    #[serde(default)]
    version: i64,
    #[serde(default)]
    updated_at: String,
}

/// One revision-history row.
#[derive(Clone, Debug, Default, Deserialize)]
struct RevisionRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    seq: i32,
    #[serde(default)]
    label: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    author: Option<String>,
    #[serde(default)]
    created_at: String,
}

/// One rendered preview of a text output.
#[derive(Clone, Debug, Default, Deserialize)]
struct PreviewOut {
    #[serde(default)]
    html: String,
    #[serde(default)]
    missing: Vec<String>,
}

/// A sheet opened from this screen: the action plus the values the record pre-binds.
#[derive(Clone, Debug)]
struct SheetOpen {
    action: String,
    binding: Option<RecordBinding>,
}

fn dash(value: Option<&String>) -> String {
    value.cloned().unwrap_or_else(|| "—".to_owned())
}

#[component]
pub fn DocumentsScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let kind = RwSignal::new(String::new());
    let category = RwSignal::new(String::new());
    let unit = RwSignal::new(String::new());
    let publishable = RwSignal::new(String::new());
    let requested = RwSignal::new(String::new());
    let selected = RwSignal::new(String::new());
    let sheet = RwSignal::new(None::<SheetOpen>);
    let notice = RwSignal::new(Option::<String>::None);
    let download = RwSignal::new(Option::<(String, String)>::None);
    let preview = RwSignal::new(Option::<PreviewOut>::None);
    let query = use_query_map();
    let navigate = use_navigate();
    let go_tab = Callback::new(move |href: String| {
        navigate(&href, NavigateOptions::default());
    });
    let allowed: &[&str] = &["library", "standards"];
    let tab = Signal::derive(move || {
        crate::screens::pack::tab_value(query.get().get("tab"), allowed, "library")
    });

    let list = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        let kind = kind.get();
        let category = category.get();
        let unit = unit.get();
        let publishable = publishable.get();
        let requested = requested.get();
        async move {
            if !ctx.has_action("documents.list") {
                return Ok(Vec::<DocumentRow>::new());
            }
            let mut input = json!({ "limit": 50 });
            if !kind.is_empty() {
                input["kind"] = json!(kind);
            }
            if !category.is_empty() {
                input["category"] = json!(category);
            }
            if !unit.is_empty() {
                input["unit"] = json!(unit);
            }
            if !publishable.is_empty() {
                input["publishable"] = json!(publishable == "true");
            }
            if !requested.is_empty() {
                input["publish_requested"] = json!(requested == "true");
            }
            read_all_items::<DocumentRow>(&client, "documents.list", input).await
        }
    });
    let retry = Callback::new(move |_| list.refetch());

    let detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = selected.get();
        let client = ctx.client();
        async move {
            if id.is_empty() || !ctx.has_action("documents.get") {
                return Ok(None);
            }
            let invocation = client
                .invoke(
                    "documents.get",
                    json!({ "id": id }),
                    InvokeOptions::default(),
                )
                .await?;
            let row: DocumentRow = serde_json::from_value(invocation.output)
                .map_err(|error| ApiError::Network(format!("document: {error}")))?;
            Ok(Some(row))
        }
    });
    let retry_detail = Callback::new(move |_| detail.refetch());

    let revisions = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = selected.get();
        let client = ctx.client();
        async move {
            if id.is_empty() || !ctx.has_action("documents.revision_list") {
                return Ok(Vec::<RevisionRow>::new());
            }
            let invocation = client
                .invoke(
                    "documents.revision_list",
                    json!({ "id": id, "limit": 100 }),
                    InvokeOptions::default(),
                )
                .await?;
            let rows: Vec<RevisionRow> = serde_json::from_value(invocation.output)
                .map_err(|error| ApiError::Network(format!("revisions: {error}")))?;
            Ok(rows)
        }
    });
    let retry_revisions = Callback::new(move |_| revisions.refetch());
    let refresh_all = Callback::new(move |_| {
        list.refetch();
        detail.refetch();
        revisions.refetch();
    });

    let compose_title = RwSignal::new(String::new());
    let compose_body = RwSignal::new(String::new());
    let compose_category = RwSignal::new(String::new());
    let compose_unit = RwSignal::new(String::new());
    let compose_publishable = RwSignal::new(false);
    let compose = Callback::new(move |_| {
        let ctx = ctx;
        let title = compose_title.get_untracked();
        let body = compose_body.get_untracked();
        let category = compose_category.get_untracked();
        let unit = compose_unit.get_untracked();
        let publishable = compose_publishable.get_untracked();
        if title.trim().is_empty() || body.trim().is_empty() {
            notice.set(Some(
                "A composed document needs a title and a body.".to_owned(),
            ));
            return;
        }
        let mut input = json!({ "title": title, "body": body, "publishable": publishable });
        if !category.is_empty() {
            input["category"] = json!(category);
        }
        if !unit.is_empty() {
            input["unit"] = json!(unit);
        }
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("documents.compose", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    if let Some(id) = invocation.output.get("id").and_then(Value::as_str) {
                        selected.set(id.to_owned());
                    }
                    notice.set(Some("Document composed.".to_owned()));
                    refresh.update(|count| *count += 1);
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });

    let run_download = {
        let ctx = ctx;
        Callback::new(move |_: ()| {
            let id = selected.get_untracked();
            if id.is_empty() {
                return;
            }
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke(
                        "documents.download",
                        json!({ "id": id }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Ok(invocation) => {
                        let content_type = invocation
                            .output
                            .get("content_type")
                            .and_then(Value::as_str)
                            .unwrap_or("application/octet-stream");
                        let bytes = invocation
                            .output
                            .get("content_base64")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        download.set(Some((content_type.to_owned(), bytes.to_owned())));
                    }
                    Err(error) => notice.set(Some(error.to_string())),
                }
            });
        })
    };
    let run_preview = {
        let ctx = ctx;
        Callback::new(move |_: ()| {
            let id = selected.get_untracked();
            if id.is_empty() {
                return;
            }
            leptos::task::spawn_local(async move {
                match ctx
                    .invoke(
                        "documents.preview",
                        json!({ "id": id }),
                        InvokeOptions::default(),
                    )
                    .await
                {
                    Ok(invocation) => {
                        match serde_json::from_value::<PreviewOut>(invocation.output) {
                            Ok(view) => preview.set(Some(view)),
                            Err(error) => {
                                notice.set(Some(format!("the preview response: {error}")))
                            }
                        }
                    }
                    Err(error) => notice.set(Some(error.to_string())),
                }
            });
        })
    };
    // The binding's version signal must outlive any single detail render: the detail resource
    // can refresh while an action sheet opened from it is still reading the binding, and a
    // derived signal owned by the replaced detail view would be disposed beneath the sheet.
    let detail_version = RwSignal::new(Option::<i64>::None);
    Effect::new(move |_| {
        let version = detail
            .get()
            .and_then(|outcome| outcome.ok().flatten())
            .map(|row| row.version);
        detail_version.set(version);
    });
    let binding_version: Signal<Option<i64>> = Signal::derive(move || detail_version.get());
    let record_binding = move |id: &str| RecordBinding {
        fields: vec![("id".to_owned(), id.to_owned())],
        version: binding_version,
    };
    let open_sheet = Callback::new(move |open: SheetOpen| sheet.set(Some(open)));

    view! {
        <section class="screen" aria-labelledby="documents-title">
            <header class="screen-head">
                <div>
                    <h1 id="documents-title">"Documents"</h1>
                    <p class="muted">
                        "The tenant's outputs: the list, the Markdown body, the revisions and the publish window."
                    </p>
                </div>
                <button class="btn" on:click=move |_| list.refetch()>"Refresh"</button>
            </header>
            <nav class="tabs" aria-label="Tabs" data-testid="documents-tabs">
                <button type="button" class="tab" class:selected=move || tab.get() == "library" data-testid="documents-tab-library"
                    on:click=move |_| go_tab.run("/documents".to_owned())>Library</button>
                <button type="button" class="tab" class:selected=move || tab.get() == "standards" data-testid="documents-tab-standards"
                    on:click=move |_| go_tab.run("/documents?tab=standards".to_owned())>Standards</button>
            </nav>
            {move || if tab.get() != "library" { view! { <crate::screens::pack::StandardsTab/> }.into_any() } else { view! {
            {move || notice.get().map(|message| view! {
                <p class="notice" role="alert">{message}</p>
            })}
            {move || if !ctx.has_action("documents.list") {
                view! {
                    <p class="muted" role="note">
                        "documents.list is not in this role's manifest, so the documents are unavailable to your role."
                    </p>
                }.into_any()
            } else {
                view! {
                    <div class="filterbar">
                        <label class="filter">
                            <span>"Kind"</span>
                            <select on:change=move |event| kind.set(event_target_value(&event))>
                                <option value="">"all kinds"</option>
                                <option value="document">"document"</option>
                                <option value="report">"report"</option>
                                <option value="export">"export"</option>
                                <option value="attachment">"attachment"</option>
                            </select>
                        </label>
                        <label class="filter">
                            <span>"Category"</span>
                            <input type="text" placeholder="project-brief…"
                                on:input=move |event| category.set(event_target_value(&event))/>
                        </label>
                        <label class="filter">
                            <span>"Unit"</span>
                            <input type="text" placeholder="project key or issue…"
                                on:input=move |event| unit.set(event_target_value(&event))/>
                        </label>
                        <label class="filter">
                            <span>"Publishable"</span>
                            <select on:change=move |event| publishable.set(event_target_value(&event))>
                                <option value="">"any"</option>
                                <option value="true">"yes"</option>
                                <option value="false">"no"</option>
                            </select>
                        </label>
                        <label class="filter">
                            <span>"Publish requested"</span>
                            <select on:change=move |event| requested.set(event_target_value(&event))>
                                <option value="">"any"</option>
                                <option value="true">"yes"</option>
                                <option value="false">"no"</option>
                            </select>
                        </label>
                    </div>
                    {move || match list.get() {
                        None => view! { <p class="muted">"Reading the documents…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                        Some(Ok(rows)) if rows.is_empty() => view! {
                            <Empty message="No document matches. Compose one below, or clear the filters.".to_owned()/>
                        }.into_any(),
                        Some(Ok(rows)) => view! {
                            <table class="table" data-testid="documents-list">
                                <thead>
                                    <tr>
                                        <th>"Title"</th><th>"Kind"</th><th>"Status"</th>
                                        <th>"Category"</th><th>"Unit"</th><th>"Publishable"</th>
                                        <th>"Published"</th><th>"Updated"</th><th></th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {rows.into_iter().map(|row| {
                                        let class_id = row.id.clone();
                                        let open = row.id.clone();
                                        let button_id = row.id.clone();
                                        view! {
                                            <tr
                                                class:selected=move || selected.get() == class_id
                                                style="cursor:pointer"
                                                on:click=move |_| {
                                                    if selected.get_untracked() != open {
                                                        selected.set(open.clone());
                                                    }
                                                }
                                            >
                                                <td><strong>{row.title.clone()}</strong></td>
                                                <td>{row.kind.clone()}</td>
                                                <td><StatusPill status=row.status.clone()/></td>
                                                <td>{dash(row.category.as_ref())}</td>
                                                <td>{dash(row.unit.as_ref())}</td>
                                                <td>{if row.publishable { "yes" } else { "no" }}</td>
                                                <td>{dash(row.published_at.as_ref())}</td>
                                                <td>{row.updated_at.clone()}</td>
                                                <td>
                                                    <button class="btn small"
                                                        on:click=move |event| {
                                                            event.stop_propagation();
                                                            if selected.get_untracked() != button_id {
                                                                selected.set(button_id.clone());
                                                            }
                                                        }>
                                                        "Open"
                                                    </button>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any(),
                    }}
                }.into_any()
            }}

            <section class="panel" data-testid="documents-compose">
                <h2>"Compose a text document"</h2>
                <label class="field">
                    <span>"Title"</span>
                    <input type="text" placeholder="A design note, an evidence record…"
                        on:input=move |event| compose_title.set(event_target_value(&event))/>
                </label>
                <label class="field">
                    <span>"Body (Markdown)"</span>
                    <textarea class="mono" rows="5"
                        on:input=move |event| compose_body.set(event_target_value(&event))/>
                </label>
                <label class="field">
                    <span>"Category"</span>
                    <input type="text" placeholder="optional output-standard slot"
                        on:input=move |event| compose_category.set(event_target_value(&event))/>
                </label>
                <label class="field">
                    <span>"Unit"</span>
                    <input type="text" placeholder="optional project key or issue"
                        on:input=move |event| compose_unit.set(event_target_value(&event))/>
                </label>
                <label class="field">
                    <span>"Publishable"</span>
                    <input type="checkbox"
                        prop:checked=move || compose_publishable.get()
                        on:change=move |event| compose_publishable.set(
                            event.target()
                                .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                                .map(|input| input.checked())
                                .unwrap_or(false)
                        )/>
                </label>
                <button class="btn" data-testid="compose-document" on:click=move |_| compose.run(())>
                    "Compose"
                </button>
            </section>

            {move || match detail.get() {
                None | Some(Ok(None)) => view! { <span></span> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_detail/> }.into_any(),
                Some(Ok(Some(row))) => {
                    let id = row.id.clone();
                    let title = row.title.clone();
                    let version = row.version;
                    let binding = record_binding(&id);
                    let action_sheet = open_sheet;
                    view! {
                        <section class="panel" data-testid="documents-detail">
                            <div class="panel-head">
                                <h2>"Detail"</h2>
                                <button class="btn small" on:click=move |_| selected.set(String::new())>
                                    "Close"
                                </button>
                            </div>
                            <p>
                                <strong>{title.clone()}</strong>
                                " · " <StatusPill status=row.status.clone()/>
                                " · v" {version}
                            </p>
                            <p class="muted">
                                {format!(
                                    "{} · {} · {} bytes · {}",
                                    row.kind,
                                    dash(row.category.as_ref()),
                                    row.size_bytes.unwrap_or(0),
                                    dash(row.content_type.as_ref()),
                                )}
                            </p>
                            <p class="mono muted">{dash(row.content_hash.as_ref())}</p>
                            <p class="muted">
                                {format!(
                                    "published {} · requested {} · updated {}",
                                    dash(row.published_at.as_ref()),
                                    dash(row.publish_requested_at.as_ref()),
                                    row.updated_at,
                                )}
                            </p>
                            {row.body.clone().map(|body| view! {
                                <pre class="code" data-testid="documents-body">{body}</pre>
                            })}
                            <div class="toolbar">
                                {ctx.has_action("documents.update").then(|| {
                                    let action_sheet = action_sheet;
                                    let binding = binding.clone();
                                    view! {
                                        <button class="btn" data-testid="document-update"
                                            on:click=move |_| action_sheet.run(SheetOpen {
                                                action: "documents.update".to_owned(),
                                                binding: Some(binding.clone()),
                                            })>"Update"</button>
                                    }
                                })}
                                {ctx.has_action("documents.request_publish").then(|| {
                                    let action_sheet = action_sheet;
                                    let binding = binding.clone();
                                    view! {
                                        <button class="btn" data-testid="document-request-publish"
                                            on:click=move |_| action_sheet.run(SheetOpen {
                                                action: "documents.request_publish".to_owned(),
                                                binding: Some(binding.clone()),
                                            })>"Request publish"</button>
                                    }
                                })}
                                {ctx.has_action("documents.publish").then(|| {
                                    let action_sheet = action_sheet;
                                    let binding = binding.clone();
                                    view! {
                                        <button class="btn" data-testid="document-publish"
                                            on:click=move |_| action_sheet.run(SheetOpen {
                                                action: "documents.publish".to_owned(),
                                                binding: Some(binding.clone()),
                                            })>"Publish"</button>
                                    }
                                })}
                                {ctx.has_action("documents.return").then(|| {
                                    let action_sheet = action_sheet;
                                    let binding = binding.clone();
                                    view! {
                                        <button class="btn" data-testid="document-return"
                                            on:click=move |_| action_sheet.run(SheetOpen {
                                                action: "documents.return".to_owned(),
                                                binding: Some(binding.clone()),
                                            })>"Return"</button>
                                    }
                                })}
                                <button class="btn" data-testid="document-download"
                                    on:click=move |_| run_download.run(())>"Download"</button>
                                <button class="btn" data-testid="document-preview"
                                    on:click=move |_| run_preview.run(())>"Preview"</button>
                                <button class="btn" data-testid="document-create-sheet"
                                    on:click=move |_| action_sheet.run(SheetOpen {
                                        action: "documents.create".to_owned(),
                                        binding: None,
                                    })>"Upload (base64)"</button>
                                <button class="btn" data-testid="document-report"
                                    on:click=move |_| action_sheet.run(SheetOpen {
                                        action: "documents.report".to_owned(),
                                        binding: None,
                                    })>"Report"</button>
                                <button class="btn" data-testid="document-ingest"
                                    on:click=move |_| action_sheet.run(SheetOpen {
                                        action: "documents.ingest".to_owned(),
                                        binding: None,
                                    })>"Ingest"</button>
                            </div>
                            {move || download.get().map(|(content_type, bytes)| view! {
                                <p>
                                    <a
                                        class="link"
                                        data-testid="documents-download-link"
                                        download="document"
                                        href=format!("data:{content_type};base64,{bytes}")
                                    >"Save the document bytes"</a>
                                </p>
                            })}
                            {move || preview.get().map(|rendered| view! {
                                <div data-testid="documents-preview">
                                    <h3>"Preview"</h3>
                                    <pre class="code">{rendered.html}</pre>
                                    {(!rendered.missing.is_empty()).then(|| view! {
                                        <p class="muted">
                                            {format!("Missing headings: {}", rendered.missing.join(", "))}
                                        </p>
                                    })}
                                </div>
                            })}
                            <h3>"Revisions"</h3>
                            {move || match revisions.get() {
                                None => view! { <p class="muted">"Reading the revisions…"</p> }.into_any(),
                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_revisions/> }.into_any(),
                                Some(Ok(rows)) if rows.is_empty() => view! {
                                    <Empty message="No revision recorded for this document.".to_owned()/>
                                }.into_any(),
                                Some(Ok(rows)) => {
                                    let action_sheet = action_sheet;
                                    view! {
                                        <table class="table" data-testid="documents-revisions">
                                            <thead>
                                                <tr>
                                                    <th>"Seq"</th><th>"Change"</th><th>"Status"</th>
                                                    <th>"Author"</th><th>"Created"</th><th></th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {rows.into_iter().map(|revision| {
                                                    let action_sheet = action_sheet;
                                                    let id = id.clone();
                                                    let seq = revision.seq;
                                                    view! {
                                                        <tr>
                                                            <td class="num">{seq.to_string()}</td>
                                                            <td>{revision.label.clone()}</td>
                                                            <td><StatusPill status=revision.status.clone()/></td>
                                                            <td>{dash(revision.author.as_ref())}</td>
                                                            <td>{revision.created_at.clone()}</td>
                                                            <td>
                                                                {ctx.has_action("documents.revision_restore").then(|| view! {
                                                                    <button class="btn small" data-testid="revision-restore"
                                                                        on:click=move |_| action_sheet.run(SheetOpen {
                                                                            action: "documents.revision_restore".to_owned(),
                                                                            binding: Some(RecordBinding {
                                                                                fields: vec![
                                                                                    ("id".to_owned(), id.clone()),
                                                                                    ("seq".to_owned(), seq.to_string()),
                                                                                ],
                                                                                version: Signal::stored(None),
                                                                            }),
                                                                        })>"Restore"</button>
                                                                })}
                                                            </td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    }.into_any()
                                }
                            }}
                        </section>
                    }.into_any()
                }
            }}

            {move || sheet.get().map(|open| {
                let action = open.action.clone();
                let binding = open.binding.clone();
                view! {
                    <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                        <div class="palette sheet-modal" on:click=move |event| event.stop_propagation()>
                            <ActionSheet
                                action=action
                                binding=binding
                                on_refresh=Some(refresh_all)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
            }.into_any() }}
        </section>
    }
}
