---
document: content-production
version: 1
status: draft
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
category: project-plan
---

# CONTENT — Content production

Baseline: `main@5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, measured 2026-12-16; every current-state
claim below is re-checked at that baseline.

- **Status:** draft
- **Version:** 1
- **Author / date:** solution-architect / 2026-12-16
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** CONTENT — Content production · proposed project row · plan `docs/plans/content-production.md`
- **Rationale:** Set the boundary, design, decisions and acceptance for one channel-neutral content-production capability that generalises the landed W1 page seam and reuses the blog programme and merqi content rows without duplicating any of them.
- **Published document / contract:** pending — the project row is registered by the first build unit; no contract is claimed
- **ADM phase / plateau:** Preliminary and A · PSA/HLD (proposed; the tailored profile is set at design)
- **Entries:** context, measured current state, ownership and adoption, requirements, target design, data and action contracts, decisions and rationale, milestones, acceptance criteria, dependencies, out of scope, open questions, links
- **Derivation / realization / reuse / dependency:** derived from the approved design assignment plan (2026-12-16), the page-production input plan (grounded at `origin/main 43f14cab3e`, 2026-12-16; units U1–U17, decisions D1–D14), W1 at `55fa01c448`, BLOG-PROGRAMME, merqi v2 and SPEC_V2 §0.4/§8.1/§12; realized by five proposed delivery work packages (none claimed); reuses the sources below; related to W1, BLOG-PROGRAMME, M5A, M5T, M5V, M4, M8, C1 and the listed open issues.
- **Links:** `docs/plans/inception/CONTENT/00-project-brief.md`; `docs/plans/inception/CONTENT/01-inception-analysis.md`; `docs/plans/inception/CONTENT/02-architecture-design.md`; `docs/plans/content-production/issue-map.md`; `docs/plans/web-presence.md`; `docs/plans/blog/00-INDEX.md`; `docs/plans/merqi/V2-ROADMAP.md`; `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md`; `docs/SPEC_V2.md` §0.4, §8.1, §12 (W1), §15.1 (D82, D84)

## Context

The estate now has several partial content paths. W1 landed at `55fa01c448` (PR #2707 merged)
with a page-spec document (`site.page_spec/1`), a site inventory and an approval-gated HTTP
publish seam (`site.publish_page`), beside the deterministic `site.plan`/`site.publish`/`site.verify`
family (`41f966f24e`, #2577). BLOG-PROGRAMME runs a conveyor-native article pipeline with 38
`blog.*` actions, five typed evidence tables, three workflows and a one-PR publish pattern
(#2574 closed; plans in `docs/plans/blog/00-INDEX.md`). The merqi v2 rows are in flight: `W1`,
`BLOG-PROGRAMME`, `M5A`, `M5B`, `M5C`, `M5T`, `M5V`, `M4`, `M8` and `C1` exist in
`seed/programme.json`; D12 ruling 5 says conveyor authors websites and the `websites` repository
(private, conveyor-maintained; created 2026-12-13 per the design assignment) renders them; D10/D11
bring video into v1 through tenant providers and the M5V studio, which sits beside SPEC_V2 D84's
deferred-video ruling (settled for M5V by the owner on 2026-12-30, `M5V-VIDEO`; see D19).

The source page-production plan (grounded at
`origin/main 43f14cab3e`, 2026-12-16 06:42 UTC) proposed page-production capabilities from
`site.page_spec/2` through figures, checks, browser QA, build/verify, a git delivery lane, fresh
agents, a workflow and a workbench, with units U1–U17 and decisions D1–D14. Its own supersession
note records that W1 landed at `55fa01c448`, so this plan extends the landed primitives instead of
proposing them again, generalises the core to be channel-neutral (website pages, newsletters,
video inputs, other multimedia), reuses the blog programme unchanged, and re-grounds the website
target against D12 ruling 5. The approved design assignment plan (2026-12-16) fixes the design-only scope: one project definition set, one model-backed register and
a small queue of validated BDD work-package issues; no feature implementation.

## Current state (measured)

Baseline `main@5a1b6912f2`, measured 2026-12-16; the table below was re-measured on 2026-12-25
at HEAD `7485a542b2` (PR #3449 merged as `b9b96f9849` and deployed 2026-12-25). Full evidence and
analysis are in `docs/plans/inception/CONTENT/01-inception-analysis.md`.

| Part | State | Evidence |
|---|---|---|
| W1 page spec `/1` and hook | EXISTS | `crates/actions/src/site/page_spec.rs:PAGE_SPEC_SCHEMA` (`site.page_spec/1`); `prepare_page_spec_tx` called from `crates/actions/src/documents/actions.rs` on `documents.compose`/`update`; landed `55fa01c448` (#2707); tests `crates/actions/tests/w1.rs` |
| W1 inventory and harness seam | EXISTS | `docs/design/data/actions.json`: `site.inventory_list`, `site.publish_page` (distinct-reviewer approval gate `site.publish_page`, target `page_spec/<doc_id>`, posts `site.page_bundle/1` to `tenant.settings.site_inventory.harness_url`) |
| Deterministic site plan/publish/verify | EXISTS | `site.plan`/`site.publish`/`site.verify` in `docs/design/data/actions.json`; `crates/actions/src/site/{plan,publish,verify}.rs` (branch `site/<site>`, one PR, adopt same plan, never merge); `migrations/0191_site_publish.sql:site_publish` (RLS ENABLE+FORCE); landed `41f966f24e` (#2577) |
| Document store and revisions | EXISTS | `crates/actions/src/documents/actions.rs`; `crates/store/src/document.rs`; `documents.compose/create/update/publish/revision_*` |
| BLOG-PROGRAMME | EXISTS | `crates/actions/src/blog/` plus `crates/actions/src/{blog_start,blog_commission}.rs` (38 `blog.*` actions registered in `docs/design/data/actions.json`); `crates/blog/src/{model,claim_map,figure,render,review,vocabulary,index_check}.rs`; `migrations/0167_blog_evidence.sql` (5 tables); workflows `blog.research`/`blog.divergent_authoring`/`blog.review` in `seed/processes/workflows/catalogue.yaml`; `seed/processes/types/blog_article.yaml`; `seed/catalogue.json:blog_programme,blog_article`; `docs/architecture/blog-programme/manifest.json` (8 models, 11 artefacts, 5 processes) |
| Media/produce/storyboard/narration/music/decks | EXISTS | `docs/design/data/actions.json`: `media.*` (23), `produce.*` (15), `storyboards.*` (12), `narration.*` (4), `music.*` (3), `decks.*` (4), `studio.*`; browser `apps/media/src/browser/cdp.rs` |
| Research, benchmark, eval | EXISTS | `research.repo_snapshot`/`repo_read`/`web_capture`… (`crates/actions/src/integrations/research_evidence.rs`); `crates/domain/src/benchmark/mcnemar.rs`, `crates/domain/src/eval/climb.rs`; `benchmark_runs.*`, `eval_*` |
| Email, approval, delivery governance | EXISTS | `email.send` (`crates/actions/src/email.rs`; single recipient, server-side `email_suppression` check, one `email_send` + one `usage_event` per send); `migrations/0193_email_sender.sql`, `0194_email_suppression.sql`, `0195_email_send.sql`; `lead.capture`; `approvals.request`/`approvals.decide`; `development_projects.*`; `verify.command`; `crates/actions/src/integrations/github.rs` |
| Workflow, agents, prompts | EXISTS | `crates/workflow/src/engine.rs`; `workflows.*`, `agent.run`, `prompt_recipes.*`, `capability_agents.*`, `inference.chat`, `feedback.*`, `runs.*`; `seed/role-agents.json` |
| Register and registration pins | EXISTS | `seed/programme.json` has 71 projects incl. `W1`, `BLOG-PROGRAMME`, `M5A`, `M5B`, `M5C`, `M5T`, `M5V`, `M4`, `M8`, `C1`; no `CONTENT`; counts pinned at `crates/actions/tests/programme_refresh.rs:52`, `crates/store/src/seed_programme.rs:795`, `crates/store/tests/seed_programme.rs`, `crates/store/tests/seed_runnability.rs`; M8 precedent #2779 (closed) |
| Register tooling precedent | EXISTS | `scripts/model-artefacts.py`, `scripts/ci/check-modelling-skills.py`, `scripts/ci/bpmn-validate.py`; `docs/architecture/blog-programme/`; `scripts/build-coverage.py`, `docs/design/scripts/check-coverage.cjs` |
| Channel-neutral content spec `/2` and content documents | EXISTS (local source; merged in PR #3449 `b9b96f9849`, deployed 2026-12-25) | `PAGE_SPEC_SCHEMA_V2` (`crates/actions/src/site/page_spec.rs`); `content.content_brief/1` (`crates/actions/src/site/content_brief.rs`); `content.evidence_ledger/1`, `content.figure_plan/1`, `content.qa_report/1`, `content.architecture_audit/1` and `content.video_input_pack/1` in `crates/actions/src/content/` and `crates/actions/tests/content_*.rs`; **19 `content.*` actions** registered in `docs/design/data/actions.json` (`content.benchmark_record`, `content.copy_check`, `content.evidence_check`, `content.evidence_ingest`, `content.evidence_revise`, `content.figure_check`, `content.leaderboard_snapshot`, `content.newsletter_preview`, `content.newsletter_send`, `content.page_cleanup`, `content.page_commit`, `content.page_merge`, `content.page_open_pr`, `content.page_render`, `content.page_status`, `content.public_link_check`, `content.render_chart`, `content.seo_a11y_check`, `content.video_input_pack`) |
| Core checks, renderers, QA, build/verify, delivery actions | EXISTS (local source; WP1/WP2/WP4 merged in PR #3449 `b9b96f9849` and deployed 2026-12-25; WP3 built locally 2026-12-25 in session 31, preflight pending) | 23 `content.*` actions registered in `docs/design/data/actions.json` (1419 actions) — the WP1–WP4 set plus WP3 `content.qa_record` and `content.build_verify` and WP5 `content.page_list`/`content.page_get` — and `media.qa_page` (`media.*`, browser QA runner in `apps/media/src/browser/qa_page.rs`); QA report `content.qa_report/1` and plan-sha gate `qa_gate_tx` (`crates/actions/src/content/qa.rs`); build report `content.build_report/1` and delivery gate `delivery_build_gate` (`crates/actions/src/content/build_verify.rs`); tests `content_qa.rs`, `content_build_verify.rs`, `apps/media/tests/qa_page.rs` (runtime pending preflight) |
| Delivery ledger table | ABSENT | no `content_delivery` in `migrations/` |
| Newsletter send composition | EXISTS (local source; merged in PR #3449 `b9b96f9849`, deployed 2026-12-25; live send live-pending) | `content.newsletter_preview` and `content.newsletter_send` (`docs/design/data/actions.json`; `crates/actions/src/content/newsletter.rs`), composing the existing `email.send` behind a distinct-human approval gate, stored consent and `email_suppression` checks; tests `crates/actions/tests/content_newsletter.rs`; harness `scripts/ci/tests/content_wp4.sh`; no live send is claimed |
| Video-input pack hand-off | EXISTS (local source; merged in PR #3449 `b9b96f9849`, deployed 2026-12-25) | `content.video_input_pack` served in `docs/design/data/actions.json` with the `content.video_input_pack/1` manifest (`crates/actions/src/content/video_inputs.rs`; tests `crates/actions/tests/content_video_inputs.rs`) |
| Seeded content card type, workflow, prompt pack | EXISTS (local source; built 2026-12-25 session 31, preflight pending) | `content_publication` card type in `seed/catalogue.json` (88 card types); `seed/processes/types/content_publication.yaml` (READY/DOING/QA/DONE SOPs + process agent); `content.publication` workflow in `seed/processes/workflows/catalogue.yaml` (foreach/condition/gate nodes, bounded loop 3; generated `seed/processes/manifest.yaml` 296 entries); versioned prompt/checklist pack under `seed/prompts/content-production/` + 8 fresh-agent roles in `seed/role-agents.json`; tests `crates/actions/tests/content_roles.rs`, `content_workflow.rs` |
| Workbench UI | EXISTS (local source; built 2026-12-25 session 31, preflight pending) | `apps/web/src/screens/content.rs` (`ContentWorkbenchScreen`) mounted at `/content` in `apps/web/src/app.rs`; reads `content.page_list` and `content.page_get` only, controls from `GET /api/actions`; Playwright `apps/web/e2e/content-workbench.spec.ts::renders_status_from_actions`; walk disposition `apps/walk/src/destinations/content.js` + `@route=/content` scenario |
| Content architecture register and design checker | EXISTS | `docs/architecture/content/manifest.json` (with `artefacts/`, `models/`, `processes/`) and `scripts/ci/check-content-plan.py` are present in the repository |

## Ownership and adoption

**Decision — proposed new project row `CONTENT` (working name "Content production").** The
channel-neutral core is owned by no existing row: W1 owns the website `site.*` actions and the
harness seam; BLOG-PROGRAMME owns the blog seam; M5A/M5T/M5V own content creation, the tool
estate and the video studio; M4 owns email, consent and campaigns; M8 owns approved strategy
claims and brand identity; M5B/M5C own analysis and website review; C1 owns measurement. The M8
precedent (#2779, ruling 31) is a new row for a new capability, and roadmap ruling 25 forbids an
umbrella `MERQI-V2` row. Therefore this plan records a **proposed project row `CONTENT`** with
channel specifics remaining on the existing rows; **no umbrella merqi row is created**, and **no
existing row is re-scoped**. The ownership decision is verified by
`python3 scripts/ci/check-content-plan.py --continuity`.

**Registration is deferred to the first build unit.** This design lane is docs-only; at baseline
`seed/programme.json` has 71 projects and no `CONTENT` row, and the count is pinned by tests. The
first build unit (WP1) performs this exact registration checklist:

1. `seed/programme.json` — add the `CONTENT` project (name "Content production", description,
   `programme_stage: delivery`, `status: active`, `repo_url`, and `meta`: `plan`
   `docs/plans/content-production.md`, `track`, `tranche`, `adm_phase: A`, `measured_status:
   proposed`, `plan_status: planned`, `depends_on`, `issues`, `expected_outputs`, `gate`); the
   project count moves 71 → 72.
2. `seed/programme-definition.json` — add the `CONTENT` project metadata (`adm_phase`,
   `programme_stage`) and include it in the tranche-15 exit text where the other content rows are
   named.
3. Pinned count tests — update `crates/actions/tests/programme_refresh.rs` (created, boards,
   skipped, project count 71 → 72), `crates/store/src/seed_programme.rs` (definition project count
   71 → 72), `crates/store/tests/seed_programme.rs` (created/skipped 72 → 73, projects 71 → 72)
   and `crates/store/tests/seed_runnability.rs` (created/skipped, boards, projects 71 → 72).
4. `scripts/build-coverage.py` — add the `CONTENT` planned entry (status `planned`, evidence
   `docs/plans/content-production.md` and the inception files, and its gap) so the generated
   `docs/design/data/coverage.json` carries the project; regenerate `docs/design/data/issues.json`
   with the open first unit. `docs/design/scripts/check-coverage.cjs` asserts
   `summary.projects.uncovered == []` — **a non-built project with no open unit fails** ("a
   non-built project has no open unit"), so the first build-unit issue must be open in the same
   lane or before the registration lands.
5. `docs/plans/00-INDEX.md` and `docs/plans/inception/README.md` — add the content-production plan
   and inception record; create the `CONTENT` project label if absent (measured 2026-12-16:
   `M8` and `M5T` labels exist, `CONTENT` absent).
6. Re-run `python3 -I scripts/check-output-standard.py`, `python3 -I scripts/check-registers.py
   --snapshot docs/design/data`, `python3 scripts/build-coverage.py --check` and
   `node docs/design/scripts/check-coverage.cjs` (as applicable in the build unit's gate).

**Channel specifics stay with existing rows.**

| Surface | Owner row | What CONTENT does |
|---|---|---|
| `site.*` actions, `site.page_spec/1`, `site.inventory_list`, `site.publish_page` seam | W1 | extends the spec to proposed `/2` (keeps `/1` legacy); keeps the W1 seam unchanged and green |
| Blog actions, five typed evidence tables, workflows, publish pattern | BLOG-PROGRAMME | reuses unchanged; no fork of contract, paths or kinds |
| Content creation, tool estate | M5A, M5T | references assets/tools; no re-implementation |
| Video editing, rendering, timeline | M5V | receives a video-input pack and timeline hand-off; CONTENT renders nothing |
| Email transport, consent, campaigns | M4 | composes `email.send` + `email_suppression` + approval for newsletter issues; no new transport |
| Approved claims, brand identity | M8 | reads approved claims/sources; does not fork claims approval |
| Content analysis, website review | M5B, M5C | reuses `analyse.*` / `webdesign.*` patterns |
| Measurement | C1 | measures flow/quality via existing instruments |

**Adoption list (verified 2026-12-16 with `gh issue view`).** Open related issues are adopted or
referenced, not duplicated; closed related issues are cited, not reopened.

| Issue | State | Title | Disposition in CONTENT |
|---|---|---|---|
| #2433 | open | storyboards: draft from brief, panel authoring, assets and snapshots | adopted by the video-input channel (`ADOPTED-EXISTING`), referenced by the hand-off pack; not duplicated |
| #2738 | open | produce: timed film storyboards, chapter timelines and the persona-film plan | adopted/referenced by video-input; M5V hand-off |
| #2746 | open | produce: scene-to-action manifests, Gherkin feature authoring and derived readiness | adopted/referenced by video-input; M5V hand-off |
| #2742 | open | decks: theme tokens, Office .thmx/.potx export and persisted render | adopted by the other-multimedia channel; deck export/theme stays with it |
| #2484 | open | analyse: named vlm and ocr actions consume the tenant registrations | referenced as content-analysis reuse; not duplicated |
| #2711 | open | media: the demo film — work package | referenced as a video-input neighbour; not duplicated |
| #2935 | open | produce: demo-film integration, verification and hardening — committed assets, film wiring, selector documents and verify-recording | adopted/referenced by the video-input channel and M5A film work; not duplicated |
| #2439 | open | projects: clone, draft, from-intent, child ordering and deliverable CRUD | referenced as a related platform surface; not duplicated |
| #2652 | closed | W1 — the page spec, the site inventory and the governed publish seam | W1 landed at #2707 (`55fa01c448`); extended, not reimplemented |
| #2574 | closed | blog: one commissioned article runs research, authoring, review and the publish plan | blog pipeline landed; reused unchanged |
| #2779 | closed | roadmap: the merqi v2 studio roadmap on the existing rows and the M8 strategy + brand capability | precedent for the CONTENT row (ruling 31) and roadmap rulings 25/33 |
| #1290 | open | Programme backlog (rollup) | programme rollup for traceability |

## Requirements

Requirement ids are frozen for the architecture design and the issue map; the architecture design
must carry the same ids so `scripts/ci/check-content-plan.py --traceability` can bind them.

| Req | Requirement | WP | Acceptance |
|---|---|---|---|
| R1 | A channel-neutral content spec schema `/2` extending W1 `site.page_spec/1` with typed closed blocks, channel/target refs and no raw HTML, while `/1` stays accepted as legacy | WP1 | CONTENT.1 |
| R2 | A `content.content_brief/1` document names channel, audience, goals, claims/messages, caveats, i18n policy and target binding | WP1 | CONTENT.1 |
| R3 | A `content.evidence_ledger/1` document records pinned sources (repo/ref/commit/path/sha256), claims, decisions and typed open questions | WP1 | CONTENT.2 |
| R4 | Corrections take precedence through `supersedes` and `content.architecture_audit/1`; a superseded or retracted claim is refused by the evidence check | WP1 | CONTENT.2 |
| R5 | Benchmark records normalise with paired counts checked through existing domain McNemar/paired-delta code, caveats and comparability; a misordered W/L/T is refused | WP1 | CONTENT.3 |
| R6 | A pinned leaderboard snapshot records revision, CSV hash, hidden-row policy, visible stats/median and `official_rank: false`, with reference-only caveats | WP1 | CONTENT.3 |
| R7 | A `content.figure_plan/1` records source→render sha256, renderer version, data refs, alt, caption and dimensions; Mermaid→SVG, chart-from-ledger and HTML 2×/full-page renderers are pinned and checked | WP2 | CONTENT.4 |
| R8 | Deterministic checks gate public-safe copy, evidence/caveats, SEO/a11y + i18n policy, figure provenance and public repo/licence links | WP2 | CONTENT.5 |
| R9 | Browser QA (`media.qa_page` runner) produces `content.qa_report/1` with viewport, overflow, console/network, asset, anchor, click-through and legibility checks, and gates delivery on the matching plan sha | WP3 | CONTENT.6 |
| R10 | A sandboxed workspace build/verify runner runs only repository-admin configured profiles with no write token and no egress default, returning a report and changed build outputs | WP3 | CONTENT.7 |
| R11 | The git delivery lane claims a branch, commits content and build outputs with bounded non-forcing retry, opens one non-draft PR, never merges, reads status once and supports governed approval/cleanup | WP4 | CONTENT.7 |
| R12 | Fresh-agent roles use a versioned prompt/checklist pack; deterministic checks always block; model critique quotes findings with a bounded loop; separation of duties holds | WP5 | CONTENT.13 |
| R13 | A seeded content card type and workflow and a workbench UI expose the spec, checks, QA and delivery state through actions only | WP5 | CONTENT.13 |
| R14 | A versioned repo-native website adapter emits manifest/body/assets to the renderer repository beside W1's unchanged `site.publish_page` seam | WP4 | CONTENT.8 |
| R15 | The blog programme's actions, five typed tables, workflows and publish pattern are reused unchanged | WP2 | CONTENT.11 |
| R16 | A newsletter issue spec, preview/QA and approval-gated send compose `email.send`, `email_suppression` and M4 consent with no new transport and no auto-send | WP4 | CONTENT.9 |
| R17 | A video-input pack hands off brief, script, storyboard, narration/VO, captions, asset manifest and timeline to M5V with no rendering action and adopts the open storyboard/produce units | WP4 | CONTENT.10 |
| R18 | Stills, audio and decks share the figure/asset plan and checks; deck theme/export stays with #2742 | WP2 | CONTENT.11 |
| R19 | The proposed `CONTENT` row is registered by the first build unit with pinned counts/coverage and an open unit, channel specifics stay on existing rows, no umbrella merqi row exists, and open issues are adopted not duplicated | WP1 | CONTENT.12 |
| R20 | Milestones deliver an M1 deterministic vertical slice, M2 orchestration/depth and M3 optional depth, proven by an end-to-end record | WP5 | CONTENT.13 |

## Target design

Every new name in this section is **proposed** and absent from `docs/design/data/actions.json`
at baseline; every reused name exists at baseline. The architecture inception
(`02-architecture-design.md`) settles the final module, action and adapter names and produces the
model-backed register.

### Shared content core

**Content spec and brief.** Extend the W1 page-spec document to proposed schema
`site.page_spec/2`, stored under the existing `documents.meta.page_spec` key and validated by the
existing `prepare_page_spec_tx` hook in `crates/actions/src/site/page_spec.rs` (called from
`documents.compose`/`documents.update`). `/2` keeps the server-owned `tenant` and `review_status`
and adds: `channel` (`website | newsletter | video_input | multimedia`), `locale`, `i18n`
(`en_only | catalogs`), `brief.document_id` (a proposed `content.content_brief/1` document),
`evidence.ledger_document_id`, `figure_plan_document_id`, `target` (`repository_id`, `adapter`,
`base`, `page_path`/issue identity, `route`, `asset_root`, `index_entry`), closed typed `blocks`
(`hero | prose | cards | table | figure | callout | faq | links | chips`; each channel uses its
declared subset), `assets`, `links` and `review_status`. No raw HTML; unknown block kinds,
classes, duplicate ids, unsafe URLs and missing asset references are typed 422 refusals. `/1`
documents remain readable and updatable as legacy (W1 tests in `crates/actions/tests/w1.rs` stay
green). Proposed document formats (all stored through `documents.*`, no content table):
`content.content_brief/1`, `content.evidence_ledger/1`, `content.figure_plan/1`,
`content.qa_report/1`, `content.architecture_audit/1` and `content.video_input_pack/1`. The spec
schema stays at the `site.page_spec` path (extending W1's hook and legacy acceptance) while the
new channel-neutral documents use the `content.*` prefix; the alternative of a separate
`content.content_spec/1` schema is recorded in D17.

**Evidence, claims and corrections.** A proposed `content.evidence_ledger/1` document records:
`sources` (`kind`: repo_file | benchmark_record | leaderboard_csv | web; repository; ref; full
commit; path; sha256; retrieved_at), `claims` (`id`, `text`, `status`: verified | corrected |
retracted, `evidence[{source_id, locator, quote}]`, `supersedes`, `note`), `decisions` (decision,
problem, why, evidence_tradeoff, sources), `benchmarks`, `leaderboards` and `open_questions`.
Proposed action `content.evidence_ingest` (internal write, idempotent by content hash) reads
pinned repository paths through the existing GitHub transport (`crates/actions/src/integrations/github.rs`)
or `research.*` reads and refuses uncommitted worktree data; a missing path is a typed absence
recorded as an open question, never invented data. A grounding audit is a proposed
`content.architecture_audit/1` document (`target_commits`, `decisions`, `corrections` with target
claim, issue, corrected claim, evidence refs and severity, `open_questions`). Proposed
`content.evidence_revise` writes a new ledger revision applying corrections with evidence
(`supersedes`), refusing an unknown claim or a correction without evidence; the prior claim
becomes superseded/retracted and any content citing it fails the evidence check. Internal
provenance stays in the tenant ledger; the renderer never emits internal hashes, paths or hosts
into public copy unless a block explicitly asks for a public-safe source link.

**Benchmarks and leaderboards.** Proposed pure action `content.benchmark_record` parses and
normalises committed benchmark record files (provenance, score, paired, results) into ledger
entries: metrics, scope (`n`, subset, corpus), paired counts derived from counts with a misordered
`W_L_T` array refused, exact paired sign test/CI through the existing
`crates/domain/src/benchmark/mcnemar.rs` and `crates/domain/src/eval/climb.rs`, judge metadata,
`comparable` + `comparability_reason`, caveats, and `ref_kind` (`committed` | `branch`); mixing
committed and branch-rerun labels in one labelled group is refused and branch reruns are labelled
branch. Proposed action `content.leaderboard_snapshot` ingests a pinned URL/revision/CSV document
into a ledger `leaderboards` entry with CSV sha256, hidden-row policy, total/visible counts and
visible median/rank context; it always records `official_rank: false`, requires reference-only
caveat text for comparisons, has a source allowlist/SSRF guard, and provides no submission
automation.

**Figures and assets.** A proposed `content.figure_plan/1` document records each figure: `id`,
`kind` (`mermaid | svg | chart | screenshot | image | model`), `section_id`,
`source_document_id`/`source_sha256`, `render_document_id`/`render_sha256`, `render_path`, `alt`,
`caption`, `width`, `height`, `data_refs` (ledger document/record id and fields), `renderer`
(name, version) and `provenance` (`origin`: data_dashboard | own_page | diagram_source |
chart_data; source_note). Proposed renderers: runner kind `media.render_mermaid` (pinned
`@mermaid-js/mermaid-cli` version in the browser image, no egress by default, SVG safety
validation, source-document input, SVG-document output with sha256/dimensions/renderer version);
an extension of existing `media.render_html` with `device_scale_factor` (1–3), `full_page`,
`clip` and `omit_background` under pixel/byte caps; proposed `content.render_chart` rendering
deterministic bars/grouped-bars/scorecards from ledger data through `crates/render`, refusing
fields absent from the ledger. Proposed pure `content.figure_check` verifies source/render sha
freshness against the referenced documents and ledger, alt/caption/dimensions, SVG without
`<script>` or external refs, data provenance match, and the provenance rule that a
`data_dashboard` figure is never captioned as live product UI and a design mock is never a
product screenshot. The blog figure plan (`crates/blog/src/figure.rs`) is generalised as a pure
pattern; blog kinds and paths stay untouched.

**Deterministic checks.** Proposed pure actions, with findings naming rule, block id, severity
and the pinned checklist version: `content.copy_check` (public-safe copy: API routes, `:port`
literals, 7–40-char commit hashes, internal-suffix hostnames, private IPs, localhost, tenant UUIDs,
environment prefixes, private repository paths, design-mock-as-product claims, developer diary,
required benchmark caveats near tables, audience/tone structural rules; configurable allowlist
with recorded exemptions, deterministic failures blocking, warnings non-blocking);
`content.evidence_check` (every numeric/table/chart claim matches the ledger, required caveats
present, no superseded/retracted claim cited, no mixed committed/branch labels);
`content.seo_a11y_check` (reuses `analyse.site`-style static SEO/a11y checks, internal link
resolution against the plan, i18n policy: `en_only` pages carry no `data-tr*` markers; catalog
mode gated later); `content.figure_check`; and `content.public_link_check` (repository chips and
links must resolve to public, non-fork, allowlisted-licence repositories; reuses the homepage
repository-check semantics as a contract, offline plan check plus optional GitHub metadata mode).

**QA report and gate.** Proposed runner kind `media.qa_page` built on the existing CDP `Session`
in `apps/media/src/browser/cdp.rs`: accepts a stored dist document or a loopback base URL, a page
path set, a viewport matrix and click-through expectations; checks HTTP status, console errors
and page errors, failed requests/assets, horizontal overflow, anchor/fragment targets, internal
links, click-through assertions, and legibility (body text minimum font size with a configurable
threshold defaulting to 16px, clipping/ellipsis overflow, label overlap heuristic, contrast
where computable); produces deterministic `report.json` plus `screenshots.zip` with recorded
sha256; `allow_network` defaults false; per-job page/viewport/byte caps; one Chromium per pod
(existing `LaunchLock`). Proposed `content.qa_record` stores `content.qa_report/1` bound to
`page_plan_sha`, `source_commit` and artifact hashes, refusing `status: pass` if any blocking
check failed. Delivery refuses without a passing report for the same page plan sha. An optional
proposed `content.visual_review` exists only if `inference.chat` image input is verified
supported (D4; M3).

**Build and verify.** Proposed runner kind and action `content.build_verify`: repository_id,
branch/ref and a repository-admin configured profile (the estate website repository profile may
use the source plan's `make build`/`make verify` shape; Rust repositories use the non-compiling
hooks and GitHub-hosted `preflight.yml` as the compile verdict, never local compiling Cargo);
runs in a sandbox with read-only fetch, no write token, no egress by default, non-root and
CPU/mem/wall/output caps; returns a `report.json` (`status`, `commands[argv, exit_code, ms,
tail]`, `changed_files[path, sha256, document_id]`, artifacts); a non-zero verify fails delivery;
arbitrary commands cannot be supplied by the content spec; an unknown runner kind fails
permanently by name.

**Git delivery lane.** Proposed actions: `content.page_commit` (claims the branch first from the
repository branch recipe, writes blobs/trees/commits/refs through the existing GitHub transport,
applies the rendered file plan, adopts a same-plan branch, retries a non-fast-forward commit at
most twice after re-reading base, never forces and never opens a second branch);
`content.page_open_pr` (requires the copy/evidence/figure/SEO checks to be ok and a passing QA
report for the same page plan sha, plus any configured approval; opens or adopts exactly one
non-draft PR carrying the `Closes #<n>` line when configured, the BDD story and per-scenario DoD
evidence and the plan sha; refuses a changed plan on an open branch; never merges);
`content.page_status` (one bounded read of branch head, PR state and check runs, no wait loop).
A proposed `content_delivery` table is claimed only if a measured need appears for idempotent
lookup, UI listing or audit joins (expand-only migration, `tenant_id` default
`app_current_tenant()`, `ENABLE` + `FORCE ROW LEVEL SECURITY` with the `tenant_isolation` policy
like `migrations/0191_site_publish.sql:site_publish`, unique open lane per repository/branch and
plan adoption lookup; proposed events `content.page.committed`, `content.page.build_verified`,
`content.page.pr_opened`, `content.page.status_checked`, `content.page.merged`,
`content.page.abandoned`). Governance: `content.public_link_check` runs before PR; approval gates
compose `approvals.request`/`approvals.decide` with distinct principals (no self-approval); a
proposed human-gated `content.page_merge` exists only with an explicit approved gate and
merge-queue semantics, never automatic; after merge a cleanup action removes the head branch and
records the delivery closed; documents/artifacts follow a stated retention policy.

