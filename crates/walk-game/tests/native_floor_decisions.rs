//! Integration tests for the floor decisions moved to the natively compiled model (#2147 card D).
//!
//! These tests reach the seat-family decision, the seatable-stations filter, and the zone-chip
//! key facts through the crate's public API — the coverage that was impossible while these
//! decisions lived inside a `#[cfg(target_family = "wasm")]` branch.

use bevy_math::Vec2;
use walk_game::model::building::{Building, chip_state_value, zone_chip_key, zone_chip_state_key};
use walk_game::model::seating::{
    PlayerSeat, PlayerSeatPhase, SeatFamily, seat_family, seat_offer, seatable_stations,
};

// ---------------------------------------------------------------------------
// 1. seat_family follows the phase and the offer
// ---------------------------------------------------------------------------

/// A Seated-phase seat wears the Seated family, both with and without an offer.
#[test]
fn seated_phase_yields_seated_family_with_and_without_offer() {
    let seat = PlayerSeat {
        phase: PlayerSeatPhase::Seated,
        ..Default::default()
    };
    let offer = Some((
        Vec2::new(1.0, 2.0),
        "op9".to_string(),
        "Solution design agent".to_string(),
    ));
    assert_eq!(seat_family(&seat, None), Some(SeatFamily::Seated));
    assert_eq!(seat_family(&seat, offer), Some(SeatFamily::Seated));
}

/// A Free-phase seat with an offer in reach wears the Take family.
#[test]
fn free_phase_with_offer_yields_take_family() {
    let seat = PlayerSeat {
        phase: PlayerSeatPhase::Free,
        ..Default::default()
    };
    let offer = Some((
        Vec2::new(1.0, 2.0),
        "op9".to_string(),
        "Solution design agent".to_string(),
    ));
    assert_eq!(seat_family(&seat, offer), Some(SeatFamily::Take));
}

/// A Free-phase seat with no offer offers no control.
#[test]
fn free_phase_without_offer_yields_no_family() {
    let seat = PlayerSeat {
        phase: PlayerSeatPhase::Free,
        ..Default::default()
    };
    assert_eq!(seat_family(&seat, None), None);
}

/// A Sitting-phase seat is neither walking nor seated — no control, even with an offer.
#[test]
fn sitting_phase_yields_no_family_even_with_offer() {
    let seat = PlayerSeat {
        phase: PlayerSeatPhase::Sitting,
        ..Default::default()
    };
    let offer = Some((
        Vec2::new(1.0, 2.0),
        "op9".to_string(),
        "Solution design agent".to_string(),
    ));
    assert_eq!(seat_family(&seat, offer), None);
    assert_eq!(seat_family(&seat, None), None);
}

/// A Standing-phase seat is neither walking nor seated — no control.
#[test]
fn standing_phase_yields_no_family() {
    let seat = PlayerSeat {
        phase: PlayerSeatPhase::Standing,
        ..Default::default()
    };
    let offer = Some((
        Vec2::new(1.0, 2.0),
        "op9".to_string(),
        "Solution design agent".to_string(),
    ));
    assert_eq!(seat_family(&seat, offer), None);
    assert_eq!(seat_family(&seat, None), None);
}

// ---------------------------------------------------------------------------
// 2. seatable_stations is the floor's own filter
// ---------------------------------------------------------------------------

/// With Building::load() at level 5, a station whose room id carries a role on that floor is
/// offered; a station whose room does not exist is not.
#[test]
fn seatable_stations_filters_by_room_role_on_the_floor() {
    let building = Building::load();
    let level = 5u32;

    let stations: &[(f32, f32, String)] = &[
        (1.5, -2.5, "op9".to_string()),
        (3.5, -2.5, "no_such_room".to_string()),
    ];

    let result = seatable_stations(&building, level, stations);

    // op9 exists on level 5 with role "Solution design agent" — it must be offered.
    let op9_offered = result
        .iter()
        .any(|(_, room, role)| room == "op9" && role == "Solution design agent");
    assert!(
        op9_offered,
        "op9 with its role must be seatable on level 5; got {result:?}"
    );

    // no_such_room does not exist — it must not be offered.
    let bogus_offered = result.iter().any(|(_, room, _)| room == "no_such_room");
    assert!(
        !bogus_offered,
        "a non-existent room must not be seatable; got {result:?}"
    );

    // The result has exactly one entry (op9).
    assert_eq!(
        result.len(),
        1,
        "only op9 should be seatable; got {result:?}"
    );
}

// ---------------------------------------------------------------------------
// 3. zone_chip_key / zone_chip_state_key / chip_state_value
// ---------------------------------------------------------------------------

/// The chip keys and state values are the bridge's facts.
#[test]
fn chip_keys_and_state_values_are_the_bridge_facts() {
    assert_eq!(zone_chip_key("ops"), "floor.zone.ops");
    assert_eq!(zone_chip_state_key("ops"), "floor.zone.ops.state");
    assert_eq!(chip_state_value(true), "on");
    assert_eq!(chip_state_value(false), "off");
}

