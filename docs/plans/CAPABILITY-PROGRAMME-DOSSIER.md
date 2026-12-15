---
document: capability-programme-dossier
version: 2
status: draft
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
category: projects-dossier
---

# Capability programme dossier

## 1. The envelope, the register and how a section is read

This dossier is the single definition of the seventeen projects the capability programme adds or
re-scopes. The envelope is `docs/SPEC_V2.md` §0 (D80–D86): one multi-agent framework that carries
strategy to completed work for the conveyor's own estate and the tenant product applications it
serves, with text/documents, stills, audio and website content in scope and video/render deferred
(D84), the video editing studio being registered separately under the merqi D11 decision; the agent
platform stays a separate MCP consumer (D81) and the shared website harness stays outside the
repository (D82).

The register is `seed/programme.json`: every project below is a row there, and the row — not this
dossier — is the authority for key, track, tranche, dependencies and status. The output standard is
`seed/output-standard.json`: it selects one project class by the first `when` match on the row's
facts and names the output kinds that class expects while live and at closure. The coverage record
(`docs/design/data/coverage.json`) is the measured status source. Its vocabulary is the measured
one — built, partial, planned, absent, proposed, standing, archived, unproven — and its proof rule
shows a delivered row `unproven` (`HONEST-EMPTY` or `UNPROVEN`) until a live probe lands inside the
window. This dossier's word "delivered" therefore means the unit closed; the coverage record's word
is the measured state.

Four rows — W1 (track `web`), C1 and C2 (track `maturity`) and A1 (track `agent`) — match no class
in `seed/output-standard.json`; that is a register gap, not a reading of the standard. Their sections
test the seeded `meta.expected_outputs` set and say so. Where a brief or plan declares a dependency
the seed row does not, the section states the seed `depends_on` set as authoritative and notes the
extra edge; it never substitutes it.

Each section carries the key, track, tranche and measured state; one outcome sentence; the artefact
completeness of the class's expected sets, each row naming an existing path or recording the set as
absent; the in/out boundary;
the deliverables with the acceptance evidence each leaves and the plan source; the seed
dependencies; and the open labelled units with the next unit.

**Surfaces.** The only three surfaces are the Leptos web UI (`apps/web`), the Bevy Gemba Walk
(`apps/walk`) and MCP (`/mcp`) (SPEC_V2 §0.3, D83); every destination in this dossier is reached
through one of them.

**Surfaces.** The only three interaction surfaces are the Leptos web UI (`apps/web`), the Bevy
Gemba Walk (`apps/walk`) and MCP (`/mcp`) (SPEC_V2 §0.3, D83); every destination in this dossier
is reached through one of them.

**Reference inputs.** The owner's private development fleet is analysed as a reference source, never
a dependency: its delivery machinery is the model behind the unit protocol and gate evidence, and
its blog-authoring pipeline is the model behind BLOG-PROGRAMME and W1. The mapping, the boundary and
what each project cites are in [`docs/plans/reuse/fleet-reference-inputs.md`](reuse/fleet-reference-inputs.md).

## 2. M1 — As-is capability audit

- **Key / track / tranche:** M1 / merqi / 14.
- **Class:** `merqi-built`.
- **Measured state (2026-12-13):** seed `status=closed`, `measured_status=built`; coverage
  `unproven` (proof `HONEST-EMPTY`). Delivered: unit #2079 closed; unproven until a live probe.
- **Outcome:** an evidenced, read-only capability inventory and disposition register for the sales,
  marketing and growth applications, the CRM and the w2v stack, with a duplication map and measured
  benefit baselines, so M2 designs from facts instead of the old applications' claims.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/merqi/M0/briefs/M1-as-is-analysis.md` |
