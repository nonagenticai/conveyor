//! The persistent chat rail (SPEC_V2 §6.9, §10.5.1; decisions D-A, D94).
//!
//! One conversation surface in the shell: the conversation list, the new-conversation control
//! (recipient roster from `GET /api/copilot/agents` and the route's derived subject), the turns,
//! the composer and the proposal controls. The rail subscribes to `conversation:{id}` and the
//! mapped subject topic of the active conversation and of the route (a `project_request`
//! conversation on `/copilot` has no route subject); a 403 stops the retry inside `sse.rs` and is
//! shown as a refusal here. The turn renderer lives here once and is shared with the `/copilot`
//! screen.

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
    #[serde(default)]
    pub next_seq: Option<i32>,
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

/// The last row of a conversations page: the next request continues before it.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct BeforeCursor {
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub id: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ConversationsPage {
    #[serde(default)]
    pub items: Vec<Conversation>,
    #[serde(default)]
    pub next_before: Option<BeforeCursor>,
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

/// The queued async question shown after `POST /api/copilot/conversations/{id}/ask` (S7.2).
/// The answer itself is never polled for: the rail's `conversation:{id}` subscription bumps
/// `conversation_events` and the turns refetch brings the assistant turn in.
#[derive(Clone, Debug, PartialEq, Eq)]
struct AskQueued {
    card_id: String,
    run_id: String,
}

/// The manager `job_key` a subject addresses by default (S7.1): a project, meeting, card or
/// approval asks the project manager; a programme asks the programme manager; a project request
/// asks the manager of its scope (`programme` → programme manager, otherwise project manager).
pub fn default_recipient_job_key(
    subject_kind: Option<&str>,
    scope_kind: Option<&str>,
) -> Option<&'static str> {
    match subject_kind {
        Some("project") => Some("project_manager"),
        Some("programme") => Some("programme_manager"),
        Some("project_request") => Some(if scope_kind == Some("programme") {
            "programme_manager"
        } else {
            "project_manager"
        }),
        Some("meeting" | "card" | "approval") => Some("project_manager"),
        _ => None,
    }
}

/// The roster position the subject preselects: the first agent whose `job_key` is the default
/// manager for the subject. When the subject names an informative scope (a project or programme
/// id, or a project request's `scope_kind`), an agent serving that scope is preferred over the
/// first matching manager; a tenant-wide seat stays the fallback. `None` when the roster has no
/// such conversational seat.
pub fn default_recipient_position(
    agents: &[Agent],
    subject_kind: Option<&str>,
    subject_id: Option<&str>,
    scope_kind: Option<&str>,
) -> Option<String> {
    let job_key = default_recipient_job_key(subject_kind, scope_kind)?;
    let mut fallback = None;
    for agent in agents {
        if agent.job_key != job_key || agent.position_id.trim().is_empty() {
            continue;
        }
        if agent_scope_matches(agent, subject_kind, subject_id, scope_kind) {
            return Some(agent.position_id.clone());
        }
        if fallback.is_none() {
            fallback = Some(agent.position_id.clone());
        }
    }
    fallback
}

