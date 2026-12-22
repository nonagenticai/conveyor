---
document: merqi/M8/tenant-a/strategy
version: 1
status: draft
project: M8
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
tenant: nonagentic
tenant_role: A
subject: conveyor
---

# conveyor — strategy and brand set (tenant A)

**Status: prepared (local, checked) — live tenant-A authoring and person approvals are
live-pending owner acts.** This is the human-readable rendering of
[`strategy-set.json`](strategy-set.json), version 1. No tenant document, strategy set, claim,
brand identity or approval row exists in the live tenant; the owner acts are listed in
[`evidence.md`](evidence.md) and [`evidence.json`](evidence.json). Machine-readable source of
truth: [`strategy-set.json`](strategy-set.json); recorded brand facts: [`brand-facts.json`](brand-facts.json).

## Positioning

**Statement.** conveyor is the one multi-agent framework and organisational operating model that
carries a real outcome from strategy to a completed work package for conveyor's own estate and the
tenant product applications it serves, on one record and one gate set (C-03, C-04).

**Market.** Owner-operated product estates and tenants that run strategy, architecture, project
delivery, content and marketing inside one governed system. The recorded current tenants are
`nonagentic` (software), `AHTAPol` (health-technology-assessment) and `w2v` (media); the product
applications are conveyor itself, merqi.nl, raisemytickets.com and the w2v media estate (C-20).

**Category.** Organisational operating model / multi-agent work framework with executable TOGAF
ADM, SAFe cadence and PMP artefacts (C-25).

**Value proposition.** Carry strategy → completed work package on positions, gates, baselines and
evidence; measure benefits against frozen baselines; run the CMMI-5 improvement loop standing
(C-24).

**Differentiator.** The differentiator is not multi-agent conversation — it is that every
handoff, decision and claim is a durable row with an owner, a state and a proof; the
organisation's work becomes auditable at the level of a single decision (C-05, C-11).

Derived from claims: C-03, C-04, C-05, C-06, C-10, C-11, C-20, C-24, C-25, C-26, C-28.

## ICP

**First subject.** conveyor itself in tenant A (`nonagentic`) (C-17, C-18). The second subject
is commonpractice (tenant C) through the same actions, isolated by row-level security (C-17).

**Current tenants** (C-20):

| Tenant slug | Industry |
|---|---|
| `nonagentic` | software |
| `AHTAPol` | health-technology-assessment |
| `w2v` | media |

**Product applications served** (C-20): conveyor itself, merqi.nl, raisemytickets.com, the w2v
media estate.

**Fit signals.**

- Work must be auditable at the level of a single decision — option, confidence, policy, person
  and evidence (C-11).
- Delivery must carry strategy to a completed work package on one record and one gate set, with
  no second store per layer (C-03, C-04).
- Pull-based marketing and content run inside the same governed system — strategy and brand set,
  prospecting, content plan, placement, lead qualification and handover (C-19, C-21, C-27).
- Multiple tenants and product applications share one operating model and one action registry
  while staying tenant-isolated (C-02, C-17, C-20, C-22).
- The organisation wants executable rigour — TOGAF ADM, SAFe cadence and PMP artefacts — and
  evidence-backed claims with person approval (C-13, C-14, C-25).

**Live-pending.** External ICP firmographics, market sizing and buyer titles beyond the
programme roles recorded in `ARCHITECTURE-VISION.md` § 2 and `BUSINESS-ARCHITECTURE.md` § 3 are
not recorded in a published source. No pricing, revenue or unit-cost model is recorded:
`BUSINESS-ARCHITECTURE.md` § 2 records the commercial model as GAP.

## Personas