| Inception analysis | EXISTS | `docs/plans/merqi/M0/analysis-plan.md`; `docs/plans/merqi/M1/capability-inventory.md` (the brief makes this project its own analysis inception) |
| Architecture design | EXISTS | `docs/plans/merqi/M2/architecture-design.md` (the brief assigns M1's architecture unit to M2) |
| WBS / baseline | ABSENT | no project WBS or project baseline; `docs/plans/merqi/M1/benefit-baselines.md` is benefit baselines only |
| Acceptance criteria | EXISTS | brief, scenarios M1.1–M1.4 |
| Story / DoR / DoD | EXISTS | brief §Definition of ready; unit #2079 closed, recorded in `docs/design/data/issues.json` |

- **In scope:** read-only inventory of the five sources; evidence gathering; the disposition
  register; the duplication map; the baselines; the signed drop list; confirmation or correction of
  the autonomy/RACI coverage note; the w2v orchestrator procedure inventory (D2, D4).
- **Out of scope:** any code change, migration, decommission or live traffic change; any build unit;
  any re-architecture. The audit reads and records; it does not fix.

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | Capability inventory, one row per route, worker, table and screen with a source or `unverified` | `docs/plans/merqi/M1/capability-inventory.md` (M1.1) | `docs/plans/merqi/M0/briefs/M1-as-is-analysis.md` |
| D2 | Disposition register, one keep/refactor/drop/reuse/unknown row per capability, every drop owner-signed | `docs/plans/merqi/M1/disposition-register.md` (M1.2) | same brief |
| D3 | Cross-application duplication map names every copy and its differences | `docs/plans/merqi/M1/duplication-map.md` (M1.3) | same brief |
| D4 | Measured benefit baselines, each with value, method, window and source or `unmeasured` | `docs/plans/merqi/M1/benefit-baselines.md` (M1.4) | same brief |

- **Dependencies (seed `depends_on`):** M0.
- **Open units:** none (`unit` #2079 closed). **Next unit:** none; the coverage gap is a live probe,
  not an open unit.

## 3. M2 — Full capability design

- **Key / track / tranche:** M2 / merqi / 14.
- **Class:** `merqi-built`.
- **Measured state (2026-12-13):** seed `status=closed`, `measured_status=built`; coverage
  `unproven` (proof `UNPROVEN`). Delivered: unit #2104 closed; unproven until a live probe.
- **Outcome:** one live architecture contract and its typed artefacts for the whole merqi
  capability, validated by fresh agents and approved before any implementation unit is claimed.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/merqi/M0/briefs/M2-target-architecture.md` |
| Inception analysis | ABSENT | no standalone inception analysis; the design and the M1 audit carry the current state (`docs/plans/merqi/M2/architecture-design.md`) |
| Architecture design | EXISTS | `docs/plans/merqi/M2/architecture-design.md` |
| WBS / baseline | ABSENT | no project WBS or project baseline under `docs/plans/merqi/M2/` |
| Acceptance criteria | EXISTS | brief, scenarios M2.1–M2.5 |
| Story / DoR / DoD | EXISTS | brief §Definition of ready; unit #2104 closed, recorded in `docs/design/data/issues.json` |

- **In scope:** TOGAF ADM A–F artefacts through the modeller skills; the architecture contract; the
  full capability design (flows, destinations, action families, aggregates/tables, procedures,
  tools, schemas, licence gates, the per-programme budget); the client-surface reuse map; the
  input-only dependency confirmation; the fresh-agent validation evidence.
- **Out of scope:** implementation, migrations, UI code, new walk rooms and new org units (D5), any
  Twenty or growth runtime (D4), and any implementation decision (D6).

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | Live architecture contract with flows, aggregates, actions, integrations, tools, licence gates and the per-programme budget | `docs/plans/merqi/M2/architecture-design.md` (M2.1) | `docs/plans/merqi/M0/briefs/M2-target-architecture.md` |
| D2 | Typed and valid ADM artefacts (typed `architecture_artifact` rows with documents) | M2.2: each typed row with its document; the brief's `check-modelling-skills --require-model` check passes | same brief |
| D3 | Client-surface reuse map and the input-only dependency confirmation | `docs/plans/merqi/M2/client-surface-map.md` (M2.3); `docs/plans/merqi/M2/dependency-decisions.md` (M2.4) | same brief |
| D4 | Fresh-agent validation and the owner's implementation decision | `docs/plans/merqi/M2/design-validation.md` (M2.5) | same brief |

- **Dependencies (seed `depends_on`):** M0. The brief additionally declares M1; that is not a seed
  edge.
- **Open units:** none (`unit` #2104 closed). **Next unit:** none; the coverage gap is the design
  live probe and the recorded gate, not an open unit.

## 4. M3 — Sales capability in conveyor

- **Key / track / tranche:** M3 / merqi / 15.
- **Class:** `merqi-proposed`.
- **Measured state (2026-12-13):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). Registered, not built.
- **Outcome:** a tenant's sales pipeline runs inside conveyor — a qualified lead becomes a typed card
  with linked contact/company cards, and demo, pricing, proposal, contract and onboarding are
  governed procedures with documents and approvals on the existing Portfolio & plan destinations.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/merqi/M0/briefs/M3-sales-capability.md`; `docs/plans/inception/M3/00-project-brief.md` |
| Inception analysis | EXISTS | `docs/plans/inception/M3/01-inception-analysis.md` |
| Architecture design | EXISTS | `docs/plans/inception/M3/02-architecture-design.md` |
| WBS / baseline | NOT YET DUE | set at the project charter after the design gate; none exists now |
| Acceptance criteria | EXISTS | brief, scenarios M3.1–M3.4 |
| Story / DoR / DoD | NOT YET DUE | land with the first delivery unit #2453 |

- **In scope:** the sales domain actions and procedures; their tables and RLS; documents and
  templates; approval gates; metering of paid steps; destinations in the operator app and the walk.
- **Out of scope:** the marketing acquisition path (M4); any external CRM system of record (D4); the
  production actions (M5A); a second board, approval store or document store; new walk rooms (D5).

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | A qualified lead becomes a governed typed sales card with linked contact/company cards and an owner | M3.1: the card carries the typed fields, links and owner; the run is visible in the manifest and both clients | `docs/plans/merqi/M0/briefs/M3-sales-capability.md` |
| D2 | Proposal and contract steps produce versioned documents behind approvals | M3.2: the document is stored and versioned; the approval is the gate, never a client rule | same brief |
| D3 | Paid generation is licence-gated and metered before spend | M3.3: the gate allows or refuses before the spend; usage is recorded against the tenant | same brief |
| D4 | The sales work renders on existing destinations | M3.4: the operator app renders it on existing Portfolio & plan routes; no new walk room | same brief |

- **Dependencies (seed `depends_on`):** M2. The brief additionally declares acceptance-blocked-by
  M5A and a relation to M6; those are not seed edges.
- **Open units:** #2453 (`unit`, `status:ready`). **Next unit:** #2453.

## 5. M4 — Marketing capability in conveyor

- **Key / track / tranche:** M4 / merqi / 15.
- **Class:** `merqi-proposed`.
- **Measured state (2026-12-13):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). Registered, not built.
- **Outcome:** pull-based marketing runs inside conveyor — targets are discovered and enriched,
  campaigns and sequences engage through governed runs, and qualified leads are scored and handed to
  sales as typed cards with evidence, on existing Portfolio & plan destinations.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`; `docs/plans/inception/M4/00-project-brief.md` |
| Inception analysis | EXISTS | `docs/plans/inception/M4/01-inception-analysis.md` |
| Architecture design | EXISTS | `docs/plans/inception/M4/02-architecture-design.md` |
| WBS / baseline | NOT YET DUE | set at the project charter after the design gate; none exists now |
| Acceptance criteria | EXISTS | brief, scenarios M4.1–M4.4 |
| Story / DoR / DoD | NOT YET DUE | land with the first delivery unit #2454 |

- **In scope:** marketing domain actions and procedures; their tables and RLS; campaign/sequence
  state; lead scoring and handover; destinations in both clients; metering of paid analysis and
  generation.
- **Out of scope:** the sales pipeline after handover (M3); any external CRM system of record (D4);
  the production actions themselves (M5A); a second scheduler, queue or document store; new walk
  rooms (D5).

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | Target discovery and enrichment recorded as typed company and contact cards with sources | M4.1: cards carry typed fields and sources; the run and evidence are visible in both clients | `docs/plans/merqi/M0/briefs/M4-marketing-capability.md` |
| D2 | Campaigns and sequences engage through governed runs | M4.2: each engagement is a recorded action with its outcome; a refusal or suppression is recorded, not skipped | same brief |
| D3 | A qualified lead is handed to sales with score, evidence and source | M4.3: the lead card carries score, evidence and source; the sales procedure can start from it | same brief |
| D4 | The marketing work renders on existing destinations | M4.4: the operator app renders it on existing Portfolio & plan routes; no new walk room | same brief |

- **Dependencies (seed `depends_on`):** M2. The brief additionally declares acceptance-blocked-by
  M5A, relations to M5B, M5C, M3 and M6; those are not seed edges.
- **Open units:** #2454 (`unit`, `status:ready`). **Next unit:** #2454.

## 6. M5A — Content creation (text, stills, audio)

- **Key / track / tranche:** M5A / merqi / 15.
- **Class:** `merqi-proposed`.
- **Measured state (2026-12-13):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). In flight: the coverage row lists twelve open issues under rollup
  #2415.
- **Outcome:** text, document, still and audio content is produced by registered actions and
  database-resident procedures under a campaign programme, with artefacts as conveyor documents and
  paid generation metered against the programme budget.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/merqi/M0/briefs/M5A-content-creation.md` |
| Inception analysis | ABSENT | no M5A inception file exists; the brief (`docs/plans/merqi/M0/briefs/M5A-content-creation.md`) is the definition |
| Architecture design | ABSENT | no project design; the shared frame is `docs/plans/merqi/M2/architecture-design.md` |
| WBS / baseline | NOT YET DUE | none exists; the work is split across the rollup and its units |
| Acceptance criteria | EXISTS | brief, scenarios M5A.1–M5A.5 |
| Story / DoR / DoD | NOT YET DUE | the open units carry their own contract when claimed |

- **In scope:** `produce.still` and its schema/effect; the text/document path; the audio path;
  converted production procedures and knowledge rows; per-programme budget enforcement; the
  documents holding artefacts.
- **Out of scope:** `produce.render` and video production (M5V, #1749, CR-M5T-004); content analysis
  (M5B); website review/redesign (M5C); marketing/sales domain actions (M3/M4); resurrecting the
  orchestrator service or Studio SPA; external publishing (D7); a second run, scheduler or document
  store.

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | `produce.still` registered with an input schema and declared effect; the manifest phase resolves | M5A.1: the registry assertion in the brief's Verify line | `docs/plans/merqi/M0/briefs/M5A-content-creation.md` |
| D2 | A text/document production procedure runs end to end, storing its documents | M5A.2: every phase resolves to a registered action; documents stored on the campaign work | same brief |
| D3 | The audio path produces its costed asset | M5A.3: the speech asset is recorded as a conveyor artefact with its cost | same brief |
| D4 | Orchestrator production definitions become procedure/knowledge rows | M5A.4: each stage, step, project type, template and blueprint binding is a row; none hardcoded | same brief |
| D5 | Paid generation respects the programme budget | M5A.5: within budget proceeds and meters; crossing it refuses before spend or requires a person's approval | same brief |

- **Dependencies (seed `depends_on`):** M1, M2. The brief declares only M2; the seed's M1 edge is
  authoritative here.
- **Open units:** #2117 (claimed), #2118 (claimed), #2416, #2433, #2434, #2437, #2438 (ready),
  #2442 (claimed), #2445 (claimed), #2417 (blocked); rollup #2415 open. **Next unit:** #2416, the
  lowest-numbered `status:ready` unit in the rollup.

## 7. M5B — Content analysis (QC, performance, research)

- **Key / track / tranche:** M5B / merqi / 15.
- **Class:** `merqi-proposed`.
- **Measured state (2026-12-13):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). In flight: four labelled units open under rollup #2415.
- **Outcome:** produced assets are quality-checked, campaign performance is analysed from recorded
  facts, and audience/market research uses the existing scraping and analysis actions, with findings
  and evidence stored as conveyor documents.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/merqi/M0/briefs/M5B-content-analysis.md` |
| Inception analysis | ABSENT | no M5B inception file exists; the brief (`docs/plans/merqi/M0/briefs/M5B-content-analysis.md`) is the definition |
| Architecture design | ABSENT | no project design; the shared frame is `docs/plans/merqi/M2/architecture-design.md` |
| WBS / baseline | NOT YET DUE | none exists; the work is split across the rollup and its units |
| Acceptance criteria | EXISTS | brief, scenarios M5B.1–M5B.5 |
| Story / DoR / DoD | NOT YET DUE | the open units carry their own contract when claimed |

- **In scope:** `produce.qc` and its schema/effect; analysis procedures and converted orchestrator
  analysis stages; `analyse.*` and `webscraper.*`; the campaign performance read; the analysis
  blueprints; the documents holding findings.
- **Out of scope:** content creation tools (M5A); website review and redesign blueprints (M5C);
  external channel integrations or publishing (D7); a second analytics/event store or client-side
  dashboard; invented performance data where no source exists.

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | `produce.qc` registered and recording findings against the asset | M5B.1: findings recorded and reachable from the campaign record | `docs/plans/merqi/M0/briefs/M5B-content-analysis.md` |
| D2 | An analysis procedure runs end to end, storing its analysis document with evidence | M5B.2: every phase resolves to a registered action; the document and evidence are stored | same brief |
| D3 | Campaign performance is analysed from recorded facts | M5B.3: the document names its data sources and window; no unsourced figure | same brief |
| D4 | Audience and market research uses the existing actions | M5B.4: `webscraper.*` and `analyse.*` supply evidence stored with sources | same brief |
| D5 | Analysis stages and steps are database-resident | M5B.5: each analysis stage and step is a procedure or knowledge row; none hardcoded | same brief |

- **Dependencies (seed `depends_on`):** M1, M2. The brief declares only M2; the seed's M1 edge is
  authoritative here.
- **Open units:** #2435, #2436 (ready); #2119, #2121 (blocked); rollup #2415 open. **Next unit:**
  #2435.

## 8. M5C — Website review and redesign

- **Key / track / tranche:** M5C / merqi / 15.
- **Class:** `merqi-proposed`.
- **Measured state (2026-12-13):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). In flight: #2409 claimed, #2120 blocked, under rollup #2415.
- **Outcome:** website review and redesign run as governed work — the website blueprints resolve to
  registered actions and database-resident procedures, leaving a review report and redesign
  specification/mockup as documents; no live website is modified, deployed or cut over.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md` |
| Inception analysis | ABSENT | no M5C inception file exists; the brief (`docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`) is the definition |
| Architecture design | ABSENT | no project design; the shared frame is `docs/plans/merqi/M2/architecture-design.md` |
| WBS / baseline | NOT YET DUE | none exists; the work is split across the rollup and its units |
| Acceptance criteria | EXISTS | brief, scenarios M5C.1–M5C.4 |
| Story / DoR / DoD | NOT YET DUE | the open units carry their own contract when claimed |

- **In scope:** the website-family blueprint phases and action wiring; the review report, redesign
  specification/mockup and CRO/SEO findings as documents; converted orchestrator website stages; the
  evidence sources (`analyse.site`, `analyse.app`, `analyse.content`, `webscraper.*`,
  `media.render_html`).
- **Out of scope:** editing, deploying or cutting over any live website; a CMS integration; external
  publishing (D7); content creation tools (M5A); non-website analysis procedures (M5B); a new client
  or destination. Website content authoring and publication into the shared harness are W1's (D82).

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | A website review runs and stores its report | M5C.1: every phase resolves to a registered action; the report names its findings and evidence sources | `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md` |
| D2 | A redesign specification/mockup is stored and versioned as a document | M5C.2: the specification is a conveyor document; no live website modified, deployed or cut over | same brief |
| D3 | CRO and SEO analyses carry their evidence | M5C.3: each recommendation names its evidence; an unmeasured claim is marked unmeasured | same brief |
| D4 | Website stages and steps are database-resident and document-only | M5C.4: each stage and step is a row; procedures declare document effects and no deployment action | same brief |

- **Dependencies (seed `depends_on`):** M1, M2. The brief declares only M2; the seed's M1 edge is
  authoritative here.
- **Open units:** #2409 (claimed), #2120 (blocked); rollup #2415 open. **Next unit:** #2409 (in
  flight); #2120 follows on unblock.

