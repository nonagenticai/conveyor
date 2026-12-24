# T14 acceptance reconciliation — 2026-12-23 (issue #3479)

Reconciliation of the published T14 closure review `01a27589-416b-77e3-9804-95e8ea3dd433`
(2026-12-14) against the evidence delivered by the closed issue #3136 and the later closed T14
media/toolkit units, at HEAD `main@2389a9f0e0` and live snapshot
`origin/design-pack-data@bf709b61bf`.

## Item-by-item verdict

| # | Published open item | Verdict | Evidence (file + id) |
|---|---|---|---|
| 1 | `scientific_processor` probe and one live call — publish the scientific toolkit, run its probe and one live call, scale it up and back, record result. | **DISCHARGED** | `seed/toolkits/scientific.json` `status: published` (5 tools); `docs/evidence/t14/toolkit-catalogue.json` `scientific_processor` published as toolkit `scientific`. `docs/evidence/t14/live/2026-11-26/01-probe.json` scientific `probe: live`, HTTP 200, toolkit v1; `14-call-scientific.json` `scientific_stats.meta_analysis` pooled effect 0.3 (CI 0.022819–0.577181, method random, study_weights [33.33, 16.67]), input `14-call-scientific-input.json` run `01a21a05-2417-7472-9e2a-aaf4c3a88770`. Deployed-engine record `docs/evidence/t14/live/2026-12-11/scientific_processor.json` (observed 2026-12-11T11:30:07Z): publish scientific `published` v1, probe live HTTP 200 (186 ms), call pooled effect 0.3, result "LIVE PROOF: publish, probe, one live call and scale-up/scale-back executed". Scale receipts at `docs/evidence/t14/live/`: `23-scale-zero.log` (1 → 0, `kubectl -n scientific-processor scale deployment/scientific-processor --replicas=0`), `24-scale-up.log` (0 → 1), `26-scale-outage.log` (1 → 0), `29-scale-restore.log` (0 → 1), `31-scale-outage-2.log` (1 → 0), `34-scale-restore-2.log` (0 → 1); `25-probe-after-scale-up.json` scientific live; `36-probe-restored-final.json` scientific live HTTP 200. `32-probe-outage-2.json` scientific unreachable, `bindings_disabled` 2; `2026-12-21/33-call-outage-2.json` structured 409 `tool_not_ready` tied to `probe_receipt` `docs/evidence/t14/live/32-probe-outage-2.json`. Content-verified by `scripts/check-t14-toolkit-gate.py` and `OPSP1.1`/`OPSP1.2`. |
| 2 | The four draft toolkits (`worker_management`, `billing`, `artifacts`, `retrieval`) remain drafts by design and are outside the published gate. | **DISCHARGED** (superseded by the current record) | `retrieval` is published: `seed/toolkits/retrieval.json` `status: published`; probe `docs/evidence/t14/live/2026-11-26/01-probe.json` retrieval live HTTP 200, toolkit v2 (matches live); call `2026-11-26/14-call-retrieval.json`; catalogue `strata_rag` published as toolkit `retrieval`. `artifacts`, `billing`, `worker_management` are the three #450 residue rows retired live by published decision `01a249c2-3204-708c-b3b2-ba0d36bdbec4`: issue #1610 (CLOSED) scenario AGEST.3 records `tools.retire` calls 0 and `toolkits.list` reading `artifacts v1 retired`, `billing v1 retired`, `worker_management v1 retired` at deployed `62cf5bda4` (2026-12-06T15:2xZ), verified by `crates/actions/tests/tool_platform.rs::tools_retire_a_draft_residue_by_version`. `billing_and_licence_reads` is the `internal_action` disposition (`billing.summary`, `licences.get`) in `docs/evidence/t14/toolkit-catalogue.json`. `erp` was published by #3461 (`seed/toolkits/erp.json` `status: published`, internal, 38 tools, dated 2026-12-23 serve-route receipt `docs/evidence/t14/live/2026-12-23/14-call-erp.json`); the current seed draft set is `jeveration` (1 tool) and `youtube` (internal, 17 tools), both `draft_by_design` with stated reasons in `docs/evidence/t14/estate-toolkit-drafts.json` (recorded 2026-12-23; sources #3200/#3059) and matching `seed/toolkits/` under `scripts/check-t14-toolkit-gate.py` `draft_problems()`. |
| 3 | The 2026-11-26 receipts record the executed run's six-toolkit catalogue; the live closure re-measured four published toolkits, difference is replay/live divergence. | **DISCHARGED** (reconciled in the current record) | `docs/evidence/t14/toolkit-catalogue-2026-11-26.json`: the six toolkits of the 2026-11-26 run (`coding`, `speech`, `transcription`, `image_gen`, `retrieval`, `scientific`); `2026-11-26/00-publish.json` also created `webscraper` and `lean4` as draft v1. `docs/evidence/t14/estate-toolkit-remeasure.json` (measured 2026-12-10) records the live re-measure (11 published rows observed, four live-proved: coding, speech, transcription, image_gen) and the note that the divergence is proof, not row existence. `docs/evidence/t14/toolkit-catalogue.json` (recorded 2026-12-21, `erp` entry updated 2026-12-23) records exactly one status or disposition for every SPEC_V2 §12 T14 subject — 27 entries: 15 published, 2 draft, 10 disposition — and matches `seed/toolkits/` (`scripts/check-t14-toolkit-gate.py` `catalogue_problems()`); `docs/evidence/t14/live/2026-12-21/02b-zero-use-after.json` re-measures the live published set (408 rows, 15 toolkits, 295 zero-use, `window_days` 30, `since` 2026-11-21T16:22:22.194393296Z) and passes `zero_use_problems()`. |

