# Prepared live-act payload pack — 2026-12-23 (ADM architecture buildout)

> **Session-31 update (2026-12-25):** session 30 executed part of this pack
> (`docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/`); the payloads here are
> retained as prepared live-pending inputs; authored fields added for PR-ARCH-01..14, delivery
> contract, SoI, H-01, plateau rows.

**Status: PREPARED, LIVE-PENDING. Nothing in this pack was executed.** No action was called, no
database row was written, no approval, owner, signature, publish or `content_hash` exists from this
pack, and no live ID is invented. Every payload carries `"status": "live-pending"`.

This pack prepares the live acts for the 20 open ADM gap rows and the prepared publishes of the
conveyor architecture buildout (2026-12-23). `ADM-C-GAP-06` was closed locally on 2026-12-23 by
the organisation-context conceptual description in `docs/design/architecture/data-architecture.md`
§3.11 (a documentation change, no live act) and is listed here for completeness; the live Phase C
artefact rows remain live-pending under `ADM-C-GAP-05`.

## Envelope and rules

Every JSON file is one prepared act in the `conveyor.live-act-prepared/v1` envelope:

| Field | Meaning |
|---|---|
| `schema` | `conveyor.live-act-prepared/v1` |
| `status` | always `live-pending` — the act has not been executed |
| `action` | the declared action name from `docs/design/data/actions.json`; `request` is shaped to that action's input |
| `subject_gap` | the ADM gap row (or `PROGRAMME-MODEL` for the prepared programme-model publish) |
| `request` | committed source values only, shaped to the declared action input |
| `proposed` | required live inputs that are **not** known from committed sources: descriptive `PLACEHOLDER — …` strings; never UUIDs, approvals or owners |
| `notes` | what the act does, its preconditions and refusals, and what is not claimed |
| `sources` | the committed files the request values came from |

No payload fabricates an approval or owner value: `approved_by`, `approval_id`, `approval_user_id`,
`owner_user_id`, `sro`, `decided_by` and `content_hash` never appear as set fields, and the only
`owner` values are committed `data-entities.json` external-store owners inside
`request.entries[*].value`. A distinct approver, accepting owner, Board decision and standing
`delegation_ref` are supplied by the authorised actor when the act runs. Read-backs (`architecture.reviews_list`,
`architecture.waivers_list`, `architecture.contracts_list`, `architecture.profile_get`, `models.get`,
`procedures.get`) are named in the notes and must be recorded after execution.

## Gap index (21 gap ids)

