//! History — revisions, named versions, undo/redo and restore (§4.7).
//!
//! The history is the document's revision rows; undo and redo copy an old post-image into a new
//! revision (`studio.timeline_revert`), and a named version is restored the same way
//! (`studio.timeline_restore`). History is forward-only; this panel never rewrites a row.

use leptos::prelude::*;
use serde_json::Value;

use super::ctx::EditorCtx;

#[component]
pub fn History() -> impl IntoView {
    let ctx = expect_context::<EditorCtx>();
    let name = RwSignal::new(String::new());
    let restore_name = RwSignal::new(String::new());
    let named_versions = move || {
        ctx.timeline
            .get()
            .map(|state| state.named_versions)
            .unwrap_or_default()
    };
    view! {
        <section class="panel editor-wide" data-testid="editor-history" aria-labelledby="editor-history-title">
            <div class="panel-head">
                <div>
                    <h2 id="editor-history-title">"History"</h2>
                    <p class="muted">
                        "Every save is a revision. Undo writes a new revision whose body is the prior one; nothing is rewritten."
                    </p>
                </div>
                <div class="toolbar" role="toolbar" aria-label="History controls">
                    <button
                        class="btn small"
                        data-testid="editor-undo"
                        disabled=move || !ctx.can_write()
                        on:click=move |_| ctx.undo()
                    >
                        "Undo"
                    </button>
                    <button
                        class="btn small"
                        data-testid="editor-redo"
                        disabled=move || !ctx.can_write()
                        on:click=move |_| ctx.redo()
                    >
                        "Redo"
                    </button>
                </div>
            </div>
            <div class="toolbar">
                <label class="field">
                    <span>"Name the head revision"</span>
                    <input
                        id="studio-version-name"
                        type="text"
                        data-testid="editor-version-name"
                        aria-label="Named version name"
                        disabled=move || !ctx.can_write()
                        prop:value=move || name.get()
                        on:input=move |event| name.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn small"
                    data-testid="editor-version-name-save"
                    disabled=move || !ctx.can_write()
                    on:click=move |_| {
                        let value = name.get_untracked();
                        if !value.trim().is_empty() {
                            ctx.name_head(value);
                            name.set(String::new());
                        }
                    }
                >
                    "Name head"
                </button>
                <label class="field">
                    <span>"Named version"</span>
                    <select
                        data-testid="editor-version-restore-select"
                        disabled=move || !ctx.can_write()
                        on:change=move |event| restore_name.set(event_target_value(&event))
                    >
                        <option value="">"Choose a named version…"</option>
                        {move || named_versions().into_iter().map(|version| {
                            let label = format!(
                                "{} (revision {})",
                                version.get("name").and_then(Value::as_str).unwrap_or("—"),
                                version.get("revision_seq").and_then(Value::as_u64).unwrap_or(0),
                            );
                            let value = version.get("name").and_then(Value::as_str).unwrap_or("").to_owned();
                            view! { <option value=value>{label}</option> }
                        }).collect_view()}
                    </select>
                </label>
                <button
                    class="btn small"
                    data-testid="editor-version-restore"
                    disabled=move || !ctx.can_write()
                    on:click=move |_| {
                        let value = restore_name.get_untracked();
                        if !value.is_empty() {
                            ctx.restore_named(value);
                            restore_name.set(String::new());
                        }
                    }
                >
                    "Restore"
                </button>
            </div>
            <p class="muted" data-testid="editor-version-names">
                {move || {
                    let names: Vec<String> = named_versions()
                        .into_iter()
                        .map(|version| {
                            format!(
                                "{}@r{}",
                                version.get("name").and_then(Value::as_str).unwrap_or("—"),
                                version.get("revision_seq").and_then(Value::as_u64).unwrap_or(0),
                            )
                        })
                        .collect();
                    if names.is_empty() {
                        "No named version yet.".to_owned()
                    } else {
                        format!("Named versions: {}.", names.join(", "))
                    }
                }}
            </p>
            {move || {
                let revisions = ctx.revisions.get();
                if revisions.is_empty() {
                    view! {
                        <p class="muted" data-testid="editor-history-empty">
                            "No revision row is readable yet."
                        </p>
                    }.into_any()
                } else {
                    view! {
                        <table class="table" data-testid="editor-history-table">
                            <thead>
                                <tr>
                                    <th scope="col">"Seq"</th>
                                    <th scope="col">"Label"</th>
                                    <th scope="col">"Operation"</th>
                                    <th scope="col">"When"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {revisions.into_iter().map(|revision| {
                                    let seq = revision.get("seq").and_then(Value::as_u64).unwrap_or(0);
                                    let label = revision.get("label").and_then(Value::as_str).unwrap_or("").to_owned();
                                    let operation = revision.get("operation").cloned().unwrap_or(Value::Null);
                                    let kind = operation.get("kind").and_then(Value::as_str).unwrap_or("—").to_owned();
                                    let op_label = operation.get("label").and_then(Value::as_str).unwrap_or("").to_owned();
                                    let created = revision.get("created_at").and_then(Value::as_str).unwrap_or("").to_owned();
                                    let undo = kind == "undo";
                                    let redo_seq = operation.get("redo_seq").and_then(Value::as_u64);
                                    let operation_text = format!(
                                        "{kind}{}{}",
                                        if op_label.is_empty() { String::new() } else { format!(": {op_label}") },
                                        if undo {
                                            redo_seq.map(|seq| format!(" (redo target r{seq})")).unwrap_or_default()
                                        } else {
                                            String::new()
                                        },
                                    );
                                    view! {
                                        <tr data-testid="editor-history-row" data-seq=seq.to_string()>
                                            <td class="mono">{seq.to_string()}</td>
                                            <td>{label}</td>
                                            <td>{operation_text}</td>
                                            <td class="mono muted">{created}</td>
                                        </tr>
                                    }
                                }).collect_view()}
                            </tbody>
                        </table>
                    }.into_any()
                }
            }}
        </section>
    }
}
