//! Meeting navigation and tallies use only the room's existing responses.
use super::{
    Activate, ButtonKind, ButtonSpec, Detail, Load, Room, TextRole, Tokens, UiKey, button, runtime,
    style,
};
use crate::{destinations::screen::ScreenRoot, ui::tokens::Rgba};
use bevy::prelude::*;

pub(in crate::destinations) fn panel(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    tint: Rgba,
) -> Entity {
    let section = commands
        .spawn((
            Node {
                flex_shrink: 0.,
                border: UiRect::left(px(3.)),
                ..style::panel_node(t, t.space[1])
            },
            BorderColor::all(style::color(tint)),
            BackgroundColor(style::color(t.wood)),
        ))
        .id();
    commands.entity(parent).add_child(section);
    section
}

pub(in crate::destinations) fn row(commands: &mut Commands, parent: Entity, t: &Tokens) -> Entity {
    let row = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(t.space[0]),
            flex_shrink: 0.,
            ..style::row_node(t)
        })
        .id();
    commands.entity(parent).add_child(row);
    row
}

pub(in crate::destinations) fn meter(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    key: &str,
    label: String,
    parts: &[(usize, Rgba)],
) {
    let segment = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(t.space[0]),
            flex_basis: px(255.),
            min_width: px(0.),
            flex_grow: 1.,
            ..default()
        })
        .id();
    commands.entity(parent).add_child(segment);
    let line = style::spawn_line(commands, segment, t, TextRole::Subtitle, label);
    commands
        .entity(line)
        .insert((UiKey::new(key), TextColor(style::color(t.ink))));
    if parts.iter().all(|(count, _)| *count == 0) {
        return;
    }
    let track = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                width: percent(100.),
                height: px(7.),
                border_radius: BorderRadius::all(px(4.)),
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .id();
    commands.entity(segment).add_child(track);
    for &(count, tint) in parts {
        if count == 0 {
            continue;
        }
        let bar = commands
            .spawn((
                Pickable::IGNORE,
                Node {
                    height: percent(100.),
                    flex_basis: px(0.),
                    flex_grow: count as f32,
                    ..default()
                },
                BackgroundColor(style::color(tint)),
            ))
            .id();
        commands.entity(track).add_child(bar);
    }
}

