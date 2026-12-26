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

use crate::model::collision::COLLEAGUE_RADIUS;
use crate::world::{ActiveFloor, BuildingData, FloorRoot};

use super::StationKind;
use super::scene::{FigureMarker, FixtureMarker, StationMarker, WorkstationDevice};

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
    destination: Option<&'static str>,
    device: bool,
    /// World x of the station's body (the collision spec walks to it).
    x: f32,
    /// World z of the station's body.
    z: f32,
}

#[derive(Serialize)]
struct Person<'a> {
    name: &'a str,
    role: &'a str,
    room: &'a str,
    x: f32,
    z: f32,
    radius: f32,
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
    /// Dynamic tenant station room ids on this floor with no free slot (#3684): reported,
    /// never silently dropped from the count.
    unplaced: Vec<String>,
    counts: BTreeMap<&'static str, usize>,
    fixtures: BTreeMap<&'static str, bool>,
    /// The figures the renderer spawned on this floor (one per station).
    figures: usize,
    people: Vec<Person<'a>>,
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
    stations: Query<(&StationMarker, &ChildOf)>,
    fixtures: Query<(&FixtureMarker, &ChildOf)>,
    figures: Query<(&FigureMarker, &Transform)>,
    devices: Query<(&WorkstationDevice, &ChildOf)>,
) {
    if roots.is_empty() {
        return;
    }
    let Some(floor) = building.0.level(active.level) else {
        return;
    };
    let on_active_floor = |parent: &ChildOf| {
        roots
            .get(parent.parent())
            .is_ok_and(|root| root.level == active.level)
    };
    let devices: std::collections::BTreeSet<_> = devices
        .iter()
        .filter(|(_, parent)| on_active_floor(parent))
        .map(|(device, _)| device.room.as_str())
        .collect();
    let rows: Vec<Row> = stations
        .iter()
        .filter(|(_, parent)| on_active_floor(parent))
        .map(|(station, _)| Row {
            room: &station.room,
            kind: station.kind,
            label: &station.label,
            zone: &station.zone,
            colour: &station.colour,
            destination: station.destination,
            device: devices.contains(station.room.as_str()),
            x: station.x,
            z: station.z,
        })
        .collect();
    let mut counts: BTreeMap<&'static str, usize> = StationKind::ALL
        .into_iter()
        .map(|kind| (kind.code(), 0))
        .collect();
    for station in &rows {
        if let Some(count) = counts.get_mut(station.kind) {
            *count += 1;
        }
    }
    let mut present: BTreeMap<&'static str, bool> =
        [("lift", false), ("stairs", false), ("cord", false)]
            .into_iter()
            .collect();
    for (fixture, parent) in &fixtures {
        if on_active_floor(parent)
            && let Some(on) = present.get_mut(fixture.kind)
        {
            *on = true;
        }
    }
    let people: Vec<_> = figures
        .iter()
        .filter(|(figure, _)| figure.level == active.level)
        .map(|(figure, transform)| Person {
            name: &figure.name,
            role: &figure.role,
            room: &figure.room,
            x: transform.translation.x,
            z: transform.translation.z,
            radius: COLLEAGUE_RADIUS,
        })
        .collect();
    let snapshot = Snapshot {
        floor: active.level,
        code: &floor.code,
        title: &floor.title,
        name: &floor.name,
        rooms_on_floor: building.0.rooms_on(active.level).len(),
        stations: rows,
        unplaced: super::plan_floor(&building.0, active.level)
            .map(|plan| plan.overflow)
            .unwrap_or_default(),
        counts,
        fixtures: present,
        figures: people.len(),
        people,
    };
    let json = serde_json::to_string(&snapshot).unwrap_or_default();
    INVENTORY.with(|inventory| *inventory.borrow_mut() = json);
}
