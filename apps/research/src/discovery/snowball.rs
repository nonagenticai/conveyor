//! The snowball: breadth-first traversal over the stored graph, asking upstream only for the
//! frontier pairs the graph does not already hold.
//!
//! The archived service re-fetched every edge on every run. This one:
//! - reads its own edges first, and skips a node's upstream fetch when its edges are stored;
//! - stores what it fetched before expanding further, so a run that fails at depth 2 keeps the
//!   depth-0 and depth-1 edges it already learned;
//! - ends with the recursive-CTE traversal ([`Store::reachable`]), so the answer is the graph's own
//!   truth even when an upstream source was unavailable for part of the run.

use uuid::Uuid;

use crate::discovery::adapters::Source;
use crate::discovery::ids;
use crate::discovery::models::{ExternalIds, Work, canonical_id};
use crate::discovery::store::{Direction, Reached, Store, StoreError};

#[derive(Debug, Clone)]
pub struct SnowballRequest {
    pub seed: String,
    pub direction: Direction,
    pub max_depth: usize,
    pub limit: usize,
    /// `None` = every enabled source with the needed capability.
    pub sources: Option<Vec<String>>,
}

#[derive(Debug, thiserror::Error)]
pub enum SnowballError {
    #[error("the seed '{0}' is not a recognised identifier")]
    InvalidSeed(String),
    #[error("depth above the cap: max_depth must be at most 3")]
    DepthAboveCap,
    #[error("limit above the cap: limit must be at most 500")]
    LimitAboveCap,
    #[error("unknown source '{0}'")]
    UnknownSource(String),
    #[error("source '{0}' has no citation graph")]
    SourceLacksGraph(String),
    #[error(transparent)]
    Store(#[from] StoreError),
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ReachedWork {
    pub id: String,
    pub depth: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work: Option<Work>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SnowballOutcome {
    pub job_id: Uuid,
    pub status: String,
    pub results: Vec<ReachedWork>,
    pub sources_queried: Vec<String>,
    pub sources_failed: Vec<String>,
    /// Edges this run wrote (the storage half of the answer).
    pub edges_written: usize,
}

/// Run one snowball for `tenant`.
pub async fn run(
    store: &Store,
    sources: &[Source],
    tenant: Uuid,
    request: &SnowballRequest,
) -> Result<SnowballOutcome, SnowballError> {
    if request.max_depth > crate::discovery::store::MAX_DEPTH {
        return Err(SnowballError::DepthAboveCap);
    }
    if request.limit > crate::discovery::store::MAX_WORKS || request.limit == 0 {
        return Err(SnowballError::LimitAboveCap);
    }
    let Some(identifier) = ids::parse(&request.seed) else {
        return Err(SnowballError::InvalidSeed(request.seed.clone()));
    };
    let seed_id = canonical_id(&ExternalIds {
        doi: (identifier.scheme == ids::IdScheme::Doi).then(|| identifier.value.clone()),
        arxiv: (identifier.scheme == ids::IdScheme::Arxiv).then(|| identifier.value.clone()),
        pmid: (identifier.scheme == ids::IdScheme::Pmid).then(|| identifier.value.clone()),
        s2: (identifier.scheme == ids::IdScheme::S2).then(|| identifier.value.clone()),
        openalex: (identifier.scheme == ids::IdScheme::OpenAlex).then(|| identifier.value.clone()),
        ..ExternalIds::default()
    });

    // Which sources are asked, and for what.
    let selected = select_sources(sources, request.sources.as_deref(), request.direction)?;
    let queried: Vec<String> = selected
        .iter()
        .map(|source| source.name().to_string())
        .collect();

    let job_id = store
        .job_start(
            tenant,
            &serde_json::json!({
                "seed": request.seed,
                "direction": request.direction.as_str(),
                "max_depth": request.max_depth,
                "limit": request.limit,
                "sources": queried,
            }),
        )
        .await?;

    let mut failed: Vec<String> = Vec::new();
    let mut edges_written = 0usize;
    let mut frontier = vec![seed_id.clone()];
    let mut seen: std::collections::BTreeSet<String> = frontier.iter().cloned().collect();

    for _depth in 0..request.max_depth {
        let mut next: Vec<String> = Vec::new();
        for node in &frontier {
            if seen.len() >= request.limit {
                break;
            }
            // Reuse: a node whose edges are stored is never re-fetched.
            let mut edges = store.edges_from(tenant, node, request.direction).await?;
            if edges.is_empty() {
                let Some(identifier) = ids::parse(node) else {
                    continue;
                };
                for source in &selected {
                    let mut fetched: Vec<Work> = Vec::new();
                    if matches!(request.direction, Direction::Backward | Direction::Both) {
                        match source.references(&identifier, 50).await {
                            Ok(works) => fetched.extend(works),
                            Err(_) => failed.push(source.name().to_string()),
                        }
                    }
                    if matches!(request.direction, Direction::Forward | Direction::Both) {
                        match source.citations(&identifier, 50).await {
                            Ok(works) => fetched.extend(works),
                            Err(_) => failed.push(source.name().to_string()),
                        }
                    }
                    edges_written += store
                        .remember_edges(tenant, node, &fetched, source.name())
                        .await?;
                }
                edges = store.edges_from(tenant, node, request.direction).await?;
            }
            for edge in edges {
                let neighbour = match request.direction {
                    Direction::Backward => edge.cited,
                    Direction::Forward => edge.citing,
                    Direction::Both => {
                        if edge.citing == *node {
                            edge.cited
                        } else {
                            edge.citing
                        }
                    }
                };
                if seen.len() >= request.limit {
                    break;
                }
                if seen.insert(neighbour.clone()) {
                    next.push(neighbour);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }

    failed.sort();
    failed.dedup();
    let reached: Vec<Reached> = store
        .reachable(
            tenant,
            &seed_id,
            request.direction,
            request.max_depth,
            request.limit,
        )
        .await?;
    let mut results = Vec::with_capacity(reached.len());
    for node in reached {
        let work = store.work(tenant, &node.id).await?;
        results.push(ReachedWork {
            id: node.id,
            depth: node.depth,
            work,
        });
    }

    let status = if failed.is_empty() {
        "completed"
    } else {
        "partial_failure"
    };
    store.job_finish(tenant, job_id, status).await?;
    Ok(SnowballOutcome {
        job_id,
        status: status.to_string(),
        results,
        sources_queried: queried,
        sources_failed: failed,
        edges_written,
    })
}

/// The sources a snowball asks: the named ones (refused if they lack the capability) or every
/// source that implements the direction it needs.
fn select_sources<'a>(
    sources: &'a [Source],
    requested: Option<&[String]>,
    direction: Direction,
) -> Result<Vec<&'a Source>, SnowballError> {
    let needs_backward = matches!(direction, Direction::Backward | Direction::Both);
    let needs_forward = matches!(direction, Direction::Forward | Direction::Both);
    let capable = |source: &Source| {
        let capabilities = source.capabilities();
        (!needs_backward || capabilities.references) && (!needs_forward || capabilities.citations)
    };
    match requested {
        None => Ok(sources.iter().filter(|source| capable(source)).collect()),
        Some(names) => {
            let mut chosen = Vec::new();
            for name in names {
                let Some(source) = sources.iter().find(|source| source.name() == name) else {
                    return Err(SnowballError::UnknownSource(name.clone()));
                };
                if !capable(source) {
                    return Err(SnowballError::SourceLacksGraph(name.clone()));
                }
                chosen.push(source);
            }
            Ok(chosen)
        }
    }
}
