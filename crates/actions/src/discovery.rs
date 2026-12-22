#![forbid(unsafe_code)]
//! WP-M4.1 — target discovery/enrichment recording over existing evidence and typed cards.
//!
//! The discovery procedure is an orchestration over existing registered actions
//! (`research.web_capture`, `webscraper.scrape_url|scrape_bulk`, `analyse.site` and the
//! analysis family) whose prepared definition lives in
//! `docs/plans/merqi/M4/discovery-procedure.json` until the process seed row is wired. The
//! missing recording step is this family:
//!
//! * `discovery.record` — records typed `crm_company` / `crm_contact` cards (the existing
//!   `sales_pipeline` store path: `insert_typed_card_tx` + `insert_company_tx` /
//!   `insert_contact_tx` + `contact_company_link`) with their typed fields and cited evidence
//!   sources, and appends one `discovery_record` row. Every company and contact must cite at
//!   least one active tenant `evidence` document; a missing, foreign, inactive or non-evidence
//!   source is refused before any row is written. The source-kind vocabulary is closed
//!   (`web_capture`, `research_evidence`, `site_analysis`, `consent_record`): a bought-list
//!   source has no path. A contact claiming `consent_basis = explicit_consent` must cite a
//!   `consent_record` source, and consent is never recorded true otherwise.
//! * `discovery.get` / `discovery.list` — read a campaign's discovery records and payload back
//!   in the caller's tenant, so the run and its evidence are addressable from the campaign.
//!
//! The action makes no external call of its own and opens no new scraper, queue or client; it
//! writes the typed cards, the append-only record and trace links from the campaign/cards to
//! the cited evidence documents in one transaction.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::documents::document_error;
use crate::governance::trace::trace_error;
use crate::invoke::{ActionError, HandlerCtx};
use crate::lead::normalize_address;
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

/// The maximum companies recorded in one discovery run.
pub const MAX_DISCOVERY_COMPANIES: usize = 50;
/// The maximum contacts recorded in one discovery run.
pub const MAX_DISCOVERY_CONTACTS: usize = 100;
/// The maximum evidence sources one company or contact may cite.
pub const MAX_SOURCES_PER_ITEM: usize = 8;
/// The governed document category a cited source must carry.
pub const EVIDENCE_CATEGORY: &str = "evidence";

/// The closed vocabulary of discovery source kinds. A bought or purchased list is not a
/// variant and therefore has no valid input shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverySourceKind {
    /// A page captured by `research.web_capture` / the webscraper.
    WebCapture,
    /// An evidence document from the `research.*` family.
    ResearchEvidence,
    /// A site/content/brand analysis evidence document.
    SiteAnalysis,
    /// A recorded consent document cited for an explicit consent basis.
    ConsentRecord,
}

impl DiscoverySourceKind {
    /// The wire/record spelling of this source kind.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WebCapture => "web_capture",
            Self::ResearchEvidence => "research_evidence",
            Self::SiteAnalysis => "site_analysis",
            Self::ConsentRecord => "consent_record",
        }
    }
}

/// The closed vocabulary of a discovered contact's consent basis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DiscoveryConsentBasis {
    /// Explicit consent recorded in a cited `consent_record` source.
    ExplicitConsent,
    /// A public business contact; not consent to contact under conveyor's outreach rule.
    PublicBusinessContact,
    /// No consent basis was recorded; the default.
    #[default]
    NotRecorded,
}

impl DiscoveryConsentBasis {
    /// The wire/record spelling of this consent basis.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ExplicitConsent => "explicit_consent",
            Self::PublicBusinessContact => "public_business_contact",
            Self::NotRecorded => "not_recorded",
        }
    }

    /// Whether the basis records consent to contact (`false` for every other basis).
    pub fn claims_consent(self) -> bool {
        matches!(self, Self::ExplicitConsent)
    }
}

/// One evidence source cited by a discovered company or contact.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiscoverySourceIn {
    /// The tenant's active `evidence` document proving the cited field(s).
    pub document_id: Uuid,
    /// The closed source kind (`web_capture`, `research_evidence`, `site_analysis`,
    /// `consent_record`).
    pub kind: DiscoverySourceKind,
}

