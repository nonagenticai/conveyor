//! Stable room codes link the building's physical stations to the destination catalog.

const WORKSTATIONS: &[(&str, &str)] = &[
    // S2: Executive strategy.
    ("ceo", "/portfolio"),
    ("bmc", "/design/models"),
    ("om", "/build/process-map"),
    ("gtm", "/plan"),
    ("cfo", "/metering"),
    // S1: Leadership and architecture.
    ("senior", "/organisation"),
    ("ea", "/architecture"),
    ("board", "/design/adm"),
    // T2: Departments and portfolios.
    ("lead0", "/measure/usage"),
    ("lead1", "/organisation/chart"),
    ("lead2", "/documents"),
    ("lead3", "/operations"),
    ("lead4", "/plan"),
    ("lead5", "/approvals"),
    ("lead6", "/evals"),
    ("lead7", "/boards"),
    ("lead8", "/decisions"),
    ("ccmo", "/plan"),
    ("pf0", "/portfolio"),
    ("pmo0", "/programme"),
    ("pf1", "/portfolio"),
    ("pmo1", "/programme"),
    ("ko", "/evals/benchmarks"),
    // T1: Staff and programmes.
    ("staff1", "/agents"),
    ("staff0", "/metering"),
    ("staff2", "/authoring"),
    ("staff4", "/documents"),
    ("staff5", "/approvals"),
    ("pm0", "/programme"),
    ("pgmo0", "/plan"),
    ("pm1", "/programme"),
    ("pgmo1", "/plan"),
    ("km", "/evals"),
    ("research", "/research/protocols"),
    // O2: IT services and projects.
    ("it0", "/settings/roles"),
    ("it1", "/operations"),
    ("it2", "/jobs"),
    ("it3", "/operations"),
    ("it4", "/procedures"),
    ("it5", "/design/models"),
    ("it6", "/design/requirements"),
    ("project0", "/boards"),
    ("project1", "/boards"),
    ("coach", "/feedback"),
    // O1: Teams and work packages.
    ("op0", "/build/process-map"),
    ("op1", "/approvals"),
    ("op2", "/boards"),
    ("op3", "/measure/prompt-audit"),
    ("op4", "/operations"),
    ("op5", "/jobs"),
    ("op6", "/measure/usage"),
    ("op7", "/procedures"),
    ("op8", "/design/models"),
    ("op9", "/"),
    ("customer", "/"),
    ("team0", "/knowledge/sources"),
    ("team1", "/storyboards"),
    ("team2", "/boards"),
    ("cellWP-101", "/documents"),
    ("cellWP-102", "/runs"),
    ("cellWP-103", "/storyboards"),
    // B1–B3: Application, cluster, and hardware intelligence.
    ("run", "/execution"),
    ("svc", "/platform"),
    ("queue", "/runs"),
    ("lab6", "/evals"),
    ("ns", "/operations"),
    ("pod", "/operations"),
    ("node", "/platform"),
    ("lab7", "/evals/benchmarks"),
    ("host", "/platform"),
    ("os", "/platform"),
    ("disk", "/operations"),
    ("lab8", "/evals/benchmarks"),
];

pub fn destination(room: &str) -> Option<&'static str> {
    WORKSTATIONS
        .iter()
        .find_map(|&(code, path)| (code == room).then_some(path))
}

