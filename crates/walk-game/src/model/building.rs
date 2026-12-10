//! The building data: nine levels, the zone palette and the room seed.
//!
//! Extracted from the nine-floor mock (`docs/design/game.html` — the `F` levels table, the
//! `zones` palette and the `makeState()` room seed) for the `bevy/world` part. This is the
//! P1 scene data, not the simulation's building graph: the full `building.json` with walls and
//! vertical links is P2's (`crates/walk-world/data/building.json`). The reduced file lives in
//! this crate's `data/` so the game part owns no file on another part's branch.
//!
//! The model is native-compiled and tested: `bevy.yml`'s native job runs these tests, and the
//! wasm app embeds the same JSON with `include_str!`.

use serde::{Deserialize, Serialize};

use super::traversal::StairLinks;

/// The embedded building data (the crate's `data/building.json`).
pub const BUILDING_JSON: &str = include_str!("../../data/building.json");

/// The number of storeys the game renders.
pub const LEVELS: u32 = 9;

/// One storey: the mock's `F` row, widened with its description.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Level {
    /// 0 is the top floor (S2); 8 is the bottom basement (B3).
    pub index: u32,
    /// The short code shown in the HUD and the directory, e.g. `O1`.
    pub code: String,
    /// The floor title, e.g. `Operations floor 1`.
    pub title: String,
    /// The floor's working name, e.g. `Teams & work packages`.
    pub name: String,
    /// The one-line description the mock shows under the title.
    pub description: String,
}

/// A zone: its label and the two colours the mock paints it with.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Zone {
    /// The room `zone` key, e.g. `ops`.
    pub id: String,
    /// The display label, e.g. `Operations`.
    pub label: String,
    /// The accent colour (the mock's zone strip and person tints), `#rrggbb`.
    pub colour: String,
    /// The floor-band colour, `#rrggbb`.
    pub base: String,
}

/// A room/workstation: one point the floor layout places and the game can pick.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Room {
    /// The stable id (the sheet's key and the picking target), e.g. `team0`.
    pub id: String,
    /// The storey index (0–8).
    pub level: u32,
    /// The zone id.
    pub zone: String,
    /// The room's label, e.g. `Research team`.
    pub label: String,
    /// The mock's station kind: `desk`, `board`, `council` or `server`.
    pub kind: String,
    /// The position held at the station, e.g. `Research team coordinator`.
    pub role: String,
    /// What the position does — the work sheet's first paragraph.
    pub task: String,
    /// The department, or empty when the station is not departmental.
    pub dept: String,
    /// The agent at the station (assigned by the mock's seed order).
    pub agent: String,
    /// Whether the room is part of the fixed building (dynamic work-package cells are not).
    pub fixed: bool,
}

/// The whole building file.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Building {
    /// The schema version (1).
    pub schema: u32,
    /// Provenance: where the data was extracted from.
    pub source: String,
    /// The nine storeys, top to bottom.
    pub levels: Vec<Level>,
    /// The zone palette.
    pub zones: Vec<Zone>,
    /// The seeded rooms, in the mock's insertion order (the order that assigns agents).
    pub rooms: Vec<Room>,
    #[serde(skip)]
    pub stairs: StairLinks,
}

impl Building {
    /// Parses the embedded building. Panics only on a malformed file, which the tests catch.
    pub fn load() -> Self {
        let mut building: Self =
            serde_json::from_str(BUILDING_JSON).expect("the embedded building.json parses");
        building.stairs = StairLinks::load(&building.levels);
        building
    }

    /// The level with this index.
    pub fn level(&self, index: u32) -> Option<&Level> {
        self.levels.iter().find(|level| level.index == index)
    }

    /// The zone with this id.
    pub fn zone(&self, id: &str) -> Option<&Zone> {
        self.zones.iter().find(|zone| zone.id == id)
    }

    /// The rooms on one storey, in the mock's insertion order.
    pub fn rooms_on(&self, level: u32) -> Vec<&Room> {
        self.rooms
            .iter()
            .filter(|room| room.level == level)
            .collect()
    }

    /// Structural checks the scene and the tests rely on.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != 1 {
            return Err(format!("schema {} is not 1", self.schema));
        }
        if self.levels.len() as u32 != LEVELS {
            return Err(format!("{} levels, expected {LEVELS}", self.levels.len()));
        }
        for (expected, level) in self.levels.iter().enumerate() {
            if level.index != expected as u32 {
                return Err(format!(
                    "level at position {expected} has index {}",
                    level.index
                ));
            }
            if self.rooms_on(level.index).is_empty() {
                return Err(format!("level {} has no rooms", level.index));
            }
        }
        let mut zone_ids: Vec<&str> = self.zones.iter().map(|zone| zone.id.as_str()).collect();
        zone_ids.sort_unstable();
        zone_ids.dedup();
        if zone_ids.len() != self.zones.len() {
            return Err("duplicate zone id".into());
        }
        let mut room_ids: Vec<&str> = self.rooms.iter().map(|room| room.id.as_str()).collect();
        room_ids.sort_unstable();
        room_ids.dedup();
        if room_ids.len() != self.rooms.len() {
            return Err("duplicate room id".into());
        }
        for room in &self.rooms {
            if self.level(room.level).is_none() {
                return Err(format!("room {} names level {}", room.id, room.level));
            }
            if self.zone(&room.zone).is_none() {
                return Err(format!("room {} names zone {}", room.id, room.zone));
            }
            if room.agent.trim().is_empty() {
                return Err(format!("room {} has no agent", room.id));
            }
        }
        Ok(())
    }
}

/// Parses a `#rrggbb` colour into linear-ish sRGB components (0–1).
pub fn hex_to_srgb(hex: &str) -> Option<[f32; 3]> {
    let hex = hex.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let channel = |i: usize| {
        u8::from_str_radix(&hex[i..i + 2], 16)
            .ok()
            .map(|v| v as f32 / 255.0)
    };
    Some([channel(0)?, channel(2)?, channel(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_building_is_valid() {
        let building = Building::load();
        building.validate().expect("the embedded building is valid");
    }

    #[test]
    fn nine_levels_and_the_seeded_rooms() {
        let building = Building::load();
        let per_level: Vec<usize> = (0..LEVELS)
            .map(|level| building.rooms_on(level).len())
            .collect();
        // The mock's makeState() seed: 5, 3, 15, 10, 10, 16 (13 + 3 work-package cells),
        // 4, 4, 4.
        assert_eq!(per_level, vec![5, 3, 15, 10, 10, 16, 4, 4, 4]);
        assert_eq!(building.rooms.len(), 71);
    }

    #[test]
    fn every_room_has_its_zone_and_agent() {
        let building = Building::load();
        for room in &building.rooms {
            assert!(building.zone(&room.zone).is_some(), "{} zone", room.id);
            assert!(!room.agent.is_empty(), "{} agent", room.id);
            assert!(!room.label.is_empty(), "{} label", room.id);
        }
    }

    #[test]
    fn colours_parse() {
        assert_eq!(
            hex_to_srgb("#a5dabb"),
            Some([165.0 / 255.0, 218.0 / 255.0, 187.0 / 255.0])
        );
        assert_eq!(hex_to_srgb("#xyz"), None);
        assert_eq!(hex_to_srgb("a5dabb"), None);
    }
}
