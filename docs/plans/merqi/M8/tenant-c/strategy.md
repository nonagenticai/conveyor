---
document: merqi/M8/tenant-c/strategy
version: 1
status: draft
project: M8
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
tenant: commonpractice
tenant_role: C
site_slug: commonpractice
subject: commonpractice
---

# commonpractice — strategy and brand set (tenant C)

**Status: local definitions — live-pending.** Local Wave E.4 definition only: no live tenant-C
authoring and no person approval has run. This is the human-readable rendering of
[`strategy-set.json`](strategy-set.json), version 1. No tenant document, strategy set, claim,
brand identity, campaign, lead, conversation or approval row exists in the live tenant; the owner
acts are listed in [`evidence.md`](evidence.md) and [`evidence.json`](evidence.json).
Machine-readable source of truth: [`strategy-set.json`](strategy-set.json); recorded brand facts:
[`brand-facts.json`](brand-facts.json).

## Positioning

**Statement.** commonpractice (tenant C) is the Common Practice book-and-coaching subject: books
and coaching are sections/routes of one site and one channel, served by the same evidence-backed,
person-approved strategy + brand set and tenant-isolated conveyor procedures and actions as
tenant A (C-01, C-02, C-03, C-11, C-12, C-35).

**Market.** The Common Practice book-and-coaching audience on the one commonpractice site, with
books and coaching as sections/routes of one site and one channel and coaching.nonagentic.ai
redirecting to it (C-02, C-03, C-09, C-23). External market sizing, firmographics and buyer titles
are not recorded in published sources (live-pending).

**Category.** Book-and-coaching subject and second strategy subject (tenant C), separate from
tenant A (merqi) and tenant B (RMT) with its own tenant data boundary, on one commonpractice site
(C-01, C-02, C-03, C-08).

**Value proposition.** The book funnel and coaching site run on the conveyor's generic primitives
as the reference campaign: strategy + brand set, campaign, lead capture/qualification/handover
and diagnostics, with every claim citing an approved source and a person approving every claim
and the brand identity (C-04, C-11, C-12, C-26, C-35).

**Differentiator.** The same five strategy.* actions and the same pull-demand procedures serve
commonpractice with tenant isolation and no fork: no separate strategy capability, no forked
procedure, no cross-tenant sharing, and a person — never an agent — approves every claim and the
brand identity (C-11, C-12, C-20, C-21, C-30, C-33).

Derived from claims: C-01, C-02, C-03, C-04, C-07, C-08, C-09, C-11, C-12, C-13, C-14, C-15, C-16,
C-17, C-20, C-21, C-25, C-26, C-30, C-31, C-33, C-34, C-35, C-37.

**Live-pending.** External market sizing, firmographics and buyer titles are not recorded in
published repository sources; no segment size or buyer title is invented. No pricing, offer,
revenue or unit-cost model is recorded (`BUSINESS-ARCHITECTURE.md` § 2 records the commercial
model as GAP). The book product is a separate product with its own platform and separate GTM
(ruling 29); no book plan or book GTM is authored here.

## ICP

**Label.** The Common Practice book-and-coaching subject as client tenant C (`commonpractice`),
the second strategy subject, served through the same strategy.* actions and procedures as tenant
A (C-01, C-03, C-11, C-12, C-15, C-21).

**First subject.** commonpractice in tenant C (tenant slug `commonpractice`, site slug
`commonpractice`) (C-01, C-02, C-03, C-08, C-11, C-12, C-15, C-18, C-21).

**Provisioned tenants** (C-01, C-18):

| Tenant slug | Role | Industry |
|---|---|---|
| `commonpractice` | C | books and coaching (one Common Practice site) |
| `merqi` | A | not recorded in the cited source (GAP) |
| `raisemyticket` | B | not recorded in the cited source (GAP) |

**Product applications served** (C-02, C-03, C-09, C-23, C-28): the one commonpractice site
(books and coaching), book-fulfillment, commonpractice-coaching, merqi.nl, raisemytickets.com and
the w2v estate.

**Fit signals.**

- Tenant C (`commonpractice`) is its own tenant beside A (merqi) and B (RMT), beside a cleaner
  data boundary for the Common Practice brand, provisioning three real tenants and staying
  dormant until stage 8 after its stage-3 provisioning (C-01, C-02, C-08).
