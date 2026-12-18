//! The persistent chat rail (SPEC_V2 §6.9, §10.5.1; decisions D-A, D94).
//!
//! One conversation surface in the shell: the conversation list, the new-conversation control
//! (recipient roster from `GET /api/copilot/agents` and the route's derived subject), the turns,
//! the composer and the proposal controls. The rail subscribes to `conversation:{id}` and the
//! subject topic derived from the route; a 403 stops the retry inside `sse.rs` and is shown as a
//! refusal here. The turn renderer lives here once and is shared with the `/copilot` screen.

use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{use_location, use_navigate};
use serde::Deserialize;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, Client, InvokeOptions};
use crate::components::{Empty, age, short_id};
use crate::sse::{Frame, Subscription, subscribe};
use crate::state::AppCtx;

// ── wire shapes shared with the canvas host and the copilot screen ───────────────────────────

/// One `conversation_turn` row (`GET …/turns` and the `POST …/turns` envelope).
#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct Turn {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub seq: i32,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub meta: Value,
    #[serde(default)]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct TurnPage {
    #[serde(default)]
    pub items: Vec<Turn>,
}

/// One page of the caller's conversations (`GET /api/copilot/conversations`).
#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct Conversation {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub subject_kind: Option<String>,
    #[serde(default)]
    pub subject_id: Option<String>,
    #[serde(default)]
    pub position_id: Option<String>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ConversationsPage {
    #[serde(default)]
    pub items: Vec<Conversation>,
}

/// One conversational seat from `GET /api/copilot/agents`.
#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct Agent {
    #[serde(default)]
    pub position_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub job_key: String,
    #[serde(default)]
    pub scope: Value,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AgentsPage {
    #[serde(default)]
    pub agents: Vec<Agent>,
}

/// The hydrated surface returned by `GET /api/copilot/conversations/{id}/surface`
/// (`{"surface": null}` reads as `None`).
#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct SurfacePayload {
    #[serde(default)]
    pub surface_id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub subject_kind: String,
    #[serde(default)]
    pub subject_id: Option<String>,
    pub document: Value,
}

#[derive(Clone, Debug, Deserialize)]
struct SurfaceResponse {
    #[serde(default)]
    surface: Option<SurfacePayload>,
}

/// Read the conversation's current hydrated surface, or `None` when it has shown none.
pub async fn fetch_surface(
    client: &Client,
    conversation_id: &str,
) -> Result<Option<SurfacePayload>, ApiError> {
    let value = client
        .get(&format!(
            "/api/copilot/conversations/{conversation_id}/surface"
        ))
        .await?;
    let response: SurfaceResponse = serde_json::from_value(value)
        .map_err(|error| ApiError::Network(format!("surface: {error}")))?;
    Ok(response.surface)
}

/// Fetch a conversation's turns (the last 100; newest first in the rail is the server's order,
/// ascending by `seq`).
pub async fn fetch_turns(client: &Client, conversation_id: &str) -> Result<Vec<Turn>, ApiError> {
    let value = client
        .get(&format!(
            "/api/copilot/conversations/{conversation_id}/turns?limit=100"
        ))
        .await?;
    let page: TurnPage = serde_json::from_value(value)
        .map_err(|error| ApiError::Network(format!("turns: {error}")))?;
    Ok(page.items)
}

// ── subject derived from the route ──────────────────────────────────────────────────────────

/// The subject the route binds the rail to (`SPEC_V2 §6.9`): `/projects/:id` → project,
/// `/portfolio/:programme_id` → programme, `/meetings/:id` → meeting, `/card/:card_id` → card,
/// `/approvals` → approval. Every other route has no subject.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subject {
    pub kind: &'static str,
    pub id: Option<String>,
}

impl Subject {
    pub fn new(kind: &'static str, id: Option<String>) -> Self {
        Self { kind, id }
    }

    /// The SSE topic for the subject (`<aggregate>:<uuid>`, or the aggregate for `/approvals`,
    /// which has no single row in the route).
    pub fn topic(&self) -> String {
        match &self.id {
            Some(id) => format!("{}:{id}", self.kind),
            None => self.kind.to_owned(),
        }
    }

    /// The human label shown in the rail's subject line.
    pub fn label(&self) -> String {
        match &self.id {
            Some(id) => format!("{} · {}", self.kind, short_id(Some(id))),
            None => self.kind.to_owned(),
        }
    }
}

