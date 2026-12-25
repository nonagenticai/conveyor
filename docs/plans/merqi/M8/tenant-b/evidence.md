---
document: merqi/M8/tenant-b/evidence
version: 1
status: draft
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
category: evidence
related_project: M8
tenant: raisemyticket
tenant_role: B
site_slug: raisemytickets
subject: raisemytickets
rationale: "prepared evidence for raisemytickets (tenant B) strategy + brand content — local definitions, live-pending; live tenant-B authoring through documents.* and strategy.* and person approval of every claim and the brand identity are live-pending owner acts; no approval row, live row or agent self-approval is claimed."
---

# raisemytickets (tenant B) strategy + brand set — evidence record (local definitions, live-pending)

**Status: local definitions — live-pending. This record writes nothing, approves nothing and
claims no live row.** It accompanies [version 1 of the package](README.md)
([`strategy-set.json`](strategy-set.json), [`strategy.md`](strategy.md),
[`brand-facts.json`](brand-facts.json)) for subject **raisemytickets** in tenant B
(`raisemyticket`, site slug `raisemytickets`). The owner acts that author the package in the live
tenant and person-approve every claim and the brand identity are recorded here as **live-pending
owner acts**. The machine-readable record is [`evidence.json`](evidence.json).

| Field | Value |
|---|---|
| Package | `docs/plans/merqi/M8/tenant-b/` (version 1) |
| Subject | raisemytickets |
| Tenant | tenant B — `raisemyticket` (site slug `raisemytickets`) |
| Status | **local definitions — live-pending** (local package only) |
| Live authoring | **live-pending** — no `documents.*` or `strategy.*` invocation occurred |
| Person approval | **live-pending** — no approval row exists for any claim or the brand identity |
| Agent self-approval | **not claimed** — refused by M8 (human principal approver, distinct from requester) |
| Local harness | `bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.1` … `WVE.4.4` (static, offline) |

## 1. Live tenant-B authoring — live-pending owner acts

Each act below is a governed owner act in tenant `raisemyticket` through the existing
`documents.*` and `strategy.*` actions (`docs/plans/merqi/M8/strategy-capability.md` § Design;
`crates/actions/src/strategy.rs`). **None has run.**

| Act | Action | Scope | Status |
|---|---|---|---|
| LA-01 | `documents.compose` | Compose the strategy set document and the cited source/evidence documents in tenant `raisemyticket` through the existing `documents.*` path. | live-pending |
| LA-02 | `documents.request_publish` | Request publication of each source/evidence document and the strategy and brand identity documents after review. | live-pending |
| LA-03 | `documents.publish` | Publish each cited source document so `strategy.claim_add` can cite an active, published tenant document; publish the strategy set and brand identity documents only after person approval. | live-pending |
| LA-04 | `strategy.set_create` | Create the raisemytickets strategy set in tenant `raisemyticket` with the positioning, ICP, personas and messaging from `strategy-set.json`. | live-pending |
| LA-05 | `strategy.claim_add` | Add every claim B-01…B-32 with `source_id` (the tenant-published document supporting the cited repository path and section) and `source_ref`. | live-pending |
| LA-06 | `strategy.brand_identity_set` | Set the raisemytickets brand identity (name, voice, visuals, narrative and Perceived Value Index candidate identity) with caller-recorded `brand_facts` and provenance from `brand-facts.json` (`source: "caller"`; recorded colour `#0B1437`; unavailable fields stay GAPs). | live-pending |
| LA-07 | `strategy.claim_use` | Consume a claim only after its person approval holds for the current version; an unapproved claim or brand identity is refused. | live-pending |

