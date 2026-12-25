---
document: merqi/M8/tenant-b/strategy
version: 1
status: draft
project: M8
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
tenant: raisemyticket
tenant_role: B
site_slug: raisemytickets
subject: raisemytickets
---

# raisemytickets — strategy and brand set (tenant B)

**Status: local definitions — live-pending.** Local Wave E.4 definition only: no live tenant-B
authoring and no person approval has run. This is the human-readable rendering of
[`strategy-set.json`](strategy-set.json), version 1. No tenant document, strategy set, claim,
brand identity, campaign, lead, conversation or approval row exists in the live tenant; the owner
acts are listed in [`evidence.md`](evidence.md) and [`evidence.json`](evidence.json).
Machine-readable source of truth: [`strategy-set.json`](strategy-set.json); recorded brand facts:
[`brand-facts.json`](brand-facts.json).

## Positioning

**Statement.** raisemytickets.com is the ticketing-sales product application in the conveyor
estate: conveyor authors and publishes its marketing, sales and website content from an
evidence-backed, person-approved strategy and brand set, while its conversation runtime stays the
separate agent platform (B-01, B-02, B-03, B-04, B-05).

**Market.** The ticketing-sales audience of raisemytickets.com, served through tenant B (tenant
slug `raisemyticket`, site slug `raisemytickets`) beside tenant A (merqi) and tenant C
(`commonpractice`). The recorded current tenants are `nonagentic` (software), `AHTAPol`
(health-technology-assessment) and `w2v` (media); raisemytickets.com is a product application,
not one of those tenants (B-01, B-10, B-23, B-32).

**Category.** Ticketing-sales product application whose marketing, sales and website content
conveyor authors and publishes into a shared website harness it does not own (B-01, B-02, B-03,
B-05, B-13).

**Value proposition.** Pull-based marketing, website content and campaign work for
raisemytickets.com, authorised through a person-approved strategy + brand set and run through the
same tenant-scoped conveyor procedures and actions proven first in tenant A (B-02, B-15, B-16,
B-18, B-24, B-25, B-26).

**Differentiator.** One governed operating model in tenant B: strategy + brand set, campaign,
lead capture/qualification/handover and diagnostics, with every claim citing a published source,
a person approving every claim and the brand identity, no forked procedure, no shared data across
tenants and no external CRM (B-15, B-17, B-18, B-19, B-24, B-25, B-26).

Derived from claims: B-01, B-02, B-03, B-04, B-05, B-10, B-13, B-15, B-16, B-17, B-18, B-19, B-21,
B-23, B-24, B-25, B-26, B-29, B-32.

**Live-pending.** External market sizing, firmographics and buyer titles for raisemytickets.com
are not recorded in published repository sources; no segment size or buyer title is invented. No
pricing, offer, revenue or unit-cost model is recorded (`BUSINESS-ARCHITECTURE.md` § 2 records the
commercial model as GAP).

## ICP

**Label.** The ticketing-sales product-application audience of raisemytickets.com, delivered as
client tenant B (`raisemyticket`) under the same procedures as tenant A (B-01, B-10, B-15, B-23).

**First subject.** raisemytickets in tenant B (tenant slug `raisemyticket`, site slug
`raisemytickets`) (B-01, B-10, B-15, B-23, B-27, B-32).

**Provisioned tenants** (B-10, B-23):

| Tenant slug | Role | Industry |
|---|---|---|
| `raisemyticket` | B | ticketing sales (raisemytickets.com product application) |
| `merqi` | A | not recorded in the cited source (GAP) |
| `commonpractice` | C | not recorded in the cited source (GAP) |

**Recorded estate tenants** (B-32): `nonagentic` (software), `AHTAPol`
(health-technology-assessment), `w2v` (media).

**Product applications served** (B-01, B-02, B-05, B-30): raisemytickets.com, conveyor itself,
merqi.nl, the w2v media estate.

**Fit signals.**

- A ticketing-sales product application whose conversation runtime is the separate agent
  platform, with conveyor authoring its marketing, sales and website content (B-01, B-02, B-04).
