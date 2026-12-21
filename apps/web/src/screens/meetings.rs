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
use wasm_bindgen::JsCast;

use crate::api::{ApiError, Client, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, StatusPill, short_id};
use crate::sheet::{ActionSheet, RecordBinding, RecordSheet, manifest_actions};
use crate::sse::{Frame, StreamState, Subscription, subscribe_reported};
use crate::state::AppCtx;

fn parse<T: serde::de::DeserializeOwned>(value: Value, what: &str) -> Result<T, ApiError> {
    serde_json::from_value(value).map_err(|error| ApiError::Network(format!("{what}: {error}")))
}

fn event_target_value(event: &web_sys::Event) -> String {
    if let Some(value) = event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
    {
        return value;
    }
    if let Some(value) = event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok())
        .map(|select| select.value())
    {
        return value;
    }
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
        .map(|area| area.value())
        .unwrap_or_default()
}

fn event_target_checked(event: &web_sys::Event) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.checked())
        .unwrap_or(false)
}

fn non_empty_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Parse the minutes textarea: one line per agenda item as `<agenda item id>: <text>`.
fn parse_minutes_lines(text: &str) -> Result<Vec<Value>, String> {
    let mut lines = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let Some((item, body)) = line.split_once(':') else {
            return Err(format!(
                "minutes line {raw:?} must be `<agenda item id>: <text>`"
            ));
        };
        let item = item.trim();
        let body = body.trim();
        if item.is_empty() || body.is_empty() {
            return Err(format!(
                "minutes line {raw:?} must be `<agenda item id>: <text>`"
            ));
        }
        lines.push(json!({ "agenda_item_id": item, "text": body }));
    }
    Ok(lines)
}

