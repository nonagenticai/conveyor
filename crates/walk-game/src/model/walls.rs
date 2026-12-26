//! Cross-wall navigation (#3658 BGG.16): the ten operating walls and the scope a player
//! carries across them.
//!
//! The scope lives in the fragment ([`crate::platform::route::Route::scope`]) so a reload or a
//! shared link restores the same scoped wall. A wall with a scoped destination resolves to its
//! canonical route (a programme to `/portfolio/:programme_id`, a project to
//! `/projects/:project_id`, a work package to `/projects/:project_id/wp/:card_id`, a meeting to
//! `/meetings/:id`); every other wall opens its home destination carrying the scope in the
//! link. No server call is made here: the reads that feed the scope picker happen in the shell,
//! and their outputs parse through the helpers below.

use serde_json::Value;

/// One operating wall: its stable id, the label the switcher shows and its home destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wall {
    /// Stable wall id carried in the switcher's control keys.
    pub id: &'static str,
    /// The label the switcher shows.
    pub label: &'static str,
    /// The wall's home destination (a census path the screen catalogue carries).
    pub home: &'static str,
}

/// The ten operating walls, in the order the switcher lists them.
pub const WALLS: [Wall; 10] = [
    Wall {
        id: "architecture",
        label: "Architecture",
        home: "/design/adm",
    },
    Wall {
        id: "portfolio",
        label: "Portfolio",
        home: "/portfolio",
    },
    Wall {
        id: "programme",
        label: "Programme",
        home: "/programme",
    },
    Wall {
        id: "kanban",
        label: "Kanban",
        home: "/boards",
    },
    Wall {
        id: "project",
        label: "Project",
        home: "/projects",
    },
    Wall {
        id: "coach",
        label: "Coach",
        home: "/improve",
    },
    Wall {
        id: "kata",
        label: "Kata",
        home: "/evals/improvement",
    },
    Wall {
        id: "council",
        label: "Council",
        home: "/meetings",
    },
    Wall {
        id: "runtime",
        label: "Runtime",
        home: "/operations",
    },
    Wall {
        id: "strategy",
        label: "Strategy",
        home: "/plan",
    },
];

/// The four kinds of record scope the wall switcher carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeKind {
    Project,
    Programme,
    Meeting,
    WorkPackage,
}

impl ScopeKind {
    /// The kind's key in the encoded scope and in the scope groups.
    pub fn key(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Programme => "programme",
            Self::Meeting => "meeting",
            Self::WorkPackage => "work-package",
        }
    }

    /// The kind's human label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Project => "Project",
            Self::Programme => "Programme",
            Self::Meeting => "Meeting",
            Self::WorkPackage => "Work package",
        }
    }
}

/// A record scope carried across the walls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WallScope {
    /// A project id (`/projects/:project_id`).
    Project { id: String },
    /// A programme id (`/portfolio/:programme_id`).
    Programme { id: String },
    /// A meeting id (`/meetings/:id`).
    Meeting { id: String },
    /// A work package: its project and its card (`/projects/:project_id/wp/:card_id`).
    WorkPackage { project_id: String, card_id: String },
}

/// A record id inside a scope: the destination alphabet and bound, one id per segment.
fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

impl WallScope {
    /// The scope's kind.
    pub fn kind(&self) -> ScopeKind {
        match self {
            Self::Project { .. } => ScopeKind::Project,
            Self::Programme { .. } => ScopeKind::Programme,
            Self::Meeting { .. } => ScopeKind::Meeting,
            Self::WorkPackage { .. } => ScopeKind::WorkPackage,
        }
    }

    /// Whether every id in the scope is inside the fragment's safe alphabet.
    pub fn is_valid(&self) -> bool {
        match self {
            Self::Project { id } | Self::Programme { id } | Self::Meeting { id } => safe_id(id),
            Self::WorkPackage {
                project_id,
                card_id,
            } => safe_id(project_id) && safe_id(card_id),
        }
    }