- One `commonpractice` site where books and coaching are sections/routes of one site and one
  channel, with commerce-first v1 sections and an English-first cutover that re-homes every
  locale (C-03, C-06, C-09, C-37).
- The book funnel is the reference campaign that proves the generic primitives, with a separate
  book product, separate platform and separate GTM; full endpoint parity precedes deleting its
  two services (C-04, C-05, C-13, C-26).
- The same five strategy.* actions serve commonpractice with tenant row-level security, no fork
  and no separate procedure, with person approval of every claim and the brand identity (C-11,
  C-12, C-21, C-30, C-31, C-33, C-34).
- Pull-based marketing runs inside the same governed system; Sales is deferred at lead capture,
  qualification and handover; strict campaign.create anchors to the tenant's own strategy set and
  a published course-of-action element (C-16, C-19, C-20, C-39).
- Coaching uses the in-cluster inference-router and v1 outbound stays behind the governed
  email.send action; marketing and sales work rides the existing Portfolio & plan destinations as
  work and walk role presets (C-07, C-10, C-36).

**Live-pending.** External ICP firmographics, segment sizing and buyer titles are not recorded in
published sources. No pricing, revenue or unit-cost model is recorded. No subject-specific
strategy approval exists. No book plan and no book GTM are authored here (ruling 29).

## Personas

| ID | Persona | Role basis | Needs | Message claims |
|---|---|---|---|---|
| PER-01 | Common Practice reader / book-and-coaching audience | D12 rulings 12 and 15; SH-08 | One Common Practice site (books + coaching); commerce-first sections and English-first cutover; in-cluster inference-router coaching; person-approved claims and brand identity | C-03, C-04, C-06, C-07, C-22, C-26, C-37, C-38 |
| PER-02 | Tenant operator (tenant C) | SH-06; BA-01..BA-03 | Tenant-scoped defaults; auditable, licensed work inside the same record; RLS isolation; no shared data/no external CRM; own repo CI for app/backends | C-01, C-02, C-08, C-09, C-11, C-18, C-20, C-21, C-24, C-30, C-36 |
| PER-03 | Delivery team and agent session | SH-05; BA-09 | Same five strategy.* actions/procedures under tenant C RLS; cited sources; strict campaign.create; no agent self-approval; endpoint parity before service deletion | C-05, C-11, C-12, C-19, C-20, C-25, C-30, C-31, C-33, C-34, C-39 |
| PER-04 | Programme owner / SRO | SH-01; BA-04 | Coherent capability and benefits; commonpractice second strategy subject; person-approved strategy and brand identity; separate book product | C-01, C-02, C-08, C-11, C-12, C-13, C-14, C-15, C-30, C-35 |
| PER-05 | Marketing/sales staff (role preset) | Marketing staff role preset; D5 | Campaigns/targets/content on existing destinations; commerce-first site and governed email.send; person-approved claims | C-06, C-10, C-16, C-20, C-25, C-36, C-40 |

Persona evidence: `docs/conveyor-strategy-architecture-2026-12-19/ARCHITECTURE-VISION.md` § 2
(Stakeholders and concerns), SH-01, SH-05, SH-06; D12 § Decision; D5 § Decision.

## Evidence-backed claims

Every claim cites an existing published repository document and section. Claim `evidence_quotes`
and resolution are mechanically checked by
`bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.1`. Every claim is **live-pending person
approval**; none is approved.