fn stream_label(state: StreamState) -> &'static str {
    match state {
        StreamState::Connecting => "connecting",
        StreamState::Live => "live",
        StreamState::Stale => "stale",
    }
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
    let (notice, set_notice) = signal(String::new());
    let schedule_title = RwSignal::new(String::new());
    let schedule_description = RwSignal::new(String::new());
    let schedule_list_id = RwSignal::new(String::new());
    let schedule_board_id = RwSignal::new(String::new());
    let schedule_type_key = RwSignal::new(String::new());
    let schedule_convener_kind = RwSignal::new("app_user".to_owned());
    let schedule_convener_id = RwSignal::new(ctx.me.with_untracked(|me| {
        me.as_ref()
            .map(|me| me.principal.id.clone())
            .unwrap_or_default()
    }));
    let schedule_new_policy = RwSignal::new(false);
    let schedule_policy_name = RwSignal::new(String::new());
    let schedule_policy_rule = RwSignal::new("majority".to_owned());
    let schedule_policy_quorum = RwSignal::new("1".to_owned());
    let schedule_busy = RwSignal::new(false);
    let schedule_submit = move |event: web_sys::SubmitEvent| {
        event.prevent_default();
        if schedule_busy.get_untracked() {
            return;
        }
        let title = schedule_title.get_untracked().trim().to_owned();
        if title.is_empty() {
            set_notice.set("Refused · a meeting needs a title".to_owned());
            return;
        }
        let mut input = json!({
            "title": title,
            "description": schedule_description.get_untracked().trim(),
            "list_id": schedule_list_id.get_untracked().trim(),
            "meeting_type_key": schedule_type_key.get_untracked().trim(),
            "convener_kind": schedule_convener_kind.get_untracked(),
            "convener_id": schedule_convener_id.get_untracked().trim(),
        });
        let board_id = schedule_board_id.get_untracked().trim().to_owned();
        if !board_id.is_empty() {
            input["board_id"] = json!(board_id);
        }
        if schedule_new_policy.get_untracked() {
            let quorum = match schedule_policy_quorum.get_untracked().trim().parse::<i32>() {
                Ok(value) => value,
                Err(_) => {
                    set_notice.set("Refused · quorum must be a whole number".to_owned());
                    return;
                }
            };
            let name = schedule_policy_name.get_untracked().trim().to_owned();
            let policy_name = if name.is_empty() {
                input["meeting_type_key"].clone()
            } else {
                json!(name)
            };
            input["policy"] = json!({
                "name": policy_name,
                "decision_rule": schedule_policy_rule.get_untracked(),
                "quorum": quorum,
                "agenda_sources": [],
                "required_participation": [],
            });
        }
        schedule_busy.set(true);
        let client = ctx.client();
        leptos::task::spawn_local(async move {
            match client
                .invoke("meetings.schedule", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    set_notice.set("meetings.schedule: done".to_owned());
                    refresh.update(|value| *value += 1);
                }
                Err(error) => set_notice.set(format!("Refused · {error}")),
            }
            schedule_busy.set(false);
        });
    };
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
            {move || {
                let message = notice.get();
                (!message.is_empty()).then(|| view! {
                    <div class="callout warn" role="status" data-testid="meetings-notice" style="overflow-wrap:anywhere">
                        <p>{message}</p>
                    </div>
                })
            }}
            {move || ctx.has_action("meetings.schedule").then(move || view! {
                <form
                    class="panel"
                    data-testid="meetings-schedule-form"
                    style="display:flex;flex-direction:column;gap:10px"
                    on:submit=schedule_submit
                >
                    <h2>"Schedule a meeting"</h2>
                    <p class="muted">
                        "The meeting's card is created in the list you name. An existing forum"
                        " policy is pinned by key; tick the box to create a new type at version 1."
                    </p>
                    <div class="formrow" style="flex-wrap:wrap;align-items:flex-start">
                        <label class="filter" style="flex:1 1 220px;min-width:0">
                            <span>"Title"</span>
                            <input
                                data-testid="schedule-title"
                                style="min-width:0;max-width:100%"
                                prop:value=move || schedule_title.get()
                                on:input=move |event| schedule_title.set(event_target_value(&event))
                                placeholder="Quarterly board"
                            />
                        </label>
                        <label class="filter" style="flex:1 1 220px;min-width:0">
                            <span>"List id"</span>
                            <input
                                data-testid="schedule-list-id"
                                style="min-width:0;max-width:100%"
                                prop:value=move || schedule_list_id.get()
                                on:input=move |event| schedule_list_id.set(event_target_value(&event))
                                placeholder="uuid of the list the meeting card lands in"
                            />
                        </label>
                        <label class="filter" style="flex:1 1 200px;min-width:0">
                            <span>"Board id (optional)"</span>
                            <input
                                data-testid="schedule-board-id"
                                style="min-width:0;max-width:100%"
                                prop:value=move || schedule_board_id.get()
                                on:input=move |event| schedule_board_id.set(event_target_value(&event))
                                placeholder="uuid; checked against the list when given"
                            />
                        </label>
                        <label class="filter" style="flex:1 1 200px;min-width:0">
                            <span>"Meeting type key"</span>
                            <input
                                data-testid="schedule-type-key"
                                style="min-width:0;max-width:100%"
                                prop:value=move || schedule_type_key.get()
                                on:input=move |event| schedule_type_key.set(event_target_value(&event))
                                placeholder="board"
                            />
                        </label>
                        <label class="filter" style="flex:1 1 160px;min-width:0">
                            <span>"Convener kind"</span>
                            <select
                                data-testid="schedule-convener-kind"
                                style="max-width:100%;min-width:0"
                                on:change=move |event| schedule_convener_kind.set(event_target_value(&event))
                            >
                                {["app_user", "job_binding", "governance_body"].into_iter().map(|kind| {
                                    view! {
                                        <option value=kind selected=move || schedule_convener_kind.get() == kind>
                                            {kind}
                                        </option>
                                    }
                                }).collect_view()}
                            </select>
                        </label>
                        <label class="filter" style="flex:1 1 240px;min-width:0">
                            <span>"Convener id"</span>
                            <input
                                data-testid="schedule-convener-id"
                                style="min-width:0;max-width:100%"
                                prop:value=move || schedule_convener_id.get()
                                on:input=move |event| schedule_convener_id.set(event_target_value(&event))
                                placeholder="user or binding uuid"
                            />
                        </label>
                        <label class="filter" style="flex:1 1 240px;min-width:0">
                            <span>"Description (optional)"</span>
                            <input
                                data-testid="schedule-description"
                                style="min-width:0;max-width:100%"
                                prop:value=move || schedule_description.get()
                                on:input=move |event| schedule_description.set(event_target_value(&event))
                                placeholder="Why the forum meets"
                            />
                        </label>
                    </div>
                    <label style="display:flex;gap:6px;align-items:center">
                        <input
                            type="checkbox"
                            data-testid="schedule-new-policy"
                            prop:checked=move || schedule_new_policy.get()
                            on:change=move |event| schedule_new_policy.set(event_target_checked(&event))
                        />
                        <span>"Create a new forum policy for this key"</span>
                    </label>
                    {move || schedule_new_policy.get().then(|| view! {
                        <div class="formrow" style="flex-wrap:wrap;align-items:flex-end">
                            <label class="filter" style="flex:1 1 180px;min-width:0">
                                <span>"Policy name"</span>
                                <input
                                    data-testid="schedule-policy-name"
                                    style="min-width:0;max-width:100%"
                                    prop:value=move || schedule_policy_name.get()
                                    on:input=move |event| schedule_policy_name.set(event_target_value(&event))
                                    placeholder="Board"
                                />
                            </label>
                            <label class="filter" style="flex:1 1 140px;min-width:0">
                                <span>"Decision rule"</span>
                                <select
                                    data-testid="schedule-policy-rule"
                                    style="max-width:100%;min-width:0"
                                    on:change=move |event| schedule_policy_rule.set(event_target_value(&event))
                                >
                                    {["majority", "unanimous", "chair"].into_iter().map(|rule| {
                                        view! {
                                            <option value=rule selected=move || schedule_policy_rule.get() == rule>
                                                {rule}
                                            </option>
                                        }
                                    }).collect_view()}
                                </select>
                            </label>
                            <label class="filter" style="flex:1 1 100px;min-width:0">
                                <span>"Quorum"</span>
                                <input
                                    data-testid="schedule-policy-quorum"
                                    style="min-width:0;max-width:100%"
                                    prop:value=move || schedule_policy_quorum.get()
                                    on:input=move |event| schedule_policy_quorum.set(event_target_value(&event))
                                    placeholder="1"
                                />
                            </label>
                        </div>
                    })}
                    <div>
                        <button
                            class="btn primary"
                            type="submit"
                            data-testid="schedule-submit"
                            disabled=move || schedule_busy.get()
                        >
                            {move || if schedule_busy.get() { "Scheduling…" } else { "Schedule meeting" }}
                        </button>
                    </div>
                </form>
            })}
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
    let stream_state = RwSignal::new(StreamState::Connecting);
    let stream_refusal = RwSignal::new(Option::<String>::None);
    let subscription = RwSignal::new(Option::<Subscription>::None);
    let subscribed_for = RwSignal::new(Option::<String>::None);
    // Form inputs live at component level so a `meetings.get` refetch does not clear them.
    let invite_kind = RwSignal::new("app_user".to_owned());
    let invite_id = RwSignal::new(String::new());
    let invite_seat = RwSignal::new("member".to_owned());
    let respond_response = RwSignal::new("accepted".to_owned());
    let agenda_kind = RwSignal::new("approval".to_owned());
    let agenda_id = RwSignal::new(String::new());
    let position_item = RwSignal::new(String::new());
    let position_stance = RwSignal::new("approve".to_owned());
    let position_rationale = RwSignal::new(String::new());
    let position_conditions = RwSignal::new(String::new());
    let position_commitment_owner = RwSignal::new(String::new());
    let position_commitment_due = RwSignal::new(String::new());
    let minutes_approval_id = RwSignal::new(String::new());
    let minutes_title = RwSignal::new(String::new());
    let minutes_lines = RwSignal::new(String::new());
    let detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = params.get().get("id");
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

    // The single subscription for the room's own `meeting:{id}` topic (the rail skips the
    // meeting subject topic, `chat.rs`). A frame refetches the row and bumps
    // `conversation_events` so the rail and canvas reads follow the same frame. `sse.rs`
    // reports a 403 once and stops retrying; a transient failure backs off and reconnects, and
    // its refusal text is cleared when the stream is live again or a frame arrives (a
    // successful reconnect is not a refusal).
    Effect::new(move |_| {
        let tenant = ctx.tenant.get();
        let topic = params.get().get("id").map(|id| format!("meeting:{id}"));
        let key = topic.as_ref().map(|topic| format!("{:?}|{topic}", tenant));
        if subscribed_for.get_untracked() == key {
            return;
        }
        subscription.with_untracked(|current| {
            if let Some(sub) = current {
                sub.abort();
            }
        });
        subscribed_for.set(key);
        let Some(topic) = topic else {
            subscription.set(None);
            stream_refusal.set(None);
            return;
        };
        stream_refusal.set(None);
        stream_state.set(StreamState::Connecting);
        let client = ctx.client();
        let refresh_ctx = ctx;
        match subscribe_reported(
            client,
            topic,
            None,
            move |frame: Result<Frame, ApiError>| match frame {
                Ok(frame) => {
                    stream_refusal.set(None);
                    if frame.event != "stream.live" {
                        refresh.update(|value| *value += 1);
                        refresh_ctx.conversation_events.update(|count| *count += 1);
                    }
                }
                Err(error) => {
                    stream_refusal.set(Some(format!("Live updates refused: {error}")));
                }
            },
            move |state| {
                if state == StreamState::Live {
                    stream_refusal.set(None);
                }
                stream_state.set(state);
            },
        ) {
            Ok(sub) => subscription.set(Some(sub)),
            Err(error) => stream_refusal.set(Some(format!("Live updates refused: {error}"))),
        }
    });
    on_cleanup(move || {
        subscription.with_untracked(|current| {
            if let Some(sub) = current {
                sub.abort();
            }
        });
    });
    let client = ctx.client();

    view! {
        <section class="screen">
            <p
                class="muted"
                data-testid="meeting-stream-state"
                data-stream=move || stream_label(stream_state.get())
                aria-live="polite"
            >
                "Live updates: " {move || stream_label(stream_state.get())}
            </p>
            {move || stream_refusal.get().map(|message| view! {
                <div class="callout warn" role="status" data-testid="meeting-stream-refusal" style="overflow-wrap:anywhere">
                    <p>{message}</p>
                </div>
            })}
            {move || {
                let message = notice.get();
                (!message.is_empty()).then(|| view! {
                    <div class="callout warn" role="status" data-testid="meeting-notice" style="overflow-wrap:anywhere">
                        <p>{message}</p>
                    </div>
                })
            }}
            // No <Suspense> here: the room refetches on live frames, and in leptos 0.9-rc a
            // refetch that lands while the first load is settling can strand the boundary on
            // its fallback forever. Match the resource inline (as ThreadsPanel does) so the
            // previous row stays visible during a reload and `None` is the only loading state.
            {move || match detail.get() {
                None => view! { <p class="muted">"Reading…"</p> }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(detail)) => {
                        let meeting = detail.meeting.clone();
                        let id = meeting.id.clone();
                        let scheduled = meeting.status == "scheduled";
                        let live = meeting.status == "live";
                        let closed = meeting.status == "closed";
                        let open_items = detail.instruments.open_items;
                        let can_open = ctx.has_action("meetings.open");
                        let can_close = ctx.has_action("meetings.close");
                        let can_close_item = ctx.has_action("meetings.close_item");
                        let can_defer = ctx.has_action("meetings.defer");
                        let can_position = ctx.has_action("meetings.position");
                        let can_invite = ctx.has_action("meetings.invite");
                        let can_respond = ctx.has_action("meetings.respond");
                        let can_agenda_add = ctx.has_action("meetings.agenda_add");
                        let can_minutes = ctx.has_action("meetings.minutes_publish");
                        let instruments = detail.instruments.clone();
                        let agenda = detail.agenda.clone();
                        let attendance = detail.attendance.clone();
                        let positions = detail.positions.clone();
                        let first_item = agenda.first().map(|item| item.id.clone());
                        let open_agenda: Vec<AgendaRow> = agenda
                            .iter()
                            .filter(|item| item.outcome.is_none())
                            .cloned()
                            .collect();
                        let default_item = open_agenda.first().map(|item| item.id.clone());
                        let id_open = id.clone();
                        let id_close = id.clone();
                        let client_open = client.clone();
                        let client_close = client.clone();
                        let client_item = client.clone();
                        let client_defer = client.clone();
                        let client_position = client.clone();
                        let id_agenda_add = id.clone();
                        let client_agenda_add = client.clone();
                        let id_invite = id.clone();
                        let client_invite = client.clone();
                        let id_respond = id.clone();
                        let client_respond = client.clone();
                        let id_position_form = id.clone();
                        let client_position_form = client.clone();
                        let id_minutes = id.clone();
                        let client_minutes = client.clone();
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
                            {(can_agenda_add && (scheduled || live)).then(move || {
                                view! {
                                    <form
                                        class="formrow"
                                        data-testid="meeting-agenda-add-form"
                                        style="margin-bottom:12px"
                                        on:submit=move |event| {
                                            event.prevent_default();
                                            let input = json!({
                                                "meeting_id": id_agenda_add.clone(),
                                                "resolved_kind": agenda_kind.get_untracked(),
                                                "resolved_id": agenda_id.get_untracked().trim(),
                                                "evidence_refs": [],
                                            });
                                            run_action(client_agenda_add.clone(), "meetings.agenda_add", input, refresh, set_notice);
                                        }
                                    >
                                        <label class="filter">
                                            <span>"Kind"</span>
                                            <select
                                                data-testid="agenda-add-kind"
                                                style="max-width:100%;min-width:0"
                                                on:change=move |event| agenda_kind.set(event_target_value(&event))
                                            >
                                                {["approval", "register_item", "asset", "cadence"].into_iter().map(|kind| {
                                                    view! {
                                                        <option value=kind selected=move || agenda_kind.get() == kind>
                                                            {kind}
                                                        </option>
                                                    }
                                                }).collect_view()}
                                            </select>
                                        </label>
                                        <label class="filter" style="flex:1 1 240px;min-width:0">
                                            <span>"Resolved id"</span>
                                            <input
                                                data-testid="agenda-add-id"
                                                style="min-width:0;max-width:100%"
                                                prop:value=move || agenda_id.get()
                                                on:input=move |event| agenda_id.set(event_target_value(&event))
                                                placeholder="approval, register item, asset or cadence uuid"
                                            />
                                        </label>
                                        <button class="btn" type="submit" data-testid="agenda-add-submit">
                                            "Add agenda item"
                                        </button>
                                    </form>
                                }
                            })}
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
                            {(can_invite && (scheduled || live)).then(move || {
                                view! {
                                    <form
                                        class="formrow"
                                        data-testid="meeting-invite-form"
                                        style="margin:8px 0 12px"
                                        on:submit=move |event| {
                                            event.prevent_default();
                                            let input = json!({
                                                "meeting_id": id_invite.clone(),
                                                "participant_kind": invite_kind.get_untracked(),
                                                "participant_id": invite_id.get_untracked().trim(),
                                                "seat": invite_seat.get_untracked(),
                                            });
                                            run_action(client_invite.clone(), "meetings.invite", input, refresh, set_notice);
                                        }
                                    >
                                        <label class="filter">
                                            <span>"Kind"</span>
                                            <select
                                                data-testid="invite-kind"
                                                style="max-width:100%;min-width:0"
                                                on:change=move |event| invite_kind.set(event_target_value(&event))
                                            >
                                                {["app_user", "job_binding"].into_iter().map(|kind| {
                                                    view! {
                                                        <option value=kind selected=move || invite_kind.get() == kind>
                                                            {kind}
                                                        </option>
                                                    }
                                                }).collect_view()}
                                            </select>
                                        </label>
                                        <label class="filter" style="flex:1 1 240px;min-width:0">
                                            <span>"Participant id"</span>
                                            <input
                                                data-testid="invite-participant-id"
                                                style="min-width:0;max-width:100%"
                                                prop:value=move || invite_id.get()
                                                on:input=move |event| invite_id.set(event_target_value(&event))
                                                placeholder="user or binding uuid"
                                            />
                                        </label>
                                        <label class="filter">
                                            <span>"Seat"</span>
                                            <select
                                                data-testid="invite-seat"
                                                style="max-width:100%;min-width:0"
                                                on:change=move |event| invite_seat.set(event_target_value(&event))
                                            >
                                                {["chair", "member", "presenter", "observer", "delegate"].into_iter().map(|seat| {
                                                    view! {
                                                        <option value=seat selected=move || invite_seat.get() == seat>
                                                            {seat}
                                                        </option>
                                                    }
                                                }).collect_view()}
                                            </select>
                                        </label>
                                        <button class="btn" type="submit" data-testid="invite-submit">
                                            "Invite"
                                        </button>
                                    </form>
                                }
                            })}
                            {can_respond.then(move || {
                                view! {
                                    <form
                                        class="formrow"
                                        data-testid="meeting-respond-form"
                                        style="margin:8px 0 12px"
                                        on:submit=move |event| {
                                            event.prevent_default();
                                            let input = json!({
                                                "meeting_id": id_respond.clone(),
                                                "response": respond_response.get_untracked(),
                                            });
                                            run_action(client_respond.clone(), "meetings.respond", input, refresh, set_notice);
                                        }
                                    >
                                        <label class="filter">
                                            <span>"Your response"</span>
                                            <select
                                                data-testid="respond-response"
                                                style="max-width:100%;min-width:0"
                                                on:change=move |event| respond_response.set(event_target_value(&event))
                                            >
                                                {["accepted", "declined", "tentative"].into_iter().map(|response| {
                                                    view! {
                                                        <option value=response selected=move || respond_response.get() == response>
                                                            {response}
                                                        </option>
                                                    }
                                                }).collect_view()}
                                            </select>
                                        </label>
                                        <button class="btn" type="submit" data-testid="respond-submit">
                                            "Send RSVP"
                                        </button>
                                    </form>
                                }
                            })}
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
                            {live.then(move || {
                                if !can_position {
                                    return view! { <span/> }.into_any();
                                }
                                if open_agenda.is_empty() {
                                    return view! {
                                        <p class="muted">"No open agenda item to record a position on."</p>
                                    }.into_any();
                                }
                                let options = open_agenda;
                                view! {
                                    <form
                                        class="panel"
                                        data-testid="meeting-position-form"
                                        style="margin:8px 0 12px;display:flex;flex-direction:column;gap:8px"
                                        on:submit=move |event| {
                                            event.prevent_default();
                                            let selected = position_item.get_untracked();
                                            let item_id = if selected.is_empty() {
                                                default_item.clone().unwrap_or_default()
                                            } else {
                                                selected
                                            };
                                            if item_id.is_empty() {
                                                set_notice.set("Refused · choose an agenda item".to_owned());
                                                return;
                                            }
                                            let owner = position_commitment_owner.get_untracked().trim().to_owned();
                                            let due = position_commitment_due.get_untracked().trim().to_owned();
                                            if owner.is_empty() != due.is_empty() {
                                                set_notice.set("Refused · a commitment names both an owner and a due date".to_owned());
                                                return;
                                            }
                                            let conditions = non_empty_lines(&position_conditions.get_untracked());
                                            let mut input = json!({
                                                "meeting_id": id_position_form.clone(),
                                                "agenda_item_id": item_id,
                                                "stance": position_stance.get_untracked(),
                                                "rationale": position_rationale.get_untracked().trim(),
                                                "conditions": conditions,
                                                "surface": "web",
                                            });
                                            if !owner.is_empty() {
                                                input["commitment"] = json!({"owner": owner, "by": due});
                                            }
                                            run_action(client_position_form.clone(), "meetings.position", input, refresh, set_notice);
                                        }
                                    >
                                        <h3 style="margin:0">"Record a position"</h3>
                                        <div class="formrow" style="flex-wrap:wrap;align-items:flex-end">
                                            <label class="filter" style="flex:1 1 220px;min-width:0">
                                                <span>"Agenda item"</span>
                                                <select
                                                    data-testid="position-item"
                                                    style="width:100%;max-width:100%;min-width:0"
                                                    on:change=move |event| position_item.set(event_target_value(&event))
                                                >
                                                    {options.iter().map(|item| {
                                                        let item_value = item.id.clone();
                                                        let selected_value = item.id.clone();
                                                        let label = format!(
                                                            "{} {} · {}",
                                                            item.sequence,
                                                            item.resolved_kind,
                                                            short_id(Some(&item.id)),
                                                        );
                                                        view! {
                                                            <option value=item_value selected=move || position_item.get() == selected_value>
                                                                {label}
                                                            </option>
                                                        }
                                                    }).collect_view()}
                                                </select>
                                            </label>
                                            <label class="filter" style="flex:0 1 180px;min-width:0">
                                                <span>"Stance"</span>
                                                <select
                                                    data-testid="position-stance"
                                                    style="max-width:100%;min-width:0"
                                                    on:change=move |event| position_stance.set(event_target_value(&event))
                                                >
                                                    {["approve", "approve_with_conditions", "reject", "abstain", "request_evidence"].into_iter().map(|stance| {
                                                        view! {
                                                            <option value=stance selected=move || position_stance.get() == stance>
                                                                {stance}
                                                            </option>
                                                        }
                                                    }).collect_view()}
                                                </select>
                                            </label>
                                        </div>
                                        <label class="filter" style="min-width:0">
                                            <span>"Rationale"</span>
                                            <textarea
                                                data-testid="position-rationale"
                                                rows="2"
                                                style="width:100%;min-width:0;max-width:100%"
                                                prop:value=move || position_rationale.get()
                                                on:input=move |event| position_rationale.set(event_target_value(&event))
                                                placeholder="Why this stance"
                                            ></textarea>
                                        </label>
                                        <label class="filter" style="min-width:0">
                                            <span>"Conditions (one per line, optional)"</span>
                                            <textarea
                                                data-testid="position-conditions"
                                                rows="2"
                                                style="width:100%;min-width:0;max-width:100%"
                                                prop:value=move || position_conditions.get()
                                                on:input=move |event| position_conditions.set(event_target_value(&event))
                                                placeholder="Add a rollback plan"
                                            ></textarea>
                                        </label>
                                        <div class="formrow" style="flex-wrap:wrap;align-items:flex-end">
                                            <label class="filter" style="flex:1 1 200px;min-width:0">
                                                <span>"Commitment owner (optional)"</span>
                                                <input
                                                    data-testid="position-commitment-owner"
                                                    style="min-width:0;max-width:100%"
                                                    prop:value=move || position_commitment_owner.get()
                                                    on:input=move |event| position_commitment_owner.set(event_target_value(&event))
                                                    placeholder="who commits"
                                                />
                                            </label>
                                            <label class="filter" style="flex:1 1 160px;min-width:0">
                                                <span>"Commitment due (YYYY-MM-DD, optional)"</span>
                                                <input
                                                    data-testid="position-commitment-due"
                                                    style="min-width:0;max-width:100%"
                                                    prop:value=move || position_commitment_due.get()
                                                    on:input=move |event| position_commitment_due.set(event_target_value(&event))
                                                    placeholder="2027-01-15"
                                                />
                                            </label>
                                        </div>
                                        <div>
                                            <button class="btn" type="submit" data-testid="position-submit">
                                                "Record position"
                                            </button>
                                        </div>
                                    </form>
                                }.into_any()
                            })}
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
                            {(can_minutes && (live || closed)).then(move || {
                                view! {
                                    <form
                                        class="panel"
                                        data-testid="meeting-minutes-form"
                                        style="margin:8px 0 12px;display:flex;flex-direction:column;gap:8px"
                                        on:submit=move |event| {
                                            event.prevent_default();
                                            let lines = match parse_minutes_lines(&minutes_lines.get_untracked()) {
                                                Ok(lines) => lines,
                                                Err(message) => {
                                                    set_notice.set(format!("Refused · {message}"));
                                                    return;
                                                }
                                            };
                                            let input = json!({
                                                "meeting_id": id_minutes.clone(),
                                                "approval_id": minutes_approval_id.get_untracked().trim(),
                                                "title": minutes_title.get_untracked().trim(),
                                                "lines": lines,
                                            });
                                            run_action(client_minutes.clone(), "meetings.minutes_publish", input, refresh, set_notice);
                                        }
                                    >
                                        <h2>"Minutes"</h2>
                                        <div class="formrow" style="flex-wrap:wrap;align-items:flex-end">
                                            <label class="filter" style="flex:1 1 240px;min-width:0">
                                                <span>"Approval id"</span>
                                                <input
                                                    data-testid="minutes-approval-id"
                                                    style="min-width:0;max-width:100%"
                                                    prop:value=move || minutes_approval_id.get()
                                                    on:input=move |event| minutes_approval_id.set(event_target_value(&event))
                                                    placeholder="approved chair approval uuid"
                                                />
                                            </label>
                                            <label class="filter" style="flex:1 1 220px;min-width:0">
                                                <span>"Title"</span>
                                                <input
                                                    data-testid="minutes-title"
                                                    style="min-width:0;max-width:100%"
                                                    prop:value=move || minutes_title.get()
                                                    on:input=move |event| minutes_title.set(event_target_value(&event))
                                                    placeholder="Minutes title"
                                                />
                                            </label>
                                        </div>
                                        <label class="filter" style="min-width:0">
                                            <span>"Lines (optional — one per line as <agenda item id>: <text>)"</span>
                                            <textarea
                                                data-testid="minutes-lines"
                                                rows="2"
                                                style="width:100%;min-width:0;max-width:100%"
                                                prop:value=move || minutes_lines.get()
                                                on:input=move |event| minutes_lines.set(event_target_value(&event))
                                                placeholder="agenda-item-uuid: approved with conditions"
                                            ></textarea>
                                        </label>
                                        <div>
                                            <button class="btn" type="submit" data-testid="minutes-submit">
                                                "Publish minutes"
                                            </button>
                                        </div>
                                    </form>
                                }
                            })}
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
            }}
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
