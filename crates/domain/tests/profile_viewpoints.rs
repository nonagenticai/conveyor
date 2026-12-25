//! conveyor#3162 (C-U7) — every strategy-architect key resolves to profile kinds, and its seed
//! kind is annotated truthfully.
//!
//! The `archimate-modeller` skill's `### Viewpoints` tables are the authored viewpoint pack
//! (C-U7 `arch-skill-3`). Each of the five strategy-architect keys must carry a viewpoint and an
//! edge set, and every edge kind it names must be one of the profile's 11 relationship kinds in
//! `crates/domain/src/profile/archimate.rs`. Three of the five are not seeded diagrams and the
//! skill carries an explicit annotation line for each: `stakeholder_map` is a seeded matrix
//! (a/psa, not a diagram), `driver_goal_objective` is a seeded catalog (a/psa, not a diagram),
//! and `value_stream_map` is not seeded (no `artifact_type` row; `value_stream_stages` is the
//! seeded value-stream diagram key). The test reads the skill at test time so a drifted table or
//! a missing annotation fails here instead of in a session that follows it.
//!
//! The `### Viewpoints — standard catalogue` table must name all 25 ArchiMate 3.2 registry
//! viewpoints (ids and names), list only profile element kinds as allowed concepts, map every
//! row to its seeded conveyor diagram key (the 13 new keys seeded 2026-12-23), and keep every
//! authored edge cell matrix-legal under `relationship_allowed`. The 13 newly mapped rows carry
//! spec-grounded edge rows from the ArchiMate 3.2 specification viewpoint descriptions; the 12
//! earlier mapped rows keep the registry `allowed_relationships: []` profile-matrix rule.

use std::fs;
use std::path::{Path, PathBuf};

use conveyor_domain::profile::RelationshipRule;
use conveyor_domain::profile::archimate::{
    ELEMENT_KINDS, RELATIONSHIP_KINDS, relationship_allowed,
};

const VIEWPOINT_KEYS: [&str; 5] = [
    "stakeholder_map",
    "driver_goal_objective",
    "business_capability_map",
    "value_stream_map",
    "benefits_diagram",
];

/// The 25 ArchiMate 3.2 registry viewpoints (`archimate-3.2/archi-5.10.0`), id and name.
const STANDARD_VIEWPOINTS: [(&str, &str); 25] = [
    ("organization", "Organization"),
    (
        "business_process_cooperation",
        "Business Process Cooperation",
    ),
    ("product", "Product"),
    ("application_cooperation", "Application Cooperation"),
    ("application_structure", "Application Structure"),
    ("application_usage", "Application Usage"),
    ("implementation_deployment", "Implementation and Deployment"),
    ("technology", "Technology"),
    ("technology_usage", "Technology Usage"),
    ("information_structure", "Information Structure"),
    ("service_realization", "Service Realization"),
    ("physical", "Physical"),
    ("stakeholder", "Stakeholder"),
    ("goal_realization", "Goal Realization"),
    ("requirements_realization", "Requirements Realization"),
    ("motivation", "Motivation"),
    ("strategy", "Strategy"),
    ("capability", "Capability Map"),
    ("value_stream", "Value Stream"),
    ("outcome_realization", "Outcome Realization"),
    ("resource", "Resource Map"),
    ("project", "Project"),
    ("migration", "Migration"),
    ("implementation_migration", "Implementation and Migration"),
    ("layered", "Layered"),
];

/// The exact backticked tokens each standard viewpoint row carries in the
/// `Conveyor diagram key / viewpoint row` column: one seeded diagram key per row, except the
/// multi-key rows and the `value_stream` row that also names the unseeded `value_stream_map`
/// and the `artifact_type` term of its annotation.
const STANDARD_VIEWPOINT_KEYS: [(&str, &[&str]); 25] = [
    ("organization", &["organization"]),
    (
        "business_process_cooperation",
        &["business_process_cooperation"],
    ),
    ("product", &["product"]),
    ("application_cooperation", &["application_cooperation"]),
    ("application_structure", &["application_structure"]),
    ("application_usage", &["application_usage"]),
    ("implementation_deployment", &["environments_locations"]),
    (
        "technology",
        &["platform_decomposition", "software_distribution"],
    ),
    ("technology_usage", &["processing"]),
    (
        "information_structure",
        &["conceptual_data", "logical_data", "data_dissemination"],
    ),
    ("service_realization", &["service_realization"]),
    ("physical", &["physical"]),
    ("stakeholder", &["stakeholder_map"]),
    ("goal_realization", &["driver_goal_objective"]),
    ("requirements_realization", &["requirements_realization"]),
    (
        "motivation",
        &["principle_derivation", "principle_realization"],
    ),
    ("strategy", &["strategy"]),
    ("capability", &["business_capability_map"]),
    (
        "value_stream",
        &["value_stream_stages", "value_stream_map", "artifact_type"],
    ),
    ("outcome_realization", &["outcome_realization"]),
    ("resource", &["resource"]),
    ("project", &["project_context_diagram"]),
    ("migration", &["application_migration"]),
    (
        "implementation_migration",
        &["application_migration", "process_application_realization"],
    ),
    ("layered", &["layered"]),
];

