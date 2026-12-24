//! Research — the research capability's six console destinations (R10, conveyor#3423).
//!
//! The kernel is field-neutral: protocols and profiles, corpus and sources, PRISMA screening,
//! the evidence → observation → claim spine, analysis runs and manifests, and outputs with
//! sealed exports. Every read goes through a registered `research.*` action gated on the role's
//! manifest, and every write opens the action sheet with the action's own schema — no read is
//! invented and no action is called without the manifest. The evidence screen renders the claim
//! trace (claim → evidence → source → document hash) from `research.claim_trace`; `?claim=<id>`
//! selects the traced claim.

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel};
use crate::sheet::ActionSheet;
use crate::state::AppCtx;

fn opts() -> InvokeOptions {
    InvokeOptions::default()
}

/// Invoke one action when the role's manifest carries it; an absent action is `null`, never an
/// error, so the screen names the absence instead of failing.
async fn call(ctx: AppCtx, action: &str, input: Value) -> Result<Value, ApiError> {
    if !ctx.has_action(action) {
        return Ok(Value::Null);
    }
    let invocation = ctx.invoke(action, input, opts()).await?;
    Ok(invocation.output)
}

/// The message an empty panel shows: the ordinary empty text when the role's manifest carries
/// the read, and the named gap when it does not (a read absent from the manifest is never
/// rendered as "there is no data").
fn empty_or_gap(ctx: AppCtx, read: &str, empty: &'static str) -> String {
    if ctx.has_action(read) {
        empty.to_owned()
    } else {
        format!("{read} is not in this role's manifest.")
    }
}

