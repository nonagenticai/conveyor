//! Prompt recipes — the tenant authors the prompt sections its surfaces compile.
//!
//! A recipe version is immutable and its lifecycle is the gate: `create` always lands a
//! `draft`, `activate` retires the key's current active row and activates the target in one
//! transaction (a retired version can be reactivated), `retire` stops new runs pinning the
//! version without deleting its history, and `discard` deletes a draft and nothing else. The
//! screen offers those transitions on the selected version, compares versions with `diff`, and
//! shows the measured budget and cache behaviour reported by `prompt_budgets.report`; it never
//! edits a version in place, because the server has no such action.
//!
//! `discard` is destructive, so the screen routes it through the shared `EvidenceDialog` +
//! `approvals::run_destructive` path: the operator attaches typed evidence or records an audited
//! waiver, and the call waits on an approved gate for exactly `prompt/{key}/{version}`.
//!
//! Every mutation is audited by the ordinary `action_invocation` row, so the screen shows the
//! ordinary trail and adds none of its own. The version list follows the action's cursor to the
//! end, so the catalogue is complete rather than a single page.

use leptos::prelude::*;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, InvokeOptions};
use crate::approvals::run_destructive;
use crate::components::{Empty, ErrorPanel, Planned, StatusPill, age, fmt_pct, short_id};
use crate::evidence::{EvidenceDialog, GateEvidence};
use crate::models::{PromptBudgetRow, PromptBudgetsReport, PromptRecipe, PromptRecipeSummary};
use crate::screens::v2_data::read_all_rows;
use crate::state::AppCtx;

/// The section source kinds the action's schema accepts (`crates/actions/src/prompt/recipes.rs`).
const SOURCE_KINDS: [(&str, &str); 7] = [
    ("system", "System instructions (procedure)"),
    ("process", "Process (procedure)"),
    ("capability", "Capability (context)"),
    ("role", "Role (context)"),
    ("knowledge", "Knowledge selection (knowledge)"),
    ("memory", "Memory selection (context)"),
    ("project_card", "Project card (context)"),
];

/// The version statuses the list can be filtered by.
const STATUSES: [&str; 3] = ["draft", "active", "retired"];

/// `prompt_recipes.diff` — one section's state in a compared version.
#[derive(Clone, Debug, serde::Deserialize)]
struct PromptSectionSnapshotView {
    #[serde(default)]
    source_kind: String,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    template: String,
    #[serde(default)]
    selector: Value,
    #[serde(default)]
    budget_chars: Option<u32>,
}

/// One line of a template diff.
#[derive(Clone, Debug, serde::Deserialize)]
struct PromptLineDiffView {
    #[serde(default)]
    op: String,
    #[serde(default)]
    text: String,
}

/// `prompt_recipes.diff` — one matched section position.
#[derive(Clone, Debug, serde::Deserialize)]
struct PromptSectionDiffView {
    #[serde(default)]
    position: i32,
    #[serde(default)]
    status: String,
    #[serde(default)]
    changes: Vec<String>,
    #[serde(default)]
    before: Option<PromptSectionSnapshotView>,
    #[serde(default)]
    after: Option<PromptSectionSnapshotView>,
    #[serde(default)]
    template_diff: Vec<PromptLineDiffView>,
}

/// The `prompt_recipes.diff` answer.
#[derive(Clone, Debug, serde::Deserialize)]
struct PromptDiffView {
    #[serde(default)]
    key: String,
    #[serde(default)]
    from_version: i32,
    #[serde(default)]
    to_version: i32,
    #[serde(default)]
    title_before: String,
    #[serde(default)]
    title_after: String,
    #[serde(default)]
    budget_chars_before: Option<u32>,
    #[serde(default)]
    budget_chars_after: Option<u32>,
    #[serde(default)]
    changes: Vec<String>,
    #[serde(default)]
    sections: Vec<PromptSectionDiffView>,
}

fn parse<T: serde::de::DeserializeOwned>(value: Value, what: &str) -> Result<T, ApiError> {
    serde_json::from_value(value).map_err(|error| ApiError::Network(format!("{what}: {error}")))
}

fn yes_no(value: bool) -> String {
    if value {
        "yes".to_owned()
    } else {
        "no".to_owned()
    }
}

fn optional_budget(value: Option<u32>) -> String {
    value
        .map(|budget| budget.to_string())
        .unwrap_or_else(|| "—".to_owned())
}

/// The preparation policy line, using the server defaults when a member or the whole object is
/// absent (`{}` is the default `auto` policy: compact, laya and two compactions).
fn preparation_text(prepare: &Value) -> String {
    let mode = prepare
        .get("mode")
        .and_then(Value::as_str)
        .unwrap_or("auto");
    let compact = prepare
        .get("compact")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let laya = prepare.get("laya").and_then(Value::as_bool).unwrap_or(true);
    let max_compactions = prepare
        .get("max_compactions")
        .and_then(Value::as_u64)
        .unwrap_or(2);
    format!(
        "Preparation: mode {mode} · compact {} · laya {} · max compactions {max_compactions}",
        yes_no(compact),
        yes_no(laya)
    )
}

fn template_text(template: &str) -> String {
    if template.is_empty() {
        "—".to_owned()
    } else {
        template.to_owned()
    }
}

