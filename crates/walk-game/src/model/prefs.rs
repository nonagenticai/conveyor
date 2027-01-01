//! Per-viewer preferences (#3547 BGG.8): the assumed role, last floor and room, and camera mode.
//!
//! Stored under a `conveyor.walk.*` key in localStorage (GEMBA-WALK-SPEC §6.4). A preference is
//! a convenience: absent, unparseable or throwing storage renders the default view, and a deep
//! link naming a floor or room always wins over the saved place.

use serde::{Deserialize, Serialize};

/// The localStorage key for the saved viewpoint and assumed role.
pub const PREFS_KEY: &str = "conveyor.walk.prefs.v1";

/// What to do with the assumed role, the round and the wall scope once the session's owner is
/// known. The owner is empty for a guest; `None` means the session has not settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handover {
    Keep,
    /// The kept state belongs to somebody else.
    Clear,
}

/// Compares the owner the kept state belongs to with the session that is now in place. An
/// unsettled session decides nothing: a dropped connection must not cost the player a round.
pub fn handover(kept: &str, now: Option<&str>) -> Handover {
    match now {
        Some(now) if now != kept => Handover::Clear,
        _ => Handover::Keep,
    }
}

/// The saved per-viewer viewpoint.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prefs {
    /// The tenant and person the role and room belong to; empty for a guest.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub owner: String,
    /// The assumed role's display title, when one was chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// The floor the player last stood on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub floor: Option<u32>,
    /// The room whose sheet was open, if one was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
    /// Whether the camera was in first person.
    #[serde(default)]
    pub first_person: bool,
}

impl Prefs {
    /// Drops the role and room unless they belong to the session in place. An unsettled
    /// session (`None`) decides nothing, exactly as `handover` does: a boot still choosing a
    /// tenant or waiting to retry must not cost the player the saved role and room. The floor
    /// and the camera mode name nothing a tenant owns.
    pub fn for_owner(mut self, now: Option<&str>) -> Self {
        if let Some(now) = now
            && now != self.owner
        {
            self.role = None;
            self.room = None;
        }
        self
    }

    /// Parses a stored value; an empty, malformed or wrong-shaped value renders the defaults.
    pub fn parse(raw: &str) -> Self {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Self::default();
        }
        serde_json::from_str(trimmed).unwrap_or_default()
    }

    /// Encodes the preferences for localStorage.
    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The saved floor and room to restore, or `None` when a deep link names the place.
    pub fn restore_target(&self, deep_link: bool) -> Option<(u32, Option<String>)> {
        if deep_link {
            return None;
        }
        let floor = self.floor?;
        Some((floor, self.room.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefs_round_trip_and_empty_storage_is_the_default() {
        let prefs = Prefs {
            owner: "t1/alice".into(),
            role: Some("Analyst".into()),
            floor: Some(3),
            room: Some("T1-R02".into()),
            first_person: true,
        };
        assert_eq!(Prefs::parse(&prefs.encode()), prefs);
        assert_eq!(Prefs::parse(""), Prefs::default());
        assert_eq!(Prefs::parse("not json"), Prefs::default());
        assert_eq!(Prefs::parse("[1,2,3]"), Prefs::default());
    }

    #[test]
    fn a_deep_link_wins_over_the_saved_floor_and_room() {
        let prefs = Prefs {
            floor: Some(3),
            room: Some("T1-R02".into()),
            ..Default::default()
        };
        assert_eq!(
            prefs.restore_target(false),
            Some((3, Some("T1-R02".to_string())))
        );
        assert_eq!(prefs.restore_target(true), None);
        assert_eq!(Prefs::default().restore_target(false), None);
    }

    #[test]
    fn a_saved_role_and_room_only_return_to_their_owner() {
        let saved = Prefs {
            owner: "t1/alice".into(),
            role: Some("Analyst".into()),
            floor: Some(3),
            room: Some("T1-R02".into()),
            first_person: true,
        };
        assert_eq!(saved.clone().for_owner(Some("t1/alice")), saved);
        // An unsettled session decides nothing: the saved role and room stay for the owner's
        // next settled read.
        assert_eq!(saved.clone().for_owner(None), saved);
        for now in [Some("t2/alice"), Some("t1/bob"), Some("")] {
            let kept = saved.clone().for_owner(now);
            assert_eq!((kept.role, kept.room), (None, None));
            assert_eq!((kept.floor, kept.first_person), (Some(3), true));
        }
    }

    #[test]
    fn state_is_cleared_only_when_a_settled_session_has_another_owner() {
        assert_eq!(handover("t1/alice", None), Handover::Keep);
        assert_eq!(handover("t1/alice", Some("t1/alice")), Handover::Keep);
        assert_eq!(handover("t1/alice", Some("t2/alice")), Handover::Clear);
        assert_eq!(handover("t1/alice", Some("")), Handover::Clear);
        assert_eq!(handover("", Some("")), Handover::Keep);
    }

    #[test]
    fn a_missing_floor_restores_nothing() {
        let prefs = Prefs {
            room: Some("T1-R02".into()),
            ..Default::default()
        };
        assert_eq!(prefs.restore_target(false), None);
    }
}
