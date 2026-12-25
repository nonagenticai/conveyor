#![forbid(unsafe_code)]
//! media-discovery's static-path operations (T14, SPEC_V2 §11.2/§11.9; ADR 0006 §4, ADR 0007).
//!
//! `apps/research` is two binaries with two destinations. [`super::research`] declares the
//! **scraper**; this module declares the **media** binary (`conveyor-research-media`), whose five
//! static-path operations the external engine can dispatch unchanged.
//!
//! **Why this exists at all, after the provenance seed said `DROP`.** The five `research-and-lean-
//! services` media rows were measured `DROP` on 2026-11-24 with the reason "every `/api/*` route
//! requires `X-Tenant-Id`; `HandlerRef::External` sends only `Authorization: Bearer` and has no
//! custom-header field, so the call is a 401 by construction". Both halves of that measurement
//! are now false:
//!
//! * #688 (2026-11-25) taught the media service to take the tenant bearer in `Authorization` and,
//!   first, in `X-Tenant-Id: Bearer <token>` (`apps/research/src/media/tenant.rs:71-95`, which
//!   names this engine as the intended caller);
//! * the engine sends `X-Tenant-Id: Bearer <token>` for every licence-gated external action
//!   (`crates/actions/src/invoke.rs`) — the same contract the audio hosts forced in #410.
//!
//! **What is still true** is the other measurement: `HandlerRef` has no path templating and a GET
//! carries no body, so the by-id operations (`/api/items/{id}`, `/api/collections/{id}`,
//! `/api/score/report/{id}`) cannot be declared here. They stay provenance `DROP` until the
//! service serves body-carrying POST reads (#1674). `/api/downloads` answers 501 with no adapter
//! and is not declared.
//!
//! Every input is the app's own request body, closed at the top level: an unknown field is a
//! `422` from the engine's schema validation before any call reaches the service. The service
//! validates the same constraints again, so the declaration and the implementation cannot drift.
//!
//! **Canonical BYO service (contract v2).** `media_discovery` is a canonical catalogue key with
//! `native` format: its destination is the tenant's `tenant_service_endpoint` row
//! `destination_url` and its credential is the tenant's sealed `media_discovery.token` — no
//! shared `licence.token` and no environment URL fallback. A missing row or token is the typed
//! `503 unconfigured` refusal before any call, never an anonymous request.

use std::borrow::Cow;

use crate::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Confirm, Effect, HandlerRef, Schema, SchemaRef,
    Scope, Tenancy,
};

/// The canonical sealed secret carrying the tenant's media-discovery credential
/// (`media_discovery.token`).
pub const TOKEN_SECRET: &str = "media_discovery.token";

/// Every media read carries the integrations read scope.
const READ: &[Scope] = &[Scope::IntegrationsRead];

/// The two actions that persist a score or a collection carry the write scope.
const WRITE: &[Scope] = &[Scope::IntegrationsWrite];

/// The canonical catalogue service key: the tenant's `media_discovery` row supplies the
/// destination URL (`destination_url`) and the sealed `media_discovery.token` supplies the
/// credential. Underscores, not hyphens, matching the catalogue key.
const SERVICE: &str = "media_discovery";

/// The upstream document, passed through unchanged.
///
/// The conveyor does not re-model another service's answer: it validates nothing, rewrites nothing
/// and stores nothing. A typed copy would drift the day the service adds a field.
///
/// The schema is therefore the empty schema `{}`, which admits **any** JSON document. It must not
/// say `"type": "object"`: `GET /api/search/sources` and `GET /api/collections` answer a JSON
/// array, so an object declaration would make the 2xx body violate its own declared output schema.
fn passthrough_output() -> Schema {
    schemars::json_schema!({})
}

/// One media operation: where the call goes and what it is allowed to do.
///
/// Bundled into a struct rather than passed as eight positional arguments — `name, method, path`
/// reads the same in every call, and the four that differ cannot be swapped by accident. The
/// registry mirror is generated from the `name` literal in each call site
/// (`scripts/check-registry-invariants.py`), so the literal must stay in the struct expression.
struct Target {
    name: &'static str,
    method: &'static str,
    path: &'static str,
    timeout_ms: u32,
    scopes: &'static [Scope],
    effect: Effect,
    idempotent: bool,
}

/// Build one media spec.
const fn spec(target: Target, input: fn() -> Schema) -> ActionSpec {
    let Target {
        name,
        method,
        path,
        timeout_ms,
        scopes,
        effect,
        idempotent,
    } = target;
    ActionSpec {
        name: Cow::Borrowed(name),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(input),
        output: SchemaRef::Compiled(passthrough_output),
        scopes: Cow::Borrowed(scopes),
        idempotent,
        timeout_ms,
        effect,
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
            auth: Some(Cow::Borrowed(TOKEN_SECRET)),
            auth_optional: false,
            upload: None,
        },
    }
}

/// A GET with no body: the engine sends none, and the app takes none.
fn no_input() -> Schema {
    schemars::schema_for!(crate::views::EmptyIn)
}

