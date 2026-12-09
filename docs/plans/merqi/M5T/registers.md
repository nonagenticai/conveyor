---
document: merqi/M5T/registers
version: 1
status: draft
project: M5T
category: project-registers
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# M5T — project registers

The readable registers for the project; the live record is `pm.plan` (WBS and dependencies) and
`changes.request` (changes). A row is a register entry, not an approval. Owners are roles; no
session writes a person's approval.

## Risks

Sources: `tool-estate-spec.md` §7 (platform and licence) and §8 (video), the inception analysis,
and the plan's risk list.

| ID | Risk | Owner | Appetite | Mitigation | Check / review |
|---|---|---|---|---|---|
| R-M5T-01 | widening the `/tts/` and `/asr/` licence tuples to `conveyor` grants speech compute to every conveyor licence | platform owner | low | short-expiry, metered token; incumbents stay primary; revocation is per licence | the prerequisite's own tests; the metrics denies stay first; each licence change |
| R-M5T-02 | path-bound metering bills speech and transcription as conveyor | platform owner | medium | accept for v1 and record it; per-service metering is a follow-on decision | the platform proof; the tranche review |
| R-M5T-03 | ext_authz revocation lag leaves a revoked licence usable | platform owner | low | short expiry; the host's licence gate is the second check | the prerequisite's tests; every licence change |
| R-M5T-04 | the edge's ~100 s first-byte cap fails long synthesis or transcription that works locally | solution-architect | medium | keep long calls on the direct internal path or chunk; the edge exposes health and short calls | the verified path in the spec; a bounded long-input contract test |
| R-M5T-05 | tuple widening weakens an incumbent app's isolation | platform owner | low | add `conveyor` only; keep incumbents primary; keep the metrics denies | the prerequisite review; the live matrix |
| R-M5T-06 | no local video service exists; the live video leg cannot be proven | solution-architect | medium | tenant-supplied external provider; the live leg recorded blocked until a provider is designated | the register row and the contract; the owner decision |
| R-M5T-07 | the video stub is read as a live capability | quality-manager | low | the contract test names the stub; the live leg is blocked in the contract, the review and the issue DoD | every closure and tranche review |
| R-M5T-08 | an external video provider's credentials or egress are not available when a live leg is wanted | platform owner | medium | tenant registers URL plus sealed token; the provider decision is the owner's, not a build claim | the owner decision; the live proof |
| R-M5T-09 | the rolling migration 0157/0158 breaks the two-replica plus `migrate` rollout | delivery sessions | low | compatibility view for the window only; no dual-write; no early drop | the migration ledger and `--check-lock`; the P6 gate |
| R-M5T-10 | a new action's mirrors drift (OpenAPI, MCP, manifest, served-spec lock, design data, counts, provenance) | delivery sessions | low | the full mirror set in the same commit as every action | registry count/name, parity, served-spec lock and coverage gates |
| R-M5T-11 | one action reaches two destinations; metering and credential choice become ambiguous | solution-architect | low | one catalogue row = one destination; `produce.asset` is retired and its phases bind to the existing scraper and media actions (CR-M5T-004) | the catalogue review; the registry test |
| R-M5T-12 | a blueprint gap is hidden as complete | quality-manager | low | `unresolved.json` empty, or every remaining row explicit out-of-v1 with an owner decision | the manifest test; the P8 gate |
| R-M5T-13 | a secret leaks through a response, log or outbox event | delivery sessions | low | write-only credential path; `get` returns `credential_present` only; the event carries no credential | the leak test; `no-private-refs`; the P6/P7 gate |
| R-M5T-14 | `produce.script` keeps sending no credential after the registry lands | delivery sessions | low | the credential order applies to it like every inference caller | the mock-transport precedence test; the P6/P7 gate |
| R-M5T-15 | the frozen programme counts 54/55/53 and the M0 "only M0" assertions red at the seed row | programme-manager | low | update both Rust seed tests and both M0 assertions in the P4 commit | `crates/store/tests/seed_programme.rs` and `seed_runnability.rs`; `merqi_m0_registration.sh` |
| R-M5T-16 | the shared checkout is 167 commits behind and poisons a measurement | programme-manager | low | build only in the lane worktree; compare to `origin/main` | every gate runs at the lane head |
| R-M5T-17 | one huge lane or PR strains the CI budget | programme-manager | medium | slices are commits; preflight is the compile loop; one PR run and its merge, at most one fix run after a red | the lane's CI budget; the S14 gate |
| R-M5T-18 | a blocked live registration call is invented or forced | programme-manager | low | use the sanctioned delivery-unit path; record a blocked auth as blocked | the live row read-back; the issue DoD |
| R-M5T-19 | a private host, slug or credential reaches the public tree | quality-manager | low | service keys, environment variables and verified public routes only | `scripts/ci/no-private-refs.sh` at every commit |
| R-M5T-20 | the SAFe fixpoint reds late, or a session signs a contract or compliance row | quality-manager | low | publish → build-docs → publish → re-audit; the Board/owner signs, never a session | `generate-standards.py --check`; the audit; the Phase-G review |
| R-M5T-21 | `produce.render` is deferred, so P7 closes without the render primitive and a reader mistakes the gap for complete | quality-manager | low | P7's DoD names the deferral; M5V (#1749, D11) owns the render/edit primitive; the render phases use the existing `media.*` kinds | the P7 gate; the M5V issue's acceptance |

