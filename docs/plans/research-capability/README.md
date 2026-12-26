---
document: research-capability
version: 1
status: draft
owner: research-capability lane
baseline: origin/main@e14904175c
measured: 2026-12-22
---

# The research capability — design

**Lane:** `lane/research-capability` · **Worktree:** `.worktrees/research-capability` ·
**Tracking issue:** #3423 · **Plan:** `PLAN.md` · **Next session:** `NEXT-SESSION.md`

One agentic research capability inside conveyor, usable for business (strategy, marketing, sales),
healthcare research, legal research, computer-science research and any other field. It is **not a
new service**: it is a set of conveyor primitives (rows + actions), a research organisation
(industry → departments → jobs → positions/RACI), research method profiles and toolkits, and
procedures that compose the tools conveyor already has (discovery, webscraper, media discovery,
scientific statistics/formal, strata, lean4, inference, documents, memory).

It re-architects the AHTAPol/KAG research platform — a field-neutral research kernel plus
capability packs and solution profiles spread across a dozen Python services — onto conveyor's four
units (**job, card, approval, run**) and its decision ladder.

## 1. Sources researched (2026-12-22)

| Source | What it contributed |
|---|---|
| `nonagenticai/AHTAPol` (GitHub, local clone `~/Movies/nonagenticai/AHTAPol`) | docs `08` (product scope + architecture decisions: research kernel, packs, profiles, automation axes, invariants, run manifest), `09` (service specs 8810/8811/8813/8814/8815), `16` (canonical domain data model: evidence, normative works, recommendations, regulatory provisions, invariants), `17` (ADR regulatory model), `18` (charter legal-governance owner), `12` (AHTAPol profile), international guideline KB scope, disease/procedure/regulation/guideline/recommendation relations |
| Archived repos (reference only; **no runtime dependency**) | `evidence_review_service` (8810 protocol versions, corpus versions, dedupe, screening, conflicts, flow, exports, observations, assertions, snapshots), `research_output_service` (8811 hash-pinned compilation), `discovery-engine` (8807 nine sources, snowball, trust), `karma_service` (8801 extraction proposals), `hirag_service` (8802 hierarchical retrieval), `scientific-processor` (8808 stats, formal, verification), `research_contracts` (canonical hash profile, envelopes), `research-e2e` (qualification harness), `kag` / `kag_orchestrator` / `kag_graph_service` |
| Local checkouts | `fr` (control plane, AG-UI, approvals), `scientific-processor`, `research_contracts` |
| Conveyor `origin/main@e14904175c` | `apps/research` (discovery, webscraper, media), `apps/scientific` (evidence review, stats, formal), `research.*` / `discovery.*` / `scientific_stats.*` / `scientific_formal.*` actions, toolkits, `source`/`source_passage`/`source_pack`, `blog_*` evidence ledger (0167), `strategy_claim` (0200), organisation/position/RACI model (T0, T20), decision ladder (§7), tool broker (§11), `SPEC_V2.md`, `SPEC_LEGACY_KAG.md` |

## 2. What the AHTAPol and legal research says — the ideas we keep

### 2.1 The field-neutral research kernel (AHTAPol `08` §4)

Core concepts: `Workspace`, `ResearchProject`, `Protocol` (versioned, lockable statement of
questions, methods and decision rules), `ResearchAsset`, `Corpus` (versioned set of source records
and document versions), `SourceRecord` (bibliographic identity, distinct from the file),
`DocumentVersion` (immutable content with provenance and rights), `ResearchObject`,
`EvidenceLocation` (exact locator with a typed selector), `Observation` (typed value or statement),
`Proposal` (unapproved candidate change), `Decision` (append-only), `ApprovalAttestation`,
`AnalysisSpec`, `AnalysisRun`, `Artifact`, `Publication`.

Three layers: an always-installed research kernel → independently entitled **capability packs**
(systematic review, evidence synthesis, appraisal, decision modelling, health economics, guideline
intelligence, terminology/multilingual mapping) → tenant **solution profiles** (vocabulary, schemas,
workflow transitions and gates, role mappings, templates, enabled methods, terminology bindings,
retention/rights policy).

### 2.2 Automation and human authority (`08` §6, §10)

- Four independent axes: **effect** (read/calculate vs mutation), **authority**
  (calculate/propose/decide/approve/publish), **method** (deterministic/rules/statistical/LLM/expert),
  **governance** (permitted actor, reviewer, approver, blinding, segregation of duty).
- Machine output is a **proposal** until an authorised actor accepts it.
- **Automatic exclusion is disabled by default.** It may be enabled only for a profile and protocol
  with a locked validation set, approved error thresholds, monitoring and stopping rules, an
  explicit verification policy and a reversible audit trail.
- GRADE, EtD, RoB, AGREE, applicability, recommendation strength, economic-model structure and
  publication remain **attributable human judgements**.
