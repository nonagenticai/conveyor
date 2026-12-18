//! Memory and the lesson lifecycle — the hot rows a work package learned and the propose →
//! review → promote path to doctrine (T18-5, #566; SPEC_V2 §10.5.2).
//!
//! `memory.recall` returns the card's hot rows (the record) and, when asked, the semantic cold
//! hits (the derived digest). The lesson family exposes `lessons.propose|review|promote` (and the
//! `lessons.list` register the improve screen reads); this screen shows the lesson each action
//! returns. A proposal with fewer than two independent evidence refs is the server's
//! `422 lesson_evidence_insufficient`, shown verbatim.
//!
//! conveyor#2736: the record lifecycle renders the memory-record taxonomy and the
//! Current / History / Derivation views from `memory.records_list` / `memory.record_get` (the
//! record model served by `memory.records_list` / `memory.record_get`). History shows the
//! successor and the exclusion reason; a correction adds a successor (`memory.record_supersede`)
//! and an exclusion requires a reason (`memory.record_exclude`). An absent action is a named
//! fail-closed gate, never an invented history.
//!
//! The same screen carries the write and digest controls: `memory.remember` writes one hot row,
//! `memory.record_expire` sets the validity window of a work-package memory record, and
//! `memory.digest_rebuild` previews a dry run before an explicit confirmed rebuild of the derived
//! digest.

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel, Planned, StatusPill, short_id};
use crate::screens::v2_data::{int, read_rows, text};
use crate::state::AppCtx;

/// The record views the studio keeps distinct.
const RECORD_VIEWS: [(&str, &str); 3] = [
    ("current", "Current"),
    ("history", "History"),
    ("derivation", "Derivation"),
];

/// One line of the `memory.digest_rebuild` summary: the action's factual output fields
/// (`changed`, `written`, counts, truncation, content hash and digest id). The notice prefix
/// names the outcome (dry-run preview, rebuilt, changed-not-written or unchanged).
fn digest_summary(body: &Value) -> String {
    let mut parts = Vec::new();
    for key in ["changed", "written"] {
        if let Some(value) = body.get(key).and_then(Value::as_bool) {
            parts.push(format!("{key} {value}"));
        }
    }
    for key in ["rows_offered", "rows_kept"] {
        if let Some(value) = body.get(key).and_then(Value::as_u64) {
            parts.push(format!("{key} {value}"));
        }
    }
    if let Some(truncated) = body.get("truncated").and_then(Value::as_bool) {
        parts.push(format!("truncated {truncated}"));
    }
    if let Some(hash) = body.get("content_hash").and_then(Value::as_str) {
        let short: String = hash.chars().take(12).collect();
        parts.push(format!("content hash {short}"));
    }
    if let Some(id) = body.get("digest_id").and_then(Value::as_str) {
        let short: String = id.chars().take(12).collect();
        parts.push(format!("digest {short}"));
    }
    if parts.is_empty() {
        body.to_string()
    } else {
        parts.join(" · ")
    }
}

