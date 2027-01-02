//! A replaced row keeps its id, its status, its version and its links, and no text (#4720).
//!
//! `public_replaced.txt` names the tables, the statuses and the fields. The rule is applied to the
//! assembled sections as the last step, so everything that is derived from the rows, like the
//! phase progress, was computed from the stored rows. No stored row changes.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::public_report::PublicReport;
use crate::snapshot::SnapshotData;

const LIST: &str = include_str!("public_replaced.txt");

/// What happens to the rows of one table.
enum Rule {
    /// A row with this status was replaced.
    Status(&'static str),
    /// A row goes with the row of the table that its field names.
    Follows(&'static str, &'static str),
    /// A document that only replaced artefacts use.
    Page,
}

struct Table {
    name: &'static str,
    section: &'static str,
    list: &'static str,
    rule: Rule,
    keep: Vec<&'static str>,
    /// The status of the current version of the same key, when the row names no successor.
    current: Option<&'static str>,
}

static TABLES: LazyLock<Vec<Table>> = LazyLock::new(|| {
    let mut tables: Vec<Table> = Vec::new();
    for line in LIST.lines() {
        let words: Vec<&'static str> = line.split_whitespace().collect();
        let rule = match words.as_slice() {
            ["replaced", _, _, _, status] => Rule::Status(status),
            ["follows", _, _, _, field, parent] => Rule::Follows(field, parent),
            ["page", ..] => Rule::Page,
            ["current", name, status] => {
                if let Some(table) = tables.iter_mut().find(|table| table.name == *name) {
                    table.current = Some(status);
                }
                continue;
            }
            ["keep", name, fields @ ..] => {
                if let Some(table) = tables.iter_mut().find(|table| table.name == *name) {
                    table.keep = fields.to_vec();
                }
                continue;
            }
            _ => continue,
        };
        if let [_, name, section, list, ..] = words.as_slice() {
            tables.push(Table {
                name,
                section,
                list,
                rule,
                keep: Vec::new(),
                current: None,
            });
        }
    }
    tables
});

/// One stored version of an architecture artefact, as far as its document needs it.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ArtefactVersion {
    /// The artefact row.
    pub id: Uuid,
    /// Its status; `superseded` means replaced.
    pub status: String,
    /// The document that carries it.
    pub document_id: Option<Uuid>,
    /// The row that replaced it.
    pub superseded_by_id: Option<Uuid>,
}

/// Where the page of a replaced document leads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Replacement {
    /// The current version of the artefact, when there is one.
    pub artefact: Option<Uuid>,
    /// The document of that version, when it has one.
    pub document: Option<Uuid>,
}

/// The documents that only replaced artefacts use, with the current version of the artefact.
///
/// `used` names the documents that another record uses; those stay complete, like a document that
/// a current artefact uses too.
pub fn replaced_documents(
    artefacts: &[ArtefactVersion],
    used: &HashSet<Uuid>,
) -> HashMap<Uuid, Replacement> {
    let by_id: HashMap<Uuid, &ArtefactVersion> =
        artefacts.iter().map(|row| (row.id, row)).collect();
    let is_replaced = |row: &ArtefactVersion| row.status == "superseded";
    let in_use: HashSet<Uuid> = artefacts
        .iter()
        .filter(|row| !is_replaced(row))
        .filter_map(|row| row.document_id)
        .collect();
    let mut replaced: HashMap<Uuid, Replacement> = HashMap::new();
    for row in artefacts.iter().filter(|row| is_replaced(row)) {
        let Some(document) = row.document_id else {
            continue;
        };
        if in_use.contains(&document) || used.contains(&document) {
            continue;
        }
        // Follow the successors; a chain never has more steps than there are rows.
        let mut version = Some(row);
        for _ in 0..artefacts.len() {
            match version {
                Some(row) if is_replaced(row) => {
                    version = row.superseded_by_id.and_then(|id| by_id.get(&id).copied());
                }
                _ => break,
            }
        }
        let current = version.filter(|row| !is_replaced(row));
        let found = Replacement {
            artefact: current.map(|row| row.id),
            document: current.and_then(|row| row.document_id),
        };
        let known = replaced.entry(document).or_default();
        // Two old versions can share a document; the one that leads to a page wins.
        let rank = |to: &Replacement| (to.document.is_some(), to.artefact);
        if rank(&found) > rank(known) {
            *known = found;
        }
    }
    replaced
}