| ID | Persona | Role basis | Needs | Message claims |
|---|---|---|---|---|
| PER-01 | Programme owner / SRO | SH-01; BA-04 | Coherent capability and benefits; authorise mandate, brief, tranches; decisions auditable at the level of one decision | C-09, C-11, C-14, C-18, C-24 |
| PER-02 | BCM (Business Change Manager) | SH-02 | Benefit profile, measurement and realisation transition; baselines that show whether an outcome improved | C-09, C-11, C-12, C-24 |
| PER-03 | Architecture Board | SH-03; BA-07 | Approve principles catalogue, contracts, compliance and waivers under charter and decision limits; source-cited claims | C-06, C-08, C-09, C-10, C-13, C-25 |
| PER-04 | Programme office / PMO and governance seats | SH-04; BA-08 | Planning and traceability across board, PMO lead, programme manager/architect and quality manager; registers, change control, assurance | C-10, C-13, C-14, C-15, C-25 |
| PER-05 | Delivery teams and agent sessions | SH-05; BA-09 | Implementers bound via `job_binding`; claim units as issues and lanes; one typed registry and MCP; person approval keeps agents from self-approving | C-02, C-07, C-10, C-14, C-22 |
| PER-06 | Tenant operators and client tenants | SH-06; BA-01..BA-03 | Tenant-scoped defaults and catalogue rows; auditable, licensed work that does not fail silently; website content authored into a harness conveyor does not own | C-03, C-04, C-07, C-17, C-20, C-21, C-23 |
| PER-07 | Operations / on-call | SH-07; BA-10 | Incident, runbook, postmortem and andon; release gate; fail-closed configuration; measured process rigour | C-07, C-09, C-12, C-25, C-26 |
| PER-08 | Marketing/sales staff and product-application audiences | SH-08; BA-11 | Pull-based marketing and content; existing Portfolio & plan destinations and walk role presets; person-approved claims and brand identity | C-16, C-19, C-22, C-27, C-28 |

Persona evidence: `docs/conveyor-strategy-architecture-2026-12-19/ARCHITECTURE-VISION.md` § 2
(Stakeholders and concerns), SH-01…SH-08.

## Evidence-backed claims

Every claim cites an existing published repository document and section. Claim `evidence_quotes`
and resolution are mechanically checked by
`bash scripts/ci/tests/merqi_tenant_a_content.sh MA.1`. Every claim is **live-pending person
approval**; none is approved.

