# SPEC-V2 — the three delivery processes, live

Unit: conveyor#1312 · branch `issue/1312-spec-v2-delivery-processes`
Measured 2026-12-02 against the live record (operator path, tenant `nonagentic`).

## What was created

| Process key | Source (JSON + XML digest) | Procedure | Process | Source asset | Typed artefact | Publish approval |
|---|---|---|---|---|---|---|
| `delivery_unit_lifecycle` | `fb9cf52c3a6e` | `01a237a6-0da7-7ba5-bfa2-9a5080be231b` | `01a237a6-0e14-78b5-a2c6-2f25a4933870` | `01a237a6-0d09-7965-be25-c07630e14dd8` | `01a237aa-0fdc-775c-8a92-2b0eebfda7f2` | `01a237a8-64b2-779c-a994-40764ee959d8` |
| `tranche_review` | `78da59bde7b0` | `01a237a6-a020-71fd-ae64-ce321b812b00` | `01a237a6-a08c-7495-9f6b-6d060305997e` | `01a237a6-9f80-7c6e-8836-5be6b009aa84` | `01a237aa-c726-7601-b4dd-f9aeb1faad0e` | `01a237a8-7c11-7f55-9597-b74d9aabb9e2` |
| `close_gate` | `b708d9bfb962` | `01a237a7-1e7e-72d9-a0f0-dc313c979e7d` | `01a237a7-1ee6-7f18-9fef-f3495faf9e01` | `01a237a7-1dd8-72f6-ba21-26c77d917a32` | `01a237ab-c400-70d2-973b-4ac4cde3b687` | `01a237a8-93ef-7524-8ddb-8504dde547f4` |

The three publish approvals read back **approved** with a decision of kind **human** (the designated
`conveyor-approver` seat; `approvals.txt`). The builder did not decide its own gate.

## The acts, in order

- `20261202T164543Z` — the first plan/attempt run directory (no acts beyond the plan).
- `20261202T164552Z`, `20261202T164620Z`, `20261202T164653Z` — per process:
  `procedures.ingest_process` → `procedures.validate` (valid) → `procedures.review_source`
  (approved by the designated seat under the standing delegation, with the binding's
  `review_note`). Publish refused: the human gate was not yet decided; nothing was published.
- `docs/evidence/asset-authoring/spec-v2/approvals/` — the three `approvals.request` receipts.
- `20261202T164937Z`, `20261202T165031Z`, `20261202T165130Z` — per process, with its approval id:
  `procedures.publish` → `documents.compose` (the step table) → `documents.request_publish` →
  `documents.publish` → `architecture.artifacts_create` (renderer `none`, process and source ids,
  one entry per step) → `architecture.artifacts_approve`. `writes=7` each.
- `20261202T165225Z`, `20261202T165255Z`, `20261202T165301Z`, `20261202T165308Z`,
  `20261202T165329Z`, `20261202T170117Z` — verify, idempotence and coverage runs; the idempotence
  logs are copied to `idempotence-<process>.txt`, each `writes=0`.
- `verify-final.txt` — `OK process_flow` ×3, `verify SPEC-V2: ok`.
- `coverage-live-spec-v2.txt` — `--coverage --live` reads SPEC-V2 `backed: ["process_flow"]`.

## Discrepancies found and named (not repaired outside this unit)

1. **The pack lags the live record.** The regenerated `docs/plans/asset-authoring.md` row 34 reports
   `backed 0/4` because the pack is a committed snapshot; the live coverage reads `process_flow`
   backed. A pack refresh is the separate pack lane, not this unit.
2. **The register's authored column mixes denominators.** Row 34 reads `1/4`: the numerator counts
   the authored `process_flow` binding while the denominator is the four approved ArchiMate keys.
   Recorded as an instrument display quirk; not hand-edited.
3. **No cross-artefact links.** `architecture.artifacts_link` targets an artefact type in the same
   manifest; this manifest binds only `process_flow`, so a link has no legal target. The later
   SPEC-V2 ArchiMate unit (its four approved keys) adds the links. The three artefact rows carry
   `links: []` truthfully; the check does not treat the omission as backing.
4. **Harness enablers (P6).** `scripts/model-artefacts.py` assumed one artefact per type per
   project and one procedure per apply. This unit changes five things: model bindings stay
   one-per-type while process bindings become instances with unique authoring keys; `--apply
   --process <key>` targets one procedure so each takes its own publish approval; the review note
   is binding-derived (the T19F text was a latent falsehood for any other process); `--coverage
   --live` reads `architecture.artifacts_entries` because the list projection carries none (it
   previously could never mark a live row backed); and verify ignores sibling harness-authored
   rows when checking for un-retired prose. `--self-test` covers the multi-process and duplicate-key
   rules; `--check`, `--self-test`, `--coverage --check` and `build-docs.py --check` are green.
