//! The public export lists released capabilities, agents and processes.
//!
//! A capability or a process is listed once it is published, and an agent once it is active under
//! a published capability. Each stays listed when it is retired: the rule the exported documents
//! follow. The queries in [`crate::snapshot`] select by status; this module keeps the other
//! exported rows in agreement with those lists. The rows stay: only a name the lists do not carry
//! is emptied. An approval about a row that is not listed is left out with its decisions, because
//! its text describes that row.
//!
//! Everything here works on the rendered values; no stored row changes.

use std::collections::HashSet;

use conveyor_domain::TenantId;
use serde_json::{Map, Value};
use sqlx::PgConnection;

use crate::snapshot::SnapshotData;

/// The text length of a rendered uuid.
const UUID_LEN: usize = 36;

/// The gates whose approvals are board decisions; `snapshot_tx` selects by the same names.
const BOARD_GATES: [&str; 3] = ["architecture_board", "design_board", "board"];

/// The gate of a demo credit; the `demo_credits` rows are rendered from its approvals.
const DEMO_GATE: &str = "cadences.demo";

/// The fields that name a process by its key.
const PROCESS_KEY_FIELDS: [&str; 2] = ["process_key", "child_process_key"];

/// What the export's capability, agent and process lists do not carry.
#[derive(Debug, Default)]
struct Unlisted {
    /// The ids of capabilities, agents, processes and steps, of the agents' principals, and of
    /// the approvals about them.
    ids: HashSet<String>,
    /// Capability codes: the name a benefit, a job release or a board decision uses.
    codes: HashSet<String>,
    /// Process keys of which no version is listed.
    process_keys: HashSet<String>,
    /// Agent keys.
    agent_keys: HashSet<String>,
    /// The names those agents act under: a reviewer, an owner, an assignee.
    names: HashSet<String>,
}

/// Bring the assembled export into agreement with its capability, agent and process lists.
pub(crate) async fn agree_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    data: &mut SnapshotData,
) -> Result<(), sqlx::Error> {
    let mut unlisted = read_tx(conn, tenant).await?;
    if !unlisted.ids.is_empty() {
        unlisted.apply(data);
    }
    Ok(())
}

