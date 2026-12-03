# P0 — the four diagram rows, live

Unit: conveyor#1321 · branch `issue/1321-asset-authoring-p0`
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact (version) | Document | Model / view | Graph hash | Render sha256 | Entries |
|---|---|---|---|---|---|---|
| `solution_concept` | `01a239f8-b789-7e3d-a2c5-b5f5d89b3b89` (v4) | `01a239f8-9e95-72d9-8051-af74cc8be2f5` | `01a239f2-ce3e-70e3-bacb-fa300ffff3c7` / `01a239f5-8df9-7f0d-a1fd-aa5762d6a2a9` | `bd9e59c93af4…` | `312b270356fd…` | 18 |
| `business_capability_map` | `01a239fd-12a1-77a3-be25-0ebfa7014434` (v4) | `01a239fc-f889-726a-b022-13000cbe631f` | `01a239f8-ea29-7411-a2e8-0a3e52344d0f` / `01a239fa-cd85-7cb3-8208-a31835221ca5` | `026ef3946a6f…` | `d41d1938dd88…` | 16 |
| `benefits_diagram` | `01a23a02-b628-772d-86d2-87d84037669a` (v2) | `01a23a02-9a90-73eb-986e-da369234d2b4` | `01a239fd-45e1-7b12-8725-e910a762248e` / `01a239ff-b469-784b-adb3-2f829ed02aa0` | `4d520ec5bb3f…` | `3a834d5c031e…` | 9 |
| `project_context_diagram` | `01a23a03-0ed9-7eb1-9742-1bc4f1c725b9` (v2) | `01a23a02-f3a1-77d8-80b8-2c758ef2b9ec` | `01a239fd-45e1-7b12-8725-e910a762248e` / `01a23a00-e607-72e5-bb44-eb48f1287e98` | `4d520ec5bb3f…` | `05ac9469f131…` | 9 |

Each supersede names the approved prose row it replaced (If-Match 3, 3, 2, 2 in
`20261203T032854Z/`); the prior rows read `superseded`, never edited. The benefits and
project-context views share one model (`p0-archimate-e-hld-v1`), so their graph hash is the same
and their renders differ by view.

## The acts, in order

- `20261203T032854Z` — the apply: 229 writes / 50 reads, journal `journal.jsonl` (229 acts):
  `models.create` → elements and relationships → views, objects and connections →
  `models.validate` → `models.publish` → `models.render` → `documents.create` (the byte-backed
  attachment) → `architecture.artifacts_supersede` → `architecture.artifacts_update` →
  `architecture.artifacts_link` → `architecture.artifacts_approve`.
- `20261203T034809Z` — the verification's render probes (one per model).
- `20261203T034908Z` — the second apply: `writes=0 reads=22` (idempotence).
- `verify-final.txt` — `OK solution_concept`, `OK business_capability_map`, `OK benefits_diagram`,
  `OK project_context_diagram`, `verify P0: ok`.

The approvals were decided under the tenant's published standing delegation by the
`conveyor-approver` seat (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`); the building session did not
sign its own rows. The four links are `business_capability_map → solution_concept`,
`benefits_diagram → business_capability_map`, `project_context_diagram → solution_concept`
(derivation), and the derivation/realization edge each row carries for verification.

## The notation determination

`docs/architecture/p0/manifest.json` records both languages, each with its sources:

- **UML — not required.** P0's design names documents, decisions and a governance structure, not a
  software structure or an actor-goal use case. Sources examined: P0 § 3 (the definition set) and
  § 5 (the inception standard).
- **BPMN — not required on P0.** The one multi-step process the design names — the end-of-tranche
  review with its continue, pause or stop decision (P0 § 7) — is already modelled as SPEC-V2's
  `process_flow` artefact `01a237aa-c726-7601-b4dd-f9aeb1faad0e` (delivery unit #1312). The
  manifest cites that artefact; the process is not duplicated on P0.

The register now reads row 15 with `uml: not required; bpmn: not required` — a recorded decision
with the sources examined, not a blank.

## Discrepancies found and named (not repaired outside this unit)

1. **The pack lags the live record.** Register row 15 reports `backed 0/4` because the pack is a
   published snapshot (2026-12-02T16:52Z); the live verify reads all four rows model-backed. The
   pack refresh is the separate pack lane, not this unit.
2. **P0 carries 25 other typed rows** — catalogs, analyses and matrices (`requirements_catalog`,
   `data_entity_catalog`, `technology_standards`, `driver_goal_objective`, `stakeholder_map`,
   `candidate_solutions`, `gap_analysis`, `implementation_migration_plan`, `compliance_review`,
   `architecture_change_request`, `architecture_requirement`). They are not diagram coverage, the
   owner's scope keeps catalogs and matrices with `standards-author`, and this unit left them
   untouched.
3. **The rollup table was stale.** #1289 listed units through T17 (still open) and did not list
   T18 (#1297), DESIGN-PUBLISH (#1304) or the SPEC-V2 processes (#1312). This unit corrected
   T17's state and added the three landed rows plus P0; each state was read from GitHub, not
   inferred.
4. **The render is an attachment, not a published page.** `documents.create` stores the SVG
   byte-backed and the engine publishes text-bodied outputs only, so the four documents stay
   unpublished; the artefact's metadata and entries are the public record (the model's own note).
5. **The verification and second apply created empty run directories** (`20261203T032833Z`,
   `20261203T034908Z`); git tracks files, not directories, so they never reach the commit.

## Reproduce

```bash
# Operator transport — the estate key path and host are private and deliberately not reproduced.
# export CONVEYOR_SSH_KEY=<estate key> CONVEYOR_HOST=<operator host>
python3 -I scripts/model-artefacts.py --check --project P0
python3 -I scripts/model-artefacts.py --verify --project P0
python3 -I scripts/model-artefacts.py --apply --project P0   # second run: writes=0
```
