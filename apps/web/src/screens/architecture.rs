//! Architecture — the TOGAF ADM capability (T9, SPEC_V2 §8.1, §10.3, D63).
//!
//! Six tabs, one capability: the Preliminary phase (the tailored profile, the artefact
//! standard, the Board's charter), the ADM phase rail over an architecture project's `wbs_node`
//! rows, the typed artefact repository (with the entries and links the actions return), the
//! Board and its contracts, the decision register, and the Motivation & Strategy tab (a
//! published model's view, its elements by kind, its trace chips and its bound artefacts).
//!
//! **The phase-advance refusal is the destination's point.** A phase closes on approved
//! artefacts and a live contract, never on a click alone, and the server's refusal is shown
//! verbatim: `architecture_artifact_missing` names the artefact, `architecture_contract_not_live`
//! names the contract. A control whose action is absent from the manifest is not rendered.

use std::collections::{BTreeMap, BTreeSet};

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, Planned, StatusPill, short_id};
use crate::screens::models::Diagram;
use crate::screens::v2_data::{int as row_int, read_all_items, read_all_rows, text as row_text};
use crate::screens::walk_reads::WalkReads;
use crate::sheet::{ActionSheet, RecordBinding, RecordSheet, manifest_actions};
use crate::state::AppCtx;

const TABS: [(&str, &str); 6] = [
    ("capability", "Capability"),
    ("phases", "ADM phases"),
    ("artefacts", "Artefact repository"),
    ("board", "Board & compliance"),
    ("decisions", "Decisions"),
    ("motivation", "Motivation & Strategy"),
];

/// The Board's stable key: one default Architecture Board per tenant.
const BOARD_KEY: &str = "architecture-board";

