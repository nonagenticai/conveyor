# Closure review — T14 Estate toolkits (jeveration published, 2026-12-24)

## Outcome vs acceptance

The gate is SPEC_V2 §12 T14: each published toolkit has a probe and one live call; `scientific_processor` is scaled up for its probe and one live call, then scaled back; a zero-use report exists; a backend outage unbinds new runs and in-flight runs finish.

| Gate clause | Evidence | Result |
|---|---|---|
| Each published toolkit has a probe and one live call | 16 published toolkits in `seed/toolkits/`: `coding`, `discovery`, `erp`, `github`, `image_gen`, `jeveration`, `lean4`, `media_discovery`, `media_production`, `ops`, `retrieval`, `scientific`, `speech`, `transcription`, `unlimited_svg`, `webscraper`. Probes and content-verified calls are filed in dated receipts under `docs/evidence/t14/live/` (2026-11-26 through 2026-12-23), including internal serve-route receipts `2026-12-21/14-call-media_production.json`, `2026-12-21/14-call-ops.json` and `2026-12-23/14-call-erp.json`, and the `jeveration` probe `docs/evidence/t14/live/2026-12-23/01-probe.json` and call `docs/evidence/t14/live/2026-12-23/14-call-jeveration.json` (with `docs/evidence/t14/live/2026-12-23/14-call-jeveration-input.json` and `docs/evidence/t14/live/2026-12-23/14-call-jeveration-envelope.json`). Content-verified by `scripts/check-t14-toolkit-gate.py` and `OPSP1.1` | pass |
| `scientific_processor` is scaled up for its probe and one live call, then scaled back | `docs/evidence/t14/live/23-scale-zero.log` (replicas 1 → 0), `24-scale-up.log` (0 → 1), `26-scale-outage.log` (1 → 0), `29-scale-restore.log` (0 → 1), `31-scale-outage-2.log` (1 → 0), `34-scale-restore-2.log` (0 → 1), each recording `deployment: deployment.apps/scientific-processor`, both replica counts and the exact `kubectl scale` command; `2026-11-26/01-probe.json` scientific `live` HTTP 200, toolkit v1; `2026-11-26/14-call-scientific.json` pooled effect 0.3 (run `01a21a05-2417-7472-9e2a-aaf4c3a88770`); `2026-12-11/scientific_processor.json` (deployed engine, observed 2026-12-11T11:30:07Z) records publish `published`, probe live HTTP 200 (186 ms) and call pooled effect 0.3; `36-probe-restored-final.json` scientific `live` HTTP 200 | pass |
| A zero-use report exists | `docs/evidence/t14/live/2026-12-23/02b-zero-use-after.json`: `tools.usage` with `window_days` 30, `since` 2026-11-23T04:09:41.223568607Z, 438 rows covering all 16 published toolkits and their versions, 324 flagged zero-use; content-verified by `scripts/check-t14-toolkit-gate.py` (`zero_use_problems`) | pass |
| A backend outage unbinds new runs and in-flight runs finish | `32-probe-outage-2.json`: scientific `unreachable` with `bindings_disabled` 2; `2026-12-21/33-call-outage-2.json`: structured 409 `tool_not_ready` refusal for `scientific.meta_analysis` tied to `probe_receipt` `docs/evidence/t14/live/32-probe-outage-2.json`; tests `crates/actions/tests/estate_toolkits.rs::a_failed_probe_unbinds_and_the_call_is_409`, `::an_in_flight_run_finishes_after_the_unbind` | pass |

