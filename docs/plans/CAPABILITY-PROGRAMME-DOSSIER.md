---
document: capability-programme-dossier
version: 1
status: draft
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
category: projects-dossier
---

# Capability programme dossier

## 1. The envelope and the register

This dossier is the single definition of each project the capability programme adds or reactivates.
The envelope is `docs/SPEC_V2.md` §0 (D80–D86): one multi-agent framework that carries strategy to
completed work for the conveyor's own estate and the tenant product applications it serves, with
text/documents, stills, audio and website content in scope and video/render deferred (D84); the
agent platform stays a separate MCP consumer (D81) and the shared website harness stays outside the
repository (D82). The register is `seed/programme.json`: every project below is a row there, and the
row — not this dossier — is the authority for key, track, tranche, dependencies and status. The
coverage record (`docs/design/data/coverage.json`) is the status source. Its vocabulary is the
measured one — built, partial, planned, absent, proposed, standing, archived, unproven — and its
proof rule shows a delivered row `unproven` until a live probe lands inside the window. This
dossier's word "delivered" therefore means the unit is closed; the coverage record's word is the
measured state.

A project section states the outcome, the in/out boundary, up to four intermediate deliverables
with the acceptance evidence each leaves, the typed dependencies, and the current state measured
2026-12-13. Where a brief defines no acceptance for a deliverable, this dossier says so instead of
inventing one.

**Reference inputs.** The owner's private development fleet is analysed as a reference source, never
a dependency: its delivery machinery is the model behind the unit protocol and gate evidence, and
its blog-authoring pipeline is the model behind BLOG-PROGRAMME and W1. The mapping, the boundary and
what each project cites are in [`reuse/fleet-reference-inputs.md`](reuse/fleet-reference-inputs.md).

## 2. M1 — As-is capability audit

- **Key / track / tranche:** M1 / merqi / 14.
- **Outcome:** an evidenced, read-only capability inventory and disposition register for the sales,
  marketing and growth applications, the CRM and the w2v stack, with a duplication map and measured
  benefit baselines, so M2 designs from facts instead of the old applications' claims.
- **In scope:** read-only inventory of the five sources; evidence gathering; the disposition
  register; the duplication map; the baselines; the signed drop list; confirmation or correction of
  the autonomy/RACI coverage note; the w2v orchestrator procedure inventory (D2, D4).
- **Out of scope:** any code change, migration, decommission or live traffic change; any build unit;
  any re-architecture. The audit reads and records; it does not fix.
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | Capability inventory, one row per route, worker, table and screen with a source or `unverified` | `docs/plans/merqi/M1/capability-inventory.md` (M1.1) | `docs/plans/merqi/M0/briefs/M1-as-is-analysis.md` |
  | D2 | Disposition register, one keep/refactor/drop/reuse/unknown row per capability, every drop owner-signed | `docs/plans/merqi/M1/disposition-register.md` (M1.2) | same brief |
  | D3 | Cross-application duplication map names every copy and its differences | `docs/plans/merqi/M1/duplication-map.md` (M1.3) | same brief |
  | D4 | Measured benefit baselines, each with value, method, window and source or `unmeasured` | `docs/plans/merqi/M1/benefit-baselines.md` (M1.4) | same brief |

- **Dependencies:** blocked-by M0 (definition set and analysis plan); blocks M2 (the current state
  and dispositions M2 designs from).
- **Current state (measured 2026-12-13):** **delivered** — unit #2079 closed 2026-12-10; coverage shows `unproven` until a live probe lands.

## 3. M2 — Full capability design

- **Key / track / tranche:** M2 / merqi / 14.
- **Outcome:** one live architecture contract and its typed artefacts for the whole merqi
  capability, validated by fresh agents and approved before any implementation unit is claimed.
- **In scope:** TOGAF ADM A–F artefacts through the modeller skills; the `architecture_contract`;
  the full capability design (flows, destinations, action families, aggregates/tables, procedures,
  tools, schemas, licence gates, the per-programme budget); the client-surface reuse map; the
  input-only dependency confirmation; the fresh-agent validation evidence.