/// One discovered company with its typed fields and evidence sources.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiscoveryCompanyIn {
    /// The company name.
    pub name: String,
    /// The company domain; normalised to lower case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// The company website.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// Extra typed attributes (JSON object); `discovery_*` keys are refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Value>,
    /// The evidence documents proving the recorded fields; at least one is required.
    pub sources: Vec<DiscoverySourceIn>,
}

/// One discovered contact with its typed fields, consent basis and evidence sources.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiscoveryContactIn {
    /// The contact name.
    pub name: String,
    /// The contact email; normalised to lower case and validated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The contact's role/title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The index into `companies` of the company the contact works at, when linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company_index: Option<u32>,
    /// The recorded consent basis; `explicit_consent` needs a `consent_record` source.
    #[serde(default)]
    pub consent_basis: DiscoveryConsentBasis,
    /// Extra typed attributes (JSON object); `discovery_*` keys are refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Value>,
    /// The evidence documents proving the recorded fields; at least one is required.
    pub sources: Vec<DiscoverySourceIn>,
}

/// `discovery.record` input: one target profile backed run recording typed cards.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiscoveryRecordIn {
    /// The campaign the discovery run serves.
    pub campaign_id: Uuid,
    /// The ICP target profile the discovery targets.
    pub icp_profile_id: Uuid,
    /// The CRM board carrying the typed `crm_company` / `crm_contact` cards.
    pub board_id: Uuid,
    /// The lane the cards are born in.
    pub list_id: Uuid,
    /// The accountable owner (`app_user.id`), an active member of the tenant.
    pub owner_id: Uuid,
    /// The discovered companies.
    pub companies: Vec<DiscoveryCompanyIn>,
    /// The discovered contacts.
    pub contacts: Vec<DiscoveryContactIn>,
}

/// One discovery record as `discovery.record`, `discovery.get` and `discovery.list` return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DiscoveryRecordOut {
    /// The append-only discovery record id.
    pub id: String,
    /// The campaign the discovery run serves.
    pub campaign_id: String,
    /// The ICP target profile the discovery targets.
    pub icp_profile_id: String,
    /// The CRM board carrying the typed cards.
    pub board_id: String,
    /// The lane the cards were born in.
    pub list_id: String,
    /// The accountable owner.
    pub owner_id: String,
    /// How many typed company cards were recorded.
    pub company_count: i32,
    /// How many typed contact cards were recorded.
    pub contact_count: i32,
    /// The immutable payload: created cards, typed fields, sources and evidence documents.
    pub payload: Value,
    /// The recording user, when known.
    pub created_by: Option<String>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// `discovery.get` input: one discovery record of one campaign.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiscoveryGetIn {
    /// The campaign the record belongs to.
    pub campaign_id: Uuid,
    /// The discovery record id.
    pub discovery_id: Uuid,
}

/// `discovery.list` input: one page of a campaign's discovery records.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DiscoveryListIn {
    /// The campaign whose discovery records are listed.
    pub campaign_id: Uuid,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// What one validated evidence source resolves to.
struct ResolvedSource {
    document_id: Uuid,
    snapshot: Value,
}

/// One validated company ready to insert.
struct ValidatedCompany {
    name: String,
    domain: Option<String>,
    website: Option<String>,
    attributes: Map<String, Value>,
    sources: Vec<ResolvedSource>,
}

/// One validated contact ready to insert.
struct ValidatedContact {
    name: String,
    email: Option<String>,
    title: Option<String>,
    company_index: Option<usize>,
    consent_basis: DiscoveryConsentBasis,
    attributes: Map<String, Value>,
    sources: Vec<ResolvedSource>,
}

