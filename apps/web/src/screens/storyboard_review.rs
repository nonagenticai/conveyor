//! Storyboard review — the ordered panel board, its per-line voice-over and the reviewer's
//! loop (#1804 P4).
//!
//! One screen, two routes: `/storyboards` lists the boards and creates one; `/storyboards/:id`
//! shows the board in scene and panel order, edits a panel through its form, reorders with
//! up/down controls (every panel's current `lock_version` is sent), approves one panel, finalises
//! a version, restores an earlier one, edits and saves a panel's voice-over lines, auditions a
//! saved line through the existing `produce.speech`, and records reviewer feedback as a
//! `production` eval case.
//!
//! Every refusal is the server's: the status and the request id are rendered as the action
//! engine returned them. A stale write (`409`) is shown verbatim **and** the board is re-read,
//! so the next edit carries the server's current version rather than a guess.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, Planned, StatusPill, short_id};
use crate::screens::v2_data::{int, rows, text};
use crate::state::AppCtx;

// The closed vocabularies the panel input validates. The server is still the authority: a
// value it refuses is shown exactly as it refused it.
const SHOT_SIZES: [&str; 13] = [
    "EWS",
    "WS",
    "LS",
    "MLS",
    "MS",
    "MCU",
    "CU",
    "ECU",
    "establishing",
    "insert",
    "OTS",
    "POV",
    "two_shot",
];
const ANGLES: [&str; 6] = ["eye_level", "high", "low", "dutch", "overhead", "worm"];
const MOVEMENTS: [&str; 9] = [
    "static", "pan", "tilt", "dolly", "zoom", "crane", "handheld", "push_in", "pull_out",
];
const TRANSITIONS: [&str; 6] = [
    "cut",
    "dissolve",
    "wipe",
    "fade_in",
    "fade_out",
    "match_cut",
];
const STEPS: [&str; 3] = ["script", "storyboard", "voice"];

