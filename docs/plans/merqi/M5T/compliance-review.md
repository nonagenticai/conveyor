---
document: merqi/M5T/compliance-review
version: 1
status: draft
project: M5T
category: compliance-review
phase: G
owner: programme-architect
reviewer: Architecture Board
review_date: 2027-01-15
---

# M5T — compliance review

Status: Phase G review, prepared 2026-12-06 and updated 2026-12-07. The subject is the live
delivery contract `01a25038-232f-7a77-8011-d7aef90d4267` (approved 2026-12-07). The relationship
below is **proposed**: the live `architecture.reviews_record` row is written after the S14 gate
runs at the final head, so until that row exists this document decides no level. The Board or the
owner signs; no session signs a compliance row. The evidence cited here is the lane head and the
named gate at that head; a row that has not run is `pending`, never `met`.

## Relationship

**Proposed: `compliant`** (to be recorded after the S14 gate). The design and the built artefacts
implement the governing decisions (D2, D10, ADR 0007) without deviating; every pre-merge
commitment (C1–C8, including the live platform proof at 2026-12-07) is evidenced at the lane
head. C9's PR/merge is the unit's closure instrument: the lane gate and the contract check run at
the head, the one PR opens with this review, and the merge is recorded as the delivery's next
item — never claimed early.

The recorded relationship is exactly one of `irrelevant`, `consistent`, `compliant`,
`conformant`, `fully_conformant` or `non_conformant`, recorded by `architecture.reviews_record`
against the live delivery contract `01a25038-232f-7a77-8011-d7aef90d4267` (#395;
programme-architect skill).

## Findings

| # | Requirement (source) | Artefact | Evidence | Status |
|---|---|---|---|---|
| F1 | Every content job is a project or work package; tools are registered actions; blueprints are data; procedures and knowledge are rows (D2) | `tool-estate-spec.md` §1, §3 | the catalogue adds actions only; no orchestrator, scheduler or Studio surface is designed | met at design |
| F2 | The tool code is implemented now as a full SAFe project; video and website in v1 (D10) | `adr-register.md` D10; `wbs.md` P1–P9 | the P1 decision files committed (`5f4a705f2`); this artefact set | met at design |
| F3 | D6's implementation gate is superseded for M5T only; M5A–M5C remain gated by M2 (D6/D8/D10) | `statement-of-architecture-work.md` Assignment; plan out-of-scope | no M5A/B/C flow code is in the M5T diff | met at design |
| F4 | D7's video exclusion is amended in part and recorded, never widened silently | `adr-register.md` M5T-ADR-003; `tool-estate-spec.md` §8 | the ADR names its replacement; the live leg is blocked | met at design |
| F5 | Model servers stay remote HTTP hosts; conveyor owns the client and compose code (ADR 0007) | `tool-estate-spec.md` §4; M5T-ADR-001 | Layout A: no new crate, no vendor SDK, no Python service | met at design |
| F6 | One row per `(tenant, service)`; RLS enabled and forced; no dual-write; no second secret store | `tool-estate-spec.md` §5 | migrations 0151/0152, the store and the RLS/store tests are committed (`079eab4dd`, `1054ffb86`); the merged registry test is 18/18 | met at P6 |
| F7 | Destination precedence tenant row → `CONVEYOR_EXTERNAL_<SERVICE>_URL` → `unconfigured`; credential order alias → tenant token → action secret → none | `tool-estate-spec.md` §2 | the mock-transport precedence test (`service_endpoint_engine.rs`, 6/6) and the `produce.script` credential fix are committed (`079eab4dd`) | met at P6 |
| F8 | One action = one destination; `produce.asset` splits into ingest and search | `tool-estate-spec.md` §3 | registry 779 = 747 internal + 32 external at the S14 merge; the names are the registry test's | met at P8 |
| F9 | Outbound HTTP only in an allowlisted transport; every other actions file is `reqwest::`-free | `tool-estate-spec.md` §4; `crates/api/tests/externals_declared.rs`; `scripts/check-egress.py` | `video.rs` is the one new named transport, named in both allowlists; `check-egress` green | met at P8 |
| F10 | The 20 unresolved blueprint phases resolve to registered actions or an explicit out-of-v1 row with an owner decision | `tool-estate-spec.md` §6; `crates/produce/blueprints/unresolved.json` | `unresolved.json` is empty; every blueprint phase resolves | met at P8 |
| F11 | The platform prerequisite is recorded and verified, never absorbed into the conveyor diff | `tool-estate-spec.md` §7; `registers.md` D-M5T-1 | `GET /tts/health` and `/asr/health` 200; TTS POST 200 (WAV); ASR POST 200 (whisper transcript) with the conveyor-tenant token at 2026-12-07, after the Authorization-first host fix in asr_backend#9 | met at S13 |
| F12 | No fake video pass: the contract test uses a local stub; the live leg is recorded blocked | `tool-estate-spec.md` §8 | `video_contract` is green (stub submit/poll, bearer on every leg, stored video/mp4, typed timeout); the live leg is recorded blocked in the contract and the registers | transport met; live leg blocked |
| F13 | Secrets are write-only; the URL may be shown; no credential in a response, log or event | `tool-estate-spec.md` §2, §5 | the registration tests assert the credential is never returned or outboxed (`service_endpoint_registration.rs`, 6/6) | met at P6 |
| F14 | The public tree carries no private hostname, repository slug or credential | `scripts/ci/no-private-refs.sh` | green at the head (16667 files, 45 allowlisted) | met |
| F15 | The delivery contract is live and approved by a distinct approver before the design gate and this review | `delivery-contract.md` | delivery contract `01a25038-232f-7a77-8011-d7aef90d4267` live and approved 2026-12-07 by `conveyor-approver` under the standing delegation | met at S13 |
| F16 | The measured baseline is recorded, not asserted | `baseline.md` | `origin/main@d8bb574bb`, 2026-12-06, with the frozen counts and migration head | met |
| F17 | A post-approval change is recorded, never silent | `change-control.md` CR-M5T-005; `registers.md` I-M5T-07 | the S14 migration renumbering (0150/0151 → 0151/0152 after main's 0150) is accepted by the owner as an implementation-level change; the approved bodies' references are pre-change snapshots; no new contract version | met (owner, 2026-12-07) |

## Waivers

No waiver is requested. An accepted deviation would need the accepting asset owner, the reason,
the cost and the risk, and a reassessment date; a row without those is refused, not filled by a
session.

The video live leg is **not** a waiver: it is a recorded scope limitation in the delivery
contract and a register row (R-M5T-06), with the owner decision outstanding. The platform
prerequisite is not a waiver either: it is an external dependency with its own acceptance checks.

## Decision

**`pending` — the Board or the owner decides; no session signature exists in this document.**

The level can be recorded only when all of the following hold:

1. The M5T delivery contract is live and approved by a distinct approver, and its body is
   immutable.
2. Every contract commitment's acceptance command is green at the then-current lane head, and the
   evidence table in `delivery-contract.md` cites command, result and head SHA.
3. The platform prerequisite is verified by its own live checks (health 200 on `/tts/` and
   `/asr/`; a token-scoped POST 200), or its blocked state is explicitly accepted by the owner.
4. The video live leg is recorded blocked, never claimed; the stub contract test is green.
5. `scripts/ci/no-private-refs.sh` is green at the head.

The decision records the decider and the date; until then the relationship stays `pending` and
the design gate stays closed.
