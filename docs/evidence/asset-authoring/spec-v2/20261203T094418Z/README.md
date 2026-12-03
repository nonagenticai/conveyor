# SPEC-V2 — the four ArchiMate diagrams, live (the processes were already published)

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P19 (register row 34)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b4b-aadc-7284-8049-5c5f5c195e2c` (approved) | `01a23b4b-9103-7428-945e-a70b2558f987` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b4c-a652-7ee4-ac1c-52ac6e72e6d1` (approved) | `01a23b4c-8575-7554-851f-4b90039f1e83` | `models/b_hld.archimate.json` / `view-capability-map` |
| `benefits_diagram` | `01a23b4f-34ed-7105-a4e4-98d99aba3ad5` (approved) | `01a23b4f-1645-76fa-a77b-0b80297a78df` | `models/e_hld.archimate.json` / `view-benefits` |
| `project_context_diagram` | `01a23b4f-6caa-786a-8e02-7f753d7166fa` (approved) | `01a23b4f-4d47-732f-b5dd-936ee0a67166` | `models/e_hld.archimate.json` / `view-project-context` |

The links mirror the four-key precedent: `solution_concept → business_capability_map`
(`01a23b4f-8299-7fb3-ab2e-a227b1c2f54f`), `solution_concept → project_context_diagram`
(`01a23b4f-88ed-73e5-adbf-95b5cb135d1a`), `business_capability_map → benefits_diagram`
(`01a23b4f-9314-7249-b981-11a3dca3af86`). Each artefact is touched by a derivation/realization
edge, which is what `--verify` asserts.

The **three process_flow artefacts were already published** by the #1312 delivery and are cited,
never duplicated; this apply skipped them (`SKIP approve process_flow` ×3).

Models: `a_psa` `01a23b4a-6c1c-727e-a3af-a4bd1ee79d19` (graph
`08443d80318c8be2fbeb5ca01f472a198a57cbe49b624db8d013d5c8cf4fbfad`, render
`3fae0300953118289b5ceed4f8e123fdb275abbae5ae53e0125488877c91e2ba`); `b_hld`
`01a23b4b-bd77-77b2-a51e-79aaca146927` (graph
`f6b3c0133e5ef711b99a1858f8fbdb5a4e690e12d23655188cec429299c3c35e`, render
`7fa268a0f75bfad157659031f5ca6594abaed7c86cd706631986bf51b5867029`); `e_hld`
`01a23b4c-bcc6-7001-b53f-46179e369d24` (graph
`67266eeef13389ffee8db5b6bd98f1e8c1007c01fbde27d162fe456da4948d99`; benefits render
`18f3257d51d9437db1d215d1cb63ec80e501e2cc2615c36b038c0a11ba367aa2`, project-context render
`756a96df033712f522ef6f4b6c295dbf6bc6f65a91c3a778e915e03affa0594f`).

## Verified

- `--verify --project SPEC-V2`: OK for the four diagrams and the three process_flows;
  `verify SPEC-V2: ok`.
- Idempotence: second full apply `writes=0` (run 20261203T095146Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
2. **The process documentation lives in the earlier run dirs.** This README covers the four
   ArchiMate artefacts only; the three processes' evidence is the #1312 run (the directory's other
   run dirs and its top-level README).
