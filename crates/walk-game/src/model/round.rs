//! A local itinerary. Meeting a colleague never implies that work was performed.
use super::{
    building::{Building, Room},
    navigation::ClickWalk,
};
use bevy_ecs::resource::Resource;

pub const ROUTES: &[(&str, &[&str])] = &[
    ("Incident response", &["op4", "op6", "it1", "lead3"]),
    (
        "From strategy to delivery",
        &["bmc", "pf0", "pm0", "project0", "team0"],
    ),
    ("Trace a run", &["run", "queue", "pod", "node", "host"]),
];

#[derive(Default, Resource, serde::Serialize, serde::Deserialize)]
pub struct Round {
    pub pending: Vec<String>,
    pub met: usize,
    pub last: Option<String>,
    /// The stops visited in this round, in order — the summary's names (#3527 BGG.3).
    #[serde(default)]
    pub visited: Vec<String>,
    #[serde(skip)]
    started: bool,
}

/// Jobs are presented in urgency order. A shared job needs just one visit,
/// even if a different desk for it is already on the walker's itinerary.
pub fn attention_stops<'a>(
    pending: &[String],
    desks: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>,
) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut candidates = Vec::new();
    for (room, binding, status) in desks {
        if binding.is_empty() || !matches!(status, "waiting_approval" | "failed") {
            continue;
        }
        if pending.iter().any(|id| id == room) {
            seen.insert(binding);
        } else {
            candidates.push((room, binding));
        }
    }
    candidates
        .into_iter()
        .filter(|(_, job)| seen.insert(*job))
        .map(|(room, _)| room.to_owned())
        .collect()
}

impl Round {
    // Only authored station IDs and progress survive a reload. Travel requires explicit input.
    pub fn restore(raw: &str, building: &Building) -> Option<Self> {
        if raw.len() > 8192 {
            return None;
        }
        let plan: Self = serde_json::from_str(raw).ok()?;
        let known = |id: &str| building.rooms.iter().any(|r| r.id == id);
        if plan.pending.is_empty()
            || plan.pending.len() > building.rooms.len()
            || plan.met > 1_000_000
            || (plan.met == 0) != plan.last.is_none()
            || plan.last.as_deref().is_some_and(|id| !known(id))
            || plan
                .pending
                .iter()
                .enumerate()
                .any(|(i, id)| !known(id) || plan.pending[..i].contains(id))
        {
            return None;
        }
        Some(plan)
    }

    pub fn prioritize(&mut self, id: &str) {
        if let Some(i) = self.pending.iter().position(|v| v == id)
            && i > 0
        {
            self.pending[..=i].rotate_right(1);
            self.started = false;
        }
    }

    pub fn toggle(&mut self, id: &str) {
        if let Some(i) = self.pending.iter().position(|v| v == id) {
            if i == 0 {
                self.started = false;
            }
            self.pending.remove(i);
            if self.pending.is_empty() {
                *self = Self::default();
            }
        } else {
            if self.pending.is_empty() {
                *self = Self::default();
            }
            self.pending.push(id.to_owned());
        }
    }

    pub fn next<'a>(&self, building: &'a Building) -> Option<&'a Room> {
        let id = self.pending.first()?;
        building.rooms.iter().find(|r| r.id == *id)
    }

    pub fn resume(&mut self, building: &Building, walk: &mut ClickWalk) -> bool {
        let Some(room) = self.next(building) else {
            return false;
        };
        let Some(level) = building.level(room.level) else {
            return false;
        };
        walk.guide(room.level, &room.id, &room.agent, &level.code);
        self.started = true;
        true
    }

    pub fn meet(&mut self, id: &str) {
        if self.started && self.pending.first().is_some_and(|s| s == id) {
            let stop = self.pending.remove(0);
            self.visited.push(stop.clone());
            self.last = Some(stop);
            self.met += 1;
            self.started = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attention_only_adds_one_stop_per_uncovered_job() {
        let desks = [
            ("a", "1", "waiting_approval"),
            ("b", "1", "waiting_approval"),
            ("c", "2", "failed"),
            ("d", "3", "running"),
            ("e", "", "failed"),
            ("f", "4", "succeeded"),
        ];
        assert_eq!(attention_stops(&[], desks), ["a", "c"]);
        assert_eq!(attention_stops(&["b".into()], desks), ["c"]);
        assert!(attention_stops(&["a".into(), "c".into()], desks).is_empty());
    }

    #[test]
    fn rounds_only_advance_on_contact_and_survive_cancellation() {
        let building = Building::load();
        for (_, ids) in ROUTES {
            let mut plan = Round::default();
            let mut walk = ClickWalk::default();
            for id in *ids {
                plan.toggle(id);
            }
            for (index, id) in ids.iter().enumerate() {
                plan.meet(id);
                assert_eq!(plan.next(&building).unwrap().id, *id);
                assert!(plan.resume(&building, &mut walk));
                walk.cancel();
                plan.meet("unrelated");
                assert_eq!(plan.met, index);
                assert!(plan.resume(&building, &mut walk));
                plan.meet(id);
                plan.meet(id);
                assert_eq!(plan.met, index + 1);
            }
            assert!(!plan.resume(&building, &mut walk));
        }
    }

    #[test]
    fn custom_round_can_include_every_desk_and_remove_middle_stops() {
        let building = Building::load();
        let mut plan = Round::default();
        for r in &building.rooms {
            plan.toggle(&r.id);
        }
        assert_eq!(plan.pending.len(), 72);
        plan.toggle(&building.rooms[1].id);
        assert_eq!(plan.pending[1], building.rooms[2].id);
    }

    #[test]
    fn restored_round_preserves_progress_but_never_auto_visits() {
        let building = Building::load();
        let mut plan = Round::default();
        for id in ["op1", "op4", "op6", "lead3"] {
            plan.toggle(id);
        }
        let mut walk = ClickWalk::default();
        plan.resume(&building, &mut walk);
        plan.meet("op1");
        plan.prioritize("lead3");
        plan.resume(&building, &mut walk);
        let mut restored =
            Round::restore(&serde_json::to_string(&plan).unwrap(), &building).unwrap();
        restored.meet("lead3");
        assert_eq!(restored.pending, ["lead3", "op4", "op6"]);
        assert_eq!(restored.met, 1);
        assert_eq!(restored.last.as_deref(), Some("op1"));
    }

    #[test]
    fn invalid_or_outdated_itineraries_are_dropped() {
        let building = Building::load();
        for pending in [vec![], vec!["unknown"], vec!["op1", "op1"]] {
            let raw = serde_json::json!({"pending":pending,"last":null,"met":0});
            assert!(Round::restore(&raw.to_string(), &building).is_none());
        }
    }
}
