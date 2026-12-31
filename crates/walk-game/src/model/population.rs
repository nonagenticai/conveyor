//! Tenant-driven floor population (#3684 BGG.27–28): the pure reconciliation of the tenant's
//! supported records — projects, programmes, portfolios, staffed positions and work packages —
//! into building stations with stable ids and canonical deep links.
//!
//! The model is native and render-free: it reads the settled outputs of the granted reads
//! (`GET /api/projects`, `programmes.list`, `portfolios.list`, `positions.list` active and
//! `wbs.list` per project), merges them into one station per record keyed by
//! `<kind>:<record_id>`, and applies the set to the building without touching the authored
//! rooms. Applying the same reads twice yields the same set; a refreshed read updates a station
//! in place; a vanished record removes only its own station. A malformed record id is refused
//! before any station is drawn.

use std::collections::BTreeMap;

use serde_json::Value;

use super::building::{Building, Room};

/// The five record kinds a tenant floor station stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RecordKind {
    Project,
    Programme,
    Portfolio,
    Position,
    WorkPackage,
}

impl RecordKind {
    /// Every kind, in the order the tests name them.
    pub const ALL: [RecordKind; 5] = [
        RecordKind::Project,
        RecordKind::Programme,
        RecordKind::Portfolio,
        RecordKind::Position,
        RecordKind::WorkPackage,
    ];

    /// The stable id prefix (`<kind>:<record_id>`).
    pub fn code(self) -> &'static str {
        match self {
            RecordKind::Project => "project",
            RecordKind::Programme => "programme",
            RecordKind::Portfolio => "portfolio",
            RecordKind::Position => "position",
            RecordKind::WorkPackage => "work-package",
        }
    }

    /// The kind a station id prefix names; `None` for anything else.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.code() == code)
    }

    /// The role line the sheet carries and the station's label root.
    pub fn role(self) -> &'static str {
        match self {
            RecordKind::Project => "Project",
            RecordKind::Programme => "Programme",
            RecordKind::Portfolio => "Portfolio",
            RecordKind::Position => "Staffed position",
            RecordKind::WorkPackage => "Work package",
        }
    }

    /// The storey the record's station stands on: O2 projects, T2 programme and portfolio,
    /// T1 staffed positions and O1 work packages.
    pub fn floor(self) -> u32 {
        match self {
            RecordKind::Project => 4,
            RecordKind::Programme | RecordKind::Portfolio => 2,
            RecordKind::Position => 3,
            RecordKind::WorkPackage => 5,
        }
    }

    /// The zone whose colour tints the station (a zone the building palette names).
    pub fn zone(self) -> &'static str {
        match self {
            RecordKind::Project | RecordKind::WorkPackage => "ops",
            RecordKind::Programme => "change",
            RecordKind::Portfolio => "arch",
            RecordKind::Position => "kata",
        }
    }
}

/// One tenant record reconciled into a station: its stable id, its kind, the label the sheet
/// and directory show, and the canonical deep link the station opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationRecord {
    /// `<kind>:<record_id>`, the station's stable id.
    pub id: String,
    /// The record kind.
    pub kind: RecordKind,
    /// The record's label (project key and name, programme/portfolio name, seat or WBS title).
    pub label: String,
    /// The role line (`Project`, `Programme`, `Portfolio`, `Staffed position`, `Work package`).
    pub role: String,
    /// The body line, naming the record kind and its server status.
    pub task: String,
    /// The canonical deep link the station's sheet opens.
    pub link: String,
}

impl StationRecord {
    /// The agent line the station's figure and sheet carry.
    pub fn agent(&self) -> String {
        format!("{} record", self.kind.role())
    }

    /// The building `Room` this station is drawn and selected as: a dynamic desk on the
    /// record kind's floor, tinted by its zone and carrying its canonical deep link.
    pub fn to_room(&self) -> Room {
        Room {
            id: self.id.clone(),
            level: self.kind.floor(),
            zone: self.kind.zone().to_string(),
            label: self.label.clone(),
            kind: "desk".to_string(),
            role: self.role.clone(),
            task: self.task.clone(),
            dept: String::new(),
            agent: self.agent(),
            fixed: false,
            link: Some(self.link.clone()),
        }
    }
}