/// Whether a roster agent serves the subject's informative scope. A `tenant` scope is the
/// fallback, never a specific match; a project request has no subject row id in the scope, so
/// only its `scope_kind` is compared. A meeting, card or approval subject carries no scope row id
/// on the conversation or the route: its default manager is the project manager (SPEC_V2 §6.9),
/// so a project manager seat serving an informative project or programme scope is preferred over
/// a tenant-wide one.
fn agent_scope_matches(
    agent: &Agent,
    subject_kind: Option<&str>,
    subject_id: Option<&str>,
    scope_kind: Option<&str>,
) -> bool {
    let Some(scope) = agent.scope.as_object() else {
        return false;
    };
    let kind = scope
        .get("kind")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    if kind.is_empty() || kind == "tenant" {
        return false;
    }
    let scope_id = scope
        .get("id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty());
    match subject_kind {
        Some("project") => {
            kind == "project"
                && matches!(
                    (scope_id, subject_id),
                    (Some(left), Some(right)) if left == right
                )
        }
        Some("programme") => {
            kind == "programme"
                && matches!(
                    (scope_id, subject_id),
                    (Some(left), Some(right)) if left == right
                )
        }
        Some("project_request") => matches!(scope_kind, Some(expected) if kind == expected),
        Some("meeting" | "card" | "approval") => matches!(kind, "project" | "programme"),
        _ => false,
    }
}

/// The hydrated surface returned by `GET /api/copilot/conversations/{id}/surface`
/// (`{"surface": null}` reads as `None`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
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

/// Fetch every turn of a conversation, following `next_seq` (`after_seq=`) so a long
/// conversation does not silently truncate at the first page. The server returns turns
/// ascending by `seq`; a non-advancing or repeated cursor stops the walk.
pub async fn fetch_turns(client: &Client, conversation_id: &str) -> Result<Vec<Turn>, ApiError> {
    const MAX_PAGES: usize = 50;
    let mut all = Vec::new();
    let mut after_seq: Option<i32> = None;
    for _ in 0..MAX_PAGES {
        let mut path = format!("/api/copilot/conversations/{conversation_id}/turns?limit=100");
        if let Some(seq) = after_seq {
            path.push_str(&format!("&after_seq={seq}"));
        }
        let value = client.get(&path).await?;
        let page: TurnPage = serde_json::from_value(value)
            .map_err(|error| ApiError::Network(format!("turns: {error}")))?;
        all.extend(page.items);
        after_seq = match page.next_seq {
            Some(next) if after_seq.is_none_or(|prev| next > prev) => Some(next),
            _ => None,
        };
        if after_seq.is_none() {
            break;
        }
    }
    Ok(all)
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

    /// The SSE topic for the subject when its aggregate is mapped and it names a row id.
    pub fn topic(&self) -> Option<String> {
        subject_topic(self.kind, self.id.as_deref())
    }

    /// The human label shown in the rail's subject line.
    pub fn label(&self) -> String {
        match &self.id {
            Some(id) => format!("{} · {}", self.kind, short_id(Some(id))),
            None => self.kind.to_owned(),
        }
    }
}

/// The SSE topic for one subject when the rail may subscribe it. Only a mapped aggregate with a
/// row id is subscribed — the server's `topic_scope` maps `project_request`, `approval`, `project`
/// and `card` (and `meeting`), so the outbox's exact-topic frames reach it. The bare `approval`
/// aggregate is producerless (producers emit `approval:{id}`), and unmapped kinds (`programme`,
/// `portfolio`) fall back to `events:read`; both are skipped rather than opening a stream that
/// delivers nothing or can be refused. `meeting:{id}` is owned by the meeting room's stream, so
/// the rail never opens a second subscription on it.
pub fn subject_topic(kind: &str, id: Option<&str>) -> Option<String> {
    let id = id.map(str::trim).filter(|id| !id.is_empty())?;
    match kind {
        "project_request" | "approval" | "project" | "card" => Some(format!("{kind}:{id}")),
        _ => None,
    }
}

/// The topic the active conversation's subject contributes: its `subject_kind`/`subject_id`
/// from the conversation DTO (`GET /api/copilot/conversations`), only when the subject names a
/// row id and a mapped aggregate. A `project_request` conversation after "New request" sits on
/// `/copilot`, where there is no route subject; an `approval` conversation subscribes
/// `approval:{subject_id}`, never the producerless aggregate.
fn conversation_subject_topic(conversation: Option<&Conversation>) -> Option<String> {
    let conversation = conversation?;
    subject_topic(
        conversation.subject_kind.as_deref()?,
        conversation.subject_id.as_deref(),
    )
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

/// Why a project request could not be turned into a conversation (the rail's "New request").
///
/// `project_requests.create` and `POST /api/copilot/conversations` are two separate writes. When
/// the second fails the request already exists, so the error carries its id: the rail keeps it
/// visible and retries the conversation alone rather than silently orphaning the draft or
/// creating a second request (S4.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RequestConversationError {
    /// The request itself was not created; nothing was written.
    Request(String),
    /// The request was created (`request_id`) but its conversation could not be opened.
    Conversation { request_id: String, message: String },
}

impl std::fmt::Display for RequestConversationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Request(message) => write!(f, "{message}"),
            Self::Conversation {
                request_id,
                message,
            } => write!(
                f,
                "project request {} was created but its conversation could not be opened: {message}",
                short_id(Some(request_id))
            ),
        }
    }
}

