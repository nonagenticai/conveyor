//! Read a single tenant's staffing snapshot, independently of project count. Population
//! owns the refresh generation and checks it again before publishing the result.
use crate::model::portfolio_tree::Pages;
use crate::model::staffing::Reads;
use crate::platform::runtime;
use serde_json::{Value, json};
use std::future::{Future, poll_fn};
use std::task::Poll;

type Session = (String, String);

const PAGE_LIMIT: usize = 200;
// There is no tenant-wide binding list. Keep the optional executor lookup bounded even
// when every position has a unique binding. The unresolved references remain visible.
pub(super) const PREVIEW_LIMIT: usize = 24;
const PARALLEL: usize = 6;

async fn read(session: &Session, action: &str, input: Value) -> Result<Value, String> {
    if runtime::session_key().as_ref() != Some(session) || !runtime::granted(action) {
        return Err(format!("{action} restricted"));
    }
    let reply = runtime::invoke_action(action, input, None, None).await;
    if runtime::session_key().as_ref() != Some(session) || !runtime::granted(action) {
        return Err(format!("{action} restricted"));
    }
    reply.map_err(|problem| format!("{action} {}", problem.line()))
}

async fn catalogue(session: &Session, action: &str) -> Result<Vec<Value>, String> {
    let mut pages = Pages::default();
    let mut cursor: Option<String> = None;
    let key = if action == "members.list" {
        "user_id"
    } else {
        "id"
    };
    loop {
        let mut input = if action == "departments.list" {
            json!({})
        } else {
            json!({"limit":PAGE_LIMIT})
        };
        if let Some(token) = cursor.take() {
            input["cursor"] = Value::String(token);
        }
        let reply = read(session, action, input).await?;
        cursor = pages
            .append_by(reply, key)
            .map_err(|reason| format!("{action} {reason}"))?;
        if cursor.is_none() {
            return Ok(pages.finish_rows());
        }
        if action == "departments.list" {
            return Err("departments.list unexpected cursor".into());
        }
    }
}

/// Browser fetch futures are local to the current thread. Poll a bounded group together
/// without an executor dependency or detached tasks that outlive a session.
async fn batch<F: Future>(tasks: impl IntoIterator<Item = F>) -> Vec<F::Output> {
    let mut pending: Vec<_> = tasks
        .into_iter()
        .map(|future| (Box::pin(future), None))
        .collect();
    poll_fn(|cx| {
        let mut ready = true;
        for (future, result) in &mut pending {
            if result.is_none() {
                match future.as_mut().poll(cx) {
                    Poll::Ready(value) => *result = Some(value),
                    Poll::Pending => ready = false,
                }
            }
        }
        if ready {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
    pending.into_iter().filter_map(|(_, item)| item).collect()
}

pub(super) async fn bindings(session: &Session, reads: &mut Reads, current: impl Fn() -> bool) {
    let ids: Vec<String> = reads.binding_ids().into_iter().map(str::to_owned).collect();
    if ids.is_empty() {
        return;
    }
    if !runtime::granted("job_bindings.get") {
        reads.warnings.push("Executor details restricted".into());
        return;
    }
    let mut problem = None;
    for chunk in ids.chunks(PARALLEL) {
        if !current() {
            return;
        }
        let replies = batch(
            chunk
                .iter()
                .map(|id| read(session, "job_bindings.get", json!({"id":id}))),
        )
        .await;
        for (id, reply) in chunk.iter().zip(replies) {
            match reply {
                Ok(row) if row["id"].as_str() == Some(id.as_str()) => reads.bindings.push(row),
                Ok(_) => problem = Some("Mismatched binding reply".to_owned()),
                Err(reason) => problem = Some(reason),
            }
        }
    }
    if let Some(reason) = problem {
        reads.warnings.push(reason);
    }
    if current()
        && reads
            .bindings
            .iter()
            .any(|b| b["capability_agent_id"].is_string())
    {
        match catalogue(session, "capability_agents.list").await {
            Ok(rows) => reads.agents = rows,
            Err(warning) => reads.warnings.push(warning),
        }
    }
}

pub(crate) async fn load(session: &Session) -> Reads {
    let mut reads = Reads::default();
    match read(session, "positions.list", json!({})).await {
        Ok(rows) => {
            reads.positions = Some(rows);
            if reads.seats().is_none() {
                reads.positions = None;
                reads
                    .warnings
                    .push("positions.list invalid result".to_owned());
            }
        }
        Err(reason) => reads.warnings.push(reason),
    }
    if runtime::session_key().as_ref() != Some(session) {
        return Reads::default();
    }
    let names = [
        "job_catalogue.list",
        "capabilities.list",
        "members.list",
        "departments.list",
    ];
    let results = batch(names.into_iter().map(|name| catalogue(session, name))).await;
    for (field, result) in [
        &mut reads.jobs,
        &mut reads.capabilities,
        &mut reads.members,
        &mut reads.departments,
    ]
    .into_iter()
    .zip(results)
    {
        match result {
            Ok(rows) => *field = rows,
            Err(warning) => reads.warnings.push(warning),
        }
    }
    reads
}
