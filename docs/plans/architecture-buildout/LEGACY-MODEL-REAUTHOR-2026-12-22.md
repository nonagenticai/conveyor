# Legacy model re-author under ruleset version 2 — 2026-12-22 (session 19)

**Owner decision (AskUserQuestion, 2026-12-22):** re-author the legacy model files under the
ArchiMate 3.2 registry relationship matrix (ruleset version 2) instead of keeping the exact-path
grandfathering in `scripts/model-artefacts.py`.

**What was measured before.** 47 committed model files of 42 earlier projects carried **244
matrix-illegal edges** authored under ruleset version 1 (measured 2026-12-22 after the
CONVEYOR-PLATEAU conversion). The edges were converted in place: only the relationship `kind`
(and, for 12 edges, the direction) changed; element keys, names, documentation, view objects and
view connections are untouched (relationship keys unchanged). `LEGACY_PERMISSIVE_MODELS` and the
legacy carve-out in `scripts/model-artefacts.py` are removed: `model-artefacts.py --check` now
enforces the matrix on every committed `*.archimate.json` (124 model files, 0 illegal edges after).

**How each triple was mapped.** The replacement kind is the matrix-legal kind that keeps the
edge's meaning where one exists (e.g. `work_package -[composition]-> deliverable` → `realization`;
`application_service -[serving]-> data_object` → `access`; `application_service -[realization]->
business_function` → `serving`); where no same-direction kind fits the meaning, the edge is
`association` (the ArchiMate unspecified relationship). Three triples (12 edges) are reversed so
the realization/access direction is the legal one: `business_function -[realization]->
application_component` → `application_component -[realization]-> business_function` (6),
`data_object -[serving]-> business_actor` → `business_actor -[access]-> data_object` (5),
`application_component -[access]-> application_service` → `application_service -[serving]->
application_component` (1). Every replacement is legal under `relationship_allowed`.

**Scope:** 244 edges in 47 files.

## Mapping table (old triple → new triple, count)

| Count | Old | New |
|---:|---|---|
| 91 | `application_component -[access]-> node` | `application_component -[association]-> node` |
| 21 | `work_package -[serving]-> application_component` | `work_package -[realization]-> application_component` |
| 15 | `work_package -[composition]-> deliverable` | `work_package -[realization]-> deliverable` |
| 11 | `application_service -[serving]-> data_object` | `application_service -[access]-> data_object` |
| 9 | `application_service -[realization]-> business_function` | `application_service -[serving]-> business_function` |
| 7 | `application_component -[access]-> application_component` | `application_component -[association]-> application_component` |
| 6 | `business_function -[realization]-> application_component` | `application_component -[realization]-> business_function` |
| 6 | `business_object -[flow]-> business_object` | `business_object -[association]-> business_object` |
| 6 | `work_package -[serving]-> business_service` | `work_package -[realization]-> business_service` |
| 5 | `application_component -[access]-> system_software` | `application_component -[association]-> system_software` |
| 5 | `application_component -[composition]-> data_object` | `application_component -[access]-> data_object` |
| 5 | `business_actor -[triggering]-> work_package` | `business_actor -[assignment]-> work_package` |
| 5 | `data_object -[serving]-> business_actor` | `business_actor -[access]-> data_object` |
| 4 | `business_role -[assignment]-> application_component` | `business_role -[association]-> application_component` |
| 3 | `application_component -[flow]-> data_object` | `application_component -[access]-> data_object` |
| 3 | `artifact -[serving]-> application_component` | `artifact -[realization]-> application_component` |
| 3 | `deliverable -[serving]-> technology_service` | `deliverable -[realization]-> technology_service` |
| 3 | `work_package -[serving]-> business_actor` | `work_package -[association]-> business_actor` |
| 2 | `application_component -[access]-> technology_service` | `application_component -[association]-> technology_service` |
| 2 | `business_actor -[flow]-> work_package` | `business_actor -[assignment]-> work_package` |
| 2 | `data_object -[access]-> node` | `data_object -[association]-> node` |
| 2 | `data_object -[flow]-> application_component` | `data_object -[association]-> application_component` |
| 2 | `data_object -[flow]-> node` | `data_object -[association]-> node` |
| 2 | `deliverable -[serving]-> business_actor` | `deliverable -[association]-> business_actor` |
| 2 | `deliverable -[serving]-> business_service` | `deliverable -[realization]-> business_service` |
| 2 | `technology_service -[serving]-> data_object` | `technology_service -[access]-> data_object` |
| 1 | `application_component -[access]-> application_service` | `application_service -[serving]-> application_component` |
| 1 | `application_component -[access]-> deliverable` | `application_component -[association]-> deliverable` |
| 1 | `application_component -[assignment]-> business_role` | `application_component -[association]-> business_role` |
| 1 | `application_component -[composition]-> application_service` | `application_component -[realization]-> application_service` |
| 1 | `application_component -[flow]-> work_package` | `application_component -[association]-> work_package` |
| 1 | `application_service -[access]-> technology_service` | `application_service -[association]-> technology_service` |
| 1 | `artifact -[serving]-> artifact` | `artifact -[association]-> artifact` |
| 1 | `artifact -[serving]-> business_actor` | `artifact -[association]-> business_actor` |
| 1 | `assessment -[influence]-> application_component` | `assessment -[association]-> application_component` |
| 1 | `assessment -[influence]-> data_object` | `assessment -[association]-> data_object` |
| 1 | `business_role -[access]-> business_role` | `business_role -[association]-> business_role` |
| 1 | `business_role -[assignment]-> business_role` | `business_role -[association]-> business_role` |
| 1 | `business_service -[serving]-> stakeholder` | `business_service -[association]-> stakeholder` |
| 1 | `data_object -[flow]-> data_object` | `data_object -[association]-> data_object` |
| 1 | `data_object -[realization]-> business_service` | `data_object -[association]-> business_service` |
| 1 | `data_object -[serving]-> business_role` | `data_object -[association]-> business_role` |
| 1 | `data_object -[serving]-> business_service` | `data_object -[association]-> business_service` |
| 1 | `data_object -[serving]-> data_object` | `data_object -[association]-> data_object` |
| 1 | `work_package -[flow]-> application_component` | `work_package -[association]-> application_component` |
| 1 | `work_package -[flow]-> business_actor` | `work_package -[association]-> business_actor` |