/// Create the `project_request` row through the real `project_requests.create` action
/// (`external_ref` is its identity key; `external_origin` names this client) and return its id.
/// The caller anchors a conversation to it with [`anchor_request_conversation`].
pub async fn create_project_request(ctx: AppCtx, title: &str) -> Result<String, String> {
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
    invocation
        .output
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| "project_requests.create returned no request id".to_owned())
}

/// Anchor a conversation to an existing project request (`subject_kind` `"project_request"`,
/// `subject_id` the request id), optionally bound to the chosen seat. Retrying this after the
/// request exists reuses the same request instead of creating a second orphan (S4.4).
pub async fn anchor_request_conversation(
    ctx: AppCtx,
    request_id: &str,
    position_id: Option<String>,
) -> Result<String, String> {
    let subject = Subject::new("project_request", Some(request_id.to_owned()));
    create_conversation(ctx, Some(subject), position_id).await
}

/// Create a project request and its conversation in one step (the rail's "New request").
///
/// `POST /api/copilot/conversations` accepts a subject pair only when both members are present
/// and the subject row exists, so the request is created first and the conversation is then
/// anchored to it. A conversation failure leaves the request id in the error for recovery.
pub async fn create_request_conversation(
    ctx: AppCtx,
    title: &str,
    position_id: Option<String>,
) -> Result<(String, String), RequestConversationError> {
    let request_id = create_project_request(ctx, title)
        .await
        .map_err(RequestConversationError::Request)?;
    let conversation_id = anchor_request_conversation(ctx, &request_id, position_id)
        .await
        .map_err(|message| RequestConversationError::Conversation {
            request_id: request_id.clone(),
            message,
        })?;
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

fn selected_conversation<'a>(
    page: &'a ConversationsPage,
    id: Option<&str>,
) -> Option<&'a Conversation> {
    let id = id?;
    page.items
        .iter()
        .find(|conversation| conversation.id.as_str() == id)
}

