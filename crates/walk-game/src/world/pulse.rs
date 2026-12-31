//! One shared read for all desks. A job can serve several positions.
use super::input::station_seat;
use crate::model::activity::{Run, latest_jobs};
use crate::platform::runtime;
use bevy::prelude::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use wasm_bindgen_futures::spawn_local;

#[derive(Component)]
pub(super) struct JobLine(pub String, pub String);

#[derive(Resource, Default)]
pub(crate) struct Pulse {
    session: Option<(String, String)>,
    jobs: BTreeMap<String, Run>,
    pending: Option<Arc<Mutex<Option<Result<BTreeMap<String, Run>, ()>>>>>,
    next: f64,
    failed: bool,
}

impl Pulse {
    pub(crate) fn empty_message(&self) -> &'static str {
        if runtime::session_key().is_none() {
            "Sign in to see jobs at workstations across the building."
        } else if !runtime::granted("positions.list") || !runtime::granted("runs.list") {
            "Your role needs access to positions and runs to see jobs."
        } else if self.failed {
            "Could not refresh jobs. Retrying shortly."
        } else if self.pending.is_some() {
            "Checking recent runs..."
        } else {
            "No matching workstations in the latest 200 runs."
        }
    }

    pub(crate) fn status(&self, room: &str) -> Option<&str> {
        self.job(room).map(|(_, run)| run.status.as_str())
    }

    pub(crate) fn job(&self, room: &str) -> Option<(&str, &Run)> {
        if self.jobs.is_empty() {
            return None;
        }
        let job = station_seat(room).ok()?.binding_id?;
        self.jobs
            .get_key_value(&job)
            .map(|(key, run)| (key.as_str(), run))
    }
}

pub(super) fn refresh(
    time: Res<Time<Real>>,
    mut pulse: ResMut<Pulse>,
    mut lines: Query<(&JobLine, &mut Text)>,
) {
    let session = runtime::session_key()
        .filter(|_| runtime::granted("positions.list") && runtime::granted("runs.list"));
    if pulse.session != session {
        *pulse = Pulse {
            session: session.clone(),
            ..default()
        };
    }
    let now = time.elapsed_secs_f64();
    let result = pulse
        .pending
        .as_ref()
        .and_then(|r| r.lock().unwrap().take());
    if let Some(result) = result {
        pulse.failed = result.is_err();
        pulse.jobs = result.unwrap_or_default();
        pulse.pending = None;
        pulse.next = now + 15.;
    }
    if let Some(session) = session
        && now >= pulse.next
        && pulse.pending.is_none()
        && super::input::has_bound_seats()
    {
        let reply = Arc::new(Mutex::new(None));
        pulse.pending = Some(reply.clone());
        spawn_local(async move {
            if runtime::session_key() != Some(session) {
                return;
            }
            let result = runtime::invoke_action("runs.list", json!({"limit":200}), None, None)
                .await
                .map_err(|_| ())
                .and_then(|page| latest_jobs(page).map_err(|_| ()));
            *reply.lock().unwrap() = Some(result);
        });
    }
    for (line, mut text) in &mut lines {
        let JobLine(room, agent) = line;
        let mut label = if crate::model::population::dynamic_kind(room).is_some() {
            agent.clone()
        } else {
            format!("Agent · {agent}")
        };
        if pulse.session.is_some()
            && let Ok(seat) = station_seat(room)
            && let Some(job) = seat.binding_id.filter(|s| !s.is_empty())
        {
            label.push_str("\nLatest job · ");
            if let Some(run) = pulse.jobs.get(&job) {
                label.push_str(&format!("{} · Attempt {}", run.status, run.attempt));
            } else if pulse.failed {
                label.push_str("Update unavailable");
            } else if pulse.next == 0. {
                label.push_str("Checking...");
            } else {
                label.push_str("No match in last 200 runs");
            }
        }
        if text.0 != label {
            text.0 = label;
        }
    }
}
