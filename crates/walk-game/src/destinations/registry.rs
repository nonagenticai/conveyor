//! The destination registry (P6, F-UI5): one row per census route.
//!
//! The census is `docs/evidence/walk-census.json` — the frozen 56 routes, each with the room
//! it belongs to and its owner. `data/destinations.json` is that census's route set as the
//! game's own data, and `scripts/build-walk-coverage.py --check --game` proves the two still
//! agree. This module is the native half (parse and look up); the screens that use it are
//! wasm-only.

use std::collections::BTreeMap;

use serde::Deserialize;

/// One destination: the census route and the room it is reached from.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Destination {
    /// The route path (`/board/:board_id`).
    pub path: String,
    /// The view name the census carries (`BoardScreen`).
    pub view: String,
    /// The census room (`portfolio`, `utilities`, …) — the game's room for the screen.
    pub room: String,
    /// The census owner (`S1`, `S3`, `G0`).
    pub owner: String,
}

#[derive(Deserialize)]
struct Document {
    #[allow(dead_code)]
    schema: u32,
    #[allow(dead_code)]
    source: String,
    routes: Vec<Destination>,
}

/// The committed registry, parsed. A malformed file yields no rows, never a panic: the game
/// without destinations is a missing feature, not a crashed client.
pub fn load() -> Vec<Destination> {
    serde_json::from_str::<Document>(include_str!("../../data/destinations.json"))
        .map(|document| document.routes)
        .unwrap_or_default()
}

/// The destinations grouped by their room, in the registry's order.
pub fn by_room<'a>(rows: &'a [Destination]) -> BTreeMap<&'a str, Vec<&'a Destination>> {
    let mut grouped: BTreeMap<&str, Vec<&Destination>> = BTreeMap::new();
    for row in rows {
        grouped.entry(row.room.as_str()).or_default().push(row);
    }
    grouped
}

/// The row a path names, if the registry carries it.
pub fn find<'a>(rows: &'a [Destination], path: &str) -> Option<&'a Destination> {
    rows.iter().find(|row| row.path == path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_carries_the_census_route_set() {
        let rows = load();
        assert_eq!(rows.len(), 56, "the census has 56 routes");
        let paths: Vec<&str> = rows.iter().map(|row| row.path.as_str()).collect();
        let mut unique = paths.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), paths.len(), "every path appears once");
        for path in ["/", "/board/:board_id", "/platform", "/settings/admin"] {
            assert!(find(&rows, path).is_some(), "{path} is a census route");
        }
    }

    #[test]
    fn every_room_the_census_names_has_rows() {
        let rows = load();
        let grouped = by_room(&rows);
        let rooms: Vec<&str> = grouped.keys().copied().collect();
        assert_eq!(
            rooms,
            [
                "governance",
                "knowledge",
                "measure",
                "operations",
                "organisation",
                "portfolio",
                "procedures",
                "utilities"
            ],
            "the census's eight rooms, in order"
        );
        assert_eq!(grouped["portfolio"].len(), 15);
        assert_eq!(grouped["operations"].len(), 1);
    }
}