**Roles, prompts and workflow.** Versioned prompt assets and a checklist pack (proposed under
`seed/prompts/content-production/` or the built-in prompt catalogue path used by
`prompt_recipes`, pinned by `checklist_version` and installed through `prompt_recipes.*` and
`seed/role-agents.json`) cover the fresh-agent roles: content researcher, grounding auditor, copy
editor, visual designer, benchmark records, writer, visual QA and verifier. Each role declares
purpose, input/output schemas, a strict allowed-action list and refusal rules. Iteration
protocol: brief/evidence ingest → grounding audit and corrections → figure/asset plan and renders
→ render → deterministic checks → browser QA → fresh editor critique with quoted failing text or
screenshot region and a bounded rewrite loop (at most 3 attempts, failing blocks only, re-render
and re-check each attempt) → delivery gates (commit → build/verify → build-output commit → open
PR). Deterministic failures are never overridden by model prose; builder and certifier are
separate principals. Proposed seeded card type `content_publication` (`seed/catalogue.json`) with
`seed/processes/types/content_publication.yaml` (READY/DOING/QA/DONE SOPs, process agent with
strict allowed actions) and proposed workflow `content.publication` in
`seed/processes/workflows/catalogue.yaml` using the existing engine (`crates/workflow/src/engine.rs`),
`agent.run`, `foreach` fan-out, condition and gate nodes and bounded loops; generated
`seed/processes/manifest.yaml` and drift tests update with it. Workbench UI: proposed screen
under `apps/web/src/screens/` plus read actions `content.page_list`/`content.page_get`, showing
spec status, check findings, QA artifacts and delivery state/PR link; controls come only from
`GET /api/actions`; no hand-written API routes and no fixtures.