/// The granted reads one reconciliation runs over. `None` means the read was not granted or
/// did not answer; `wbs` holds one `wbs.list` page per project id it was read for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordReads {
    pub projects: Option<Value>,
    pub programmes: Option<Value>,
    pub portfolios: Option<Value>,
    pub positions: Option<Value>,
    pub wbs: Vec<(String, Value)>,
}

/// What one population apply changed: the ids added, updated in place and removed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub added: Vec<String>,
    pub updated: Vec<String>,
    pub removed: Vec<String>,
}

/// A record id safe to carry in a station id and a deep link: non-empty, at most 64 bytes,
/// ASCII alphanumeric plus `-` and `_` (UUIDs, keys and short ids pass; `..`, spaces and
/// slashes are refused).
pub fn safe_record_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn text(row: &Value, key: &str) -> String {
    match row.get(key) {
        Some(Value::String(value)) => value.trim().to_string(),
        Some(Value::Number(value)) => value.to_string(),
        _ => String::new(),
    }
}

fn rows(value: &Value) -> Vec<&Value> {
    if let Some(items) = value.get("items").and_then(Value::as_array) {
        return items.iter().collect();
    }
    if let Some(items) = value.as_array() {
        return items.iter().collect();
    }
    Vec::new()
}

/// The safe record ids of a `GET /api/projects` page, in page order.
pub fn project_ids(projects: &Value) -> Vec<String> {
    rows(projects)
        .into_iter()
        .map(|row| text(row, "id"))
        .filter(|id| safe_record_id(id))
        .collect()
}

/// The record kind a station id (`<kind>:<record_id>`) names; `None` for an authored room id
/// or a malformed record id.
pub fn dynamic_kind(id: &str) -> Option<RecordKind> {
    let (kind, record) = id.split_once(':')?;
    let kind = RecordKind::from_code(kind)?;
    safe_record_id(record).then_some(kind)
}

/// Whether this building room is a reconciled tenant station (never an authored room).
pub fn is_dynamic_room(room: &Room) -> bool {
    dynamic_kind(&room.id).is_some()
}

fn station_id(kind: RecordKind, record_id: &str) -> String {
    format!("{}:{record_id}", kind.code())
}

fn body(kind: RecordKind, status: &str) -> String {
    if status.is_empty() {
        format!("Tenant {}", kind.role().to_lowercase())
    } else {
        format!("Tenant {} - {status}", kind.role().to_lowercase())
    }
}