/// The same line rule as the server's `prompt_diff::lines_of`: a single trailing newline
/// terminates the last line rather than starting an empty one, so `"a\\n"` and `"a"` compare
/// equal (and a CRLF template stays different from an LF one). Keeps the field rows beside the
/// template diff in step with `section.changes` and `template_diff`.
fn template_lines_equal(before: &str, after: &str) -> bool {
    fn lines(text: &str) -> Vec<&str> {
        if text.is_empty() {
            Vec::new()
        } else {
            text.strip_suffix('\n')
                .unwrap_or(text)
                .split('\n')
                .collect()
        }
    }
    lines(before) == lines(after)
}

fn selector_text(selector: &Value) -> String {
    if selector.is_null() || selector.as_object().is_some_and(|object| object.is_empty()) {
        "—".to_owned()
    } else {
        selector.to_string()
    }
}

/// The before/after values of a compared section that differ, so a non-template change is
/// visible beside the template line diff.
fn snapshot_field_changes(
    before: Option<&PromptSectionSnapshotView>,
    after: Option<&PromptSectionSnapshotView>,
) -> Vec<(&'static str, String, String)> {
    let mut changes = Vec::new();
    match (before, after) {
        (None, None) => {}
        (Some(before), None) => {
            changes.push(("source_kind", before.source_kind.clone(), "—".to_owned()));
            changes.push(("required", yes_no(before.required), "—".to_owned()));
            changes.push(("selector", selector_text(&before.selector), "—".to_owned()));
            changes.push((
                "budget_chars",
                optional_budget(before.budget_chars),
                "—".to_owned(),
            ));
            changes.push(("template", template_text(&before.template), "—".to_owned()));
        }
        (None, Some(after)) => {
            changes.push(("source_kind", "—".to_owned(), after.source_kind.clone()));
            changes.push(("required", "—".to_owned(), yes_no(after.required)));
            changes.push(("selector", "—".to_owned(), selector_text(&after.selector)));
            changes.push((
                "budget_chars",
                "—".to_owned(),
                optional_budget(after.budget_chars),
            ));
            changes.push(("template", "—".to_owned(), template_text(&after.template)));
        }
        (Some(before), Some(after)) => {
            if before.source_kind != after.source_kind {
                changes.push((
                    "source_kind",
                    before.source_kind.clone(),
                    after.source_kind.clone(),
                ));
            }
            if before.required != after.required {
                changes.push(("required", yes_no(before.required), yes_no(after.required)));
            }
            if before.selector != after.selector {
                changes.push((
                    "selector",
                    selector_text(&before.selector),
                    selector_text(&after.selector),
                ));
            }
            if before.budget_chars != after.budget_chars {
                changes.push((
                    "budget_chars",
                    optional_budget(before.budget_chars),
                    optional_budget(after.budget_chars),
                ));
            }
            if !template_lines_equal(&before.template, &after.template) {
                changes.push((
                    "template",
                    template_text(&before.template),
                    template_text(&after.template),
                ));
            }
        }
    }
    changes
}

fn option_count(value: Option<i64>) -> String {
    value
        .map(|count| count.to_string())
        .unwrap_or_else(|| "—".to_owned())
}

/// The retired row's lineage: why it was retired and which row replaced it, when recorded.
fn lineage_text(deprecation_note: Option<&str>, superseded_by: Option<&str>) -> String {
    let mut parts = Vec::new();
    if let Some(note) = deprecation_note
        .map(str::trim)
        .filter(|note| !note.is_empty())
    {
        parts.push(format!("Deprecation note: {note}"));
    }
    if let Some(successor) = superseded_by.filter(|value| !value.is_empty()) {
        parts.push(format!("Superseded by {successor}"));
    }
    parts.join(" · ")
}

#[derive(Clone, Debug)]
struct RecipeData {
    rows: Vec<PromptRecipeSummary>,
    detail: Option<PromptRecipe>,
}

fn load(
    ctx: AppCtx,
    selected: RwSignal<Option<(String, i32)>>,
) -> LocalResource<Result<RecipeData, ApiError>> {
    LocalResource::new(move || async move {
        // Every reactive input is read before the first await.
        let _tenant = ctx.tenant.get();
        let chosen = selected.get();
        let client = ctx.client();

        let rows: Vec<PromptRecipeSummary> =
            read_all_rows(&client, "prompt_recipes.list", json!({"limit": 200}))
                .await?
                .into_iter()
                .map(|row| parse::<PromptRecipeSummary>(row, "prompt recipe"))
                .collect::<Result<Vec<_>, _>>()?;
        // The first row drives the detail until the operator picks another; a freshly created
        // draft is worth showing, but not worth hiding the catalogue behind.
        let target = chosen.or_else(|| rows.first().map(|row| (row.key.clone(), row.version)));
        let detail = match target {
            Some((key, version)) => Some(parse::<PromptRecipe>(
                client
                    .invoke(
                        "prompt_recipes.get",
                        json!({"key": key, "version": version}),
                        InvokeOptions::default(),
                    )
                    .await?
                    .output,
                "prompt recipe",
            )?),
            None => None,
        };
        Ok(RecipeData { rows, detail })
    })
}

