# T19 — decision forums' two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P29 (register row 44)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b9c-54b2-7684-94a7-9940f2fac566` (approved) | `01a23b9c-335e-70e6-bca2-3f73b4f92935` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b9e-7369-70d2-90aa-fed0904d2ce3` (approved) | `01a23b9d-fce3-70ad-b2f1-5d1166b41ddc` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23b9e-a763-788d-8612-f3b0d12c37bc`).

Models: `t19-archimate-a-psa-v1` `01a23b98-5919-777a-a673-015de0eee5b5` (graph
`0afc2fb5d1156e4dfaccacc06a25f059e3fcf639c31fbdd8fbb62ddcebea5f22`, render
`2e6f966e4ec4a53856380c8aeb1e75cc7639b7b79909acf314f1b7e185e7a87d`); `t19-archimate-b-hld-v1`
`01a23b9c-6aa3-7b2b-bc89-0bd76b12bdc4` (graph
`8de560c5ac0d9c5a6fbb9bc8986d5919fbb0a8cd31a19b5228e1249b448de2bf`, render
`671a40b83a509199ed9823c83cb883696938add73bdcca98a3133803b4bedf63`).

The decision-forum use-case and process are published by **T19F**; this manifest cites them and
does not duplicate them (the determination's `sources` name the artefacts).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=189 reads=34`
(run 20261203T110925Z, exit 0). `--verify --project T19`: OK ×2, `verify T19: ok`. Second apply
`writes=0` (run 20261203T111658Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
