# ASSET — Architecture design

- **Status:** draft
- **Version:** 1.0
- **Author / date:** conveyor programme session (solution-architect role) / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15 (the Board approves the contract; this record is delivery-level design)
- **Related project:** ASSET — the asset-authoring register · programme row · plan `docs/plans/asset-authoring-synthesis.md`
- **Rationale:** define the to-be architecture of the asset-authoring project: one standard for the architecture register and the tenant asset life cycle, the aggregates, tables and actions it reuses, the decisions, the acceptance and the artefact position.
- **Published document:** not yet published — the live document id is recorded at publication.
- **Contract:** pending — the programme row depends on T17 and is active at tranche 15 with measured status `proposed`; no delivery contract is claimed.
- **ADM phase / plateau:** G / PSA for the artefact; the register carries each project's PSA, HLD and SD sources.
- **Entries:** context and boundary; aggregates, tables and actions; decisions; acceptance; architecture artefacts; migration and rollout; links.
- **Derivation / realization / reuse / dependency:** derived from the register and its synthesis; realised by the register's per-project units and by T17's authoring capability; depends on T17.
- **Links:** `00-project-brief.md`; `01-inception-analysis.md`; `docs/plans/asset-authoring.md`; `docs/plans/asset-authoring-synthesis.md`.

## Context and boundary

ASSET owns the standard and the register, not the architecture subject matter of each project. It
turns every approved architecture row into a governed artefact under one per-unit standard, and it
applies the same discipline — draft, review, approve, publish — to tenant assets. The register is the
programme-wide matrix; the tenant asset life cycle is the tenant-facing counterpart; both forbid
publication without a human gate.

The project consumes the model, artefact, document, procedure and authoring primitives. It does not
own them: T9 owns the ADM and artefact capability, T13 the tool platform, T17 the tenant asset
authoring capability. The published pack is a separate lane; the register's `backed` column follows
the committed pack, never a prose claim about the live record.

Outside the boundary: each project's own design work and its diagram subject; a second model, render
or document store; a BPMN-to-image renderer; an ASSET-specific model source; the estate's websites.

## Aggregates, tables and actions

**Tables reused (existing).** `migrations/0009_s08_models.sql:model`, `model_element`,
`model_relationship`, `model_view`, `view_object`, `view_connection`, `model_validation_run`;
`migrations/0054_architecture.sql:artifact_type`, `adm_profile`, `architecture_artifact`,
`architecture_artifact_entry`, `architecture_artifact_link`, `architecture_compliance_review`,
`architecture_waiver`; `migrations/0013_documents.sql:document`, `repository`, `secret`;
`migrations/0015_s11_procedure.sql:procedure`, `procedure_step`, `run_step`;
`migrations/0064_authoring.sql:authoring_intake`, `authoring_asset`; `migrations/0002_domain.sql:approval`,
`approval_decision`.

**No new table is claimed by this design.** The exceptions the register records are rows in a named
JSON file, not a table. A unit that needs a migration owns it, expand-only, with `--check-lock`
handled at that unit.

**Invariants.**

I1 one approved architecture row is one model-backed artefact with entries and links, never prose
with empty metadata.
I2 the hash chain is one value: the validation content hash, the publish content hash and the render
graph hash agree, and `render.content_sha256` equals `meta.render_sha256`.
I3 a render is byte-backed and published through `documents.create` → `documents.request_publish` →
`documents.publish`; the design pack serves its bytes.
I4 an approved row is never edited; `architecture.artifacts_supersede` writes the next draft, and a
distinct approver signs it.
I5 a BPMN unit's procedure publishes only through `procedures.publish` after
`procedures.review_source`; no standing waiver exists for a process artefact.
I6 the register is generated; `--coverage --check` refuses a hand edit.
I7 a tenant asset moves draft → reviewed or rejected → published; `authoring.publish` accepts only a
reviewed asset, and the review is a human `approval_decision`.
I8 an authoring job cannot publish its own asset and a non-human decision cannot complete the gate.
I9 out-of-profile types are recorded in `docs/plans/asset-authoring-exceptions.json`, never silently
accepted.

**Actions reused (existing).** `models.create|get|list|update|validate|publish|render|delete|export_bpmn|export_xmi|import_xmi|compare|completeness|gaps|impact|traceability`;
`model_elements.*`, `model_relationships.*`, `model_views.*`; `architecture.profile_get`,
`architecture.artifacts_create|get|list|update|entries|link|links|approve|supersede|retire|delete`,
`architecture.types_create`, `architecture.repository_search`; `documents.create|compose|update|get|list|download|revision_list|revision_get|revision_restore|request_publish|publish`;
`procedures.create|list|get|update|validate|ingest_process|ingest_sop|ingest_batch|ingest_rdf|convert_source|review_source|publish|retire`;
`authoring.intake|intakes|draft|review|publish|assets`; `approvals.request|decide`.

