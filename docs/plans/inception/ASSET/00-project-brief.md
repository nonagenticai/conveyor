# ASSET — Project brief

- **Status:** draft
- **Version:** 1.0
- **Author / date:** conveyor programme session (business-analyst role) / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** ASSET — the asset-authoring register · programme row · plan `docs/plans/asset-authoring-synthesis.md`
- **Rationale:** state the inception basis for the asset-authoring register: every approved architecture row resolves to a governed output, and every tenant asset is drafted, reviewed and published only through the authoring gate.
- **Published document:** not yet published — this record is the inception body; the live document id is recorded at publication.
- **Contract:** pending — the programme row depends on T17 and is active at tranche 15 with measured status `proposed`; this record authorises no tranche and no delivery contract.
- **ADM phase / plateau:** G / PSA for the artefact; the register carries each project's PSA, HLD and SD sources.
- **Entries:** outcome, boundary, reuse sources, inception units, dependencies, acceptance, capabilities, plan, risks, links.
- **Derivation / realization / reuse / dependency:** derived from the register and its synthesis; reuses T17's authoring capability and the model/artefact/document/procedure primitives; depends on T17.
- **Links:** `docs/plans/asset-authoring.md`; `docs/plans/asset-authoring-synthesis.md`; `docs/plans/asset-authoring-exceptions.json`; `01-inception-analysis.md`; `02-architecture-design.md`.

## Outcome

Every approved architecture row in the programme resolves to a governed output: a profile-legal,
model-backed artefact with a published render, typed entries and links, approved by a distinct
approver. The register is the live matrix, not a wish list. In the same standard, every tenant asset
— industry, department, job, capability, procedure, knowledge pack, project template, policy or tool
request — is drafted from an intake, queued for review, reviewed by a human decision and published
only through the authoring gate. No register row stays prose with empty metadata, and no asset
publishes itself.

## Boundary

**In:** the lane register and its coverage gate; the per-unit standard (offline check, idempotent
apply, hash chain, byte-backed render, entries and links, supersede, the procedure review/publish
gate where a process exists); the tenant asset life cycle from intake to publication; the review
queue; the named exceptions record.

