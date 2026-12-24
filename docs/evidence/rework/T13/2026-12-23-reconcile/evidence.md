# T13 acceptance reconciliation — 2026-12-23 (issue #3479)

Reconciliation of the published T13 closure review output
`01a27588-da9c-7408-9b5b-875e6cea6ccd` (title "Closure review — T13 (retrospective, 2026-11-28)",
body dated 2026-11-26; gate `01a27588-fc81-77d8-8667-2a39e1b31e65`, body sha256
`b1cdb55e76e71f8079a006d7c591074e386d64368467f9d1d1da24513a865efb`) against the merged evidence
at main@2389a9f0e0.

## Measured state

- **Superseded output.** `origin/design-pack-data:docs/design/docs/outputs.js` (generated
  2026-12-21T20:41:58Z; 2,209 outputs) carries T13 as 43 outputs; all 43 carry
  `provenance.commit` `9f38514dae2516c9ba2775143f66f22aeb95dd2f`, a recorded gate and owner
  `georgiedekker` (one output owned by the admin CLI operator identity `FR Test`
  `01a1cf1e-09dd-7580-99cc-de395f3e86cc`). The superseded closure output is row
  `01a27588-da9c-7408-9b5b-875e6cea6ccd`, published 2026-12-14T17:32:01Z.
- **Live project row.** `01a1d039-0d37-730f-8f8a-2f50e5a0933d` (key `T13`) reads `status: active`,
  version 18, `meta.reopen_decision_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`
  (`docs/evidence/rework/T13/2026-12-16-projects-get.json`); it was reopened 2026-12-16 for the
  output commit-provenance gap pending the shared mechanism #2918. The 2026-12-21 snapshot now
  records commit provenance on all 43 outputs.
- **Acceptance receipt.** `docs/evidence/rework/T13.json` is `verdict: green` (17 checks, 0
  failures; refreshed at the integrated head 2026-12-24: snapshot git sha
  `2389a9f0e0f096227887f3befdd169557f41d6c6`, generated 2026-12-24T06:29:57Z). `python3 -I scripts/check-t13-tool-platform-gate.py --self-test`
  exits 0 at HEAD with 5 clauses, 16 tests, 6 reconciled open-item clauses and 14 reconciled
  tests mapped and bound, plus wire proof `S3_WIRE_PROVEN` `AES256`.
- **Wire proof.** `docs/evidence/rework/T13/s3-wire-proof.json` records `backend: rustfs`,
  `sse: AES256`, `marker: S3_WIRE_PROVEN`, `exit: 0`, commit
  `9eb8bdd4f66dd20ecd69a9a19363c58ad2549680`, recorded 2026-12-22T13:03:10Z, over
  `s3_wire.rs::the_s3_wire_round_trips_over_http_with_sigv4`,
  `s3_wire.rs::the_job_storage_adapter_round_trips_under_the_tenant_prefix` and
  `tool_job_storage.rs::a_job_storage_round_trip_survives_a_new_process`.