The three open items of the published closure review `01a27589-416b-77e3-9804-95e8ea3dd433`
(2026-12-14) are reconciled against the evidence delivered by the closed issue #3136 and the
later T14 media/toolkit units (#3187, #3178, #3286, #3436/#3438/#3444, #3461, #3439/#3572, #1610):

1. **DISCHARGED — `scientific_processor` probe and one live call.** The `scientific` toolkit is
   published in `seed/toolkits/scientific.json` (5 tools) and `docs/evidence/t14/toolkit-catalogue.json`
   records `scientific_processor` published as toolkit `scientific`. Its live probe is
   `2026-11-26/01-probe.json` (`scientific`, `probe: live`, HTTP 200, toolkit v1) and its live
   call is `2026-11-26/14-call-scientific.json` (`scientific_stats.meta_analysis`, pooled effect
   0.3, CI 0.022819–0.577181, run `01a21a05-2417-7472-9e2a-aaf4c3a88770`, input in
   `14-call-scientific-input.json`). The deployed-engine record
   `2026-12-11/scientific_processor.json` repeats the publish, probe and call, and records the
   scale-up/scale-back; the structured replica receipts are `23-scale-zero.log` through
   `34-scale-restore-2.log`, and the restored probe `36-probe-restored-final.json` is live.
2. **DISCHARGED — the four draft toolkits (`worker_management`, `billing`, `artifacts`,
   `retrieval`) remain drafts by design and are outside the published gate.** The statement is
   superseded by the current record. `retrieval` is published (`seed/toolkits/retrieval.json`,
   toolkit `retrieval`; live probe `2026-11-26/01-probe.json` retrieval live HTTP 200 and call
   `2026-11-26/14-call-retrieval.json`). `artifacts`, `billing` and `worker_management` are the
   three #450 residue rows retired live by the published decision
   `01a249c2-3204-708c-b3b2-ba0d36bdbec4` — `toolkits.list` reads `artifacts v1 retired`,
   `billing v1 retired`, `worker_management v1 retired` at deployed `62cf5bda4` (issue #1610
   AGEST.3, `crates/actions/tests/tool_platform.rs::tools_retire_a_draft_residue_by_version`).
   `billing_and_licence_reads` is recorded as the `internal_action` disposition
   (`billing.summary`, `licences.get`) in `docs/evidence/t14/toolkit-catalogue.json`.
   `erp` was published by #3461 (merged 2026-12-24T02:21Z, `fbab627ead`):
   `seed/toolkits/erp.json` is `status: published` (internal, 38 tools) with dated serve-route
   receipt `2026-12-23/14-call-erp.json`. `jeveration` was published by #3439 (merged as #3572,
   2026-12-24T14:36:38Z, `e3126c7ae3`): `seed/toolkits/jeveration.json` is `status: published`
   (1 tool, `text_to_image` → `media.jeveration_text_to_image`), with dated T14 probe
   `docs/evidence/t14/live/2026-12-23/01-probe.json` (`probe: live`, HTTP 200, 286 ms, toolkit v1)
   and call `docs/evidence/t14/live/2026-12-23/14-call-jeveration.json` (512×512 PNG, 385 220
   bytes, sha256 `b1930f4fe98d4c2d78e3520cdb1cf58c2e4596400cda5e8d545b3333fe4eff93`, stored
   document `01a2a116-a4fa-75a7-8753-68d4b787fbb7`, request `01a2a116-8d39-777d-a725-0836435c9607`,
   engine `duration_ms` 4190), content-verified by
   `crates/actions/tests/jeveration_text_to_image.rs::jeveration_toolkit_live_probe_and_call_receipts_are_content_verified`.
   The current draft set measured from `seed/toolkits/` is `youtube` only (#3059), recorded
   `draft_by_design` with its reason in `docs/evidence/t14/estate-toolkit-drafts.json` (recorded
   2026-12-23; updated by #3572 to carry only `youtube`) and matched to the seed by
   `scripts/check-t14-toolkit-gate.py` (`draft_problems`).
3. **DISCHARGED — the 2026-11-26 receipts record the executed run's six-toolkit catalogue; the
   live closure re-measured four published toolkits, so the difference is replay/live
   divergence.** The divergence is reconciled in the current record:
   `docs/evidence/t14/toolkit-catalogue-2026-11-26.json` records the six toolkits of the
   2026-11-26 executed run (`coding`, `speech`, `transcription`, `image_gen`, `retrieval`,
   `scientific`); `docs/evidence/t14/estate-toolkit-remeasure.json` (measured 2026-12-10)
   records the historical live re-measure (11 published rows observed, four live-proved) and
   names the divergence as proof rather than row existence;
   `docs/evidence/t14/toolkit-catalogue.json` (recorded 2026-12-21; `erp` entry updated
   2026-12-23, `jeveration` entry updated 2026-12-24 by #3572) now records exactly one status or
   disposition for every SPEC_V2 §12 T14 subject — 27 entries: 16 `published`, 1 `draft`, 10 `disposition` (16 published / 1 draft / 10 disposition) — and matches `seed/toolkits/`, checked by
   `scripts/check-t14-toolkit-gate.py` (`catalogue_problems`). The live zero-use report
   `docs/evidence/t14/live/2026-12-23/02b-zero-use-after.json` re-measures the full current
   published set (438 rows, 16 toolkits, 324 zero-use; `window_days` 30, `since`
   2026-11-23T04:09:41.223568607Z).

## Evidence

- T14 live receipts `docs/evidence/t14/live/`:
  - `23-scale-zero.log`, `24-scale-up.log`, `26-scale-outage.log`, `29-scale-restore.log`,
    `31-scale-outage-2.log`, `34-scale-restore-2.log` — structured scale receipts with replica
    counts and command;
  - `25-probe-after-scale-up.json`, `32-probe-outage-2.json`, `36-probe-restored-final.json` —
    scientific probe responses (`live`, `unreachable` with `bindings_disabled` 2, `live`);
  - `2026-11-26/01-probe.json`, `14-call-scientific.json`, `14-call-scientific-input.json`;
  - `2026-12-11/scientific_processor.json` — deployed-engine publish/probe/call/scale record;
  - `2026-12-21/02b-zero-use-after.json`, `2026-12-21/33-call-outage-2.json`,
    `2026-12-21/14-call-discovery.json`, `2026-12-21/14-call-github.json`,
    `2026-12-21/14-call-media_production.json`, `2026-12-21/14-call-ops.json`,
    `2026-12-21/01-probe.json`, `2026-12-21/02-probe-coding.json`;
  - `2026-12-23/00-publish.json`, `01-probe-media_production.json`,
    `02-bindings-media_producer.json`, `03-tools-list-page-1.json`, `03-tools-list-page-2.json`,
    `14-call-erp.json`, and the `jeveration` receipts `01-probe.json`,
    `14-call-jeveration.json`, `14-call-jeveration-input.json`,
    `14-call-jeveration-envelope.json`;
  - `2026-12-23/02b-zero-use-after.json` — the newest zero-use report (`window_days` 30,
    `since` 2026-11-23T04:09:41.223568607Z; 438 rows covering the 16 published toolkits,
    324 flagged zero-use).
- `docs/evidence/t14/toolkit-catalogue.json` (recorded 2026-12-21; `erp` entry updated
  2026-12-23, `jeveration` entry updated 2026-12-24 by #3572),
  `docs/evidence/t14/estate-toolkit-drafts.json` (recorded 2026-12-23; `youtube` only after
  #3572), `docs/evidence/t14/toolkit-catalogue-2026-11-26.json`,
  `docs/evidence/t14/estate-toolkit-remeasure.json`, `docs/evidence/t14/live-gate.md`.
- Media/toolkit follow-ups closed after #3136:
  - media_production published v3 and its serve-route call: `2026-12-21/14-call-media_production.json`
    (request `01a29976-cf4e-7468-9818-f931078c51c9`, 1 ms; `media_production.media_capabilities`),
    `2026-12-23/00-publish.json` (17 manifests; `media_production` v3 `published`, `ops` v2
    `published`, `erp` v1 `draft` created), `2026-12-23/01-probe-media_production.json`
    (`probe: live`, v3), `2026-12-23/02-bindings-media_producer.json` (agent
    `01a28474-9e66-78f9-bc6f-d2f08381a433` binding `01a2a181-de75-74be-ae79-8824c969ae86`
    enabled, `media_production` v3, `spend` ceiling);
  - live demo-film chain: `docs/evidence/demo-film/2026-12-21/live-proof.json` and
    `docs/evidence/demo-film/2026-12-23/live-proof.json` (film document
    `01a2a182-c3f7-77ca-affb-965e48af391c`, 181 253 bytes, 1920×1080 30 fps 4.026 s;
    verification report `01a2a182-d81f-7401-a658-458ba8f35d84` `probe_source: ffprobe`,
    verdict `pass`; deck document `01a2a182-e6a7-749e-add3-e4c15b7e54f0`, PDF 1 page 5 448
    bytes);
  - `erp` published by #3461 (merged 2026-12-24T02:21Z, `fbab627ead`):
    `seed/toolkits/erp.json` `status: published` (internal, 38 tools); serve-route receipt
    `2026-12-23/14-call-erp.json`;
  - `jeveration` published by #3439 (merged as #3572, 2026-12-24T14:36:38Z, `e3126c7ae3`):
    `seed/toolkits/jeveration.json` `status: published` (1 tool);
    dated T14 probe `2026-12-23/01-probe.json` and call `2026-12-23/14-call-jeveration.json`
    (request `01a2a116-8d39-777d-a725-0836435c9607`, stored PNG document
    `01a2a116-a4fa-75a7-8753-68d4b787fbb7`, 512×512, 385 220 bytes, `duration_ms` 4190), with
    `14-call-jeveration-input.json` and `14-call-jeveration-envelope.json`; content-verified by
    `crates/actions/tests/jeveration_text_to_image.rs::jeveration_toolkit_live_probe_and_call_receipts_are_content_verified`;
  - retired residue / drafts: issue `#1610` AGEST.3 (`toolkits.list` reads `artifacts v1
    retired`, `billing v1 retired`, `worker_management v1 retired` at deployed `62cf5bda4`,
    decision `01a249c2-3204-708c-b3b2-ba0d36bdbec4`);
    `seed/toolkits/retrieval.json` published; `seed/toolkits/youtube.json` draft (`youtube` is
    the only remaining draft, #3059).
- `scripts/check-t14-toolkit-gate.py` (4 clauses, 13 tests); `acceptance/programme/T14.toml`;
  `docs/evidence/rework/T14.json`; `docs/evidence/rework/T14/2026-12-23-reconcile/evidence.md`.

## Open items

None.

## Decision

Close. All four T14 gate clauses are met and the three open items of the 2026-12-14 published
closure review are discharged on the evidence above. This review supersedes the 2026-12-24 09:26
published review `01a2a75e-eb9d-761e-8c4f-fb848202a177` and the 2026-12-23 reconciliation output
`01a2a33e-6e40-7522-9d21-00a70d3f9b07` and restates the current record: 16 published toolkits,
1 draft (`youtube`), and the 438-row / 324 zero-use report. Recorded 2026-12-24 under the
published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (rule decision by
`conveyor-approver`, distinct from the requester). The live project row is `active` at version
21 (the 2026-12-16 reopen for the Phase-G review delegation citation and output commit provenance
repairs); this review records the acceptance verdict only and does not write the live row.