## Issues

| ID | Issue | Raised | Owner | Status |
|---|---|---|---|---|
| I-M5T-01 | #1725 must carry the unit contract and pass `board.py --contract` and `--dor`; not re-run in this session | 2026-12-06 | programme-manager | open — the acceptance is the two board commands at exit 0 |
| I-M5T-02 | the M5T delivery contract is not live | 2026-12-06 | programme-architect | closed — delivery contract `01a25038-232f-7a77-8011-d7aef90d4267` live and approved 2026-12-07 by `conveyor-approver` under the standing delegation; superseded 2026-12-08 by `01a25730-263d-7575-965f-363c6d85a716` under CR-M5T-006 (I-M5T-08) |
| I-M5T-03 | the platform prerequisite (licence tuples, ingress forward rules, route registry) is not applied | 2026-12-06 | platform owner | closed — the change sets merged (gitops #5600/#5601, license-authz #20) and the live proof passes at 2026-12-07: health 200, TTS POST 200, ASR POST 200 after asr_backend#9 |
| I-M5T-04 | no external video provider is designated for a live leg | 2026-12-06 | owner | blocked — the owner decision; the stub contract test proceeds independently |
| I-M5T-05 | M5T is not yet in the seed programme rows or the live `development_projects` record | 2026-12-06 | programme-manager | closed — seed 55 projects / 56 created / 54 boards; live `development_project` `01a24d64-a627-7d4b-a092-2e45aa35fc85` (P4) |
| I-M5T-06 | no pull request exists for the unit | 2026-12-06 | programme-manager | expected — one PR at P9, `Closes #1725` |
| I-M5T-07 | the approved SoAW and delivery-contract bodies cite the pre-renumber migration numbers (0150/0151); the lane files and documents are corrected to 0151/0152 | 2026-12-07 | owner | closed — the owner accepted the renumbering as an implementation-level change (CR-M5T-005, 2026-12-07); no new contract version |
| I-M5T-08 | the second migration renumber (0151/0152 → 0156/0157) changes what the approved contract bodies cite | 2026-12-07 | owner | closed — delivery contract `01a25730-263d-7575-965f-363c6d85a716` (approval `01a25730-52e1-7c57-8f6e-ee6ad66d5f07`) approved 2026-12-08 by `conveyor-approver` under the standing delegation; it supersedes `01a25038-232f-7a77-8011-d7aef90d4267` (CR-M5T-006) |
| I-M5T-09 | the third migration renumber (0156/0157 → 0157/0158) after main's `0156_review_item` | 2026-12-09 | owner | recorded — CR-M5T-007; files and documents corrected; the approved bodies' pre-change citations remain immutable |

## Assumptions

| ID | Assumption | Validation |
|---|---|---|
| A-M5T-01 | the licences service is the only mint, and the `conveyor` app seed exists in it | the mint chain in the spec §7; a missing seed is recorded blocked |
| A-M5T-02 | the platform hints are verified for `image_gen`, `tts`, `asr` and `laya`, and none for `video_gen` | the spec §2; the live routes |
| A-M5T-03 | one URL and one token per service per tenant is sufficient for v1 | D10 and the spec §2; a commercial multi-provider registry is out of scope |
| A-M5T-04 | the sixteen blueprints resolve with the catalogue actions and the explicit out-of-v1 rule | the manifest test; the P8 gate |
| A-M5T-05 | the lane worktree at the measured base is the build and measurement base | repo root and `origin/main` comparisons at every gate |
| A-M5T-06 | the existing reqwest/serde dependency set suffices (Layout A) | `cargo metadata --locked`; the preflight |
| A-M5T-07 | a local stub is sufficient to prove the video transport's contract | the stub test; the live leg stays blocked |

## Dependencies

| ID | Dependency | Type | Owner | Status |
|---|---|---|---|---|
| D-M5T-01 | the platform prerequisite: licence tuples for `/tts/` and `/asr/`, the ingress forward rules, the route registry rows | blocked-by (external) | platform owner | closed — compliance F11 met at S13; I-M5T-03: change sets merged, live proof 2026-12-07 (health 200, TTS POST 200, ASR POST 200) |
| D-M5T-02 | the conveyor-tenant licence mint (app `conveyor`) | blocked-by (external) | platform owner | closed — compliance F11 met at S13: TTS/ASR POST 200 with the conveyor-tenant token; licence `5e09439c-a817-4aad-965e-4ce7eb1b653b` active (I-M5T-03) |
| D-M5T-03 | the live, approved M5T delivery contract | blocked-by (governance) | Architecture Board / owner | closed — compliance F15; the live contract is `01a25730-263d-7575-965f-363c6d85a716` (approval `01a25730-52e1-7c57-8f6e-ee6ad66d5f07`, approved 2026-12-08), superseding `01a25038-232f-7a77-8011-d7aef90d4267` |
| D-M5T-04 | M2, the live platform contract | related — gates M5A–M5C only, not M5T | programme-architect | open |
| D-M5T-05 | #1290, the programme parent and tranche 15 | related | programme-manager | open (parent) |
| D-M5T-06 | migrations head 0149, the expand/contract starting point | delivered at the baseline | delivery sessions | delivered |
| D-M5T-07 | the registry, count and served-spec lock files | sequence (internal) — every action slice moves them | programme-manager | inherent |

## Benefits

| ID | Benefit | Profile | Baseline | Status |
|---|---|---|---|---|
| B-M5T-01 | enabling: tenants can register their own content services and run the sixteen blueprints end to end | enabling only — M1 measures any candidate baseline | `value: null` — unmeasured, never zero | draft |
| B-M5T-02 | enabling: one destination and credential model replaces the inference-only special case | enabling only — measured with B-M5T-01 | `value: null` — unmeasured | draft |

The project claims no direct benefit realisation; the BCM owns the measurement and M1 the
candidate baselines.

## Changes

| ID | Change | Decision | Date |
|---|---|---|---|
| C-M5T-01 | D10 recorded: build the tool estate now as a full SAFe project; per-tenant service credentials; video and website in v1 | owner direction; P1 (`5f4a705f2`) | 2026-12-06 |
| C-M5T-02 | D7's video exclusion amended in part: `video_gen` registrable and `media.generate_video` delivered | M5T-ADR-003 | 2026-12-06 |
| C-M5T-03 | D6's implementation gate superseded in part, for M5T only; M5A–M5C remain gated by M2 | D10; M5T-ADR-001 | 2026-12-06 |
| C-M5T-04 | the unit contract rewrite: the old docs-only P1–P4 is superseded by the nine-part work package | #1725; S0 | 2026-12-06 |
| C-M5T-05 | baseline v1 (this set) | approved (owner, 2026-12-07) — `baseline.md` v1, CR-M5T-003 | 2026-12-07 |
| C-M5T-06 | the platform prerequisite is recorded as an external dependency, not absorbed into the conveyor diff | M5T-ADR-002 | 2026-12-06 |

## Decisions

The decision register is [adr-register.md](adr-register.md): D2, D6 (superseded in part), D7
(amended in part), D8, D9, D10, ADR 0007 and M5T-ADR-001/002/003. This register records their
effect on scope, risk and change; the decision text and status live there.

## Links

- Unit: #1725; programme parent #1290
- WBS: [wbs.md](wbs.md)
- Baseline: [baseline.md](baseline.md)
- Change control: [change-control.md](change-control.md)
- Delivery contract: [delivery-contract.md](delivery-contract.md)
- Compliance review: [compliance-review.md](compliance-review.md)
- Design: [tool-estate-spec.md](tool-estate-spec.md)
