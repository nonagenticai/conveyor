//! The nine-floor scenarios of ECS §14: stairs, the lift, cross-floor picking, floor unload,
//! the andon cord and role assumption. Every assertion goes through the public API.

mod common;

use std::time::Duration;

use walk_world::{
    AndonStateIn, BuildingGraph, Input, InteractableId, LevelId, Outcome, Problem, RoleKey,
    RoomKey, TIMESTEP, WalkWorld,
};

/// The horizontal direction from the avatar to the first view node of `kind`.
fn aim(world: &WalkWorld, kind: &str) -> (f32, f32) {
    let view = world.view();
    let avatar = view
        .nodes
        .iter()
        .find(|node| node.kind == "avatar")
        .expect("the view always carries the avatar");
    let target = view
        .nodes
        .iter()
        .find(|node| node.kind == kind)
        .unwrap_or_else(|| panic!("no {kind} node on the active floor"));
    (
        target.transform[0] - avatar.transform[0],
        target.transform[2] - avatar.transform[2],
    )
}

#[test]
fn building_is_consistent() {
    let building = BuildingGraph::embedded();
    building
        .validate()
        .expect("the embedded building is consistent");
    assert_eq!(building.floors.len(), 9);

    let census: serde_json::Value =
        serde_json::from_str(include_str!("../../../docs/evidence/walk-census.json"))
            .expect("the census parses");
    let mut census_rooms: Vec<String> = census["routes"]
        .as_array()
        .expect("the census has routes")
        .iter()
        .map(|route| {
            route["room"]
                .as_str()
                .expect("every route names a room")
                .to_owned()
        })
        .collect();
    census_rooms.sort();
    census_rooms.dedup();
    let mut map_rooms: Vec<String> = building.home_rooms().map(|room| room.id.clone()).collect();
    map_rooms.sort();
    assert_eq!(
        census_rooms, map_rooms,
        "every census home room exists exactly once in the map"
    );

    assert_eq!(building.stairs().count(), 8, "one stair per adjacent pair");
    assert_eq!(
        building.cords.len(),
        8,
        "one cord on every floor below the top"
    );
    assert!(
        building
            .lift()
            .and_then(|lift| lift.levels(&building))
            .is_some_and(|(lower, upper)| lower == LevelId(0) && upper == LevelId(8)),
        "the lift stops at all nine levels"
    );
}

#[test]
fn stairs_connect_only_adjacent_floors() {
    let mut world = WalkWorld::new(common::building_config(0));
    world.advance(Duration::ZERO);
    let start = world.loaded_floor();
    let (dx, dz) = aim(&world, "stair");

    for _ in 0..400 {
        world.push_input(Input::Move { x: dx, z: dz });
        world.advance(TIMESTEP);
        if world.loaded_floor() != start {
            break;
        }
    }

    let to = world.loaded_floor();
    assert_ne!(to, start, "walking the stair changes the floor");
    assert_eq!(
        to.0.abs_diff(start.0),
        1,
        "a stair reaches only an adjacent floor"
    );
}

#[test]
fn lift_stops_all_levels() {
    let mut world = WalkWorld::new(common::building_config(0));
    world.advance(Duration::ZERO);
    let start = world.loaded_floor();
    assert!(
        world.view().nodes.iter().any(|node| node.kind == "lift"),
        "the lift is on the active floor's draw list"
    );

    let target = LevelId(8);
    world.push_input(Input::UseLift { to: target });
    world.advance(TIMESTEP);
    assert_eq!(
        world.loaded_floor(),
        start,
        "the lift is a tick-based transit, not a teleport"
    );

    let mut ticks = 0;
    while world.loaded_floor() != target && ticks < 600 {
        world.advance(TIMESTEP);
        ticks += 1;
    }
    assert_eq!(
        world.loaded_floor(),
        target,
        "the lift reaches every floor it serves"
    );
    assert!(ticks > 10, "the transit took ticks, not one frame");
}

#[test]
fn cross_floor_pick_rejected() {
    let mut world = WalkWorld::new(common::building_config(0));
    world.advance(Duration::ZERO);
    let active = world.loaded_floor();
    let config = common::building_config(0);
    let building = BuildingGraph::embedded();
    let elsewhere = config
        .rooms
        .iter()
        .position(|room| building.level_of_room(&room.id) != Some(active))
        .expect("a room on another floor");
    let here = config
        .rooms
        .iter()
        .position(|room| building.level_of_room(&room.id) == Some(active))
        .expect("a room on the active floor");

    world.push_input(Input::Select(InteractableId::Room(RoomKey(
        elsewhere as u8,
    ))));
    world.advance(TIMESTEP);
    assert_eq!(
        world.save().selection,
        None,
        "a cross-floor node resolves to nothing"
    );
    assert_eq!(world.view().highlight, None);

    world.push_input(Input::Select(InteractableId::Room(RoomKey(here as u8))));
    world.advance(TIMESTEP);
    assert_eq!(
        world.save().selection,
        Some(InteractableId::Room(RoomKey(here as u8))),
        "the active floor's node resolves"
    );
    assert_eq!(
        world.view().highlight,
        Some(InteractableId::Room(RoomKey(here as u8)))
    );
}

