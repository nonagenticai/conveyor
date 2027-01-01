//! Tenant staffing is a join on scoped position IDs. A role title, a room or a reporting
//! relationship alone cannot assign somebody to a project. Keep the two chains and unknown
//! future scope kinds intact, even if they have no physical locator yet.
use super::{population::safe_record_id, portfolio_tree::PortfolioTree};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Staffing {
    pub revision: u64,
    pub status: String,
    pub positions_available: bool,
    pub positions: Vec<Position>,
    pub capabilities: Vec<Definition>,
    pub jobs: Vec<Definition>,
    pub departments: Vec<Definition>,
    members: BTreeMap<String, String>,
    position_index: BTreeMap<String, usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Definition {
    pub id: String,
    pub name: String,
    pub code: String,
    pub status: String,
    pub portfolio_id: String,
    /// Number of distinct active or open positions. This isn't a headcount.
    pub positions: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Position {
    pub id: String,
    pub title: String,
    pub scope_kind: String,
    pub scope_id: String,
    pub scope_name: String,
    pub chain: String,
    pub status: String,
    pub occupant: String,
    pub role: String,
    pub station: String,
    pub vacant: bool,
    pub job_id: String,
    pub capability_id: String,
    pub parent_position_id: String,
    pub holder_user_id: String,
    pub binding_id: String,
}

/// Ephemeral responses. Only the fields used for display survive projection.
#[derive(Default)]
pub struct Reads {
    pub positions: Option<Value>,
    pub members: Vec<Value>,
    pub jobs: Vec<Value>,
    pub capabilities: Vec<Value>,
    pub departments: Vec<Value>,
    pub bindings: Vec<Value>,
    pub agents: Vec<Value>,
    pub warnings: Vec<String>,
}

fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
}

fn id<'a>(row: &'a Value, key: &str) -> &'a str {
    let v = text(row, key);
    if safe_record_id(v) { v } else { "" }
}

fn indexed<'a>(rows: &'a [Value], key: &str) -> BTreeMap<&'a str, &'a Value> {
    rows.iter()
        .filter_map(|row| {
            let key = id(row, key);
            (!key.is_empty()).then_some((key, row))
        })
        .collect()
}

fn definitions(rows: &[Value], label: &str, code: &str) -> BTreeMap<String, Definition> {
    indexed(rows, "id")
        .into_iter()
        .filter_map(|(key, row)| {
            let name = text(row, label);
            let code = text(row, code);
            let name = if name.is_empty() { code } else { name };
            (!name.is_empty()).then(|| {
                (
                    key.to_owned(),
                    Definition {
                        id: key.to_owned(),
                        name: name.to_owned(),
                        code: code.to_owned(),
                        status: text(row, "status").to_owned(),
                        portfolio_id: id(row, "portfolio_id").to_owned(),
                        positions: 0,
                    },
                )
            })
        })
        .collect()
}

fn ordered(items: BTreeMap<String, Definition>) -> Vec<Definition> {
    let mut list: Vec<_> = items.into_values().collect();
    list.sort_by_cached_key(|d| d.name.to_lowercase());
    list
}

fn reference(key: &str) -> String {
    key.chars().take(8).collect()
}

impl Reads {
    pub fn seats(&self) -> Option<&[Value]> {
        let value = self.positions.as_ref()?;
        value
            .get("items")
            .unwrap_or(value)
            .as_array()
            .map(Vec::as_slice)
    }

    pub fn binding_ids(&self) -> BTreeSet<&str> {
        self.seats()
            .unwrap_or_default()
            .iter()
            .filter(|row| matches!(text(row, "status"), "active" | "open"))
            .map(|row| id(row, "binding_id"))
            .filter(|v| !v.is_empty())
            .collect()
    }
}

impl Staffing {
    pub fn position(&self, id: &str) -> Option<&Position> {
        self.positions.get(*self.position_index.get(id)?)
    }

    pub fn manager(&self, p: &Position) -> Option<&Position> {
        if p.parent_position_id == p.id {
            return None;
        }
        self.positions
            .get(*self.position_index.get(&p.parent_position_id)?)
    }

