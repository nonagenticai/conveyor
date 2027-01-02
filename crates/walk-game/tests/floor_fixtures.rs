//! Keep the Playwright inventory and keyboard directory expectations in sync with the game.

use std::collections::BTreeMap;
use walk_game::model::building::{Building, LEVELS};

fn floors() -> Vec<BTreeMap<String, usize>> {
    serde_json::from_str(include_str!("../e2e/floor-counts.json")).expect("floor count fixture")
}

/// @verify=GW-W2C.1
#[test]
fn station_counts_match_each_floor() {
    let building = Building::load();
    let expected = floors();
    assert_eq!(expected.len(), LEVELS as usize);
    for level in 0..LEVELS {
        let mut actual: BTreeMap<String, usize> = ["desk", "board", "council", "server"]
            .map(|kind| (kind.to_owned(), 0))
            .into();
        for room in building.rooms_on(level) {
            *actual.entry(room.kind.clone()).or_default() += 1;
        }
        assert_eq!(actual, expected[level as usize], "floor {level}");
    }
}

/// @verify=GW-W2C.2
#[test]
fn directory_totals_match_each_floor() {
    let building = Building::load();
    let totals: Vec<usize> = floors().iter().map(|floor| floor.values().sum()).collect();
    let rooms: Vec<_> = building
        .levels
        .iter()
        .map(|level| building.rooms_on(level.index).len())
        .collect();
    assert_eq!(totals, rooms);
    assert_eq!(totals.iter().sum::<usize>(), building.rooms.len());
}
