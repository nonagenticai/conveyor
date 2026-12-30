> Live issue: #2941 — the live GitHub issue body is authoritative; this file preserves the design baseline.

## Goal
Register the CONTENT project row and land the channel-neutral content contract — the `/2` spec with legacy `/1`, the content brief, the evidence ledger with superseding corrections, and benchmark/leaderboard records — so the rest of the queue builds on one validated contract.

## Plan / audit source
- Plan: `docs/plans/content-production.md` § Requirements R1–R6, R19; § Target design § Shared content core; § Milestones M1.
- Inception: `docs/plans/inception/CONTENT/00-project-brief.md`, `01-inception-analysis.md`, `02-architecture-design.md` § Requirements, § Aggregates, tables and actions (I1–I5), § Decisions AD1, AD2, AD8, AD10, AD12.
- Queue: `docs/plans/content-production/issue-map.md` (design lane) — WP1 absorbs U1, U2, U8, U9 and REG1.
- Design issue: #2914 (closed by merged design PR #2927); live issue: #2941. This file preserves the design baseline; the live issue body is authoritative.

## Programme
| Field | Value |
|---|---|
| Tranche | 0 (registered in tranche 0; design #2914 / PR #2927) |
| Brief | `docs/plans/inception/CONTENT/00-project-brief.md` and `docs/plans/content-production.md` |
| ADM phase/plateau | A · PSA/HLD — registers the CONTENT row and defines the spec, evidence and benchmark contracts (AD1, AD2, AD10) |
| Benefits | enabling — closes the gap that no channel-neutral content spec, evidence ledger or benchmark contract exists; enables CONTENT.1–CONTENT.3 and CONTENT.12 |

## Claim
| Field | Value |
|---|---|
| Branch | — |
| HEAD | — |
| Session | — |
| Updated | — |
| Adopted-from | — |

## References
| Kind | Reference | Resolves at |
|---|---|---|
| Plan | `docs/plans/content-production.md` § Requirements | main@ea4b8d2f7b (design PR #2927 merged) |
| Architecture | `docs/plans/inception/CONTENT/02-architecture-design.md` § Aggregates, tables and actions | main@ea4b8d2f7b (design PR #2927 merged) |
| Register | `docs/architecture/content/manifest.json` | main@ea4b8d2f7b (design PR #2927 merged) |
| Issue map | `docs/plans/content-production/issue-map.md` | main@ea4b8d2f7b (design PR #2927 merged) |
| Code | `crates/actions/src/site/page_spec.rs:PAGE_SPEC_SCHEMA`, `prepare_page_spec_tx` | main@ea4b8d2f7b |
| Code | `crates/actions/src/documents/actions.rs` (documents compose/update hook) | main@ea4b8d2f7b |
| Action | `documents.create`, `documents.compose`, `documents.update`, `documents.publish`, `documents.revision_get`, `documents.revision_list`, `documents.revision_restore` | main@ea4b8d2f7b (`docs/design/data/actions.json`) |
| Action | `research.repo_read`, `research.repo_snapshot`, `research.web_capture` | main@ea4b8d2f7b (`docs/design/data/actions.json`) |
| Module | `crates/actions/src/integrations/github.rs` (pinned reads) | main@ea4b8d2f7b |
| Module | `crates/domain/src/benchmark/mcnemar.rs`, `crates/domain/src/eval/climb.rs` | main@ea4b8d2f7b |
| Data | `seed/programme.json` (71 projects), `seed/programme-definition.json` | main@ea4b8d2f7b |
| Test | `crates/actions/tests/w1.rs::w1_brief_drafts_versioned_page_spec` | main@ea4b8d2f7b |
| Test | `crates/store/tests/seed_programme.rs::seed_programme_is_idempotent` | main@ea4b8d2f7b |
| Script | `scripts/build-coverage.py`, `docs/design/scripts/check-coverage.cjs` | main@ea4b8d2f7b |
| Test | `crates/actions/tests/content_spec.rs::spec_v2_and_legacy_v1`, `content_evidence.rs::ledger_trace_and_supersedes`, `content_benchmarks.rs::leaderboard_snapshot_official_rank_false` | to create (this WP) |
| Issue | #2914 | closed (PR #2927) |
| Issue | #2941 | live (this issue) |
| Issue | #1290 | open |
| Issue | #2484, #2439 | open |
| Issue | #2652, #2779 | closed |

## Baseline
- Code: `main@ea4b8d2f7b13cbe41121376be05b175c78f43eb6`, measured 2026-12-16.
- Design docs resolve at main@ea4b8d2f7b (design PR #2927 merged); re-pin this baseline and the doc blob shas to the design merge sha when this issue is created after #2914 merges.
- Register at baseline: `seed/programme.json` carries 71 projects and no `CONTENT` row; counts are pinned in `crates/actions/tests/programme_refresh.rs`, `crates/store/src/seed_programme.rs`, `crates/store/tests/seed_programme.rs` and `crates/store/tests/seed_runnability.rs`.

## Current state (measured)
| Part | State | Evidence |
|---|---|---|
| P1 CONTENT row registration | ABSENT | `seed/programme.json` has 71 projects and no `CONTENT`; coverage data carries no CONTENT entry |
| P2 content spec `/2` and brief | PARTIAL | `site.page_spec/1` hook exists (`crates/actions/src/site/page_spec.rs:PAGE_SPEC_SCHEMA`); `site.page_spec/2` and `content.content_brief/1` are absent from `docs/design/data/actions.json` |
| P3 evidence ledger, ingest and corrections | ABSENT | no `content.evidence_ingest`, `content.evidence_revise` or `content.evidence_ledger/1` in `docs/design/data/actions.json` |
| P4 benchmark and leaderboard records | PARTIAL | paired statistics exist in `crates/domain/src/benchmark/mcnemar.rs` and `crates/domain/src/eval/climb.rs`; `content.benchmark_record` and `content.leaderboard_snapshot` are absent |

## User story
As a tenant content owner, I want one validated content contract that pins every claim to evidence and normalises benchmarks without official-rank overclaim, so that every channel can build on checked, provable content instead of parallel specs and unverified numbers.

## Parts and acceptance criteria

### P1 — Register the proposed CONTENT row and records
Source: `docs/plans/content-production.md` § Ownership and adoption; unit REG1; requirement R19.
Requirement: register the proposed CONTENT row in the programme seed with pinned counts, coverage entry, plan index, inception README entry and an open first unit, keeping channel specifics on the existing rows and creating no umbrella merqi row.

```gherkin
Feature: the proposed CONTENT project is registered with pinned counts and an open unit

  @verify=contentwp1.1
  Scenario: the CONTENT row lands with pinned counts and an open unit
    Given the live register at baseline with 71 projects and no CONTENT row
    When the first build unit adds the CONTENT row and updates the pinned counts, coverage entry and plan index
    Then seed/programme.json carries CONTENT and the four pinned count tests expect 72 projects
    And scripts/build-coverage.py carries the planned CONTENT entry and coverage reports an open unit for the non-built project
    And no umbrella merqi row exists and channel specifics remain on W1, BLOG-PROGRAMME, M5A, M5T, M5V, M4 and M8
```

Verify: `crates/store/tests/seed_programme.rs::content_project_registered` — contentwp1.1 (to create in this WP)

### P2 — Content spec `/2`, content brief and legacy `/1`
Source: `docs/plans/content-production.md` § Target design § Content spec and brief; unit U1; requirements R1–R2.
Requirement: extend the W1 page spec to proposed schema `site.page_spec/2` with closed typed blocks, channel and target refs, server-owned tenant and review status and typed 422 refusals, keeping `/1` readable and updatable and adding the `content.content_brief/1` document format.

```gherkin
Feature: the channel-neutral content spec at /2 with legacy /1 and the content brief

  @verify=contentwp1.2
  Scenario: a /2 content spec stores typed blocks and /1 stays legacy
    Given a W1 page spec document at schema site.page_spec/1
    When a content spec draft is composed at site.page_spec/2 with a channel, target and closed typed blocks
    Then it stores schema /2 in documents.meta.page_spec with server-owned tenant and review_status
    And every referenced brief, evidence, figure and asset document is active in the same tenant
    And /1 documents remain readable and updatable through prepare_page_spec_tx
    And an unknown block kind, raw HTML, duplicate block id, unsafe URL or missing asset reference is refused with a typed 422

  @verify=contentwp1.3
  Scenario: a content brief names channel, audience and claims
    Given a tenant document composed as content.content_brief/1
    When the brief names channel, audience, goals, claims, caveats, i18n policy and target binding
    Then the brief is stored as an active tenant document and referenced from the spec by brief.document_id
    And a brief missing channel, audience, claims or the i18n policy is refused with a typed validation error
```

Verify: `crates/actions/tests/content_spec.rs::spec_v2_and_legacy_v1` — contentwp1.2 (to create in this WP)
Verify: `crates/actions/tests/content_spec.rs::content_brief_document` — contentwp1.3 (to create in this WP)

### P3 — Evidence ledger, ingest, grounding audit and corrections
Source: `docs/plans/content-production.md` § Target design § Evidence, claims and corrections; units U2, U8; requirements R3–R4.
Requirement: add the `content.evidence_ledger/1` document, `content.evidence_ingest` for pinned committed sources, `content.architecture_audit/1` and `content.evidence_revise` applying corrections through `supersedes`, refusing unknown claims or evidence-free corrections and refusing uncommitted worktree data.

```gherkin
Feature: claims cite pinned committed evidence and corrections supersede earlier claims

  @verify=contentwp1.4
  Scenario: evidence ingest records pinned committed sources and typed absences
    Given a content brief and a request to ingest a pinned repository path at a full commit
    When content.evidence_ingest reads the pinned committed source through the GitHub transport
    Then content.evidence_ledger/1 records the source with repository, ref, full commit, path, sha256 and retrieved_at
    And ingesting the same content hash again is idempotent and returns the existing ledger entry
    And uncommitted worktree data is refused and a missing path becomes a typed absence open question, never invented data

  @verify=contentwp1.5
  Scenario: a grounding audit correction supersedes an old claim with cited evidence
    Given a content.evidence_ledger/1 with a verified claim and a content.architecture_audit/1 correction citing evidence
    When content.evidence_revise applies the correction to the ledger
    Then a new ledger revision marks the old claim superseded and the corrected claim cites the correction evidence
    And a correction naming an unknown claim or citing no evidence is refused and leaves the ledger unchanged
    And content citing a superseded or retracted claim is refused by the evidence precedence rule
```

Verify: `crates/actions/tests/content_evidence.rs::ledger_ingest_pinned_and_absent` — contentwp1.4 (to create in this WP)
Verify: `crates/actions/tests/content_evidence.rs::ledger_trace_and_supersedes` — contentwp1.5 (to create in this WP)

### P4 — Benchmark records and leaderboard snapshots
Source: `docs/plans/content-production.md` § Target design § Benchmarks and leaderboards; units U2, U9; requirements R5–R6.
Requirement: add `content.benchmark_record` to normalise committed benchmark records with paired statistics through existing domain code and comparability caveats, and `content.leaderboard_snapshot` to pin source, revision, CSV hash, hidden-row policy, visible median and `official_rank: false`.

```gherkin
Feature: benchmarks and leaderboards carry caveats and never an official rank

  @verify=contentwp1.6
  Scenario: benchmark records normalise paired counts and comparability
    Given committed benchmark record files with provenance, score, paired counts and results
    When content.benchmark_record parses and normalises them into ledger entries
    Then paired counts use the existing crates/domain/src/benchmark/mcnemar.rs and crates/domain/src/eval/climb.rs code
    And a misordered W/L/T array is refused and mixing committed and branch-rerun labels in one group is refused
    And comparability is recorded false for self-graded, gold-scope or branch-rerun records with a comparability_reason and caveats

  @verify=contentwp1.7
  Scenario: a pinned leaderboard snapshot records source facts and official_rank false
    Given a pinned leaderboard URL, revision and CSV document on the source allowlist
    When content.leaderboard_snapshot ingests the CSV
    Then the ledger leaderboards entry records revision, CSV sha256, hidden-row policy, total and visible counts and the visible median
    And official_rank is false and a comparison with the leaderboard requires reference-only caveats and refuses any official-rank claim
    And a source outside the allowlist or a redirect to a disallowed target is refused and no submission automation exists
```

Verify: `crates/actions/tests/content_benchmarks.rs::benchmark_record_paired_and_comparability` — contentwp1.6 (to create in this WP)
Verify: `crates/actions/tests/content_benchmarks.rs::leaderboard_snapshot_official_rank_false` — contentwp1.7 (to create in this WP)

## Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #2914 | design issue defining CONTENT and the issue map; closed by merged design PR #2927 | closed |
| related | #1290 | programme backlog rollup (at its 100-sub-issue limit); the live CONTENT rollup is the parent | open |
| related | #2484 | analyse VLM/OCR actions are referenced by content analysis; not duplicated (plan Dependencies) | open |
| related | #2439 | projects clone, draft and child ordering is a related platform surface; not duplicated (plan Dependencies) | open |

Live issue #2941 is the first build unit and depends on no other WP. Closed #2652 (W1) is extended, not reimplemented; closed #2779 is the new-row precedent (AD1).

## Definition of ready
- [ ] **Independent** — no `blocked-by`; it lands the CONTENT registration files (`seed/programme.json`, `seed/programme-definition.json`, the four pinned count tests, `scripts/build-coverage.py`, `docs/plans/00-INDEX.md`, `docs/plans/inception/README.md`), new `crates/actions/src/content/` modules and `crates/actions/tests/content_{spec,evidence,benchmarks}.rs` without WP2–WP5 files.
- [ ] **Negotiable** — the outcome fixed is registration, spec `/2` with legacy `/1`, the brief, ledger/corrections and benchmark/leaderboard records; internal module layout, parser shapes and helper names are settled at delivery.
- [ ] **Valuable** — closes the named gaps that no channel-neutral content spec, brief, evidence ledger or benchmark/leaderboard contract exists and that CONTENT is not registered (R1–R6, R19; CONTENT.1–CONTENT.3, CONTENT.12).
- [ ] **Estimable** — baseline `main@ea4b8d2f7b` measured 2026-12-16; files named: `crates/actions/src/site/page_spec.rs`, new `crates/actions/src/content/`, `seed/programme.json`, `seed/programme-definition.json`, four pinned count tests, `scripts/build-coverage.py`, `docs/design/scripts/check-coverage.cjs`.
- [ ] **Small** — one issue, one branch, one PR for WP1's five absorbed units (U1, U2, U8, U9, REG1), sequenced first in the queue.
- [ ] **Testable** — seven scenarios `contentwp1.1`–`contentwp1.7`, each with a `Verify:` route: `crates/store/tests/seed_programme.rs::content_project_registered`, `crates/actions/tests/content_spec.rs::spec_v2_and_legacy_v1`, `content_spec.rs::content_brief_document`, `content_evidence.rs::ledger_ingest_pinned_and_absent`, `content_evidence.rs::ledger_trace_and_supersedes`, `content_benchmarks.rs::benchmark_record_paired_and_comparability` and `content_benchmarks.rs::leaderboard_snapshot_official_rank_false` (all to create in this WP).

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `contentwp1.1` | to fill | to fill |
| `contentwp1.2` | to fill | to fill |
| `contentwp1.3` | to fill | to fill |
| `contentwp1.4` | to fill | to fill |
| `contentwp1.5` | to fill | to fill |
| `contentwp1.6` | to fill | to fill |
| `contentwp1.7` | to fill | to fill |

## Out of scope
- Any channel rendering, figures, deterministic checks, browser QA, build/verify, delivery lane, newsletter, video-input pack, workflow, workbench UI or architecture-register edit (WP2–WP5).
- A separate top-level spec schema `content.content_spec/1` (settled AD2: `site.page_spec/2` under `documents.meta.page_spec` with `/1` legacy); dual-write shims.
- A content table per document format; only the optional `content_delivery` ledger in WP4 if measured (AD10).
- Official leaderboard rank, leaderboard submission automation, fabricated numbers for unknown record shapes, and uncommitted or worktree evidence.
- An umbrella `MERQI-V2` row or re-scoping W1, BLOG-PROGRAMME, M5A, M5T, M5V, M4 or M8.
- Old-system shutdown/parity, 348-flow retirement, old-ledger import, 218-item parity and local compiling Cargo.

## Deployment prerequisite
No — the unit lands behind the repo gate (`preflight.yml` compile/lint verdict and the PR's `ci-public` suite); no deployment or live channel action is required.

## Open questions
| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Benchmark record formats differ per repository: one rigid parser or typed failures? | solution-architect | Start with the committed record shape plus a generic JSON mapping; every parser failure is typed with an open question and never fabricated numbers (AD8) |
| 2 | Ownership confirmation of the proposed CONTENT row and its tranche | SRO / owner | Proposed new row CONTENT registered by WP1 at tranche 15; channel specifics stay on existing rows; no umbrella merqi row (AD1) |

## Evidence at completion
| Scenario | Command / test | Result | SHA |
|---|---|---|---|
