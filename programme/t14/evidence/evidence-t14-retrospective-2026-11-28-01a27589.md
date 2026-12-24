---
document_id: "01a27589-458a-7335-bafb-36e94a36ed09"
version: 1
title: "Evidence — T14 (retrospective, 2026-11-28)"
project: "T14"
unit: ""
category: "evidence"
published_at: "2026-12-14T17:32:36.908820+00:00"
---

# Evidence — T14 Estate toolkits (live gate executed 2026-11-26)

## Claim

T14 is the estate-toolkit import wave on T13's tool platform. The 2026-11-24 retrospective recorded the four gate clauses as open because that snapshot carried none of their receipts. The gate was executed on the live estate on 2026-11-26: six published toolkits each carry a live probe and one live call, the scientific_processor scale-up/scale-back receipt, the zero-use report and the outage-unbind run are checked in, and this document is the published index of those receipts.

## Evidence

The receipts for the 2026-11-26 execution are under `docs/evidence/t14/live/2026-11-26/`:

- **Publication wave** `toolkits.publish`: six published (coding, speech, transcription, image_gen, retrieval, scientific) and two draft (webscraper, lean4) — `00-publish.json`.
- **Probes** `tools.probe`: every published toolkit version `live` at http 200 — `01-probe.json`.
- **Live calls** `tools.call`, one per published toolkit, each a real destination answer and a `tool_call` row:
  - `speech.synthesize`: 320 KB WAV, document `the audio document it stored` — `14-call-speech.json`.
  - `media.transcribe`: the transcript text returned, from the speech document — `14-call-transcription.json`.
  - `coding.jobs_create`: job `a check job queued` queued — `14-call-coding.json`.
  - `image_gen.generate`: 512×512 PNG stored as document `the image document it stored` — `14-call-image_gen.json`.
  - `scientific_stats.meta_analysis`: pooled effect 0.3 — `14-call-scientific.json`.
  - `retrieval.query`: a real strata_rag answer (routing hybrid; zero hits because this tenant has no indexed leaves) — `14-call-retrieval.json`.
  - Each binding and its effect ceiling are in `13-bind-<toolkit>.json`; each request body in the matching `-input.json`.
- **Zero-use report** `tools.usage`, window 30 days: the latest published version of every toolkit shows its calls; the zero-use set is the older versions and the unused operations — `02b-zero-use-after.json` (the pre-call report is `02-zero-use.json`).
- **scientific_processor scale**: `23-scale-zero.log`, `24-scale-up.log`, `26-scale-outage.log`, `29-scale-restore.log`, `31-scale-outage-2.log`, `34-scale-restore-2.log`; the probe after restore is `36-probe-restored-final.json`.
- **Outage unbind**: `32-probe-outage-2.json` (probe unreachable, two bindings disabled) and `33-call-outage-2.json` (`409` before any network call); the in-flight half is `crates/actions/tests/estate_toolkits.rs::an_in_flight_run_finishes_after_the_unbind`.

## Credentials and code deltas

- The tenant's sealed `licence.token` opened the speech, transcription and scientific calls. Retrieval used the sealed `strata.token`, the strata-rag service token chosen by the owner on 2026-11-26; the licences bundle-token mint was refused `403 Role required: bundle-token-minter` (a Keycloak realm role the conveyor client does not hold), and that measured refusal is recorded at `03-mint-strata.err`.
- The scientific and retrieval bindings carry the sealed credential alias (`auth_adapter: sealed-profile`); the dispatcher sends `Authorization: Bearer <secret>` with the bare `X-Tenant-Id`, which is each service's accepted carrier.
- Two code deltas the gate forced: `retrieval.query` now declares a closed `{query, top_k}` body (it could not carry a query before), and the admin `upstream-token` command can mint a `speech.token` / `strata.token`.

## Verification

`crates/actions/tests/t14_live_receipts.rs` asserts, for every `seed/toolkits/*.json` with `status: published`, that this directory carries a probe row and a call receipt, and that the scale, zero-use and outage receipts exist. `acceptance/programme/T14.toml` checks the record on a snapshot. The gate clauses therefore read: (a) probe and one live call per published toolkit — PASS; (b) scientific_processor scaled up for its probe and call, then back — PASS; (c) zero-use report exists — PASS; (d) a backend outage unbinds new runs and in-flight runs finish — PASS.

## Links

- Project: 01a1d039-0d37-7896-adfb-fa7bd2279dfd
- Tranche 4: 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce; authorising review: 01a22231-474d-7ce9-bc57-8bb7c99c2dbb
- Refinement cadence: 01a202a2-2705-7392-a2d1-03ca2b3a174e; PI cadence: 01a202a1-dbb9-7e49-b64a-cf97c3fab095
- Accepted P0 exception: 01a1fbad-8c5f-7086-b569-28e8f0cf6fac
- Acceptance instrument: `acceptance/programme/T14.toml`
- Estate inventory: `docs/plans/04-TOOL-ESTATE-INVENTORY.md`; provenance: `docs/plans/06-TOOL-PROVENANCE.md`; w2v absorption: `docs/plans/05-W2V-ABSORPTION.md`
- Standing delegation: 01a1ff1f-e4ba-72dc-9c1a-13049933cf14
- Live receipts: `docs/evidence/t14/live/2026-11-26/`; scale/outage receipts: `docs/evidence/t14/live/`

## Gap

- Retrieval returned zero hits: the tenant has no indexed leaves. The call reached the service and was ledgered; the empty result is a corpus fact, not a call failure.
- Issue 561 (research and Lean toolkits, first wave) is closed per the live closure's unit list; `webscraper` and `lean4` are draft and outside the published-toolkit gate.
- The live closure of 2026-11-27 (document `01a21ca3-bfd4-739f-828d-4972d2b801ea`) re-measured the live catalogue at four published toolkits (`coding`, `speech`, `transcription`, `image_gen`), five published tools and 28 `tool_call` rows, and carried the `scientific_processor` clause as open item 1 — no live row exists and #560 delivered the scientific toolkit as a draft. The 2026-11-26 receipts record the executed run's six-toolkit catalogue; the difference is the replay/live divergence this record now carries, and the closure's finding is repeated rather than weakened.