/// Derive the subject from a route pathname. Unknown or malformed paths have no subject.
pub fn route_subject(path: &str) -> Option<Subject> {
    let segments: Vec<&str> = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    match segments.as_slice() {
        ["projects", id] => Some(Subject::new("project", Some((*id).to_owned()))),
        ["portfolio", id] => Some(Subject::new("programme", Some((*id).to_owned()))),
        ["meetings", id] => Some(Subject::new("meeting", Some((*id).to_owned()))),
        ["card", id] => Some(Subject::new("card", Some((*id).to_owned()))),
        ["approvals"] => Some(Subject::new("approval", None)),
        _ => None,
    }
}

fn url_encode(value: &str) -> String {
    js_sys::encode_uri_component(value)
        .as_string()
        .unwrap_or_else(|| value.to_owned())
}

/// Create a conversation through the route (`POST /api/copilot/conversations`). The subject
/// pair is sent only when it has an id: the server refuses a lone kind.
pub async fn create_conversation(
    ctx: AppCtx,
    subject: Option<Subject>,
    position_id: Option<String>,
) -> Result<String, String> {
    let mut body = serde_json::Map::new();
    body.insert(
        "title".to_owned(),
        json!(format!(
            "Conversation {}",
            chrono::Utc::now().format("%H:%M")
        )),
    );
    if let Some(subject) = subject
        && let Some(id) = subject.id
    {
        body.insert("subject_kind".to_owned(), json!(subject.kind));
        body.insert("subject_id".to_owned(), json!(id));
    }
    if let Some(position_id) = position_id
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty())
    {
        body.insert("position_id".to_owned(), json!(position_id));
    }
    match ctx
        .client()
        .post("/api/copilot/conversations", Value::Object(body))
        .await
    {
        Ok(value) => value
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| "the conversation response carried no id".to_owned()),
        Err(error) => Err(error.to_string()),
    }
}

/// Create a project request and its conversation in one step (the rail's "New request").
///
/// `POST /api/copilot/conversations` accepts a subject pair only when both members are present
/// and the subject row exists, so the request is created first through the real
/// `project_requests.create` action (`external_ref` is its identity key; `external_origin`
/// names this client) and the conversation is then anchored to it (`subject_kind`
/// `"project_request"`, `subject_id` the request id), optionally bound to the chosen seat.
pub async fn create_request_conversation(
    ctx: AppCtx,
    title: &str,
    position_id: Option<String>,
) -> Result<(String, String), String> {
    if !ctx.has_action("project_requests.create") {
        return Err("this tenant does not offer project_requests.create to your role".to_owned());
    }
    let mut input = serde_json::Map::new();
    input.insert(
        "external_ref".to_owned(),
        json!(format!(
            "conveyor-web-{}-{}",
            chrono::Utc::now().timestamp_millis(),
            (js_sys::Math::random() * 1_000_000.0) as u32
        )),
    );
    input.insert("external_origin".to_owned(), json!("conveyor.web"));
    input.insert("payload".to_owned(), json!({ "title": title }));
    if let Some(user_id) = ctx
        .me
        .get_untracked()
        .map(|me| me.principal.id)
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty())
    {
        input.insert("requested_by".to_owned(), json!(user_id));
    }
    let invocation = ctx
        .client()
        .invoke(
            "project_requests.create",
            Value::Object(input),
            InvokeOptions::default(),
        )
        .await
        .map_err(|error| error.to_string())?;
    let request_id = invocation
        .output
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| "project_requests.create returned no request id".to_owned())?;
    let subject = Subject::new("project_request", Some(request_id.clone()));
    let conversation_id = create_conversation(ctx, Some(subject), position_id).await?;
    Ok((request_id, conversation_id))
}

// ── shared turn rendering (copilot screen + rail: one implementation) ───────────────────────

/// The turn list, rendered identically in the `/copilot` canvas home and the chat rail.
#[component]
pub fn TurnList(turns: Vec<Turn>) -> impl IntoView {
    if turns.is_empty() {
        view! { <Empty message="No turn yet. Ask for something.".to_owned()/> }.into_any()
    } else {
        view! {
            <div class="turns">
                {turns.into_iter().map(|turn| {
                    let mine = turn.role == "user";
                    view! {
                        <div
                            class=if mine { "turn user" } else { "turn assistant" }
                            data-turn-id=turn.id.clone()
                        >
                            <div class="th">
                                <span class="pill muted">{turn.role.clone()}</span>
                                <span class="muted">{age(turn.created_at)}</span>
                            </div>
                            <p>{turn.body.clone()}</p>
                            <span class="adv muted mono">
                                {format!("turn {} · {}", turn.seq, short_id(Some(&turn.id)))}
                            </span>
                        </div>
                    }
                }).collect_view()}
            </div>
        }
        .into_any()
    }
}

