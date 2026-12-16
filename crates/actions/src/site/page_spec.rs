//! W1 web presence — the page spec, the site inventory and the one publish seam.
//!
//! The conveyor authors, reviews and versions a page spec and publishes it as a content hand-off
//! into the shared website harness. It owns neither the harness nor any product runtime (D82):
//! [`site_inventory_list`] reads the configured tenant/domain mapping, and [`site_publish`]
//! sends one versioned content bundle to the configured harness only after the approval
//! primitive has recorded a review by a principal other than the page spec's author.
//!
//! The page spec itself is a versioned conveyor document (D1): `documents.compose` and
//! `documents.update` parse and validate `meta.page_spec` through
//! [`prepare_page_spec_tx`], which sets the tenant and review status server-side. The model is
//! deliberately document-first — no table is claimed here (P10) — and authoring reuses the
//! existing documents family and the assets the produce/analyse/media families already write.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, FailureEvent, HandlerCtx};
use crate::spec::FieldError;
use crate::views::EmptyIn;

/// The tenant-settings key carrying the site inventory, the tenant/domain mapping and the
/// harness URL.
pub const SETTINGS_KEY: &str = "site_inventory";
/// The document metadata key carrying a page spec.
pub const PAGE_SPEC_KEY: &str = "page_spec";
/// The page-spec schema marker.
pub const PAGE_SPEC_SCHEMA: &str = "site.page_spec/1";
/// The content-bundle schema marker sent to the harness.
pub const BUNDLE_SCHEMA: &str = "site.page_bundle/1";
/// The approval gate a page spec's review is recorded under.
pub const PUBLISH_GATE: &str = "site.publish_page";
/// The environment fallback naming the shared harness endpoint.
pub const HARNESS_ENV: &str = "CONVEYOR_SITE_HARNESS_URL";
/// The product applications the estate serves (`docs/SPEC_V2.md` §0.4).
pub const PRODUCT_APPLICATIONS: [&str; 4] = ["conveyor", "merqi", "raisemytickets", "w2v"];
/// Emitted when a page spec document is drafted.
pub const PAGE_SPEC_DRAFTED: &str = "web_page_spec.drafted";
/// Emitted when a drafted page spec is changed.
pub const PAGE_SPEC_UPDATED: &str = "web_page_spec.updated";
/// Emitted when a reviewed page spec is accepted by the harness.
pub const PAGE_SPEC_PUBLISHED: &str = "web_page_spec.published";
/// Emitted after a harness failure has rolled back the publish transaction.
pub const PAGE_SPEC_PUBLISH_FAILED: &str = "web_page_spec.publish_failed";

/// The harness call budget.
const HARNESS_TIMEOUT: Duration = Duration::from_secs(10);

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

// ── the page-spec model ───────────────────────────────────────────────────────────────────

/// One ordered section of a page spec.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageSection {
    /// Stable section identifier inside the page.
    pub id: String,
    /// The section heading.
    pub heading: String,
    /// The section copy.
    pub copy: String,
    /// Asset ids from the page spec's `assets` list this section cites.
    #[serde(default)]
    pub assets: Vec<String>,
}

/// One supplied asset a page spec cites: a stored document or an external URL.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageAsset {
    /// The asset id sections cite.
    pub id: String,
    /// The conveyor document holding the asset, when it is stored here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// An external asset URL, when the asset is not stored here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The media type, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
}

/// The brief a page spec is authored from.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageBrief {
    /// The brief document, when the tenant recorded it as a conveyor document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The brief summary.
    pub summary: String,
}

/// The caller-supplied draft half of a page spec (`meta.page_spec` on `documents.compose` or
/// `documents.update`). The tenant and review status are server-owned and not part of the draft.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageSpecDraft {
    /// The page's mapped domain.
    pub domain: String,
    /// The page locale (for example `en` or `en-GB`).
    pub locale: String,
    /// The brief this draft came from.
    pub brief: PageBrief,
    /// The ordered sections.
    pub sections: Vec<PageSection>,
    /// The supplied assets the sections cite.
    #[serde(default)]
    pub assets: Vec<PageAsset>,
}

/// The stored page spec inside `document.meta.page_spec`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageSpec {
    /// The schema marker (`site.page_spec/1`).
    pub schema: String,
    /// The owning tenant slug, written server-side from the caller's tenant.
    pub tenant: String,
    /// The mapped domain.
    pub domain: String,
    /// The locale.
    pub locale: String,
    /// The brief the draft cites.
    pub brief: PageBrief,
    /// The ordered sections.
    pub sections: Vec<PageSection>,
    /// The supplied assets.
    #[serde(default)]
    pub assets: Vec<PageAsset>,
    /// The review lifecycle state at draft time; the authoritative review is the approval row.
    pub review_status: String,
}