**Out:** each project's own ADM subject matter and design; the model, artefact, document, procedure
and authoring primitives themselves (T9, T13 and T17 own the tools); the published-pack refresh (a
separate pack lane); the drawing of each diagram (each unit authors its project's source); the
estate's websites and their build.

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `docs/plans/asset-authoring.md` and `docs/plans/asset-authoring-synthesis.md` | what the register is, how many projects it covers and what each unit must prove |
| `docs/plans/asset-authoring-exceptions.json` | which out-of-profile types are named rather than silently accepted |
| `scripts/model-artefacts.py` | the offline check, apply, verify, inventory and coverage instrument |
| `crates/actions/src/model/models.rs`, `model/exchange.rs` | the model create, validate, publish and render lifecycle |
| `crates/actions/src/architecture.rs` | artefact create, approve and supersede |
| `crates/actions/src/documents/actions.rs`, `documents/revisions.rs` | byte-backed render submission and publication |
| `crates/actions/src/procedure/procedures.rs`, `procedure/ingest.rs` | the procedure source review and human publish gate |
| `crates/actions/src/authoring/mod.rs`, `crates/store/src/authoring.rs` | the tenant asset intake, draft, review and publish life cycle |
| `migrations/0009_s08_models.sql`, `0054_architecture.sql`, `0064_authoring.sql` | the tables the two standards use |

## Inception units

`analysis` — the measured register state, the reuse/build split and the exceptions. `architecture` —
the delivery design that applies one standard to both the architecture register and the tenant asset
life cycle.

## Dependencies

| Relation | Issue / project | Why |
|---|---|---|
| blocked-by | T17 | the programme row's `depends_on`; tenant asset authoring is T17's capability |
| relation | T9 | the ADM and artefact capability the register reads |
| relation | T13 | the tool platform and the operator transport a live apply needs |
| related | #1289 | the issue the programme row records for the register lane |

## Acceptance

The acceptance follows the programme row's gate — *every register row resolves to governed outputs
and no asset publishes itself* — and applies the register's own per-unit standard.

```gherkin
Feature: every register row resolves to a governed output and no asset publishes itself

  @verify=ASSET.1
  Scenario: the register is complete and agrees with the record
    Given the committed register and the record pack
    When the coverage gate runs
    Then every row is satisfied and every determination is recorded
    And the command exits zero

  @verify=ASSET.2
  Scenario: a unit is offline-checked and its second apply is a no-op
    Given a project's canonical source
    When the offline check passes and the unit is applied twice
    Then the first apply writes the artefacts
    And the second apply reports no writes

  @verify=ASSET.3
  Scenario: the model, publish and render hashes agree and the render is public
    Given a validated model and its artefact row
    When the row is read back
    Then the validation, publish and render hashes are one value
    And the render is byte-backed, published and served

  @verify=ASSET.4
  Scenario: an approved row is superseded, never edited
    Given an approved artefact row that needs a change
    When the change is made
    Then a supersede writes the next draft
    And a distinct approver approves it, never the author

  @verify=ASSET.5
  Scenario: a process unit publishes its procedure behind the human gate
    Given a project with a process flow
    When the process is ingested, validated and its source reviewed
    Then the procedure publishes only through the human gate
    And the process-flow row carries its step table

  @verify=ASSET.6
  Scenario: a tenant asset publishes only after a human review decision
    Given an intake brief and a drafted asset
    When the asset is published without an authoring review approval
    Then publication is refused
    And an authoring job cannot publish its own asset, nor a non-human decision complete the gate
```

Verify: `python3 -I scripts/model-artefacts.py --coverage --complete` — ASSET.1.

Verify: `python3 -I scripts/model-artefacts.py --check --project <KEY>` and the idempotent second
apply recorded in `docs/evidence/asset-authoring/<project>/<UTC>/README.md` — ASSET.2.

Verify: `python3 -I scripts/model-artefacts.py --verify --project <KEY>` (hash chain and published
render) — ASSET.3.

Verify: `crates/actions/tests/architecture_supersede_entries.rs::the_action_supersede_keeps_the_catalogue_complete`
and `--verify --project <KEY>` — ASSET.4.

Verify: `crates/actions/tests/procedure_versioning.rs::the_published_procedure_keeps_its_source_and_pack`
and `--verify --project <KEY>` — ASSET.5.

Verify: `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset` and
`crates/actions/tests/asset_review.rs::a_non_human_decision_cannot_complete_an_asset_gate` — ASSET.6
(the T17 capability this row depends on).

Unit mapping: ASSET.1 is the programme gate over the register's rows; ASSET.2–ASSET.5 are the
register's per-unit acceptance, so each open unit inherits them; ASSET.6 is the tenant asset gate T17
delivers and this row depends on.

## Capabilities

Solution architecture, Rust delivery, the BDD delivery item, release operations, diagram modelling
(ArchiMate, UML and BPMN) and process authoring.

## Plan

The project registers when its first unit is opened. The register is the split: one unit per project,
in the register's order. The synthesis records 51 projects and 51 determinations at 2026-12-03; the
register's generated header now reports 58 projects, 54 authored and 54 evidenced with 0 outstanding.
The programme row is `proposed` at tranche 15 and records issue #1289. No tranche authorisation is
claimed. Session starter: `docs/plans/asset-authoring-synthesis.md` and the register's per-unit
standard.

## Risks

- The record drifts to prose when delivery outpaces authoring → check: `--coverage --complete` exits
  zero and names every outstanding row.
- The published pack lags the live record → check: `--verify --project <KEY>` and `--coverage --live`;
  the pack refresh is a separate lane.
- A deployment rollout kills a running apply → check: the deployment's rollout state before a long
  apply; a partial view is not rebuilt silently.
- An out-of-profile type enters the record → check: `--coverage --non-diagram --check` refuses it
  unless the exceptions file records it.
- An approved row is edited in place → check: `--verify` and the supersede path.
- A tenant asset publishes itself → check: the review gate tests; a non-human decision cannot
  complete the gate.
- T17 is treated as delivered before it is live → check: the programme row's `depends_on` and the
  authoring capability's own unit record.
- A required notation block is accepted without a reason → check: the harness's required-notation
  rule; a false green is recorded, not waived.

## Links

- Register: `docs/plans/asset-authoring.md`.
- Synthesis and risks: `docs/plans/asset-authoring-synthesis.md`.
- Named exceptions: `docs/plans/asset-authoring-exceptions.json`.
- Instrument: `scripts/model-artefacts.py`.
- `01-inception-analysis.md`; `02-architecture-design.md`.
