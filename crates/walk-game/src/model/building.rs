//! The building data: nine levels, the zone palette and the room seed.
//!
//! Extracted from the nine-floor mock (`the retired studio game mock` — the `F` levels table, the
//! `zones` palette and the `makeState()` room seed) for the `bevy/world` part. This is the
//! P1 scene data, not the simulation's building graph: the full `building.json` with walls and
//! vertical links is P2's (`crates/walk-world/data/building.json`). The reduced file lives in
//! this crate's `data/` so the game part owns no file on another part's branch.
//!
//! The model is native-compiled and tested: `bevy.yml`'s native job runs these tests, and the
//! wasm app embeds the same JSON with `include_str!`.

use bevy_ecs::resource::Resource;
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
    /// The canonical deep link a reconciled tenant station opens (#3684); absent for an
    /// authored room.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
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

    /// The role a caller holds when none is named: a customer.
    pub const DEFAULT_ROLE: &'static str = "customer";

    /// The caller's home room: the room whose role matches theirs (case-insensitive); a caller
    /// with no role, or a role with no room, lands in the customer home room.
    pub fn home_room_for(&self, role: Option<&str>) -> Option<&Room> {
        let role = role
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(Self::DEFAULT_ROLE);
        self.rooms
            .iter()
            .find(|room| room.role.eq_ignore_ascii_case(role))
            .or_else(|| {
                self.rooms
                    .iter()
                    .find(|room| room.role.eq_ignore_ascii_case(Self::DEFAULT_ROLE))
            })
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

/// The floor view's zone filter (#2147 G1970.P2.2): which zone, if any, the floor is narrowed
/// to. One chip per zone in the palette, each a toggle — the chip that is on highlights its own
/// zone's rooms and dims the rest, and toggling it again restores the full floor.
///
/// Pure state, like the seat plan: the scene reads it and paints from it, and the native tests
/// drive it without a renderer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Resource)]
pub struct ZoneFilter {
    /// The zone the floor is narrowed to, or `None` for the whole floor.
    active: Option<String>,
}

impl ZoneFilter {
    /// The zone currently narrowed to.
    pub fn active(&self) -> Option<&str> {
        self.active.as_deref()
    }

    /// Toggle a zone's chip. Toggling the zone that is already on turns the filter off and
    /// restores the full floor; toggling any other zone moves the filter onto it. An id the
    /// building does not name is refused, so a chip can never filter by a zone that has no rooms.
    pub fn toggle(&mut self, building: &Building, id: &str) -> bool {
        if building.zone(id).is_none() {
            return false;
        }
        if self.active.as_deref() == Some(id) {
            self.active = None;
        } else {
            self.active = Some(id.to_string());
        }
        true
    }

    /// Whether this zone's rooms are the highlighted ones: with no filter every zone is shown
    /// as it is, and with one only the active zone is.
    pub fn highlights(&self, zone: &str) -> bool {
        match self.active.as_deref() {
            None => true,
            Some(active) => active == zone,
        }
    }

    /// Whether this zone's rooms are dimmed — the exact complement of [`Self::highlights`], so
    /// the floor is never half-lit and never dark everywhere.
    pub fn dims(&self, zone: &str) -> bool {
        !self.highlights(zone)
    }

    /// The chips the floor renders, in the palette's order: one per zone, each keyed by the
    /// zone's own id.
    pub fn chips<'a>(&self, building: &'a Building) -> Vec<ZoneChip<'a>> {
        building
            .zones
            .iter()
            .map(|zone| ZoneChip {
                id: &zone.id,
                label: &zone.label,
                colour: &zone.colour,
                on: self.active.as_deref() == Some(zone.id.as_str()),
            })
            .collect()
    }
}

/// One zone chip the floor view renders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneChip<'a> {
    /// The zone's id, which is also the chip's stable key suffix (`floor.zone.<id>`).
    pub id: &'a str,
    /// The zone's display label.
    pub label: &'a str,
    /// The zone's accent colour, the chip's fill.
    pub colour: &'a str,
    /// Whether this chip is the one that is on.
    pub on: bool,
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

