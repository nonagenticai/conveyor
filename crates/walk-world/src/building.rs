//! The building graph: the nine floors, their rooms, the vertical links and the andon cords
//! (ECS §3/§5). `WorldConfig.building` is the construction input; the embedded file is the
//! committed map the walk coverage instrument also checks, so the two verifiers agree.

use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::entity::LevelId;

/// The embedded building map (the crate's `data/building.json`).
pub const BUILDING_JSON: &str = include_str!("../data/building.json");

/// The number of storeys the graph carries.
pub const LEVELS: usize = 9;

/// One storey. Index 0 is the lowest basement; the highest index is the top floor.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Floor {
    pub id: String,
    #[serde(default)]
    pub index: u8,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub title: String,
}

/// One room of the map. `home` marks a census route's home room (SPEC §4.1).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RoomSpec {
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub floor: String,
    #[serde(default)]
    pub zone: String,
    #[serde(default)]
    pub home: bool,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub z: f32,
    #[serde(default)]
    pub w: f32,
    #[serde(default)]
    pub d: f32,
}

/// A stair is walked; a lift is ridden (SPEC §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkKind {
    Stair,
    Lift,
}

/// One vertical link between floors, named by floor id.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LinkSpec {
    pub id: String,
    pub kind: LinkKind,
    #[serde(default)]
    pub floors: Vec<String>,
}

impl LinkSpec {
    /// The lower and upper levels the link joins, when every named floor is known.
    pub fn levels(&self, building: &BuildingGraph) -> Option<(LevelId, LevelId)> {
        let mut levels = self
            .floors
            .iter()
            .filter_map(|id| building.level_index(id))
            .collect::<Vec<_>>();
        if levels.len() != self.floors.len() || levels.is_empty() {
            return None;
        }
        levels.sort();
        Some((levels[0], *levels.last()?))
    }
}

/// One andon cord, on a floor's Change Management side (SPEC §2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CordSpec {
    pub id: String,
    pub floor: String,
}

/// The nine-level map and its vertical links (ECS §5).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BuildingGraph {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub floors: Vec<Floor>,
    #[serde(default)]
    pub rooms: Vec<RoomSpec>,
    #[serde(default)]
    pub links: Vec<LinkSpec>,
    #[serde(default)]
    pub cords: Vec<CordSpec>,
}

impl BuildingGraph {
    /// The committed map, parsed. A malformed file is a build defect the tests catch.
    pub fn embedded() -> Self {
        serde_json::from_str(BUILDING_JSON).expect("the embedded building.json parses")
    }

    /// The committed map's text, for the shell's `WorldConfig`.
    pub fn embedded_json() -> &'static str {
        BUILDING_JSON
    }

    pub fn is_empty(&self) -> bool {
        self.floors.is_empty()
    }

    /// The level a floor id names.
    pub fn level_index(&self, id: &str) -> Option<LevelId> {
        self.floors
            .iter()
            .find(|floor| floor.id == id)
            .map(|floor| LevelId(floor.index))
    }

    /// The floor a room sits on.
    pub fn level_of_room(&self, id: &str) -> Option<LevelId> {
        self.room(id).and_then(|room| self.level_index(&room.floor))
    }

    /// The floor a cord hangs on.
    pub fn level_of_cord(&self, cord: &CordSpec) -> Option<LevelId> {
        self.level_index(&cord.floor)
    }

    pub fn level(&self, level: LevelId) -> Option<&Floor> {
        self.floors.iter().find(|floor| floor.index == level.0)
    }

    pub fn room(&self, id: &str) -> Option<&RoomSpec> {
        self.rooms.iter().find(|room| room.id == id)
    }

    /// The census home rooms, in file order.
    pub fn home_rooms(&self) -> impl Iterator<Item = &RoomSpec> {
        self.rooms.iter().filter(|room| room.home)
    }

    /// The highest (top) floor's index.
    pub fn highest(&self) -> Option<LevelId> {
        self.floors
            .iter()
            .map(|floor| floor.index)
            .max()
            .map(LevelId)
    }

    /// The first lift shaft, if the map has one.
    pub fn lift(&self) -> Option<&LinkSpec> {
        self.links.iter().find(|link| link.kind == LinkKind::Lift)
    }

    pub fn stairs(&self) -> impl Iterator<Item = &LinkSpec> {
        self.links
            .iter()
            .filter(|link| link.kind == LinkKind::Stair)
    }

    /// The invariants the coverage instrument also proves: nine contiguous floors, known rooms,
    /// adjacent-pair stairs, a lift at every floor, and one cord on every floor below the top
    /// (the top floor has no Change Management side, so no cord).
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != 1 {
            return Err(format!("schema {} is not 1", self.schema));
        }
        if self.floors.len() != LEVELS {
            return Err(format!("{} floors, expected {LEVELS}", self.floors.len()));
        }
        let mut ids = BTreeSet::new();
        for floor in &self.floors {
            if !ids.insert(floor.id.clone()) {
                return Err(format!("duplicate floor id {}", floor.id));
            }
        }
        let indices: BTreeSet<u8> = self.floors.iter().map(|floor| floor.index).collect();
        if indices.len() != self.floors.len() {
            return Err("duplicate floor index".into());
        }
        for (expected, index) in indices.iter().enumerate() {
            if usize::from(*index) != expected {
                return Err(format!(
                    "floor indices {indices:?} are not contiguous from 0"
                ));
            }
        }
        let mut rooms = BTreeSet::new();
        for room in &self.rooms {
            if !rooms.insert(room.id.clone()) {
                return Err(format!("duplicate room id {}", room.id));
            }
            if self.level_index(&room.floor).is_none() {
                return Err(format!(
                    "room {} sits on unknown floor {}",
                    room.id, room.floor
                ));
            }
        }
        let highest = self.highest();
        for link in &self.links {
            let Some((lower, upper)) = link.levels(self) else {
                return Err(format!("link {} names an unknown floor", link.id));
            };
            match link.kind {
                LinkKind::Stair => {
                    if link.floors.len() != 2 {
                        return Err(format!(
                            "stair {} joins {} floors, expected 2",
                            link.id,
                            link.floors.len()
                        ));
                    }
                    if upper.0 != lower.0.saturating_add(1) {
                        return Err(format!(
                            "stair {} joins non-adjacent floors {lower:?}..{upper:?}",
                            link.id
                        ));
                    }
                }
                LinkKind::Lift => {
                    if let Some(highest) = highest
                        && (lower.0 != 0 || upper.0 != highest.0)
                    {
                        return Err(format!(
                            "lift {} does not stop at all {} levels",
                            link.id, LEVELS
                        ));
                    }
                }
            }
        }
        let mut corded = BTreeSet::new();
        for cord in &self.cords {
            let Some(level) = self.level_of_cord(cord) else {
                return Err(format!(
                    "cord {} hangs on unknown floor {}",
                    cord.id, cord.floor
                ));
            };
            if !corded.insert(level) {
                return Err(format!("two andon cords on one floor {}", cord.floor));
            }
        }
        if let Some(highest) = highest {
            for floor in &self.floors {
                let level = LevelId(floor.index);
                let expected = level != highest;
                if expected && !corded.contains(&level) {
                    return Err(format!("floor {} has no andon cord", floor.id));
                }
                if !expected && corded.contains(&level) {
                    return Err(format!(
                        "top floor {} must not have an andon cord",
                        floor.id
                    ));
                }
            }
        }
        Ok(())
    }
}
