//! Directory chairs use normal guided travel until the player reaches the
//! aisle. Only the active physical station can hand off to the sitting pose.
use super::{
    ActiveFloor, Avatar, BuildingData, FloorRoot, PendingFloor, Selection, travel::Travel,
};
use crate::building::scene::{SEAT_RANGE, SeatOffer, StationMarker};
use crate::model::{
    collision::CollisionMap,
    navigation::ClickWalk,
    seating::{Chair, PlayerSeat},
};
use bevy::prelude::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn arrive(
    mut walk: ResMut<ClickWalk>,
    mut seat: ResMut<PlayerSeat>,
    mut offer: ResMut<SeatOffer>,
    active: Res<ActiveFloor>,
    building: Res<BuildingData>,
    pending: Res<PendingFloor>,
    selection: Res<Selection>,
    travel: Res<Travel>,
    map: Res<CollisionMap>,
    avatar: Query<&Transform, With<Avatar>>,
    stations: Query<(&StationMarker, &ChildOf)>,
    roots: Query<&FloorRoot>,
) {
    let Some(destination) = walk.pending_seat_arrival().cloned() else {
        return;
    };
    // A floor change, an open sheet or a lift in motion is transient: keep the arrival for
    // the frame the way is clear instead of dropping a completed walk.
    if pending.0.is_some()
        || selection.room.is_some()
        || travel.stairs.is_some()
        || travel.lifts.locks_movement()
    {
        return;
    }
    if active.level != destination.floor || !seat.walks() {
        // The walk this arrival belonged to is over (another floor, or the player stood):
        // drop it instead of keeping a stale seat pending for ever.
        walk.cancel();
        return;
    }
    let Some((station, _)) = stations.iter().find(|(station, parent)| {
        station.room == destination.room
            && roots
                .get(parent.parent())
                .is_ok_and(|root| root.level == active.level)
            && Vec2::new(station.x, station.z) == destination.station
            && Chair::choices(station.kind).contains(&destination.chair)
    }) else {
        walk.fail_route();
        return;
    };
    let Some(room) = building.0.rooms.iter().find(|room| {
        room.level == active.level
            && room.id == station.room
            && room.kind == station.kind
            && !room.role.trim().is_empty()
    }) else {
        walk.fail_route();
        return;
    };
    let Ok(transform) = avatar.single() else {
        return;
    };
    let home = transform.translation.xz();
    let chair = destination.chair.position(destination.station);
    if home.distance(chair) > SEAT_RANGE
        || !seat.claim_at_station(home, chair, destination.station, room.role.clone(), &map)
    {
        walk.fail_route();
        return;
    }
    // The seat is claimed: the arrival has been answered and is no longer pending.
    walk.take_seat_arrival();
    // The E action and seated panel both use the same frozen offer.
    *offer = SeatOffer {
        home,
        seat: chair,
        room: room.id.clone(),
        role: room.role.clone(),
    };
}
