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
#[derive(Debug, Default)]
struct Unlisted {
    /// Capability ids, their agents' ids, those agents' principals, and the approvals about them.
    ids: HashSet<String>,
    /// Capability codes: the name a benefit or a job release uses.
    codes: HashSet<String>,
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
    // The principal is the `app_user` an agent acts as; its display name is the agent's key.
    let agents: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT a.id::text, u.id::text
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
    for (id, principal) in agents {
        unlisted.ids.insert(id);
        unlisted.ids.extend(principal);
    }
    Ok(unlisted)
}

impl Unlisted {
    fn apply(&mut self, data: &mut SnapshotData) {
        let approvals: HashSet<String> = data.work["approvals"]
            .as_array()
            .into_iter()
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
        value
            .as_str()
            .and_then(|text| text.get(text.len().checked_sub(UUID_LEN)?..))
            .is_some_and(|id| self.ids.contains(id))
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

    /// The display name beside an id goes with it (`assignee_id` and `assignee_name`).
    fn empty_fields(&self, fields: &mut Map<String, Value>) {
        let mut beside: Vec<String> = Vec::new();
        for (field, value) in fields.iter_mut() {
            if self.has_id(value) {
                *value = Value::Null;
                let stem = field.strip_suffix("_id").unwrap_or(field);
                beside.push(format!("{stem}_name"));
            } else {
                self.empty_names(value);
            }
        }
        for field in beside {
            if let Some(name) = fields.get_mut(&field) {
                *name = Value::Null;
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
