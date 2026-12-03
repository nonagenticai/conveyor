//! The live building inventory the e2e building spec reads (`window.__walkGame.inventory`).
//!
//! It reports what the renderer actually spawned on the active floor — the station rows with
//! their kind and label, the counts per kind, and the fixtures — plus the floor identity from
//! the building data. It is read-only: nothing here reads input or changes game state.

use std::cell::RefCell;
use std::collections::BTreeMap;

use bevy::prelude::*;
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::world::{ActiveFloor, BuildingData, FloorRoot};

use super::StationKind;
use super::scene::{FigureMarker, FixtureMarker, StationMarker};

thread_local! {
    static INVENTORY: RefCell<String> = const { RefCell::new(String::new()) };
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Row<'a> {
    room: &'a str,
    kind: &'a str,
    label: &'a str,
    zone: &'a str,
    colour: &'a str,
    /// World x of the station's body (the collision spec walks to it).
    x: f32,
    /// World z of the station's body.
    z: f32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot<'a> {
    floor: u32,
    code: &'a str,
    title: &'a str,
    name: &'a str,
    rooms_on_floor: usize,
    stations: Vec<Row<'a>>,
    counts: BTreeMap<&'static str, usize>,
    fixtures: BTreeMap<&'static str, bool>,
    /// The figures the renderer spawned on this floor (one per station).
    figures: usize,
}

/// The latest inventory, as JSON (`{}` before the first furnished floor).
#[wasm_bindgen]
pub fn building_inventory() -> String {
    INVENTORY.with(|inventory| {
        let value = inventory.borrow();
        if value.is_empty() {
            "{}".to_string()
        } else {
            value.clone()
        }
    })
}

/// Publishes the active floor's inventory each frame.
pub(crate) fn publish(
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    roots: Query<&FloorRoot>,
    stations: Query<&StationMarker>,
    fixtures: Query<&FixtureMarker>,
    figures: Query<&FigureMarker>,
) {
    if roots.is_empty() {
        return;
    }
    let Some(floor) = building.0.level(active.level) else {
        return;
    };
    let rows: Vec<Row> = stations
        .iter()
        .map(|station| Row {
            room: &station.room,
            kind: station.kind,
            label: &station.label,
            zone: &station.zone,
            colour: &station.colour,
            x: station.x,
            z: station.z,
        })
        .collect();
    let mut counts: BTreeMap<&'static str, usize> = StationKind::ALL
        .into_iter()
        .map(|kind| (kind.code(), 0))
        .collect();
    for station in &stations {
        if let Some(count) = counts.get_mut(station.kind) {
            *count += 1;
        }
    }
    let mut present: BTreeMap<&'static str, bool> =
        [("lift", false), ("stairs", false), ("cord", false)]
            .into_iter()
            .collect();
    for fixture in &fixtures {
        if let Some(on) = present.get_mut(fixture.kind) {
            *on = true;
        }
    }
    let snapshot = Snapshot {
        floor: active.level,
        code: &floor.code,
        title: &floor.title,
        name: &floor.name,
        rooms_on_floor: building.0.rooms_on(active.level).len(),
        stations: rows,
        counts,
        fixtures: present,
        figures: figures.iter().count(),
    };
    let json = serde_json::to_string(&snapshot).unwrap_or_default();
    INVENTORY.with(|inventory| *inventory.borrow_mut() = json);
}