## 9. M5T — Content tool estate and per-tenant service credentials

- **Key / track / tranche:** M5T / merqi / 15.
- **Class:** `merqi-proposed`.
- **Measured state (2026-12-13):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). The project registration unit #1725 is closed and the definition pack
  exists; the first delivery unit is open.
- **Outcome:** a tenant's content work runs on registered conveyor actions whose destination and
  credential are tenant-addressable, and the sixteen content blueprints load with every phase either
  resolved to a registered action or declared explicitly out of v1.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md` |
| Inception analysis | EXISTS | `docs/plans/merqi/M5T/inception-analysis.md` |
| Architecture design | EXISTS | `docs/plans/merqi/M5T/tool-estate-spec.md`; `docs/plans/merqi/M5T/architecture-analysis.md` |
| WBS / baseline | EXISTS | `docs/plans/merqi/M5T/wbs.md`; `docs/plans/merqi/M5T/baseline.md` |
| Acceptance criteria | EXISTS | brief, scenarios M5T.1–M5T.7 |
| Story / DoR / DoD | NOT YET DUE | land with the delivery units from #2441 |

The class-expected registers, change control, contract, compliance review and statement of
architecture work also exist in `docs/plans/merqi/M5T/` (`registers.md`, `change-control.md`,
`delivery-contract.md`, `compliance-review.md`, `statement-of-architecture-work.md`,
`adr-register.md`).

- **In scope:** the published tool catalogue; the per-tenant service endpoint registry (store
  module, `service_endpoint.*`, engine resolution and credential order, the settings surface); the
  new creation, analysis and website tools; the `produce.script` credential fix; blueprint
  reconciliation; platform exposure and licences as a recorded prerequisite; video through external
  providers with a local stub contract test.
- **Out of scope:** the M5A, M5B and M5C flows (gated by M2); `produce.render` (M5V, #1749, D11); a
  commercial multi-provider registry; a local video service or a live video claim before a provider
  is designated; any legacy repository edit or runtime dependency; external publishing; a second run,
  document or secret store; a new crate, vendor SDK or Python service (ADR 0007); private hostnames,
  repository slugs or credentials.

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | Published tool catalogue with kind, effect and service per action | M5T.1: counts and names match the registry test | `docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md` |
| D2 | Creation tools registered and their blueprint phases resolve | M5T.2: the named actions are in the registry; source-ingest and asset-search phases bind to the named actions | same brief |
| D3 | Analysis and website tools registered and their phases resolve | M5T.3: the named actions are in the registry; the website blueprint families resolve | same brief |
| D4 | All sixteen blueprints load with no silent gap | M5T.4: every phase names a registered action or is explicit out-of-v1; `unresolved.json` is empty or explicit | same brief |
| D5 | A tenant registers an endpoint and its sealed credential is used | M5T.5: the tenant row wins over the deployment default; the secret is never returned or logged | same brief |
| D6 | A video deliverable is produced end to end | M5T.6: submit/poll and render phases run; live leg recorded blocked until a provider is designated | same brief |
| D7 | Website review produces documents and changes nothing live | M5T.7: review report and redesign specification/mockup are documents; no live change | same brief |

- **Dependencies (seed `depends_on`):** M0. The brief declares no blocker, a relation to M2, and
  that M5T blocks M5A–M5C; those are not seed edges.
- **Open units:** #2441 (`unit`, `status:ready`); #1725 closed. **Next unit:** #2441.

## 10. M5V — Video editing studio (the multi-track NLE)

- **Key / track / tranche:** M5V / merqi / 15.
- **Class:** `merqi-proposed`.
- **Measured state (2026-12-13):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). The project registration unit #1749 is closed and the design exists; the
  first delivery unit is open.
- **Outcome:** a tenant's video work runs in the conveyor web app as a multi-track non-linear editor
  — timeline document, media bin, preview, AI proposals a human accepts, partial re-render and
  collaboration — on the existing media executor and the tenant's registered services.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/merqi/M0/briefs/M5V-video-editing-studio.md` |