/// The 13 standard viewpoints whose edge cells carry authored, spec-grounded edge rows
/// (seeded 2026-12-23); the other 12 reuse their mapped keys' authored edge rows or the
/// registry `allowed_relationships: []` profile-matrix rule.
const AUTHORED_STANDARD_VIEWPOINTS: [&str; 13] = [
    "organization",
    "business_process_cooperation",
    "product",
    "application_cooperation",
    "application_structure",
    "application_usage",
    "service_realization",
    "physical",
    "requirements_realization",
    "strategy",
    "outcome_realization",
    "resource",
    "layered",
];

fn skill_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.claude/skills/archimate-modeller/SKILL.md")
}

/// The first pipe-delimited cell of a Markdown table row.
fn first_cell(line: &str) -> Option<&str> {
    let line = line.trim();
    let rest = line.strip_prefix('|')?;
    let end = rest.find('|')?;
    Some(rest[..end].trim())
}

/// The second pipe-delimited cell of a Markdown table row.
fn second_cell(line: &str) -> Option<&str> {
    let line = line.trim();
    let rest = line.strip_prefix('|')?;
    let end = rest.find('|')?;
    let after = &rest[end + 1..];
    let end2 = after.find('|')?;
    Some(after[..end2].trim())
}

/// The pipe-delimited cells of a Markdown table row; Markdown-escaped `\|` stays inside its
/// cell so endpoint alternatives do not split the standard catalogue row.
fn row_cells(line: &str) -> Vec<&str> {
    let trimmed = line.trim();
    let body = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let body = body.strip_suffix('|').unwrap_or(body);
    let bytes = body.as_bytes();
    let mut cells = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\\' && index + 1 < bytes.len() && bytes[index + 1] == b'|' {
            index += 2;
            continue;
        }
        if bytes[index] == b'|' {
            cells.push(body[start..index].trim());
            start = index + 1;
        }
        index += 1;
    }
    cells.push(body[start..].trim());
    cells
}

/// The backticked tokens inside one table cell.
fn backticked_tokens(cell: &str) -> Vec<&str> {
    cell.split('`')
        .enumerate()
        .filter(|(index, _)| index % 2 == 1)
        .map(|(_, part)| part)
        .collect()
}

/// The standard-viewpoint catalogue rows under `### Viewpoints — standard catalogue`.
fn standard_catalogue_rows(text: &str) -> Vec<Vec<&str>> {
    let mut rows = Vec::new();
    let mut in_section = false;
    for line in text.lines() {
        if line.starts_with("### ") {
            in_section = line
                .trim_start()
                .starts_with("### Viewpoints — standard catalogue");
            continue;
        }
        if !in_section {
            continue;
        }
        if line.starts_with("## ") {
            break;
        }
        let trimmed = line.trim();
        if !trimmed.starts_with('|') || trimmed.starts_with("|---") {
            continue;
        }
        let cells = row_cells(trimmed);
        if cells.first().is_some_and(|cell| cell.starts_with('`')) {
            rows.push(cells);
        }
    }
    rows
}

/// Every `-[kind]->` kind named in an edges cell.
fn edge_kinds(cell: &str) -> Vec<String> {
    let mut kinds = Vec::new();
    let mut rest = cell;
    while let Some(start) = rest.find("-[") {
        let after = &rest[start + 2..];
        match after.find("]->") {
            Some(end) => {
                kinds.push(after[..end].trim().to_owned());
                rest = &after[end + 3..];
            }
            None => break,
        }
    }
    kinds
}

/// One `source -[kind]-> target` segment of an edges cell, with `|` alternatives expanded.
struct ParsedEdge {
    sources: Vec<String>,
    kind: String,
    targets: Vec<String>,
}