/// Every zone in the real palette produces its `floor.zone.<id>` chip key and state key.
#[test]
fn every_palette_zone_has_its_chip_keys() {
    let building = Building::load();
    assert_eq!(building.zones.len(), 6, "the palette carries six zones");
    for zone in &building.zones {
        assert_eq!(
            zone_chip_key(&zone.id),
            format!("floor.zone.{}", zone.id),
            "chip key for zone {}",
            zone.id
        );
        assert_eq!(
            zone_chip_state_key(&zone.id),
            format!("floor.zone.{}.state", zone.id),
            "state key for zone {}",
            zone.id
        );
    }
}

// ---------------------------------------------------------------------------
// 4. seat_offer: the nearest station within range that carries a role
// ---------------------------------------------------------------------------

/// seat_offer returns the nearest station within range whose room carries a non-empty role.
#[test]
fn seat_offer_picks_nearest_station_with_role_within_range() {
    let position = Vec2::new(0.0, 0.0);
    let stations: &[(Vec2, String, String)] = &[
        (
            Vec2::new(3.0, 0.0),
            "op9".to_string(),
            "Solution design agent".to_string(),
        ),
        (
            Vec2::new(1.0, 0.0),
            "op8".to_string(),
            "Data pipeline agent".to_string(),
        ),
        (Vec2::new(2.0, 0.0), "empty".to_string(), String::new()), // no role
    ];
    let result = seat_offer(position, stations, 5.0);
    let (chair, room, role) = result.expect("nearest station with role within range");
    assert_eq!(chair, Vec2::new(1.0, 0.0), "op8 is nearer than op9");
    assert_eq!(room, "op8");
    assert_eq!(role, "Data pipeline agent");
}

/// seat_offer returns None when no station is within range.
#[test]
fn seat_offer_returns_none_when_out_of_range() {
    let position = Vec2::new(0.0, 0.0);
    let stations: &[(Vec2, String, String)] = &[(
        Vec2::new(10.0, 0.0),
        "op9".to_string(),
        "Solution design agent".to_string(),
    )];
    assert!(
        seat_offer(position, stations, 5.0).is_none(),
        "station at 10 m is out of range"
    );
}

/// seat_offer returns None when all stations within range carry an empty role.
#[test]
fn seat_offer_returns_none_when_no_station_carries_a_role() {
    let position = Vec2::new(0.0, 0.0);
    let stations: &[(Vec2, String, String)] = &[
        (Vec2::new(1.0, 0.0), "room_a".to_string(), String::new()),
        (Vec2::new(2.0, 0.0), "room_b".to_string(), String::new()),
    ];
    assert!(
        seat_offer(position, stations, 5.0).is_none(),
        "no role means no offer"
    );
}

// ---------------------------------------------------------------------------
// 5. PlayerSeat lifecycle: claim refused unless Free, release restores walking
// ---------------------------------------------------------------------------

/// A Free player can claim; a non-Free player cannot.
#[test]
fn player_seat_claim_is_refused_unless_free() {
    let mut seat = PlayerSeat::default();
    assert!(seat.walks(), "a default seat is Free and walks");
    let home = Vec2::new(1.0, 2.0);
    let chair = Vec2::new(3.0, 4.0);
    assert!(seat.claim(home, chair, "agent"), "claim from Free succeeds");
    assert_eq!(seat.phase, PlayerSeatPhase::Sitting);
    assert!(!seat.walks(), "a Sitting player does not walk");
    assert!(
        !seat.claim(home, chair, "other"),
        "claim from Sitting is refused"
    );
}

/// release from Seated restores the Standing phase and clears the role; release from non-Seated
/// is refused.
#[test]
fn player_seat_release_restores_walking_and_clears_role() {
    let mut seat = PlayerSeat::default();
    seat.claim(Vec2::ZERO, Vec2::ONE, "agent");
    // Sitting -> Seated (advance to the chair)
    // We test release directly from Seated by setting the phase.
    seat.phase = PlayerSeatPhase::Seated;
    assert!(seat.seated());
    assert!(seat.release(), "release from Seated succeeds");
    assert_eq!(seat.phase, PlayerSeatPhase::Standing);
    assert!(seat.role.is_empty(), "release clears the role");
    assert!(!seat.release(), "release from Standing is refused");
}

/// While an offer exists and the player can walk, the family is Take — the shell must not clear
/// the offered facts out from under a pending Take.
#[test]
fn offer_survives_until_the_player_claims() {
    let mut seat = PlayerSeat::default();
    let make_offer = || Some((Vec2::new(1.0, 2.0), "op9".to_string(), "agent".to_string()));
    // Before claim: Free + offer -> Take.
    assert_eq!(seat_family(&seat, make_offer()), Some(SeatFamily::Take));
    // After claim: Sitting -> no family (the walk to the chair holds the keys).
    seat.claim(Vec2::ZERO, Vec2::new(1.0, 2.0), "agent");
    assert_eq!(
        seat_family(&seat, make_offer()),
        None,
        "Sitting phase yields no family"
    );
}
