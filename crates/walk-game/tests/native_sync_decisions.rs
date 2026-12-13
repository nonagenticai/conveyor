//! Integration tests for the sync decisions moved to the natively compiled model (#2387).
//!
//! The two ECS systems that used to decide the seat layer and the zone chips inline —
//! `world::input::sync_seat_controls` and `world::input::sync_zone_chips` — hand their
//! decision to `model::seating::seat_layer_action` and `model::building::zone_reconcile`. The
//! shell now only spawns, culls and re-inserts what those two name, so the decision is compiled
//! and tested here: the `world` module is gated `#[cfg(target_arch = "wasm32")]` and a defect
//! inside it never reached `cargo test`.
//!
//! @verify=G1970.N1.1 — the seat layer's rebuild-cull follows the seat through a claim.
//! @verify=G1970.N1.2 — the zone chips reconcile spawn / re-insert / state-line, chip by key.

use bevy_math::Vec2;
use walk_game::model::building::{
    Building, ChipKind, ChipPlan, ChipPresent, ChipStatePlan, ZoneChip, ZoneFilter,
    chip_state_value, zone_chip_key, zone_chip_state_key, zone_reconcile,
};
use walk_game::model::seating::{
    PlayerSeat, PlayerSeatPhase, SeatFamily, SeatLayerAction, seat_family, seat_layer_action,
};

/// One chip's presence as the shell reads it off the ECS: neither a button nor a line yet.
fn absent() -> ChipPresent {
    ChipPresent {
        kind: None,
        state: None,
    }
}