- **Out of scope:** implementation, migrations, UI code, new walk rooms and new org units (D5), any
  Twenty or growth runtime (D4), and any implementation decision (D6).
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | Live architecture contract with flows, aggregates, actions, integrations, tools, licence gates and the per-programme budget | `docs/plans/merqi/M2/architecture-design.md` (M2.1) | `docs/plans/merqi/M0/briefs/M2-target-architecture.md` |
  | D2 | Typed and valid ADM artefacts (typed `architecture_artifact` rows with documents) | M2.2: each artefact is a typed row with its document, and the brief's `check-modelling-skills --require-model` check passes (`scripts/ci/check-modelling-skills.py`) | same brief |
  | D3 | Client-surface reuse map and the input-only dependency confirmation | `docs/plans/merqi/M2/client-surface-map.md` (M2.3); `docs/plans/merqi/M2/dependency-decisions.md` (M2.4) | same brief |
  | D4 | Fresh-agent validation and the owner's implementation decision | `docs/plans/merqi/M2/design-validation.md` (M2.5) | same brief |

- **Dependencies:** blocked-by M0 and M1; blocks M3, M4, M5A, M5B and M5C (no delivery starts
  without a live contract and the owner's decision); related M6 (only if M1 confirms a gap the
  design cannot close).
- **Current state (measured 2026-12-13):** **delivered** — unit #2104 closed 2026-12-11; coverage shows `unproven` until a live probe lands.

## 4. M3 — Sales capability in conveyor

- **Key / track / tranche:** M3 / merqi / 15.
- **Outcome:** a tenant's sales pipeline runs inside conveyor — a qualified lead becomes a typed card
  with linked contact/company cards, and demo, pricing, proposal, contract and onboarding are
  governed procedures with documents and approvals on the existing Portfolio & plan destinations.
- **In scope:** the sales domain actions and procedures; their tables and RLS; documents and
  templates; approval gates; metering of paid steps; destinations in the operator app and the walk.
- **Out of scope:** the marketing acquisition path (M4); any external CRM system of record (D4); the
  production actions (M5A); a second board, approval store or document store; new walk rooms (D5).
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | A qualified lead becomes a governed typed sales card with linked contact/company cards and an owner | M3.1: the card carries the typed fields, links and owner; the run is visible in the manifest and both clients | `docs/plans/merqi/M0/briefs/M3-sales-capability.md` |
  | D2 | Proposal and contract steps produce versioned documents behind approvals | M3.2: the document is stored and versioned; the approval is the gate, never a client rule | same brief |
  | D3 | Paid generation is licence-gated and metered before spend | M3.3: the gate allows or refuses before the spend; usage is recorded against the tenant | same brief |
  | D4 | The sales work renders on existing destinations | M3.4: the operator app renders it on existing Portfolio & plan routes; no new walk room | same brief |

- **Dependencies:** blocked-by M2 (live architecture contract); acceptance-blocked-by M5A (paid asset
  generation must be gated and metered); related M6 (only if M1 confirms a governance gap).
- **Current state (measured 2026-12-13):** **registered** — tranche 15 seed row; first unit #2453 open.

## 5. M4 — Marketing capability in conveyor

- **Key / track / tranche:** M4 / merqi / 15.
- **Outcome:** pull-based marketing runs inside conveyor — targets are discovered and enriched,
  campaigns and sequences engage through governed runs, and qualified leads are scored and handed to
  sales as typed cards with evidence, on existing Portfolio & plan destinations.
- **In scope:** marketing domain actions and procedures; their tables and RLS; campaign/sequence
  state; lead scoring and handover; destinations in both clients; metering of paid analysis and
  generation.
- **Out of scope:** the sales pipeline after handover (M3); any external CRM system of record (D4);
  the production actions themselves (M5A); a second scheduler, queue or document store; new walk
  rooms (D5).
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | Target discovery and enrichment recorded as typed company and contact cards with sources | M4.1: cards carry typed fields and sources; the run and evidence are visible in both clients | `docs/plans/merqi/M0/briefs/M4-marketing-capability.md` |
  | D2 | Campaigns and sequences engage through governed runs | M4.2: each engagement is a recorded action with its outcome; a refusal or suppression is recorded, not skipped | same brief |
  | D3 | A qualified lead is handed to sales with score, evidence and source | M4.3: the lead card carries score, evidence and source; the sales procedure can start from it | same brief |
  | D4 | The marketing work renders on existing destinations | M4.4: the operator app renders it on existing Portfolio & plan routes; no new walk room | same brief |