fn parse<T: serde::de::DeserializeOwned>(value: Value, what: &str) -> Result<T, ApiError> {
    serde_json::from_value(value).map_err(|error| ApiError::Network(format!("{what}: {error}")))
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ProfileGet {
    #[serde(default)]
    profile: Option<ProfileRow>,
    #[serde(default)]
    standard: Vec<StandardRow>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ProfileRow {
    #[serde(default)]
    key: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    artifact_requirements: Value,
    #[serde(default)]
    contract_kinds: Value,
    #[serde(default)]
    status: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct StandardRow {
    #[serde(default)]
    #[allow(dead_code)]
    id: String,
    #[serde(default)]
    key: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    artifact_kind: String,
    #[serde(default)]
    phase_code: String,
    #[serde(default)]
    plateau: String,
    #[serde(default)]
    mandatory: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct BodyRow {
    #[serde(default)]
    #[allow(dead_code)]
    id: String,
    #[serde(default)]
    #[allow(dead_code)]
    key: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    charter: String,
    #[serde(default)]
    commissioning_authority: String,
    #[serde(default)]
    status: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ProjectRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    key: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    #[allow(dead_code)]
    status: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct WbsRow {
    #[serde(default)]
    #[allow(dead_code)]
    id: String,
    #[serde(default)]
    position: f64,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    meta: Value,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ArtifactRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    artifact_kind: String,
    #[serde(default)]
    phase_code: String,
    #[serde(default)]
    plateau: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    artifact_version: i64,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct EntryRow {
    #[serde(default)]
    #[allow(dead_code)]
    id: String,
    #[serde(default)]
    axis_a: String,
    #[serde(default)]
    axis_b: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LinkRow {
    #[serde(default)]
    #[allow(dead_code)]
    id: String,
    #[serde(default)]
    from_artifact_id: String,
    #[serde(default)]
    to_artifact_id: String,
    #[serde(default)]
    kind: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ContractRow {
    #[serde(default)]
    #[allow(dead_code)]
    id: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    phase_code: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    status: String,
}

/// One decision record as `decisions.list` returns it: the register row, with its meta.
#[derive(Clone, Debug, Default, Deserialize)]
#[allow(dead_code)]
struct DecisionRow {
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    supersedes_id: Option<String>,
    #[serde(default)]
    superseded_by_id: Option<String>,
    #[serde(default)]
    meta: Value,
}

/// A string (or array of strings) from the decision's meta, for the register's columns.
fn meta_text(meta: &Value, key: &str) -> Option<String> {
    match meta.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
        Some(Value::Array(items)) if !items.is_empty() => Some(
            items
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", "),
        ),
        Some(Value::Number(number)) => Some(number.to_string()),
        _ => None,
    }
}

#[component]
pub fn ArchitectureScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let (tab, set_tab) = signal("capability".to_owned());
    let refresh = RwSignal::new(0_u32);
    let (notice, set_notice) = signal(String::new());
    let (busy, set_busy) = signal(false);
    let selected = RwSignal::new(Option::<String>::None);
    let selected_artifact = RwSignal::new(Option::<String>::None);
    let (approval_id, set_approval_id) = signal(String::new());
    let sheet = RwSignal::new(Option::<String>::None);
    let (query, set_query) = signal(String::new());
    let (submitted, set_submitted) = signal(String::new());

    // The selected artefact's own row (artifacts_get): the inspector's detail and the version
    // its lifecycle actions bind to.
    let artifact_detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = selected_artifact.get();
        let client = ctx.client();
        async move {
            let Some(id) = id else { return Ok(None) };
            let invocation = client
                .invoke(
                    "architecture.artifacts_get",
                    json!({ "id": id }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok(Some(invocation.output))
        }
    });

    let profile = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            parse::<ProfileGet>(
                client
                    .invoke(
                        "architecture.profile_get",
                        json!({}),
                        InvokeOptions::default(),
                    )
                    .await?
                    .output,
                "the ADM profile",
            )
        }
    });

    let board = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            match client
                .invoke(
                    "architecture.board_get",
                    json!({ "key": BOARD_KEY }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => parse::<BodyRow>(invocation.output, "the Board").map(Some),
                Err(ApiError::NotFound(_)) => Ok(None),
                Err(error) => Err(error),
            }
        }
    });

    let projects = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            // The ADM project selector needs every project, not one portfolio's in-flight set
            // (D78's read is programmes + solo projects). The literal GET is the app's project
            // read, the same one the Portfolio screen uses.
            let mut projects = Vec::new();
            let mut cursor: Option<String> = None;
            for _ in 0..50 {
                let path = match cursor.as_deref() {
                    Some(cursor) => format!("/api/projects?limit=200&cursor={cursor}"),
                    None => "/api/projects?limit=200".to_owned(),
                };
                let page = parse::<Page<ProjectRow>>(client.get(&path).await?, "projects")?;
                projects.extend(page.items);
                match page.next_cursor {
                    Some(next) if !next.is_empty() => cursor = Some(next),
                    _ => break,
                }
            }
            Ok::<Vec<ProjectRow>, ApiError>(projects)
        }
    });

    let phases = LocalResource::new(move || {
        let project = selected.get();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            let Some(project) = project else {
                return Ok(Vec::new());
            };
            parse::<Page<WbsRow>>(
                client
                    .invoke(
                        "wbs.list",
                        json!({ "project_id": project }),
                        InvokeOptions::default(),
                    )
                    .await?
                    .output,
                "the phase nodes",
            )
            .map(|page| {
                page.items
                    .into_iter()
                    .filter(|row| row.kind == "phase")
                    .collect()
            })
        }
    });

    let contracts = LocalResource::new(move || {
        let project = selected.get();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            let mut input = json!({});
            if let Some(project) = project {
                input["project_id"] = json!(project);
            }
            parse::<Page<ContractRow>>(
                client
                    .invoke(
                        "architecture.contracts_list",
                        input,
                        InvokeOptions::default(),
                    )
                    .await?
                    .output,
                "contracts",
            )
            .map(|page| page.items)
        }
    });

    let artefacts = LocalResource::new(move || {
        let text = submitted.get();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            let mut input = json!({});
            if !text.is_empty() {
                input["query"] = json!(text);
            }
            parse::<Page<ArtifactRow>>(
                client
                    .invoke(
                        "architecture.repository_search",
                        input,
                        InvokeOptions::default(),
                    )
                    .await?
                    .output,
                "the artefact repository",
            )
            .map(|page| page.items)
        }
    });

    // The architecture decision register: every ADR is a governed asset; this is the read the
    // tranche review and the compliance review cite (R10's screen test).
    let decisions = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            read_all_items::<DecisionRow>(&client, "decisions.list", json!({"limit": 200})).await
        }
    });

    let entries = LocalResource::new(move || {
        let id = selected_artifact.get();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            let Some(id) = id else {
                return Ok(Vec::new());
            };
            parse::<Page<EntryRow>>(
                client
                    .invoke(
                        "architecture.artifacts_entries",
                        json!({ "id": id }),
                        InvokeOptions::default(),
                    )
                    .await?
                    .output,
                "the artefact's entries",
            )
            .map(|page| page.items)
        }
    });

    let links = LocalResource::new(move || {
        let id = selected_artifact.get();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            let Some(id) = id else {
                return Ok(Vec::new());
            };
            parse::<Page<LinkRow>>(
                client
                    .invoke(
                        "architecture.artifacts_links",
                        json!({ "id": id }),
                        InvokeOptions::default(),
                    )
                    .await?
                    .output,
                "the artefact's links",
            )
            .map(|page| page.items)
        }
    });

    // ── the Motivation & Strategy tab ─────────────────────────────────────────────────────
    // A published model's rendered view, its elements grouped by kind, its trace chips from the
    // `trace_link` rows touching those elements, and the architecture artefacts bound to its
    // published revision. Every read is the existing action; no percentage is authored here.
    let motivation_model = RwSignal::new(Option::<String>::None);
    let motivation_view = RwSignal::new(Option::<String>::None);

    let motivation_models = LocalResource::new(move || {
        let active = tab.get() == "motivation";
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !active || !ctx.has_action("models.list") {
                return Ok(Vec::new());
            }
            let rows = read_all_rows(&client, "models.list", json!({ "limit": 200 })).await?;
            Ok::<Vec<Value>, ApiError>(
                rows.into_iter()
                    .filter(|row| {
                        row.get("published_revision_id")
                            .and_then(Value::as_str)
                            .is_some_and(|id| !id.is_empty())
                    })
                    .collect(),
            )
        }
    });

    // Default to the first published model; a selection that disappeared falls back to it too.
    Effect::new(move |_| {
        let Some(Ok(rows)) = motivation_models.get() else {
            return;
        };
        let current = motivation_model.get_untracked();
        let still_there = current
            .as_deref()
            .is_some_and(|id| rows.iter().any(|row| row_text(row, "id") == id));
        if !still_there {
            motivation_model.set(rows.first().map(|row| row_text(row, "id")));
        }
    });

    let motivation_views = LocalResource::new(move || {
        let active = tab.get() == "motivation";
        let model = motivation_model.get();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            let Some(model) = model else {
                return Ok(Vec::new());
            };
            if !active || !ctx.has_action("model_views.list") {
                return Ok(Vec::new());
            }
            read_all_rows(
                &client,
                "model_views.list",
                json!({ "model_id": model, "limit": 100 }),
            )
            .await
        }
    });

    // Default the drawn view to the first view of the selected model.
    Effect::new(move |_| {
        let Some(Ok(rows)) = motivation_views.get() else {
            return;
        };
        let current = motivation_view.get_untracked();
        let still_there = current
            .as_deref()
            .is_some_and(|id| rows.iter().any(|row| row_text(row, "id") == id));
        if !still_there {
            motivation_view.set(rows.first().map(|row| row_text(row, "id")));
        }
    });

    let motivation_elements = LocalResource::new(move || {
        let active = tab.get() == "motivation";
        let model = motivation_model.get();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        let has_elements = ctx.has_action("model_elements.list");
        async move {
            let Some(model) = model else {
                return Ok(Vec::new());
            };
            if !active || !has_elements {
                return Ok(Vec::new());
            }
            read_all_rows(
                &client,
                "model_elements.list",
                json!({ "model_id": model, "limit": 200 }),
            )
            .await
        }
    });

    // `(trace rows, truncated)`: `trace_links.list` has no cursor and returns at most 200 rows per
    // call, so a full page means more links exist than this tab can list. The tab says so instead
    // of claiming the model has no trace links. Kept apart from the element read so a trace
    // failure never blanks the element list.
    let motivation_traces = LocalResource::new(move || {
        let active = tab.get() == "motivation";
        let elements = motivation_elements.get();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        let has_traces = ctx.has_action("trace_links.list");
        async move {
            if !active || !has_traces {
                return Ok((Vec::new(), false));
            }
            let Some(Ok(elements)) = elements else {
                return Ok((Vec::new(), false));
            };
            if elements.is_empty() {
                return Ok((Vec::new(), false));
            }
            let ids: BTreeSet<String> = elements.iter().map(|row| row_text(row, "id")).collect();
            let mut traces: Vec<Value> = Vec::new();
            let mut truncated = false;
            for input in [
                json!({ "from_type": "model_element", "limit": 200 }),
                json!({ "to_type": "model_element", "limit": 200 }),
            ] {
                let page = parse::<Page<Value>>(
                    client
                        .invoke("trace_links.list", input, InvokeOptions::default())
                        .await?
                        .output,
                    "the trace links",
                )?;
                if page.items.len() >= 200 {
                    truncated = true;
                }
                for row in page.items {
                    let from_hit = row_text(&row, "from_type") == "model_element"
                        && ids.contains(&row_text(&row, "from_id"));
                    let to_hit = row_text(&row, "to_type") == "model_element"
                        && ids.contains(&row_text(&row, "to_id"));
                    let duplicate = traces
                        .iter()
                        .any(|existing| row_text(existing, "id") == row_text(&row, "id"));
                    if (from_hit || to_hit) && !duplicate {
                        traces.push(row);
                    }
                }
            }
            traces.sort_by(|left, right| {
                row_text(left, "kind")
                    .cmp(&row_text(right, "kind"))
                    .then_with(|| row_text(left, "id").cmp(&row_text(right, "id")))
            });
            Ok((traces, truncated))
        }
    });

    let motivation_artifacts = LocalResource::new(move || {
        let active = tab.get() == "motivation";
        let model = motivation_model.get();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        let has_list = ctx.has_action("architecture.artifacts_list");
        let has_get = ctx.has_action("architecture.artifacts_get");
        async move {
            let Some(model) = model else {
                return Ok(Vec::new());
            };
            if !active || !has_list {
                return Ok(Vec::new());
            }
            let rows = read_all_rows(&client, "architecture.artifacts_list", json!({})).await?;
            let mut bound: Vec<(Value, Value)> = Vec::new();
            for row in rows {
                let bound_model = row
                    .get("model_binding")
                    .and_then(|binding| binding.get("model_id"))
                    .and_then(Value::as_str)
                    .or_else(|| {
                        row.get("meta")
                            .and_then(|meta| meta.get("model_id"))
                            .and_then(Value::as_str)
                    })
                    .unwrap_or_default();
                if bound_model != model.as_str() {
                    continue;
                }
                let mut binding = row.get("model_binding").cloned().unwrap_or(Value::Null);
                let id = row_text(&row, "id");
                if has_get
                    && !id.is_empty()
                    && id != "—"
                    && let Ok(invocation) = client
                        .invoke(
                            "architecture.artifacts_get",
                            json!({ "id": id }),
                            InvokeOptions::default(),
                        )
                        .await
                    && let Some(updated) = invocation.output.get("model_binding")
                {
                    binding = updated.clone();
                }
                bound.push((row, binding));
            }
            Ok::<Vec<(Value, Value)>, ApiError>(bound)
        }
    });

    let retry = Callback::new(move |_| refresh.update(|n| *n += 1));

    let advance = move |phase: String| {
        let Some(project) = selected.get_untracked() else {
            set_notice.set("Choose a project before advancing a phase.".to_owned());
            return;
        };
        let client = ctx.client();
        let approval = approval_id.get_untracked().trim().to_owned();
        set_busy.set(true);
        leptos::task::spawn_local(async move {
            // The advance is gated by an approved `architecture.phases_advance` approval for this
            // project and phase. A named id travels beside the input as the invocation's
            // approval_id; when it is absent the server resolves the newest matching approved
            // approval, and refuses with `403 approval_required` when none exists.
            let options = InvokeOptions {
                approval_id: (!approval.is_empty()).then_some(approval),
                ..InvokeOptions::default()
            };
            match client
                .invoke(
                    "architecture.phases_advance",
                    json!({ "project_id": project, "phase_code": phase }),
                    options,
                )
                .await
            {
                Ok(invocation) => {
                    let next = invocation
                        .output
                        .get("next_phase")
                        .and_then(Value::as_str)
                        .unwrap_or("—")
                        .to_owned();
                    set_notice.set(format!("Phase closed · the next open phase is {next}"));
                }
                Err(error) => set_notice.set(format!("Refused · {error}")),
            }
            set_busy.set(false);
            refresh.update(|n| *n += 1);
        });
    };

    let open_board = move |_| {
        let client = ctx.client();
        set_busy.set(true);
        leptos::task::spawn_local(async move {
            match client
                .invoke(
                    "architecture.board_open",
                    json!({
                        "kind": "architecture_board",
                        "key": BOARD_KEY,
                        "name": "Architecture Board",
                        "charter": "Approve the principles and the contracts; waive a deviation only with an accepting owner and a reassessment date.",
                        "commissioning_authority": "the programme board",
                        // A board is convened only when all four commissioning fields are set;
                        // the store refuses a stub board's own approval (ADMP2.2).
                        "decision_limits": { "scope": "phase gates, principles and contracts" },
                        "members": [{ "role": "chief architect" }],
                    }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => set_notice.set("The Board is open.".to_owned()),
                Err(error) => set_notice.set(format!("Refused · {error}")),
            }
            set_busy.set(false);
            refresh.update(|n| *n += 1);
        });
    };

    view! {
        <section class="screen" data-testid="adm-screen">
            <div class="screen-head">
                <h1>"Architecture"</h1>
                <p class="muted">
                    "The TOGAF ADM as a capability and a project: the Preliminary phase's profile,
                    standard and Board; Preliminary and A–H as phase nodes closing on typed
                    artefacts and live contracts; the artefact repository; compliance and waivers."
                </p>
            </div>

            <nav class="tabs" aria-label="Architecture tabs">
                {TABS
                    .iter()
                    .map(|(id, label)| {
                        let id = (*id).to_owned();
                        let current = id.clone();
                        let active = move || tab.get() == current;
                        view! {
                            <button
                                type="button"
                                class="tab"
                                class:selected=active
                                on:click=move |_| set_tab.set(id.clone())
                            >
                                {*label}
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>

            {move || {
                (!notice.get().is_empty())
                    .then(|| view! { <p class="panel note" data-testid="adm-notice">{notice.get()}</p> })
            }}

            {move || match tab.get().as_str() {
                "capability" => {
                    view! {
                        <div class="grid two">
                            <div class="panel" data-testid="adm-profile">
                                <h2>"The tailored ADM profile"</h2>
                                {move || match profile.get() {
                                    None => view! { <p class="muted">"Reading the profile…"</p> }.into_any(),
                                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                    Some(Ok(body)) => match body.profile {
                                        None => view! {
                                            <Empty message="No profile is tailored in this tenant: tailor one before a phase can advance.".to_owned()/>
                                        }.into_any(),
                                        Some(row) => view! {
                                            <div>
                                                <p><strong>{row.name}</strong> " · " <span class="mono">{row.key}</span> " · "<StatusPill status=row.status/></p>
                                                <h3>"Mandatory artefacts by phase and plateau"</h3>
                                                <pre class="mono" style="white-space:pre-wrap">{row.artifact_requirements.to_string()}</pre>
                                                <h3>"The contract that closes each phase"</h3>
                                                <pre class="mono" style="white-space:pre-wrap">{row.contract_kinds.to_string()}</pre>
                                            </div>
                                        }.into_any(),
                                    },
                                }}
                            </div>
                            <div class="panel" data-testid="adm-board">
                                <h2>"The Board"</h2>
                                {move || match board.get() {
                                    None => view! { <p class="muted">"Reading the Board…"</p> }.into_any(),
                                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                    Some(Ok(None)) => view! {
                                        <div>
                                            <Empty message="No Architecture Board is open in this tenant.".to_owned()/>
                                            {ctx.has_action("architecture.board_open").then(|| view! {
                                                <button class="btn" disabled=move || busy.get() on:click=open_board>
                                                    "Open the Board"
                                                </button>
                                            })}
                                        </div>
                                    }.into_any(),
                                    Some(Ok(Some(row))) => view! {
                                        <div>
                                            <p><strong>{row.name}</strong> " · "<StatusPill status=row.status/></p>
                                            <p class="muted">{row.charter}</p>
                                            <p class="mono muted">"Commissioned by: " {row.commissioning_authority}</p>
                                        </div>
                                    }.into_any(),
                                }}
                                <h3>"The artefact standard"</h3>
                                {move || match profile.get() {
                                    Some(Ok(body)) => view! {
                                        <table class="table">
                                            <thead>
                                                <tr><th>"Type"</th><th>"Kind"</th><th>"Phase"</th><th>"Plateau"</th><th>"Mandatory"</th></tr>
                                            </thead>
                                            <tbody>
                                                {body
                                                    .standard
                                                    .into_iter()
                                                    .map(|row| view! {
                                                        <tr>
                                                            <td><strong>{row.name}</strong> " " <span class="mono muted">{row.key}</span></td>
                                                            <td>{row.artifact_kind}</td>
                                                            <td>{row.phase_code}</td>
                                                            <td>{row.plateau}</td>
                                                            <td>{if row.mandatory { "mandatory" } else { "optional" }}</td>
                                                        </tr>
                                                    })
                                                    .collect_view()}
                                            </tbody>
                                        </table>
                                    }.into_any(),
                                    Some(Err(_)) => view! { <p class="muted">"The artefact standard could not be read."</p> }.into_any(),
                                    None => view! { <p class="muted">"Reading the standard…"</p> }.into_any(),
                                }}
                            </div>
                        </div>
                    }.into_any()
                }
                "phases" => {
                    view! {
                        <div class="panel" data-testid="adm-phases">
                            <h2>"The phase rail"</h2>
                            <label class="filter">
                                <span>"Architecture project"</span>
                                <select
                                    prop:value=move || selected.get().unwrap_or_default()
                                    on:change=move |event| {
                                        let value = event_target_value(&event);
                                        selected.set((!value.is_empty()).then_some(value));
                                    }
                                >
                                    <option value="">"Choose a project"</option>
                                    {move || match projects.get() {
                                        Some(Ok(rows)) => rows.into_iter().map(|row| view! {
                                            <option value=row.id.clone()>{format!("{} · {}", row.key, row.name)}</option>
                                        }).collect_view().into_any(),
                                        Some(Err(_)) => view! { <option value="">"The projects could not be read"</option> }.into_any(),
                                        None => view! { <option value="">"Reading projects…"</option> }.into_any(),
                                    }}
                                </select>
                            </label>
                            <label class="filter">
                                <span>"Phase-advance approval id (optional)"</span>
                                <input
                                    type="text"
                                    data-testid="adm-approval-id"
                                    placeholder="newest matching approved approval when empty"
                                    prop:value=move || approval_id.get()
                                    on:input=move |event| set_approval_id.set(event_target_value(&event))
                                />
                            </label>
                            {move || match phases.get() {
                                None => view! { <p class="muted">"Reading the phases…"</p> }.into_any(),
                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                Some(Ok(rows)) if rows.is_empty() => view! {
                                    <Empty message="Choose an architecture project to read its Preliminary and A–H nodes.".to_owned()/>
                                }.into_any(),
                                Some(Ok(rows)) => view! {
                                    <table class="table">
                                        <thead>
                                            <tr><th>"#"</th><th>"Phase"</th><th>"Status"</th><th>"Evidence"</th><th></th></tr>
                                        </thead>
                                        <tbody>
                                            {rows.into_iter().map(|row| {
                                                let code = row
                                                    .meta
                                                    .get("phase_code")
                                                    .and_then(Value::as_str)
                                                    .unwrap_or("—")
                                                    .to_owned();
                                                let phase = code.clone();
                                                view! {
                                                    <tr>
                                                        <td class="num">{row.position}</td>
                                                        <td><strong>{row.title}</strong> " " <span class="mono muted">{code}</span></td>
                                                        <td><StatusPill status=row.status.clone()/></td>
                                                        <td class="mono muted">{row.meta.get("evidence").map(Value::to_string).unwrap_or_default()}</td>
                                                        <td>
                                                            {ctx.has_action("architecture.phases_advance").then(|| view! {
                                                                <button class="btn small" disabled=move || busy.get() on:click=move |_| advance(phase.clone())>
                                                                    "Advance"
                                                                </button>
                                                            })}
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                }.into_any(),
                            }}
                            <p class="muted">
                                "A phase closes only when every artefact its profile marks mandatory is
                                approved and its contract is live; the refusal names what is missing."
                            </p>
                        </div>
                    }.into_any()
                }
                "artefacts" => {
                    view! {
                        <div class="grid two">
                            <div class="panel" data-testid="adm-artefacts">
                                <div class="panel-head">
                                    <h2>"The repository"</h2>
                                    {move || ctx.has_action("architecture.artifacts_create").then(|| view! {
                                        <button
                                            class="btn"
                                            data-testid="create-artifact"
                                            on:click=move |_| sheet.set(Some("architecture.artifacts_create".to_owned()))
                                        >"Create artefact"</button>
                                    })}
                                </div>
                                <form class="toolbar" on:submit=move |event| {
                                    event.prevent_default();
                                    set_submitted.set(query.get_untracked());
                                }>
                                    <input
                                        type="search"
                                        placeholder="Search title, purpose or metadata; reuse edges are followed"
                                        prop:value=move || query.get()
                                        on:input=move |event| set_query.set(event_target_value(&event))
                                    />
                                    <button class="btn" type="submit">"Search"</button>
                                </form>
                                {move || match artefacts.get() {
                                    None => view! { <p class="muted">"Reading the repository…"</p> }.into_any(),
                                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                    Some(Ok(rows)) if rows.is_empty() => view! {
                                        <Empty message="No approved artefact matches. Approve one, or clear the search.".to_owned()/>
                                    }.into_any(),
                                    Some(Ok(rows)) => view! {
                                        <table class="table">
                                            <thead>
                                                <tr><th>"Title"</th><th>"Kind"</th><th>"Phase"</th><th>"Plateau"</th><th>"Status"</th><th class="num">"Version"</th></tr>
                                            </thead>
                                            <tbody>
                                                {rows.into_iter().map(|row| {
                                                    let id = row.id.clone();
                                                    view! {
                                                        <tr
                                                            class:selected=move || selected_artifact.get().as_deref() == Some(id.as_str())
                                                            on:click=move |_| selected_artifact.set(Some(row.id.clone()))
                                                            style="cursor:pointer"
                                                        >
                                                            <td><strong>{row.title}</strong></td>
                                                            <td>{row.artifact_kind}</td>
                                                            <td>{row.phase_code}</td>
                                                            <td>{row.plateau}</td>
                                                            <td><StatusPill status=row.status/></td>
                                                            <td class="num">{row.artifact_version}</td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    }.into_any(),
                                }}
                            </div>
                            <div class="panel">
                                <h2>"The inspector"</h2>
                                {move || match selected_artifact.get() {
                                    None => view! { <Empty message="Choose an artefact to read its entries and links.".to_owned()/> }.into_any(),
                                    Some(id) => view! {
                                        <div>
                                            <h3>"Detail"</h3>
                                            {move || match artifact_detail.get() {
                                                None => view! { <p class="muted">"Reading the artefact…"</p> }.into_any(),
                                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                                Some(Ok(None)) => view! { <p class="muted">"No artefact selected."</p> }.into_any(),
                                                Some(Ok(Some(detail))) => {
                                                    let id = detail
                                                        .get("id")
                                                        .and_then(Value::as_str)
                                                        .unwrap_or_default()
                                                        .to_owned();
                                                    let title = detail
                                                        .get("title")
                                                        .and_then(Value::as_str)
                                                        .unwrap_or("—")
                                                        .to_owned();
                                                    let version = detail.get("version").and_then(Value::as_i64);
                                                    let title_for_sheet = title.clone();
                                                    let id_for_sheet = id.clone();
                                                    let binding = RecordBinding {
                                                        fields: vec![("id".to_owned(), id.clone())],
                                                        version: Signal::derive(move || version),
                                                    };
                                                    view! {
                                                        <div data-testid="adm-artifact-detail">
                                                            <p>
                                                                <strong>{title.clone()}</strong>
                                                                " · v" {version.unwrap_or(0)}
                                                                " · "
                                                                <StatusPill status=detail
                                                                    .get("status")
                                                                    .and_then(Value::as_str)
                                                                    .unwrap_or("—")
                                                                    .to_owned()/>
                                                            </p>
                                                            <p class="muted">
                                                                {format!(
                                                                    "{} · {} · {}",
                                                                    detail.get("artifact_kind").and_then(Value::as_str).unwrap_or("—"),
                                                                    detail.get("phase_code").and_then(Value::as_str).unwrap_or("—"),
                                                                    detail.get("plateau").and_then(Value::as_str).unwrap_or("—"),
                                                                )}
                                                            </p>
                                                            <RecordSheet
                                                                title=Signal::derive(move || title_for_sheet.clone())
                                                                headline=Signal::derive(move || id_for_sheet.clone())
                                                                version=Signal::derive(move || version)
                                                                record=binding
                                                                actions=manifest_actions(&ctx, &[
                                                                    "architecture.artifacts_update",
                                                                    "architecture.artifacts_approve",
                                                                    "architecture.artifacts_supersede",
                                                                    "architecture.artifacts_retire",
                                                                    "architecture.artifacts_link",
                                                                ])
                                                                on_refresh=Callback::new(move |_| refresh.update(|count| *count += 1))
                                                            />
                                                        </div>
                                                    }.into_any()
                                                }
                                            }}
                                            <h3>"Entries"</h3>
                                            {move || match entries.get() {
                                                Some(Ok(rows)) if !rows.is_empty() => view! {
                                                    <table class="table">
                                                        <thead><tr><th>"Axis A"</th><th>"Axis B"</th></tr></thead>
                                                        <tbody>
                                                            {rows.into_iter().map(|row| view! {
                                                                <tr><td>{row.axis_a}</td><td>{row.axis_b}</td></tr>
                                                            }).collect_view()}
                                                        </tbody>
                                                    </table>
                                                }.into_any(),
                                                Some(Ok(_)) => view! { <p class="muted">"No entries: a diagram's body is its document."</p> }.into_any(),
                                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                                None => view! { <p class="muted">"Reading entries…"</p> }.into_any(),
                                            }}
                                            <h3>"Links"</h3>
                                            {move || match links.get() {
                                                Some(Ok(rows)) if !rows.is_empty() => view! {
                                                    <table class="table">
                                                        <thead><tr><th>"Kind"</th><th>"From"</th><th>"To"</th></tr></thead>
                                                        <tbody>
                                                            {rows.into_iter().map(|row| view! {
                                                                <tr>
                                                                    <td>{row.kind}</td>
                                                                    <td class="mono">{row.from_artifact_id}</td>
                                                                    <td class="mono">{row.to_artifact_id}</td>
                                                                </tr>
                                                            }).collect_view()}
                                                        </tbody>
                                                    </table>
                                                }.into_any(),
                                                Some(Ok(_)) => view! { <p class="muted">"No links yet."</p> }.into_any(),
                                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                                None => view! { <p class="muted">"Reading links…"</p> }.into_any(),
                                            }}
                                            <p class="mono muted">{id}</p>
                                        </div>
                                    }.into_any(),
                                }}
                            </div>
                        </div>
                    }.into_any()
                }
                "motivation" => {
                    if !ctx.has_action("models.list") {
                        return view! {
                            <Planned
                                title="Motivation & Strategy is planned".to_owned()
                                detail="models.list is not in this role's manifest — the Motivation & Strategy tab appears when the action lands.".to_owned()
                            />
                        }
                        .into_any();
                    }
                    view! {
                        <div class="panel" data-testid="adm-motivation">
                            <h2>"Motivation & Strategy"</h2>
                            <p class="muted">
                                "The published Motivation & Strategy model read from rows: its rendered
                                view, its elements grouped by kind, its trace chips to the governed rows
                                it traces to, and the architecture artefacts bound to its published
                                revision. Counts are derived from rows; no percentage is authored here."
                            </p>
                            {move || match motivation_models.get() {
                                None => view! { <p class="muted">"Reading the published models…"</p> }.into_any(),
                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                Some(Ok(rows)) if rows.is_empty() => view! {
                                    <div data-testid="ms-empty">
                                        <Empty message="No published model in this tenant: publish a model to read its Motivation & Strategy view.".to_owned()/>
                                    </div>
                                }.into_any(),
                                Some(Ok(rows)) => {
                                    let selected_id = motivation_model
                                        .get()
                                        .filter(|id| rows.iter().any(|row| row_text(row, "id") == *id))
                                        .or_else(|| rows.first().map(|row| row_text(row, "id")))
                                        .unwrap_or_default();
                                    let current = rows
                                        .iter()
                                        .find(|row| row_text(row, "id") == selected_id)
                                        .cloned();
                                    let options = rows;
                                    view! {
                                        <label class="filter">
                                            <span>"Published model"</span>
                                            <select
                                                data-testid="ms-model"
                                                prop:value=move || motivation_model.get().unwrap_or_default()
                                                on:change=move |event| motivation_model.set(Some(event_target_value(&event)))
                                            >
                                                {options.into_iter().map(|row| {
                                                    let id = row_text(&row, "id");
                                                    let title = row_text(&row, "title");
                                                    view! { <option value=id>{title}</option> }
                                                }).collect_view()}
                                            </select>
                                        </label>
                                        {current.map(|model| {
                                            let published = short_id(model.get("published_revision_id").and_then(Value::as_str));
                                            view! {
                                                <p>
                                                    <strong>{row_text(&model, "title")}</strong>
                                                    " · "
                                                    <span class="mono">{format!("{} {}", row_text(&model, "language"), row_text(&model, "language_version"))}</span>
                                                    " · published revision "
                                                    <span class="mono">{published}</span>
                                                </p>
                                            }
                                        })}
                                        <h3>"The model's view"</h3>
                                        {move || if !ctx.has_action("model_views.list") {
                                            view! { <p class="muted" data-testid="ms-view-absent">"model_views.list is not in this role's manifest, so the model's views are unavailable to your role."</p> }.into_any()
                                        } else {
                                            match motivation_views.get() {
                                            None => view! { <p class="muted">"Reading the views…"</p> }.into_any(),
                                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                            Some(Ok(views)) if views.is_empty() => view! {
                                                <Empty message="This model has no view, so there is no diagram to draw.".to_owned()/>
                                            }.into_any(),
                                            Some(Ok(views)) => view! {
                                                <div data-testid="ms-view">
                                                    <label class="filter">
                                                        <span>"View"</span>
                                                        <select
                                                            data-testid="ms-view-select"
                                                            prop:value=move || motivation_view.get().unwrap_or_default()
                                                            on:change=move |event| motivation_view.set(Some(event_target_value(&event)))
                                                        >
                                                            {views.into_iter().map(|row| {
                                                                let id = row_text(&row, "id");
                                                                let label = format!(
                                                                    "{} · {} · v{}",
                                                                    row_text(&row, "name"),
                                                                    row_text(&row, "kind"),
                                                                    row_int(&row, "version")
                                                                );
                                                                view! { <option value=id>{label}</option> }
                                                            }).collect_view()}
                                                        </select>
                                                    </label>
                                                    {move || match motivation_view.get() {
                                                        Some(_) => view! {
                                                            <Diagram model_id=motivation_model.get().unwrap_or_default() selected=motivation_view/>
                                                        }.into_any(),
                                                        None => view! { <p class="muted">"Select a view to draw its diagram."</p> }.into_any(),
                                                    }}
                                                </div>
                                            }.into_any(),
                                            }
                                        }}
                                        <h3>"Elements by kind"</h3>
                                        {move || if !ctx.has_action("model_elements.list") {
                                            view! { <p class="muted" data-testid="ms-elements-absent">"model_elements.list is not in this role's manifest, so the model's elements are unavailable to your role."</p> }.into_any()
                                        } else {
                                            match motivation_elements.get() {
                                                None => view! { <p class="muted">"Reading the model's elements…"</p> }.into_any(),
                                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                                Some(Ok(elements)) => {
                                                    let mut grouped: BTreeMap<String, Vec<Value>> = BTreeMap::new();
                                                    for element in &elements {
                                                        grouped
                                                            .entry(row_text(element, "kind"))
                                                            .or_default()
                                                            .push(element.clone());
                                                    }
                                                    let element_count = elements.len();
                                                    let mut group_views: Vec<AnyView> = Vec::new();
                                                    for (kind, rows) in grouped {
                                                        let count = rows.len();
                                                        let kind_attr = kind.clone();
                                                        let mut items: Vec<AnyView> = Vec::new();
                                                        for element in rows {
                                                            let meta = element.get("meta").cloned().unwrap_or(Value::Null);
                                                            let key = meta
                                                                .get("key")
                                                                .and_then(Value::as_str)
                                                                .or_else(|| meta.get("id").and_then(Value::as_str))
                                                                .unwrap_or_default()
                                                                .to_owned();
                                                            let element_kind = row_text(&element, "kind");
                                                            items.push(view! {
                                                                <li data-testid="ms-element" data-kind=element_kind>
                                                                    {row_text(&element, "name")}
                                                                    {(!key.is_empty()).then(|| view! { <span class="mono muted">" · " {key}</span> })}
                                                                </li>
                                                            }.into_any());
                                                        }
                                                        group_views.push(view! {
                                                            <div data-testid="ms-element-group" data-kind=kind_attr>
                                                                <h4>{format!("{kind} · {count}")}</h4>
                                                                <ul class="list-plain">{items.into_iter().collect_view()}</ul>
                                                            </div>
                                                        }.into_any());
                                                    }
                                                    view! {
                                                        <p class="muted" data-testid="ms-counts">
                                                            {format!("{element_count} element(s)")}
                                                        </p>
                                                        <div data-testid="ms-elements">
                                                            {if group_views.is_empty() {
                                                                view! { <p class="muted">"This model holds no elements."</p> }.into_any()
                                                            } else {
                                                                view! { {group_views.into_iter().collect_view()} }.into_any()
                                                            }}
                                                        </div>
                                                    }.into_any()
                                                }
                                            }
                                        }}
                                        <h3>"Trace chips"</h3>
                                        {move || if !ctx.has_action("trace_links.list") {
                                            view! { <p class="muted" data-testid="ms-traces-absent">"trace_links.list is not in this role's manifest, so trace chips are unavailable to your role."</p> }.into_any()
                                        } else {
                                            match motivation_traces.get() {
                                                None => view! { <p class="muted">"Reading the model's trace links…"</p> }.into_any(),
                                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                                Some(Ok((traces, truncated))) => {
                                                    let names: BTreeMap<String, String> = match motivation_elements.get() {
                                                        Some(Ok(elements)) => elements
                                                            .iter()
                                                            .map(|element| (row_text(element, "id"), row_text(element, "name")))
                                                            .collect(),
                                                        _ => BTreeMap::new(),
                                                    };
                                                    let trace_count = traces.len();
                                                    let mut chip_views: Vec<AnyView> = Vec::new();
                                                    for row in &traces {
                                                        let from_type = row_text(row, "from_type");
                                                        let from_id = row_text(row, "from_id");
                                                        let to_type = row_text(row, "to_type");
                                                        let to_id = row_text(row, "to_id");
                                                        let link_kind = row_text(row, "kind");
                                                        // A trace link may join an element of
                                                        // another model to one of this model's
                                                        // elements: orient the chip from the end
                                                        // that belongs to this model.
                                                        let from_is_ours = from_type == "model_element"
                                                            && names.contains_key(&from_id);
                                                        let chip = if from_is_ours {
                                                            let source = names
                                                                .get(&from_id)
                                                                .cloned()
                                                                .unwrap_or_else(|| short_id(Some(&from_id)));
                                                            format!(
                                                                "{source} · {link_kind} · {to_type} {}",
                                                                short_id(Some(&to_id))
                                                            )
                                                        } else {
                                                            let target = names
                                                                .get(&to_id)
                                                                .cloned()
                                                                .unwrap_or_else(|| short_id(Some(&to_id)));
                                                            format!(
                                                                "{from_type} {} · {link_kind} · {target}",
                                                                short_id(Some(&from_id))
                                                            )
                                                        };
                                                        let link_kind_attr = link_kind.clone();
                                                        chip_views.push(view! {
                                                            <span
                                                                class="rail-chip"
                                                                data-testid="ms-trace-chip"
                                                                data-link-kind=link_kind_attr
                                                                data-from-type=from_type
                                                                data-to-type=to_type
                                                            >
                                                                {chip}
                                                            </span>
                                                        }.into_any());
                                                    }
                                                    view! {
                                                        <p class="muted" data-testid="ms-trace-counts">
                                                            {format!("{trace_count} trace link(s)")}
                                                        </p>
                                                        {truncated.then(|| view! {
                                                            <p class="muted" data-testid="ms-trace-truncated">
                                                                "trace_links.list returns at most 200 rows per direction and issues no cursor: more trace links may exist than are listed here."
                                                            </p>
                                                        })}
                                                        <div data-testid="ms-traces">
                                                            {if chip_views.is_empty() {
                                                                if truncated {
                                                                    view! { <p class="muted">"No trace link on the first 200 rows touches this model's elements; the list is truncated."</p> }.into_any()
                                                                } else {
                                                                    view! { <p class="muted">"No trace link touches this model's elements yet."</p> }.into_any()
                                                                }
                                                            } else {
                                                                view! {
                                                                    <div class="rail-chips">
                                                                        {chip_views.into_iter().collect_view()}
                                                                    </div>
                                                                }.into_any()
                                                            }}
                                                        </div>
                                                    }.into_any()
                                                }
                                            }
                                        }}
                                        <h3>"Model-backed artefacts"</h3>
                                        {move || if !ctx.has_action("architecture.artifacts_list") {
                                            view! { <p class="muted" data-testid="ms-artifacts-absent">"architecture.artifacts_list is not in this role's manifest, so bound artefacts are unavailable to your role."</p> }.into_any()
                                        } else {
                                            match motivation_artifacts.get() {
                                                None => view! { <p class="muted">"Reading the bound artefacts…"</p> }.into_any(),
                                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                            Some(Ok(artifacts)) if artifacts.is_empty() => view! {
                                                <div data-testid="ms-artifacts">
                                                    <p class="muted">"No architecture artefact binds this model's published revision."</p>
                                                </div>
                                            }.into_any(),
                                            Some(Ok(artifacts)) => view! {
                                                <div data-testid="ms-artifacts">
                                                    <table class="table">
                                                        <thead><tr><th>"Title"</th><th>"Kind"</th><th>"Status"</th><th>"Binding"</th></tr></thead>
                                                        <tbody>
                                                            {artifacts.into_iter().map(|(artifact, binding)| {
                                                                let binding_state = binding
                                                                    .get("state")
                                                                    .and_then(Value::as_str)
                                                                    .unwrap_or("—")
                                                                    .to_owned();
                                                                let bound_model = binding.get("model_id").and_then(Value::as_str).unwrap_or("");
                                                                let view_id = binding.get("view_id").and_then(Value::as_str).unwrap_or("");
                                                                let graph_hash = binding.get("graph_hash").and_then(Value::as_str).unwrap_or("");
                                                                view! {
                                                                    <tr data-testid="ms-artifact-row">
                                                                        <td><strong>{row_text(&artifact, "title")}</strong></td>
                                                                        <td>{row_text(&artifact, "artifact_kind")}</td>
                                                                        <td><StatusPill status=row_text(&artifact, "status")/></td>
                                                                        <td class="mono muted">
                                                                            {format!(
                                                                                "model {} · view {} · graph {} · {binding_state}",
                                                                                short_id(Some(bound_model)),
                                                                                short_id(Some(view_id)),
                                                                                short_id(Some(graph_hash))
                                                                            )}
                                                                        </td>
                                                                    </tr>
                                                                }
                                                            }).collect_view()}
                                                        </tbody>
                                                    </table>
                                                </div>
                                            }.into_any(),
                                            }
                                        }}
                                    }.into_any()
                                }
                            }}
                        </div>
                    }.into_any()
                }
                "decisions" => {
                    if !ctx.has_action("decisions.list") {
                        return view! {
                            <Planned
                                title="The decision register is planned".to_owned()
                                detail="decisions.list is not in this role's manifest — the register appears when the action lands.".to_owned()
                            />
                        }
                        .into_any();
                    }
                    view! {
                        <div class="panel">
                            <h2>"The architecture decision register"</h2>
                            <p class="muted">
                                "Every ADR is a governed asset: the number, the status, the decision
                                and its supersession chain are rows; a decision's approval is a
                                gate, not this read. The tr3 tranche review cites this register."
                            </p>
                            {move || match decisions.get() {
                                None => view! { <p class="muted">"Reading the register…"</p> }.into_any(),
                                Some(Err(error)) => view! {
                                    <ErrorPanel error=error on_retry=Callback::new(move |_| decisions.refetch())/>
                                }.into_any(),
                                Some(Ok(rows)) if rows.is_empty() => view! {
                                    <Empty message="No decision recorded — an ADR is created by `decisions.create`.".to_owned()/>
                                }.into_any(),
                                Some(Ok(rows)) => view! {
                                    <div class="tablewrap">
                                        <table class="table">
                                            <thead><tr>
                                                <th>"Number"</th><th>"Decision"</th><th>"Status"</th>
                                                <th>"Decided at"</th><th>"Deciders"</th><th>"Supersedes"</th>
                                            </tr></thead>
                                            <tbody>
                                                {rows.into_iter().map(|row| {
                                                    let number = meta_text(&row.meta, "number")
                                                        .filter(|text| !text.is_empty())
                                                        .unwrap_or_else(|| row.key.clone());
                                                    let decided = meta_text(&row.meta, "decided_at")
                                                        .unwrap_or_else(|| "—".to_owned());
                                                    let deciders = meta_text(&row.meta, "deciders")
                                                        .unwrap_or_else(|| "—".to_owned());
                                                    let supersedes = row
                                                        .supersedes_id
                                                        .as_deref()
                                                        .map(|id| id.chars().take(8).collect::<String>())
                                                        .unwrap_or_else(|| "—".to_owned());
                                                    view! {
                                                        <tr>
                                                            <td class="mono">{number}</td>
                                                            <td>{row.title.clone()}</td>
                                                            <td><StatusPill status=row.status.clone()/></td>
                                                            <td>{decided}</td>
                                                            <td>{deciders}</td>
                                                            <td class="mono">{supersedes}</td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                }.into_any(),
                            }}
                        </div>
                    }.into_any()
                }
                // The Board & compliance tab, plus any unknown tab id, renders the contracts panel.
                _ => {
                    view! {
                        <div class="panel" data-testid="adm-contracts">
                            <h2>"Contracts and compliance"</h2>
                            {move || match board.get() {
                                Some(Ok(None)) => view! {
                                    <Empty message="No Board is open, so no decision has a governance body to name.".to_owned()/>
                                }.into_any(),
                                Some(Ok(Some(row))) => view! {
                                    <p><strong>{row.name}</strong> " · "<StatusPill status=row.status/> " · " <span class="muted">{row.charter}</span></p>
                                }.into_any(),
                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                None => view! { <p class="muted">"Reading the Board…"</p> }.into_any(),
                            }}
                            {move || match contracts.get() {
                                None => view! { <p class="muted">"Reading contracts…"</p> }.into_any(),
                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                Some(Ok(rows)) if rows.is_empty() => view! {
                                    <Empty message="No contract on this project. Contracts are requested by the architecture project's team.".to_owned()/>
                                }.into_any(),
                                Some(Ok(rows)) => view! {
                                    <table class="table">
                                        <thead><tr><th>"Kind"</th><th>"Phase"</th><th>"Title"</th><th>"Status"</th></tr></thead>
                                        <tbody>
                                            {rows.into_iter().map(|row| view! {
                                                <tr>
                                                    <td><strong>{row.kind}</strong></td>
                                                    <td>{row.phase_code}</td>
                                                    <td>{row.title}</td>
                                                    <td><StatusPill status=row.status/></td>
                                                </tr>
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                }.into_any(),
                            }}
                            <p class="muted">
                                "A delivery project's design gate resolves only against a live
                                contract; a compliance review records exactly one of the six levels,
                                and a waiver needs an accepting owner and a reassessment date."
                            </p>
                        </div>
                    }.into_any()
                }
            }}
            {move || sheet.get().map(|action| view! {
                <div class="palette-backdrop" on:click=move |_| sheet.set(None)>
                    <div class="palette sheet-modal" on:click=move |event| event.stop_propagation()>
                        <ActionSheet
                            action=action
                            binding=None
                            on_refresh=Some(Callback::new(move |_| refresh.update(|count| *count += 1)))
                            on_close=Callback::new(move |_| sheet.set(None))
                        />
                    </div>
                </div>
            })}
        <WalkReads title="Architecture capability".to_owned() actions=vec!["architecture.board_list"]/>
        </section>
    }
}
