//! The read-only platform surface the e2e bridge spec drives (`window.__walkGame.platform()`).
//!
//! It publishes the in-memory session's facts — never the token itself, only whether one is
//! held — plus the manifest count, the read model, the route, the live stream's counters and
//! the last refusal. Nothing here reads input or changes state; the panel and the runtime are
//! the only writers.

use std::cell::RefCell;

use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::platform::runtime::{self, Status};

/// The bridge contract version (the UI API's sibling; P6 consumes it).
pub const PLATFORM_API_VERSION: u32 = 1;

thread_local! {
    static PLATFORM_STATE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The latest snapshot, as JSON (`{}` before the app's first published frame).
#[wasm_bindgen]
pub fn platform_json() -> String {
    PLATFORM_STATE.with(|state| {
        let value = state.borrow();
        if value.is_empty() {
            "{}".to_string()
        } else {
            value.clone()
        }
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Principal {
    display_name: String,
    subject: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Tenant {
    id: String,
    slug: String,
}

/// One row of the caller's memberships (`/api/me`): what the tenant chooser draws.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MembershipRow {
    id: String,
    slug: String,
    name: String,
    role: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DecisionRow {
    id: String,
    title: String,
    version: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RouteSnapshot {
    hash: String,
    level: Option<u32>,
    room: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SseSnapshot {
    topic: Option<String>,
    frames: u32,
    last: String,
    last_id: String,
    open: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProblemSnapshot {
    status: u16,
    kind: String,
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    version: u32,
    status: &'static str,
    auth_mode: &'static str,
    token_in_memory: bool,
    principal: Option<Principal>,
    tenant: Option<Tenant>,
    memberships: Vec<MembershipRow>,
    manifest_count: usize,
    listed: usize,
    decisions: Vec<DecisionRow>,
    selected: Option<DecisionRow>,
    route: RouteSnapshot,
    sse: SseSnapshot,
    problem: Option<ProblemSnapshot>,
    error: Option<String>,
    writes: u32,
}

fn snapshot() -> String {
    runtime::with(|rt| {
        let snapshot = Snapshot {
            version: PLATFORM_API_VERSION,
            status: rt.status.as_str(),
            auth_mode: rt.auth_mode,
            token_in_memory: rt.token.is_some(),
            principal: rt.principal.as_ref().map(|(display, subject)| Principal {
                display_name: display.clone(),
                subject: subject.clone(),
            }),
            tenant: rt.tenant.as_ref().map(|id| Tenant {
                id: id.clone(),
                slug: rt.tenant_slug.clone(),
            }),
            memberships: rt
                .memberships
                .iter()
                .map(|row| MembershipRow {
                    id: row.id.clone(),
                    slug: row.slug.clone(),
                    name: row.name.clone(),
                    role: row.role.clone(),
                })
                .collect(),
            manifest_count: rt.manifest.len(),
            listed: rt.listed,
            decisions: rt
                .decisions
                .iter()
                .map(|decision| DecisionRow {
                    id: decision.id.clone(),
                    title: decision.title.clone(),
                    version: decision.version,
                })
                .collect(),
            selected: rt.selected.as_ref().map(|decision| DecisionRow {
                id: decision.id.clone(),
                title: decision.title.clone(),
                version: decision.version,
            }),
            route: RouteSnapshot {
                hash: rt.route.hash(),
                level: rt.route.level,
                room: rt.route.room.clone(),
            },
            sse: SseSnapshot {
                topic: rt.sse_topic.clone(),
                frames: rt.sse_frames,
                last: rt.sse_last.clone(),
                last_id: rt.sse_last_id.clone(),
                open: rt.sse_handle.is_some(),
            },
            problem: rt.problem.as_ref().map(|problem| ProblemSnapshot {
                status: problem.status,
                kind: problem.kind.clone(),
                text: problem.text(),
            }),
            error: rt.error.clone(),
            writes: rt.writes,
        };
        serde_json::to_string(&snapshot).unwrap_or_default()
    })
}

/// Publishes the current snapshot (called from the plugin's `PostUpdate`).
pub fn publish() {
    let json = snapshot();
    PLATFORM_STATE.with(|state| *state.borrow_mut() = json);
}

/// The status the panel and the spec read
/// (`booting`, `signed-out`, `tenant-required`, `signed-in`, `no-workspace`, `error`).
pub fn status() -> &'static str {
    runtime::with(|rt| rt.status.as_str())
}

/// Whether the boot sequence is still running (the panel is not drawn before it settles).
pub fn settled() -> bool {
    runtime::with(|rt| rt.status) != Status::Booting
}
