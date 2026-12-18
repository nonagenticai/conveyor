//! Own each finger from contact to release. Ordinary taps stay with Bevy picking.
use std::cell::Cell;
use std::collections::BTreeMap;

use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::window::WindowEvent;
use wasm_bindgen::prelude::*;

use crate::ui::render::{KeyboardCapture, Theme, focus::UiKey, style};
use crate::ui::tokens::Tokens;

thread_local! {
    static INTERRUPTED: Cell<bool> = const { Cell::new(false) };
}

/// The browser can suspend drawing without sending a final touch event.
#[wasm_bindgen]
pub fn cancel_touches() {
    INTERRUPTED.set(true);
}

#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum Pad {
    Walk(KeyCode),
    Use,
}

enum Contact {
    Button(Pad),
    Look {
        start: Vec2,
        last: Vec2,
        dragged: bool,
    },
    Other,
}

#[derive(Resource, Default)]
pub(super) struct Fingers {
    deferred: Vec<TouchInput>,
    contacts: BTreeMap<u64, Contact>,
    pub delta: Vec2,
    pub interact: bool,
}

impl Fingers {
    fn held(&self, pad: Pad) -> bool {
        self.contacts
            .values()
            .any(|c| matches!(c, Contact::Button(p) if *p == pad))
    }

    pub fn walking(&self, key: KeyCode) -> bool {
        self.held(Pad::Walk(key))
    }
}

// Picking resolves releases against the previous frame's hover map. When a
// complete tap arrives in one frame, give its press one picking pass first.
pub(super) fn finish_taps(
    mut fingers: ResMut<Fingers>,
    mut events: MessageWriter<TouchInput>,
    mut windows: MessageWriter<WindowEvent>,
) {
    for tap in fingers.deferred.drain(..) {
        events.write(tap);
        windows.write(WindowEvent::TouchInput(tap));
    }
}

// Before picking, turn the end of a camera drag into cancellation so a station
// underneath the finger cannot also receive a click.
pub(super) fn sample(
    mut events: MessageMutator<TouchInput>,
    mut window_events: MessageMutator<WindowEvent>,
    mut fingers: ResMut<Fingers>,
    capture: Res<KeyboardCapture>,
    selection: Res<super::Selection>,
    windows: Query<&Window>,
    buttons: Query<(&Pad, &ComputedNode, &UiGlobalTransform)>,
) {
    fingers.delta = Vec2::ZERO;
    fingers.interact = false;
    let interrupted = INTERRUPTED.replace(false);
    if interrupted {
        fingers.contacts.clear();
    } else if capture.blocked || selection.room.is_some() || buttons.is_empty() {
        fingers
            .contacts
            .retain(|_, contact| matches!(contact, Contact::Other));
    }
    let Ok(window) = windows.single() else { return };
    let hit = |point: Vec2| {
        buttons.iter().find_map(|(button, node, transform)| {
            let offset = point * window.scale_factor() - transform.affine().translation;
            (offset.abs().cmple(node.size() * 0.5).all()).then_some(*button)
        })
    };
    let mut started = Vec::new();
    // Winit publishes the same contacts in two streams. Picking reads the
    // window stream, while pointer cleanup reads the typed stream in Last.
    let mut typed = events.read();
    for message in window_events.read() {
        let WindowEvent::TouchInput(event) = message else {
            continue;
        };
        let Some(mirror) = typed.next() else { break };
        debug_assert_eq!(mirror.id, event.id);
        let point = event.position;
        let id = event.id;
        match event.phase {
            TouchPhase::Started => {
                started.push(id);
                if interrupted {
                    continue;
                }
                let contact = if capture.blocked || selection.room.is_some() || buttons.is_empty() {
                    Contact::Other
                } else if let Some(button) = hit(point) {
                    Contact::Button(button)
                } else if fingers
                    .contacts
                    .values()
                    .any(|c| matches!(c, Contact::Look { .. }))
                {
                    Contact::Other
                } else {
                    Contact::Look {
                        start: point,
                        last: point,
                        dragged: false,
                    }
                };
                fingers.contacts.insert(id, contact);
            }
            TouchPhase::Moved => {
                if let Some(Contact::Look {
                    start,
                    last,
                    dragged,
                }) = fingers.contacts.get_mut(&id)
                {
                    if !*dragged && point.distance(*start) > 8.0 {
                        // Consume the tap slop instead of jumping by eight pixels
                        // when a slow finger movement becomes a camera drag.
                        *last = *start + (point - *start).normalize() * 8.;
                        *dragged = true;
                    }
                    if *dragged {
                        let delta = point - *last;
                        *last = point;
                        fingers.delta += delta;
                    }
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                if event.phase == TouchPhase::Ended
                    && started.contains(&id)
                    && !matches!(fingers.contacts.get(&id), Some(Contact::Button(_)))
                {
                    fingers.deferred.push(*event);
                    event.phase = TouchPhase::Moved;
                    mirror.phase = event.phase;
                    continue;
                }
                let contact = fingers.contacts.remove(&id);
                if event.phase == TouchPhase::Canceled {
                    continue;
                }
                match contact {
                    Some(Contact::Button(button)) => {
                        fingers.interact |= button == Pad::Use && hit(point) == Some(button);
                        event.phase = TouchPhase::Canceled;
                    }
                    Some(Contact::Look { dragged, start, .. })
                        if dragged || point.distance(start) > 8.0 =>
                    {
                        event.phase = TouchPhase::Canceled
                    }
                    None => event.phase = TouchPhase::Canceled,
                    _ => {}
                }
                mirror.phase = event.phase;
            }
        }
    }
}

pub(super) fn paint(
    fingers: Res<Fingers>,
    theme: Res<Theme>,
    mut buttons: Query<(&Pad, &mut BackgroundColor)>,
) {
    for (pad, mut background) in &mut buttons {
        let tokens = &theme.tokens;
        let color = if fingers.held(*pad) {
            tokens.button_primary
        } else {
            tokens.wood_dark
        };
        background.set_if_neq(BackgroundColor(style::color(color)));
    }
}

pub(crate) fn spawn(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    use KeyCode::*;
    for (name, pad, col, row, angle) in [
        ("up", Pad::Walk(KeyW), 1., 1., -90_f32),
        ("left", Pad::Walk(KeyA), 2., 0., 180.),
        ("down", Pad::Walk(KeyS), 1., 0., 90.),
        ("right", Pad::Walk(KeyD), 0., 0., 0.),
        ("use", Pad::Use, 0., 1., 0.),
    ] {
        let use_key = pad == Pad::Use;
        let key = commands
            .spawn((
                pad,
                UiKey::new(format!("hud.touch.{name}")),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(16. + col * 51.),
                    bottom: Val::Px(63. + row * 51.),
                    width: Val::Px(46.),
                    height: Val::Px(46.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.)),
                    ..default()
                },
                BorderColor::all(style::color(if use_key {
                    tokens.accent
                } else {
                    tokens.panel_border
                })),
                BackgroundColor(style::color(tokens.wood_dark)),
            ))
            .id();
        commands.entity(parent).add_child(key);
        commands.entity(key).with_children(|button| {
            button.spawn((
                Pickable::IGNORE,
                Text::new(if use_key { "Use" } else { ">" }),
                TextFont::from_font_size(if use_key { 16. } else { 24. }),
                TextColor(style::color(if use_key {
                    tokens.accent
                } else {
                    tokens.ink
                })),
                UiTransform::from_rotation(Rot2::degrees(angle)),
            ));
        });
    }
}