- Invariants: every accepted observation resolves to an immutable source version and an exact
  evidence location (or is explicitly an expert assertion); approved records are append-only and
  correction supersedes; runs and publications pin input snapshots, profile, terminology release,
  method, engine, template and software versions; search/graph stores are projections; delivery is
  at-least-once with idempotent handlers; unsupported capability is explicit; **no generated
  citation is valid unless its source locator resolves and is authorised**; no profile bypasses
  tenant, rights, provenance, approval or audit controls; approval and application are distinct.
- **Run manifest**: input/parameter hashes; source retrieval metadata (URL, timestamp, edition,
  ETag/Last-Modified, content hash); protocol, profile, schema, terminology, mapping and template
  versions; parser, extraction model, prompt and proposal versions; method, engine/provider,
  engine version, packages, seed, convergence and tolerances; application commit and image digest,
  OS, numerical library/BLAS, hardware class, validation suite; rights and translation status;
  actor approvals and supersession links; artifact hashes.

### 2.3 Legal research (AHTAPol `16` §9/§11/§17, `17`, `18`, KB scope, relations doc)

- **The recommendation is the central object.** Disease scopes the population; a procedure is one
  intervention type; a guideline edition is the container and provenance source for a set of
  recommendations; a **regulation is a separate external legal/policy constraint** on
  organisations, procedures, guidelines or implementation — never squeezed into `Guideline`.
- **Canonical identifiers, not canonical meanings.** An internal stable identifier plus versioned
  external mappings (`exact`, `broader`, `narrower`, `related`, `not-equivalent`) with method,
  confidence, reviewer, approval, effective/transaction interval, evidence and licence/display class.
- **Normative work / edition / manifestation**, and `RegulatoryInstrument`, `RegulatoryProvision`,
  `RegulatoryEffect` separate from `Recommendation`.
- **Legal-governance owner seat.** Remit: legal meaning, legal authority and rights over legal
  content. Exhaustive decision rights O-4/O-6/O-8/O-9/O-10 plus acceptance 2 of the regulatory ADR.
  Eligibility: a qualified legal practitioner or equivalent; **two-people rule** (holder ≠
  architecture owner). **Vacancy default**: while the seat is vacant, no interpretation above
  `machine-proposed` or `non-authoritative-summary` may be accepted.
- **Pre-ADR denylist**: no canonical regulatory table, API, event, schema/migration, capability or
  profile activation, graph label or search mapping until the regulatory ADR is accepted by both
  the architecture owner and the legal-governance owner. Ordinary regulatory source documents may
  always be acquired and stored as `ResearchAsset`/`DocumentVersion`.
- **Rights ≠ entitlement.** Storage, processing, display, export and redistribution are separate
  rights decisions; entitlement to a capability never grants rights to content.

## 3. What conveyor already has (measured at `origin/main@e14904175c`)

| Area | Present | Where |
|---|---|---|
| Organisation | industry → ordered departments → job → job_release → job_binding; `position` (line/change chains), `position_authority`, delegation, RACI, `chain_of_command`, collaboration, messages, queues | SPEC_V2 §4, T0/T20 (`0040`, `0119`, `0121`, `0122`) |
| Work | portfolio/programme/project/WBS/card/run/step/attempt; approvals with dual control and evidence; meetings; registers; baselines; benefits; dependencies | §5, §6.8 |
| Decision ladder | rule → laya → generation → human; `decision`, `decision_option`, `decision_policy`; `inference_call` ledger | §7 |
| Knowledge & memory | `source`, `source_passage`, `source_pack`, `source_pack_member`, `capability_knowledge` pins, `run_context_manifest`, memory records, lessons | `0205`, §7.6 |
| Tools | `toolkit`/`tool`/`tool_binding`/`tool_call` broker; published toolkits: discovery, scientific, webscraper, media_discovery, retrieval (strata), lean4, coding, ops, … | §11, `seed/toolkits/` |
| Research tools | `discovery.*` (sources/search/paper/references/citations/snowball), `research.*` (web_capture, papers_search, media_search, media_transcript, repo_read, repo_snapshot, artifact_lookup, book_query retired), `scientific_stats.*` (meta_analysis, confidence_interval, trend), `scientific_formal.*` (translate, verify) | `crates/actions/src/integrations/{discovery,research,research_evidence,scientific}.rs` |
| Research apps | `apps/research` (discovery service: sources, snowball, dedupe, trust; webscraper; media discovery), `apps/scientific` (evidence review family: reviews, protocol versions, corpus versions, dedupe clusters, screening assignments/decisions/conflicts/adjudications, flow, exports, research objects, observations, assertions, snapshots, durable jobs; stats; formal) | `apps/research`, `apps/scientific` |
| Evidence-ledger precedent | `blog_claim`, `blog_artefact`, `blog_open_question`, `blog_article_evidence`, `blog_review` (typed ledger, content-addressed dossier, forced RLS); `strategy_claim` (approved claim citing a document) | `0167`, `0200` |
| Documents | `document` + MinIO under tenant prefixes, revisions, content hash; `governed_asset` | §11.10, S09 |
| Tenants | `nonagentic` (software), `AHTAPol` (health-technology-assessment: evidence, health_economics, assessment, guidelines; 9 draft jobs), `w2v` (media) | `seed/organisation.json` |
| Game UI | Gemba Walk: nine-floor building; roles are view presets; the same server contract | GEMBA-WALK-SPEC, `crates/walk-game` |