/// Every `;`-separated segment of an edges cell parsed into its endpoints and kind. A segment
/// that does not match `X -[kind]-> Y` is reported rather than skipped, so a malformed edge cannot
/// pass the endpoint checks by being unparseable.
fn parse_edges(cell: &str) -> (Vec<ParsedEdge>, Vec<String>) {
    let mut edges = Vec::new();
    let mut problems = Vec::new();
    // A table cell arrives with a trailing `|` delimiter from `edge_cell`; drop it, and treat
    // the Markdown-escaped `\|` separators inside the cell as alternative endpoints.
    let cell = cell.trim();
    let cell = cell.strip_suffix('|').unwrap_or(cell).trim_end();
    for raw in cell.split(';') {
        let segment = raw.trim().trim_matches('`').trim();
        if segment.is_empty() {
            continue;
        }
        let Some((left, rest)) = segment.split_once(" -[") else {
            problems.push(format!("unparseable edge segment `{segment}`"));
            continue;
        };
        let Some((kind, right)) = rest.split_once("]-> ") else {
            problems.push(format!("unparseable edge segment `{segment}`"));
            continue;
        };
        let split = |side: &str| -> Vec<String> {
            side.replace("\\|", "|")
                .split('|')
                .map(|part| part.trim().to_owned())
                .filter(|part| !part.is_empty())
                .collect()
        };
        let sources = split(left);
        let targets = split(right);
        if sources.is_empty() || targets.is_empty() {
            problems.push(format!("edge segment `{segment}` names no endpoint"));
            continue;
        }
        edges.push(ParsedEdge {
            sources,
            kind: kind.trim().to_owned(),
            targets,
        });
    }
    (edges, problems)
}

/// Endpoint legality for one viewpoint edge cell: every endpoint is one of the profile's
/// `ELEMENT_KINDS`, every kind is a profile relationship kind, `SameLayer` structural edges join
/// two elements of one layer and a `Kinds` rule is honoured when the profile carries one.
fn endpoint_problems(key: &str, cell: &str) -> Vec<String> {
    let (edges, parse_problems) = parse_edges(cell);
    let mut problems: Vec<String> = parse_problems
        .into_iter()
        .map(|problem| format!("{key}: {problem}"))
        .collect();
    for edge in edges {
        let relation = match RELATIONSHIP_KINDS.iter().find(|r| r.kind == edge.kind) {
            Some(relation) => relation,
            None => {
                problems.push(format!(
                    "{key}: edge kind `{}` is not one of the 11 profile kinds",
                    edge.kind
                ));
                continue;
            }
        };
        let label = format!(
            "{} -[{}]-> {}",
            edge.sources.join("|"),
            edge.kind,
            edge.targets.join("|")
        );
        let mut layers = Vec::new();
        for token in edge.sources.iter().chain(edge.targets.iter()) {
            match ELEMENT_KINDS.iter().find(|element| element.kind == token) {
                Some(element) => layers.push(element.layer),
                None => problems.push(format!(
                    "{key}: edge `{label}` names `{token}`, which is not a profile element kind"
                )),
            }
        }
        match relation.rule {
            RelationshipRule::SameLayer => {
                let known: Vec<_> = layers.iter().flatten().copied().collect();
                if known.len() == layers.len() && known.windows(2).any(|pair| pair[0] != pair[1]) {
                    problems.push(format!(
                        "{key}: structural edge `{label}` crosses ArchiMate layers"
                    ));
                }
            }
            RelationshipRule::Kinds { sources, targets } => {
                for (tokens, allowed) in [(&edge.sources, sources), (&edge.targets, targets)] {
                    if let Some(allowed) = allowed {
                        for token in tokens {
                            if !allowed.contains(&token.as_str()) {
                                problems.push(format!(
                                    "{key}: edge `{label}` names `{token}`, which is not legal for `{}`",
                                    edge.kind
                                ));
                            }
                        }
                    }
                }
            }
            RelationshipRule::Matrix => {
                let known = |token: &str| ELEMENT_KINDS.iter().any(|e| e.kind == token);
                for source in &edge.sources {
                    for target in &edge.targets {
                        if known(source)
                            && known(target)
                            && !relationship_allowed(&edge.kind, source, target)
                        {
                            problems.push(format!(
                                "{key}: edge `{label}` is not legal under the ArchiMate 3.2 matrix"
                            ));
                        }
                    }
                }
            }
            RelationshipRule::Any => {}
        }
    }
    problems
}

