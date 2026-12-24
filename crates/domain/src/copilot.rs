#![forbid(unsafe_code)]
//! Copilot conversation vocabulary (S10 §5.4).
//!
//! A conversation is per user; a turn is one message. Only the turn's `meta` is a state machine — the
//! assistant turn starts `streaming` and becomes terminal in one transaction that also writes the
//! `conversation_turn.created` event, so a crash is `interrupted` and never a turn claiming an effect that
//! did not commit (S10-D4). Tool calls are never stored here: they are `action_invocation` rows and a turn
//! records only their ids.
//!
//! This module is pure: no database, no registry. The store writes what these values agreed to, and the
//! migration's CHECK constraints refuse the vocabulary at the other end.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Tool-call rounds one turn may run before it is refused (S10 §6 step 9).
pub const MAX_ROUNDS: u8 = 8;

/// A `streaming` turn older than this is marked `interrupted` by `copilot.turn.reap` (S10 §5.4).
pub const REAP_AFTER_SECS: i64 = 300;

/// A conversation's lifecycle. Archiving is a display choice; turns are never deleted by it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationStatus {
    /// The default; new turns may be appended.
    #[default]
    Active,
    /// Hidden from the default list; still readable and replayable.
    Archived,
}

impl ConversationStatus {
    /// The column spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }

    /// Parse the column value; `None` for anything else.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "active" => Some(Self::Active),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }
}

/// Who wrote a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnRole {
    /// The person.
    User,
    /// The copilot's turn: inserted at start `streaming`, updated terminal once.
    Assistant,
    /// A system note (a refusal, a resync marker); never produced by the model.
    System,
}

impl TurnRole {
    /// The column spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::System => "system",
        }
    }

    /// Parse the column value; `None` for anything else.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "user" => Some(Self::User),
            "assistant" => Some(Self::Assistant),
            "system" => Some(Self::System),
            _ => None,
        }
    }
}

/// An assistant turn's terminal outcome (S10 §5.4's `meta.status`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnStatus {
    /// Inserted, not yet terminal. The only non-terminal state.
    #[default]
    Streaming,
    /// The turn finished; any tool calls it ran are in `tool_calls`.
    Completed,
    /// The turn ended in a proposal; executing it is the approved `copilot.action` approval's job.
    Proposed,
    /// The model asked for something the surface does not expose, or the input was invalid.
    Refused,
    /// The model or an invoked action failed; `error` says why.
    Failed,
    /// The process died mid-turn (or `copilot.turn.reap` found it older than [`REAP_AFTER_SECS`]).
    Interrupted,
}

impl TurnStatus {
    /// The wire/column spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Streaming => "streaming",
            Self::Completed => "completed",
            Self::Proposed => "proposed",
            Self::Refused => "refused",
            Self::Failed => "failed",
            Self::Interrupted => "interrupted",
        }
    }

    /// Parse the wire value; `None` for anything else.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "streaming" => Some(Self::Streaming),
            "completed" => Some(Self::Completed),
            "proposed" => Some(Self::Proposed),
            "refused" => Some(Self::Refused),
            "failed" => Some(Self::Failed),
            "interrupted" => Some(Self::Interrupted),
            _ => None,
        }
    }

    /// Whether nothing may change this turn again. A terminal turn is immutable — a late writer is a
    /// bug, not a second outcome (S10 trap 4).
    pub fn is_terminal(self) -> bool {
        !matches!(self, Self::Streaming)
    }

    /// Only a `streaming` turn may become a terminal one; a terminal turn never moves.
    pub fn may_finish(self, next: Self) -> bool {
        matches!(self, Self::Streaming) && next.is_terminal()
    }
}

/// The model call that produced the turn (S10 §5.4 `meta.model`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ModelRun {
    /// Always `completions.create`: the action, not a free-form provider name.
    pub action: String,
    /// The model the router chose, as the router reported it.
    pub model: String,
    /// The router's request id, for a support trail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
}

/// One tool call the turn ran (S10 §5.4 `meta.tool_calls`).
///
/// The invocation row is the record; this is the turn's index into it. `invocation_id` is `None`
/// when the action refused before writing one (a validation error still writes an invocation row,
/// a refused scope does not), and `outcome` then carries `error:<code>`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolCallRecord {
    /// The registry action name.
    pub action: String,
    /// The `action_invocation` id — written only after the action committed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invocation_id: Option<Uuid>,
    /// `ok`, `error:<code>`, or `proposed`.
    pub outcome: String,
}

/// The RFC 9457 problem a failed turn ended with (S10 §5.4 `meta.error`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TurnError {
    /// The problem type, e.g. `/problems/inference-unavailable`.
    #[serde(rename = "type")]
    pub kind: String,
    /// The HTTP status the same failure would carry.
    pub status: u16,
    /// A human-readable detail.
    pub detail: String,
}