### Gaps (what the design must add)

- No research protocol primitive in conveyor's own schema; protocols live in `apps/scientific`'s
  separate schema.
- No research corpus/source/evidence/observation/claim ledger in conveyor: `blog_*` is blog-only;
  `source`/`source_passage` are knowledge read models, not a research evidence ledger with locators
  and rights.
- No research screening primitive in conveyor's own model (it exists inside `apps/scientific`).
- No research analysis spec/run manifest and no research publication primitive.
- No research profile / method-pack primitive (capability packs + solution profiles).
- No legal/regulatory research model (interpretation states, legal-governance seat, the ADR gate),
  and no legal-governance position in the organisation.
- No cross-industry research organisation (only AHTAPol draft jobs).
- No `research` project type, and no bound/active research jobs or procedures.

## 4. Design — the research capability on conveyor primitives

### 4.1 Principles

1. **One research kernel, many profiles.** The kernel is field-neutral; legal, HTA, business and CS
   are profiles (versioned tenant rows + procedures + templates + gates), never code branches.
2. **Evidence first.** Every accepted observation, claim and output resolves to an immutable source
   version and an exact evidence location (or is marked `expert_assertion`). No locator, no claim.
3. **Proposal until accepted.** Machine (LLM/statistical) output is a proposal; acceptance is an
   `approval` row (human by default) or a tenant-configured automation policy with a locked
   validation set.
4. **Reuse the four units.** Every research step is a card/run; every decision is an approval (or a
   meeting); every tool call is a `tool_call`; every model call is an `inference_call`; every
   artefact is a `document` with a content hash.
5. **Pinned and reproducible.** Protocol version, corpus version, profile version, method/engine,
   tool versions, prompt versions, input hashes and artefact hashes are pinned in a run manifest.
6. **Rights ≠ entitlement.** Content rights (store/process/display/export/redistribute) are recorded
   on every source and checked at retrieval, display and export. R15-A makes the check explicit
   (`crates/store/src/research_rights.rs`): the kernel refuses only on an explicit denial — an
   explicit `display: false` refuses `research.evidence_get` / `research.source_get` and
   `research.output_compile` (`409 rights_denied`); an explicit `export: false` or `display:
   false`, or the `restricted` display class, refuses `research.output_export` (`409
   rights_denied`); a restricted-class record stays readable on the gated `research:read` API
   and carries its rights snapshot. R20-A evaluates each use on its own basis (R20.1):
   `store`, `display`, `export`, `analysis_input`, `redistribute`, `provider_send`,
   `model_inference`, `translation`, with territory, attribution, expiry and link-only
   honoured; an append-only `research_rights_grant` row (subject × action × use_basis) is the
   override layer, recorded with `research.rights_set` and evaluated by `research.rights_check`
   (see `research.rights_get` for the current grants).
7. **The ceiling is configuration.** Interpretation ceilings, auto-exclusion and approval policies
   are tenant rows; the default is human.
8. **No second store.** Search/graph projections rebuild from conveyor rows; no graph database and
   no separate research service as system of record.

### 4.2 Organisation — the bevy game's organisational setup

The research capability uses conveyor's organisation model — the same rows the Gemba Walk renders:
industry → ordered departments → jobs → positions/chain of command/RACI/authority. It adds no new
building level; research work appears in the existing rooms (knowledge & sources on Strategic 1,
procedures/authoring on Tactical 1, programme/plan/execution, tools, decisions/meetings).

**A `research` industry template** (a first-class research tenant, and the same department/job rows
installable into any tenant):

| Department | Jobs |
|---|---|
| `research_governance` | `research_lead` (charter, protocol approval, publication gate), `research_governance_owner` (methods/ethics gate), `legal_governance_owner` (legal interpretation decisions; vacant by default) |
| `discovery` | `information_specialist` (search strategy, source acquisition, surveillance), `screening_reviewer` (title/abstract and full-text screening) |
| `evidence` | `systematic_reviewer`, `data_extractor` (evidence locations, observations), `appraiser` (RoB/GRADE/AGREE drafts → human judgement) |
| `synthesis` | `methodologist` (protocol design, analysis specs), `statistician` (meta-analysis, confidence intervals, trend, decision modelling), `synthesis_author` (claims, reports) |
| `legal` | `legal_analyst` (normative work, provisions, recommendations; proposes, never authoritative), `terminology_curator` (mappings, review state) |
| `output` | `report_author` (compile hash-pinned output), `publication_manager` (publication gate) |

