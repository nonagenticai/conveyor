//! All visible portfolios, programmes and projects, bound to the identity
//! performing the world refresh. The population system owns the generation
//! check and commits the hierarchy together with its physical stations.
use crate::model::portfolio_tree::{Pages, PortfolioTree, projects_path};
use crate::platform::runtime;
use serde_json::{Value, json};

pub(crate) struct Loaded {
    pub projects: Option<Value>,
    pub programmes: Option<Value>,
    pub portfolios: Option<Value>,
    pub tree: PortfolioTree,
}

const PROGRAMMES: &str = "programmes.list";
const PORTFOLIOS: &str = "portfolios.list";

fn current(session: &(String, String)) -> bool {
    runtime::session_key().as_ref() == Some(session)
}

/// A refused read clears only that source. In particular a revoked programme
/// grant must never turn a known child into a standalone project.
async fn collect(session: &(String, String), action: Option<&str>) -> Result<Value, String> {
    let mut pages = Pages::default();
    let mut cursor: Option<String> = None;
    loop {
        if !current(session) {
            return Err("Session changed".to_owned());
        }
        let result = if let Some(name) = action {
            if !runtime::granted(name) {
                return Err("Restricted".to_owned());
            }
            let mut input = json!({"limit": 200});
            if let Some(token) = cursor.take() {
                input["cursor"] = Value::String(token);
            }
            runtime::invoke_action(name, input, None, None).await
        } else {
            runtime::get_json(&projects_path(cursor.as_deref())).await
        };
        if !current(session) || action.is_some_and(|name| !runtime::granted(name)) {
            return Err("Access changed".to_owned());
        }
        let page = result.map_err(|problem| problem.line())?;
        cursor = pages.append(page)?;
        if cursor.is_none() {
            return Ok(pages.finish());
        }
    }
}

pub(crate) async fn load(session: &(String, String)) -> Option<Loaded> {
    let projects = collect(session, None).await;
    let programmes = collect(session, Some(PROGRAMMES)).await;
    let portfolios = collect(session, Some(PORTFOLIOS)).await;
    if !current(session) {
        return None;
    }
    let mut warnings = Vec::new();
    let mut source = |label: &str, action: Option<&str>, result: Result<Value, String>| {
        // An earlier source's grant may have changed during a later read.
        if action.is_some_and(|name| !runtime::granted(name)) {
            warnings.push(format!("{label} · Restricted"));
            return None;
        }
        match result {
            Ok(data) => Some(data),
            Err(reason) => {
                warnings.push(format!("{label} · {reason}"));
                None
            }
        }
    };
    let projects = source("Projects", None, projects);
    let programmes = source("Programmes", Some(PROGRAMMES), programmes);
    let portfolios = source("Portfolios", Some(PORTFOLIOS), portfolios);
    let mut tree =
        PortfolioTree::from_reads(portfolios.as_ref(), programmes.as_ref(), projects.as_ref());
    tree.warnings.extend(warnings);
    Some(Loaded {
        projects,
        programmes,
        portfolios,
        tree,
    })
}