fn normalise_domain(raw: &str) -> String {
    raw.trim().trim_end_matches('.').to_ascii_lowercase()
}

fn clean_optional(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

async fn ensure_active_document(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    field: &str,
) -> Result<(), ActionError> {
    let document = store::document::get_document_tx(&mut *conn, tenant, id)
        .await
        .map_err(|error| crate::documents::document_error(error, "site"))?;
    match document {
        Some(document) if document.status == "active" => Ok(()),
        _ => Err(invalid(
            field,
            "not_found",
            format!("document {id} is not an active document in this tenant"),
        )),
    }
}

/// Validate and canonicalise `meta.page_spec` for a page-spec document.
///
/// Called by `documents.compose` and `documents.update` when a document carries a page spec. The
/// tenant and the draft review status are written server-side, so a caller can neither bind a
/// spec to another tenant nor claim a review that did not happen. Cited brief and asset
/// documents must be active documents in the same tenant.
pub(crate) async fn prepare_page_spec_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    meta: &mut Value,
) -> Result<Option<PageSpec>, ActionError> {
    let Some(raw) = meta.get(PAGE_SPEC_KEY).cloned() else {
        return Ok(None);
    };
    // A caller may send the draft half, or a stored server-shaped spec echoed back by a
    // get-modify-write or kept in the merged meta of an unrelated `documents.update`. Accept
    // both strict shapes; server-owned fields are always re-derived below.
    let mut draft: PageSpecDraft = match serde_json::from_value::<PageSpecDraft>(raw.clone()) {
        Ok(draft) => draft,
        Err(draft_error) => match serde_json::from_value::<PageSpec>(raw) {
            Ok(stored) if stored.schema == PAGE_SPEC_SCHEMA => PageSpecDraft {
                domain: stored.domain,
                locale: stored.locale,
                brief: stored.brief,
                sections: stored.sections,
                assets: stored.assets,
            },
            _ => {
                return Err(invalid(
                    "meta.page_spec",
                    "invalid_page_spec",
                    format!("the page spec does not match the required shape: {draft_error}"),
                ));
            }
        },
    };
    let domain = normalise_domain(&draft.domain);
    if domain.is_empty() {
        return Err(invalid(
            "meta.page_spec.domain",
            "required",
            "a page spec needs a domain",
        ));
    }
    let locale = draft.locale.trim().to_owned();
    if locale.is_empty() {
        return Err(invalid(
            "meta.page_spec.locale",
            "required",
            "a page spec needs a locale",
        ));
    }
    let brief_summary = draft.brief.summary.trim().to_owned();
    let brief_document_id = draft.brief.document_id;
    if brief_summary.is_empty() && brief_document_id.is_none() {
        return Err(invalid(
            "meta.page_spec.brief",
            "required",
            "the brief needs a summary or a brief document id",
        ));
    }
    if let Some(document_id) = brief_document_id {
        ensure_active_document(
            conn,
            tenant,
            document_id,
            "meta.page_spec.brief.document_id",
        )
        .await?;
    }
    if draft.sections.is_empty() {
        return Err(invalid(
            "meta.page_spec.sections",
            "required",
            "a page spec needs at least one section",
        ));
    }

    let mut asset_ids = BTreeSet::new();
    let mut assets = Vec::with_capacity(draft.assets.len());
    for (index, asset) in draft.assets.drain(..).enumerate() {
        let id = asset.id.trim().to_owned();
        if id.is_empty() {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}].id"),
                "required",
                "an asset needs an id",
            ));
        }
        if !asset_ids.insert(id.clone()) {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}].id"),
                "duplicate",
                format!("asset id {id:?} appears twice"),
            ));
        }
        let document_id = asset.document_id;
        let url = clean_optional(asset.url.as_deref());
        if document_id.is_none() && url.is_none() {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}]"),
                "required",
                "an asset names a document_id or a url",
            ));
        }
        if let Some(document_id) = document_id {
            ensure_active_document(
                conn,
                tenant,
                document_id,
                &format!("meta.page_spec.assets[{index}].document_id"),
            )
            .await?;
        }
        if let Some(url) = url.as_deref()
            && !(url.starts_with("http://") || url.starts_with("https://"))
        {
            return Err(invalid(
                &format!("meta.page_spec.assets[{index}].url"),
                "invalid_value",
                "an asset url must be http(s)",
            ));
        }
        let media_type = clean_optional(asset.media_type.as_deref());
        assets.push(PageAsset {
            id,
            document_id,
            url,
            media_type,
        });
    }

    let mut section_ids = BTreeSet::new();
    let mut sections = Vec::with_capacity(draft.sections.len());
    for (index, section) in draft.sections.drain(..).enumerate() {
        let id = section.id.trim().to_owned();
        let heading = section.heading.trim().to_owned();
        let copy = section.copy.trim().to_owned();
        if id.is_empty() {
            return Err(invalid(
                &format!("meta.page_spec.sections[{index}].id"),
                "required",
                "a section needs an id",
            ));
        }
        if heading.is_empty() {
            return Err(invalid(
                &format!("meta.page_spec.sections[{index}].heading"),
                "required",
                "a section needs a heading",
            ));
        }
        if copy.is_empty() {
            return Err(invalid(
                &format!("meta.page_spec.sections[{index}].copy"),
                "required",
                "a section needs copy",
            ));
        }
        if !section_ids.insert(id.clone()) {
            return Err(invalid(
                &format!("meta.page_spec.sections[{index}].id"),
                "duplicate",
                format!("section id {id:?} appears twice"),
            ));
        }
        let mut cited = Vec::with_capacity(section.assets.len());
        for (reference_index, reference) in section.assets.iter().enumerate() {
            let reference = reference.trim().to_owned();
            if !asset_ids.contains(&reference) {
                return Err(invalid(
                    &format!("meta.page_spec.sections[{index}].assets[{reference_index}]"),
                    "unknown_asset",
                    format!("section {id:?} cites unknown asset {reference:?}"),
                ));
            }
            cited.push(reference);
        }
        sections.push(PageSection {
            id,
            heading,
            copy,
            assets: cited,
        });
    }

    let slug = store::tenants::slug_by_id_tx(&mut *conn, tenant.as_uuid())
        .await
        .map_err(|error| {
            tracing::error!(%error, "site: read the tenant slug");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    let spec = PageSpec {
        schema: PAGE_SPEC_SCHEMA.to_owned(),
        tenant: slug,
        domain,
        locale,
        brief: PageBrief {
            document_id: brief_document_id,
            summary: brief_summary,
        },
        sections,
        assets,
        review_status: "draft".to_owned(),
    };
    meta[PAGE_SPEC_KEY] = serde_json::to_value(&spec).map_err(|_| ActionError::internal())?;
    Ok(Some(spec))
}

/// Append one `web_page_spec.*` event for a page-spec document.
pub(crate) async fn emit_page_spec_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    event_type: &'static str,
    document_id: Uuid,
    version: u64,
    spec: &PageSpec,
) -> Result<(), ActionError> {
    let event = store::NewEvent {
        topic: format!("web_page_spec:{document_id}"),
        event_type: event_type.to_owned(),
        aggregate_type: "web_page_spec".to_owned(),
        aggregate_id: document_id,
        payload: json!({
            "document_id": document_id.to_string(),
            "version": version,
            "domain": spec.domain.clone(),
            "locale": spec.locale.clone(),
            "section_count": spec.sections.len(),
            "asset_count": spec.assets.len(),
            "review_status": spec.review_status.clone(),
        }),
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append(&mut *conn, ctx.tenant, &event)
        .await
        .map_err(|error| {
            tracing::error!(%error, event = event_type, "site: append page-spec event");
            ActionError::internal()
        })?;
    Ok(())
}

// ── tenant configuration: the site inventory and the harness URL ─────────────────────────

#[derive(Clone, Debug, Deserialize)]
struct SiteConfigEntry {
    application: String,
    #[serde(default)]
    domain: Option<String>,
    #[serde(default)]
    owner: Option<String>,
    #[serde(default)]
    content_source: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct SiteSettings {
    #[serde(default)]
    sites: Vec<SiteConfigEntry>,
    #[serde(default)]
    harness_url: Option<String>,
}

fn parse_settings(settings: &Value) -> Result<SiteSettings, ActionError> {
    let Some(raw) = settings.get(SETTINGS_KEY) else {
        return Ok(SiteSettings::default());
    };
    if raw.is_null() {
        return Ok(SiteSettings::default());
    }
    let parsed: SiteSettings = serde_json::from_value(raw.clone()).map_err(|error| {
        invalid(
            "settings.site_inventory",
            "invalid_site_config",
            format!("the site inventory configuration is not readable: {error}"),
        )
    })?;
    for (index, entry) in parsed.sites.iter().enumerate() {
        if entry.application.trim().is_empty() {
            return Err(invalid(
                &format!("settings.site_inventory.sites[{index}].application"),
                "required",
                "each configured site names an application",
            ));
        }
    }
    Ok(parsed)
}

fn configured_by_application(
    settings: &SiteSettings,
) -> Result<BTreeMap<String, &SiteConfigEntry>, ActionError> {
    let mut by_application = BTreeMap::new();
    for (index, entry) in settings.sites.iter().enumerate() {
        let application = entry.application.trim().to_owned();
        if by_application.insert(application.clone(), entry).is_some() {
            return Err(invalid(
                &format!("settings.site_inventory.sites[{index}].application"),
                "duplicate",
                format!("application {application:?} is configured twice"),
            ));
        }
    }
    Ok(by_application)
}

fn inventory_from_settings(
    settings: &SiteSettings,
) -> Result<Vec<SiteInventoryEntry>, ActionError> {
    let by_application = configured_by_application(settings)?;
    let mut domain_counts: BTreeMap<String, usize> = BTreeMap::new();
    for entry in &settings.sites {
        if let Some(domain) = entry
            .domain
            .as_deref()
            .map(normalise_domain)
            .filter(|domain| !domain.is_empty())
        {
            *domain_counts.entry(domain).or_default() += 1;
        }
    }
    let mut applications: Vec<String> = PRODUCT_APPLICATIONS
        .iter()
        .map(|application| (*application).to_owned())
        .collect();
    for entry in &settings.sites {
        let application = entry.application.trim().to_owned();
        if !applications.contains(&application) {
            applications.push(application);
        }
    }
    let mut sites = Vec::with_capacity(applications.len());
    for application in applications {
        let entry = by_application.get(&application).copied();
        let domain = entry
            .and_then(|entry| entry.domain.as_deref())
            .map(normalise_domain)
            .filter(|domain| !domain.is_empty());
        let owner = entry
            .and_then(|entry| clean_optional(entry.owner.as_deref()))
            .unwrap_or_else(|| "tenant".to_owned());
        let content_source = entry
            .and_then(|entry| clean_optional(entry.content_source.as_deref()))
            .unwrap_or_else(|| "none".to_owned());
        let (mapped, status, reason) = match domain.as_deref() {
            None => (false, "unmapped", Some("no_domain")),
            Some(domain) if domain_counts.get(domain).copied().unwrap_or(0) == 1 => {
                (true, "mapped", None)
            }
            Some(_) => (
                false,
                "conflict",
                Some("domain_maps_to_multiple_applications"),
            ),
        };
        sites.push(SiteInventoryEntry {
            application,
            domain,
            owner,
            content_source,
            mapped,
            status: status.to_owned(),
            reason: reason.map(str::to_owned),
        });
    }
    Ok(sites)
}

// ── `site.inventory_list` ──────────────────────────────────────────────────────────────────

/// One site in the inventory read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SiteInventoryEntry {
    /// The product application key.
    pub application: String,
    /// The configured domain, when one is mapped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// The application's owner.
    pub owner: String,
    /// The current content source.
    pub content_source: String,
    /// Whether a domain maps to exactly this application.
    pub mapped: bool,
    /// `mapped`, `unmapped` or `conflict`.
    pub status: String,
    /// Why a site is not mapped, when it is not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// The inventory read's answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SiteInventoryOut {
    /// Every product application and its mapping, ordered application-first.
    pub sites: Vec<SiteInventoryEntry>,
}

/// Read the tenant's site inventory from its configuration.
///
/// A read over `tenant.settings.site_inventory`: every product application the estate serves is
/// named, with its domain when configured, its owner and current content source; an application
/// with no domain (or a domain mapping to more than one application, D5) is reported unmapped.
#[crate::action(
    name = "site.inventory_list",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn site_inventory_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<SiteInventoryOut, ActionError> {
    let tenant = store::actions::tenant_get(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "site.inventory_list: read tenant settings");
            ActionError::internal()
        })?;
    let settings = match tenant {
        Some(row) => parse_settings(&row.settings)?,
        None => SiteSettings::default(),
    };
    let sites = inventory_from_settings(&settings)?;
    Ok(SiteInventoryOut { sites })
}