fn viewpoint_cell<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("`{key}`");
    let mut in_section = false;
    for line in text.lines() {
        if line.starts_with("### ") {
            in_section = line.trim_start().starts_with("### Viewpoints");
            continue;
        }
        if !in_section {
            continue;
        }
        if line.starts_with("## ") {
            break;
        }
        if first_cell(line).is_some_and(|cell| cell.contains(&needle)) {
            return second_cell(line);
        }
    }
    None
}

fn edge_cell<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("`{key}`");
    let mut in_edge_table = false;
    for line in text.lines() {
        if line.trim_start().starts_with("| Diagram key | Edges") {
            in_edge_table = true;
            continue;
        }
        if in_edge_table {
            if !line.trim_start().starts_with('|') {
                break;
            }
            if first_cell(line).is_some_and(|cell| cell.contains(&needle)) {
                // The rest of the row after the first cell holds the edge set (escaped pipes
                // inside the cell are part of it; we only scan for `-[kind]->`).
                let rest = line.trim().strip_prefix('|')?;
                let after = &rest[rest.find('|')? + 1..];
                return Some(after);
            }
        }
    }
    None
}

/// `@verify=CU7.3`
#[test]
fn cu6_viewpoint_kinds() {
    let text = fs::read_to_string(skill_path()).expect("the archimate-modeller skill is readable");
    let profile_kinds: Vec<&str> = RELATIONSHIP_KINDS.iter().map(|r| r.kind).collect();
    assert_eq!(
        profile_kinds.len(),
        11,
        "the profile must keep its 11 relationship kinds: {profile_kinds:?}"
    );

    let mut problems = Vec::new();
    for key in VIEWPOINT_KEYS {
        match viewpoint_cell(&text, key) {
            Some(viewpoint) if !viewpoint.is_empty() && viewpoint != "---" => {}
            _ => problems.push(format!("{key}: no viewpoint row in ### Viewpoints")),
        }
        match edge_cell(&text, key) {
            None => problems.push(format!(
                "{key}: no edge set row in the viewpoints edge table"
            )),
            Some(cell) => {
                let kinds = edge_kinds(cell);
                if kinds.is_empty() {
                    problems.push(format!("{key}: edge set names no relationship kind"));
                }
                for kind in kinds {
                    if !profile_kinds.contains(&kind.as_str()) {
                        problems.push(format!(
                            "{key}: edge kind `{kind}` is not one of the 11 profile kinds"
                        ));
                    }
                }
                problems.extend(endpoint_problems(key, cell));
            }
        }
    }
    // The capability-map realization edge has a pinned direction (`03 §3.1`): capability is the
    // realizer. A reversed edge is profile-legal by kind, so assert the direction explicitly.
    let capability_edges = edge_cell(&text, "business_capability_map").unwrap_or("");
    assert!(
        capability_edges.contains("capability -[realization]-> course_of_action"),
        "business_capability_map must carry the pinned capability -[realization]-> course_of_action"
    );
    assert!(
        !capability_edges.contains("course_of_action -[realization]-> capability"),
        "business_capability_map must not reverse the pinned realization direction"
    );
    // Three of the five strategy-architect keys are not seeded diagrams; the skill must carry an
    // explicit annotation line for each naming its seeded kind (or that it is not seeded).
    let annotations = [
        ("stakeholder_map", "matrix", ["not a diagram"]),
        ("driver_goal_objective", "catalog", ["not a diagram"]),
        ("value_stream_map", "not seeded", ["value_stream_stages"]),
    ];
    for (key, kind, must_also) in annotations {
        let needle = format!("`{key}`");
        let found = text.lines().any(|line| {
            let trimmed = line.trim();
            !trimmed.starts_with('|')
                && line.contains(&needle)
                && line.to_lowercase().contains(kind)
                && must_also
                    .iter()
                    .all(|extra| line.to_lowercase().contains(&extra.to_lowercase()))
        });
        assert!(
            found,
            "{key}: the skill lacks an explicit annotation line naming `{kind}` and {must_also:?}"
        );
    }
    assert!(
        problems.is_empty(),
        "the strategy-architect viewpoint pack must resolve to profile kinds:\n{}",
        problems.join("\n")
    );
}