| Inception analysis | ABSENT | no M5V inception file exists; the brief (`docs/plans/merqi/M0/briefs/M5V-video-editing-studio.md`) is the definition |
| Architecture design | EXISTS | `docs/plans/merqi/M5V/video-editor-design.md` |
| WBS / baseline | EXISTS | WBS W1–W8 inside `docs/plans/merqi/M5V/video-editor-design.md`; no separate baseline file |
| Acceptance criteria | EXISTS | brief, scenarios M5V.1–M5V.10 |
| Story / DoR / DoD | NOT YET DUE | land with the delivery units from #2418 |

- **In scope:** the studio project opened from a card; one revisioned timeline document and a media
  bin; video/overlay/audio/music/caption tracks with the edit operations and exact undo/redo; proxy
  preview; the audio mix and captions; typed AI proposals with human accept/reject; render plan, full
  render and partial re-render on the existing executor; collaboration; tenant-resolved `tts`,
  `asr`, `image_gen` and `video_gen`.
- **Out of scope:** live streaming, multi-camera sync, 3D and mobile apps; a third-party plugin SDK;
  a second render service, scheduler, project store or run store; a CRDT library or second timeline
  store; AI writing the timeline without a human acceptance; editing or running the abandoned w2v
  repositories; publishing to YouTube; a local video-generation service; the M5A, M5B and M5C flows;
  private hostnames, repository slugs or credentials.

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | A studio project opens with one timeline document and a media bin, tenant-isolated | M5V.1: revision 1 plus two media documents; a second tenant reads neither | `docs/plans/merqi/M0/briefs/M5V-video-editing-studio.md` |
| D2 | Multi-track editing, exact history and named-version restore | M5V.2: each operation writes a revision; undo/redo restore exact bodies; M5V.9: a named version restores as a new revision | same brief |
| D3 | Preview, loudness, captions and export | M5V.3: a proxy frame composes the layers within tolerance; M5V.4: ducking and −14 LUFS; captions burn in and export as SRT | same brief |
| D4 | AI proposals and collaboration | M5V.5: an accepted proposal is a normal revision, a rejected one writes nothing; M5V.7: a stale save is refused with a diff and rebased, presence visible | same brief |
| D5 | Render plan and partial re-render | M5V.6: nine unchanged segments are reused and only the changed segment is rendered; output concatenated | same brief |
| D6 | Tenant services and the end-to-end deliverable | M5V.8: each call uses the tenant's destination and sealed credential, never logged; M5V.10: a 60-second video and delivery manifest, every phase resolved | same brief |