The live campaign run is additionally live-pending: `campaign.create` in tenant B requires the
tenant's own anchored strategy set and a published course-of-action element, a reviewed brief, an
accountable seat, a programme/project and a CRM board/list (`docs/plans/merqi/wave-e/client-tenant-campaigns.md`
§ What exists at HEAD). It is blocked by the Wave D tenant A proof (#3164, #3337) and owner
approval; no tenant B campaign live run is claimed.

## 2. Person approval of every claim and the brand identity — live-pending

M8 requires a person to approve every claim and the brand identity: `approvals.request` then
`approvals.decide` at gate `strategy.claim.approve` (target `strategy_claim/<claim-id>`) and gate
`strategy.brand_identity.approve` (target `strategy_brand_identity/<identity-id>`), with a human
principal approver distinct from the requester; an agent principal is refused as approver
(`docs/plans/merqi/M8/strategy-capability.md` § Person approval). Approval records the approver,
the version and the timestamp; an unapproved claim or identity cannot be used or published.

**No approval row exists for any claim or the brand identity.** Every row below is
`live-pending`, with `approval_id`, `approved_by` and `approved_at` all null.

| Claim | Gate | Target | Approver requirement | Status |
|---|---|---|---|---|
| B-01 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-01>` | human principal, distinct from requester | live-pending |
| B-02 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-02>` | human principal, distinct from requester | live-pending |
| B-03 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-03>` | human principal, distinct from requester | live-pending |
| B-04 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-04>` | human principal, distinct from requester | live-pending |
| B-05 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-05>` | human principal, distinct from requester | live-pending |
| B-06 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-06>` | human principal, distinct from requester | live-pending |
| B-07 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-07>` | human principal, distinct from requester | live-pending |
| B-08 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-08>` | human principal, distinct from requester | live-pending |
| B-09 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-09>` | human principal, distinct from requester | live-pending |
| B-10 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-10>` | human principal, distinct from requester | live-pending |
| B-11 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-11>` | human principal, distinct from requester | live-pending |
| B-12 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-12>` | human principal, distinct from requester | live-pending |
| B-13 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-13>` | human principal, distinct from requester | live-pending |
| B-14 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-14>` | human principal, distinct from requester | live-pending |
| B-15 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-15>` | human principal, distinct from requester | live-pending |
| B-16 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-16>` | human principal, distinct from requester | live-pending |
| B-17 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-17>` | human principal, distinct from requester | live-pending |
| B-18 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-18>` | human principal, distinct from requester | live-pending |
| B-19 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-19>` | human principal, distinct from requester | live-pending |
| B-20 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-20>` | human principal, distinct from requester | live-pending |
| B-21 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-21>` | human principal, distinct from requester | live-pending |
| B-22 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-22>` | human principal, distinct from requester | live-pending |
| B-23 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-23>` | human principal, distinct from requester | live-pending |
| B-24 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-24>` | human principal, distinct from requester | live-pending |
| B-25 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-25>` | human principal, distinct from requester | live-pending |
| B-26 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-26>` | human principal, distinct from requester | live-pending |
| B-27 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-27>` | human principal, distinct from requester | live-pending |
| B-28 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-28>` | human principal, distinct from requester | live-pending |
| B-29 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-29>` | human principal, distinct from requester | live-pending |
| B-30 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-30>` | human principal, distinct from requester | live-pending |
| B-31 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-31>` | human principal, distinct from requester | live-pending |
| B-32 | `strategy.claim.approve` | `strategy_claim/<claim-id of B-32>` | human principal, distinct from requester | live-pending |
| Brand identity | `strategy.brand_identity.approve` | `strategy_brand_identity/<identity-id of raisemytickets brand identity>` | human principal, distinct from requester | live-pending |

**No agent self-approval is claimed.** The approver must be a human principal
(`ctx.actor_kind == "user"`), the requester must differ from the approver, and an agent principal
is refused as approver.

## 3. Tenant boundary — no cross-tenant reads

Tenant B is isolated by row-level security on the tenant-scoped tables `campaign`, `lead`,
`sales_transition`, `lead_qualification`, `lead_handover`, `strategy_set`, `strategy_claim`,
`strategy_brand_fact`, `strategy_brand_identity`, `conversation` and `conversation_turn`; no row
crosses the tenant boundary and no data is shared across tenants.

## 4. What this does not claim

- **No live invocation.** No `documents.compose`, `documents.request_publish`,
  `documents.publish`, `strategy.set_create`, `strategy.claim_add`, `strategy.brand_identity_set`,
  `strategy.claim_use`, `campaign.create`, `lead.*` or `conversations.*` call occurred.
- **No live row.** No tenant document id, strategy set id, claim id, brand identity id, brand
  fact id, campaign, lead, conversation or `strategy_brand_fact` row is claimed.
- **No approval.** No approval row, `approval_id`, `approved_by`, `approved_at` or `approved`
  status is claimed for any claim or the brand identity.
- **No agent self-approval.** Not claimed; refused by the M8 Person approval rule.
- **No database, migration or GitHub write.** No live database row, migration, GitHub write or
  live tenant read was performed by this package.
- **No commercial or market claim.** No price, offer, CTA, campaign, market size, segment
  sizing, buyer title or PVI score is authored.
- **No live campaign.** No tenant B campaign, lead, conversation or measurement has run live;
  the live run is blocked by the Wave D tenant A proof (#3164, #3337) and owner approval.

## 5. Live-pending decisions

| ID | Decision | Status | Detail |
|---|---|---|---|
| PD-01 | Canonical tagline, wordmark casing and brand fact gaps | live-pending | Recorded variant `Ask RaiseMyTickets — live demo` (site-parity § 2.2); name variants `RaiseMyTickets`, `raisemytickets.com`, `raisemytickets`; web-chat display colour `#0B1437`. Light/dark palettes, brand mark and typography are unavailable GAPs — no published source records them, so none is invented. The owner selects. |
| PD-02 | Perceived Value Index definition, dimensions, formula and score | live-pending | No published Perceived Value Index definition, dimensions, formula or score exists in the repository; `perceived_value_index` is recorded as a candidate identity with scoring live-pending. |
| PD-03 | External ICP firmographics, market sizing and buyer titles | live-pending | Published sources name the product application and the estate roles only; external market sizing and buyer titles are not recorded in a published document. |
| PD-04 | Commercial model (price, revenue, unit cost) and offers | live-pending | `docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md` § 2 records the commercial model as GAP; no price, offer, CTA or revenue claim is authored. |
| PD-05 | Tenant source documents and `source_id`s for every claim | live-pending | Repository citations must be composed and published as tenant documents (or an evidence record) in tenant `raisemyticket` before `strategy.claim_add` can cite them as active, published tenant documents; no such row exists. |
| PD-06 | Person approval of every claim and the brand identity | live-pending | Every claim (B-01…B-32) and the brand identity require `approvals.request` then `approvals.decide` by a human principal distinct from the requester; no approval row exists and no agent self-approval is claimed. |
| PD-07 | Live tenant B campaign run | live-pending | Blocked by the Wave D tenant A live run (#3164, #3337) and owner approval; no tenant B campaign live run is claimed. |
| PD-08 | Subject identity modelling (free-text `strategy_set.subject`) | live-pending | `strategy_set.subject` is free text today; the tenant/product-application subject identity is unmodelled in the existing programme model and remains a live-pending owner decision. |

## 6. Local checks

- `bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.1` — tenant B/C grounded packages,
  every claim resolves to a published repository document and section with its evidence quote,
  brand identity grounded in recorded brand facts with honest GAPs; includes negative fixtures.
- `bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.2` — tenant isolation declarations and
  RLS migration/table checks for campaigns, leads, conversations and strategy tables; includes
  negative fixtures.
- `bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.3` — commonpractice and raisemyticket
  served by the same five `strategy.*` actions, canonical provisioning slugs and no forked
  procedure; includes negative fixtures.
- `bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.4` — live-pending authoring and
  person-approval evidence, no live claim; includes negative fixtures.

See [`evidence.json`](evidence.json) for the machine-readable record.