/// The proposal a turn stopped at; deciding it is an ordinary `approvals.decide` invocation.
#[component]
pub fn ProposalPanel(
    proposal: String,
    on_decide: Callback<(String, &'static str)>,
) -> impl IntoView {
    let short = short_id(Some(&proposal));
    let approve = proposal.clone();
    let reject = proposal;
    view! {
        <section class="panel" style="margin-top:12px" data-testid="proposal-panel">
            <div class="ph">
                <span>"Proposal"</span>
                <span class="muted mono">{short}</span>
            </div>
            <p class="muted">
                "The turn stopped at a proposal. Deciding it is an ordinary approval; approve to execute it, reject to leave the tenant unchanged."
            </p>
            <div style="display:flex;gap:8px">
                <button class="btn primary" on:click=move |_| on_decide.run((approve.clone(), "approve"))>
                    "Approve and run"
                </button>
                <button class="btn" on:click=move |_| on_decide.run((reject.clone(), "reject"))>
                    "Reject"
                </button>
            </div>
        </section>
    }
}

// ── the rail ────────────────────────────────────────────────────────────────────────────────

fn conversation_label(conversation: &Conversation) -> String {
    let title = conversation.title.trim();
    if title.is_empty() {
        format!("Conversation {}", short_id(Some(&conversation.id)))
    } else {
        title.to_owned()
    }
}

fn conversation_meta(conversation: &Conversation) -> String {
    let subject = match (&conversation.subject_kind, &conversation.subject_id) {
        (Some(kind), Some(id)) => format!("{kind} {}", short_id(Some(id))),
        (Some(kind), None) => kind.clone(),
        _ => "generic".to_owned(),
    };
    let when = age(conversation.updated_at);
    if when == "—" {
        subject
    } else {
        format!("{subject} · {when}")
    }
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

/// The persistent right chat rail. Mounted once by the shell for every signed-in route.
#[component]
pub fn ChatRail() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let pathname = use_location().pathname;
    let navigate = use_navigate();
    let notice = RwSignal::new(Option::<String>::None);
    let stream_refusal = RwSignal::new(Option::<String>::None);
    let draft = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let recipient = RwSignal::new(String::new());
    let bind_subject = RwSignal::new(true);
    let subscription = RwSignal::new(Option::<Subscription>::None);
    let subscribed_for = RwSignal::new(Option::<String>::None);

    // A tenant switch starts a fresh session view: no conversation from another tenant stays
    // selected and no refusal from the previous stream lingers.
    let last_tenant = RwSignal::new(ctx.tenant.get_untracked());
    Effect::new(move |_| {
        let tenant = ctx.tenant.get();
        if last_tenant.get_untracked() != tenant {
            last_tenant.set(tenant);
            ctx.conversation.set(None);
            ctx.chat_proposal.set(None);
            notice.set(None);
            stream_refusal.set(None);
        }
    });

    // Selecting another conversation clears the previous conversation's proposal/notice.
    let last_conversation = RwSignal::new(ctx.conversation.get_untracked());
    Effect::new(move |_| {
        let current = ctx.conversation.get();
        if last_conversation.get_untracked() != current {
            last_conversation.set(current);
            ctx.chat_proposal.set(None);
            notice.set(None);
        }
    });

    let conversations = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _events = ctx.conversation_events.get();
        let path = pathname.get();
        let client = ctx.client();
        async move {
            let subject = route_subject(&path);
            let mut path_q = String::from("/api/copilot/conversations?limit=50");
            // Only a row-anchored subject filters the list: `/approvals` has no single row, so
            // its conversations are created without a subject pair and the list stays unfiltered.
            if let Some(subject) = &subject
                && let Some(id) = &subject.id
            {
                path_q.push_str("&subject_kind=");
                path_q.push_str(&url_encode(subject.kind));
                path_q.push_str("&subject_id=");
                path_q.push_str(&url_encode(id));
            }
            let value = client.get(&path_q).await?;
            serde_json::from_value::<ConversationsPage>(value)
                .map_err(|error| ApiError::Network(format!("conversations: {error}")))
        }
    });
    let retry_conversations = Callback::new(move |_| conversations.refetch());

    let agents = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _me = ctx.me.get();
        let client = ctx.client();
        async move {
            let value = client.get("/api/copilot/agents").await?;
            serde_json::from_value::<AgentsPage>(value)
                .map_err(|error| ApiError::Network(format!("agents: {error}")))
        }
    });

    let turns = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _events = ctx.conversation_events.get();
        let id = ctx.conversation.get();
        let client = ctx.client();
        async move {
            let items: Vec<Turn> = match id {
                Some(id) => fetch_turns(&client, &id).await?,
                None => Vec::new(),
            };
            Ok::<Vec<Turn>, ApiError>(items)
        }
    });
    let retry_turns = Callback::new(move |_| turns.refetch());

    // The subject's conversations are the rail's default when the route names a subject row.
    Effect::new(move |_| {
        if ctx.conversation.get_untracked().is_some() {
            return;
        }
        let path = pathname.get();
        let Some(subject) = route_subject(&path) else {
            return;
        };
        if subject.id.is_none() {
            return;
        }
        if let Some(Ok(page)) = conversations.get()
            && let Some(first) = page.items.first()
        {
            ctx.conversation.set(Some(first.id.clone()));
        }
    });

    // Subscribe to the active conversation and the route's subject topic. One stream per topic
    // set; an identical topic set is not resubscribed. A 403 is reported once and stops the
    // retry inside `sse.rs`.
    Effect::new(move |_| {
        let _tenant = ctx.tenant.get();
        let id = ctx.conversation.get();
        let path = pathname.get();
        let subject = route_subject(&path);
        let mut topics: Vec<String> = Vec::new();
        if let Some(id) = &id {
            topics.push(format!("conversation:{id}"));
        }
        if let Some(subject) = &subject {
            topics.push(subject.topic());
        }
        let key = if topics.is_empty() {
            None
        } else {
            Some(topics.join(","))
        };
        if subscribed_for.get_untracked() == key {
            return;
        }
        subscription.with_untracked(|current| {
            if let Some(sub) = current {
                sub.abort();
            }
        });
        subscribed_for.set(key.clone());
        let Some(topics) = key else {
            subscription.set(None);
            stream_refusal.set(None);
            return;
        };
        stream_refusal.set(None);
        let client = ctx.client();
        let refresh_ctx = ctx;
        match subscribe(
            client,
            topics,
            None,
            move |frame: Result<Frame, ApiError>| match frame {
                Ok(frame) => {
                    if frame.event != "stream.live" {
                        refresh_ctx.conversation_events.update(|count| *count += 1);
                    }
                }
                Err(error) => {
                    stream_refusal.set(Some(format!("Live updates refused: {error}")));
                }
            },
        ) {
            Ok(sub) => subscription.set(Some(sub)),
            Err(error) => {
                stream_refusal.set(Some(format!("Live updates refused: {error}")));
            }
        }
    });

    on_cleanup(move || {
        subscription.with_untracked(|current| {
            if let Some(sub) = current {
                sub.abort();
            }
        });
    });

    let select = Callback::new(move |id: String| {
        if ctx.conversation.get_untracked().as_deref() != Some(id.as_str()) {
            ctx.chat_proposal.set(None);
            notice.set(None);
            draft.set(String::new());
            ctx.conversation.set(Some(id));
        }
    });

    let start = Callback::new(move |_: ()| {
        let path = pathname.get_untracked();
        let subject = if bind_subject.get_untracked() {
            route_subject(&path)
        } else {
            None
        };
        let position_id = {
            let value = recipient.get_untracked();
            (!value.trim().is_empty()).then(|| value.clone())
        };
        let ctx = ctx;
        busy.set(true);
        notice.set(None);
        draft.set(String::new());
        leptos::task::spawn_local(async move {
            match create_conversation(ctx, subject, position_id).await {
                Ok(id) => {
                    ctx.chat_proposal.set(None);
                    ctx.conversation.set(Some(id));
                    ctx.conversation_events.update(|count| *count += 1);
                    notice.set(None);
                }
                Err(error) => notice.set(Some(error)),
            }
            busy.set(false);
        });
    });

    // "New request": a `project_request` conversation (created through the real
    // `project_requests.create` action so the subject row exists first), on the chosen recipient
    // seat when one is picked, then the canvas home so the intake surface can be shown.
    let new_request = Callback::new(move |_: ()| {
        let position_id = {
            let value = recipient.get_untracked();
            let value = value.trim().to_owned();
            (!value.is_empty()).then_some(value)
        };
        let ctx = ctx;
        let navigate = navigate.clone();
        busy.set(true);
        notice.set(None);
        draft.set(String::new());
        leptos::task::spawn_local(async move {
            match create_request_conversation(ctx, "New project request", position_id).await {
                Ok((_request_id, conversation_id)) => {
                    ctx.chat_proposal.set(None);
                    ctx.conversation.set(Some(conversation_id));
                    ctx.conversation_events.update(|count| *count += 1);
                    notice.set(None);
                    navigate("/copilot", NavigateOptions::default());
                }
                Err(error) => notice.set(Some(error)),
            }
            busy.set(false);
        });
    });

    let send = Callback::new(move |_: ()| {
        let Some(id) = ctx.conversation.get_untracked() else {
            notice.set(Some("Start a conversation first.".into()));
            return;
        };
        let body = draft.get_untracked().trim().to_owned();
        if body.is_empty() {
            notice.set(Some("Write a message first.".into()));
            return;
        }
        let ctx = ctx;
        busy.set(true);
        notice.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .client()
                .post(
                    &format!("/api/copilot/conversations/{id}/turns"),
                    json!({ "body": body }),
                )
                .await
            {
                Ok(value) => {
                    draft.set(String::new());
                    ctx.chat_proposal.set(
                        value
                            .get("proposal_id")
                            .and_then(Value::as_str)
                            .map(str::to_owned),
                    );
                    ctx.conversation_events.update(|count| *count += 1);
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
            busy.set(false);
        });
    });

    let decide = Callback::new(move |(id, decision): (String, &'static str)| {
        let ctx = ctx;
        notice.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "approvals.decide",
                    json!({ "approval_id": id, "decision": decision }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => {
                    ctx.chat_proposal.set(None);
                    ctx.conversation_events.update(|count| *count += 1);
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });

    view! {
        <aside id="chat-rail" class="chat-rail" aria-label="Chat rail" data-testid="chat-rail">
            <header class="chat-rail-head">
                <div class="chat-rail-heading">
                    <h2>"Chat"</h2>
                    <div class="muted chat-subject" data-testid="chat-subject">
                        {move || match route_subject(&pathname.get()) {
                            Some(subject) => format!("Subject: {}", subject.label()),
                            None => "No subject on this page".to_owned(),
                        }}
                    </div>
                </div>
                <button
                    type="button"
                    class="btn small chat-rail-close"
                    data-testid="chat-rail-close"
                    aria-label="Close chat rail"
                    on:click=move |_| ctx.rail_open.set(false)
                >
                    "Close"
                </button>
            </header>

            {move || stream_refusal.get().map(|message| view! {
                <div class="callout warn chat-refusal" role="status" data-testid="chat-stream-refusal">
                    <p>{message}</p>
                </div>
            })}
            {move || notice.get().map(|message| view! {
                <div class="callout warn chat-notice" role="status" data-testid="chat-notice">
                    <p>{message}</p>
                </div>
            })}

            <section class="chat-new" aria-label="New conversation">
                <div class="ph"><span>"New conversation"</span></div>
                <label class="chat-field">
                    <span class="muted">"Recipient"</span>
                    <select
                        aria-label="Recipient"
                        data-testid="chat-recipient"
                        prop:value=move || recipient.get()
                        on:change=move |event| recipient.set(event_target_value(&event))
                    >
                        <option value="">"Generic copilot"</option>
                        {move || match agents.get() {
                            Some(Ok(page)) => page.agents.into_iter().map(|agent| {
                                let id = agent.position_id.clone();
                                let label = format!("{} · {}", agent.title, agent.job_key);
                                view! { <option value=id>{label}</option> }
                            }).collect_view().into_any(),
                            Some(Err(error)) => view! {
                                <option value="">{format!("Agents unavailable: {error}")}</option>
                            }.into_any(),
                            None => view! { <option value="">"Loading agents…"</option> }.into_any(),
                        }}
                    </select>
                </label>
                {move || route_subject(&pathname.get())
                    .filter(|subject| subject.id.is_some())
                    .map(|subject| view! {
                        <label class="chat-bind">
                            <input
                                type="checkbox"
                                data-testid="chat-bind-subject"
                                prop:checked=move || bind_subject.get()
                                on:change=move |event| bind_subject.set(event_target_checked(&event))
                            />
                            {format!("Bind to this {}", subject.kind)}
                        </label>
                    })}
                <div style="display:flex;gap:8px;flex-wrap:wrap">
                    <button
                        type="button"
                        class="btn primary"
                        data-testid="chat-new"
                        on:click=move |_| start.run(())
                        disabled=move || busy.get()
                    >
                        "New conversation"
                    </button>
                    {move || ctx.has_action("project_requests.create").then(|| view! {
                        <button
                            type="button"
                            class="btn"
                            data-testid="chat-new-request"
                            title="Create a project request and a conversation anchored to it"
                            on:click=move |_| new_request.run(())
                            disabled=move || busy.get()
                        >
                            "New request"
                        </button>
                    })}
                </div>
                <p class="muted" style="font-size:11px;margin:6px 0 0">
                    "New request starts a project_request conversation on the chosen recipient seat so the manager can show the intake form."
                </p>
            </section>

            <section class="chat-conversations" aria-label="Conversations">
                <div class="ph">
                    <span>"Conversations"</span>
                    <span class="muted">
                        {move || match conversations.get() {
                            Some(Ok(page)) => page.items.len().to_string(),
                            _ => "—".to_owned(),
                        }}
                    </span>
                </div>
                {move || match conversations.get() {
                    None => view! { <p class="muted">"Reading conversations…"</p> }.into_any(),
                    Some(Err(error)) => view! {
                        <div class="callout warn" role="alert" data-testid="chat-list-error">
                            <p>{error.to_string()}</p>
                            <button class="btn small" on:click=move |_| retry_conversations.run(())>
                                "Try again"
                            </button>
                        </div>
                    }.into_any(),
                    Some(Ok(page)) => {
                        if page.items.is_empty() {
                            view! {
                                <Empty message="No conversations yet. Start one above.".to_owned()/>
                            }.into_any()
                        } else {
                            view! {
                                <div class="chat-list">
                                    {page.items.into_iter().map(|conversation| {
                                        let id = conversation.id.clone();
                                        let id_for_selected = conversation.id.clone();
                                        let id_for_click = conversation.id.clone();
                                        let label = conversation_label(&conversation);
                                        let meta = conversation_meta(&conversation);
                                        view! {
                                            <button
                                                type="button"
                                                class="chat-list-item"
                                                class:selected=move || {
                                                    ctx.conversation.get().as_deref()
                                                        == Some(id_for_selected.as_str())
                                                }
                                                data-testid="chat-conversation"
                                                data-conversation-id=id
                                                on:click=move |_| select.run(id_for_click.clone())
                                            >
                                                <span class="chat-list-title">{label}</span>
                                                <span class="chat-list-meta muted">{meta}</span>
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }
                }}
            </section>

            <section class="chat-thread" aria-label="Conversation">
                <div class="ph">
                    <span>"Conversation"</span>
                    <span class="muted mono">
                        {move || short_id(ctx.conversation.get().as_deref())}
                    </span>
                </div>
                {move || match ctx.conversation.get() {
                    None => view! {
                        <p class="muted">"Start or select a conversation to chat."</p>
                    }.into_any(),
                    Some(_) => view! {
                        {move || match turns.get() {
                            None => view! { <p class="muted">"Reading turns…"</p> }.into_any(),
                            Some(Err(error)) => view! {
                                <div class="callout warn" role="alert" data-testid="chat-turns-error">
                                    <p>{error.to_string()}</p>
                                    <button class="btn small" on:click=move |_| retry_turns.run(())>
                                        "Try again"
                                    </button>
                                </div>
                            }.into_any(),
                            Some(Ok(items)) => view! { <TurnList turns=items/> }.into_any(),
                        }}
                        <form class="composer" on:submit=move |event| {
                            event.prevent_default();
                            send.run(());
                        }>
                            <textarea
                                rows="3"
                                prop:value=move || draft.get()
                                on:input=move |event| draft.set(event_target_value(&event))
                                placeholder="Ask the copilot to do something in this tenant."
                            ></textarea>
                            <button class="btn primary" type="submit" disabled=move || busy.get()>
                                {move || if busy.get() { "Thinking…" } else { "Send" }}
                            </button>
                        </form>
                    }.into_any(),
                }}
                {move || ctx.chat_proposal.get().map(|id| view! {
                    <ProposalPanel proposal=id on_decide=decide/>
                })}
            </section>
        </aside>
    }
}
