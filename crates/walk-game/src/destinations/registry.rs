//! The destination registry (P6, F-UI5): one row per census route.
//!
//! The census is `docs/evidence/walk-census.json` — the frozen 65 routes, each with the room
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
pub fn by_room(rows: &[Destination]) -> BTreeMap<&str, Vec<&Destination>> {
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

    /// The frozen census the registry must mirror: `(pattern, room)` per route. Deriving the
    /// expectations from the census keeps the test honest when the record grows.
    fn census_routes() -> Vec<(String, String)> {
        let census: serde_json::Value =
            serde_json::from_str(include_str!("../../../../docs/evidence/walk-census.json"))
                .expect("the census parses");
        census["routes"]
            .as_array()
            .expect("the census has routes")
            .iter()
            .map(|route| {
                (
                    route["pattern"]
                        .as_str()
                        .expect("every route names a pattern")
                        .to_owned(),
                    route["room"]
                        .as_str()
                        .expect("every route names a room")
                        .to_owned(),
                )
            })
            .collect()
    }

    #[test]
    fn the_registry_carries_the_census_route_set() {
        let rows = load();
        let census = census_routes();
        let mut paths: Vec<&str> = rows.iter().map(|row| row.path.as_str()).collect();
        let mut census_paths: Vec<&str> = census
            .iter()
            .map(|(pattern, _room)| pattern.as_str())
            .collect();
        paths.sort_unstable();
        census_paths.sort_unstable();
        assert_eq!(
            paths, census_paths,
            "the registry carries exactly the census route set"
        );
        let mut unique = paths.clone();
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
        let census = census_routes();
        let rooms: Vec<&str> = grouped.keys().copied().collect();
        let mut census_rooms: Vec<&str> = census
            .iter()
            .map(|(_pattern, room)| room.as_str())
            .collect();
        census_rooms.sort_unstable();
        census_rooms.dedup();
        assert_eq!(rooms, census_rooms, "exactly the census's rooms, in order");
        for room in &census_rooms {
            let expected = census
                .iter()
                .filter(|(_pattern, row_room)| row_room == room)
                .count();
            assert_eq!(
                grouped[room].len(),
                expected,
                "{room} carries every census row and no others"
            );
        }
    }
}
