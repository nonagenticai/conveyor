//! The route grammar for deep links and history (F-UI6).
//!
//! The game's address is the fragment — a static host needs no rewrite rule, and the fragment
//! never reaches the server: `#/floor/3` is the operations floor, `#/floor/3/room/S3-D01` is
//! that floor with the room's sheet open. `""` is the entry state (the world's start floor).
//!
//! Parsing is total: an unknown segment, a non-numeric level or a segment out of order is
//! ignored rather than refused, so a hand-typed or stale link lands on the nearest valid state.

use crate::destinations::screens;

/// The world state a link names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Route {
    /// The floor level (this crate's top-down index), if the link names one.
    pub level: Option<u32>,
    /// The room whose sheet is open, if the link names one (always with a level).
    pub room: Option<String>,
    /// The wall scope carried across the operating walls (`project:<id>`, `programme:<id>`,
    /// `meeting:<id>`, `work-package:<project_id>:<card_id>`), if the link names one. The
    /// vocabulary is [`crate::model::walls`]'s; the grammar only bounds the alphabet here.
    pub scope: Option<String>,
    /// The destination screen open over the world (P6), as its census path (`/portfolio`) or a
    /// detail instance (`/runs/<id>`). It names the screen; the world stays where it is.
    pub dest: Option<String>,
}

impl Route {
    /// Parses a fragment (`#/floor/3/room/S3-D01`); a leading `#` is optional.
    pub fn parse(hash: &str) -> Self {
        let path = hash.strip_prefix('#').unwrap_or(hash);
        let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        let mut route = Route::default();
        let mut index = 0;
        while index < segments.len() {
            match segments[index] {
                "floor" => {
                    if let Some(level) = segments.get(index + 1).and_then(|s| s.parse().ok()) {
                        route.level = Some(level);
                        index += 2;
                        continue;
                    }
                    index += 1;
                }
                "room" => {
                    // A room without a floor is not a state the world has.
                    if route.level.is_some()
                        && let Some(room) = segments.get(index + 1)
                        && safe_room(room)
                    {
                        route.room = Some((*room).to_string());
                        index += 2;
                        continue;
                    }
                    index += 1;
                }
                "scope" => {
                    // The carried wall scope: a kind and one or two record ids joined by `:`.
                    if let Some(scope) = segments.get(index + 1)
                        && safe_scope(scope)
                    {
                        route.scope = Some((*scope).to_string());
                        index += 2;
                        continue;
                    }
                    index += 1;
                }
                "dest" => {
                    // The destination path is everything after `dest`, re-joined with its
                    // leading slash (`dest/design/models` → `/design/models`). Each segment is
                    // a path or record id (a UUID is 36 characters), so its own alphabet and
                    // length apply; a hand-typed link can never carry markup into the screen.
                    let tail = &segments[index + 1..];
                    if !tail.is_empty() && tail.iter().all(|segment| safe_dest_segment(segment)) {
                        route.dest = Some(format!("/{}", tail.join("/")));
                    } else if tail.is_empty() && path.ends_with('/') {
                        // The entrance is the root destination: `#/floor/5/dest/` names `/`,
                        // whose path has no non-empty segment to carry.
                        route.dest = Some("/".to_string());
                    }
                    index = segments.len();
                }
                _ => index += 1,
            }
        }
        route
    }

    /// The fragment this route names (`""` for the entry state).
    pub fn hash(&self) -> String {
        let mut hash = match self.level {
            Some(level) => format!("#/floor/{level}"),
            None => String::new(),
        };
        if let Some(room) = self.room.as_deref() {
            hash.push_str(&format!("/room/{room}"));
        }
        if let Some(scope) = self.scope.as_deref() {
            hash.push_str(&format!("/scope/{scope}"));
        }
        if let Some(dest) = self.dest.as_deref() {
            hash.push_str(&format!("/dest{dest}"));
        }
        hash
    }

    /// The same place without the workspace's own records: a station, scope or detail screen
    /// named by a record id means nothing in another workspace.
    pub fn without_records(self) -> Self {
        let screens = screens::load();
        Route {
            level: self.level,
            room: self.room.filter(|room| !room.contains(':')),
            scope: None,
            dest: self.dest.filter(|dest| {
                screens::match_path(&screens, dest)
                    .is_none_or(|(_, params)| !params.keys().any(|name| name.ends_with("id")))
            }),
        }
    }
}

/// A room id is either an authored building label (`S3-D01`, at most 32 characters) or a
/// reconciled tenant station id (`<kind>:<record_id>`, e.g. `project:<uuid>` or
/// `work-package:<card_id>` for a station sheet restored on reload; see
/// `model::population::safe_record_id`). The alphabet is the label's plus the station kinds'
/// separator `:`, bounded at 80 bytes — the longest station id is a 12-byte kind plus `:` plus
/// a 64-byte record id — so a hand-typed link can never inject markup into a fragment the
/// panel renders.
const MAX_ROOM_ID: usize = 80;

