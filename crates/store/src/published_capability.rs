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

/// The actions on one row of a list: their prefix, and the input fields that name the row by id and
/// by code or key. A proposal's gate is its action and its `meta` carries the input.
const ROW_ACTIONS: [(&str, &str, &str); 3] = [
    ("capabilities.", "capability_id", "code"),
    ("capability_agents.", "agent_id", "key"),
    ("processes.", "process_id", "key"),
];

/// What the export's capability, agent and process lists do not carry.
#[derive(Clone, Debug, Default)]
pub struct Unlisted {
    /// The ids of capabilities, agents, processes and steps, of the agents' principals, and of
    /// the approvals about them.
    ids: HashSet<String>,
    /// Capability codes: the name a benefit, a job release or a board decision uses.
    codes: HashSet<String>,
    /// Process keys of which no version is listed.
    process_keys: HashSet<String>,
    /// Agent keys.
    agent_keys: HashSet<String>,
    /// Every code and key the lists do carry. A capability, a process and an agent may share one.
    listed: HashSet<String>,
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
    /// Read what the export's lists leave out, including the approvals the export drops.
    ///
    /// A projection that renders its own rows (the published outputs index) reads the same
    /// unlisted sets and applies the same whole-value matching as the export.
    pub async fn read_tx(conn: &mut PgConnection, tenant: TenantId) -> Result<Self, sqlx::Error> {
        let mut unlisted = read_tx(conn, tenant).await?;
        unlisted.add_dropped_approvals_tx(conn, tenant).await?;
        Ok(unlisted)
    }

    /// Whether a name is one those agents act under.
    pub fn has_name(&self, name: &str) -> bool {
        self.names.contains(name)
    }

    /// Whether a text is, or ends with, an unlisted id (`<uuid>` or `capability:<uuid>`).
    pub fn has_id_text(&self, text: &str) -> bool {
        text.len()
            .checked_sub(UUID_LEN)
            .and_then(|start| text.get(start..))
            .is_some_and(|id| self.ids.contains(id))
    }

    /// Add the approvals the export drops to the id set, by the same subject rule `apply` uses.
    async fn add_dropped_approvals_tx(
        &mut self,
        conn: &mut PgConnection,
        tenant: TenantId,
    ) -> Result<(), sqlx::Error> {
        if self.ids.is_empty() && self.codes.is_empty() {
            return Ok(());
        }
        // The listed rows, as `apply` reads them from the export's lists, so a name shared by a
        // listed row and an unlisted row is a reference to the listed row as it is there.
        self.listed = sqlx::query_scalar::<_, String>(
            "SELECT code FROM capability
              WHERE tenant_id = $1 AND status IN ('active', 'retired')",
        )
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .chain(
            sqlx::query_scalar::<_, String>(
                "SELECT key FROM process
                  WHERE tenant_id = $1 AND status IN ('published', 'retired')",
            )
            .bind(tenant.as_uuid())
            .fetch_all(&mut *conn)
            .await?,
        )
        .chain(
            sqlx::query_scalar::<_, String>(
                "SELECT a.key
                   FROM capability_agent a
                   JOIN capability c ON c.id = a.capability_id AND c.tenant_id = a.tenant_id
                  WHERE a.tenant_id = $1
                    AND a.status IN ('active', 'retired')
                    AND c.status IN ('active', 'retired')",
            )
            .bind(tenant.as_uuid())
            .fetch_all(&mut *conn)
            .await?,
        )
        .collect();
        let approvals: Vec<(String, String, Value)> =
            sqlx::query_as("SELECT id::text, gate, meta FROM approval WHERE tenant_id = $1")
                .bind(tenant.as_uuid())
                .fetch_all(&mut *conn)
                .await?;
        // An escalation names its source by id and is dropped with it, as `approvals_about` does.
        let mut about: HashSet<String> = HashSet::new();
        loop {
            let found: Vec<String> = approvals
                .iter()
                .filter(|(id, gate, meta)| {
                    let row = serde_json::json!({"gate": gate, "meta": meta});
                    !about.contains(id)
                        && (self.is_subject_of(&row)
                            || meta["source_approval_id"]
                                .as_str()
                                .is_some_and(|source| about.contains(source)))
                })
                .map(|(id, _, _)| id.clone())
                .collect();
            if found.is_empty() {
                break;
            }
            about.extend(found);
        }
        self.ids.extend(about);
        Ok(())
    }

