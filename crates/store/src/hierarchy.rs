//! The derived programme hierarchy: tranche → project → work package.
//!
//! The snapshot publishes one read model of the programme hierarchy at `msp.hierarchy` (schema
//! `programme-hierarchy/v1`). It groups the snapshot's projects under their tranche and lists
//! each project's work packages from `wbs_node(kind='work_package')`, so the studio, the app and
//! any future client read the same tree instead of re-deriving it from `project.meta.tranche`,
//! `msp.tranches`, `msp.wbs_nodes` and `work.progress` themselves.
//!
//! **Tranche placement is a resolution, with the source named.** An active
//! `project_tranche_membership` row wins (`membership`); otherwise the project's `tranche_id`
//! column (`tranche_id`); otherwise the legacy `project.meta.tranche` number matched to a tranche
//! of the same programme (`meta`); otherwise the project is unassigned (`none`). When a
//! membership exists and a legacy reference disagrees with it, `membership_disagreement` is true
//! and the membership still decides; the legacy value is never silently trusted over the row.
//!
//! **Work packages are WBS rows, not guesses.** Only `wbs_node` rows whose `kind` is
//! `work_package` appear in a project's list and counts; a project with none reports the
//! `no_work_packages` gap, zero counts and `progress: null` — never an invented percentage.
//! `progress` is the `work.progress.project` entry for the project id when the project has work
//! packages, and `null` when it has none (or the entry is absent).
//!
//! Every list is deterministic: tranches by number (then programme and id), projects as a map
//! keyed by id, a tranche's project references by key then id, work packages by position then id.

use std::collections::{BTreeMap, HashMap};

use serde_json::{Value, json};

/// The schema tag published on `msp.hierarchy`.
pub const HIERARCHY_SCHEMA: &str = "programme-hierarchy/v1";

/// A project reference: `(key, id, {"id", "key"})`, sorted by key then id.
type ProjectRef = (String, String, Value);

