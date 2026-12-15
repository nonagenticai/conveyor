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

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::destinations::screens;
    use crate::model::building::Building;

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