/// Record typed company/contact cards with their sources from existing captured evidence.
///
/// Every cited source must be an active tenant `document` in the `evidence` category; the
/// source vocabulary is closed (no bought-list path), and an `explicit_consent` contact must
/// cite a `consent_record` source. The typed cards are written through the existing
/// `sales_pipeline` store path, linked to the campaign and their evidence documents by trace
/// links, and registered in the append-only `discovery_record` table in the same transaction.
#[crate::action(
    name = "discovery.record",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn discovery_record(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DiscoveryRecordIn,
) -> Result<HandlerOutput<DiscoveryRecordOut>, ActionError> {
    let action = ctx.action;
    let campaign =
        store::campaign::get_campaign_management_tx(&mut *tx, ctx.tenant, input.campaign_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    let profile = store::icp::get_profile_tx(&mut *tx, ctx.tenant, input.icp_profile_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such target profile"))?;
    if let Some(campaign_profile) = campaign.icp_profile_id
        && campaign_profile != profile.id
    {
        return Err(invalid(
            "icp_profile_id",
            "target_profile_mismatch",
            format!(
                "campaign {} is anchored to target profile {campaign_profile}, not {}",
                campaign.id, profile.id
            ),
        ));
    }
    if !store::campaign::is_tenant_member_tx(&mut *tx, ctx.tenant, input.owner_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(invalid(
            "owner_id",
            "invalid_value",
            "must be an active member of this tenant",
        ));
    }
    if input.companies.is_empty() && input.contacts.is_empty() {
        return Err(invalid(
            "companies",
            "discovery_empty",
            "a discovery run records at least one company or contact card",
        ));
    }
    if input.companies.len() > MAX_DISCOVERY_COMPANIES {
        return Err(invalid(
            "companies",
            "too_many",
            format!("a discovery run carries at most {MAX_DISCOVERY_COMPANIES} companies"),
        ));
    }
    if input.contacts.len() > MAX_DISCOVERY_CONTACTS {
        return Err(invalid(
            "contacts",
            "too_many",
            format!("a discovery run carries at most {MAX_DISCOVERY_CONTACTS} contacts"),
        ));
    }
    for (index, contact) in input.contacts.iter().enumerate() {
        if let Some(company_index) = contact.company_index
            && company_index as usize >= input.companies.len()
        {
            return Err(invalid(
                &format!("contacts[{index}].company_index"),
                "invalid_value",
                format!(
                    "company_index {company_index} is outside the {} companies in this run",
                    input.companies.len()
                ),
            ));
        }
    }

    // Validate every item and resolve every cited evidence document before any write.
    let mut validated_companies = Vec::with_capacity(input.companies.len());
    let mut evidence_ids = BTreeSet::new();
    for (index, company) in input.companies.iter().enumerate() {
        let name = require_non_blank(&format!("companies[{index}].name"), &company.name)?;
        let domain = company.domain.as_deref().and_then(normalize_domain);
        let website = optional_trimmed(company.website.clone());
        let attributes = validate_attributes(
            &format!("companies[{index}].attributes"),
            company.attributes.clone(),
        )?;
        let sources = resolve_sources(
            &mut *tx,
            ctx.tenant,
            &format!("companies[{index}].sources"),
            &company.sources,
            action,
        )
        .await?;
        for source in &sources {
            evidence_ids.insert(source.document_id);
        }
        validated_companies.push(ValidatedCompany {
            name,
            domain,
            website,
            attributes,
            sources,
        });
    }
    let mut validated_contacts = Vec::with_capacity(input.contacts.len());
    for (index, contact) in input.contacts.iter().enumerate() {
        let name = require_non_blank(&format!("contacts[{index}].name"), &contact.name)?;
        let email = match contact
            .email
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            None => None,
            Some(raw) => Some(normalize_address(raw).map_err(|_| {
                invalid(
                    &format!("contacts[{index}].email"),
                    "invalid_address",
                    "the contact email is not a valid email address",
                )
            })?),
        };
        let title = optional_trimmed(contact.title.clone());
        let attributes = validate_attributes(
            &format!("contacts[{index}].attributes"),
            contact.attributes.clone(),
        )?;
        if contact.consent_basis == DiscoveryConsentBasis::ExplicitConsent
            && !contact
                .sources
                .iter()
                .any(|source| source.kind == DiscoverySourceKind::ConsentRecord)
        {
            return Err(invalid(
                &format!("contacts[{index}].sources"),
                "discovery_consent_evidence_required",
                "explicit_consent requires a cited consent_record source document",
            ));
        }
        let sources = resolve_sources(
            &mut *tx,
            ctx.tenant,
            &format!("contacts[{index}].sources"),
            &contact.sources,
            action,
        )
        .await?;
        for source in &sources {
            evidence_ids.insert(source.document_id);
        }
        validated_contacts.push(ValidatedContact {
            name,
            email,
            title,
            company_index: contact.company_index.map(|index| index as usize),
            consent_basis: contact.consent_basis,
            attributes,
            sources,
        });
    }

    let record_id = Uuid::now_v7();
    let actor = recorded_actor(ctx.actor_id);
    let mut companies_created = Vec::with_capacity(validated_companies.len());
    let mut company_card_ids = Vec::with_capacity(validated_companies.len());
    for company in &validated_companies {
        let sources_value: Vec<Value> = company
            .sources
            .iter()
            .map(|source| source.snapshot.clone())
            .collect();
        let mut attributes = company.attributes.clone();
        attributes.insert(
            "discovery_sources".to_owned(),
            Value::Array(sources_value.clone()),
        );
        attributes.insert(
            "discovery_campaign_id".to_owned(),
            json!(campaign.id.to_string()),
        );
        attributes.insert(
            "discovery_icp_profile_id".to_owned(),
            json!(profile.id.to_string()),
        );
        let meta = json!({
            "sales_company": true,
            "owner_id": input.owner_id.to_string(),
            "discovery": true,
            "discovery_record_id": record_id.to_string(),
            "campaign_id": campaign.id.to_string(),
            "icp_profile_id": profile.id.to_string(),
        });
        let card = store::sales_pipeline::insert_typed_card_tx(
            &mut *tx,
            ctx.tenant,
            input.board_id,
            input.list_id,
            store::sales_pipeline::COMPANY_CARD_TYPE_CODE,
            "CRM company",
            &company.name,
            actor,
            &meta,
        )
        .await
        .map_err(|error| pipeline_error(error, action))?;
        let row = store::sales_pipeline::insert_company_tx(
            &mut *tx,
            ctx.tenant,
            &store::sales_pipeline::NewCompany {
                card_id: card.id,
                name: company.name.clone(),
                domain: company.domain.clone(),
                website: company.website.clone(),
                owner_id: input.owner_id,
                attributes: Value::Object(attributes),
            },
        )
        .await
        .map_err(|error| store_error(error, action))?;
        link_card_evidence_traces(
            &mut *tx,
            ctx.tenant,
            campaign.id,
            card.id,
            record_id,
            &company.sources,
            action,
        )
        .await?;
        company_card_ids.push(card.id);
        companies_created.push(json!({
            "company_id": row.id.to_string(),
            "card_id": row.card_id.to_string(),
            "name": row.name,
            "domain": row.domain,
            "website": row.website,
            "sources": sources_value,
        }));
    }

    let mut contacts_created = Vec::with_capacity(validated_contacts.len());
    for contact in &validated_contacts {
        let sources_value: Vec<Value> = contact
            .sources
            .iter()
            .map(|source| source.snapshot.clone())
            .collect();
        let mut attributes = contact.attributes.clone();
        attributes.insert(
            "discovery_sources".to_owned(),
            Value::Array(sources_value.clone()),
        );
        attributes.insert(
            "discovery_campaign_id".to_owned(),
            json!(campaign.id.to_string()),
        );
        attributes.insert(
            "discovery_icp_profile_id".to_owned(),
            json!(profile.id.to_string()),
        );
        attributes.insert(
            "consent_basis".to_owned(),
            json!(contact.consent_basis.as_str()),
        );
        attributes.insert(
            "consent_to_contact".to_owned(),
            json!(contact.consent_basis.claims_consent()),
        );
        let meta = json!({
            "sales_contact": true,
            "owner_id": input.owner_id.to_string(),
            "discovery": true,
            "discovery_record_id": record_id.to_string(),
            "campaign_id": campaign.id.to_string(),
            "icp_profile_id": profile.id.to_string(),
            "consent_basis": contact.consent_basis.as_str(),
            "consent_to_contact": contact.consent_basis.claims_consent(),
        });
        let card = store::sales_pipeline::insert_typed_card_tx(
            &mut *tx,
            ctx.tenant,
            input.board_id,
            input.list_id,
            store::sales_pipeline::CONTACT_CARD_TYPE_CODE,
            "CRM contact",
            &contact.name,
            actor,
            &meta,
        )
        .await
        .map_err(|error| pipeline_error(error, action))?;
        let row = store::sales_pipeline::insert_contact_tx(
            &mut *tx,
            ctx.tenant,
            &store::sales_pipeline::NewContact {
                card_id: card.id,
                name: contact.name.clone(),
                email: contact.email.clone(),
                title: contact.title.clone(),
                owner_id: input.owner_id,
                attributes: Value::Object(attributes),
            },
        )
        .await
        .map_err(|error| store_error(error, action))?;
        let company_card_id = contact
            .company_index
            .and_then(|index| company_card_ids.get(index).copied());
        if let Some(company_card_id) = company_card_id {
            store::sales_pipeline::insert_contact_company_link_tx(
                &mut *tx,
                ctx.tenant,
                &store::sales_pipeline::NewContactCompanyLink {
                    contact_card_id: card.id,
                    company_card_id,
                    relation: "works_at".to_owned(),
                    role_title: contact.title.clone(),
                    is_primary: true,
                    created_by: actor,
                },
            )
            .await
            .map_err(|error| store_error(error, action))?;
        }
        link_card_evidence_traces(
            &mut *tx,
            ctx.tenant,
            campaign.id,
            card.id,
            record_id,
            &contact.sources,
            action,
        )
        .await?;
        contacts_created.push(json!({
            "contact_id": row.id.to_string(),
            "card_id": row.card_id.to_string(),
            "name": row.name,
            "email": row.email,
            "title": row.title,
            "company_card_id": company_card_id.map(|id| id.to_string()),
            "consent_basis": contact.consent_basis.as_str(),
            "consent_to_contact": contact.consent_basis.claims_consent(),
            "sources": sources_value,
        }));
    }

    let evidence_document_ids: Vec<Value> = evidence_ids
        .iter()
        .map(|id| json!(id.to_string()))
        .collect();
    for document_id in &evidence_ids {
        link_trace_tx(
            &mut *tx,
            ctx.tenant,
            "campaign",
            campaign.id,
            "document",
            *document_id,
            json!({
                "action": "discovery.record",
                "discovery_record_id": record_id.to_string(),
                "role": "evidence_source",
            }),
            action,
        )
        .await?;
    }
    let company_count = companies_created.len() as i32;
    let contact_count = contacts_created.len() as i32;
    let payload = json!({
        "kind": "discovery_record",
        "version": 1,
        "campaign_id": campaign.id.to_string(),
        "icp_profile_id": profile.id.to_string(),
        "target_profile": {
            "id": profile.id.to_string(),
            "name": profile.name.clone(),
            "strategy_set_id": profile.strategy_set_id.to_string(),
            "source_document_id": profile.source_document_id.to_string(),
        },
        "companies": companies_created,
        "contacts": contacts_created,
        "evidence_document_ids": evidence_document_ids,
        "source_kinds": [
            "web_capture",
            "research_evidence",
            "site_analysis",
            "consent_record",
        ],
        "no_bought_lists": true,
        "consent_rule": "explicit_consent requires a consent_record source; no other basis records consent to contact",
        "summary": format!(
            "campaign {} target_profile {}: {} company card(s), {} contact card(s), {} evidence document(s)",
            campaign.id,
            profile.id,
            company_count,
            contact_count,
            evidence_ids.len(),
        ),
        "generated_by_action": "discovery.record",
    });
    let record = store::discovery::insert_discovery_record_tx(
        &mut *tx,
        ctx.tenant,
        &store::discovery::NewDiscoveryRecord {
            id: record_id,
            campaign_id: campaign.id,
            icp_profile_id: profile.id,
            board_id: input.board_id,
            list_id: input.list_id,
            owner_id: input.owner_id,
            company_count,
            contact_count,
            payload: &payload,
            created_by: actor,
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::created(discovery_out(record)))
}

/// Read one discovery record of one campaign in the caller's tenant.
#[crate::action(
    name = "discovery.get",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn discovery_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DiscoveryGetIn,
) -> Result<HandlerOutput<DiscoveryRecordOut>, ActionError> {
    let action = ctx.action;
    if store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::resource_not_found("such campaign"));
    }
    let record = store::discovery::get_discovery_record_tx(
        &mut *tx,
        ctx.tenant,
        input.campaign_id,
        input.discovery_id,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| ActionError::resource_not_found("such discovery record"))?;
    Ok(HandlerOutput::ok(discovery_out(record)))
}