/// Build `msp.hierarchy` from the snapshot's already-loaded rows.
///
/// `projects` are the bound project rows (each carrying `id`, `key`, `name`, `status`,
/// `programme_id`, `tranche_id` and `meta`), `tranches` the `programme_tranche` rows,
/// `project_tranche_memberships` the active (`effective_to IS NULL`) membership rows, `wbs_nodes`
/// the project WBS rows and `progress` the derived `work.progress` section. No tenant row outside
/// those slices is read.
pub fn programme_hierarchy(
    projects: &Value,
    tranches: &Value,
    project_tranche_memberships: &Value,
    wbs_nodes: &Value,
    progress: &Value,
) -> Value {
    let tranche_rows = array(tranches);
    let mut tranche_by_id: HashMap<String, &Value> = HashMap::new();
    let mut tranche_by_placement: HashMap<(String, i64), String> = HashMap::new();
    for row in tranche_rows {
        let Some(id) = text(row, "id") else {
            continue;
        };
        tranche_by_id.insert(id.to_owned(), row);
        if let (Some(programme), Some(number)) = (text(row, "programme_id"), tranche_number(row)) {
            tranche_by_placement
                .entry((programme.to_owned(), number))
                .and_modify(|existing| {
                    if id < existing.as_str() {
                        *existing = id.to_owned();
                    }
                })
                .or_insert_with(|| id.to_owned());
        }
    }

    let mut membership_by_project: HashMap<String, String> = HashMap::new();
    for row in array(project_tranche_memberships) {
        if let (Some(project_id), Some(tranche_id)) =
            (text(row, "project_id"), text(row, "tranche_id"))
            && !tranche_id.is_empty()
        {
            membership_by_project.insert(project_id.to_owned(), tranche_id.to_owned());
        }
    }

    let mut work_packages_by_project: HashMap<String, Vec<&Value>> = HashMap::new();
    for node in array(wbs_nodes) {
        if text(node, "kind") != Some("work_package") {
            continue;
        }
        let Some(project_id) = text(node, "project_id") else {
            continue;
        };
        work_packages_by_project
            .entry(project_id.to_owned())
            .or_default()
            .push(node);
    }

    let progress_projects = progress.get("project");

    let mut project_entries: BTreeMap<String, Value> = BTreeMap::new();
    let mut tranche_project_refs: HashMap<String, Vec<ProjectRef>> = HashMap::new();
    let mut unassigned_refs: Vec<ProjectRef> = Vec::new();
    let mut project_count: u64 = 0;
    let mut work_package_count: u64 = 0;
    let mut projects_without_tranche: u64 = 0;
    let mut projects_without_work_packages: u64 = 0;
    let mut tranche_membership_disagreements: u64 = 0;

    for project in array(projects) {
        let Some(project_id) = text(project, "id") else {
            continue;
        };
        project_count += 1;
        let programme_id = text(project, "programme_id");
        let legacy_tranche_id = text(project, "tranche_id").filter(|id| !id.is_empty());
        let meta_tranche = project
            .get("meta")
            .and_then(|meta| meta.get("tranche"))
            .and_then(parse_number);
        let membership = membership_by_project.get(project_id).map(String::as_str);

        let (tranche_id, tranche_source, disagreement) = if let Some(membership) = membership {
            let resolved_number = tranche_by_id
                .get(membership)
                .copied()
                .and_then(tranche_number);
            let mut disagreement = false;
            if legacy_tranche_id.is_some_and(|legacy| legacy != membership) {
                disagreement = true;
            }
            if meta_tranche.is_some_and(|number| resolved_number != Some(number)) {
                disagreement = true;
            }
            let resolved = if tranche_by_id.contains_key(membership) {
                Some(membership.to_owned())
            } else {
                None
            };
            (resolved, "membership", disagreement)
        } else if let Some(legacy) = legacy_tranche_id
            && tranche_by_id.contains_key(legacy)
        {
            (Some(legacy.to_owned()), "tranche_id", false)
        } else if let (Some(programme), Some(number)) = (programme_id, meta_tranche)
            && let Some(resolved) = tranche_by_placement.get(&(programme.to_owned(), number))
        {
            (Some(resolved.clone()), "meta", false)
        } else {
            (None, "none", false)
        };

        let tranche_row = tranche_id
            .as_deref()
            .and_then(|id| tranche_by_id.get(id).copied());
        let tranche_number_value = tranche_row
            .and_then(|row| row.get("number"))
            .cloned()
            .unwrap_or(Value::Null);

        let mut nodes = work_packages_by_project
            .remove(project_id)
            .unwrap_or_default();
        nodes.sort_by(|a, b| {
            position(a)
                .total_cmp(&position(b))
                .then_with(|| text(a, "id").unwrap_or("").cmp(text(b, "id").unwrap_or("")))
        });
        let total = nodes.len() as u64;
        work_package_count += total;
        let mut accepted = 0u64;
        let mut open = 0u64;
        let mut cancelled = 0u64;
        let mut work_packages_json: Vec<Value> = Vec::with_capacity(nodes.len());
        for node in nodes {
            match text(node, "status") {
                Some("accepted") => accepted += 1,
                Some("open") => open += 1,
                Some("cancelled") => cancelled += 1,
                _ => {}
            }
            work_packages_json.push(json!({
                "id": node.get("id").cloned().unwrap_or(Value::Null),
                "title": node.get("title").cloned().unwrap_or(Value::Null),
                "status": node.get("status").cloned().unwrap_or(Value::Null),
                "card_id": node.get("card_id").cloned().unwrap_or(Value::Null),
                "kind": node.get("kind").cloned().unwrap_or(Value::Null),
            }));
        }

        let progress_entry = if total == 0 {
            Value::Null
        } else {
            progress_projects
                .and_then(|map| map.get(project_id))
                .cloned()
                .unwrap_or(Value::Null)
        };

        let mut gaps: Vec<&str> = Vec::new();
        if programme_id.is_none() {
            gaps.push("no_programme");
        }
        if tranche_id.is_none() {
            gaps.push("no_tranche");
        }
        if total == 0 {
            gaps.push("no_work_packages");
        }
        if disagreement {
            gaps.push("tranche_membership_disagreement");
        }

        let project_key = text(project, "key").unwrap_or("");
        if let Some(tranche) = tranche_id.as_deref() {
            tranche_project_refs
                .entry(tranche.to_owned())
                .or_default()
                .push((
                    project_key.to_owned(),
                    project_id.to_owned(),
                    project_ref(project),
                ));
        } else {
            projects_without_tranche += 1;
            unassigned_refs.push((
                project_key.to_owned(),
                project_id.to_owned(),
                project_ref(project),
            ));
        }
        if total == 0 {
            projects_without_work_packages += 1;
        }
        if disagreement {
            tranche_membership_disagreements += 1;
        }

        project_entries.insert(
            project_id.to_owned(),
            json!({
                "id": project.get("id").cloned().unwrap_or(Value::Null),
                "key": project.get("key").cloned().unwrap_or(Value::Null),
                "name": project.get("name").cloned().unwrap_or(Value::Null),
                "status": project.get("status").cloned().unwrap_or(Value::Null),
                "programme_id": project.get("programme_id").cloned().unwrap_or(Value::Null),
                "tranche_id": tranche_id.map(Value::String).unwrap_or(Value::Null),
                "tranche_number": tranche_number_value,
                "tranche_source": tranche_source,
                "membership_disagreement": disagreement,
                "work_packages": work_packages_json,
                "work_package_counts": {
                    "accepted": accepted,
                    "open": open,
                    "cancelled": cancelled,
                    "total": total,
                },
                "progress": progress_entry,
                "gaps": gaps,
            }),
        );
    }

    let mut ordered: Vec<&Value> = tranche_rows.iter().collect();
    ordered.sort_by(|a, b| {
        tranche_number(a)
            .cmp(&tranche_number(b))
            .then_with(|| {
                text(a, "programme_id")
                    .unwrap_or("")
                    .cmp(text(b, "programme_id").unwrap_or(""))
            })
            .then_with(|| text(a, "id").unwrap_or("").cmp(text(b, "id").unwrap_or("")))
    });
    let mut tranche_entries: Vec<Value> = Vec::with_capacity(ordered.len());
    for tranche in ordered {
        let Some(id) = text(tranche, "id") else {
            continue;
        };
        let refs = sorted_project_refs(tranche_project_refs.remove(id).unwrap_or_default());
        let ref_count = refs.len();
        tranche_entries.push(json!({
            "id": tranche.get("id").cloned().unwrap_or(Value::Null),
            "number": tranche.get("number").cloned().unwrap_or(Value::Null),
            "name": tranche.get("name").cloned().unwrap_or(Value::Null),
            "state": tranche.get("state").cloned().unwrap_or(Value::Null),
            "programme_id": tranche.get("programme_id").cloned().unwrap_or(Value::Null),
            "review_at": tranche.get("review_at").cloned().unwrap_or(Value::Null),
            "project_count": ref_count,
            "projects": refs,
        }));
    }
    let tranche_count = tranche_entries.len();
    let unassigned_refs = sorted_project_refs(unassigned_refs);
    let unassigned_projects_count = unassigned_refs.len();

    json!({
        "schema": HIERARCHY_SCHEMA,
        "tranches": tranche_entries,
        "unassigned": {
            "project_count": unassigned_projects_count,
            "projects": unassigned_refs,
        },
        "projects": project_entries,
        "tranche_count": tranche_count,
        "project_count": project_count,
        "work_package_count": work_package_count,
        "projects_without_tranche": projects_without_tranche,
        "projects_without_work_packages": projects_without_work_packages,
        "tranche_membership_disagreements": tranche_membership_disagreements,
        "unassigned_projects_count": unassigned_projects_count,
    })
}