### Channel adapters

**Website and landing pages.** A versioned repo-native adapter (working name
`homepage_manifest_v1`, fixed by the architecture design) renders a `website` spec into the
renderer repository's source contract: manifest front-matter, a `<main>` body of adapter-rendered
blocks only (no scripts, no runtime Mermaid, no external assets, no inline event handlers), asset
file paths under the target asset root, an optional bounded index-entry patch, and a file plan.
Per D12 ruling 5 conveyor authors and the `websites` repository (private) renders; the homepage
manifest contract is the fixture precedent; the adapter is contract-tested against a fixture at a
pinned commit and a renderer change is a harness request. W1's landed `site.publish_page` HTTP
seam is kept for legacy `site.page_spec/1` page specs; a `/2` content spec is delivered through
this repo-native path, and `site.publish_page` refuses a `/2` document with an actionable
`content_spec_delivery_lane` error naming `content.page_render` and `content.page_open_pr`. Build
outputs (e.g. committed `dist/`) are produced by `content.build_verify` using the repository's
own profile and committed to the same branch by the delivery lane; the adapter never synthesises
build output and never edits build scripts, hosting or cluster configuration.

**Blog articles.** BLOG-PROGRAMME is reused unchanged: its `blog.*` actions
(`crates/actions/src/blog/`), five typed evidence tables (`migrations/0167_blog_evidence.sql`),
workflows (`blog.research`, `blog.divergent_authoring`, `blog.review`), article contract and
publish pattern. No blog paths, kinds, seven-beat contract or tests are forked or rewritten; the
shared core references it only as a neighbour and reuses generic pure patterns recorded in its
own module.

