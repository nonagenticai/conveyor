---
document: merqi/M8/strategy-capability
version: 2
status: active
project: M8
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M8 — Strategy and brand capability

## Outcome

A tenant can author, approve and use an evidence-backed **strategy + brand set** inside conveyor:
**positioning, ICP, personas, evidence-backed claims, messaging** and **brand identity** —
**name, voice, visuals, narrative** and the **Perceived Value Index candidate identity** — as
governed conveyor documents and actions. Every claim cites an approved source and is refused
without one; a person approves every claim and the brand identity; an unapproved claim cannot be
used or published. The same capability serves the first subject **conveyor (tenant A)** and then
**commonpractice (tenant C)**.

M8 closes the G8 strategy gate in
[owner-vision-coverage.md](../M0/owner-vision-coverage.md) and is the first wave of the roadmap
in [V2-ROADMAP.md](../V2-ROADMAP.md).

## Boundary

**In:** the `strategy.*` action module (positioning, ICP, personas, claims, messaging and brand
identity elements as governed documents/actions), its tables and RLS migration, evidence
citation and the approval rule, the brand-facts input from `analyse.brand` (#2435) or caller-
recorded facts with provenance, the capability/autonomy mapping for every strategy action, the
acceptance tests and the live authoring of conveyor's strategy + brand set in tenant A.

**Out:** sales — the M3 pipeline, conversational SDR, proposals, pricing and contracts (ruling
26); the first pull campaign — page, article, asset, lead capture, diagnostics (Wave D, ruling
35); the book product, which has its own platform and separate GTM (ruling 29).

## The strategy + brand set

| Element | What it carries |
|---|---|
| Positioning | the subject's place in its market and the value it claims |
| ICP | the ideal customer profile the motion targets |
| Personas | the human roles inside the ICP and what each needs |
| Evidence-backed claims | the claims the subject makes, each citing an approved source |
| Messaging | the message hierarchy per persona and placement, derived from the approved claims |
| Brand identity | **name**, **voice**, **visuals**, **narrative** and the **Perceived Value Index candidate identity** |

Each element is a governed conveyor document with a version, written through the existing
`documents.*` path: `documents.create` / `documents.compose` / `documents.request_publish` /
`documents.publish` / `documents.get` / `documents.list`. A strategy set is one set document
plus its claims and brand identity for one subject tenant; the strategy documents are created
with no output-standard category (`category` null) and M8 adds no category to
`seed/output-standard.json`. (The strategic-architecture categories `business-model-canvas`,
`target-operating-model` and `go-to-market` were added later, on 2026-12-22; M8's strategy
documents still carry no category.)

## Design

### Actions and documents

- A new `strategy` action module (`crates/actions/src/strategy.rs`, `#[crate::action(...)]`
  descriptors registered in `crates/actions/src/lib.rs`) governs authoring and reading the
  strategy + brand set: `strategy.set_create`, `strategy.set_get`, `strategy.claim_add`,
  `strategy.claim_use` and `strategy.brand_identity_set` (set composition, claim evidence,
  approval and the reads that consumers use). Every element is stored as a governed conveyor
  document with a version; the strategy tables (`strategy_set`, `strategy_claim`,
  `strategy_brand_fact`, `strategy_brand_identity`) carry the element/claim links and the source
  references.
- Migration `0200` (next free ledger id) creates the strategy tables: `tenant_id` defaults to
  `app_current_tenant()`, foreign key to `tenant(id)`, indexes led by `tenant_id`,
  `ENABLE` + `FORCE ROW LEVEL SECURITY`, and the `tenant_isolation` policy. Append-only tables
  carry the guarded `REVOKE UPDATE, DELETE` block in `scripts/grants-runtime.sql`.
- Document categories: M8 adds no category to `seed/output-standard.json`; the strategy documents
  are created with no category and are governed through document revisions and the publish
  approval gate rather than a programme template. (The strategic categories were added later, on
  2026-12-22; M8's documents remain uncategorised.)

### Evidence citation

- Every claim must cite an approved source (an existing governed document or evidence record in
  the tenant). Saving a claim without a source is refused with **422** naming the missing source.
- A claim that cites a source resolves that source; the source must itself be approved before
  the claim can be approved.

### Person approval

- **A person approves every claim and the identity**, and an agent cannot self-approve either.
- Approval reuses the existing approval model: `approvals.request` and `approvals.decide` with
  `approved_for_target_tx` version freshness and the `meta.gate` target binding. The approver
  must be a human principal (`ctx.actor_kind == "user"`) and the requester must differ from the
  approver; an agent principal is refused as approver.
- The approval records the **approver**, the **version** and the **timestamp**.
- **An unapproved claim cannot be used or published**: the publish path
  (`documents.request_publish` / `documents.publish`) and any consuming strategy action refuse a
  claim or identity without a current person approval for its version.

### Brand identity and brand facts

- The brand identity (name, voice, visuals, narrative, Perceived Value Index candidate identity)
  is grounded in `BrandFacts` supplied by **`analyse.brand` (#2435)** — palette, typography and
  voice vocabulary — or brand facts recorded by the caller.
- The brand facts and their provenance (the analysed document, the action/source and the
  recorded facts) are stored alongside the identity so the identity can be traced to its input.
- The composed identity is person-approved by the same approval rule before use.

### Capability and autonomy

- Every strategy action resolves to a capability in the autonomy model — it is never
  **ungoverned**. Starter capability patterns for the `strategy.*` actions are provisioned in the
  starter capability set (`crates/store/src/provisioning.rs`), so
  `store::capability::resolve_action_tx` resolves each registered strategy action, and the
  effective mode (off / assist / approval / automatic) governs invocation as for every other
  capability.
- Strategy writes use the existing effect and scope classes; the approval and publish paths stay
  governed by the autonomy ceiling and halt.

### Tenant isolation and subjects

- All strategy data is isolated by row-level security: tenant A cannot read tenant C's strategy
  documents or rows (the read is refused), and one tenant's strategy set is invisible to another.
- The **first subject is conveyor (tenant A)**, authored and approved in tenant `nonagentic`.
- The **second subject is commonpractice (tenant C)**, authored through the **same actions** —
  no fork, no separate procedure.
- `analyse.brand` (#2435) and `research.*`/`analyse.*` supply the brand facts and evidence.

### Delivery mechanics

- One lane: issue #2779 (rulings 34–35). Migrations, actions, registry, tests, claims bindings,
  `served-spec.lock.json` and the walk census re-freeze in the same commits, as for every
  conveyor unit.

## Measures (acceptance scenarios)

| Scenario | What it proves | Verify |
|---|---|---|
| `@verify=M8-SET` | A strategy set carries positioning, ICP, personas, claims, messaging and brand identity (name, voice, visuals, narrative, PVI candidate identity) as governed versioned documents; every strategy action resolves to a capability and none is ungoverned | `crates/actions/tests/strategy_capability.rs::strategy_set_carries_elements` |
| `@verify=M8-CLAIM-EVIDENCE` | A claim without a cited source is refused with a 422 naming the missing source; a claim citing an approved source resolves it | `crates/actions/tests/strategy_capability.rs::claim_requires_cited_source` |
| `@verify=M8-CLAIM-APPROVAL` | An unapproved claim and an unapproved brand identity are refused when published or consumed; a person's approval records approver, version and timestamp; an agent cannot self-approve | `crates/actions/tests/strategy_capability.rs::claim_person_approval_gates_use` |
| `@verify=M8-BRAND-IDENTITY` | The brand identity is grounded in `analyse.brand` facts or caller-recorded facts, carries name, voice, visuals, narrative and the PVI candidate identity, and records the facts and provenance | `crates/actions/tests/strategy_capability.rs::brand_identity_grounded_and_approved` |
| `@verify=M8-TENANT` | Tenant A (conveyor) and tenant C (commonpractice) are isolated by RLS and the same actions author both sets | `crates/actions/tests/strategy_capability.rs::strategy_tenant_isolation` |

## Dependencies and references

| Relation | Reference | Why |
|---|---|---|
| acceptance-blocked-by | #2377 / PR #2460 | the capability/domain, provisioning, approval and authority substrate the strategy actions build on |
| related | #2435 | `analyse.brand` — brand extraction and ICP from a URL: M8's brand-identity input |
| related | #2779 | this combined lane: studio roadmap + M8 plan/row + strategy capability |
| plan | [V2-ROADMAP.md](../V2-ROADMAP.md) | the studio roadmap and the split definition of usable for strategy and marketing |
| index | [00-INDEX.md](../00-INDEX.md) | the merqi programme pack index |


## Local implementation — WP-IGC: ICP/profiling and GTM strategy artefacts

Status: built source — **merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25**; **live-pending**. No live ICP profile, persona,
segment, evidence read or strategy artefact is written or claimed. The M8 strategy capability
above remains as shipped (#2779 / PR #2849); this work package adds the evidence-backed ICP and
strategic-artefact surfaces locally and records the G8 read gap honestly.

- **Migration** `migrations/0259_icp_gtm_campaign_management.sql`: expand-only, six new
  tenant-scoped tables (`icp_profile`, `icp_persona`, `icp_segment`, `icp_claim_link`,
  `strategy_artefact`, `strategy_artefact_claim`), additive `strategy_claim_tenant_id_key
  UNIQUE (tenant_id, id)`, ENABLE + FORCE RLS with one `tenant_isolation` policy on each,
  tenant-composite FKs, evidence source columns (`source_document_id NOT NULL` -> `document`),
  monotonic `version` columns on profile/persona/segment/artefact, and a `CHECK` over the seven
  strategic output-standard categories seeded 2026-12-22 (`business-model-canvas`,
  `target-operating-model`, `go-to-market`, `three-horizon-planning`, `enterprise-continuum`,
  `swot-balanced-scorecard`, `strategic-workshop-sequence`).
- **Store** `crates/store/src/icp.rs` (profile/persona/segment/claim-link CRUD, typed
  `IcpStoreError`, latest `analyse.icp` evidence query) and
  `crates/store/src/strategy_artefact.rs` (`STRATEGIC_ARTEFACT_CATEGORIES`, artefact CRUD, claim
  links, typed `StrategyArtefactStoreError`). `pub mod icp;` and `pub mod strategy_artefact;`
  are registered in `crates/store/src/lib.rs`, and the 0259 migration ledger entry is in
  `crates/store/src/migrate.rs`.
- **Actions** (`crates/actions/src/strategy.rs`, all `kind = "internal"`,
  `tenancy = "tenant"`):
  - `strategy.icp_set`, `strategy.icp_get`, `strategy.icp_list` — evidence-backed, versioned ICP
    profiles linked to a strategy set and to approved strategy claims of the same set.
  - `strategy.persona_set`, `strategy.segment_set` — evidence-backed, versioned persona and
    segment definitions under an ICP profile.
  - `strategy.artefact_set`, `strategy.artefact_get`, `strategy.artefact_list` — one governed,
    versioned record per (strategy set, one of the seven categories); the authored content stays
    in the existing governed document store (`category` = the strategic category, `meta` carries
    the artefact id, structure and cited claims) and is read/updated through
    `documents.get` / `documents.update` revisions; the publish gate refuses while a cited claim
    is unapproved.
  - `strategy.icp_match` — deterministic profiling read over the tenant's existing `analyse.icp`
    evidence documents (`meta.kind = 'icp'`, body or stored JSON bytes verified against the
    recorded content hash); an absent evidence document is an explicit `measured: false` /
    `evidence_state: "unmeasured"` result with a reason, and the closed input has no field for a
    caller-supplied metric, score or summary.
- **Claim and evidence rules**: every profile, persona, segment and artefact carries a cited
  source document validated as active and published in the tenant (422 `source_missing` /
  `source_unapproved`); a cited claim is validated with the canonical `strategy.claim_use`
  approval holds (409 `claim_unapproved` naming the claim; 422 `claim_missing` for an absent or
  foreign-set claim).
- **Tests** `crates/actions/tests/icp_gtm.rs` (ICPGTM.1–ICPGTM.3; source-complete, runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25).
- **Harness** `scripts/ci/tests/merqi_icp_gtm.sh` (ICPGTM.1–ICPGTM.3 + fail-closed negative
  fixtures; offline, no network/clock/database).
- **G8 status**: `docs/plans/merqi/M0/owner-vision-coverage.md` records the local read gap as
  closed in source (locally built, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25); deployed rendering and live reads remain
  live-pending.

### BDD delivery item (WP-IGC)

As a strategy owner, I want evidence-backed ICP profiles, personas and segments plus governed
strategy-artefact records and a deterministic ICP profiling read over existing `analyse.icp`
evidence, so that strategy is authored and read as governed, versioned, tenant-isolated records
grounded in approved claims without invented metrics.

```gherkin
Feature: ICP/profiling and GTM strategy artefacts are evidence-backed, governed and tenant-isolated

  @verify=ICPGTM.1
  Scenario: ICP profiles, personas and segments are evidence-backed, versioned and claim-gated
    Given a strategy set, a published source document and a strategy claim
    When strategy.icp_set, strategy.persona_set and strategy.segment_set are invoked
    Then a missing or unapproved source is refused 422 and an unapproved claim is refused 409 claim_unapproved
    And duplicate names refuse 409 and updates bump the version
    And reads are tenant-scoped with FORCE RLS and tenant-composite FKs

  @verify=ICPGTM.2
  Scenario: strategy artefacts are governed documents for the seven strategic categories
    Given a strategy set and approved and unapproved claims
    When strategy.artefact_set/get/list are invoked
    Then an unknown category is refused 422 and an unapproved claim is refused 409 before any write
    And each of the seven categories stores one governed, versioned document linked by documents.get
    And an update reuses the artefact and governed document with a bumped version

  @verify=ICPGTM.3
  Scenario: the ICP profiling read uses analyse.icp evidence and stays explicit when unmeasured
    Given an ICP profile and no analyse.icp evidence document
    When strategy.icp_match is invoked
    Then the result is measured false and evidence_state unmeasured with a reason
    And a caller-supplied metric field is refused 422 unknown_field
    And with an analyse.icp evidence document the read matches segments and fit signals deterministically
```

#### INVEST Definition of Ready

| Criterion | Evidence |
|---|---|
| Independent | Lands as migration 0259, `crates/store/src/icp.rs`, `crates/store/src/strategy_artefact.rs`, the `strategy.rs` action additions, `crates/actions/tests/icp_gtm.rs` and the harness; the store modules are registered in `crates/store/src/lib.rs`, the 0259 migration ledger entry is in `crates/store/src/migrate.rs`, and the strategy actions are registered in `docs/design/data/actions.json`. |
| Negotiable | The outcomes are fixed by ICPGTM.1–ICPGTM.3; the action names (`strategy.icp_*`, `strategy.persona_set`, `strategy.segment_set`, `strategy.icp_match`, `strategy.artefact_*`) and table shape are settled in this design and may be revisited at review. |
| Valuable | Closes the G8 strategy read gap in source and gives M8 real, evidence-backed, versioned ICP/persona/segment and strategic-artefact records without a second document store or invented metrics. |
| Estimable | One migration (six tables + one additive key), two store modules, nine actions in `strategy.rs`, one test module and one offline harness; bounded by the existing strategy claim and document primitives. |
| Small | One work package on the lane; no existing strategy action changes and `seed/output-standard.json` is read, never edited. |
| Testable | `scripts/ci/tests/merqi_icp_gtm.sh` checks migration, actions, store, tests and docs offline with negative fixtures; `crates/actions/tests/icp_gtm.rs` binds ICPGTM.1–ICPGTM.3 (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25). |

#### Definition of Done (per scenario)

| Scenario | Command | Result |
|---|---|---|
| ICPGTM.1 | `bash scripts/ci/tests/merqi_icp_gtm.sh ICPGTM.1` | pass locally; `crates/actions/tests/icp_gtm.rs` verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 |
| ICPGTM.2 | `bash scripts/ci/tests/merqi_icp_gtm.sh ICPGTM.2` | pass locally; `crates/actions/tests/icp_gtm.rs` verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 |
| ICPGTM.3 | `bash scripts/ci/tests/merqi_icp_gtm.sh ICPGTM.3` | pass locally; negative fixtures refused; live clauses live-pending |

## Live clauses — WP-IGC (local source only)

| Clause | State |
|---|---|
| A live tenant stores an ICP profile, personas and segments with approved claim links on a deployed build | live-pending |
| A live strategy artefact is published through the existing document publish gate and refused while a cited claim is unapproved | live-pending |
| A live `strategy.icp_match` reads a real `analyse.icp` evidence document on a deployed build | live-pending |