- **Dependencies (seed `depends_on`):** M0. The brief declares acceptance-blocked-by #1725; that is
  not a seed edge.
- **Open units:** #2418 (`unit`, `status:ready`); #1749 closed. **Next unit:** #2418.

## 11. M6 — Native CRM cards and the confirmed autonomy-governance gap

- **Key / track / tranche:** M6 / merqi / 15.
- **Class:** `merqi-proposed`.
- **Measured state (2026-12-13):** seed `status=paused`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). The brief retires the project without a build if the reopen decision is
  "no gap".
- **Outcome:** the CRM facts sales and marketing use are carried by conveyor's native typed cards
  and documents, and any evidence-confirmed autonomy-governance gap is closed or explicitly
  dispositioned, with no Twenty or growth runtime introduced.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md` |
| Inception analysis | ABSENT | no M6 inception file exists; the brief (`docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md`) is the definition |
| Architecture design | ABSENT | no project design; the brief (`docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md`) is the definition until the reopen decision |
| WBS / baseline | NOT YET DUE | set only if the reopen selects a gap |
| Acceptance criteria | EXISTS | brief, scenarios M6.1–M6.3 |
| Story / DoR / DoD | NOT YET DUE | land with the first unit #2455, the measured-case gate |

- **In scope:** the reopen decision on measured evidence; design and build of a confirmed gap over
  the existing `approvals.*`, `authority.*`, `raci.*` and `job_authorities.*` primitives; native card
  coverage of the CRM facts actually used; acceptance evidence.
- **Out of scope:** refactoring growth in place; the Twenty fork, its SSO overlay and workspace
  provisioning; any external CRM system of record; the marketing/sales domain actions (M3/M4); new
  walk rooms or org units (D5).

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | The reopen is decided on measured evidence | M6.1: a confirmed gap is selected, or the project is retired; reason, measured cost and approver recorded | `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md` |
| D2 | A confirmed gap closes on an existing conveyor primitive | M6.2: the read or linkage exists, is covered by tests, and no Twenty/growth runtime is added | same brief |
| D3 | The native card model carries the CRM facts actually used | M6.3: each fact is represented by the typed card model, a link or a document; no external CRM introduced | same brief |
| D4 | Not defined | The brief's acceptance set is three scenarios (M6.1–M6.3); any fourth deliverable is set by the first unit | same brief |

- **Dependencies (seed `depends_on`):** M3, M4. The brief declares blocked-by M1 and M2 and relations
  to M3/M4; those are not seed edges.
- **Open units:** #2455 (`unit`, `status:ready`). **Next unit:** #2455.

## 12. M7 — w2v service retirement

- **Key / track / tranche:** M7 / merqi / 16.
- **Class:** `merqi-proposed`.
- **Measured state (2026-12-13):** seed `status=draft`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). Registered, not started.
- **Outcome:** the remaining w2v services whose capability is live in conveyor retire with measured
  parity evidence, while the old sales, marketing, growth and Twenty applications are left untouched.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md` |
| Inception analysis | ABSENT | no inception file exists; the brief (`docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`) is the definition |
| Architecture design | ABSENT | no project design; retirement is defined by the brief's parity scenarios (`docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`) |
| WBS / baseline | NOT YET DUE | set after the M5A–M5C parity evidence exists |
| Acceptance criteria | EXISTS | brief, scenarios M7.1–M7.3 |
| Story / DoR / DoD | NOT YET DUE | land with the first unit #2456 |

- **In scope:** the retirement parity check per service; the retirement sequence; release receipts
  and live probes proving the conveyor path; the evidence record.
- **Out of scope:** migrating or decommissioning the sales, marketing, growth or Twenty
  applications; any traffic switch of those applications; any behaviour-parity claim; a big-bang
  retirement without a measured parity check. Video/render retirement waits on the M5V render path.

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | A retired w2v service has measured capability parity | M7.1: every used capability it served is reachable in conveyor; the retirement records its evidence | `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md` |
| D2 | The four old applications are provably untouched | M7.2: no deployment, repository or traffic of the four is changed; the evidence records the unchanged state | same brief |
| D3 | A retired service has a release receipt and a live probe | M7.3: the live probe exercises the conveyor replacement; the receipt names the deployed revision | same brief |
| D4 | Not defined | The brief's acceptance set is three scenarios (M7.1–M7.3); any fourth deliverable is set by the first unit | same brief |

- **Dependencies (seed `depends_on`):** M3, M4, M5A, M5B, M5C. The brief declares blocked-by
  M5A–M5C only and relations to M3, M4 and M2; the seed's five-edge set is authoritative here.
