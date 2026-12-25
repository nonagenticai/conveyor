---
document: merqi/M5T/delivery-contract
version: 1
status: draft
project: M5T
category: delivery-contract
phase: F
plateau: HLD + capability
owner: solution-architect
reviewer: Architecture Board
review_date: 2027-01-15
---

# M5T — delivery contract (request)

Status: **live and approved 2026-12-08** — `01a25730-263d-7575-965f-363c6d85a716`, version 2,
by the distinct `conveyor-approver` seat under the standing delegation. This version supersedes
`01a25038-232f-7a77-8011-d7aef90d4267` (approved 2026-12-07) under CR-M5T-006: C6 cites the final
migrations 0157/0158 and the delivered 805-action set. This is the body that was requested with
`architecture.contracts_request` and approved by the Board's decision; the live row is the
record, and an approved body is immutable (a change is a new version). The commitments below are
accepted only by their named instrument at the delivery head.

## Commitments

| # | Commitment | Acceptance command (or the gate that carries it) | Evidence | Status |
|---|---|---|---|---|
| C1 | D10, the D7/D8 amendments and the M5T ADR register are recorded | `python3 scripts/generate-standards.py --check-category adr-register` | the decision files; `adr-register.md`; commit `5f4a705f2` | met (P1) |
| C2 | The design set is complete: brief, inception and architecture analyses, the tool-estate spec, the typed UML artefacts and render, the SoAW | `python3 -I scripts/model-artefacts.py --check --project M5T` then `--verify`; `python3 docs/design/scripts/build-docs.py --check` | `docs/plans/merqi/M5T/`; `docs/architecture/m5t/`; commit `178343bc4`; the authored check is green; the live apply (46 writes/35 reads) and `--verify` are green at the lane head (evidence `docs/evidence/asset-authoring/m5t/20261207T103801Z`) | met at P3: authored `--check` and live `--verify` both green; the model repair removed a self-message the action refuses |
| C3 | The governance set is complete: this contract request, the Phase-G review, the WBS, the baseline, the registers and change control | `python3 -I scripts/check-output-standard.py`; `bash docs/design/scripts/publish-standards.sh --check` | this document set; commit `6b5069f34`; the live `architecture.contracts_get` read-back is pending the signature | met: the SoAW (`01a25012-a693-774d-b5e4-13c7921f1ce0`) and this delivery contract (`01a25038-232f-7a77-8011-d7aef90d4267`) are live and approved 2026-12-07 by `conveyor-approver` under the standing delegation |
| C4 | M5T is registered: seed row, live `development_projects` row, dossier/playbook/index, design pack | `bash scripts/ci/tests/merqi_m0_registration.sh`; `bash scripts/ci/build-design-pack.sh && node docs/design/scripts/check-coverage.cjs`; the live row read-back | seed commit `6d76d23d8` (55/56/54; merqi test 10/10); live project `01a24d64-a627-7d4b-a092-2e45aa35fc85`; coverage 55 projects, 49 actions | met at P4 |
| C5 | The platform prerequisite is verified, not absorbed: `/tts/` and `/asr/` exposed and licence-bound to `conveyor`, the conveyor-tenant licence minted | `GET https://api.nonagentic.ai/tts/health` = 200 and `/asr/health` = 200; a POST with the conveyor-tenant token = 200 | the two estate change sets; the register D-M5T-01; the live checks at 2026-12-07: `/tts/health` and `/asr/health` 200, TTS POST 200 (WAV), ASR POST 200 (whisper transcript, after the Authorization-first host fix in asr_backend#9); the old conveyor licence `01a1dffb-…` and its tokens were revoked in the owner-approved reset and the new licence `5e09439c-a817-4aad-965e-4ce7eb1b653b` is active with `tts.token`/`asr.token`/`licence.token` sealed at v2 | met at S13 |
| C6 | The tenant service endpoint registry is delivered: migrations 0157/0158 (`0157_tenant_service_endpoint`, `0158_drop_tenant_inference_view`), the store, the vocabulary, the four `service_endpoint.*` actions, the engine precedence, the `produce.script` credential fix, the `/settings/services` e2e; the delivered action set is 805 = 768 internal + 37 external | the lane's GitHub-hosted preflight: store, action and RLS tests, the migration ledger and `--check-lock`, the settings e2e; `bash scripts/ci/gate-affected.sh` | commits `079eab4dd`/`1054ffb86`; the renumber `dd802af83a`; the registry mirrors regenerated at 805 = 768 internal + 37 external (`9df2b0b5ae`); registry 18/18, engine 6/6, registration 6/6, API 1/1; egress green; the affected gate exit 0 | met at P6 (Rust); the settings e2e runs in the PR's web CI; the served-spec lock check is green at the lane head |
| C7 | The production and delivery tools are registered with the full mirror set: `produce.brief`, `storyboard`, `still`, `qc`, `deliver`, `produce.redesign`, `analyse.inspect`, `analyse.assess`, `analyse.extract_frames`; the asset phases bind to the existing `webscraper.scrape_bulk` and `media_discovery.search`; `produce.render` is deferred to M5V (#1749, CR-M5T-004) | the lane preflight: registry count/name tests, the phase-manifest test, the QC test, `parity_http_mcp`, the served-spec lock | the catalogue in `tool-estate-spec.md` §3; the mirror commits | met at P8: registry 779 = 747 internal + 32 external at the S14 merge (main's `media.generate_svg` included); `produce_phases` and `parity_http_mcp` green |
| C8 | The video transport is delivered as one named submit/poll transport and proven by a stub contract test; the live leg is recorded **blocked** until a provider or service is designated | the stub contract test; the manifest test asserting `unresolved.json` empty; `scripts/check-egress.py` | `crates/actions/src/integrations/video.rs`; the stub test; the blocked live leg in this contract and the registers | transport met (`video_contract` green); the live leg is recorded **blocked** — no provider designated |
| C9 | The lane's full gate is green and one PR closes the unit | `bash scripts/ci/gate-affected.sh`; `python3 scripts/ci/board.py --contract 1725`; the PR's CI and its merge; `Closes #1725` | the verification table in #1725; the PR body's per-scenario evidence | pending — P9 |

Standing commitments carried by every part: Layout A (no new crate, vendor SDK, Python service
or external repository); ADR 0007 (remote model hosts, conveyor owns the client); one action =
one destination; the full mirror set in one commit; secrets write-only; no private reference in
the public tree; w2v is a reference only, with no edit and no runtime dependency; M5A–M5C are not
built here.

## Compliance method

1. **Subject.** The Phase-G review is against the live, approved delivery contract — never the
   SoAW and never this draft (#395; programme-architect skill).
2. **Evidence.** Each commitment is evidenced by its command or gate, the result, and the lane
   head SHA at which it ran. A result without a recorded run is `not measured`, never a pass.
3. **Level.** `architecture.reviews_record` records exactly one of `irrelevant`, `consistent`,
   `compliant`, `conformant`, `fully_conformant` or `non_conformant`, with the evidence refs. The
   readable review is [compliance-review.md](compliance-review.md); its current decision is
   `pending`.
4. **Deviations.** A deviation is rejected, mitigated or waived. A waiver needs the accepting
   asset owner, the reason, the cost and risk, and the reassessment date; a session fills none of
   those. The video live leg is a recorded scope limitation, not a waiver; the platform
   prerequisite is an external dependency with its own checks, not a waiver.
5. **Independence.** The builder does not certify its own live or end-to-end part; a fresh
   verifier accepts it. The compliance level is signed by the Board/owner, never the requester.
6. **Re-open.** A change after approval is a new contract version (`change-control.md`) and
   re-opens the design gate and the Phase-G review.

## Approval

**Approved 2026-12-08** — the Board's decision and the distinct approver's signature are read back
in the table below; no session signs a contract. The approver acted under the published standing
delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` on the owner's 2026-12-07 CR-M5T-006
authorisation.

| Slot | Content |
|---|---|
| Request | `architecture.contracts_request` with project M5T, kind `delivery_contract`, phase F, the title and this body; read back with `architecture.contracts_get` |
| Board decision | `architecture.board_decide` with the evidence and a published `delegation_ref`; the Board decides, the session never records the decision |
| Signature | `architecture.contracts_approve` by a **distinct approver** — never the requester, never a claimed human |
| Contract id | `01a25730-263d-7575-965f-363c6d85a716` (approval `01a25730-52e1-7c57-8f6e-ee6ad66d5f07`) |
| Supersedes | `01a25038-232f-7a77-8011-d7aef90d4267` (approved 2026-12-07), under CR-M5T-006 |
| Version | 2 (row version at approval; the initial contract) |
| Approval date | 2026-12-08T19:45:35Z |
| Approver | `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), under the standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` |
| Conditions | the platform prerequisite C5 verified or its blocked state explicitly accepted; the video live leg recorded blocked; no private reference; the evidence table complete at the delivery head |

The platform prerequisite is a dependency of this contract, not of the conveyor diff: C5's
failure blocks the live proof, not the design, and it is tracked as D-M5T-01 in
[registers.md](registers.md). An approved body is immutable; a change is a new version and
re-opens the gate.

## Links

- Compliance review: [compliance-review.md](compliance-review.md)
- Baseline: [baseline.md](baseline.md)
- WBS: [wbs.md](wbs.md)
- Registers: [registers.md](registers.md)
- Change control: [change-control.md](change-control.md)
- SoAW: [statement-of-architecture-work.md](statement-of-architecture-work.md)
- Design: [tool-estate-spec.md](tool-estate-spec.md)
- Unit: #1725