- **Existing tenants.** AHTAPol's four departments already carry `information_specialist`,
  `screening_reviewer`, `systematic_reviewer`, `health_economist`, `biostatistician`, `hta_analyst`,
  `report_author`, `guideline_methodologist`, `terminology_curator` (all draft). The slice activates
  them with anatomy and adds the missing jobs (`research_lead`, `data_extractor`, `appraiser`,
  `legal_analyst`, `legal_governance_owner`). Business research lives in the software tenant's
  departments (strategy/marketing/sales) using the same jobs/procedures; legal research in a
  `legal` department/profile; CS research in the software tenant's R&D/engineering departments.
- **Positions and RACI.** The research governance board is a `governance_body` with a standing
  `meeting_type`; RACI assigns exactly one `A` per protocol/project. (R11 seeds the board, its
  forum type and the `A` over the research governance department, and `research.protocol_lock`
  accepts only the project's seated accountable holder; R12 ships the eight phase card types
  and their four-stage process type files, the `research` process map and `research.*` grants
  on the research jobs, and `migrate --research-activation` (`--tenant <slug>`,
  `--research-consumer <business|ahtapol|cs|legal>`) installs the consumer's organisation
  template (`business` → the software tenant's `strategy`/`marketing`/`sales` business research
  template, R16-C; `cs` → the software tenant's `research_engineering` department, R18-C;
  `ahtapol` and `legal` → the field-neutral `research` industry template) plus the consumer
  profile, a starter research project pinned to the active profile version,
  its anchored starter protocol version 1 and the project's RACI `A` naming the vacant
  `research_lead` seat.) The `legal_governance_owner` is
  a `position` whose `position_authority` holds `research.interpretation_accept` (and the ADR
  acceptance) — **vacant by default**, which enforces the vacancy default mechanically
  (`409 position_vacant`).
- **Project type `research`**: phases `protocol → corpus → screening → extraction → appraisal →
  synthesis → analysis → publication → close`; gates: protocol lock, screening completion,
  extraction acceptance, appraisal judgement (the R20-P acceptance gates), publication. R12 ships one card type per phase
  (`research_protocol` … `research_publication`, card types 87 → 95), the eight research phase
  process type files
  `seed/processes/types/research_{protocol,corpus_curation,screening,extraction,appraisal,synthesis,analysis_run,publication}.yaml`
  (process catalogue 292 → 324; `research_spike.yaml` predates the lane)
  and the `research` process map repeating the nine phases in order (`seed/processes/maps.yaml`,
  maps 3 → 4).

### 4.3 New primitives (tables + actions)

Every table is tenant-scoped (`tenant_id uuid NOT NULL DEFAULT app_current_tenant()`), ENABLE +
FORCE RLS, expand-only migration, composite tenant FKs; accepted rows are append-only.

1. **`research_protocol` / `research_protocol_version`** — a protocol is a versioned, lockable
   statement of question (PICOTS-like fields in `meta`), eligibility criteria, outcomes, methods and
   automation policy; a version is immutable once locked.
   Actions: `research.protocol_create`, `research.protocol_version`, `research.protocol_lock`,
   `research.protocol_get`, `research.protocol_list`.
2. **`research_corpus` / `research_corpus_member` / `research_corpus_version`** — a corpus is a
   versioned set of source records/document versions; sealing a version pins the member hashes.
   Actions: `research.corpus_create`, `research.corpus_add`, `research.corpus_seal`,
   `research.corpus_get`.
3. **`research_source`** (bibliographic record: DOI/PMID/arXiv/ISBN in `meta`, title, authors, year,
   kind, rights/licence class, origin) and **`research_evidence`** (evidence location: source_id,
   document_id, optional passage_id, locator text/selector jsonb, quote, content_hash, rights
   snapshot, captured_by). Reuses `source`/`source_passage`/`document`; the evidence row is the
   exact, hash-pinned locator a claim resolves to. R20-E: the selector carries a typed
   `kind` union (`page`, `char_range`, `section`, `paragraph`, `quote`, `figure`, `table`,
   `xpath`, `time`, `doi`) validated at capture, a `quoted_text_digest` pinned from the quoted
   text, and a resolve round-trip (`research.locator_resolve`); a legacy free-form selector
   without `kind` stays accepted.
   Actions: `research.source_register`, `research.source_get`, `research.evidence_capture`,
   `research.evidence_get`, `research.evidence_list`, `research.locator_resolve`.