- **Open units:** #2456 (`unit`, `status:ready`). **Next unit:** #2456.

## 13. W1 — Web presence

- **Key / track / tranche:** W1 / web / 14.
- **Class:** none — no `when` in `seed/output-standard.json` matches track `web` (register gap). The
  table tests the seeded `meta.expected_outputs` set.
- **Measured state (2026-12-13):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). Registered, not built.
- **Outcome:** the conveyor turns a tenant's website brief into a reviewed page spec and publishes
  that content into the shared website harness, without owning the harness, its hosting or any
  product runtime.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/inception/W1/00-project-brief.md`; `docs/plans/web-presence.md` |
| Inception analysis | EXISTS | `docs/plans/inception/W1/01-inception-analysis.md` |
| Architecture design | EXISTS | `docs/plans/inception/W1/02-architecture-design.md` |
| WBS / baseline | NOT YET DUE | set at the project charter after the design gate |
| Acceptance criteria | EXISTS | `docs/plans/web-presence.md`, scenarios W1.1–W1.8 |
| Story / DoR / DoD | NOT YET DUE | land with the first unit #2457 |

- **In scope:** the page spec (sections, copy, media references, links, locale, tenant/domain
  binding); authoring from a brief using the existing produce/analyse/media/documents families; the
  review gate; publication into the shared harness through one seam; tenant and domain mapping; the
  site inventory of every product application and its domain.
- **Out of scope:** implementing the shared harness (scaffolding, routing, hosting, TLS, DNS,
  rendering); product application runtimes; CRM, lead capture and sales procedures; video and render
  production (D84).

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | Page spec and site inventory as content objects | W1.1: the spec names tenant, domain, locale and ordered sections and is a conveyor document; W1.2: every product application and domain is named, or reported unmapped | `docs/plans/web-presence.md` §Deliverables W1-D1 |
| D2 | A brief and its assets draft a page spec | W1.3: sections, copy and media references name the brief or a source asset; nothing published before review | same plan, W1-D2 |
| D3 | The review gate and versioning | W1.4: an unreviewed spec cannot publish; W1.5: the author cannot approve its own draft; W1.6: a change is a new version with history retained | same plan, W1-D3 |
| D4 | Publication into the shared harness | W1.7: the harness receives and serves the versioned content for the mapped domain; W1.8: republishing needs no harness change | same plan, W1-D4 |

- **Dependencies (seed `depends_on`):** M2, T17. The plan additionally declares blocked-by M1; that
  is not a seed edge.
- **Open units:** #2383 (open, unlabelled status), #2457 (`unit`, `status:ready`). **Next unit:**
  #2457.

## 14. C1 — Measurement and improvement (the CMMI-5 loop)

- **Key / track / tranche:** C1 / maturity / 15.
- **Class:** none — no `when` in `seed/output-standard.json` matches track `maturity` (register
  gap). The table tests the seeded `meta.expected_outputs` set.
- **Measured state (2026-12-13):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). Standing project; registered, not built.
- **Outcome:** the conveyor's own configuration is a measured subject and the CMMI-5 loop — baseline,
  causal analysis, versioned change, adoption decision — runs as a standing capability from rows,
  not as an occasional campaign.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/inception/C1/00-project-brief.md`; `docs/plans/maturity/C1-measurement-and-improvement.md` |
| Inception analysis | EXISTS | `docs/plans/inception/C1/01-inception-analysis.md` |
| Architecture design | EXISTS | `docs/plans/inception/C1/02-architecture-design.md` |
| WBS / baseline | NOT YET DUE | set per deliverable unit; the project is standing, not a single build |
| Acceptance criteria | EXISTS | four C1-D acceptance lines in `docs/plans/maturity/C1-measurement-and-improvement.md` §5 |
| Story / DoR / DoD | NOT YET DUE | land with the first unit #2458 |

- **In scope:** the six configuration subjects (roles, jobs, processes, procedures, prompts, tools);
  a process-performance baseline per subject naming instrument version, held-out split, noise band
  and threshold version; the causal-analysis record on a measured deviation; the versioned change
  and its held-out evaluation; the adoption decision with before/after evidence; the standing
  trigger when a deviation crosses its band.
- **Out of scope:** a second metrics store, decision store or stored metric (D37); a new model
  vendor, instrument implementation or executor; video and render production (D7); CMMI appraisal or
  certification.

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | Standing process-performance baseline per subject | C1-D1: a change whose subject has no baseline is refused; the baseline names an instrument version and noise band; metrics reads name the `metric_threshold` version | `docs/plans/maturity/C1-measurement-and-improvement.md` §5 |
| D2 | Causal analysis on a measured deviation | C1-D2: deviation and instrument carried through open/analyse/hypothesise; a candidate before the hypothesis is refused; the Get separation holds | same plan, §5 |
| D3 | Versioned configuration-change evaluation | C1-D3: before/after and instrument versions pinned; `compare` returns `409 not_comparable` across instruments or splits; a regression records the revert | same plan, §5 |
| D4 | Adoption decision with before/after evidence | C1-D4: `kata_self_approval` refused; adoption without a before/after pair refused; per-subject loop state is a read model over `kata`/`kata_measurement`/`decision` | same plan, §5 |

- **Dependencies (seed `depends_on`):** T11. The plan additionally declares S17, S18, S19, S20, S21,
  T5 and T12; those are not seed edges.
- **Open units:** #2458 (`unit`, `status:ready`). **Next unit:** #2458.

## 15. C2 — Data governance and management (the data maturity roadmap)

- **Key / track / tranche:** C2 / maturity / 15.
- **Class:** none — no `when` in `seed/output-standard.json` matches track `maturity` (register
  gap). The table tests the seeded `meta.expected_outputs` set.