/// Suggested workspaces, independent of the tenant's actual tool grants.
pub fn related(room: &str) -> &'static [&'static str] {
    match room {
        "ceo" | "board" => &["/meetings", "/decisions", "/approvals"],
        "ea" | "it5" | "it6" | "op8" | "op9" => &[
            "/design/adm",
            "/design/requirements",
            "/design/models",
            "/architecture",
        ],
        "bmc" | "om" | "gtm" | "senior" => &["/plan", "/portfolio", "/meetings"],
        "cfo" | "lead0" | "staff0" => &["/metering", "/measure/usage", "/portfolio"],
        "staff1" | "lead1" | "it0" => &[
            "/agents",
            "/jobs",
            "/organisation/raci",
            "/organisation/chart",
        ],
        "lead2" | "staff2" | "team1" | "cellWP-103" => {
            &["/storyboards", "/documents", "/authoring"]
        }
        "lead5" | "staff5" | "lead8" | "op1" => &["/approvals", "/decisions", "/documents"],
        "lead4" | "staff4" | "customer" => &["/plan", "/documents", "/boards"],
        "pf0" | "pf1" | "pmo0" | "pmo1" | "pm0" | "pm1" | "pgmo0" | "pgmo1" | "ccmo" => {
            &["/portfolio", "/programme", "/projects", "/plan"]
        }
        "ko" | "km" | "lab6" | "lab7" | "lab8" | "lead6" => {
            &["/evals", "/evals/benchmarks", "/improve", "/feedback"]
        }
        "coach" | "team2" | "project0" | "project1" | "lead7" | "op2" => {
            &["/boards", "/projects", "/feedback", "/improve"]
        }
        "op0" | "it4" | "op7" => &["/procedures", "/build/process-map", "/design/requirements"],
        "team0" | "cellWP-101" => &["/knowledge/sources", "/documents", "/review", "/boards"],
        "research" => &["/research/corpus", "/research/evidence", "/documents"],
        "op3" | "op6" => &[
            "/measure",
            "/measure/prompt-audit",
            "/measure/usage",
            "/runs",
        ],
        "op5" | "it2" | "queue" | "run" | "cellWP-102" => {
            &["/jobs", "/execution", "/runs", "/boards"]
        }
        "lead3" | "it1" | "it3" | "op4" | "svc" | "ns" | "pod" | "node" | "host" | "os"
        | "disk" => &["/platform", "/operations", "/runs", "/execution"],
        _ => &[],
    }
}

/// The public floor guide uses only authored destinations. An entry here
/// says where to find a workspace, never whether the player may use it.
pub struct Workspace {
    pub title: String,
    pub path: String,
    pub desks: Vec<usize>,
}

pub fn workspace_guide(building: &crate::model::building::Building, floor: u32) -> Vec<Workspace> {
    let mut guide = Vec::new();
    for screen in crate::destinations::screens::load() {
        let path = screen.path.as_str();
        let mut desks: Vec<_> = building
            .rooms
            .iter()
            .enumerate()
            .filter(|(_, r)| destination(&r.id) == Some(path) || related(&r.id).contains(&path))
            .map(|(i, _)| i)
            .collect();
        if desks.is_empty() {
            continue;
        }
        desks.sort_by_key(|&i| {
            let room = &building.rooms[i];
            (
                destination(&room.id) != Some(path),
                room.level.abs_diff(floor),
                &room.agent,
            )
        });
        guide.push(Workspace {
            title: screen.title,
            path: screen.path,
            desks,
        });
    }
    guide.sort_by(|a, b| a.title.cmp(&b.title));
    guide
}

/// Rank authored colleagues by shared workspaces, then prefer nearby floors.
/// This is a navigation suggestion only. No tenant assignments are inferred.
pub fn colleagues<'a>(
    building: &'a crate::model::building::Building,
    id: &str,
) -> Vec<&'a crate::model::building::Room> {
    let Some(source) = building.rooms.iter().find(|r| r.id == id) else {
        return vec![];
    };
    let paths = related(id);
    let mut ranked: Vec<_> = building
        .rooms
        .iter()
        .filter(|r| r.id != id)
        .filter_map(|r| {
            let overlap = related(&r.id).iter().filter(|p| paths.contains(p)).count();
            let direct = destination(&r.id).is_some_and(|p| paths.contains(&p));
            let score = overlap + usize::from(direct);
            (score > 0).then_some((std::cmp::Reverse(score), source.level.abs_diff(r.level), r))
        })
        .collect();
    ranked.sort_by_key(|(score, distance, room)| (*score, *distance, &room.agent));
    ranked
        .into_iter()
        .take(3)
        .map(|(_, _, room)| room)
        .collect()
}

use crate::model::activity::job_grants;