4. **`research_screening_decision`** (protocol_version_id, source_id, stage `title_abstract|full_text`,
   decision `include|exclude|maybe|uncertain`, reason, reviewer, blinded round) and
   **`research_screening_conflict`** (unblind, adjudicate). Flow counts (identification → screened →
   included) are computed, never stored.
   Actions: `research.screen_assign`, `research.screen_decide`, `research.screen_decisions`,
   `research.screen_queue`, `research.screen_stages`, `research.screen_conflicts`,
   `research.screen_unblind`, `research.screen_adjudicate`, `research.screen_policy_get`,
   `research.screen_policy_set`, `research.screen_complete`, `research.flow` (see
   `SCIENTIFIC-COMPAT.md` for the evidence-review mapping). `research.reliability_compute`
   (R20-L) computes inter-rater reliability (Cohen's kappa, Fleiss' kappa, ICC(1,1), agreement
   rate) over the blinded screening decisions (refused `409 screening_blinded` until the
   screening completes) or appraisal draft judgements; the report carries counts and
   coefficients only, never a rater identity.
5. **`research_observation`** — typed extracted value: protocol_version_id, subject (research object),
   field, value jsonb, evidence_id, state `proposed|accepted|rejected|superseded`, proposed_by/kind,
   accepted_by, approval_id.
   Actions: `research.observation_propose`, `research.observation_accept` (gate),
   `research.observation_reject`, `research.observation_list`, `research.observation_supersede`
   (gate).
6. **`research_claim` / `research_claim_evidence`** — a typed assertion (finding, recommendation,
   interpretation, mapping, hypothesis) with `statement` (the claim text), kind,
   protocol_version_id, state
   `proposed|accepted|rejected|superseded`, `interpretation_state` (`machine_proposed |
   non_authoritative_summary | authoritative`, nullable) and acceptance approval; evidence links
   (`supports|refutes|context`). Claims are append-only once accepted; correction supersedes.
   Actions: `research.claim_propose`, `research.claim_link_evidence`, `research.claim_accept`
   (gate; enforces the interpretation ceiling), `research.claim_reject`, `research.claim_supersede`
   (gate), `research.claim_list`, `research.claim_trace`
   (claim → evidence → source → document → hash, both directions).
7. **`research_analysis_spec` / `research_analysis_run`** — spec (input ids: corpus/observations;
   method; estimand; parameters jsonb; hash) and run (spec_id, executor/tool calls, engine + version,
   seed, tolerances, result document id (`result_document_id`), manifest jsonb).
   Actions: `research.analysis_spec`, `research.analysis_run` (the statistics methods run
   in-process through `conveyor_scientific::stats`, recording engine `conveyor-scientific`;
   `formal_translate`, `formal_verify`, `lean4_check` and `lean4_prove` invoke
   `scientific_formal.translate|verify` / `lean4.check|prove` through the action engine; there is
   no sandbox engine and `scientific_stats.*` is not invoked through the broker),
   `research.analysis_get`.
8. **`research_output`** — compilation of an approved snapshot (protocol version + corpus version +
   accepted claims/observations + analysis runs) under a template into a hash-pinned `document` +
   `governed_asset(kind='publication')`, behind the publication gate.
   Actions: `research.output_prepare`, `research.output_compile`, `research.output_publish` (gate),
   `research.output_signoff`, `research.output_get`, `research.output_export`,
   `research.output_export_list`, `research.export_verify`.
9. **`research_profile` / `research_profile_version`** — the tenant solution profile: field
   vocabulary, question/eligibility/extraction/appraisal/outcome schemas (jsonb), allowed workflow
   transitions and gates, role mappings, report templates, enabled methods/packs, terminology
   bindings, interpretation ceiling, retention/rights policy; versioned, activated, pinned to
   projects.
   Actions: `research.profile_create`, `research.profile_version`, `research.profile_activate`,
   `research.profile_pin`, `research.profile_get`.
10. **Legal (design only, gated).** `research_normative_work` / `research_normative_edition` /
    `research_recommendation` / `research_regulatory_provision` / `research_regulatory_effect` /
    `research_mapping`. **No table, migration, action, event or projection is created until the
    regulatory ADR is accepted by the architecture owner and a seated legal-governance owner.**
    The ordinary, non-canonical primitives added by R14–R15 (migration 0253
    `research_terminology_mapping`; migration 0262 `research_guideline`, whose `canonicity` is
    pinned to `ordinary`) are not that canonical regulatory model and stay behind the human-only
    gates (§4.7). Until then legal research uses `research_source` + `research_evidence` +
    `research_claim(kind='interpretation', interpretation_state='machine_proposed')` and ordinary
    documents (the `DM-AT-18` positive control), with the ceiling enforced by `research.claim_accept`
    refusing anything above `machine_proposed` / `non_authoritative_summary` when no seated
    legal-governance owner exists.