- **Measured state (2026-12-15):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). Standing project; registered 2026-12-15 (D87, #2787), not built.
- **Outcome:** the conveyor's data — the record DB, the external service stores, `strata`, MinIO,
  the served record and the execution references — is catalogued, governed, traceable,
  identity-resolved and measured (`docs/plans/architecture/data-architecture-review.md`;
  `docs/plans/architecture/data-maturity-roadmap.md`).

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | EXISTS | `docs/plans/inception/C2/00-project-brief.md`; `docs/plans/maturity/C2-data-governance-and-management.md` |
| Inception analysis | EXISTS | `docs/plans/inception/C2/01-inception-analysis.md` |
| Architecture design | EXISTS | `docs/plans/inception/C2/02-architecture-design.md` |
| WBS / baseline | NOT YET DUE | set per deliverable unit; the project is standing, not a single build |
| Acceptance criteria | EXISTS | the C2-D1–D4 acceptance lines in `docs/plans/maturity/C2-data-governance-and-management.md` §4 |
| Story / DoR / DoD | EXISTS | units #2781–#2784 in the queue |

- **In scope:** metadata management (column dictionary, glossary, annotations, declared lifecycle,
  external-store inventory); data governance (ownership, classification, retention classes,
  quality rules and read-time measures, incidents); data lineage (an end-to-end read model and
  provenance query over the recorded ledgers and pinned references); master data (master entity
  register, source-of-truth matrix, cross-system identity crosswalk); the standing measured loop
  (H3, proposed).
- **Out of scope:** a second metrics store, decision store or shadow history (D37); a new runtime,
  model vendor or executor; CMMI or DAMA appraisal or certification; video and render production
  (D7); copies of external systems' rows (SPEC_V2 §10.1).

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | Metadata management (`data-entities/v2`, glossary, annotations, declared lifecycle, store inventory) | a column without a definition is refused by `check-data-architecture.py --check`; a lifecycle class contradicting the columns is refused; a glossary duplicate is refused | `docs/plans/maturity/C2-data-governance-and-management.md` §4 |
| D2 | Data governance (ownership, classification, retention, quality rules, incidents) | every catalogued table resolves to owner, classification and retention class or is refused; a retention class without an enforcing path is refused; a breached threshold records an incident; no stored metric | same plan, §4 |
| D3 | Data lineage (end-to-end read model and provenance query) | a document, output page, record page, card/run or strata pack resolves its path with recorded evidence or names the missing edge; an unrecorded edge is refused as speculation | same plan, §4 |
| D4 | Master data (register, source-of-truth matrix, cross-system identity crosswalk) | every master entity resolves with one system of record; a duplicate unresolved identity is reported, never merged; no copy stored | same plan, §4 |
| D5 | Application surface (the Data governance destination in `apps/web`: Catalogue, Governance, Lineage, Master data views; UI map; BDD Playwright spec) | the four views render empty/error/happy and a refusal from the served data actions; the Playwright spec passes in the web-gate; the screen links the ArchiMate catalogue, the UML logical model, the BPMN process and the unit BDD scenarios | same plan, §4, §10 |

- **Dependencies (seed `depends_on`):** T9, T11. The plan also names C1 for the systemic-improvement
  path; that is not a seed edge.
- **Open units:** #2781 (`unit`, `status:ready`, `C2`), #2782 (`unit`, `status:blocked` on #2781,
  `C2`), #2783 (`unit`, `status:ready`, `C2`), #2784 (`unit`, `status:ready`, `C2`) and #2796
  (`unit`, `status:ready`, `C2` — the application surface C2-D5, acceptance-blocked by the four).
  **Next unit:** #2781.

## 16. A1 — Agent layer capability record

- **Key / track / tranche:** A1 / agent / 13.
- **Class:** none — no `when` in `seed/output-standard.json` matches track `agent` (register gap).
  The table tests the seeded `meta.expected_outputs` set.
- **Measured state (2026-12-13):** seed `status=closed`, `measured_status=built`; coverage
  `unproven` (proof `HONEST-EMPTY`). Delivered: unit #1921 closed; unproven until a live probe.
- **Outcome:** the delivered agent-layer capability record — role prompts, the first agent→toolkit
  grant, the wiring report and its gate, and the product view — with the agent platform itself left
  a separate MCP consumer.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | ABSENT | the plan is a measured capability record, not a project brief (`docs/plans/inception/agent-layer/2026-12-08-agent-layer-state.md`) |
| Inception analysis | ABSENT | `docs/plans/inception/agent-layer/2026-12-08-agent-layer-state.md` is a measured baseline (counts, gaps, dispositions), not an inception analysis |
| Architecture design | ABSENT | no design document; the state record and `docs/plans/inception/agent-layer/harness-role-skills.md` carry the wiring |
| WBS / baseline | ABSENT | no project WBS or baseline; the work package is §5 of the state record |
| Acceptance criteria | EXISTS | unit #1921, closed, recorded in `docs/design/data/issues.json` (the repo's issue contract) |
| Story / DoR / DoD | EXISTS | unit #1921, closed, recorded in `docs/design/data/issues.json` |

- **In scope:** role dispositions and author role text for the bound roles (`pm`, `kanban_coach`,
  `sre`); the first grant, `sre` to the `ops` toolkit read tools, through a new release and a gated
  binding; the repo-level wiring check and live drill; the usage and per-role wiring product view.
- **Out of scope:** the agent platform runtime (a separate MCP consumer under D81/D59); new bindings
  for governance-only or standby roles; any Twenty or growth runtime.

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | Role prompts: authored role text for the three bound roles; binding activation refuses an authority-bearing role whose executor has none | Acceptance set by unit #1921 (closed) | `docs/plans/inception/agent-layer/2026-12-08-agent-layer-state.md` §5 |
| D2 | First tool grant: a new `sre` release naming the five ops read canonicals, bound and approved by a distinct approver; one live run whose tool call names the agent | Acceptance set by unit #1921 (closed) | same record, §4–§5 |
| D3 | Wiring report and gate: the repo-level check plus the live drill, refusing a bound role on an unserved model or with zero authority rows | Acceptance set by unit #1921 (closed) | same record, §5 |
| D4 | Product view: `capability_agents.usage` and the per-role wiring surfaced on the Agents and Jobs screens | Acceptance set by unit #1921 (closed) | same record, §5 |

- **Dependencies (seed `depends_on`):** T13.
- **Open units:** none (`unit` #1921 closed). **Next unit:** none; the coverage gap is a live probe.

## 17. BLOG-PROGRAMME — Blog programme

- **Key / track / tranche:** BLOG-PROGRAMME / programme / 15.
- **Class:** `programme`.
- **Measured state (2026-12-13):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). The phase-1, phase-2 and phase-3 units are closed; rollup #1940 is open.
- **Outcome:** the blog programme turns the blog specification into a conveyor process — one project
  per article, one workflow run per article, builtin Rust tools for research, evidence, checking and
  publication, and a published architecture register.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | ABSENT | no project brief; `docs/plans/blog/00-INDEX.md` is a programme index, not a brief |