- **Issues.** Issue #3133 is recorded `OPEN` with label `status:claimed` at its
  2026-12-21T20:40:30Z registry update in `docs/design/data/issues.json`. The wave-2 delivery
  merge is `6b56c67aa7` (PR #3266, "#3133 wave-2 completion: T13, T1/T2, T18, T20, T6/T7/T14
  and T10").

## Open-item verdicts

| # | Item / sub-item (as recorded in the superseded review) | Verdict | Evidence (file + id) |
|---|---|---|---|
| 1 | `v1-p116-1` (P1) — a missing operation opens a `tool_request` card and binds once published (recorded resolved at commit `68a38449a`) | DISCHARGED | `crates/actions/tests/sop_ingestion.rs::a_missing_operation_opens_a_tool_request_and_binds_once_published` (line 1930; wired `crates/actions/tests/all.rs:797-798`, shard `scripts/ci/shard_packages.py:509`); `docs/evidence/v1-conformance-findings.json` id `v1-p116-1` `resolved_by.commit` `fa0ba44ac` names the same test |
| 2 | `v1-p111-1` (P1) — no production `tool_binding` writer | DISCHARGED | Registered actions `tool_bindings.create` / `update` / `retire` / `list` in `crates/actions/src/toolkits/bindings.rs:178,328,440,507`; `crates/actions/tests/tool_platform.rs::a_registered_binding_writer_creates_the_grant` (line 738); `crates/actions/tests/tool_bindings.rs::the_production_path_writes_a_binding` (line 362, `@verify=TOOL.13`), `::create_then_the_run_sees_the_tool` (line 133); `docs/evidence/v1-conformance-findings.json` id `v1-p111-1` `resolved_by.commit` `fa0ba44ac` |
| 3 | `v1-p1110-1` (P1) — storage round trip falls back to the in-memory store when no endpoint is configured | DISCHARGED | `crates/actions/tests/tool_store.rs::no_endpoint_refuses_instead_of_falling_back_to_memory` (line 17) asserts `StorageError::Unavailable` even with sentinel `CONVEYOR_S3_*` environment credentials and no sealed profile; `crates/actions/src/integrations/objects.rs` `MinioProfile` / `from_profile` has no process-env credential fallback (memory only on an explicit `backend: "memory"` profile, lines 94-99, 174-190); `crates/actions/tests/storage_actions.rs::a_job_object_round_trips_through_the_actions_and_a_cross_tenant_name_is_refused` (line 14); `scripts/check-t13-tool-platform-gate.py` refuses any `CONVEYOR_S3_*` fallback in `storage.rs`/`storage_actions.rs`; `docs/evidence/rework/T13/s3-wire-proof.json`; `docs/evidence/v1-conformance-findings.json` id `v1-p1110-1` `resolved_by.commit` `fa0ba44ac` |
| 4 | A destructive execution path proved only for its refusal | DISCHARGED | `crates/actions/tests/tool_execution_destructive.rs::a_destructive_tool_executes_under_its_gate` (line 16): ungated `secrets.rotate` refused 403 `approval_required`; the same call under an approved gate executes (200, version moves 1 → 2) and writes one `ok` audit row with an actor plus one `refused` row; mapped in the gate's destructive clause alongside `crates/actions/tests/tool_platform.rs::a_destructive_call_without_approvals_is_refused` (line 1144) |
| 5 | The kag-era toolkit and V1 external-action migration recorded but not exercised by a live call | DISCHARGED | Live receipts `docs/evidence/t14/live/2026-11-26/01-probe.json` (`coding` and `retrieval` probe `live`, HTTP 200; retrieval service `strata_rag`, toolkit version 2), `14-call-coding.json` (job `7104f3e6-f814-4f91-a1e0-8a1c6bc30285`, `queued`), `14-call-retrieval.json` (strata_rag answer: `routing.mode_used` `hybrid`, `results` empty, `timings_ms.total` 20); asserted by `crates/actions/tests/toolkit_publish_live.rs::coding_and_kagera_toolkits_publish_with_probes` and `crates/actions/tests/tool_v1_migration.rs::a_v1_external_action_migrates_and_runs_live`; recorded in `docs/evidence/t14/live-gate.md` ("2026-11-26 execution"). Caveat recorded there: the receipts were taken through the branch binary, the deployment URLs for retrieval/scientific were set the same day (#1699), and retrieval returned zero hits because the tenant has no indexed leaves |
| 6a | Sub-feature `v1-w4a-5` (P1) — long operations: `timeout_secs`, pending status, `resume_token` | DISCHARGED | `crates/actions/tests/tool_platform.rs::a_call_over_the_tool_timeout_is_pending_and_resumes` (line 995): 202 `pending` + `resume_token`, `tool_call` row `status: pending` with the token, then resumed completion; `docs/evidence/v1-conformance-findings.json` id `v1-w4a-5` `resolved_by.commit` `fa0ba44ac` |
| 6b | Sub-feature `v1-p111-3` (P1) — redaction unreachable | DISCHARGED | `crates/actions/tests/tool_platform.rs::a_declared_redact_field_is_replaced` (line 605) asserts the declared field becomes `[redacted]`; `crates/actions/src/toolkits/manifest.rs::a_redact_only_change_moves_the_content_hash` (line 937); `docs/evidence/v1-conformance-findings.json` id `v1-p111-3` `resolved_by.commit` `fa0ba44ac` |
| 6c | Sub-feature `v1-p118-2` (P2) — `tool.output_schema` never stored or read | DISCHARGED | `crates/actions/tests/tool_authoring.rs::a_published_tool_carries_its_idempotency_and_output_schema` (line 1122) asserts the published tool row carries a non-null `output_schema` and `idempotency = "required"`; `docs/evidence/v1-conformance-findings.json` id `v1-p118-2` `resolved_by.commit` `2d5590a4a1dddbdb1fb90647d21c85dd78b6f3bc` |
| 6d | Sub-feature `v1-w4a-6` (P1) — no BYO surface | DISCHARGED | `crates/actions/tests/byo_tools.rs::only_the_bound_subset_is_callable_and_each_call_is_audited` (line 436), `::a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped` (line 526); `crates/actions/tests/tool_byo_publication.rs::a_byo_toolkit_publishes_or_is_waived` (line 102, `@verify=TOOL.11`); `crates/actions/tests/tool_authoring.rs::the_publishing_job_cannot_widen_its_own_effect_ceiling` (line 1213); `docs/evidence/v1-conformance-findings.json` id `v1-w4a-6` `resolved_by.commit` `a2ef9194eb2ce10ef99231e128aa66c5cdff9d18` |

No item remains open. The register cards created for the items on 2026-11-24
(`docs/evidence/rework-apply.json`, keys `v1-p111-1:T13` … `v1-w4a-6:T13`) remain historical
rows; the merged evidence above resolves each one.

## Decision

All items carried by the superseded closure review are discharged on merged evidence at
main@2389a9f0e0. The reconciled closure review is `closure-review.md` beside this file.