/// [`replaced_documents`] of a tenant.
pub async fn replaced_documents_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<HashMap<Uuid, Replacement>, sqlx::Error> {
    let artefacts: Vec<ArtefactVersion> = sqlx::query_as(
        "SELECT id, status, document_id, superseded_by_id FROM architecture_artifact
          WHERE tenant_id = $1 ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let used: Vec<Uuid> = sqlx::query_scalar(
        "SELECT document_id FROM programme_tranche_review
          WHERE tenant_id = $1 AND document_id IS NOT NULL",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(replaced_documents(&artefacts, &used.into_iter().collect()))
}

/// Take the text from every replaced row of the assembled sections.
pub(crate) async fn withhold_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    data: &mut SnapshotData,
    report: &mut PublicReport,
) -> Result<(), sqlx::Error> {
    let documents = replaced_documents_tx(conn, tenant).await?;
    withhold(data, &documents, report);
    Ok(())
}

fn withhold(
    data: &mut SnapshotData,
    documents: &HashMap<Uuid, Replacement>,
    report: &mut PublicReport,
) {
    let mut replaced: HashMap<&str, HashSet<String>> = HashMap::new();
    for table in TABLES.iter() {
        let Some(rows) = section_mut(data, table.section)
            .and_then(|section| section.get_mut(table.list))
            .and_then(Value::as_array_mut)
        else {
            continue;
        };
        // The current version per key, before any key is gone.
        let current: HashMap<String, Value> = table
            .current
            .iter()
            .flat_map(|status| rows.iter().filter(move |row| row["status"] == **status))
            .filter_map(|row| Some((row["key"].as_str()?.to_owned(), row["id"].clone())))
            .collect();
        let mut ids = HashSet::new();
        for row in rows.iter_mut() {
            let id = row["id"].as_str().unwrap_or_default().to_owned();
            let is_replaced = match &table.rule {
                Rule::Status(status) => row["status"] == **status,
                Rule::Follows(field, parent) => row[*field].as_str().is_some_and(|id| {
                    replaced
                        .get(parent)
                        .is_some_and(|parents| parents.contains(id))
                }),
                Rule::Page => Uuid::parse_str(&id)
                    .ok()
                    .and_then(|id| documents.get(&id))
                    .map(|to| {
                        row["replaced"] = json!(true);
                        row["superseded_by_id"] = json!(to.document);
                    })
                    .is_some(),
            };
            if !is_replaced {
                continue;
            }
            if table.current.is_some() {
                let successor = row["key"].as_str().and_then(|key| current.get(key));
                row["superseded_by_id"] = successor.cloned().unwrap_or(Value::Null);
            }
            if let Some(fields) = row.as_object_mut() {
                fields.retain(|field, _| table.keep.contains(&field.as_str()));
            }
            ids.insert(id);
        }
        report.without_text.insert(table.name, ids.len());
        replaced.insert(table.name, ids);
    }
    // An incident repeats the titles of its runbook and its postmortem.
    for row in data
        .ops
        .get_mut("incidents")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        for (link, copies, table) in [
            (
                "runbook_procedure_id",
                ["runbook_key", "runbook_title"].as_slice(),
                "procedure",
            ),
            (
                "postmortem_asset_id",
                ["postmortem_title"].as_slice(),
                "governed_asset",
            ),
        ] {
            let is_replaced = row[link]
                .as_str()
                .is_some_and(|id| replaced.get(table).is_some_and(|ids| ids.contains(id)));
            if is_replaced {
                for copy in copies {
                    if let Some(value) = row.get_mut(*copy) {
                        *value = Value::Null;
                    }
                }
            }
        }
    }
}

fn section_mut<'a>(data: &'a mut SnapshotData, name: &str) -> Option<&'a mut Value> {
    match name {
        "architecture" => Some(&mut data.architecture),
        "artefacts" => Some(&mut data.artefacts),
        "config" => Some(&mut data.config),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_table_of_the_list_keeps_its_id() {
        assert_eq!(TABLES.len(), 9);
        for table in TABLES.iter() {
            assert!(table.keep.contains(&"id"), "{}", table.name);
            assert!(
                ["architecture", "artefacts", "config"].contains(&table.section),
                "{}",
                table.name
            );
        }
    }

    #[test]
    fn a_document_leads_to_the_end_of_its_chain() {
        let [oldest, older, newest, alone, circle] = [1, 2, 3, 4, 5].map(Uuid::from_u128);
        let [first, second, current, shared, lost] = [11, 12, 13, 14, 15].map(Uuid::from_u128);
        let version = |id, status: &str, document_id, superseded_by_id| ArtefactVersion {
            id,
            status: status.to_owned(),
            document_id: Some(document_id),
            superseded_by_id,
        };
        let rows = [
            version(oldest, "superseded", first, Some(older)),
            version(older, "superseded", second, Some(newest)),
            version(newest, "approved", current, None),
            version(alone, "superseded", shared, None),
            version(circle, "superseded", lost, Some(circle)),
        ];
        let to_current = Replacement {
            artefact: Some(newest),
            document: Some(current),
        };
        let found = replaced_documents(&rows, &[shared].into());
        assert_eq!(
            found,
            [
                (first, to_current),
                (second, to_current),
                (lost, Replacement::default()),
            ]
            .into()
        );
    }
}
