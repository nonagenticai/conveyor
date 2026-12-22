//! The editor's shared state and every write it makes (video-editor-design §7.5).
//!
//! One project signal, one timeline signal, one in-flight patch queue. A gesture queues an
//! operation, the local body updates at once, and the queue debounces at 800 ms (§7.5). The
//! flush is one `studio.timeline_apply` at the version the panel loaded; a stale version is a
//! `409 version_mismatch` whose `studio.conflict/1` body the conflict banner shows with the
//! per-path diff. The queue is never silently dropped: a refusal holds it, and rebase replays
//! it against the head after a dry run.

use std::collections::HashSet;

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::{ApiError, Client, InvokeOptions, Problem};
use crate::state::AppCtx;

use super::super::artifact::sleep_ms;
use super::model::{
    CommentRow, Conflict, PresenceMember, ProjectView, Selection, TICKS_PER_SECOND, ThreadRow,
    TimelineState, any_clip_at, clip_duration, clips, duration_ticks, frame_ticks, integer,
    mint_id, ordered_tracks, selected_clip, track_kind, track_locked,
};
use super::patch::{PatchOp, apply_local, parent_path, value_at};

/// How long an idle inspector field waits before it joins one patch (§7.5).
const AUTOSAVE_MS: i32 = 800;

/// The presence heartbeat interval (§9.3: `studio.presence_report` every 15 s while the screen
/// is open; the roster's TTL is 30 s, twice the interval).
const PRESENCE_POLL_MS: i32 = 15_000;

/// The most pages one `messages.list` walk follows before it stops.
const MESSAGES_MAX_PAGES: usize = 50;

/// Every page of one `messages.list` mode, reading its named list field (`threads` or
/// `messages`). The action carries a mode-specific envelope rather than `items`, so the
/// shared `read_all_rows` does not apply; the cursor travels as the flattened `cursor` input
/// and a repeated cursor stops the walk.
async fn read_messages_field(
    client: &Client,
    input: Value,
    field: &str,
) -> Result<Vec<Value>, ApiError> {
    let mut all = Vec::new();
    let mut cursor: Option<String> = None;
    let mut seen = HashSet::new();
    let mut body = input;
    for _ in 0..MESSAGES_MAX_PAGES {
        match cursor.as_deref() {
            Some(next) if !next.is_empty() => {
                if !seen.insert(next.to_owned()) {
                    break;
                }
                body["cursor"] = Value::String(next.to_owned());
            }
            _ => {
                if let Some(object) = body.as_object_mut() {
                    object.remove("cursor");
                }
            }
        }
        let invocation = client
            .invoke("messages.list", body.clone(), InvokeOptions::default())
            .await?;
        all.extend(
            invocation
                .output
                .get(field)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default(),
        );
        cursor = invocation
            .output
            .get("next_cursor")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if cursor.as_deref().is_none_or(str::is_empty) {
            break;
        }
    }
    Ok(all)
}

/// The editor's state. Every field is an `RwSignal`, so the struct is `Copy` and can move into
/// every event handler and every async task.
#[derive(Clone, Copy)]
pub struct EditorCtx {
    pub app: AppCtx,
    pub card_id: StoredValue<String>,
    pub project: RwSignal<Option<ProjectView>>,
    pub load_error: RwSignal<Option<String>>,
    pub loading: RwSignal<bool>,
    pub timeline: RwSignal<Option<TimelineState>>,
    pub timeline_error: RwSignal<Option<String>>,
    pub selected: RwSignal<Option<Selection>>,
    pub playhead: RwSignal<u64>,
    pub in_point: RwSignal<Option<u64>>,
    pub out_point: RwSignal<Option<u64>>,
    /// Pixels per second on the timeline ruler.
    pub zoom: RwSignal<f64>,
    pub snap: RwSignal<bool>,
    pub trim_mode: RwSignal<bool>,
    pub playing: RwSignal<bool>,
    /// -1 reverse, 0 stopped, 1 forward (J/K/L).
    pub shuttle: RwSignal<i8>,
    pub pending: RwSignal<Vec<PatchOp>>,
    pub flush_gen: RwSignal<u64>,
    pub flushing: RwSignal<bool>,
    /// A conflict pauses the queue until the caller rebases, loads the head or discards.
    pub paused: RwSignal<bool>,
    pub conflict: RwSignal<Option<Conflict>>,
    pub notice: RwSignal<Option<String>>,
    pub revisions: RwSignal<Vec<Value>>,
    /// W8 collaboration: the presence roster, the project card's thread and its notes (§9).
    pub presence: RwSignal<Vec<PresenceMember>>,
    pub presence_error: RwSignal<Option<String>>,
    pub comments: RwSignal<Vec<CommentRow>>,
    pub comments_error: RwSignal<Option<String>>,
    pub project_thread: RwSignal<Option<ThreadRow>>,
    /// The comment composer's draft and in-flight state.
    pub comment_draft: RwSignal<String>,
    pub comment_busy: RwSignal<bool>,
    /// The heartbeat loop's generation: bumping it stops the running loop (card switch or
    /// unmount), so exactly one poller exists per open project.
    pub collab_gen: RwSignal<u64>,
}

impl EditorCtx {
    pub fn new(app: AppCtx) -> Self {
        Self {
            app,
            card_id: StoredValue::new(String::new()),
            project: RwSignal::new(None),
            load_error: RwSignal::new(None),
            loading: RwSignal::new(false),
            timeline: RwSignal::new(None),
            timeline_error: RwSignal::new(None),
            selected: RwSignal::new(None),
            playhead: RwSignal::new(0),
            in_point: RwSignal::new(None),
            out_point: RwSignal::new(None),
            zoom: RwSignal::new(40.0),
            snap: RwSignal::new(true),
            trim_mode: RwSignal::new(false),
            playing: RwSignal::new(false),
            shuttle: RwSignal::new(0),
            pending: RwSignal::new(Vec::new()),
            flush_gen: RwSignal::new(0),
            flushing: RwSignal::new(false),
            paused: RwSignal::new(false),
            conflict: RwSignal::new(None),
            notice: RwSignal::new(None),
            revisions: RwSignal::new(Vec::new()),
            presence: RwSignal::new(Vec::new()),
            presence_error: RwSignal::new(None),
            comments: RwSignal::new(Vec::new()),
            comments_error: RwSignal::new(None),
            project_thread: RwSignal::new(None),
            comment_draft: RwSignal::new(String::new()),
            comment_busy: RwSignal::new(false),
            collab_gen: RwSignal::new(0),
        }
    }