/// Reconciles the settled reads into stations sorted by their stable id. Every record with a
/// safe id and a label becomes one station; a malformed id or a missing label yields no
/// station, never a placeholder. A position is included only when its status is `active`.
pub fn reconcile(reads: &RecordReads) -> Vec<StationRecord> {
    let mut stations: BTreeMap<String, StationRecord> = BTreeMap::new();

    if let Some(projects) = &reads.projects {
        for row in rows(projects) {
            let id = text(row, "id");
            if !safe_record_id(&id) {
                continue;
            }
            let key = text(row, "key");
            let name = text(row, "name");
            let label = match (key.is_empty(), name.is_empty()) {
                (false, false) => format!("{key} {name}"),
                (true, false) => name,
                (false, true) => key,
                (true, true) => continue,
            };
            let station = StationRecord {
                id: station_id(RecordKind::Project, &id),
                kind: RecordKind::Project,
                label,
                role: RecordKind::Project.role().to_string(),
                task: body(RecordKind::Project, &text(row, "status")),
                link: format!("/projects/{id}"),
            };
            stations.insert(station.id.clone(), station);
        }
    }

    if let Some(programmes) = &reads.programmes {
        for row in rows(programmes) {
            let id = text(row, "id");
            let name = text(row, "name");
            if !safe_record_id(&id) || name.is_empty() {
                continue;
            }
            let station = StationRecord {
                id: station_id(RecordKind::Programme, &id),
                kind: RecordKind::Programme,
                label: name,
                role: RecordKind::Programme.role().to_string(),
                task: body(RecordKind::Programme, &text(row, "status")),
                link: format!("/portfolio/{id}"),
            };
            stations.insert(station.id.clone(), station);
        }
    }

    if let Some(portfolios) = &reads.portfolios {
        for row in rows(portfolios) {
            let id = text(row, "id");
            let name = text(row, "name");
            if !safe_record_id(&id) || name.is_empty() {
                continue;
            }
            let station = StationRecord {
                id: station_id(RecordKind::Portfolio, &id),
                kind: RecordKind::Portfolio,
                label: name,
                role: RecordKind::Portfolio.role().to_string(),
                task: body(RecordKind::Portfolio, &text(row, "status")),
                link: "/portfolio".to_string(),
            };
            stations.insert(station.id.clone(), station);
        }
    }

    if let Some(positions) = &reads.positions {
        for row in rows(positions) {
            if text(row, "status") != "active" {
                continue;
            }
            let id = text(row, "id");
            let title = text(row, "title");
            if !safe_record_id(&id) || title.is_empty() {
                continue;
            }
            let station = StationRecord {
                id: station_id(RecordKind::Position, &id),
                kind: RecordKind::Position,
                label: title,
                role: RecordKind::Position.role().to_string(),
                task: body(RecordKind::Position, &text(row, "status")),
                link: format!("/organisation/positions/{id}"),
            };
            stations.insert(station.id.clone(), station);
        }
    }

    for (project_id, page) in &reads.wbs {
        if !safe_record_id(project_id) {
            continue;
        }
        for row in rows(page) {
            if text(row, "kind") != "work_package" {
                continue;
            }
            let card = text(row, "card_id");
            let title = text(row, "title");
            if !safe_record_id(&card) || title.is_empty() {
                continue;
            }
            let station = StationRecord {
                id: station_id(RecordKind::WorkPackage, &card),
                kind: RecordKind::WorkPackage,
                label: title,
                role: RecordKind::WorkPackage.role().to_string(),
                task: body(RecordKind::WorkPackage, &text(row, "status")),
                link: format!("/projects/{project_id}/wp/{card}"),
            };
            stations.insert(station.id.clone(), station);
        }
    }

    stations.into_values().collect()
}

/// The reconciled tenant stations applied to the building: keyed by stable id so an apply is
/// idempotent and a refresh updates a station in place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Population {
    stations: BTreeMap<String, StationRecord>,
}

impl Population {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reconciles the reads and applies them (see [`Self::apply_stations`]).
    pub fn apply(&mut self, reads: &RecordReads) -> Change {
        self.apply_stations(reconcile(reads))
    }

    /// Replaces the population with a reconciled station list by stable id: a new id is added,
    /// a changed record updates in place under the same id, an unchanged record is left as it
    /// is, and an id absent from the new list is removed.
    pub fn apply_stations(&mut self, stations: Vec<StationRecord>) -> Change {
        let next: BTreeMap<String, StationRecord> = stations
            .into_iter()
            .map(|station| (station.id.clone(), station))
            .collect();
        let mut change = Change::default();
        for (id, station) in &next {
            match self.stations.get(id) {
                None => change.added.push(id.clone()),
                Some(current) if current != station => change.updated.push(id.clone()),
                Some(_) => {}
            }
        }
        for id in self.stations.keys() {
            if !next.contains_key(id) {
                change.removed.push(id.clone());
            }
        }
        self.stations = next;
        change
    }

    /// The stations in stable id order.
    pub fn stations(&self) -> Vec<&StationRecord> {
        self.stations.values().collect()
    }

    pub fn len(&self) -> usize {
        self.stations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stations.is_empty()
    }

    pub fn get(&self, id: &str) -> Option<&StationRecord> {
        self.stations.get(id)
    }

