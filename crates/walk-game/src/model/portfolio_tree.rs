//! Tenant portfolio hierarchy. Project programme membership comes only from ProjectOut.
//! A project's parent_project_id, owner, stream or matching title is never a programme.
use super::population::safe_record_id;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Membership {
    Programme(String),
    Standalone,
    #[default]
    Unknown,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub key: String,
    pub status: String,
    pub portfolio_id: Option<String>,
    pub programme: Membership,
    pub owner_user_id: Option<String>,
    pub parent_project_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PortfolioTree {
    pub portfolios: Vec<Entry>,
    pub programmes: Vec<Entry>,
    pub projects: Vec<Entry>,
    pub warnings: Vec<String>,
    portfolio_index: BTreeMap<String, usize>,
    programme_index: BTreeMap<String, usize>,
    project_index: BTreeMap<String, usize>,
}

fn index(rows: &[Entry]) -> BTreeMap<String, usize> {
    rows.iter()
        .enumerate()
        .map(|(i, entry)| (entry.id.clone(), i))
        .collect()
}

fn identifier(row: &Value, key: &str) -> Option<String> {
    row.get(key)?
        .as_str()
        .filter(|id| safe_record_id(id))
        .map(str::to_owned)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Portfolios,
    Programmes,
    Projects,
}

fn entries(source: Option<&Value>, kind: Source, warnings: &mut Vec<String>) -> Vec<Entry> {
    let Some(rows) = source.and_then(|v| v.get("items").unwrap_or(v).as_array()) else {
        return Vec::new();
    };
    let mut result = BTreeMap::new();
    let mut skipped = 0;
    for row in rows {
        let Some(id) = identifier(row, "id") else {
            skipped += 1;
            continue;
        };
        let text = |key: &str| {
            row.get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_owned()
        };
        let key = text("key");
        let mut name = text("name");
        if name.is_empty() && kind == Source::Projects {
            name.clone_from(&key);
        }
        if name.is_empty() {
            skipped += 1;
            continue;
        }
        let programme = match (kind, row.get("programme_id")) {
            (Source::Projects, Some(Value::Null)) => Membership::Standalone,
            (Source::Projects, Some(Value::String(id))) if safe_record_id(id) => {
                Membership::Programme(id.clone())
            }
            _ => Membership::Unknown,
        };
        result.insert(
            id.clone(),
            Entry {
                id,
                key,
                name,
                programme,
                status: text("status"),
                portfolio_id: identifier(row, "portfolio_id"),
                owner_user_id: identifier(row, "owner_user_id"),
                parent_project_id: identifier(row, "parent_project_id"),
            },
        );
    }
    if skipped > 0 {
        let label = match kind {
            Source::Portfolios => "Portfolios",
            Source::Programmes => "Programmes",
            Source::Projects => "Projects",
        };
        warnings.push(format!("{label} · {skipped} invalid records skipped"));
    }
    result.into_values().collect()
}

impl PortfolioTree {
    /// Build the same snapshot used for physical stations, including empty programmes.
    pub fn from_reads(
        portfolios: Option<&Value>,
        programmes: Option<&Value>,
        projects: Option<&Value>,
    ) -> Self {
        let mut warnings = Vec::new();
        let mut portfolios = entries(portfolios, Source::Portfolios, &mut warnings);
        let mut programmes = entries(programmes, Source::Programmes, &mut warnings);
        let mut projects = entries(projects, Source::Projects, &mut warnings);
        portfolios.sort_by(|a, b| a.name.cmp(&b.name));
        let portfolio_index = index(&portfolios);
        let portfolio_order = |row: &Entry| {
            row.portfolio_id
                .as_ref()
                .and_then(|id| portfolio_index.get(id))
                .copied()
                .unwrap_or(usize::MAX)
        };
        programmes.sort_by(|a, b| {
            portfolio_order(a)
                .cmp(&portfolio_order(b))
                .then_with(|| a.portfolio_id.cmp(&b.portfolio_id))
                .then_with(|| a.name.cmp(&b.name))
        });
        let programme_index = index(&programmes);
        let programme_order = |row: &Entry| match &row.programme {
            Membership::Programme(id) => programme_index.get(id).copied().unwrap_or(usize::MAX),
            _ => usize::MAX,
        };
        projects.sort_by(|a, b| {
            portfolio_order(a)
                .cmp(&portfolio_order(b))
                .then_with(|| a.portfolio_id.cmp(&b.portfolio_id))
                .then_with(|| programme_order(a).cmp(&programme_order(b)))
                .then_with(|| a.programme.cmp(&b.programme))
                .then_with(|| a.key.cmp(&b.key))
                .then_with(|| a.name.cmp(&b.name))
        });
        let project_index = index(&projects);
        Self {
            portfolios,
            programmes,
            projects,
            warnings,
            portfolio_index,
            programme_index,
            project_index,
        }
    }

    pub fn portfolio(&self, id: &str) -> Option<&Entry> {
        self.portfolios.get(*self.portfolio_index.get(id)?)
    }

    pub fn programme(&self, id: &str) -> Option<&Entry> {
        self.programmes.get(*self.programme_index.get(id)?)
    }

    pub fn project(&self, id: &str) -> Option<&Entry> {
        self.projects.get(*self.project_index.get(id)?)
    }

    pub fn membership(&self, project: &Entry) -> String {
        match &project.programme {
            Membership::Standalone => "Standalone".to_owned(),
            Membership::Unknown => "Programme unknown".to_owned(),
            Membership::Programme(id) => match self.programme(id) {
                Some(programme) => format!("Programme · {}", programme.name),
                None => format!("Programme · {id} (details unavailable)"),
            },
        }
    }

    pub fn portfolio_name(&self, entry: &Entry) -> String {
        match &entry.portfolio_id {
            Some(id) => self
                .portfolio(id)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| format!("Portfolio · {id}")),
            None => "Portfolio unknown".to_owned(),
        }
    }
}