### 4.4 Tools — reuse and add

**Reuse (no rebuild):** `discovery.*` (sources/search/paper/references/citations/snowball),
`research.web_capture`, `research.papers_search`, `research.media_search`,
`research.media_transcript`, `research.repo_read`, `research.repo_snapshot`,
`research.artifact_lookup` (`research.book_query` is the retired stub), `webscraper.*`,
`media_discovery.*`, `scientific_stats.*`
(meta_analysis, confidence_interval, trend; `research.analysis_run` calls the same
`conveyor_scientific::stats` library in-process), `scientific_formal.*` (translate, verify),
`lean4.*`, `knowledge.query` (strata retrieval), `documents.ingest` (the `strata_ingest`
handoff), `documents.*`, `memory.*`, `sources.*`, inference (generation), broker / toolkit /
tool_binding.

**Add (new tools, each a toolkit + tool actions through the broker where external; internal
composites where a typed absence is needed):**

| Tool | Purpose |
|---|---|
| `research.source_resolve` | DOI/PMID/arXiv/URL → bibliographic source record (dedupe against `research_source`), rights snapshot |
| `research.source_capture` | capture full text into a `document` with page/section locators — the URL path through `research.web_capture`, or an existing hash-pinned `document_id` (for example one produced elsewhere by `documents.ingest` / strata_ingest–docling extraction) — content hash |
| `research.search_strategy` | build and record a search strategy (databases, queries, dates, hit counts) for PRISMA identification |
| `research.extract_propose` | schema-constrained extraction proposals with evidence spans (LLM draft; never accepted without a human/approval) |
| `research.screen_score` | record a screening prioritisation proposal from a caller-supplied `score`, optional `rank` and `scorer` (the kernel computes no ranking; never auto-excludes by default) |
| `research.appraise_draft` | RoB/GRADE/AGREE/applicability/ETD/model-structure draft judgements (proposal only) |
| `research.citation_verify` | resolve a DOI/citation, check retraction/status; typed `verified|unresolved|retracted|unavailable` |
| `research.repo_capture` | snapshot a repository (or read one filesystem file) into a hash-pinned document with source evidence |
| `research.guideline_register` | register an ordinary (non-canonical) legal guideline in the guideline registry (human-gated) |
| `research.output_signoff` | record one declared role's sign-off over a compiled output (human-only sign-off gate) |
| `research.manifest_build` | assemble the reproducibility manifest from the spec/run rows, the pinned ledger context and the run's recorded `action_invocation` ids; reports a mismatch, never overwrites |
| `research.snapshot_verify` | verify a snapshot/output hash and member hashes (`409 snapshot_hash_mismatch` on drift) |
| `research.dedupe_cluster` | record caller-supplied candidate duplicate clusters (members, `score`, `matched_on`; the kernel computes no similarity) over a protocol version's sources; human resolves survivorship via `research.dedupe_resolve` |
| `research.regulation_lookup`, `research.recommendation_compare` | **design only** until the ADR gate opens |

### 4.5 Human authority and automation (conveyor mechanics)

- **Proposal → acceptance.** Every `research.*` transition that accepts machine output is an
  `approval` row (`approval_policy` default `human`, `required_decisions=1`; dual control where the
  profile sets it). `decided_by_kind` records human/agent. An automation policy may authorise
  `approver_kind='auto'` only for declared non-governance gates — never for exclusion, appraisal,
  interpretation or publication.
- **Screening.** Manual/assisted by default. Auto-exclusion is a tenant policy row with a locked
  validation set, error thresholds, monitoring/stopping rule, verification policy and reversible
  audit trail; default off.
- **Decision ladder.** Routing/prioritisation via rule/laya; generation (extraction, summaries,
  report drafts) via LLM as drafts; acceptance via approval. An LLM never selects, classifies or
  approves.
- **Canonical-hash profile (R20-R).** Every research hash uses the released
  `conveyor.research.canonical_hash` profile version 1 (RFC 8785 subset canonical JSON +
  SHA-256); the `hash_profile {id, version}` block is pinned in the evidence-snapshot, analysis
  and output manifests; `research.hash_profile_get` returns the profile and its six conformance
  fixtures and `research.hash_profile_verify` verifies a value against an expected hash.
- **Contradictions and Chain-of-Verification (R20-Q).** `research.contradictions` reports the
  accepted claims that support and refute the same evidence row; `research.verification_run`
  records a Chain-of-Verification pass (questions, answers, locators) over an evidence set
  pinned by `evidence_set_hash`.