    fn apply(&mut self, data: &mut SnapshotData) {
        self.listed = [
            ("capabilities", "code"),
            ("processes", "key"),
            ("capability_agents", "key"),
        ]
        .into_iter()
        .flat_map(|(list, field)| names_of(&data.config[list], field))
        .collect();
        let approvals = self.approvals_about(data);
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

        // A benefit and a job release list capabilities by code.
        for row in rows_mut(&mut data.msp, "benefit_profiles") {
            self.drop_codes(row);
        }
        for row in rows_mut(&mut data.organisation, "jobs") {
            self.drop_codes(row);
        }
        // A workflow step that started a process is recorded as `process:<key>`.
        for row in rows_mut(&mut data.work, "run_steps") {
            if let Some(("process", key)) = row["action"].as_str().and_then(kind_and_name)
                && self.process_keys.contains(key)
            {
                row["action"] = Value::String("process".to_owned());
            }
        }
        self.empty_all_keys(data);
        for section in sections_mut(data) {
            self.empty_names(section);
        }
    }

    /// Empty the codes and keys of every section. An artefact's `meta.process_key` also names the
    /// procedure of that key, so it is kept while the export lists such a procedure.
    fn empty_all_keys(&self, data: &mut SnapshotData) {
        let procedures: HashSet<String> = names_of(&data.config["procedures"], "key").collect();
        let kept: Vec<Option<String>> = rows_mut(&mut data.architecture, "artifacts")
            .map(|row| row["meta"]["process_key"].as_str().map(str::to_owned))
            .map(|key| key.filter(|key| procedures.contains(key)))
            .collect();
        for section in sections_mut(data) {
            self.empty_keys(section);
        }
        for (row, key) in rows_mut(&mut data.architecture, "artifacts").zip(kept) {
            if let Some(key) = key {
                row["meta"]["process_key"] = Value::String(key);
            }
        }
    }

    /// The approvals about a row the lists do not carry, each with its escalations: an escalation
    /// names its source by id and repeats its gate.
    fn approvals_about(&self, data: &SnapshotData) -> HashSet<String> {
        let rows: Vec<&Value> = [
            &data.work["approvals"],
            &data.architecture["board_decisions"],
        ]
        .into_iter()
        .filter_map(Value::as_array)
        .flatten()
        .collect();
        let mut about: HashSet<String> = HashSet::new();
        loop {
            let found: Vec<&str> = rows
                .iter()
                .filter(|row| {
                    let source = row["meta"]["source_approval_id"].as_str();
                    self.is_subject_of(row) || source.is_some_and(|id| about.contains(id))
                })
                .filter_map(|row| row["id"].as_str())
                .filter(|id| !about.contains(*id))
                .collect();
            if found.is_empty() {
                return about;
            }
            about.extend(found.into_iter().map(str::to_owned));
        }
    }

    /// Whether an approval is about a row the lists do not carry. Its `meta` names the row as the
    /// `target` of a gate, as the `subject_id` of a board decision or in the input of a proposed
    /// action. A board decision names it by code or key as well, and a board decision or a demo
    /// credit also through its `evidence`.
    fn is_subject_of(&self, approval: &Value) -> bool {
        let meta = &approval["meta"];
        let target = &meta["target"];
        let gate = approval["gate"].as_str().unwrap_or_default();
        let is_board = BOARD_GATES.contains(&gate);
        self.has_id(target)
            || self.has_id(&meta["subject_id"])
            || self.is_input_about(gate, &meta["input"])
            || self.is_input_about(gate, &meta["proposed_input"])
            || (gate.starts_with("capabilities.") && self.has_code_reference(target))
            || (is_board && self.has_reference(target))
            || ((is_board || gate == DEMO_GATE) && self.is_named_in(&meta["evidence"]))
    }