| Gap | State | Payload files |
|---|---|---|
| `ADM-D-GAP-04` | open — live-pending | [`ADM-D-GAP-04-technology-standards-create.json`](ADM-D-GAP-04-technology-standards-create.json), [`ADM-D-GAP-04-technology-standards-approve.json`](ADM-D-GAP-04-technology-standards-approve.json), [`ADM-D-GAP-04-technology-standards-board-decide.json`](ADM-D-GAP-04-technology-standards-board-decide.json), [`ADM-D-GAP-04-technology-portfolio-create.json`](ADM-D-GAP-04-technology-portfolio-create.json), [`ADM-D-GAP-04-technology-portfolio-approve.json`](ADM-D-GAP-04-technology-portfolio-approve.json), [`ADM-D-GAP-04-technology-portfolio-board-decide.json`](ADM-D-GAP-04-technology-portfolio-board-decide.json), [`ADM-D-GAP-04-application-technology-matrix-create.json`](ADM-D-GAP-04-application-technology-matrix-create.json), [`ADM-D-GAP-04-application-technology-matrix-approve.json`](ADM-D-GAP-04-application-technology-matrix-approve.json), [`ADM-D-GAP-04-application-technology-matrix-board-decide.json`](ADM-D-GAP-04-application-technology-matrix-board-decide.json), [`ADM-D-GAP-04-system-technology-matrix-create.json`](ADM-D-GAP-04-system-technology-matrix-create.json), [`ADM-D-GAP-04-system-technology-matrix-approve.json`](ADM-D-GAP-04-system-technology-matrix-approve.json), [`ADM-D-GAP-04-system-technology-matrix-board-decide.json`](ADM-D-GAP-04-system-technology-matrix-board-decide.json), [`ADM-D-GAP-04-platform-decomposition-create.json`](ADM-D-GAP-04-platform-decomposition-create.json), [`ADM-D-GAP-04-platform-decomposition-approve.json`](ADM-D-GAP-04-platform-decomposition-approve.json), [`ADM-D-GAP-04-platform-decomposition-board-decide.json`](ADM-D-GAP-04-platform-decomposition-board-decide.json), [`ADM-D-GAP-04-processing-create.json`](ADM-D-GAP-04-processing-create.json), [`ADM-D-GAP-04-processing-approve.json`](ADM-D-GAP-04-processing-approve.json), [`ADM-D-GAP-04-processing-board-decide.json`](ADM-D-GAP-04-processing-board-decide.json), [`ADM-D-GAP-04-environments-locations-create.json`](ADM-D-GAP-04-environments-locations-create.json), [`ADM-D-GAP-04-environments-locations-approve.json`](ADM-D-GAP-04-environments-locations-approve.json), [`ADM-D-GAP-04-environments-locations-board-decide.json`](ADM-D-GAP-04-environments-locations-board-decide.json), [`ADM-D-GAP-04-conveyor-technology-models-create.json`](ADM-D-GAP-04-conveyor-technology-models-create.json), [`ADM-D-GAP-04-conveyor-technology-models-validate.json`](ADM-D-GAP-04-conveyor-technology-models-validate.json), [`ADM-D-GAP-04-conveyor-technology-models-publish.json`](ADM-D-GAP-04-conveyor-technology-models-publish.json), [`ADM-D-GAP-04-conveyor-technology-board-decide-model.json`](ADM-D-GAP-04-conveyor-technology-board-decide-model.json) |
| `ADM-E-GAP-09` | open — live-pending | [`ADM-E-GAP-09-gap-analysis-create.json`](ADM-E-GAP-09-gap-analysis-create.json), [`ADM-E-GAP-09-gap-analysis-approve.json`](ADM-E-GAP-09-gap-analysis-approve.json), [`ADM-E-GAP-09-gap-analysis-board-decide.json`](ADM-E-GAP-09-gap-analysis-board-decide.json), [`ADM-E-GAP-09-candidate-solutions-create.json`](ADM-E-GAP-09-candidate-solutions-create.json), [`ADM-E-GAP-09-candidate-solutions-approve.json`](ADM-E-GAP-09-candidate-solutions-approve.json), [`ADM-E-GAP-09-candidate-solutions-board-decide.json`](ADM-E-GAP-09-candidate-solutions-board-decide.json), [`ADM-E-GAP-09-project-context-diagram-create.json`](ADM-E-GAP-09-project-context-diagram-create.json), [`ADM-E-GAP-09-project-context-diagram-approve.json`](ADM-E-GAP-09-project-context-diagram-approve.json), [`ADM-E-GAP-09-project-context-diagram-board-decide.json`](ADM-E-GAP-09-project-context-diagram-board-decide.json), [`ADM-E-GAP-09-benefits-diagram-create.json`](ADM-E-GAP-09-benefits-diagram-create.json), [`ADM-E-GAP-09-benefits-diagram-approve.json`](ADM-E-GAP-09-benefits-diagram-approve.json), [`ADM-E-GAP-09-benefits-diagram-board-decide.json`](ADM-E-GAP-09-benefits-diagram-board-decide.json) |
| `ADM-H-GAP-01` | open — live-pending | [`ADM-H-GAP-01-changes-request.json`](ADM-H-GAP-01-changes-request.json) |
| `ADM-H-GAP-02` | open — live-pending | [`ADM-H-GAP-02-board-open-design-board.json`](ADM-H-GAP-02-board-open-design-board.json), [`ADM-H-GAP-02-board-decide-convene-design-board.json`](ADM-H-GAP-02-board-decide-convene-design-board.json), [`ADM-H-GAP-02-request-for-architecture-request.json`](ADM-H-GAP-02-request-for-architecture-request.json), [`ADM-H-GAP-02-request-for-architecture-board-decide.json`](ADM-H-GAP-02-request-for-architecture-board-decide.json), [`ADM-H-GAP-02-request-for-architecture-approve.json`](ADM-H-GAP-02-request-for-architecture-approve.json) |
| `ADM-H-GAP-04` | open — live-pending | [`ADM-H-GAP-04-architecture-change-request-create.json`](ADM-H-GAP-04-architecture-change-request-create.json), [`ADM-H-GAP-04-architecture-change-request-approve.json`](ADM-H-GAP-04-architecture-change-request-approve.json), [`ADM-H-GAP-04-architecture-change-request-board-decide.json`](ADM-H-GAP-04-architecture-change-request-board-decide.json), [`ADM-H-GAP-04-architecture-requirement-create.json`](ADM-H-GAP-04-architecture-requirement-create.json), [`ADM-H-GAP-04-architecture-requirement-approve.json`](ADM-H-GAP-04-architecture-requirement-approve.json), [`ADM-H-GAP-04-architecture-requirement-board-decide.json`](ADM-H-GAP-04-architecture-requirement-board-decide.json) |
| `ADM-A-GAP-01` | open — live-pending | [`ADM-A-GAP-01-statement-of-architecture-work-request.json`](ADM-A-GAP-01-statement-of-architecture-work-request.json), [`ADM-A-GAP-01-statement-of-architecture-work-board-decide.json`](ADM-A-GAP-01-statement-of-architecture-work-board-decide.json), [`ADM-A-GAP-01-statement-of-architecture-work-approve.json`](ADM-A-GAP-01-statement-of-architecture-work-approve.json) |
| `ADM-A-GAP-06` | open — live-pending | [`ADM-A-GAP-06-stakeholder-map-create.json`](ADM-A-GAP-06-stakeholder-map-create.json), [`ADM-A-GAP-06-stakeholder-map-approve.json`](ADM-A-GAP-06-stakeholder-map-approve.json), [`ADM-A-GAP-06-stakeholder-map-board-decide.json`](ADM-A-GAP-06-stakeholder-map-board-decide.json), [`ADM-A-GAP-06-requirements-catalog-create.json`](ADM-A-GAP-06-requirements-catalog-create.json), [`ADM-A-GAP-06-requirements-catalog-approve.json`](ADM-A-GAP-06-requirements-catalog-approve.json), [`ADM-A-GAP-06-requirements-catalog-board-decide.json`](ADM-A-GAP-06-requirements-catalog-board-decide.json), [`ADM-A-GAP-06-driver-goal-objective-create.json`](ADM-A-GAP-06-driver-goal-objective-create.json), [`ADM-A-GAP-06-driver-goal-objective-approve.json`](ADM-A-GAP-06-driver-goal-objective-approve.json), [`ADM-A-GAP-06-driver-goal-objective-board-decide.json`](ADM-A-GAP-06-driver-goal-objective-board-decide.json), [`ADM-A-GAP-06-solution-concept-create.json`](ADM-A-GAP-06-solution-concept-create.json), [`ADM-A-GAP-06-solution-concept-approve.json`](ADM-A-GAP-06-solution-concept-approve.json), [`ADM-A-GAP-06-solution-concept-board-decide.json`](ADM-A-GAP-06-solution-concept-board-decide.json) |
| `ADM-F-GAP-03` | open — live-pending | [`ADM-F-GAP-03-plateau-rows-create.json`](ADM-F-GAP-03-plateau-rows-create.json), [`ADM-F-GAP-03-plateau-rows-approve.json`](ADM-F-GAP-03-plateau-rows-approve.json), [`ADM-F-GAP-03-plateau-rows-board-decide.json`](ADM-F-GAP-03-plateau-rows-board-decide.json) |
| `ADM-F-GAP-04` | open — live-pending | [`ADM-F-GAP-04-implementation-migration-plan-create.json`](ADM-F-GAP-04-implementation-migration-plan-create.json), [`ADM-F-GAP-04-implementation-migration-plan-approve.json`](ADM-F-GAP-04-implementation-migration-plan-approve.json), [`ADM-F-GAP-04-implementation-migration-plan-board-decide.json`](ADM-F-GAP-04-implementation-migration-plan-board-decide.json), [`ADM-F-GAP-04-delivery-contract-request.json`](ADM-F-GAP-04-delivery-contract-request.json), [`ADM-F-GAP-04-delivery-contract-board-decide.json`](ADM-F-GAP-04-delivery-contract-board-decide.json), [`ADM-F-GAP-04-delivery-contract-approve.json`](ADM-F-GAP-04-delivery-contract-approve.json), [`ADM-F-GAP-04-phases-advance.json`](ADM-F-GAP-04-phases-advance.json) |
| `ADM-G-GAP-05` | open — live-pending | [`ADM-G-GAP-05-board-open-design-board.json`](ADM-G-GAP-05-board-open-design-board.json), [`ADM-G-GAP-05-waiver-cycle-reviews-record.json`](ADM-G-GAP-05-waiver-cycle-reviews-record.json), [`ADM-G-GAP-05-waiver-cycle-reviews-waive.json`](ADM-G-GAP-05-waiver-cycle-reviews-waive.json), [`ADM-G-GAP-05-waiver-cycle-waivers-renew.json`](ADM-G-GAP-05-waiver-cycle-waivers-renew.json), [`ADM-G-GAP-05-waiver-cycle-waivers-close.json`](ADM-G-GAP-05-waiver-cycle-waivers-close.json), [`ADM-G-GAP-05-statement-of-intent-request.json`](ADM-G-GAP-05-statement-of-intent-request.json), [`ADM-G-GAP-05-statement-of-intent-board-decide.json`](ADM-G-GAP-05-statement-of-intent-board-decide.json), [`ADM-G-GAP-05-statement-of-intent-approve.json`](ADM-G-GAP-05-statement-of-intent-approve.json), [`ADM-G-GAP-05-phases-advance-g.json`](ADM-G-GAP-05-phases-advance-g.json), [`ADM-G-GAP-05-governance-procedures-publish-reference.json`](ADM-G-GAP-05-governance-procedures-publish-reference.json), [`ADM-G-GAP-05-procedures-create-pr-arch-01-14.json`](ADM-G-GAP-05-procedures-create-pr-arch-01-14.json), [`ADM-G-GAP-05-procedures-publish-pr-arch-01-14.json`](ADM-G-GAP-05-procedures-publish-pr-arch-01-14.json) |
| `ADM-G-GAP-06` | open — live-pending | [`ADM-G-GAP-06-compliance-review-create.json`](ADM-G-GAP-06-compliance-review-create.json), [`ADM-G-GAP-06-compliance-review-approve.json`](ADM-G-GAP-06-compliance-review-approve.json), [`ADM-G-GAP-06-compliance-review-board-decide.json`](ADM-G-GAP-06-compliance-review-board-decide.json), [`ADM-G-GAP-06-compliance-reviews-record.json`](ADM-G-GAP-06-compliance-reviews-record.json), [`ADM-G-GAP-06-board-decide-compliance-review.json`](ADM-G-GAP-06-board-decide-compliance-review.json), [`ADM-G-GAP-06-compliance-reviews-waive.json`](ADM-G-GAP-06-compliance-reviews-waive.json) |
| `ADM-G-GAP-07` | open — live-pending | [`ADM-G-GAP-07-reviews-record-template.json`](ADM-G-GAP-07-reviews-record-template.json), [`ADM-G-GAP-07-reviews-waive-template.json`](ADM-G-GAP-07-reviews-waive-template.json), [`ADM-G-GAP-07-contracts-supersede-template.json`](ADM-G-GAP-07-contracts-supersede-template.json) |
| `ADM-P-GAP-04` | open — live-pending (seeded type terminology_register exists locally, migration 0286, 2026-12-23) | [`ADM-P-GAP-04-terminology-register-create.json`](ADM-P-GAP-04-terminology-register-create.json), [`ADM-P-GAP-04-terminology-register-approve.json`](ADM-P-GAP-04-terminology-register-approve.json), [`ADM-P-GAP-04-terminology-register-board-decide.json`](ADM-P-GAP-04-terminology-register-board-decide.json) |
| `ADM-P-GAP-05` | open — live-pending (seeded type project_plan exists locally, migration 0286, 2026-12-23) | [`ADM-P-GAP-05-project-plan-create.json`](ADM-P-GAP-05-project-plan-create.json), [`ADM-P-GAP-05-project-plan-approve.json`](ADM-P-GAP-05-project-plan-approve.json), [`ADM-P-GAP-05-project-plan-board-decide.json`](ADM-P-GAP-05-project-plan-board-decide.json) |
| `ADM-P-GAP-06` | open — live-pending | [`ADM-P-GAP-06-board-decide-adm-profile.json`](ADM-P-GAP-06-board-decide-adm-profile.json), [`ADM-P-GAP-06-profile-tailor.json`](ADM-P-GAP-06-profile-tailor.json), [`ADM-P-GAP-06-profile-get-readback.json`](ADM-P-GAP-06-profile-get-readback.json) |
| `ADM-P-GAP-07` | open — live-pending | [`ADM-P-GAP-07-principle-derivation-create.json`](ADM-P-GAP-07-principle-derivation-create.json), [`ADM-P-GAP-07-principle-derivation-approve.json`](ADM-P-GAP-07-principle-derivation-approve.json), [`ADM-P-GAP-07-principle-derivation-board-decide.json`](ADM-P-GAP-07-principle-derivation-board-decide.json), [`ADM-P-GAP-07-principle-realization-create.json`](ADM-P-GAP-07-principle-realization-create.json), [`ADM-P-GAP-07-principle-realization-approve.json`](ADM-P-GAP-07-principle-realization-approve.json), [`ADM-P-GAP-07-principle-realization-board-decide.json`](ADM-P-GAP-07-principle-realization-board-decide.json) |
| `ADM-C-GAP-05` | open — live-pending | [`ADM-C-GAP-05-conceptual-data-create.json`](ADM-C-GAP-05-conceptual-data-create.json), [`ADM-C-GAP-05-conceptual-data-approve.json`](ADM-C-GAP-05-conceptual-data-approve.json), [`ADM-C-GAP-05-conceptual-data-board-decide.json`](ADM-C-GAP-05-conceptual-data-board-decide.json), [`ADM-C-GAP-05-logical-data-create.json`](ADM-C-GAP-05-logical-data-create.json), [`ADM-C-GAP-05-logical-data-approve.json`](ADM-C-GAP-05-logical-data-approve.json), [`ADM-C-GAP-05-logical-data-board-decide.json`](ADM-C-GAP-05-logical-data-board-decide.json), [`ADM-C-GAP-05-data-dissemination-create.json`](ADM-C-GAP-05-data-dissemination-create.json), [`ADM-C-GAP-05-data-dissemination-approve.json`](ADM-C-GAP-05-data-dissemination-approve.json), [`ADM-C-GAP-05-data-dissemination-board-decide.json`](ADM-C-GAP-05-data-dissemination-board-decide.json) |
| `ADM-C-GAP-06` | closed locally 2026-12-23 — documentation change, no live act; live artefact rows remain live-pending under ADM-C-GAP-05 | — (no live act; closed locally by `docs/design/architecture/data-architecture.md` §3.11; live artefact rows under `ADM-C-GAP-05`) |
| `ADM-C-GAP-07` | open — live-pending | [`ADM-C-GAP-07-data-entity-catalog-create.json`](ADM-C-GAP-07-data-entity-catalog-create.json), [`ADM-C-GAP-07-data-entity-catalog-approve.json`](ADM-C-GAP-07-data-entity-catalog-approve.json), [`ADM-C-GAP-07-data-entity-catalog-board-decide.json`](ADM-C-GAP-07-data-entity-catalog-board-decide.json) |
| `ADM-B-GAP-02` | open — live-pending (optional; not authored) | [`ADM-B-GAP-02-board-decide-optional-notation.json`](ADM-B-GAP-02-board-decide-optional-notation.json) |
| `ADM-B-GAP-04` | open — live-pending | [`ADM-B-GAP-04-conveyor-strategy-models-create.json`](ADM-B-GAP-04-conveyor-strategy-models-create.json), [`ADM-B-GAP-04-conveyor-strategy-models-validate.json`](ADM-B-GAP-04-conveyor-strategy-models-validate.json), [`ADM-B-GAP-04-conveyor-strategy-models-publish.json`](ADM-B-GAP-04-conveyor-strategy-models-publish.json), [`ADM-B-GAP-04-conveyor-strategy-board-decide-model.json`](ADM-B-GAP-04-conveyor-strategy-board-decide-model.json), [`ADM-B-GAP-04-business-capability-map-create.json`](ADM-B-GAP-04-business-capability-map-create.json), [`ADM-B-GAP-04-business-capability-map-approve.json`](ADM-B-GAP-04-business-capability-map-approve.json), [`ADM-B-GAP-04-business-capability-map-board-decide.json`](ADM-B-GAP-04-business-capability-map-board-decide.json), [`ADM-B-GAP-04-business-footprint-create.json`](ADM-B-GAP-04-business-footprint-create.json), [`ADM-B-GAP-04-business-footprint-approve.json`](ADM-B-GAP-04-business-footprint-approve.json), [`ADM-B-GAP-04-business-footprint-board-decide.json`](ADM-B-GAP-04-business-footprint-board-decide.json), [`ADM-B-GAP-04-functional-decomposition-create.json`](ADM-B-GAP-04-functional-decomposition-create.json), [`ADM-B-GAP-04-functional-decomposition-approve.json`](ADM-B-GAP-04-functional-decomposition-approve.json), [`ADM-B-GAP-04-functional-decomposition-board-decide.json`](ADM-B-GAP-04-functional-decomposition-board-decide.json), [`ADM-B-GAP-04-value-stream-stages-create.json`](ADM-B-GAP-04-value-stream-stages-create.json), [`ADM-B-GAP-04-value-stream-stages-approve.json`](ADM-B-GAP-04-value-stream-stages-approve.json), [`ADM-B-GAP-04-value-stream-stages-board-decide.json`](ADM-B-GAP-04-value-stream-stages-board-decide.json) |