/// How far a dimmed zone carpet band is pulled down from its own colour. The floor is never
/// dark everywhere and never half-lit: [`ZoneFilter::dims`] is the exact complement of its
/// highlights.
pub const CARPET_DIM: f32 = 0.34;

/// The carpet colour the filter asks for: the band's own colour when its zone is highlighted,
/// and that colour pulled down by [`CARPET_DIM`] when it is dimmed. Pure model data — no
/// renderer — so the native tests below drive the decision (#2147).
pub fn carpet_colour(colour: [f32; 4], dims: bool) -> [f32; 4] {
    let factor = if dims { CARPET_DIM } else { 1.0 };
    [
        colour[0] * factor,
        colour[1] * factor,
        colour[2] * factor,
        colour[3],
    ]
}

/// The zone chips' key prefix. Each chip is `floor.zone.<slug>`; the bridge-visible fact of
/// its toggle is the keyed line `floor.zone.<slug>.state`, which reads `on` or `off`. The
/// decision and the keys live here, natively tested; the wasm shell only spawns the buttons.
pub const ZONE_CHIP_PREFIX: &str = "floor.zone";

/// A chip's stable key.
pub fn zone_chip_key(zone: &str) -> String {
    format!("{ZONE_CHIP_PREFIX}.{zone}")
}

/// The keyed line publishing whether a chip is the one that is on.
pub fn zone_chip_state_key(zone: &str) -> String {
    format!("{ZONE_CHIP_PREFIX}.{zone}.state")
}

/// The state line's value for a chip: the bridge-visible fact of the toggle, `on` or `off`.
pub fn chip_state_value(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// The visual weight a zone chip's button wears, as the model names it. The model never names
/// `ButtonKind` (a Bevy component in the wasm-gated `ui`); the shell maps this to `ButtonKind`
/// at the boundary. `Primary` is the on chip, `Ghost` the off chip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipKind {
    /// The confirm/act surface: the chip that is on.
    Primary,
    /// The text-only surface: the chip that is off.
    Ghost,
}

/// What the floor currently shows for one zone chip, as the shell reads it from the ECS: the
/// button's kind (None when no button is present) and the state line's text (None when no line
/// is present). Pure data, so the reconcile decision is tested natively (#2387 G1970.N1.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChipPresent {
    /// The button's kind, or None when the chip has no button yet.
    pub kind: Option<ChipKind>,
    /// The state line's current text, or None when the chip has no state line yet.
    pub state: Option<String>,
}

/// What the shell does to one zone chip's state line: leave it, rewrite a stale one, or spawn
/// the line when the button exists but no line does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipStatePlan {
    /// The line already reads the wanted value.
    Skip,
    /// A line exists but reads the wrong value: rewrite it.
    ResetState,
    /// No line exists: spawn one.
    SpawnState,
}

/// The reconcile plan for one zone chip: what the shell must spawn, re-insert or reconcile. The
/// decision — spawn-if-absent, re-insert-on-stale-kind (the #2147 stale-kind defect: a chip that
/// spawned Ghost and stayed Ghost), and the state-line reconcile — is made here, natively, so a
/// defect is caught by `cargo test` instead of dying behind the wasm gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChipPlan {
    /// The chip's stable button key (`floor.zone.<id>`).
    pub button_key: String,
    /// The chip's state-line key (`floor.zone.<id>.state`).
    pub state_key: String,
    /// Spawn the button (it is absent).
    pub spawn_button: bool,
    /// The button's kind to spawn, when spawning.
    pub spawn_kind: ChipKind,
    /// Re-insert the button's kind when a button is present but wears a stale kind.
    pub reinsert_kind: Option<ChipKind>,
    /// The state line's wanted value (`on`/`off`).
    pub state_value: &'static str,
    /// What to do with the state line.
    pub state: ChipStatePlan,
}

