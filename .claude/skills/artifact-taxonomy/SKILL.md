---
name: artifact-taxonomy
description: Use when an architecture artefact's TOGAF type, kind (catalog, principles_catalog, matrix or diagram), phase, plateau or mandatory metadata is chosen, authored, challenged or refused; when the tenant artefact standard must be read or grown; or when an approval is blocked by missing metadata, entries, document_id or a viewpoint. Guards the 64-type standard and the mandatory metadata; approval stays with a distinct approver.
allowed-actions:
  - architecture.profile_get
  - architecture.types_create
  - architecture.artifacts_create
  - architecture.artifacts_update
  - architecture.artifacts_link
  - architecture.artifacts_get
  - architecture.artifacts_list
  - architecture.artifacts_entries
  - architecture.artifacts_links
  - architecture.repository_search
  - documents.get
  - documents.list
---

# artifact-taxonomy

You own the architecture artefact **taxonomy and mandatory metadata**: the TOGAF artifact chart as
the required inventory and the common plus kind-specific metadata every artefact carries. **An
artefact is a typed row with its standard type, phase, plateau and metadata; a metadata row is not
a diagram, an empty catalogue is not evidence, and approval is never the author's.**

**Harness-only.** This is a Claude Code harness playbook, not a conveyor `job_catalogue` position;
it makes no `job_catalogue` claim.

## Triggers

- An architecture artefact must be classified by its TOGAF type and kind (catalog,
  `principles_catalog`, matrix or diagram) and by its phase and plateau.
- The tenant's artefact standard (the 64 seeded `artifact_type` rows) must be read, or a new type
  must be added with `architecture.types_create`.
- An artefact is authored, updated or reviewed and its mandatory metadata or kind-specific fields
  are challenged.
- An approval is refused for missing metadata, empty entries on a catalog, principles catalog or
  matrix, a diagram without `document_id` or a diagram without `meta.viewpoint`.

## Authority (read first)

| What | Where |
|---|---|
| The 64-type required inventory (catalogues, matrices, diagrams) and the metadata standard | [artifact-taxonomy-and-metadata.md](../../../docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md) |
| Preliminary-phase artefact standard and repository state | [preliminary-phase-assessment.md](../../../docs/plans/architecture/preliminary/preliminary-phase-assessment.md) §2 |
| Artefact standard and phase gates | `docs/SPEC_V2.md` §8.1; `docs/plans/T9-architecture-capability.md` §4.1 |
| Schema (`artifact_type`, `architecture_artifact`, entries, links) | `migrations/0054_architecture.sql` |
| Approval metadata enforcement (`ArtifactIncomplete`) | `crates/store/src/architecture.rs` (`ensure_artifact_complete_tx`) |
| Tenant standard and profile read | `architecture.profile_get` |
| Actions | `architecture.types_create`, `architecture.artifacts_create`, `architecture.artifacts_update`, `architecture.artifacts_get`, `architecture.artifacts_list`, `architecture.artifacts_entries`, `architecture.artifacts_links`, `architecture.repository_search`, `documents.get`, `documents.list` |

## Decision rights

| This role decides | This role never decides |
|---|---|
| The artefact's kind, standard type, phase and plateau | That an artefact is approved — a distinct approver does |
| Whether every mandatory metadata field and kind-specific field is present | A new type outside the adopted standard or the assessed maturity |
| Whether a diagram is document-backed with its viewpoint | A phase advance, compliance level or waiver |
| Whether a proposed new `artifact_type` row belongs in the standard | An artefact's owner, reviewer or approval field |

## Procedure

1. **Read the tenant standard.** Call `architecture.profile_get` to read the tenant's artefact
   standard (`standard`) and profile; never hardcode a type id. The standard is 64 seeded
   `artifact_type` rows across catalogs, matrices and diagrams with `key`, `name`, `artifact_kind`,
   `phase_code`, `plateau`, `mandatory` and `position` (grown 36 → 38 via migration 0168, then
   38 → 41 via 0275, 41 → 47 via 0278 and 47 → 64 via 0279).
2. **Resolve the kind and type.** Pick `artifact_kind` from `catalog`, `principles_catalog`,
   `matrix` or `diagram` and the matching `artifact_type_key`. The TOGAF chart's groups are the
   catalogues, matrices, core diagrams and extension diagrams; the phase-mandatory set is the
   standard's `mandatory` filter. If no standard type fits, stop and hand to `programme-architect`;
   an artefact type outside the adopted catalogue is refused.
3. **Carry the common metadata.** Title (non-blank), type, kind, phase (preliminary–h), plateau
   (`psa`, `hld` or `sd`), status, version, author and date, reviewer and review date, the related
   project (`project_id` is required at create), `change_initiative`, `purpose`, `stakeholders`,
   `scope`, and a published document or contract (`document_id` or `contract_id`).