- Website content published into a shared website harness the conveyor does not own, with the
  website model one app on three site slugs and commerce-first sections (B-03, B-05, B-11, B-13,
  B-14).
- Pull-based marketing and content run inside the same governed system — strategy and brand set,
  campaign, lead qualification and handover — with no bought lists, no bulk spam and no sales
  pipeline (B-16, B-25).
- A client tenant beside tenant A and tenant C that reuses the same procedures and actions under
  its own tenant row-level security, with no forked procedure and no cross-tenant sharing (B-10,
  B-15, B-17, B-23, B-25, B-27).
- Evidence-backed claims with person approval and a strict `campaign.create` anchored to the
  tenant's own strategy set and a published course-of-action element (B-18, B-19, B-21, B-24,
  B-26).
- Marketing and sales work rides the existing Portfolio & plan destinations as work and walk
  role presets, with no new Marketing or Sales rooms (B-28).

**Live-pending.** External ICP firmographics, segment sizing and buyer titles are not recorded in
published sources. No pricing, revenue or unit-cost model is recorded. No subject-specific
strategy approval exists.

## Personas

| ID | Persona | Role basis | Needs | Message claims |
|---|---|---|---|---|
| PER-01 | RaiseMyTickets product-application audience | SH-08; BA-11 | Pull-based marketing and content for raisemytickets.com; conversation runtime via the separate agent platform; person-approved claims and brand identity | B-01, B-02, B-03, B-04, B-05, B-06, B-07, B-12, B-16 |
| PER-02 | Tenant operator (tenant B) | SH-06; BA-01..BA-03 | Tenant-scoped defaults; auditable, licensed work inside the same record; isolation and no shared data across tenants; no external CRM | B-10, B-11, B-12, B-13, B-17, B-23, B-25, B-27, B-28 |
| PER-03 | Delivery team and agent session | SH-05; BA-09 | Same procedures/actions as tenant A under tenant B RLS; cited sources; strict campaign.create; no agent self-approval | B-15, B-17, B-18, B-19, B-21, B-22, B-24, B-26, B-27 |
| PER-04 | Programme owner / SRO | SH-01; BA-04 | Coherent capability and benefits; person-approved strategy and brand identity; decisions auditable at the single decision | B-10, B-15, B-17, B-18, B-20, B-29 |
| PER-05 | Marketing/sales staff (role preset) | Marketing staff role preset; D5 | Campaigns/targets/content on existing destinations; commerce-first site sections; governed email.send; person-approved claims | B-06, B-11, B-12, B-16, B-25, B-26, B-28 |

Persona evidence: `docs/conveyor-strategy-architecture-2026-12-19/ARCHITECTURE-VISION.md` § 2
(Stakeholders and concerns), SH-01, SH-05, SH-06, SH-08; D5 decision.

## Evidence-backed claims

Every claim cites an existing published repository document and section. Claim `evidence_quotes`
and resolution are mechanically checked by
`bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.1`. Every claim is **live-pending person
approval**; none is approved.