    /// The encoded form carried by the route's `scope` segment.
    pub fn encode(&self) -> String {
        match self {
            Self::Project { id } => format!("project:{id}"),
            Self::Programme { id } => format!("programme:{id}"),
            Self::Meeting { id } => format!("meeting:{id}"),
            Self::WorkPackage {
                project_id,
                card_id,
            } => {
                format!("work-package:{project_id}:{card_id}")
            }
        }
    }

    /// Parses the encoded form; an unknown kind, a missing part, a trailing part or an id
    /// outside the safe alphabet is refused.
    pub fn decode(text: &str) -> Option<Self> {
        let mut parts = text.split(':');
        let kind = parts.next()?;
        let scope = match kind {
            "project" => Self::Project {
                id: parts.next()?.to_string(),
            },
            "programme" => Self::Programme {
                id: parts.next()?.to_string(),
            },
            "meeting" => Self::Meeting {
                id: parts.next()?.to_string(),
            },
            "work-package" => Self::WorkPackage {
                project_id: parts.next()?.to_string(),
                card_id: parts.next()?.to_string(),
            },
            _ => return None,
        };
        if parts.next().is_some() || !scope.is_valid() {
            return None;
        }
        Some(scope)
    }

    /// One line naming the scope for the switcher's current-scope row.
    pub fn summary(&self) -> String {
        match self {
            Self::Project { id } | Self::Programme { id } | Self::Meeting { id } => {
                format!("{}: {id}", self.kind().label())
            }
            Self::WorkPackage {
                project_id,
                card_id,
            } => {
                format!("Work package: {card_id} in project {project_id}")
            }
        }
    }
}

/// A resolved wall destination: the wall, the destination path and the scope to carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WallRoute {
    /// The wall's stable id.
    pub wall: &'static str,
    /// The census destination the wall opens.
    pub dest: String,
    /// The encoded scope carried in the fragment (`None` for an unscoped wall).
    pub scope: Option<String>,
}

/// The wall a stable id names, if the switcher carries one.
pub fn find(id: &str) -> Option<&'static Wall> {
    WALLS.iter().find(|wall| wall.id == id)
}

/// The canonical scoped destination of a wall for a scope, where the wall has one.
pub fn scoped_destination(wall: &Wall, scope: &WallScope) -> Option<String> {
    match (wall.id, scope) {
        ("portfolio", WallScope::Programme { id }) => Some(format!("/portfolio/{id}")),
        ("programme", WallScope::Programme { id }) => Some(format!("/portfolio/{id}")),
        ("project", WallScope::Project { id }) => Some(format!("/projects/{id}")),
        (
            "project",
            WallScope::WorkPackage {
                project_id,
                card_id,
            },
        ) => Some(format!("/projects/{project_id}/wp/{card_id}")),
        ("council", WallScope::Meeting { id }) => Some(format!("/meetings/{id}")),
        _ => None,
    }
}

/// Resolves a wall (and the carried scope) to the destination it opens: the canonical scoped
/// route where the wall has one, otherwise its home. An unknown wall or an invalid scope
/// resolves to nothing — the switcher never opens a destination it cannot stand behind.
pub fn resolve(wall_id: &str, scope: Option<&WallScope>) -> Option<WallRoute> {
    let wall = find(wall_id)?;
    if let Some(scope) = scope
        && !scope.is_valid()
    {
        return None;
    }
    let dest = scope
        .and_then(|scope| scoped_destination(wall, scope))
        .unwrap_or_else(|| wall.home.to_string());
    Some(WallRoute {
        wall: wall.id,
        dest,
        scope: scope.map(WallScope::encode),
    })
}

/// One choice in the switcher's scope picker: the scope and the label the read supplies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeOption {
    /// The scope the choice selects.
    pub scope: WallScope,
    /// The display title from the record (falls back to its id).
    pub title: String,
}

fn rows(value: &Value) -> Vec<&Value> {
    if let Some(items) = value.get("items").and_then(Value::as_array) {
        return items.iter().collect();
    }
    if let Some(array) = value.as_array() {
        return array.iter().collect();
    }
    Vec::new()
}