/// One page of a campaign's discovery records in the caller's tenant, newest first.
#[crate::action(
    name = "discovery.list",
    version = 1,
    kind = "internal",
    scopes = ["cards:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn discovery_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DiscoveryListIn,
) -> Result<Page<DiscoveryRecordOut>, ActionError> {
    let action = ctx.action;
    if store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::resource_not_found("such campaign"));
    }
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_cursor",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows = store::discovery::list_discovery_records_tx(
        &mut *tx,
        ctx.tenant,
        input.campaign_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(discovery_out).collect(),
        next_cursor,
    })
}

/// Resolve and validate one item's cited evidence sources before any write.
async fn resolve_sources(
    conn: &mut PgConnection,
    tenant: TenantId,
    field: &str,
    sources: &[DiscoverySourceIn],
    action: &str,
) -> Result<Vec<ResolvedSource>, ActionError> {
    if sources.is_empty() {
        return Err(invalid(
            field,
            "discovery_source_required",
            "every discovered company and contact must cite at least one evidence source",
        ));
    }
    if sources.len() > MAX_SOURCES_PER_ITEM {
        return Err(invalid(
            field,
            "too_many",
            format!("an item cites at most {MAX_SOURCES_PER_ITEM} evidence sources"),
        ));
    }
    let mut resolved = Vec::with_capacity(sources.len());
    for (index, source) in sources.iter().enumerate() {
        let document = store::document::get_document_tx(&mut *conn, tenant, source.document_id)
            .await
            .map_err(|error| document_error(error, action))?;
        let Some(document) = document else {
            return Err(invalid(
                &format!("{field}[{index}].document_id"),
                "discovery_source_missing",
                "the cited source document does not exist in this tenant",
            ));
        };
        if document.status != "active" {
            return Err(invalid(
                &format!("{field}[{index}].document_id"),
                "discovery_source_inactive",
                format!(
                    "the cited source document is {:?}, not active",
                    document.status
                ),
            ));
        }
        if document.category.as_deref() != Some(EVIDENCE_CATEGORY) {
            return Err(invalid(
                &format!("{field}[{index}].document_id"),
                "discovery_source_not_evidence",
                "the cited source must be an active evidence document (document.category = \
                 'evidence'); a bought list or arbitrary document is refused",
            ));
        }
        // A consent source must be a consent record on the server side (document.meta.kind),
        // never a caller-supplied label on an arbitrary evidence document.
        if source.kind == DiscoverySourceKind::ConsentRecord
            && document.meta.get("kind").and_then(Value::as_str) != Some("consent_record")
        {
            return Err(invalid(
                &format!("{field}[{index}].document_id"),
                "discovery_consent_document_required",
                "an explicit_consent source must be an active evidence document whose \
                 meta.kind is 'consent_record'",
            ));
        }
        let has_content = document
            .content_hash
            .as_deref()
            .is_some_and(|hash| !hash.trim().is_empty())
            || document
                .body
                .as_deref()
                .is_some_and(|body| !body.trim().is_empty());
        if !has_content {
            return Err(invalid(
                &format!("{field}[{index}].document_id"),
                "discovery_source_has_no_content",
                "the cited source document carries no content hash or body",
            ));
        }
        resolved.push(ResolvedSource {
            document_id: document.id,
            snapshot: json!({
                "document_id": document.id.to_string(),
                "kind": source.kind.as_str(),
                "title": document.title,
                "content_hash": document.content_hash,
                "external_ref": document.external_ref,
                "status": document.status,
            }),
        });
    }
    Ok(resolved)
}

