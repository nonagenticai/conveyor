# CONTENT — Content production — Architecture design

Project: CONTENT — Content production (proposed) · Track: content capability · Plan: `docs/plans/content-production.md`
Unit: inception (no delivery unit claimed) · Dependencies: related rows W1, BLOG-PROGRAMME, M5A, M5B, M5C, M5T, M5V, M4, M8, C1; external `websites` repository (private)
Baseline: `main@5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, measured 2026-12-16; every current-state citation is re-checked at this baseline.

- **Status:** draft
- **Version:** 1
- **Author / date:** solution-architect / 2026-12-16
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** CONTENT — Content production · proposed project row · plan `docs/plans/content-production.md`
- **Rationale:** Fix the delivery-level design of the channel-neutral content-production capability — its boundary, aggregates and document formats, reused and proposed actions and runner kinds, channel adapter contracts, decisions that settle the open questions, architecture acceptance, and the exact model-backed register plan (`docs/architecture/content/`) that the three modeller roles will build.
- **Published document / contract:** pending — the project row is registered by the first build unit; no live contract is claimed
- **ADM phase / plateau:** Preliminary and A · PSA/HLD (proposed)
- **Entries:** context and boundary; requirements R1–R20; aggregates, tables and actions; invariants; channel adapter contracts; security limits; events; migration, rollout and operator-path gates; decisions; acceptance; architecture artefacts; register plan and frozen vocabulary
- **Derivation / realization / reuse / dependency:** derived from `00-project-brief.md`, `01-inception-analysis.md`, `docs/plans/content-production.md` (R1–R20, D1–D21, milestones, CONTENT.1–CONTENT.13), the page-production input plan (grounded at `origin/main 43f14cab3e`; U1–U17, D1–D14), W1 at `55fa01c448`, BLOG-PROGRAMME, merqi v2 and SPEC_V2 §8.1/§0.4; realized by five proposed work packages (none claimed); reuses the surfaces listed below; related to W1, BLOG-PROGRAMME, M5A, M5B, M5C, M5T, M5V, M4, M8, C1 and the adopted open issues #2433, #2738, #2746, #2742, #2484, #2711, #2439.
- **Links:** `docs/plans/inception/CONTENT/00-project-brief.md`; `docs/plans/inception/CONTENT/01-inception-analysis.md`; `docs/plans/content-production.md`; `docs/plans/content-production/issue-map.md`; `docs/architecture/content/manifest.json`

## Context and boundary

CONTENT is the proposed shared, channel-neutral content-production core: a tenant's content brief becomes a reviewed, evidence-backed, channel-neutral content package that passes deterministic checks and browser QA and is delivered through one governed path to the channel adapter it targets. It owns the core and no renderer, hosting, harness, transport or product runtime.

| Related row | Owns | CONTENT boundary |
|---|---|---|
| W1 | `site.*` actions (`site.inventory_list`, `site.publish_page`, `site.plan`, `site.publish`, `site.verify`), `site.page_spec/1`, the shared website harness seam | extends the spec to proposed `site.page_spec/2` (keeps `/1` legacy); adds a repo-native adapter beside W1's unchanged `site.publish_page` seam |
| BLOG-PROGRAMME | `crates/actions/src/blog/` plus `crates/actions/src/{blog_start,blog_commission}.rs` (38 `blog.*` actions in `docs/design/data/actions.json`), five typed tables (`migrations/0167_blog_evidence.sql`), blog workflows and publish pattern | reused unchanged; no fork of contract, paths, kinds or tests |
| M5A, M5T | content creation, tool estate, `produce.*`, `storyboards.*`, `narration.*`, `music.*`, `decks.*`, `media.*` | referenced by video-input packs and multimedia plans; no reimplementation |
| M5V | video editing studio, revisioned timeline (`studio.timeline_*`), rendering | receives `content.video_input_pack/1` and timeline hand-off; CONTENT renders no video |
| M4 | email sender config, `email.send`, consent, campaigns | newsletter channel composes `email.send`, `email_suppression` and `approvals.*`; no new transport |
| M8 | approved strategy claims and brand identity | cited as evidence/sources; no claims-approval fork |
| M5B, M5C | content analysis (`analyse.*`) and website review (`webdesign.*`) | patterns reused for checks; not re-scoped |
| C1, M6 | measurement; autonomy governance | unchanged |

**Not owned.** The renderer and hosting (the `websites` repository (private) renderer, the homepage build contract, the shared website harness, TLS/DNS/ingress/registry/cluster); the blog contract, paths or kinds; video rendering/editing (M5V); email transport and consent capture (M4); strategy and brand authoring (M8); any product runtime; a generic template engine, CMS, raw HTML authoring or translation generation; official leaderboard rank or submission; auto-merge, auto-send or auto-publish; local compiling Cargo.

**Settled channel boundary.**

| Channel | Input | Adapter / output | Hand-off and ownership | Gate |
|---|---|---|---|---|
| Website and landing pages | `site.page_spec/2` (`channel: website`) + brief, evidence ledger, figure plan | versioned repo-native adapter `homepage_manifest_v1` (proposed): manifest front-matter, typed-block `<main>` body, asset file plan, optional bounded index entry; W1 `site.publish_page` seam unchanged beside it | renderer in the `websites` repository (private) per D12 ruling 5; homepage manifest contract as fixture precedent at a pinned renderer commit | deterministic checks + browser QA + sandbox build/verify + one non-draft PR never merged |
| Newsletter issues | `site.page_spec/2` (`channel: newsletter`) + `content.content_brief/1` | issue preview + QA → `content.newsletter_send` (proposed) composing `approvals.*`, existing `email.send` per recipient, `email_suppression` checked in `crates/actions/src/email.rs`, M4 consent | M4 owns sender config, consent and campaigns | current distinct-reviewer approval per issue version + approved recipient set; no auto or bulk send |
| Video inputs | `site.page_spec/2` (`channel: video_input`) + brief and script refs | `content.video_input_pack/1` (proposed) references brief, script, storyboard, narration/VO, captions, music, asset manifest and M5V timeline hand-off | M5V renders/edits under D11; adopts #2433, #2738, #2746, #2711 | pack and reference checks only; no render action or render output |
| Other multimedia | brief + figure/asset plan | shared `content.figure_plan/1` and checks; existing `produce.still`, `media.generate_image`, `media.generate_svg`, `produce.speech`, `media.*`, `decks.render` | deck theme/export stays with #2742; M5A/M5T own the tools | figure provenance, alt/caption/dimensions, public licence/link checks |
| Blog articles | unchanged BLOG-PROGRAMME inputs | none — reused unchanged | BLOG-PROGRAMME | its own review and publish gates, unchanged |

## Requirements

Frozen requirement ids R1–R20 from `docs/plans/content-production.md` § Requirements; each maps to the architecture artefact key(s)/model/process that realizes it and to its work package.

| Req | Requirement | WP | Acceptance | Architecture realisation (artefact key / model / process) |
|---|---|---|---|---|
| R1 | A channel-neutral content spec schema `/2` extending W1 `site.page_spec/1` with typed closed blocks, channel/target refs and no raw HTML, while `/1` stays accepted as legacy | WP1 | CONTENT.1 | `solution_concept` (a_psa), `logical_data` (`do-content-spec`), `class_diagram` (c_hld-model), process `content-page-production` |
| R2 | A `content.content_brief/1` document names channel, audience, goals, claims/messages, caveats, i18n policy and target binding | WP1 | CONTENT.1 | `solution_concept`, `logical_data` (`do-content-brief`), `class_diagram`, process `content-page-production` |
| R3 | A `content.evidence_ledger/1` document records pinned sources (repo/ref/commit/path/sha256), claims, decisions and typed open questions | WP1 | CONTENT.2 | `logical_data` (`do-evidence-ledger`), `class_diagram`, processes `content-review-correction`, `content-page-production` |
| R4 | Corrections take precedence through `supersedes` and `content.architecture_audit/1`; a superseded or retracted claim is refused by the evidence check | WP1 | CONTENT.2 | `logical_data` (`do-architecture-audit`), `application_use_case` (`auc-revise-evidence`), process `content-review-correction` |
| R5 | Benchmark records normalise with paired counts checked through existing domain McNemar/paired-delta code, caveats and comparability; a misordered W/L/T is refused | WP1 | CONTENT.3 | `application_communication` (`app-content-core`), `logical_data`, `sequence_diagram` (c_hld-flow) |
| R6 | A pinned leaderboard snapshot records revision, CSV hash, hidden-row policy, visible stats/median and `official_rank: false`, with reference-only caveats | WP1 | CONTENT.3 | `logical_data` (leaderboard entry), `application_use_case` (`auc-ingest-evidence`), `application_communication` |
| R7 | A `content.figure_plan/1` records source→render sha256, renderer version, data refs, alt, caption and dimensions; Mermaid→SVG, chart-from-ledger and HTML 2×/full-page renderers are pinned and checked | WP2 | CONTENT.4 | `logical_data` (`do-figure-plan`), `class_diagram`, `sequence_diagram`, process `content-page-production` |
| R8 | Deterministic checks gate public-safe copy, evidence/caveats, SEO/a11y + i18n policy, figure provenance and public repo/licence links | WP2 | CONTENT.5 | `business_capability_map` (`cap-checks`), `application_use_case` (`auc-run-checks`), `process_application_realization`, process `content-review-correction` |
| R9 | Browser QA (`media.qa_page` runner) produces `content.qa_report/1` with viewport, overflow, console/network, asset, anchor, click-through and legibility checks, and gates delivery on the matching plan sha | WP3 | CONTENT.6 | `application_communication` (`app-browser-qa`), `logical_data` (`do-qa-report`), `application_use_case` (`auc-record-qa`), process `content-page-production` |
| R10 | A sandboxed workspace build/verify runner runs only repository-admin configured profiles with no write token and no egress default, returning a report and changed build outputs | WP3 | CONTENT.7 | `application_communication` (`app-build-verify`), `process_application_realization`, `sequence_diagram`, process `content-page-production` |
| R11 | The git delivery lane claims a branch, commits content and build outputs with bounded non-forcing retry, opens one non-draft PR, never merges, reads status once and supports governed approval/cleanup | WP4 | CONTENT.7 | `application_communication` (`app-git-lane`), `logical_data` (`do-delivery-record`), `process_application_realization`, process `content-page-production` |
| R12 | Fresh-agent roles use a versioned prompt/checklist pack; deterministic checks always block; model critique quotes findings with a bounded loop; separation of duties holds | WP5 | CONTENT.13 | `business_capability_map` (`cap-orchestration`), `business_use_case`, `application_use_case`, process `content-review-correction` |
| R13 | A seeded content card type and workflow and a workbench UI expose the spec, checks, QA and delivery state through actions only | WP5 | CONTENT.13 | `business_capability_map` (`cap-workbench`), `application_communication` (`app-workflow`), `application_use_case` (`auc-workbench`), process `content-page-production` |
| R14 | A versioned repo-native website adapter emits manifest/body/assets to the renderer repository beside W1's unchanged `site.publish_page` seam | WP4 | CONTENT.8 | `application_communication` (`app-website-adapter`), `class_diagram`, `sequence_diagram`, process `content-page-production` |
| R15 | The blog programme's actions, five typed tables, workflows and publish pattern are reused unchanged | WP2 | CONTENT.11 | `business_capability_map`, `solution_concept`, `application_communication` (unchanged blog boundary) |
| R16 | A newsletter issue spec, preview/QA and approval-gated send compose `email.send`, `email_suppression` and M4 consent with no new transport and no auto-send | WP4 | CONTENT.9 | `application_communication` (`app-newsletter-gate`), `logical_data` (`do-newsletter-issue`), `sequence_diagram`, process `content-newsletter-issue` |
| R17 | A video-input pack hands off brief, script, storyboard, narration/VO, captions, asset manifest and timeline to M5V with no rendering action and adopts the open storyboard/produce units | WP4 | CONTENT.10 | `application_communication` (`app-video-handoff`), `logical_data` (`do-video-input-pack`), `application_use_case` (`auc-video-pack`), process `content-video-input-pack` |
| R18 | Stills, audio and decks share the figure/asset plan and checks; deck theme/export stays with #2742 | WP2 | CONTENT.11 | `business_capability_map` (`cap-figures`), `logical_data` (`do-figure-plan`), process `content-page-production` |
| R19 | The proposed `CONTENT` row is registered by the first build unit with pinned counts/coverage and an open unit, channel specifics stay on existing rows, no umbrella merqi row exists, and open issues are adopted not duplicated | WP1 | CONTENT.12 | `project_context_diagram` (WP1), `business_capability_map`, `benefits_diagram`, `solution_concept` |
| R20 | Milestones deliver an M1 deterministic vertical slice, M2 orchestration/depth and M3 optional depth, proven by an end-to-end record | WP5 | CONTENT.13 | `project_context_diagram` (WP1–WP5), `benefits_diagram`, `sequence_diagram`, process `content-page-production` |

## Aggregates, tables and actions

**Document-first aggregate model.** Every content record is a tenant-scoped, versioned conveyor document through `documents.create`, `documents.compose`, `documents.update`, `documents.publish` and `documents.revision_*` (`docs/design/data/actions.json`; `crates/actions/src/documents/actions.rs`; `crates/store/src/document.rs`). No content table is proposed except the single optional `content_delivery` below, and only if measured.

| Format / table | Status | Store or hook | Aggregate and invariant |
|---|---|---|---|
| `site.page_spec/1` | existing (W1) | `documents.meta.page_spec`; `prepare_page_spec_tx` in `crates/actions/src/site/page_spec.rs`, called from `crates/actions/src/documents/actions.rs` | W1 page spec (`domain`, `locale`, `brief`, `sections`, `assets`); readable and updatable as legacy; `crates/actions/tests/w1.rs` stays green |
| `site.page_spec/2` | proposed | same `documents.meta.page_spec` key and extended hook | channel-neutral content spec: `channel` (`website \| newsletter \| video_input \| multimedia`), `locale`, `i18n` (`en_only \| catalogs`), `brief.document_id`, `evidence.ledger_document_id`, `figure_plan_document_id`, `target` (`repository_id`, `adapter`, `base`, `page_path`/issue identity, `route`, `asset_root`, `index_entry`), closed typed `blocks` (`hero \| prose \| cards \| table \| figure \| callout \| faq \| links \| chips`), `assets`, `links`; server-owned `tenant` and `review_status`; no raw HTML; unknown block kinds/classes, duplicate ids, unsafe URLs and missing asset refs refused typed 422; every referenced brief/evidence/figure/asset document active in the tenant |
| `content.content_brief/1` | proposed | `documents.*` | channel, audience, goals, claims/messages, caveats, i18n policy and target binding |
| `content.evidence_ledger/1` | proposed | `documents.*` | pinned `sources` (`kind`: `repo_file \| benchmark_record \| leaderboard_csv \| web`; repository, ref, full commit, path, sha256, retrieved_at), `claims` (`id`, `text`, `status`: `verified \| corrected \| retracted`, `evidence[{source_id, locator, quote}]`, `supersedes`, `note`), `decisions`, `benchmarks`, `leaderboards`, `open_questions` |
| `content.architecture_audit/1` | proposed | `documents.*` | `target_commits`, `decisions`, `corrections` (target claim, issue, corrected claim, evidence refs, severity), `open_questions` |
| `content.figure_plan/1` | proposed | `documents.*` | per figure: `id`, `kind` (`mermaid \| svg \| chart \| screenshot \| image \| model`), `section_id`, `source_document_id`/`source_sha256`, `render_document_id`/`render_sha256`, `render_path`, `alt`, `caption`, `width`, `height`, `data_refs`, `renderer` (name, version), `provenance` (`origin`: `data_dashboard \| own_page \| diagram_source \| chart_data`; source_note) |
| `content.qa_report/1` | proposed | `documents.*` | `page_plan_sha`, `source_commit`, profile, viewports, checks, `status`, artifacts (`report.json` + `screenshots.zip` with recorded sha256) |
| `content.video_input_pack/1` | proposed | `documents.*` | brief, script, storyboard refs, narration/VO refs, caption refs, music/audio refs, asset manifest (source + render sha256), M5V timeline hand-off; no render output |
| `content_delivery` | proposed table, only if measured | `migrations/` expand-only | one row per delivery lane: `tenant_id` default `app_current_tenant()`, `repository_id`, base/head branch, `plan_sha`/`page_plan_sha`, `commit_sha`, `pr_number`, `pr_url`, `files`, `status`; RLS `ENABLE` + `FORCE` with the `tenant_isolation` policy (pattern `migrations/0191_site_publish.sql:site_publish`); unique open lane per `(tenant_id, repository_id, branch)` and adoption lookup `(tenant_id, repository_id, plan_sha)`; FK `tenant` CASCADE and `repository`; nothing else is proposed |

**Invariants.**

| ID | Invariant |
|---|---|
| I1 | Document-first: one record per fact in a tenant-scoped versioned document; no table per document; only the optional proposed `content_delivery` table exists, only if measured |
| I2 | `/1` legacy: new drafts write `site.page_spec/2`; `/1` documents stay readable and updatable; one hook `prepare_page_spec_tx` validates both; W1 tests stay green |
| I3 | Server-owned fields: `tenant` and `review_status` on a spec are re-derived server-side; referenced brief/evidence/figure/asset documents must be active in the same tenant |
| I4 | Evidence precedence: claims cite pinned committed sources (full commit + sha256); uncommitted worktree reads refused; corrections write a new ledger revision with `supersedes`; a superseded/retracted claim cited by content is refused; a typed absence is an open question, never invented data |
| I5 | No overclaim: paired benchmark stats use existing `crates/domain/src/benchmark/mcnemar.rs` and `crates/domain/src/eval/climb.rs`; misordered W/L/T refused; committed and branch-rerun labels never mixed; leaderboards always `official_rank: false` with reference-only caveats; no submission automation |
| I6 | Provenance and freshness: every figure/asset records source→render sha256, renderer version, data refs, alt/caption/dimensions; stale values, missing metadata, unsafe SVG or a mock labelled as product UI fails `content.figure_check` |
| I7 | Deterministic gates always block: model critique never overrides a deterministic finding; findings carry rule, block id, severity and pinned `checklist_version`; exemptions are recorded; warnings do not block |
| I8 | QA binds the plan sha: delivery refuses without a passing `content.qa_report/1` for the same `page_plan_sha` and source commit; remote URLs refused without `allow_network`; one Chromium per pod (`LaunchLock`) |
| I9 | Sandbox build/verify runs only repository-admin configured profiles with read-only fetch, no write token, no egress by default, non-root and cpu/mem/wall/output caps; arbitrary spec commands refused; unknown runner kind fails permanently; Rust compile verdict is GitHub-hosted `preflight.yml` only |
| I10 | One PR, never merge: branch claim first; repeat adopts the same-plan PR; changed plan refused; non-fast-forward retry at most twice without force; one non-draft PR; never merged; status read once bounded with no wait loops |
| I11 | Distinct duty gates: `approvals.request`/`approvals.decide` require a distinct principal; newsletter send requires a current approval for the issue version plus an approved recipient set; `email_suppression` checked server-side inside `crates/actions/src/email.rs`; no new transport, no auto/bulk send |
| I12 | Channel boundaries: website adapter emits files only and never edits renderer build scripts, hosting or cluster; W1 `site.publish_page` unchanged; blog unchanged; video-input pack exposes no render action and creates no render output; M5V renders |
| I13 | Public-safe redaction: public copy and docs carry no internal hosts, private repo slugs, credentials, tenant ids, localhost/private IPs, environment prefixes, commit hashes (7–40 chars) or developer diary; public links resolve only to public, non-fork, allowlisted-licence repositories; internal provenance stays in the tenant ledger |
| I14 | Register hygiene: one binding per non-BPMN diagram type key; multiple `process_flow` bindings with unique `process_key` and `authoring_key`; every link target exists in the project |

**Reused tables, actions and modules (all exist at baseline).**

| Existing name / path | Kind | Evidence at baseline | Use |
|---|---|---|---|
| `documents.create`, `documents.compose`, `documents.update`, `documents.get`, `documents.list`, `documents.publish`, `documents.request_publish`, `documents.revision_get`, `documents.revision_list`, `documents.revision_restore` | actions | `docs/design/data/actions.json`; `crates/store/src/document.rs` | store and version the spec and every content document |
| `site.page_spec/1` hook (`prepare_page_spec_tx`) | schema + hook | `crates/actions/src/site/page_spec.rs`; `crates/actions/src/documents/actions.rs` | extended to `/2`; `/1` legacy |
| `site.inventory_list`, `site.publish_page` | actions | `docs/design/data/actions.json`; `crates/actions/src/site/page_spec.rs` | W1 inventory and unchanged HTTP harness seam |
| `site.plan`, `site.publish`, `site.verify`; `site_publish` table | actions; table | `crates/actions/src/site/{plan,publish,verify}.rs`; `migrations/0191_site_publish.sql` | reused plan-sha, single-PR adoption, never-merge and RLS patterns |
| `blog.*` (38 actions), `blog_claim`, `blog_artefact`, `blog_open_question`, `blog_article_evidence`, `blog_review`, workflows `blog.research`, `blog.divergent_authoring`, `blog.review` | actions; tables; workflows | `crates/actions/src/blog/`; `migrations/0167_blog_evidence.sql`; `seed/processes/workflows/catalogue.yaml` | blog channel reused unchanged |
| `media.render_html`, `media.generate_svg`, `media.generate_image`, `media.captions`, `media.export_captions`, `media.transcribe`, `media.inspect_app`, `media.run_gherkin`, `media.record_browser`, `media.*` (23) | actions | `docs/design/data/actions.json`; `crates/actions/src/media.rs`; `apps/media/src/browser/cdp.rs` | render, capture, QA and media primitives |
| `produce.*` (15), `storyboards.*` (12), `narration.*` (4), `music.*` (3), `decks.*` (4), `studio.timeline_*` | actions | `docs/design/data/actions.json` | video-input and multimedia references; M5V timeline hand-off |
| `research.repo_snapshot`, `research.repo_read`, `research.web_capture`, `research.media_search`, `research.media_transcript`, `research.papers_search`, `research.book_query`, `research.artifact_lookup` | actions | `docs/design/data/actions.json`; `crates/actions/src/integrations/research_evidence.rs` | pinned evidence reads |
| `email.send`; `email_sender`, `email_suppression`, `email_send` | action; tables | `crates/actions/src/email.rs`; `migrations/0193_email_sender.sql`, `0194_email_suppression.sql`, `0195_email_send.sql` | newsletter single-recipient send, server-side suppression, one `email_send` + one `usage_event` per send |
| `approvals.request`, `approvals.decide`; `development_projects.*`; `verify.command`; `agent.run`; `prompt_recipes.*`; `capability_agents.*`; `workflows.*`; `runs.*`; `feedback.*`; `inference.chat` | actions | `docs/design/data/actions.json` | review gates, delivery governance, workflow, agent and prompt lifecycle |
| GitHub transport; workflow engine; paired statistics; CDP browser | modules | `crates/actions/src/integrations/github.rs`; `crates/workflow/src/engine.rs`; `crates/domain/src/benchmark/mcnemar.rs`, `crates/domain/src/eval/climb.rs`; `apps/media/src/browser/cdp.rs` | git lane, seeded workflow, paired stats, browser QA |
| `seed/programme.json` (71 projects, no `CONTENT`), `seed/programme-definition.json`, pinned counts, `scripts/build-coverage.py`, `docs/design/scripts/check-coverage.cjs` | data / tests / scripts | baseline paths | registration checklist (WP1) |

**Proposed actions, runner kinds, documents, card type and workflow (absent at baseline; none is in `docs/design/data/actions.json` or `migrations/`).**

| Proposed name | Kind | Contract | WP |
|---|---|---|---|
| `site.page_spec/2`; `content.content_brief/1`, `content.evidence_ledger/1`, `content.architecture_audit/1`, `content.figure_plan/1`, `content.qa_report/1`, `content.video_input_pack/1` | document schemas/formats (via `documents.compose`/`update`) | as specified in the formats table above | WP1, WP2, WP3, WP4 |
| `content.evidence_ingest` | action (internal write, idempotent by content hash) | pinned paths/commit → ledger document; uncommitted worktree refused; typed absence as open question | WP1 |
| `content.benchmark_record` | action (pure read) | record files + generic mapping → normalised benchmarks, paired counts, caveats; misordered W/L/T and mixed committed/branch labels refused | WP1 |
| `content.leaderboard_snapshot` | action (internal write, idempotent by bytes hash) | pinned source/CSV → leaderboard entry: revision, CSV sha256, hidden-row policy, visible median, `official_rank: false`; source allowlist/SSRF guard; no submission | WP1 |
| `content.evidence_revise` | action (internal write) | ledger + audit → new revision with `supersedes`; unknown claim or no evidence refused | WP1 |
| `content.render_chart` | action (internal write, idempotent) | chart spec + ledger → SVG/PNG document, sha256, dimensions; refuses fields absent from ledger | WP2 |
| `content.figure_check` | action (pure read) | provenance, freshness, alt/caption/dimensions, SVG safety, origin rules | WP2 |
| `media.render_mermaid` | runner kind (proposed) | source document → static SVG document with renderer version, sha256, dimensions; pinned `@mermaid-js/mermaid-cli` version, no egress default, SVG safety validation | WP2 |
| `media.render_html` extension (`device_scale_factor`, `full_page`, `clip`, `omit_background`) | extension of existing runner kind | 1–3×, full-page, clip, omit background under pixel/byte caps | WP2 |
| `content.copy_check`, `content.evidence_check`, `content.seo_a11y_check` | actions (pure read) | findings `{ok, findings[], checklist_version}` with rule, block id, severity; checks listed in the plan | WP2 |
| `content.public_link_check` | action (pure read / optional GitHub metadata) | public, non-fork, allowlisted-licence repository findings | WP4 |
| `media.qa_page` | runner kind (proposed) | dist document or loopback URL + page paths + viewport matrix + click-through expectations → `report.json` + `screenshots.zip`; checks listed in the plan; `allow_network` false default; caps; one Chromium (`LaunchLock`) | WP3 |
| `content.qa_record` | action (internal write) | runner result → `content.qa_report/1` bound to `page_plan_sha` and `source_commit`; refuses `status: pass` on a failed blocking check | WP3 |
| `content.build_verify` | runner kind + action (proposed) | repo/ref/repository-admin profile only → report.json (`status`, `commands`, `changed_files`, artifacts) + changed build outputs; sandbox no write token/no egress/non-root/caps; unknown runner kind fails permanently | WP3 |
| `content.page_render` | action (proposed) | spec + adapter profile → source document + file plan + `page_plan_sha` | WP4 |
| `content.page_commit`, `content.page_open_pr`, `content.page_status` | actions (proposed) | branch claim, bounded non-forcing commit retry ≤2, one non-draft PR with `Closes`, BDD story and per-scenario DoD evidence, adopts same plan, refuses changed plan, never merges; single bounded status read | WP4 |
| `content.page_merge`; branch cleanup/retention | action (proposed, optional human-gated) | only with an explicit approved gate and merge-queue semantics; cleanup after merge; never automatic | WP4 |
| `content.newsletter_send` | action/gate (proposed) | current distinct-reviewer approval + approved recipient set + consent → per-recipient existing `email.send`; no new transport | WP4 |
| `content.page_list`, `content.page_get` | actions (proposed reads) | workbench summaries/details from documents and delivery state | WP5 |
| `content.visual_review` | action (proposed, conditional M3) | only if `inference.chat` image input is verified supported | WP5 |
| `content_publication` card type; `content.publication` workflow; prompt/checklist pack | seed card type + workflow + assets (proposed) | `seed/catalogue.json`, `seed/processes/types/content_publication.yaml`, `seed/processes/workflows/catalogue.yaml`, versioned role prompts under `seed/prompts/content-production/` installed via `prompt_recipes.*` and `seed/role-agents.json` | WP5 |

**Channel adapters.**

- **Website (`homepage_manifest_v1`, proposed, versioned).** Input: a `site.page_spec/2` with `channel: website` and its referenced brief, evidence ledger, figure plan and QA report. Output file plan: manifest front-matter required by the renderer contract, a `<main>` body rendered from closed typed blocks only (no raw HTML, scripts, runtime Mermaid, external assets or inline event handlers), asset files under the target asset root, an optional bounded index-entry patch, deterministic `{repo_path, sha256, bytes}` file list and `page_plan_sha`. Target: the `websites` repository (private) per D12 ruling 5, with the homepage manifest contract as fixture precedent pinned to a known renderer commit; a renderer change is a harness request, never an edit from this project. The adapter never edits build scripts, hosting or cluster configuration and never synthesises build output: `content.build_verify` produces build outputs using the repository's own profile and the delivery lane commits them to the same branch. W1's `site.publish_page` HTTP seam (gate `site.publish_page`, distinct-reviewer approval target `page_spec/<doc_id>`, posts `site.page_bundle/1` to the configured harness URL) is kept unchanged beside this path; both consume the same content spec.
- **Newsletter.** Channel `newsletter` in `site.page_spec/2` plus `content.content_brief/1` names subject, recipients/audience rule, plain-text and optional HTML body, consent policy and caveats. Preview renders through the existing render path and QA runner profile → `content.qa_report/1`. Proposed `content.newsletter_send` gate: requires a current, distinct-reviewer approval created with `approvals.request`/`approvals.decide` for the issue version (self-approval refused), an approved recipient set, and tenant consent state (M4 owns consent; the suppression list is `email_suppression`, checked server-side inside `crates/actions/src/email.rs`, refusing `422 recipient_suppressed` with zero network calls); then calls the existing single-recipient `email.send` once per recipient, each writing one `email_send` and one `usage_event`. No new transport, no bulk or automatic send path exists; the sender stays Microsoft 365 behind `email.send` (D12 ruling 11).
- **Video inputs.** Proposed `content.video_input_pack/1` document references the brief, script (`produce.script`), storyboard (`storyboards.*`; adopts #2433, #2738), narration/VO (`produce.speech`, `narration.*`), captions (`media.captions`, `media.export_captions`), music/audio (`music.*`, `media.*`), an asset manifest with source and render sha256, and the timeline hand-off to M5V's revisioned timeline (`studio.timeline_*`, D11); adopts #2746 and #2711. It exposes no video-rendering action and creates no render output; M5V owns rendering and editing; the SPEC_V2 D84 vs merqi D10/D11 tension is recorded for owner/SRO (AD5).
- **Other multimedia and blog.** Stills, audio and decks share `content.figure_plan/1` and the same checks; existing `produce.still`, `media.generate_image`, `media.generate_svg`, `produce.speech`, `media.*` and `decks.render` are referenced; deck theme tokens and Office export stay with #2742. BLOG-PROGRAMME is reused unchanged (actions, five typed tables, workflows, publish pattern, paths and kinds); only generic pure patterns are reused, with no contract fork.

**Public-safe redaction and security limits.** `content.copy_check` fails deterministic copy rules (API routes, port literals, 7–40-char commit hashes, internal-suffix hostnames, private IPs, localhost, tenant ids, environment prefixes, private repository paths, mock-as-product claims, developer diary, required benchmark caveats, audience/tone structure) with a recorded allowlist of exemptions; warnings do not block. Internal provenance stays in the tenant ledger; public copy and docs name roles only. `content.public_link_check` allows only public, non-fork, allowlisted-licence repositories. `content.leaderboard_snapshot` enforces a source allowlist and SSRF guard and has no submission automation. `media.qa_page` defaults `allow_network: false` and enforces page/viewport/byte caps. SVG renders are validated (no `<script>` or external refs); HTML renders obey pixel/byte caps. Build/verify is sandboxed (no write token, no egress, non-root, caps). No credentials, private repo slugs or hostnames appear in any output.

**Events (proposed).** `content.page.committed`, `content.page.build_verified`, `content.page.pr_opened`, `content.page.status_checked`, `content.page.merged`, `content.page.abandoned`, with domain events `content.spec.drafted`, `content.evidence.revised`, `content.figure.rendered`, `content.check.completed`, `content.qa.recorded`, `content.newsletter.sent`, `content.video_pack.built`; existing W1 events `web_page_spec.drafted`, `web_page_spec.updated`, `web_page_spec.published`, `web_page_spec.publish_failed` stay unchanged (`crates/actions/src/site/page_spec.rs`).

**Migration, rollout and operator-path gates.** No migration is claimed in this design lane; `content_delivery` is the only candidate and is created only if measured, expand-only with `app_current_tenant()` default and RLS `ENABLE` + `FORCE` `tenant_isolation` (as `migrations/0191_site_publish.sql:site_publish`). Rollout follows M1 (deterministic vertical slice: U1, U5, U2, U4, U6, U7, U10, U11, U12, U13, U17, with REG1 registration first in WP1 and U5/U10/U12 parallel), then M2 orchestration/depth and channel adapters (CA1–CA5), then M3 optional depth (i18n catalogs, conditional vision review, parallel branches only if measured). Registration of the proposed `CONTENT` row is deferred to WP1: `seed/programme.json` has 71 projects and no `CONTENT` row; the first build unit updates `seed/programme.json`, `seed/programme-definition.json`, the four pinned count test files, `scripts/build-coverage.py`, generated coverage/issues and the plan index, and opens the first unit in the same lane so `docs/design/scripts/check-coverage.cjs` passes. During this design lane live rows, contracts, artefacts and approvals are recorded as pending if unavailable; no live id or approval is invented. Register writes go through the operator path (`scripts/programme-record.py`); contracts and artefacts require a distinct approver (`architecture.contracts_approve`, `architecture.artifacts_approve`), never the requester/author; a BPMN-derived procedure at publication requires the human `procedures.review_source` and `procedures.publish` gates by a distinct person, never forged; all document/render/artefact edits carry `If-Match`.

## Decisions

AD1–AD12 settle the plan's open questions and condense plan D1–D21; every decision names the alternative rejected and its rationale.

| ID | Decision | Choice | Alternative rejected | Rationale / consequence | Plan refs |
|---|---|---|---|---|---|
| AD1 | Ownership of the content core | Proposed new project row `CONTENT` (registered by the first build unit at tranche 15); channel specifics stay on W1, BLOG-PROGRAMME, M5A/M5B/M5C/M5T/M5V, M4, M8, C1; no umbrella `MERQI-V2` row | Attach the core to one existing row; create an umbrella merqi row | No existing row owns the neutral core; M8 (#2779) is the new-row precedent and ruling 25 forbids an umbrella row; registration deferred because the design lane is docs-only and counts are pinned | D15; open Q3 |
| AD2 | Shared spec naming | One channel-neutral spec at `site.page_spec/2` under `documents.meta.page_spec`, validated by the extended `prepare_page_spec_tx` hook; `/1` stays accepted as legacy on read/update; new neutral documents use `content.*` formats | Separate `content.content_spec/1` schema; per-channel specs; dual-write shim | Preserves W1 compatibility and one validation hook; forward-only with no dual write; one spec for every channel; new documents avoid the `site.` prefix | D2, D17; open Q5 |
| AD3 | Website target adapter contract | Versioned repo-native adapter `homepage_manifest_v1` targeting the `websites` repository (private) per D12 ruling 5; homepage manifest contract as fixture precedent pinned to a renderer commit; W1 `site.publish_page` HTTP seam kept unchanged; both consume the same spec | Only the W1 HTTP harness; conveyor renders; mirror the build script in conveyor | D12 ruling 5 and D82: conveyor owns no renderer or hosting; adapter emits a file plan only; a renderer change is a harness request; W1 stays green | D1, D7, D16; open Q2 |
| AD4 | Newsletter approval and recipient policy | One distinct-reviewer approval per issue version covering an approved recipient set; per-recipient calls to existing `email.send`; `email_suppression` checked inside `crates/actions/src/email.rs`; M4 consent; sender stays Microsoft 365 behind `email.send`; no new transport, no auto/bulk send | Per-batch or per-recipient approval; new newsletter transport; auto-send; campaign fork | Reuses the existing governed send substrate, server-side suppression and approval primitive; one issue-level approval is auditable and the recipient set is explicit | D18; open Q6 |
| AD5 | Video authority (D84 vs merqi D10/D11) | CONTENT produces `content.video_input_pack/1` hand-off only and exposes no render action or render output; M5V owns rendering/editing under merqi D11; the tension with SPEC_V2 D84 is recorded for a dated owner/SRO reconciling decision | Render in CONTENT; ignore video; wait for D84 before designing the hand-off | D84 requires a new owner decision for video capability and is not silently reconciled; the hand-off lets the content core compose existing produce/storyboards/narration/media actions without crossing into M5V | D19; open Q1 |
| AD6 | Mermaid renderer | `media.render_mermaid` runner kind pins `@mermaid-js/mermaid-cli` in the browser image; measure size/security; dedicated image only if required; static SVG only, no runtime JS, SVG safety validation | Vendored/in-tree renderer; floating version | Reproducible static SVG with recorded renderer version and sha; no egress; bounded image footprint | D3; open Q8 |
| AD7 | Vision legibility review | Ship deterministic legibility checks (font size, clipping, overlap, contrast where computable) in M1/M2; optional `content.visual_review` in M3 only if `inference.chat` image input is verified supported | Gate on a vision model now; assume image support | No unverified provider dependency; deterministic checks block, model review is optional depth | D4; open Q7 |
| AD8 | Benchmark record formats | Start with the committed record shape plus a generic JSON mapping; typed parser failures become open questions; refuse inconsistent paired arrays and mixed committed/branch labels; never fabricate numbers | One rigid parser; ignore unknown shapes | Benchmark record shapes differ per repository; typed failure plus open question is honest; paired stats reuse existing domain modules | D8, D12, D13; open Q9 |
| AD9 | Live operator path and gates | During the design lane live rows, contracts, artefacts and approvals are pending if unavailable; never invent live ids or approvals; register writes use the operator path (`scripts/programme-record.py`); distinct approver signs contracts and artefacts; human `procedures.review_source` and `procedures.publish` gates for BPMN-derived procedures; manifest omits `project_id` until WP1 registers the row | Claim live ids/approvals from memory; session bearer for model writes | Separation of duties and the operator transport are the control; live state is verified at the build unit, not asserted in prose | D6, D20; open Q4 |
| AD10 | Document-first and one optional ledger | All content data are versioned documents via `documents.*`; at most one proposed `content_delivery` table, only if measured, expand-only with RLS `ENABLE` + `FORCE` pattern from `migrations/0191_site_publish.sql` | A table per document type; speculative tables now | One record per fact (AP-11) and no speculative aggregate (AP-09); the document store already carries versioning and tenant scope | D17 |
| AD11 | Gates, duties and bounded loops | Deterministic checks always block; fresh-agent critique quotes failing text/region and loops at most three attempts on failing parts only; builder ≠ certifier; no auto-merge/auto-send; single bounded status read; no CI watch loops; public-safe and public-link checks before PR | Model prose overrides checks; single-pass review; auto-merge; watch loops | Reproducible gates plus honest editorial review; bounded effort; PR is the human gate; lane discipline | D6, D9, D10, D11, D14, D20 |
| AD12 | Milestones and rollout order | M1 deterministic vertical slice (website page end to end, no LLM workflow); M2 orchestration/depth and channel adapters; M3 optional depth; U5/U10/U12 may run in parallel with U1/U2 in M1 | Workflow first; all channels in M1; one huge unit | Proves seams before orchestration and bounds M1 exit; five work packages keep units bounded | D14, D21 |

## Acceptance

Architecture-level acceptance maps the project scenarios `CONTENT.1`–`CONTENT.13` to architectural elements and invariants and to the planned verification suites. Existing W1 tests `crates/actions/tests/w1.rs` and `crates/actions/tests/site_actions.rs` stay green unchanged, as do the blog tests (`crates/actions/tests/blog_publish.rs`, `crates/actions/tests/blog_review.rs`).

| Scenario | Architectural elements / invariants | Planned verification suite / existing check |
|---|---|---|
| `CONTENT.1` | `site.page_spec/2` + `prepare_page_spec_tx` hook, server-owned tenant/review status, `/1` legacy, active refs; I2, I3, AD2 | `crates/actions/tests/content_spec.rs::spec_v2_and_legacy_v1` (planned, WP1); `crates/actions/tests/w1.rs` stays green |
| `CONTENT.2` | `content.evidence_ledger/1`, `content.architecture_audit/1`, `content.evidence_ingest`, `content.evidence_revise`, `supersedes` precedence; I4 | `crates/actions/tests/content_evidence.rs::ledger_trace_and_supersedes` (planned, WP1) |
| `CONTENT.3` | `content.benchmark_record`, `content.leaderboard_snapshot`, existing `crates/domain/src/benchmark/mcnemar.rs` and `crates/domain/src/eval/climb.rs`, `official_rank: false`, caveats; I5 | `crates/actions/tests/content_benchmarks.rs::benchmark_record_paired_and_comparability` and `crates/actions/tests/content_benchmarks.rs::leaderboard_snapshot_official_rank_false` (planned, WP1); existing domain tests |
| `CONTENT.4` | `content.figure_plan/1`, `content.render_chart`, `content.figure_check`, `media.render_mermaid`, `media.render_html` extension; I6 | `crates/actions/tests/content_figures.rs::provenance_freshness_svg_safety` and `crates/actions/tests/media_content_render.rs` (planned, WP2) |
| `CONTENT.5` | `content.copy_check`, `content.evidence_check`, `content.seo_a11y_check`, `content.figure_check`, `content.public_link_check`, pinned `checklist_version`; I7, I13 | `crates/actions/tests/content_checks.rs::copy_evidence_seo_link` (planned, WP2) |
| `CONTENT.6` | `media.qa_page`, `content.qa_record`, `content.qa_report/1` bound to `page_plan_sha`/source commit, `allow_network: false`; I8 | `crates/actions/tests/content_qa.rs::qa_report_and_gate` (planned, WP3); browser QA tests under `apps/media` (planned, WP3) |
| `CONTENT.7` | `content.build_verify` sandbox, `content.page_commit`/`content.page_open_pr`/`content.page_status`, one PR never merged, bounded status, approval-gated merge/cleanup; I9, I10, I11 | `crates/actions/tests/content_delivery.rs::build_verify_one_pr_no_merge` (planned, WP4); migration/RLS test for `content_delivery` if claimed (planned, WP4) |
| `CONTENT.8` | `homepage_manifest_v1`, `content.page_render`, unchanged W1 `site.publish_page`; I12, AD3 | `crates/actions/tests/content_website_adapter.rs::manifest_body_assets_handoff` (planned, WP4); `crates/actions/tests/w1.rs` unchanged |
| `CONTENT.9` | `content.newsletter_send`, `approvals.*`, `email.send`, `email_suppression` checked in `crates/actions/src/email.rs`, M4 consent, no new transport; I11, AD4 | `crates/actions/tests/content_newsletter.rs::approval_gated_send_no_transport` (planned, WP4); existing `crates/actions/src/email.rs` tests |
| `CONTENT.10` | `content.video_input_pack/1`, M5V timeline hand-off, no render action/output, adopts #2433/#2738/#2746/#2711; AD5 | `crates/actions/tests/content_video_inputs.rs::pack_handoff_without_render` (planned, WP4) |
| `CONTENT.11` | Blog boundary unchanged; `content.figure_plan/1` shared by stills/audio/decks; #2742 owns deck export; I12 | Existing `crates/actions/tests/blog_publish.rs` and `crates/actions/tests/blog_review.rs` unchanged; `crates/actions/tests/content_multimedia_assets.rs` (planned, WP2) |
| `CONTENT.12` | Proposed `CONTENT` row, WP1 registration checklist, project context WP1; AD1, AD9 | `python3 scripts/ci/check-content-plan.py --continuity`; updated `crates/store/tests/seed_programme.rs`, `crates/store/tests/seed_runnability.rs`, `crates/store/src/seed_programme.rs`, `crates/actions/tests/programme_refresh.rs` (planned, WP1); `python3 scripts/build-coverage.py --check` and `node docs/design/scripts/check-coverage.cjs` (planned, WP1) |
| `CONTENT.13` | Deterministic vertical slice across I1–I14, `sequence_diagram`, M1 path | `crates/actions/tests/content_e2e.rs::deterministic_vertical_slice` (planned, WP5) and a recorded command transcript in the unit DoD |

## Architecture artefacts

**Register plan (`docs/architecture/content/`).** The register is created by the modeller agents, model-backed and offline-checked, following `docs/architecture/blog-programme/`. It carries **8 models**, **11 artefact bindings**, **4 BPMN process sources + bindings**, no `project_id` (the row is registered later), and the required notation block. Source of record is the committed pack; live rows are created later through the operator path.

`docs/architecture/content/manifest.json`:

```json
{
  "schema": "model-artefacts/v1",
  "project_key": "CONTENT",
  "sources": [
    "docs/plans/inception/CONTENT/00-project-brief.md",
    "docs/plans/inception/CONTENT/01-inception-analysis.md",
    "docs/plans/inception/CONTENT/02-architecture-design.md",
    "docs/plans/content-production.md",
    "docs/SPEC_V2.md §8.1"
  ],
  "models": [
    {"path": "models/a_psa.archimate.json"},
    {"path": "models/b_hld.archimate.json"},
    {"path": "models/c_hld.archimate.json"},
    {"path": "models/e_hld.archimate.json"},
    {"path": "models/b_hld.uml.json"},
    {"path": "models/c_hld.uml.json"},
    {"path": "models/c_hld-model.uml.json"},
    {"path": "models/c_hld-flow.uml.json"}
  ],
  "artefacts": [
    "artefacts/solution_concept.json",
    "artefacts/business_capability_map.json",
    "artefacts/application_communication.json",
    "artefacts/process_application_realization.json",
    "artefacts/logical_data.json",
    "artefacts/project_context_diagram.json",
    "artefacts/benefits_diagram.json",
    "artefacts/business_use_case.json",
    "artefacts/application_use_case.json",
    "artefacts/class_diagram.json",
    "artefacts/sequence_diagram.json"
  ],
  "processes": [
    "artefacts/process-content-page-production.json",
    "artefacts/process-content-newsletter-issue.json",
    "artefacts/process-content-video-input-pack.json",
    "artefacts/process-content-review-correction.json"
  ],
  "notation": {
    "uml": {
      "keys": ["business_use_case", "application_use_case", "class_diagram", "sequence_diagram"],
      "required": true,
      "reason": "the brief names parties and goals for content production, so business and application use-case diagrams are bound; documents and adapter contracts need a class view and the deterministic pipeline a sequence view",
      "sources": ["docs/plans/content-production.md § Target design and § Requirements R1–R20", "docs/plans/inception/CONTENT/02-architecture-design.md § Architecture artefacts"]
    },
    "bpmn": {
      "keys": ["process_flow"],
      "required": true,
      "reason": "the plan names the page production, newsletter issue, video-input pack and review/correction flows as business processes, so BPMN process flows are bound",
      "sources": ["docs/plans/content-production.md § Target design § Channel adapters", "docs/plans/inception/CONTENT/02-architecture-design.md § Architecture artefacts"]
    }
  }
}
```

**Models and views.**

| Model path | Language / version | Phase / plateau | Model authoring_key | View key | artifact_type_key | Viewpoint / diagram_kind | View metamodel |
|---|---|---|---|---|---|---|---|
| `models/a_psa.archimate.json` | archimate 3.2 | a / psa | `content-archimate-a-psa-v1` | `view-solution-concept` | `solution_concept` | Solution Concept | ArchiMate 3.2 |
| `models/b_hld.archimate.json` | archimate 3.2 | b / hld | `content-archimate-b-hld-v1` | `view-capability-map` | `business_capability_map` | Capability Map | ArchiMate 3.2 |
| `models/c_hld.archimate.json` | archimate 3.2 | c / hld | `content-archimate-c-hld-v1` | `view-app-communication`, `view-process-realization`, `view-logical-data` | `application_communication`, `process_application_realization`, `logical_data` | Application Communication; Implementation & Migration / Realization; Data | ArchiMate 3.2 |
| `models/e_hld.archimate.json` | archimate 3.2 | e / hld | `content-archimate-e-hld-v1` | `view-project-context`, `view-benefits` | `project_context_diagram`, `benefits_diagram` | Implementation & Migration / Project; Benefits | ArchiMate 3.2 |
| `models/b_hld.uml.json` | uml 2.5.1 | b / hld | `content-uml-b-hld-v1` | `view-use-case` | `business_use_case` | Use Case / `use_case` | UML 2.5.1 |
| `models/c_hld.uml.json` | uml 2.5.1 | c / hld | `content-uml-c-hld-v1` | `view-app-use-case` | `application_use_case` | Use Case / `use_case` | UML 2.5.1 |
| `models/c_hld-model.uml.json` | uml 2.5.1 | c / hld | `content-uml-c-hld-model-v1` | `view-content-model` | `class_diagram` | Class / `class` | UML 2.5.1 |
| `models/c_hld-flow.uml.json` | uml 2.5.1 | c / hld | `content-uml-c-hld-flow-v1` | `view-content-flow` | `sequence_diagram` | Sequence / `sequence` | UML 2.5.1 |

Each model carries `schema: "model-artefacts/v1"`, `project_key: "CONTENT"`, `language`, `language_version`, `phase_code`, `plateau`, `authoring_key`, `title`, `description`, `elements[]` (`key`, `kind`, `name`, `documentation`) and `relationships[]` (`key`, `kind`, `source`, `target`), plus its `views[]`. Every view carries `key`, `artifact_type_key`, `kind` (`archimate_view` or `uml_diagram`), `name`, `meta` (`viewpoint` + `metamodel: "ArchiMate 3.2"`; for UML `viewpoint`, `metamodel: "UML 2.5.1"`, `diagram_kind`), `objects[]` (`element`, `bounds {x,y,w,h}`, `position`) and `connections[]` (relationship keys). Every placed element must be declared; every connection's ends must both be placed; no element placed twice; ArchiMate `composition`/`aggregation`/`specialization`/`association` connect only same-layer elements, while `assignment`/`realization`/`serving`/`access`/`influence`/`triggering`/`flow` may cross layers; UML `include`/`extend` join `use_case`→`use_case`, `message` joins `lifeline`→`lifeline`, `realization` targets `interface` or `component`.

**Artefact bindings.** Every binding carries `schema: "model-artefacts/v1"`, `project_key: "CONTENT"`, `artifact_type_key`, unique `authoring_key`, `model`, `view`, `title`, `purpose`, `scope`, `stakeholders[]`, `building_block` ("ArchiMate 3.2" or "UML 2.5.1"), `viewpoint`, `metamodel`, `notation`, `ruleset` (`conveyor-archimate-3.2-v1` or `conveyor-uml-2.5.1-v1`), `format: "svg"`, `links[]` (`to` must be a bound type key or `process_flow`; `kind` one of `derivation|realization|reuse|dependency`). Entries derive from the drawn view objects (`entries_from_view` stays true).

| Binding path | artifact_type_key | authoring_key | model | view | title | links (`to`: kind) |
|---|---|---|---|---|---|---|
| `artefacts/solution_concept.json` | `solution_concept` | `content-solution_concept-v1` | `models/a_psa.archimate.json` | `view-solution-concept` | CONTENT — Solution concept | `business_capability_map`: realization |
| `artefacts/business_capability_map.json` | `business_capability_map` | `content-business_capability_map-v1` | `models/b_hld.archimate.json` | `view-capability-map` | CONTENT — Business capability map | `solution_concept`: derivation |
| `artefacts/application_communication.json` | `application_communication` | `content-application_communication-v1` | `models/c_hld.archimate.json` | `view-app-communication` | CONTENT — Application communication | `business_capability_map`: derivation |
| `artefacts/process_application_realization.json` | `process_application_realization` | `content-process_application_realization-v1` | `models/c_hld.archimate.json` | `view-process-realization` | CONTENT — Process/application realization | `business_capability_map`: derivation |
| `artefacts/logical_data.json` | `logical_data` | `content-logical_data-v1` | `models/c_hld.archimate.json` | `view-logical-data` | CONTENT — Logical data | `application_communication`: derivation, dependency |
| `artefacts/project_context_diagram.json` | `project_context_diagram` | `content-project_context_diagram-v1` | `models/e_hld.archimate.json` | `view-project-context` | CONTENT — Project context | `business_capability_map`: derivation |
| `artefacts/benefits_diagram.json` | `benefits_diagram` | `content-benefits_diagram-v1` | `models/e_hld.archimate.json` | `view-benefits` | CONTENT — Benefits | `project_context_diagram`: derivation |
| `artefacts/business_use_case.json` | `business_use_case` | `content-business_use_case-v1` | `models/b_hld.uml.json` | `view-use-case` | CONTENT — Business use case | `business_capability_map`: dependency, realization |
| `artefacts/application_use_case.json` | `application_use_case` | `content-application_use_case-v1` | `models/c_hld.uml.json` | `view-app-use-case` | CONTENT — Application use case | `business_use_case`: dependency, realization |
| `artefacts/class_diagram.json` | `class_diagram` | `content-class_diagram-v1` | `models/c_hld-model.uml.json` | `view-content-model` | CONTENT — Content documents and adapters (class) | `logical_data`: derivation |
| `artefacts/sequence_diagram.json` | `sequence_diagram` | `content-sequence_diagram-v1` | `models/c_hld-flow.uml.json` | `view-content-flow` | CONTENT — Deterministic content pipeline (sequence) | `process_application_realization`: derivation; `application_use_case`: realization |

**BPMN process bindings.** Each binding JSON carries `schema`, `project_key: "CONTENT"`, `artifact_type_key: "process_flow"`, `process_key`, unique `source_key`, `title`, `xml` (relative `.bpmn` path), unique `authoring_key`, `purpose`, `links: [{to: "process_application_realization", kind: "derivation"}]`; the manifest lists the binding JSON, never the `.bpmn`.

| BPMN source | process_key | binding JSON | source_key | authoring_key | Business flow (all gateway outcomes named; bounded loop `loopMaximum` 3) |
|---|---|---|---|---|---|
| `processes/content-page-production.bpmn` | `content-page-production` | `artefacts/process-content-page-production.json` | `content-content-page-production-v1` | `content-process-content-page-production-v1` | Brief and channel target → compose spec and figure plan → render figures/file plan → deterministic checks → (fail: revise failing blocks, bounded, back to checks) → browser QA → (fail: revise failing blocks, bounded) → sandbox build/verify → (fail: delivery refused) → commit content and build outputs on one branch → open one PR → end (never merged) |
| `processes/content-newsletter-issue.bpmn` | `content-newsletter-issue` | `artefacts/process-content-newsletter-issue.json` | `content-content-newsletter-issue-v1` | `content-process-content-newsletter-issue-v1` | Issue brief and approved recipient set → preview/QA → (fail: revise issue, bounded, back to preview) → request distinct-reviewer approval → (not approved/self-approved: end, no send) → send one existing `email.send` per consented recipient → end (one usage record per send) |
| `processes/content-video-input-pack.bpmn` | `content-video-input-pack` | `artefacts/process-content-video-input-pack.json` | `content-content-video-input-pack-v1` | `content-process-content-video-input-pack-v1` | Video brief → compose pack referencing brief/script → attach storyboard, narration, captions, music, asset manifest → record M5V timeline hand-off → (incomplete: complete missing references, bounded, back to compose) → end handed off (no render task) |
| `processes/content-review-correction.bpmn` | `content-review-correction` | `artefacts/process-content-review-correction.json` | `content-content-review-correction-v1` | `content-process-content-review-correction-v1` | Grounding audit raised → collect pinned evidence per disputed claim → (no evidence: end recorded as open question) → record correction citing evidence → write new ledger revision superseding the old claim → re-run evidence check → (pass: end resolved; fail: end refused until superseded claims replaced) |

BPMN XML rules for all four: one `<definitions>` with one `<process id="<process_key>" name="..." isExecutable="false">`; business wording on every activity/gateway; decision gateway (`exclusiveGateway`/`inclusiveGateway`) outgoing flows each carry a unique `name` (or `conditionExpression`); every `endEvent` has an incoming flow; every node is reachable from the start event; every cycle contains an activity carrying `<standardLoopCharacteristics loopMaximum="3"/>`; no `subProcess` without flow; `xmllint` XSD valid (`vendor/bpmn20/xsd/BPMN20.xsd`); **zero findings** under `python3 scripts/ci/bpmn-validate.py --source <file>` (the baseline ratchet may only shrink, never grow). No video-render, auto-send or auto-merge task appears in any flow.

**Frozen key vocabulary.** Modellers use exactly these keys and names (no new keys without updating this contract).

- **Data objects (`kind: data_object`, `logical_data` view and class diagram):** `do-content-spec` "Content spec (site.page_spec/2)", `do-content-brief` "Content brief (content.content_brief/1)", `do-evidence-ledger` "Evidence ledger (content.evidence_ledger/1)", `do-architecture-audit` "Grounding audit (content.architecture_audit/1)", `do-figure-plan` "Figure and asset plan (content.figure_plan/1)", `do-qa-report` "QA report (content.qa_report/1)", `do-video-input-pack` "Video-input pack (content.video_input_pack/1)", `do-newsletter-issue` "Newsletter issue spec and recipient set", `do-delivery-record` "Delivery record (content_delivery, proposed only if measured)", `do-page-plan` "Rendered content plan and channel file plan".
- **Application components (`kind: application_component`):** `app-engine` "Conveyor engine", `app-registry` "Builtin action registry", `app-content-core` "Content core", `app-docs` "Document store", `app-workflow` "Content workflow and card type", `app-media-runner` "Media and render runner", `app-browser-qa` "Browser QA runner", `app-build-verify` "Sandbox build/verify runner", `app-git-lane` "Git delivery lane", `app-website-adapter` "Website adapter (homepage_manifest_v1)", `app-newsletter-gate` "Newsletter gate", `app-video-handoff` "Video-input hand-off".
- **Business capabilities (`kind: capability`, capability map):** `cap-content` "Content production" (root), `cap-content-spec` "Content specification", `cap-evidence` "Evidence and corrections", `cap-figures` "Figures and assets", `cap-checks` "Deterministic checks", `cap-qa` "Browser QA", `cap-build-verify` "Build and verify", `cap-delivery` "Delivery and channel hand-off", `cap-orchestration` "Orchestration and fresh roles", `cap-workbench` "Content workbench".
- **Work packages and deliverables (`kind: work_package` / `deliverable`, `view-project-context`, `wp-*` composed of `dl-*`):** `wp1-content-contract` "WP1 Content contract, evidence and corrections (and registration)" → `dl1-content-contract`; `wp2-figures-checks` "WP2 Figures, deterministic checks and shared multimedia assets" → `dl2-figures-checks`; `wp3-qa-build-verify` "WP3 Browser QA report/gate and sandboxed build/verify" → `dl3-qa-build-verify`; `wp4-delivery-adapters` "WP4 Delivery adapters and governance (website, delivery lane, newsletter, video hand-off)" → `dl4-delivery-adapters`; `wp5-orchestration-ui-proof` "WP5 Orchestration, roles, UI and end-to-end proof" → `dl5-orchestration-ui-proof`. Each deliverable is named "<WP title> — deliverable".
- **Requirements (`kind: requirement`, `view-solution-concept`):** `req-r1` … `req-r20`; each element's `name` is the exact Requirement text of the matching R row in the Requirements table above.
- **Supporting keys (fixed, optional only where irrelevant to a view):** motivation — `stakeholder-tenant` "Tenant content owner", `stakeholder-sro` "SRO / programme board", `stakeholder-reader` "Reader / audience", `drv-content` "Content production is fragmented across channels", `goal-content` "One governed channel-neutral content path", `outcome-verified` "Content is checked, provenanced and approved before delivery", `outcome-owned` "One owning row for the content core with channel specifics preserved"; business services — `svc-content` "Content production core", `svc-delivery` "Channel delivery and hand-off", `svc-review` "Content review and QA"; business process/functions — `biz-content-production` "Content production" composing `fn-spec` "Content specification", `fn-evidence` "Evidence and corrections", `fn-figure` "Figures and assets", `fn-check` "Deterministic checks", `fn-qa` "Browser QA", `fn-build-verify` "Build and verify", `fn-deliver` "Delivery and channel hand-off", `fn-orchestrate` "Orchestration and workbench".
- **Use-case keys:** business actors `actor-commissioner` "Commissioner", `actor-researcher` "Researcher", `actor-author` "Content author", `actor-reviewer` "Distinct reviewer", `actor-editor` "Fresh editor/verifier", `actor-operator` "Tenant operator", `actor-reader` "Reader / audience"; business use cases `uc-commission` "Commission content", `uc-ground` "Ground claims in pinned evidence", `uc-figure` "Plan and render figures and assets", `uc-check` "Run deterministic checks", `uc-qa` "Run browser QA", `uc-deliver` "Deliver through the channel adapter", `uc-newsletter` "Prepare and approve a newsletter issue", `uc-video` "Package video inputs for the studio", `uc-correct` "Correct a claim by superseding evidence". Application use-case actors `actor-workflow` "Content workflow run", `actor-agent` "Fresh agent role", `actor-approver` "Distinct reviewer / approver"; application use cases `auc-compose-spec` "Compose the content spec at /2", `auc-ingest-evidence` "Ingest pinned evidence into the ledger", `auc-revise-evidence` "Revise evidence with supersedes", `auc-render-figures` "Render and check figures", `auc-run-checks` "Run deterministic checks", `auc-record-qa` "Run browser QA and record the report", `auc-build-verify` "Run sandboxed build and verify", `auc-open-pr` "Commit and open exactly one PR", `auc-website-adapter` "Emit the website file plan", `auc-newsletter-send` "Send a newsletter issue behind approval", `auc-video-pack` "Build the video-input pack", `auc-workbench` "Read content status in the workbench".
- **Application services (`kind: application_service`):** `as-evidence` "Evidence ingest and revise service", `as-render` "Figure and content render service", `as-checks` "Deterministic checks service", `as-qa` "Browser QA service", `as-build-verify` "Sandbox build/verify service", `as-delivery` "Git delivery service", `as-newsletter` "Newsletter send service", `as-video-pack` "Video-input pack service", `as-website-adapter` "Website file-plan service".
- **Class diagram keys:** classes `cls-content-spec` "Content spec (site.page_spec/2)", `cls-content-brief` "Content brief", `cls-evidence-ledger` "Evidence ledger", `cls-architecture-audit` "Architecture (grounding) audit", `cls-figure-plan` "Figure plan", `cls-qa-report` "QA report", `cls-video-input-pack` "Video-input pack", `cls-delivery-record` "Delivery record", `cls-page-plan` "Content page plan"; interfaces `if-website-adapter` "Website adapter (homepage_manifest_v1)", `if-newsletter-gate` "Newsletter gate", `if-video-handoff` "Video-input hand-off". Components `comp-content-core` "Content core" and `comp-engine` "Conveyor engine" realize the three adapter interfaces.
- **Sequence lifelines:** `ll-workflow` "Content workflow run", `ll-spec` "Content spec", `ll-evidence` "Evidence ledger", `ll-figure` "Figure render", `ll-checks` "Deterministic checks", `ll-qa` "Browser QA", `ll-adapter` "Channel adapter", `ll-git` "Git delivery lane", `ll-gate` "Approval gate"; connect with `message` (lifeline → lifeline), order by object `position`.

**Traceability — requirement to artefact/process.**

| Artefact / process | Realises requirements |
|---|---|
| `solution_concept` | R1, R2, R15, R19 |
| `business_capability_map` | R8, R12, R13, R15, R18, R19 |
| `application_communication` | R5, R6, R9, R10, R11, R13, R14, R15, R16, R17 |
| `process_application_realization` | R8, R10, R11 |
| `logical_data` | R1, R2, R3, R4, R5, R6, R7, R9, R11, R16, R17, R18 |
| `project_context_diagram` | R19, R20 |
| `benefits_diagram` | R19, R20 |
| `business_use_case` | R12 |
| `application_use_case` | R4, R6, R8, R9, R12, R13, R17 |
| `class_diagram` | R1, R2, R3, R7, R14 |
| `sequence_diagram` | R5, R7, R10, R14, R16, R20 |
| process `content-page-production` | R1, R2, R3, R7, R9, R10, R11, R13, R14, R18, R20 |
| process `content-newsletter-issue` | R16 |
| process `content-video-input-pack` | R17 |
| process `content-review-correction` | R3, R4, R8, R12 |

**Modeller checks.** `python3 -I scripts/model-artefacts.py --check --project CONTENT` offline (profile kinds, endpoint rules, viewpoints, unique keys/authoring keys, one binding per type, links and notation); `python3 scripts/ci/bpmn-validate.py` (XSD + semantic rules, zero new findings); `python3 -I scripts/ci/check-modelling-skills.py --all`; and `python3 scripts/ci/check-content-plan.py --definition`. Live apply/publish (`--apply`, `--verify --project CONTENT`) waits on the first build unit's registration of the CONTENT row (`project_id` passed explicitly at that unit); approval and procedure gates stay with the distinct approver per AD9.