/// A pointer to the conversation surface the agent showed in a turn (plan §1: pointer, not
/// snapshot).
///
/// Only the pointer is stored on the turn: the A2UI document is re-emitted from the live rows at
/// request time, so a canvas never shows a stale copy. The subject names the row the surface was
/// emitted for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceRef {
    /// The surface id declared by the emitted document.
    pub surface_id: String,
    /// The surface kind (`intake`, `question`, `definition`, `meeting`, `approval`, `outputs`,
    /// `progress`, `agent_roster`).
    pub kind: String,
    /// The subject kind the surface was emitted for (`project`, `programme`, `portfolio`, `card`,
    /// `approval`, `meeting`, `project_request`).
    pub subject_kind: String,
    /// The subject row id.
    pub subject_id: Uuid,
}

/// The whole `conversation_turn.meta` record (S10 §5.4).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TurnMeta {
    /// The turn's outcome; `streaming` until the terminal update.
    pub status: TurnStatus,
    /// The model call, once one happened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRun>,
    /// The tool calls, in the order they ran.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCallRecord>,
    /// The failure, when `status` is `failed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<TurnError>,
    /// The proposal's approval id, when `status` is `proposed` — the id S12's proposal card decides.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_id: Option<Uuid>,
    /// The last surface the turn showed, when it showed one — a pointer only; the document is
    /// never stored on the turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<SurfaceRef>,
    /// The position seat the conversation is bound to, when it has one — the terminal turn is
    /// attributed to that position (SPEC_V2 §6.9). Absent on a seat-less conversation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_id: Option<Uuid>,
    /// The actor a queued turn will run as, while it is queued. `Some` only for a turn accepted
    /// with `?mode=async`; it is dropped when the turn goes terminal, because the terminal row
    /// records the outcome, not the queue entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue: Option<QueuedTurn>,
}

/// The identity an accepted-but-not-yet-run turn will act as.
///
/// It is stored on the turn so `copilot.turn.reap` can re-enqueue a stranded turn without a
/// second table. The authority itself is never stored: `copilot.turn.drain` re-reads the tenant's
/// current scope and channel grants, exactly as `proposal::execute` does, so an override that
/// revoked a scope while the turn was queued takes effect.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedTurn {
    /// `app_user.id` of the caller that posted the turn.
    pub actor_id: Uuid,
    /// `user | agent | service` (`PrincipalKind::as_actor_kind`).
    pub actor_kind: String,
    /// The role the caller held at acceptance (`Role::as_str`).
    pub role: String,
    /// The conversation's project, when it has one — carried so a re-driven turn's proposal is
    /// scoped exactly as the original request would have scoped it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// Set by the sweep when it has re-enqueued this turn once. A queued turn is re-driven at
    /// most once; after that the sweep marks it `interrupted`, so a turn that can never run does
    /// not retry forever.
    #[serde(default)]
    pub redriven: bool,
}

impl TurnMeta {
    /// A turn that has just been inserted, still running.
    pub fn streaming() -> Self {
        Self {
            status: TurnStatus::Streaming,
            ..Self::default()
        }
    }

    /// Parse a stored `meta` value. A turn whose `meta.status` is missing or unknown reads as
    /// `streaming` — which is what the reaper expects for a row it must be able to finish.
    pub fn from_value(value: &serde_json::Value) -> Self {
        serde_json::from_value(value.clone()).unwrap_or_default()
    }

    /// The stored form.
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::to_value(self).expect("a TurnMeta always serializes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_turn_meta_surface_round_trips_as_a_pointer() {
        let surface = SurfaceRef {
            surface_id: "conversation-intake".to_owned(),
            kind: "intake".to_owned(),
            subject_kind: "project_request".to_owned(),
            subject_id: Uuid::nil(),
        };
        let meta = TurnMeta {
            status: TurnStatus::Completed,
            surface: Some(surface.clone()),
            ..TurnMeta::default()
        };
        let value = meta.to_value();
        assert_eq!(
            value["surface"],
            json!({
                "surface_id": "conversation-intake",
                "kind": "intake",
                "subject_kind": "project_request",
                "subject_id": Uuid::nil(),
            })
        );
        assert!(
            value["surface"].get("components").is_none()
                && value["surface"].get("dataModel").is_none(),
            "the turn stores the pointer only, never the surface document"
        );
        let parsed = TurnMeta::from_value(&value);
        assert_eq!(parsed.surface, Some(surface));
    }

    #[test]
    fn a_turn_meta_without_surface_stays_readable() {
        // Meta written before `surface` existed parses with no surface (serde default).
        let legacy = json!({
            "status": "completed",
            "tool_calls": [{"action": "cards.move", "outcome": "ok"}],
        });
        let parsed = TurnMeta::from_value(&legacy);
        assert_eq!(parsed.status, TurnStatus::Completed);
        assert!(parsed.surface.is_none());

        // A streaming turn omits the key rather than writing null.
        assert!(TurnMeta::streaming().to_value().get("surface").is_none());
    }
}
