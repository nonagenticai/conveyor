> Live issue: #2942 — the live GitHub issue body is authoritative; this file preserves the design baseline.

## Goal
Add the browser QA runner that records a plan-bound `content.qa_report/1` and the sandboxed build/verify runner that returns a bounded report and changed build outputs, so content delivery is gated on deterministic QA and a repository-admin build profile.

## Plan / audit source
- Plan: `docs/plans/content-production.md` § Requirements R9–R10; § Target design § QA report and gate, § Build and verify; § Milestones M1.
- Inception: `docs/plans/inception/CONTENT/00-project-brief.md`, `01-inception-analysis.md`, `02-architecture-design.md` § Requirements, § Aggregates, tables and actions (I8, I9), § Decisions AD5, AD7, AD11.
- Queue: `docs/plans/content-production/issue-map.md` (design lane) — WP3 absorbs U10, U11 and U12; it depends on no other WP.

## Programme
| Field | Value |
|---|---|
| Tranche | 15 (design #2914 / PR #2927; WP1 registers the CONTENT row) |
| Brief | `docs/plans/inception/CONTENT/00-project-brief.md` and `docs/plans/content-production.md` |
| ADM phase/plateau | A · PSA/HLD — adds media.qa_page, content.qa_record and content.build_verify runner kinds and schemas (AD5, AD7, AD11) |
| Benefits | enabling — closes the gap that no browser QA runner, QA report gate or sandboxed build/verify runner exists; enables CONTENT.6 and CONTENT.7 |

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
| Plan | `docs/plans/content-production.md` § Target design § QA report and gate, § Build and verify | main@ea4b8d2f7b (design PR #2927 merged) |
| Architecture | `docs/plans/inception/CONTENT/02-architecture-design.md` § Aggregates, tables and actions | main@ea4b8d2f7b (design PR #2927 merged) |
| Register | `docs/architecture/content/manifest.json` | main@ea4b8d2f7b (design PR #2927 merged) |
| Issue map | `docs/plans/content-production/issue-map.md` | main@ea4b8d2f7b (design PR #2927 merged) |
| Code | `apps/media/src/browser/cdp.rs` (CDP `Session`, existing `LaunchLock`) | main@ea4b8d2f7b |
| Code | `crates/actions/src/media.rs` | main@ea4b8d2f7b |
| Action | `media.inspect_app`, `media.run_gherkin`, `media.record_browser`, `media.render_html` | main@ea4b8d2f7b (`docs/design/data/actions.json`) |
| Test | `crates/actions/tests/content_qa.rs::qa_report_and_gate`, `content_build_verify.rs::sandbox_profile_only` | to create (this WP) |
| Test | `apps/media/tests/qa_page.rs::viewport_matrix_report` | to create (this WP) |
| Issue | #2914 (closed, PR #2927), #2927 (merged), #1290, #2942 | open |

## Baseline
- Code: `main@ea4b8d2f7b13cbe41121376be05b175c78f43eb6`, measured 2026-12-16.
- Design docs resolve at main@ea4b8d2f7b (design PR #2927 merged); re-pin this baseline and the doc blob shas to the design merge sha when this issue is created after #2914 merges.

## Current state (measured)
| Part | State | Evidence |
|---|---|---|
| P1 `media.qa_page` browser QA runner | ABSENT | `media.qa_page` is absent from `docs/design/data/actions.json`; the CDP `Session` and browser helpers exist at `apps/media/src/browser/cdp.rs` |
| P2 `content.qa_record` and QA report gate | ABSENT | no `content.qa_record` or `content.qa_report/1` schema at baseline; no plan-sha QA gate |
| P3 `content.build_verify` sandbox runner | ABSENT | `content.build_verify` is absent from `docs/design/data/actions.json`; no sandbox profile runner exists |

## User story
As a delivery reviewer, I want browser QA and the repository's own build/verify to produce deterministic, plan-bound reports in a bounded sandbox, so that content cannot be opened as a PR unless it is visibly correct and builds cleanly.

## Parts and acceptance criteria

### P1 — Browser QA runner `media.qa_page`
Source: `docs/plans/content-production.md` § Target design § QA report and gate; unit U10; requirement R9.
Requirement: add proposed runner kind `media.qa_page` over the existing CDP `Session`, accepting a stored dist document or loopback base URL, page path set, viewport matrix and click-through expectations, producing deterministic `report.json` and `screenshots.zip` with recorded sha256.

```gherkin
Feature: browser QA runs across viewports and records deterministic evidence

  @verify=contentwp3.1
  Scenario: browser QA checks a rendered plan across the viewport matrix
    Given a rendered content plan served from a stored dist document or a loopback base URL with page paths and a viewport matrix
    When media.qa_page runs the browser QA checks
    Then it records HTTP status, console and page errors, failed requests and assets, horizontal overflow, anchor and internal link targets, click-through assertions and legibility checks with a default 16px body-text minimum
    And a clean page passes with report.json hashes and a screenshots.zip artifact sha256
    And remote URLs without allow_network are refused, per-job page, viewport and byte caps apply, and one Chromium runs per pod under the existing LaunchLock
```

Verify: `crates/actions/tests/content_qa.rs::qa_page_runner_viewport_matrix` — contentwp3.1 (to create in this WP)

### P2 — `content.qa_record`, report, legibility and the plan-sha gate
Source: `docs/plans/content-production.md` § Target design § QA report and gate; unit U11; requirement R9.
Requirement: add `content.qa_record` storing the `content.qa_report/1` document bound to `page_plan_sha`, `source_commit`, profile, viewports, checks, status and artifact hashes, refusing a pass when any blocking check failed and gating delivery on a matching plan sha.

```gherkin
Feature: the QA report records checks and binds delivery to the page plan sha

  @verify=contentwp3.2
  Scenario: a QA report fails on blocking defects and passes only when clean
    Given a media.qa_page result with one blocking defect or a clean run
    When content.qa_record stores the result as a content.qa_report/1 document
    Then the report records page_plan_sha, source_commit, profile, viewports, checks, status and the report.json and screenshots.zip hashes
    And a result with any blocking overflow, console error, failed asset, broken anchor, failed click-through or legibility finding cannot be stored with status pass

  @verify=contentwp3.3
  Scenario: delivery refuses a QA report for a different page plan sha
    Given a stored content.qa_report/1 with status pass for one page_plan_sha and source commit
    When the delivery readiness gate checks the current page plan sha
    Then a matching page_plan_sha and source_commit is accepted
    And a stale or different page_plan_sha or source_commit is refused with the QA-gate error and no delivery eligibility
```

Verify: `crates/actions/tests/content_qa.rs::qa_report_and_gate` — contentwp3.2 (to create in this WP)
Verify: `crates/actions/tests/content_qa.rs::qa_plan_sha_gate` — contentwp3.3 (to create in this WP)

### P3 — Sandboxed build/verify runner `content.build_verify`
Source: `docs/plans/content-production.md` § Target design § Build and verify; unit U12; requirement R10.
Requirement: add proposed runner kind and action `content.build_verify` running only repository-admin configured profiles in a sandbox with read-only fetch, no write token, no egress by default, non-root and CPU, memory, wall and output caps, returning `report.json` with status, commands, changed files and artifacts.

```gherkin
Feature: build and verify runs only a configured profile in a bounded sandbox

  @verify=contentwp3.4
  Scenario: build and verify runs only a repository-admin configured profile in the sandbox
    Given a repository id, ref and a repository-admin configured build/verify profile
    When content.build_verify runs
    Then it runs only the configured profile with read-only fetch, no write token, no egress by default, non-root and cpu, memory, wall and output caps
    And arbitrary commands supplied by the content spec are refused and an unknown runner kind fails permanently by name
    And a Rust repository uses the non-compiling hooks and GitHub-hosted preflight.yml as the compile verdict and never local compiling Cargo

  @verify=contentwp3.5
  Scenario: build verify returns a bounded report and changed build outputs
    Given a configured profile that succeeds or whose verify command exits non-zero
    When content.build_verify completes
    Then report.json records status, commands with argv, exit_code, ms and tail, changed_files with path, sha256 and document_id, and artifact references
    And changed build outputs are returned for the delivery lane without overriding or editing build scripts or hosting configuration
    And a non-zero verify exit fails delivery and is recorded as a failed build_verified status
```

Verify: `crates/actions/tests/content_build_verify.rs::sandbox_profile_only` — contentwp3.4 (to create in this WP)
Verify: `crates/actions/tests/content_build_verify.rs::report_and_changed_outputs` — contentwp3.5 (to create in this WP)

## Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #2914 | design issue defining CONTENT and the issue map; closed by merged design PR #2927 | closed |
| related | #1290 | programme backlog rollup (at its 100-sub-issue limit); the live CONTENT rollup is the parent | open |

Live issue #2942 depends on no other WP on the issue map and may start beside WP1 and WP2; U11 runs after U10 inside this issue. Shared registry files (`docs/design/data/actions.json`, `served-spec.lock.json`, registry/parity tests) are sequenced through the WP order and no parallel issue is opened for the same files.

## Definition of ready
- [ ] **Independent** — no `blocked-by`; WP3 edits `apps/media/src/browser/` QA runner code, new `crates/actions/src/content/` QA and build-verify modules, and new tests `crates/actions/tests/content_qa.rs` and `content_build_verify.rs`; U10 precedes U11 inside the issue; registry files are sequenced through the WP order.
- [ ] **Negotiable** — the outcome fixed is the browser QA runner, the `content.qa_report/1` plan-sha gate and the sandboxed build/verify runner; exact legibility heuristics, default viewport sizes and sandbox launcher details are settled at delivery.
- [ ] **Valuable** — closes the named gaps that no `media.qa_page` runner, no `content.qa_report/1` delivery gate and no `content.build_verify` sandbox exist (R9–R10; CONTENT.6, CONTENT.7).
- [ ] **Estimable** — baseline `main@ea4b8d2f7b` measured 2026-12-16; files named: `apps/media/src/browser/cdp.rs`, `crates/actions/src/media.rs`, new `crates/actions/src/content/` QA and build-verify modules, `docs/design/data/actions.json`, `served-spec.lock.json` and the two test files.
- [ ] **Small** — one issue, one branch, one PR for the three absorbed units (U10, U11, U12), with U11 after U10 in the same PR.
- [ ] **Testable** — five scenarios `contentwp3.1`–`contentwp3.5`, each with a `Verify:` route in planned `crates/actions/tests/content_qa.rs` and `content_build_verify.rs` targets.

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `contentwp3.1` | to fill | to fill |
| `contentwp3.2` | to fill | to fill |
| `contentwp3.3` | to fill | to fill |
| `contentwp3.4` | to fill | to fill |
| `contentwp3.5` | to fill | to fill |

## Out of scope
- The delivery lane commit, PR and status actions (WP4) and the deterministic content checks (WP2).
- A new browser stack or second browser executor (uses the existing CDP `Session` and `LaunchLock`).
- Egress or network access for QA by default; arbitrary commands from the content spec; editing repository build scripts, hosting or cluster configuration.
- Vision-model legibility review (`content.visual_review` is optional M3 depth, AD7); old-system shutdown/parity, 348-flow retirement, old-ledger import, 218-item parity and local compiling Cargo.

## Deployment prerequisite
No — the unit lands behind the repo gate (`preflight.yml` compile/lint verdict and the PR's `ci-public` suite); no deployment is required.

## Open questions
| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Vision-based legibility review: does `inference.chat` accept image input through documents? | solution-architect | Ship deterministic legibility checks in M1/M2; add optional `content.visual_review` only when the capability is verified supported (AD7, M3) |

## Evidence at completion
| Scenario | Command / test | Result | SHA |
|---|---|---|---|
