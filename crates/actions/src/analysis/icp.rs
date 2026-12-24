#![forbid(unsafe_code)]
//! `analyse.icp` — the ideal-customer profile derived from a URL.
//!
//! The page is read through the same transport and stores the same brand-facts record as
//! `analyse.brand_extract`; the profile is derived deterministically from the fetched HTML and
//! stored as a tenant document that cites the brand-extraction document it read.

use conveyor_analysis::icp::derive;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;

use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::brand_extract::{Provenance, extract_and_store};

/// The action's name, used in error bodies so a refusal names the action that refused.
const ACTION: &str = "analyse.icp";

/// What the caller asks for: the page URL to derive the profile from.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IcpIn {
    /// The http(s) URL of the page to read.
    pub url: String,
}

/// The ideal-customer profile derived from a URL, citing the brand-extraction document it read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IcpOut {
    /// The audience segments the page names.
    pub segments: Vec<String>,
    /// The commercial fit signals the page carries.
    pub fit_signals: Vec<String>,
    /// The brand-extraction document the profile read and cites.
    pub brand_document_id: String,
    /// The stored source document holding the fetched HTML.
    pub source_document_id: String,
    /// Where the page was read from.
    pub provenance: Provenance,
    /// The stored ICP document (`application/json`).
    pub document_id: String,
}

/// Derive the ideal-customer profile from a URL and store it.
#[crate::action(
    name = "analyse.icp",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn analyse_icp(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IcpIn,
) -> Result<HandlerOutput<IcpOut>, ActionError> {
    let stored = extract_and_store(&mut *tx, &ctx, ACTION, &input.url).await?;
    let profile = derive(&stored.html);
    let body = json!({
        "segments": &profile.segments,
        "fit_signals": &profile.fit_signals,
        "brand_document_id": &stored.brand_document_id,
        "source_document_id": &stored.provenance.source_document_id,
        "provenance": &stored.provenance,
    });
    let bytes = serde_json::to_vec_pretty(&body).map_err(|error| {
        tracing::error!(%error, "analyse.icp: the profile does not serialise");
        ActionError::internal()
    })?;
    let title = format!("ICP profile — {}", stored.provenance.requested_url);
    let (document, _version) = create_from_bytes(
        &mut *tx,
        &ctx.call(),
        NewBytesDocument {
            action: ACTION,
            title: &title,
            content_type: "application/json",
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: Some(json!({
                "requested_url": &stored.provenance.requested_url,
                "final_url": &stored.provenance.final_url,
                "fetched_at": stored.provenance.fetched_at,
                "content_sha256": &stored.provenance.content_sha256,
                "source_document_id": &stored.provenance.source_document_id,
                "brand_document_id": &stored.brand_document_id,
                "kind": "icp",
            })),
        },
        bytes,
    )
    .await?;
    Ok(HandlerOutput::ok(IcpOut {
        segments: profile.segments,
        fit_signals: profile.fit_signals,
        brand_document_id: stored.brand_document_id,
        source_document_id: stored.provenance.source_document_id.clone(),
        provenance: stored.provenance,
        document_id: document.id,
    }))
}