/// Every edge row the archimate-modeller skill declares (not only the five strategy keys) is
/// legal under the transcribed ArchiMate 3.2 registry matrix.
#[test]
fn every_skill_viewpoint_edge_is_matrix_legal() {
    let text = fs::read_to_string(skill_path()).expect("the archimate-modeller skill is readable");
    let mut in_edge_table = false;
    let mut checked = 0usize;
    let mut problems = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("| Diagram key | Edges") {
            in_edge_table = true;
            continue;
        }
        if !in_edge_table {
            continue;
        }
        if !line.trim_start().starts_with('|') {
            break;
        }
        let trimmed = line.trim();
        if trimmed.starts_with("|---") || trimmed.starts_with("| ---") {
            continue;
        }
        let Some(rest) = trimmed.strip_prefix('|') else {
            continue;
        };
        let Some(bar) = rest.find('|') else {
            continue;
        };
        let key = rest[..bar].trim().trim_matches('`');
        let after = &rest[bar + 1..];
        if !after.contains("-[") {
            continue;
        }
        problems.extend(endpoint_problems(key, after));
        checked += 1;
    }
    assert!(
        checked >= 7,
        "expected at least 7 edge rows, checked {checked}"
    );
    assert!(problems.is_empty(), "{problems:?}");
}

/// Negative control: the parser refuses a kind that is not in the profile, so the check above is
/// known to be able to fail on a drifted viewpoint table.
#[test]
fn an_unknown_edge_kind_is_caught() {
    let cell = "`driver -[influence]-> goal`; `goal -[depends_on]-> goal`";
    let kinds = edge_kinds(cell);
    assert_eq!(kinds, vec!["influence", "depends_on"]);
    let profile_kinds: Vec<&str> = RELATIONSHIP_KINDS.iter().map(|r| r.kind).collect();
    assert!(!profile_kinds.contains(&"depends_on"));
    assert!(profile_kinds.contains(&"influence"));
}

/// Negative control: the endpoint check catches an unknown element kind, a structural edge that
/// crosses layers and an unparseable segment, and accepts a legal mixed-kind edge.
#[test]
fn an_illegal_endpoint_is_caught() {
    let unknown = endpoint_problems("x", "`ghost -[influence]-> goal`");
    assert!(
        unknown.iter().any(|problem| problem.contains("`ghost`")),
        "{unknown:?}"
    );
    let cross_layer = endpoint_problems("x", "`capability -[composition]-> goal`");
    assert!(
        cross_layer
            .iter()
            .any(|problem| problem.contains("not legal under the ArchiMate 3.2 matrix")),
        "{cross_layer:?}"
    );
    let malformed = endpoint_problems("x", "`capability -[serving]`");
    assert!(
        malformed
            .iter()
            .any(|problem| problem.contains("unparseable edge segment")),
        "{malformed:?}"
    );
    let illegal_kind = endpoint_problems("x", "`capability -[flows_to]-> goal`");
    assert!(
        illegal_kind
            .iter()
            .any(|problem| problem.contains("not one of the 11 profile kinds")),
        "{illegal_kind:?}"
    );
    let legal = endpoint_problems(
        "x",
        "`resource -[assignment]-> capability`; `capability -[realization]-> course_of_action`",
    );
    assert!(legal.is_empty(), "{legal:?}");
    // The skill table writes alternative endpoints with Markdown-escaped pipes and ends the
    // cell with a table delimiter; both must not leak into an endpoint token.
    let escaped = endpoint_problems("x", "`stakeholder -[association]-> goal\\|outcome` |");
    assert!(escaped.is_empty(), "{escaped:?}");
    let same_layer = endpoint_problems(
        "x",
        "`stakeholder|driver -[association]-> goal|outcome`; `capability -[composition]-> capability`",
    );
    assert!(same_layer.is_empty(), "{same_layer:?}");
}