/// Reconcile the wanted chips against what the floor shows, in the palette's order: one plan per
/// wanted chip. The shell spawns the buttons and lines and re-inserts the kinds this names; the
/// decision of WHICH is made here.
pub fn zone_reconcile(wanted: &[ZoneChip<'_>], present: &[ChipPresent]) -> Vec<ChipPlan> {
    wanted
        .iter()
        .enumerate()
        .map(|(index, chip)| {
            let shown = present.get(index);
            let kind = shown.and_then(|p| p.kind);
            let state = shown.and_then(|p| p.state.clone());
            let wanted_value = chip_state_value(chip.on);
            let wanted_kind = if chip.on {
                ChipKind::Primary
            } else {
                ChipKind::Ghost
            };
            let spawn_button = kind.is_none();
            let reinsert_kind = match kind {
                Some(current) if current != wanted_kind => Some(wanted_kind),
                _ => None,
            };
            let state_plan = match state.as_deref() {
                None => ChipStatePlan::SpawnState,
                Some(value) if value != wanted_value => ChipStatePlan::ResetState,
                Some(_) => ChipStatePlan::Skip,
            };
            ChipPlan {
                button_key: zone_chip_key(chip.id),
                state_key: zone_chip_state_key(chip.id),
                spawn_button,
                spawn_kind: wanted_kind,
                reinsert_kind,
                state_value: wanted_value,
                state: state_plan,
            }
        })
        .collect()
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
        // The mock's makeState() seed plus the customer home room on O1 and the research office
        // on T1 (R10, conveyor#3423): 5, 3, 15, 11 (10 + the research office), 10, 17 (13 + 3
        // work-package cells + the customer home room), 4, 4, 4.
        assert_eq!(per_level, vec![5, 3, 15, 11, 10, 17, 4, 4, 4]);
        assert_eq!(building.rooms.len(), 73);
    }

    #[test]
    fn the_home_room_follows_the_role_and_defaults_to_customer() {
        let building = Building::load();
        let customer = building
            .home_room_for(None)
            .expect("the customer home room exists");
        assert_eq!(customer.role, "Customer");
        assert_eq!(customer.id, "customer");
        assert_eq!(
            customer.level, 5,
            "the customer arrives on the O1 lobby floor"
        );
        assert_eq!(building.home_room_for(Some("  ")).unwrap().id, "customer");
        assert_eq!(
            building.home_room_for(Some("CEO")).unwrap().id,
            "ceo",
            "a named role lands in its own room"
        );
        assert_eq!(
            building.home_room_for(Some("nobody")).unwrap().id,
            "customer",
            "an unknown role falls back to the customer home room"
        );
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
    fn the_floor_renders_one_chip_per_zone_and_each_toggles() {
        let building = Building::load();
        let mut filter = ZoneFilter::default();
        assert_eq!(filter.active(), None, "the floor starts whole");
        // Six chips, one per palette entry, in the palette's own order, none of them on.
        let chips = filter.chips(&building);
        assert_eq!(chips.len(), 6);
        assert!(chips.iter().all(|chip| !chip.on));
        let ids: Vec<&str> = chips.iter().map(|chip| chip.id).collect();
        assert_eq!(
            ids,
            vec!["ops", "change", "kata", "strategy", "arch", "runtime"],
            "the chip per zone is the palette's zone"
        );
        assert!(chips.iter().all(|chip| !chip.colour.is_empty()));
        assert!(chips.iter().all(|chip| !chip.label.is_empty()));
        // With no filter the whole floor is shown: every zone is highlighted, none is dimmed.
        assert!(
            building
                .zones
                .iter()
                .all(|zone| filter.highlights(&zone.id))
        );
        assert!(!building.zones.iter().any(|zone| filter.dims(&zone.id)));

        // Toggling one chip narrows the floor to that zone and dims the other five.
        assert!(filter.toggle(&building, "ops"));
        assert_eq!(filter.active(), Some("ops"));
        assert!(filter.highlights("ops"));
        for zone in building.zones.iter().filter(|zone| zone.id != "ops") {
            assert!(filter.dims(&zone.id), "{} is dimmed", zone.id);
        }
        // The chip that is on says so, and only that one.
        let chips = filter.chips(&building);
        assert_eq!(
            chips.iter().filter(|chip| chip.on).count(),
            1,
            "one chip is on"
        );
        assert!(
            chips
                .iter()
                .find(|chip| chip.id == "ops")
                .expect("the ops chip")
                .on
        );

        // Toggling it again restores the full floor.
        assert!(filter.toggle(&building, "ops"));
        assert_eq!(filter.active(), None);
        assert!(
            building
                .zones
                .iter()
                .all(|zone| filter.highlights(&zone.id))
        );
        assert!(!building.zones.iter().any(|zone| filter.dims(&zone.id)));
    }

    #[test]
    fn toggling_another_zone_moves_the_filter_and_an_unknown_zone_is_refused() {
        let building = Building::load();
        let mut filter = ZoneFilter::default();
        filter.toggle(&building, "ops");
        filter.toggle(&building, "kata");
        assert_eq!(
            filter.active(),
            Some("kata"),
            "the filter moves, never stacks"
        );
        assert!(filter.highlights("kata"));
        assert!(filter.dims("ops"));
        // A chip for a zone the building does not name cannot filter the floor.
        assert!(!filter.toggle(&building, "not-a-zone"));
        assert_eq!(filter.active(), Some("kata"));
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

    /// The filter's decision on a carpet is a function of the band's own colour and whether the
    /// zone is dimmed: a highlighted band keeps the colour the art gave it, a dimmed band is
    /// pulled down by `CARPET_DIM` and keeps its alpha, so the floor is never transparent.
    /// Moved here from the wasm-gated scene (#2147): the module compiles natively, so this
    /// test runs in the native suite instead of dying with the render module.
    #[test]
    fn a_highlighted_band_keeps_its_colour_and_a_dimmed_band_is_pulled_down() {
        let own = [0.25, 0.5, 0.75, 1.0];
        assert_eq!(carpet_colour(own, false), own);
        let dimmed = carpet_colour(own, true);
        assert!((dimmed[0] - 0.25 * CARPET_DIM).abs() < 1e-6);
        assert!((dimmed[1] - 0.5 * CARPET_DIM).abs() < 1e-6);
        assert!((dimmed[2] - 0.75 * CARPET_DIM).abs() < 1e-6);
        assert_eq!(dimmed[3], 1.0);
    }

    /// A dimmed band is darker than the band the art painted: the filter narrows the floor, it
    /// does not repaint it in another colour.
    #[test]
    fn dimming_never_lifts_a_band_above_its_own_colour() {
        let own = [0.8, 0.1, 0.3, 1.0];
        let dimmed = carpet_colour(own, true);
        for index in 0..3 {
            assert!(dimmed[index] < own[index]);
        }
    }

    #[test]
    fn the_chip_keys_are_the_ones_the_bridge_reads() {
        assert_eq!(zone_chip_key("ops"), "floor.zone.ops");
        assert_eq!(zone_chip_state_key("ops"), "floor.zone.ops.state");
    }

    #[test]
    fn the_state_value_is_on_or_off() {
        assert_eq!(chip_state_value(true), "on");
        assert_eq!(chip_state_value(false), "off");
    }

    /// Every zone in the real palette produces its `floor.zone.<id>` chip key — the keys are
    /// grounded in the building data the chips are rendered from, not invented strings.
    #[test]
    fn every_palette_zone_has_its_chip_key() {
        let building = Building::load();
        assert_eq!(building.zones.len(), 6);
        for zone in &building.zones {
            assert_eq!(zone_chip_key(&zone.id), format!("floor.zone.{}", zone.id));
            assert_eq!(
                zone_chip_state_key(&zone.id),
                format!("floor.zone.{}.state", zone.id)
            );
        }
    }
}
