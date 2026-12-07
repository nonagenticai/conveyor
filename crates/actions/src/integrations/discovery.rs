#![forbid(unsafe_code)]
//! discovery's five read operations (T14, SPEC_V2 §11.2/§11.9).
//!
//! `apps/research` ships three binaries; [`super::research`] declares the **scraper** and
//! [`super::media_discovery`] the **media** binary. This module declares the third,
//! `conveyor-research-discovery` (`:8810`): federated scholarly search over nine open sources,
//! identifiers normalised and results deduplicated by the service, one source failing never
//! failing the call.
//!
//! **Why the by-id reads are POSTs.** A compiled action cannot path-template: `HandlerRef`'s path
//! is static and a GET carries no body (`integrations/external.rs` header note; the engine
//! substitutes `{member}` only for OpenAPI-resolved bindings, which a hand-written spec never
//! sets). The service therefore serves its three by-id reads a second time with the id in the
//! body — `/api/discovery/papers/read|references|citations` — and the actions dispatch those.
//! This is the #1674 pattern the media binary used for its own by-id operations.
//!
//! **The destination is unauthenticated.** Discovery runs in-cluster behind the conveyor's own
//! namespace policy; there is no licence gate and no tenant credential, so the actions declare no
//! sealed secret. The engine still sends its `X-Tenant-Id` header, which the service reads only on
//! its stored-graph (snowball) route, not on these live reads.
//!
//! Every input is the app's own request body: the conveyor re-models nothing and stores nothing.
//! The service validates the same constraints again, so the declaration and the implementation
//! cannot drift.

use std::borrow::Cow;

use crate::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Confirm, Effect, HandlerRef, Schema, SchemaRef,
    Scope, Tenancy,
};

/// Every discovery read carries the integrations read scope.
const READ: &[Scope] = &[Scope::IntegrationsRead];

/// The service alias; its base URL is `CONVEYOR_EXTERNAL_DISCOVERY_URL`.
const SERVICE: &str = "discovery";

/// The upstream document, passed through unchanged.
///
/// The conveyor does not re-model another service's answer: it validates nothing, rewrites nothing
/// and stores nothing. A typed copy would drift the day the service adds a field.
fn passthrough_output() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "description": "The discovery service's document, passed through unchanged.",
        "additionalProperties": true
    })
}

/// A GET with no body: the engine sends none, and the app takes none.
fn no_input() -> Schema {
    schemars::schema_for!(crate::views::EmptyIn)
}

/// `POST /api/discovery/search` (the app's `SearchRequest`).
///
/// Only `query` is required here: every other field is the app's own default when absent, and the
/// app re-validates `year_min <= year_max` and clamps `limit` itself.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct SearchIn {
    /// The search text.
    query: String,
    /// How many results to ask each source for; the app clamps it to 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit: Option<usize>,
    /// Skip this many results per source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offset: Option<usize>,
    /// The earliest publication year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    year_min: Option<i32>,
    /// The latest publication year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    year_max: Option<i32>,
    /// Restrict to these adapters; absent means every enabled adapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sources: Option<Vec<String>>,
}

fn search_input() -> Schema {
    schemars::schema_for!(SearchIn)
}

/// `POST /api/discovery/papers/read` — one work by any identifier.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct ReadIn {
    /// `doi:…`, `arxiv:…`, `pmid:…`, `s2:…`, `openalex:…`, or a bare DOI/arXiv id.
    id: String,
}

fn read_input() -> Schema {
    schemars::schema_for!(ReadIn)
}

/// `POST /api/discovery/papers/references|citations` — one work's graph.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct GraphIn {
    /// The seed work's identifier, in any spelling the service parses.
    id: String,
    /// Comma-separated adapter names; absent means every adapter that implements the capability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sources: Option<String>,
    /// How many neighbours to ask each source for; the service clamps it to 500.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit: Option<usize>,
}

fn graph_input() -> Schema {
    schemars::schema_for!(GraphIn)
}

/// One discovery operation: where the call goes and what it is allowed to do.
struct Target {
    name: &'static str,
    method: &'static str,
    path: &'static str,
    timeout_ms: u32,
    idempotent: bool,
}

/// Build one discovery spec. Every operation is a read with no credential.
const fn spec(target: Target, input: fn() -> Schema) -> ActionSpec {
    let Target {
        name,
        method,
        path,
        timeout_ms,
        idempotent,
    } = target;
    ActionSpec {
        name: Cow::Borrowed(name),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(input),
        output: SchemaRef::Compiled(passthrough_output),
        scopes: Cow::Borrowed(READ),
        idempotent,
        timeout_ms,
        effect: Effect::Read,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints {
            tier: AgentTier::None,
            proposal_required: false,
        },
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::External {
            service: Cow::Borrowed(SERVICE),
            method: Cow::Borrowed(method),
            path: Cow::Borrowed(path),
            auth: None,
            auth_optional: false,
            upload: None,
        },
    }
}

/// `discovery.sources` — one row per adapter, with the capabilities it implements.
fn sources() -> ActionSpec {
    spec(
        Target {
            name: "discovery.sources",
            method: "GET",
            path: "/api/discovery/sources",
            timeout_ms: 10_000,
            idempotent: true,
        },
        no_input,
    )
}
inventory::submit! { ActionRegistration::new(sources) }

/// `discovery.search` — federated search across the enabled adapters.
fn search() -> ActionSpec {
    spec(
        Target {
            name: "discovery.search",
            method: "POST",
            path: "/api/discovery/search",
            timeout_ms: 60_000,
            idempotent: true,
        },
        search_input,
    )
}
inventory::submit! { ActionRegistration::new(search) }

/// `discovery.paper` — one work by any identifier.
fn paper() -> ActionSpec {
    spec(
        Target {
            name: "discovery.paper",
            method: "POST",
            path: "/api/discovery/papers/read",
            timeout_ms: 30_000,
            idempotent: true,
        },
        read_input,
    )
}
inventory::submit! { ActionRegistration::new(paper) }

/// `discovery.references` — the works this work references.
fn references() -> ActionSpec {
    spec(
        Target {
            name: "discovery.references",
            method: "POST",
            path: "/api/discovery/papers/references",
            timeout_ms: 60_000,
            idempotent: true,
        },
        graph_input,
    )
}
inventory::submit! { ActionRegistration::new(references) }

/// `discovery.citations` — the works citing this work.
fn citations() -> ActionSpec {
    spec(
        Target {
            name: "discovery.citations",
            method: "POST",
            path: "/api/discovery/papers/citations",
            timeout_ms: 60_000,
            idempotent: true,
        },
        graph_input,
    )
}
inventory::submit! { ActionRegistration::new(citations) }