// ── `site.publish_page` ─────────────────────────────────────────────────────────────────────────

/// `site.publish_page`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SitePublishIn {
    /// The page-spec document to publish.
    pub document_id: Uuid,
}

/// The recorded publish.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SitePublishOut {
    /// The published page-spec document.
    pub document_id: String,
    /// The document version whose content was published.
    pub document_version: u64,
    /// The sha256 of the content bundle sent to the harness.
    pub bundle_sha256: String,
    /// The mapped domain.
    pub domain: String,
    /// The product application the domain maps to.
    pub application: String,
    /// The page locale.
    pub locale: String,
    /// The approving review gate that authorised the publish.
    pub approval_id: String,
    /// The harness's HTTP status.
    pub harness_status: u16,
    /// The harness's receipt body, decoded when JSON.
    pub harness_receipt: Value,
    /// The `web_page_spec.published` event row that records the publish.
    pub event_id: String,
}

fn harness_failure(
    document_id: Uuid,
    document_version: u64,
    bundle_sha256: &str,
    domain: &str,
    application: &str,
    reason: String,
) -> ActionError {
    let detail = reason.clone();
    ActionError::new(
        409,
        "harness_unavailable",
        format!("site.publish_page: {reason}"),
    )
    .with_failure_event(FailureEvent {
        topic: format!("web_page_spec:{document_id}"),
        event_type: PAGE_SPEC_PUBLISH_FAILED.to_owned(),
        aggregate_type: "web_page_spec".to_owned(),
        aggregate_id: document_id,
        payload: json!({
            "document_id": document_id.to_string(),
            "document_version": document_version,
            "bundle_sha256": bundle_sha256,
            "domain": domain,
            "application": application,
            "reason": detail,
        }),
    })
}

