//! Convert a tenant snapshot into desks. The scope, never a title or a
//! person's name, determines co-location. Unknown scope kinds keep a desk.
use super::{
    building::Room,
    layout::DYNAMIC_SLOTS,
    population::{RecordKind, StationRecord},
    portfolio_tree::PortfolioTree,
    staffing::Staffing,
};

fn scope_level(kind: &str) -> u32 {
    match kind {
        "portfolio" | "programme" | "tranche" | "value_stream" => 2,
        "project" | "team" => 4,
        "work_package" => 5,
        // Department, capability, tenant and future line/operating scopes.
        _ => 3,
    }
}

fn summary(staff: &Staffing, kind: &str, id: &str) -> String {
    if !staff.positions_available {
        return "Staffing unavailable".into();
    }
    let seats = staff.for_scope(kind, id);
    let vacant = seats.iter().filter(|p| p.vacant).count();
    format!("{} direct positions · {vacant} vacant", seats.len())
}

pub fn rooms(stations: Vec<StationRecord>, tree: &PortfolioTree, staff: &Staffing) -> Vec<Room> {
    let mut groups = Vec::with_capacity(stations.len());
    for record in stations {
        let Some((kind, id)) = record.id.split_once(':') else {
            continue;
        };
        let mut room = record.to_room();
        let mut group = record.id.clone();
        match record.kind {
            RecordKind::Position => {
                let Some(p) = staff.position(id) else {
                    continue;
                };
                // Seated in an authored room: a second desk would show the same person twice.
                if !p.station.starts_with("position:") {
                    continue;
                }
                room.level = scope_level(&p.scope_kind);
                group = format!("{}:{}", p.scope_kind, p.scope_id);
                room.role = p.title.clone();
                room.agent = p.occupant.clone();
                let scope = p.scope_name.as_str();
                let parts = [
                    p.chain.as_str(),
                    p.scope_kind.as_str(),
                    scope,
                    p.role.as_str(),
                ];
                room.task = parts
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · ");
            }
            RecordKind::WorkPackage => {}
            _ => {
                room.agent = summary(staff, kind, id);
                let parent = match record.kind {
                    RecordKind::Project => tree.project(id).map(|p| tree.membership(p)),
                    RecordKind::Programme => tree.programme(id).map(|p| tree.portfolio_name(p)),
                    _ => None,
                };
                if let Some(parent) = parent {
                    room.task = format!("{parent} · {}", room.task)
                }
            }
        }
        groups.push((group, record.kind == RecordKind::Position, room));
    }
    groups.sort_by(|a, b| (a.2.level, &a.0, a.1, &a.2.id).cmp(&(b.2.level, &b.0, b.1, &b.2.id)));
    groups.into_iter().map(|(_, _, room)| room).collect()
}

/// Whether `id` is among the desks drawn on its storey: the first [`DYNAMIC_SLOTS`] tenant
/// stations in the level's order. A station past them is laid out as overflow and invisible.
pub fn drawn(rooms: &[Room], level: u32, id: &str) -> bool {
    rooms
        .iter()
        .filter(|room| room.level == level)
        .take(DYNAMIC_SLOTS.len())
        .any(|room| room.id == id)
}