| ID | Claim | Source (document § section) | Approval |
|---|---|---|---|
| B-01 | raisemytickets.com is a product application in the ticketing-sales domain, and its conversation runtime is the separate agent platform. | `docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md` § 2. Business model and operating model | live-pending |
| B-02 | For product applications including raisemytickets.com, the conveyor authors and publishes the marketing, sales and website content; it does not absorb the product application's runtime (D80, D82). | `docs/SPEC_V2.md` § 0.4 Product applications and tenants | live-pending |
| B-03 | Website scaffolding and hosting are a separate harness repository that the product sites share; the conveyor authors and publishes content into it and does not own the harness, with W1 as the boundary. | `docs/SPEC_V2.md` § 0.4 Product applications and tenants | live-pending |
| B-04 | The agent platform stays a separate product and an MCP consumer of the conveyor, and it also powers the raisemytickets.com conversation. | `docs/SPEC_V2.md` § 15.1 V2 decisions (D28–D100; D1–D27 of V1 stand, except D14 and D22 as amended below) | live-pending |
| B-05 | merqi.nl, raisemytickets.com, the w2v estate and future tenant applications are product applications whose marketing, sales and website content the conveyor authors and publishes into a separate shared harness it does not own (D82). | `docs/SPEC_V2.md` § 15.1 V2 decisions (D28–D100; D1–D27 of V1 stand, except D14 and D22 as amended below) | live-pending |
| B-06 | The RaiseMyTickets web-chat demo page is titled 'Ask RaiseMyTickets — live demo', and its widget session displays title 'RaiseMyTickets' with display colour '#0B1437', CSAT and attachments enabled. | `docs/plans/web-presence/site-parity-inventory.md` § 2.2 raisemytickets.com — the widget is already on `agent` | live-pending |
| B-07 | chat.raisemytickets.com is a static chat.html served by the RMT site's own nginx; its widget is the agent platform widget and RMT does not consume chat-bridge or care-bus today. | `docs/plans/web-presence/site-parity-inventory.md` § 2.2 raisemytickets.com — the widget is already on `agent` | live-pending |
| B-08 | raisemytickets.com carries one locale (en), 11 source HTML pages, 6 dist HTML files, one page per locale, 4 sitemap entries and no hreflang alternates. | `docs/plans/web-presence/site-parity-inventory.md` § 4. Per-site recreation checklist | live-pending |
| B-09 | raisemytickets.com is built with make build → scripts/build.py, verified with make verify = build + i18n extract/audit/leak + dist-drift, runs ci-cd.yaml, and carries 2,163 LOC / 10 files of Python to remove. | `docs/plans/web-presence/site-parity-inventory.md` § 4. Per-site recreation checklist | live-pending |
| B-10 | D12 ruling 8 defines tenant C = commonpractice as its own tenant beside A (merqi) and B (RMT). | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| B-11 | Websites v1 sections are commerce-first: hero, prose, pricing/plans, FAQ, form/CTA; blog post, demo/canvas and the chat-driven estimator come later. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| B-12 | v1 outbound keeps the Microsoft 365 sender behind the governed email.send action; maddy is deferred to bulk, with one usage row per send either way. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| B-13 | The website model is one app with three site slugs (merqi, raisemytickets, commonpractice), a commerce-first section set, and an English-first route set at cutover. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Consequences | live-pending |
| B-14 | The website repository is named websites (private, conveyor-maintained), and websites CI runs on in-cluster ARC runners. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| B-15 | First proving ground is conveyor's own GTM — tenant A (nonagentic); client tenants (B, C) reuse the same procedures afterwards. | `docs/plans/merqi/V2-ROADMAP.md` § Rulings 25–36 | live-pending |
| B-16 | The merqi v2 pull-based motion is to study the target, build a relevant hyper-personal asset, place it where the target already spends time; consent at capture, no bought lists, no bulk spam; diagnostics grade the loop; Sales is deferred (ruling 26) at lead capture, qualification and a handover record. | `docs/plans/merqi/V2-ROADMAP.md` § Vision | live-pending |
| B-17 | All strategy data is isolated by row-level security, and one tenant's strategy set is invisible to another. | `docs/plans/merqi/M8/strategy-capability.md` § Tenant isolation and subjects | live-pending |
| B-18 | A person approves every claim and the brand identity and an agent cannot self-approve either; an unapproved claim cannot be used or published. | `docs/plans/merqi/M8/strategy-capability.md` § Person approval | live-pending |
| B-19 | Every claim must cite an approved source (an existing governed document or evidence record in the tenant); saving a claim without a source is refused with 422 naming the missing source. | `docs/plans/merqi/M8/strategy-capability.md` § Evidence citation | live-pending |
| B-20 | The brand identity is grounded in BrandFacts supplied by analyse.brand or brand facts recorded by the caller, with provenance stored alongside. | `docs/plans/merqi/M8/strategy-capability.md` § Brand identity and brand facts | live-pending |
| B-21 | The strategy module governs the strategy + brand set through five actions: strategy.set_create, strategy.set_get, strategy.claim_add, strategy.claim_use and strategy.brand_identity_set. | `docs/plans/merqi/M8/strategy-capability.md` § Design | live-pending |
| B-22 | Every strategy action resolves to a capability in the autonomy model — never ungoverned — and the strategy.* starter capability pattern is provisioned in the starter capability set. | `docs/plans/merqi/M8/strategy-capability.md` § Capability and autonomy | live-pending |
| B-23 | The canonical tenant slugs are commonpractice, merqi and raisemyticket, and the site slugs are commonpractice, merqi and raisemytickets, written for tenant C first and reused. | `docs/plans/merqi/wave-e/client-tenant-campaigns.md` § What exists at HEAD | live-pending |
| B-24 | Strict campaign.create requires a reviewed brief, an accountable seat, a strategy_set_id, a published course_of_action_element_id, a programme/project and a CRM board/list. | `docs/plans/merqi/wave-e/client-tenant-campaigns.md` § What exists at HEAD | live-pending |
| B-25 | Client-tenant campaigns reuse the same pull-demand procedures proven first in tenant A; no new actions per client, no shared data across tenants, no external CRM (D4) and no sales pipeline (ruling 26). | `docs/plans/merqi/wave-e/client-tenant-campaigns.md` § Local definition | live-pending |
| B-26 | The per-tenant campaign sequence is approved strategy + brand set (strategy.*) → campaign created with campaign.create → Wave D rows D1/D3/D5/D6 and shipped D4 lead capture/qualification/handover → diagnostics measurement; every step tenant-scoped. | `docs/plans/merqi/wave-e/client-tenant-campaigns.md` § Local definition | live-pending |
| B-27 | Client tenants reuse the same procedures and actions as tenant A (ruling 27), with no forked procedure and no cross-tenant sharing; tenant B is raisemytickets (D12 ruling 8) and tenant C (commonpractice) is the second strategy subject. | `docs/plans/merqi/wave-e/client-tenant-campaigns.md` § What is absent or designed | live-pending |
| B-28 | Marketing and Sales exist as work and walk role presets, not line-management departments, with no Marketing or Sales rooms; campaign, lead and pipeline work rides the existing Portfolio & plan destinations. | `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md` § Decision | live-pending |
| B-29 | The strategy + brand set carries positioning, ICP, personas, evidence-backed claims, messaging and brand identity, each as a governed conveyor document with a version. | `docs/plans/merqi/M8/strategy-capability.md` § The strategy + brand set | live-pending |
| B-30 | Product applications are clients, not backends; commonpractice, book-fulfillment, raisemytickets-site and nonagentic-homepage are named among them. | `docs/SPEC_V2.md` § 11.2 The estate — what exists today (measured 2026-11-11) | live-pending |
| B-31 | commonpractice remains the second strategy subject (ruling 31) through the same strategy.* actions. | `docs/plans/merqi/wave-e/README.md` § Out of scope | live-pending |
| B-32 | The recorded current tenants are nonagentic (software), AHTAPol (health-technology-assessment) and w2v (media); raisemytickets.com is a product application, not one of those tenants. | `docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md` § 2. Business model and operating model | live-pending |