/// Fold overlapping pages by stable id in server order. A non-advancing
/// cursor must not keep an authenticated refresh spinning indefinitely.
#[derive(Default)]
pub struct Pages {
    rows: Vec<Value>,
    ids: BTreeMap<String, usize>,
    cursors: BTreeSet<String>,
}

impl Pages {
    pub fn append(&mut self, page: Value) -> Result<Option<String>, &'static str> {
        self.append_by(page, "id")
    }

    pub fn append_by(
        &mut self,
        mut page: Value,
        key: &str,
    ) -> Result<Option<String>, &'static str> {
        let next = match page.get("next_cursor") {
            None | Some(Value::Null) => None,
            Some(Value::String(cursor)) if !cursor.is_empty() => Some(cursor.clone()),
            _ => return Err("Invalid continuation cursor"),
        };
        let rows = match &mut page {
            Value::Array(rows) => rows,
            Value::Object(object) => object
                .get_mut("items")
                .and_then(Value::as_array_mut)
                .ok_or("Invalid page")?,
            _ => return Err("Invalid page"),
        };
        let prior = self.ids.len();
        for row in rows.drain(..) {
            if let Some(id) = identifier(&row, key) {
                if let Some(slot) = self.ids.get(&id) {
                    self.rows[*slot] = row;
                    continue;
                }
                self.ids.insert(id, self.rows.len());
            }
            self.rows.push(row);
        }
        if let Some(cursor) = &next
            && (!self.cursors.insert(cursor.clone()) || self.ids.len() == prior)
        {
            return Err("Pagination stopped advancing");
        }
        Ok(next)
    }

    pub fn finish_rows(self) -> Vec<Value> {
        self.rows
    }

    pub fn finish(self) -> Value {
        Value::Array(self.rows)
    }
}