## Prepared publishes

### Programme model (`PROGRAMME-MODEL`)

`docs/architecture/programme/models/programme_strategy.archimate.json` — the programme Motivation &
Strategy model core (156 elements / 230 relationships / 4 views, committed mirror), anchored to the
programme `conveyor buildout` (`01a1d039-0d24-7d16-ae52-4841e96ccfac`).

- [`PROGRAMME-MODEL-programme-models-create.json`](PROGRAMME-MODEL-programme-models-create.json)
- [`PROGRAMME-MODEL-programme-models-validate.json`](PROGRAMME-MODEL-programme-models-validate.json)
- [`PROGRAMME-MODEL-programme-models-publish.json`](PROGRAMME-MODEL-programme-models-publish.json)
- [`PROGRAMME-MODEL-programme-board-decide-model.json`](PROGRAMME-MODEL-programme-board-decide-model.json)

The full graph (elements, relationships, views) is synced by the committed tool
`scripts/model-artefacts.py --apply --project PROGRAMME` once `models.create` returns the model id;
live-pending, no content_hash or publish claimed.

### Business-layer model and views (`ADM-B-GAP-04`)

`docs/architecture/conveyor-strategy/models/business_hld.archimate.json` (164 elements / 318
relationships / 5 views) and the four bound Phase B artefact bindings are listed under
`ADM-B-GAP-04` in the gap index above (models.create, models.validate, models.publish, Board
decision on the model, and create/approve/board_decide for `business_capability_map`,
`business_footprint`, `functional_decomposition` and `value_stream_stages`).

