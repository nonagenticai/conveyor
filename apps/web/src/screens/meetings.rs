//! Meetings — the decision forum (T19, SPEC_V2 §6.8, §10.5, D66).
//!
//! Two screens: the destination (my invitations, the forum's history) and the room (agenda,
//! evidence, participants, live positions, the running outcome and the instruments). A control
//! is rendered only when its action is in the manifest, and the server's refusal is shown
//! verbatim — an unseated owner pressing Approve sees `meeting_not_permitted`, not a dead button.

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, Client, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, StatusPill};
use crate::sheet::{ActionSheet, RecordBinding, RecordSheet, manifest_actions};
use crate::state::AppCtx;

fn parse<T: serde::de::DeserializeOwned>(value: Value, what: &str) -> Result<T, ApiError> {
    serde_json::from_value(value).map_err(|error| ApiError::Network(format!("{what}: {error}")))
}

#[derive(Clone, Debug, Default, Deserialize)]
struct MeetingRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    card_name: String,
    #[serde(default)]
    meeting_type: String,
    #[serde(default)]
    meeting_type_name: String,
    #[serde(default)]
    meeting_type_version: i64,
    /// The card the meeting is convened on — the subject a discussion thread anchors to.
    #[serde(default)]
    card_id: String,
    #[serde(default)]
    decision_rule: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    opens_at: Option<String>,
    #[serde(default)]
    retirement_candidate: bool,
}