async fn read_tx(conn: &mut PgConnection, tenant: TenantId) -> Result<Unlisted, sqlx::Error> {
    let capabilities: Vec<(String, String)> = sqlx::query_as(
        "SELECT id::text, code FROM capability
          WHERE tenant_id = $1 AND status NOT IN ('active', 'retired')",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    // The principal is the `app_user` an agent acts as.
    let agents: Vec<(String, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT a.id::text, a.key, u.id::text, u.display_name
           FROM capability_agent a
           JOIN capability c ON c.id = a.capability_id AND c.tenant_id = a.tenant_id
           LEFT JOIN app_user u
             ON u.oidc_subject = 'agent:' || a.tenant_id::text || ':' || a.key
            AND u.kind = 'agent'
          WHERE a.tenant_id = $1
            AND (c.status NOT IN ('active', 'retired') OR a.status NOT IN ('active', 'retired'))",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    // A key is shared by every version of a process, so it stays while one version is listed.
    let processes: Vec<(String, String, bool)> = sqlx::query_as(
        "SELECT p.id::text, p.key,
                EXISTS (SELECT 1 FROM process v
                         WHERE v.tenant_id = p.tenant_id AND v.key = p.key
                           AND v.status IN ('published', 'retired'))
           FROM process p
          WHERE p.tenant_id = $1 AND p.status NOT IN ('published', 'retired')",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let steps: Vec<String> = sqlx::query_scalar(
        "SELECT s.id::text
           FROM process_step s
           JOIN process p ON p.id = s.process_id AND p.tenant_id = s.tenant_id
          WHERE s.tenant_id = $1 AND p.status NOT IN ('published', 'retired')",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let mut unlisted = Unlisted::default();
    for (id, code) in capabilities {
        unlisted.ids.insert(id);
        unlisted.codes.insert(code);
    }
    for (id, key, principal, display_name) in agents {
        unlisted.ids.insert(id);
        unlisted.ids.extend(principal);
        unlisted.names.insert(key.clone());
        unlisted.agent_keys.insert(key);
        unlisted.names.extend(display_name);
    }
    for (id, key, key_is_listed) in processes {
        unlisted.ids.insert(id);
        if !key_is_listed {
            unlisted.process_keys.insert(key);
        }
    }
    unlisted.ids.extend(steps);
    Ok(unlisted)
}

impl Unlisted {
    fn apply(&mut self, data: &mut SnapshotData) {
        let approvals: HashSet<String> = [
            &data.work["approvals"],
            &data.architecture["board_decisions"],
        ]
        .into_iter()
        .filter_map(Value::as_array)
        .flatten()
        .filter(|row| self.is_subject_of(row))
        .filter_map(|row| row["id"].as_str().map(str::to_owned))
        .collect();
        drop_rows(&mut data.work, "approvals", "id", &approvals);
        drop_rows(
            &mut data.work,
            "approval_decisions",
            "approval_id",
            &approvals,
        );
        drop_rows(&mut data.architecture, "board_decisions", "id", &approvals);
        // A demo credit is rendered from its approval and carries the same evidence.
        if let Some(credits) = data.msp["demo_credits"].as_array_mut() {
            credits.retain(|credit| !self.is_named_in(&credit["evidence"]));
        }
        self.ids.extend(approvals);
        drop_rows(&mut data.work, "people", "id", &self.ids);

        // A benefit and a job release name a capability by its code.
        for row in rows_mut(&mut data.msp, "benefit_links") {
            if self.has_code(&row["capability_ref"]) {
                row["capability_ref"] = Value::Null;
            }
        }
        for row in rows_mut(&mut data.msp, "benefit_profiles") {
            self.drop_codes(row);
        }
        for row in rows_mut(&mut data.organisation, "jobs") {
            self.drop_codes(row);
        }
        self.empty_all_process_keys(data);
        for section in sections_mut(data) {
            self.empty_names(section);
        }
    }

    /// Empty the process keys of every section. An artefact's `meta.process_key` also names the
    /// procedure of that key, so it is kept while the export lists such a procedure.
    fn empty_all_process_keys(&self, data: &mut SnapshotData) {
        let procedures: HashSet<String> = data.config["procedures"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|row| row["key"].as_str().map(str::to_owned))
            .collect();
        let kept: Vec<Option<String>> = rows_mut(&mut data.architecture, "artifacts")
            .map(|row| row["meta"]["process_key"].as_str().map(str::to_owned))
            .map(|key| key.filter(|key| procedures.contains(key)))
            .collect();
        for section in sections_mut(data) {
            self.empty_process_keys(section);
        }
        for (row, key) in rows_mut(&mut data.architecture, "artifacts").zip(kept) {
            if let Some(key) = key {
                row["meta"]["process_key"] = Value::String(key);
            }
        }
    }

    /// Whether an approval is about a row the lists do not carry. Its `meta` names the row as the
    /// `target` of a gate or as the `subject_id` of a board decision. A board decision names it by
    /// code or key as well, and a board decision or a demo credit also through its `evidence`.
    fn is_subject_of(&self, approval: &Value) -> bool {
        let meta = &approval["meta"];
        let target = &meta["target"];
        let gate = approval["gate"].as_str().unwrap_or_default();
        let is_board = BOARD_GATES.contains(&gate);
        self.has_id(target)
            || self.has_id(&meta["subject_id"])
            || (gate.starts_with("capabilities.") && self.has_code_reference(target))
            || (is_board && self.has_reference(target))
            || ((is_board || gate == DEMO_GATE) && self.is_named_in(&meta["evidence"]))
    }

    /// Whether evidence names an unlisted row: an id anywhere in a text, or a code or key
    /// as a whole value. Either is often a plain word, so a word inside a sentence is no reference.
    fn is_named_in(&self, evidence: &Value) -> bool {
        match evidence {
            Value::String(text) => self.contains_id(text) || self.has_reference(evidence),
            Value::Array(items) => items.iter().any(|item| self.is_named_in(item)),
            Value::Object(fields) => fields
                .iter()
                .any(|(field, value)| self.contains_id(field) || self.is_named_in(value)),
            _ => false,
        }
    }

    fn contains_id(&self, text: &str) -> bool {
        let text = text.to_ascii_lowercase();
        text.char_indices()
            .filter_map(|(start, _)| text.get(start..start + UUID_LEN))
            .any(|id| self.ids.contains(id))
    }

    /// Whether a value is, or ends with, an unlisted id (`<uuid>` or `capability:<uuid>`).
    fn has_id(&self, value: &Value) -> bool {
        value
            .as_str()
            .and_then(|text| text.get(text.len().checked_sub(UUID_LEN)?..))
            .is_some_and(|id| self.ids.contains(id))
    }

    fn has_code(&self, value: &Value) -> bool {
        value.as_str().is_some_and(|code| self.codes.contains(code))
    }

    /// Whether a value is an unlisted code, written `<code>` or `capability:<code>`.
    fn has_code_reference(&self, value: &Value) -> bool {
        is_reference(value, "capability", &self.codes)
    }

    /// Whether a value is an unlisted code, process key or agent key, bare or behind its kind.
    fn has_reference(&self, value: &Value) -> bool {
        self.has_code_reference(value)
            || is_reference(value, "process", &self.process_keys)
            || is_reference(value, "agent", &self.agent_keys)
    }

    fn drop_codes(&self, row: &mut Value) {
        if let Some(codes) = row.get_mut("capabilities").and_then(Value::as_array_mut) {
            codes.retain(|code| !self.has_code(code));
        }
    }

    /// Empty every field that names a process by an unlisted key, wherever it is nested.
    fn empty_process_keys(&self, value: &mut Value) {
        match value {
            Value::Array(items) => {
                for item in items {
                    self.empty_process_keys(item);
                }
            }
            Value::Object(fields) => {
                for (field, value) in fields.iter_mut() {
                    let is_unlisted_key = PROCESS_KEY_FIELDS.contains(&field.as_str())
                        && value
                            .as_str()
                            .is_some_and(|key| self.process_keys.contains(key));
                    if is_unlisted_key {
                        *value = Value::Null;
                    } else {
                        self.empty_process_keys(value);
                    }
                }
            }
            _ => {}
        }
    }

    /// Empty every field that names an unlisted id, wherever it is nested.
    fn empty_names(&self, value: &mut Value) {
        match value {
            Value::Array(items) => {
                items.retain(|item| !self.has_id(item));
                for item in items {
                    self.empty_names(item);
                }
            }
            Value::Object(fields) => self.empty_fields(fields),
            _ => {}
        }
    }

    /// A principal's name is rendered as `<role>_name`, or as a closure's `reviewer`, with or
    /// without its id beside it.
    fn empty_fields(&self, fields: &mut Map<String, Value>) {
        for (field, value) in fields.iter_mut() {
            let is_name = field.ends_with("_name") || field == "reviewer";
            let is_unlisted_name =
                is_name && value.as_str().is_some_and(|name| self.names.contains(name));
            if is_unlisted_name || self.has_id(value) {
                *value = Value::Null;
            } else {
                self.empty_names(value);
            }
        }
    }
}

/// Whether a whole value is one of `names`, written `<name>`, `<kind>:<name>` or `<kind>/<name>`.
fn is_reference(value: &Value, kind: &str, names: &HashSet<String>) -> bool {
    value.as_str().is_some_and(|text| {
        let text = text.trim();
        let name = text
            .strip_prefix(kind)
            .and_then(|rest| rest.strip_prefix([':', '/']))
            .unwrap_or(text);
        names.contains(name)
    })
}

/// Every section of the export.
fn sections_mut(data: &mut SnapshotData) -> [&mut Value; 14] {
    [
        &mut data.programme,
        &mut data.organisation,
        &mut data.config,
        &mut data.work,
        &mut data.msp,
        &mut data.artefacts,
        &mut data.architecture,
        &mut data.compliance,
        &mut data.ops,
        &mut data.measure,
        &mut data.delivery,
        &mut data.proofs,
        &mut data.programme_health,
        &mut data.secrets,
    ]
}

fn rows_mut<'a>(section: &'a mut Value, list: &str) -> impl Iterator<Item = &'a mut Value> {
    section
        .get_mut(list)
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
}

fn drop_rows(section: &mut Value, list: &str, field: &str, ids: &HashSet<String>) {
    if let Some(rows) = section.get_mut(list).and_then(Value::as_array_mut) {
        rows.retain(|row| row[field].as_str().is_none_or(|id| !ids.contains(id)));
    }
}