| ID | Claim | Source (document § section) | Approval |
|---|---|---|---|
| C-01 | conveyor is one repo, one service, one Postgres database and one binary, in safe Rust. | `docs/SPEC.md` § 2. What this spec proposes | live-pending |
| C-02 | conveyor absorbs fr, requirements_management and Planka's used features, and collapses the n8n node packages into one in-app action registry exposed over HTTP and MCP. | `docs/SPEC.md` § 2. What this spec proposes | live-pending |
| C-03 | conveyor is one multi-agent framework that carries a real outcome from strategy to a completed work package, for conveyor's own estate and for the tenant product applications it serves. | `docs/SPEC_V2.md` § 0. Scope and capability envelope | live-pending |
| C-04 | Strategy, tactical programme/architecture management, operational project execution and operational work-package completion are carried on one record and one gate set, and a layer never invents a second store of the layer above. | `docs/SPEC_V2.md` § 0.1 The outcome chain | live-pending |
| C-05 | The differentiator is not multi-agent conversation: every handoff, decision and claim is a durable row with an owner, a state and a proof. | `docs/SPEC_V2.md` § 2. The thesis | live-pending |
| C-06 | An organisation is a set of positions making decisions and doing work under governance. | `docs/SPEC_V2.md` § 2. The thesis | live-pending |
| C-07 | There are exactly three interaction surfaces — Leptos web UI, the Bevy game UI (Gemba Walk) and MCP — and a conversation product is an MCP client, not a fourth surface. | `docs/SPEC_V2.md` § 0.3 Interaction surfaces | live-pending |
| C-08 | The decision ladder is rule → laya → generation → human, and an LLM never selects, routes, classifies or approves. | `docs/SPEC_V2.md` § 3. Principles — PF-1 v5 (AP-01…AP-33) | live-pending |
| C-09 | The executor never approves its own work; dual control applies to every gate, with the sole-holder exception recorded on the decision. | `docs/SPEC_V2.md` § 3. Principles — PF-1 v5 (AP-01…AP-33) | live-pending |
| C-10 | conveyor builds itself under its own gates: development projects change conveyor and dependency repos through the same lane, PR, CI, review, merge and deploy gates. | `docs/SPEC_V2.md` § 3. Principles — PF-1 v5 (AP-01…AP-33) | live-pending |
| C-11 | The organisation's work becomes auditable at the level of a single decision — which option, confidence, policy, person and evidence. | `docs/SPEC_V2.md` § 13. What this buys | live-pending |
| C-12 | Trust comes from instruments, not from confidence: a change is adopted because a held-out eval or benchmark moved, not because an agent says it improved. | `docs/SPEC_V2.md` § 2. The thesis | live-pending |
| C-13 | Every strategy claim must cite an approved source (an existing governed document or evidence record in the tenant); saving a claim without a source is refused with 422 naming the missing source. | `docs/plans/merqi/M8/strategy-capability.md` § Evidence citation | live-pending |
| C-14 | A person approves every claim and the brand identity, and an agent cannot self-approve either; the approver must be a human principal and the requester must differ from the approver. | `docs/plans/merqi/M8/strategy-capability.md` § Person approval | live-pending |
| C-15 | An unapproved claim or brand identity cannot be used or published; the publish path and consuming strategy actions refuse a claim or identity without a current person approval for its version. | `docs/plans/merqi/M8/strategy-capability.md` § Person approval | live-pending |
| C-16 | The brand identity (name, voice, visuals, narrative and Perceived Value Index candidate identity) is grounded in BrandFacts from analyse.brand or caller-recorded brand facts, with provenance stored alongside so it can be traced to its input. | `docs/plans/merqi/M8/strategy-capability.md` § Brand identity and brand facts | live-pending |
| C-17 | The first subject is conveyor (tenant A), authored and approved in tenant nonagentic; the second is commonpractice (tenant C) through the same actions, and all strategy data is isolated by row-level security. | `docs/plans/merqi/M8/strategy-capability.md` § Tenant isolation and subjects | live-pending |
| C-18 | The first proving ground is conveyor's own GTM — tenant A (nonagentic) — with client tenants reusing the same procedures afterwards; M8's first delivery is the strategy + brand set. | `docs/plans/merqi/V2-ROADMAP.md` § Rulings 25–36 | live-pending |
| C-19 | The merqi motion is pull-based: study the target, build a relevant hyper-personal asset, place it where the target already spends time; consent at capture with no bought lists and no bulk spam; diagnostics grade the loop, while Sales is deferred in V1 at lead capture, qualification and a handover record. | `docs/plans/merqi/V2-ROADMAP.md` § Vision | live-pending |
| C-20 | The current tenants are nonagentic (software), AHTAPol (health-technology-assessment) and w2v (media); the product applications conveyor serves are conveyor itself, merqi.nl, raisemytickets.com and the w2v media estate. | `docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md` § 2. Business model and operating model | live-pending |
| C-21 | conveyor authors, reviews and versions website content and publishes it into a shared website harness; it owns neither the harness nor the product runtime. | `docs/plans/web-presence.md` § The boundary | live-pending |
| C-22 | Marketing and Sales exist as work and walk role presets, not line-management departments, with no Marketing or Sales rooms in the walk; campaign, lead and pipeline work rides the existing Portfolio & plan destinations. | `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md` § Decision | live-pending |
| C-23 | The merqi increment's drivers include duplicated drifting surfaces and distrust of the current code; its answer is one application and one operating model reusing conveyor's existing cards, runs, approvals, documents, procedures, knowledge, licensing and metering. | `docs/plans/merqi/M0/mandate.md` § 2. Drivers | live-pending |
| C-24 | The target value proposition is to carry strategy to a completed work package on positions, gates, baselines and evidence; measure benefits against frozen baselines; and run the CMMI-5 improvement loop standing. | `docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md` § 2. Business model and operating model | live-pending |
| C-25 | conveyor's process rigour is executable: TOGAF ADM, SAFe cadence and PMP artefacts. | `docs/SPEC_V2.md` § 13. What this buys | live-pending |
| C-26 | The V1 consolidation target is one application, zero node packages, one Postgres plus one Redis, one typed registry plus OpenAPI, and Rust plus SQL. | `docs/SPEC.md` § 10. What this buys | live-pending |
| C-27 | The M4 marketing capability outcome is that a tenant's pull-based marketing runs inside conveyor: targets are discovered and enriched, campaigns and sequences engage through governed runs, leads are scored and handed to sales as typed cards with evidence and linked contact/company cards, and every step is metered and auditable. | `docs/plans/merqi/M0/briefs/M4-marketing-capability.md` § Outcome | live-pending |
| C-28 | The strategy + brand set carries positioning, ICP, personas, evidence-backed claims, messaging and brand identity (name, voice, visuals, narrative and Perceived Value Index candidate identity), each as a governed conveyor document with a version. | `docs/plans/merqi/M8/strategy-capability.md` § The strategy + brand set | live-pending |

## Messaging

### Hierarchy