- **Extraction and appraisal acceptance gates (R20-P).** `research.extraction_accept` opens
  the human-only `research.extraction.accept` gate on an extraction proposal and
  `research.appraisal_judge` opens `research.appraisal.judge` on an appraisal draft (decision
  `accepted | rejected`); the approved gate records an append-only outcome row and its
  approver must hold the seated `research.extraction_accept` / `research.appraisal_judge`
  position authority (`403 acceptance_authority_required`).
- **Withdrawn and superseded outputs (R20-D).** A published output stays immutable but can be
  retired honestly: `research.output_withdraw` moves it to `withdrawn` and
  `research.output_supersede` moves it to `superseded` while the successor links back through
  `supersedes_id` (human-only; who and why recorded). Compiled artifacts and manifests pin the
  producer flow counts and `canonical_counts_hash`, verified by `research.export_verify`.
- **Diagnostic gate (R20-C).** An analysis spec/run carries `use_mode` `exploratory |
  publication`. `research.analysis_decide` records the human diagnostic decision
  (`unreviewed | accepted | rejected`, append-only, a rejected decision terminal for its run);
  `research.output_compile` and publication refuse an exploratory, unreviewed or rejected run.
- **Blinding and segregation of duty.** Screening decisions carry reviewer and blinded round; a
  conflict is unblinded and adjudicated by a different seat; the executor of a gate's subject
  cannot approve it (existing dual-control rule). While screening is still blinded
  (`!completed`) `research.screen_queue` is own-assignments-only (seats the caller holds plus
  decisions the caller recorded) with no aggregate stage counts (`stages` empty, `blinded:
  true`), a seat filter the caller does not hold answers not-found, and `research.screen_stages`
  withholds its per-stage counts as zero (`blinded: true`) — R20-B.
- **Legal governance.** `legal_governance_owner` is a position (vacant by default) whose
  `position_authority` holds `research.interpretation_accept`. While vacant, `research.claim_accept`
  refuses `interpretation_state > machine_proposed` (`409 position_vacant` /
  `409 interpretation_ceiling`), mirroring AHTAPol's vacancy default. The regulatory ADR gate is an
  action refusal over the denylist tokens until both signatures exist.

### 4.6 Reproducibility manifest

Every `research_analysis_run` and `research_output` stores a canonical manifest (jsonb + hashed
document), assembled from the spec/run rows and the pinned ledger context (R18-A):

- **Analysis manifest:** spec hash, method, estimand, parameters hash and tolerance; input hashes;
  the protocol, corpus and project-pinned profile versions (`{version_id, version_no,
  content_hash}`); the sources behind evidence inputs (`evidence_id`, `source_id`, `content_hash`
  and the source's free-form `origin` — `research.source_resolve` stamps `via`, `identifier` and
  `retrieved_at` on it); the extraction-proposal and appraisal-draft rows (`method`, `model`,
  `prompt_version`); supersession links of claim/observation inputs; the project's accepted
  terminology mappings; rights snapshots and actor approvals; `executor` (`in_process` or
  `engine_invoke`), `engine` `{name, version, seed}` (statistics runs record `conveyor-scientific`;
  formal/Lean runs record the invoked action name), `tools` (for engine invocations), result hash,
  and an `environment` block (engine, app commit/image digest from `CONVEYOR_GIT_SHA` /
  `CONVEYOR_IMAGE_DIGEST` when set, OS/arch, BLAS, hardware class, validation suite, packages,
  convergence).
- **Output manifest:** the snapshot and its hash, the template `{name, profile_version_id,
  content_hash}`, the document hashes (`json`/`html`/`csv`), the artifact hash, and the same
  context blocks (`protocol`, `corpus`, `profile`, `sources`, `prompts`, `supersessions`,
  `terminology`, `rights`, `translation` `{languages, template_locale}`), with `executor:
  in_process`, engine `conveyor-actions`, `tolerances: null` and a compile-time `environment`.

Not recorded today: a source `edition`, `ETag`/`Last-Modified`, a parser identity, a schema
version, a template version, or a projection over `tool_call` / `inference_call`. The manifest is
built from the spec/run rows and the pinned ledger context; `research.manifest_build` re-derives
it the same way plus the run's recorded `action_invocation` ids. `research.snapshot_verify`
returns `409 snapshot_hash_mismatch` on drift; `manifest_build` reports `matches`/`verified` and
`mismatches` without overwriting.

### 4.7 Consumers

- **Business** — strategy/marketing/sales research uses the same primitives; `strategy_claim` (0200)
  is a consumer of accepted `research_claim` + evidence through the append-only
  `strategy_claim_research` link (0255; citing an unaccepted research claim is refused). R14-A
  adds the reverse read `strategy.claim_by_research` (strategy claims citing a research claim,
  with their approval state), the `market-research` capability pack and the enriched
  `business-research` profile (marketing/sales question and outcome fields, `experiment_outcome`
  extraction schema). R15-D adds the brand-fact citation link `strategy_brand_fact_research`
  (append-only; `strategy.brand_fact_cite_research` / `strategy.brand_fact_research` /
  `strategy.brand_fact_by_research`) modelled
  on `strategy_claim_research`.