/// Publish a reviewed page spec into the shared website harness through the one seam.
///
/// The gate is the approval primitive: an approved `site.publish_page` gate for
/// `page_spec/<document_id>` opened after the document's latest version, decided by a principal
/// other than the page spec's author. The conveyor sends one versioned content bundle and emits
/// `web_page_spec.published` naming its version and digest; a harness failure is refused
/// `harness_unavailable` and recorded as `web_page_spec.publish_failed` after the transaction
/// rolls back. The document is never made public here: the harness serves the site, not the
/// conveyor (D3, D82).
#[crate::action(
    name = "site.publish_page",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn site_publish(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SitePublishIn,
) -> Result<SitePublishOut, ActionError> {
    let action = "site.publish_page";
    let document = store::document::get_document_tx(&mut *tx, ctx.tenant, input.document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such page spec"))?;
    if document.status != "active" {
        return Err(ActionError::new(
            409,
            "page_spec_not_active",
            format!(
                "site.publish_page: page spec {} has status {:?}, not active",
                document.id, document.status
            ),
        ));
    }
    let raw_spec = document.meta.get(PAGE_SPEC_KEY).cloned().ok_or_else(|| {
        invalid(
            "document_id",
            "not_a_page_spec",
            "the document carries no meta.page_spec; compose it as a page spec first",
        )
    })?;
    let spec: PageSpec = serde_json::from_value(raw_spec).map_err(|error| {
        invalid(
            "document_id",
            "not_a_page_spec",
            format!("the stored page spec is not readable: {error}"),
        )
    })?;
    if spec.schema != PAGE_SPEC_SCHEMA {
        return Err(invalid(
            "document_id",
            "not_a_page_spec",
            format!(
                "the stored page spec schema is {:?}, expected {PAGE_SPEC_SCHEMA}",
                spec.schema
            ),
        ));
    }
    let tenant = store::actions::tenant_get(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "site.publish_page: read tenant settings");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    let settings = parse_settings(&tenant.settings)?;
    if spec.tenant != tenant.slug {
        return Err(invalid(
            "document_id",
            "tenant_mismatch",
            "the page spec belongs to another tenant",
        ));
    }
    let domain = normalise_domain(&spec.domain);
    let matching: Vec<&SiteConfigEntry> = settings
        .sites
        .iter()
        .filter(|entry| {
            !domain.is_empty()
                && normalise_domain(entry.domain.as_deref().unwrap_or_default()) == domain
        })
        .collect();
    if matching.len() != 1 {
        return Err(ActionError::new(
            409,
            "domain_not_mapped",
            format!(
                "site.publish_page: domain {domain:?} maps to {} product application(s), not exactly \
                 one; configure the tenant site_inventory mapping",
                matching.len()
            ),
        ));
    }
    let application = matching[0].application.trim().to_owned();
    let target = format!("page_spec/{}", document.id);
    let approved = store::approval::approved_target_state_tx(
        &mut *tx,
        ctx.tenant,
        PUBLISH_GATE,
        &target,
        document.updated_at,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, action, "site.publish_page: read the review gate");
        ActionError::internal()
    })?;
    let Some(approved) = approved else {
        return Err(ActionError::new(
            409,
            "page_spec_not_reviewed",
            format!(
                "site.publish_page: page spec {} has no current approved `site.publish_page` review for \
                 `{target}`; request and decide one after the latest version",
                document.id
            ),
        ));
    };
    let self_approved = approved.approving_approvers.iter().any(|approver| {
        Some(*approver) == document.created_by
            || Some(*approver) == document.updated_by
            || approved.requested_by == Some(*approver)
    });
    if self_approved {
        return Err(ActionError::new(
            409,
            "page_spec_self_approved",
            format!(
                "site.publish_page: page spec {} was approved by its author or requester; a distinct \
                 reviewer must decide the review",
                document.id
            ),
        ));
    }
    let document_version = document.version.get();
    let bundle = json!({
        "schema": BUNDLE_SCHEMA,
        "document_id": document.id.to_string(),
        "document_version": document_version,
        "content_hash": document.content_hash.clone(),
        "tenant": spec.tenant.clone(),
        "domain": domain.clone(),
        "application": application.clone(),
        "locale": spec.locale.clone(),
        "brief": spec.brief.clone(),
        "sections": spec.sections.clone(),
        "assets": spec.assets.clone(),
    });
    let bundle_sha256 = conveyor_domain::compare::content_hash(&bundle);
    let harness_url = settings
        .harness_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            std::env::var(HARNESS_ENV)
                .ok()
                .map(|url| url.trim().to_owned())
                .filter(|url| !url.is_empty())
        })
        .filter(|url| url.starts_with("http://") || url.starts_with("https://"));
    let Some(harness_url) = harness_url else {
        return Err(harness_failure(
            document.id,
            document_version,
            &bundle_sha256,
            &domain,
            &application,
            format!(
                "no harness URL is configured for tenant {} (tenant.settings.site_inventory.\
                 harness_url or {HARNESS_ENV})",
                tenant.slug
            ),
        ));
    };
    let client = reqwest::Client::builder()
        .timeout(HARNESS_TIMEOUT)
        .build()
        .map_err(|error| {
            tracing::error!(%error, action, "site.publish_page: build the harness client");
            ActionError::internal()
        })?;
    let response = match client.post(&harness_url).json(&bundle).send().await {
        Ok(response) => response,
        Err(error) => {
            return Err(harness_failure(
                document.id,
                document_version,
                &bundle_sha256,
                &domain,
                &application,
                format!("the shared harness did not answer: {error}"),
            ));
        }
    };
    let harness_status = response.status().as_u16();
    let body = response.bytes().await.unwrap_or_default();
    if !(200..300).contains(&harness_status) {
        let excerpt: String = String::from_utf8_lossy(&body).chars().take(300).collect();
        return Err(harness_failure(
            document.id,
            document_version,
            &bundle_sha256,
            &domain,
            &application,
            format!("the shared harness answered {harness_status}: {excerpt}"),
        ));
    }
    let harness_receipt = if body.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&body).unwrap_or_else(|_| {
            Value::String(String::from_utf8_lossy(&body).chars().take(500).collect())
        })
    };
    let event = store::NewEvent {
        topic: format!("web_page_spec:{}", document.id),
        event_type: PAGE_SPEC_PUBLISHED.to_owned(),
        aggregate_type: "web_page_spec".to_owned(),
        aggregate_id: document.id,
        payload: json!({
            "document_id": document.id.to_string(),
            "document_version": document_version,
            "bundle_sha256": bundle_sha256.clone(),
            "domain": domain.clone(),
            "application": application.clone(),
            "locale": spec.locale.clone(),
            "approval_id": approved.id.to_string(),
            "harness_status": harness_status,
            "harness_receipt": harness_receipt.clone(),
        }),
        correlation_id: None,
        causation_id: None,
    };
    let event_row = store::outbox::append(&mut *tx, ctx.tenant, &event)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "site.publish_page: append published event");
            ActionError::internal()
        })?;
    Ok(SitePublishOut {
        document_id: document.id.to_string(),
        document_version,
        bundle_sha256,
        domain,
        application,
        locale: spec.locale,
        approval_id: approved.id.to_string(),
        harness_status,
        harness_receipt,
        event_id: event_row.id.to_string(),
    })
}