**Primary.** conveyor is the multi-agent framework and organisational operating model that
carries a real outcome from strategy to a completed work package, with every handoff, decision
and claim a durable row with an owner, a state and a proof. Derived from C-03, C-04, C-05, C-06,
C-24.

**Supporting messages.**

1. One repo, one service, one Postgres database and one binary in safe Rust, with one in-app
   action registry instead of a package fleet (C-01, C-02, C-26).
2. The decision ladder is rule → laya → generation → human; an LLM never selects, routes,
   classifies or approves, and the executor never approves its own work (C-08, C-09).
3. conveyor builds itself under the same gates it imposes on any work, and adopts a change
   because a held-out eval or benchmark moved (C-10, C-12).
4. Every strategy claim cites an approved source and is refused without one; a person approves
   every claim and the brand identity, and an agent cannot self-approve either (C-13, C-14, C-15,
   C-16).
5. Pull-based marketing and content run inside conveyor: study the target, build a relevant
   hyper-personal asset, place it where the target already spends time; consent at capture, no
   bought lists, no bulk spam (C-19, C-21, C-23, C-27).
6. The first proving ground is conveyor's own GTM in tenant A (nonagentic); the same
   tenant-isolated actions serve commonpractice (tenant C) through the same strategy + brand set
   (C-17, C-18, C-20, C-28).
7. Process rigour is executable — TOGAF ADM, SAFe cadence and PMP artefacts — and the
   organisation's work is auditable at the level of a single decision (C-11, C-25).

### Placements

| ID | Placement | Surface | Personas | Message (derived from claims) |
|---|---|---|---|---|
| MP-01 | `design_site` | public programme site at `conveyor.nonagentic.ai/design/` (visible signed out) | PER-01, PER-03, PER-04, PER-05, PER-08 | A working programme, not a brochure: every handoff, decision and claim is a durable row with an owner, a state and a proof — and pending states are shown as pending (C-05, C-09, C-10, C-11, C-13, C-14, C-15). |
| MP-02 | `product_site` | conveyor's own product pages — `nonagentic.ai` and `conveyor.nonagentic.ai` — planned in Wave B | PER-01, PER-03, PER-06, PER-08 | One multi-agent framework carries strategy to a completed work package for conveyor's own estate and the tenant product applications it serves — on one record, one gate set and one typed action registry (C-01, C-02, C-03, C-04, C-20, C-24, C-26, C-28). |
| MP-03 | `blog_article` | one article through the blog pipeline — Wave D D2 | PER-03, PER-05, PER-06, PER-08 | Why the differentiator is not multi-agent conversation: every handoff, decision and claim is a durable row with an owner, a state and a proof; decisions run rule → laya → generation → human and work is auditable at the level of a single decision (C-05, C-06, C-08, C-09, C-11, C-12, C-25). |
| MP-04 | `deck_still` | one produced asset through `produce.*` / `decks.*` (deck, still or audio) — Wave D D3 | PER-01, PER-02, PER-03, PER-06 | conveyor consolidates the estate into one Rust application and one typed action registry, and carries strategy to completed work with evidence-backed claims and person-approved brand identity (C-01, C-02, C-13, C-14, C-16, C-23, C-24, C-26). |
| MP-05 | `existing_destinations` | existing Portfolio & plan destinations in the operator app and Gemba Walk — no new walk room (D5) | PER-04, PER-05, PER-08 | Marketing and sales run as work and walk role presets on the existing Portfolio & plan destinations, not new departments or rooms; every strategy claim and the brand identity is approved by a person (C-14, C-15, C-17, C-21, C-22, C-27). |
| MP-06 | `product_surfaces` | the three interaction surfaces — Leptos web UI (`apps/web`), Bevy game UI / Gemba Walk (`apps/walk`), and MCP — plus the website-harness boundary | PER-05, PER-06, PER-07 | Exactly three ways in — Leptos web UI, Bevy game UI (Gemba Walk) and MCP; a conversation product is an MCP client, not a fourth surface. Website content is authored and published into a shared harness the conveyor does not own (C-07, C-21). |
| MP-07 | `operator_ui` | the operator app (`apps/web`) and Gemba Walk (`apps/walk`) tenant surfaces | PER-05, PER-06, PER-07, PER-08 | Work under governance: decisions are rule → laya → generation → human, the executor never approves its own work, and the audit trail reaches the single decision; missing configuration refuses before the first model call or action (C-07, C-08, C-09, C-10, C-12, C-25). |