| Inception analysis | ABSENT | no inception-analysis document; B01 is a delivery-model plan |
| Architecture design | ABSENT | no design document; the register is `docs/architecture/blog-programme/manifest.json` |
| WBS / baseline | ABSENT | `docs/plans/blog/00-INDEX.md` records pinned baselines, not a project WBS |
| Acceptance criteria | EXISTS | B01–B10 and R01–R11 each carry Gherkin (`@verify=B0N.M` / `R0N.M`) |
| Story / DoR / DoD | NOT YET DUE | land with the next unit opened from rollup #1940 |

- **In scope:** the article production seam (one project and one workflow run per article); research,
  evidence, checking and publication tools; the typed dossier and evidence seam; the render, figure
  and retrieval paths; the published architecture register.
- **Out of scope:** owning the homepage repository's research questions, backlog or taxonomy (they
  stay in that repository; writes go only through the publish pull request); a second document,
  evidence or run store; external publishing outside the blog seam.

**Deliverables.** No project brief defines these deliverables; the B01–B10 and R01–R11 plans define
their own acceptance sets.

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | Programme and delivery model, commissioning and claim, governance | B01, B02, B10 Gherkin sets | `docs/plans/blog/00-INDEX.md`; `docs/plans/blog/B01-programme-and-delivery-model.md` |
| D2 | Research, evidence, dossier data model, typed ingestion and fan-out | B03, B04, R03, R07, R09 Gherkin sets | same index; `docs/plans/blog/B03-research-and-evidence.md` |
| D3 | Divergent authoring, review, validation and convergence | B05, B06, R06, R08 Gherkin sets | same index; `docs/plans/blog/B05-divergent-authoring.md` |
| D4 | Publish, retrieval, content contract, render, figures and the two phase-1 defects | B07, B09, R01, R02, R04, R10 Gherkin sets | same index; `docs/plans/blog/B07-publish-and-retrieval.md` |
| D5 | Engine enablers and integration | B08, R05, R11 Gherkin sets | same index; `docs/plans/blog/B08-engine-enablers.md` |

- **Dependencies (seed `depends_on`):** none. The plans carry internal B##/R## edges only; those are
  not seed edges.
- **Open units:** rollup #1940 (open); phase-1 #1711, phase-2 #1941 and phase-3 #1979 are closed.
  **Next unit:** none open; the next unit is opened from #1940's remaining seam and is not yet a
  labelled issue.

## 18. ASSET — Asset-authoring register

- **Key / track / tranche:** ASSET / programme / 15.
- **Class:** `programme`.
- **Measured state (2026-12-13):** seed `status=active`, `measured_status=proposed`; coverage
  `planned` (proof `NONE`). The retrofit unit #1327 is closed; rollup #1289 is open.
- **Outcome:** every approved architecture register row resolves to a governed output — a
  model-backed or document-backed, published artefact signed by a distinct approver — and no asset
  publishes itself.

**Artefact completeness.**

| Set | State | Path |
|---|---|---|
| Brief | ABSENT | no project brief; `docs/plans/asset-authoring-synthesis.md` is a model record |
| Inception analysis | EXISTS | `docs/plans/asset-authoring-synthesis.md` (current state, options, risks) |
| Architecture design | ABSENT | no design document; `docs/plans/asset-authoring.md` is the generated register |
| WBS / baseline | ABSENT | no project WBS or project baseline; the register is the split |
| Acceptance criteria | ABSENT | no `@verify` scenario set; per-unit acceptance is prose in `docs/plans/asset-authoring.md` and the seed gate is one line |
| Story / DoR / DoD | NOT YET DUE | land with the next per-project unit opened from rollup #1289 |

- **In scope:** the register of approved diagram and document-backed rows; per-project models,
  renders and procedures; publication by a distinct approver; the exceptions record; the coverage
  instrument; the analysis page.
- **Out of scope:** an asset publishing itself; editing an approved row (a change supersedes it);
  a standing waiver for a process artefact; a second architecture record or pack.

**Deliverables.**

| ID | Deliverable | Acceptance evidence it leaves | Plan source |
|---|---|---|---|
| D1 | The diagram register: every approved row is model-backed, rendered and live-verified | `docs/plans/asset-authoring.md`; the completion gate named in the synthesis (128 rows, 0 outstanding) | `docs/plans/asset-authoring-synthesis.md` |
| D2 | The document-backed register: every approved catalogue/matrix/principles row is typed and published | 300 rows, 0 anomalies, read by the synthesis's coverage check | same synthesis |
| D3 | Named structural exceptions, never silently dropped | `docs/plans/asset-authoring-exceptions.json` | same synthesis |
| D4 | The coverage instrument and analysis page | `scripts/model-artefacts.py` (`--coverage --complete`, `--coverage --live`, `--coverage --non-diagram`) | same synthesis |

- **Dependencies (seed `depends_on`):** T17. The synthesis does not evidence this edge; the seed row
  is authoritative.
- **Open units:** rollup #1289 (open); retrofit unit #1327 closed. **Next unit:** none open; the next
  per-project unit is opened from #1289 and is not yet a labelled issue.

## 19. How the dossier is kept true

- **The seed is the register.** `seed/programme.json` is the one authority for a project's key,
  track, tranche, dependency set and issue set; a project that is not a row does not exist, and this
  dossier never adds one.
- **The output standard is the class.** `seed/output-standard.json` selects each class by its `when`
  facts. Three tracks — `web`, `maturity`, `agent` — select no class; that is a named register gap,
  not a private reading, and the affected section says so.
- **The coverage record is the status.** `docs/design/data/coverage.json` reports each project's
  measured status in its own vocabulary, and the queue is where open work is counted. A dossier word
  that disagrees with the measured record is wrong, and the record is not narrated around:
  "delivered" here means the unit closed, not that the probe exists.
- **Every cited path exists.** The artefact rows were checked with `test -e`; an absent set is
  recorded as ABSENT or NOT YET DUE, never as a path that does not exist.
- **A change is a data PR.** Adding, retiring or re-scoping a project is a reviewed change to
  `seed/programme.json` (and, where a plan exists, its brief), not an edit to this dossier alone;
  this file is a view over the register and is updated in the same change.