| ID | Claim | Source (document § section) | Approval |
|---|---|---|---|
| C-01 | The book funnel is tenant C = commonpractice, its own tenant beside A (merqi) and B (RMT); it is provisioned in stage 3 and dormant until stage 8. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| C-02 | The book is the Common Practice brand and its data boundary is cleaner as tenant C. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Alternatives | live-pending |
| C-03 | One commonpractice site: books and coaching are sections/routes of one site and one channel; coaching.nonagentic.ai 301s to it. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| C-04 | The book funnel is not special — it is one tenant's instance of product fulfilment, marketing and engagement, and it is the reference campaign that proves the generic primitives. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| C-05 | Stage order is unchanged: the book campaign stays stage 8 after the console and outbound; full endpoint parity is required before book-fulfillment and commonpractice-coaching are deleted. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| C-06 | Websites v1 sections are commerce-first: hero, prose, pricing/plans, FAQ, form/CTA; blog post, demo/canvas and the chat-driven estimator come later. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| C-07 | Coaching uses the in-cluster inference-router; router policy decides the model, and reader-transcript egress per the router chain is accepted. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| C-08 | The console (stage 3) provisions three real tenants, not two; tenant C stays dormant until stage 8. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Consequences | live-pending |
| C-09 | The website model is one app with three site slugs (merqi, raisemytickets, commonpractice), a commerce-first section set, and an English-first route set at cutover. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Consequences | live-pending |
| C-10 | v1 outbound keeps the Microsoft 365 sender behind the governed email.send action; maddy is deferred to bulk. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| C-11 | commonpractice (tenant C) is the second strategy subject, authored through the same actions — no fork, no separate procedure — and all strategy data is isolated by row-level security. | `docs/plans/merqi/M8/strategy-capability.md` § Tenant isolation and subjects | live-pending |
| C-12 | The same strategy capability serves the first subject conveyor (tenant A) and then commonpractice (tenant C). | `docs/plans/merqi/M8/strategy-capability.md` § Outcome | live-pending |
| C-13 | The book is a fully separate product with its own platform and separate GTM, taken out of the merqi v2 strategy/marketing roadmap and U9; book.* on PR #2460 stays as shipped; commonpractice stays the second strategy subject. | `docs/plans/merqi/V2-ROADMAP.md` § Rulings 25–36 | live-pending |
| C-14 | First proving ground is conveyor's own GTM — tenant A (nonagentic); client tenants (B, C) reuse the same procedures afterwards. | `docs/plans/merqi/V2-ROADMAP.md` § Rulings 25–36 | live-pending |
| C-15 | The strategy capability is its own project row M8; its first subject is conveyor itself (tenant A), then commonpractice. | `docs/plans/merqi/V2-ROADMAP.md` § Rulings 25–36 | live-pending |
| C-16 | The merqi v2 pull-based motion is study the target, build a relevant hyper-personal asset, place it where the target already spends time; consent at capture, no bought lists, no bulk spam; diagnostics grade the loop; Sales is deferred (ruling 26) at lead capture, qualification and a handover record. | `docs/plans/merqi/V2-ROADMAP.md` § Vision | live-pending |
| C-17 | merqi v2 is usable for strategy and marketing for conveyor itself first (tenant A), then for commonpractice (tenant C) and the other client tenants. | `docs/plans/merqi/V2-ROADMAP.md` § Vision | live-pending |
| C-18 | The canonical tenant slugs are commonpractice, merqi and raisemyticket, and the site slugs are commonpractice, merqi and raisemytickets, written for tenant C first and reused. | `docs/plans/merqi/wave-e/client-tenant-campaigns.md` § What exists at HEAD | live-pending |
| C-19 | Strict campaign.create requires a reviewed brief, an accountable seat, a strategy_set_id, a published course_of_action_element_id, a programme/project and a CRM board/list. | `docs/plans/merqi/wave-e/client-tenant-campaigns.md` § What exists at HEAD | live-pending |
| C-20 | Client-tenant campaigns reuse the same pull-demand procedures proven first in tenant A; no new actions per client, no shared data across tenants, no external CRM (D4) and no sales pipeline (ruling 26). | `docs/plans/merqi/wave-e/client-tenant-campaigns.md` § Local definition | live-pending |
| C-21 | Client tenants reuse the same procedures and actions as tenant A (ruling 27), with no forked procedure and no cross-tenant sharing; tenant C (commonpractice) is the second strategy subject and tenant B is raisemytickets (D12 ruling 8). | `docs/plans/merqi/wave-e/client-tenant-campaigns.md` § What is absent or designed | live-pending |
| C-22 | books.nonagentic.ai (book fulfilment) and coaching.nonagentic.ai are API hosts behind site pages: their roots redirect to nonagentic.ai (only /api/* is served) and both /health and /api/stats answered 200 on 2026-12-12. | `docs/plans/web-presence/site-parity-inventory.md` § 2.4 books.nonagentic.ai and coaching.nonagentic.ai — API hosts behind site pages | live-pending |
| C-23 | Common Practice's app and its book and coaching backends run as live estate workloads: commonpractice-backend and commonpractice-frontend, book-fulfillment and commonpractice-coaching. | `docs/plans/web-presence/site-parity-inventory.md` § 1. Hosts → tunnel → VirtualService → backend → source | live-pending |
| C-24 | The three Bun/Node services (commonpractice, book-fulfillment, commonpractice-coaching) do not have a static-site build command; their build and test commands are their own repo CI, and the websites replacement does not inherit them. | `docs/plans/web-presence/site-parity-inventory.md` § 1. Hosts → tunnel → VirtualService → backend → source | live-pending |
| C-25 | The book.* actions and migrations 0196_book_catalog, 0197_book_requests_downloads, 0198_book_followup and 0199_book_coaching stay as shipped; no book plan and no book GTM are authored here; commonpractice remains the second strategy subject through the same strategy.* actions. | `docs/plans/merqi/wave-e/README.md` § Out of scope | live-pending |
| C-26 | The book campaign is a consumer of the generic primitives, and its acceptance is the route-by-route parity checklist, not a demonstration that the flow works. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Consequences | live-pending |
| C-27 | For product applications, the conveyor authors and publishes the marketing, sales and website content and does not absorb the runtime (D80, D82); website scaffolding and hosting are a shared harness the conveyor does not own. | `docs/SPEC_V2.md` § 0.4 Product applications and tenants | live-pending |
| C-28 | merqi.nl, raisemytickets.com, the w2v estate and future tenant applications are product applications whose marketing, sales and website content the conveyor authors and publishes. | `docs/SPEC_V2.md` § 15.1 V2 decisions (D28–D100; D1–D27 of V1 stand, except D14 and D22 as amended below) | live-pending |
| C-29 | Product applications are clients, not backends; commonpractice (+ coaching) and book-fulfillment are named among them. | `docs/SPEC_V2.md` § 11.2 The estate — what exists today (measured 2026-11-11) | live-pending |
| C-30 | A person approves every claim and the brand identity and an agent cannot self-approve either; an unapproved claim cannot be used or published. | `docs/plans/merqi/M8/strategy-capability.md` § Person approval | live-pending |
| C-31 | Every claim must cite an approved source (an existing governed document or evidence record in the tenant); saving a claim without a source is refused with 422 naming the missing source. | `docs/plans/merqi/M8/strategy-capability.md` § Evidence citation | live-pending |
| C-32 | The brand identity is grounded in BrandFacts supplied by analyse.brand or brand facts recorded by the caller, with provenance stored alongside. | `docs/plans/merqi/M8/strategy-capability.md` § Brand identity and brand facts | live-pending |
| C-33 | The strategy module governs the strategy + brand set through five actions: strategy.set_create, strategy.set_get, strategy.claim_add, strategy.claim_use and strategy.brand_identity_set. | `docs/plans/merqi/M8/strategy-capability.md` § Design | live-pending |
| C-34 | Every strategy action resolves to a capability in the autonomy model — never ungoverned — and the strategy.* starter capability pattern is provisioned in the starter capability set. | `docs/plans/merqi/M8/strategy-capability.md` § Capability and autonomy | live-pending |
| C-35 | The strategy + brand set carries positioning, ICP, personas, evidence-backed claims, messaging and brand identity, each as a governed conveyor document with a version. | `docs/plans/merqi/M8/strategy-capability.md` § The strategy + brand set | live-pending |
| C-36 | Marketing and Sales exist as work and walk role presets, not line-management departments, with no Marketing or Sales rooms; campaign, lead and pipeline work rides the existing Portfolio & plan destinations. | `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md` § Decision | live-pending |
| C-37 | English-first cutover on the new stack: localized pages stay on the old hosts until conveyor re-authors them per locale, no locale is deleted, only re-homed. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision | live-pending |
| C-38 | Measured 2026-12-13: book-fulfillment exposes 7 route families and 10 migrations; commonpractice-coaching carries 10 prompt files and an inference-router client. | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Evidence | live-pending |
| C-39 | The per-tenant campaign sequence is approved strategy + brand set (strategy.*) → campaign created with campaign.create → Wave D rows D1/D3/D5/D6 and shipped D4 lead capture/qualification/handover → diagnostics measurement; every step tenant-scoped. | `docs/plans/merqi/wave-e/client-tenant-campaigns.md` § Local definition | live-pending |
| C-40 | commonpractice remains the second strategy subject (ruling 31) through the same strategy.* actions, with no book plan and no book GTM authored in Wave E. | `docs/plans/merqi/wave-e/README.md` § Out of scope | live-pending |

## Messaging

### Hierarchy

**Primary.** commonpractice (tenant C) is the Common Practice book-and-coaching subject, served
as the second strategy subject on one commonpractice site where books and coaching are
sections/routes of one site and one channel, running the same person-approved strategy + brand
set and tenant-isolated procedures as tenant A. Derived from C-01, C-02, C-03, C-04, C-11, C-12,
C-15, C-21, C-30, C-35.

**Supporting messages.**

1. Tenant C (`commonpractice`) is its own tenant beside A (merqi) and B (RMT), provisioned in
   stage 3 and dormant until stage 8; three real tenants are provisioned, not two (C-01, C-02,
   C-08, C-18).
2. One commonpractice site: books and coaching are sections/routes of one site and one channel,
   coaching.nonagentic.ai redirects to it, v1 sections are commerce-first and the cutover is
   English-first with no locale deleted (C-03, C-06, C-09, C-37).
3. The book funnel is not special — it is the reference campaign that proves the generic
   primitives; the book is a fully separate product with its own platform and GTM, the book
   campaign stays stage 8, and full endpoint parity precedes deleting its legacy services (C-04,
   C-05, C-13, C-26).
4. commonpractice is the second strategy subject through the same five strategy.* actions with
   tenant row-level security — no fork, no separate procedure — and every claim cites an approved
   source while a person approves every claim and the brand identity (C-11, C-12, C-21, C-30,
   C-31, C-32, C-33, C-34, C-35).
5. Coaching uses the in-cluster inference-router with router-chosen models and accepted
   reader-transcript egress; v1 outbound stays behind the governed email.send action (C-07,
   C-10).
6. Pull-based marketing runs inside the same governed system with Sales deferred at lead
   capture, qualification and handover; strict campaign.create anchors to the tenant's own
   strategy set and a published course-of-action element (C-16, C-19, C-20, C-39).
7. Product-application content is authored and published by conveyor into a shared harness it
   does not own, and no product runtime is absorbed; marketing and sales work rides the existing
   Portfolio & plan destinations (C-27, C-28, C-29, C-36).

### Placements

| ID | Placement | Surface | Personas | Message (derived from claims) |
|---|---|---|---|---|
| MP-01 | `product_site` | the one `commonpractice` site (site slug `commonpractice`) — books and coaching sections/routes; coaching.nonagentic.ai 301s to it | PER-01, PER-02, PER-04, PER-05 | Common Practice is one site: books and coaching are sections/routes of one site and one channel, with commerce-first v1 sections and an English-first cutover that re-homes every locale (C-02, C-03, C-06, C-09, C-37). |
| MP-02 | `app_and_api_hosts` | commonpractice-app.nonagentic.ai (backend + frontend), books.nonagentic.ai (book fulfilment) and coaching.nonagentic.ai API hosts behind site pages | PER-01, PER-02 | Common Practice app and book/coaching backends are API hosts behind site pages; roots redirect to nonagentic.ai (only /api/* served), /health and /api/stats answered 200 on 2026-12-12 (C-22, C-23, C-24, C-38). |
| MP-03 | `website_harness` | the shared `websites` harness site slug `commonpractice` — commerce-first sections, English-first at cutover | PER-01, PER-02, PER-05 | One of three site slugs in one website model: commerce-first sections, English-first at cutover, shared harness not owned by conveyor (C-06, C-09, C-27, C-37). |
| MP-04 | `outbound_email` | governed `email.send` with the Microsoft 365 sender in v1 | PER-01, PER-05 | Outbound email keeps the Microsoft 365 sender behind the governed email.send action, with one usage row per send and maddy deferred to bulk (C-10, C-16). |
| MP-05 | `existing_destinations` | existing Portfolio & plan destinations in the operator app and Gemba Walk — no new walk room (D5) | PER-02, PER-03, PER-05 | Marketing and sales run as work and walk role presets on the existing Portfolio & plan destinations, with no Marketing or Sales rooms and no line-management structure (C-20, C-36). |
| MP-06 | `operator_ui` | the tenant C console: strategy.* authoring, approvals and campaign.create | PER-02, PER-03, PER-04 | Tenant C authors its own strategy + brand set through the same five strategy.* actions under tenant RLS, cites an approved source for every claim, and creates campaigns only with its own anchored strategy set and a published course-of-action element (C-11, C-12, C-19, C-30, C-31, C-33, C-34, C-39). |

**Live-pending.** No campaign copy, offer, price, CTA or placement schedule is published for
commonpractice; offers, pricing and campaign runs are Wave D or later owner acts. No book plan
and no book GTM are authored here (ruling 29). The live run is blocked by the Wave D tenant A
proof (#3164, #3337) and owner approval.

## Brand identity

### Name

**commonpractice** — recorded variants `commonpractice` (tenant and site slug), `Common Practice`
(brand name), `commonpractice.nonagentic.ai` and `commonpractice-app.nonagentic.ai` (hosts)
(C-01, C-02, C-03, C-23). Grounded in [`brand-facts.json`](brand-facts.json) `facts.name`.
Canonical wordmark casing is live-pending owner selection.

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

**Live-pending.** The repository records no commonpractice-specific BrandVoice term allow-list
or deny-list; both term lists are empty rather than invented.

### Visuals

Grounded in [`brand-facts.json`](brand-facts.json) `facts.visuals`:

- **Light palette, dark palette, brand mark, typography, tagline:** **GAP / unavailable** — no
  published repository source records them for commonpractice; none is invented.
- **Recorded colours:** none.
- **Recorded tagline variants:** none; canonical selection live-pending owner act.

### Narrative

commonpractice (tenant C) is the Common Practice book-and-coaching subject: books and coaching
are sections/routes of one site and one channel, on one commonpractice site with commerce-first v1
sections and an English-first cutover that re-homes every locale. It is its own tenant beside
tenant A (merqi) and tenant B (RMT), provisioned in stage 3 and dormant until stage 8, and it is
the second strategy subject: the same five strategy.* actions and the same procedures serve it
under tenant row-level security, with no fork and no cross-tenant sharing. Every claim cites an
approved source and a person — never an agent — approves every claim and the brand identity. The
book funnel is the reference campaign that proves the generic primitives; the book product stays
a separate product with its own platform and GTM, and Sales is deferred at lead capture,
qualification and handover.

Narrative derived from claims: C-01, C-02, C-03, C-04, C-06, C-08, C-09, C-11, C-12, C-13, C-16,
C-20, C-21, C-26, C-30, C-31, C-35, C-37.

### Perceived Value Index candidate identity

- **Candidate:** true; status: candidate identity — live-pending owner approval.
- **Candidate identity:** subject `commonpractice`; name `commonpractice`; value proposition per
  C-04/C-11/C-12/C-26/C-35; differentiator per C-11/C-12/C-21/C-30; proof claims C-01, C-03,
  C-04, C-11, C-12, C-21, C-30, C-31, C-32, C-33, C-34, C-35, C-39.
- **Scoring — live-pending.** No published Perceived Value Index definition, dimensions, formula
  or score exists in the repository; `definition` and `score` are null and no score is invented.

### Recorded brand facts and provenance

Brand facts are caller-recorded (`brand_facts_provenance.source = "caller"`) with no
`analyse.brand` extraction claimed; each recorded fact and its repository source is in
[`brand-facts.json`](brand-facts.json). Light/dark palettes, brand mark, typography and tagline
are recorded as unavailable GAPs, not invented. The action input shape is
`brand_identity.brand_facts` (`palette`, `typography`, `voice`) plus
`brand_identity.brand_facts_provenance` in [`strategy-set.json`](strategy-set.json). Note that
`strategy.brand_identity_set` requires at least one recorded palette colour, typography family or
voice term at live authoring; no such fact is recorded for commonpractice yet, so the owner must
record brand facts before the live authoring act (live-pending).

## Live-pending owner acts

The owner acts that move this package into tenant C are listed in [`evidence.md`](evidence.md) and
[`evidence.json`](evidence.json): `documents.*` and `strategy.*` authoring in tenant
`commonpractice`, and person approval (`approvals.request` / `approvals.decide`) of every claim
and the brand identity. **No approval row, live row or agent self-approval is claimed.**