**Newsletter and email issues.** A `newsletter` spec plus a proposed `content.content_brief/1`
names subject, recipients/audience rule, plain-text and optional HTML body, consent policy and
caveats. Preview renders through the existing render path and QA runner profile. A proposed
`content.newsletter_send` gate composes the existing `approvals.request`/`approvals.decide` and
`email.send` actions: it requires a current approval for the issue version by a distinct reviewer,
an approved recipient set and the tenant's consent/suppression state, then calls the existing
single-recipient `email.send` per recipient (each send writes one `email_send` and one
`usage_event`; `email_suppression` is checked server-side and refuses `422 recipient_suppressed`
with zero network calls). No new transport, no bulk/automatic send; M4 owns campaigns and consent
capture, and D12 ruling 11 keeps the Microsoft 365 sender behind `email.send`.

**Video-input packs.** A proposed `content.video_input_pack/1` manifest document packages the
inputs a video production consumes: brief/spec, script, storyboard reference (adopting #2433 and
#2738), narration/VO references (existing `produce.speech` / `narration.*`), caption references
(existing `media.captions` / `media.export_captions`), music/audio where relevant
(`music.*`, `media.*`), an asset manifest with source and render hashes, and a timeline hand-off
to M5V's revisioned timeline document (D11). It references existing `produce.*`, `storyboards.*`,
`narration.*`, `media.*` and `decks.*` actions and adopts #2433, #2738, #2746, #2711 (#2484 and
#2439 referenced). It exposes no video-rendering action and produces no render output; M5V owns
rendering, and D19 records the owner's decision of 2026-12-30 on SPEC_V2 D84.

**Other multimedia.** Stills, audio and decks use the shared `content.figure_plan/1` and checks:
existing `produce.still`, `media.generate_image`, `media.generate_svg`, `produce.speech`, the
`media.*` audio actions and `decks.render`; deck theme tokens and Office export remain owned by
open issue #2742. Provenance, alt/caption/dimensions and public-link/licence checks apply
equally.

## Data and action contracts

**Reused (existing at baseline — names resolve in `docs/design/data/actions.json`, `migrations/`
or the cited source path).**

| Name | Kind | Existing evidence | Use |
|---|---|---|---|
| `documents.create`, `documents.compose`, `documents.update`, `documents.get`, `documents.list`, `documents.publish`, `documents.request_publish`, `documents.revision_*` | actions | `docs/design/data/actions.json`; `crates/store/src/document.rs` | store and version the content spec and all content documents |
| `site.page_spec/1` hook (`prepare_page_spec_tx`) | document schema + hook | `crates/actions/src/site/page_spec.rs`; `crates/actions/src/documents/actions.rs` | W1 spec validation extended to `/2`; `/1` legacy |
| `site.inventory_list`, `site.publish_page` | actions | `docs/design/data/actions.json`; `crates/actions/src/site/page_spec.rs` | W1 inventory and kept HTTP harness seam |
| `site.plan`, `site.publish`, `site.verify`; `site_publish` table | actions; table | `crates/actions/src/site/{plan,publish,verify}.rs`; `migrations/0191_site_publish.sql` | reused deterministic plan/sha, single-PR adoption, never-merge and RLS patterns |
| `blog.*` (38), `blog_claim`, `blog_artefact`, `blog_open_question`, `blog_article_evidence`, `blog_review`, `blog.research`, `blog.divergent_authoring`, `blog.review` | actions; tables; workflows | `crates/actions/src/blog/mod.rs`; `migrations/0167_blog_evidence.sql`; `seed/processes/workflows/catalogue.yaml` | blog channel reused unchanged |
| `media.render_html`, `media.generate_svg`, `media.generate_image`, `media.inspect_app`, `media.run_gherkin`, `media.record_browser`, `media.captions`, `media.export_captions`, `media.transcribe`, `media.*` | actions | `docs/design/data/actions.json`; `crates/actions/src/media.rs`; `apps/media/src/browser/` | render, QA and media primitives |
| `produce.*` (15), `storyboards.*` (12), `narration.*` (4), `music.*` (3), `decks.*` (4) | actions | `docs/design/data/actions.json` | video-input and multimedia assets referenced by hand-off |
| `research.repo_snapshot`, `research.repo_read`, `research.web_capture`, `research.media_search`, `research.media_transcript`, `research.papers_search`, `research.book_query`, `research.artifact_lookup` | actions | `docs/design/data/actions.json`; `crates/actions/src/integrations/research_evidence.rs` | pinned evidence reads |
| paired statistics | domain modules | `crates/domain/src/benchmark/mcnemar.rs`; `crates/domain/src/eval/climb.rs` | benchmark normalisation |
| `email.send`; `email_sender`, `email_suppression`, `email_send` | action; tables | `crates/actions/src/email.rs`; `migrations/0193_email_sender.sql`, `0194_email_suppression.sql`, `0195_email_send.sql` | newsletter send and suppression |
| `approvals.request`, `approvals.decide`; `development_projects.*`; `verify.command`; `agent.run`; `prompt_recipes.*`; `capability_agents.*`; `workflows.*`; `runs.*`; `feedback.*`; `inference.chat` | actions | `docs/design/data/actions.json` | review gates, delivery governance, workflow, agent and prompt lifecycle |
| GitHub transport; workflow engine | module | `crates/actions/src/integrations/github.rs`; `crates/workflow/src/engine.rs` | delivery lane and seeded workflow |
| `seed/programme.json`, `seed/programme-definition.json`, pinned count tests, `scripts/build-coverage.py`, `docs/design/scripts/check-coverage.cjs` | data/tests/scripts | baseline paths | registration checklist (WP1) |

**Proposed (none exists at baseline; do not claim these in `docs/design/data/actions.json`).**

| Proposed name | Kind | Contract | WP |
|---|---|---|---|
| `site.page_spec/2` | document schema (`meta.page_spec`, via `documents.compose`/`update`) | typed blocks, channel, target, refs, i18n; `/1` legacy | WP1 |
| `content.content_brief/1` | document format | channel, audience, goals, claims/messages, caveats, target | WP1 |
| `content.evidence_ledger/1` | document format | sources, claims, decisions, benchmarks, leaderboards, open questions | WP1 |
| `content.architecture_audit/1` | document format | target commits, decisions, corrections, open questions | WP1 |
| `content.evidence_ingest` | action (internal write, idempotent by content hash) | pinned paths/commit → ledger document; typed absence | WP1 |
| `content.benchmark_record` | action (pure read) | record files → normalised benchmark entries, paired stats, caveats | WP1 |
| `content.leaderboard_snapshot` | action (internal write, idempotent by bytes hash) | pinned source/CSV → leaderboard entry, `official_rank: false` | WP1 |
| `content.evidence_revise` | action (internal write) | ledger + audit → new revision with `supersedes` | WP1 |
| `content.figure_plan/1` | document format | figures with source/render sha, alt/caption/dimensions, data refs, provenance | WP2 |
| `content.render_chart` | action (internal write, idempotent) | chart spec + ledger → SVG/PNG document, sha, dimensions | WP2 |
| `content.figure_check` | action (pure read) | provenance, freshness, alt/caption/dimensions, SVG safety, origin rules | WP2 |
| `media.render_mermaid` | runner kind (proposed) | source document → static SVG document, renderer version, sha, dimensions | WP2 |
| `media.render_html` extension (`device_scale_factor`, `full_page`, `clip`, `omit_background`) | extension of existing runner kind | 1–3×, full-page, clip, pixel/byte caps | WP2 |
| `content.copy_check`, `content.evidence_check`, `content.seo_a11y_check` | actions (pure read) | findings `{ok, findings[], checklist_version}` | WP2 |
| `content.public_link_check` | action (pure read / optional metadata) | public repo, licence, fork and allowlist findings | WP4 |
| `content.qa_report/1` | document format | page plan sha, source commit, profile, checks, status, artifacts | WP3 |
| `media.qa_page` | runner kind (proposed) | dist/base URL + paths + viewports + checks → `report.json` + `screenshots.zip` | WP3 |
| `content.qa_record` | action (internal write) | runner result → `content.qa_report/1`; refuses pass on failed check | WP3 |
| `content.build_verify` | runner kind + action (proposed) | repo/ref/profile → report + changed build outputs; sandbox, no write token, no egress | WP3 |
| `content.page_commit`, `content.page_open_pr`, `content.page_status` | actions (proposed) | branch/commit, one PR never merged, single bounded status read | WP4 |
| `content_delivery` | table (proposed, only if measured) | expand-only, RLS ENABLE+FORCE, open-lane and plan adoption keys | WP4 |
| `content.page_render` | action (proposed) | spec + adapter profile → source document + file plan + `page_plan_sha` | WP4 |
| `content.newsletter_send` | action/gate (proposed) | approval + recipient set + consent → per-recipient existing `email.send`; no transport | WP4 |
| `content.video_input_pack/1` | document format (proposed) | brief, script, storyboard, narration/VO, captions, asset manifest, timeline hand-off | WP4 |
| `content.page_list`, `content.page_get` | actions (proposed reads) | workbench summaries/details from docs and delivery state | WP5 |
| `content_publication` card type; `content.publication` workflow | seed card type + workflow (proposed) | `seed/catalogue.json`, `seed/processes/types/content_publication.yaml`, workflow catalogue | WP5 |
| prompt/checklist pack | seed assets (proposed) | versioned role prompts and `checklist_version` | WP5 |
| `docs/architecture/content/` | architecture register (created by this design lane) | manifest, models, artefacts, processes | design lane |
| `scripts/ci/check-content-plan.py` | checker (created by this design lane) | definition, continuity, issue-map, issues, traceability | design lane |

## Decisions and rationale

D1–D14 carry the page-production input plan's decisions, re-grounded; D15–D21 add the
channel-generalisation and governance decisions.

| ID | Decision | Choice | Alternatives | Consequence | Source |
|---|---|---|---|---|---|
| D1 | W1 seam vs repo-native delivery | Keep W1's `site.publish_page` HTTP seam for legacy `site.page_spec/1` page specs; add a repo-native adapter and git delivery path for `/2` content specs | replace the W1 seam; render in conveyor | W1 tests stay green; `/1` stays on the seam and `/2` on the repo-native lane; a `/2` document sent to the seam is refused naming `content.page_render`/`content.page_open_pr`; a renderer change is a harness request | input plan D1; `docs/plans/web-presence.md`; W1 |
| D2 | Spec `/2` compatibility | Accept `/1` as legacy on read/update; write `/2` for new drafts; no dual-write shim | keep `/1` only; dual-write | forward-only; W1 documents remain valid; one hook | input plan D2; W1 `PAGE_SPEC_SCHEMA` |
| D3 | Mermaid renderer | Pin `@mermaid-js/mermaid-cli` in the browser image; measure size/security; dedicated image only if needed | vendored/in-tree renderer; loose version | reproducible static SVG; no runtime JS | input plan D3 |
| D4 | Vision legibility review | Verify `inference.chat` image support first; ship deterministic legibility checks now; optional visual review only when proven | gate on vision model now | deterministic checks block; no unverified provider dependency | input plan D4; `inference.chat` |
| D5 | Build/verify sandbox | Repository-admin configured profiles only; no write token; no egress default; fixed images; caps; Rust uses non-compiling hooks + GitHub preflight | arbitrary commands from the spec; egress open | bounded code execution; no local compiling Cargo | input plan D5; root CLAUDE.md |
| D6 | Status and merge authority | Single bounded status read; never auto-merge; merge human-gated; optional merge action only with explicit approval and merge-queue semantics | CI watch loops; auto-merge | no waiting; PR is the human gate | input plan D6; W1 `site.publish` pattern |
| D7 | Renderer adapter drift | Contract fixture pinned to a known renderer commit; renderer changes are harness requests | mirror the build script in conveyor | adapter stays a contract consumer | input plan D7; D82 |
| D8 | Benchmark record formats | Start with the committed record shape plus a generic JSON mapping; typed parser failures with open questions; refuse inconsistent paired arrays | one rigid parser; ignore unknown shapes | no fabricated numbers; honest open questions | input plan D8 |
| D9 | Serial workflow engine | Use existing `foreach` fan-out and resumable stages; add a parallel node only if measured slow | engine rewrite now | no engine change; managed latency | input plan D9; `crates/workflow/src/engine.rs` |
| D10 | Copy-check exemptions | Per-adapter/audience allowlist with recorded exemptions; deterministic failures block, warnings do not; never weaken all checks | no exemptions; all warnings block | avoids false positives without weakening the gate | input plan D10 |
| D11 | Tone vs deterministic judgment | Deterministic checks always gate; fresh-agent critique quotes failing text/region; bounded rewrite loop; separation of duties | model overrides checks; single-pass | reproducible gates plus honest editorial review | input plan D11; blog review convergence |
| D12 | Official rank and hidden rows | Record source revision, hidden-row policy and comparability; never assign official rank; require reference-only caveats; no submission automation | scrape and claim rank | honest comparison; no overclaim | input plan D12 |
| D13 | Evidence provenance | Pinned commits/branches only with `ref_kind`; uncommitted/worktree reads refused; branch reruns labelled branch; evidence check refuses mixing | accept worktree data | reproducible evidence; no stale claim | input plan D13 |
| D14 | Milestone scope/effort | Build M1 in order with parallel U5/U10/U12; no unit expands into renderer/cluster edits; stop at unit boundaries with handoffs | one huge unit; all channels at once | bounded delivery; five work packages | input plan D14; issue-create rule |
| D15 | Ownership | Proposed new project row `CONTENT` (working name "Content production") registered by the first build unit; channel specifics stay on W1, BLOG-PROGRAMME, M5A/M5T/M5V, M4, M8; no umbrella `MERQI-V2` row | extend one existing row; umbrella merqi row | one owning row for the core; no re-scope or duplicate | M8 precedent #2779; roadmap rulings 25, 31, 33; assignment plan |
| D16 | Website target | Conveyor authors; the `websites` repository (private) renders per D12 ruling 5; versioned repo-native adapter emits manifest/body/assets; homepage manifest contract is the fixture precedent; W1 HTTP seam kept | only W1 HTTP harness; conveyor renders | renderer stays external; both seams share one spec | D12 rulings 5, 13; D82; assignment plan |
| D17 | Shared contract | One channel-neutral spec extending `site.page_spec/1` to `/2` in `documents.meta.page_spec`; new neutral documents use `content.*` formats; document-first, at most one proposed delivery ledger if measured | per-channel specs; a table per document | one record per fact; no speculative tables; `/1` legacy | W1 D1/P10; source plan; assignment plan |
| D18 | Newsletter | Compose `email.send` + `email_suppression` + M4 consent + distinct approval; issue spec/preview/QA; no new transport; no auto-send | new newsletter transport; auto-send; campaign fork | delivery stays governed; suppression enforced | D12 ruling 11; `crates/actions/src/email.rs`; M4 |
| D19 | Video authority | Decided by the owner on 2026-12-30 (`M5V-VIDEO`): M5V renders; CONTENT supplies video-input packs and hand-off only; D84 stays in force for other projects (M5T's `media.generate_video` was not part of the question); no provider for new footage is designated yet | render in CONTENT; ignore video | no render action here | `docs/plans/architecture/owner-decisions-2026-12-30-m5v-video.md`; SPEC_V2 D84; merqi D10, D11, D12 |
| D20 | Gates and duties | Deterministic checks always block; corrections supersede brief; fresh-agent verdicts quote findings; max 3 bounded rewrites on failing parts only; builder ≠ certifier; distinct approver; no auto-merge/auto-send; public-safe redaction; link/licence check | self-review; auto-merge/send; prose override | enforceable gates with human and distinct-principal duties | input plan §3.5; W1 D4; P4/P8 |
| D21 | Milestones | M1 deterministic vertical slice (website page end to end, no LLM workflow); M2 orchestration and depth; M3 optional (i18n catalogs, vision review, parallel branches) | workflow first; all channels in M1 | proves seams before orchestration; bounded M1 exit | source plan §5; assignment plan |

## Milestones

**M1 — deterministic vertical slice (website page end to end).** One page-shaped item (hero,
prose, Mermaid diagram, data chart at 2× PNG, benchmark table with caveats, limits callout,
links) written into the target repository's source shape, visually QA'd, built/verified by the
repository's own build profile, and opened as exactly one PR with evidence — without relying on an
LLM workflow. Units in order: U1, U5, U2, U4, U6, U7, U10, U11, U12, U13, U17 (REG1 registration
first in WP1; U5/U10/U12 may run in parallel with U1/U2, per D14). Package-wise the issue-map
sequence governs claiming: WP1 and WP3 can start in parallel, WP2 follows WP1, WP4 follows
WP1–WP3, WP5 follows all four. Exit criteria: M1 unit tests
plus registry/parity/migration checks green on preflight/CI; `content.page_render` output loads
in the adapter contract fixture; `media.qa_page` passes desktop and mobile with a screenshots
artifact; `content.build_verify` returns a passing repository verify and changed build outputs;
`content.page_open_pr` opens one PR with `Closes`/BDD/DoD and refuses when a check, QA or caveat
is removed; no merge is performed and no production page is altered in the proof branch.

**M2 — orchestration and depth.** Prompt/checklist pack U3 (may land early), grounding audit and
corrections U8, leaderboard snapshot U9, delivery governance/public-link/cleanup U14, seeded
`content_publication` workflow/card type and fresh roles U15, workbench UI U16; plus channel
depth: newsletter issue spec, preview/QA and approval-gated send (CA1); video-input pack hand-off
(CA2); the website adapter contract bound to the `websites` repository fixture (CA3); other
multimedia asset plan (CA4); blog reuse boundary verification (CA5). Exit criteria: the seeded
workflow installs and runs a fixture brief end to end with fresh agents and bounded loops; a
correction supersedes a brief claim before write/delivery; the newsletter send refuses without a
distinct approval and reaches no suppressed recipient; the video-input pack hands off to M5V
without rendering; the UI renders status from actions only.

**M3 — optional depth.** i18n catalog mode (`catalogs` with key-complete gating), optional
vision-based legibility review (`content.visual_review`) only if `inference.chat` image input is
verified supported, and bounded parallel workflow branches only if measurement shows the serial
engine is the blocker. Each M3 item requires its own measured need. A video capability in CONTENT
would need a new owner decision: D19 leaves rendering to M5V.

## Acceptance criteria

Project-level acceptance; scenario ids `CONTENT.1`–`CONTENT.13` are distinct from the design
issue's `content.1`–`content.9`. Each `Verify:` names a planned suite (to create) or an existing
check.

```gherkin
Feature: a channel-neutral content-production core delivers checked content to each channel

  @verify=CONTENT.1
  Scenario: a content spec is valid at /2 and legacy /1 stays accepted
    Given a W1 page spec document at schema site.page_spec/1
    When a content spec draft is composed at /2 with typed blocks and a channel target
    Then it stores schema /2 with server-owned tenant and review status and every referenced brief, evidence and figure document active in the tenant
    And /1 documents are still read and updated as legacy
    And unknown block kinds, raw HTML or unsafe URLs are refused with a typed error
```
Verify: `crates/actions/tests/content_spec.rs::spec_v2_and_legacy_v1` (planned, WP1); existing
`crates/actions/tests/w1.rs` stays green.

```gherkin
  @verify=CONTENT.2
  Scenario: claims trace to pinned evidence and corrections supersede
    Given a content brief with a content.evidence_ledger/1 citing pinned committed sources
    When a grounding audit content.architecture_audit/1 records a correction superseding a claim
    Then a new ledger revision marks the old claim superseded with cited evidence
    And a content item citing a superseded or retracted claim is refused by the evidence check
    And a correction naming an unknown claim or citing no evidence is refused and leaves the ledger unchanged
```
Verify: `crates/actions/tests/content_evidence.rs::ledger_trace_and_supersedes` (planned, WP1).

```gherkin
  @verify=CONTENT.3
  Scenario: benchmarks and leaderboards carry caveats and never an official rank
    Given committed benchmark records and a pinned leaderboard CSV snapshot
    When the benchmark normaliser and leaderboard snapshot ingest run
    Then paired counts are normalised and tested through the existing domain McNemar and paired-delta code with a misordered W/L/T refused
    And comparability is recorded false where the record is self-graded, gold-scope or a branch rerun, and mixing committed and branch labels is refused
    And the leaderboard records revision, CSV hash, hidden-row policy, visible median and official_rank false
    And a page comparing own results with the leaderboard requires reference-only caveats and refuses any official-rank claim
```
Verify: `crates/actions/tests/content_benchmarks.rs::benchmark_record_paired_and_comparability` and
`crates/actions/tests/content_benchmarks.rs::leaderboard_snapshot_official_rank_false` (planned, WP1);
existing `crates/domain/src/benchmark/mcnemar.rs` tests.

```gherkin
  @verify=CONTENT.4
  Scenario: figures carry source-to-render provenance and freshness
    Given a content.figure_plan/1 referencing source and render documents
    When a chart, Mermaid diagram or HTML screenshot is rendered and checked
    Then each figure records source sha256, render sha256, renderer version, data refs, alt, caption and dimensions
    And a changed ledger value without re-render, missing alt/caption/dimensions, SVG with script or external refs, or a design mock labelled as product UI fails the figure check
    And Mermaid renders to static SVG and HTML screenshots support 2x and full-page under pixel caps
```
Verify: `crates/actions/tests/content_figures.rs::provenance_freshness_svg_safety`
(planned, WP2); `crates/actions/tests/media_content_render.rs` (planned, WP2).

```gherkin
  @verify=CONTENT.5
  Scenario: deterministic checks gate copy, evidence, SEO/a11y and links
    Given a rendered content plan, its ledger and the target repository metadata
    When the deterministic checks run
    Then public-unsafe copy, a superseded claim, a benchmark missing its required caveat, a broken internal link, a bad i18n marker or a private/non-allowlisted repository link fails with a stable rule and block id
    And clean copy with current evidence, required caveats and allowlisted public repository links passes
    And findings carry the pinned checklist version
```
Verify: `crates/actions/tests/content_checks.rs::copy_evidence_seo_link` (planned, WP2).

```gherkin
  @verify=CONTENT.6
  Scenario: browser QA produces a report that gates delivery
    Given a rendered content plan served locally in the browser runner
    When browser QA runs across the viewport matrix
    Then the report fails on horizontal overflow, console error, failed asset or network request, broken anchor, failed click-through or clipped/too-small text
    And a clean page passes with screenshots and deterministic report hashes
    And the report is stored as content.qa_report/1 bound to the page plan sha and source commit
    And delivery refuses without a passing report for the same page plan sha, and remote URLs without allow_network are refused
```
Verify: `crates/actions/tests/content_qa.rs::qa_report_and_gate` (planned, WP3); browser QA
tests under `apps/media` (planned, WP3).

```gherkin
  @verify=CONTENT.7
  Scenario: build/verify runs in a sandbox and delivery opens exactly one PR and never merges
    Given a passing content plan with checks and QA for the same plan sha
    When the delivery lane claims a branch, commits content and assets, runs the configured build/verify, commits build outputs and opens the PR
    Then the sandbox has no write token and no egress by default and runs only the repository-admin configured profile, and a failing verify refuses delivery
    And exactly one non-draft PR opens with a Closes line, BDD story and per-scenario DoD evidence; a repeat adopts it; a changed plan on the open branch is refused; a non-fast-forward commit retries at most twice without force; the PR is never merged
    And status is read once in a single bounded call with no wait loop
    And approval-gated merge and branch cleanup refuse self-approval
```
Verify: `crates/actions/tests/content_delivery.rs::build_verify_one_pr_no_merge` (planned,
WP4); migration/RLS test for `content_delivery` if claimed (planned, WP4).

```gherkin
  @verify=CONTENT.8
  Scenario: the website adapter emits the renderer contract and keeps the W1 seam
    Given a content spec targeting a website page
    When the website adapter renders it
    Then it emits the target repository's manifest, body and asset file plan with no raw HTML or scripts
    And it edits no renderer build script, hosting or cluster configuration; a renderer change is a harness request
    And W1's existing site.publish_page seam and its tests stay unchanged and green
```
Verify: `crates/actions/tests/content_website_adapter.rs::manifest_body_assets_handoff`
(planned, WP4); existing `crates/actions/tests/w1.rs` unchanged.

```gherkin
  @verify=CONTENT.9
  Scenario: a newsletter issue sends only behind a distinct approval and suppression
    Given a newsletter content brief and an issue spec with recipients
    When preview/QA and the send request run
    Then a send without a current distinct-reviewer approval is refused with zero sends
    And a suppressed recipient is refused server-side by email_suppression and never sent
    And an approved send goes only through the existing email.send with one usage record per send and no new transport
    And no automatic or bulk send path exists
```
Verify: `crates/actions/tests/content_newsletter.rs::approval_gated_send_no_transport`
(planned, WP4); existing `crates/actions/src/email.rs` tests.

```gherkin
  @verify=CONTENT.10
  Scenario: a video-input pack hands off to the video studio without rendering
    Given a video brief
    When the video-input channel builds its pack
    Then the pack references the brief, script, storyboard, narration/VO, captions, asset manifest and timeline hand-off
    And it exposes no video-rendering action and creates no render output
    And the open storyboard/produce units #2433, #2738, #2746, #2711 and #2935 are adopted, not duplicated
```
Verify: `crates/actions/tests/content_video_inputs.rs::pack_handoff_without_render`
(planned, WP4).

```gherkin
  @verify=CONTENT.11
  Scenario: the blog programme is reused unchanged and other multimedia shares the asset plan
    Given the blog programme's existing actions, five typed evidence tables and workflows
    When the core is used beside the blog and a still, audio or deck item is planned
    Then the blog actions, tests and publish pattern are unchanged with no contract fork
    And stills, audio and decks share the figure/asset plan and checks, with deck theme/export owned by #2742
```
Verify: existing `crates/actions/tests/blog_publish.rs` and `crates/actions/tests/blog_review.rs`
unchanged; `crates/actions/tests/content_multimedia_assets.rs` (planned, WP2).

```gherkin
  @verify=CONTENT.12
  Scenario: the CONTENT row is registered without duplicating a row or unit
    Given the live register with 71 projects and no CONTENT row
    When the first build unit registers the proposed project
    Then seed/programme.json carries the CONTENT row, the pinned project counts are updated, scripts/build-coverage.py carries the planned CONTENT entry and generated coverage has an open unit for the non-built project
    And channel specifics remain on W1, BLOG-PROGRAMME, M5A, M5T, M5V, M4 and M8
    And no umbrella merqi row exists and open issues #2433, #2738, #2746, #2742, #2484, #2711, #2935, #2439 are adopted or referenced, not duplicated
```
Verify: `python3 scripts/ci/check-content-plan.py --continuity`;
updated `crates/store/tests/seed_programme.rs`, `crates/store/tests/seed_runnability.rs`,
`crates/store/src/seed_programme.rs` and `crates/actions/tests/programme_refresh.rs` (planned,
WP1); `python3 scripts/build-coverage.py --check` and `node docs/design/scripts/check-coverage.cjs`
(planned, WP1).

```gherkin
  @verify=CONTENT.13
  Scenario: a deterministic vertical slice proves the pipeline end to end
    Given a fixture content brief, pinned evidence and the adapter contract fixture
    When the deterministic pipeline runs without an LLM workflow
    Then the rendered source, figures, deterministic checks, QA report, build/verify report and one PR are recorded with plan sha, hashes and commands
    And gate refusals are demonstrated for a missing caveat, a stale figure, a failed QA and a failing verify
    And no merge is performed
```
Verify: `crates/actions/tests/content_e2e.rs::deterministic_vertical_slice` (planned, WP5) and
the recorded command transcript linked from the unit's DoD.

## Dependencies

No `blocked-by` or `acceptance-blocked-by` edge is claimed: this design lane is docs-only and the
build units are opened by issue-create after the design PR merges, with no live acceptance
scenario declared here. All issue states below were verified with `gh issue view` on 2026-12-16.
Edges that are not listed (for example, a live channel send or merge) are recorded as open
questions and defaults, not as invented blockers.

| Relation | Issue / row | Why (source) | State |
|---|---|---|---|
| related | W1 (row; #2652 closed) | W1 landed at `55fa01c448` (#2707); its spec, inventory and `site.publish_page` seam are extended and kept green | row active; #2652 closed |
| related | BLOG-PROGRAMME (row; #2574 closed) | blog actions, five typed tables, workflows and publish pattern reused unchanged | row draft/proposed; #2574 closed |
| related | M5A, M5T, M5V (rows) | content creation, tool estate and video studio; video-input and multimedia packs reference them, M5V renders | rows active/proposed |
| related | M4 (row) | `email.send`, consent/suppression and campaigns composed by the newsletter channel | row active |
| related | M8 (row; #2779 closed) | approved claims and brand identity cited; new-row precedent #2779 | row active; #2779 closed |
| related | C1, M5B, M5C, M6 (rows) | measurement, analysis, website review, autonomy governance stay on their rows | rows present |
| related | #2433 | storyboards brief/panel/assets — video-input adopts | open |
| related | #2738 | timed film storyboards and chapter timelines — adopt, not duplicate | open |
| related | #2746 | scene-to-action manifests — adopt, not duplicate | open |
| related | #2742 | decks theme tokens/export — multimedia adopts | open |
| related | #2484 | VLM/OCR actions — content-analysis reuse, referenced | open |
| related | #2711 | media demo film work package — video-input neighbour, referenced | open |
| related | #2935 | produce demo-film integration, verification and hardening — video-input/M5A neighbour, referenced | open |
| related | #2439 | projects clone/draft/child ordering — related platform surface, referenced | open |
| related | #1290 | programme backlog rollup | open |
| external | the `websites` repository (private) | renderer contract target per D12 ruling 5; not edited by this project | external |
| external | the shared website harness | existing W1 HTTP seam target kept beside the repo-native adapter (D82) | external |

## Out of scope

- Implementation code, Rust crates/actions/migrations/runners, workflow seeds, prompt assets or
  UI in this design unit.
- Any edit to the `websites` repository, the homepage/build contract, the shared harness, hosted
  services or the cluster; owning any renderer, hosting, TLS, DNS or site build.
- Rewriting the blog programme, its contract, its five typed tables, its paths or its publish
  pattern; a generic template engine, CMS or raw HTML authoring.
- Video rendering, video editing or a new video service (M5V owns rendering under D11 and the
  owner decision in D19); auto-merge, auto-send or auto-publish; official leaderboard rank or
  submission automation; translation generation; new product runtimes.
- No content tables beyond the single proposed `content_delivery` ledger (and only if measured);
  the brief, ledger, figure plan, QA report and audit are documents.
- No old-system shutdown/parity, 348-flow retirement, old-ledger import or 218-item parity for
  this design-only unit; no local compiling Cargo.
- Registration of the CONTENT row in this docs-only lane (deferred to the first build unit, with
  the checklist above).

## Open questions

| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Video authority: SPEC_V2 D84 (video/render deferred; a video capability needs a new owner decision) sits beside merqi D10/D11 (video in v1 via M5V and tenant providers). Which governs, or what reconciling record is needed? | SRO / owner | **Answered 2026-12-30** (`M5V-VIDEO`, `docs/plans/architecture/owner-decisions-2026-12-30-m5v-video.md`): D11 governs for M5V, which renders; D84 stays in force for other projects; CONTENT produces video-input packs and hand-off only, exposes no render action. Not part of the question: M5T's `media.generate_video` (D10). No provider for new footage is designated yet; the owner notes that there is no local GPU service for it |
| 2 | Website renderer target contract: the `websites` repository (D12 ruling 5), the homepage manifest contract, or both beside W1's `site.publish_page` seam? | solution-architect / SRO | Versioned adapter interface; v1 concrete adapter targets the `websites` repository per D12 ruling 5; homepage manifest contract kept as the fixture precedent; W1 seam unchanged |
| 3 | Ownership confirmation: is the proposed new row `CONTENT` accepted, and at which tranche/track (default tranche 15, following M8)? | SRO / owner | Proposed project row `CONTENT`, registered by the first build unit at tranche 15; channel specifics stay on existing rows; no umbrella merqi row |
| 4 | Live operator path and distinct approver availability during the design lane (`programme-record.py`, artefact/contract/document approval gates) | programme office | Record live rows, contracts, artefacts and approvals as pending if unavailable; never invent live ids or approvals |
| 5 | Shared spec naming: keep the extended schema at `site.page_spec/2` under `documents.meta.page_spec`, or introduce a separate `content.content_spec/1` schema? | solution-architect | `site.page_spec/2` with `/1` legacy and the W1 hook, because it preserves W1 compatibility; new neutral documents use `content.*` |
| 6 | Newsletter approval gate and recipient policy: one issue-level approval for an approved recipient set, or per-batch/per-recipient approval, and where does consent live (M4)? | solution-architect / M4 | One distinct-reviewer approval per issue version covering an approved recipient set; per-recipient existing `email.send` calls; suppression checked server-side; no auto/bulk send |
| 7 | Vision-based legibility review: does `inference.chat` accept image input through documents? | solution-architect | Ship deterministic legibility checks in M1/M2; add optional `content.visual_review` only when the capability is verified (M3) |
| 8 | Mermaid renderer image: pinned `@mermaid-js/mermaid-cli` in the browser image or a dedicated renderer image after measuring size/security | solution-architect | Pinned version in the browser image; measure; dedicated image only if required |
| 9 | Benchmark record formats differ per repository | solution-architect | Start with the committed record shape plus a generic JSON mapping; every parser failure is typed with an open question and never fabricated numbers |

## Links

- Project brief: `docs/plans/inception/CONTENT/00-project-brief.md`
- Inception analysis: `docs/plans/inception/CONTENT/01-inception-analysis.md`
- Architecture design: `docs/plans/inception/CONTENT/02-architecture-design.md`
- Architecture register: `docs/architecture/content/manifest.json`
- Issue map and draft work-package bodies: `docs/plans/content-production/issue-map.md`;
  `docs/plans/content-production/issues/`
- W1: `docs/plans/web-presence.md`; `docs/plans/inception/W1/`; `crates/actions/src/site/`
- Blog: `docs/plans/blog/00-INDEX.md`; `docs/plans/inception/BLOG-PROGRAMME/`;
  `docs/architecture/blog-programme/manifest.json`
- Merqi: `docs/plans/merqi/V2-ROADMAP.md`; `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md`;
  `D10-m5t-content-tool-estate.md`; `D11-video-editing-studio.md`;
  `docs/plans/merqi/M0/briefs/M5A-content-creation.md`; `M5T-content-tool-estate.md`;
  `M5V-video-editing-studio.md`; `docs/plans/merqi/M8/strategy-capability.md`
- Authority: `docs/SPEC_V2.md` §0.4, §8.1, §12 (W1), §15.1 (D82, D84);
  `docs/plans/P0-programme-definition.md` §4–§5; `docs/plans/03-DELIVERY.md` § Issue content contract
- Design checker: `scripts/ci/check-content-plan.py`; modelling gates
  `scripts/model-artefacts.py`, `scripts/ci/check-modelling-skills.py`,
  `scripts/ci/bpmn-validate.py`
- Source inputs (outside the repository, not dependencies): the page-production input plan
  (grounded at `origin/main 43f14cab3e`) and the approved design assignment plan (2026-12-16)