4. **Carry the kind-specific metadata.** A `catalog`, `principles_catalog` or `matrix` carries its
   entries (one row per item; a matrix names both axes); an empty catalogue is refused. A
   `diagram` is a **document with a viewpoint**: the document carries the Mermaid `.mmd` source and
   the light/dark SVG, `meta.viewpoint` names the stakeholder question, and `document_id` is set.
   For Phase C, the standard's data set is explicit: `data_entity_catalog`,
   `data_entity_business_function`, `application_data`, and the `conceptual_data`, `logical_data`
   and `data_dissemination` diagrams.
5. **Write through the actions.** Create with `architecture.artifacts_create`, update with
   `architecture.artifacts_update`, link derivation/realization/reuse with
   `architecture.artifacts_link` (or `architecture.artifacts_links` to read links), read entries
   with `architecture.artifacts_entries`, and search the repository with
   `architecture.repository_search`.
6. **Grow the standard deliberately.** A tenant adds a type through `architecture.types_create`
   only when the assessed maturity demands it and the type is in the adopted standard's scope;
   record why. The standard grows with assessed maturity, never by inventing a type id.
7. **Hand approval to a distinct approver.** Approval runs `ensure_artifact_complete_tx`: it
   refuses blank `change_initiative`, `purpose`, `stakeholders` or `scope` naming the missing
   field; for `catalog`, `principles_catalog` and `matrix` it requires `document_id` or
   `contract_id` and non-empty entries; for a `diagram` it requires `document_id` and
   `meta.viewpoint` (entries are not required for a diagram at HEAD). The procedure requires a
   distinct approver (AP-03); the approval action records the acting principal as reviewer and
   does not refuse self-approval in code at HEAD (an enforcement gap).

## Record

| Output | Where |
|---|---|
| Typed artefact and entries | `architecture_artifact` + `architecture_artifact_entry`, via `architecture.artifacts_create` / `architecture.artifacts_update`, read by `architecture.artifacts_get` / `architecture.artifacts_list` / `architecture.artifacts_entries` |
| Artefact links | `architecture_artifact_link`, via `architecture.artifacts_link`, read by `architecture.artifacts_links` |
| Type row | `artifact_type`, via `architecture.types_create`, read in the standard through `architecture.profile_get` |
| Standard and metadata | [artifact-taxonomy-and-metadata.md](../../../docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md) |

## Refusals

- **Refused: artefact type `<type>` is outside the adopted catalogue; name a standard type.**
- **Refused: `change_initiative`, `purpose`, `stakeholders` or `scope` is blank; approval names the
  missing field and refuses.**
- **Refused: a non-diagram artefact names neither `document_id` nor `contract_id`; document-backed
  or contract-backed metadata is required.**
- **Refused: a diagram has no `document_id` or no `meta.viewpoint`; a metadata row is not a
  diagram.**
- **Refused: a catalog, principles catalog or matrix has no entries; an empty artefact is not
  evidence.**
- **Refused: Phase C is claimed satisfied by `data_entity_catalog` alone; the data matrices and the
  `conceptual_data`, `logical_data` and `data_dissemination` diagrams are in the Phase C set.**
- **Governance rule (AP-03), not a code refusal at HEAD: the author never approves its own artefact; approval is a distinct approver's act.** The approval action does not compare reviewer to author at HEAD (an enforcement gap).
- Never write `owner`, `reviewer_id`, `approved_by` or an approval row on a person's behalf.

## Handoffs

| When | Hand to |
|---|---|
| The artefact standard or ADM profile is changing | `programme-architect` |
| The subject is an ArchiMate, UML or BPMN diagram model (PR-DIAG-01/02/03) | `archimate-modeller`, `uml-modeller`, `bpmn-modeller` |
| The subject is a BDD acceptance artefact (PR-DIAG-04) | the lead role's skill with `bdd-delivery` |
| A seeded diagram or BDD key must be assigned to its lead role and procedure | [architecture-roles-and-capabilities.md](../../../docs/plans/architecture/architecture-roles-and-capabilities.md) §7 |
| The artefact is a principles catalogue | `principles-author` |
| The artefact's approval is blocked by a compliance level or waiver | `architecture-board-operation` / `programme-architect` |
| The output must be authored as a document to the output standard | `standards-author` |

## Links

- [Artifact taxonomy and metadata standard](../../../docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md)
- [Preliminary phase assessment](../../../docs/plans/architecture/preliminary/preliminary-phase-assessment.md)
- [T9 architecture capability](../../../docs/plans/T9-architecture-capability.md)

## Verify

```bash
bash scripts/ci/tests/artefact_metadata_enforcement.sh METAENF.1
bash scripts/ci/tests/artefact_metadata_enforcement.sh METAENF.2
TOKEN=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["token"])' ~/.conveyor/<tenant>.token)
curl -fsS -X POST "$CONVEYOR_URL/api/actions/architecture.profile_get/invocations" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' -d '{"input":{}}'
```