/// Link the campaign and one typed card to each cited evidence document (truth-keeping trace
/// edges, tolerated when an edge already exists).
#[allow(clippy::too_many_arguments)]
async fn link_card_evidence_traces(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    card_id: Uuid,
    record_id: Uuid,
    sources: &[ResolvedSource],
    action: &str,
) -> Result<(), ActionError> {
    link_trace_tx(
        conn,
        tenant,
        "campaign",
        campaign_id,
        "card",
        card_id,
        json!({
            "action": "discovery.record",
            "discovery_record_id": record_id.to_string(),
            "role": "discovered_card",
        }),
        action,
    )
    .await?;
    for source in sources {
        link_trace_tx(
            conn,
            tenant,
            "card",
            card_id,
            "document",
            source.document_id,
            json!({
                "action": "discovery.record",
                "discovery_record_id": record_id.to_string(),
                "kind": source
                    .snapshot
                    .get("kind")
                    .and_then(Value::as_str)
                    .unwrap_or("evidence"),
            }),
            action,
        )
        .await?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn link_trace_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    from_type: &str,
    from_id: Uuid,
    to_type: &str,
    to_id: Uuid,
    meta: Value,
    action: &str,
) -> Result<(), ActionError> {
    store::trace_link::insert_trace_link_if_absent_tx(
        conn,
        tenant,
        &store::trace_link::NewTraceLink {
            from_type: from_type.to_owned(),
            from_id,
            to_type: to_type.to_owned(),
            to_id,
            kind: "traces".to_owned(),
            meta,
        },
    )
    .await
    .map_err(|error| trace_error(error, action))?;
    Ok(())
}

fn discovery_out(record: store::discovery::DiscoveryRecord) -> DiscoveryRecordOut {
    DiscoveryRecordOut {
        id: record.id.to_string(),
        campaign_id: record.campaign_id.to_string(),
        icp_profile_id: record.icp_profile_id.to_string(),
        board_id: record.board_id.to_string(),
        list_id: record.list_id.to_string(),
        owner_id: record.owner_id.to_string(),
        company_count: record.company_count,
        contact_count: record.contact_count,
        payload: record.payload,
        created_by: record.created_by.map(|id| id.to_string()),
        created_at: record.created_at,
    }
}

fn require_non_blank(field: &str, raw: &str) -> Result<String, ActionError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(invalid(field, "required", "must not be empty"));
    }
    Ok(trimmed.to_owned())
}