#[component]
pub fn RecipesScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let selected = RwSignal::new(Option::<(String, i32)>::None);
    let data = load(ctx, selected);
    let retry = Callback::new(move |_| data.refetch());
    // The notice lives above the resource: a mutation sets it and then refetches, and a refetch
    // rebuilds the body, so a notice owned by the body would vanish before the operator reads it.
    let notice = RwSignal::new(Option::<String>::None);

    view! {
        <section class="screen measure">
            {move || {
                if !ctx.has_action("prompt_recipes.list") {
                    return view! {
                        <Planned
                            title="Prompt recipes are planned".to_owned()
                            detail="prompt_recipes.list is not in this role's manifest. The screen appears when the action lands, not before.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <header class="screen-head">
                        <div>
                            <h1>"Prompt recipes"</h1>
                            <p class="muted">{move || subtitle(&data)}</p>
                        </div>
                        <div class="filterbar">
                            <button class="btn" on:click=move |_| data.refetch()>"Refresh"</button>
                        </div>
                    </header>
                    {move || match data.get() {
                        None => view! { <p class="muted">"Reading the recipes…"</p> }.into_any(),
                        Some(Err(error)) => view! {
                            <ErrorPanel error=error on_retry=retry/>
                        }.into_any(),
                        Some(Ok(body)) => view! {
                            <RecipeBody data=body selected=selected refresh=retry notice=notice/>
                        }.into_any(),
                    }}
                }
                .into_any()
            }}
        </section>
    }
}

fn subtitle(data: &LocalResource<Result<RecipeData, ApiError>>) -> String {
    let Some(Ok(body)) = data.get() else {
        return "the sections a prompt compiles".to_owned();
    };
    match &body.detail {
        Some(detail) => format!(
            "{} v{} · {} · {} sections",
            detail.key,
            detail.version,
            detail.status,
            detail.sections.len()
        ),
        None => "No recipe yet — create the first version.".to_owned(),
    }
}