#[component]
pub fn MemoryScreen(#[prop(default = false)] embedded: bool) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let (card, set_card) = signal(String::new());
    let (query, set_query) = signal(String::new());
    let (busy, set_busy) = signal(false);
    let (recall, set_recall) = signal(Option::<Result<Value, ApiError>>::None);
    let (notice, set_notice) = signal(Option::<String>::None);

    let (statement, set_statement) = signal(String::new());
    let (kind_one, set_kind_one) = signal("card".to_owned());
    let (ref_one, set_ref_one) = signal(String::new());
    let (kind_two, set_kind_two) = signal("run".to_owned());
    let (ref_two, set_ref_two) = signal(String::new());
    let (lesson_id, set_lesson_id) = signal(String::new());
    let (decision, set_decision) = signal("approve".to_owned());
    let (note, set_note) = signal(String::new());
    let (lesson, set_lesson) = signal(Option::<Result<Value, ApiError>>::None);

    // conveyor#2736 — the memory-record lifecycle (Current / History / Derivation).
    let record_view = RwSignal::new("current".to_owned());
    let records_filter = RwSignal::new(String::new());
    let records_applied = RwSignal::new(String::new());
    let record_id_input = RwSignal::new(String::new());
    let selected_record = RwSignal::new(Option::<String>::None);
    let record_refresh = RwSignal::new(0_u32);
    let record_detail_refresh = RwSignal::new(0_u32);
    let record_busy = RwSignal::new(false);
    let record_notice = RwSignal::new(Option::<String>::None);
    let exclude_reason = RwSignal::new(String::new());
    let successor_body = RwSignal::new(String::new());
    let successor_reason = RwSignal::new(String::new());
    let expire_until = RwSignal::new(String::new());
    let expire_from = RwSignal::new(String::new());
    let expire_reason = RwSignal::new(String::new());

    // MEM-11 — write one hot row (`memory.remember`) and rebuild the derived digest
    // (`memory.digest_rebuild`: dry-run preview, then explicit confirm).
    let remember_notice = RwSignal::new(Option::<String>::None);
    let remember_busy = RwSignal::new(false);
    let remember_card = RwSignal::new(String::new());
    let remember_body = RwSignal::new(String::new());
    let remember_kind = RwSignal::new("fact".to_owned());
    let remember_source = RwSignal::new("human".to_owned());
    let remember_run_id = RwSignal::new(String::new());
    let remember_capability_id = RwSignal::new(String::new());
    let remember_supersedes_id = RwSignal::new(String::new());
    let digest_busy = RwSignal::new(false);
    let digest_preview_card = RwSignal::new(Option::<String>::None);
    let digest_result = RwSignal::new(Option::<Value>::None);
    let digest_notice = RwSignal::new(Option::<String>::None);

    let recall_fn = move |_| {
        let client = ctx.client();
        let input = json!({
            "card_id": card.get_untracked(),
            "query": query.get_untracked(),
        });
        set_busy.set(true);
        leptos::task::spawn_local(async move {
            let outcome = client
                .invoke("memory.recall", input, InvokeOptions::default())
                .await
                .map(|invocation| invocation.output);
            set_recall.set(Some(outcome));
            set_busy.set(false);
        });
    };

    let propose = move |_| {
        let client = ctx.client();
        let mut evidence = Vec::new();
        if !ref_one.get_untracked().trim().is_empty() {
            evidence
                .push(json!({ "kind": kind_one.get_untracked(), "id": ref_one.get_untracked() }));
        }
        if !ref_two.get_untracked().trim().is_empty() {
            evidence
                .push(json!({ "kind": kind_two.get_untracked(), "id": ref_two.get_untracked() }));
        }
        let input = json!({ "statement": statement.get_untracked(), "evidence": evidence });
        set_busy.set(true);
        leptos::task::spawn_local(async move {
            match client
                .invoke("lessons.propose", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    set_notice.set(None);
                    if let Some(id) = invocation.output.get("id").and_then(Value::as_str) {
                        set_lesson_id.set(id.to_owned());
                    }
                    set_lesson.set(Some(Ok(invocation.output)));
                }
                Err(error) => {
                    set_notice.set(Some(format!("Refused · {error}")));
                    set_lesson.set(Some(Err(error)));
                }
            }
            set_busy.set(false);
        });
    };

    let review = move |_| {
        let client = ctx.client();
        let input = json!({
            "lesson_id": lesson_id.get_untracked(),
            "decision": decision.get_untracked(),
            "note": note.get_untracked(),
        });
        set_busy.set(true);
        leptos::task::spawn_local(async move {
            match client
                .invoke("lessons.review", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    set_notice.set(None);
                    set_lesson.set(Some(Ok(invocation.output)));
                }
                Err(error) => {
                    set_notice.set(Some(format!("Refused · {error}")));
                    set_lesson.set(Some(Err(error)));
                }
            }
            set_busy.set(false);
        });
    };

    let promote = move |_| {
        let client = ctx.client();
        let input = json!({ "lesson_id": lesson_id.get_untracked() });
        set_busy.set(true);
        leptos::task::spawn_local(async move {
            match client
                .invoke("lessons.promote", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    set_notice.set(None);
                    set_lesson.set(Some(Ok(invocation.output)));
                }
                Err(error) => {
                    set_notice.set(Some(format!("Refused · {error}")));
                    set_lesson.set(Some(Err(error)));
                }
            }
            set_busy.set(false);
        });
    };

    let records = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let filter = records_applied.get();
        let _ = record_refresh.get();
        let enabled = ctx.has_action("memory.records_list");
        let client = ctx.client();
        async move {
            if !enabled {
                return Ok(Vec::new());
            }
            let mut input = json!({ "limit": 100 });
            let trimmed = filter.trim();
            if !trimmed.is_empty() {
                input["card_id"] = Value::String(trimmed.to_owned());
            }
            read_rows(&client, "memory.records_list", input).await
        }
    });

    let record_detail = LocalResource::new(move || {
        let record = selected_record.get();
        let _tenant = ctx.tenant.get();
        let _ = record_detail_refresh.get();
        let enabled = ctx.has_action("memory.record_get");
        let client = ctx.client();
        async move {
            let Some(record) = record else {
                return Ok::<Value, ApiError>(Value::Null);
            };
            if !enabled {
                return Ok::<Value, ApiError>(Value::Null);
            }
            let invocation = client
                .invoke(
                    "memory.record_get",
                    json!({ "record_id": record }),
                    InvokeOptions::default(),
                )
                .await?;
            Ok::<Value, ApiError>(invocation.output)
        }
    });

    let load_records = move |_| {
        records_applied.set(records_filter.get_untracked());
    };

    // One entry point for choosing a record: the chosen id and nothing carried over from the
    // previously inspected record (view tab, notice, per-record forms, digest preview).
    let select_record = Callback::new(move |id: String| {
        record_notice.set(None);
        digest_notice.set(None);
        digest_result.set(None);
        digest_preview_card.set(None);
        record_view.set("current".to_owned());
        exclude_reason.set(String::new());
        successor_body.set(String::new());
        successor_reason.set(String::new());
        expire_until.set(String::new());
        expire_from.set(String::new());
        expire_reason.set(String::new());
        selected_record.set(Some(id));
    });

    let open_record = move |_| {
        let id = record_id_input.get_untracked().trim().to_owned();
        if id.is_empty() {
            record_notice.set(Some(
                "Name the record id to read its Current, History and Derivation views.".to_owned(),
            ));
            return;
        }
        select_record.run(id);
    };

    let exclude_record = move |_| {
        let Some(record_id) = selected_record.get_untracked() else {
            record_notice.set(Some("Choose a record first.".to_owned()));
            return;
        };
        let reason = exclude_reason.get_untracked();
        let client = ctx.client();
        let record_at_call = selected_record.get_untracked();
        record_busy.set(true);
        leptos::task::spawn_local(async move {
            match client
                .invoke(
                    "memory.record_exclude",
                    json!({ "record_id": record_id, "reason": reason }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => {
                    record_refresh.update(|n| *n += 1);
                    if selected_record.get_untracked() == record_at_call {
                        record_detail_refresh.update(|n| *n += 1);
                        record_notice.set(Some(
                            "Excluded from recall: the exclusion is recorded with its reason and the original row is retained."
                                .to_owned(),
                        ));
                        exclude_reason.set(String::new());
                    }
                }
                Err(error) if selected_record.get_untracked() == record_at_call => {
                    record_refresh.update(|n| *n += 1);
                    record_notice.set(Some(format!("Refused · {error}")));
                }
                Err(_) => record_refresh.update(|n| *n += 1),
            }
            record_busy.set(false);
        });
    };

    let add_successor = move |_| {
        let Some(record_id) = selected_record.get_untracked() else {
            record_notice.set(Some("Choose a record first.".to_owned()));
            return;
        };
        let body = successor_body.get_untracked();
        let reason = successor_reason.get_untracked();
        let client = ctx.client();
        let record_at_call = selected_record.get_untracked();
        record_busy.set(true);
        leptos::task::spawn_local(async move {
            match client
                .invoke(
                    "memory.record_supersede",
                    json!({ "record_id": record_id, "body": body, "reason": reason }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => {
                    record_refresh.update(|n| *n += 1);
                    if selected_record.get_untracked() == record_at_call {
                        record_detail_refresh.update(|n| *n += 1);
                        record_notice.set(Some(
                            "Successor recorded: the original row is retained and the correction is history."
                                .to_owned(),
                        ));
                        successor_body.set(String::new());
                        successor_reason.set(String::new());
                    }
                }
                Err(error) if selected_record.get_untracked() == record_at_call => {
                    record_refresh.update(|n| *n += 1);
                    record_notice.set(Some(format!("Refused · {error}")));
                }
                Err(_) => record_refresh.update(|n| *n += 1),
            }
            record_busy.set(false);
        });
    };

    let remember_memory = move |_| {
        let card_id = remember_card.get_untracked().trim().to_owned();
        let body = remember_body.get_untracked().trim().to_owned();
        if card_id.is_empty() || body.is_empty() {
            remember_notice.set(Some(
                "A hot memory row needs its card id and its text.".to_owned(),
            ));
            return;
        }
        let mut input = json!({
            "card_id": card_id,
            "body": body,
            "kind": remember_kind.get_untracked(),
            "source": remember_source.get_untracked(),
        });
        for (key, value) in [
            ("run_id", remember_run_id.get_untracked()),
            ("capability_id", remember_capability_id.get_untracked()),
            ("supersedes_id", remember_supersedes_id.get_untracked()),
        ] {
            let trimmed = value.trim().to_owned();
            if !trimmed.is_empty() {
                input[key] = Value::String(trimmed);
            }
        }
        let client = ctx.client();
        let supersedes = input
            .get("supersedes_id")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let selected_before = selected_record.get_untracked();
        remember_busy.set(true);
        leptos::task::spawn_local(async move {
            match client
                .invoke("memory.remember", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    let id = invocation
                        .output
                        .get("id")
                        .and_then(Value::as_str)
                        .map(|id| format!(" · {id}"))
                        .unwrap_or_default();
                    remember_notice.set(Some(format!("Memory row recorded{id}")));
                    remember_body.set(String::new());
                    remember_supersedes_id.set(String::new());
                    record_refresh.update(|n| *n += 1);
                    if supersedes.is_some() && selected_before == supersedes {
                        record_detail_refresh.update(|n| *n += 1);
                    }
                }
                Err(error) => remember_notice.set(Some(format!("Refused · {error}"))),
            }
            remember_busy.set(false);
        });
    };

    let expire_record = move |_| {
        let Some(record_id) = selected_record.get_untracked() else {
            record_notice.set(Some("Choose a record first.".to_owned()));
            return;
        };
        let valid_until = expire_until.get_untracked().trim().to_owned();
        if valid_until.is_empty() {
            record_notice.set(Some(
                "An expiry needs valid_until as an RFC 3339 timestamp.".to_owned(),
            ));
            return;
        }
        let reason = expire_reason.get_untracked();
        let mut input = json!({
            "record_id": record_id,
            "valid_until": valid_until,
            "reason": reason,
        });
        let valid_from = expire_from.get_untracked().trim().to_owned();
        if !valid_from.is_empty() {
            input["valid_from"] = Value::String(valid_from);
        }
        let client = ctx.client();
        let record_at_call = selected_record.get_untracked();
        record_busy.set(true);
        leptos::task::spawn_local(async move {
            match client
                .invoke("memory.record_expire", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    record_refresh.update(|n| *n += 1);
                    if selected_record.get_untracked() == record_at_call {
                        record_detail_refresh.update(|n| *n += 1);
                        record_notice.set(Some(
                            "Validity window updated: the record and its history stay and recall honours the new window."
                                .to_owned(),
                        ));
                        expire_until.set(String::new());
                        expire_from.set(String::new());
                        expire_reason.set(String::new());
                    }
                }
                Err(error) if selected_record.get_untracked() == record_at_call => {
                    record_refresh.update(|n| *n += 1);
                    record_notice.set(Some(format!("Refused · {error}")));
                }
                Err(_) => record_refresh.update(|n| *n += 1),
            }
            record_busy.set(false);
        });
    };

    let digest_rebuild = Callback::new(move |(card_id, dry_run, confirm): (String, bool, bool)| {
        let client = ctx.client();
        let input = json!({
            "card_id": card_id.clone(),
            "dry_run": dry_run,
            "confirm": confirm,
        });
        let record_at_call = selected_record.get_untracked();
        digest_busy.set(true);
        leptos::task::spawn_local(async move {
            match client
                .invoke("memory.digest_rebuild", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    let output = invocation.output;
                    if !dry_run {
                        record_refresh.update(|n| *n += 1);
                        if selected_record.get_untracked() == record_at_call {
                            record_detail_refresh.update(|n| *n += 1);
                        }
                    }
                    if selected_record.get_untracked() == record_at_call {
                        let summary = digest_summary(&output);
                        if dry_run {
                            digest_preview_card.set(Some(card_id));
                            digest_notice.set(Some(format!(
                                "Dry-run preview — nothing written · {summary}"
                            )));
                        } else {
                            digest_preview_card.set(None);
                            let written = output
                                .get("written")
                                .and_then(Value::as_bool)
                                .unwrap_or(false);
                            let changed = output
                                .get("changed")
                                .and_then(Value::as_bool)
                                .unwrap_or(false);
                            let prefix = if written {
                                "Digest rebuilt"
                            } else if changed {
                                "Digest changed; not written"
                            } else {
                                "Digest unchanged"
                            };
                            digest_notice.set(Some(format!("{prefix} · {summary}")));
                        }
                        digest_result.set(Some(output));
                    }
                }
                Err(error) if selected_record.get_untracked() == record_at_call => {
                    record_refresh.update(|n| *n += 1);
                    digest_notice.set(Some(format!("Refused · {error}")));
                }
                Err(_) => record_refresh.update(|n| *n += 1),
            }
            digest_busy.set(false);
        });
    });

    let retry = Callback::new(move |_| {
        set_recall.set(None);
        set_lesson.set(None);
    });
    let record_retry = Callback::new(move |_| {
        record_refresh.update(|n| *n += 1);
        record_detail_refresh.update(|n| *n += 1);
    });

    view! {
        <section class="screen" data-testid="memory-workbench">
            {(!embedded).then(|| view! {
                <div class="screen-head">
                    <h1>"Memory"</h1>
                    <p class="muted">
                        "A work package's hot rows are the record; the semantic digest is derived from
                        them, never a replacement. A lesson becomes doctrine only through two independent
                        evidence references and a person's review."
                    </p>
                </div>
            })}

            {move || notice.get().map(|message| view! {
                <p class="panel note" data-testid="memory-notice">{message}</p>
            })}

            <div class="grid two">
                <div class="panel" data-testid="memory-recall">
                    <h2>"Recall a work package"</h2>
                    {move || {
                        if !ctx.has_action("memory.recall") {
                            return view! { <p class="muted">"memory.recall is not in this role's manifest."</p> }.into_any();
                        }
                        view! {
                            <form class="toolbar" on:submit=move |event| {
                                event.prevent_default();
                                recall_fn(());
                            }>
                                <label class="field">
                                    <span>"Card id"</span>
                                    <input type="text" placeholder="the work package (card) UUID"
                                        prop:value=move || card.get()
                                        on:input=move |event| set_card.set(event_target_value(&event))/>
                                </label>
                                <label class="field">
                                    <span>"Question (optional)"</span>
                                    <input type="text" placeholder="search the digest"
                                        prop:value=move || query.get()
                                        on:input=move |event| set_query.set(event_target_value(&event))/>
                                </label>
                                <button class="btn" type="submit" disabled=move || busy.get()>"Recall"</button>
                            </form>
                            {move || match recall.get() {
                                None => view! { <p class="muted">"Hot rows first; a cold hit can never replace one."</p> }.into_any(),
                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                                Some(Ok(body)) => {
                                    let hot = body.get("hot").and_then(Value::as_array).cloned().unwrap_or_default();
                                    let cold = body.get("cold").and_then(Value::as_array).cloned().unwrap_or_default();
                                    let degraded = body.get("degraded").and_then(Value::as_bool).unwrap_or(false);
                                    let truncated = body.get("truncated").and_then(Value::as_bool).unwrap_or(false);
                                    let warnings = body.get("warnings").and_then(Value::as_array).cloned().unwrap_or_default();
                                    view! {
                                        <p class="muted" data-testid="memory-counts">
                                            {format!("{} hot row(s) · {} cold hit(s)", hot.len(), cold.len())}
                                            {if degraded { " · the semantic half is degraded" } else { "" }}
                                            {if truncated { " · the digest was truncated" } else { "" }}
                                        </p>
                                        {truncated.then(|| view! {
                                            <p class="muted" data-testid="memory-truncated">
                                                "The card's digest was shortened to fit its byte cap; hot rows stay authoritative."
                                            </p>
                                        })}
                                        {(!warnings.is_empty()).then(|| view! {
                                            <div data-testid="memory-warnings">
                                                <h3>"Recall warnings"</h3>
                                                <ul>{warnings.into_iter().map(|warning| {
                                                    let line = warning.as_str().map(str::to_owned).unwrap_or_else(|| warning.to_string());
                                                    view! { <li class="muted">{line}</li> }
                                                }).collect_view()}</ul>
                                            </div>
                                        })}
                                        {if hot.is_empty() {
                                            view! { <Empty message="No hot row is active for this card: nothing has been remembered yet, or every row is excluded, superseded, expired or not yet valid.".to_owned()/> }.into_any()
                                        } else {
                                            view! {
                                                <table class="table">
                                                    <thead><tr><th>"Kind"</th><th>"Source"</th><th>"Body"</th></tr></thead>
                                                    <tbody>
                                                        {hot.into_iter().map(|row| view! {
                                                            <tr>
                                                                <td><StatusPill status=text(&row, "kind")/></td>
                                                                <td>{text(&row, "source")}</td>
                                                                <td>{text(&row, "body")}</td>
                                                            </tr>
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            }.into_any()
                                        }}
                                        {(!cold.is_empty()).then(|| view! {
                                            <h3>"Cold hits (the derived digest)"</h3>
                                            <ul>{cold.into_iter().map(|hit| view! { <li class="mono">{hit.to_string()}</li> }).collect_view()}</ul>
                                        })}
                                    }.into_any()
                                }
                            }}
                        }.into_any()
                    }}
                </div>

                <div class="panel" data-testid="memory-lessons">
                    <h2>"The lesson lifecycle"</h2>
                    <p class="muted">
                        "The lesson family exposes propose, review and promote; the screen shows the
                        lesson each call returns (T8)."
                    </p>
                    {move || {
                        if !ctx.has_action("lessons.propose") {
                            return view! {
                                <p class="muted" data-testid="memory-lessons-propose-gate">
                                    "lessons.propose is not in this role's manifest; no lesson can be proposed from this screen."
                                </p>
                            }.into_any();
                        }
                        view! {
                            <form class="toolbar" on:submit=move |event| {
                                event.prevent_default();
                                propose(());
                            }>
                                <label class="field">
                                    <span>"Statement"</span>
                                    <input type="text" placeholder="what the organisation should learn"
                                        prop:value=move || statement.get()
                                        on:input=move |event| set_statement.set(event_target_value(&event))/>
                                </label>
                                <label class="field">
                                    <span>"Evidence 1"</span>
                                    <select on:change=move |event| set_kind_one.set(event_target_value(&event))>
                                        <option value="card">"card"</option>
                                        <option value="run">"run"</option>
                                    </select>
                                    <input type="text" placeholder="card or run UUID"
                                        prop:value=move || ref_one.get()
                                        on:input=move |event| set_ref_one.set(event_target_value(&event))/>
                                </label>
                                <label class="field">
                                    <span>"Evidence 2"</span>
                                    <select on:change=move |event| set_kind_two.set(event_target_value(&event))>
                                        <option value="run">"run"</option>
                                        <option value="card">"card"</option>
                                    </select>
                                    <input type="text" placeholder="a different card or run UUID"
                                        prop:value=move || ref_two.get()
                                        on:input=move |event| set_ref_two.set(event_target_value(&event))/>
                                </label>
                                <button class="btn" type="submit" disabled=move || busy.get()>"Propose"</button>
                            </form>
                        }.into_any()
                    }}

                    {move || {
                        if !ctx.has_action("lessons.review") && !ctx.has_action("lessons.promote") {
                            return view! {
                                <p class="muted" data-testid="memory-lessons-review-gate">
                                    "lessons.review and lessons.promote are not in this role's manifest; the lesson lifecycle is read-only for this role."
                                </p>
                            }.into_any();
                        }
                        view! {
                            <form class="toolbar" on:submit=move |event| {
                                event.prevent_default();
                                if ctx.has_action("lessons.review") {
                                    review(());
                                }
                            }>
                                <label class="field">
                                    <span>"Lesson id"</span>
                                    <input type="text" placeholder="the proposed lesson UUID"
                                        prop:value=move || lesson_id.get()
                                        on:input=move |event| set_lesson_id.set(event_target_value(&event))/>
                                </label>
                                <label class="field">
                                    <span>"Decision"</span>
                                    <select on:change=move |event| set_decision.set(event_target_value(&event))>
                                        <option value="approve">"approve"</option>
                                        <option value="reject">"reject"</option>
                                    </select>
                                </label>
                                <label class="field">
                                    <span>"Note"</span>
                                    <input type="text" placeholder="the reviewer's note"
                                        prop:value=move || note.get()
                                        on:input=move |event| set_note.set(event_target_value(&event))/>
                                </label>
                                {move || {
                                    if ctx.has_action("lessons.review") {
                                        view! { <button class="btn" type="submit" disabled=move || busy.get()>"Review"</button> }.into_any()
                                    } else {
                                        view! {
                                            <p class="muted" data-testid="memory-lessons-review-gate">
                                                "lessons.review is not in this role's manifest; a lesson cannot be reviewed from this screen."
                                            </p>
                                        }.into_any()
                                    }
                                }}
                                {move || {
                                    if ctx.has_action("lessons.promote") {
                                        view! {
                                            <button class="btn" type="button" disabled=move || busy.get() on:click=move |_| promote(())>
                                                "Promote"
                                            </button>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <p class="muted" data-testid="memory-lessons-promote-gate">
                                                "lessons.promote is not in this role's manifest; a lesson cannot be promoted from this screen."
                                            </p>
                                        }.into_any()
                                    }
                                }}
                            </form>
                        }.into_any()
                    }}

                    {move || match lesson.get() {
                        None => view! { <p class="muted">"The lifecycle is proposed → reviewed → promoted (or rejected)."</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                        Some(Ok(body)) => {
                            let lesson_id = text(&body, "id");
                            view! {
                                <table class="table" data-testid="memory-lesson">
                                    <thead><tr><th>"Id"</th><th>"State"</th><th>"Independent"</th><th>"Statement"</th><th></th></tr></thead>
                                    <tbody>
                                        <tr>
                                            <td class="mono">{lesson_id.clone()}</td>
                                            <td><StatusPill status=text(&body, "state")/></td>
                                            <td class="num">{int(&body, "independent_count")}</td>
                                            <td>{text(&body, "statement")}</td>
                                            <td>
                                                <span class="muted" data-testid="memory-lesson-eval-none">
                                                    "No eval subject kind covers lessons yet."
                                                </span>
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>
                            }.into_any()
                        }
                    }}
                </div>
            </div>

            <div class="panel" data-testid="memory-remember">
                <h2>"Remember a work-package fact"</h2>
                <p class="muted">
                    "memory.remember writes one hot row for a card; the row is the record and the derived digest is built from it."
                </p>
                {move || {
                    if !ctx.has_action("memory.remember") {
                        return view! {
                            <p class="muted" data-testid="memory-remember-gate">
                                "memory.remember is not in this role's manifest; no hot row can be written from this screen."
                            </p>
                        }.into_any();
                    }
                    view! {
                        <form class="toolbar" on:submit=move |event| {
                            event.prevent_default();
                            remember_memory(());
                        }>
                            <label class="field">
                                <span>"Remember card"</span>
                                <input type="text" placeholder="the work package (card) UUID"
                                    prop:value=move || remember_card.get()
                                    on:input=move |event| remember_card.set(event_target_value(&event))/>
                            </label>
                            <label class="field">
                                <span>"Text"</span>
                                <input type="text" placeholder="what the card learned"
                                    prop:value=move || remember_body.get()
                                    on:input=move |event| remember_body.set(event_target_value(&event))/>
                            </label>
                            <label class="field">
                                <span>"Kind"</span>
                                <select on:change=move |event| remember_kind.set(event_target_value(&event))>
                                    <option value="fact">"fact"</option>
                                    <option value="attempt">"attempt"</option>
                                    <option value="decision">"decision"</option>
                                    <option value="blocker">"blocker"</option>
                                </select>
                            </label>
                            <label class="field">
                                <span>"Source"</span>
                                <select on:change=move |event| remember_source.set(event_target_value(&event))>
                                    <option value="human">"human"</option>
                                    <option value="agent">"agent"</option>
                                    <option value="system">"system"</option>
                                </select>
                            </label>
                            <label class="field">
                                <span>"Run id (optional)"</span>
                                <input type="text" placeholder="the run that learned it"
                                    prop:value=move || remember_run_id.get()
                                    on:input=move |event| remember_run_id.set(event_target_value(&event))/>
                            </label>
                            <label class="field">
                                <span>"Capability id (optional)"</span>
                                <input type="text" placeholder="the capability the run executed under"
                                    prop:value=move || remember_capability_id.get()
                                    on:input=move |event| remember_capability_id.set(event_target_value(&event))/>
                            </label>
                            <label class="field">
                                <span>"Supersedes id (optional)"</span>
                                <input type="text" placeholder="same-card row this replaces"
                                    prop:value=move || remember_supersedes_id.get()
                                    on:input=move |event| remember_supersedes_id.set(event_target_value(&event))/>
                            </label>
                            <button class="btn" type="submit" disabled=move || remember_busy.get()>"Remember"</button>
                        </form>
                        {move || remember_notice.get().map(|message| view! {
                            <p class="muted" data-testid="memory-remember-notice">{message}</p>
                        })}
                    }.into_any()
                }}
            </div>

            <div class="panel" data-testid="memory-record-lifecycle">
                <h2>"Memory records and lifecycle"</h2>
                <p class="muted">
                    "Every record exposes its taxonomy — observation, claim, verdict, decision,
                    blocker, summary, lesson candidate — and Current, History and Derivation are
                    distinct views. A correction adds a successor (the original is retained); exclude
                    from recall requires a reason and keeps history."
                </p>
                {move || {
                    if !ctx.has_action("memory.records_list") && !ctx.has_action("memory.record_get") {
                        return view! {
                            <div data-testid="memory-records-gate">
                                <Planned
                                    title="Memory record lifecycle".to_owned()
                                    detail="memory.records_list and memory.record_get are not in this role's manifest; this view is unavailable for this role.".to_owned()
                                />
                            </div>
                        }.into_any();
                    }
                    view! {
                        {move || {
                            if !ctx.has_action("memory.records_list") {
                                return view! {
                                    <p class="muted" data-testid="memory-records-list-gate">
                                        "memory.records_list is not in this role's manifest; read a record by id below."
                                    </p>
                                }.into_any();
                            }
                            view! {
                                <form class="toolbar" on:submit=move |event| {
                                    event.prevent_default();
                                    load_records(());
                                }>
                                    <label class="field">
                                        <span>"Card filter (optional)"</span>
                                        <input type="text" placeholder="work package UUID"
                                            prop:value=move || records_filter.get()
                                            on:input=move |event| records_filter.set(event_target_value(&event))/>
                                    </label>
                                    <button class="btn" type="submit" disabled=move || record_busy.get()>"Load records"</button>
                                </form>
                                {move || match records.get() {
                                    None => view! { <p class="muted">"Reading records…"</p> }.into_any(),
                                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=record_retry/> }.into_any(),
                                    Some(Ok(rows)) if rows.is_empty() => view! {
                                        <Empty message="No memory record exists for this filter. A memory.remember row or a lesson creates one.".to_owned()/>
                                    }.into_any(),
                                    Some(Ok(rows)) => view! {
                                        <div class="tablewrap">
                                            <table class="table" data-testid="memory-records-table">
                                                <thead><tr><th>"Record"</th><th>"Kind"</th><th>"Taxonomy"</th><th>"Status"</th><th>"Body"</th><th>"Action"</th></tr></thead>
                                                <tbody>
                                                    {rows.into_iter().map(|row| {
                                                        let id = text(&row, "id");
                                                        let id_for_click = id.clone();
                                                        let short = short_id(Some(&id));
                                                        let kind = text(&row, "record_kind");
                                                        let taxonomy = text(&row, "taxonomy");
                                                        let status = text(&row, "status");
                                                        let body = text(&row, "body");
                                                        view! {
                                                            <tr data-testid="memory-record-row">
                                                                <td class="mono">{short}</td>
                                                                <td>{kind}</td>
                                                                <td>{taxonomy}</td>
                                                                <td><StatusPill status=status/></td>
                                                                <td>{body}</td>
                                                                <td>
                                                                    <button class="btn small" type="button"
                                                                        on:click=move |_| select_record.run(id_for_click.clone())>
                                                                        "Inspect"
                                                                    </button>
                                                                </td>
                                                            </tr>
                                                        }
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
                                        </div>
                                    }.into_any(),
                                }}
                            }.into_any()
                        }}
                        <form class="toolbar" on:submit=move |event| {
                            event.prevent_default();
                            open_record(());
                        }>
                            <label class="field">
                                <span>"Record id"</span>
                                <input type="text" placeholder="the memory or lesson record UUID"
                                    prop:value=move || record_id_input.get()
                                    on:input=move |event| record_id_input.set(event_target_value(&event))/>
                            </label>
                            <button class="btn" type="submit">"Read record"</button>
                        </form>
                        {move || record_notice.get().map(|message| view! {
                            <p class="muted" data-testid="memory-record-notice">{message}</p>
                        })}
                        {move || {
                            if selected_record.get().is_none() {
                                return view! {
                                    <p class="muted">"Choose a record to read its Current, History and Derivation views."</p>
                                }.into_any();
                            }
                            if !ctx.has_action("memory.record_get") {
                                return view! {
                                    <p class="muted" data-testid="memory-record-get-gate">
                                        "memory.record_get is not in this role's manifest; this view is unavailable for this role."
                                    </p>
                                }.into_any();
                            }
                            match record_detail.get() {
                                None => view! { <p class="muted">"Reading the record…"</p> }.into_any(),
                                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=record_retry/> }.into_any(),
                                Some(Ok(detail)) if detail.is_null() => view! {
                                    <Empty message="The record read returned no record.".to_owned()/>
                                }.into_any(),
                                Some(Ok(detail)) => {
                                    let record = detail.get("record").cloned().unwrap_or(Value::Null);
                                    let successors = detail.get("successors").and_then(Value::as_array).cloned().unwrap_or_default();
                                    let successor = detail.get("successor").cloned()
                                        .filter(|value| !value.is_null())
                                        .or_else(|| successors.first().cloned());
                                    let exclusion = detail.get("exclusion").cloned()
                                        .or_else(|| record.get("exclusion").cloned())
                                        .unwrap_or(Value::Null);
                                    let exclusion_reason = detail.get("exclusion_reason").and_then(Value::as_str).map(str::to_owned)
                                        .or_else(|| exclusion.get("reason").and_then(Value::as_str).map(str::to_owned));

                                    let record_id = text(&record, "id");
                                    let record_kind = text(&record, "record_kind");
                                    let memory_kind = text(&record, "kind");
                                    let taxonomy = text(&record, "taxonomy");
                                    let status = text(&record, "status");
                                    let body_text = text(&record, "body");
                                    let card_id = text(&record, "card_id");
                                    let run_id = text(&record, "run_id");
                                    let capability_id = text(&record, "capability_id");
                                    let source = text(&record, "source");
                                    let created_at = text(&record, "created_at");
                                    let origin_text = record.get("origin").map(|value| value.to_string()).unwrap_or_else(|| "—".to_owned());
                                    let validity = record.get("validity").cloned().unwrap_or(Value::Null);
                                    let supersession = record.get("supersession").cloned().unwrap_or(Value::Null);
                                    let recorded_at = text(&validity, "recorded_at");
                                    let valid_from = text(&validity, "valid_from");
                                    let valid_until = text(&validity, "valid_until");
                                    let supersedes_id = text(&supersession, "supersedes_id");
                                    let superseded_by = text(&supersession, "superseded_by");

                                    let recall_state = match (status.as_str(), exclusion_reason.is_some()) {
                                        ("excluded", _) | (_, true) => "excluded from recall".to_owned(),
                                        ("superseded", _) => "superseded · not recalled".to_owned(),
                                        ("expired", _) => "expired · not recalled".to_owned(),
                                        ("not_yet_valid", _) => "not yet valid · not recalled".to_owned(),
                                        _ => "eligible unless excluded".to_owned(),
                                    };
                                    let what = format!("{record_kind} · {taxonomy} · {status} · {body_text}");
                                    let where_origin = format!("card {card_id} · run {run_id} · capability {capability_id} · origin {origin_text}");
                                    let when_applicable = format!("recorded {recorded_at} · valid {valid_from} → {valid_until}");
                                    let what_changed = format!("supersedes {supersedes_id} · superseded by {superseded_by}");
                                    let who_can_use = format!("human inspection: authorised view · agent recall: {recall_state}");
                                    let did_it_help = format!("recorded at {created_at} · source {source}");

                                    let current_view = view! {
                                        <div data-testid="memory-record-current">
                                            <table class="table">
                                                <thead><tr><th>"Question"</th><th>"Information"</th></tr></thead>
                                                <tbody>
                                                    <tr><td>"What is this?"</td><td>{what}</td></tr>
                                                    <tr><td>"Where did it originate?"</td><td>{where_origin}</td></tr>
                                                    <tr><td>"When was it applicable?"</td><td>{when_applicable}</td></tr>
                                                    <tr><td>"What changed?"</td><td>{what_changed}</td></tr>
                                                    <tr><td>"Who can use it?"</td><td>{who_can_use}</td></tr>
                                                    <tr><td>"Did it help?"</td><td>{did_it_help}</td></tr>
                                                </tbody>
                                            </table>
                                        </div>
                                    }.into_any();

                                    let successor_id = successor.as_ref().map(|row| text(row, "id")).unwrap_or_else(|| "—".to_owned());
                                    let successor_body_text = successor.as_ref().map(|row| text(row, "body")).unwrap_or_else(|| "No successor recorded".to_owned());
                                    let successor_reason_text = successor.as_ref().and_then(|row| {
                                        row.get("supersession").and_then(|value| value.get("supersedes_reason")).and_then(Value::as_str)
                                            .or_else(|| row.get("supersedes_reason").and_then(Value::as_str))
                                    }).map(str::to_owned).unwrap_or_else(|| "—".to_owned());
                                    let exclusion_reason_text = exclusion_reason.clone().unwrap_or_else(|| "No exclusion recorded".to_owned());
                                    let exclusion_at = text(&exclusion, "excluded_at");
                                    let exclusion_by = text(&exclusion, "excluded_by");
                                    let exclusion_recorded = format!("at {exclusion_at} · by {exclusion_by}");
                                    let successor_line = format!("{successor_id} · supersedes {record_id} · {successor_body_text}");
                                    let history_note = if successor.is_some() {
                                        "Successor recorded: the original remains the record of truth for its time; corrections add a successor, never overwrite.".to_owned()
                                    } else {
                                        "No corrections yet: corrections are added as successors, never overwrites; the original and its validity period are retained.".to_owned()
                                    };
                                    let history_successor = format!("successor: {successor_body_text}");
                                    let history_exclusion = format!("exclusion reason: {exclusion_reason_text}");
                                    let history_view = view! {
                                        <div data-testid="memory-record-history">
                                            <p class="muted">{history_note}</p>
                                            <table class="table">
                                                <thead><tr><th>"Field"</th><th>"Value"</th></tr></thead>
                                                <tbody>
                                                    <tr><td>"Original"</td><td>{body_text.clone()}</td></tr>
                                                    <tr><td>"Recorded"</td><td>{recorded_at.clone()}</td></tr>
                                                    <tr><td>"Supersedes"</td><td>{supersedes_id.clone()}</td></tr>
                                                    <tr><td>"Successor"</td><td>{successor_line.clone()}</td></tr>
                                                    <tr><td>"Supersession reason"</td><td>{successor_reason_text.clone()}</td></tr>
                                                    <tr><td>"Original retained"</td><td>"yes · never overwritten"</td></tr>
                                                    <tr><td>"Exclusion reason"</td><td>{exclusion_reason_text.clone()}</td></tr>
                                                    <tr><td>"Exclusion recorded"</td><td>{exclusion_recorded.clone()}</td></tr>
                                                </tbody>
                                            </table>
                                            <p data-testid="memory-record-successor">{history_successor}</p>
                                            <p data-testid="memory-record-exclusion-reason">{history_exclusion}</p>
                                        </div>
                                    }.into_any();

                                    let derivation_note = "Cold digest · derived, never the record of truth. The hot rows are the record; a rebuild previews a dry run (counts and content hash) and requires explicit confirmation.".to_owned();
                                    let derivation_origin = format!("origin {origin_text} · card {card_id} · recorded {recorded_at}");
                                    let rebuild_preview_card = card_id.clone();
                                    let rebuild_confirm_card = card_id.clone();
                                    let rebuild_confirm_gate = card_id.clone();
                                    let has_card = card_id != "—" && !card_id.is_empty();
                                    let derivation_rebuild = if !has_card {
                                        view! {
                                            <p class="muted" data-testid="memory-digest-no-card">
                                                "This record has no card; a work-package digest rebuild names a card."
                                            </p>
                                        }.into_any()
                                    } else if ctx.has_action("memory.digest_rebuild") {
                                        view! {
                                            <div data-testid="memory-digest-rebuild">
                                                <h4>"Rebuild the derived digest"</h4>
                                                <p class="muted">
                                                    "Preview the dry run first (it returns counts, truncation, content hash and whether the digest changed, not a diff), then confirm: the rebuild writes the new digest row and stamps the rendered rows; the hot rows stay the record."
                                                </p>
                                                <div class="toolbar">
                                                    <button class="btn" type="button" data-testid="memory-digest-preview"
                                                        disabled=move || digest_busy.get()
                                                        on:click=move |_| digest_rebuild.run((rebuild_preview_card.clone(), true, false))>
                                                        "Preview rebuild (dry run)"
                                                    </button>
                                                    <button class="btn" type="button" data-testid="memory-digest-confirm"
                                                        disabled=move || digest_busy.get() || digest_preview_card.get().as_deref() != Some(rebuild_confirm_gate.as_str())
                                                        on:click=move |_| digest_rebuild.run((rebuild_confirm_card.clone(), false, true))>
                                                        "Confirm rebuild"
                                                    </button>
                                                </div>
                                                {move || digest_notice.get().map(|message| view! {
                                                    <p class="muted" data-testid="memory-digest-notice">{message}</p>
                                                })}
                                                {move || digest_result.get().map(|output| view! {
                                                    <pre class="mono" data-testid="memory-digest-summary">{digest_summary(&output)}</pre>
                                                })}
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <p class="muted" data-testid="memory-digest-gate">
                                                "memory.digest_rebuild is not in this role's manifest; the derived digest stays a read of memory.recall."
                                            </p>
                                        }.into_any()
                                    };
                                    let derivation_view = view! {
                                        <div data-testid="memory-record-derivation">
                                            <p class="muted">{derivation_note}</p>
                                            <p class="muted">{derivation_origin}</p>
                                            {derivation_rebuild}
                                            <p class="muted">
                                                "Included and omitted hot rows, conflicts and a rebuild preview belong beside the record; the Recall panel above reads the live hot rows and the cold digest."
                                            </p>
                                        </div>
                                    }.into_any();

                                    let view_key = record_view.get();
                                    let body_view = match view_key.as_str() {
                                        "history" => history_view,
                                        "derivation" => derivation_view,
                                        _ => current_view,
                                    };

                                    let exclude_form = if record_kind == "work_package_memory" && memory_kind == "digest" {
                                        view! {
                                            <p class="muted" data-testid="memory-record-exclude-digest-gate">
                                                "A derived digest cannot be excluded: memory.digest_rebuild rebuilds it from the hot rows, and exclusion applies to a hot row so the digest is derived again."
                                            </p>
                                        }.into_any()
                                    } else if ctx.has_action("memory.record_exclude") {
                                        view! {
                                            <h4>"Exclude from recall"</h4>
                                            <form class="toolbar" on:submit=move |event| {
                                                event.prevent_default();
                                                exclude_record(());
                                            }>
                                                <label class="field">
                                                    <span>"Exclusion reason"</span>
                                                    <input type="text" placeholder="why this record is excluded (required)"
                                                        prop:value=move || exclude_reason.get()
                                                        on:input=move |event| exclude_reason.set(event_target_value(&event))/>
                                                </label>
                                                <button class="btn" type="submit" disabled=move || record_busy.get()>"Exclude from recall"</button>
                                            </form>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <p class="muted" data-testid="memory-record-exclude-gate">
                                                "memory.record_exclude is not in this role's manifest; exclusion is read-only for this role."
                                            </p>
                                        }.into_any()
                                    };
                                    let successor_form = if record_kind != "work_package_memory" {
                                        view! {
                                            <p class="muted" data-testid="memory-record-supersede-lesson-gate">
                                                "memory.record_supersede adds a successor to a work-package memory record only; a lesson is curated through the lesson lifecycle (lessons.review and lessons.promote), so no successor form is offered here."
                                            </p>
                                        }.into_any()
                                    } else if memory_kind == "digest" {
                                        view! {
                                            <p class="muted" data-testid="memory-record-supersede-digest-gate">
                                                "A derived digest cannot be superseded: memory.digest_rebuild rebuilds it from the hot rows, and a correction supersedes a hot row so the digest is derived again."
                                            </p>
                                        }.into_any()
                                    } else if ctx.has_action("memory.record_supersede") {
                                        view! {
                                            <h4>"Correct by adding a successor"</h4>
                                            <form class="toolbar" on:submit=move |event| {
                                                event.prevent_default();
                                                add_successor(());
                                            }>
                                                <label class="field">
                                                    <span>"Successor body"</span>
                                                    <input type="text" placeholder="the corrected statement"
                                                        prop:value=move || successor_body.get()
                                                        on:input=move |event| successor_body.set(event_target_value(&event))/>
                                                </label>
                                                <label class="field">
                                                    <span>"Supersession reason"</span>
                                                    <input type="text" placeholder="why the successor is added (required)"
                                                        prop:value=move || successor_reason.get()
                                                        on:input=move |event| successor_reason.set(event_target_value(&event))/>
                                                </label>
                                                <button class="btn" type="submit" disabled=move || record_busy.get()>"Add successor"</button>
                                            </form>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <p class="muted" data-testid="memory-record-supersede-gate">
                                                "memory.record_supersede is not in this role's manifest; the record is read-only for this role."
                                            </p>
                                        }.into_any()
                                    };

                                    let expire_form = if record_kind != "work_package_memory" {
                                        view! {
                                            <p class="muted" data-testid="memory-record-expire-lesson-gate">
                                                "memory.record_expire sets the validity window of a work-package memory record only; a lesson is curated through the lesson lifecycle (lessons.review and lessons.promote), so no expiry form is offered here."
                                            </p>
                                        }.into_any()
                                    } else if memory_kind == "digest" {
                                        view! {
                                            <p class="muted" data-testid="memory-record-expire-digest-gate">
                                                "A derived digest cannot be expired: memory.digest_rebuild rebuilds it from the hot rows, and an expiry applies to a hot row so the digest is derived again."
                                            </p>
                                        }.into_any()
                                    } else if ctx.has_action("memory.record_expire") {
                                        view! {
                                            <h4>"Set the validity window"</h4>
                                            <form class="toolbar" on:submit=move |event| {
                                                event.prevent_default();
                                                expire_record(());
                                            }>
                                                <label class="field">
                                                    <span>"Valid until (required, RFC 3339 UTC)"</span>
                                                    <input type="text" placeholder="e.g. 2026-12-31T00:00:00Z"
                                                        prop:value=move || expire_until.get()
                                                        on:input=move |event| expire_until.set(event_target_value(&event))/>
                                                </label>
                                                <label class="field">
                                                    <span>"Valid from (optional, RFC 3339 UTC)"</span>
                                                    <input type="text" placeholder="the window's start when adjusted"
                                                        prop:value=move || expire_from.get()
                                                        on:input=move |event| expire_from.set(event_target_value(&event))/>
                                                </label>
                                                <label class="field">
                                                    <span>"Validity reason"</span>
                                                    <input type="text" placeholder="why the validity window changes (required)"
                                                        prop:value=move || expire_reason.get()
                                                        on:input=move |event| expire_reason.set(event_target_value(&event))/>
                                                </label>
                                                <button class="btn" type="submit" disabled=move || record_busy.get()>"Set validity"</button>
                                            </form>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <p class="muted" data-testid="memory-record-expire-gate">
                                                "memory.record_expire is not in this role's manifest; validity is read-only for this role."
                                            </p>
                                        }.into_any()
                                    };

                                    let subject = format!("Record {}", short_id(Some(&record_id)));
                                    view! {
                                        <div data-testid="memory-record-inspector">
                                            <h3>{subject}</h3>
                                            <nav class="tabs" role="tablist" aria-label="Record views" data-testid="memory-record-views">
                                                {RECORD_VIEWS.into_iter().map(|(key, label)| view! {
                                                    <button type="button" class="tab" role="tab"
                                                        class:selected=move || record_view.get() == key
                                                        aria-selected=move || (record_view.get() == key).to_string()
                                                        data-testid=format!("memory-record-view-{key}")
                                                        on:click=move |_| record_view.set(key.to_owned())>
                                                        {label}
                                                    </button>
                                                }).collect_view()}
                                            </nav>
                                            {body_view}
                                            {expire_form}
                                            {exclude_form}
                                            {successor_form}
                                        </div>
                                    }.into_any()
                                }
                            }
                        }}
                    }.into_any()
                }}
            </div>
        </section>
    }
}
