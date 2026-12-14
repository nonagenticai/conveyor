//! Proposals — an AI proposes, a person previews and decides (§8, W7).
//!
//! The AI's half is `studio.propose`, a `studio:propose` (machine) action: an AI job binding
//! asks the compose transport for a typed RFC 6902 patch and the action stores it as a
//! `proposal` document. The person's half is `studio.proposal_decide`: preview returns the exact
//! diff an acceptance would write, accept applies the patch as one normal timeline revision
//! attributed to the decider and recording the proposal id, reject writes no timeline revision.
//! Every version guard is the server's; this panel renders the typed refusal verbatim and never
//! invents a merge.

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions, Problem};
use crate::state::AppCtx;

use super::ctx::EditorCtx;

/// One proposal list row, from `documents.list` filtered to `meta.studio.role = proposal`.
fn proposal_rows(items: Vec<Value>) -> Vec<Value> {
    items
        .into_iter()
        .filter(|row| row.pointer("/meta/studio/role").and_then(Value::as_str) == Some("proposal"))
        .collect()
}

/// A short single-line rendering of a JSON value for the diff and patch tables.
fn compact(value: Option<&Value>) -> String {
    let text = value.cloned().unwrap_or(Value::Null).to_string();
    if text.chars().count() > 120 {
        let mut short: String = text.chars().take(117).collect();
        short.push('…');
        short
    } else {
        text
    }
}

/// The panel's signals; `Copy`, so every row and handler can own a copy.
#[derive(Clone, Copy)]
struct ProposalState {
    editor: EditorCtx,
    rows: RwSignal<Vec<Value>>,
    detail: RwSignal<Option<Value>>,
    diff: RwSignal<Option<Value>>,
    notice: RwSignal<Option<String>>,
    busy: RwSignal<bool>,
    intent: RwSignal<String>,
    budget: RwSignal<String>,
}

impl ProposalState {
    fn new(editor: EditorCtx) -> Self {
        Self {
            editor,
            rows: RwSignal::new(Vec::new()),
            detail: RwSignal::new(None),
            diff: RwSignal::new(None),
            notice: RwSignal::new(None),
            busy: RwSignal::new(false),
            intent: RwSignal::new(String::new()),
            budget: RwSignal::new(String::new()),
        }
    }

    fn requestable(self) -> bool {
        self.editor.app.has_action("studio.propose")
    }

    fn decidable(self) -> bool {
        self.editor.app.has_action("studio.proposal_decide")
    }

    /// The card whose proposal documents the list reads.
    fn card_id(self) -> Option<String> {
        self.editor
            .project
            .get_untracked()
            .map(|project| project.card.id)
            .filter(|id| !id.is_empty())
    }

    fn refresh(self) {
        spawn_local(async move { self.reload().await });
    }

    async fn reload(self) {
        let Some(card_id) = self.card_id() else {
            return;
        };
        match self
            .editor
            .app
            .client()
            .invoke(
                "documents.list",
                json!({ "card_id": card_id, "limit": 50 }),
                InvokeOptions::default(),
            )
            .await
        {
            Ok(invocation) => {
                let items = invocation
                    .output
                    .get("items")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                self.rows.set(proposal_rows(items));
            }
            Err(error) => self.notice.set(Some(format!(
                "documents.list could not read this card's proposals: {error}"
            ))),
        }
    }