fn text(row: &Value, key: &str) -> Option<String> {
    row.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// The projects a `GET /api/projects` page names, one scope each.
pub fn project_options(output: &Value) -> Vec<ScopeOption> {
    rows(output)
        .into_iter()
        .filter_map(|row| {
            let id = text(row, "id")?;
            let title = text(row, "name")
                .or_else(|| text(row, "key"))
                .unwrap_or_else(|| id.clone());
            let scope = WallScope::Project { id };
            if scope.is_valid() {
                Some(ScopeOption { scope, title })
            } else {
                None
            }
        })
        .collect()
}

/// The programmes a `programmes.list` page names, one scope each.
pub fn programme_options(output: &Value) -> Vec<ScopeOption> {
    rows(output)
        .into_iter()
        .filter_map(|row| {
            let id = text(row, "id")?;
            let title = text(row, "name").unwrap_or_else(|| id.clone());
            let scope = WallScope::Programme { id };
            if scope.is_valid() {
                Some(ScopeOption { scope, title })
            } else {
                None
            }
        })
        .collect()
}

/// The meetings a `meetings.list` page names, one scope each.
pub fn meeting_options(output: &Value) -> Vec<ScopeOption> {
    rows(output)
        .into_iter()
        .filter_map(|row| {
            let id = text(row, "id")?;
            let title = text(row, "card_name")
                .or_else(|| text(row, "meeting_type_name"))
                .unwrap_or_else(|| id.clone());
            let scope = WallScope::Meeting { id };
            if scope.is_valid() {
                Some(ScopeOption { scope, title })
            } else {
                None
            }
        })
        .collect()
}

/// The work packages a `runs.list` page names: one per distinct `(project_id, card_id)` pair
/// that carries both ids, first seen first.
pub fn work_package_options(output: &Value) -> Vec<ScopeOption> {
    let mut seen = std::collections::BTreeSet::new();
    let mut options = Vec::new();
    for row in rows(output) {
        let (Some(project_id), Some(card_id)) = (text(row, "project_id"), text(row, "card_id"))
        else {
            continue;
        };
        let scope = WallScope::WorkPackage {
            project_id: project_id.clone(),
            card_id: card_id.clone(),
        };
        if !scope.is_valid() || !seen.insert((project_id, card_id)) {
            continue;
        }
        let title = text(row, "card_name").unwrap_or_else(|| scope.summary());
        options.push(ScopeOption { scope, title });
    }
    options
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn route_screens() -> serde_json::Value {
        serde_json::from_str(include_str!("../../data/screens.json")).expect("screens parse")
    }

    fn catalogue_has(path: &str) -> bool {
        route_screens()
            .get("screens")
            .and_then(Value::as_array)
            .is_some_and(|screens| {
                screens
                    .iter()
                    .any(|screen| screen.get("path").and_then(Value::as_str) == Some(path))
            })
    }

    #[test]
    fn the_ten_walls_name_census_home_destinations() {
        assert_eq!(WALLS.len(), 10);
        for wall in WALLS {
            assert!(
                catalogue_has(wall.home),
                "wall {} home {} is not in screens.json",
                wall.id,
                wall.home
            );
            assert_eq!(find(wall.id).map(|found| found.id), Some(wall.id));
        }
        assert!(find("unknown").is_none());
    }

    #[test]
    fn a_scope_round_trips_through_its_encoded_form() {
        let scopes = [
            WallScope::Project {
                id: "00000000-0000-4000-8000-000000000001".into(),
            },
            WallScope::Programme {
                id: "prog-1".into(),
            },
            WallScope::Meeting {
                id: "meet_9".into(),
            },
            WallScope::WorkPackage {
                project_id: "p-1".into(),
                card_id: "WP-101".into(),
            },
        ];
        for scope in scopes {
            let encoded = scope.encode();
            assert_eq!(WallScope::decode(&encoded), Some(scope.clone()));
            assert!(scope.is_valid());
        }
    }

    #[test]
    fn a_malformed_scope_is_refused() {
        for bad in [
            "",
            "project",
            "project:",
            "project:a:b",
            "widget:abc",
            "project:%3Cscript%3E",
            "work-package:only-one",
            "work-package:p-1:WP 101",
            "meeting:../escape",
        ] {
            assert_eq!(WallScope::decode(bad), None, "{bad:?} decoded");
        }
        let invalid = WallScope::Project {
            id: "../escape".into(),
        };
        assert!(!invalid.is_valid());
        assert_eq!(resolve("project", Some(&invalid)), None);
    }

    #[test]
    fn a_scoped_wall_resolves_to_its_canonical_route() {
        let project = WallScope::Project { id: "p-1".into() };
        let programme = WallScope::Programme { id: "g-1".into() };
        let meeting = WallScope::Meeting { id: "m-1".into() };
        let package = WallScope::WorkPackage {
            project_id: "p-1".into(),
            card_id: "WP-101".into(),
        };
        assert_eq!(
            resolve("project", Some(&project)),
            Some(WallRoute {
                wall: "project",
                dest: "/projects/p-1".into(),
                scope: Some("project:p-1".into()),
            })
        );
        assert_eq!(
            resolve("project", Some(&package)).map(|route| route.dest),
            Some("/projects/p-1/wp/WP-101".into())
        );
        assert_eq!(
            resolve("portfolio", Some(&programme)).map(|route| route.dest),
            Some("/portfolio/g-1".into())
        );
        assert_eq!(
            resolve("programme", Some(&programme)).map(|route| route.dest),
            Some("/portfolio/g-1".into())
        );
        assert_eq!(
            resolve("council", Some(&meeting)).map(|route| route.dest),
            Some("/meetings/m-1".into())
        );
    }

    #[test]
    fn every_other_wall_carries_the_scope_at_its_home() {
        let project = WallScope::Project { id: "p-1".into() };
        for wall in WALLS {
            if wall.id == "project" {
                continue;
            }
            let route = resolve(wall.id, Some(&project)).expect("a known wall resolves");
            assert_eq!(route.dest, wall.home, "wall {}", wall.id);
            assert_eq!(route.scope.as_deref(), Some("project:p-1"));
        }
        let home = resolve("architecture", None).expect("an unscoped wall resolves");
        assert_eq!(home.dest, "/design/adm");
        assert_eq!(home.scope, None);
        assert_eq!(resolve("nope", None), None);
    }

    #[test]
    fn the_scope_reads_parse_into_distinct_valid_options() {
        let projects = json!({
            "items": [
                {"id": "p-1", "key": "P1", "name": "Launch"},
                {"id": "p-2", "key": "P2"}
            ]
        });
        let project_rows = project_options(&projects);
        assert_eq!(project_rows.len(), 2);
        assert_eq!(project_rows[0].title, "Launch");
        assert_eq!(project_rows[1].title, "P2");
        assert_eq!(project_rows[0].scope.encode(), "project:p-1");

        let programmes = json!({"items": [{"id": "g-1", "name": "Tranche 1"}]});
        assert_eq!(
            programme_options(&programmes)[0].scope.encode(),
            "programme:g-1"
        );

        let meetings = json!({"items": [{"id": "m-1", "card_name": "Board sitting"}]});
        assert_eq!(meeting_options(&meetings)[0].scope.encode(), "meeting:m-1");

        let runs = json!({
            "items": [
                {"id": "r-1", "project_id": "p-1", "card_id": "WP-101"},
                {"id": "r-2", "project_id": "p-1", "card_id": "WP-101"},
                {"id": "r-3", "project_id": "p-1", "card_id": "WP-102"},
                {"id": "r-4", "project_id": "p-1"}
            ]
        });
        let packages = work_package_options(&runs);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].scope.encode(), "work-package:p-1:WP-101");
        assert_eq!(packages[1].scope.encode(), "work-package:p-1:WP-102");
    }
}