## Media follow-ups (closed T14 units)

- `media_production` toolkit published and proved: serve-route call
  `docs/evidence/t14/live/2026-12-21/14-call-media_production.json` (`tools.call
  media_production.media_capabilities`, request `01a29976-cf4e-7468-9818-f931078c51c9`, 1 ms);
  `2026-12-23/00-publish.json` (17 manifests; `media_production` v3 `published`, `ops` v2
  `published`, `erp` v1 `draft`); `2026-12-23/01-probe-media_production.json` (`probe: live`,
  v3); `2026-12-23/02-bindings-media_producer.json` (agent
  `01a28474-9e66-78f9-bc6f-d2f08381a433`, enabled binding
  `01a2a181-de75-74be-ae79-8824c969ae86`, `media_production` v3, `spend` ceiling).
- Live demo-film proof: `docs/evidence/demo-film/2026-12-21/live-proof.json` and
  `docs/evidence/demo-film/2026-12-23/live-proof.json` (film document
  `01a2a182-c3f7-77ca-affb-965e48af391c`, 181 253 bytes, 1920×1080 30 fps 4.026 s; deck
  document `01a2a182-e6a7-749e-add3-e4c15b7e54f0`, PDF 1 page 5 448 bytes; verification report
  `01a2a182-d81f-7401-a658-458ba8f35d84` `probe_source: ffprobe`, verdict `pass`, zero findings).

## Notes

- The 2026-11-26 `01-probe.json` and `14-call-scientific.json` were taken with the branch binary
  against the estate services; the 2026-12-06 measurement found `scientific` unconfigured on the
  deployed engine until #1699 set `CONVEYOR_EXTERNAL_SCIENTIFIC_URL` and the call path the same
  day. The 2026-12-11 `scientific_processor.json` receipt is the deployed-engine repetition and
  is included in the gate.
- `docs/evidence/t14/live-gate.md` keeps the full dated execution history (2026-11-26, 2026-12-06,
  2026-12-07, 2026-12-11, 2026-12-13, 2026-12-21, 2026-12-23).

## Commands run (2026-12-23)

- `python3 -I scripts/check-t14-toolkit-gate.py --self-test` → exit 0
  (`t14-toolkit-gate: 4 clauses and 13 tests are mapped and bound`).
- `bash scripts/ci/tests/t6_t7_t14_live_proofs.sh OPSP1.1` → exit 0.
- `bash scripts/ci/tests/t6_t7_t14_live_proofs.sh OPSP1.2` → exit 0.
- `python3 -I scripts/check-t14-toolkit-gate.py --check` → exit 1: `T14-toolkit-gate: the
  snapshot manifest docs/design/data/manifest.json is missing`; the generated snapshot pack is
  not installed in this worktree and the sha-bound receipt
  `docs/evidence/rework/T14-toolkit-gate.json` is absent (lead-regenerated, not edited here).
