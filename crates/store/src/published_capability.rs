//! The public export lists published capabilities.
//!
//! A capability is public once it is published, and it stays listed when it is retired: the rule
//! the exported documents follow. The capability and agent queries in [`crate::snapshot`] select
//! by status; this module keeps the other exported rows in agreement with those lists. The rows
//! stay: only a name the lists do not carry is emptied. An approval about a capability that is
//! not listed is left out with its decisions, because its text describes the capability.
//!
//! Everything here works on the rendered values; no stored row changes.

use std::collections::HashSet;

use conveyor_domain::TenantId;
use serde_json::{Map, Value};
use sqlx::PgConnection;

use crate::snapshot::SnapshotData;

/// The text length of a rendered uuid.
const UUID_LEN: usize = 36;

/// What the export's capability lists do not carry.
#[derive(Clone, Debug, Default)]
pub struct Unlisted {
    /// Capability ids, their agents' ids, those agents' principals, and the approvals about them.
    ids: HashSet<String>,
    /// Capability codes: the name a benefit or a job release uses.
    codes: HashSet<String>,
    /// The names those agents act under: a reviewer, an owner, an assignee.
    names: HashSet<String>,
}

/// Bring the assembled export into agreement with its capability lists.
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
          WHERE a.tenant_id = $1 AND c.status NOT IN ('active', 'retired')",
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
        unlisted.names.insert(key);
        unlisted.names.extend(display_name);
    }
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
        let approvals: Vec<(String, String, Value)> =
            sqlx::query_as("SELECT id::text, gate, meta FROM approval WHERE tenant_id = $1")
                .bind(tenant.as_uuid())
                .fetch_all(&mut *conn)
                .await?;
        for (id, gate, meta) in approvals {
            let row = serde_json::json!({"gate": gate, "meta": meta});
            if self.is_subject_of(&row) {
                self.ids.insert(id);
            }
        }
        Ok(())
    }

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

        for section in [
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
        ] {
            self.empty_names(section);
        }
    }

    /// Whether an approval's `meta.target` is a capability or agent the lists do not carry.
    fn is_subject_of(&self, approval: &Value) -> bool {
        let target = &approval["meta"]["target"];
        let about_capabilities = approval["gate"]
            .as_str()
            .is_some_and(|gate| gate.starts_with("capabilities."));
        self.has_id(target) || (about_capabilities && self.has_code(target))
    }

    /// Whether a value is, or ends with, an unlisted id (`<uuid>` or `capability:<uuid>`).
    fn has_id(&self, value: &Value) -> bool {
        value.as_str().is_some_and(|text| self.has_id_text(text))
    }

    fn has_code(&self, value: &Value) -> bool {
        value.as_str().is_some_and(|code| self.codes.contains(code))
    }

    fn drop_codes(&self, row: &mut Value) {
        if let Some(codes) = row.get_mut("capabilities").and_then(Value::as_array_mut) {
            codes.retain(|code| !self.has_code(code));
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