fn normalize_domain(raw: &str) -> Option<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    (!trimmed.is_empty()).then_some(trimmed)
}

fn optional_trimmed(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn validate_attributes(field: &str, raw: Option<Value>) -> Result<Map<String, Value>, ActionError> {
    let value = match raw {
        None | Some(Value::Null) => json!({}),
        Some(value) if value.is_object() => value,
        _ => {
            return Err(invalid(field, "invalid_value", "must be a JSON object"));
        }
    };
    let map = value.as_object().cloned().unwrap_or_default();
    if let Some(key) = map.keys().find(|key| {
        key.starts_with("discovery_")
            || matches!(
                key.as_str(),
                "sources" | "consent_basis" | "consent_to_contact"
            )
    }) {
        return Err(invalid(
            field,
            "reserved_attribute",
            format!("attribute {key:?} is reserved for the discovery record"),
        ));
    }
    Ok(map)
}

fn pipeline_error(
    error: store::sales_pipeline::SalesPipelineStoreError,
    action: &str,
) -> ActionError {
    use store::sales_pipeline::SalesPipelineStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::Board(error) => match error {
            store::BoardStoreError::Database(error) => store_error(error, action),
            store::BoardStoreError::Parent(parent) => crate::control::parent_error(parent, action),
            store::BoardStoreError::List(error) => match error {
                store::ListStoreError::Database(error) => store_error(error, action),
                store::ListStoreError::Parent(parent) => {
                    crate::control::parent_error(parent, action)
                }
                other => {
                    tracing::error!(%other, action, "discovery: lane error");
                    ActionError::internal()
                }
            },
            other => {
                tracing::error!(%other, action, "discovery: board error");
                ActionError::internal()
            }
        },
        E::List(error) => match error {
            store::ListStoreError::Database(error) => store_error(error, action),
            store::ListStoreError::Parent(parent) => crate::control::parent_error(parent, action),
            other => {
                tracing::error!(%other, action, "discovery: lane error");
                ActionError::internal()
            }
        },
        E::Card(error) => match error {
            store::CardStoreError::Database(error) => store_error(error, action),
            store::CardStoreError::Parent(parent) => crate::control::parent_error(parent, action),
            store::CardStoreError::ListNotFound => ActionError::resource_not_found("such list"),
            store::CardStoreError::ParentCardOnAnotherBoard => invalid(
                "parent_card_id",
                "invalid_value",
                "the parent card is on another board",
            ),
            store::CardStoreError::Feature(_) => ActionError::internal(),
        },
        E::ListNotFound => ActionError::resource_not_found("such list"),
        E::ListBoardMismatch => invalid(
            "list_id",
            "invalid_value",
            "the lane is not on the given board",
        ),
        E::MissingCardType => ActionError::internal(),
    }
}

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}