/// The recipient agent's `title` for a conversation bound to a seat (roster lookup by
/// `position_id`), falling back to the seat's short id when the roster no longer carries it.
fn conversation_recipient(
    conversation: &Conversation,
    agents: &[(String, String)],
) -> Option<String> {
    let position_id = conversation.position_id.as_deref()?.trim();
    if position_id.is_empty() {
        return None;
    }
    Some(
        agents
            .iter()
            .find(|(id, _)| id.as_str() == position_id)
            .map(|(_, title)| title.trim().to_owned())
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| short_id(Some(position_id))),
    )
}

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
    let recipient_touched = RwSignal::new(false);
    let bind_subject = RwSignal::new(true);
    let subscription = RwSignal::new(Option::<Subscription>::None);
    let subscribed_for = RwSignal::new(Option::<String>::None);
    // S4.4: the request id created before its conversation POST failed, kept until the retry
    // anchors a conversation or the person dismisses it.
    let pending_request = RwSignal::new(Option::<String>::None);
    // S7.2: the last queued board question for the active conversation.
    let ask_state = RwSignal::new(Option::<AskQueued>::None);
    // S7.1: the selected conversation's `project_request` subject id, when it has one.
    let request_subject = RwSignal::new(Option::<String>::None);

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
            ask_state.set(None);
            pending_request.set(None);
            recipient_touched.set(false);
            recipient.set(String::new());
        }
    });

    // Selecting another conversation clears the previous conversation's proposal/notice and
    // queued-question state.
    let last_conversation = RwSignal::new(ctx.conversation.get_untracked());
    Effect::new(move |_| {
        let current = ctx.conversation.get();
        if last_conversation.get_untracked() != current {
            last_conversation.set(current);
            ctx.chat_proposal.set(None);
            notice.set(None);
            ask_state.set(None);
        }
    });

    let conversations = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _events = ctx.conversation_events.get();
        let path = pathname.get();
        let client = ctx.client();
        async move {
            let subject = route_subject(&path);
            const MAX_PAGES: usize = 50;
            let mut all = Vec::new();
            let mut before: Option<BeforeCursor> = None;
            let mut seen = std::collections::HashSet::new();
            for _ in 0..MAX_PAGES {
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
                if let Some(cursor) = before.as_ref() {
                    if !seen.insert((cursor.updated_at.clone(), cursor.id.clone())) {
                        break;
                    }
                    path_q.push_str("&before_updated_at=");
                    path_q.push_str(&url_encode(&cursor.updated_at));
                    path_q.push_str("&before_id=");
                    path_q.push_str(&url_encode(&cursor.id));
                }
                let value = client.get(&path_q).await?;
                let page: ConversationsPage = serde_json::from_value(value)
                    .map_err(|error| ApiError::Network(format!("conversations: {error}")))?;
                all.extend(page.items);
                before = page.next_before;
                if before.is_none() {
                    break;
                }
            }
            Ok::<ConversationsPage, ApiError>(ConversationsPage {
                items: all,
                next_before: None,
            })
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

    // S7.1: the selected conversation's `project_request` subject, so its `scope_kind` can pick
    // the default manager (`programme` → programme manager, otherwise project manager).
    Effect::new(move |_| {
        let selected = ctx.conversation.get();
        let page = conversations.get();
        let id = match page.as_ref() {
            Some(Ok(page)) => selected_conversation(page, selected.as_deref())
                .filter(|row| row.subject_kind.as_deref() == Some("project_request"))
                .and_then(|row| row.subject_id.clone()),
            _ => None,
        };
        request_subject.set(id);
    });

    // The request's `scope_kind`, read through the real `project_requests.get` action when the
    // manifest offers it and the user has not overridden the recipient picker. An absent action
    // or a failed read is surfaced as a recoverable notice while the recipient keeps the
    // project-manager fallback instead of silently pretending the request has no scope.
    let request_scope = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let touched = recipient_touched.get();
        let id = request_subject.get();
        let selected = ctx.conversation.get();
        let page = conversations.get();
        // A conversation's own seat wins over the subject-scope default: when the conversation
        // has a seat, the scope read never picks the recipient, so a failed read must not render
        // the "falls back to the project manager" notice.
        let has_own_seat = match page.as_ref() {
            Some(Ok(page)) => selected_conversation(page, selected.as_deref())
                .and_then(|row| row.position_id.as_deref())
                .map(str::trim)
                .is_some_and(|seat| !seat.is_empty()),
            _ => false,
        };
        let manifest_loaded = ctx.manifest.get().is_some();
        let can_read = ctx.has_action("project_requests.get");
        let client = ctx.client();
        async move {
            if touched || !manifest_loaded || has_own_seat {
                return Ok::<Option<String>, String>(None);
            }
            let Some(id) = id.filter(|id| !id.trim().is_empty()) else {
                return Ok(None);
            };
            if !can_read {
                return Err("project_requests.get is not in this role's manifest".to_owned());
            }
            match client
                .invoke(
                    "project_requests.get",
                    json!({ "id": id }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => Ok(invocation
                    .output
                    .get("scope_kind")
                    .and_then(Value::as_str)
                    .map(str::to_owned)),
                Err(error) => Err(error.to_string()),
            }
        }
    });

    // S7.1: preselect the recipient while the user has not overridden the picker. A selected
    // conversation's own `position_id` wins first: that is the seat the server uses for Ask via
    // board when no override is sent, so the visible recipient matches the asked seat. Otherwise
    // the subject's default manager is selected by `job_key` (preferring an agent serving the
    // subject's informative scope); a project_request resolves its manager from the request's
    // `scope_kind`. A roster read error clears a stale recipient so a seat from a previous route
    // cannot be sent.
    Effect::new(move |_| {
        if recipient_touched.get() {
            return;
        }
        let path = pathname.get();
        let route = route_subject(&path);
        let selected = ctx.conversation.get();
        let page = conversations.get();
        let conversation = match page.as_ref() {
            Some(Ok(page)) => selected_conversation(page, selected.as_deref()),
            _ => None,
        };
        let agents_state = agents.get();
        let agents_page = match &agents_state {
            Some(Ok(page)) => page,
            Some(Err(_)) => {
                let current = recipient.get_untracked();
                if !current.is_empty() {
                    recipient.set(String::new());
                }
                return;
            }
            None => return,
        };
        let raw_seat = conversation
            .and_then(|row| row.position_id.as_deref())
            .map(str::trim)
            .filter(|seat| !seat.is_empty());
        let conversation_seat = raw_seat.and_then(|seat| {
            agents_page
                .agents
                .iter()
                .any(|agent| agent.position_id.trim() == seat)
                .then(|| seat.to_owned())
        });
        let desired = if raw_seat.is_some() {
            // A conversation's own seat wins over the subject default, but only when the roster
            // can render it; a seat the roster no longer carries clears the picker cleanly (the
            // generic option) instead of pointing at a missing option.
            conversation_seat
        } else {
            let subject_kind = route
                .as_ref()
                .map(|subject| subject.kind.to_owned())
                .or_else(|| conversation.and_then(|row| row.subject_kind.clone()));
            let subject_id = route
                .as_ref()
                .and_then(|subject| subject.id.clone())
                .or_else(|| conversation.and_then(|row| row.subject_id.clone()));
            let scope_kind = match subject_kind.as_deref() {
                Some("project_request") => match request_scope.get() {
                    Some(Ok(scope_kind)) => scope_kind,
                    _ => None,
                },
                _ => None,
            };
            default_recipient_position(
                &agents_page.agents,
                subject_kind.as_deref(),
                subject_id.as_deref(),
                scope_kind.as_deref(),
            )
        };
        let current = recipient.get_untracked();
        match desired {
            Some(position_id) => {
                if current != position_id {
                    recipient.set(position_id);
                }
            }
            None => {
                if !current.is_empty() {
                    recipient.set(String::new());
                }
            }
        }
    });

    // The subject's conversations are the rail's default when the route names a subject row.
    // A conversation selected on one row-anchored subject route is not carried onto another: its
    // turns and surface belong to the old subject, and the stream would mix the old conversation
    // with the new route's topic. A route without a row-anchored subject (`/copilot`, where
    // "New request" lands, or `/approvals`) keeps the selected conversation. The loaded page can
    // still be the previous route's while `LocalResource` refetches, so only rows whose subject
    // matches the current route are auto-selected.
    let last_route_subject = RwSignal::new(Option::<Subject>::None);
    Effect::new(move |_| {
        let path = pathname.get();
        let current = route_subject(&path);
        let changed = last_route_subject.get_untracked().as_ref() != current.as_ref();
        if changed {
            let anchored = current.as_ref().is_some_and(|subject| subject.id.is_some());
            if anchored && ctx.conversation.get_untracked().is_some() {
                ctx.conversation.set(None);
            }
            last_route_subject.set(current.clone());
        }
        if ctx.conversation.get_untracked().is_some() {
            return;
        }
        let Some(subject) = current.as_ref().filter(|subject| subject.id.is_some()) else {
            return;
        };
        let Some(id) = subject.id.as_deref() else {
            return;
        };
        if let Some(Ok(page)) = conversations.get()
            && let Some(first) = page.items.first()
            && first.subject_kind.as_deref() == Some(subject.kind)
            && first.subject_id.as_deref() == Some(id)
        {
            ctx.conversation.set(Some(first.id.clone()));
        }
    });

    // Subscribe to the active conversation and the mapped subject topics of the active
    // conversation and the route. One stream per topic set; an identical topic set is not
    // resubscribed. A 403 is reported once and stops the retry inside `sse.rs`. The meeting room
    // owns `meeting:{id}` with its own stream (which also bumps `conversation_events`), so the
    // rail does not open a second subscription on it.
    Effect::new(move |_| {
        let _tenant = ctx.tenant.get();
        let id = ctx.conversation.get();
        let path = pathname.get();
        let selected_topic = {
            let page = conversations.get();
            let selected = id.as_deref();
            match page.as_ref() {
                Some(Ok(page)) => conversation_subject_topic(selected_conversation(page, selected)),
                _ => None,
            }
        };
        let route_topic = route_subject(&path).and_then(|subject| subject.topic());
        let mut topics: Vec<String> = Vec::new();
        if let Some(id) = &id {
            topics.push(format!("conversation:{id}"));
        }
        for topic in [selected_topic, route_topic].into_iter().flatten() {
            if !topics.contains(&topic) {
                topics.push(topic);
            }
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
    // seat when one is picked, then the canvas home so the intake surface can be shown. When the
    // conversation POST fails after the request exists, the request id stays in
    // `pending_request`: the recovery panel shows it and the retry anchors the conversation to
    // that same request instead of creating a second orphan (S4.4).
    let new_request = Callback::new(move |_: ()| {
        if busy.get_untracked() {
            return;
        }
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
            let existing = pending_request.get_untracked();
            let outcome = match existing {
                Some(request_id) => {
                    match anchor_request_conversation(ctx, &request_id, position_id).await {
                        Ok(conversation_id) => Ok((request_id, conversation_id)),
                        Err(message) => Err(RequestConversationError::Conversation {
                            request_id,
                            message,
                        }),
                    }
                }
                None => create_request_conversation(ctx, "New project request", position_id).await,
            };
            match outcome {
                Ok((_request_id, conversation_id)) => {
                    pending_request.set(None);
                    ctx.chat_proposal.set(None);
                    ctx.conversation.set(Some(conversation_id));
                    ctx.conversation_events.update(|count| *count += 1);
                    notice.set(None);
                    navigate("/copilot", NavigateOptions::default());
                }
                Err(error) => {
                    if let RequestConversationError::Conversation { request_id, .. } = &error {
                        pending_request.set(Some(request_id.clone()));
                    }
                    notice.set(Some(error.to_string()));
                }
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
                    ask_state.set(None);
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

    // S7.2: queue the composer's question on the board for the addressed agent. The server
    // creates the card and starts the bound run; the answer turn arrives on the conversation's
    // `conversation:{id}` SSE frame (the subscription above bumps `conversation_events`, which
    // refetches the turns). No polling loop. `position_id` is sent only as an override: when the
    // conversation has no seat, or the user picked a different recipient agent.
    let ask_via_board = Callback::new(move |_: ()| {
        if busy.get_untracked() {
            return;
        }
        let Some(id) = ctx.conversation.get_untracked() else {
            notice.set(Some("Start a conversation first.".into()));
            return;
        };
        let body = draft.get_untracked().trim().to_owned();
        if body.is_empty() {
            notice.set(Some("Write a message first.".into()));
            return;
        }
        let position_id = {
            let picked = recipient.get_untracked().trim().to_owned();
            let seat = {
                let page = conversations.get_untracked();
                match page.as_ref() {
                    Some(Ok(page)) => selected_conversation(page, Some(&id))
                        .and_then(|row| row.position_id.clone())
                        .map(|value| value.trim().to_owned())
                        .filter(|value| !value.is_empty()),
                    _ => None,
                }
            };
            if picked.is_empty() {
                None
            } else if seat.as_deref() == Some(picked.as_str()) {
                None
            } else if seat.is_none() || recipient_touched.get_untracked() {
                Some(picked)
            } else {
                None
            }
        };
        let ctx = ctx;
        busy.set(true);
        notice.set(None);
        ask_state.set(None);
        leptos::task::spawn_local(async move {
            let mut request = serde_json::Map::new();
            request.insert("body".to_owned(), json!(body));
            if let Some(position_id) = position_id {
                request.insert("position_id".to_owned(), json!(position_id));
            }
            match ctx
                .client()
                .post_problem(
                    &format!("/api/copilot/conversations/{id}/ask"),
                    Value::Object(request),
                )
                .await
            {
                Ok(value) => {
                    draft.set(String::new());
                    let card_id = value
                        .get("card_id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    let run_id = value
                        .get("run_id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    ask_state.set(Some(AskQueued { card_id, run_id }));
                    ctx.chat_proposal.set(None);
                    ctx.conversation_events.update(|count| *count += 1);
                }
                Err((error, problem)) => {
                    let code = problem
                        .kind
                        .as_deref()
                        .map(str::trim)
                        .filter(|code| !code.is_empty());
                    let detail = problem
                        .detail
                        .as_deref()
                        .map(str::trim)
                        .filter(|detail| !detail.is_empty());
                    let message = match (code, detail) {
                        (Some(code), Some(detail)) => format!("{code}: {detail}"),
                        (Some(code), None) => code.to_owned(),
                        (None, Some(detail)) => detail.to_owned(),
                        (None, None) => error.to_string(),
                    };
                    // CD-5.1: the ask route runs to the caller's authority, and creating board
                    // work needs `cards:write`. Point a member at the live conversation instead
                    // of leaving a bare 403 they cannot act on.
                    let message = if code == Some("action-forbidden") {
                        format!(
                            "{message}. Your role cannot create board work (cards:write is required); use Send in the live conversation instead."
                        )
                    } else {
                        message
                    };
                    notice.set(Some(message));
                }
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
            {move || request_scope.get().and_then(|result| result.err()).map(|error| view! {
                <div class="callout warn chat-scope-notice" role="status" data-testid="chat-scope-notice">
                    <p>
                        {format!(
                            "The project request's scope could not be read ({error}). The recipient falls back to the project manager; pick a recipient to override."
                        )}
                    </p>
                    <button
                        type="button"
                        class="btn small"
                        data-testid="chat-scope-retry"
                        on:click=move |_| { request_scope.refetch(); }
                    >
                        "Try again"
                    </button>
                </div>
            })}
            {move || pending_request.get().map(|request_id| view! {
                <div
                    class="callout"
                    role="status"
                    data-testid="chat-request-recovery"
                    data-request-id=request_id.clone()
                >
                    <p>
                        "Project request "
                        <span class="mono">{short_id(Some(&request_id))}</span>
                        " was created, but its conversation could not be opened. Retry the conversation to reuse the same request."
                    </p>
                    <div style="display:flex;gap:8px;flex-wrap:wrap">
                        <button
                            type="button"
                            class="btn small"
                            data-testid="chat-request-retry"
                            disabled=move || busy.get()
                            on:click=move |_| new_request.run(())
                        >
                            "Retry conversation"
                        </button>
                        <button
                            type="button"
                            class="btn small"
                            data-testid="chat-request-dismiss"
                            on:click=move |_| {
                                pending_request.set(None);
                                notice.set(None);
                            }
                        >
                            "Dismiss"
                        </button>
                    </div>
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
                        on:change=move |event| {
                            recipient_touched.set(true);
                            recipient.set(event_target_value(&event));
                        }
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
                            let recipients: Vec<(String, String)> = match agents.get() {
                                Some(Ok(roster)) => roster
                                    .agents
                                    .into_iter()
                                    .map(|agent| (agent.position_id, agent.title))
                                    .collect(),
                                _ => Vec::new(),
                            };
                            view! {
                                <div class="chat-list">
                                    {page.items.into_iter().map(|conversation| {
                                        let id = conversation.id.clone();
                                        let id_for_selected = conversation.id.clone();
                                        let id_for_click = conversation.id.clone();
                                        let label = conversation_label(&conversation);
                                        let meta = conversation_meta(&conversation);
                                        let recipient =
                                            conversation_recipient(&conversation, &recipients);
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
                                                {recipient.map(|label| view! {
                                                    <span
                                                        class="chat-list-meta muted"
                                                        data-testid="chat-list-recipient"
                                                    >
                                                        {label}
                                                    </span>
                                                })}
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
                            <div style="display:flex;gap:8px;flex-wrap:wrap">
                                <button
                                    class="btn primary"
                                    type="submit"
                                    data-testid="chat-send"
                                    disabled=move || busy.get()
                                >
                                    {move || if busy.get() { "Thinking…" } else { "Send" }}
                                </button>
                                <button
                                    class="btn"
                                    type="button"
                                    data-testid="chat-ask-board"
                                    title="Queue the question on the board for the recipient agent; the answer returns here"
                                    disabled=move || busy.get()
                                    on:click=move |_| ask_via_board.run(())
                                >
                                    "Ask via board"
                                </button>
                            </div>
                        </form>
                        {move || ask_state.get().map(|queued| view! {
                            <div class="callout" role="status" data-testid="chat-ask-state">
                                <p>
                                    {format!(
                                        "Queued on the board · card {} · run {}",
                                        short_id(Some(&queued.card_id)),
                                        short_id(Some(&queued.run_id)),
                                    )}
                                </p>
                                <p class="muted">
                                    "The answer arrives in this conversation when the recipient agent answers."
                                </p>
                            </div>
                        })}
                    }.into_any(),
                }}
                {move || ctx.chat_proposal.get().map(|id| view! {
                    <ProposalPanel proposal=id on_decide=decide/>
                })}
            </section>
        </aside>
    }
}