## Files re-authored

- `docs/architecture/blog-programme/models/c_hld.archimate.json` — 17 edge(s)
- `docs/architecture/blog-programme/models/e_hld.archimate.json` — 16 edge(s)
- `docs/architecture/content/models/a_psa.archimate.json` — 1 edge(s)
- `docs/architecture/content/models/c_hld.archimate.json` — 9 edge(s)
- `docs/architecture/content/models/e_hld.archimate.json` — 25 edge(s)
- `docs/architecture/design-publish/models/a_psa.archimate.json` — 1 edge(s)
- `docs/architecture/design-publish/models/e_hld.archimate.json` — 6 edge(s)
- `docs/architecture/gemba-walk/models/a_psa.archimate.json` — 4 edge(s)
- `docs/architecture/m2/models/solution_concept.archimate.json` — 8 edge(s)
- `docs/architecture/p0/models/e_hld.archimate.json` — 6 edge(s)
- `docs/architecture/platform/models/e_hld.archimate.json` — 6 edge(s)
- `docs/architecture/s00/models/a_psa.archimate.json` — 16 edge(s)
- `docs/architecture/s01/models/a_psa.archimate.json` — 8 edge(s)
- `docs/architecture/s02/models/a_psa.archimate.json` — 4 edge(s)
- `docs/architecture/s03/models/a_psa.archimate.json` — 2 edge(s)
- `docs/architecture/s04/models/a_psa.archimate.json` — 1 edge(s)
- `docs/architecture/s06b/models/a_psa.archimate.json` — 2 edge(s)
- `docs/architecture/s06c/models/a_psa.archimate.json` — 1 edge(s)
- `docs/architecture/s06d/models/a_psa.archimate.json` — 5 edge(s)
- `docs/architecture/s07/models/a_psa.archimate.json` — 3 edge(s)
- `docs/architecture/s08/models/a_psa.archimate.json` — 1 edge(s)
- `docs/architecture/s09/models/a_psa.archimate.json` — 9 edge(s)
- `docs/architecture/s10/models/a_psa.archimate.json` — 4 edge(s)
- `docs/architecture/s11/models/a_psa.archimate.json` — 1 edge(s)
- `docs/architecture/s12/models/a_psa.archimate.json` — 4 edge(s)
- `docs/architecture/s13/models/a_psa.archimate.json` — 3 edge(s)
- `docs/architecture/s16/models/a_psa.archimate.json` — 3 edge(s)
- `docs/architecture/s20/models/a_psa.archimate.json` — 2 edge(s)
- `docs/architecture/spec-v2/models/a_psa.archimate.json` — 1 edge(s)
- `docs/architecture/spec-v2/models/e_hld.archimate.json` — 4 edge(s)
- `docs/architecture/t0/models/a_psa.archimate.json` — 1 edge(s)
- `docs/architecture/t11/models/a_psa.archimate.json` — 12 edge(s)
- `docs/architecture/t12/models/a_psa.archimate.json` — 2 edge(s)
- `docs/architecture/t13/models/a_psa.archimate.json` — 8 edge(s)
- `docs/architecture/t14/models/a_psa.archimate.json` — 4 edge(s)
- `docs/architecture/t15/models/a_psa.archimate.json` — 9 edge(s)
- `docs/architecture/t16/models/a_psa.archimate.json` — 3 edge(s)
- `docs/architecture/t18/models/a_psa.archimate.json` — 5 edge(s)
- `docs/architecture/t19/models/a_psa.archimate.json` — 1 edge(s)
- `docs/architecture/t20/models/a_psa.archimate.json` — 1 edge(s)
- `docs/architecture/t3/models/a_psa.archimate.json` — 6 edge(s)
- `docs/architecture/t4/models/a_psa.archimate.json` — 2 edge(s)
- `docs/architecture/t5/models/a_psa.archimate.json` — 3 edge(s)
- `docs/architecture/t6/models/a_psa.archimate.json` — 7 edge(s)
- `docs/architecture/t7/models/a_psa.archimate.json` — 3 edge(s)
- `docs/architecture/t8/models/a_psa.archimate.json` — 2 edge(s)
- `docs/architecture/t9/models/a_psa.archimate.json` — 2 edge(s)

**Live record note.** The live model revisions and the `docs/evidence/asset-authoring/` journals
record the historical ruleset-version-1 model content and its graph hashes; they are not
rewritten. Re-publishing the re-authored source models is a live act and remains live-pending
(no live access this session). No render, hash or live row is claimed.