#[component]
fn RecipeBody(
    data: RecipeData,
    selected: RwSignal<Option<(String, i32)>>,
    refresh: Callback<()>,
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let rows = data.rows.clone();
    let shown = data
        .detail
        .as_ref()
        .map(|detail| (detail.key.clone(), detail.version));
    let detail_versions: Vec<i32> = data
        .detail
        .as_ref()
        .map(|detail| {
            let mut versions: Vec<i32> = rows
                .iter()
                .filter(|row| row.key == detail.key)
                .map(|row| row.version)
                .collect();
            versions.sort_unstable();
            versions
        })
        .unwrap_or_default();

    let detail = data.detail.clone();
    let shown_for_view = shown.clone();

    view! {
        {move || notice.get().map(|message| view! {
            <div class="callout warn" role="status"><p>{message}</p></div>
        })}
        <div class="split">
            <div>
                {move || {
                    // A selection change (create or a row pick) refetches the list and detail;
                    // until the new detail lands the previous one is still rendered, and its
                    // Activate/Retire buttons would mutate the previous recipe, not the one
                    // the operator just selected.
                    if selected
                        .get()
                        .is_some_and(|pick| Some(pick) != shown_for_view)
                    {
                        return view! { <p class="muted">"Reading the recipe…"</p> }.into_any();
                    }
                    match detail.clone() {
                        None => view! {
                            <div class="panel" role="status">
                                <h2>"No recipe yet"</h2>
                                <p class="muted">
                                    "A recipe holds the sections one prompt compiles: system text, and the knowledge or memory selections it may draw on. Create a draft, then activate it."
                                </p>
                            </div>
                        }.into_any(),
                        Some(detail) => view! {
                            <RecipeDetail detail=detail versions=detail_versions.clone() refresh=refresh notice=notice selected=selected/>
                        }.into_any(),
                    }
                }}
            </div>
            <div>
                <CreateForm refresh=refresh selected=selected notice=notice/>
                <section class="panel" style="margin-top:12px">
                    <div class="ph">
                        <span>"Versions"</span>
                        <span class="muted">{format!("{}", rows.len())}</span>
                    </div>
                    {if rows.is_empty() {
                        view! { <Empty message="No recipe has been created in this tenant yet.".to_owned()/> }.into_any()
                    } else {
                        view! {
                            <table class="wtbl">
                                <thead><tr>
                                    <th>"Recipe"</th><th class="n">"Ver"</th><th>"Title"</th>
                                    <th>"Status"</th><th>"Updated"</th>
                                </tr></thead>
                                <tbody>
                                    {rows.iter().map(|row| {
                                        let key = row.key.clone();
                                        let version = row.version;
                                        let title = row.title.clone();
                                        let lineage = lineage_text(
                                            row.deprecation_note.as_deref(),
                                            row.superseded_by.as_deref(),
                                        );
                                        let pick = (key.clone(), version);
                                        let is_shown = shown == Some(pick.clone());
                                        view! {
                                            <tr
                                                class={if is_shown { "sel" } else { "" }}
                                                style="cursor:pointer"
                                                on:click=move |_| {
                                                    // Re-selecting the version already shown would
                                                    // refetch and rebuild the detail (and clear
                                                    // any open compare), so it is a no-op.
                                                    if !is_shown {
                                                        selected.set(Some(pick.clone()));
                                                    }
                                                }
                                            >
                                                <td class="mono">{key.clone()}</td>
                                                <td class="n">{version}</td>
                                                <td>
                                                    {title}
                                                    {(!lineage.is_empty()).then(move || view! {
                                                        <span class="muted" style="display:block;font-size:10.5px">{lineage}</span>
                                                    })}
                                                </td>
                                                <td><StatusPill status=row.status.clone()/></td>
                                                <td>{age(row.updated_at)}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }}
                </section>
                <p class="hint adv blk" style="margin-top:12px">
                    "prompt_recipes.create · prompt_recipes.update · prompt_recipes.get · prompt_recipes.list · prompt_recipes.activate · prompt_recipes.retire · prompt_recipes.discard · prompt_recipes.diff · prompt_budgets.report"
                </p>
            </div>
        </div>
    }
}

#[component]
fn RecipeDetail(
    detail: PromptRecipe,
    versions: Vec<i32>,
    refresh: Callback<()>,
    notice: RwSignal<Option<String>>,
    selected: RwSignal<Option<(String, i32)>>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let key = detail.key.clone();
    let version = detail.version;
    let status = detail.status.clone();
    // A draft may be activated or discarded; a retired version may be reactivated.
    let can_activate = status != "active";
    let can_retire = status != "retired";
    let can_discard = status == "draft";
    let has_budget_report = ctx.has_action("prompt_budgets.report");
    let lineage = lineage_text(
        detail.deprecation_note.as_deref(),
        detail.superseded_by.as_deref(),
    );
    let preparation = preparation_text(&detail.prepare);
    let activate_key = key.clone();
    let retire_key = key.clone();
    let discard_key = key.clone();
    let compare_key = key.clone();
    let clone_key = key.clone();
    let can_update = ctx.has_action("prompt_recipes.update");
    let pending_discard = RwSignal::new(false);
    let discarding = RwSignal::new(false);
    let other_versions: Vec<i32> = versions
        .into_iter()
        .filter(|other| *other != version)
        .collect();
    let fallback_other = other_versions.first().copied();
    let compare_version = RwSignal::new(String::new());
    let diff = RwSignal::new(Option::<Result<PromptDiffView, ApiError>>::None);
    let comparing = RwSignal::new(false);
    let deprecation_note = RwSignal::new(String::new());
    let eval_run_id = RwSignal::new(String::new());
    let signoff_id = RwSignal::new(String::new());

    let activate = move |_| {
        let ctx = ctx;
        let key = activate_key.clone();
        let refresh = refresh;
        let notice = notice;
        let deprecation_note = deprecation_note;
        let note = deprecation_note.get_untracked().trim().to_owned();
        let eval_run = eval_run_id.get_untracked().trim().to_owned();
        let signoff = signoff_id.get_untracked().trim().to_owned();
        leptos::task::spawn_local(async move {
            let mut input = json!({"key": key.clone(), "version": version});
            if !note.is_empty() {
                input["deprecation_note"] = json!(note.clone());
            }
            if !eval_run.is_empty() {
                input["eval_run_id"] = json!(eval_run.clone());
            }
            if !signoff.is_empty() {
                input["signoff_id"] = json!(signoff.clone());
            }
            match ctx
                .invoke("prompt_recipes.activate", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    notice.set(Some(format!("v{version} activated.")));
                    refresh.run(());
                }
                Err(ApiError::Invalid { detail, errors })
                    if detail.contains("prompt-audit findings") =>
                {
                    let mut message = detail.clone();
                    for error in &errors {
                        message.push_str(&format!(
                            "\n{} [{}]: {}",
                            error.field, error.code, error.detail
                        ));
                    }
                    let confirmed = web_sys::window()
                        .and_then(|window| {
                            window
                                .confirm_with_message(&format!(
                                    "{message}\n\nActivate anyway and record the acknowledgement?"
                                ))
                                .ok()
                        })
                        .unwrap_or(false);
                    if !confirmed {
                        notice.set(Some(format!("Activation refused: {message}")));
                        return;
                    }
                    let mut input = json!({
                        "key": key,
                        "version": version,
                        "acknowledge_findings": true,
                    });
                    if !note.is_empty() {
                        input["deprecation_note"] = json!(note);
                    }
                    if !eval_run.is_empty() {
                        input["eval_run_id"] = json!(eval_run);
                    }
                    if !signoff.is_empty() {
                        input["signoff_id"] = json!(signoff);
                    }
                    match ctx
                        .invoke("prompt_recipes.activate", input, InvokeOptions::default())
                        .await
                    {
                        Ok(_) => {
                            notice.set(Some(format!(
                                "v{version} activated (findings acknowledged)."
                            )));
                            refresh.run(());
                        }
                        Err(error) => notice.set(Some(error.to_string())),
                    }
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };
    let retire = move |_| {
        let ctx = ctx;
        let key = retire_key.clone();
        let refresh = refresh;
        let notice = notice;
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "prompt_recipes.retire",
                    json!({"key": key, "version": version}),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => {
                    notice.set(Some(format!("v{version} retired; history is kept.")));
                    refresh.run(());
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };
    let clone_draft = move |_| {
        let ctx = ctx;
        let key = clone_key.clone();
        let refresh = refresh;
        let notice = notice;
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "prompt_recipes.update",
                    json!({"key": key.clone(), "from_version": version}),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => match serde_json::from_value::<PromptRecipe>(invocation.output) {
                    Ok(created) => {
                        notice.set(Some(format!(
                            "Draft v{} created from v{version}.",
                            created.version
                        )));
                        refresh.run(());
                    }
                    Err(error) => {
                        notice.set(Some(format!("draft created, but unreadable: {error}")))
                    }
                },
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    };
    let compare = move |_| {
        let ctx = ctx;
        let key = compare_key.clone();
        let current = version;
        let other = compare_version
            .get_untracked()
            .parse::<i32>()
            .ok()
            .or(fallback_other);
        let Some(other) = other else {
            return;
        };
        let (from, to) = if other <= current {
            (other, current)
        } else {
            (current, other)
        };
        comparing.set(true);
        leptos::task::spawn_local(async move {
            let outcome = ctx
                .invoke(
                    "prompt_recipes.diff",
                    json!({"key": key, "from_version": from, "to_version": to}),
                    InvokeOptions::default(),
                )
                .await
                .and_then(|invocation| {
                    serde_json::from_value::<PromptDiffView>(invocation.output)
                        .map_err(|error| ApiError::Network(format!("diff: {error}")))
                });
            diff.set(Some(outcome));
            comparing.set(false);
        });
    };
    let has_compare = !other_versions.is_empty();
    let compare_options = other_versions;

    view! {
        <section class="panel">
            <div class="ph">
                <span class="mono">{format!("{key} v{version}")}</span>
                <span class="filterbar">
                    <StatusPill status=status.clone()/>
                    {has_compare.then(move || view! {
                        <select
                            aria-label="Compare with version"
                            on:change=move |event| {
                                if let Some(select) = event.target().and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok()) {
                                    compare_version.set(select.value());
                                }
                            }
                        >
                            {compare_options.iter().map(|other| {
                                let value = other.to_string();
                                let selected_value = value.clone();
                                view! {
                                    <option value=value selected=move || compare_version.get() == selected_value>
                                        {format!("v{other}")}
                                    </option>
                                }
                            }).collect_view()}
                        </select>
                        <button class="btn small" on:click=compare disabled=move || comparing.get()>
                            "Compare with…"
                        </button>
                    })}
                    {can_update.then(|| view! {
                        <button class="btn small" on:click=clone_draft>
                            {format!("New draft from v{version}")}
                        </button>
                    })}
                    {can_activate.then(|| view! {
                        <input
                            type="text"
                            aria-label="Deprecation note"
                            placeholder="Why this replaces the active version (optional)"
                            prop:value=move || deprecation_note.get()
                            on:input=move |event| deprecation_note.set(event_target_value(&event))
                        />
                        <input
                            type="text"
                            aria-label="Eval run id (optional)"
                            placeholder="Eval run UUID (optional)"
                            prop:value=move || eval_run_id.get()
                            on:input=move |event| eval_run_id.set(event_target_value(&event))
                        />
                        <input
                            type="text"
                            aria-label="Eval sign-off id (optional)"
                            placeholder="Eval sign-off UUID (optional)"
                            prop:value=move || signoff_id.get()
                            on:input=move |event| signoff_id.set(event_target_value(&event))
                        />
                        <button class="btn small pri" on:click=activate>"Activate"</button>
                    })}
                    {can_retire.then(|| view! {
                        <button class="btn small" on:click=retire>"Retire"</button>
                    })}
                    {can_discard.then(|| view! {
                        <button
                            class="btn small danger"
                            on:click=move |_| pending_discard.set(true)
                            disabled=move || discarding.get()
                        >"Discard draft"</button>
                    })}
                </span>
            </div>
            <p class="muted" style="font-size:11.5px">
                {format!(
                    "{} · {} section(s){}{}",
                    detail.title,
                    detail.sections.len(),
                    detail.budget_chars.map(|budget| format!(" · {budget} character ceiling")).unwrap_or_default(),
                    if status == "active" {
                        " · new runs pin this version".to_owned()
                    } else {
                        String::new()
                    },
                )}
            </p>
            <p class="muted" style="font-size:11.5px">{preparation}</p>
            {(!lineage.is_empty()).then(move || view! {
                <p class="muted" style="font-size:11.5px">{lineage}</p>
            })}
            {move || diff.get().map(|outcome| match outcome {
                Err(error) => view! {
                    <div class="callout bad" role="status"><p>{error.to_string()}</p></div>
                }.into_any(),
                Ok(diff) => view! {
                    <div class="panel" style="margin-top:8px">
                        <div class="ph">
                            <span>{format!("{} v{} → v{}", diff.key, diff.from_version, diff.to_version)}</span>
                            <span class="muted">
                                {if diff.changes.is_empty() {
                                    "no recipe-level change".to_owned()
                                } else {
                                    format!("changed: {}", diff.changes.join(", "))
                                }}
                            </span>
                        </div>
                        {(!diff.changes.is_empty()).then(|| view! {
                            <p class="muted" style="font-size:11px">
                                {format!(
                                    "title: {:?} → {:?} · budget: {:?} → {:?}",
                                    diff.title_before,
                                    diff.title_after,
                                    diff.budget_chars_before,
                                    diff.budget_chars_after,
                                )}
                            </p>
                        })}
                        {diff.sections.iter().map(|section| {
                            let tone = match section.status.as_str() {
                                "added" => "add",
                                "removed" => "del",
                                _ => "",
                            };
                            let label = match section.status.as_str() {
                                "added" => "added",
                                "removed" => "removed",
                                "changed" => "changed",
                                _ => "unchanged",
                            };
                            let field_changes =
                                snapshot_field_changes(section.before.as_ref(), section.after.as_ref());
                            view! {
                                <div class=tone style="margin-top:6px">
                                    <div class="fh">
                                        <span class="pill">{format!("#{}", section.position)}</span>
                                        <span class="pill">{label.to_owned()}</span>
                                        <span class="muted">
                                            {if section.changes.is_empty() {
                                                String::new()
                                            } else {
                                                format!("changed: {}", section.changes.join(", "))
                                            }}
                                        </span>
                                    </div>
                                    {(!field_changes.is_empty()).then(move || view! {
                                        <div style="margin-top:4px">
                                            {field_changes.into_iter().map(|(field, before, after)| view! {
                                                <div class="muted" style="white-space:pre-wrap;font-size:11px;font-family:monospace">
                                                    {format!("{field}: {before} → {after}")}
                                                </div>
                                            }).collect_view()}
                                        </div>
                                    })}
                                    {section.template_diff.iter().map(|line| {
                                        let (prefix, class) = match line.op.as_str() {
                                            "removed" => ("- ", "del"),
                                            "added" => ("+ ", "add"),
                                            _ => ("  ", ""),
                                        };
                                        view! {
                                            <div class=class style="white-space:pre-wrap;font-family:monospace">
                                                {format!("{prefix}{}", line.text)}
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }
                        }).collect_view()}
                    </div>
                }.into_any(),
            })}
            <table class="wtbl" style="margin-top:8px">
                <thead><tr><th class="n">"#"</th><th>"Source"</th><th>"Required"</th><th>"Content"</th></tr></thead>
                <tbody>
                    {detail.sections.iter().map(|section| {
                        let content = if section.source_kind == "system" {
                            if section.template.is_empty() {
                                "—".to_owned()
                            } else {
                                section.template.clone()
                            }
                        } else if section.selector.is_null()
                            || section.selector.as_object().is_some_and(|object| object.is_empty())
                        {
                            "—".to_owned()
                        } else {
                            serde_json::to_string_pretty(&section.selector)
                                .unwrap_or_else(|_| section.selector.to_string())
                        };
                        view! {
                            <tr>
                                <td class="n">{section.position}</td>
                                <td class="mono">{section.source_kind.clone()}</td>
                                <td>{if section.required { "yes" } else { "no" }}</td>
                                <td class="mono" style="white-space:pre-wrap">{content}</td>
                            </tr>
                        }
                    }).collect_view()}
                </tbody>
            </table>
            <p class="muted" style="font-size:10.5px;margin-top:6px">
                {format!("version {}", short_id(Some(&format!("{key}:{version}"))))}
            </p>
            <p class="hint adv blk" style="margin-top:8px">
                "prompt_recipes.create · prompt_recipes.update · prompt_recipes.get · prompt_recipes.list · prompt_recipes.activate · prompt_recipes.retire · prompt_recipes.discard · prompt_recipes.diff · prompt_budgets.report"
            </p>
        </section>
        {move || pending_discard.get().then(|| {
            let ctx_now = ctx;
            let dialog_key = discard_key.clone();
            view! {
                <EvidenceDialog
                    title="Discard the draft".to_owned()
                    action="prompt_recipes.discard".to_owned()
                    on_confirm=Callback::new(move |evidence: GateEvidence| {
                        let ctx = ctx_now;
                        let key = dialog_key.clone();
                        pending_discard.set(false);
                        discarding.set(true);
                        run_destructive(
                            ctx,
                            "prompt_recipes.discard",
                            json!({"key": key.clone(), "version": version}),
                            evidence,
                            InvokeOptions::default(),
                            move |outcome| {
                                if outcome.is_done() {
                                    if selected.get_untracked() == Some((key, version)) {
                                        selected.set(None);
                                    }
                                    notice.set(Some(format!("v{version} discarded.")));
                                    refresh.run(());
                                }
                            },
                            move || discarding.set(false),
                        );
                    })
                    on_cancel=Callback::new(move |_: ()| pending_discard.set(false))
                />
            }
        })}
        {has_budget_report.then(|| view! {
            <MeasuredBudgetPanel recipe_key=key.clone() version=version/>
        })}
    }
}

/// The measured prompt budget and cache record for one recipe version, when the action is in
/// the role's manifest. An empty report is said plainly rather than drawn as zeros.
#[component]
fn MeasuredBudgetPanel(recipe_key: String, version: i32) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let prompt_ref = format!("{recipe_key}@{version}");
    let report = LocalResource::new(move || {
        let ctx = ctx;
        let _tenant = ctx.tenant.get();
        let prompt_ref = prompt_ref.clone();
        async move {
            let client = ctx.client();
            let output = client
                .invoke(
                    "prompt_budgets.report",
                    json!({"prompt_ref": prompt_ref}),
                    InvokeOptions::default(),
                )
                .await?
                .output;
            parse::<PromptBudgetsReport>(output, "prompt budgets")
        }
    });

    view! {
        <section class="panel" style="margin-top:12px">
            <div class="ph">
                <span>"Measured budget"</span>
                <span class="muted">{format!("{recipe_key}@{version}")}</span>
            </div>
            {move || match report.get() {
                None => view! { <p class="muted">"Reading the measured budget…"</p> }.into_any(),
                Some(Err(error)) => view! {
                    <div class="callout bad" role="status"><p>{error.to_string()}</p></div>
                }.into_any(),
                Some(Ok(report)) if report.rows.is_empty() => view! {
                    <p class="muted">"No compiled calls recorded for this version yet."</p>
                }.into_any(),
                Some(Ok(report)) => view! {
                    <table class="wtbl">
                        <thead><tr>
                            <th>"Identity"</th>
                            <th class="n">"Ceiling"</th>
                            <th class="n">"Rendered"</th>
                            <th class="n">"First-turn tokens"</th>
                            <th class="n">"Turns"</th>
                            <th class="n">"Cache ratio"</th>
                            <th class="n">"Calls"</th>
                            <th>"Miscalibrated sections"</th>
                        </tr></thead>
                        <tbody>
                            {report.rows.into_iter().map(budget_row_view).collect_view()}
                        </tbody>
                    </table>
                }.into_any(),
            }}
        </section>
    }
}

fn budget_row_view(row: PromptBudgetRow) -> impl IntoView {
    let miscalibrated = if row.miscalibrated_sections.is_empty() {
        "calibrated".to_owned()
    } else {
        row.miscalibrated_sections
            .iter()
            .map(|section| {
                format!(
                    "{}: {} rendered > {} budget",
                    section.source_kind, section.rendered_chars, section.budget_chars
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    };
    let identity = format!(
        "{} · v{} · {}",
        row.prompt_ref,
        row.prompt_version,
        short_id(Some(&row.prompt_sha256))
    );
    view! {
        <tr>
            <td class="mono">{identity}</td>
            <td class="n">{option_count(row.budget_ceiling_chars)}</td>
            <td class="n">{option_count(row.rendered_chars)}</td>
            <td class="n">{option_count(row.first_turn_prompt_tokens)}</td>
            <td class="n">{row.turn_count}</td>
            <td class="n">{fmt_pct(row.cache_ratio)}</td>
            <td class="n">{row.calls}</td>
            <td class="mono">{miscalibrated}</td>
        </tr>
    }
}

#[derive(Clone, Debug, PartialEq)]
struct SectionDraft {
    source_kind: String,
    required: bool,
    template: String,
    selector: String,
    budget: String,
}

impl Default for SectionDraft {
    fn default() -> Self {
        Self {
            source_kind: "system".to_owned(),
            required: true,
            template: String::new(),
            selector: String::new(),
            budget: String::new(),
        }
    }
}

#[component]
fn CreateForm(
    refresh: Callback<()>,
    selected: RwSignal<Option<(String, i32)>>,
    notice: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let key = RwSignal::new(String::new());
    let title = RwSignal::new(String::new());
    let budget = RwSignal::new(String::new());
    let sections = RwSignal::new(vec![SectionDraft::default()]);
    let busy = RwSignal::new(false);
    let open = RwSignal::new(false);

    let on_submit = move |event: web_sys::SubmitEvent| {
        event.prevent_default();
        let key_value = key.get_untracked().trim().to_owned();
        let title_value = title.get_untracked().trim().to_owned();
        if key_value.is_empty() {
            notice.set(Some(
                "A recipe needs a key (lower-case letters, digits, underscores).".into(),
            ));
            return;
        }
        if title_value.is_empty() {
            notice.set(Some("A recipe needs a human title.".into()));
            return;
        }
        let drafts = sections.get_untracked();
        if drafts.is_empty() {
            notice.set(Some("A recipe needs at least one section.".into()));
            return;
        }
        let mut out = Vec::with_capacity(drafts.len());
        for (index, draft) in drafts.iter().enumerate() {
            if draft.source_kind == "system" && draft.template.trim().is_empty() {
                notice.set(Some(format!(
                    "Section {} is system text with no text.",
                    index + 1
                )));
                return;
            }
            let mut section = json!({
                "position": index as i64 + 1,
                "source_kind": draft.source_kind,
                "required": draft.required,
            });
            if draft.source_kind == "system" {
                section["template"] = json!(draft.template);
            }
            if draft.source_kind == "knowledge" || draft.source_kind == "memory" {
                match serde_json::from_str::<Value>(draft.selector.trim()) {
                    Ok(selector) => section["selector"] = selector,
                    Err(error) => {
                        notice.set(Some(format!(
                            "Section {} selector is not JSON: {error}",
                            index + 1
                        )));
                        return;
                    }
                }
            }
            let budget_raw = draft.budget.trim();
            if !budget_raw.is_empty() {
                match budget_raw.parse::<u32>() {
                    Ok(value) if value > 0 => section["budget_chars"] = json!(value),
                    _ => {
                        notice.set(Some(format!(
                            "Section {} ceiling must be a positive whole number.",
                            index + 1
                        )));
                        return;
                    }
                }
            }
            out.push(section);
        }
        let mut input = json!({"key": key_value, "title": title_value, "sections": out});
        let budget_raw = budget.get_untracked().trim().to_owned();
        if !budget_raw.is_empty() {
            match budget_raw.parse::<u32>() {
                Ok(value) if value > 0 => input["budget_chars"] = json!(value),
                _ => {
                    notice.set(Some(
                        "The character ceiling must be a positive whole number.".into(),
                    ));
                    return;
                }
            }
        }
        let ctx = ctx;
        busy.set(true);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke("prompt_recipes.create", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => match serde_json::from_value::<PromptRecipe>(invocation.output) {
                    Ok(created) => {
                        selected.set(Some((created.key.clone(), created.version)));
                        notice.set(Some(format!(
                            "{} v{} created as a draft.",
                            created.key, created.version
                        )));
                        refresh.run(());
                    }
                    Err(error) => notice.set(Some(format!("created, but unreadable: {error}"))),
                },
                Err(error) => notice.set(Some(error.to_string())),
            }
            busy.set(false);
        });
    };

    view! {
        <section class="panel">
            <div class="ph">
                <span>"New recipe"</span>
                <button class="btn small pri" on:click=move |_| open.update(|value| *value = !*value)>
                    {move || if open.get() { "Close" } else { "Create" }}
                </button>
            </div>
            {move || open.get().then(|| view! {
                <form on:submit=on_submit>
                    <label class="filter">
                        <span>"Key"</span>
                        <input
                            type="text"
                            aria-label="Recipe key"
                            placeholder="e.g. copilot_support"
                            prop:value=move || key.get()
                            on:input=move |event| key.set(event_target_value(&event))
                        />
                    </label>
                    <label class="filter" style="margin-top:6px">
                        <span>"Title"</span>
                        <input
                            type="text"
                            aria-label="Recipe title"
                            placeholder="Human-readable name"
                            prop:value=move || title.get()
                            on:input=move |event| title.set(event_target_value(&event))
                        />
                    </label>
                    <label class="filter" style="margin-top:6px">
                        <span>"Whole-prompt ceiling"</span>
                        <input
                            type="number"
                            min="1"
                            aria-label="Recipe character ceiling"
                            placeholder="optional"
                            prop:value=move || budget.get()
                            on:input=move |event| budget.set(event_target_value(&event))
                        />
                    </label>
                    <div style="margin-top:8px">
                        <div class="ph">
                            <span>"Sections"</span>
                            <button
                                class="btn small"
                                type="button"
                                on:click=move |_| sections.update(|rows| rows.push(SectionDraft::default()))
                            >"Add section"</button>
                        </div>
                        {move || sections.get().into_iter().enumerate().map(|(index, draft)| {
                            let kind = draft.source_kind.clone();
                            let needs_selector = kind == "knowledge" || kind == "memory";
                            let is_system = kind == "system";
                            view! {
                                <div class="panel" style="margin-top:6px">
                                    <div class="ph">
                                        <span>{format!("Section {}", index + 1)}</span>
                                        {(sections.get().len() > 1).then(|| view! {
                                            <button
                                                class="btn small danger"
                                                type="button"
                                                on:click=move |_| sections.update(|rows| { if rows.len() > 1 { rows.remove(index); } })
                                            >"Remove"</button>
                                        })}
                                    </div>
                                    <label class="filter" style="margin-top:4px">
                                        <span>"Source"</span>
                                        <select
                                            aria-label="Section source kind"
                                            on:change=move |event| {
                                                let value = event_target_value(&event);
                                                sections.update(|rows| { if let Some(row) = rows.get_mut(index) { row.source_kind = value; } });
                                            }
                                        >
                                            {SOURCE_KINDS.iter().map(|(value, label)| {
                                                let value = *value;
                                                let selected_kind = kind.clone();
                                                view! {
                                                    <option value=value selected=move || selected_kind == value>{*label}</option>
                                                }
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <label class="filter" style="margin-top:4px">
                                        <input
                                            type="checkbox"
                                            prop:checked=move || draft.required
                                            on:change=move |event| {
                                                let required = event.target()
                                                    .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                                                    .map(|input| input.checked())
                                                    .unwrap_or(false);
                                                sections.update(|rows| { if let Some(row) = rows.get_mut(index) { row.required = required; } });
                                            }
                                        />
                                        <span>"Required (a compile with no source refuses by name)"</span>
                                    </label>
                                    {is_system.then(|| view! {
                                        <label class="filter" style="margin-top:4px">
                                            <span>"System text"</span>
                                            <textarea
                                                rows="3"
                                                aria-label="Section system text"
                                                prop:value=move || draft.template.clone()
                                                on:input=move |event| {
                                                    let value = event_target_value(&event);
                                                    sections.update(|rows| { if let Some(row) = rows.get_mut(index) { row.template = value; } });
                                                }
                                            ></textarea>
                                        </label>
                                    })}
                                    {needs_selector.then(|| view! {
                                        <label class="filter" style="margin-top:4px">
                                            <span>"Selector (JSON)"</span>
                                            <input
                                                type="text"
                                                aria-label="Section selector"
                                                placeholder=r#"{"kinds":["doc"],"limit":4}"#
                                                prop:value=move || draft.selector.clone()
                                                on:input=move |event| {
                                                    let value = event_target_value(&event);
                                                    sections.update(|rows| { if let Some(row) = rows.get_mut(index) { row.selector = value; } });
                                                }
                                            />
                                        </label>
                                    })}
                                    <label class="filter" style="margin-top:4px">
                                        <span>"Section ceiling"</span>
                                        <input
                                            type="number"
                                            min="1"
                                            aria-label="Section character ceiling"
                                            placeholder="optional"
                                            prop:value=move || draft.budget.clone()
                                            on:input=move |event| {
                                                let value = event_target_value(&event);
                                                sections.update(|rows| { if let Some(row) = rows.get_mut(index) { row.budget = value; } });
                                            }
                                        />
                                    </label>
                                </div>
                            }
                        }).collect_view()}
                    </div>
                    <div style="display:flex;gap:6px;margin-top:8px;align-items:center">
                        <button class="btn pri small" type="submit" disabled=move || busy.get()>
                            {move || if busy.get() { "Creating…" } else { "Create draft" }}
                        </button>
                        <span class="muted" style="font-size:10.5px">
                            "A version is immutable; activating it is a separate, audited step."
                        </span>
                    </div>
                </form>
            })}
        </section>
    }
}