/// A room id safe to carry in the fragment: non-empty, at most [`MAX_ROOM_ID`] bytes, ASCII
/// alphanumeric plus `-`, `_` and the dynamic station separator `:`.
fn safe_room(room: &str) -> bool {
    !room.is_empty()
        && room.len() <= MAX_ROOM_ID
        && room
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b':')
}

/// A destination path segment: a census path word or a record id. A UUID is 36 characters and
/// failed the room label's 32-character cap (measured: `/runs/<uuid>` deep links were dropped
/// at boot), so the destination alphabet gets its own, larger bound.
fn safe_dest_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment.len() <= 64
        && segment
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A carried scope segment: `kind:id` or `kind:project_id:card_id`. Only the alphabet and
/// length are checked here — the kind vocabulary is [`crate::model::walls`]'s.
fn safe_scope(scope: &str) -> bool {
    !scope.is_empty()
        && scope.len() <= 128
        && scope
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b':')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_floor_and_room_links() {
        assert_eq!(
            Route::parse("#/floor/3/room/S3-D01"),
            Route {
                level: Some(3),
                room: Some("S3-D01".to_string()),
                scope: None,
                dest: None
            }
        );
        assert_eq!(
            Route::parse("/floor/0"),
            Route {
                level: Some(0),
                room: None,
                scope: None,
                dest: None
            }
        );
        assert_eq!(Route::parse(""), Route::default());
        assert_eq!(Route::parse("#"), Route::default());
        assert_eq!(Route::parse("#/"), Route::default());
    }

    #[test]
    fn a_room_never_stands_alone_and_an_unknown_segment_is_skipped() {
        assert_eq!(Route::parse("#/room/S3-D01"), Route::default());
        assert_eq!(
            Route::parse("#/foo/bar/floor/2"),
            Route {
                level: Some(2),
                room: None,
                scope: None,
                dest: None
            }
        );
        // A non-numeric level is not a floor.
        assert_eq!(Route::parse("#/floor/three"), Route::default());
    }

    #[test]
    fn a_room_id_outside_the_building_label_alphabet_is_refused() {
        assert_eq!(Route::parse("#/floor/2/room/%3Cscript%3E").room, None);
        assert_eq!(Route::parse("#/floor/2/room/").room, None);
    }

    #[test]
    fn a_dynamic_station_room_id_round_trips_and_refuses_unsafe_ids() {
        let project = "project:11111111-1111-4111-8111-111111111111";
        for room in [
            project,
            "programme:22222222-2222-4222-8222-222222222222",
            "portfolio:33333333-3333-4333-8333-333333333333",
            "position:44444444-4444-4444-8444-444444444444",
            "work-package:card-1111-4111-8111-111111111111",
        ] {
            let route = Route {
                level: Some(4),
                room: Some(room.to_string()),
                scope: None,
                dest: None,
            };
            let hash = route.hash();
            assert_eq!(hash, format!("#/floor/4/room/{room}"));
            assert_eq!(Route::parse(&hash), route, "the room id round-trips");
        }
        // A dynamic room beside its canonical destination still round-trips.
        let route = Route {
            level: Some(4),
            room: Some(project.to_string()),
            scope: None,
            dest: Some("/projects/11111111-1111-4111-8111-111111111111".to_string()),
        };
        assert_eq!(Route::parse(&route.hash()), route);
        // `safe_room` accepts authored labels, a bare kind word and dynamic ids; it refuses
        // separators, spaces, dots, percent escapes, non-ASCII, markup and over-long ids.
        assert!(safe_room("S3-D01"));
        assert!(safe_room("project"));
        assert!(safe_room(project));
        let longest = format!("work-package:{}", "x".repeat(64));
        assert!(
            safe_room(&longest),
            "the longest supported station id (kind + 64-byte record id) fits the bound"
        );
        let too_long = format!("project:{}", "x".repeat(73));
        for bad in [
            "",
            "project:a/b",
            "project a",
            "project.a",
            "project%2F",
            "project:../escape",
            "project:<script>",
            "projéct",
            too_long.as_str(),
        ] {
            assert!(!safe_room(bad), "safe_room refuses {bad:?}");
        }
        // The fragment parser applies the same alphabet to the room segment: the unsafe
        // shapes that reach it are refused. `project` alone is a valid room id, and the slash
        // in `project:a/b` ends the room segment as `project:a` (the parser splits on `/`).
        for fragment in [
            "#/floor/2/room/".to_string(),
            "#/floor/4/room/project.a".to_string(),
            "#/floor/4/room/project a".to_string(),
            "#/floor/4/room/project%2F".to_string(),
            "#/floor/4/room/project:../escape".to_string(),
            "#/floor/4/room/project:<script>".to_string(),
            "#/floor/4/room/projéct".to_string(),
            format!("#/floor/4/room/{too_long}"),
        ] {
            assert_eq!(
                Route::parse(&fragment).room,
                None,
                "fragment {fragment:?} refuses its room segment"
            );
        }
        assert_eq!(
            Route::parse("#/floor/4/room/project").room.as_deref(),
            Some("project")
        );
        assert_eq!(
            Route::parse("#/floor/4/room/project:a/b").room.as_deref(),
            Some("project:a"),
            "the fragment splits on `/`, so the safe prefix is the room segment"
        );
    }

    #[test]
    fn the_hash_round_trips() {
        for hash in [
            "#/floor/0",
            "#/floor/3/room/S3-D01",
            "#/floor/8/room/S2-R04",
        ] {
            assert_eq!(Route::parse(hash).hash(), hash);
        }
        assert_eq!(Route::default().hash(), "");
    }

    #[test]
    fn a_destination_path_is_everything_after_dest() {
        // The census path is the deep link: `/design/models` keeps its second segment.
        assert_eq!(
            Route::parse("#/floor/1/dest/design/models"),
            Route {
                level: Some(1),
                room: None,
                scope: None,
                dest: Some("/design/models".to_string())
            }
        );
        // A detail instance is the same grammar; the screen matcher resolves the parameter.
        assert_eq!(
            Route::parse("#/floor/3/room/S3-D01/dest/runs/abc-123").dest,
            Some("/runs/abc-123".to_string())
        );
        // A UUID is a legal record id: 36 characters, longer than the authored room label's
        // 32-byte cap (the room segment's own alphabet and bound are `safe_room`'s).
        let uuid = "00000000-0000-4000-8000-000000000000";
        assert_eq!(
            Route::parse(&format!("#/floor/5/dest/runs/{uuid}")).dest,
            Some(format!("/runs/{uuid}"))
        );
        // A destination with no path after it is not a state — except the root destination,
        // which has no non-empty segment and is written with the trailing slash.
        assert_eq!(Route::parse("#/floor/1/dest").dest, None);
        assert_eq!(Route::parse("#/floor/5/dest/").dest, Some("/".to_string()));
        // An unsafe segment refuses the whole destination, never a partial path.
        assert_eq!(Route::parse("#/floor/1/dest/a/%3Cb%3E").dest, None);
    }

    #[test]
    fn the_destination_hash_round_trips() {
        for hash in [
            "#/floor/1/dest/design/models",
            "#/floor/5/dest/portfolio",
            "#/floor/3/room/S3-D01/dest/runs/abc-123",
            "#/floor/5/dest/",
        ] {
            assert_eq!(Route::parse(hash).hash(), hash);
        }
    }

    #[test]
    fn leaving_a_workspace_keeps_the_place_and_drops_its_record_ids() {
        let id = "00000000-0000-4000-8000-000000000000";
        for (hash, kept) in [
            (
                format!("#/floor/4/room/project:{id}/scope/project:{id}/dest/projects/{id}"),
                "#/floor/4",
            ),
            (format!("#/floor/2/dest/evals/{id}/runs"), "#/floor/2"),
            (
                format!("#/floor/5/room/op9/scope/meeting:{id}/dest/portfolio"),
                "#/floor/5/room/op9/dest/portfolio",
            ),
            (
                "#/floor/2/dest/studio/image".to_string(),
                "#/floor/2/dest/studio/image",
            ),
            ("#/floor/5/dest/".to_string(), "#/floor/5/dest/"),
        ] {
            let route = Route::parse(&hash);
            assert_eq!(route.hash(), hash);
            assert_eq!(route.without_records().hash(), kept);
        }
    }

    #[test]
    fn a_scope_segment_round_trips_and_refuses_an_unsafe_alphabet() {
        for hash in [
            "#/floor/5/scope/project:00000000-0000-4000-8000-000000000000/dest/projects/00000000-0000-4000-8000-000000000000",
            "#/floor/0/scope/work-package:00000000-0000-4000-8000-000000000000:WP-101/dest/projects/00000000-0000-4000-8000-000000000000/wp/WP-101",
            "#/floor/3/scope/meeting:abc-123/dest/meetings/abc-123",
        ] {
            let route = Route::parse(hash);
            assert!(route.scope.is_some(), "{hash} lost its scope");
            assert_eq!(route.hash(), hash);
        }
        assert_eq!(Route::parse("#/floor/5/scope/%3Cscript%3E").scope, None);
        assert_eq!(Route::parse("#/floor/5/scope/").scope, None);
    }
}