/// Only show job grants for the selected position, even if a broader page comes back.
pub fn toolkit_summary(
    binding: &str,
    page: serde_json::Value,
) -> Result<String, serde_json::Error> {
    let (items, more) = job_grants(page, binding)?;
    let mut grants = items
        .iter()
        .map(|g| {
            format!(
                "{} v{} · {}",
                g.toolkit_key, g.toolkit_version, g.effect_ceiling
            )
        })
        .collect::<Vec<_>>();
    grants.sort();
    grants.dedup();
    if grants.is_empty() {
        return Ok("No enabled toolkits for this job binding.".into());
    }
    let mut summary = grants
        .iter()
        .take(4)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    if grants.len() > 4 || more {
        summary.push_str("\nSee Tools for more grants.");
    }
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::destinations::screens;
    use crate::model::building::Building;

    #[test]
    fn guide_indexes_every_desk_and_prioritizes_local_primary_destinations() {
        let building = Building::load();
        let guide = workspace_guide(&building, 5);
        let covered: BTreeSet<_> = guide.iter().flat_map(|w| &w.desks).collect();
        assert_eq!(covered.len(), building.rooms.len());
        let approvals = guide.iter().find(|w| w.path == "/approvals").unwrap();
        assert_eq!(building.rooms[approvals.desks[0]].id, "op1");
        for workspace in guide {
            let mut related_only = false;
            for i in workspace.desks {
                let id = &building.rooms[i].id;
                if destination(id) == Some(workspace.path.as_str()) {
                    assert!(!related_only);
                } else {
                    assert!(related(id).contains(&workspace.path.as_str()));
                    related_only = true;
                }
            }
        }
    }

    #[test]
    fn only_enabled_job_toolkits_for_the_seat_are_shown() {
        let page = serde_json::json!({"items": [
            {"job_binding_id":"j","enabled":true,"toolkit_key":"docs","toolkit_version":2,"effect_ceiling":"read","credential_alias":"hidden"},
            {"job_binding_id":"k","enabled":true,"toolkit_key":"other","toolkit_version":1,"effect_ceiling":"write"},
            {"job_binding_id":"j","enabled":false,"toolkit_key":"off","toolkit_version":1,"effect_ceiling":"read"}
        ]});
        assert_eq!(toolkit_summary("j", page).unwrap(), "docs v2 · read");
        assert!(toolkit_summary("j", serde_json::json!({})).is_err());
    }

    #[test]
    fn every_authored_station_opens_a_working_catalog_destination() {
        let building = Building::load();
        let rooms: BTreeSet<_> = building.rooms.iter().map(|room| room.id.as_str()).collect();
        let bound_rooms: BTreeSet<_> = WORKSTATIONS.iter().map(|&(room, _)| room).collect();
        assert_eq!(
            bound_rooms.len(),
            WORKSTATIONS.len(),
            "duplicate station binding"
        );
        assert_eq!(
            rooms, bound_rooms,
            "station bindings must match the authored room codes"
        );

        let catalog = screens::load();
        for &(room, path) in WORKSTATIONS {
            let peers = colleagues(&building, room);
            assert!(!peers.is_empty() && peers.iter().all(|r| r.id != room));
            assert!(related(room).len() >= 3, "{room}");
            for &tool in related(room).iter().chain(&["/tools"]) {
                assert!(
                    catalog.iter().any(|s| s.path == tool
                        && (!s.read_specs().is_empty() || tool == "/storyboards")),
                    "{room}: {tool}"
                );
            }
            let (screen, parameters) = screens::match_path(&catalog, path)
                .unwrap_or_else(|| panic!("{room} has no catalog destination for {path}"));
            assert_eq!(screen.path, path, "{room} must use a literal catalog path");
            assert!(parameters.is_empty(), "{room} requires a tenant record ID");
            assert!(
                !screen.read_specs().is_empty() || screen.path == "/storyboards",
                "{room} must link to a working screen, rather than a static placeholder"
            );
        }
        assert_eq!(destination("op9"), Some("/"));
        assert_eq!(destination("it3"), Some("/operations"));
        assert_eq!(destination("project0"), Some("/boards"));
        assert_eq!(destination("unknown-room"), None);
    }
}