    /// Point the editor at one card and open it. A different id resets every signal.
    pub fn set_card(self, card_id: String) {
        if self.card_id.get_value() == card_id {
            return;
        }
        self.card_id.set_value(card_id);
        self.project.set(None);
        self.timeline.set(None);
        self.load_error.set(None);
        self.timeline_error.set(None);
        self.selected.set(None);
        self.playhead.set(0);
        self.in_point.set(None);
        self.out_point.set(None);
        self.pending.set(Vec::new());
        self.conflict.set(None);
        self.paused.set(false);
        self.playing.set(false);
        self.shuttle.set(0);
        self.revisions.set(Vec::new());
        self.presence.set(Vec::new());
        self.presence_error.set(None);
        self.comments.set(Vec::new());
        self.comments_error.set(None);
        self.project_thread.set(None);
        // Stop the previous project's heartbeat loop before the new timeline starts its own.
        self.collab_gen
            .update(|generation| *generation = generation.wrapping_add(1));
        self.load();
    }

    /// `studio.project_get`, then the timeline pointer through `studio.timeline_get`.
    pub fn load(self) {
        if self.loading.get_untracked() {
            return;
        }
        let card_id = self.card_id.get_value();
        if card_id.is_empty() {
            return;
        }
        self.loading.set(true);
        self.load_error.set(None);
        self.timeline_error.set(None);
        spawn_local(async move {
            let client = self.app.client();
            let answer = client
                .invoke(
                    "studio.project_get",
                    json!({ "card_id": card_id }),
                    InvokeOptions::default(),
                )
                .await;
            match answer {
                Ok(invocation) => match serde_json::from_value::<ProjectView>(invocation.output) {
                    Ok(project) => {
                        let pointer = project.timeline.clone();
                        self.project.set(Some(project));
                        if let Some(pointer) = pointer {
                            if pointer.id.is_empty() {
                                self.timeline_error
                                    .set(Some("the project names an empty timeline id".to_owned()));
                            } else {
                                match self.read_timeline(pointer.id).await {
                                    Ok(state) => self.set_timeline(state),
                                    Err(error) => self.timeline_error.set(Some(error.to_string())),
                                }
                            }
                        }
                    }
                    Err(error) => self.load_error.set(Some(format!(
                        "studio.project_get returned no project: {error}"
                    ))),
                },
                Err(error) => self.load_error.set(Some(error.to_string())),
            }
            self.loading.set(false);
            self.refresh_revisions();
        });
    }

    /// `studio.timeline_create` for a project card that has no active timeline yet.
    pub fn create_timeline(self) {
        let card_id = self.card_id.get_value();
        spawn_local(async move {
            match self
                .app
                .client()
                .invoke(
                    "studio.timeline_create",
                    json!({ "card_id": card_id }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => {
                    self.notice
                        .set(Some("Timeline created at revision 1.".to_owned()));
                    self.load();
                }
                Err(error) => self.timeline_error.set(Some(error.to_string())),
            }
        });
    }

    async fn read_timeline(self, document_id: String) -> Result<TimelineState, ApiError> {
        let invocation = self
            .app
            .client()
            .invoke(
                "studio.timeline_get",
                json!({ "document_id": document_id }),
                InvokeOptions::default(),
            )
            .await?;
        let body = invocation
            .output
            .get("body")
            .cloned()
            .filter(|body| !body.is_null())
            .ok_or_else(|| ApiError::Network("studio.timeline_get returned no body".to_owned()))?;
        let version = invocation
            .output
            .get("version")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let named_versions = invocation
            .output
            .get("named_versions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(TimelineState {
            document_id,
            version,
            body,
            named_versions,
        })
    }