- **Blog** — **not** part of the research capability (owner decision 2026-12-22): blogs, videos
  and other artefacts are *outputs* of research; the blog evidence ledger (0167) stays the blog's
  own ledger and no unification with the research ledger is done.
- **Activation.** Each consumer is activated per tenant by one idempotent command,
  `migrate --research-activation` (`--tenant <slug>`,
  `--research-consumer <business|ahtapol|cs|legal>`) (R12-B): it installs the consumer's
  organisation template (`business` → the software tenant's `strategy`/`marketing`/`sales`
  business research template; `cs` → the software tenant's `research_engineering` department;
  `ahtapol` and `legal` → the field-neutral `research` industry template) and the consumer's
  profile, creates
  the starter research project pinned to the active profile version, its anchored starter
  protocol version 1 and the project's RACI `A` naming the vacant `research_lead` seat; a
  second run creates nothing.
- **AHTAPol** — profile `ahtapol-hta` over the kernel: PICOTS, PRISMA, RoB, GRADE, AGREE,
  economic-model requirements, Polish report templates, terminology bindings, bilingual review,
  sign-off gates. R14-B adds the `cost_effectiveness`, `budget_impact` and `rate_meta`
  deterministic analysis engines to the `ahtapol-hta` profile. R15-C enables the
  `guideline-intelligence` pack and `guideline_extraction` schema, ties the PRISMA
  identification counts to the executed `research_search_run` rows, gates
  `research.output_publish` on the profile's `publication.signoff` roles (`research.output_signoff`,
  human-only; the legal-governance role stays behind the vacant seat) and records the bilingual
  review fields (`language`, `translation_status`) on evidence and claims. The `apps/scientific`
  evidence-review contract is **kept and enhanced** (owner
  decision 2026-12-22, never retired) and mapped onto the research primitives in
  `SCIENTIFIC-COMPAT.md`; R12 closed the remaining four `partial` families (`stages`,
  `research-objects`, `evidence-snapshots`, `deduplication-runs`) as `covered` (migration 0257,
  seven actions: `research.screen_stages`, `research.evidence_snapshot`,
  `research.evidence_snapshot_get`, `research.evidence_snapshot_list`, `research.dedupe_run`,
  `research.dedupe_runs`, `research.object_revise`), so every route family is now `covered` or
  `app-only by design`.
- **Legal** — legal research profile with the interpretation ceiling and the legal-governance seat;
  guideline registry and terminology broker re-homed as gated primitives/packs. R14-C adds the
  mapping reads `research.mapping_get` / `research.mapping_for_term` and the profile's closed
  jurisdiction and authority-type vocabularies; acceptance stays on the human-only claim gate
  and the seat stays vacant. R15-D registers the ordinary (non-canonical) guideline registry
  `research_guideline` (`research.guideline_register` / `research.guideline_get`, canonicity
  pinned to `ordinary`) and validates claim/mapping/guideline jurisdiction, authority type,
  mapping method and confidence range against the pinned profile's `terminology_bindings`.
- **CS** — literature and experiment tracking (analysis runs, formal verification via lean4, repos
  via `research.repo_*`). R15-B adds `research.repo_capture`, materialising matched `docs/`
  files at a pinned commit into `document` + `research_source` + `research_evidence`.

### 4.8 Non-goals and boundaries

- Not a new microservice; no separate research database or research system of record.
- No runtime dependency on archived repos; they are reference only.
- No graph database (Neo4j) and no search store as record; projections rebuild from rows.
- No n8n orchestration for research workflows: procedures + cards + runs are the orchestration.
- No canonical regulatory tables/APIs/events/projections before the ADR + legal-governance seat gate
  opens.
- No automatic exclusion, appraisal, interpretation or publication by default.
- No new building level in the Gemba Walk; research uses the existing rooms and org model.

## 5. Delivery plan

`PLAN.md` orders the work into slices R1–R20. R13 adds the capability-pack layer, the search
run loop, four wider analysis engines and the complete profile schemas; R14–R15 add the consumer,
AHTAPol, legal and kernel-correctness depth; R16 closes the confirmed audit gaps across all four
domains (profile vocabulary enforcement and rights, AHTAPol economic-model/PSA/sign-off/templates,
the business organisation home and citation surface, legal mapping metadata and guideline
authority validation, CS repo-capture defaults and output/snapshot verification, job grants,
process agents and surfaces); R17–R18 close the remaining manifest-completeness (§4.6), source
handling, CS organisation and exports-list audit gaps. Each slice is a commit group on
`lane/research-capability`; PRs are opened only for major work items (one PR per work item), per
the long-lift lane rule.