// ── the action contract ──────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default, Deserialize)]
struct AssetRef {
    #[serde(default)]
    id: String,
    /// `character | location | prop`; carried on the wire, display uses the name.
    #[allow(dead_code)]
    #[serde(default)]
    kind: String,
    #[serde(default)]
    key: String,
    #[serde(default)]
    name: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct VoLine {
    #[serde(default)]
    id: String,
    #[serde(default)]
    position: i64,
    #[serde(default)]
    text: String,
    #[serde(default)]
    seconds: f64,
    #[serde(default)]
    voice_pack: Option<String>,
    #[serde(default)]
    speed: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct PanelView {
    #[serde(default)]
    id: String,
    /// Carried on the wire; the screen groups panels by their scene's id.
    #[allow(dead_code)]
    #[serde(default)]
    scene_id: String,
    #[serde(default)]
    position: i64,
    #[serde(default)]
    lock_version: i64,
    #[serde(default)]
    approved_by: Option<String>,
    #[serde(default)]
    approved_at: Option<Value>,
    #[serde(default)]
    action_description: String,
    #[serde(default)]
    dialogue: Option<String>,
    #[serde(default)]
    vo_text: Option<String>,
    #[serde(default)]
    shot_number: String,
    #[serde(default)]
    shot_size: Option<String>,
    #[serde(default)]
    angle: Option<String>,
    #[serde(default)]
    movement: Option<String>,
    #[serde(default)]
    transition_out: Option<String>,
    #[serde(default)]
    duration_seconds: Option<f64>,
    // Asset id references; the names are resolved from the board's `assets` on read.
    #[serde(default)]
    characters: Vec<String>,
    #[serde(default)]
    props: Vec<String>,
    #[serde(default)]
    location_id: Option<String>,
    #[serde(default)]
    vo_lines: Vec<VoLine>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct SceneView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    position: i64,
    #[serde(default)]
    title: String,
    #[serde(default)]
    synopsis: String,
    #[serde(default)]
    panels: Vec<PanelView>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct VersionRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    version: i64,
    #[serde(default)]
    status: String,
    #[serde(default)]
    approved_by: Option<String>,
    #[serde(default)]
    approved_at: Option<Value>,
    #[serde(default)]
    title: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct BoardView {
    #[serde(default)]
    id: String,
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    version: i64,
    #[serde(default)]
    lock_version: i64,
    #[serde(default)]
    verbatim_items: Vec<String>,
    #[serde(default)]
    approved_by: Option<String>,
    #[serde(default)]
    approved_at: Option<Value>,
    #[serde(default)]
    scenes: Vec<SceneView>,
    #[serde(default)]
    assets: Vec<AssetRef>,
    #[serde(default)]
    versions: Vec<VersionRow>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct VersionBrief {
    #[serde(default)]
    id: String,
    #[serde(default)]
    version: i64,
    #[serde(default)]
    status: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct BoardRow {
    #[serde(default)]
    key: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    draft: Option<VersionBrief>,
    #[serde(default)]
    approved: Option<VersionBrief>,
}

// ── helpers ─────────────────────────────────────────────────────────────────────────────────

fn parse<T: serde::de::DeserializeOwned>(value: Value, what: &str) -> Result<T, ApiError> {
    serde_json::from_value(value).map_err(|error| ApiError::Network(format!("{what}: {error}")))
}

/// The server's sentence plus its field list. A refusal is never paraphrased.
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

/// Invoke a write, show the refusal verbatim, and re-read the board after a stale write.
fn call(
    ctx: AppCtx,
    action: &'static str,
    input: Value,
    options: InvokeOptions,
    notice: RwSignal<Option<String>>,
    refresh: Callback<()>,
    done: &'static str,
) {
    leptos::task::spawn_local(async move {
        match ctx.invoke(action, input, options).await {
            Ok(_) => {
                notice.set(Some(done.to_owned()));
                refresh.run(());
            }
            Err(error) => {
                notice.set(Some(format!("{action} refused: {}", error_text(&error))));
                // A stale write carries the server's current text; re-read so the next edit
                // sends the version the server actually holds.
                if matches!(error, ApiError::Conflict(_) | ApiError::Precondition { .. }) {
                    refresh.run(());
                }
            }
        }
    });
}

fn scalar_string(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => number.to_string(),
        Some(Value::Bool(flag)) => flag.to_string(),
        _ => String::new(),
    }
}

fn opt_string(text: &str) -> Option<String> {
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn split_names(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The display name for one asset id. An edited panel carries the reviewer's typed NAME in
/// the same field, so a miss falls back to the input rather than losing it.
fn asset_name_by_id(assets: &[AssetRef], id: &str) -> String {
    assets
        .iter()
        .find(|asset| asset.id == id && !asset.name.is_empty())
        .map(|asset| asset.name.clone())
        .unwrap_or_else(|| id.to_owned())
}

/// A comma-joined display list for a panel's character/prop asset ids.
fn names_by_ids(assets: &[AssetRef], ids: &[String]) -> String {
    ids.iter()
        .map(|id| asset_name_by_id(assets, id))
        .collect::<Vec<_>>()
        .join(", ")
}

/// One panel as `PanelIn` — the closed input the update sends back in the full scene tree.
///
/// The panel carries asset IDS from the server; the action's input names them by NAME, so the
/// board's assets resolve them. An edited panel already carries names, and the resolver's
/// fallback keeps them verbatim.
fn panel_in(panel: &PanelView, assets: &[AssetRef]) -> Value {
    let mut out = serde_json::Map::new();
    // The existing panel is updated in place; without its id the full-replacement update
    // would delete it (and its voice-over lines) and insert a new row.
    if !panel.id.is_empty() {
        out.insert("id".to_owned(), json!(panel.id.clone()));
    }
    out.insert(
        "action_description".to_owned(),
        json!(panel.action_description.clone()),
    );
    if let Some(value) = &panel.dialogue {
        out.insert("dialogue".to_owned(), json!(value));
    }
    if let Some(value) = &panel.vo_text {
        out.insert("vo_text".to_owned(), json!(value));
    }
    // `PanelIn.shot_number` is text; a numeric shot number would refuse the whole update.
    if !panel.shot_number.is_empty() {
        out.insert("shot_number".to_owned(), json!(panel.shot_number.clone()));
    }
    if let Some(value) = &panel.shot_size {
        out.insert("shot_size".to_owned(), json!(value));
    }
    if let Some(value) = &panel.angle {
        out.insert("angle".to_owned(), json!(value));
    }
    if let Some(value) = &panel.movement {
        out.insert("movement".to_owned(), json!(value));
    }
    if let Some(value) = &panel.transition_out {
        out.insert("transition_out".to_owned(), json!(value));
    }
    if let Some(value) = panel.duration_seconds {
        out.insert("duration_seconds".to_owned(), json!(value));
    }
    let characters: Vec<String> = panel
        .characters
        .iter()
        .map(|id| asset_name_by_id(assets, id))
        .collect();
    if !characters.is_empty() {
        out.insert("characters".to_owned(), json!(characters));
    }
    let props: Vec<String> = panel
        .props
        .iter()
        .map(|id| asset_name_by_id(assets, id))
        .collect();
    if !props.is_empty() {
        out.insert("props".to_owned(), json!(props));
    }
    if let Some(location_id) = &panel.location_id {
        let name = asset_name_by_id(assets, location_id);
        if !name.is_empty() {
            out.insert("location".to_owned(), json!(name));
        }
    }
    Value::Object(out)
}

/// The full scene tree `storyboards.update` replaces, with one panel swapped for its edit.
fn scenes_payload(board: &BoardView, updated: Option<&PanelView>) -> Value {
    let scenes: Vec<Value> = board
        .scenes
        .iter()
        .map(|scene| {
            let panels: Vec<Value> = scene
                .panels
                .iter()
                .map(|panel| match updated {
                    Some(updated) if updated.id == panel.id => panel_in(updated, &board.assets),
                    _ => panel_in(panel, &board.assets),
                })
                .collect();
            let mut out = serde_json::Map::new();
            // The existing scene is updated in place; absent ids would be deleted and recreated.
            if !scene.id.is_empty() {
                out.insert("id".to_owned(), json!(scene.id.clone()));
            }
            out.insert("title".to_owned(), json!(scene.title.clone()));
            out.insert("synopsis".to_owned(), json!(scene.synopsis.clone()));
            out.insert("panels".to_owned(), json!(panels));
            Value::Object(out)
        })
        .collect();
    json!(scenes)
}

/// The new global panel order after moving one panel inside its own scene. Every panel's
/// current `lock_version` travels, so the action's per-panel CAS sees the whole board.
fn reorder_payload(panel_id: &str, direction: i32, board: &BoardView) -> Option<Vec<Value>> {
    for scene in &board.scenes {
        let Some(index) = scene.panels.iter().position(|panel| panel.id == panel_id) else {
            continue;
        };
        let target = index as i32 + direction;
        if target < 0 || target as usize >= scene.panels.len() {
            return None;
        }
        let mut order: Vec<String> = scene.panels.iter().map(|panel| panel.id.clone()).collect();
        order.swap(index, target as usize);
        let mut panels = Vec::new();
        for board_scene in &board.scenes {
            let ids: Vec<String> = if board_scene.id == scene.id {
                order.clone()
            } else {
                board_scene
                    .panels
                    .iter()
                    .map(|panel| panel.id.clone())
                    .collect()
            };
            for id in ids {
                if let Some(panel) = board_scene.panels.iter().find(|panel| panel.id == id) {
                    panels.push(json!({
                        "id": panel.id.clone(),
                        "lock_version": panel.lock_version,
                    }));
                }
            }
        }
        return Some(panels);
    }
    None
}

fn move_panel(
    panel_id: String,
    direction: i32,
    board: BoardView,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    refresh: Callback<()>,
) {
    let Some(panels) = reorder_payload(&panel_id, direction, &board) else {
        notice.set(Some(
            "The panel is already at the edge of its scene.".to_owned(),
        ));
        return;
    };
    let input = json!({ "id": board.id.clone(), "panels": panels });
    call(
        ctx,
        "storyboards.reorder",
        input,
        InvokeOptions::default(),
        notice,
        refresh,
        "Panel order saved.",
    );
}

fn line_to_value(line: &VoLine) -> Value {
    let mut value = json!({ "text": line.text.clone(), "seconds": line.seconds });
    if let Some(voice) = &line.voice_pack {
        if !voice.is_empty() {
            value["voice_pack"] = json!(voice);
        }
    }
    if let Some(speed) = line.speed {
        value["speed"] = json!(speed.clamp(0.5, 2.0));
    }
    value
}

fn line_from_form(text: String, seconds: String, voice: String, speed: String) -> Value {
    let mut value = json!({
        "text": text,
        "seconds": seconds.trim().parse::<f64>().unwrap_or(0.0),
    });
    let voice = voice.trim();
    if !voice.is_empty() {
        value["voice_pack"] = json!(voice);
    }
    let speed = speed.trim();
    if !speed.is_empty() {
        if let Ok(rate) = speed.parse::<f64>() {
            value["speed"] = json!(rate.clamp(0.5, 2.0));
        }
    }
    value
}

/// The audition's preview bound, in characters. The speech action's own 10,000-character cap is
/// the service's limit, not a preview: an audition is a short sample of a saved line (issue
/// #1804 P2.2's "bounded preview"), so the first 240 characters are synthesised and the rest is
/// left to the real production run.
const AUDITION_PREVIEW_CHARS: usize = 240;

/// Audition one **saved** line through the existing speech action. Synthesis is never run on
/// unvalidated form text; the line was saved (and bounded 0.5–2.0) first.
fn audition_saved(ctx: AppCtx, line: &VoLine, out: RwSignal<Option<String>>) {
    let preview: String = line.text.chars().take(AUDITION_PREVIEW_CHARS).collect();
    let bounded = preview != line.text;
    let mut input = json!({ "text": preview });
    if let Some(voice) = &line.voice_pack {
        if !voice.is_empty() {
            input["voice"] = json!(voice);
        }
    }
    if let Some(speed) = line.speed {
        input["speed"] = json!(speed.clamp(0.5, 2.0));
    }
    leptos::task::spawn_local(async move {
        match ctx
            .invoke("produce.speech", input, InvokeOptions::default())
            .await
        {
            Ok(invocation) => {
                let body = serde_json::to_string_pretty(&invocation.output).unwrap_or_default();
                out.set(Some(if bounded {
                    format!("preview: first {AUDITION_PREVIEW_CHARS} characters\n{body}")
                } else {
                    body
                }));
            }
            Err(error) => out.set(Some(format!(
                "produce.speech refused: {}",
                error_text(&error)
            ))),
        }
    });
}

// ── index ────────────────────────────────────────────────────────────────────────────────────

#[component]
pub fn Storyboards() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let notice = RwSignal::new(Option::<String>::None);
    let data = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("storyboards.list") {
                return Ok(Page {
                    items: Vec::new(),
                    next_cursor: None,
                });
            }
            let invocation = client
                .invoke(
                    "storyboards.list",
                    json!({ "page": { "limit": 200 } }),
                    InvokeOptions::default(),
                )
                .await?;
            parse::<Page<BoardRow>>(invocation.output, "storyboards")
        }
    });
    let refresh = Callback::new(move |_| data.refetch());

    view! {
        <section class="screen" aria-labelledby="storyboards-title">
            {move || {
                if !ctx.has_action("storyboards.list") {
                    return view! {
                        <Planned
                            title="Storyboards are planned".to_owned()
                            detail="storyboards.list is not in this role's manifest; the screen appears when the content-studio actions land.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <header class="screen-head">
                        <div>
                            <h1 id="storyboards-title">"Storyboards"</h1>
                            <p class="muted">
                                "an ordered panel board and its per-line voice-over. A panel carries its shot, its action and dialogue; a version is approved panel by panel, then finalised. Reviewer feedback becomes a production eval case."
                            </p>
                        </div>
                        <div class="filterbar">
                            <button class="btn" on:click=move |_| refresh.run(())>"Refresh"</button>
                        </div>
                    </header>
                    {move || notice.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="storyboard-refusal">{message}</p>
                    })}
                    {move || match data.get() {
                        None => view! { <p class="muted">"Reading the boards…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=refresh/> }.into_any(),
                        Some(Ok(page)) => {
                            // Own every cell before building the view: the review route carries a
                            // version id (`storyboards.get {id}`), so a row links to the live
                            // draft (or the approved version), never the key. The table is its
                            // own component so no rendered node borrows the read.
                            let rows: Vec<BoardRowCells> = page
                                .items
                                .iter()
                                .map(|row| {
                                    let href = row
                                        .draft
                                        .as_ref()
                                        .or(row.approved.as_ref())
                                        .map(|brief| format!("/storyboards/{}", brief.id))
                                        .unwrap_or_else(|| "/storyboards".to_owned());
                                    (
                                        href,
                                        row.key.clone(),
                                        row.title.clone(),
                                        brief_label(row.draft.as_ref()),
                                        brief_label(row.approved.as_ref()),
                                    )
                                })
                                .collect();
                            view! {
                                <BoardTable rows=rows/>
                                {move || ctx.has_action("storyboards.create").then(|| view! {
                                    <CreateBoard on_created=refresh notice=notice/>
                                })}
                            }.into_any()
                        }
                    }}
                }
                .into_any()
            }}
        </section>
    }
}

/// The list row's owned cells: `(href, key, title, draft, approved)`.
type BoardRowCells = (String, String, String, String, String);

/// The board list. A component of its own so the rendered rows own their cells and no node
/// borrows the read that produced them.
#[component]
fn BoardTable(rows: Vec<BoardRowCells>) -> impl IntoView {
    if rows.is_empty() {
        return view! { <Empty message="No storyboard in this tenant yet.".to_owned()/> }
            .into_any();
    }
    view! {
        <div class="tablewrap">
            <table class="table" data-testid="storyboard-list">
                <thead><tr>
                    <th>"Key"</th><th>"Title"</th><th>"Draft"</th><th>"Approved"</th>
                </tr></thead>
                <tbody>
                    {rows.into_iter().map(|(href, key, title, draft, approved)| view! {
                        <tr>
                            <td class="mono"><A href=href>{key}</A></td>
                            <td>{title}</td>
                            <td>{draft}</td>
                            <td>{approved}</td>
                        </tr>
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }
    .into_any()
}

fn brief_label(brief: Option<&VersionBrief>) -> String {
    match brief {
        Some(brief) => format!("v{} · {}", brief.version, brief.status),
        None => "—".to_owned(),
    }
}

#[component]
fn CreateBoard(on_created: Callback<()>, notice: RwSignal<Option<String>>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let key = RwSignal::new(String::new());
    let title = RwSignal::new(String::new());
    let scene_title = RwSignal::new("Scene 1".to_owned());
    let synopsis = RwSignal::new(String::new());
    let panel_action = RwSignal::new(String::new());
    let verbatim = RwSignal::new(String::new());
    let busy = RwSignal::new(false);

    let on_create = move |_| {
        let key_value = key.get_untracked().trim().to_owned();
        let title_value = title.get_untracked().trim().to_owned();
        if key_value.is_empty() || title_value.is_empty() {
            notice.set(Some("A board needs its key and title.".to_owned()));
            return;
        }
        let scene =
            opt_string(&scene_title.get_untracked()).unwrap_or_else(|| "Scene 1".to_owned());
        let synopsis_value = synopsis.get_untracked().trim().to_owned();
        let action =
            opt_string(&panel_action.get_untracked()).unwrap_or_else(|| "Opening shot".to_owned());
        let verbatim_items: Vec<String> = verbatim
            .get_untracked()
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect();
        let mut input = json!({
            "key": key_value,
            "title": title_value,
            "scenes": [{
                "title": scene,
                "synopsis": synopsis_value,
                "panels": [{ "action_description": action }],
            }],
        });
        if !verbatim_items.is_empty() {
            input["verbatim_items"] = json!(verbatim_items);
        }
        let ctx2 = ctx;
        let notice2 = notice;
        let on_created2 = on_created;
        busy.set(true);
        leptos::task::spawn_local(async move {
            match ctx2
                .invoke("storyboards.create", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => match parse::<BoardView>(invocation.output, "storyboard") {
                    Ok(_board) => {
                        notice2.set(Some("Storyboard created.".to_owned()));
                        on_created2.run(());
                    }
                    Err(error) => notice2.set(Some(format!(
                        "storyboards.create answered an unreadable board: {error}"
                    ))),
                },
                Err(error) => notice2.set(Some(format!(
                    "storyboards.create refused: {}",
                    error_text(&error)
                ))),
            }
            busy.set(false);
        });
    };

    view! {
        <section class="panel" style="margin-top:12px" data-testid="storyboard-create">
            <div class="ph">
                <span>"New storyboard"</span>
                <span class="muted mono">"storyboards.create"</span>
            </div>
            <div class="grid-2">
                <label class="field"><span>"Key"</span>
                    <input class="inp" data-testid="storyboard-create-key" aria-label="Board key" prop:value=move || key.get()
                        on:input=move |event| key.set(event_target_value(&event))/></label>
                <label class="field"><span>"Title"</span>
                    <input class="inp" data-testid="storyboard-create-title" aria-label="Board title" prop:value=move || title.get()
                        on:input=move |event| title.set(event_target_value(&event))/></label>
            </div>
            <div class="grid-2">
                <label class="field"><span>"First scene title"</span>
                    <input class="inp" aria-label="Scene title" prop:value=move || scene_title.get()
                        on:input=move |event| scene_title.set(event_target_value(&event))/></label>
                <label class="field"><span>"First panel action"</span>
                    <input class="inp" aria-label="First panel action" prop:value=move || panel_action.get()
                        on:input=move |event| panel_action.set(event_target_value(&event))/></label>
            </div>
            <label class="field"><span>"Scene synopsis"</span>
                <input class="inp" aria-label="Scene synopsis" prop:value=move || synopsis.get()
                    on:input=move |event| synopsis.set(event_target_value(&event))/></label>
            <label class="field"><span>"Verbatim items (one per line)"</span>
                <textarea class="inp" rows="3" aria-label="Verbatim items" prop:value=move || verbatim.get()
                    on:input=move |event| verbatim.set(event_target_value(&event))></textarea></label>
            <button class="btn primary" data-testid="storyboard-create-submit" on:click=on_create disabled=move || busy.get()>
                {move || if busy.get() { "Creating…" } else { "Create storyboard" }}
            </button>
        </section>
    }
}

// ── review ───────────────────────────────────────────────────────────────────────────────────

#[component]
pub fn StoryboardReview() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let params = use_params_map();
    let board_id = move || params.get().get("id").unwrap_or_default();
    let notice = RwSignal::new(Option::<String>::None);
    let data = LocalResource::new(move || {
        let id = board_id();
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("storyboards.get") {
                return Err(ApiError::NotFound(
                    "storyboards.get is not in this role's manifest".to_owned(),
                ));
            }
            if id.is_empty() {
                return Err(ApiError::NotFound("no storyboard in the route".to_owned()));
            }
            let invocation = client
                .invoke(
                    "storyboards.get",
                    json!({ "id": id }),
                    InvokeOptions::default(),
                )
                .await?;
            parse::<BoardView>(invocation.output, "storyboard")
        }
    });
    let refresh = Callback::new(move |_| data.refetch());

    view! {
        <section class="screen" aria-labelledby="storyboard-title">
            {move || {
                if !ctx.has_action("storyboards.get") {
                    return view! {
                        <Planned
                            title="Storyboard review is planned".to_owned()
                            detail="storyboards.get is not in this role's manifest; the screen appears when the content-studio actions land.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <header class="screen-head">
                        <div>
                            <h1 id="storyboard-title">"Storyboard review"</h1>
                            <p class="muted">
                                "scenes and panels in order; edit and reorder a panel, approve it, finalise the version, keep the voice-over per line and record reviewer feedback."
                            </p>
                        </div>
                        <div class="filterbar">
                            <button class="btn" on:click=move |_| refresh.run(())>"Refresh"</button>
                            <A href="/storyboards"><span class="btn small">"All storyboards"</span></A>
                        </div>
                    </header>
                    {move || notice.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="storyboard-refusal">{message}</p>
                    })}
                    {move || match data.get() {
                        None => view! { <p class="muted">"Reading the storyboard…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=refresh/> }.into_any(),
                        Some(Ok(board)) => review_body(board, ctx, notice, refresh),
                    }}
                }
                .into_any()
            }}
        </section>
    }
}

fn review_body(
    board: BoardView,
    ctx: AppCtx,
    notice: RwSignal<Option<String>>,
    refresh: Callback<()>,
) -> AnyView {
    let board_id = board.id.clone();
    let branches_board = board.id.clone();
    let finalize_id = board.id.clone();
    let title = board.title.clone();
    let key = board.key.clone();
    let status = board.status.clone();
    let version = board.version;
    let lock_version = board.lock_version;
    let approved_by = board.approved_by.clone();
    let approved_at = scalar_string(board.approved_at.as_ref());
    let verbatim_items = board.verbatim_items.clone();
    let versions = board.versions.clone();
    let scenes = board.scenes.clone();

    view! {
        <section class="panel" style="margin-top:12px" data-testid="storyboard-head">
            <div class="ph">
                <span>{title}</span>
                <span class="mono">{key}</span>
            </div>
            <div class="filterbar">
                <StatusPill status=status/>
                <span class="muted mono">{format!("v{version} · lock {lock_version}")}</span>
                {(!approved_by.clone().unwrap_or_default().is_empty()).then(|| view! {
                    <span class="muted">"approved by "{approved_by.clone().unwrap_or_default()}
                        {(!approved_at.is_empty()).then(|| format!(" · {approved_at}"))}
                    </span>
                })}
                {ctx.has_action("storyboards.approve").then(move || view! {
                    <button class="btn small" data-testid="board-finalize" on:click=move |_| {
                        call(
                            ctx,
                            "storyboards.approve",
                            json!({ "id": finalize_id.clone(), "finalize": true }),
                            // Finalising is a board-level write: a stale view must be refused
                            // (412) rather than approving a version the reviewer has not seen.
                            InvokeOptions {
                                if_match: Some(lock_version),
                                ..InvokeOptions::default()
                            },
                            notice,
                            refresh,
                            "Version finalised.",
                        );
                    }>"Finalize version"</button>
                })}
            </div>
            <div class="ph"><span>"Verbatim items"</span><span class="muted">"exact wording the board must carry"</span></div>
            {if verbatim_items.is_empty() {
                view! { <Empty message="No verbatim item on this board.".to_owned()/> }.into_any()
            } else {
                view! {
                    <ul>{verbatim_items.into_iter().map(|item| view! { <li>{item}</li> }).collect_view()}</ul>
                }.into_any()
            }}
        </section>
        <BranchesPanel board_id=branches_board/>
        <div data-testid="board-panels">{scenes.into_iter().map(|scene| {
            let count = scene.panels.len();
            let scene_board = board.clone();
            view! {
                <section class="panel" style="margin-top:12px" data-testid="storyboard-scene">
                    <div class="ph">
                        <span>{format!("Scene {} · {}", scene.position, scene.title)}</span>
                        <span class="muted">{scene.synopsis}</span>
                    </div>
                    {if scene.panels.is_empty() {
                        view! { <Empty message="No panel in this scene.".to_owned()/> }.into_any()
                    } else {
                        scene.panels.into_iter().enumerate().map(|(index, panel)| {
                            let first = index == 0;
                            let last = index + 1 == count;
                            view! {
                                <PanelCard
                                    panel=panel
                                    board=scene_board.clone()
                                    first=first
                                    last=last
                                    notice=notice
                                    refresh=refresh
                                />
                            }
                        }).collect_view().into_any()
                    }}
                </section>
            }
        }).collect_view()}</div>
        <section class="panel" style="margin-top:12px" data-testid="board-versions">
            <div class="ph"><span>"Version history"</span><span class="muted">{format!("{} version(s)", versions.len())}</span></div>
            {if versions.is_empty() {
                view! { <Empty message="No version recorded yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead><tr>
                                <th class="n">"Version"</th><th>"Title"</th><th>"Status"</th>
                                <th>"Approved by"</th><th>"Approved at"</th><th></th>
                            </tr></thead>
                            <tbody>
                                {versions.into_iter().map(|row| {
                                    let source = row.id.clone();
                                    view! {
                                        <tr>
                                            <td class="n">{row.version}</td>
                                            <td>{row.title.clone()}</td>
                                            <td><StatusPill status=row.status.clone()/></td>
                                            <td class="mono">{row.approved_by.clone().unwrap_or_else(|| "—".to_owned())}</td>
                                            <td class="muted">{scalar_string(row.approved_at.as_ref())}</td>
                                            <td>
                                                {ctx.has_action("storyboards.restore").then(move || view! {
                                                    <button class="btn small" data-testid="board-restore" on:click=move |_| {
                                                        call(
                                                            ctx,
                                                            "storyboards.restore",
                                                            json!({ "source_version_id": source.clone() }),
                                                            InvokeOptions::default(),
                                                            notice,
                                                            refresh,
                                                            "Version restored.",
                                                        );
                                                    }>"Restore"</button>
                                                })}
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }.into_any()
            }}
            <p class="muted mono" style="font-size:11px">
                {format!("board {} · lock {}", short_id(Some(&board_id)), lock_version)}
            </p>
        </section>
        <FeedbackPanel notice=notice/>
    }
    .into_any()
}

#[component]
fn PanelCard(
    panel: PanelView,
    board: BoardView,
    first: bool,
    last: bool,
    notice: RwSignal<Option<String>>,
    refresh: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let editing = RwSignal::new(false);
    let action = RwSignal::new(panel.action_description.clone());
    let dialogue = RwSignal::new(panel.dialogue.clone().unwrap_or_default());
    let vo_text = RwSignal::new(panel.vo_text.clone().unwrap_or_default());
    let shot_number = RwSignal::new(panel.shot_number.clone());
    let shot_size = RwSignal::new(panel.shot_size.clone().unwrap_or_default());
    let angle = RwSignal::new(panel.angle.clone().unwrap_or_default());
    let movement = RwSignal::new(panel.movement.clone().unwrap_or_default());
    let transition = RwSignal::new(panel.transition_out.clone().unwrap_or_default());
    let duration = RwSignal::new(
        panel
            .duration_seconds
            .map(|value| value.to_string())
            .unwrap_or_default(),
    );
    let characters = RwSignal::new(names_by_ids(&board.assets, &panel.characters));
    let props = RwSignal::new(names_by_ids(&board.assets, &panel.props));
    let location = RwSignal::new(
        panel
            .location_id
            .as_deref()
            .map(|id| asset_name_by_id(&board.assets, id))
            .unwrap_or_default(),
    );

    let lock_version = board.lock_version;
    let save_panel = panel.clone();
    let save_board = board.clone();
    let on_save = move |_| {
        let duration_text = duration.get_untracked();
        let duration_value = if duration_text.trim().is_empty() {
            None
        } else {
            match duration_text.trim().parse::<f64>() {
                Ok(value) => Some(value),
                Err(_) => {
                    notice.set(Some("Duration must be a number of seconds.".to_owned()));
                    return;
                }
            }
        };
        let mut updated = save_panel.clone();
        updated.action_description = action.get_untracked().trim().to_owned();
        updated.dialogue = opt_string(&dialogue.get_untracked());
        updated.vo_text = opt_string(&vo_text.get_untracked());
        updated.shot_number = shot_number.get_untracked().trim().to_owned();
        updated.shot_size = opt_string(&shot_size.get_untracked());
        updated.angle = opt_string(&angle.get_untracked());
        updated.movement = opt_string(&movement.get_untracked());
        updated.transition_out = opt_string(&transition.get_untracked());
        updated.duration_seconds = duration_value;
        // The edited panel carries the reviewer's NAMES in the id fields; `panel_in`'s
        // resolver passes an unknown id through verbatim, so this is the wire value.
        updated.characters = split_names(&characters.get_untracked());
        updated.props = split_names(&props.get_untracked());
        updated.location_id = opt_string(&location.get_untracked());
        let scenes = scenes_payload(&save_board, Some(&updated));
        call(
            ctx,
            "storyboards.update",
            json!({ "id": save_board.id.clone(), "scenes": scenes }),
            InvokeOptions {
                if_match: Some(lock_version),
                ..InvokeOptions::default()
            },
            notice,
            refresh,
            "Panel saved.",
        );
        editing.set(false);
    };

    let approve_panel_id = panel.id.clone();
    let approve_board_id = board.id.clone();
    let approved = panel.approved_by.is_some();
    let can_update = ctx.has_action("storyboards.update");
    let can_approve = ctx.has_action("storyboards.approve");
    let can_reorder = ctx.has_action("storyboards.reorder");
    let up_panel = panel.id.clone();
    let up_board = board.clone();
    let down_panel = panel.id.clone();
    let down_board = board.clone();

    view! {
        <div class="panel" style="margin-top:10px" data-testid="panel-row" data-panel-id=panel.id.clone()>
            <div class="ph">
                <span>{format!("Panel {} · {}", panel.position, panel.shot_size.clone().unwrap_or_else(|| "—".to_owned()))}</span>
                <span><StatusPill status=(if approved { "approved" } else { "pending" }).to_owned()/></span>
            </div>
            <p>{panel.action_description.clone()}</p>
            {panel.dialogue.clone().filter(|value| !value.is_empty()).map(|value| view! {
                <p class="muted"><span class="mono">"dialogue · "</span>{value}</p>
            })}
            {panel.vo_text.clone().filter(|value| !value.is_empty()).map(|value| view! {
                <p class="muted"><span class="mono">"vo · "</span>{value}</p>
            })}
            <p class="muted" style="font-size:11px">
                {format!(
                    "shot {}{}{}{}{}",
                    panel.shot_number.clone(),
                    panel.angle.as_ref().map(|value| format!(" · {value}")).unwrap_or_default(),
                    panel.movement.as_ref().map(|value| format!(" · {value}")).unwrap_or_default(),
                    panel.transition_out.as_ref().map(|value| format!(" · out: {value}")).unwrap_or_default(),
                    panel.duration_seconds.map(|value| format!(" · {value}s")).unwrap_or_default(),
                )}
            </p>
            {(!panel.characters.is_empty() || !panel.props.is_empty() || panel.location_id.is_some()).then(|| view! {
                <p class="muted" style="font-size:11px">
                    {format!(
                        "characters: {} · props: {} · location: {}",
                        names_by_ids(&board.assets, &panel.characters),
                        names_by_ids(&board.assets, &panel.props),
                        panel.location_id.as_deref().map(|id| asset_name_by_id(&board.assets, id)).unwrap_or_else(|| "—".to_owned()),
                    )}
                </p>
            })}
            <div class="filterbar">
                {can_update.then(move || view! {
                    <button class="btn small" data-testid="panel-edit-toggle" on:click=move |_| editing.update(|open| *open = !*open)>
                        {move || if editing.get() { "Close edit" } else { "Edit" }}
                    </button>
                })}
                {(can_approve && !approved).then(move || view! {
                    <button class="btn small" data-testid="panel-approve" on:click=move |_| {
                        call(
                            ctx,
                            "storyboards.approve",
                            json!({ "id": approve_board_id.clone(), "panel_id": approve_panel_id.clone() }),
                            InvokeOptions::default(),
                            notice,
                            refresh,
                            "Panel approved.",
                        );
                    }>"Approve panel"</button>
                })}
                {can_reorder.then(move || view! {
                    <button class="btn small" data-testid="panel-up" disabled=first on:click=move |_| {
                        move_panel(up_panel.clone(), -1, up_board.clone(), ctx, notice, refresh);
                    }>"Up"</button>
                    <button class="btn small" data-testid="panel-down" disabled=last on:click=move |_| {
                        move_panel(down_panel.clone(), 1, down_board.clone(), ctx, notice, refresh);
                    }>"Down"</button>
                })}
            </div>
            {can_update.then(move || view! {
                <section class="panel" hidden=move || !editing.get() style="margin-top:8px" data-testid="storyboard-panel-edit">
                    <div class="ph"><span>"Edit panel"</span><span class="muted mono">"storyboards.update"</span></div>
                    <label class="field"><span>"Action description"</span>
                        <textarea class="inp" rows="2" data-testid="panel-edit-action_description" aria-label="Panel action" prop:value=move || action.get()
                            on:input=move |event| action.set(event_target_value(&event))></textarea></label>
                    <div class="grid-2">
                        <label class="field"><span>"Dialogue (optional)"</span>
                            <input class="inp" data-testid="panel-edit-dialogue" aria-label="Panel dialogue" prop:value=move || dialogue.get()
                                on:input=move |event| dialogue.set(event_target_value(&event))/></label>
                        <label class="field"><span>"VO text (optional)"</span>
                            <input class="inp" data-testid="panel-edit-vo_text" aria-label="Panel vo text" prop:value=move || vo_text.get()
                                on:input=move |event| vo_text.set(event_target_value(&event))/></label>
                    </div>
                    <div class="grid-2">
                        <label class="field"><span>"Shot number"</span>
                            <input class="inp" aria-label="Shot number" prop:value=move || shot_number.get()
                                on:input=move |event| shot_number.set(event_target_value(&event))/></label>
                        <label class="field"><span>"Shot size"</span>
                            <select class="inp" aria-label="Shot size" prop:value=move || shot_size.get()
                                on:change=move |event| shot_size.set(event_target_value(&event))>
                                <option value="">"—"</option>
                                {SHOT_SIZES.into_iter().map(|value| view! { <option value=value>{value}</option> }).collect_view()}
                            </select></label>
                    </div>
                    <div class="grid-2">
                        <label class="field"><span>"Angle"</span>
                            <select class="inp" aria-label="Angle" prop:value=move || angle.get()
                                on:change=move |event| angle.set(event_target_value(&event))>
                                <option value="">"—"</option>
                                {ANGLES.into_iter().map(|value| view! { <option value=value>{value}</option> }).collect_view()}
                            </select></label>
                        <label class="field"><span>"Movement"</span>
                            <select class="inp" aria-label="Movement" prop:value=move || movement.get()
                                on:change=move |event| movement.set(event_target_value(&event))>
                                <option value="">"—"</option>
                                {MOVEMENTS.into_iter().map(|value| view! { <option value=value>{value}</option> }).collect_view()}
                            </select></label>
                    </div>
                    <div class="grid-2">
                        <label class="field"><span>"Transition out"</span>
                            <select class="inp" aria-label="Transition out" prop:value=move || transition.get()
                                on:change=move |event| transition.set(event_target_value(&event))>
                                <option value="">"—"</option>
                                {TRANSITIONS.into_iter().map(|value| view! { <option value=value>{value}</option> }).collect_view()}
                            </select></label>
                        <label class="field"><span>"Duration (seconds)"</span>
                            <input class="inp" data-testid="panel-edit-duration_seconds" aria-label="Panel duration" prop:value=move || duration.get()
                                on:input=move |event| duration.set(event_target_value(&event))/></label>
                    </div>
                    <div class="grid-2">
                        <label class="field"><span>"Characters (comma separated)"</span>
                            <input class="inp" aria-label="Panel characters" prop:value=move || characters.get()
                                on:input=move |event| characters.set(event_target_value(&event))/></label>
                        <label class="field"><span>"Props (comma separated)"</span>
                            <input class="inp" aria-label="Panel props" prop:value=move || props.get()
                                on:input=move |event| props.set(event_target_value(&event))/></label>
                    </div>
                    <label class="field"><span>"Location"</span>
                        <input class="inp" aria-label="Panel location" prop:value=move || location.get()
                            on:input=move |event| location.set(event_target_value(&event))/></label>
                    <button class="btn primary" data-testid="panel-edit-save" on:click=on_save>"Save panel"</button>
                    <p class="muted" style="font-size:11px">
                        "The update replaces the whole scene tree and carries the board's current lock as If-Match; a stale write answers 409 and the board is re-read."
                    </p>
                </section>
            })}
            <VoEditor panel=panel.clone() notice=notice refresh=refresh/>
        </div>
    }
}

// ── voice-over ──────────────────────────────────────────────────────────────────────────────

#[component]
fn VoEditor(
    panel: PanelView,
    notice: RwSignal<Option<String>>,
    refresh: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let editing = RwSignal::new(Option::<String>::None);
    let text = RwSignal::new(String::new());
    let seconds = RwSignal::new(String::new());
    let voice = RwSignal::new(String::new());
    let speed = RwSignal::new(String::new());
    let audition = RwSignal::new(Option::<String>::None);

    let lines = panel.vo_lines.clone();
    let panel_id = panel.id.clone();
    let reset = Callback::new(move |_: ()| {
        editing.set(None);
        text.set(String::new());
        seconds.set(String::new());
        voice.set(String::new());
        speed.set(String::new());
    });

    let can_set = ctx.has_action("vo_lines.set");
    let save_lines = panel.vo_lines.clone();
    let save_id = panel_id.clone();
    let on_save = move |_| {
        // The control is bounded; a typed out-of-range value is clamped here and said out
        // loud, never stored as if the reviewer had asked for it.
        let clamped = speed
            .get_untracked()
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|rate| !(0.5..=2.0).contains(rate));
        if let Some(rate) = clamped {
            let bound = if rate < 0.5 { "0.5" } else { "2.0" };
            notice.set(Some(format!(
                "Speed {rate} is outside 0.5–2.0; the line is saved at {bound}."
            )));
        }
        // The success notice must not erase the clamp fact.
        let saved_message = if clamped.is_some() {
            "Voice-over saved at the 0.5–2.0 bound."
        } else {
            "Voice-over saved."
        };
        let target = editing.get_untracked();
        let mut out: Vec<Value> = Vec::new();
        let mut replaced = false;
        for line in &save_lines {
            if Some(line.id.clone()) == target {
                out.push(line_from_form(
                    text.get_untracked(),
                    seconds.get_untracked(),
                    voice.get_untracked(),
                    speed.get_untracked(),
                ));
                replaced = true;
            } else {
                out.push(line_to_value(line));
            }
        }
        if !replaced {
            out.push(line_from_form(
                text.get_untracked(),
                seconds.get_untracked(),
                voice.get_untracked(),
                speed.get_untracked(),
            ));
        }
        let ctx2 = ctx;
        let notice2 = notice;
        let refresh2 = refresh;
        let id = save_id.clone();
        leptos::task::spawn_local(async move {
            match ctx2
                .invoke(
                    "vo_lines.set",
                    json!({ "panel_id": id, "lines": out }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => {
                    notice2.set(Some(saved_message.to_owned()));
                    refresh2.run(());
                }
                Err(error) => {
                    notice2.set(Some(format!(
                        "vo_lines.set refused: {}",
                        error_text(&error)
                    )));
                    if matches!(error, ApiError::Conflict(_)) {
                        refresh2.run(());
                    }
                }
            }
        });
        reset.run(());
    };

    view! {
        <section class="panel" style="margin-top:8px" data-testid="vo-editor">
            <div class="ph">
                <span>"Voice-over"</span>
                <span class="muted">{format!("{} line(s)", lines.len())}</span>
            </div>
            {if lines.is_empty() {
                view! { <Empty message="No voice-over line on this panel yet.".to_owned()/> }.into_any()
            } else {
                view! {
                    <div class="tablewrap">
                        <table class="table">
                            <thead><tr>
                                <th class="n">"#"</th><th>"Text"</th><th class="n">"Seconds"</th>
                                <th>"Voice pack"</th><th class="n">"Speed"</th><th></th>
                            </tr></thead>
                            <tbody>
                                {lines.iter().map(|line| {
                                    let edit_line = line.clone();
                                    let audition_line = line.clone();
                                    let can_audition = ctx.has_action("produce.speech");
                                    // Computed from `line`, not the moved `audition_line`, and shown
                                    // with the total so the bound is measurable without a host.
                                    let bound_text = format!(
                                        "preview: first {AUDITION_PREVIEW_CHARS} of {} characters",
                                        line.text.chars().count()
                                    );
                                    let bound_hit = line.text.chars().count() > AUDITION_PREVIEW_CHARS;
                                    view! {
                                        <tr>
                                            <td class="n">{line.position}</td>
                                            <td>{line.text.clone()}</td>
                                            <td class="n">{line.seconds.to_string()}</td>
                                            <td class="mono">{line.voice_pack.clone().unwrap_or_else(|| "—".to_owned())}</td>
                                            <td class="n">{line.speed.map(|value| value.to_string()).unwrap_or_else(|| "—".to_owned())}</td>
                                            <td>
                                                <button class="btn small" on:click=move |_| {
                                                    editing.set(Some(edit_line.id.clone()));
                                                    text.set(edit_line.text.clone());
                                                    seconds.set(edit_line.seconds.to_string());
                                                    voice.set(edit_line.voice_pack.clone().unwrap_or_default());
                                                    speed.set(edit_line.speed.map(|value| value.to_string()).unwrap_or_default());
                                                }>"Edit"</button>
                                                {can_audition.then(move || view! {
                                                    <button class="btn small" data-testid="vo-audition" on:click=move |_| {
                                                        audition_saved(ctx, &audition_line, audition);
                                                    }>"Audition"</button>
                                                })}
                                                // The bound is visible before any call, so it is provable
                                                // without a configured speech host: a saved line longer
                                                // than the preview limit says so beside the control.
                                                {bound_hit.then(|| view! {
                                                    <span class="muted" data-testid="audition-bound">{bound_text.clone()}</span>
                                                })}
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    </div>
                }.into_any()
            }}
            <div class="grid-2" style="margin-top:8px">
                <label class="field"><span>"Line text"</span>
                    <input class="inp" data-testid="vo-line-text" aria-label="VO line text" prop:value=move || text.get()
                        on:input=move |event| text.set(event_target_value(&event))/></label>
                <label class="field"><span>"Seconds"</span>
                    <input class="inp" data-testid="vo-line-seconds" aria-label="VO seconds" prop:value=move || seconds.get()
                        on:input=move |event| seconds.set(event_target_value(&event))/></label>
            </div>
            <div class="grid-2">
                <label class="field"><span>"Voice pack (optional)"</span>
                    <input class="inp" data-testid="vo-line-voice" aria-label="VO voice pack" prop:value=move || voice.get()
                        on:input=move |event| voice.set(event_target_value(&event))/></label>
                <label class="field"><span>"Speed (0.5–2.0)"</span>
                    <input class="inp" type="number" min="0.5" max="2" step="0.1"
                        data-testid="vo-line-speed" aria-label="VO speed" prop:value=move || speed.get()
                        on:input=move |event| speed.set(event_target_value(&event))/></label>
            </div>
            <div class="filterbar">
                {can_set.then(move || view! {
                    <button class="btn small" data-testid="vo-save" on:click=on_save>
                        {move || if editing.get().is_some() { "Save line" } else { "Add line" }}
                    </button>
                    <button class="btn small" on:click=move |_| reset.run(())>"New line"</button>
                })}
            </div>
            <p class="muted" style="font-size:11px">
                "Audition plays a saved line through `produce.speech`; save first — the save enforces the verbatim items and the 0.5–2.0 bound, so synthesis never runs on unvalidated text."
            </p>
            {move || audition.get().map(|output| view! {
                <pre class="log" data-testid="storyboard-audition">{output}</pre>
            })}
        </section>
    }
}

// ── reviewer feedback → production eval case ────────────────────────────────────────────────

#[component]
fn FeedbackPanel(notice: RwSignal<Option<String>>) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let step = RwSignal::new("storyboard".to_owned());
    let eval_id = RwSignal::new(String::new());
    let version_id = RwSignal::new(String::new());
    let feedback = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let feedback_notice = RwSignal::new(Option::<String>::None);
    let evals = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("evals.list") {
                return Ok(Vec::new());
            }
            let invocation = client
                .invoke(
                    "evals.list",
                    json!({ "limit": 50 }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok::<Vec<Value>, ApiError>(rows(&invocation.output))
        }
    });

    // Seed the eval selector with the first eval so `feedback-version` has options without an
    // extra click: the acceptance spec selects the version directly, and
    // `eval_versions.list` needs an `eval_id` that only `evals.list` can supply.
    Effect::new(move |_| {
        if eval_id.get_untracked().is_empty()
            && let Some(Ok(list)) = evals.get()
            && let Some(first) = list.first()
        {
            eval_id.set(text(first, "id"));
        }
    });
    let versions = LocalResource::new(move || {
        let id = eval_id.get();
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        async move {
            if id.is_empty() || !ctx.has_action("eval_versions.list") {
                return Ok(Vec::new());
            }
            let invocation = client
                .invoke(
                    "eval_versions.list",
                    json!({ "eval_id": id }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok::<Vec<Value>, ApiError>(rows(&invocation.output))
        }
    });

    let on_eval = move |event: web_sys::Event| {
        eval_id.set(event_target_value(&event));
        version_id.set(String::new());
    };

    let on_submit = move |_| {
        let version = version_id.get_untracked();
        if version.is_empty() {
            feedback_notice.set(Some(
                "Choose the eval version the feedback belongs to.".to_owned(),
            ));
            return;
        }
        let input_value = feedback.get_untracked().trim().to_owned();
        if input_value.is_empty() {
            feedback_notice.set(Some("The feedback text is empty.".to_owned()));
            return;
        }
        let step_value = step.get_untracked();
        let case = json!({
            "input": input_value,
            "tags": [step_value],
            "source": "production",
        });
        // `CaseCreateIn` flattens its case, so the fields travel both nested (the slice's
        // contract) and flat (what the existing action deserializes). Either spelling works.
        let mut input = json!({ "version_id": version, "case": case.clone() });
        if let Some(object) = case.as_object() {
            for (key, value) in object {
                input[key.as_str()] = value.clone();
            }
        }
        let ctx2 = ctx;
        let notice2 = feedback_notice;
        let page_notice = notice;
        busy.set(true);
        leptos::task::spawn_local(async move {
            match ctx2
                .invoke("eval_cases.create", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    feedback.set(String::new());
                    notice2.set(Some(
                        "Feedback recorded as a production eval case.".to_owned(),
                    ));
                    page_notice.set(Some(
                        "Reviewer feedback recorded as a production eval case.".to_owned(),
                    ));
                }
                Err(error) => {
                    let message = format!("eval_cases.create refused: {}", error_text(&error));
                    notice2.set(Some(message.clone()));
                    page_notice.set(Some(message));
                }
            }
            busy.set(false);
        });
    };

    view! {
        <section class="panel" style="margin-top:12px" data-testid="storyboard-feedback">
            <div class="ph">
                <span>"Reviewer feedback"</span>
                <span class="muted mono">"eval_cases.create · production"</span>
            </div>
            <p class="muted" style="font-size:11px">
                "A refusal, a bad cut or a miss is not a comment — it becomes a case in the step's eval, tagged with the step and marked `production`, so the instrument measures the work that actually failed."
            </p>
            <div class="grid-2">
                <label class="field"><span>"Step"</span>
                    <select class="inp" data-testid="feedback-step" aria-label="Feedback step" prop:value=move || step.get()
                        on:change=move |event| step.set(event_target_value(&event))>
                        {STEPS.into_iter().map(|value| view! { <option value=value>{value}</option> }).collect_view()}
                    </select></label>
                <label class="field"><span>"Eval"</span>
                    <select class="inp" data-testid="feedback-eval" aria-label="Feedback eval" on:change=on_eval>
                        <option value="">"Choose an eval"</option>
                        {move || match evals.get() {
                            None => view! { () }.into_any(),
                            Some(Err(error)) => view! { <option value="">{error.to_string()}</option> }.into_any(),
                            Some(Ok(list)) => list.into_iter().map(|row| {
                                let id = text(&row, "id");
                                let name = text(&row, "name");
                                view! { <option value=id>{name}</option> }
                            }).collect_view().into_any(),
                        }}
                    </select></label>
            </div>
            <label class="field"><span>"Eval version"</span>
                <select class="inp" data-testid="feedback-version" aria-label="Feedback eval version" prop:value=move || version_id.get()
                    on:change=move |event| version_id.set(event_target_value(&event))>
                    <option value="">"Choose a version"</option>
                    {move || match versions.get() {
                        None => view! { () }.into_any(),
                        Some(Err(error)) => view! { <option value="">{error.to_string()}</option> }.into_any(),
                        Some(Ok(list)) => list.into_iter().map(|row| {
                            let id = text(&row, "id");
                            view! { <option value=id>{format!("v{} · {}", int(&row, "version"), short_id(Some(&id)))}</option> }
                        }).collect_view().into_any(),
                    }}
                </select></label>
            <label class="field"><span>"Feedback"</span>
                <textarea class="inp" rows="3" data-testid="feedback-text" aria-label="Reviewer feedback" prop:value=move || feedback.get()
                    on:input=move |event| feedback.set(event_target_value(&event))></textarea></label>
            <div class="filterbar">
                <button class="btn primary" data-testid="feedback-submit" on:click=on_submit disabled=move || busy.get()>
                    {move || if busy.get() { "Recording…" } else { "Record as a production case" }}
                </button>
                {(!ctx.has_action("eval_cases.create")).then(|| view! {
                    <span class="muted" style="font-size:11px">"eval_cases.create is not in this role's manifest."</span>
                })}
            </div>
            {move || feedback_notice.get().map(|message| view! {
                <p class="notice" role="alert" data-testid="storyboard-feedback-notice">{message}</p>
            })}
        </section>
    }
}

// ── branches (#2064 P7) ──────────────────────────────────────────────────────────────────────

/// The branches panel over `storyboards.fork|branches|diff|merge` (#1953's actions).
///
/// The board on screen is the root; a branch is forked from **this version**, listed with its
/// live draft, diffed against its base/root/sibling and merged back into this board (or a
/// sibling). A conflicted merge is answered `409` with the same body shape, so the merge call uses
/// `invoke_refusal`: the server's conflicting-panel detail is rendered verbatim instead of being
/// flattened to "conflict". No new backend call is invented here.
#[component]
fn BranchesPanel(board_id: String) -> AnyView {
    let ctx = expect_context::<AppCtx>();
    if !ctx.has_action("storyboards.branches") {
        return view! {
            <Planned
                title="Storyboard branches are not in this role's manifest".to_owned()
                detail="storyboards.branches, storyboards.fork, storyboards.diff and storyboards.merge are not in this role's manifest; the panel appears when one of them is.".to_owned()
            />
        }
        .into_any();
    }

    let refresh = RwSignal::new(0_u32);
    let name = RwSignal::new(String::new());
    let selected = RwSignal::new(String::new());
    let against = RwSignal::new("base".to_owned());
    let sibling = RwSignal::new(String::new());
    let target = RwSignal::new(board_id.clone());
    let notice = RwSignal::new(Option::<String>::None);
    let diff = RwSignal::new(Option::<Value>::None);
    let merged = RwSignal::new(Option::<Value>::None);
    let busy = RwSignal::new(false);

    let root = board_id.clone();
    let branches = LocalResource::new(move || {
        let root = root.clone();
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            client
                .invoke(
                    "storyboards.branches",
                    json!({ "storyboard_id": root }),
                    InvokeOptions::default(),
                )
                .await
                .map(|invocation| rows(&invocation.output))
        }
    });

    let fork = Callback::new(move |_: web_sys::MouseEvent| {
        let name_value = name.get_untracked().trim().to_owned();
        if name_value.is_empty() {
            notice.set(Some("a branch name is required".to_owned()));
            return;
        }
        let root = board_id.clone();
        busy.set(true);
        leptos::task::spawn_local(async move {
            let result = ctx
                .invoke(
                    "storyboards.fork",
                    json!({ "storyboard_id": root, "name": name_value }),
                    InvokeOptions::default(),
                )
                .await;
            busy.set(false);
            match result {
                Ok(_) => {
                    name.set(String::new());
                    notice.set(Some("Branch forked.".to_owned()));
                    refresh.update(|n| *n += 1);
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });

    let run_diff = Callback::new(move |_: web_sys::MouseEvent| {
        let branch = selected.get_untracked();
        if branch.is_empty() {
            notice.set(Some("choose a branch first".to_owned()));
            return;
        }
        let mut input = json!({ "branch_id": branch, "against": against.get_untracked() });
        let sibling_value = sibling.get_untracked().trim().to_owned();
        if !sibling_value.is_empty() {
            input["sibling_branch_id"] = json!(sibling_value);
        }
        diff.set(None);
        leptos::task::spawn_local(async move {
            let result = ctx
                .invoke("storyboards.diff", input, InvokeOptions::default())
                .await;
            match result {
                Ok(invocation) => {
                    notice.set(None);
                    diff.set(Some(invocation.output));
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });

    let run_merge = Callback::new(move |_: web_sys::MouseEvent| {
        let branch = selected.get_untracked();
        let target_value = target.get_untracked().trim().to_owned();
        if branch.is_empty() || target_value.is_empty() {
            notice.set(Some("a branch and a target board are required".to_owned()));
            return;
        }
        merged.set(None);
        leptos::task::spawn_local(async move {
            // `invoke_with_status` keeps a 409's envelope: a conflicted merge answers `409` with
            // the merge record (status `conflicted` and the conflicting panels), so the panel
            // names what conflicted instead of flattening it to "HTTP 409".
            let result = ctx
                .client()
                .invoke_with_status(
                    "storyboards.merge",
                    json!({ "branch_id": branch, "target_storyboard_id": target_value }),
                )
                .await;
            match result {
                Ok((status, envelope)) => {
                    let output = envelope.get("output").cloned().unwrap_or(Value::Null);
                    if (200..300).contains(&status) {
                        merged.set(Some(output));
                        notice.set(Some("Merged.".to_owned()));
                        refresh.update(|n| *n += 1);
                        return;
                    }
                    if status == 409 {
                        let panels = output
                            .get("merge")
                            .and_then(|merge| merge.get("conflicting_panels"))
                            .map(|panels| panels.to_string())
                            .unwrap_or_else(|| "the merge was refused".to_owned());
                        notice.set(Some(format!("conflict: {panels}")));
                    } else {
                        notice.set(Some(format!("the merge was refused: HTTP {status}")));
                    }
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });

    view! {
        <section class="panel" style="margin-top:12px" data-testid="storyboard-branches">
            <div class="ph">
                <span>"Branches"</span>
                <span class="muted mono">"storyboards.fork | branches | diff | merge"</span>
            </div>
            {move || notice.get().map(|message| view! {
                <p class="notice" role="alert" data-testid="storyboard-branches-notice">{message}</p>
            })}
            {ctx.has_action("storyboards.fork").then(move || view! {
                <div class="toolbar">
                    <label class="field">
                        <span>"New branch name"</span>
                        <input
                            type="text"
                            aria-label="Branch name"
                            data-testid="storyboard-branch-name"
                            prop:value=move || name.get()
                            on:input=move |event| name.set(event_target_value(&event))
                        />
                    </label>
                    <button class="btn" data-testid="storyboard-branch-fork" disabled=move || busy.get() on:click=move |event| fork.run(event)>
                        "Fork this version"
                    </button>
                </div>
            })}
            <div class="ph"><span>"Branches of this board"</span></div>
            {move || match branches.get() {
                None => view! { <p class="muted">"Reading branches…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=Callback::new(move |_| refresh.update(|n| *n += 1))/> }.into_any(),
                Some(Ok(items)) if items.is_empty() => view! {
                    <Empty message="No branch has been forked from this version.".to_owned()/>
                }.into_any(),
                Some(Ok(items)) => view! {
                    <table class="table" data-testid="storyboard-branch-list">
                        <thead><tr><th>"Name"</th><th>"Id"</th><th>"Head"</th><th>"Merged into"</th></tr></thead>
                        <tbody>{items.into_iter().map(|row| view! {
                            <tr data-testid="storyboard-branch-row">
                                <td>{text(&row, "name")}</td>
                                <td class="mono">{text(&row, "id")}</td>
                                <td class="mono">{text(&row, "head_storyboard_id")}</td>
                                <td>{text(&row, "merged_into_storyboard_id")}</td>
                            </tr>
                        }).collect_view()}</tbody>
                    </table>
                }.into_any(),
            }}
            <div class="toolbar">
                <label class="field">
                    <span>"Branch id"</span>
                    <input
                        type="text"
                        class="mono"
                        aria-label="Branch id"
                        data-testid="storyboard-branch-id"
                        prop:value=move || selected.get()
                        on:input=move |event| selected.set(event_target_value(&event))
                    />
                </label>
                <label class="field">
                    <span>"Compare with"</span>
                    <select
                        aria-label="Diff against"
                        data-testid="storyboard-branch-against"
                        on:change=move |event| against.set(event_target_value(&event))
                    >
                        <option value="base">"base"</option>
                        <option value="root">"root"</option>
                        <option value="sibling">"sibling"</option>
                    </select>
                </label>
                <label class="field">
                    <span>"Sibling branch (for a sibling diff)"</span>
                    <input
                        type="text"
                        class="mono"
                        aria-label="Sibling branch id"
                        data-testid="storyboard-branch-sibling"
                        prop:value=move || sibling.get()
                        on:input=move |event| sibling.set(event_target_value(&event))
                    />
                </label>
                <button class="btn" data-testid="storyboard-branch-diff" disabled=move || !ctx.has_action("storyboards.diff") on:click=move |event| run_diff.run(event)>
                    "Diff"
                </button>
            </div>
            {move || diff.get().map(|value| view! {
                <div data-testid="storyboard-branch-diff-result">
                    <p class="muted">{format!(
                        "against {} · clean {} · added {} · changed {} · removed {}",
                        text(&value, "against"),
                        value.get("clean").and_then(Value::as_bool).unwrap_or(false),
                        rows(value.get("added").unwrap_or(&Value::Null)).len(),
                        rows(value.get("changed").unwrap_or(&Value::Null)).len(),
                        rows(value.get("removed").unwrap_or(&Value::Null)).len(),
                    )}</p>
                    <ul>{["added", "changed", "removed"].into_iter().flat_map(|kind| {
                        rows(value.get(kind).unwrap_or(&Value::Null)).into_iter().map(move |entry| {
                            view! { <li class="mono">{format!("{kind}: shot {}", text(&entry, "shot_number"))}</li> }
                        }).collect::<Vec<_>>()
                    }).collect_view()}</ul>
                </div>
            })}
            <div class="toolbar">
                <label class="field">
                    <span>"Merge into board id"</span>
                    <input
                        type="text"
                        class="mono"
                        aria-label="Merge target"
                        data-testid="storyboard-branch-target"
                        prop:value=move || target.get()
                        on:input=move |event| target.set(event_target_value(&event))
                    />
                </label>
                <button class="btn" data-testid="storyboard-branch-merge" disabled=move || !ctx.has_action("storyboards.merge") on:click=move |event| run_merge.run(event)>
                    "Merge branch"
                </button>
            </div>
            {move || merged.get().map(|value| view! {
                <p class="notice" role="status" data-testid="storyboard-branch-merge-result">
                    {format!(
                        "{} · result {}",
                        value.get("merge").map(|merge| text(merge, "status")).unwrap_or_else(|| "merged".to_owned()),
                        text(&value, "target_storyboard_id"),
                    )}
                </p>
            })}
        </section>
    }
    .into_any()
}