    fn set_timeline(self, state: TimelineState) {
        let first = self.timeline.get_untracked().is_none();
        // A selection addresses array positions; a reload may have fewer clips.
        if let Some(selection) = self.selected.get_untracked() {
            let positions = state
                .body
                .get("tracks")
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0);
            let count = state
                .body
                .get("tracks")
                .and_then(Value::as_array)
                .and_then(|tracks| tracks.get(selection.track))
                .and_then(|track| track.get("clips"))
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0);
            if selection.track >= positions || selection.clip >= count {
                self.selected.set(None);
            }
        }
        let duration = duration_ticks(&state.body);
        if self.playhead.get_untracked() > duration {
            self.playhead.set(duration);
        }
        self.timeline.set(Some(state));
        if first {
            self.start_collab();
        }
    }

    /// Re-read the head and keep any edits queued while the read was in flight.
    pub async fn reload_timeline(self) {
        let Some(state) = self.timeline.get_untracked() else {
            return;
        };
        match self.read_timeline(state.document_id).await {
            Ok(head) => {
                self.set_timeline(head);
                self.reapply_pending();
                self.refresh_revisions();
            }
            Err(error) => self.timeline_error.set(Some(error.to_string())),
        }
    }

    /// Retry a failed timeline read (`studio.timeline_get`) without reopening the project.
    pub fn reload_now(self) {
        spawn_local(async move {
            let document_id = self
                .timeline
                .get_untracked()
                .map(|state| state.document_id)
                .or_else(|| {
                    self.project
                        .get_untracked()
                        .and_then(|project| project.timeline)
                        .map(|pointer| pointer.id)
                });
            let Some(document_id) = document_id else {
                return;
            };
            self.timeline_error.set(None);
            match self.read_timeline(document_id).await {
                Ok(state) => {
                    self.set_timeline(state);
                    self.reapply_pending();
                    self.refresh_revisions();
                }
                Err(error) => self.timeline_error.set(Some(error.to_string())),
            }
        });
    }

    pub fn refresh_revisions(self) {
        let Some(state) = self.timeline.get_untracked() else {
            return;
        };
        let document_id = state.document_id;
        spawn_local(async move {
            let invocation = self
                .app
                .client()
                .invoke(
                    "studio.timeline_revisions",
                    json!({ "document_id": document_id, "limit": 20 }),
                    InvokeOptions::default(),
                )
                .await;
            if let Ok(invocation) = invocation {
                if let Some(items) = invocation.output.get("revisions").and_then(Value::as_array) {
                    self.revisions.set(items.clone());
                }
            }
        });
    }

    // ── W8 collaboration (§9.3, §9.4) ───────────────────────────────────────────────────

    /// Start the presence heartbeat and the comment read. One loop per open project: the
    /// generation is bumped by [`EditorCtx::set_card`], which stops the previous loop.
    fn start_collab(self) {
        let generation = self.collab_gen.get_untracked().wrapping_add(1);
        self.collab_gen.set(generation);
        spawn_local(async move {
            loop {
                if self.collab_gen.get_untracked() != generation {
                    break;
                }
                self.heartbeat().await;
                self.refresh_presence().await;
                self.refresh_comments().await;
                sleep_ms(PRESENCE_POLL_MS).await;
            }
        });
    }

    /// `studio.presence_report`: the invocation row is the heartbeat (§9.3). A failure is
    /// non-fatal — the timeline is still editable; the roster read names the problem.
    async fn heartbeat(self) {
        let Some(state) = self.timeline.get_untracked() else {
            return;
        };
        let _ = self
            .app
            .client()
            .invoke(
                "studio.presence_report",
                json!({"document_id": state.document_id}),
                InvokeOptions::default(),
            )
            .await;
    }

    /// `studio.presence_list`: the roster younger than the 30 s TTL.
    async fn refresh_presence(self) {
        let Some(state) = self.timeline.get_untracked() else {
            return;
        };
        match self
            .app
            .client()
            .invoke(
                "studio.presence_list",
                json!({"document_id": state.document_id}),
                InvokeOptions::default(),
            )
            .await
        {
            Ok(invocation) => {
                let members = invocation
                    .output
                    .get("members")
                    .and_then(Value::as_array)
                    .map(|rows| {
                        rows.iter()
                            .filter_map(|row| {
                                serde_json::from_value::<PresenceMember>(row.clone()).ok()
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                self.presence.set(members);
                self.presence_error.set(None);
            }
            Err(error) => self.presence_error.set(Some(error.to_string())),
        }
    }

    /// The project card's thread, then its notes: both are `messages.list` reads (§9.4). No
    /// thread yet is an empty state the panel names, never a fabricated row.
    async fn refresh_comments(self) {
        if !self.app.has_action("messages.list") {
            return;
        }
        let card_id = self.card_id.get_value();
        if card_id.is_empty() {
            return;
        }
        let client = self.app.client();
        let threads = read_messages_field(
            &client,
            json!({"subject_kind": "card", "subject_id": card_id}),
            "threads",
        )
        .await;
        let thread = match threads {
            Ok(threads) => threads
                .first()
                .and_then(|row| serde_json::from_value::<ThreadRow>(row.clone()).ok()),
            Err(error) => {
                self.comments_error.set(Some(error.to_string()));
                return;
            }
        };
        self.project_thread.set(thread.clone());
        let Some(thread) = thread else {
            self.comments.set(Vec::new());
            self.comments_error.set(None);
            return;
        };
        match read_messages_field(&client, json!({"thread_id": thread.id}), "messages").await {
            Ok(rows) => {
                let rows = rows
                    .iter()
                    .filter_map(|row| serde_json::from_value::<CommentRow>(row.clone()).ok())
                    .collect();
                self.comments.set(rows);
                self.comments_error.set(None);
            }
            Err(error) => self.comments_error.set(Some(error.to_string())),
        }
    }

    /// Refresh the roster and the comments now (the panel's button; the poll runs every 15 s).
    pub fn refresh_collab_now(self) {
        spawn_local(async move {
            self.refresh_presence().await;
            self.refresh_comments().await;
        });
    }

    /// Post the draft as a timecoded comment in the project card's thread. The timecode is the
    /// playhead; the clip/track are the current selection when there is one (§9.4).
    pub fn post_comment(self) {
        let body = self.comment_draft.get_untracked().trim().to_owned();
        if body.is_empty() {
            self.notice.set(Some("A comment needs a body.".to_owned()));
            return;
        }
        let Some(thread) = self.project_thread.get_untracked() else {
            self.notice.set(Some(
                "The project card has no open thread yet; open the thread first.".to_owned(),
            ));
            return;
        };
        let Some(state) = self.timeline.get_untracked() else {
            return;
        };
        let ticks = self.playhead.get_untracked();
        let mut studio = json!({
            "document_id": state.document_id,
            "timecode_ticks": ticks,
        });
        if let Some(selection) = self.selected.get_untracked() {
            if let Some(track_id) = state
                .body
                .get("tracks")
                .and_then(Value::as_array)
                .and_then(|tracks| tracks.get(selection.track))
                .and_then(|track| track.get("id"))
                .and_then(Value::as_str)
            {
                studio["track_id"] = json!(track_id);
            }
            if let Some(clip_id) = selected_clip(&state.body, selection)
                .and_then(|clip| clip.get("id").and_then(Value::as_str).map(str::to_owned))
            {
                studio["clip_id"] = json!(clip_id);
            }
        }
        self.comment_busy.set(true);
        spawn_local(async move {
            let answer = self
                .app
                .client()
                .invoke(
                    "messages.post",
                    json!({
                        "thread_id": thread.id,
                        "to_position_id": thread.position_id,
                        "intent": "inform",
                        "body": body,
                        "meta": {"studio": studio},
                    }),
                    InvokeOptions::default(),
                )
                .await;
            self.comment_busy.set(false);
            match answer {
                Ok(_) => {
                    self.comment_draft.set(String::new());
                    self.notice.set(Some("Comment posted.".to_owned()));
                    self.refresh_comments().await;
                }
                Err(error) => self
                    .notice
                    .set(Some(format!("The comment was refused: {error}"))),
            }
        });
    }

    /// Open the project card's thread (`messages.open_thread`) anchored to one of the caller's
    /// seats. A tenant with no seat is named; the panel never invents one.
    pub fn open_thread(self) {
        if !self.app.has_action("messages.open_thread") {
            return;
        }
        let card_id = self.card_id.get_value();
        if card_id.is_empty() {
            return;
        }
        spawn_local(async move {
            let client = self.app.client();
            let me = client
                .invoke("me.get", json!({}), InvokeOptions::default())
                .await
                .ok()
                .and_then(|invocation| {
                    invocation
                        .output
                        .pointer("/principal/id")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                });
            let seats = client
                .invoke(
                    "positions.list",
                    json!({"status": "active"}),
                    InvokeOptions::default(),
                )
                .await
                .ok()
                .and_then(|invocation| invocation.output.as_array().cloned())
                .unwrap_or_default();
            // A seat the caller holds is the natural anchor; any other existing seat can own a
            // card thread, so it is the fallback when the caller holds none.
            let seat = seats
                .iter()
                .find(|seat| match (&me, seat["holder_user_id"].as_str()) {
                    (Some(me), Some(holder)) => holder == me.as_str(),
                    _ => false,
                })
                .or_else(|| seats.first())
                .and_then(|seat| seat["id"].as_str().map(str::to_owned));
            let Some(seat) = seat else {
                self.notice.set(Some(
                    "The tenant has no seat to anchor the project thread; create one first."
                        .to_owned(),
                ));
                return;
            };
            match client
                .invoke(
                    "messages.open_thread",
                    json!({"subject_kind": "card", "subject_id": card_id, "position_id": seat}),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(_) => {
                    self.notice
                        .set(Some("The project thread is open.".to_owned()));
                    self.refresh_comments().await;
                }
                Err(error) => self
                    .notice
                    .set(Some(format!("The thread was refused: {error}"))),
            }
        });
    }

    /// Move the playhead to a comment's timecode.
    pub fn seek_ticks(self, ticks: u64) {
        let duration = self
            .timeline
            .get_untracked()
            .map(|state| duration_ticks(&state.body))
            .unwrap_or(0);
        self.playhead.set(ticks.min(duration));
    }

    fn reapply_pending(self) {
        let pending = self.pending.get_untracked();
        if pending.is_empty() {
            return;
        }
        if let Some(mut state) = self.timeline.get_untracked() {
            for operation in &pending {
                apply_local(&mut state.body, operation);
            }
            self.timeline.set(Some(state));
        }
    }

    // ── the patch queue (§7.5) ──────────────────────────────────────────────────────────

    /// Queue one operation: apply it locally, coalesce a same-path edit, debounce the flush.
    pub fn queue(self, operation: PatchOp) {
        if !self.can_write() {
            self.notice.set(Some(
                "studio.timeline_apply is not in this role's manifest; the timeline is read-only."
                    .to_owned(),
            ));
            return;
        }
        if let Some(mut state) = self.timeline.get_untracked() {
            apply_local(&mut state.body, &operation);
            self.timeline.set(Some(state));
        }
        self.pending.update(|pending| {
            let coalescable = operation.op == "add" || operation.op == "replace";
            if coalescable {
                if let Some(existing) = pending
                    .iter_mut()
                    .find(|queued| queued.op == operation.op && queued.path == operation.path)
                {
                    existing.value = operation.value.clone();
                    return;
                }
            }
            pending.push(operation);
        });
        self.schedule_flush();
    }

    /// Queue a field edit. An absent field is an RFC 6902 `add`; a known group (`transform`,
    /// `fade`, a transition) is created with its documented defaults first.
    pub fn queue_set(self, path: String, value: Value) {
        let Some(state) = self.timeline.get_untracked() else {
            return;
        };
        if value_at(&state.body, &path).is_some() {
            self.queue(PatchOp::replace(path, value));
            return;
        }
        if let Some(parent) = parent_path(&path)
            && value_at(&state.body, &parent).is_none()
        {
            let name = parent.rsplit('/').next().unwrap_or("");
            let default = match name {
                "transform" => Some(json!({
                    "x": 0.0, "y": 0.0, "scale": 1.0, "rotation_deg": 0.0
                })),
                "fade" => Some(json!({ "in_ticks": 0, "out_ticks": 0 })),
                "transition_in" | "transition_out" => Some(json!({
                    "kind": "cut", "duration_ticks": 0, "alignment": "center"
                })),
                _ => None,
            };
            if let Some(default) = default {
                self.queue(PatchOp::add(parent, default));
            }
        }
        self.queue(PatchOp::add(path, value));
    }

    pub fn queue_remove(self, path: String) {
        self.queue(PatchOp::remove(path));
    }

    /// The editor's write gate: every mutation is one `studio.timeline_apply` (or a history
    /// action); a role without it gets the timeline read-only, never a control that 403s.
    pub fn can_write(self) -> bool {
        self.app.has_action("studio.timeline_apply")
    }

    fn schedule_flush(self) {
        let generation = self.flush_gen.get_untracked().wrapping_add(1);
        self.flush_gen.set(generation);
        spawn_local(async move {
            sleep_ms(AUTOSAVE_MS).await;
            if self.flush_gen.get_untracked() == generation {
                self.flush().await;
            }
        });
    }

    /// Flush now (`Cmd/Ctrl+S`, or a hard undo). Debounce is skipped; the in-flight guard is not.
    pub fn save_now(self) {
        self.flush_gen
            .update(|generation| *generation = generation.wrapping_add(1));
        spawn_local(async move { self.flush().await });
    }

    /// The one in-flight patch (`§7.5`). A refusal keeps the queue; a conflict pauses it.
    pub async fn flush(self) {
        if self.flushing.get_untracked() || self.paused.get_untracked() {
            return;
        }
        if self.pending.get_untracked().is_empty() || self.timeline.get_untracked().is_none() {
            return;
        }
        let mut sent = Vec::new();
        self.pending
            .update(|pending| sent = std::mem::take(pending));
        let count = sent.len();
        self.flushing.set(true);
        let label = Some(format!("{count} editor operation(s)"));
        let answer = self.apply_patch(sent.clone(), label, None, false).await;
        self.flushing.set(false);
        match answer {
            Ok(output) => {
                let version = output.get("version").and_then(Value::as_u64).unwrap_or(0);
                self.notice.set(Some(format!(
                    "Saved revision {version}: {count} operation(s)."
                )));
                self.reload_timeline().await;
                if !self.pending.get_untracked().is_empty() {
                    self.schedule_flush();
                }
            }
            Err((error, problem)) => {
                // The queue is never silently dropped: sent operations go back in front.
                self.pending.update(|pending| {
                    let mut restored = sent;
                    restored.append(pending);
                    *pending = restored;
                });
                self.handle_edit_error(error, problem).await;
            }
        }
    }

    async fn apply_patch(
        self,
        operations: Vec<PatchOp>,
        label: Option<String>,
        name_version: Option<String>,
        dry_run: bool,
    ) -> Result<Value, (ApiError, Problem)> {
        let Some(state) = self.timeline.get_untracked() else {
            return Err((
                ApiError::Network("no timeline is loaded".to_owned()),
                Problem::default(),
            ));
        };
        let input = json!({
            "document_id": state.document_id,
            "expected_version": state.version,
            "patch": operations,
            "label": label,
            "name_version": name_version,
            "dry_run": dry_run,
        });
        self.app
            .client()
            .invoke_problem(
                "studio.timeline_apply",
                input,
                InvokeOptions {
                    if_match: Some(state.version as i64),
                    ..InvokeOptions::default()
                },
            )
            .await
            .map(|invocation| invocation.output)
    }

    async fn handle_edit_error(self, error: ApiError, problem: Problem) {
        if let Some(conflict) = conflict_from(&problem) {
            self.paused.set(true);
            self.conflict.set(Some(conflict));
            self.notice.set(Some(
                "The timeline moved under this edit; the queued operations are held for a rebase."
                    .to_owned(),
            ));
        } else {
            // A validation refusal can never succeed by retrying. It is shown verbatim, the
            // refused queue is dropped with that notice (not silently), and the head returns.
            self.pending.set(Vec::new());
            self.notice.set(Some(format!(
                "{error} The queued edit was dropped and the head was reloaded."
            )));
            self.reload_timeline().await;
        }
    }

    // ── conflict handling (§4.7, §7.5) ──────────────────────────────────────────────────

    /// Replay the queued operations against the head after a dry run. This is the only merge:
    /// the server replays RFC 6902; the editor invents no merge algorithm.
    pub fn rebase(self) {
        if !self.can_write() {
            self.notice.set(Some(
                "studio.timeline_apply is not in this role's manifest; the queue cannot be rebased."
                    .to_owned(),
            ));
            return;
        }
        spawn_local(async move {
            let Some(state) = self.timeline.get_untracked() else {
                return;
            };
            let head = match self.read_timeline(state.document_id.clone()).await {
                Ok(head) => head,
                Err(error) => {
                    self.notice
                        .set(Some(format!("The head could not be read: {error}")));
                    return;
                }
            };
            let queued = self.pending.get_untracked();
            if queued.is_empty() {
                self.set_timeline(head);
                self.conflict.set(None);
                self.paused.set(false);
                self.notice
                    .set(Some("The head was loaded; nothing was queued.".to_owned()));
                return;
            }
            let head_version = head.version;
            self.set_timeline(head.clone());
            let client = self.app.client();
            let dry = client
                .invoke(
                    "studio.timeline_apply",
                    json!({
                        "document_id": head.document_id,
                        "expected_version": head.version,
                        "patch": queued,
                        "label": "rebase dry run",
                        "dry_run": true,
                    }),
                    InvokeOptions::default(),
                )
                .await;
            match dry {
                Ok(invocation) => {
                    if invocation
                        .output
                        .get("conflict")
                        .map(|conflict| !conflict.is_null())
                        .unwrap_or(false)
                    {
                        let detail = invocation
                            .output
                            .pointer("/conflict/detail")
                            .and_then(Value::as_str)
                            .unwrap_or("an operation could not be replayed");
                        self.notice.set(Some(format!(
                            "The queued operations do not replay at revision {head_version}: {detail}"
                        )));
                        return;
                    }
                }
                Err(error) => {
                    self.notice
                        .set(Some(format!("The dry-run rebase was refused: {error}")));
                    return;
                }
            }
            let real = self
                .apply_patch(queued.clone(), Some("rebase".to_owned()), None, false)
                .await;
            match real {
                Ok(output) => {
                    let version = output.get("version").and_then(Value::as_u64).unwrap_or(0);
                    self.pending.set(Vec::new());
                    self.conflict.set(None);
                    self.paused.set(false);
                    self.notice.set(Some(format!(
                        "Rebased {} queued operation(s) onto revision {version}.",
                        queued.len()
                    )));
                    self.reload_timeline().await;
                }
                Err((error, problem)) => self.handle_edit_error(error, problem).await,
            }
        });
    }

    /// Show the head; keep the queue so it can still be rebased. The banner follows the head.
    pub fn load_head(self) {
        spawn_local(async move {
            let Some(state) = self.timeline.get_untracked() else {
                return;
            };
            match self.read_timeline(state.document_id).await {
                Ok(head) => {
                    let head_version = head.version;
                    self.set_timeline(head);
                    if self.pending.get_untracked().is_empty() {
                        self.conflict.set(None);
                        self.paused.set(false);
                    } else {
                        self.conflict.update(|conflict| {
                            if let Some(conflict) = conflict.as_mut() {
                                conflict.head_version = head_version;
                            }
                        });
                        self.notice.set(Some(format!(
                            "Loaded head revision {head_version}; {} queued operation(s) remain. Rebase to apply them.",
                            self.pending.get_untracked().len()
                        )));
                    }
                }
                Err(error) => self.notice.set(Some(error.to_string())),
            }
        });
    }

    /// Throw the queued edit away and show the head.
    pub fn discard_mine(self) {
        self.pending.set(Vec::new());
        self.conflict.set(None);
        self.paused.set(false);
        self.notice.set(Some(
            "The queued edit was discarded; the head is the timeline.".to_owned(),
        ));
        spawn_local(async move { self.reload_timeline().await });
    }

    // ── history (§4.7) ─────────────────────────────────────────────────────────────────

    pub fn undo(self) {
        if !self.can_write() {
            self.notice.set(Some(
                "studio.timeline_apply is not in this role's manifest; there is no undo."
                    .to_owned(),
            ));
            return;
        }
        spawn_local(async move { self.revert(None).await });
    }

    pub fn redo(self) {
        if !self.can_write() {
            self.notice.set(Some(
                "studio.timeline_apply is not in this role's manifest; there is no redo."
                    .to_owned(),
            ));
            return;
        }
        spawn_local(async move {
            if !self.pending.get_untracked().is_empty() {
                self.flush().await;
            }
            if !self.pending.get_untracked().is_empty() {
                self.notice
                    .set(Some("Redo waits for the queued edit to save.".to_owned()));
                return;
            }
            let Some(state) = self.timeline.get_untracked() else {
                return;
            };
            let answer = self
                .app
                .client()
                .invoke(
                    "studio.timeline_revisions",
                    json!({ "document_id": state.document_id, "limit": 1 }),
                    InvokeOptions::default(),
                )
                .await;
            match answer {
                Ok(invocation) => {
                    let redo = invocation
                        .output
                        .pointer("/revisions/0/operation/redo_seq")
                        .and_then(Value::as_u64);
                    match redo {
                        Some(seq) => self.revert(Some(seq)).await,
                        None => self.notice.set(Some(
                            "The head revision is not an undo, so there is no redo target."
                                .to_owned(),
                        )),
                    }
                }
                Err(error) => self.notice.set(Some(error.to_string())),
            }
        });
    }

    async fn revert(self, target: Option<u64>) {
        if !self.pending.get_untracked().is_empty() {
            self.flush().await;
        }
        if !self.pending.get_untracked().is_empty() {
            self.notice
                .set(Some("Undo waits for the queued edit to save.".to_owned()));
            return;
        }
        let Some(state) = self.timeline.get_untracked() else {
            return;
        };
        let input = json!({
            "document_id": state.document_id,
            "expected_version": state.version,
            "target_seq": target,
            "label": if target.is_some() { "redo" } else { "undo" },
        });
        match self
            .app
            .client()
            .invoke_problem(
                "studio.timeline_revert",
                input,
                InvokeOptions {
                    if_match: Some(state.version as i64),
                    ..InvokeOptions::default()
                },
            )
            .await
        {
            Ok(invocation) => {
                let restored = invocation
                    .output
                    .get("restored_from_seq")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                self.notice
                    .set(Some(format!("Restored revision {restored}.")));
                self.reload_timeline().await;
            }
            Err((error, problem)) => self.handle_edit_error(error, problem).await,
        }
    }

    pub fn restore_named(self, name: String) {
        if !self.can_write() {
            self.notice.set(Some(
                "studio.timeline_apply is not in this role's manifest; no version can be restored."
                    .to_owned(),
            ));
            return;
        }
        spawn_local(async move {
            if !self.pending.get_untracked().is_empty() {
                self.flush().await;
            }
            if !self.pending.get_untracked().is_empty() {
                self.notice.set(Some(
                    "Restore waits for the queued edit to save.".to_owned(),
                ));
                return;
            }
            let Some(state) = self.timeline.get_untracked() else {
                return;
            };
            let input = json!({
                "document_id": state.document_id,
                "expected_version": state.version,
                "name": name,
            });
            match self
                .app
                .client()
                .invoke_problem(
                    "studio.timeline_restore",
                    input,
                    InvokeOptions {
                        if_match: Some(state.version as i64),
                        ..InvokeOptions::default()
                    },
                )
                .await
            {
                Ok(invocation) => {
                    let restored = invocation
                        .output
                        .get("restored_from_seq")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    self.notice.set(Some(format!(
                        "Restored the named version from revision {restored}."
                    )));
                    self.reload_timeline().await;
                }
                Err((error, problem)) => self.handle_edit_error(error, problem).await,
            }
        });
    }

    /// Name the head revision. A `test` is a non-mutating operation, so the apply writes one
    /// revision whose body equals the head and whose `meta.studio.named_versions` gains the name.
    pub fn name_head(self, name: String) {
        if !self.can_write() {
            self.notice.set(Some(
                "studio.timeline_apply is not in this role's manifest; no revision can be named."
                    .to_owned(),
            ));
            return;
        }
        spawn_local(async move {
            let name = name.trim().to_owned();
            if name.is_empty() {
                self.notice
                    .set(Some("A named version needs a name.".to_owned()));
                return;
            }
            if !self.pending.get_untracked().is_empty() {
                self.flush().await;
            }
            if !self.pending.get_untracked().is_empty() {
                self.notice
                    .set(Some("Naming waits for the queued edit to save.".to_owned()));
                return;
            }
            let operation = PatchOp::test("/schema", json!("studio.timeline/1"));
            match self
                .apply_patch(
                    vec![operation],
                    Some(format!("name version {name:?}")),
                    Some(name.clone()),
                    false,
                )
                .await
            {
                Ok(output) => {
                    let version = output.get("version").and_then(Value::as_u64).unwrap_or(0);
                    self.notice
                        .set(Some(format!("Named revision {version} {name:?}.")));
                    self.reload_timeline().await;
                }
                Err((error, problem)) => self.handle_edit_error(error, problem).await,
            }
        });
    }

    // ── timeline gestures (§4.3, §7.2, §7.3) ───────────────────────────────────────────

    pub fn select(self, selection: Option<Selection>) {
        self.selected.set(selection);
    }

    pub fn step_playhead(self, delta: i64) {
        let duration = self
            .timeline
            .get_untracked()
            .map(|state| duration_ticks(&state.body))
            .unwrap_or(0);
        let next = (self.playhead.get_untracked() as i64)
            .saturating_add(delta)
            .clamp(0, duration as i64);
        self.playhead.set(next as u64);
    }

    pub fn mark_in(self) {
        self.in_point.set(Some(self.playhead.get_untracked()));
        self.notice.set(Some("In point marked.".to_owned()));
    }

    pub fn mark_out(self) {
        self.out_point.set(Some(self.playhead.get_untracked()));
        self.notice.set(Some("Out point marked.".to_owned()));
    }

    pub fn mark_clip(self) {
        let Some(state) = self.timeline.get_untracked() else {
            return;
        };
        match any_clip_at(&state.body, self.playhead.get_untracked()) {
            Some(selection) => {
                self.selected.set(Some(selection));
                self.notice
                    .set(Some(format!("Selected clip {}.", selection.clip)));
            }
            None => self
                .notice
                .set(Some("No clip is under the playhead.".to_owned())),
        }
    }

    fn selected_track(&self) -> Option<(Selection, Value, Value)> {
        let selection = self.selected.get_untracked()?;
        let state = self.timeline.get_untracked()?;
        let track = state
            .body
            .get("tracks")
            .and_then(Value::as_array)
            .and_then(|tracks| tracks.get(selection.track))?
            .clone();
        let clip = selected_clip(&state.body, selection)?;
        Some((selection, track, clip))
    }

    /// Move the selected clip on its track by `delta` ticks. Snap prefers the playhead and the
    /// other clips' edges within 0.2 s; the frame boundary is already the step.
    pub fn move_selected(self, delta: i64) {
        let Some((selection, track, clip)) = self.selected_track() else {
            self.notice.set(Some("Select a clip first.".to_owned()));
            return;
        };
        if track_locked(&track) {
            self.notice.set(Some(
                "The track is locked; unlock it before its clips move.".to_owned(),
            ));
            return;
        }
        let current = integer(&clip, "start_ticks");
        let mut proposed = (current as i64).saturating_add(delta).max(0) as u64;
        if self.snap.get_untracked() {
            proposed = snap_start(
                &track,
                selection.clip,
                current,
                proposed,
                self.playhead.get_untracked(),
            );
        }
        self.queue_set(
            format!(
                "/tracks/{}/clips/{}/start_ticks",
                selection.track, selection.clip
            ),
            json!(proposed),
        );
    }

    /// Trim the selected clip: `in_edge` moves `source_in`, otherwise `source_out`.
    pub fn trim_selected(self, in_edge: bool, delta: i64) {
        let Some((selection, track, clip)) = self.selected_track() else {
            self.notice.set(Some("Select a clip first.".to_owned()));
            return;
        };
        if track_locked(&track) {
            self.notice.set(Some(
                "The track is locked; unlock it before its clips change.".to_owned(),
            ));
            return;
        }
        let source_in = integer(&clip, "source_in_ticks");
        let source_out = integer(&clip, "source_out_ticks");
        let path = format!(
            "/tracks/{}/clips/{}/{}",
            selection.track,
            selection.clip,
            if in_edge {
                "source_in_ticks"
            } else {
                "source_out_ticks"
            }
        );
        if in_edge {
            let proposed = (source_in as i64)
                .saturating_add(delta)
                .clamp(0, source_out.saturating_sub(1) as i64) as u64;
            self.queue_set(path, json!(proposed));
        } else {
            let proposed = (source_out as i64)
                .saturating_add(delta)
                .max(source_in.saturating_add(1) as i64) as u64;
            self.queue_set(path, json!(proposed));
        }
    }

    /// Split the selected clip at the playhead into two contiguous source ranges.
    pub fn split_selected(self) {
        let Some((selection, track, clip)) = self.selected_track() else {
            self.notice.set(Some("Select a clip first.".to_owned()));
            return;
        };
        if track_locked(&track) {
            self.notice.set(Some(
                "The track is locked; unlock it before its clips change.".to_owned(),
            ));
            return;
        }
        let playhead = self.playhead.get_untracked();
        let start = integer(&clip, "start_ticks");
        let end = start.saturating_add(clip_duration(&clip));
        if playhead <= start || playhead >= end {
            self.notice.set(Some(
                "The playhead is not inside the selected clip; move it and split again.".to_owned(),
            ));
            return;
        }
        let numerator = clip
            .pointer("/speed/num")
            .and_then(Value::as_u64)
            .unwrap_or(1);
        let denominator = clip
            .pointer("/speed/den")
            .and_then(Value::as_u64)
            .unwrap_or(1);
        let offset = playhead - start;
        let source_in = integer(&clip, "source_in_ticks");
        let source_delta =
            (u128::from(offset) * u128::from(numerator) / u128::from(denominator.max(1))) as u64;
        let split_at = source_in.saturating_add(source_delta);
        let source_out = integer(&clip, "source_out_ticks");
        if split_at <= source_in || split_at >= source_out {
            self.notice.set(Some(
                "The playhead is too close to the clip's edge to split.".to_owned(),
            ));
            return;
        }
        let first_duration = playhead - start;
        self.queue_set(
            format!(
                "/tracks/{}/clips/{}/source_out_ticks",
                selection.track, selection.clip
            ),
            json!(split_at),
        );
        if let Some(fade_out) = clip.pointer("/fade/out_ticks").and_then(Value::as_u64) {
            self.queue_set(
                format!(
                    "/tracks/{}/clips/{}/fade/out_ticks",
                    selection.track, selection.clip
                ),
                json!(fade_out.min(first_duration)),
            );
        }
        if clip.pointer("/transition_out").is_some() {
            self.queue(PatchOp::remove(format!(
                "/tracks/{}/clips/{}/transition_out",
                selection.track, selection.clip
            )));
        }
        // A transition may be at most half the adjacent clip (§4.6). The split shortens both
        // neighbours, so the surviving transition-in on the first clip is clamped here.
        if let Some(duration_in) = clip
            .pointer("/transition_in/duration_ticks")
            .and_then(Value::as_u64)
        {
            let max = first_duration / 2;
            if duration_in > max {
                self.queue_set(
                    format!(
                        "/tracks/{}/clips/{}/transition_in/duration_ticks",
                        selection.track, selection.clip
                    ),
                    json!(max),
                );
            }
        }
        let mut second = clip.clone();
        second["id"] = json!(mint_id("clip"));
        second["source_in_ticks"] = json!(split_at);
        second["start_ticks"] = json!(playhead);
        if let Some(fade_in) = second.pointer("/fade/in_ticks").and_then(Value::as_u64) {
            let duration = clip_duration(&second);
            if let Some(fade) = second.get_mut("fade") {
                fade["in_ticks"] = json!(fade_in.min(duration));
            }
        }
        if let Some(object) = second.as_object_mut() {
            object.remove("transition_in");
        }
        if let Some(duration_out) = second
            .pointer("/transition_out/duration_ticks")
            .and_then(Value::as_u64)
        {
            let max = clip_duration(&second) / 2;
            if duration_out > max
                && let Some(transition) = second.get_mut("transition_out")
            {
                transition["duration_ticks"] = json!(max);
            }
        }
        let inserted = selection.clip + 1;
        self.queue(PatchOp::add(
            format!("/tracks/{}/clips/{}", selection.track, inserted),
            second,
        ));
        self.selected.set(Some(Selection {
            track: selection.track,
            clip: inserted,
        }));
        self.notice
            .set(Some("Split the clip at the playhead.".to_owned()));
    }

    /// Delete the selected clip and close the gap on its track (ripple delete).
    pub fn delete_selected(self) {
        let Some((selection, track, clip)) = self.selected_track() else {
            self.notice.set(Some("Select a clip first.".to_owned()));
            return;
        };
        if track_locked(&track) {
            self.notice.set(Some(
                "The track is locked; unlock it before its clips change.".to_owned(),
            ));
            return;
        }
        let duration = clip_duration(&clip);
        let later: Vec<(usize, u64)> = clips(&track)
            .iter()
            .enumerate()
            .skip(selection.clip + 1)
            .map(|(position, later)| (position, integer(later, "start_ticks")))
            .collect();
        self.queue(PatchOp::remove(format!(
            "/tracks/{}/clips/{}",
            selection.track, selection.clip
        )));
        for (position, start) in later {
            self.queue(PatchOp::replace(
                format!(
                    "/tracks/{}/clips/{}/start_ticks",
                    selection.track,
                    position.saturating_sub(1)
                ),
                json!(start.saturating_sub(duration)),
            ));
        }
        self.selected.set(None);
        self.notice
            .set(Some("Deleted the clip and closed the gap.".to_owned()));
    }

    pub fn toggle_mute(self, track: usize) {
        let Some(state) = self.timeline.get_untracked() else {
            return;
        };
        let muted = state
            .body
            .get("tracks")
            .and_then(Value::as_array)
            .and_then(|tracks| tracks.get(track))
            .and_then(|track| track.get("muted"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        self.queue_set(format!("/tracks/{track}/muted"), json!(!muted));
    }

    pub fn zoom_by(self, factor: f64) {
        self.zoom
            .update(|zoom| *zoom = (*zoom * factor).clamp(4.0, 400.0));
    }

    /// Fit the project, or the selected clip's extent, into a 960 px viewport.
    pub fn fit(self) {
        let Some(fit) = self.fit_seconds(None) else {
            return;
        };
        self.zoom.set((960.0 / fit.max(0.5)).clamp(4.0, 400.0));
    }

    pub fn fit_selection(self) {
        let Some(fit) = self.fit_seconds(self.selected_tick_span()) else {
            self.notice.set(Some("Select a clip first.".to_owned()));
            return;
        };
        self.zoom.set((960.0 / fit.max(0.5)).clamp(4.0, 400.0));
    }

    fn selected_tick_span(self) -> Option<u64> {
        let (_, _, clip) = self.selected_track()?;
        Some(clip_duration(&clip).max(1))
    }

    fn fit_seconds(self, span: Option<u64>) -> Option<f64> {
        if let Some(span) = span {
            return Some(span as f64 / TICKS_PER_SECOND as f64);
        }
        let state = self.timeline.get_untracked()?;
        Some(duration_ticks(&state.body) as f64 / TICKS_PER_SECOND as f64)
    }

    pub fn toggle_play(self) {
        if self.playing.get_untracked() {
            self.playing.set(false);
            self.shuttle.set(0);
        } else {
            self.start_play(1);
        }
    }

    /// J/K/L and Space: one playback loop reads the shuttle signal, so a direction change is
    /// immediate and K stops without a second task.
    pub fn start_play(self, direction: i8) {
        self.shuttle.set(direction);
        if direction == 0 {
            self.playing.set(false);
            return;
        }
        let duration = self
            .timeline
            .get_untracked()
            .map(|state| duration_ticks(&state.body))
            .unwrap_or(0);
        if duration == 0 {
            self.notice
                .set(Some("The timeline has no duration to play.".to_owned()));
            self.playing.set(false);
            return;
        }
        if self.playing.get_untracked() {
            return;
        }
        self.playing.set(true);
        spawn_local(async move {
            let mut last = js_sys::Date::now();
            while self.playing.get_untracked() {
                sleep_ms(33).await;
                let now = js_sys::Date::now();
                let elapsed = (now - last).max(0.0);
                last = now;
                let direction = self.shuttle.get_untracked() as f64;
                if direction == 0.0 {
                    self.playing.set(false);
                    break;
                }
                let duration = self
                    .timeline
                    .get_untracked()
                    .map(|state| duration_ticks(&state.body))
                    .unwrap_or(0);
                let next = (self.playhead.get_untracked() as f64
                    + direction * elapsed * (TICKS_PER_SECOND as f64 / 1000.0))
                    .clamp(0.0, duration as f64) as u64;
                self.playhead.set(next);
                if next == 0 || next >= duration {
                    self.playing.set(false);
                    self.shuttle.set(0);
                }
            }
        });
    }

    // ── keyboard map (§7.3) ────────────────────────────────────────────────────────────

    pub fn on_keydown(self, event: web_sys::KeyboardEvent) {
        let key = event.key();
        let command = event.meta_key() || event.ctrl_key();
        if command {
            match key.as_str() {
                "z" | "Z" if event.shift_key() => {
                    event.prevent_default();
                    self.redo();
                }
                "z" | "Z" => {
                    event.prevent_default();
                    self.undo();
                }
                "s" | "S" => {
                    event.prevent_default();
                    self.save_now();
                }
                "k" | "K" => {
                    event.prevent_default();
                    self.app.palette_open.set(true);
                }
                _ => {}
            }
            return;
        }
        if is_text_target(&event) {
            return;
        }
        let frame = self
            .timeline
            .get_untracked()
            .map(|state| frame_ticks(&state.body))
            .unwrap_or(3000);
        let second = TICKS_PER_SECOND;
        let step = if event.shift_key() { second } else { frame } as i64;
        match key.as_str() {
            " " => {
                event.prevent_default();
                self.toggle_play();
            }
            "j" | "J" => self.start_play(-1),
            "k" | "K" => self.start_play(0),
            "l" | "L" => self.start_play(1),
            "ArrowLeft" | "ArrowRight" => {
                event.prevent_default();
                let delta = if key == "ArrowLeft" { -step } else { step };
                if self.selected.get_untracked().is_some() {
                    if event.alt_key() || self.trim_mode.get_untracked() {
                        self.trim_selected(key == "ArrowLeft", delta);
                    } else {
                        self.move_selected(delta);
                    }
                } else {
                    self.step_playhead(delta);
                }
            }
            "i" | "I" => self.mark_in(),
            "o" | "O" => self.mark_out(),
            "x" | "X" => self.mark_clip(),
            "s" | "S" => self.split_selected(),
            "Delete" | "Backspace" => {
                event.prevent_default();
                self.delete_selected();
            }
            "t" | "T" => {
                let enabled = !self.trim_mode.get_untracked();
                self.trim_mode.set(enabled);
                self.notice.set(Some(if enabled {
                    "Trim mode: arrows trim the selected clip, Shift for one second.".to_owned()
                } else {
                    "Trim mode off: arrows move the selected clip.".to_owned()
                }));
            }
            "n" | "N" => {
                let enabled = !self.snap.get_untracked();
                self.snap.set(enabled);
                self.notice.set(Some(if enabled {
                    "Snap on.".to_owned()
                } else {
                    "Snap off.".to_owned()
                }));
            }
            "+" | "=" => self.zoom_by(1.25),
            "-" => self.zoom_by(0.8),
            "f" | "F" => {
                if event.shift_key() {
                    self.fit_selection();
                } else {
                    self.fit();
                }
            }
            "m" | "M" => {
                if event.shift_key() {
                    focus_name_version();
                } else {
                    self.notice.set(Some(
                        "Markers are not part of studio.timeline/1 yet; Shift+M names a version, which is the durable marker."
                            .to_owned(),
                    ));
                }
            }
            _ => {}
        }
    }
}

/// A target whose own keyboard activation must win over the editor's single-key map: a text
/// field, a select, or a native button/link (Space on a focused button clicks it; toggling the
/// transport as well would cancel the click).
fn is_text_target(event: &web_sys::KeyboardEvent) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .map(|element| {
            matches!(
                element.tag_name().as_str(),
                "INPUT" | "SELECT" | "TEXTAREA" | "BUTTON" | "A"
            )
        })
        .unwrap_or(false)
}

fn focus_name_version() {
    if let Some(document) = web_sys::window().and_then(|window| window.document()) {
        if let Some(element) = document.get_element_by_id("studio-version-name") {
            if let Ok(input) = element.dyn_into::<web_sys::HtmlElement>() {
                let _ = input.focus();
            }
        }
    }
}

/// Snap a moved start to the playhead or another clip's edge within 0.2 s. Edges equal to the
/// clip's current position are ignored: a one-frame nudge must stay one frame, not be pulled
/// back to the tick it came from.
fn snap_start(track: &Value, moving: usize, current: u64, proposed: u64, playhead: u64) -> u64 {
    let threshold = TICKS_PER_SECOND / 5;
    let mut edges = vec![0, playhead];
    for (position, clip) in clips(track).iter().enumerate() {
        if position == moving {
            continue;
        }
        let start = integer(clip, "start_ticks");
        edges.push(start);
        edges.push(start.saturating_add(clip_duration(clip)));
    }
    edges
        .into_iter()
        .filter(|edge| *edge != current)
        .filter(|edge| edge.abs_diff(proposed) <= threshold)
        .min_by_key(|edge| edge.abs_diff(proposed))
        .unwrap_or(proposed)
}

fn conflict_from(problem: &Problem) -> Option<Conflict> {
    let current = problem.current.as_ref()?;
    if current.get("schema").and_then(Value::as_str) != Some("studio.conflict/1") {
        return None;
    }
    Some(Conflict {
        base_version: current
            .get("base_version")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        head_version: current
            .get("head_version")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        paths: current
            .get("paths")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        detail: problem
            .detail
            .clone()
            .unwrap_or_else(|| "the timeline moved under the caller".to_owned()),
    })
}

/// The clips' track kind list, for the mixer's audio/music filter.
pub fn audio_track_positions(body: &Value) -> Vec<(usize, Value)> {
    ordered_tracks(body)
        .into_iter()
        .filter(|(_, track)| matches!(track_kind(track), "audio" | "music"))
        .collect()
}