fn array_field(value: &Value, key: &str) -> Vec<Value> {
    value
        .get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// A field as display text: a non-empty string, a number or a boolean; otherwise `—`.
fn text(row: &Value, key: &str) -> String {
    match row.get(key) {
        Some(Value::String(value)) if !value.trim().is_empty() => value.clone(),
        Some(Value::Number(value)) => value.to_string(),
        Some(Value::Bool(value)) => value.to_string(),
        _ => "—".to_owned(),
    }
}

/// The first non-empty text field among `keys`, or `—`.
fn first_text(row: &Value, keys: &[&str]) -> String {
    for key in keys {
        let value = text(row, key);
        if value != "—" {
            return value;
        }
    }
    "—".to_owned()
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

/// Render one button per named action the role's manifest carries; pressing it opens the
/// action sheet, which reads `actions.describe` and renders the action's own schema.
fn action_buttons(
    ctx: AppCtx,
    sheet: RwSignal<Option<String>>,
    actions: &'static [(&'static str, &'static str)],
) -> Vec<AnyView> {
    actions
        .iter()
        .filter(|(action, _)| ctx.has_action(action))
        .map(|(action, label)| {
            let name = (*action).to_owned();
            let target = name.clone();
            view! {
                <button
                    class="btn"
                    type="button"
                    data-testid=format!("research-action-{name}")
                    on:click=move |_| sheet.set(Some(target.clone()))
                >
                    {*label}
                </button>
            }
            .into_any()
        })
        .collect()
}

// ── protocols and profiles ───────────────────────────────────────────────────────────────────

const PROTOCOL_ACTIONS: [(&str, &str); 9] = [
    ("research.profile_create", "New profile"),
    ("research.profile_version", "Profile version"),
    ("research.profile_activate", "Activate profile"),
    ("research.profile_pin", "Pin profile to project"),
    ("research.pack_install", "Install capability pack"),
    ("research.pack_get", "Capability pack detail"),
    ("research.protocol_create", "New protocol"),
    ("research.protocol_version", "Protocol version"),
    ("research.protocol_lock", "Lock protocol version"),
];

#[component]
pub fn ResearchProtocolsScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let sheet = RwSignal::new(None::<String>);
    let profile_key = RwSignal::new(String::new());
    let profile_submitted = RwSignal::new(String::new());
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let key = profile_submitted.get();
        async move {
            let list = call(ctx, "research.protocol_list", json!({ "limit": 200 })).await?;
            let profile = if key.trim().is_empty() {
                Value::Null
            } else {
                call(ctx, "research.profile_get", json!({ "key": key.trim() })).await?
            };
            // The first listed protocol's detail — the read the walk catalog chains from the list.
            let detail = match array_field(&list, "protocols")
                .first()
                .and_then(|row| row.get("id"))
                .and_then(Value::as_str)
            {
                Some(id) => {
                    call(ctx, "research.protocol_get", json!({ "protocol_id": id })).await?
                }
                None => Value::Null,
            };
            let packs = call(ctx, "research.pack_list", json!({})).await?;
            Ok::<_, ApiError>((list, profile, detail, packs))
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    let buttons = action_buttons(ctx, sheet, &PROTOCOL_ACTIONS);
    view! {
        <section
            class="screen"
            aria-labelledby="research-protocols-title"
            data-testid="research-protocols-screen"
        >
            <header class="screen-head">
                <div>
                    <h1 id="research-protocols-title">"Research protocols"</h1>
                    <p class="muted">
                        "The field-neutral protocol and profile register: profile versions pinned to projects and protocols locked before screening."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            <div class="row">{buttons}</div>
            <div class="filterbar">
                <label class="filter">
                    <span>"Profile key"</span>
                    <input
                        type="text"
                        placeholder="profile key (e.g. ahtapol-hta)"
                        data-testid="research-profile-key"
                        on:input=move |event| profile_key.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-profile-load"
                    on:click=move |_| profile_submitted.set(profile_key.get())
                >
                    "Load profile"
                </button>
            </div>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok((list, profile, detail, packs))) => {
                    view! { <ProtocolsBody list=list profile=profile detail=detail packs=packs/> }
                        .into_any()
                }
            }}
            {move || sheet.get().map(|name| {
                view! {
                    <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                        <div
                            class="palette sheet-modal"
                            on:click=move |event| event.stop_propagation()
                        >
                            <ActionSheet
                                action=name
                                binding=None
                                on_refresh=Some(retry)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
        </section>
    }
}

#[component]
fn ProtocolsBody(list: Value, profile: Value, detail: Value, packs: Value) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let protocols = array_field(&list, "protocols");
    let detail_has = !detail.is_null();
    let detail_protocol = detail.get("protocol").cloned().unwrap_or(Value::Null);
    let detail_locked = detail.get("locked_version").cloned().unwrap_or(Value::Null);
    let detail_versions = array_field(&detail, "versions");
    let profile_has = !profile.is_null();
    let profile_row = profile.get("profile").cloned().unwrap_or(Value::Null);
    let profile_versions = array_field(&profile, "versions");
    let active = profile
        .get("active_version")
        .cloned()
        .unwrap_or(Value::Null);
    view! {
        <section class="panel" data-testid="research-protocols-table">
            <div class="ph"><span>"Protocols"</span></div>
            {if protocols.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "research.protocol_list",
                        "No research protocols are registered in this tenant.",
                    )/>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Title"</th>
                                    <th>"Key"</th>
                                    <th>"Status"</th>
                                    <th>"Project"</th>
                                    <th>"Updated"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {protocols
                                    .into_iter()
                                    .map(|row| {
                                        let title = text(&row, "title");
                                        let key = text(&row, "key");
                                        let status = text(&row, "status");
                                        let project = text(&row, "project_id");
                                        let updated = text(&row, "updated_at");
                                        view! {
                                            <tr data-testid="research-protocol-row">
                                                <td>
                                                    <strong>{title}</strong>
                                                </td>
                                                <td>
                                                    <span class="mono">{key}</span>
                                                </td>
                                                <td>
                                                    <span class="pill">{status}</span>
                                                </td>
                                                <td>
                                                    <span class="mono">{project}</span>
                                                </td>
                                                <td>
                                                    <small class="mono">{updated}</small>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-protocol-detail">
            <div class="ph"><span>"Protocol detail"</span></div>
            {if !detail_has {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "research.protocol_get",
                        "No protocol is registered yet.",
                    )/>
                }
                .into_any()
            } else {
                view! {
                    <p data-testid="research-protocol-detail-title">
                        <strong>{text(&detail_protocol, "title")}</strong>
                        <span class="muted mono">
                            {format!(
                                " · {} · {}",
                                text(&detail_protocol, "key"),
                                text(&detail_protocol, "status"),
                            )}
                        </span>
                    </p>
                    <p class="muted">
                        {format!(
                            "Locked version: {} · content {}",
                            first_text(&detail_locked, &["version_no", "id"]),
                            text(&detail_locked, "content_hash"),
                        )}
                    </p>
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Version"</th>
                                    <th>"Status"</th>
                                    <th>"Content hash"</th>
                                    <th>"Created"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {detail_versions
                                    .into_iter()
                                    .map(|row| {
                                        let version_no = first_text(&row, &["version_no"]);
                                        let status = text(&row, "status");
                                        let hash = text(&row, "content_hash");
                                        let created = text(&row, "created_at");
                                        view! {
                                            <tr data-testid="research-protocol-version-row">
                                                <td>
                                                    <span class="mono">{version_no}</span>
                                                </td>
                                                <td>
                                                    <span class="pill">{status}</span>
                                                </td>
                                                <td>
                                                    <small class="mono">{hash}</small>
                                                </td>
                                                <td>
                                                    <small class="mono">{created}</small>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-packs-panel">
            <div class="ph"><span>"Capability packs"</span></div>
            {if array_field(&packs, "packs").is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "research.pack_list",
                        "No capability pack is installed in this tenant.",
                    )/>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Key"</th>
                                    <th>"Pack"</th>
                                    <th>"Installed"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {array_field(&packs, "packs")
                                    .into_iter()
                                    .map(|row| {
                                        let key = text(&row, "key");
                                        let name = text(&row, "name");
                                        let installed = text(&row, "installed_at");
                                        view! {
                                            <tr data-testid="research-pack-row">
                                                <td>
                                                    <span class="mono">{key}</span>
                                                </td>
                                                <td>{name}</td>
                                                <td>
                                                    <small class="mono">{installed}</small>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-profile-panel">
            <div class="ph"><span>"Profile"</span></div>
            {if !profile_has {
                view! {
                    <Empty message="Enter a profile key to load the profile version.".to_owned()/>
                }
                .into_any()
            } else {
                view! {
                    <p data-testid="research-profile-name">
                        <strong>{text(&profile_row, "name")}</strong>
                        <span class="muted mono">
                            {format!(
                                " · {} · {}",
                                text(&profile_row, "key"),
                                text(&profile_row, "status"),
                            )}
                        </span>
                    </p>
                    <p class="muted">
                        {format!(
                            "Active version: {}",
                            first_text(&active, &["version_no", "id"]),
                        )}
                    </p>
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Version"</th>
                                    <th>"Status"</th>
                                    <th>"Content hash"</th>
                                    <th>"Created"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {profile_versions
                                    .into_iter()
                                    .map(|row| {
                                        let version_no = first_text(&row, &["version_no"]);
                                        let status = text(&row, "status");
                                        let hash = text(&row, "content_hash");
                                        let created = text(&row, "created_at");
                                        view! {
                                            <tr data-testid="research-profile-version-row">
                                                <td>
                                                    <span class="mono">{version_no}</span>
                                                </td>
                                                <td>
                                                    <span class="pill">{status}</span>
                                                </td>
                                                <td>
                                                    <span class="mono">{hash}</span>
                                                </td>
                                                <td>
                                                    <small class="mono">{created}</small>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
    }
}

// ── corpus and sources ───────────────────────────────────────────────────────────────────────

const CORPUS_ACTIONS: [(&str, &str); 20] = [
    ("research.source_register", "Register source"),
    ("research.source_resolve", "Resolve identifier"),
    ("research.source_capture", "Capture source"),
    ("research.repo_capture", "Capture repository"),
    ("research.guideline_register", "Register guideline"),
    ("research.guideline_get", "Guideline registry"),
    ("research.corpus_create", "New corpus"),
    ("research.corpus_add", "Add to corpus"),
    ("research.corpus_seal", "Seal corpus"),
    ("research.search_strategy", "Search strategy"),
    ("research.search_run", "Run search strategy"),
    ("research.search_run_get", "Search run detail"),
    ("research.search_runs", "Search runs"),
    ("research.citation_verify", "Verify citation"),
    ("research.extract_propose", "Extract proposal"),
    ("research.appraise_draft", "Appraise draft"),
    ("research.dedupe_cluster", "Dedupe cluster"),
    ("research.dedupe_run", "Record dedupe run"),
    ("research.web_capture", "Web capture"),
    ("research.papers_search", "Papers search"),
];

#[component]
pub fn ResearchCorpusScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let sheet = RwSignal::new(None::<String>);
    let corpus_key = RwSignal::new(String::new());
    let source_id = RwSignal::new(String::new());
    let version_id = RwSignal::new(String::new());
    let corpus_submitted = RwSignal::new(String::new());
    let source_submitted = RwSignal::new(String::new());
    let version_submitted = RwSignal::new(String::new());
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let key = corpus_submitted.get();
        let source = source_submitted.get();
        let version = version_submitted.get();
        async move {
            let corpus = if key.trim().is_empty() {
                Value::Null
            } else {
                call(ctx, "research.corpus_get", json!({ "key": key.trim() })).await?
            };
            let source_row = if source.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "research.source_get",
                    json!({ "source_id": source.trim() }),
                )
                .await?
            };
            let clusters = if version.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "research.dedupe_list",
                    json!({ "protocol_version_id": version.trim() }),
                )
                .await?
            };
            let runs = if version.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "research.dedupe_runs",
                    json!({ "protocol_version_id": version.trim() }),
                )
                .await?
            };
            Ok::<_, ApiError>((corpus, source_row, clusters, runs))
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    let buttons = action_buttons(ctx, sheet, &CORPUS_ACTIONS);
    view! {
        <section
            class="screen"
            aria-labelledby="research-corpus-title"
            data-testid="research-corpus-screen"
        >
            <header class="screen-head">
                <div>
                    <h1 id="research-corpus-title">"Research corpus"</h1>
                    <p class="muted">
                        "Sources captured into the corpus, the sealed corpus versions and the dedupe clusters that propose survivorship."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            <div class="row">{buttons}</div>
            <div class="filterbar">
                <label class="filter">
                    <span>"Corpus key"</span>
                    <input
                        type="text"
                        placeholder="corpus key"
                        data-testid="research-corpus-key"
                        on:input=move |event| corpus_key.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-corpus-load"
                    on:click=move |_| corpus_submitted.set(corpus_key.get())
                >
                    "Load corpus"
                </button>
                <label class="filter">
                    <span>"Source id"</span>
                    <input
                        type="text"
                        placeholder="source id"
                        data-testid="research-source-id"
                        on:input=move |event| source_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-source-load"
                    on:click=move |_| source_submitted.set(source_id.get())
                >
                    "Load source"
                </button>
                <label class="filter">
                    <span>"Protocol version"</span>
                    <input
                        type="text"
                        placeholder="protocol version id"
                        data-testid="research-corpus-version"
                        on:input=move |event| version_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-dedupe-load"
                    on:click=move |_| version_submitted.set(version_id.get())
                >
                    "Load clusters"
                </button>
            </div>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok((corpus, source, clusters, runs))) => {
                    view! {
                        <CorpusBody corpus=corpus source=source clusters=clusters runs=runs/>
                    }
                    .into_any()
                }
            }}
            {move || sheet.get().map(|name| {
                view! {
                    <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                        <div
                            class="palette sheet-modal"
                            on:click=move |event| event.stop_propagation()
                        >
                            <ActionSheet
                                action=name
                                binding=None
                                on_refresh=Some(retry)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
        </section>
    }
}

#[component]
fn CorpusBody(corpus: Value, source: Value, clusters: Value, runs: Value) -> impl IntoView {
    let corpus_has = !corpus.is_null();
    let corpus_row = corpus.get("corpus").cloned().unwrap_or(Value::Null);
    let corpus_version = corpus.get("version").cloned().unwrap_or(Value::Null);
    let members = array_field(&corpus, "members");
    let source_has = !source.is_null();
    let clusters_has = !clusters.is_null();
    let cluster_rows = array_field(&clusters, "clusters");
    let runs_has = !runs.is_null();
    let run_rows = array_field(&runs, "items");
    view! {
        <section class="panel" data-testid="research-corpus-panel">
            <div class="ph"><span>"Corpus"</span></div>
            {if !corpus_has {
                view! {
                    <Empty message="Enter a corpus key to load the corpus and its members."
                        .to_owned()/>
                }
                .into_any()
            } else {
                view! {
                    <p data-testid="research-corpus-name">
                        <strong>{text(&corpus_row, "title")}</strong>
                        <span class="muted mono">
                            {format!(
                                " · {} · {}",
                                text(&corpus_row, "key"),
                                text(&corpus_row, "status"),
                            )}
                        </span>
                    </p>
                    <p class="muted">
                        {format!(
                            "Version {} · status {} · content hash {}",
                            first_text(&corpus_version, &["version_no"]),
                            text(&corpus_version, "status"),
                            text(&corpus_version, "content_hash"),
                        )}
                    </p>
                    {if members.is_empty() {
                        view! { <Empty message="The corpus version has no members.".to_owned()/> }
                            .into_any()
                    } else {
                        view! {
                            <div class="tablewrap">
                                <table class="table">
                                    <thead>
                                        <tr>
                                            <th>"#"</th>
                                            <th>"Source"</th>
                                            <th>"Document"</th>
                                            <th>"Content hash"</th>
                                            <th>"Note"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {members
                                            .into_iter()
                                            .map(|row| {
                                                let ordinal = text(&row, "ordinal");
                                                let source_ref = first_text(
                                                    &row,
                                                    &["research_source_id", "source_id"],
                                                );
                                                let document = text(&row, "document_id");
                                                let hash = text(&row, "content_hash");
                                                let note = text(&row, "note");
                                                view! {
                                                    <tr data-testid="research-corpus-member-row">
                                                        <td>
                                                            <span class="mono">{ordinal}</span>
                                                        </td>
                                                        <td>
                                                            <span class="mono">{source_ref}</span>
                                                        </td>
                                                        <td>
                                                            <span class="mono">{document}</span>
                                                        </td>
                                                        <td>
                                                            <span class="mono">{hash}</span>
                                                        </td>
                                                        <td>
                                                            <small>{note}</small>
                                                        </td>
                                                    </tr>
                                                }
                                            })
                                            .collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        }
                        .into_any()
                    }}
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-source-panel">
            <div class="ph"><span>"Source"</span></div>
            {if !source_has {
                view! {
                    <Empty message="Enter a source id to load the registered source.".to_owned()/>
                }
                .into_any()
            } else {
                view! {
                    <p data-testid="research-source-title">
                        <strong>{text(&source, "title")}</strong>
                        <span class="muted mono">
                            {format!(" · {} · {}", text(&source, "kind"), text(&source, "year"))}
                        </span>
                    </p>
                    <p class="muted mono">
                        {format!("content hash {}", text(&source, "content_hash"))}
                    </p>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-dedupe-panel">
            <div class="ph"><span>"Dedupe clusters"</span></div>
            {if !clusters_has {
                view! {
                    <Empty message="Enter a protocol version id to load the dedupe clusters."
                        .to_owned()/>
                }
                .into_any()
            } else if cluster_rows.is_empty() {
                view! { <Empty message="No dedupe clusters are recorded for this protocol version.".to_owned()/> }
                    .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Cluster key"</th>
                                    <th>"Members"</th>
                                    <th>"Resolution"</th>
                                    <th>"Created"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {cluster_rows
                                    .into_iter()
                                    .map(|row| {
                                        let key = text(&row, "cluster_key");
                                        let count = array_field(&row, "members").len().to_string();
                                        let resolution = match row.get("current_resolution") {
                                            Some(value) if value.is_object() => {
                                                first_text(value, &["resolution"])
                                            }
                                            _ => text(&row, "current_resolution"),
                                        };
                                        let created = text(&row, "created_at");
                                        view! {
                                            <tr data-testid="research-dedupe-row">
                                                <td>
                                                    <span class="mono">{key}</span>
                                                </td>
                                                <td class="num">{count}</td>
                                                <td>{resolution}</td>
                                                <td>
                                                    <small class="mono">{created}</small>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-dedupe-runs-panel">
            <div class="ph"><span>"Dedupe runs"</span></div>
            {if !runs_has {
                view! {
                    <Empty message="Enter a protocol version id to load the recorded dedupe runs."
                        .to_owned()/>
                }
                .into_any()
            } else if run_rows.is_empty() {
                view! { <Empty message="No dedupe runs are recorded for this protocol version.".to_owned()/> }
                    .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Run"</th>
                                    <th>"Config hash"</th>
                                    <th>"Candidates"</th>
                                    <th>"Clusters"</th>
                                    <th>"Created"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {run_rows
                                    .into_iter()
                                    .map(|row| {
                                        view! {
                                            <tr data-testid="research-dedupe-run-row">
                                                <td>
                                                    <span class="mono">{text(&row, "id")}</span>
                                                </td>
                                                <td>
                                                    <span class="mono">{text(&row, "config_hash")}</span>
                                                </td>
                                                <td class="num">{text(&row, "candidate_count")}</td>
                                                <td class="num">{text(&row, "cluster_count")}</td>
                                                <td>
                                                    <small class="mono">{text(&row, "created_at")}</small>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
    }
}

// ── screening ────────────────────────────────────────────────────────────────────────────────

const SCREENING_ACTIONS: [(&str, &str); 8] = [
    ("research.screen_assign", "Assign screeners"),
    ("research.screen_decide", "Record decision"),
    ("research.screen_score", "Score priority"),
    ("research.screen_unblind", "Unblind conflict"),
    ("research.screen_adjudicate", "Adjudicate conflict"),
    ("research.screen_complete", "Complete screening"),
    ("research.screen_policy_set", "Set policy"),
    ("research.dedupe_resolve", "Resolve dedupe"),
];

#[component]
pub fn ResearchScreeningScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let sheet = RwSignal::new(None::<String>);
    let version_id = RwSignal::new(String::new());
    let submitted = RwSignal::new(String::new());
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let version = submitted.get();
        async move {
            let policy = if ctx.has_action("research.screen_policy_get") {
                call(ctx, "research.screen_policy_get", json!({})).await?
            } else {
                Value::Null
            };
            if version.trim().is_empty() {
                return Ok::<_, ApiError>((policy, None));
            }
            let input = json!({ "protocol_version_id": version.trim() });
            let queue = call(ctx, "research.screen_queue", input.clone()).await?;
            let stages = call(ctx, "research.screen_stages", input.clone()).await?;
            // Reliability is refused with 409 screening_blinded until the screening completes:
            // a refused read renders the empty state instead of failing the whole screen.
            let reliability = call(ctx, "research.reliability_compute", input.clone())
                .await
                .unwrap_or(Value::Null);
            let decisions = call(ctx, "research.screen_decisions", input.clone()).await?;
            let conflicts = call(ctx, "research.screen_conflicts", input.clone()).await?;
            let flow = call(ctx, "research.flow", input).await?;
            Ok((
                policy,
                Some((queue, stages, reliability, decisions, conflicts, flow)),
            ))
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    let buttons = action_buttons(ctx, sheet, &SCREENING_ACTIONS);
    view! {
        <section
            class="screen"
            aria-labelledby="research-screening-title"
            data-testid="research-screening-screen"
        >
            <header class="screen-head">
                <div>
                    <h1 id="research-screening-title">"Research screening"</h1>
                    <p class="muted">
                        "The PRISMA screening queue, stage counts, conflicts and the screening policy — the blinded decision view, never another reviewer's content."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            <div class="row">{buttons}</div>
            <div class="filterbar">
                <label class="filter">
                    <span>"Protocol version"</span>
                    <input
                        type="text"
                        placeholder="protocol version id"
                        data-testid="research-screening-version"
                        on:input=move |event| version_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-screening-load"
                    on:click=move |_| submitted.set(version_id.get())
                >
                    "Load screening"
                </button>
            </div>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok((policy, loaded))) => {
                    view! { <ScreeningBody policy=policy loaded=loaded/> }.into_any()
                }
            }}
            {move || sheet.get().map(|name| {
                view! {
                    <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                        <div
                            class="palette sheet-modal"
                            on:click=move |event| event.stop_propagation()
                        >
                            <ActionSheet
                                action=name
                                binding=None
                                on_refresh=Some(retry)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
        </section>
    }
}

#[component]
fn ScreeningBody(
    policy: Value,
    loaded: Option<(Value, Value, Value, Value, Value, Value)>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let policy_row = policy.get("policy").cloned().unwrap_or(Value::Null);
    let policy_has = !policy_row.is_null();
    view! {
        <section class="panel" data-testid="research-screening-policy">
            <div class="ph"><span>"Screening policy"</span></div>
            {if !policy_has {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "research.screen_policy_get",
                        "No screening policy is set for this tenant.",
                    )/>
                }
                    .into_any()
            } else {
                view! {
                    <p data-testid="research-screening-policy-status">
                        {format!(
                            "Status {} · reversible audit {}",
                            text(&policy_row, "status"),
                            text(&policy_row, "reversible_audit"),
                        )}
                    </p>
                }
                .into_any()
            }}
        </section>
        {match loaded {
            None => view! {
                <Empty message="Enter a protocol version id to load the screening queue, decisions, conflicts and flow."
                    .to_owned()/>
            }
            .into_any(),
            Some((queue, stage_resource, reliability, decisions, conflicts, flow)) => {
                let assignments = array_field(&queue, "assignments");
                let stages = array_field(&queue, "stages");
                let stage_rows = array_field(&stage_resource, "stages");
                let stages_completed = text(&stage_resource, "completed");
                let completed = text(&queue, "completed");
                let decision_rows = array_field(&decisions, "decisions");
                let conflict_rows = array_field(&conflicts, "conflicts");
                let flow_counts = flow.get("counts").cloned().unwrap_or(Value::Null);
                let flow_completed = text(&flow, "completed");
                let flow_hash = text(&flow, "content_hash");
                view! {
                    <section class="panel" data-testid="research-screening-queue">
                        <div class="ph"><span>"Queue"</span></div>
                        <p class="muted">
                            {format!("Screening complete: {completed}")}
                        </p>
                        {if stages.is_empty() {
                            view! { <Empty message="No screening assignments are recorded.".to_owned()/> }
                                .into_any()
                        } else {
                            view! {
                                <div class="tablewrap">
                                    <table class="table">
                                        <thead>
                                            <tr>
                                                <th>"Stage"</th>
                                                <th>"Total"</th>
                                                <th>"Decided"</th>
                                                <th>"Pending"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {stages
                                                .into_iter()
                                                .map(|row| {
                                                    view! {
                                                        <tr data-testid="research-screening-stage-row">
                                                            <td>
                                                                <span class="mono">{text(&row, "stage")}</span>
                                                            </td>
                                                            <td class="num">{text(&row, "total")}</td>
                                                            <td class="num">{text(&row, "decided")}</td>
                                                            <td class="num">{text(&row, "pending")}</td>
                                                        </tr>
                                                    }
                                                })
                                                .collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }
                            .into_any()
                        }}
                        {if assignments.is_empty() {
                            view! { <Empty message="No screening assignments are in this queue.".to_owned()/> }
                                .into_any()
                        } else {
                            view! {
                                <div class="tablewrap">
                                    <table class="table">
                                        <thead>
                                            <tr>
                                                <th>"Assignment"</th>
                                                <th>"Source"</th>
                                                <th>"Stage"</th>
                                                <th>"Round"</th>
                                                <th>"Reviewer"</th>
                                                <th>"Status"</th>
                                                <th>"Decision"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {assignments
                                                .into_iter()
                                                .map(|row| {
                                                    view! {
                                                        <tr data-testid="research-screening-assignment-row">
                                                            <td>
                                                                <span class="mono">{text(&row, "assignment_id")}</span>
                                                            </td>
                                                            <td>
                                                                <span class="mono">{text(&row, "source_id")}</span>
                                                            </td>
                                                            <td>{text(&row, "stage")}</td>
                                                            <td class="num">{text(&row, "round_number")}</td>
                                                            <td>
                                                                <span class="mono">{text(&row, "reviewer_position_id")}</span>
                                                            </td>
                                                            <td>
                                                                <span class="pill">{text(&row, "assignment_status")}</span>
                                                            </td>
                                                            <td>{first_text(&row, &["decision"])}</td>
                                                        </tr>
                                                    }
                                                })
                                                .collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }
                            .into_any()
                        }}
                    </section>
                    <section class="panel" data-testid="research-screening-reliability">
                        <div class="ph"><span>"Inter-rater reliability"</span></div>
                        {if reliability.is_null() {
                            view! {
                                <Empty message="Reliability is computed once the screening completes."
                                    .to_owned()/>
                            }
                            .into_any()
                        } else {
                            view! {
                                <p data-testid="research-screening-reliability-values">
                                    {format!(
                                        "{} · items {} · raters {} · agreement {} · Cohen {} · Fleiss {} · ICC(1,1) {}",
                                        text(&reliability, "kind"),
                                        text(&reliability, "items"),
                                        text(&reliability, "raters"),
                                        text(&reliability, "agreement_rate"),
                                        text(&reliability, "cohen_kappa"),
                                        text(&reliability, "fleiss_kappa"),
                                        text(&reliability, "icc_1_1"),
                                    )}
                                </p>
                            }
                            .into_any()
                        }}
                    </section>
                    <section class="panel" data-testid="research-screening-decisions">
                        <div class="ph"><span>"Decisions (blinded)"</span></div>
                        {if decision_rows.is_empty() {
                            view! { <Empty message="No screening decisions are recorded.".to_owned()/> }
                                .into_any()
                        } else {
                            view! {
                                <div class="tablewrap">
                                    <table class="table">
                                        <thead>
                                            <tr>
                                                <th>"Source"</th>
                                                <th>"Stage"</th>
                                                <th>"Round"</th>
                                                <th>"Blinded"</th>
                                                <th>"Decision"</th>
                                                <th>"Reason"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {decision_rows
                                                .into_iter()
                                                .map(|row| {
                                                    view! {
                                                        <tr data-testid="research-screening-decision-row">
                                                            <td>
                                                                <span class="mono">{text(&row, "source_id")}</span>
                                                            </td>
                                                            <td>{text(&row, "stage")}</td>
                                                            <td class="num">{text(&row, "round_number")}</td>
                                                            <td>{text(&row, "blinded")}</td>
                                                            <td>{first_text(&row, &["decision"])}</td>
                                                            <td>{first_text(&row, &["reason_code"])}</td>
                                                        </tr>
                                                    }
                                                })
                                                .collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }
                            .into_any()
                        }}
                    </section>
                    <section class="panel" data-testid="research-screening-conflicts">
                        <div class="ph"><span>"Conflicts"</span></div>
                        {if conflict_rows.is_empty() {
                            view! { <Empty message="No screening conflicts are open.".to_owned()/> }
                                .into_any()
                        } else {
                            view! {
                                <div class="tablewrap">
                                    <table class="table">
                                        <thead>
                                            <tr>
                                                <th>"Conflict"</th>
                                                <th>"Source"</th>
                                                <th>"Stage"</th>
                                                <th>"Status"</th>
                                                <th>"Blinded"</th>
                                                <th>"Decisions"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {conflict_rows
                                                .into_iter()
                                                .map(|row| {
                                                    let count = array_field(&row, "decisions")
                                                        .len()
                                                        .to_string();
                                                    view! {
                                                        <tr data-testid="research-screening-conflict-row">
                                                            <td>
                                                                <span class="mono">{text(&row, "id")}</span>
                                                            </td>
                                                            <td>
                                                                <span class="mono">{text(&row, "source_id")}</span>
                                                            </td>
                                                            <td>{text(&row, "stage")}</td>
                                                            <td>
                                                                <span class="pill">{text(&row, "status")}</span>
                                                            </td>
                                                            <td>{text(&row, "blinded")}</td>
                                                            <td class="num">{count}</td>
                                                        </tr>
                                                    }
                                                })
                                                .collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }
                            .into_any()
                        }}
                    </section>
                    <section class="panel" data-testid="research-screening-stages-panel">
                        <div class="ph"><span>"Screening stages"</span></div>
                        <p class="muted">
                            {format!("Screening complete: {stages_completed}")}
                        </p>
                        {if stage_rows.is_empty() {
                            view! { <Empty message="No screening stages are declared for this protocol version.".to_owned()/> }
                                .into_any()
                        } else {
                            view! {
                                <div class="tablewrap">
                                    <table class="table">
                                        <thead>
                                            <tr>
                                                <th>"Stage"</th>
                                                <th>"Reviewers required"</th>
                                                <th>"Total"</th>
                                                <th>"Decided"</th>
                                                <th>"Pending"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {stage_rows
                                                .into_iter()
                                                .map(|row| {
                                                    view! {
                                                        <tr data-testid="research-screen-stage-row">
                                                            <td>
                                                                <span class="mono">{text(&row, "stage")}</span>
                                                            </td>
                                                            <td class="num">{text(&row, "reviewers_required")}</td>
                                                            <td class="num">{text(&row, "total")}</td>
                                                            <td class="num">{text(&row, "decided")}</td>
                                                            <td class="num">{text(&row, "pending")}</td>
                                                        </tr>
                                                    }
                                                })
                                                .collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }
                            .into_any()
                        }}
                    </section>
                    <section class="panel" data-testid="research-screening-flow">
                        <div class="ph"><span>"Flow"</span></div>
                        <p class="muted mono">
                            {format!(
                                "complete {flow_completed} · content hash {flow_hash}",
                            )}
                        </p>
                        <pre class="mono" data-testid="research-screening-flow-counts">
                            {pretty(&flow_counts)}
                        </pre>
                    </section>
                }
                .into_any()
            }
        }}
    }
}

// ── evidence, observations and claims ────────────────────────────────────────────────────────

const EVIDENCE_ACTIONS: [(&str, &str); 16] = [
    ("research.evidence_capture", "Capture evidence"),
    ("research.evidence_snapshot", "Snapshot evidence spine"),
    ("research.object_revise", "Revise object"),
    ("research.observation_propose", "Propose observation"),
    ("research.observation_accept", "Accept observation"),
    ("research.observation_reject", "Reject observation"),
    ("research.observation_supersede", "Supersede observation"),
    ("research.claim_propose", "Propose claim"),
    ("research.claim_accept", "Accept claim"),
    ("research.claim_reject", "Reject claim"),
    ("research.claim_supersede", "Supersede claim"),
    ("research.claim_link_evidence", "Link evidence"),
    ("research.mapping_propose", "Propose mapping"),
    ("research.mapping_accept", "Accept mapping"),
    ("research.mapping_get", "Mapping"),
    ("research.mapping_for_term", "Mappings for term"),
];

#[component]
pub fn ResearchEvidenceScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = use_query_map();
    let requested_claim = query.get_untracked().get("claim").unwrap_or_default();
    let sheet = RwSignal::new(None::<String>);
    let project_id = RwSignal::new(String::new());
    let project_submitted = RwSignal::new(String::new());
    let evidence_id = RwSignal::new(String::new());
    let evidence_submitted = RwSignal::new(String::new());
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let project = project_submitted.get();
        let lookup = evidence_submitted.get();
        let claim = requested_claim.trim().to_owned();
        async move {
            let claims_out = call(ctx, "research.claim_list", json!({ "limit": 100 })).await?;
            let evidence_out = call(ctx, "research.evidence_list", json!({ "limit": 100 })).await?;
            let observations_out =
                call(ctx, "research.observation_list", json!({ "limit": 100 })).await?;
            let protocol_version_id = array_field(&claims_out, "claims")
                .first()
                .and_then(|row| row.get("protocol_version_id"))
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
                .unwrap_or_default();
            let snapshots_out = if protocol_version_id.is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "research.evidence_snapshot_list",
                    json!({ "protocol_version_id": protocol_version_id }),
                )
                .await?
            };
            let snapshot_id = array_field(&snapshots_out, "items")
                .first()
                .map(|row| text(row, "id"))
                .filter(|id| id != "—")
                .unwrap_or_default();
            let snapshot_row = if snapshot_id.is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "research.evidence_snapshot_get",
                    json!({ "snapshot_id": snapshot_id }),
                )
                .await?
            };
            let mappings = if project.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "research.mapping_list",
                    json!({ "project_id": project.trim(), "limit": 100 }),
                )
                .await?
            };
            let evidence_row = if lookup.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "research.evidence_get",
                    json!({ "evidence_id": lookup.trim() }),
                )
                .await?
            };
            let explicit_claim = !claim.is_empty();
            let claim_id = if explicit_claim {
                claim
            } else {
                array_field(&claims_out, "claims")
                    .first()
                    .map(|row| text(row, "id"))
                    .filter(|id| id != "—")
                    .unwrap_or_default()
            };
            // The first claim is auto-selected when the route names none, and its trace may
            // legitimately fail (`422 claim_unresolved_evidence`) without the lists being broken.
            // An auto trace failure renders as a localized empty trace; an explicitly requested
            // `?claim=` failure stays an inline error in the trace panel.
            let (trace, trace_error, trace_note): (Value, Option<String>, Option<String>) =
                if claim_id.is_empty() {
                    (Value::Null, None, None)
                } else {
                    match call(ctx, "research.claim_trace", json!({ "claim_id": claim_id })).await {
                        Ok(trace) => (trace, None, None),
                        Err(error) if explicit_claim => {
                            (Value::Null, Some(error.to_string()), None)
                        }
                        Err(error) => (Value::Null, None, Some(error.to_string())),
                    }
                };
            Ok::<_, ApiError>((
                claims_out,
                evidence_out,
                observations_out,
                mappings,
                evidence_row,
                trace,
                trace_error,
                trace_note,
                snapshots_out,
                snapshot_row,
            ))
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    let buttons = action_buttons(ctx, sheet, &EVIDENCE_ACTIONS);
    view! {
        <section
            class="screen"
            aria-labelledby="research-evidence-title"
            data-testid="research-evidence-screen"
        >
            <header class="screen-head">
                <div>
                    <h1 id="research-evidence-title">"Research evidence"</h1>
                    <p class="muted">
                        "The evidence → observation → claim spine, the terminology mappings and the claim trace: claim → evidence → source → document hash."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            <div class="row">{buttons}</div>
            <div class="filterbar">
                <label class="filter">
                    <span>"Project id (mappings)"</span>
                    <input
                        type="text"
                        placeholder="project id"
                        data-testid="research-mapping-project"
                        on:input=move |event| project_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-mapping-load"
                    on:click=move |_| project_submitted.set(project_id.get())
                >
                    "Load mappings"
                </button>
                <label class="filter">
                    <span>"Evidence id"</span>
                    <input
                        type="text"
                        placeholder="evidence id"
                        data-testid="research-evidence-id"
                        on:input=move |event| evidence_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-evidence-load"
                    on:click=move |_| evidence_submitted.set(evidence_id.get())
                >
                    "Load evidence"
                </button>
            </div>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok((
                    claims,
                    evidence,
                    observations,
                    mappings,
                    evidence_row,
                    trace,
                    trace_error,
                    trace_note,
                    snapshots,
                    snapshot_row,
                ))) => {
                    view! {
                        <EvidenceBody
                            claims=claims
                            evidence=evidence
                            observations=observations
                            mappings=mappings
                            evidence_row=evidence_row
                            trace=trace
                            trace_error=trace_error
                            trace_note=trace_note
                            snapshots=snapshots
                            snapshot_row=snapshot_row
                        />
                    }
                    .into_any()
                }
            }}
            {move || sheet.get().map(|name| {
                view! {
                    <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                        <div
                            class="palette sheet-modal"
                            on:click=move |event| event.stop_propagation()
                        >
                            <ActionSheet
                                action=name
                                binding=None
                                on_refresh=Some(retry)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
        </section>
    }
}

#[component]
fn EvidenceBody(
    claims: Value,
    evidence: Value,
    observations: Value,
    mappings: Value,
    evidence_row: Value,
    trace: Value,
    trace_error: Option<String>,
    trace_note: Option<String>,
    snapshots: Value,
    snapshot_row: Value,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let claim_rows = array_field(&claims, "claims");
    let evidence_rows = array_field(&evidence, "evidence");
    let observation_rows = array_field(&observations, "observations");
    let mapping_rows = array_field(&mappings, "mappings");
    let mappings_has = !mappings.is_null();
    let snapshot_rows = array_field(&snapshots, "items");
    let snapshots_has = !snapshots.is_null();
    let snapshot_has = !snapshot_row.is_null();
    let evidence_has = !evidence_row.is_null();
    let trace_has = !trace.is_null();
    let trace_claim = trace.get("claim").cloned().unwrap_or(Value::Null);
    let trace_evidence = array_field(&trace, "evidence");
    let trace_cited_by = array_field(&trace, "cited_by");
    view! {
        <section class="panel" data-testid="research-claim-trace">
            <div class="ph"><span>"Claim trace"</span></div>
            {if !trace_has {
                if let Some(detail) = trace_error {
                    view! {
                        <div class="problem" role="alert" data-testid="research-trace-error">
                            <p>{detail}</p>
                        </div>
                    }
                    .into_any()
                } else if let Some(detail) = trace_note {
                    view! {
                        <Empty message=format!("The selected claim's trace is unavailable: {detail}")/>
                    }
                    .into_any()
                } else {
                    view! {
                        <Empty message=if ctx.has_action("research.claim_trace") {
                            "No claim is selected: open a claim or pass ?claim=<id> in the route."
                                .to_owned()
                        } else {
                            empty_or_gap(ctx, "research.claim_trace", "")
                        }/>
                    }
                    .into_any()
                }
            } else {
                view! {
                    <div data-testid="research-trace-claim">
                        <p>
                            <strong>{text(&trace_claim, "statement")}</strong>
                        </p>
                        <p class="muted">
                            {format!(
                                "claim {} · kind {} · state {} · interpretation {} · resolvable {}",
                                text(&trace_claim, "id"),
                                text(&trace_claim, "kind"),
                                text(&trace_claim, "state"),
                                first_text(&trace_claim, &["interpretation_state"]),
                                text(&trace, "resolvable"),
                            )}
                        </p>
                    </div>
                    {if trace_evidence.is_empty() {
                        view! {
                            <Empty message="The claim cites no evidence yet.".to_owned()/>
                        }
                        .into_any()
                    } else {
                        view! {
                            {trace_evidence
                                .into_iter()
                                .map(|link| {
                                    let relation = text(&link, "relation");
                                    let note = text(&link, "note");
                                    let row = link.get("evidence").cloned().unwrap_or(Value::Null);
                                    let resolution = link
                                        .get("resolution")
                                        .cloned()
                                        .unwrap_or(Value::Null);
                                    let evidence_ref = text(&row, "id");
                                    let quote = text(&row, "quote");
                                    let locator = text(&row, "locator");
                                    let evidence_hash = text(&row, "content_hash");
                                    let source_ref = first_text(
                                        &row,
                                        &["research_source_id", "source_id"],
                                    );
                                    let document_ref = text(&row, "document_id");
                                    let document_hash =
                                        first_text(&resolution, &["document_hash"]);
                                    let source_hash =
                                        first_text(&resolution, &["research_source_hash"]);
                                    view! {
                                        <article
                                            class="panel"
                                            data-testid="research-trace-evidence"
                                        >
                                            <p class="muted">
                                                {format!("{relation} · {note}")}
                                            </p>
                                            <p>
                                                <span class="mono">{evidence_ref}</span>
                                                " · "
                                                <span class="mono">{evidence_hash}</span>
                                            </p>
                                            <blockquote>{quote}</blockquote>
                                            <p class="muted mono">
                                                {format!("locator {locator}")}
                                            </p>
                                            <p data-testid="research-trace-source">
                                                {format!("source {source_ref} · source hash {source_hash}")}
                                            </p>
                                            <p class="mono" data-testid="research-trace-document-hash">
                                                {format!("document {document_ref} · document hash {document_hash}")}
                                            </p>
                                        </article>
                                    }
                                })
                                .collect_view()}
                        }
                        .into_any()
                    }}
                }
                .into_any()
            }}
            {(!trace_cited_by.is_empty()).then(move || view! {
                <div data-testid="research-trace-cited-by">
                    <h3>"Cited by"</h3>
                    <ul>
                        {trace_cited_by
                            .into_iter()
                            .map(|row| {
                                view! {
                                    <li>
                                        <span class="mono">{text(&row, "id")}</span>
                                        {format!(" · {} · {}", text(&row, "state"), text(&row, "statement"))}
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </div>
            })}
        </section>
        <section class="panel" data-testid="research-claims-table">
            <div class="ph"><span>"Claims"</span></div>
            {if claim_rows.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "research.claim_list",
                        "No research claims are recorded.",
                    )/>
                }
                    .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Claim"</th>
                                    <th>"Kind"</th>
                                    <th>"Statement"</th>
                                    <th>"State"</th>
                                    <th>"Interpretation"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {claim_rows
                                    .into_iter()
                                    .map(|row| {
                                        view! {
                                            <tr data-testid="research-claim-row">
                                                <td>
                                                    <span class="mono">{text(&row, "id")}</span>
                                                </td>
                                                <td>{text(&row, "kind")}</td>
                                                <td>{text(&row, "statement")}</td>
                                                <td>
                                                    <span class="pill">{text(&row, "state")}</span>
                                                </td>
                                                <td>{first_text(&row, &["interpretation_state"])}</td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-evidence-table">
            <div class="ph"><span>"Evidence"</span></div>
            {if evidence_rows.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "research.evidence_list",
                        "No evidence is captured.",
                    )/>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Evidence"</th>
                                    <th>"Source"</th>
                                    <th>"Document"</th>
                                    <th>"Locator"</th>
                                    <th>"Content hash"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {evidence_rows
                                    .into_iter()
                                    .map(|row| {
                                        let source_ref = first_text(
                                            &row,
                                            &["research_source_id", "source_id"],
                                        );
                                        view! {
                                            <tr data-testid="research-evidence-row">
                                                <td>
                                                    <span class="mono">{text(&row, "id")}</span>
                                                </td>
                                                <td>
                                                    <span class="mono">{source_ref}</span>
                                                </td>
                                                <td>
                                                    <span class="mono">{text(&row, "document_id")}</span>
                                                </td>
                                                <td>{text(&row, "locator")}</td>
                                                <td>
                                                    <span class="mono">{text(&row, "content_hash")}</span>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-evidence-detail">
            <div class="ph"><span>"Evidence detail"</span></div>
            {if !evidence_has {
                view! {
                    <Empty message="Enter an evidence id to load one evidence row.".to_owned()/>
                }
                .into_any()
            } else {
                view! {
                    <p>
                        <span class="mono">{text(&evidence_row, "id")}</span>
                        " · "
                        <span class="mono">{text(&evidence_row, "content_hash")}</span>
                    </p>
                    <blockquote>{text(&evidence_row, "quote")}</blockquote>
                    <p class="muted mono">{format!("locator {}", text(&evidence_row, "locator"))}</p>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-observations-table">
            <div class="ph"><span>"Observations"</span></div>
            {if observation_rows.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "research.observation_list",
                        "No observations are recorded.",
                    )/>
                }
                    .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Observation"</th>
                                    <th>"Subject"</th>
                                    <th>"Field"</th>
                                    <th>"Value"</th>
                                    <th>"State"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {observation_rows
                                    .into_iter()
                                    .map(|row| {
                                        view! {
                                            <tr data-testid="research-observation-row">
                                                <td>
                                                    <span class="mono">{text(&row, "id")}</span>
                                                </td>
                                                <td>{text(&row, "subject")}</td>
                                                <td>{text(&row, "field")}</td>
                                                <td>{text(&row, "value")}</td>
                                                <td>
                                                    <span class="pill">{text(&row, "state")}</span>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-mappings-table">
            <div class="ph"><span>"Terminology mappings"</span></div>
            {if !mappings_has {
                view! {
                    <Empty message="Enter a project id to load the terminology mappings."
                        .to_owned()/>
                }
                .into_any()
            } else if mapping_rows.is_empty() {
                view! {
                    <Empty message="No terminology mappings are recorded for this project."
                        .to_owned()/>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"From"</th>
                                    <th>"To"</th>
                                    <th>"Relation"</th>
                                    <th>"Method"</th>
                                    <th>"Claim state"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {mapping_rows
                                    .into_iter()
                                    .map(|row| {
                                        view! {
                                            <tr data-testid="research-mapping-row">
                                                <td>
                                                    <span class="mono">
                                                        {format!("{}:{}", text(&row, "from_vocabulary"), text(&row, "from_code"))}
                                                    </span>
                                                </td>
                                                <td>
                                                    <span class="mono">
                                                        {format!("{}:{}", text(&row, "to_vocabulary"), text(&row, "to_code"))}
                                                    </span>
                                                </td>
                                                <td>{text(&row, "relation")}</td>
                                                <td>{text(&row, "method")}</td>
                                                <td>
                                                    <span class="pill">{text(&row, "claim_state")}</span>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-snapshots-panel">
            <div class="ph"><span>"Evidence snapshots"</span></div>
            {if !snapshots_has {
                view! {
                    <Empty message="Enter a claim or observation under a protocol version to list its evidence snapshots."
                        .to_owned()/>
                }
                .into_any()
            } else {
                view! {
                    {if snapshot_rows.is_empty() {
                        view! { <Empty message="No evidence snapshots are recorded for this protocol version.".to_owned()/> }
                            .into_any()
                    } else {
                        view! {
                            <div class="tablewrap">
                                <table class="table">
                                    <thead>
                                        <tr>
                                            <th>"Snapshot"</th>
                                            <th>"Content hash"</th>
                                            <th>"Members"</th>
                                            <th>"Created"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {snapshot_rows
                                            .into_iter()
                                            .map(|row| {
                                                view! {
                                                    <tr data-testid="research-snapshot-row">
                                                        <td>
                                                            <span class="mono">{text(&row, "id")}</span>
                                                        </td>
                                                        <td>
                                                            <span class="mono">{text(&row, "content_hash")}</span>
                                                        </td>
                                                        <td class="num">{text(&row, "member_count")}</td>
                                                        <td>
                                                            <small class="mono">{text(&row, "created_at")}</small>
                                                        </td>
                                                    </tr>
                                                }
                                            })
                                            .collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        }
                        .into_any()
                    }}
                    {if snapshot_has {
                        view! {
                            <p class="muted mono" data-testid="research-snapshot-detail">
                                {format!(
                                    "snapshot {} · content hash {} · {} members",
                                    text(&snapshot_row, "id"),
                                    text(&snapshot_row, "content_hash"),
                                    text(&snapshot_row, "member_count"),
                                )}
                            </p>
                        }
                        .into_any()
                    } else {
                        view! { <p></p> }.into_any()
                    }}
                }
                .into_any()
            }}
        </section>
    }
}

// ── analysis ─────────────────────────────────────────────────────────────────────────────────

const ANALYSIS_ACTIONS: [(&str, &str); 2] = [
    ("research.analysis_spec", "New analysis spec"),
    ("research.analysis_run", "Run analysis"),
];

#[component]
pub fn ResearchAnalysisScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let sheet = RwSignal::new(None::<String>);
    let run_id = RwSignal::new(String::new());
    let submitted = RwSignal::new(String::new());
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let run = submitted.get();
        async move {
            let list = call(ctx, "research.analysis_get", json!({ "limit": 20 })).await?;
            let manifest = if run.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "research.manifest_build",
                    json!({ "run_id": run.trim() }),
                )
                .await?
            };
            let verify = if run.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "research.snapshot_verify",
                    json!({ "run_id": run.trim() }),
                )
                .await?
            };
            Ok::<_, ApiError>((list, manifest, verify))
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    let buttons = action_buttons(ctx, sheet, &ANALYSIS_ACTIONS);
    view! {
        <section
            class="screen"
            aria-labelledby="research-analysis-title"
            data-testid="research-analysis-screen"
        >
            <header class="screen-head">
                <div>
                    <h1 id="research-analysis-title">"Research analysis"</h1>
                    <p class="muted">
                        "Content-addressed analysis specs and their runs, the reproducibility manifest and the snapshot verification."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            <div class="row">{buttons}</div>
            <div class="filterbar">
                <label class="filter">
                    <span>"Run id"</span>
                    <input
                        type="text"
                        placeholder="analysis run id"
                        data-testid="research-analysis-run"
                        on:input=move |event| run_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-analysis-load"
                    on:click=move |_| submitted.set(run_id.get())
                >
                    "Build manifest"
                </button>
            </div>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok((list, manifest, verify))) => {
                    view! { <AnalysisBody list=list manifest=manifest verify=verify/> }
                        .into_any()
                }
            }}
            {move || sheet.get().map(|name| {
                view! {
                    <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                        <div
                            class="palette sheet-modal"
                            on:click=move |event| event.stop_propagation()
                        >
                            <ActionSheet
                                action=name
                                binding=None
                                on_refresh=Some(retry)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
        </section>
    }
}

#[component]
fn AnalysisBody(list: Value, manifest: Value, verify: Value) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let runs = array_field(&list, "runs");
    let manifest_has = !manifest.is_null();
    let verify_has = !verify.is_null();
    view! {
        <section class="panel" data-testid="research-analysis-runs">
            <div class="ph"><span>"Analysis runs"</span></div>
            {if runs.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "research.analysis_get",
                        "No research analysis runs are recorded.",
                    )/>
                }
                    .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Run"</th>
                                    <th>"Spec"</th>
                                    <th>"Engine"</th>
                                    <th>"Version"</th>
                                    <th>"Result hash"</th>
                                    <th>"Created"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {runs
                                    .into_iter()
                                    .map(|row| {
                                        view! {
                                            <tr data-testid="research-analysis-run-row">
                                                <td>
                                                    <span class="mono">{text(&row, "run_id")}</span>
                                                </td>
                                                <td>
                                                    <span class="mono">{text(&row, "spec_id")}</span>
                                                </td>
                                                <td>{text(&row, "engine")}</td>
                                                <td>{text(&row, "engine_version")}</td>
                                                <td>
                                                    <span class="mono">{text(&row, "result_hash")}</span>
                                                </td>
                                                <td>
                                                    <small class="mono">{text(&row, "created_at")}</small>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-analysis-manifest">
            <div class="ph"><span>"Reproducibility manifest"</span></div>
            {if !manifest_has {
                view! {
                    <Empty message="Enter a run id to build the reproducibility manifest."
                        .to_owned()/>
                }
                .into_any()
            } else {
                view! { <pre class="mono">{pretty(&manifest)}</pre> }.into_any()
            }}
        </section>
        <section class="panel" data-testid="research-analysis-verify">
            <div class="ph"><span>"Snapshot verification"</span></div>
            {if !verify_has {
                view! {
                    <Empty message="Enter a run id to verify the run's snapshot.".to_owned()/>
                }
                .into_any()
            } else {
                view! { <pre class="mono">{pretty(&verify)}</pre> }.into_any()
            }}
        </section>
    }
}

// ── outputs, imports and sealed exports ──────────────────────────────────────────────────────

const OUTPUT_ACTIONS: [(&str, &str); 12] = [
    ("research.output_prepare", "Prepare output"),
    ("research.output_compile", "Compile output"),
    ("research.output_publish", "Publish output"),
    ("research.output_signoff", "Sign off output"),
    ("research.output_export", "Seal export"),
    ("research.import_create", "Import batch"),
    ("research.media_search", "Media search"),
    ("research.media_transcript", "Media transcript"),
    ("research.repo_read", "Repo read"),
    ("research.repo_snapshot", "Repo snapshot"),
    ("research.artifact_lookup", "Artifact lookup"),
    ("research.book_query", "Book query"),
];

#[component]
pub fn ResearchOutputsScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let sheet = RwSignal::new(None::<String>);
    let batch_id = RwSignal::new(String::new());
    let version_id = RwSignal::new(String::new());
    let quarantine_batch = RwSignal::new(String::new());
    let quarantine_version = RwSignal::new(String::new());
    let export_id = RwSignal::new(String::new());
    let export_submitted = RwSignal::new(String::new());
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let batch = quarantine_batch.get();
        let version = quarantine_version.get();
        let export = export_submitted.get();
        async move {
            let outputs = call(ctx, "research.output_get", json!({ "limit": 20 })).await?;
            let imports = call(ctx, "research.import_get", json!({ "limit": 20 })).await?;
            let quarantine = if batch.trim().is_empty() && version.trim().is_empty() {
                Value::Null
            } else {
                let mut input = serde_json::Map::new();
                if !batch.trim().is_empty() {
                    input.insert(
                        "batch_id".to_owned(),
                        Value::String(batch.trim().to_owned()),
                    );
                }
                if !version.trim().is_empty() {
                    input.insert(
                        "protocol_version_id".to_owned(),
                        Value::String(version.trim().to_owned()),
                    );
                }
                call(ctx, "research.quarantine_list", Value::Object(input)).await?
            };
            let export_row = if export.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "research.export_verify",
                    json!({ "export_id": export.trim() }),
                )
                .await?
            };
            Ok::<_, ApiError>((outputs, imports, quarantine, export_row))
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    let buttons = action_buttons(ctx, sheet, &OUTPUT_ACTIONS);
    view! {
        <section
            class="screen"
            aria-labelledby="research-outputs-title"
            data-testid="research-outputs-screen"
        >
            <header class="screen-head">
                <div>
                    <h1 id="research-outputs-title">"Research outputs"</h1>
                    <p class="muted">
                        "Prepared, compiled and published research outputs, bulk import batches with quarantine, and sealed export bundles."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            <div class="row">{buttons}</div>
            <div class="filterbar">
                <label class="filter">
                    <span>"Batch id"</span>
                    <input
                        type="text"
                        placeholder="import batch id"
                        data-testid="research-quarantine-batch"
                        on:input=move |event| batch_id.set(event_target_value(&event))
                    />
                </label>
                <label class="filter">
                    <span>"Protocol version"</span>
                    <input
                        type="text"
                        placeholder="protocol version id"
                        data-testid="research-quarantine-version"
                        on:input=move |event| version_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-quarantine-load"
                    on:click=move |_| {
                        quarantine_batch.set(batch_id.get());
                        quarantine_version.set(version_id.get());
                    }
                >
                    "Load quarantine"
                </button>
                <label class="filter">
                    <span>"Export id"</span>
                    <input
                        type="text"
                        placeholder="export id"
                        data-testid="research-export-id"
                        on:input=move |event| export_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-export-load"
                    on:click=move |_| export_submitted.set(export_id.get())
                >
                    "Verify export"
                </button>
            </div>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok((outputs, imports, quarantine, export_row))) => {
                    view! {
                        <OutputsBody
                            outputs=outputs
                            imports=imports
                            quarantine=quarantine
                            export_row=export_row
                        />
                    }
                    .into_any()
                }
            }}
            {move || sheet.get().map(|name| {
                view! {
                    <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                        <div
                            class="palette sheet-modal"
                            on:click=move |event| event.stop_propagation()
                        >
                            <ActionSheet
                                action=name
                                binding=None
                                on_refresh=Some(retry)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
        </section>
    }
}

#[component]
fn OutputsBody(
    outputs: Value,
    imports: Value,
    quarantine: Value,
    export_row: Value,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let output_rows = array_field(&outputs, "outputs");
    let batch_rows = array_field(&imports, "batches");
    let quarantine_rows = array_field(&quarantine, "records");
    let quarantine_has = !quarantine.is_null();
    let export_has = !export_row.is_null();
    let export_detail = export_row.get("export").cloned().unwrap_or(Value::Null);
    view! {
        <section class="panel" data-testid="research-outputs-table">
            <div class="ph"><span>"Outputs"</span></div>
            {if output_rows.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "research.output_get",
                        "No research outputs are recorded.",
                    )/>
                }
                    .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Output"</th>
                                    <th>"Template"</th>
                                    <th>"Status"</th>
                                    <th>"Snapshot hash"</th>
                                    <th>"Artifact hash"</th>
                                    <th>"Created"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {output_rows
                                    .into_iter()
                                    .map(|row| {
                                        view! {
                                            <tr data-testid="research-output-row">
                                                <td>
                                                    <span class="mono">{text(&row, "output_id")}</span>
                                                </td>
                                                <td>{text(&row, "template_name")}</td>
                                                <td>
                                                    <span class="pill">{text(&row, "status")}</span>
                                                </td>
                                                <td>
                                                    <span class="mono">{text(&row, "snapshot_hash")}</span>
                                                </td>
                                                <td>
                                                    <span class="mono">{text(&row, "artifact_hash")}</span>
                                                </td>
                                                <td>
                                                    <small class="mono">{text(&row, "created_at")}</small>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-imports-table">
            <div class="ph"><span>"Import batches"</span></div>
            {if batch_rows.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "research.import_get",
                        "No import batches are recorded.",
                    )/>
                }
                    .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Batch"</th>
                                    <th>"Source system"</th>
                                    <th>"Records"</th>
                                    <th>"Imported"</th>
                                    <th>"Quarantined"</th>
                                    <th>"Created"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {batch_rows
                                    .into_iter()
                                    .map(|row| {
                                        view! {
                                            <tr data-testid="research-import-row">
                                                <td>
                                                    <span class="mono">{text(&row, "id")}</span>
                                                </td>
                                                <td>{text(&row, "source_system")}</td>
                                                <td class="num">{text(&row, "record_count")}</td>
                                                <td class="num">{text(&row, "imported_count")}</td>
                                                <td class="num">
                                                    {text(&row, "quarantined_count")}
                                                </td>
                                                <td>
                                                    <small class="mono">{text(&row, "created_at")}</small>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-quarantine-panel">
            <div class="ph"><span>"Quarantine"</span></div>
            {if !quarantine_has {
                view! {
                    <Empty message="Enter a batch id or a protocol version id to list quarantined records."
                        .to_owned()/>
                }
                .into_any()
            } else if quarantine_rows.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "research.quarantine_list",
                        "No records are quarantined for this scope.",
                    )/>
                }
                    .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>"Record"</th>
                                    <th>"Batch"</th>
                                    <th>"Status"</th>
                                    <th>"Reason"</th>
                                    <th>"Record hash"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {quarantine_rows
                                    .into_iter()
                                    .map(|row| {
                                        view! {
                                            <tr data-testid="research-quarantine-row">
                                                <td>
                                                    <span class="mono">{text(&row, "id")}</span>
                                                </td>
                                                <td>
                                                    <span class="mono">{text(&row, "import_batch_id")}</span>
                                                </td>
                                                <td>
                                                    <span class="pill">{text(&row, "status")}</span>
                                                </td>
                                                <td>{first_text(&row, &["quarantine_reason"])}</td>
                                                <td>
                                                    <span class="mono">{text(&row, "record_hash")}</span>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-export-panel">
            <div class="ph"><span>"Sealed export"</span></div>
            {if !export_has {
                view! {
                    <Empty message="Enter an export id to verify a sealed export bundle."
                        .to_owned()/>
                }
                .into_any()
            } else {
                view! {
                    <p data-testid="research-export-verdict">
                        {format!(
                            "verdict {} · stored {} · recomputed {} · output status {}",
                            text(&export_row, "verdict"),
                            text(&export_row, "stored_hash"),
                            first_text(&export_row, &["recomputed_hash"]),
                            first_text(&export_row, &["output_status"]),
                        )}
                    </p>
                    <p class="muted mono">
                        {format!(
                            "export {} · output {} · document {} · bundle hash {}",
                            text(&export_detail, "id"),
                            text(&export_detail, "output_id"),
                            text(&export_detail, "document_id"),
                            text(&export_detail, "bundle_hash"),
                        )}
                    </p>
                }
                .into_any()
            }}
        </section>
    }
}

// ── business research (R16-C): the strategy consumer's research citation links ──────────────

const BUSINESS_ACTIONS: [(&str, &str); 2] = [
    ("strategy.claim_cite_research", "Cite research on claim"),
    (
        "strategy.brand_fact_cite_research",
        "Cite research on brand fact",
    ),
];

/// The first non-empty array field among `keys`, or an empty list: `strategy.brand_fact_by_research`
/// is the newest reverse read and its row list is rendered from whichever named array it carries.
fn first_array_field(value: &Value, keys: &[&str]) -> Vec<Value> {
    for key in keys {
        if let Some(rows) = value.get(*key).and_then(Value::as_array) {
            return rows.to_vec();
        }
    }
    Vec::new()
}

/// The non-empty string entries of a JSON array, or an empty list.
fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(|item| item.trim())
                .filter(|item| !item.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// A readable summary of a brand-fact document (`BrandFacts`: palette, typography, voice), or
/// `—` when the document declares none of them. `StrategyBrandFactByResearchOut` carries
/// `brand_facts`, not a `text`/`statement` field.
fn brand_facts_summary(value: &Value) -> String {
    let Some(object) = value.as_object() else {
        return "—".to_owned();
    };
    let mut parts = Vec::new();
    let palette = string_list(object.get("palette"));
    if !palette.is_empty() {
        parts.push(format!("palette: {}", palette.join(", ")));
    }
    let typography = string_list(object.get("typography"));
    if !typography.is_empty() {
        parts.push(format!("typography: {}", typography.join(", ")));
    }
    if let Some(voice) = object.get("voice").and_then(Value::as_object) {
        let required = string_list(voice.get("required_terms"));
        if !required.is_empty() {
            parts.push(format!("required terms: {}", required.join(", ")));
        }
        let forbidden = string_list(voice.get("forbidden_terms"));
        if !forbidden.is_empty() {
            parts.push(format!("forbidden terms: {}", forbidden.join(", ")));
        }
    }
    if parts.is_empty() {
        "—".to_owned()
    } else {
        parts.join(" · ")
    }
}

#[component]
pub fn BusinessResearchScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let sheet = RwSignal::new(None::<String>);
    let claim_id = RwSignal::new(String::new());
    let brand_fact_id = RwSignal::new(String::new());
    let research_claim_id = RwSignal::new(String::new());
    let claim_submitted = RwSignal::new(String::new());
    let brand_submitted = RwSignal::new(String::new());
    let research_claim_submitted = RwSignal::new(String::new());
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let claim = claim_submitted.get();
        let brand = brand_submitted.get();
        let research_claim = research_claim_submitted.get();
        async move {
            let claim_citations = if claim.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "strategy.claim_research",
                    json!({ "claim_id": claim.trim() }),
                )
                .await?
            };
            let brand_citations = if brand.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "strategy.brand_fact_research",
                    json!({ "brand_fact_id": brand.trim() }),
                )
                .await?
            };
            let claim_by_research = if research_claim.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "strategy.claim_by_research",
                    json!({ "claim_id": research_claim.trim() }),
                )
                .await?
            };
            let brand_by_research = if research_claim.trim().is_empty() {
                Value::Null
            } else {
                call(
                    ctx,
                    "strategy.brand_fact_by_research",
                    json!({ "claim_id": research_claim.trim() }),
                )
                .await?
            };
            Ok::<_, ApiError>((
                claim_citations,
                brand_citations,
                claim_by_research,
                brand_by_research,
            ))
        }
    });
    let retry = Callback::new(move |_| data.refetch());
    let buttons = action_buttons(ctx, sheet, &BUSINESS_ACTIONS);
    view! {
        <section
            class="screen"
            aria-labelledby="research-business-title"
            data-testid="research-business-screen"
        >
            <header class="screen-head">
                <div>
                    <h1 id="research-business-title">"Business research"</h1>
                    <p class="muted">
                        "The strategy consumer's research citation links: accepted research claims cited by strategy claims and brand facts, and the reverse reads that name the strategy claims and brand facts citing a research claim."
                    </p>
                </div>
                <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
            </header>
            <div class="row">{buttons}</div>
            <div class="filterbar">
                <label class="filter">
                    <span>"Strategy claim id"</span>
                    <input
                        type="text"
                        placeholder="strategy claim id"
                        data-testid="research-business-claim-id"
                        on:input=move |event| claim_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-business-claim-load"
                    on:click=move |_| claim_submitted.set(claim_id.get())
                >
                    "Load claim citations"
                </button>
                <label class="filter">
                    <span>"Brand fact id"</span>
                    <input
                        type="text"
                        placeholder="brand fact id"
                        data-testid="research-business-brand-fact-id"
                        on:input=move |event| brand_fact_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-business-brand-load"
                    on:click=move |_| brand_submitted.set(brand_fact_id.get())
                >
                    "Load brand citations"
                </button>
                <label class="filter">
                    <span>"Research claim id"</span>
                    <input
                        type="text"
                        placeholder="research claim id"
                        data-testid="research-business-research-claim-id"
                        on:input=move |event| research_claim_id.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    type="button"
                    data-testid="research-business-research-claim-load"
                    on:click=move |_| research_claim_submitted.set(research_claim_id.get())
                >
                    "Load citing strategy rows"
                </button>
            </div>
            {move || match data.get() {
                None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok((claim_citations, brand_citations, claim_by_research, brand_by_research))) => {
                    view! {
                        <BusinessBody
                            claim_citations=claim_citations
                            brand_citations=brand_citations
                            claim_by_research=claim_by_research
                            brand_by_research=brand_by_research
                        />
                    }
                    .into_any()
                }
            }}
            {move || sheet.get().map(|name| {
                view! {
                    <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                        <div
                            class="palette sheet-modal"
                            on:click=move |event| event.stop_propagation()
                        >
                            <ActionSheet
                                action=name
                                binding=None
                                on_refresh=Some(retry)
                                on_close=Callback::new(move |_| sheet.set(None))
                            />
                        </div>
                    </div>
                }
            })}
        </section>
    }
}

#[component]
fn BusinessBody(
    claim_citations: Value,
    brand_citations: Value,
    claim_by_research: Value,
    brand_by_research: Value,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let claim_has = !claim_citations.is_null();
    let brand_has = !brand_citations.is_null();
    let claim_by_has = !claim_by_research.is_null();
    let brand_by_has = !brand_by_research.is_null();
    let claim_rows = array_field(&claim_citations, "research");
    let brand_rows = array_field(&brand_citations, "cites");
    let claim_by_rows = array_field(&claim_by_research, "claims");
    let brand_by_rows = first_array_field(
        &brand_by_research,
        &["brand_facts", "facts", "claims", "cites", "items"],
    );
    view! {
        <section class="panel" data-testid="research-business-claim-citations">
            <div class="ph"><span>"Strategy claim research citations"</span></div>
            {if !claim_has {
                view! {
                    <Empty message="Enter a strategy claim id to list the research claims it cites."
                        .to_owned()/>
                }
                .into_any()
            } else if claim_rows.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "strategy.claim_research",
                        "No research claims are cited by this strategy claim.",
                    )/>
                }
                .into_any()
            } else {
                view! {
                    <p class="muted" data-testid="research-business-claim-summary">
                        {format!(
                            "{} · status {}",
                            first_text(&claim_citations, &["text"]),
                            text(&claim_citations, "status"),
                        )}
                    </p>
                    <div class="tablewrap">
                        <table class="table" data-testid="research-business-claim-citations-table">
                            <thead>
                                <tr>
                                    <th>"Research claim"</th>
                                    <th>"Kind"</th>
                                    <th>"Statement"</th>
                                    <th>"State"</th>
                                    <th>"Relation"</th>
                                    <th>"Evidence"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {claim_rows
                                    .into_iter()
                                    .map(|row| {
                                        view! {
                                            <tr data-testid="research-business-claim-citation-row">
                                                <td>
                                                    <span class="mono">
                                                        {text(&row, "research_claim_id")}
                                                    </span>
                                                </td>
                                                <td>{text(&row, "kind")}</td>
                                                <td>{text(&row, "statement")}</td>
                                                <td>
                                                    <span class="pill">{text(&row, "state")}</span>
                                                </td>
                                                <td>{text(&row, "relation")}</td>
                                                <td>
                                                    <span class="mono">
                                                        {first_text(&row, &["evidence_id"])}
                                                    </span>
                                                </td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-business-brand-citations">
            <div class="ph"><span>"Brand fact research citations"</span></div>
            {if !brand_has {
                view! {
                    <Empty message="Enter a brand fact id to list the research claims it cites."
                        .to_owned()/>
                }
                .into_any()
            } else if brand_rows.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "strategy.brand_fact_research",
                        "No research claims are cited by this brand fact.",
                    )/>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table" data-testid="research-business-brand-citations-table">
                            <thead>
                                <tr>
                                    <th>"Brand fact"</th>
                                    <th>"Research claim"</th>
                                    <th>"Kind"</th>
                                    <th>"Statement"</th>
                                    <th>"State"</th>
                                    <th>"Relation"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {brand_rows
                                    .into_iter()
                                    .map(|row| {
                                        view! {
                                            <tr data-testid="research-business-brand-citation-row">
                                                <td>
                                                    <span class="mono">
                                                        {text(&row, "strategy_brand_fact_id")}
                                                    </span>
                                                </td>
                                                <td>
                                                    <span class="mono">
                                                        {text(&row, "research_claim_id")}
                                                    </span>
                                                </td>
                                                <td>{text(&row, "kind")}</td>
                                                <td>{text(&row, "statement")}</td>
                                                <td>
                                                    <span class="pill">{text(&row, "state")}</span>
                                                </td>
                                                <td>{text(&row, "relation")}</td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-business-claim-by-research">
            <div class="ph"><span>"Strategy claims citing a research claim"</span></div>
            {if !claim_by_has {
                view! {
                    <Empty message="Enter a research claim id to list the strategy claims citing it."
                        .to_owned()/>
                }
                .into_any()
            } else if claim_by_rows.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "strategy.claim_by_research",
                        "No strategy claims cite this research claim.",
                    )/>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table" data-testid="research-business-claim-by-research-table">
                            <thead>
                                <tr>
                                    <th>"Strategy claim"</th>
                                    <th>"Set"</th>
                                    <th>"Text"</th>
                                    <th>"Status"</th>
                                    <th>"Research state"</th>
                                    <th>"Relation"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {claim_by_rows
                                    .into_iter()
                                    .map(|row| {
                                        view! {
                                            <tr data-testid="research-business-claim-by-research-row">
                                                <td>
                                                    <span class="mono">{text(&row, "id")}</span>
                                                </td>
                                                <td>{text(&row, "set_title")}</td>
                                                <td>{text(&row, "text")}</td>
                                                <td>
                                                    <span class="pill">{text(&row, "status")}</span>
                                                </td>
                                                <td>{text(&row, "research_claim_state")}</td>
                                                <td>{text(&row, "relation")}</td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
        <section class="panel" data-testid="research-business-brand-by-research">
            <div class="ph"><span>"Brand facts citing a research claim"</span></div>
            {if !brand_by_has {
                view! {
                    <Empty message="Enter a research claim id to list the brand facts citing it."
                        .to_owned()/>
                }
                .into_any()
            } else if brand_by_rows.is_empty() {
                view! {
                    <Empty message=empty_or_gap(
                        ctx,
                        "strategy.brand_fact_by_research",
                        "No brand facts cite this research claim.",
                    )/>
                }
                .into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table" data-testid="research-business-brand-by-research-table">
                            <thead>
                                <tr>
                                    <th>"Brand fact"</th>
                                    <th>"Research claim"</th>
                                    <th>"Set"</th>
                                    <th>"Brand facts"</th>
                                    <th>"Status"</th>
                                    <th>"Relation"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {brand_by_rows
                                    .into_iter()
                                    .map(|row| {
                                        let brand_facts = row
                                            .get("brand_facts")
                                            .map(brand_facts_summary)
                                            .unwrap_or_else(|| "—".to_owned());
                                        view! {
                                            <tr data-testid="research-business-brand-by-research-row">
                                                <td>
                                                    <span class="mono">
                                                        {first_text(
                                                            &row,
                                                            &[
                                                                "id",
                                                                "strategy_brand_fact_id",
                                                                "brand_fact_id",
                                                            ],
                                                        )}
                                                    </span>
                                                </td>
                                                <td>
                                                    <span class="mono">
                                                        {first_text(
                                                            &row,
                                                            &[
                                                                "research_claim_id",
                                                                "claim_id",
                                                            ],
                                                        )}
                                                    </span>
                                                </td>
                                                <td>{first_text(&row, &["set_title", "subject"])}</td>
                                                <td>{brand_facts}</td>
                                                <td>
                                                    <span class="pill">{text(&row, "status")}</span>
                                                </td>
                                                <td>{text(&row, "relation")}</td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                }
                .into_any()
            }}
        </section>
    }
}
