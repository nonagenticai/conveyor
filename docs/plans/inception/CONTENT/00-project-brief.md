# CONTENT — Content production — Project brief

Baseline: `main@5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, measured 2026-12-16; every current-state
claim below is re-checked at that baseline.

- **Status:** draft
- **Version:** 1
- **Author / date:** solution-architect / 2026-12-16
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** CONTENT — Content production · proposed project row · plan `docs/plans/content-production.md`
- **Rationale:** Define the channel-neutral content-production capability that W1, BLOG-PROGRAMME, M4 and the merqi content rows each touch only in part, so that one governed core serves website pages, newsletters, video inputs and other multimedia without forking or duplicating any existing row.
- **Published document / contract:** pending — the project row is registered by the first build unit; no contract is claimed
- **ADM phase / plateau:** Preliminary and A · PSA/HLD (proposed)
- **Entries:** outcome, boundary, reuse sources, inception units, dependencies, acceptance, capabilities, plan
- **Derivation / realization / reuse / dependency:** derived from the approved design assignment plan (2026-12-16), the local page-production input plan (units U1–U17, decisions D1–D14), W1 at `55fa01c448`, the blog programme, the merqi v2 roadmap rows and SPEC_V2 §0.4/§8.1/§12; realized by the delivery work packages in `docs/plans/content-production.md` (none claimed); reuses the sources below; depends on the related rows and projects below, with no blocking issue claimed at inception.
- **Links:** `docs/plans/content-production.md`; `01-inception-analysis.md`; `02-architecture-design.md`; `docs/plans/web-presence.md`; `docs/plans/blog/00-INDEX.md`; `docs/plans/merqi/V2-ROADMAP.md`; `docs/SPEC_V2.md` §0.4, §8.1, §12 (W1), §15.1 (D82, D84)

## Outcome

After the project, a tenant's content brief becomes a reviewed, evidence-backed, channel-neutral
content package that passes deterministic checks and browser QA and is delivered through one
governed path to the channel adapter it targets — website and landing pages through a repo-native
adapter beside W1's kept harness seam, blog articles through the unchanged BLOG-PROGRAMME seam,
newsletter issues through an approval-gated send composed from `email.send`, video inputs as a
hand-off pack to the video studio, and stills/audio/decks through the shared figure/asset plan —
so that one contract, evidence ledger, check set and delivery gate governs every channel without
the conveyor owning any renderer, hosting or product runtime.

## Boundary

**In:** the shared channel-neutral core — the content spec extending W1's `site.page_spec/1` to
`/2` with legacy `/1` accepted, the content brief, the evidence ledger with pinned sources and
`supersedes` corrections, benchmark and leaderboard normalisation with caveats and
`official_rank: false`, the figure/asset plan with source→render sha provenance, deterministic
checks (public-safe copy, evidence/caveats, SEO/a11y + i18n policy, figure provenance, public
repo/licence links), the browser QA report and gate, the sandboxed workspace build/verify runner,
the git delivery lane (claim branch, commit-with-retry, build-output commit, one PR, never merge,
one bounded status read, governance and cleanup), fresh-agent roles with a versioned
prompt/checklist pack, the seeded workflow and card type, the workbench UI and the end-to-end
proof; plus the channel adapters: website/landing pages (repo-native adapter emitting
manifest/body/assets to the renderer repository), blog (reused unchanged), newsletter/email issues
(spec, preview/QA, approval-gated send; no new transport), video-input packs (brief, script,
storyboard, narration/VO, captions, asset manifest and timeline hand-off; no rendering), and
other multimedia (stills, audio, decks).

**Out:** implementation code, actions, migrations, runners, workflow seeds, prompt assets or UI in
this design unit; the `websites` repository (private) renderer, any homepage build contract
change, the shared harness, hosting or any cluster edit; a rewrite of the blog programme, its
contract or its hard-coded paths; a generic template engine, CMS or raw HTML authoring;
auto-merge, auto-send or auto-publish; official leaderboard rank or submission; translation
generation; video rendering (M5V owns it under D11); local compiling Cargo; registering the
project row in this docs-only design lane (deferred to the first build unit with the checklist in
the plan).

One line: **the conveyor authors, checks and gates channel-neutral content and hands each channel
its files or approvals; each existing row and external renderer keeps its own surface.**

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `crates/actions/src/site/page_spec.rs` (`PAGE_SPEC_SCHEMA`, `prepare_page_spec_tx`, `site.inventory_list`, `site.publish_page`) and `crates/actions/tests/w1.rs` | which W1 spec fields, hook, gate and `/1` behaviour are generalised to `/2` and kept as legacy |
| `crates/actions/src/site/{plan,publish,verify}.rs`, `migrations/0191_site_publish.sql` | which deterministic plan-sha, single-branch, adopt-and-never-merge and RLS ledger patterns are reused |
| `crates/actions/src/documents/actions.rs`, `crates/store/src/document.rs` | whether the content documents and revisions need a new store or reuse the document store and its meta hook |
| `crates/actions/src/blog/`, `crates/blog/`, `migrations/0167_blog_evidence.sql`, `seed/processes/workflows/catalogue.yaml` (`blog.*`) | which blog actions, five typed evidence tables, workflows and PR pattern are reused unchanged, and which pure patterns generalise |
| `crates/actions/src/{media.rs,produce/,integrations/research_evidence.rs}`, `apps/media/src/browser/` | which render, research/capture, browser and production primitives exist for figures, QA, build/verify and the channel adapters |
| `crates/domain/src/benchmark/mcnemar.rs`, `crates/domain/src/eval/climb.rs`, `crates/actions/src/benchmark/`, `eval/` | which paired statistics and comparability rules already exist for benchmark and leaderboard normalisation |
| `crates/actions/src/{development.rs,verify.rs,integrations/github.rs}`, `crates/workflow/src/engine.rs`, `crates/actions/src/prompt/recipes.rs` | which delivery governance, scenario executor, GitHub transport, workflow loop/gate and prompt lifecycle primitives are reused |
| `crates/actions/src/email.rs`, `migrations/0193_email_sender.sql`, `0194_email_suppression.sql`, `0195_email_send.sql` | how the newsletter channel composes approval, consent/suppression and `email.send` without a new transport |
| `crates/actions/src/media.rs` and the `storyboards.*`, `narration.*`, `music.*`, `decks.*`, `produce.*`, `studio.*` action families | which video-input and multimedia assets are produced by existing actions and only referenced in a hand-off pack |
| `seed/programme.json`, `seed/programme-definition.json`, `crates/store/tests/seed_programme.rs`, `crates/actions/tests/programme_refresh.rs`, `crates/store/tests/seed_runnability.rs`, `scripts/build-coverage.py`, `docs/design/scripts/check-coverage.cjs` | the live register, the absent CONTENT row, the pinned project counts and the coverage rule the first build unit must update |
| `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md`, `D10-m5t-content-tool-estate.md`, `D11-video-editing-studio.md`, `docs/plans/merqi/V2-ROADMAP.md`, `docs/plans/merqi/M0/briefs/M5A-content-creation.md`, `M5T-content-tool-estate.md`, `M5V-video-editing-studio.md`, `docs/plans/merqi/M8/strategy-capability.md` | which row owns which channel surface, the `websites` renderer ruling, the video authority tension and the new-row precedent |
| `docs/SPEC_V2.md` §0.4, §8.1, §12 (W1), §15.1 (D82, D84) | the scope envelope, the artefact standard, the W1 gate and the deferred-video tension |
| `docs/plans/inception/W1/`, `docs/plans/inception/BLOG-PROGRAMME/`, `docs/architecture/blog-programme/` | the brief, analysis, architecture and model-backed register precedents |
| the `websites` repository (private; the estate website repository) | the renderer contract the website adapter emits into, recorded by role (D12 ruling 5) |
| the page-production input plan (outside the repository; units U1–U17, decisions D1–D14) and the approved design assignment plan (2026-12-16) | the source design to re-ground, generalise and supersede — a source, not a repository dependency |

## Inception units

1. `analysis` — `01-inception-analysis.md` (this unit; measured current state, reuse/build split,
   ownership and authority analysis, risks).
2. `architecture` — `02-architecture-design.md` (next unit, solution-architect; aggregates, tables,
   actions, module and adapter contracts, decisions, acceptance, architecture artefacts).
3. `plan` — `docs/plans/content-production.md` (the delivery plan and milestones); the issue map
   `docs/plans/content-production/issue-map.md` and the register `docs/architecture/content/` are
   created after the architecture design.

Both inception documents are drafts; no delivery unit is authorised and no contract is claimed. The
project row is registered by the first build unit.

## Dependencies

No `blocked-by` or `acceptance-blocked-by` edge is claimed: this design lane is definition-only,
no live scenario is declared here, and the build units are opened after the design PR merges.

| Relation | Dependency | Why |
|---|---|---|
| related | W1 (row; #2652 closed) | W1 landed at `55fa01c448` (#2707): its `site.page_spec/1`, `site.inventory_list` and `site.publish_page` seam are extended and kept green; W1 owns the `site.*` actions |
| related | BLOG-PROGRAMME (row; #2574 closed) | the blog actions, five typed evidence tables, workflows and publish pattern are reused unchanged |
| related | M5A, M5T, M5V (rows) | content creation, tool estate and video studio own their surfaces; video-input and multimedia packs reference their outputs, M5V renders video |
| related | M4 (row) | `email.send`, consent/suppression and campaigns; the newsletter channel composes them |
| related | M8 (row; #2779 closed) | approved claims and brand facts are cited; M8 is the new-row precedent (#2779, ruling 31) |
| related | C1, M5B, M5C, M6 | measurement, content analysis, website review and autonomy governance remain on their rows |
| related | #2433, #2738, #2746, #2742, #2484, #2711, #2439 | open related units adopted or referenced, never duplicated |
| related | #1290 | programme backlog rollup |
| external | the `websites` repository (private) | the renderer contract the website adapter targets per D12 ruling 5; not edited by this project |
| external | the shared website harness | the existing W1 HTTP seam target, kept beside the repo-native adapter (D82) |

## Acceptance

```gherkin
Feature: a channel-neutral content-production core delivers checked content to each channel

  @verify=CONTENT.1
  Scenario: a content spec is valid at /2 and legacy /1 stays accepted
    Given a W1 page spec at schema site.page_spec/1
    When a content spec draft is composed at /2 with typed blocks and a channel target
    Then it stores schema /2 with server-owned tenant and review status
    And /1 documents are still read and updated as legacy
    And unknown block kinds, raw HTML or unsafe URLs are refused

  @verify=CONTENT.2
  Scenario: claims trace to pinned evidence and corrections supersede
    Given a content brief with a content.evidence_ledger/1 citing pinned sources
    When a grounding audit records a correction superseding a claim
    Then a new ledger revision marks the old claim superseded with cited evidence
    And a content item citing a superseded or retracted claim is refused

  @verify=CONTENT.3
  Scenario: benchmarks and leaderboards carry caveats and never an official rank
    Given committed benchmark records and a pinned leaderboard CSV snapshot
    When they are normalised into the ledger
    Then paired counts use the existing domain McNemar and paired-delta code and a misordered W/L/T is refused
    And comparability is recorded false where required and official_rank is false
    And a comparison with the leaderboard refuses any official-rank claim

  @verify=CONTENT.4
  Scenario: figures carry source-to-render provenance and freshness
    Given a content.figure_plan/1 referencing source and render documents
    When a chart, Mermaid diagram or screenshot is rendered and checked
    Then each figure records source and render sha256, renderer version, data refs, alt, caption and dimensions
    And a stale value, missing metadata, unsafe SVG or design mock labelled as product UI fails

  @verify=CONTENT.5
  Scenario: deterministic checks gate copy, evidence, SEO/a11y and links
    Given a rendered content plan, its ledger and the target repository metadata
    When the deterministic checks run
    Then public-unsafe copy, a superseded claim, a missing benchmark caveat, a broken internal link, a bad i18n marker or a private repository link fails
    And clean, current, allowlisted content passes with the pinned checklist version

  @verify=CONTENT.6
  Scenario: browser QA produces a report that gates delivery
    Given a rendered content plan served locally in the browser runner
    When QA runs across the viewport matrix
    Then failures in overflow, console, network, assets, anchors, click-through or legibility are reported with evidence
    And a clean page passes with screenshots and deterministic report hashes
    And delivery refuses without a passing content.qa_report/1 for the same page plan sha

  @verify=CONTENT.7
  Scenario: build/verify runs in a sandbox and delivery opens exactly one PR and never merges
    Given a passing content plan with checks and QA for the same plan sha
    When the delivery lane claims a branch, commits content, builds and verifies, commits build outputs and opens the PR
    Then the sandbox has no write token and no egress by default and runs only the repository's configured profile
    And exactly one non-draft PR opens, a repeat adopts it, a changed plan is refused, commit retry never forces, and it is never merged
    And status is read once in one bounded call

  @verify=CONTENT.8
  Scenario: the website adapter emits the renderer contract and keeps the W1 seam
    Given a content spec targeting a website page
    When the website adapter renders it
    Then it emits the target repository's manifest, body and asset file plan with no raw HTML or scripts
    And it edits no renderer build script, hosting or cluster configuration
    And W1's existing site.publish_page seam and tests stay unchanged and green

  @verify=CONTENT.9
  Scenario: a newsletter issue sends only behind a distinct approval and suppression
    Given a newsletter content brief and an issue spec with recipients
    When preview/QA and the send request run
    Then a send without a current distinct-reviewer approval is refused with zero sends
    And a suppressed recipient is refused server-side by email_suppression
    And an approved send goes only through the existing email.send with one usage record per send

  @verify=CONTENT.10
  Scenario: a video-input pack hands off to the video studio without rendering
    Given a video brief
    When the video-input channel builds its pack
    Then the pack references the brief, script, storyboard, narration/VO, captions, asset manifest and timeline hand-off
    And it exposes no video-rendering action and creates no render output
    And the open storyboard/produce units #2433, #2738, #2746 and #2711 are adopted, not duplicated

  @verify=CONTENT.11
  Scenario: the blog programme is reused unchanged and other multimedia shares the asset plan
    Given the blog programme's existing actions, evidence tables and workflows
    When the core is used beside the blog and a still, audio or deck item is planned
    Then the blog actions, tests and publish pattern are unchanged with no contract fork
    And stills, audio and decks share the figure/asset plan and checks, with deck export owned by #2742

  @verify=CONTENT.12
  Scenario: the CONTENT row is registered without duplicating a row or unit
    Given the live register with 71 projects and no CONTENT row
    When the first build unit registers the proposed project
    Then the seed row, pinned project counts, coverage entry and an open unit for the non-built project are updated
    And channel specifics remain on W1, BLOG-PROGRAMME, M5A, M5T, M5V, M4 and M8
    And no umbrella merqi row exists and the open related issues are adopted or referenced

  @verify=CONTENT.13
  Scenario: a deterministic vertical slice proves the pipeline end to end
    Given a fixture content brief, pinned evidence and the adapter contract fixture
    When the deterministic pipeline runs without an LLM workflow
    Then the rendered source, figures, checks, QA report, build/verify report and one PR are recorded with hashes and commands
    And gate refusals are demonstrated and no merge is performed
```

Verify: the project-level acceptance is the 13 scenarios above, expanded with per-scenario Verify
lines in `docs/plans/content-production.md` § Acceptance criteria, naming the planned
`crates/actions/tests/content_*.rs` suites (to create across the five work packages). At inception
no scenario passes; the definition checks are `python3 scripts/ci/check-content-plan.py --definition`
and `--continuity`.

## Capabilities

Solution architecture, Rust delivery, browser/media pipelines, content authoring and editorial
roles (researcher, grounding auditor, copy editor, visual designer, benchmark records, writer,
visual QA, verifier), release and delivery governance. The proposed CONTENT row owns the shared
core; channel specifics stay with W1, BLOG-PROGRAMME, M4, M5A/M5B/M5C/M5T/M5V, M8 and C1.

## Plan

`docs/plans/content-production.md` (delivery plan, decisions, milestones, acceptance, dependencies,
open questions); `02-architecture-design.md` (next unit); `docs/architecture/content/` register
(after the architecture design); `docs/plans/content-production/issue-map.md` (issue-create).
Registration of the proposed project row is deferred to the first build unit with the checklist in
the plan. This brief claims no table, action or built surface.