/// `POST /api/search` (the app's `SearchRequest`).
///
/// `query` is required here even though the app parses it as `Option`: the app's reason is to emit
/// its own 422 envelope, and the engine's schema validation refuses the missing field before the
/// call, which is the same refusal one hop earlier.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct SearchIn {
    /// The search text.
    query: String,
    /// Restrict to these media types (`video`, `audio`, `podcast`, …); the app's own enum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    media_types: Option<Vec<String>>,
    /// Restrict to these source adapters (`youtube`, `vimeo`, `wikimedia`, `podcast`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sources: Option<Vec<String>>,
    /// An ISO language code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    /// Minimum duration in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    duration_min: Option<i32>,
    /// Maximum duration in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    duration_max: Option<i32>,
    /// `relevance | date | duration | quality`; the app defaults to its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sort_by: Option<String>,
    /// How many results; the app's default applies when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit: Option<i32>,
    /// Continue an existing search session instead of opening one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    session_id: Option<String>,
}

fn search_input() -> Schema {
    schemars::schema_for!(SearchIn)
}

/// `POST /api/collections` (the app's `CreateCollectionRequest`).
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CreateCollectionIn {
    /// The collection's name.
    name: String,
    /// What it is for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    /// `playlist | board | …`; the app defaults to `playlist`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    collection_type: Option<String>,
}

fn create_collection_input() -> Schema {
    schemars::schema_for!(CreateCollectionIn)
}

/// `POST /api/score` (the app's `ScoreRequest`).
///
/// `/api/score/batch` is the same handler and the same body (`routes/scoring.rs:71-80`), so it is
/// deliberately not a second action: one operation, one name.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct ScoreIn {
    /// The items to score, as returned by a preceding search.
    item_ids: Vec<String>,
}

fn score_input() -> Schema {
    schemars::schema_for!(ScoreIn)
}

/// `media_discovery.sources` — the source adapters this deployment can search.
fn sources() -> ActionSpec {
    spec(
        Target {
            name: "media_discovery.sources",
            method: "GET",
            path: "/api/search/sources",
            timeout_ms: 10_000,
            scopes: READ,
            effect: Effect::Read,
            idempotent: true,
        },
        no_input,
    )
}
inventory::submit! { ActionRegistration::new(sources) }

/// `media_discovery.search` — federated search across the enabled adapters.
fn search() -> ActionSpec {
    spec(
        Target {
            name: "media_discovery.search",
            method: "POST",
            path: "/api/search",
            timeout_ms: 60_000,
            scopes: READ,
            effect: Effect::Read,
            idempotent: true,
        },
        search_input,
    )
}
inventory::submit! { ActionRegistration::new(search) }

/// `produce.asset` — §10.4's name for the production family's asset-acquisition phase (#2331).
///
/// The M5T owner decision (2026-12-07,
/// `docs/plans/merqi/M5T/tool-estate-spec.md` §3) splits the blueprint's `assets` phase into
/// source ingest (`webscraper.scrape_bulk`, unchanged) and asset search; the search leg is this
/// service's `POST /api/search`. This registration carries §10.4's name over that one
/// destination — one operation per leg, no second transport and no second service.
fn produce_asset() -> ActionSpec {
    spec(
        Target {
            name: "produce.asset",
            method: "POST",
            path: "/api/search",
            timeout_ms: 60_000,
            scopes: READ,
            effect: Effect::Read,
            idempotent: true,
        },
        search_input,
    )
}
inventory::submit! { ActionRegistration::new(produce_asset) }

/// `media_discovery.collections` — the caller tenant's collections.
fn collections() -> ActionSpec {
    spec(
        Target {
            name: "media_discovery.collections",
            method: "GET",
            path: "/api/collections",
            timeout_ms: 10_000,
            scopes: READ,
            effect: Effect::Read,
            idempotent: true,
        },
        no_input,
    )
}
inventory::submit! { ActionRegistration::new(collections) }

/// `media_discovery.collection_create` — open a collection for the caller tenant.
fn collection_create() -> ActionSpec {
    spec(
        Target {
            name: "media_discovery.collection_create",
            method: "POST",
            path: "/api/collections",
            timeout_ms: 10_000,
            scopes: WRITE,
            effect: Effect::Write,
            idempotent: false,
        },
        create_collection_input,
    )
}
inventory::submit! { ActionRegistration::new(collection_create) }

/// `media_discovery.score` — score a set of items and persist the scores.
fn score() -> ActionSpec {
    spec(
        Target {
            name: "media_discovery.score",
            method: "POST",
            path: "/api/score",
            timeout_ms: 120_000,
            scopes: WRITE,
            effect: Effect::Write,
            idempotent: false,
        },
        score_input,
    )
}
inventory::submit! { ActionRegistration::new(score) }

#[cfg(test)]
mod tests {
    use super::*;

    /// SCH.2: the passthrough admits any JSON document. `GET /api/search/sources` and
    /// `GET /api/collections` answer a top-level array, so the schema must carry no `type`
    /// constraint — an empty schema `{}` admits the list the service actually returns.
    #[test]
    fn the_passthrough_schema_admits_a_list() {
        assert_eq!(
            serde_json::to_value(passthrough_output()).expect("the schema is JSON"),
            serde_json::json!({}),
            "an empty schema admits the array the media service returns; `type: object` does not"
        );
    }
}