/// Move within the existing destination. No screen rebuild or request means
/// a half-written message survives a trip back to the agenda.
pub(in crate::destinations) fn jump(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    key: String,
    label: &str,
    target: String,
) {
    let button = button::spawn_button(
        commands,
        parent,
        t,
        &ButtonSpec {
            key,
            label: label.to_owned(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(button).entry::<Node>().and_modify(|mut n| {
        n.min_height = px(44.);
        n.flex_grow = 1.;
    });
    commands.entity(button).observe(
        move |_: On<Activate>,
              mut screen: Query<
            (&mut ScrollPosition, &ComputedNode, &UiGlobalTransform),
            With<ScreenRoot>,
        >,
              anchors: Query<(&UiKey, &ComputedNode, &UiGlobalTransform)>| {
            let Ok((mut scroll, area, transform)) = screen.single_mut() else {
                return;
            };
            let Some((_, size, at)) = anchors.iter().find(|(key, _, _)| key.0 == target) else {
                return;
            };
            let top = transform.affine().translation.y - area.size().y * 0.5;
            let destination = at.affine().translation.y - size.size().y * 0.5;
            let scale = area.inverse_scale_factor();
            let maximum = (area.content_size().y - area.size().y).max(0.) * scale;
            // Leave room for the pinned destination controls.
            scroll.0.y = (scroll.0.y + (destination - top) * scale - 90.).clamp(0., maximum);
        },
    );
}

pub(super) fn summary(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    detail: &Detail,
    room: &Room,
) {
    let panel = panel(commands, parent, t, t.accent_secondary);
    let meters = row(commands, panel, t);
    let accepted = detail
        .attendance
        .iter()
        .filter(|s| s.response_state == "accepted")
        .count();
    let declined = detail
        .attendance
        .iter()
        .filter(|s| s.response_state == "declined")
        .count();
    let pending = detail
        .attendance
        .iter()
        .filter(|s| s.response_state == "pending")
        .count();
    let remaining = detail.attendance.len() - accepted - declined - pending;
    let mut responses =
        format!("Seats  /  {accepted} accepted · {declined} declined · {pending} pending");
    if remaining > 0 {
        responses.push_str(&format!(" · {remaining} other"));
    }
    meter(
        commands,
        meters,
        t,
        "dest.meeting.responses",
        responses,
        &[
            (accepted, t.success),
            (declined, t.danger),
            (pending, t.sunset),
            (remaining, t.muted),
        ],
    );
    let open = detail.open_items().count();
    let deferred = detail
        .agenda
        .iter()
        .filter(|item| item.outcome.as_deref() == Some("deferred"))
        .count();
    let closed = detail.agenda.len() - open - deferred;
    meter(
        commands,
        meters,
        t,
        "dest.meeting.progress",
        format!("Agenda  /  {closed} closed · {deferred} deferred · {open} open"),
        &[
            (closed, t.success),
            (deferred, t.sunset),
            (open, t.accent_secondary),
        ],
    );
    if runtime::granted("messages.list")
        && let Load::Ready(threads) = &room.threads
    {
        let open = threads
            .iter()
            .filter(|thread| thread.status == "open")
            .count();
        let other = threads.len() - open;
        meter(
            commands,
            meters,
            t,
            "dest.meeting.activity",
            format!("Discussion  /  {open} of {} threads open", threads.len()),
            &[(open, t.accent_secondary), (other, t.muted)],
        );
    }
    let jumps = row(commands, panel, t);
    if let Some(next) = detail.open_items().min_by_key(|item| item.sequence) {
        jump(
            commands,
            jumps,
            t,
            "dest.meeting.jump.open".into(),
            &format!("First open item  /  {}", next.sequence),
            format!("dest.meeting.agenda.item.{}", next.id),
        );
    }
    for (name, title, target) in [
        ("attendance", "Attendance", "dest.meeting.attendance"),
        ("agenda", "Agenda", "dest.meeting.agenda.section"),
        ("discussion", "Discussion", "dest.meeting.discussion"),
        ("council", "Council", "council.heading"),
    ] {
        if name == "discussion" && !runtime::granted("messages.list") {
            continue;
        }
        jump(
            commands,
            jumps,
            t,
            format!("dest.meeting.jump.{name}"),
            title,
            target.into(),
        );
    }
}

/// Only materialize the visible page. The source stays in memory so paging
/// never reloads a screen or discards other panels' edits.
#[derive(Component)]
struct Records {
    key: String,
    lines: Vec<String>,
    page: usize,
    range: Entity,
}

impl Records {
    const SIZE: usize = 20;

    fn start(&self) -> usize {
        self.page * Self::SIZE
    }

    fn range_text(&self) -> String {
        let n = self.lines.len();
        if n <= Self::SIZE {
            return format!("{n} loaded");
        }
        format!(
            "{}-{} of {n} loaded",
            self.start() + 1,
            (self.start() + Self::SIZE).min(n)
        )
    }

    fn draw(&self, commands: &mut Commands, parent: Entity, t: &Tokens) {
        for (index, text) in self
            .lines
            .iter()
            .enumerate()
            .skip(self.start())
            .take(Self::SIZE)
        {
            let item = style::spawn_line(commands, parent, t, TextRole::Body, text.clone());
            let fill = if index.is_multiple_of(2) {
                t.field
            } else {
                t.button
            };
            commands.entity(item).insert((
                UiKey::new(format!("{}.{index}", self.key)),
                BackgroundColor(style::color(fill)),
                TextLayout {
                    linebreak: LineBreak::WordOrCharacter,
                    ..default()
                },
                Node {
                    width: percent(100.),
                    padding: UiRect::all(px(7.)),
                    border_radius: BorderRadius::all(px(5.)),
                    flex_shrink: 0.,
                    ..default()
                },
            ));
        }
    }
}

pub(in crate::destinations) fn records(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    key: &str,
    lines: Vec<String>,
) {
    let count = lines.len();
    let range = style::spawn_line(commands, parent, t, TextRole::Hint, "");
    let records = Records {
        key: key.to_owned(),
        lines,
        page: 0,
        range,
    };
    commands.entity(range).insert((
        UiKey::new(format!("{key}.range")),
        Text::new(records.range_text()),
        TextColor(style::color(t.muted)),
    ));
    let controls = (count > Records::SIZE).then(|| row(commands, parent, t));
    let body = commands
        .spawn(Node {
            width: percent(100.),
            flex_direction: FlexDirection::Column,
            row_gap: px(3.),
            flex_shrink: 0.,
            ..default()
        })
        .id();
    commands.entity(parent).add_child(body);
    records.draw(commands, body, t);
    let Some(controls) = controls else { return };
    commands.entity(body).insert(records);
    for (name, title, next) in [("prev", "Previous", false), ("next", "Next", true)] {
        let button = button::spawn_button(
            commands,
            controls,
            t,
            &ButtonSpec {
                key: format!("{key}.{name}"),
                label: title.into(),
                kind: ButtonKind::Default,
            },
        );
        commands.entity(button).entry::<Node>().and_modify(|mut n| {
            n.min_height = px(44.);
            n.flex_grow = 1.;
        });
        commands.entity(button).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  theme: Res<crate::ui::render::Theme>,
                  mut pages: Query<&mut Records>,
                  mut labels: Query<&mut Text>| {
                let Ok(mut records) = pages.get_mut(body) else {
                    return;
                };
                let total = records.lines.len().div_ceil(Records::SIZE);
                // Clamp at both ends: Previous on the first page never wraps to the last.
                records.page = if next {
                    (records.page + 1).min(total.saturating_sub(1))
                } else {
                    records.page.saturating_sub(1)
                };
                if let Ok(mut text) = labels.get_mut(records.range) {
                    text.0 = records.range_text();
                }
                commands.entity(body).despawn_children();
                records.draw(&mut commands, body, &theme.tokens);
            },
        );
    }
}