/// One pinned forum policy (`meetings.type_list`): the meeting's type and its version.
#[derive(Clone, Debug, Default, Deserialize)]
struct MeetingTypeRow {
    #[serde(default)]
    key: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    decision_rule: String,
    #[serde(default)]
    quorum: i64,
    #[allow(dead_code)]
    #[serde(default)]
    evidence_minimum: i64,
    #[serde(default)]
    status: String,
    #[serde(default)]
    version: i64,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AgendaRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    sequence: i32,
    #[serde(default)]
    resolved_kind: String,
    #[serde(default)]
    resolved_id: String,
    #[serde(default)]
    outcome: Option<String>,
    #[serde(default)]
    defer_reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AttendanceRow {
    #[serde(default)]
    participant_kind: String,
    #[serde(default)]
    participant_id: String,
    #[serde(default)]
    seat: String,
    #[serde(default)]
    response_state: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct PositionRow {
    #[serde(default)]
    participant_kind: String,
    #[serde(default)]
    stance: String,
    #[serde(default)]
    rationale: String,
    #[serde(default)]
    surface: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct InstrumentsRow {
    #[serde(default)]
    decisions: i64,
    #[serde(default)]
    items: i64,
    #[serde(default)]
    agenda_conversion: f64,
    #[serde(default)]
    quorum_miss_rate: f64,
    #[serde(default)]
    commitment_slippage: i64,
    #[serde(default)]
    action_closure: f64,
    #[serde(default)]
    participant_hours: f64,
    #[serde(default)]
    person_hours_per_decision: f64,
    #[serde(default)]
    decisions_per_meeting: f64,
    #[serde(default)]
    open_items: i64,
    #[serde(default)]
    decision_latency_seconds: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct DetailRow {
    #[serde(default)]
    meeting: MeetingRow,
    #[serde(default)]
    agenda: Vec<AgendaRow>,
    #[serde(default)]
    attendance: Vec<AttendanceRow>,
    #[serde(default)]
    positions: Vec<PositionRow>,
    #[serde(default)]
    instruments: InstrumentsRow,
}

fn run_action(
    client: Client,
    action: &'static str,
    input: Value,
    refresh: RwSignal<u32>,
    set_notice: WriteSignal<String>,
) {
    leptos::task::spawn_local(async move {
        match client.invoke(action, input, InvokeOptions::default()).await {
            Ok(_) => {
                set_notice.set(format!("{action}: done"));
                refresh.update(|value| *value += 1);
            }
            Err(error) => set_notice.set(format!("Refused · {error}")),
        }
    });
}

#[component]
pub fn MeetingsScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let rows = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            parse::<Page<MeetingRow>>(
                client
                    .invoke("meetings.list", json!({}), InvokeOptions::default())
                    .await?
                    .output,
                "meetings",
            )
        }
    });
    let retry = Callback::new(move |_| rows.refetch());
    let policies = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            parse::<Page<MeetingTypeRow>>(
                client
                    .invoke("meetings.type_list", json!({}), InvokeOptions::default())
                    .await?
                    .output,
                "the forum policies",
            )
        }
    });
    let retry_policies = Callback::new(move |_| policies.refetch());

    view! {
        <section class="screen">
            <header class="screen-head">
                <h1>"Meetings"</h1>
                <p class="muted">
                    "The decision forum: agenda items resolve existing approvals, the seats"
                    " record positions, and the outcome is the arithmetic."
                </p>
            </header>
            <Suspense fallback=move || view! { <p class="muted">"Reading…"</p> }>
                {move || rows.get().map(|result| match result {
                    Err(error) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Ok(page) if page.items.is_empty() => view! {
                        <Empty message="No meeting in this tenant yet. One is scheduled from its type through meetings.schedule.".to_owned()/>
                    }.into_any(),
                    Ok(page) => view! {
                        <ul class="list">
                            {page.items.into_iter().map(|meeting| {
                                let href = format!("/meetings/{}", meeting.id);
                                let meta = format!(
                                    "{} · {} · {}",
                                    meeting.meeting_type_name,
                                    meeting.decision_rule,
                                    meeting.opens_at.clone().unwrap_or_else(|| "not opened".to_owned()),
                                );
                                let retirement = meeting.retirement_candidate;
                                view! {
                                    <li class="row">
                                        <a href=href>{meeting.card_name.clone()}</a>
                                        <span class="muted">{meta}</span>
                                        <StatusPill status=meeting.status.clone()/>
                                        {retirement.then(move || view! {
                                            <span class="pill wait">"no decision — retirement candidate"</span>
                                        })}
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                    }.into_any(),
                })}
            </Suspense>
            <h2>"Forum policies"</h2>
            <Suspense fallback=move || view! { <p class="muted">"Reading…"</p> }>
                {move || policies.get().map(|result| match result {
                    Err(error) => view! { <ErrorPanel error=error on_retry=retry_policies/> }.into_any(),
                    Ok(page) if page.items.is_empty() => view! {
                        <Empty message="No forum policy in this tenant yet. A meeting schedules its first version.".to_owned()/>
                    }.into_any(),
                    Ok(page) => view! {
                        <ul class="list">
                            {page.items.into_iter().map(|policy| {
                                let label = format!(
                                    "{} · {} · {} · quorum {} · {} · v{}",
                                    policy.key,
                                    policy.name,
                                    policy.decision_rule,
                                    policy.quorum,
                                    policy.status,
                                    policy.version,
                                );
                                view! {
                                    <li class="row"><span>{label}</span></li>
                                }
                            }).collect_view()}
                        </ul>
                    }.into_any(),
                })}
            </Suspense>
            <ThreadsPanel title="Threads"/>
        </section>
    }
}

#[component]
pub fn MeetingRoomScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let params = use_params_map();
    let refresh = RwSignal::new(0_u32);
    let (notice, set_notice) = signal(String::new());
    let meeting_id = move || params.get().get("id");
    let detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = meeting_id();
        let client = ctx.client();
        async move {
            let id = id.ok_or_else(|| ApiError::NotFound("no meeting in the route".to_owned()))?;
            parse::<DetailRow>(
                client
                    .invoke(
                        "meetings.get",
                        json!({ "meeting_id": id }),
                        InvokeOptions::default(),
                    )
                    .await?
                    .output,
                "the meeting",
            )
        }
    });
    let retry = Callback::new(move |_| detail.refetch());
    let client = ctx.client();

    view! {
        <section class="screen">
            <Suspense fallback=move || view! { <p class="muted">"Reading…"</p> }>
                {move || detail.get().map(|result| match result {
                    Err(error) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Ok(detail) => {
                        let meeting = detail.meeting.clone();
                        let id = meeting.id.clone();
                        let scheduled = meeting.status == "scheduled";
                        let live = meeting.status == "live";
                        let open_items = detail.instruments.open_items;
                        let can_open = ctx.has_action("meetings.open");
                        let can_close = ctx.has_action("meetings.close");
                        let can_close_item = ctx.has_action("meetings.close_item");
                        let can_defer = ctx.has_action("meetings.defer");
                        let can_position = ctx.has_action("meetings.position");
                        let instruments = detail.instruments.clone();
                        let agenda = detail.agenda.clone();
                        let attendance = detail.attendance.clone();
                        let positions = detail.positions.clone();
                        let first_item = agenda.first().map(|item| item.id.clone());
                        let id_open = id.clone();
                        let id_close = id.clone();
                        let client_open = client.clone();
                        let client_close = client.clone();
                        let client_item = client.clone();
                        let client_defer = client.clone();
                        let client_position = client.clone();
                        let set_notice_open = set_notice;
                        let set_notice_close = set_notice;
                        let set_notice_item = set_notice;
                        let set_notice_defer = set_notice;
                        let set_notice_position = set_notice;
                        view! {
                            <RecordSheet
                                title=meeting.card_name.clone()
                                headline=format!(
                                    "{} · {} v{} · {} · {}",
                                    meeting.meeting_type_name,
                                    meeting.meeting_type,
                                    meeting.meeting_type_version,
                                    meeting.decision_rule,
                                    meeting.status
                                )
                                record=RecordBinding {
                                    fields: vec![
                                        ("id".to_owned(), id.clone()),
                                        ("meeting_id".to_owned(), id.clone()),
                                    ],
                                    version: Signal::stored(None),
                                }
                                status=meeting.status.clone()
                                actions=manifest_actions(
                                    &ctx,
                                    &[
                                        "meetings.open",
                                        "meetings.close",
                                        "meetings.close_item",
                                        "meetings.defer",
                                        "meetings.position",
                                    ],
                                )
                            />
                            <div class="toolbar">
                                {scheduled.then(move || view! {
                                    <button class="btn" disabled=!can_open on:click=move |_| {
                                        run_action(client_open.clone(), "meetings.open", json!({"meeting_id": id_open.clone()}), refresh, set_notice_open);
                                    }>"Open meeting"</button>
                                })}
                                {live.then(move || view! {
                                    <button class="btn" disabled=!can_close on:click=move |_| {
                                        run_action(client_close.clone(), "meetings.close", json!({"meeting_id": id_close.clone()}), refresh, set_notice_close);
                                    }>"Close meeting"</button>
                                })}
                            </div>
                            <h2>"Agenda"</h2>
                            {if agenda.is_empty() {
                                view! { <p class="muted">"No item yet. The agenda materialises when the meeting opens."</p> }.into_any()
                            } else {
                                view! {
                                    <ul class="list">
                                        {agenda.iter().map(|item| {
                                            let item_id = item.id.clone();
                                            let item_id_defer = item.id.clone();
                                            let id_item = id.clone();
                                            let id_defer = id.clone();
                                            let client_item = client_item.clone();
                                            let client_defer = client_defer.clone();
                                            let set_item = set_notice_item;
                                            let set_defer = set_notice_defer;
                                            let open = item.outcome.is_none();
                                            let label = format!(
                                                "{} {} · {}",
                                                item.sequence,
                                                item.resolved_kind,
                                                item.outcome.clone().unwrap_or_else(|| "open".to_owned()),
                                            );
                                            let reason = item.defer_reason.clone();
                                            view! {
                                                <li class="row">
                                                    <span>{label}</span>
                                                    <span class="muted">{item.resolved_id.clone()}</span>
                                                    {reason.map(|reason| view! { <span class="pill wait">{reason}</span> })}
                                                    {open.then(move || view! {
                                                        <button class="btn" disabled=!can_close_item on:click=move |_| {
                                                            run_action(client_item.clone(), "meetings.close_item", json!({"meeting_id": id_item.clone(), "agenda_item_id": item_id.clone()}), refresh, set_item);
                                                        }>"Close item"</button>
                                                    })}
                                                    {open.then(move || view! {
                                                        <button class="btn" disabled=!can_defer on:click=move |_| {
                                                            run_action(client_defer.clone(), "meetings.defer", json!({"meeting_id": id_defer.clone(), "agenda_item_id": item_id_defer.clone(), "reason": "deferred from the room"}), refresh, set_defer);
                                                        }>"Defer"</button>
                                                    })}
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ul>
                                }.into_any()
                            }}
                            <h2>"Participants"</h2>
                            {if attendance.is_empty() {
                                view! { <p class="muted">"No seat yet."</p> }.into_any()
                            } else {
                                view! {
                                    <ul class="list">
                                        {attendance.iter().map(|seat| view! {
                                            <li class="row">
                                                <span>{format!("{} · {}", seat.seat, seat.participant_kind)}</span>
                                                <span class="muted">{seat.participant_id.clone()}</span>
                                                <StatusPill status=seat.response_state.clone()/>
                                            </li>
                                        }).collect_view()}
                                    </ul>
                                }.into_any()
                            }}
                            <ThreadsPanel
                                title="Discussion"
                                subject_kind="card"
                                subject_id=meeting.card_id.clone()
                            />
                            <h2>"Positions"</h2>
                            {if positions.is_empty() {
                                view! { <p class="muted">"No position recorded yet."</p> }.into_any()
                            } else {
                                view! {
                                    <ul class="list">
                                        {positions.iter().map(|position| view! {
                                            <li class="row">
                                                <span>{position.stance.clone()}</span>
                                                <span class="muted">{format!("{} · {}", position.participant_kind, position.surface)}</span>
                                                <span>{position.rationale.clone()}</span>
                                            </li>
                                        }).collect_view()}
                                    </ul>
                                }.into_any()
                            }}
                            <h2>"Outcome instruments"</h2>
                            <ul class="list">
                                <li class="row"><span>"Decisions"</span><span>{format!("{} of {} items", instruments.decisions, instruments.items)}</span></li>
                                <li class="row"><span>"Agenda conversion"</span><span>{format!("{:.0}%", instruments.agenda_conversion * 100.0)}</span></li>
                                <li class="row"><span>"Quorum-miss rate"</span><span>{format!("{:.0}%", instruments.quorum_miss_rate * 100.0)}</span></li>
                                <li class="row"><span>"Decision latency"</span><span>{instruments.decision_latency_seconds.map(|seconds| format!("{seconds}s")).unwrap_or_else(|| "—".to_owned())}</span></li>
                                <li class="row"><span>"Commitment slippage"</span><span>{instruments.commitment_slippage.to_string()}</span></li>
                                <li class="row"><span>"Action closure"</span><span>{format!("{:.0}%", instruments.action_closure * 100.0)}</span></li>
                                <li class="row"><span>"Participant-hours"</span><span>{format!("{:.1}", instruments.participant_hours)}</span></li>
                                <li class="row"><span>"Person-hours per decision"</span><span>{format!("{:.1}", instruments.person_hours_per_decision)}</span></li>
                                <li class="row"><span>"Decisions per meeting"</span><span>{format!("{:.0}", instruments.decisions_per_meeting)}</span></li>
                                <li class="row"><span>"Open items"</span><span>{open_items.to_string()}</span></li>
                            </ul>
                            // The owner's own seat: the action defaults the participant to the caller.
                            {live.then(move || {
                                let Some(first_item) = first_item else { return view! { <span/> }.into_any() };
                                let id = id.clone();
                                let client = client_position.clone();
                                view! {
                                    <div class="toolbar">
                                        <button class="btn" disabled=!can_position on:click=move |_| {
                                            run_action(client.clone(), "meetings.position", json!({
                                                "meeting_id": id.clone(),
                                                "agenda_item_id": first_item.clone(),
                                                "stance": "approve",
                                                "surface": "web",
                                            }), refresh, set_notice_position);
                                        }>"Approve the first item"</button>
                                    </div>
                                }.into_any()
                            })}
                        }.into_any()
                    }
                })}
            </Suspense>
        </section>
    }
}

// ── collaboration threads (conveyor#1702 D4) ─────────────────────────────────────────────

/// One thread as `messages.list` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
struct ThreadRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    subject_kind: String,
    #[serde(default)]
    subject_id: String,
    #[serde(default)]
    position_id: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    version: i64,
}

/// One note in a thread log.
#[derive(Clone, Debug, Default, Deserialize)]
struct NoteRow {
    #[serde(default)]
    from_position_id: Option<String>,
    #[serde(default)]
    to_position_id: Option<String>,
    #[serde(default)]
    intent: Option<String>,
    #[serde(default)]
    body: String,
    #[serde(default)]
    created_at: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ThreadsPayload {
    #[serde(default)]
    threads: Vec<ThreadRow>,
    #[serde(default)]
    messages: Vec<NoteRow>,
    /// The cursor that continues this list; `messages.list` pages in both modes (#1810).
    #[serde(default)]
    next_cursor: Option<String>,
}

/// A sheet opened from this panel: the action plus the values the row pre-binds.
#[derive(Clone, Debug)]
struct SheetOpen {
    action: String,
    binding: Option<RecordBinding>,
}

/// Threads anchored to a card or an approval. With no subject it lists the tenant's open
/// threads; on a meeting room it narrows to the meeting's own card, which is the only
/// collaboration the messaging model anchors to (a thread never attaches to a meeting).
#[component]
fn ThreadsPanel(
    #[prop(into)] title: String,
    #[prop(into, default = String::new())] subject_kind: String,
    #[prop(into, default = String::new())] subject_id: String,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let filter_kind = subject_kind.clone();
    let filter_id = subject_id.clone();
    // A Load more read repeats the same subject filter the first page carried.
    let page_kind = subject_kind.clone();
    let page_id = subject_id.clone();
    let threads = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        let subject_kind = filter_kind.clone();
        let subject_id = filter_id.clone();
        async move {
            if !ctx.has_action("messages.list") {
                return Ok(ThreadsPayload::default());
            }
            let mut input = json!({ "status": "open", "limit": 50 });
            if !subject_kind.is_empty() && !subject_id.is_empty() {
                input["subject_kind"] = json!(subject_kind);
                input["subject_id"] = json!(subject_id);
            }
            let invocation = client
                .invoke("messages.list", input, InvokeOptions::default())
                .await?;
            serde_json::from_value::<ThreadsPayload>(invocation.output)
                .map_err(|error| ApiError::Network(format!("threads: {error}")))
        }
    });
    let retry = Callback::new(move |_| threads.refetch());
    // Page one is the resource; every "Load more" page lands in `more`. A refetch of page one
    // invalidates the pages appended after it, because the cursor they continued from is gone.
    let more_threads = RwSignal::new(Vec::<ThreadRow>::new());
    let threads_cursor = RwSignal::new(None::<String>);
    // Invalidates an in-flight "Load more" when page one is re-read: the cursor it continued is gone.
    let threads_generation = RwSignal::new(0u64);
    let loading_threads = RwSignal::new(false);
    Effect::new(move |_| {
        if let Some(Ok(payload)) = threads.get() {
            more_threads.set(Vec::new());
            threads_cursor.set(payload.next_cursor);
            threads_generation.update(|g| *g += 1);
        }
    });
    let load_threads: Callback<()> = Callback::new(move |_| {
        let Some(after) = threads_cursor.get_untracked() else {
            return;
        };
        if loading_threads.get_untracked() {
            return;
        }
        let started_at = threads_generation.get_untracked();
        loading_threads.set(true);
        let kind = page_kind.clone();
        let id = page_id.clone();
        leptos::task::spawn_local(async move {
            let client = ctx.client();
            let mut input = json!({ "status": "open", "limit": 50, "cursor": after });
            if !kind.is_empty() && !id.is_empty() {
                input["subject_kind"] = json!(kind);
                input["subject_id"] = json!(id);
            }
            match client
                .invoke("messages.list", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    match serde_json::from_value::<ThreadsPayload>(invocation.output) {
                        Ok(page) => {
                            // Page one moved on: drop this stale page rather than append it.
                            if threads_generation.get_untracked() == started_at {
                                more_threads.update(|rows| rows.extend(page.threads));
                                threads_cursor.set(page.next_cursor);
                            }
                        }
                        Err(error) => ctx.report(&ApiError::Network(format!("threads: {error}"))),
                    }
                }
                Err(error) => ctx.report(&error),
            }
            loading_threads.set(false);
        });
    });
    let selected = RwSignal::new(String::new());
    let notes = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let thread = selected.get();
        let client = ctx.client();
        async move {
            if thread.is_empty() || !ctx.has_action("messages.list") {
                return Ok(ThreadsPayload::default());
            }
            let invocation = client
                .invoke(
                    "messages.list",
                    json!({ "thread_id": thread, "limit": 50 }),
                    InvokeOptions::default(),
                )
                .await?;
            serde_json::from_value::<ThreadsPayload>(invocation.output)
                .map_err(|error| ApiError::Network(format!("notes: {error}")))
        }
    });
    let retry_notes = Callback::new(move |_| notes.refetch());
    // The notes log pages the same way. A thread switch resets the appended rows and the
    // cursor, and a page that lands after the switch is discarded rather than appended.
    let more_notes = RwSignal::new(Vec::<NoteRow>::new());
    let notes_cursor = RwSignal::new(None::<String>);
    // Invalidates an in-flight "Load more" when page one is re-read: the cursor it continued is gone.
    let notes_generation = RwSignal::new(0u64);
    let loading_notes = RwSignal::new(false);
    Effect::new(move |_| {
        if let Some(Ok(payload)) = notes.get() {
            more_notes.set(Vec::new());
            notes_cursor.set(payload.next_cursor);
            notes_generation.update(|g| *g += 1);
        }
    });
    let load_notes: Callback<()> = Callback::new(move |_| {
        let Some(after) = notes_cursor.get_untracked() else {
            return;
        };
        let thread = selected.get_untracked();
        if thread.is_empty() || loading_notes.get_untracked() {
            return;
        }
        let started_at = notes_generation.get_untracked();
        loading_notes.set(true);
        leptos::task::spawn_local(async move {
            let client = ctx.client();
            let input = json!({ "thread_id": thread.clone(), "limit": 50, "cursor": after });
            match client
                .invoke("messages.list", input, InvokeOptions::default())
                .await
            {
                Ok(invocation) => {
                    match serde_json::from_value::<ThreadsPayload>(invocation.output) {
                        Ok(page) => {
                            // Drop the page if the thread changed or page one was re-read meanwhile.
                            if selected.get_untracked() == thread
                                && notes_generation.get_untracked() == started_at
                            {
                                more_notes.update(|rows| rows.extend(page.messages));
                                notes_cursor.set(page.next_cursor);
                            }
                        }
                        Err(error) => ctx.report(&ApiError::Network(format!("notes: {error}"))),
                    }
                }
                Err(error) => ctx.report(&error),
            }
            loading_notes.set(false);
        });
    });
    let sheet = RwSignal::new(None::<SheetOpen>);
    let refresh_all = Callback::new(move |_| {
        threads.refetch();
        notes.refetch();
    });
    let open_kind = subject_kind;
    let open_id = subject_id;

    view! {
        <section>
            <div class="panel-head">
                <h2>{title}</h2>
                {move || ctx.has_action("messages.open_thread").then(|| {
                    let kind = open_kind.clone();
                    let id = open_id.clone();
                    view! {
                        <button
                            class="btn"
                            data-testid="open-thread"
                            on:click=move |_| {
                                let mut fields = Vec::new();
                                if !kind.is_empty() && !id.is_empty() {
                                    fields.push(("subject_kind".to_owned(), kind.clone()));
                                    fields.push(("subject_id".to_owned(), id.clone()));
                                }
                                sheet.set(Some(SheetOpen {
                                    action: "messages.open_thread".to_owned(),
                                    binding: (!fields.is_empty()).then(|| RecordBinding {
                                        fields,
                                        version: Signal::stored(None),
                                    }),
                                }));
                            }
                        >"Open thread"</button>
                    }
                })}
            </div>
            {move || if !ctx.has_action("messages.list") {
                view! {
                    <p class="muted" role="note">
                        "messages.list is not in this role's manifest, so the threads are unavailable to your role."
                    </p>
                }.into_any()
            } else {
                match threads.get() {
                    None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                    Some(Ok(payload)) if payload.threads.is_empty() => view! {
                        <Empty message="No open thread here yet.".to_owned()/>
                    }.into_any(),
                    Some(Ok(payload)) => {
                        let mut rendered = payload.threads;
                        rendered.extend(more_threads.get());
                        view! {
                            <table class="table" data-testid="collaboration-threads">
                                <thead>
                                    <tr>
                                        <th>"Subject"</th><th>"Seat"</th><th>"Status"</th>
                                        <th>"Version"</th><th></th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {rendered.into_iter().map(|thread| {
                                        let notes_id = thread.id.clone();
                                        let post_id = thread.id.clone();
                                        let post_seat = thread.position_id.clone();
                                        let resolve_id = thread.id.clone();
                                        let show_post = ctx.has_action("messages.post");
                                        let show_resolve = ctx.has_action("messages.resolve");
                                        view! {
                                            <tr>
                                                <td class="mono">
                                                    {format!("{} {}", thread.subject_kind, thread.subject_id)}
                                                </td>
                                                <td class="mono">{thread.position_id.clone()}</td>
                                                <td><StatusPill status=thread.status.clone()/></td>
                                                <td class="num">{thread.version.to_string()}</td>
                                                <td>
                                                    <button
                                                        class="btn small"
                                                        data-testid="thread-notes-open"
                                                        on:click=move |_| {
                                                            more_notes.set(Vec::new());
                                                            notes_cursor.set(None);
                                                            selected.set(notes_id.clone())
                                                        }
                                                    >"Notes"</button>
                                                    {show_post.then(|| view! {
                                                        <button
                                                            class="btn small"
                                                            data-testid="thread-post"
                                                            on:click=move |_| sheet.set(Some(SheetOpen {
                                                                action: "messages.post".to_owned(),
                                                                binding: Some(RecordBinding {
                                                                    fields: vec![
                                                                        ("thread_id".to_owned(), post_id.clone()),
                                                                        ("to_position_id".to_owned(), post_seat.clone()),
                                                                    ],
                                                                    version: Signal::stored(None),
                                                                }),
                                                            }))
                                                        >"Post"</button>
                                                    })}
                                                    {show_resolve.then(|| view! {
                                                        <button
                                                            class="btn small"
                                                            data-testid="thread-resolve"
                                                            on:click=move |_| sheet.set(Some(SheetOpen {
                                                                action: "messages.resolve".to_owned(),
                                                                binding: Some(RecordBinding {
                                                                    fields: vec![("id".to_owned(), resolve_id.clone())],
                                                                    version: Signal::stored(None),
                                                                }),
                                                            }))
                                                        >"Resolve"</button>
                                                    })}
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                            <div class="filterbar" style="margin-top:8px">
                                {move || threads_cursor.get().is_some().then(|| view! {
                                    <button
                                        class="btn small"
                                        on:click=move |_| load_threads.run(())
                                        disabled=move || loading_threads.get()
                                    >
                                        {move || if loading_threads.get() { "Loading…" } else { "Load more" }}
                                    </button>
                                })}
                            </div>
                        }.into_any()
                    },
                }
            }}
            {move || (!selected.get().is_empty()).then(|| view! {
                <section>
                    <div class="panel-head">
                        <h4>"Notes"</h4>
                        <button class="btn small" on:click=move |_| selected.set(String::new())>
                            "Close"
                        </button>
                    </div>
                    {move || match notes.get() {
                        None => view! { <p class="muted">"Loading…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_notes/> }.into_any(),
                        Some(Ok(payload)) if payload.messages.is_empty() => view! {
                            <Empty message="No note in this thread yet.".to_owned()/>
                        }.into_any(),
                        Some(Ok(payload)) => {
                            let mut rendered = payload.messages;
                            rendered.extend(more_notes.get());
                            view! {
                                <table class="table" data-testid="thread-notes">
                                    <thead>
                                        <tr>
                                            <th>"From"</th><th>"To"</th><th>"Intent"</th>
                                            <th>"Body"</th><th>"At"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {rendered.into_iter().map(|note| view! {
                                            <tr>
                                                <td class="mono">
                                                    {note.from_position_id.clone().unwrap_or_else(|| "—".to_owned())}
                                                </td>
                                                <td class="mono">
                                                    {note.to_position_id.clone().unwrap_or_else(|| "—".to_owned())}
                                                </td>
                                                <td>{note.intent.clone().unwrap_or_else(|| "—".to_owned())}</td>
                                                <td>{note.body.clone()}</td>
                                                <td>{note.created_at.clone()}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                                <div class="filterbar" style="margin-top:8px">
                                    {move || notes_cursor.get().is_some().then(|| view! {
                                        <button
                                            class="btn small"
                                            on:click=move |_| load_notes.run(())
                                            disabled=move || loading_notes.get()
                                        >
                                            {move || if loading_notes.get() { "Loading…" } else { "Load more" }}
                                        </button>
                                    })}
                                </div>
                            }.into_any()
                        },
                    }}
                </section>
            })}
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
        </section>
    }
}