/// Bring the selected page of a storey to the front of the renderer's
/// fixed slot budget. Keep every other desk reachable by stable ID.
pub fn show_page(rooms: &mut [Room], id: &str) -> Option<u32> {
    let target = rooms.iter().position(|r| r.id == id)?;
    let level = rooms[target].level;
    let start = rooms.partition_point(|r| r.level < level);
    let end = rooms.partition_point(|r| r.level <= level);
    let capacity = DYNAMIC_SLOTS.len();
    let page = (target - start) / capacity;
    if page > 0 {
        rooms[start..end].rotate_left(page * capacity);
    }
    // Slot 1 faces a cross aisle. Densely packed rows farther back can
    // have another desk directly behind the swivel chair.
    if end - start > 1 {
        let local = (target - start) % capacity;
        rooms.swap(start + local, start + 1);
    }
    Some(level)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        layout::map_floor,
        population::{RecordReads, reconcile},
    };
    use serde_json::json;
    #[test]
    fn focused_line_position_has_a_walkable_aisle_on_a_full_floor() {
        use crate::building::{colleague_body, plan_floor, register_station};
        use crate::model::{
            building::Building,
            collision::{Aabb2, CollisionMap},
            layout::{
                COLUMN_SOLID, COLUMN_XS, COLUMN_Z, CORD_POSITION, CORD_SOLID, PLANTER_SOLID,
                PLANTERS, SPAWN_POINT,
            },
            lift::Lifts,
            locomotion::{GroundMotion, GroundStep},
            navigation::{ClickWalk, NavigationStep},
            seating::{Chair, PlayerSeat, SeatDestination},
        };
        use bevy_math::{Vec2, Vec3, Vec3Swizzles};
        let mut building = Building::load();
        let mut desks: Vec<_> = (0..42)
            .map(|i| {
                let mut r = StationRecord {
                    id: format!("position:{i}"),
                    kind: RecordKind::Position,
                    label: format!("Operator {i}"),
                    role: "Operations".into(),
                    task: String::new(),
                    link: String::new(),
                }
                .to_room();
                r.level = 3;
                r
            })
            .collect();
        let id = "position:41";
        show_page(&mut desks, id);
        building.rooms.extend(desks);
        let stations = plan_floor(&building, 3).unwrap().stations;
        let mut map = CollisionMap::default();
        for x in COLUMN_XS {
            map.add(Aabb2::from_centre(x, COLUMN_Z, COLUMN_SOLID, COLUMN_SOLID));
        }
        for (x, z) in PLANTERS {
            map.add(Aabb2::from_centre(x, z, PLANTER_SOLID, PLANTER_SOLID));
        }
        map.add(Aabb2::from_centre(
            CORD_POSITION.0,
            CORD_POSITION.1,
            CORD_SOLID,
            CORD_SOLID,
        ));
        for station in &stations {
            register_station(&mut map, station);
        }
        let bodies = stations.iter().map(colleague_body).collect::<Vec<_>>();
        let desk = stations.iter().find(|r| r.room == id).unwrap();
        let destination = SeatDestination {
            room: id.into(),
            floor: 3,
            station: Vec2::new(desk.x, desk.z),
            chair: Chair::Desk,
        };
        let mut walk = ClickWalk::default();
        walk.guide_to_seat(destination.clone(), "Operator 41", "T1");
        let (x, z) = SPAWN_POINT;
        let mut position = Vec3::new(x, 0., z);
        let mut motion = GroundMotion::default();
        let mut lifts = Lifts::default();
        let mut stairs = None;
        let dt = 1. / 60.;
        for _ in 0..360 {
            let intent = walk.follow(
                NavigationStep {
                    floor: 3,
                    position: position.xz(),
                    colliders: &map,
                    characters: &bodies,
                    speed: motion.speed,
                    dt,
                },
                &mut lifts,
                None,
            );
            motion.step(
                &mut position,
                &mut stairs,
                GroundStep {
                    floor: 3,
                    colliders: &map,
                    characters: &bodies,
                    stairs: &building.stairs,
                    intent,
                    running: false,
                    lift_doors: lifts.main.doors,
                    kata_doors: lifts.kata.doors,
                    dt,
                },
            );
            assert!(stairs.is_none());
            if let Some(arrived) = walk.take_seat_arrival() {
                assert_eq!(arrived.room, id);
                assert!(PlayerSeat::default().claim_at_station(
                    position.xz(),
                    destination.chair.position(destination.station),
                    destination.station,
                    "Operations".into(),
                    &map
                ));
                return;
            }
        }
        panic!("guided route stopped at {position:?}");
    }
    #[test]
    fn large_portfolio_can_surface_every_desk_without_moving_another_floor() {
        let projects=json!((0..113).map(|i|json!({"id":format!("x{i}"),"name":format!("Project {i}"),"programme_id":null})).collect::<Vec<_>>());
        let programmes = json!([{"id":"g","name":"Empty programme"}]);
        let tree = PortfolioTree::from_reads(None, Some(&programmes), Some(&projects));
        let reads = RecordReads {
            projects: Some(projects),
            programmes: Some(programmes),
            ..Default::default()
        };
        let mut desks = rooms(reconcile(&reads), &tree, &Staffing::default());
        let original = desks.clone();
        for r in &original[1..] {
            assert_eq!(show_page(&mut desks, &r.id), Some(4));
            let floor = map_floor(&desks.iter().filter(|r| r.level == 4).collect::<Vec<_>>());
            assert!(floor.points.iter().any(|point| point.room == r.id));
            assert_eq!(floor.points.len(), DYNAMIC_SLOTS.len());
            assert_eq!(desks[0], original[0]);
            assert!(r.task.starts_with("Standalone"));
            assert_eq!(r.agent, "Staffing unavailable");
        }
        assert_eq!(show_page(&mut desks, "project:deleted"), None);
    }
    #[test]
    fn a_station_past_the_slots_is_not_drawn_until_its_page_is_paged_in() {
        let mut desks: Vec<_> = (0..42)
            .map(|i| {
                let mut room = StationRecord {
                    id: format!("project:{i}"),
                    kind: RecordKind::Project,
                    label: format!("Project {i}"),
                    role: String::new(),
                    task: "Standalone".into(),
                    link: String::new(),
                }
                .to_room();
                room.level = 4;
                room
            })
            .collect();
        let visible = desks[DYNAMIC_SLOTS.len() - 1].id.clone();
        let behind = desks[DYNAMIC_SLOTS.len()].id.clone();
        let last = desks.last().unwrap().id.clone();
        assert!(drawn(&desks, 4, &visible));
        assert!(!drawn(&desks, 4, &behind));
        assert!(!drawn(&desks, 4, &last));
        assert!(!drawn(&desks, 3, &visible), "the slot budget is per storey");
        // A deep-linked desk sitting past the drawn slots is paged to the front by `show_page`,
        // so the sheet can open on a desk the floor actually lays out.
        assert_eq!(show_page(&mut desks, &last), Some(4));
        assert!(drawn(&desks, 4, &last));
        let floor = map_floor(&desks.iter().filter(|r| r.level == 4).collect::<Vec<_>>());
        assert!(floor.points.iter().any(|point| point.room == last));
        assert!(!floor.overflow.contains(&last));
    }

    #[test]
    fn line_and_future_operating_scopes_do_not_disappear() {
        for kind in ["department", "capability", "tenant", "operations", "future"] {
            assert_eq!(scope_level(kind), 3);
        }
        assert_eq!(scope_level("project"), RecordKind::Project.floor());
        assert_eq!(scope_level("programme"), RecordKind::Programme.floor());
    }
}
