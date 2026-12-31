//! Own each finger from contact to release. Ordinary taps stay with Bevy picking.
use std::cell::Cell;
use std::collections::BTreeMap;

use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::window::WindowEvent;
use wasm_bindgen::prelude::*;

use crate::model::locomotion::{STICK_DEAD_ZONE, STICK_JOG_START};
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
    Stick,
    Lens,
    Use,
}

enum Contact {
    Stick(Vec2),
    Lens(Vec2),
    Use,
    IgnoredPad,
    Pinch(Vec2),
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
    pub pinch: f32,
    pub interact: bool,
}

impl Fingers {
    /// In clean view the second finger takes ownership of an existing
    /// free look. A third finger must never become a tap or a new drag.
    fn pair_lens(&mut self, point: Vec2) -> Option<Contact> {
        for contact in self.contacts.values_mut() {
            match contact {
                Contact::Pinch(_) => return Some(Contact::IgnoredPad),
                Contact::Look { last, .. } => {
                    *contact = Contact::Pinch(*last);
                    return Some(Contact::Pinch(point));
                }
                _ => {}
            }
        }
        None
    }

    pub fn lens(&self) -> bool {
        self.contacts
            .values()
            .any(|c| matches!(c, Contact::Lens(_)))
    }

    pub fn stick(&self) -> Vec2 {
        self.contacts
            .values()
            .find_map(|contact| match contact {
                Contact::Stick(offset) => Some(*offset),
                _ => None,
            })
            .unwrap_or_default()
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
    (selection, clean): (Res<super::Selection>, Res<super::CleanView>),
    windows: Query<&Window>,
    buttons: Query<(&Pad, &ComputedNode, &UiGlobalTransform)>,
) {
    fingers.delta = Vec2::ZERO;
    fingers.pinch = 0.;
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
    if clean.active {
        fingers
            .contacts
            .retain(|_, c| matches!(c, Contact::Look { .. } | Contact::Pinch(_) | Contact::Other));
    } else {
        fingers
            .contacts
            .retain(|_, c| !matches!(c, Contact::Pinch(_)));
    }
    let offset = |point: Vec2, pad: Pad| {
        if clean.active {
            return None;
        }
        buttons.iter().find_map(|(button, node, transform)| {
            (*button == pad && node.size().x > 0.).then(|| {
                (point * window.scale_factor() - transform.affine().translation)
                    / (node.size().x * 0.5)
            })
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
                } else if clean.active
                    && let Some(contact) = fingers.pair_lens(point)
                {
                    contact
                } else if offset(point, Pad::Use).is_some_and(|p| p.length() <= 1.) {
                    Contact::Use
                } else if offset(point, Pad::Lens).is_some_and(|p| p.length() <= 1.) {
                    if fingers.lens() {
                        Contact::IgnoredPad
                    } else {
                        Contact::Lens(point)
                    }
                } else if let Some(p) = offset(point, Pad::Stick).filter(|p| p.length() <= 1.) {
                    if fingers
                        .contacts
                        .values()
                        .any(|c| matches!(c, Contact::Stick(_)))
                    {
                        Contact::IgnoredPad
                    } else {
                        Contact::Stick(p)
                    }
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
                if matches!(fingers.contacts.get(&id), Some(Contact::Pinch(_))) {
                    let partner =
                        fingers
                            .contacts
                            .iter()
                            .find_map(|(&other, contact)| match contact {
                                Contact::Pinch(p) if other != id => Some(*p),
                                _ => None,
                            });
                    if let (Some(anchor), Some(Contact::Pinch(last))) =
                        (partner, fingers.contacts.get_mut(&id))
                    {
                        // Ignore tiny separations where a pixel would change zoom abruptly.
                        let ratio =
                            point.distance(anchor).max(40.) / last.distance(anchor).max(40.);
                        *last = point;
                        fingers.pinch += ratio.ln();
                    }
                } else if let Some(Contact::Stick(p)) = fingers.contacts.get_mut(&id) {
                    *p = offset(point, Pad::Stick).unwrap_or_default();
                } else if let Some(Contact::Lens(last)) = fingers.contacts.get_mut(&id) {
                    let delta = point - *last;
                    *last = point;
                    fingers.delta += delta;
                } else if let Some(Contact::Look {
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
                    && !matches!(
                        fingers.contacts.get(&id),
                        Some(
                            Contact::Pinch(_)
                                | Contact::Stick(_)
                                | Contact::Lens(_)
                                | Contact::Use
                                | Contact::IgnoredPad
                        )
                    )
                {
                    fingers.deferred.push(*event);
                    event.phase = TouchPhase::Moved;
                    mirror.phase = event.phase;
                    continue;
                }
                let contact = fingers.contacts.remove(&id);
                if matches!(contact, Some(Contact::Pinch(_))) {
                    // Neither release may restore the HUD or pick a room.
                    fingers
                        .contacts
                        .retain(|_, c| !matches!(c, Contact::Pinch(_)));
                    event.phase = TouchPhase::Canceled;
                    mirror.phase = event.phase;
                }
                if event.phase == TouchPhase::Canceled {
                    continue;
                }
                match contact {
                    Some(Contact::Stick(_) | Contact::Lens(_) | Contact::IgnoredPad) => {
                        event.phase = TouchPhase::Canceled
                    }
                    Some(Contact::Use) => {
                        fingers.interact |=
                            offset(point, Pad::Use).is_some_and(|p| p.length() <= 1.);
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

#[derive(Component)]
pub(super) struct Thumb;

pub(super) fn paint(
    fingers: Res<Fingers>,
    theme: Res<Theme>,
    mut thumb: Query<(&mut Node, &mut BackgroundColor), With<Thumb>>,
    mut buttons: Query<(&Pad, &mut BorderColor, &mut BackgroundColor), Without<Thumb>>,
) {
    let tokens = &theme.tokens;
    let stick = fingers.stick();
    let active = stick.length() > STICK_DEAD_ZONE;
    let accent = style::color(tokens.accent);
    for (mut node, mut fill) in &mut thumb {
        let centre = Vec2::splat(35.) + stick.clamp_length_max(1.) * 35.;
        if node.left != px(centre.x) || node.top != px(centre.y) {
            node.left = px(centre.x);
            node.top = px(centre.y);
        }
        fill.set_if_neq(BackgroundColor(if active {
            accent
        } else {
            accent.with_alpha(0.32)
        }));
    }
    for (pad, mut border, mut fill) in &mut buttons {
        if *pad != Pad::Stick {
            let held = if *pad == Pad::Lens {
                fingers.lens()
            } else {
                fingers.contacts.values().any(|c| matches!(c, Contact::Use))
            };
            fill.set_if_neq(BackgroundColor(style::color(if held {
                tokens.button_primary
            } else {
                tokens.wood_dark
            })));
        } else {
            border.set_if_neq(BorderColor::all(accent.with_alpha(
                if stick.length() > STICK_JOG_START {
                    1.
                } else {
                    0.45
                },
            )));
        }
    }
}

pub(crate) fn spawn(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    let accent = style::color(tokens.accent);
    let circle = BorderRadius::all(percent(50));
    for (name, pad, right, bottom, size) in [
        ("stick", Pad::Stick, 16., 64., 112.),
        ("lens", Pad::Lens, 59., 185., 48.),
        ("use", Pad::Use, 125., 136., 48.),
    ] {
        let key = commands
            .spawn((
                pad,
                UiKey::new(format!("hud.touch.{name}")),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(right),
                    bottom: px(bottom),
                    width: px(size),
                    height: px(size),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(2)),
                    border_radius: circle,
                    ..default()
                },
                BorderColor::all(accent),
                BackgroundColor(style::color(tokens.wood_dark).with_alpha(0.78)),
            ))
            .id();
        commands.entity(parent).add_child(key);
        commands.entity(key).with_children(|button| {
            if pad != Pad::Stick {
                button.spawn((
                    Pickable::IGNORE,
                    Text::new(if pad == Pad::Lens { "Lens" } else { "Use" }),
                    TextFont::from_font_size(16.),
                    TextColor(style::color(tokens.parchment)),
                ));
                return;
            }
            for i in 0..16 {
                let angle = i as f32 * std::f32::consts::TAU / 16.;
                let major = i % 4 == 0;
                let length = if major { 10. } else { 4. };
                button.spawn((
                    Pickable::IGNORE,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(53. + angle.sin() * 44.),
                        top: px(54. - angle.cos() * 44. - length * 0.5),
                        width: px(2),
                        height: px(length),
                        ..default()
                    },
                    UiTransform::from_rotation(Rot2::radians(angle)),
                    BackgroundColor(accent.with_alpha(if major { 1. } else { 0.5 })),
                ));
            }
            button.spawn((
                Thumb,
                Pickable::IGNORE,
                UiKey::new("hud.thumb"),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(35),
                    top: px(35),
                    width: px(38),
                    height: px(38),
                    border_radius: circle,
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BorderColor::all(accent),
                BackgroundColor(accent),
            ));
        });
    }
}
