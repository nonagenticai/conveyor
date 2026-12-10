//! The native decisions the floor's render layer consumes (#2147 G1970.P4.1): which station
//! the selection highlight marks, and what a hovered target's tooltip names.
//!
//! The render half — the gold tile under the floor root, the keyed `world.tooltip` line — is
//! wasm-only (`building::scene`); these are the pure decisions that layer applies unchanged,
//! so the native tests drive them without a renderer.

/// One station's place on one floor, as the highlight decision sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    /// The room the station belongs to.
    pub room: String,
    /// World x of the station's body.
    pub x: f32,
    /// World z of the station's body.
    pub z: f32,
}

/// The index of the spot the selection highlight marks, in the caller's slice: a spot in the
/// selected room, the most north-westerly one when a room carries several (smallest x, then
/// smallest z — the glass wall is south, so `-z` is north), so the marked station is the same
/// one whichever order the floor lists its spots in. `None` when nothing is selected or the
/// room has no spot on this floor. Pure — the native tests drive the decision without a
/// renderer.
pub fn highlighted_spot(selected: Option<&str>, spots: &[Spot]) -> Option<usize> {
    let room = selected?;
    spots
        .iter()
        .enumerate()
        .filter(|(_, spot)| spot.room == room)
        .min_by(|(left, a), (right, b)| {
            a.x.total_cmp(&b.x)
                .then(a.z.total_cmp(&b.z))
                .then(left.cmp(right))
        })
        .map(|(index, _)| index)
}

/// What the pointer is over, as the floor names it: a workstation device by its station's
/// label, a colleague by their own name.
#[derive(Clone, Debug, PartialEq)]
pub enum HoverTarget {
    /// A workstation device, named by its station's label.
    Device(String),
    /// A colleague, named by their own name.
    Colleague(String),
}

/// The name the tooltip shows for what the pointer is over: the hovered target's own name —
/// never its room, never its role — and empty when the pointer names nothing. Pure, so the
/// native tests drive the decision without a renderer (#2147 G1970.P4.1).
pub fn tooltip_text(target: Option<&HoverTarget>) -> String {
    match target {
        Some(HoverTarget::Device(name)) | Some(HoverTarget::Colleague(name)) => name.clone(),
        None => String::new(),
    }
}
