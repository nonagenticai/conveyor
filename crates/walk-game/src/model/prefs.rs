//! Per-viewer preferences (#3547 BGG.8): the assumed role, last floor and room, and camera mode.
//!
//! Stored under a `conveyor.walk.*` key in localStorage (GEMBA-WALK-SPEC §6.4). A preference is
//! a convenience: absent, unparseable or throwing storage renders the default view, and a deep
//! link naming a floor or room always wins over the saved place.

use serde::{Deserialize, Serialize};

/// The localStorage key for the saved viewpoint and assumed role.
pub const PREFS_KEY: &str = "conveyor.walk.prefs.v1";

/// The saved per-viewer viewpoint.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prefs {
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
    fn a_missing_floor_restores_nothing() {
        let prefs = Prefs {
            room: Some("T1-R02".into()),
            ..Default::default()
        };
        assert_eq!(prefs.restore_target(false), None);
    }
}