## Messaging

### Hierarchy

**Primary.** raisemytickets.com is the ticketing-sales product application in the conveyor estate:
conveyor authors and publishes its marketing, sales and website content from a person-approved
strategy and brand set, while its conversation runtime stays the separate agent platform, and
tenant B (`raisemyticket`) runs the same tenant-isolated procedures as tenant A. Derived from
B-01, B-02, B-03, B-04, B-05, B-10, B-13, B-15, B-17, B-18, B-25, B-26, B-29.

**Supporting messages.**

1. raisemytickets.com is a ticketing-sales product application whose conversation demo page is
   served by the separate agent platform widget (title RaiseMyTickets, display colour #0B1437),
   not chat-bridge or care-bus (B-01, B-04, B-06, B-07).
2. Tenant B (`raisemyticket`) sits beside tenant A (merqi) and tenant C (`commonpractice`) and
   reuses the same procedures and actions as tenant A, with no forked procedure and no
   cross-tenant sharing (B-10, B-15, B-17, B-23, B-25, B-27, B-31).
3. The pull-based motion is study the target, build a relevant hyper-personal asset, place it
   where the target already spends time; consent at capture, no bought lists, no bulk spam;
   diagnostics grade the loop; Sales is deferred at lead capture, qualification and a handover
   record (B-16, B-25).
4. Every claim cites an approved source and is refused without one; the strategy + brand set is
   authored through the five strategy.* actions and a person approves every claim and the brand
   identity — an agent cannot self-approve either (B-18, B-19, B-20, B-21, B-22, B-29).
5. Website content is published into a shared harness the conveyor does not own; the website
   model is one app with three site slugs, commerce-first sections and an English-first route
   set, with raisemytickets.com English-only today (B-03, B-05, B-08, B-09, B-11, B-13, B-14).
6. Strict campaign.create anchors a campaign to the tenant's own strategy set and a published
   course-of-action element, with a CRM board/list; the per-tenant sequence runs approved strategy
   + brand set → campaign → Wave D rows → diagnostics (B-21, B-24, B-25, B-26).
7. Outbound email keeps the Microsoft 365 sender behind the governed email.send action, and
   marketing/sales work rides the existing Portfolio & plan destinations as work and walk role
   presets, with no new rooms (B-12, B-28).

### Placements

| ID | Placement | Surface | Personas | Message (derived from claims) |
|---|---|---|---|---|
| MP-01 | `product_site` | raisemytickets.com (site slug `raisemytickets`) and its measured hosts | PER-01, PER-02, PER-05 | raisemytickets.com is the ticketing-sales product application: conveyor authors its marketing, sales and website content, and its chat demo page uses the separate agent platform widget (B-01, B-02, B-06, B-07, B-13, B-32). |
| MP-02 | `website_harness` | the shared `websites` harness site slug `raisemytickets` — commerce-first sections, English-first at cutover | PER-01, PER-02, PER-05 | One of three site slugs in one website model: commerce-first sections, English-only today (1 locale), English-first at cutover, rendered by the conveyor-maintained `websites` repository (B-03, B-08, B-09, B-11, B-13, B-14). |
| MP-03 | `chat_widget` | chat.raisemytickets.com static chat.html serving the agent platform web-chat widget | PER-01 | Ask RaiseMyTickets — live demo: static chat.html on the RMT site's own nginx using the agent platform widget; RMT does not consume chat-bridge or care-bus today (B-04, B-06, B-07). |
| MP-04 | `outbound_email` | governed `email.send` with the Microsoft 365 sender in v1 | PER-01, PER-05 | Outbound email keeps the Microsoft 365 sender behind the governed email.send action, with one usage row per send and maddy deferred to bulk (B-12, B-16). |
| MP-05 | `existing_destinations` | existing Portfolio & plan destinations in the operator app and Gemba Walk — no new walk room (D5) | PER-02, PER-03, PER-05 | Marketing and sales run as work and walk role presets on the existing Portfolio & plan destinations, with no Marketing or Sales rooms and no line-management structure (B-25, B-28). |
| MP-06 | `operator_ui` | the tenant B console: strategy.* authoring, approvals and campaign.create | PER-02, PER-03, PER-04 | Tenant B authors its own strategy + brand set through the five strategy.* actions under tenant RLS, cites an approved source for every claim, and creates campaigns only with its own anchored strategy set and a published course-of-action element (B-17, B-18, B-19, B-21, B-24, B-26). |

**Live-pending.** No campaign copy, offer, price, CTA or placement schedule is published for
raisemytickets.com; offers, pricing and campaign runs are Wave D or later owner acts. The live run
is blocked by the Wave D tenant A proof (#3164, #3337) and owner approval.

## Brand identity

### Name

**raisemytickets** — recorded variants `RaiseMyTickets` (web-chat display title), `raisemytickets.com`
(domain) and `raisemytickets` (site slug) (B-06, B-13). Grounded in
[`brand-facts.json`](brand-facts.json) `facts.name`. Canonical wordmark casing is live-pending
owner selection.

### Voice

Recorded voice rules, each traced to a published repository document and section in
[`brand-facts.json`](brand-facts.json) `facts.voice_rules`:

- **V-01 — Evidence-first.** State the source or mark unverified; never make an as-is claim
  without a source (`docs/plans/merqi/M0/governance.md` § 5. Evidence discipline).
- **V-02 — Honest pending states.** No invented metrics, no placeholder success, no "completed"
  without the acceptance output (`docs/plans/merqi/M0/governance.md` § 5. Evidence discipline).
- **V-03 — Separation of duties.** The role that builds a gate's subject never certifies it, and
  the human signs (`docs/plans/merqi/M0/governance.md` § 1. Roles).
- **V-04 — Person approval.** A person approves every claim and the brand identity; an agent
  cannot self-approve either (`docs/plans/merqi/M8/strategy-capability.md` § Person approval).
- **V-05 — No private references.** Published copy carries no private host, credential or
  repository path (`docs/plans/merqi/M0/mandate.md` § 4. Boundaries).
- **V-06 — Fail closed.** Refuse unresolved configuration before the first model call or action,
  naming what is missing (`docs/SPEC_V2.md` § 3. Principles — PF-1 v5 (AP-01…AP-33)).

**Live-pending.** The repository records no raisemytickets-specific BrandVoice term allow-list or
deny-list; both term lists are empty rather than invented.

### Visuals

Grounded in [`brand-facts.json`](brand-facts.json) `facts.visuals`; the only recorded colour is
the web-chat widget display colour **#0B1437** (`docs/plans/web-presence/site-parity-inventory.md`
§ 2.2, `display.colour = "#0B1437"`):

- **Recorded colour:** web-chat display colour `#0B1437` (B-06).
- **Light palette, dark palette, brand mark, typography:** **GAP / unavailable** — no published
  repository source records them; none is invented.
- **Recorded tagline variant (canonical selection live-pending owner act):** `Ask RaiseMyTickets —
  live demo` (web-chat demo page title, B-06).

### Narrative

raisemytickets.com is the ticketing-sales product application in the conveyor estate: conveyor
authors and publishes its marketing, sales and website content, while its conversation runtime is
the separate agent platform, not a conveyor runtime. Tenant B (`raisemyticket`) sits beside tenant
A (merqi) and tenant C (`commonpractice`), reuses the same procedures and actions as tenant A
under its own tenant row-level security, and authors its own evidence-backed, person-approved
strategy + brand set before any campaign runs. The website model is one app with three site slugs,
commerce-first sections and an English-first cutover; marketing and sales work rides the existing
Portfolio & plan destinations, and v1 outbound stays behind the governed email.send action.

Narrative derived from claims: B-01, B-02, B-03, B-04, B-05, B-10, B-11, B-12, B-13, B-15, B-16,
B-17, B-18, B-19, B-25, B-26, B-28, B-29.

### Perceived Value Index candidate identity

- **Candidate:** true; status: candidate identity — live-pending owner approval.
- **Candidate identity:** subject `raisemytickets`; name `raisemytickets`; value proposition per
  B-02/B-15/B-16/B-25/B-26; differentiator per B-17/B-18/B-19/B-24/B-25; proof claims B-01, B-04,
  B-05, B-06, B-07, B-15, B-17, B-18, B-19, B-20, B-21, B-22, B-24, B-25, B-26, B-29.
- **Scoring — live-pending.** No published Perceived Value Index definition, dimensions, formula
  or score exists in the repository; `definition` and `score` are null and no score is invented.

### Recorded brand facts and provenance

Brand facts are caller-recorded (`brand_facts_provenance.source = "caller"`) with no
`analyse.brand` extraction claimed; each fact and its repository source is in
[`brand-facts.json`](brand-facts.json). Light/dark palettes, brand mark and typography are
recorded as unavailable GAPs, not invented. The action input shape is `brand_identity.brand_facts`
(`palette`, `typography`, `voice`) plus `brand_identity.brand_facts_provenance` in
[`strategy-set.json`](strategy-set.json).

## Live-pending owner acts

The owner acts that move this package into tenant B are listed in [`evidence.md`](evidence.md) and
[`evidence.json`](evidence.json): `documents.*` and `strategy.*` authoring in tenant
`raisemyticket`, and person approval (`approvals.request` / `approvals.decide`) of every claim and
the brand identity. **No approval row, live row or agent self-approval is claimed.**