    /// Join only the matching snapshot. A project and programme may have the same ID.
    pub fn resolve_scopes(&mut self, tree: &PortfolioTree) {
        for p in &mut self.positions {
            let record = match p.scope_kind.as_str() {
                "portfolio" => tree.portfolio(&p.scope_id),
                "programme" => tree.programme(&p.scope_id),
                "project" => tree.project(&p.scope_id),
                _ => continue,
            };
            p.scope_name = record
                .map(|e| e.name.clone())
                .unwrap_or_else(|| reference(&p.scope_id));
        }
    }

    pub fn member(&self, user_id: &str) -> Option<&str> {
        self.members.get(user_id).map(String::as_str)
    }

    /// The sort order is established once per refresh. Paging a large portfolio shouldn't
    /// scan the whole organisation on each row.
    pub fn for_scope(&self, kind: &str, id: &str) -> &[Position] {
        if kind.is_empty() || (kind != "tenant" && id.is_empty()) {
            return &[];
        }
        let key = (kind, id);
        let start = self
            .positions
            .partition_point(|p| (p.scope_kind.as_str(), p.scope_id.as_str()) < key);
        let rest = &self.positions[start..];
        &rest[..rest.partition_point(|p| p.scope_kind == kind && p.scope_id == id)]
    }

    /// Settle which desk each active position has. It sits in an authored room only when
    /// `inbox::station_map` gives it that room, where an open position's claim counts too;
    /// otherwise, or when `positions` is missing or unreadable, it gets a desk of its own.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn settle_desks(
        &mut self,
        positions: Option<&Value>,
        building: &super::building::Building,
    ) {
        let seats = positions
            .and_then(|value| super::inbox::station_map(value).ok())
            .unwrap_or_default();
        for position in &mut self.positions {
            let settled = seats
                .get(&position.station)
                .is_some_and(|seat| seat.id == position.id)
                && building.rooms.iter().any(|r| r.id == position.station);
            if position.status == "active" && !settled {
                position.station = format!("position:{}", position.id);
            }
        }
    }

    pub fn from_reads(reads: &Reads) -> Self {
        let members = indexed(&reads.members, "user_id")
            .into_iter()
            .filter_map(|(id, row)| {
                let name = text(row, "display_name");
                (!name.is_empty()).then(|| (id.to_owned(), name.to_owned()))
            })
            .collect::<BTreeMap<_, _>>();
        let mut jobs = definitions(&reads.jobs, "title", "key");
        let mut capabilities = definitions(&reads.capabilities, "label", "code");
        let mut departments = definitions(&reads.departments, "name", "code");
        let bindings = indexed(&reads.bindings, "id");
        let agents = indexed(&reads.agents, "id");
        let mut seen = BTreeSet::new();
        let mut warnings = reads.warnings.clone();
        let mut positions = Vec::new();
        let mut skipped = false;
        for row in reads.seats().unwrap_or_default() {
            if text(row, "status") == "closed" {
                continue;
            }
            let key = id(row, "id");
            let title = text(row, "title");
            let status = text(row, "status");
            if key.is_empty()
                || title.is_empty()
                || !matches!(status, "active" | "open")
                || !seen.insert(key)
            {
                skipped = true;
                continue;
            }
            let scope_kind = text(row, "scope_kind");
            let scope_id = id(row, "scope_id");
            let scope_name = match scope_kind {
                "department" => departments.get_mut(scope_id).map(|d| {
                    d.positions += 1;
                    d.name.clone()
                }),
                "capability" => capabilities.get(scope_id).map(|d| d.name.clone()),
                "tenant" => Some("Tenant".to_owned()),
                _ => None,
            }
            .unwrap_or_else(|| reference(scope_id));

            let holder = id(row, "holder_user_id");
            let binding_id = id(row, "binding_id");
            let binding = bindings.get(binding_id).copied();
            let agent = binding.and_then(|b| agents.get(id(b, "capability_agent_id")).copied());
            let mut job_id = id(row, "job_id");
            if job_id.is_empty()
                && let Some(b) = binding
            {
                job_id = id(b, "job_id");
            }
            let role = jobs
                .get_mut(job_id)
                .map(|job| {
                    job.positions += 1;
                    job.name.as_str()
                })
                .unwrap_or_else(|| text(&row["meta"], "role"));

            // A capability scoped seat may also have an executor which narrows its own
            // capability. Count each link once, including when those two IDs coincide.
            let scoped = if scope_kind == "capability" {
                scope_id
            } else {
                ""
            };
            let capability_id = binding
                .map(|b| id(b, "capability_id"))
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    agent
                        .map(|a| id(a, "capability_id"))
                        .filter(|s| !s.is_empty())
                })
                .unwrap_or(scoped);
            if let Some(c) = capabilities.get_mut(capability_id) {
                c.positions += 1;
            }
            if scoped != capability_id
                && let Some(c) = capabilities.get_mut(scoped)
            {
                c.positions += 1;
            }

            let mut labels = Vec::new();
            if !holder.is_empty() {
                labels.push(
                    members
                        .get(holder)
                        .cloned()
                        .unwrap_or_else(|| format!("Holder {}", reference(holder))),
                );
            }
            if let Some(b) = binding {
                labels.push(executor(b, agent));
            } else if !binding_id.is_empty() {
                labels.push(format!("Binding {}", reference(binding_id)));
            }
            let malformed = ["holder_user_id", "binding_id"]
                .iter()
                .any(|key| !row[*key].is_null() && id(row, key).is_empty());
            if malformed {
                labels.push("Assignment unknown".to_owned());
            }
            let vacant = labels.is_empty();
            if vacant {
                labels.push("Vacant".to_owned());
            }
            let station = match (status, id(&row["meta"], "station")) {
                ("active", "") => format!("position:{key}"),
                ("active", room) => room.to_owned(),
                _ => String::new(),
            };
            positions.push(Position {
                id: key.to_owned(),
                title: title.to_owned(),
                scope_kind: scope_kind.to_owned(),
                scope_id: scope_id.to_owned(),
                scope_name,
                chain: text(row, "chain").to_owned(),
                status: status.to_owned(),
                occupant: labels.join(" + "),
                role: role.to_owned(),
                station,
                vacant,
                job_id: job_id.to_owned(),
                capability_id: capability_id.to_owned(),
                parent_position_id: id(row, "parent_position_id").to_owned(),
                holder_user_id: holder.to_owned(),
                binding_id: binding_id.to_owned(),
            });
        }
        positions.sort_by(|a, b| {
            (&a.scope_kind, &a.scope_id, &a.title, &a.id).cmp(&(
                &b.scope_kind,
                &b.scope_id,
                &b.title,
                &b.id,
            ))
        });
        if skipped {
            warnings.push("Some position rows were incomplete or duplicated".into());
        }
        Self {
            position_index: positions
                .iter()
                .enumerate()
                .map(|(i, p)| (p.id.clone(), i))
                .collect(),
            revision: 0,
            status: warnings.join(" · "),
            positions_available: reads.seats().is_some(),
            positions,
            capabilities: ordered(capabilities),
            jobs: ordered(jobs),
            departments: ordered(departments),
            members,
        }
    }
}

fn executor(binding: &Value, agent: Option<&Value>) -> String {
    let mut name = match text(binding, "executor_kind") {
        "internal_agent" => "AI agent",
        "procedure" => "Procedure",
        "" => "Executor",
        other => other,
    }
    .to_owned();
    if let Some(a) = agent {
        let key = text(a, "key");
        if !key.is_empty() {
            name.push(' ');
            name.push_str(key);
        }
        let status = text(a, "status");
        if !matches!(status, "active" | "") {
            name.push_str(&format!(" ({status})"));
        }
    }
    let status = text(binding, "status");
    if status != "active" {
        let status = if status.is_empty() { "unknown" } else { status };
        name.push_str(&format!(" ({status} binding)"));
    }
    name
}

#[cfg(test)]
mod tests;