- **Dependencies:** blocked-by M2; acceptance-blocked-by M5A; related M5B and M5C (analysis and
  website outputs marketing consumes); related M3 (lead handover contract); related M6 (only if M1
  confirms a governance gap).
- **Current state (measured 2026-12-13):** **registered** — tranche 15 seed row; first unit #2454 open.

## 6. M5A — Content creation (text, stills, audio)

- **Key / track / tranche:** M5A / merqi / 15.
- **Outcome:** content creation runs as governed conveyor work — text and documents, still images
  and audio/voice produced by registered actions and database-resident procedures under a campaign
  programme, with artefacts as conveyor documents and paid generation metered against the budget.
- **In scope:** `produce.still` and its schema/effect; the text/document path (`produce.script`,
  `decks.render`, the unresolved phases and `produce.deliver` as M1 measured); the audio path
  (`produce.speech`, `media.*`); converted production procedures and knowledge rows; per-programme
  budget enforcement; the documents holding artefacts.
- **Out of scope:** `produce.render` and video production (M5V, #1749, CR-M5T-004); content analysis
  (M5B); website review/redesign (M5C); marketing/sales domain actions (M3/M4); resurrecting the
  orchestrator service or Studio SPA; external publishing (D7); a second run, scheduler or document
  store.
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | `produce.still` registered with an input schema and declared effect; the manifest phase resolves | M5A.1: registry assertion in `crates/actions/tests/registry.rs` | `docs/plans/merqi/M0/briefs/M5A-content-creation.md` |
  | D2 | Text/document and audio procedures run end to end, storing documents and the costed audio artefact | M5A.2: `crates/produce/tests/`; M5A.3: the audio acceptance artefact named in the brief | same brief |
  | D3 | Orchestrator stage, step, project-type, template and blueprint-binding definitions become procedure/knowledge rows | M5A.4: the brief's procedure-conversion artefact names each converted definition | same brief |
  | D4 | Paid generation respects the programme budget | M5A.5: within budget proceeds and meters; crossing it refuses before spend or requires a person's approval | same brief |

- **Dependencies:** blocked-by M1 and M2 (the audit, and the contract owning actions, procedures and budget field); blocks
  M3 and M4 acceptance; related M5B and M5C (conventions only); related M7 (v1 production services
  retire here with parity evidence).
- **Current state (measured 2026-12-13):** **in flight** — the seed row carries the open content-tranche
  rollup #2415 (content creation, analysis and the video studio).

## 7. M5B — Content analysis (QC, performance, research)

- **Key / track / tranche:** M5B / merqi / 15.
- **Outcome:** content analysis runs as governed work — produced assets are quality-checked, campaign
  performance is analysed from recorded facts, and audience/market research uses the existing
  scraping and analysis actions, with findings and evidence stored as conveyor documents.
- **In scope:** `produce.qc` and its schema/effect; analysis procedures and converted orchestrator
  analysis stages; `analyse.*` and `webscraper.*`; the campaign performance read; the analysis
  blueprints (`app_review`, `growth_bundle`, `marketing_scorecard`, `audit_video`); the documents
  holding findings.
- **Out of scope:** content creation tools (M5A); website review and redesign blueprints (M5C);
  external channel integrations or publishing (D7); a second analytics/event store or client-side
  dashboard; invented performance data where no source exists.
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | `produce.qc` registered and recording findings against the asset | M5B.1: findings recorded and reachable from the campaign record | `docs/plans/merqi/M0/briefs/M5B-content-analysis.md` |
  | D2 | An analysis procedure runs end to end, storing its analysis document with evidence | M5B.2: `crates/produce/tests/` | same brief |
  | D3 | Campaign performance and audience/market research are analysed from recorded facts and sources | M5B.3: the document names its data sources and window, no unsourced figure; M5B.4: `webscraper.*` and `analyse.*` supply evidence stored with sources | same brief |
  | D4 | Analysis stages and steps are database-resident | M5B.5: the brief's procedure-conversion artefact; no analysis definition left hardcoded | same brief |

- **Dependencies:** blocked-by M1 and M2 (the audit and the design frame); related M5A (QC checks its artefacts); related M4 acceptance
  (marketing consumes performance and research outputs); related M7 (analysis services retire only
  with parity evidence).
- **Current state (measured 2026-12-13):** **in flight** — M5B units open (#2436, #2435, #2121,
  #2119); the content-tranche rollup #2415 groups them.

## 8. M5C — Website review and redesign

- **Key / track / tranche:** M5C / merqi / 15.
- **Outcome:** website review and redesign run as governed work — the `website_review`, `web_design`,
  `web_design_v2`, `cro_audit` and `seo_audit` blueprints resolve to registered actions and
  database-resident procedures, leaving a review report and redesign specification/mockup as
  documents; no live website is modified, deployed or cut over.
- **In scope:** the website-family blueprint phases and action wiring; the review report, redesign
  specification/mockup and CRO/SEO findings as documents; converted orchestrator website stages; the
  evidence sources (`analyse.site`, `analyse.app`, `analyse.content`, `webscraper.*`,
  `media.render_html`).
- **Out of scope:** editing, deploying or cutting over any live website; a CMS integration; external
  publishing (D7); content creation tools (M5A); non-website analysis procedures (M5B); a new client
  or destination. Website content authoring and publication into the shared harness are W1's (D82).
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | A website review runs and stores its report | M5C.1: every phase resolves to a registered action; the report names its findings and evidence sources | `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md` |
  | D2 | A redesign specification/mockup is stored and versioned as a document | M5C.2: the specification is a conveyor document; no live website modified, deployed or cut over | same brief |
  | D3 | CRO and SEO analyses carry their evidence | M5C.3: each recommendation names its evidence; an unmeasured claim is marked unmeasured | same brief |
  | D4 | Website stages and steps are database-resident and document-only | M5C.4: the brief's procedure-conversion artefact; procedures declare document effects and no deployment action | same brief |

- **Dependencies:** blocked-by M1 and M2 (the audit and the design frame); related M4 acceptance (marketing consumes review and redesign
  outputs); related M5A and M5B (conventions only); related M7 (the old website-redesign service
  retires only with parity evidence).
- **Current state (measured 2026-12-13):** **in flight** — M5C units open (#2409, #2120); the
  content-tranche rollup #2415 groups the tranche.

## 9. M6 — Native CRM cards and the confirmed autonomy-governance gap

- **Key / track / tranche:** M6 / merqi / 15.
- **Outcome:** the CRM facts the sales and marketing flows use are carried by conveyor's native typed
  cards and documents, and any evidence-confirmed autonomy-governance gap is closed or explicitly
  dispositioned; no Twenty or growth runtime is introduced.
- **In scope:** the reopen decision on measured evidence; design and build of a confirmed gap over
  the existing `approvals.*`, `authority.*`, `raci.*` and `job_authorities.*` primitives; native card
  coverage of the CRM facts actually used; acceptance evidence.
- **Out of scope:** refactoring growth in place; the Twenty fork, its SSO overlay and workspace
  provisioning; any external CRM system of record; the marketing/sales domain actions (M3/M4); new
  walk rooms or org units (D5).
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | The reopen is decided on measured evidence | M6.1: a confirmed gap is selected, or the project is retired; reason, measured cost and approver recorded | `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md` |
  | D2 | A confirmed gap closes on an existing conveyor primitive | M6.2: the read or linkage exists, is covered by tests, and no Twenty/growth runtime is added | same brief |
  | D3 | The native card model carries the CRM facts actually used | M6.3: each fact is represented by the typed card model, a link or a document; no external CRM introduced | same brief |
  | D4 | Not defined | The brief's acceptance set is three scenarios (M6.1–M6.3); any fourth deliverable is set by the first unit | same brief |

- **Dependencies:** blocked-by M3 and M4 (the seed row's edges; a native card build needs the sales and
  marketing capability first); M1 supplies the measured growth/CRM evidence and M2 the design frame;
  related the lead/handover data boundary with M3.
- **Current state (measured 2026-12-13):** **registered** — tranche 15 seed row; first unit #2455 open (the measured-case gate).
  brief retires the project without a build if the reopen decision is "no gap".

## 10. M7 — w2v service retirement

- **Key / track / tranche:** M7 / merqi / 16.
- **Outcome:** the remaining w2v services whose capability is live in conveyor retire with measured
  parity evidence, while the old sales, marketing, growth and Twenty applications are left untouched.
- **In scope:** the retirement parity check per service; the retirement sequence; release receipts
  and live probes proving the conveyor path; the evidence record.
- **Out of scope:** migrating or decommissioning the sales, marketing, growth or Twenty
  applications; any traffic switch of those applications; any behaviour-parity claim; a big-bang
  retirement without a measured parity check. Video/render retirement waits on the M5V render path.
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | A retired w2v service has measured capability parity | M7.1: every used capability it served is reachable in conveyor; the retirement records its evidence | `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md` |
  | D2 | The four old applications are provably untouched | M7.2: no deployment, repository or traffic of the four is changed; the evidence records the unchanged state | same brief |
  | D3 | A retired service has a release receipt and a live probe | M7.3: the live probe exercises the conveyor replacement; the receipt names the deployed revision | same brief |
  | D4 | Not defined | The brief's acceptance set is three scenarios (M7.1–M7.3); any fourth deliverable is set by the first unit | same brief |

- **Dependencies:** blocked-by M3, M4 and M5A–M5C (the seed row's edges: the v1 content capability must
  be complete in conveyor before services retire); related M2 (the contract naming replacement
  actions).
- **Current state (measured 2026-12-13):** **registered** — tranche 16 seed row; first unit #2456 open.

## 11. W1 — Web presence

- **Key / track / tranche:** W1 / web / 14.
- **Outcome:** the conveyor turns a tenant's website brief into a reviewed page spec and publishes
  that content into the shared website harness, without owning the harness, its hosting or any
  product runtime.
- **In scope:** the page spec (sections, copy, media references, links, locale, tenant/domain
  binding); authoring from a brief using the existing produce/analyse/media/documents families; the
  review gate; publication into the shared harness through one seam; tenant and domain mapping; the
  site inventory of every product application and its domain.
- **Out of scope:** implementing the shared harness (scaffolding, routing, hosting, TLS, DNS,
  rendering); product application runtimes; CRM, lead capture and sales procedures; video and render
  production (D84).
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | Page spec and site inventory as content objects | W1.1: the spec names tenant, domain, locale and ordered sections and is a conveyor document; W1.2: every product application and domain is named, or reported unmapped | `docs/plans/web-presence.md` §Deliverables W1-D1 |
  | D2 | A brief and its assets draft a page spec | W1.3: sections, copy and media references name the brief or a source asset; nothing published before review | same plan, W1-D2 |
  | D3 | The review gate and versioning | W1.4: an unreviewed spec cannot publish; W1.5: the author cannot approve its own draft; W1.6: a change is a new version with history retained | same plan, W1-D3 |
  | D4 | Publication into the shared harness | W1.7: the harness receives and serves the versioned content for the mapped domain; W1.8: republishing needs no harness change | same plan, W1-D4 |

- **Reference input:** the fleet's blog-authoring publish → dist → retrieval chain, as the
  acceptance shape of the publish seam ([`reuse/fleet-reference-inputs.md`](reuse/fleet-reference-inputs.md) §2).
- **Dependencies:** blocked-by M2 and T17 (the seed row's edges: the design frame, and the tenant asset
  authoring lifecycle and review gate it reuses); M1 supplies the brief and content families; related T19 (if the review gate is convened as a meeting); external the shared
  website harness repository (the live publication acceptance waits on it).
- **Current state (measured 2026-12-13):** **in flight** — seed row present; unit #2383 (inventory) and #2457 (first unit) open (the
  site and chat-bridge inventory); the plan's earlier "no seed row" starting-state note predates the
  row.

## 12. C1 — Measurement and improvement (the CMMI-5 loop)

- **Key / track / tranche:** C1 / maturity / 15.
- **Outcome:** the conveyor's own configuration is a measured subject and the CMMI-5 loop — baseline,
  causal analysis, versioned change, adoption decision — runs as a standing capability from rows,
  not as an occasional campaign.
- **In scope:** the six configuration subjects (roles, jobs, processes, procedures, prompts, tools);
  a process-performance baseline per subject naming instrument version, held-out split, noise band
  and threshold version; the causal-analysis record on a measured deviation; the versioned change
  and its held-out evaluation; the adoption decision with before/after evidence; the standing
  trigger when a deviation crosses its band.
- **Out of scope:** a second metrics store, decision store or stored metric (D37); a new model
  vendor, instrument implementation or executor; video and render production (D7); CMMI appraisal or
  certification.
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | Standing process-performance baseline per subject | C1-D1: a change whose subject has no baseline is refused; the baseline names an instrument version and noise band; metrics reads name the `metric_threshold` version | `docs/plans/maturity/C1-measurement-and-improvement.md` §5 |
  | D2 | Causal analysis on a measured deviation | C1-D2: deviation and instrument carried through open/analyse/hypothesise; a candidate before the hypothesis is refused; the Get separation holds | same plan, §5 |
  | D3 | Versioned configuration-change evaluation | C1-D3: before/after and instrument versions pinned; `compare` returns `409 not_comparable` across instruments or splits; a regression records the revert | same plan, §5 |
  | D4 | Adoption decision with before/after evidence | C1-D4: `kata_self_approval` refused; adoption without a before/after pair refused; per-subject loop state is a read model over `kata`/`kata_measurement`/`decision` | same plan, §5 |

- **Dependencies:** depends-on T11 (metrics read models and versioned thresholds); S17 (benchmark
  harness); S18 (kata continuous improvement); S19 (eval builder); S20 (eval hillclimb); S21 (prompt
  instrument); T5 (the kata on the V2 spine); T12 is a consumer, not a blocker.
- **Current state (measured 2026-12-13):** **registered** — tranche 15 seed row; first unit #2458 open; the existing instruments (evals, benchmarks, hillclimb, inference ledger, metering) are the base.
  standing project whose exit is a measured loop, not a feature.

## 13. A1 — Agent layer capability record

- **Key / track / tranche:** A1 / agent / 13.
- **Outcome:** the delivered agent-layer capability record — role prompts, the first agent→toolkit
  grant, the wiring report and its gate, and the product view — with the agent platform itself left a
  separate MCP consumer.
- **In scope:** role dispositions and author role text for the bound roles (`pm`, `kanban_coach`,
  `sre`); the first grant, `sre` to the `ops` toolkit read tools, through a new release and a gated
  binding; the repo-level wiring check and live drill; the usage and per-role wiring product view.
- **Out of scope:** the agent platform runtime (a separate MCP consumer under D81/D59); new bindings
  for governance-only or standby roles; any Twenty or growth runtime.
- **Intermediate deliverables:**

  | ID | Deliverable | Acceptance evidence it leaves | Plan source |
  |---|---|---|---|
  | D1 | Role prompts: authored role text for the three bound roles; binding activation refuses an authority-bearing role whose executor has none | Acceptance set by the first unit (#1921) | `docs/plans/inception/agent-layer/2026-12-08-agent-layer-state.md` §5 |
  | D2 | First tool grant: a new `sre` release naming the five ops read canonicals, bound and approved by a distinct approver; one live run whose tool call names the agent | Acceptance set by the first unit (#1921) | same record, §4–§5 |
  | D3 | Wiring report and gate: the repo-level check plus the live drill, refusing a bound role on an unserved model or with zero authority rows | Acceptance set by the first unit (#1921) | same record, §5 |
  | D4 | Product view: `capability_agents.usage` and the per-role wiring surfaced on the Agents and Jobs screens | Acceptance set by the first unit (#1921) | same record, §5 |

- **Dependencies:** depends-on T13 (the tool platform the grant rides on).
- **Current state (measured 2026-12-13):** **delivered** — unit #1921 closed 2026-12-09; coverage shows `unproven` until a live probe lands.

## 14. How the dossier is kept true

- **The seed is the register.** `seed/programme.json` is the one authority for a project's key,
  track, tranche and issue set; a project that is not a row does not exist, and this dossier never
  adds one.
- **The coverage record is the status.** `docs/design/data/coverage.json` reports each project's
  measured status in its own vocabulary, and the queue (`gh issue list --label unit --state open`)
  is where open work is counted. A dossier word that disagrees with the measured record is wrong,
  and the record is not narrated around: "delivered" here means the unit closed, not that the
  probe exists.
- **A change is a data PR.** Adding, retiring or re-scoping a project is a reviewed change to
  `seed/programme.json` (and, where a plan exists, its brief), not an edit to this dossier alone;
  this file is a view over the register and is updated in the same change.
