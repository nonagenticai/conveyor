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

Status: **`pending #1725`**. This is the body prepared for `architecture.contracts_request` with
kind `delivery_contract`; it is not a live contract and it is not approved. The Board or the
owner decides, and a distinct approver signs; no session signs a contract. Until the live row
exists, the design gate and the Phase-G compliance review stay closed (#395; programme-architect
skill). The commitments below are accepted only by their named instrument at the delivery head.

## Commitments

| # | Commitment | Acceptance command (or the gate that carries it) | Evidence | Status |
|---|---|---|---|---|
| C1 | D10, the D7/D8 amendments and the M5T ADR register are recorded | `python3 scripts/generate-standards.py --check-category adr-register` | the decision files; `adr-register.md`; commit `5f4a705f2` | met (P1) |
| C2 | The design set is complete: brief, inception and architecture analyses, the tool-estate spec, the typed UML artefacts and render, the SoAW | `python3 -I scripts/model-artefacts.py --check --project M5T` then `--verify`; `python3 docs/design/scripts/build-docs.py --check` | `docs/plans/merqi/M5T/`; `docs/architecture/m5t/` | pending — S3 commit |
| C3 | The governance set is complete: this contract request, the Phase-G review, the WBS, the baseline, the registers and change control | `python3 -I scripts/check-output-standard.py`; `bash scripts/ci/publish-standards.sh --check` | this document set; the live `architecture.contracts_get` read-back is pending the signature | pending — S4 commit |
| C4 | M5T is registered: seed row, live `development_projects` row, dossier/playbook/index, design pack | `bash scripts/ci/tests/merqi_m0_registration.sh`; `bash scripts/ci/build-design-pack.sh && node docs/design/scripts/check-coverage.cjs`; the live row read-back | the seed and live rows; the design pack | pending — P4 |
| C5 | The platform prerequisite is verified, not absorbed: `/tts/` and `/asr/` exposed and licence-bound to `conveyor`, the conveyor-tenant licence minted | `GET https://api.nonagentic.ai/tts/health` = 200 and `/asr/health` = 200; a POST with the conveyor-tenant token = 200 | the two estate change sets; the register D-M5T-01; the live checks | pending — external prerequisite |
| C6 | The tenant service endpoint registry is delivered: migrations 0144/0145, the store, the vocabulary, the four `service_endpoint.*` actions, the engine precedence, the `produce.script` credential fix, the `/settings/services` e2e | the lane's GitHub-hosted preflight: store, action and RLS tests, the migration ledger and `--check-lock`, the settings e2e; `bash scripts/ci/gate-affected.sh` | the migrations, store and action files; the test results | pending — P6/P7 |
| C7 | The production and delivery tools are registered with the full mirror set: `produce.brief`, `storyboard`, `still`, `source_ingest`, `asset_search`, `qc`, `render`, `deliver`, `produce.redesign`, `analyse.inspect`, `analyse.assess`, `analyse.extract_frames` | the lane preflight: registry count/name tests, the phase-manifest test, the QC test, `parity_http_mcp`, the served-spec lock | the catalogue in `tool-estate-spec.md` §3; the mirror commits | pending — P7/P8 |
| C8 | The video transport is delivered as one named submit/poll transport and proven by a stub contract test; the live leg is recorded **blocked** until a provider or service is designated | the stub contract test; the manifest test asserting `unresolved.json` empty; `scripts/check-egress.py` | `crates/actions/src/integrations/video.rs`; the stub test; the blocked live leg in this contract and the registers | pending (transport) / blocked (live leg) |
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

**`pending #1725` — the Board or the owner signs; no session signature exists in this document.**

| Slot | Content |
|---|---|
| Request | `architecture.contracts_request` with project M5T, kind `delivery_contract`, phase F, the title and this body; read back with `architecture.contracts_get` |
| Board decision | `architecture.board_decide` with the evidence and a published `delegation_ref`; the Board decides, the session never records the decision |
| Signature | `architecture.contracts_approve` by a **distinct approver** — never the requester, never a claimed human |
| Contract id | *not recorded — pending* |
| Version | *not recorded — pending* |
| Approval date | *not recorded — pending* |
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