fn array(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or(&[])
}

fn text<'a>(row: &'a Value, key: &str) -> Option<&'a str> {
    row.get(key).and_then(Value::as_str)
}

fn parse_number(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .or_else(|| value.as_u64().and_then(|n| i64::try_from(n).ok()))
        .or_else(|| {
            value
                .as_str()
                .and_then(|text| text.trim().parse::<i64>().ok())
        })
}

fn tranche_number(row: &Value) -> Option<i64> {
    row.get("number").and_then(parse_number)
}

fn position(node: &Value) -> f64 {
    node.get("position").and_then(Value::as_f64).unwrap_or(0.0)
}

fn project_ref(project: &Value) -> Value {
    json!({
        "id": project.get("id").cloned().unwrap_or(Value::Null),
        "key": project.get("key").cloned().unwrap_or(Value::Null),
    })
}

fn sorted_project_refs(mut refs: Vec<ProjectRef>) -> Vec<Value> {
    refs.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    refs.into_iter().map(|(_, _, value)| value).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tranche(id: &str, programme: &str, number: i64, name: &str) -> Value {
        json!({
            "id": id,
            "programme_id": programme,
            "number": number,
            "name": name,
            "state": "planned",
            "review_at": "2026-12-31T00:00:00Z",
        })
    }

    fn project(
        id: &str,
        key: &str,
        programme: Option<&str>,
        tranche_id: Option<&str>,
        meta_tranche: Option<i64>,
    ) -> Value {
        let meta = match meta_tranche {
            Some(number) => json!({"tranche": number}),
            None => json!({}),
        };
        json!({
            "id": id,
            "key": key,
            "name": format!("Project {key}"),
            "status": "active",
            "programme_id": programme,
            "tranche_id": tranche_id,
            "meta": meta,
        })
    }

    fn node(
        id: &str,
        project_id: &str,
        position: f64,
        kind: &str,
        title: &str,
        status: &str,
        card_id: Option<&str>,
    ) -> Value {
        json!({
            "id": id,
            "project_id": project_id,
            "position": position,
            "kind": kind,
            "title": title,
            "status": status,
            "card_id": card_id,
        })
    }

    fn membership(project_id: &str, tranche_id: &str) -> Value {
        json!({"project_id": project_id, "tranche_id": tranche_id})
    }

    fn empty_progress() -> Value {
        json!({"portfolio": {}, "programme": {}, "tranche": {}, "project": {}, "card": {}})
    }

    fn gap_codes(project: &Value) -> Vec<&str> {
        project["gaps"]
            .as_array()
            .expect("gaps array")
            .iter()
            .filter_map(Value::as_str)
            .collect()
    }

    #[test]
    fn membership_wins_over_stale_legacy_tranche_and_flags_disagreement() {
        let tranches = json!([
            tranche("t2", "prg", 2, "Tranche two"),
            tranche("t1", "prg", 1, "Tranche one"),
        ]);
        let projects = json!([
            project("p1", "P-1", Some("prg"), Some("t1"), Some(1)),
            project("p2", "P-2", Some("prg"), Some("t2"), Some(2)),
        ]);
        let memberships = json!([membership("p1", "t2"), membership("p2", "t2")]);

        let out = programme_hierarchy(
            &projects,
            &tranches,
            &memberships,
            &json!([]),
            &empty_progress(),
        );

        assert_eq!(out["schema"], json!(HIERARCHY_SCHEMA));
        let p1 = &out["projects"]["p1"];
        assert_eq!(p1["tranche_id"], json!("t2"));
        assert_eq!(p1["tranche_number"], json!(2));
        assert_eq!(p1["tranche_source"], json!("membership"));
        assert_eq!(p1["membership_disagreement"], json!(true));
        assert!(gap_codes(p1).contains(&"tranche_membership_disagreement"));

        let p2 = &out["projects"]["p2"];
        assert_eq!(p2["tranche_id"], json!("t2"));
        assert_eq!(p2["membership_disagreement"], json!(false));
        assert!(!gap_codes(p2).contains(&"tranche_membership_disagreement"));

        assert_eq!(out["tranche_membership_disagreements"], json!(1));
        let listed = out["tranches"].as_array().expect("tranche list");
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0]["id"], json!("t1"), "ordered by number");
        assert_eq!(listed[0]["project_count"], json!(0));
        assert_eq!(listed[1]["id"], json!("t2"));
        assert_eq!(listed[1]["project_count"], json!(2));
        let refs = listed[1]["projects"].as_array().expect("project refs");
        assert_eq!(refs.len(), 2);
        assert_eq!(refs[0]["key"], json!("P-1"));
        assert_eq!(refs[1]["key"], json!("P-2"));
    }

    #[test]
    fn placement_sources_and_unassigned_bucket() {
        let tranches = json!([
            tranche("t1", "prg", 1, "Tranche one"),
            tranche("t2", "prg", 2, "Tranche two"),
        ]);
        let projects = json!([
            project("p1", "P-1", Some("prg"), Some("t1"), None),
            project("p2", "P-2", Some("prg"), None, Some(2)),
            project("p3", "P-3", Some("prg"), None, Some(99)),
            project("p4", "P-4", Some("prg"), None, None),
            project("p5", "P-5", Some("other"), None, Some(1)),
        ]);

        let out = programme_hierarchy(
            &projects,
            &tranches,
            &json!([]),
            &json!([]),
            &empty_progress(),
        );

        assert_eq!(out["projects"]["p1"]["tranche_id"], json!("t1"));
        assert_eq!(out["projects"]["p1"]["tranche_source"], json!("tranche_id"));
        assert_eq!(out["projects"]["p1"]["tranche_number"], json!(1));

        assert_eq!(out["projects"]["p2"]["tranche_id"], json!("t2"));
        assert_eq!(out["projects"]["p2"]["tranche_source"], json!("meta"));
        assert_eq!(out["projects"]["p2"]["tranche_number"], json!(2));

        for id in ["p3", "p4", "p5"] {
            let entry = &out["projects"][id];
            assert!(entry["tranche_id"].is_null(), "{id}: {entry}");
            assert_eq!(entry["tranche_source"], json!("none"));
            assert!(gap_codes(entry).contains(&"no_tranche"));
        }
        assert_eq!(out["projects_without_tranche"], json!(3));
        assert_eq!(out["unassigned_projects_count"], json!(3));
        let unassigned = &out["unassigned"];
        assert_eq!(unassigned["project_count"], json!(3));
        let keys: Vec<&str> = unassigned["projects"]
            .as_array()
            .expect("unassigned projects")
            .iter()
            .filter_map(|row| row["key"].as_str())
            .collect();
        assert_eq!(keys, vec!["P-3", "P-4", "P-5"]);
        let tranches_out = out["tranches"].as_array().expect("tranches");
        assert_eq!(tranches_out[0]["project_count"], json!(1));
        assert_eq!(tranches_out[1]["project_count"], json!(1));
    }

    #[test]
    fn only_work_package_nodes_are_listed_and_counted_by_status() {
        let tranches = json!([tranche("t1", "prg", 1, "Tranche one")]);
        let projects = json!([
            project("p1", "P-1", Some("prg"), Some("t1"), None),
            project("p2", "P-2", Some("prg"), Some("t1"), None),
        ]);
        let wbs = json!([
            node("n1", "p1", 1.0, "work_package", "A", "open", Some("c1")),
            node("n2", "p1", 0.0, "work_package", "B", "accepted", None),
            node(
                "n3",
                "p1",
                2.0,
                "work_package",
                "C",
                "cancelled",
                Some("c3")
            ),
            node("n4", "p1", 3.0, "phase", "Phase", "open", None),
            node("n5", "p1", 4.0, "deliverable", "Deliverable", "open", None),
            node("n6", "p1", 5.0, "milestone", "Milestone", "open", None),
            node("n7", "p2", 0.0, "work_package", "Other", "open", None),
        ]);

        let out = programme_hierarchy(&projects, &tranches, &json!([]), &wbs, &empty_progress());

        let p1 = &out["projects"]["p1"];
        let list = p1["work_packages"].as_array().expect("work packages");
        assert_eq!(list.len(), 3);
        let ids: Vec<&str> = list.iter().filter_map(|row| row["id"].as_str()).collect();
        assert_eq!(ids, vec!["n2", "n1", "n3"], "ordered by position");
        assert_eq!(list[0]["kind"], json!("work_package"));
        assert_eq!(list[0]["status"], json!("accepted"));
        assert!(list[0]["card_id"].is_null());
        assert_eq!(list[1]["card_id"], json!("c1"));
        assert_eq!(
            p1["work_package_counts"],
            json!({"accepted": 1, "open": 1, "cancelled": 1, "total": 3})
        );
        assert!(!gap_codes(p1).contains(&"no_work_packages"));
        assert_eq!(
            out["projects"]["p2"]["work_package_counts"]["total"],
            json!(1)
        );
        assert_eq!(out["work_package_count"], json!(4));
    }

    #[test]
    fn a_project_without_work_packages_reports_the_gap_and_no_progress() {
        let tranches = json!([tranche("t1", "prg", 1, "Tranche one")]);
        let projects = json!([
            project("p1", "P-1", Some("prg"), Some("t1"), None),
            project("p2", "P-2", Some("prg"), Some("t1"), None),
        ]);
        let wbs = json!([
            node("n1", "p1", 0.0, "phase", "Phase only", "open", None),
            node("n2", "p2", 0.0, "work_package", "WP", "open", None),
        ]);
        let progress = json!({
            "project": {
                "p1": {"done": 0, "total": 0, "state": "empty"},
                "p2": {"done": 1, "total": 2, "state": "in_progress"},
            }
        });

        let out = programme_hierarchy(&projects, &tranches, &json!([]), &wbs, &progress);

        let p1 = &out["projects"]["p1"];
        assert_eq!(p1["work_packages"], json!([]));
        assert_eq!(p1["work_package_counts"]["total"], json!(0));
        assert!(p1["progress"].is_null());
        assert!(gap_codes(p1).contains(&"no_work_packages"));
        assert_eq!(out["projects_without_work_packages"], json!(1));

        let p2 = &out["projects"]["p2"];
        assert_eq!(
            p2["progress"],
            json!({"done": 1, "total": 2, "state": "in_progress"})
        );
        assert!(!gap_codes(p2).contains(&"no_work_packages"));
    }

    #[test]
    fn ordering_is_deterministic_regardless_of_input_order() {
        let progress = json!({"project": {"p1": {"done": 1, "total": 2, "state": "in_progress"}}});

        let tranches_a = json!([
            tranche("t2", "prg", 2, "Tranche two"),
            tranche("t1", "prg", 1, "Tranche one"),
        ]);
        let projects_a = json!([
            project("p2", "P-2", Some("prg"), None, None),
            project("p1", "P-1", Some("prg"), Some("t1"), None),
        ]);
        let memberships_a = json!([membership("p2", "t2"), membership("p1", "t1")]);
        let wbs_a = json!([
            node("n2", "p1", 2.0, "work_package", "Second", "open", None),
            node("n1", "p1", 0.0, "work_package", "First", "accepted", None),
        ]);
        let first =
            programme_hierarchy(&projects_a, &tranches_a, &memberships_a, &wbs_a, &progress);

        let tranches_b = json!([
            tranche("t1", "prg", 1, "Tranche one"),
            tranche("t2", "prg", 2, "Tranche two"),
        ]);
        let projects_b = json!([
            project("p1", "P-1", Some("prg"), Some("t1"), None),
            project("p2", "P-2", Some("prg"), None, None),
        ]);
        let memberships_b = json!([membership("p1", "t1"), membership("p2", "t2")]);
        let wbs_b = json!([
            node("n1", "p1", 0.0, "work_package", "First", "accepted", None),
            node("n2", "p1", 2.0, "work_package", "Second", "open", None),
        ]);
        let second =
            programme_hierarchy(&projects_b, &tranches_b, &memberships_b, &wbs_b, &progress);

        assert_eq!(first, second);
        let tranches = first["tranches"].as_array().expect("tranches");
        assert_eq!(tranches[0]["id"], json!("t1"));
        assert_eq!(tranches[1]["id"], json!("t2"));
        let wp_ids: Vec<&str> = first["projects"]["p1"]["work_packages"]
            .as_array()
            .expect("work packages")
            .iter()
            .filter_map(|row| row["id"].as_str())
            .collect();
        assert_eq!(wp_ids, vec!["n1", "n2"]);
        let keys: Vec<&str> = tranches[0]["projects"]
            .as_array()
            .expect("projects")
            .iter()
            .filter_map(|row| row["key"].as_str())
            .collect();
        assert_eq!(keys, vec!["P-1"]);
    }
}