**Actions proposed (plan).** None is named here. A unit that needs a new action fixes its exact name
and schema at the unit; this record does not invent one.

## Decisions

D1 **The register is generated, not maintained by hand.** Alternative: a hand-curated matrix.
Consequence: `scripts/model-artefacts.py --coverage --report` writes the table and
`--coverage --check` refuses a hand edit.

D2 **One per-unit standard serves every project.** Alternative: a bespoke acceptance per project.
Consequence: the offline check, the idempotent second apply, the hash chain, the entries/links, the
supersede and the process gate are the same six checks for every unit.

D3 **A render is a published document.** Alternative: a file on a host or a link in a comment.
Consequence: `documents.create` stores the bytes and `documents.publish` makes the render a public
output; the artefact row carries its metadata and entries beside it.

D4 **An approved row is superseded, never edited.** Alternative: in-place update. Consequence: the
next draft is written, re-rendered, re-linked and approved by a distinct approver.

D5 **BPMN has no image renderer.** Alternative: claim an image. Consequence: the process-flow
artefact carries a step table and `meta.renderer = "none"`; the procedure itself is reviewed and
published through the human gate.

D6 **Tenant asset publication is a human gate.** Alternative: a job or a chat proposal completes the
review. Consequence: `authoring.publish` requires a reviewed asset, and the review approval carries a
human decision for that exact row.

D7 **Out-of-profile types are named.** Alternative: silently ignore or re-model them. Consequence:
`docs/plans/asset-authoring-exceptions.json` records them and the non-diagram check refuses a new one
that is not recorded.

D8 **The pack is downstream.** Alternative: edit the `backed` column to match the live record.
Consequence: `--verify --project <KEY>` reads the live rows; the pack lane refreshes the committed
pack; neither is a substitute for the other.

## Acceptance

The acceptance is the programme row's gate and the register's standard.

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
`crates/actions/tests/asset_review.rs::a_non_human_decision_cannot_complete_an_asset_gate` — ASSET.6.

Unit mapping: ASSET.1 is the programme gate over the register's rows; ASSET.2–ASSET.5 are the
register's per-unit acceptance, so each open unit inherits them; ASSET.6 is the tenant asset gate T17
delivers and this row depends on.

## Architecture artefacts

**The register is the project's architecture record.** `docs/plans/asset-authoring.md` is its matrix;
`docs/plans/asset-authoring-synthesis.md` records the options, the measured findings and the
dependency map; `docs/plans/asset-authoring-exceptions.json` names the out-of-profile types. The
per-project sources under `docs/architecture/<project>/` are the artefacts the register's units
produce and verify (T17's and the blog programme's registers exist today).

**Standard applied.** Each unit proves the register standard: the offline check, the hash chain, the
byte-backed published render, entries and links, the supersede path, and — where a process exists —
the reviewed and published procedure. The live rows are read with `--verify --project <KEY>` and the
programme finish line with `--coverage --complete`.

**ASSET-specific artefacts planned (not created here).** This record creates no ASSET-only model
source. If the Board requires a project-specific PSA/HLD set for ASSET, the first unit reads
`architecture.profile_get` and authors it against the adopted profile; no new artefact type or model
kind is invented by this record.

## Migration and rollout

**No migration is proposed by this record.** The model, artefact, document, procedure and authoring
tables already exist. A unit that needs a migration owns it, expand-only, with `--check-lock` handled
at that unit.

Order (plan): read `architecture.profile_get` → author the unit's source under
`docs/architecture/<project>/` → pass `--check --project <KEY>` → apply, with the deployment's rollout
state read first → `--verify --project <KEY>` → publish the render → re-run `--coverage --complete`
and `--coverage --non-diagram --check` → record the evidence README. The pack refresh follows the
separate pack lane.

Rollback is the unit's own supersede or migration policy; there is no ASSET schema to roll back.

## Links

- Project brief: `00-project-brief.md`.
- Inception analysis: `01-inception-analysis.md`.
- Register: `docs/plans/asset-authoring.md`.
- Synthesis: `docs/plans/asset-authoring-synthesis.md`.
- Named exceptions: `docs/plans/asset-authoring-exceptions.json`.
- Instrument: `scripts/model-artefacts.py`.