**Live-pending.** No campaign copy, offer, price, CTA or placement schedule is published; offers,
pricing and campaign runs are Wave D or later owner acts. Placement evidence (repository
document § section) is recorded in `strategy-set.json` `messaging.placements[].placement_evidence`.

## Brand identity

### Name

**conveyor** — recorded wordmark casing variants `conveyor` (design pack) and `Conveyor` (app
shell); repo, namespace, host and Keycloak realm are `conveyor` (`docs/SPEC.md` § 3, D15).
Grounded in [`brand-facts.json`](brand-facts.json) `facts.name`.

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

**Live-pending.** The repository records no BrandVoice term allow-list or deny-list; both term
lists are empty rather than invented.

### Visuals

Grounded in [`brand-facts.json`](brand-facts.json) `facts.visuals`; recorded in
`docs/design/studio.css` `:root` and `:root[data-theme="dark"]` (mirrored in
`apps/web/public/shell.css`):

- **Light palette:** `--bg #FBF9F3`, `--sunk #EFEBDF`, `--ink #1C1E19`, `--line #D9D4C5`,
  `--accent #B5432B`, `--orange #4F5C3A`, `--amber #8E3320`, `--nav-muted #B9B5A6`.
- **Dark palette:** `--bg #14170F`, `--panel #1F2318`, `--ink #F3EFE4`, `--muted #B9B5A6`,
  `--line #343A2B`, `--accent #E9C9BC`, `--orange #B8C88B`.
- **Brand mark:** background `#D9552F` (`docs/design/studio.css` `.brand-mark`); app shell letter
  `C` (`apps/web/src/app.rs`); design-pack `layers` icon (`docs/design/v2.js`).
- **Typography:** `IBM Plex Sans` and `IBM Plex Mono` (`docs/design/studio.css` `--sans` /
  `--mono`; `apps/web/public/assets/plex-sans.css` and `plex-mono.css`).
- **Recorded taglines (canonical selection live-pending owner act):** `the work, not the
  workflow` (`apps/web/src/app.rs`); `THE OPERATING SYSTEM FOR WORK` (`docs/design/v2.js`,
  `docs/design/enterprise.js`); `WORK, WITH INTENT` (`docs/design/studio.js`); `FROM INTENT TO
  EVIDENCE` (`docs/design/legacy/workspace.js`).

### Narrative

conveyor exists because a tenant's strategy and work spread across applications and silent
contract mismatches cannot be trusted. It is one Rust application and one record: strategy,
tactical architecture, project execution and work-package completion on one gate set, where an
organisation is a set of positions making decisions and doing work under governance and the
differentiator is that every handoff, decision and claim is a durable row with an owner, a state
and a proof. Its work is auditable at the level of a single decision; it builds itself under the
same gates it imposes on any work; its claims cite approved sources and a person approves them.
The first proving ground is conveyor's own GTM in tenant A (nonagentic), with pull-based
marketing and content running inside conveyor.

Narrative derived from claims: C-03, C-04, C-05, C-06, C-10, C-11, C-13, C-14, C-17, C-18,
C-19, C-23, C-24, C-27, C-28.

### Perceived Value Index candidate identity

- **Candidate:** true; status: candidate identity — live-pending owner approval.
- **Candidate identity:** subject `conveyor`; name `conveyor`; value proposition per C-24;
  differentiator per C-05; proof claims C-01, C-04, C-08, C-09, C-10, C-11, C-13, C-14, C-24,
  C-25, C-26.
- **Scoring — live-pending.** No published Perceived Value Index definition, dimensions, formula
  or score exists in the repository; `definition` and `score` are null and no score is
  invented.

### Recorded brand facts and provenance

Brand facts are caller-recorded (`brand_facts_provenance.source = "caller"`) with no
`analyse.brand` extraction claimed; each fact and its repository source is in
[`brand-facts.json`](brand-facts.json). The action input shape is
`brand_identity.brand_facts` (`palette`, `typography`, `voice`) plus
`brand_identity.brand_facts_provenance` in [`strategy-set.json`](strategy-set.json).

## Live-pending owner acts

The owner acts that move this package into tenant A are listed in [`evidence.md`](evidence.md)
and [`evidence.json`](evidence.json): `documents.*` and `strategy.*` authoring in tenant
`nonagentic`, and person approval (`approvals.request` / `approvals.decide`) of every claim and
the brand identity. **No approval row, live row or agent self-approval is claimed.**