/// One wanted chip, built directly: the reconcile reads the id, the `on` flag and nothing else —
/// the label and colour are the shell's to paint.
fn chip(id: &'static str, on: bool) -> ZoneChip<'static> {
    ZoneChip {
        id,
        label: "Operations",
        colour: "#000000",
        on,
    }
}

/// One wanted chip plus the presence the floor shows for it, as the same value the shell would
/// report after a correct first spawn.
fn matched(
    id: &'static str,
    on: bool,
    kind: ChipKind,
    state: &str,
) -> (ZoneChip<'static>, ChipPresent) {
    (
        chip(id, on),
        ChipPresent {
            kind: Some(kind),
            state: Some(state.to_string()),
        },
    )
}

// ---------------------------------------------------------------------------
// 1. @verify=G1970.N1.1 — seat_layer_action: the rebuild-cull
// ---------------------------------------------------------------------------

/// No layer and no control wanted: nothing to do.
#[test]
fn seat_layer_action_skips_when_no_layer_and_no_control() {
    assert_eq!(
        seat_layer_action(None, None),
        SeatLayerAction::Skip,
        "nothing is worn and nothing is wanted"
    );
}

/// No layer, control wanted: the wanted family is spawned.
#[test]
fn seat_layer_action_spawns_when_layer_absent_and_control_wanted() {
    assert_eq!(
        seat_layer_action(None, Some(SeatFamily::Take)),
        SeatLayerAction::Spawn(SeatFamily::Take)
    );
}

/// The control went away: a layer is wearing a family that is no longer wanted, so it is culled.
#[test]
fn seat_layer_action_despawns_when_the_control_goes_away() {
    assert_eq!(
        seat_layer_action(Some(SeatFamily::Seated), None),
        SeatLayerAction::Despawn,
        "the stand layer must not outlive the seat it names"
    );
}

/// The layer already wears the wanted family: skip, rather than tearing down and respawning the
/// same control every frame.
#[test]
fn seat_layer_action_skips_when_the_layer_already_wears_the_wanted_family() {
    assert_eq!(
        seat_layer_action(Some(SeatFamily::Take), Some(SeatFamily::Take)),
        SeatLayerAction::Skip
    );
    assert_eq!(
        seat_layer_action(Some(SeatFamily::Seated), Some(SeatFamily::Seated)),
        SeatLayerAction::Skip
    );
}

/// The family changed under an existing layer: it is rebuilt onto the wanted family, not left
/// wearing the stale one and not despawned.
#[test]
fn seat_layer_action_rebuilds_when_the_family_changes() {
    assert_eq!(
        seat_layer_action(Some(SeatFamily::Take), Some(SeatFamily::Seated)),
        SeatLayerAction::Rebuild(SeatFamily::Seated)
    );
    assert_eq!(
        seat_layer_action(Some(SeatFamily::Seated), Some(SeatFamily::Take)),
        SeatLayerAction::Rebuild(SeatFamily::Take)
    );
}

/// The decision drives the seat through a real claim: a free player with an offer in reach wears
/// the take family, so an absent layer spawns it; the claim moves the seat to `Sitting`, which
/// wears nothing, so the layer that existed is culled. The whole transition is the model's own
/// `seat_family` feeding `seat_layer_action` — no world, no renderer.
#[test]
fn layer_action_follows_the_seat_through_a_claim() {
    let offer = || {
        Some((
            Vec2::new(1.0, 2.0),
            "op9".to_string(),
            "Solution design agent".to_string(),
        ))
    };

    let mut seat = PlayerSeat::default();
    assert_eq!(seat.phase, PlayerSeatPhase::Free, "a fresh seat walks");

    // Free + an offer in reach: the take family, so the layer is spawned.
    let wanted = seat_family(&seat, offer());
    assert_eq!(wanted, Some(SeatFamily::Take));
    assert_eq!(
        seat_layer_action(None, wanted),
        SeatLayerAction::Spawn(SeatFamily::Take)
    );
    let existing = wanted;

    // The claim takes: Sitting is neither walking nor occupying, so it wears no family and the
    // layer that was just spawned is culled rather than left offering a take onto a claimed seat.
    assert!(seat.claim(Vec2::ZERO, Vec2::ONE, "agent"));
    let wanted = seat_family(&seat, offer());
    assert_eq!(wanted, None, "Sitting wears no family");
    assert_eq!(
        seat_layer_action(existing, wanted),
        SeatLayerAction::Despawn
    );
}

// ---------------------------------------------------------------------------
// 2. @verify=G1970.N1.2 — zone_reconcile: spawn, re-insert, state line
// ---------------------------------------------------------------------------

/// Nothing is present: both the button and the state line are spawned, the button wearing the
/// kind the chip wants and the line reading the wanted value.
#[test]
fn zone_reconcile_spawns_button_and_state_when_nothing_is_present() {
    let plans: Vec<ChipPlan> = zone_reconcile(&[chip("ops", false)], &[absent()]);
    assert_eq!(plans.len(), 1);
    let plan = &plans[0];
    assert!(plan.spawn_button, "no button is present, so one is spawned");
    assert_eq!(plan.spawn_kind, ChipKind::Ghost, "an off chip is a ghost");
    assert_eq!(plan.state, ChipStatePlan::SpawnState);
    assert_eq!(plan.state_value, "off");
    assert_eq!(
        plan.state_value,
        chip_state_value(false),
        "the plan's value is the model's own fact"
    );
}

/// The button already wears the wanted kind and the line already reads the wanted value: the
/// chip is left exactly alone.
#[test]
fn zone_reconcile_skips_when_kind_and_state_already_match() {
    let (wanted, present) = matched("ops", true, ChipKind::Primary, "on");
    let plans = zone_reconcile(&[wanted], &[present]);
    assert_eq!(plans.len(), 1);
    let plan = &plans[0];
    assert!(!plan.spawn_button, "the button is present");
    assert_eq!(plan.reinsert_kind, None, "the kind is not stale");
    assert_eq!(plan.state, ChipStatePlan::Skip);
    assert_eq!(plan.state_value, "on");
}

/// The button is present but wears a stale kind — the #2147 defect, where a chip spawned as a
/// ghost stayed a ghost after the filter moved onto it. The plan re-inserts the wanted kind
/// instead of leaving the wrong surface on the floor.
#[test]
fn zone_reconcile_reinserts_kind_when_the_button_wears_a_stale_kind() {
    let (wanted, present) = matched("ops", true, ChipKind::Ghost, "on");
    let plans = zone_reconcile(&[wanted], &[present]);
    assert_eq!(plans.len(), 1);
    let plan = &plans[0];
    assert!(!plan.spawn_button, "the button is present");
    assert_eq!(
        plan.reinsert_kind,
        Some(ChipKind::Primary),
        "the stale ghost must be re-inserted as the on chip"
    );
    // The same defect in the other direction: an on chip left wearing Primary after the filter
    // moved away is re-inserted as a ghost.
    let (wanted, present) = matched("ops", false, ChipKind::Primary, "off");
    let plans = zone_reconcile(&[wanted], &[present]);
    assert_eq!(plans[0].reinsert_kind, Some(ChipKind::Ghost));
}

/// The button is right but the state line reads the wrong value: the line is rewritten rather
/// than left publishing a fact the floor no longer holds.
#[test]
fn zone_reconcile_resets_state_line_that_reads_the_wrong_value() {
    let (wanted, present) = matched("ops", true, ChipKind::Primary, "off");
    let plans = zone_reconcile(&[wanted], &[present]);
    assert_eq!(plans.len(), 1);
    let plan = &plans[0];
    assert!(!plan.spawn_button);
    assert_eq!(plan.reinsert_kind, None, "the button's kind is right");
    assert_eq!(plan.state, ChipStatePlan::ResetState);
    assert_eq!(
        plan.state_value, "on",
        "the line is rewritten to the wanted value"
    );
}

/// The button exists but no state line does: the button is left alone and only the line is
/// spawned — a chip with no keyed fact is invisible to the bridge.
#[test]
fn zone_reconcile_spawns_state_line_when_button_exists_but_no_line_does() {
    let wanted = chip("ops", false);
    let present = ChipPresent {
        kind: Some(ChipKind::Ghost),
        state: None,
    };
    let plans = zone_reconcile(&[wanted], &[present]);
    assert_eq!(plans.len(), 1);
    let plan = &plans[0];
    assert!(
        !plan.spawn_button,
        "the button is present, so only the line is missing"
    );
    assert_eq!(plan.reinsert_kind, None);
    assert_eq!(plan.state, ChipStatePlan::SpawnState);
    assert_eq!(plan.state_value, "off");
}

/// Every chip is reconciled by its own key, in the palette's order: an extra presence the floor
/// carries beyond the wanted chips is ignored, and no chip is matched against another's key.
#[test]
fn zone_reconcile_matches_each_chip_by_its_key_ignoring_extra_present() {
    let wanted = [chip("ops", true), chip("kata", false)];
    let present = [
        ChipPresent {
            kind: Some(ChipKind::Primary),
            state: Some("on".to_string()),
        },
        absent(),
        // An extra presence the wanted chips do not cover: the plans are driven by `wanted`.
        ChipPresent {
            kind: Some(ChipKind::Ghost),
            state: Some("off".to_string()),
        },
    ];

    let plans = zone_reconcile(&wanted, &present);
    assert_eq!(
        plans.len(),
        wanted.len(),
        "one plan per wanted chip; the extra presence is ignored"
    );
    for (plan, zone) in plans.iter().zip(wanted.iter()) {
        assert_eq!(plan.button_key, zone_chip_key(zone.id));
        assert_eq!(plan.state_key, zone_chip_state_key(zone.id));
    }
    assert_eq!(plans[0].button_key, "floor.zone.ops");
    assert_eq!(plans[0].state_key, "floor.zone.ops.state");
    assert_eq!(plans[1].button_key, "floor.zone.kata");
    assert_eq!(plans[1].state_key, "floor.zone.kata.state");
    // Each chip answered for its own presence: ops matched, kata had to spawn.
    assert_eq!(plans[0].spawn_button, false);
    assert_eq!(plans[1].spawn_button, true);
}

/// Against the floor's real palette: one chip is on and wears Primary, every other chip is a
/// ghost. Exactly one Primary across the whole floor — the active zone's — is the fact the
/// filter's single-active-zone rule exists to hold.
#[test]
fn zone_reconcile_marks_only_the_active_chip_primary() {
    let building = Building::load();
    assert_eq!(building.zones.len(), 6, "the palette carries six zones");

    let mut filter = ZoneFilter::default();
    let active = "ops";
    assert!(
        filter.toggle(&building, active),
        "{active} is a zone of the embedded palette"
    );
    assert_eq!(filter.active(), Some(active));

    let wanted = filter.chips(&building);
    assert_eq!(wanted.len(), building.zones.len());

    let present: Vec<ChipPresent> = wanted.iter().map(|_| absent()).collect();
    let plans = zone_reconcile(&wanted, &present);

    let primaries: Vec<&str> = plans
        .iter()
        .filter(|plan| plan.spawn_kind == ChipKind::Primary)
        .map(|plan| plan.button_key.as_str())
        .collect();
    assert_eq!(
        primaries,
        vec![zone_chip_key(active).as_str()],
        "exactly one chip is Primary: the one the filter holds on"
    );
    assert_eq!(
        plans
            .iter()
            .filter(|plan| plan.spawn_kind == ChipKind::Ghost)
            .count(),
        building.zones.len() - 1,
        "every other chip is a ghost"
    );
    // The on chip publishes `on`, the rest `off` — each from the model's own value, never written
    // down a second time.
    for plan in &plans {
        let expected = chip_state_value(plan.button_key == zone_chip_key(active));
        assert_eq!(
            plan.state_value, expected,
            "state value for {}",
            plan.button_key
        );
        assert!(plan.spawn_button, "nothing is present yet");
        assert_eq!(plan.state, ChipStatePlan::SpawnState);
        assert_eq!(plan.reinsert_kind, None);
    }
}
