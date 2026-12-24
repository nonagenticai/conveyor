//! Role roster and default-floor decisions (#3547 BGG.8).
//!
//! A role is a view preset, never a privilege (GEMBA-WALK-SPEC §3): the roster comes from the
//! tenant's departments and positions reads when the manifest grants them, and the default
//! floor comes from the authored room carrying that role or department.

use serde_json::Value;

use super::building::Building;

fn rows(value: &Value) -> Vec<&Value> {
    if let Some(items) = value.get("items").and_then(Value::as_array) {
        return items.iter().collect();
    }
    if let Some(array) = value.as_array() {
        return array.iter().collect();
    }
    Vec::new()
}

fn collect(value: &Value, field: &str, names: &mut Vec<String>) {
    for row in rows(value) {
        if let Some(text) = row.get(field).and_then(Value::as_str) {
            let trimmed = text.trim();
            if !trimmed.is_empty() && !names.iter().any(|name| name.eq_ignore_ascii_case(trimmed)) {
                names.push(trimmed.to_string());
            }
        }
    }
}

/// The configured roster from `departments.list` (names) and `positions.list` (titles), in
/// server order with case-insensitive duplicates removed.
pub fn roster(departments: &Value, positions: &Value) -> Vec<String> {
    let mut names = Vec::new();
    collect(departments, "name", &mut names);
    collect(positions, "title", &mut names);
    names
}

/// The authored floor that carries this role or department name, case-insensitively.
pub fn default_floor(building: &Building, role: &str) -> Option<u32> {
    let wanted = role.trim().to_lowercase();
    if wanted.is_empty() {
        return None;
    }
    building
        .rooms
        .iter()
        .find(|room| {
            room.role.trim().to_lowercase() == wanted || room.dept.trim().to_lowercase() == wanted
        })
        .map(|room| room.level)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_roster_merges_departments_and_positions_without_duplicates() {
        let departments = json!([
            {"id": "d1", "name": "Operations"},
            {"id": "d2", "name": "  "},
            {"id": "d3", "name": "Change"}
        ]);
        let positions = json!({"items": [
            {"id": "p1", "title": "operations"},
            {"id": "p2", "title": "Analyst"},
            {"id": "p3", "title": ""}
        ]});
        assert_eq!(
            roster(&departments, &positions),
            vec!["Operations", "Change", "Analyst"]
        );
    }

    #[test]
    fn an_unreadable_roster_is_empty_not_an_error() {
        assert!(roster(&json!({}), &json!(null)).is_empty());
    }

    #[test]
    fn the_default_floor_matches_an_authored_role_or_department() {
        let building = Building::load();
        let room = building.rooms.first().expect("the seed carries rooms");
        assert_eq!(default_floor(&building, &room.role), Some(room.level));
        if !room.dept.is_empty() {
            assert_eq!(default_floor(&building, &room.dept), Some(room.level));
        }
        assert_eq!(default_floor(&building, "no-such-role-anywhere"), None);
        assert_eq!(default_floor(&building, "  "), None);
    }
}
