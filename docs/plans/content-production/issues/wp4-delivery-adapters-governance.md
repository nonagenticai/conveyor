> Live issue: #2944 — the live GitHub issue body is authoritative; this file preserves the design baseline.

## Goal
Deliver checked content through the governed channel adapters — a repo-native website adapter beside W1's seam, the git delivery lane with governance and cleanup, the approval-gated newsletter send and the video-input pack hand-off — so each channel receives files or approvals without a new renderer, transport or render action.

## Plan / audit source
- Plan: `docs/plans/content-production.md` § Requirements R11, R14, R16–R17; § Target design § Git delivery lane, § Channel adapters; § Milestones M1–M2.
- Inception: `docs/plans/inception/CONTENT/00-project-brief.md`, `01-inception-analysis.md`, `02-architecture-design.md` § Requirements, § Aggregates, tables and actions (I10, I11, I12), § Decisions AD3, AD4, AD5, AD10.
- Queue: `docs/plans/content-production/issue-map.md` (design lane) — WP4 absorbs U4, U13, U14, CA1, CA2 and CA3.

## Programme
| Field | Value |
|---|---|
| Tranche | 15 (design #2914 / PR #2927; WP1 registers the CONTENT row) |
| Brief | `docs/plans/inception/CONTENT/00-project-brief.md` and `docs/plans/content-production.md` |
| ADM phase/plateau | A · PSA/HLD — adds homepage_manifest_v1, content.page_render/commit/open_pr/status, public link check, newsletter gate and video-input pack (AD3, AD4, AD5, AD10) |
| Benefits | enabling — closes the gap that no governed channel delivery path exists beside W1's seam; enables CONTENT.7–CONTENT.10 |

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
| Plan | `docs/plans/content-production.md` § Target design § Git delivery lane, § Channel adapters | main@ea4b8d2f7b (design PR #2927 merged) |
| Architecture | `docs/plans/inception/CONTENT/02-architecture-design.md` § Aggregates, tables and actions | main@ea4b8d2f7b (design PR #2927 merged) |
| Register | `docs/architecture/content/manifest.json` | main@ea4b8d2f7b (design PR #2927 merged) |
| Issue map | `docs/plans/content-production/issue-map.md` | main@ea4b8d2f7b (design PR #2927 merged) |
| Code | `crates/actions/src/site/page_spec.rs` (`site.page_spec/1`, `prepare_page_spec_tx`), `crates/actions/src/site/publish.rs` | main@ea4b8d2f7b |
| Action | `site.inventory_list`, `site.publish_page`, `site.plan`, `site.publish`, `site.verify` | main@ea4b8d2f7b (`docs/design/data/actions.json`) |
| Code | `crates/actions/src/email.rs` (`email.send`), `crates/actions/src/integrations/github.rs` | main@ea4b8d2f7b |
| Action | `approvals.request`, `approvals.decide`, `email.send`, `produce.script`, `produce.speech`, `media.captions`, `media.export_captions`, `storyboards.*`, `narration.*`, `music.*`, `decks.*`, `studio.timeline_*` | main@ea4b8d2f7b (`docs/design/data/actions.json`) |
| Table | `migrations/0191_site_publish.sql:site_publish`, `0193_email_sender.sql`, `0194_email_suppression.sql`, `0195_email_send.sql` | main@ea4b8d2f7b |
| Test | `crates/actions/tests/w1.rs::w1_publish_is_gated_and_versioned` | main@ea4b8d2f7b |
| Doc | `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` (rulings 5, 11, 13), `D11-video-editing-studio.md` | main@ea4b8d2f7b |
| External | the `websites` repository (private) renderer contract | external (not edited) |
| Test | `crates/actions/tests/content_website_adapter.rs::manifest_body_assets_handoff`, `content_delivery.rs::build_verify_one_pr_no_merge`, `content_newsletter.rs::approval_gated_send_no_transport`, `content_video_inputs.rs::pack_handoff_without_render` | to create (this WP) |
| Issue | #2914 (closed, PR #2927), #2927 (merged), #1290, #2433, #2738, #2746, #2742, #2484, #2711, #2935, #2439, #2944 | open |
| Issue | #2652 | closed |

## Baseline
- Code: `main@ea4b8d2f7b13cbe41121376be05b175c78f43eb6`, measured 2026-12-16.
- Design docs resolve at main@ea4b8d2f7b (design PR #2927 merged); re-pin this baseline and the doc blobs to the design merge sha when this issue is created after #2914 merges.

## Current state (measured)
| Part | State | Evidence |
|---|---|---|
| P1 website adapter and contract fixture | PARTIAL | W1 `site.page_spec/1` hook, `site.inventory_list` and `site.publish_page` exist (`crates/actions/src/site/page_spec.rs`); no `content.page_render` or `homepage_manifest_v1` adapter |
| P2 git delivery lane and governance | PARTIAL | `site.plan`, `site.publish`, `site.verify` and `migrations/0191_site_publish.sql:site_publish` are the plan/sha and RLS patterns; `content.page_commit`, `content.page_open_pr`, `content.page_status`, `content.public_link_check` and `content_delivery` are absent |
| P3 newsletter issue and gate | ABSENT (composition to build) | `email.send` is single-recipient with `email_suppression` (`crates/actions/src/email.rs`, `migrations/0194_email_suppression.sql`); no `content.newsletter_send` or newsletter issue format |
| P4 video-input pack hand-off | ABSENT | `produce.*`, `storyboards.*`, `narration.*`, `music.*`, `media.captions`, `media.export_captions`, `decks.*` and `studio.timeline_*` exist; no `content.video_input_pack/1` or hand-off action |

## User story
As a tenant content owner, I want checked content delivered to its channel through one governed lane — website files opened as a single PR never merged, a newsletter sent only behind approval and suppression, and a video-input pack handed to the studio without rendering, so that no channel can receive unreviewed or unsupported content.

## Parts and acceptance criteria

### P1 — Website adapter `homepage_manifest_v1` and contract fixture
Source: `docs/plans/content-production.md` § Target design § Website and landing pages; units U4, CA3; requirement R14.
Requirement: add proposed `content.page_render` and the versioned repo-native website adapter `homepage_manifest_v1` emitting manifest front-matter, a closed-block `<main>` body, asset file plan and optional bounded index-entry patch with `page_plan_sha`, contract-tested against a fixture pinned to the `websites` repository (private) renderer commit, beside W1's unchanged `site.publish_page` seam.

```gherkin
Feature: the website adapter emits the renderer contract and keeps the W1 seam

  @verify=contentwp4.1
  Scenario: the website adapter emits a manifest body and asset file plan
    Given a site.page_spec/2 with channel website and its active brief, evidence ledger and figure plan
    When content.page_render runs the homepage_manifest_v1 adapter
    Then it emits the renderer contract manifest front-matter, a main body rendered from closed typed blocks only and an asset file plan with repo_path, sha256 and bytes
    And the output contains no raw HTML, scripts, runtime Mermaid, external assets or inline event handlers and carries a deterministic page_plan_sha
    And it edits no renderer build script, hosting or cluster configuration and synthesises no build output

  @verify=contentwp4.2
  Scenario: W1's publish seam stays unchanged beside the repo-native adapter
    Given the landed W1 site.page_spec/1 hook, site.inventory_list and site.publish_page seam
    When the website adapter is added beside them
    Then W1's site.publish_page approval gate, harness URL post and page_bundle shape are unchanged
    And the existing W1 page spec and publish tests pass unmodified

  @verify=contentwp4.3
  Scenario: the adapter contract is pinned to the renderer fixture commit
    Given the contract fixture for the websites repository (private) pinned to a known renderer commit
    When content.page_render output is checked against the fixture
    Then a matching renderer contract passes the adapter contract check
    And a changed renderer contract is reported as a harness request and never triggers a renderer edit from this project
```

Verify: `crates/actions/tests/content_website_adapter.rs::manifest_body_assets_handoff` — contentwp4.1 (to create in this WP)
Verify: `crates/actions/tests/w1.rs::w1_publish_is_gated_and_versioned` — contentwp4.2 (exists at `main@ea4b8d2f7b`)
Verify: `crates/actions/tests/content_website_adapter.rs::contract_fixture_pinned_commit` — contentwp4.3 (to create in this WP)

### P2 — Git delivery lane, governance, public links and cleanup
Source: `docs/plans/content-production.md` § Target design § Git delivery lane, § Deterministic checks; units U13, U14; requirements R11 and the R8 public-link half.
Requirement: add proposed `content.page_commit`, `content.page_open_pr`, `content.page_status`, `content.public_link_check` and the optional `content_delivery` ledger (expand-only RLS when measured), requiring checks and matching-sha QA, one non-draft PR never merged, one bounded status read, distinct-principal approval binding, public non-fork allowlisted-licence links, human-gated merge and cleanup after merge.

```gherkin
Feature: the git delivery lane opens exactly one PR, never merges, and governance holds

  @verify=contentwp4.4
  Scenario: the delivery lane claims a branch, commits with bounded retry and adopts a same-plan branch
    Given a passing content plan with rendered files and build outputs for one page_plan_sha
    When content.page_commit runs for the target repository
    Then it claims the branch first, applies the rendered file plan and commits content and build outputs through the GitHub transport
    And a non-fast-forward commit retries at most twice after re-reading the base and never forces
    And a repeat for the same plan adopts the existing branch and never opens a second branch

  @verify=contentwp4.5
  Scenario: open PR requires green checks and matching QA and opens exactly one non-draft PR
    Given a committed branch with copy, evidence, figure and SEO checks ok and a passing content.qa_report/1 for the same page_plan_sha, plus any configured approval
    When content.page_open_pr runs
    Then it opens or adopts exactly one non-draft PR carrying the Closes line when configured, the BDD story, per-scenario DoD evidence and the plan sha
    And it refuses when a check, a caveat or the matching-sha QA report is missing and refuses a changed plan on an open branch
    And it never merges the PR

  @verify=contentwp4.6
  Scenario: status is one bounded read, merge is approval-gated and cleanup follows merge
    Given an open delivery PR and its branch
    When content.page_status runs, then a human-gated content.page_merge or cleanup runs
    Then content.page_status performs one bounded read of branch head, PR state and check runs with no wait loop
    And content.page_merge exists only behind an explicit approved gate with merge-queue semantics, never automatic, and refuses self-approval
    And after merge the cleanup action removes the head branch and records the delivery closed under the stated retention policy

  @verify=contentwp4.7
  Scenario: public link check refuses private or unallowlisted repositories
    Given repository chips and links collected from the rendered content
    When content.public_link_check runs offline and optionally with GitHub metadata
    Then a public, non-fork repository with an allowlisted licence passes
    And a private repository, a fork, a non-allowlisted licence or a link resolving to a disallowed host fails with a stable finding
```

Verify: `crates/actions/tests/content_delivery.rs::commit_adopts_plan_bounded_retry` — contentwp4.4 (to create in this WP)
Verify: `crates/actions/tests/content_delivery.rs::build_verify_one_pr_no_merge` — contentwp4.5 (to create in this WP)
Verify: `crates/actions/tests/content_delivery.rs::status_approval_merge_cleanup` — contentwp4.6 (to create in this WP)
Verify: `crates/actions/tests/content_public_links.rs::public_non_fork_allowlisted` — contentwp4.7 (to create in this WP)

### P3 — Newsletter issue spec, preview/QA and approval-gated send
Source: `docs/plans/content-production.md` § Target design § Newsletter and email issues; unit CA1; requirement R16.
Requirement: add the newsletter channel's issue spec and brief, preview through the existing render path and QA runner profile, and proposed `content.newsletter_send` composing `approvals.request`, `approvals.decide`, existing `email.send`, server-side `email_suppression` and M4 consent with no new transport and no auto or bulk send.

```gherkin
Feature: a newsletter issue sends only behind a distinct approval and suppression

  @verify=contentwp4.8
  Scenario: a newsletter issue previews and is QA-checked before send
    Given a newsletter content brief and site.page_spec/2 with channel newsletter naming subject, recipients or audience rule, plain-text and optional HTML body, consent policy and caveats
    When the issue preview renders through the existing render path and QA runner profile
    Then a content.qa_report/1 is recorded for the issue version
    And the issue spec refuses a missing subject, recipient rule, consent policy or plain-text body

  @verify=contentwp4.9
  Scenario: newsletter send requires distinct approval, consent and suppression
    Given an approved issue version, an approved recipient set and the tenant consent state
    When content.newsletter_send runs without approval, with self-approval or after approval
    Then a send without a current distinct-reviewer approval for the issue version is refused with zero sends
    And a suppressed recipient is refused server-side by email_suppression with zero network calls
    And an approved send calls the existing single-recipient email.send once per recipient, writing one email_send and one usage_event per send with no new transport and no bulk or automatic send path
```

Verify: `crates/actions/tests/content_newsletter.rs::issue_preview_and_qa` — contentwp4.8 (to create in this WP)
Verify: `crates/actions/tests/content_newsletter.rs::approval_gated_send_no_transport` — contentwp4.9 (to create in this WP)

### P4 — Video-input pack and M5V hand-off
Source: `docs/plans/content-production.md` § Target design § Video-input packs; unit CA2; requirement R17.
Requirement: add proposed `content.video_input_pack/1` referencing the brief, script, storyboard, narration/VO, captions, music or audio, an asset manifest with source and render sha256 and the M5V timeline hand-off, adopting #2433, #2738, #2746, #2711 and #2935 with no video-rendering action or render output.

```gherkin
Feature: a video-input pack hands off to the video studio without rendering

  @verify=contentwp4.10
  Scenario: the video-input pack references every input and renders nothing
    Given a video brief and its referenced script, storyboard, narration or VO, captions and music items
    When the video-input channel builds content.video_input_pack/1
    Then the pack references the brief, script, storyboard, narration/VO, captions, music and audio, an asset manifest with source and render sha256 and the studio.timeline_* hand-off
    And an incomplete pack with a missing referenced input is refused with the missing reference named
    And the channel exposes no video-rendering action and creates no render output, and open units #2433, #2738, #2746, #2711 and #2935 are adopted and referenced, not duplicated
```

Verify: `crates/actions/tests/content_video_inputs.rs::pack_handoff_without_render` — contentwp4.10 (to create in this WP)

## Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #2914 | design issue defining CONTENT and the issue map; closed by merged design PR #2927 | closed |
| related | #1290 | programme backlog rollup (at its 100-sub-issue limit); the live CONTENT rollup is the parent | open |
| related | #2433 | storyboards brief, panel authoring, assets and snapshots — adopted by the video-input pack, not duplicated (plan Dependencies) | open |
| related | #2738 | timed film storyboards and chapter timelines — adopted/referenced by video-input (plan Dependencies) | open |
| related | #2746 | scene-to-action manifests and derived readiness — adopted/referenced by video-input (plan Dependencies) | open |
| related | #2711 | media demo film work package — referenced as a video-input neighbour (plan Dependencies) | open |
| related | #2935 | produce demo-film integration, verification and hardening — referenced as a video-input/M5A neighbour, not duplicated (plan Dependencies) | open |
| related | #2484 | analyse VLM/OCR actions — referenced as content-analysis reuse (plan Dependencies) | open |
| related | #2439 | projects clone, draft, child ordering and deliverable CRUD — related platform surface (plan Dependencies) | open |
| related | #2742 | decks theme tokens and Office export — owned by #2742, not implemented here (plan Dependencies) | open |

Live issue #2944 is blocked by WP1 #2941, WP2 #2943 and WP3 #2942. Shared registry files (`docs/design/data/actions.json`, `served-spec.lock.json`, registry/parity tests) are sequenced through the WP order; no parallel issue is opened for the same WP or files.

## Definition of ready
- [ ] **Independent** — no numeric `blocked-by` in the draft; lands `crates/actions/src/content/` website adapter, delivery, newsletter and video-input modules with planned tests `content_website_adapter.rs`, `content_delivery.rs`, `content_public_links.rs`, `content_newsletter.rs` and `content_video_inputs.rs`; shares registry files sequenced through the WP order and edits no W1 or blog file.
- [ ] **Negotiable** — the outcome fixed is the website adapter, the git delivery lane and governance, the newsletter gate and the video-input pack; internal module names, contract fixture layout and adapter helper structure are settled at delivery.
- [ ] **Valuable** — closes the named gaps that no repo-native website adapter, governed git delivery lane, approval-gated newsletter send or video-input hand-off exists (R11, R14, R16–R17 and the R8 public-link half; CONTENT.7–CONTENT.10).
- [ ] **Estimable** — baseline `main@ea4b8d2f7b` measured 2026-12-16; files named: `crates/actions/src/site/page_spec.rs`, `crates/actions/src/site/publish.rs`, `crates/actions/src/email.rs`, `crates/actions/src/integrations/github.rs`, `migrations/0191_site_publish.sql`, `migrations/0193_email_sender.sql`, `0194_email_suppression.sql`, `0195_email_send.sql`, new `crates/actions/src/content/` modules and the five test files.
- [ ] **Small** — one issue, one branch, one PR for the six absorbed units (U4, U13, U14, CA1, CA2, CA3); the parts share the delivery-readiness and registry files so they stay in one package.
- [ ] **Testable** — ten scenarios `contentwp4.1`–`contentwp4.10`, each with a `Verify:` route: planned `content_website_adapter.rs`, `content_delivery.rs`, `content_public_links.rs`, `content_newsletter.rs` and `content_video_inputs.rs` targets plus existing `crates/actions/tests/w1.rs::w1_publish_is_gated_and_versioned`.

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `contentwp4.1` | to fill | to fill |
| `contentwp4.2` | to fill | to fill |
| `contentwp4.3` | to fill | to fill |
| `contentwp4.4` | to fill | to fill |
| `contentwp4.5` | to fill | to fill |
| `contentwp4.6` | to fill | to fill |
| `contentwp4.7` | to fill | to fill |
| `contentwp4.8` | to fill | to fill |
| `contentwp4.9` | to fill | to fill |
| `contentwp4.10` | to fill | to fill |

## Out of scope
- Editing the `websites` repository (private), the homepage build contract, the shared harness, hosting or cluster configuration; owning any renderer or site build.
- A new email transport, bulk or automatic send, or consent capture (M4 owns consent and campaigns); sending without a current distinct-reviewer approval.
- Video rendering or editing (M5V owns rendering under merqi D11; the SPEC_V2 D84 tension is recorded for an owner/SRO decision, AD5); any video-render action or output.
- Auto-merge; official leaderboard rank or submission; content tables beyond the optional measured `content_delivery` ledger; old-system shutdown/parity, 348-flow retirement, old-ledger import, 218-item parity and local compiling Cargo.

## Deployment prerequisite
No — the unit lands behind the repo gate; tests use transport doubles and fixtures, and no live send, PR merge or external channel action is performed by this unit.

## Open questions
| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Video authority: SPEC_V2 D84 (video/render deferred; needs a new owner decision) sits beside merqi D10/D11 (video in v1 via M5V). Which governs? | SRO / owner | CONTENT supplies video-input packs and hand-off only, exposes no render action; M5V renders under D11; record a dated reconciling decision (AD5) |
| 2 | Website renderer target: the `websites` repository (private), the homepage manifest contract, or both beside W1's seam? | solution-architect / SRO | Versioned adapter interface; v1 concrete adapter targets the `websites` repository per D12 ruling 5; homepage manifest contract kept as fixture precedent; W1 seam unchanged (AD3) |
| 3 | Newsletter approval and recipient policy: one issue-level approval or per-batch/per-recipient, and where consent lives (M4)? | solution-architect / M4 | One distinct-reviewer approval per issue version over an approved recipient set; per-recipient existing `email.send`; suppression checked server-side; no auto or bulk send (AD4) |
| 4 | Which repository/path/commit is the WP4 contract fixture? `nonagenticai/websites` default branch `lane/bootstrap@76186b9840c56d928077210fc43bf0cd9bdc56ea` has no manifest contract or site build script; `nonagenticai/nonagentic_homepage` `origin/main@92765fbd124eb23c296052b7fad7348a75ceb0f4` carries the front-matter manifest contract (`<!--build ... -->`, `scripts/assemble.py`) and build script (`scripts/build.py`, `make build` → committed `dist/`). | solution-architect / SRO | Pin the fixture to the homepage contract at `92765fbd124eb23c296052b7fad7348a75ceb0f4`, treat any renderer change as a harness request, and keep `websites` untouched until it has a renderer contract |

## Evidence at completion
| Scenario | Command / test | Result | SHA |
|---|---|---|---|