### Technology model (`ADM-D-GAP-04`)

`docs/architecture/conveyor-technology/models/technology_hld.archimate.json` (37 elements / 17
relationships / 3 views) and the Phase D artefact set are listed under `ADM-D-GAP-04` in the gap
index above (models.create, models.validate, models.publish, Board decision on the model, and
create/approve/board_decide for `technology_standards`, `technology_portfolio`,
`application_technology_matrix`, `system_technology_matrix`, `platform_decomposition`, `processing`
and `environments_locations`).

### Procedures PR-ARCH-01…PR-ARCH-14 (`ADM-G-GAP-05`)

Procedure publication is prepared as two reference lists under `ADM-G-GAP-05`:

- [`ADM-G-GAP-05-procedures-create-pr-arch-01-14.json`](ADM-G-GAP-05-procedures-create-pr-arch-01-14.json) — the 14 `procedures.create` calls (keys `pr-arch-01`…`pr-arch-14`).
- [`ADM-G-GAP-05-procedures-publish-pr-arch-01-14.json`](ADM-G-GAP-05-procedures-publish-pr-arch-01-14.json) — the 14 `procedures.publish` releases through the governed authoring route and human review gate.

No procedure row, approval or published release is claimed; the drafts are in
`docs/plans/procedures/architecture-and-pm-procedures.md` §3 (draft, version 2).

### Board decisions

Every prepared artefact and contract carries its own `architecture.board_decide` payload next to
its `artifacts_create`/`contracts_request` payload (filenames ending `-board-decide.json`), and the
models carry `-board-decide-model.json`. The Board decision, the distinct approver, the accepting
waiver owner and the standing `delegation_ref` are owner/Board acts; every decision in this pack is
a `PLACEHOLDER — not decided` entry under `proposed`.

## Verification

```sh
bash scripts/ci/tests/arch_live_acts_prepared.sh LIVEACT.1
bash scripts/ci/tests/arch_live_acts_prepared.sh LIVEACT.2
```

Static checks only: every JSON parses, every `action` is declared in `docs/design/data/actions.json`,
every `status` is `live-pending`, no approval/owner field carries a value, and this README names all
21 gap ids and every payload file. Nothing in this pack was executed against a live tenant.
