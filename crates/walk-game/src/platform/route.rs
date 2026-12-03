//! The route grammar for deep links and history (F-UI6).
//!
//! The game's address is the fragment — a static host needs no rewrite rule, and the fragment
//! never reaches the server: `#/floor/3` is the operations floor, `#/floor/3/room/S3-D01` is
//! that floor with the room's sheet open. `""` is the entry state (the world's start floor).
//!
//! Parsing is total: an unknown segment, a non-numeric level or a segment out of order is
//! ignored rather than refused, so a hand-typed or stale link lands on the nearest valid state.

/// The world state a link names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Route {
    /// The floor level (this crate's top-down index), if the link names one.
    pub level: Option<u32>,
    /// The room whose sheet is open, if the link names one (always with a level).
    pub room: Option<String>,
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
                _ => index += 1,
            }
        }
        route
    }

    /// The fragment this route names (`""` for the entry state).
    pub fn hash(&self) -> String {
        match (self.level, self.room.as_deref()) {
            (Some(level), Some(room)) => format!("#/floor/{level}/room/{room}"),
            (Some(level), None) => format!("#/floor/{level}"),
            (None, _) => String::new(),
        }
    }
}

/// A room id is a building label (`S3-D01`), so only the label's own characters are accepted —
/// a hand-typed link can never inject markup into a fragment the panel renders.
fn safe_room(room: &str) -> bool {
    !room.is_empty()
        && room.len() <= 32
        && room
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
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
                room: Some("S3-D01".to_string())
            }
        );
        assert_eq!(
            Route::parse("/floor/0"),
            Route {
                level: Some(0),
                room: None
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
                room: None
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
}