    /// Applies the population to the building: the authored rooms stay fixed and untouched,
    /// the dynamic rooms become exactly this population's stations (the authored order is
    /// kept, the dynamic rooms follow). Returns whether the dynamic rooms changed; applying
    /// the same population again changes nothing.
    pub fn apply_to_building(&self, building: &mut Building) -> bool {
        let desired: Vec<Room> = self.stations.values().map(StationRecord::to_room).collect();
        let current: Vec<Room> = building
            .rooms
            .iter()
            .filter(|room| is_dynamic_room(room))
            .cloned()
            .collect();
        if current == desired {
            return false;
        }
        building.rooms.retain(|room| !is_dynamic_room(room));
        building.rooms.extend(desired);
        true
    }
}

/// A deep link selects a tenant station before sign-in finishes and its population lands.
/// Keep that selection until the reads settle, then drop it if the record is not there.
/// `ended` means the session it was selected in is over: its station never carries over.
pub fn keep_selection(rooms: &[Room], id: &str, settled: bool, ended: bool) -> bool {
    rooms.iter().any(|room| room.id == id) || (!settled && !ended && dynamic_kind(id).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deep_linked_station_survives_until_its_population_settles() {
        assert!(keep_selection(&[], "project:p-1", false, false));
        assert!(!keep_selection(&[], "project:p-1", true, false));
        assert!(!keep_selection(&[], "not-a-room", false, false));
    }

    #[test]
    fn a_station_never_outlives_the_session_it_was_selected_in() {
        assert!(!keep_selection(&[], "project:p-1", false, true));
        assert!(!keep_selection(&[], "position:u-1", true, true));
    }

    use serde_json::json;

    fn reads() -> RecordReads {
        RecordReads {
            projects: Some(json!({
                "items": [{
                    "id": "p1",
                    "key": "P1",
                    "name": "Alpha",
                    "status": "active",
                    "programme_id": "g1",
                    "version": 1
                }],
                "next_cursor": null
            })),
            programmes: Some(json!({
                "items": [{
                    "id": "g1",
                    "name": "Gamma programme",
                    "status": "active",
                    "version": 2
                }],
                "next_cursor": null
            })),
            portfolios: Some(json!({
                "items": [{
                    "id": "f1",
                    "name": "Core portfolio",
                    "status": "active",
                    "version": 3
                }],
                "next_cursor": null
            })),
            positions: Some(json!([
                {"id": "u1", "title": "Delivery lead", "status": "active"},
                {"id": "u2", "title": "Closed seat", "status": "closed"}
            ])),
            wbs: vec![(
                "p1".to_string(),
                json!({
                    "items": [
                        {
                            "id": "w1",
                            "project_id": "p1",
                            "kind": "work_package",
                            "title": "Package one",
                            "status": "in_progress",
                            "card_id": "c1"
                        },
                        {
                            "id": "w2",
                            "project_id": "p1",
                            "kind": "deliverable",
                            "title": "Not a work package",
                            "status": "active",
                            "card_id": null
                        }
                    ],
                    "next_cursor": null
                }),
            )],
        }
    }

    #[test]
    fn the_same_reads_reconcile_to_the_same_stations() {
        let first = reconcile(&reads());
        let second = reconcile(&reads());
        assert_eq!(first, second, "a repeat reconcile is identical");
        let ids: Vec<&str> = first.iter().map(|station| station.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "portfolio:f1",
                "position:u1",
                "programme:g1",
                "project:p1",
                "work-package:c1"
            ],
            "one station per supported record, sorted by stable id"
        );
        let by_id = |id: &str| first.iter().find(|station| station.id == id).unwrap();
        assert_eq!(by_id("project:p1").label, "P1 Alpha");
        assert_eq!(by_id("project:p1").link, "/projects/p1");
        assert_eq!(by_id("programme:g1").label, "Gamma programme");
        assert_eq!(by_id("programme:g1").link, "/portfolio/g1");
        assert_eq!(by_id("portfolio:f1").link, "/portfolio");
        assert_eq!(by_id("position:u1").label, "Delivery lead");
        assert_eq!(by_id("position:u1").link, "/organisation/positions/u1");
        assert_eq!(by_id("work-package:c1").label, "Package one");
        assert_eq!(by_id("work-package:c1").link, "/projects/p1/wp/c1");
        assert!(
            first.iter().all(|station| station.id != "position:u2"),
            "a non-active position is not a staffed station"
        );
        assert!(
            first
                .iter()
                .all(|station| station.id != "work-package:null"),
            "a deliverable row is not a work package"
        );
    }

    #[test]
    fn applying_twice_is_idempotent_and_a_refresh_updates_and_removes_in_place() {
        let mut population = Population::new();
        let first = population.apply(&reads());
        assert_eq!(first.added.len(), 5);
        assert!(first.updated.is_empty() && first.removed.is_empty());
        let stations = population
            .stations()
            .into_iter()
            .cloned()
            .collect::<Vec<_>>();

        let repeat = population.apply(&reads());
        assert_eq!(
            repeat,
            Change::default(),
            "the repeat apply changes nothing"
        );
        assert_eq!(
            population
                .stations()
                .into_iter()
                .cloned()
                .collect::<Vec<_>>(),
            stations,
            "no duplicate station is added on the repeat"
        );

        let mut changed = reads();
        changed.projects = Some(json!({
            "items": [{
                "id": "p1",
                "key": "P1",
                "name": "Alpha renamed",
                "status": "active",
                "version": 2
            }]
        }));
        let update = population.apply(&changed);
        assert!(update.added.is_empty());
        assert_eq!(update.updated, vec!["project:p1".to_string()]);
        assert!(update.removed.is_empty());
        assert_eq!(population.len(), 5, "the station updates in place");
        assert_eq!(
            population.get("project:p1").unwrap().label,
            "P1 Alpha renamed"
        );

        let mut removed = changed.clone();
        removed.programmes = Some(json!({"items": []}));
        let removal = population.apply(&removed);
        assert_eq!(removal.removed, vec!["programme:g1".to_string()]);
        assert!(removal.added.is_empty() && removal.updated.is_empty());
        assert_eq!(population.len(), 4);
        assert!(population.get("programme:g1").is_none());
        for id in [
            "project:p1",
            "portfolio:f1",
            "position:u1",
            "work-package:c1",
        ] {
            assert!(population.get(id).is_some(), "{id} stays after the removal");
        }
    }

    #[test]
    fn a_malformed_record_id_is_refused() {
        assert!(safe_record_id("11111111-1111-4111-8111-111111111111"));
        assert!(safe_record_id("cellWP-101"));
        assert!(!safe_record_id(""));
        assert!(!safe_record_id("../escape"));
        assert!(!safe_record_id("has space"));
        assert!(!safe_record_id("a/b"));
        assert!(!safe_record_id(&"x".repeat(65)));
        assert_eq!(
            dynamic_kind("project:11111111-1111-4111-8111-111111111111"),
            Some(RecordKind::Project)
        );
        assert_eq!(dynamic_kind("project:../escape"), None);
        assert_eq!(dynamic_kind("project:"), None);
        assert_eq!(dynamic_kind("unknown:1"), None);
        assert_eq!(dynamic_kind("cellWP-101"), None);

        let dirty = RecordReads {
            projects: Some(json!({
                "items": [
                    {"id": "../escape", "key": "BAD", "name": "Escape", "status": "active"},
                    {"id": "has space", "name": "Spaced", "status": "active"},
                    {"id": "p1", "key": "P1", "name": "Alpha", "status": "active"}
                ]
            })),
            programmes: Some(json!({
                "items": [{"id": "a/b", "name": "Slash", "status": "active"}]
            })),
            portfolios: Some(json!({
                "items": [{"id": "", "name": "Empty", "status": "active"}]
            })),
            positions: Some(json!([
                {"id": "x/y", "title": "Slash seat", "status": "active"}
            ])),
            wbs: vec![
                (
                    "../p".to_string(),
                    json!({
                        "items": [{
                            "kind": "work_package",
                            "title": "Bad parent",
                            "status": "active",
                            "card_id": "c9"
                        }]
                    }),
                ),
                (
                    "p1".to_string(),
                    json!({
                        "items": [{
                            "kind": "work_package",
                            "title": "Bad card",
                            "status": "active",
                            "card_id": "bad card"
                        }]
                    }),
                ),
            ],
        };
        let stations = reconcile(&dirty);
        let ids: Vec<&str> = stations.iter().map(|station| station.id.as_str()).collect();
        assert_eq!(ids, vec!["project:p1"], "only the safe record is drawn");
    }

    #[test]
    fn the_authored_rooms_stay_fixed_and_untouched() {
        let mut building = Building::load();
        let authored = building.rooms.clone();
        assert_eq!(authored.len(), 73);
        assert!(
            authored.iter().all(|room| !is_dynamic_room(room)),
            "no authored room id names a dynamic station"
        );
        assert!(
            authored.iter().all(|room| room.link.is_none()),
            "no authored room carries a dynamic deep link"
        );

        let mut population = Population::new();
        population.apply(&reads());
        assert!(population.apply_to_building(&mut building));
        assert_eq!(building.rooms.len(), 73 + 5);
        assert_eq!(
            &building.rooms[..73],
            authored.as_slice(),
            "the 73 authored rooms are unchanged and stay first"
        );
        let dynamic: Vec<&str> = building.rooms[73..]
            .iter()
            .map(|room| room.id.as_str())
            .collect();
        assert_eq!(
            dynamic,
            vec![
                "portfolio:f1",
                "position:u1",
                "programme:g1",
                "project:p1",
                "work-package:c1"
            ]
        );
        let mut unique: Vec<&str> = building.rooms.iter().map(|room| room.id.as_str()).collect();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), building.rooms.len(), "no duplicate station");

        assert!(
            !population.apply_to_building(&mut building),
            "applying the same population again changes nothing"
        );

        let mut changed = reads();
        changed.projects = Some(json!({
            "items": [{"id": "p1", "key": "P1", "name": "Renamed", "status": "paused"}]
        }));
        changed.portfolios = Some(json!({"items": []}));
        population.apply(&changed);
        assert!(population.apply_to_building(&mut building));
        assert_eq!(
            &building.rooms[..73],
            authored.as_slice(),
            "the authored rooms are untouched by a refresh"
        );
        assert_eq!(building.rooms.len(), 73 + 4);
        let project = building
            .rooms
            .iter()
            .find(|room| room.id == "project:p1")
            .unwrap();
        assert_eq!(project.label, "P1 Renamed");
        assert_eq!(project.task, "Tenant project - paused");
        assert!(building.rooms.iter().all(|room| room.id != "portfolio:f1"));

        let mut empty = Population::new();
        empty.apply(&RecordReads::default());
        assert!(empty.apply_to_building(&mut building));
        assert_eq!(
            building.rooms, authored,
            "a vanished tenant leaves exactly the authored rooms"
        );
    }

    #[test]
    fn the_dynamic_station_rooms_carry_their_floor_zone_and_link() {
        let building = Building::load();
        let population = reconcile(&reads());
        for station in &population {
            let room = station.to_room();
            assert_eq!(room.id, station.id);
            assert_eq!(room.level, station.kind.floor(), "{} floor", room.id);
            assert!(
                building.zone(&room.zone).is_some(),
                "{} zone {} is in the palette",
                room.id,
                room.zone
            );
            assert_eq!(room.kind, "desk");
            assert!(!room.fixed, "a dynamic station is never fixed");
            assert!(!room.agent.is_empty());
            assert_eq!(room.link.as_deref(), Some(station.link.as_str()));
            assert_eq!(room.role, station.kind.role());
        }
        let by_id = |id: &str| population.iter().find(|station| station.id == id).unwrap();
        assert_eq!(by_id("project:p1").to_room().level, 4);
        assert_eq!(by_id("programme:g1").to_room().level, 2);
        assert_eq!(by_id("portfolio:f1").to_room().level, 2);
        assert_eq!(by_id("position:u1").to_room().level, 3);
        assert_eq!(by_id("work-package:c1").to_room().level, 5);
        assert_eq!(by_id("project:p1").agent(), "Project record");
        assert_eq!(
            project_ids(&reads().projects.unwrap()),
            vec!["p1".to_string()],
            "the wbs read iterates the safe project ids only"
        );
    }
}