/// `@verify=ARCHVP.2`, `@verify=ARCHVP.3`
///
/// Every standard viewpoint in the archimate-modeller `### Viewpoints — standard catalogue`
/// resolves to a row whose id and name match the 25-viewpoint registry set, whose allowed
/// concepts are profile element kinds, whose key cell names its expected seeded diagram key(s)
/// (no `GAP` row remains), and whose edge cell is matrix-legal: the 13 newly mapped rows carry
/// authored `-[...]->` edge rows and the 12 earlier rows keep the profile-matrix rule.
#[test]
fn standard_viewpoint_catalogue_is_complete_and_matrix_legal() {
    let text = fs::read_to_string(skill_path()).expect("the archimate-modeller skill is readable");
    let rows = standard_catalogue_rows(&text);
    assert_eq!(
        rows.len(),
        25,
        "the standard catalogue must carry 25 viewpoint rows"
    );
    let mut problems = Vec::new();
    for (id, name) in STANDARD_VIEWPOINTS {
        let needle = format!("`{id}`");
        let row = rows
            .iter()
            .find(|cells| cells.first().is_some_and(|cell| *cell == needle.as_str()));
        let Some(row) = row else {
            problems.push(format!("{id}: no standard viewpoint row"));
            continue;
        };
        if row.len() < 5 {
            problems.push(format!("{id}: row has {} cells, expected 5", row.len()));
            continue;
        }
        if row[1] != name {
            problems.push(format!("{id}: name `{}` is not `{name}`", row[1]));
        }
        let concepts = backticked_tokens(row[2]);
        if concepts.is_empty() {
            problems.push(format!("{id}: lists no allowed concepts"));
        }
        for concept in &concepts {
            if !ELEMENT_KINDS.iter().any(|element| element.kind == *concept) {
                problems.push(format!(
                    "{id}: allowed concept `{concept}` is not a profile element kind"
                ));
            }
        }
        let key_cell = row[3];
        if key_cell.contains("GAP") {
            problems.push(format!("{id}: key cell still records a GAP"));
        }
        let Some((_, expected_keys)) = STANDARD_VIEWPOINT_KEYS
            .iter()
            .find(|(expected_id, _)| *expected_id == id)
        else {
            problems.push(format!("{id}: no expected key mapping in the test"));
            continue;
        };
        let keys = backticked_tokens(key_cell);
        if keys.as_slice() != *expected_keys {
            problems.push(format!(
                "{id}: key cell names {keys:?}, expected {expected_keys:?}"
            ));
        }
        let edge = row[4];
        let authored = AUTHORED_STANDARD_VIEWPOINTS.contains(&id);
        if authored {
            if !edge.contains("-[") || edge_kinds(edge).is_empty() {
                problems.push(format!(
                    "{id}: authored standard viewpoint carries no edge rows"
                ));
            }
            problems.extend(endpoint_problems(id, edge));
        } else if edge.contains("-[") {
            problems.extend(endpoint_problems(id, edge));
        } else if !edge.contains("allowed_relationships") || !edge.contains("profile matrix") {
            problems.push(format!(
                "{id}: edge cell carries no edges and does not state the profile-matrix rule"
            ));
        }
        // Every edge endpoint of an authored standard row must be one of that view's registry
        // allowed concepts. The one documented exception is `layered`: the ArchiMate 3.2
        // registry `allowed_concepts` lists only `grouping` and `junction`, while its authored
        // edge rows are the Layered viewpoint's cross-layer relationships (application, business,
        // data and technology endpoints across layers).
        if edge.contains("-[") && id != "layered" {
            let (edges, parse_problems) = parse_edges(edge);
            for problem in parse_problems {
                problems.push(format!("{id}: {problem}"));
            }
            for parsed in edges {
                for token in parsed.sources.iter().chain(parsed.targets.iter()) {
                    if !concepts.contains(&token.as_str()) {
                        problems.push(format!(
                            "{id}: edge endpoint `{token}` is not in the registry allowed concepts {concepts:?}"
                        ));
                    }
                }
            }
        }
    }
    for row in &rows {
        let id = row[0].trim_matches('`');
        if !STANDARD_VIEWPOINTS.iter().any(|(want, _)| *want == id) {
            problems.push(format!("{id}: unexpected standard viewpoint row"));
        }
    }
    assert!(
        problems.is_empty(),
        "the standard viewpoint catalogue must resolve to profile kinds and legal edges:\n{}",
        problems.join("\n")
    );
}

/// Negative control: tampering one authored standard-viewpoint edge into an illegal matrix
/// triple is detected by the same endpoint/matrix check.
#[test]
fn a_tampered_standard_viewpoint_edge_is_caught() {
    let text = fs::read_to_string(skill_path()).expect("the archimate-modeller skill is readable");
    let row = standard_catalogue_rows(&text)
        .into_iter()
        .find(|cells| cells.first().is_some_and(|cell| *cell == "`organization`"))
        .expect("the organization standard viewpoint row exists");
    assert!(
        endpoint_problems("organization", row[4]).is_empty(),
        "the authored organization edge cell must be matrix-legal"
    );
    let tampered = row[4].replace(
        "business_actor -[assignment]-> business_role",
        "business_role -[assignment]-> business_actor",
    );
    assert_ne!(tampered.as_str(), row[4], "tamper must change the cell");
    let problems = endpoint_problems("organization", &tampered);
    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("not legal under the ArchiMate 3.2 matrix")),
        "{problems:?}"
    );
}