    fn select(self, document_id: String) {
        self.diff.set(None);
        spawn_local(async move {
            match self
                .editor
                .app
                .client()
                .invoke(
                    "documents.get",
                    json!({ "id": document_id }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => {
                    let body = invocation
                        .output
                        .get("body")
                        .and_then(Value::as_str)
                        .and_then(|text| serde_json::from_str::<Value>(text).ok());
                    self.detail.set(body);
                }
                Err(error) => self
                    .notice
                    .set(Some(format!("the proposal could not be read: {error}"))),
            }
        });
    }

    /// Request a proposal from the AI actor (`studio.propose`).
    fn request(self) {
        if self.busy.get_untracked() {
            return;
        }
        let intent = self.intent.get_untracked().trim().to_owned();
        if intent.is_empty() {
            self.notice.set(Some(
                "Name what the AI should change before requesting.".to_owned(),
            ));
            return;
        }
        let budget = match self.budget.get_untracked().trim() {
            "" => None,
            raw => match raw.parse::<u32>() {
                Ok(value) => Some(value),
                Err(_) => {
                    self.notice
                        .set(Some("The token budget must be a whole number.".to_owned()));
                    return;
                }
            },
        };
        let Some(timeline) = self.editor.timeline.get_untracked() else {
            return;
        };
        self.busy.set(true);
        self.notice.set(None);
        spawn_local(async move {
            let mut input = json!({
                "document_id": timeline.document_id,
                "base_version": timeline.version,
                "intent": intent,
            });
            if let Some(budget) = budget {
                input["budget_tokens"] = json!(budget);
            }
            let answer = self
                .editor
                .app
                .client()
                .invoke_problem("studio.propose", input, InvokeOptions::default())
                .await;
            self.busy.set(false);
            match answer {
                Ok(invocation) => {
                    let id = invocation
                        .output
                        .get("proposal_document_id")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                    let operations = invocation
                        .output
                        .get("patch")
                        .and_then(Value::as_array)
                        .map(Vec::len)
                        .unwrap_or(0);
                    self.notice.set(Some(format!(
                        "The AI proposed {operations} operation(s); preview them before deciding."
                    )));
                    self.intent.set(String::new());
                    self.reload().await;
                    if !id.is_empty() {
                        self.select(id);
                    }
                }
                Err((error, problem)) => self.fail(error, problem),
            }
        });
    }

    /// Preview, accept or reject one proposal. The server owns every guard.
    fn decide(self, row: &Value, decision: &'static str, preview: bool) {
        if self.busy.get_untracked() {
            return;
        }
        let proposal_id = row
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let proposal_version = row.get("version").and_then(Value::as_u64).unwrap_or(0);
        if proposal_id.is_empty() || proposal_version == 0 {
            self.notice
                .set(Some("The proposal row names no id or version.".to_owned()));
            return;
        }
        let Some(timeline) = self.editor.timeline.get_untracked() else {
            return;
        };
        self.busy.set(true);
        self.notice.set(None);
        spawn_local(async move {
            let answer = self
                .editor
                .app
                .client()
                .invoke_problem(
                    "studio.proposal_decide",
                    json!({
                        "proposal_document_id": proposal_id,
                        "decision": decision,
                        "expected_proposal_version": proposal_version,
                        "expected_timeline_version": timeline.version,
                        "preview": preview,
                    }),
                    InvokeOptions::default(),
                )
                .await;
            self.busy.set(false);
            match answer {
                Ok(invocation) => {
                    let outcome = invocation
                        .output
                        .get("decision")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                    match outcome.as_str() {
                        "preview" => {
                            let paths = invocation
                                .output
                                .pointer("/diff/paths")
                                .and_then(Value::as_array)
                                .map(Vec::len)
                                .unwrap_or(0);
                            self.diff.set(invocation.output.get("diff").cloned());
                            self.notice.set(Some(format!(
                                "Preview: {paths} path(s) would change; nothing was written."
                            )));
                        }
                        "accept" => {
                            let version = invocation
                                .output
                                .get("timeline_version")
                                .and_then(Value::as_u64)
                                .unwrap_or(0);
                            self.notice.set(Some(format!(
                                "Accepted as revision {version}; the revision names the proposal."
                            )));
                            self.diff.set(None);
                            self.detail.set(None);
                            self.reload().await;
                            self.editor.reload_timeline().await;
                            self.editor.refresh_revisions();
                        }
                        "reject" => {
                            self.notice.set(Some(
                                "Rejected: no timeline revision was written.".to_owned(),
                            ));
                            self.diff.set(None);
                            self.detail.set(None);
                            self.reload().await;
                        }
                        other => self.notice.set(Some(format!(
                            "The decision answered {other:?}; nothing changed."
                        ))),
                    }
                }
                Err((error, problem)) => self.fail(error, problem),
            }
        });
    }

    /// Render a typed refusal verbatim, and the conflict diff when the answer carries one.
    fn fail(self, error: ApiError, problem: Problem) {
        self.diff.set(None);
        if let Some(current) = problem.current.clone() {
            if current.get("paths").is_some() {
                self.diff.set(Some(json!({
                    "schema": "studio.proposal-diff/1",
                    "stale": true,
                    "paths": current.get("paths").cloned().unwrap_or(Value::Array(Vec::new())),
                    "conflict": current,
                })));
            }
        }
        // `ApiError` already carries the problem's sentence and machine code.
        self.notice.set(Some(error.to_string()));
    }
}

#[component]
pub fn Proposals() -> impl IntoView {
    let ctx = expect_context::<EditorCtx>();
    let app = expect_context::<AppCtx>();
    let state = ProposalState::new(ctx);

    Effect::new(move |_| {
        if !app.has_action("studio.project_get") {
            return;
        }
        // Subscribe to the project: the card id arrives with the project read, after mount.
        let Some(project) = state.editor.project.get() else {
            return;
        };
        if !project.card.id.is_empty() {
            state.refresh();
        }
    });

    let requestable = move || state.requestable();
    let decidable = move || state.decidable();
    let busy = move || state.busy.get();
    view! {
        <section
            class="panel editor-wide"
            data-testid="editor-proposals"
            aria-labelledby="editor-proposals-title"
        >
            <div class="panel-head">
                <div>
                    <h2 id="editor-proposals-title">"AI proposals"</h2>
                    <p class="muted">
                        "An AI job binding proposes a typed patch; a person previews it. Accept writes one normal revision attributed to the person and naming the proposal; reject writes none."
                    </p>
                </div>
                <div class="toolbar" role="toolbar" aria-label="Proposal controls">
                    <button
                        class="btn small"
                        data-testid="editor-proposals-refresh"
                        disabled=busy
                        on:click=move |_| state.refresh()
                    >
                        "Refresh"
                    </button>
                </div>
            </div>
            <div class="toolbar">
                <label class="field">
                    <span>"What should the AI change?"</span>
                    <input
                        type="text"
                        data-testid="editor-proposal-intent"
                        aria-label="Proposal intent"
                        placeholder="tighten the opening and add a lower third"
                        prop:value=move || state.intent.get()
                        disabled=move || !requestable() || busy()
                        on:input=move |event| state.intent.set(event_target_value(&event))
                    />
                </label>
                <label class="field">
                    <span>"Token budget (optional)"</span>
                    <input
                        type="number"
                        min="1"
                        max="16384"
                        data-testid="editor-proposal-budget"
                        aria-label="Proposal token budget"
                        prop:value=move || state.budget.get()
                        disabled=move || !requestable() || busy()
                        on:input=move |event| state.budget.set(event_target_value(&event))
                    />
                </label>
                <button
                    class="btn"
                    data-testid="editor-proposal-request"
                    disabled=move || !requestable() || busy()
                    on:click=move |_| state.request()
                >
                    "Request a proposal"
                </button>
            </div>
            {move || (!requestable()).then(|| view! {
                <div class="planned-inline" data-testid="editor-proposals-machine-note" role="note">
                    <strong>"Proposals are requested by an AI job binding."</strong>
                    " "
                    "studio.propose declares the machine scope studio:propose and is refused for a person's session; a proposal that arrives here is decided below."
                </div>
            })}
            {move || (!decidable()).then(|| view! {
                <div class="planned-inline" data-testid="editor-proposals-readonly" role="note">
                    <strong>"This role cannot decide proposals."</strong>
                    " "
                    "studio.proposal_decide is not in this role's manifest, so the proposal documents below are read-only."
                </div>
            })}
            <p
                class=move || if state.notice.get().is_some() { "notice" } else { "muted" }
                role="status"
                aria-live="polite"
                data-testid="editor-proposals-notice"
            >
                {move || state.notice.get().unwrap_or_default()}
            </p>
            <div class="tablewrap">
                <table class="table" data-testid="editor-proposal-list">
                    <thead>
                        <tr>
                            <th scope="col">"Proposal"</th>
                            <th scope="col">"Status"</th>
                            <th scope="col">"Decision"</th>
                            <th scope="col">"Version"</th>
                            <th scope="col">"Actions"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || {
                            let rows = state.rows.get();
                            if rows.is_empty() {
                                return view! {
                                    <tr>
                                        <td colspan="5" class="muted" data-testid="editor-proposals-empty">
                                            "No proposal documents on this card yet."
                                        </td>
                                    </tr>
                                }.into_any();
                            }
                            rows.into_iter().map(|row| {
                                let id = row.get("id").and_then(Value::as_str).unwrap_or("").to_owned();
                                let title = row.get("title").and_then(Value::as_str).unwrap_or("—").to_owned();
                                let status = row.get("status").and_then(Value::as_str).unwrap_or("—").to_owned();
                                let decision = row
                                    .pointer("/meta/studio/decision/decision")
                                    .and_then(Value::as_str)
                                    .unwrap_or("pending")
                                    .to_owned();
                                // The decision is attributed to the person who made it; the
                                // list row's last editor is that person after a decision.
                                let decided_by = row
                                    .get("updated_by_name")
                                    .and_then(Value::as_str)
                                    .filter(|_| decision != "pending")
                                    .map(str::to_owned);
                                let version = row.get("version").and_then(Value::as_u64).unwrap_or(0);
                                let select_id = id.clone();
                                let preview_row = row.clone();
                                let accept_row = row.clone();
                                let reject_row = row.clone();
                                view! {
                                    <tr data-testid="editor-proposal-row" data-proposal-id=id.clone()>
                                        <td>
                                            <strong>{title}</strong>
                                            <br/>
                                            <span class="muted mono">{id.clone()}</span>
                                        </td>
                                        <td>{status}</td>
                                        <td>
                                            {decision}
                                            {decided_by.map(|name| view! {
                                                <br/>
                                                <span class="muted" data-testid="editor-proposal-decided-by">
                                                    {format!("by {name}")}
                                                </span>
                                            })}
                                        </td>
                                        <td class="mono">{format!("v{version}")}</td>
                                        <td>
                                            <div class="toolbar" role="group" aria-label="Proposal decision">
                                                <button
                                                    class="btn small"
                                                    data-testid="editor-proposal-open"
                                                    on:click=move |_| state.select(select_id.clone())
                                                >
                                                    "Open"
                                                </button>
                                                <button
                                                    class="btn small"
                                                    data-testid="editor-proposal-preview"
                                                    disabled=move || !decidable() || busy()
                                                    on:click=move |_| state.decide(&preview_row, "accept", true)
                                                >
                                                    "Preview"
                                                </button>
                                                <button
                                                    class="btn small primary"
                                                    data-testid="editor-proposal-accept"
                                                    disabled=move || !decidable() || busy()
                                                    on:click=move |_| state.decide(&accept_row, "accept", false)
                                                >
                                                    "Accept"
                                                </button>
                                                <button
                                                    class="btn small"
                                                    data-testid="editor-proposal-reject"
                                                    disabled=move || !decidable() || busy()
                                                    on:click=move |_| state.decide(&reject_row, "reject", false)
                                                >
                                                    "Reject"
                                                </button>
                                            </div>
                                        </td>
                                    </tr>
                                }
                            }).collect_view().into_any()
                        }}
                    </tbody>
                </table>
            </div>
            {move || state.detail.get().map(|body| {
                let intent = body.get("intent").and_then(Value::as_str).unwrap_or("").to_owned();
                let rationale = body.get("rationale").and_then(Value::as_str).unwrap_or("").to_owned();
                let base_version = body
                    .pointer("/timeline/base_version")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                let patch = body.get("patch").and_then(Value::as_array).cloned().unwrap_or_default();
                view! {
                    <div data-testid="editor-proposal-detail">
                        <h3>"The proposed patch"</h3>
                        <p class="muted mono">
                            {format!("base revision {base_version} · {} operation(s)", patch.len())}
                        </p>
                        <p><strong>"Intent: "</strong>{intent}</p>
                        <p data-testid="editor-proposal-rationale">
                            <strong>"Rationale: "</strong>{rationale}
                        </p>
                        <div class="tablewrap">
                            <table class="table" data-testid="editor-proposal-patch">
                                <thead>
                                    <tr>
                                        <th scope="col">"Operation"</th>
                                        <th scope="col">"Path"</th>
                                        <th scope="col">"Value"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {patch.into_iter().map(|operation| {
                                        let op = operation.get("op").and_then(Value::as_str).unwrap_or("—").to_owned();
                                        let path = operation.get("path").and_then(Value::as_str).unwrap_or("—").to_owned();
                                        let value = compact(operation.get("value").or_else(|| operation.get("from")));
                                        view! {
                                            <tr data-testid="editor-proposal-op">
                                                <td class="mono">{op}</td>
                                                <td class="mono">{path}</td>
                                                <td class="mono">{value}</td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    </div>
                }
            })}
            {move || state.diff.get().map(|diff| {
                let stale = diff.get("stale").and_then(Value::as_bool).unwrap_or(false);
                let paths = diff.get("paths").and_then(Value::as_array).cloned().unwrap_or_default();
                view! {
                    <div data-testid="editor-proposal-diff-panel">
                        <h3>"The diff an acceptance would write"</h3>
                        {stale.then(|| view! {
                            <p class="notice" data-testid="editor-proposal-stale">
                                "The timeline moved under this proposal. Acceptance is refused until the proposal is rebased against the head; nothing is auto-applied."
                            </p>
                        })}
                        <div class="tablewrap">
                            <table class="table" data-testid="editor-proposal-diff">
                                <thead>
                                    <tr>
                                        <th scope="col">"Path"</th>
                                        <th scope="col">"Base"</th>
                                        <th scope="col">"Head"</th>
                                        <th scope="col">"Incoming"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {paths.into_iter().map(|row| view! {
                                        <tr data-testid="editor-proposal-diff-row">
                                            <td class="mono">{row.get("path").and_then(Value::as_str).unwrap_or("").to_owned()}</td>
                                            <td class="mono">{compact(row.get("base"))}</td>
                                            <td class="mono">{compact(row.get("head"))}</td>
                                            <td class="mono">{compact(row.get("incoming"))}</td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    </div>
                }
            })}
        </section>
    }
}
