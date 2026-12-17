> Live issue: #2945 — the live GitHub issue body is authoritative; this file preserves the design baseline.

## Goal
Land the versioned prompt and checklist pack with fresh-agent roles, the seeded `content_publication` card type and `content.publication` workflow, the workbench read actions and screen, and prove the deterministic vertical slice end to end, so the content core is operable through the conveyor workflow and workbench.

## Plan / audit source
- Plan: `docs/plans/content-production.md` § Requirements R12–R13, R20; § Target design § Roles, prompts and workflow; § Milestones M1–M3.
- Inception: `docs/plans/inception/CONTENT/00-project-brief.md`, `01-inception-analysis.md`, `02-architecture-design.md` § Requirements, § Aggregates, tables and actions, § Decisions AD7, AD11, AD12.
- Queue: `docs/plans/content-production/issue-map.md` (design lane) — WP5 absorbs U3, U15, U16 and U17.

## Programme
| Field | Value |
|---|---|
| Tranche | 15 (design #2914 / PR #2927; WP1 registers the CONTENT row) |
| Brief | `docs/plans/inception/CONTENT/00-project-brief.md` and `docs/plans/content-production.md` |
| ADM phase/plateau | A · PSA/HLD — adds the content_publication card type, content.publication workflow, workbench reads and prompt/checklist seed assets (AD11, AD12) |
| Benefits | enabling — closes the gap that no content card type, workflow, fresh-agent roles or workbench screen exists; enables CONTENT.13 |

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
| Plan | `docs/plans/content-production.md` § Target design § Roles, prompts and workflow, § Milestones | main@ea4b8d2f7b (design PR #2927 merged) |
| Architecture | `docs/plans/inception/CONTENT/02-architecture-design.md` § Aggregates, tables and actions | main@ea4b8d2f7b (design PR #2927 merged) |
| Register | `docs/architecture/content/manifest.json` | main@ea4b8d2f7b (design PR #2927 merged) |
| Issue map | `docs/plans/content-production/issue-map.md` | main@ea4b8d2f7b (design PR #2927 merged) |
| Code | `crates/workflow/src/engine.rs` (workflow engine, `foreach`, gates, loops) | main@ea4b8d2f7b |
| Data | `seed/catalogue.json`, `seed/role-agents.json` | main@ea4b8d2f7b |
| Data | `seed/processes/workflows/catalogue.yaml`, `seed/processes/types/blog_article.yaml` (type pattern) | main@ea4b8d2f7b |
| Action | `agent.run`, `prompt_recipes.*`, `capability_agents.*`, `inference.chat`, `workflows.*`, `workflow_runs.start`, `runs.*`, `feedback.create` | main@ea4b8d2f7b (`docs/design/data/actions.json`) |
| Code | `apps/web/src/screens/` (existing screen pattern), `apps/web/e2e/` (Playwright specs) | main@ea4b8d2f7b |
| Seed | `seed/prompts/content-production/`, `seed/processes/types/content_publication.yaml` | to create (this WP) |
| Test | `crates/actions/tests/content_roles.rs::prompt_pack_and_fresh_roles`, `content_workflow.rs::card_type_and_workflow_seeded`, `content_workbench.rs::page_list_and_get_actions`, `content_e2e.rs::deterministic_vertical_slice` | to create (this WP) |
| Issue | #2914 (closed, PR #2927), #2927 (merged), #1290, #2439, #2945 | open |

## Baseline
- Code: `main@ea4b8d2f7b13cbe41121376be05b175c78f43eb6`, measured 2026-12-16.
- Design docs resolve at main@ea4b8d2f7b (design PR #2927 merged); re-pin this baseline and the doc blobs to the design merge sha when this issue is created after #2914 merges.

## Current state (measured)
| Part | State | Evidence |
|---|---|---|
| P1 prompt/checklist pack and fresh-agent roles | ABSENT | no content-production prompt pack under `seed/`; `seed/role-agents.json`, `prompt_recipes.*` and `agent.run` exist at baseline |
| P2 `content_publication` card type and `content.publication` workflow | ABSENT | no `content_publication` in `seed/catalogue.json`; no type under `seed/processes/types/`; no matching key in `seed/processes/workflows/catalogue.yaml` |
| P3 workbench read actions and screen | ABSENT | no `content.page_list` or `content.page_get` in `docs/design/data/actions.json`; no content screen under `apps/web/src/screens/` |
| P4 end-to-end deterministic vertical slice | ABSENT | no `crates/actions/tests/content_e2e.rs`; the pipeline actions land in WP1–WP4 |

## User story
As a content operator, I want fresh-agent roles, a seeded content workflow and a workbench that expose spec, checks, QA and delivery state through actions, so that the content pipeline runs one audited path from brief to PR without a hand-built console.

## Parts and acceptance criteria

### P1 — Versioned prompt and checklist pack with fresh-agent roles
Source: `docs/plans/content-production.md` § Target design § Roles, prompts and workflow; unit U3; requirement R12.
Requirement: add the versioned prompt and checklist pack pinned by `checklist_version` and the fresh-agent roles (content researcher, grounding auditor, copy editor, visual designer, benchmark records, writer, visual QA, verifier), installed through `prompt_recipes.*` and `seed/role-agents.json`, each declaring purpose, input and output schemas, strict allowed actions and refusal rules.

```gherkin
Feature: fresh-agent roles run from a versioned prompt and checklist pack

  @verify=contentwp5.1
  Scenario: the versioned prompt and checklist pack installs fresh-agent roles
    Given the proposed versioned prompt assets and checklist pack under seed/prompts/content-production/ (to create)
    When the pack is installed through prompt_recipes.* and seed/role-agents.json
    Then each fresh-agent role declares purpose, input and output schemas, a strict allowed-action list and refusal rules
    And the pack records a checklist_version and deterministic findings carry the same checklist version
    And deterministic failures are never overridden by model prose, a critique quotes its finding text or screenshot region, and the rewrite loop is at most three attempts on failing parts only
```

Verify: `crates/actions/tests/content_roles.rs::prompt_pack_and_fresh_roles` — contentwp5.1 (to create in this WP)

### P2 — Seeded `content_publication` card type and `content.publication` workflow
Source: `docs/plans/content-production.md` § Target design § Roles, prompts and workflow; unit U15; requirements R12–R13.
Requirement: seed the `content_publication` card type and `content.publication` workflow in the existing workflow engine using `foreach` fan-out, condition and gate nodes and a bounded loop, with generated manifest and drift tests updated and builder/certifier separation preserved.

```gherkin
Feature: the content_publication card type and content.publication workflow are seeded

  @verify=contentwp5.2
  Scenario: the content_publication card type and content.publication workflow are seeded
    Given seed/catalogue.json, seed/processes/types/ and seed/processes/workflows/catalogue.yaml
    When the content_publication card type and content.publication workflow are added
    Then seed/catalogue.json carries content_publication, seed/processes/types/content_publication.yaml defines READY, DOING, QA and DONE SOPs and a process agent with strict allowed actions
    And seed/processes/workflows/catalogue.yaml carries content.publication using foreach, condition and gate nodes and a bounded loop with loopMaximum 3
    And the generated process manifest and drift tests are updated and green

  @verify=contentwp5.3
  Scenario: the content.publication workflow runs a fixture brief with bounded loops and separation of duties
    Given a fixture content brief and the existing workflow engine
    When content.publication runs through brief, evidence, figures, checks, QA, critique and delivery stages
    Then a deterministic check failure blocks and a fresh editor critique loops at most three attempts on failing parts only, re-rendering and re-checking each attempt
    And builder and certifier are distinct principals and an executed workflow run records every stage with no prose override of a deterministic finding
```

Verify: `crates/actions/tests/content_workflow.rs::card_type_and_workflow_seeded` — contentwp5.2 (to create in this WP)
Verify: `crates/actions/tests/content_workflow.rs::bounded_loop_deterministic_block` — contentwp5.3 (to create in this WP)

### P3 — Content workbench read actions and screen
Source: `docs/plans/content-production.md` § Target design § Roles, prompts and workflow (Workbench UI); unit U16; requirement R13.
Requirement: add proposed read actions `content.page_list` and `content.page_get` and the workbench screen under `apps/web/src/screens/` showing spec status, check findings, QA artifacts and delivery state or PR link, with controls coming only from `GET /api/actions`, no hand-written API routes and no fixtures.

```gherkin
Feature: the content workbench reads status through actions only

  @verify=contentwp5.4
  Scenario: workbench read actions return content status from documents and delivery state
    Given stored content specs, check findings, QA reports and delivery state for the tenant
    When content.page_list and content.page_get are invoked
    Then page_list returns the tenant content page summaries and page_get returns spec status, check findings, QA artifact references and delivery state or PR link
    And the reads return tenant-scoped data only and refuse a page from another tenant

  @verify=contentwp5.5
  Scenario: the content workbench screen renders status from actions only
    Given the web application and the action catalogue from GET /api/actions
    When the content workbench screen loads
    Then it shows spec status, check findings, QA artifacts and delivery state or PR link from content.page_list and content.page_get
    And every control comes from GET /api/actions with no hand-written API route and no fixture data in the screen
```

Verify: `crates/actions/tests/content_workbench.rs::page_list_and_get_actions` — contentwp5.4 (to create in this WP)
Verify: `apps/web/e2e/content-workbench.spec.ts::renders_status_from_actions` — contentwp5.5 (to create in this WP)

### P4 — End-to-end deterministic vertical slice proof
Source: `docs/plans/content-production.md` § Milestones M1–M2, § Acceptance criteria CONTENT.13; unit U17; requirement R20.
Requirement: prove the deterministic vertical slice (M1) end to end from fixture brief and pinned evidence through adapter contract fixture, renders, deterministic checks, QA, build/verify and one PR with plan sha, hashes and commands recorded, and prove the M2 orchestration slice, with gate refusals demonstrated and no merge performed.

```gherkin
Feature: the deterministic pipeline is proven end to end with gate refusals

  @verify=contentwp5.6
  Scenario: the M1 deterministic vertical slice runs end to end without an LLM workflow
    Given a fixture content brief, pinned evidence and the homepage_manifest_v1 adapter contract fixture
    When the deterministic pipeline runs without an LLM workflow
    Then the rendered source, figures, deterministic checks, QA report, build/verify report and one PR are recorded with plan sha, hashes and commands
    And gate refusals are demonstrated for a missing caveat, a stale figure, a failed QA and a failing verify
    And no merge is performed

  @verify=contentwp5.7
  Scenario: the M2 orchestration slice proves the workflow, newsletter refusal and video hand-off
    Given the seeded content.publication workflow and fixture channel briefs
    When the orchestration slice runs
    Then a correction supersedes a brief claim before delivery, the newsletter send refuses without a distinct approval, the video-input pack hands off without rendering and the workbench renders status from actions only
    And the recorded run cites the M1 and M2 units with no unverified channel action and no merge performed
```

Verify: `crates/actions/tests/content_e2e.rs::deterministic_vertical_slice` — contentwp5.6 (to create in this WP)
Verify: `crates/actions/tests/content_e2e.rs::orchestration_slice_proof` — contentwp5.7 (to create in this WP)

## Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #2914 | design issue defining CONTENT and the issue map; closed by merged design PR #2927 | closed |
| related | #1290 | programme backlog rollup (at its 100-sub-issue limit); the live CONTENT rollup is the parent | open |
| related | #2439 | projects clone, draft, child ordering and deliverable CRUD — related platform surface (plan Dependencies) | open |

WP5 depends on WP1, WP2, WP3 and WP4 on the issue map; no numeric `blocked-by` is claimed in this draft, and numeric ids are filled from the created issue numbers at creation after design PR #2914 merges. Shared registry files (`docs/design/data/actions.json`, `served-spec.lock.json`, registry/parity tests) are sequenced through the WP order; no parallel issue is opened for the same WP or files.

## Definition of ready
- [ ] **Independent** — no numeric `blocked-by` in the draft; lands `seed/prompts/content-production/`, `seed/processes/types/content_publication.yaml`, `seed/catalogue.json`, `seed/processes/workflows/catalogue.yaml`, `seed/role-agents.json`, new workbench reads, the `apps/web/src/screens/` content screen and tests `content_roles.rs`, `content_workflow.rs`, `content_workbench.rs`, `content_e2e.rs`; registry files are sequenced last through the WP order.
- [ ] **Negotiable** — the outcome fixed is the prompt/checklist pack and roles, the seeded card type and workflow, the workbench reads/screen and the end-to-end proof; prompt wording, screen layout and fixture shapes are settled at delivery.
- [ ] **Valuable** — closes the named gaps that no versioned prompt/checklist pack or fresh roles, no `content_publication` card type or workflow, no workbench reads/screen and no end-to-end proof exist (R12, R13, R20; CONTENT.13).
- [ ] **Estimable** — baseline `main@ea4b8d2f7b` measured 2026-12-16; files named: `crates/workflow/src/engine.rs`, `seed/catalogue.json`, `seed/processes/workflows/catalogue.yaml`, `seed/role-agents.json`, `apps/web/src/screens/`, new workbench read modules and the four test files.
- [ ] **Small** — one issue, one branch, one PR for the four absorbed units (U3, U15, U16, U17); sequenced last so the proof exercises the landed WP1–WP4 actions.
- [ ] **Testable** — seven scenarios `contentwp5.1`–`contentwp5.7`, each with a `Verify:` route: planned `content_roles.rs`, `content_workflow.rs`, `content_workbench.rs` and `content_e2e.rs` targets plus `apps/web/e2e/content-workbench.spec.ts::renders_status_from_actions`.

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `contentwp5.1` | to fill | to fill |
| `contentwp5.2` | to fill | to fill |
| `contentwp5.3` | to fill | to fill |
| `contentwp5.4` | to fill | to fill |
| `contentwp5.5` | to fill | to fill |
| `contentwp5.6` | to fill | to fill |
| `contentwp5.7` | to fill | to fill |

## Out of scope
- M3 optional depth: i18n catalog mode, vision-based `content.visual_review` and parallel workflow branches each require their own measured need and decision.
- Implementing the WP1–WP4 actions; a hand-written API route; fixture data inside the workbench screen; a workflow-engine rewrite (uses the existing `foreach`, gates and bounded loop).
- Re-scoping BLOG-PROGRAMME or the merqi content rows; auto-merge or auto-send; old-system shutdown/parity, 348-flow retirement, old-ledger import, 218-item parity and local compiling Cargo.

## Deployment prerequisite
No — the unit lands behind the repo gate (`preflight.yml` compile/lint verdict and the PR's `ci-public` suite); no deployment is required.

## Open questions
| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Vision-based legibility review: does `inference.chat` accept image input through documents? | solution-architect | Ship deterministic legibility checks in M1/M2; optional `content.visual_review` only in M3 when the capability is verified supported (AD7) |
| 2 | Parallel workflow branches: is the serial engine the measured blocker? | solution-architect | Use existing `foreach` and resumable stages; add a parallel node only if measurement shows the serial engine is the blocker (AD12) |

## Evidence at completion
| Scenario | Command / test | Result | SHA |
|---|---|---|---|