#[test]
fn floor_unloads_when_left() {
    let mut world = WalkWorld::new(common::building_config(0));
    world.advance(Duration::ZERO);
    let start = world.loaded_floor();
    let initial = world.scene_entity_count();
    assert!(initial > 0, "the start floor has a scene");

    world.push_input(Input::UseLift { to: LevelId(0) });
    let mut ticks = 0;
    while world.loaded_floor() == start && ticks < 600 {
        world.advance(TIMESTEP);
        ticks += 1;
    }
    assert_ne!(world.loaded_floor(), start);
    assert!(world.scene_entity_count() > 0, "the new floor has a scene");
    assert_eq!(world.view().floor, world.loaded_floor());
    assert!(
        world
            .view()
            .nodes
            .iter()
            .all(|node| node.floor == world.loaded_floor()),
        "only the active floor is in the draw list"
    );

    world.push_input(Input::UseLift { to: start });
    let mut ticks = 0;
    while world.loaded_floor() != start && ticks < 600 {
        world.advance(TIMESTEP);
        ticks += 1;
    }
    assert_eq!(world.loaded_floor(), start);
    assert_eq!(
        world.scene_entity_count(),
        initial,
        "the previous floor's scene was freed, not accumulated"
    );
}

#[test]
fn andon_engage_is_a_call_not_a_mirror_write() {
    let mut world = WalkWorld::new(common::building_config(0));
    world.set_manifest(common::manifest());
    world.advance(Duration::ZERO);
    assert!(!world.andon_state().0);

    world.push_input(Input::Andon {
        engage: true,
        reason: "stop the line".into(),
    });
    world.advance(TIMESTEP);

    let calls = world.drain_calls();
    assert_eq!(calls.len(), 1, "the pull leaves as exactly one call");
    assert_eq!(calls[0].action, "andon.engage");
    assert_eq!(
        calls[0].input,
        serde_json::json!({"reason": "stop the line"})
    );
    assert!(
        !world.andon_state().0,
        "the intent never writes the mirrored cord"
    );
    assert!(
        world.view().nodes.iter().any(|node| node.kind == "andon"),
        "the cord is a scene node on the active floor"
    );
}

#[test]
fn andon_release_refused_for_machine() {
    let mut world = WalkWorld::new(common::building_config(0));
    world.set_manifest(common::manifest());
    world.push_andon(AndonStateIn {
        engaged: true,
        reason: "stop the line".into(),
    });
    world.advance(TIMESTEP);
    assert!(world.andon_state().0, "the tenant topic engaged the cord");
    let before = world.andon_state();

    world.push_input(Input::Andon {
        engage: false,
        reason: String::new(),
    });
    world.advance(TIMESTEP);
    let calls = world.drain_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].action, "andon.release");

    world.resolve(
        calls[0].id,
        Outcome::Refused(Problem::new(
            403,
            "person_required",
            "Forbidden",
            "only a person may release the andon cord",
        )),
    );
    world.advance(TIMESTEP);

    assert_eq!(
        world.andon_state(),
        before,
        "a refusal never writes the mirror"
    );
    let view = world.view();
    let problem = view
        .overlays
        .iter()
        .find(|overlay| overlay.kind == "problem")
        .expect("the 403 is surfaced");
    assert_eq!(
        problem.text, "only a person may release the andon cord",
        "the refusal is shown verbatim"
    );
}

#[test]
fn role_assumption_changes_no_authority() {
    let mut world = WalkWorld::new(common::building_config(0));
    world.set_manifest(common::manifest());
    world.advance(Duration::ZERO);
    let authority = world.manifest();
    assert!(world.save().role.is_none());

    world.push_input(Input::AssumeRole {
        role: "kanban-coach".into(),
    });
    world.advance(TIMESTEP);

    assert!(
        world.drain_calls().is_empty(),
        "a role assumption emits no call"
    );
    assert_eq!(world.save().role, Some(RoleKey("kanban-coach".into())));
    assert_eq!(
        world.manifest(),
        authority,
        "a role is a view preset, never a privilege"
    );
    let view = world.view();
    let role = view
        .overlays
        .iter()
        .find(|overlay| overlay.kind == "role")
        .expect("the HUD shows the assumed role");
    assert_eq!(role.text, "Kanban Coach");
}
