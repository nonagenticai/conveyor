//! Interaction: the room the avatar occupies, the prompt, the highlight, the andon pull and the
//! role switch. A pick resolves only against the active floor (ECS §13); nothing here writes the
//! mirror.

use bevy_ecs::prelude::*;

use crate::command::{ActionCall, Problem};
use crate::component::{
    AssumedRole, Avatar, FloorId, Highlight, InRoom, Interactable, OnFloor, Position, Room, Wall,
};
use crate::entity::{InteractableId, RoleKey};
use crate::message::{AndonRequested, Input, InputIn, PromptChanged, RoleAssumed};
use crate::resource::{
    ActionManifest, CallSeq, LastProblem, PromptState, RoleCatalog, SessionState,
};

/// The room the avatar occupies and the wall it is close enough to enter. Both are filtered to
/// the avatar's active floor so a floor change never reads the previous floor's scene.
#[allow(clippy::type_complexity)]
pub fn resolve_proximity(
    mut avatar: Query<(&Position, &mut InRoom, &OnFloor), With<Avatar>>,
    walls: Query<(&Position, &Wall, &Interactable, &FloorId)>,
    rooms: Query<(&Position, &Room, &FloorId)>,
    mut prompt: ResMut<PromptState>,
    mut changed: MessageWriter<PromptChanged>,
) {
    let Ok((position, mut in_room, on_floor)) = avatar.single_mut() else {
        return;
    };
    let floor = on_floor.0;

    in_room.0 = rooms
        .iter()
        .filter(|(_, _, room_floor)| room_floor.0 == floor)
        .find(|(room_position, room, _)| {
            (position.0.x - room_position.0.x).abs() <= room.size.x / 2.0
                && (position.0.z - room_position.0.z).abs() <= room.size.z / 2.0
        })
        .map(|(_, room, _)| room.key);

    let mut best: Option<(f32, InteractableId, String)> = None;
    for (wall_position, wall, interactable, wall_floor) in &walls {
        if wall_floor.0 != floor {
            continue;
        }
        let distance = (wall_position.0 - position.0).length();
        if distance > 1.2 {
            continue;
        }
        if best
            .as_ref()
            .map(|(closest, _, _)| distance < *closest)
            .unwrap_or(true)
        {
            best = Some((
                distance,
                interactable.target.clone(),
                format!("Enter {}", wall.label),
            ));
        }
    }

    let target = best.as_ref().map(|(_, target, _)| target.clone());
    let text = best
        .as_ref()
        .map(|(_, _, text)| text.clone())
        .unwrap_or_default();
    if prompt.target != target || prompt.text != text {
        prompt.target = target;
        prompt.text = text;
        changed.write(PromptChanged {
            target: prompt.target.clone(),
            text: prompt.text.clone(),
        });
    }
}

/// A selection resolves only when its subject exists on the active floor; a record resolves from
/// the mirror's index. A cross-floor scene node resolves to nothing (ECS §13).
#[allow(clippy::type_complexity)]
pub fn resolve_pick(
    mut reader: MessageReader<InputIn>,
    mut session: ResMut<SessionState>,
    avatar: Query<&OnFloor, With<Avatar>>,
    interactables: Query<(&Interactable, &FloorId)>,
    records: Query<&crate::entity::RecordRef>,
    mut highlights: Query<(&Interactable, &mut Highlight)>,
) {
    let active = avatar.single().map(|floor| floor.0).unwrap_or_default();
    for InputIn(input) in reader.read() {
        match input {
            Input::Select(target) => {
                let resolved = match target {
                    InteractableId::Record(key) => records.iter().any(|record| &record.0 == key),
                    InteractableId::Wall(_) | InteractableId::Room(_) => {
                        interactables.iter().any(|(interactable, floor)| {
                            &interactable.target == target && floor.0 == active
                        })
                    }
                };
                session.selection = if resolved { Some(target.clone()) } else { None };
            }
            Input::ClearSelection => session.selection = None,
            _ => {}
        }
    }
    for (interactable, mut highlight) in &mut highlights {
        highlight.on = session.selection.as_ref() == Some(&interactable.target);
    }
}

/// An andon pull or release is an ordinary call: the request leaves as a call and the mirrored
/// cord changes only when a receipt or the tenant topic says so (ECS §8).
pub fn resolve_andon(
    mut reader: MessageReader<InputIn>,
    manifest: Res<ActionManifest>,
    mut sequence: ResMut<CallSeq>,
    mut last: ResMut<LastProblem>,
    mut requests: MessageWriter<AndonRequested>,
) {
    for InputIn(input) in reader.read() {
        let Input::Andon { engage, reason } = input else {
            continue;
        };
        let action = if *engage {
            "andon.engage"
        } else {
            "andon.release"
        };
        if manifest.get(action).is_none() {
            last.problem = Some(Problem::new(
                403,
                "not_offered",
                "Forbidden",
                format!("{action} is absent from the manifest; the control is not offered"),
            ));
            continue;
        }
        let id = sequence.take();
        let body = if *engage {
            serde_json::json!({ "reason": reason })
        } else {
            serde_json::json!({})
        };
        requests.write(AndonRequested {
            call: ActionCall {
                id,
                action: action.into(),
                input: body,
                idempotency_key: format!("walk-{}", id.0),
                if_match: None,
                approval_id: None,
            },
        });
    }
}

/// A role switch is session state and emits no call: a role is a view preset, never a privilege.
pub fn resolve_role_switch(
    mut reader: MessageReader<InputIn>,
    catalog: Res<RoleCatalog>,
    mut session: ResMut<SessionState>,
    mut avatar: Query<&mut AssumedRole, With<Avatar>>,
    mut assumed: MessageWriter<RoleAssumed>,
    mut last: ResMut<LastProblem>,
) {
    for InputIn(input) in reader.read() {
        let Input::AssumeRole { role } = input else {
            continue;
        };
        if catalog.get(role).is_none() {
            last.problem = Some(Problem::new(
                403,
                "not_offered",
                "Forbidden",
                format!("role {role} is not configured for this tenant"),
            ));
            continue;
        }
        session.role = Some(RoleKey(role.clone()));
        if let Ok(mut component) = avatar.single_mut() {
            component.0 = Some(RoleKey(role.clone()));
        }
        assumed.write(RoleAssumed {
            role: RoleKey(role.clone()),
        });
    }
}
