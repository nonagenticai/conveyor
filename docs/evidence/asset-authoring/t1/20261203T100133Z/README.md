# T1 — the plan spine's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P21 (register row 36)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b5d-23ff-772b-8bf9-93614d040520` (approved) | `01a23b5d-0263-71e8-ae83-32a778e00f0b` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b5e-f06c-71a5-8c83-77f4c4cd13de` (approved) | `01a23b5e-d37a-704b-91b5-4087f98408b4` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23b5f-0b8d-76de-a466-f9b08d10260a`).

Models: `t1-archimate-a-psa-v1` `01a23b5a-3561-72c0-a255-353e0eefc26f` (graph
`f71e011c8fe8028a5225663bf12b8ad5a56d79ae358bd73d7964a2b9fa9bd0a1`, render
`169ee207c1c7d15a29dd39b10faf85a9196b7953d6c0d737c0e1e51ac941832d`); `t1-archimate-b-hld-v1`
`01a23b5d-396a-7061-b9e5-2774c44b4e8f` (graph
`c9bbbafddedf1e0a53dade4086c1e22970396275692c6f9fc25bc889d090d68c`, render
`6cfbbe8f57a727d3fc9bf348573ff215f190f1b6d96b4946fe017d8b274a0604`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=157 reads=34`
(run 20261203T100133Z, exit 0). `--verify --project T1`: OK ×2, `verify T1: ok`. Second apply
`writes=0` (run 20261203T100728Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