    fn is_input_about(&self, action: &str, input: &Value) -> bool {
        ROW_ACTIONS.iter().any(|(prefix, id_field, name_field)| {
            action.starts_with(prefix)
                && (self.has_id(&input[*id_field])
                    || input[*name_field].as_str().is_some_and(|name| {
                        let names = match *prefix {
                            "capabilities." => &self.codes,
                            "processes." => &self.process_keys,
                            _ => &self.agent_keys,
                        };
                        names.contains(name.trim())
                    }))
        })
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

    /// Whether a value is or ends with an unlisted id, or names one as a part of a structured
    /// reference (`<kind>:<uuid>`, `<kind>/<uuid>/<part>`). A text with a space is no reference.
    fn has_id(&self, value: &Value) -> bool {
        value.as_str().is_some_and(|text| {
            self.has_id_text(text)
                || (text.len() > UUID_LEN
                    && !text.contains(char::is_whitespace)
                    && text.split([':', '/']).any(|part| self.ids.contains(part)))
        })
    }

    fn has_code(&self, value: &Value) -> bool {
        value.as_str().is_some_and(|code| self.codes.contains(code))
    }

    /// Whether a value is an unlisted code, written `<code>` or `capability:<code>`.
    fn has_code_reference(&self, value: &Value) -> bool {
        value.as_str().is_some_and(|text| {
            let name = match kind_and_name(text) {
                Some(("capability", name)) => name,
                _ => text.trim(),
            };
            self.codes.contains(name)
        })
    }

    /// Whether a whole value names an unlisted row by its code or key. Behind a kind the name is
    /// of that kind. A bare name that any listed row has is a reference to the listed row.
    fn has_reference(&self, value: &Value) -> bool {
        value
            .as_str()
            .is_some_and(|text| match kind_and_name(text) {
                Some(("capability", name)) => self.codes.contains(name),
                Some(("process", name)) => self.process_keys.contains(name),
                Some(("agent", name)) => self.agent_keys.contains(name),
                _ => {
                    let name = text.trim();
                    !self.listed.contains(name)
                        && [&self.codes, &self.process_keys, &self.agent_keys]
                            .iter()
                            .any(|names| names.contains(name))
                }
            })
    }

    fn drop_codes(&self, row: &mut Value) {
        if let Some(codes) = row.get_mut("capabilities").and_then(Value::as_array_mut) {
            codes.retain(|code| !self.has_code(code));
        }
    }

    /// Whether a field names a row by an unlisted code or key.
    fn is_unlisted_key(&self, field: &str, value: &Value) -> bool {
        let Some(name) = value.as_str() else {
            return false;
        };
        match field {
            "process_key" | "child_process_key" => self.process_keys.contains(name),
            "agent_key" | "runtime_key" => self.agent_keys.contains(name),
            "capability_code" | "capability_ref" => self.codes.contains(name),
            // `capability/<code>@<version>`
            "prompt_ref" => match kind_and_name(name) {
                Some(("capability", prompt)) => {
                    let code = prompt.split('@').next().unwrap_or(prompt);
                    self.codes.contains(code)
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// Empty every field that names a row by an unlisted code or key, wherever it is nested.
    fn empty_keys(&self, value: &mut Value) {
        match value {
            Value::Array(items) => {
                for item in items {
                    self.empty_keys(item);
                }
            }
            Value::Object(fields) => {
                // A proposal's `diff` names the field in `path` and its value in `to`.
                let changed = fields
                    .get("path")
                    .and_then(Value::as_str)
                    .and_then(|path| path.rsplit('/').next())
                    .map(str::to_owned);
                for (field, value) in fields.iter_mut() {
                    let field = match &changed {
                        Some(changed) if field == "to" => changed,
                        _ => field,
                    };
                    if self.is_unlisted_key(field, value) {
                        *value = Value::Null;
                    } else {
                        self.empty_keys(value);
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

/// The two parts of a reference written `<kind>:<name>` or `<kind>/<name>`.
fn kind_and_name(text: &str) -> Option<(&str, &str)> {
    text.trim().split_once([':', '/'])
}

/// The value of one field of every row in a list.
fn names_of<'a>(list: &'a Value, field: &'a str) -> impl Iterator<Item = String> + 'a {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(move |row| row[field].as_str().map(str::to_owned))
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