/// Encode a cursor as one query value even when the opaque token uses
/// standard base64 punctuation or contains another query parameter.
pub fn projects_path(cursor: Option<&str>) -> String {
    use std::fmt::Write;
    let mut path = String::from("/api/projects?limit=200");
    if let Some(cursor) = cursor {
        path.push_str("&cursor=");
        for byte in cursor.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
                path.push(byte as char);
            } else {
                let _ = write!(path, "%{byte:02X}");
            }
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_explicit_null_means_standalone() {
        let projects = json!({"items":[
            {"id":"a","key":"A","programme_id":"hidden","owner_user_id":"owner"},
            {"id":"b","key":"B","programme_id":null,"parent_project_id":"a"},
            {"id":"c","key":"C"},
            {"id":"d","key":"D","programme_id":"../unsafe"},
            {"id":"e","key":"E","programme_id":false},
        ]});
        let tree = PortfolioTree::from_reads(None, None, Some(&projects));
        let a = tree.project("a").unwrap();
        assert_eq!(a.owner_user_id.as_deref(), Some("owner"));
        assert_eq!(a.programme, Membership::Programme("hidden".into()));
        assert!(tree.membership(a).contains("details unavailable"));
        let b = tree.project("b").unwrap();
        assert_eq!(b.parent_project_id.as_deref(), Some("a"));
        assert_eq!(tree.membership(b), "Standalone");
        for id in ["c", "d", "e"] {
            assert_eq!(tree.project(id).unwrap().programme, Membership::Unknown);
        }
    }

    #[test]
    fn repeated_names_do_not_change_membership_or_hide_empty_programmes() {
        let portfolios = json!([{"id":"f2","name":"Beta"},{"id":"f1","name":"Alpha"}]);
        let programmes = json!([
            {"id":"g1","name":"Launch","portfolio_id":"f1"},
            {"id":"g2","name":"Launch","portfolio_id":"f2"},
            {"id":"g3","name":"Growth","portfolio_id":"f1"}
        ]);
        let projects = json!([
            {"id":"p2","key":"A","name":"Release","portfolio_id":"f2","programme_id":"g2"},
            {"id":"p3","key":"B","name":"Release","portfolio_id":"f1","programme_id":null},
            {"id":"p1","key":"C","name":"Release","portfolio_id":"f1","programme_id":"g1"},
            {"id":"../unsafe","name":"unsafe"},
            {"id":"missing"}
        ]);
        let tree = PortfolioTree::from_reads(Some(&portfolios), Some(&programmes), Some(&projects));
        assert_eq!(tree.programmes[0].name, "Growth");
        assert_eq!(
            tree.projects
                .iter()
                .map(|p| p.id.as_str())
                .collect::<Vec<_>>(),
            ["p1", "p3", "p2"]
        );
        assert_eq!(tree.portfolio_name(tree.programme("g2").unwrap()), "Beta");
        assert_eq!(
            tree.membership(tree.project("p1").unwrap()),
            "Programme · Launch"
        );
        assert_eq!(tree.warnings.len(), 1);
    }

    #[test]
    fn overlapping_pages_update_only_the_matching_record() {
        let mut pages = Pages::default();
        for page in 0..3 {
            let items: Vec<_> = (0..200)
                .map(|row| json!({"id":format!("p{}", page*199+row),"name":format!("Page {page}")}))
                .collect();
            let next = (page < 2).then(|| format!("cursor{page}"));
            assert_eq!(
                pages
                    .append(json!({"items":items, "next_cursor":next}))
                    .unwrap(),
                next
            );
        }
        let data = pages.finish();
        let tree = PortfolioTree::from_reads(None, None, Some(&data));
        assert_eq!(tree.projects.len(), 598);
        assert_eq!(tree.project("p199").unwrap().name, "Page 1");
        assert_eq!(tree.project("p597").unwrap().name, "Page 2");
    }

    #[test]
    fn cursors_remain_one_query_value_and_cycles_stop() {
        assert_eq!(
            projects_path(Some("a+b/=&limit=9#")),
            "/api/projects?limit=200&cursor=a%2Bb%2F%3D%26limit%3D9%23"
        );
        let mut pages = Pages::default();
        assert!(
            pages
                .append(json!({"items":[{"id":"p"}],"next_cursor":"x"}))
                .is_ok()
        );
        assert!(
            pages
                .append(json!({"items":[{"id":"q"}],"next_cursor":"x"}))
                .is_err()
        );
        assert!(pages.append(json!({"items":[],"next_cursor":"y"})).is_err());
        for malformed in [
            json!(false),
            json!("oops"),
            json!({}),
            json!({"items":[],"next_cursor":42}),
        ] {
            assert!(Pages::default().append(malformed).is_err());
        }
    }
}
