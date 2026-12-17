# CONTENT — Content production — Inception analysis

Project: CONTENT — Content production (proposed) · Track: content capability · Plan:
`docs/plans/content-production.md`
Unit: inception (no delivery unit claimed) · Dependencies: related rows W1, BLOG-PROGRAMME, M5A,
M5T, M5V, M4, M8, C1; related open issues below; external `websites` repository (private)
Baseline: `main@5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, measured 2026-12-16; every
current-state citation is re-checked at this baseline.

- **Status:** draft
- **Version:** 1
- **Author / date:** solution-architect / 2026-12-16
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** CONTENT — Content production · proposed project row · plan `docs/plans/content-production.md`
- **Rationale:** Establish what exists, what is absent and what is reused for channel-neutral content production, and record the ownership and authority tensions the architecture must settle.
- **Published document / contract:** pending — the project row is registered by the first build unit; no contract is claimed
- **ADM phase / plateau:** Preliminary and A · PSA/HLD (proposed)
- **Entries:** current state, reuse sources, build vs reuse, ownership and dedupe, authority tension, risks
- **Derivation / realization / reuse / dependency:** derived from the approved design assignment plan (2026-12-16), the local page-production input plan (U1–U17, D1–D14), W1 at `55fa01c448`, the blog programme and the merqi v2 rows; reuse sources cited below; related rows and open issues listed below.
- **Links:** `00-project-brief.md`; `02-architecture-design.md`; `docs/plans/content-production.md`; `docs/plans/content-production/issue-map.md`

## Current state

Every row cites `path:symbol`, an action name in `docs/design/data/actions.json`, a migration
table, or an explicit ABSENT finding at the baseline. Proposed names are not current state.

**Built — W1 page spec and governed publish seam.** Landed at `55fa01c448` (PR #2707 merged).
`crates/actions/src/site/page_spec.rs:PAGE_SPEC_SCHEMA` is `site.page_spec/1`;
`prepare_page_spec_tx` validates `meta.page_spec` and is called by the `documents.compose` and
`documents.update` hook in `crates/actions/src/documents/actions.rs` (the page-spec handler is in
`crates/actions/src/site/page_spec.rs`, there is no separate `site.page_spec` action).
`site.publish_page` is a registered action in `docs/design/data/actions.json`: it requires a
distinct-reviewer approval on gate `site.publish_page` target `page_spec/<doc_id>` after the latest
version, refuses self-approval, and posts `site.page_bundle/1` to
`tenant.settings.site_inventory.harness_url`. `site.inventory_list` reads the tenant
`site_inventory` mapping. Events: `web_page_spec.drafted`, `web_page_spec.updated`,
`web_page_spec.published`, `web_page_spec.publish_failed`. Tests: `crates/actions/tests/w1.rs`.

**Built — deterministic site plan, publish and verify.** `site.plan` (`crates/actions/src/site/plan.rs`),
`site.publish` (`crates/actions/src/site/publish.rs`: branch `site/<site>`, one PR, adopt the
same plan, refuse a changed plan, never merge) and `site.verify` (`crates/actions/src/site/verify.rs`)
are registered in `docs/design/data/actions.json` and landed at `41f966f24e` (#2577).
`migrations/0191_site_publish.sql:site_publish` is the expand-only ledger with
`ENABLE` + `FORCE ROW LEVEL SECURITY` and the `tenant_isolation` policy. Tests:
`crates/actions/tests/site_actions.rs`.

**Built — document store and revisions.** `crates/actions/src/documents/actions.rs` and
`crates/store/src/document.rs` carry `documents.create`, `documents.compose`, `documents.update`,
`documents.get`, `documents.list`, `documents.publish`, `documents.request_publish`,
`documents.revision_get`, `documents.revision_list` and `documents.revision_restore` (registered in
`docs/design/data/actions.json`). Documents are versioned with tenant scope; `meta` carries typed
formats.

**Built — BLOG-PROGRAMME.** 38 `blog.*` actions are registered in `docs/design/data/actions.json`;
they live in `crates/actions/src/blog/` (`mod.rs` and sibling modules) plus
`crates/actions/src/blog_start.rs` (`blog.start`) and `crates/actions/src/blog_commission.rs`
(`blog.commission_check`). The family includes (`blog.manifest_parse`, `blog.contract_check`,
`blog.dossier_merge`, `blog.dossier_validate`, `blog.dossier_export`, `blog.render`,
`blog.og_render`, `blog.publish`, `blog.review_converge`, `blog.review_certify`,
`blog.verify_retrieval`, …); `crates/blog/src/` carries `model`, `claim_map`, `figure`, `render`,
`review`, `vocabulary` and `index_check`. `migrations/0167_blog_evidence.sql` creates the five
typed tables `blog_claim`, `blog_artefact`, `blog_open_question`, `blog_article_evidence` and
`blog_review`. Workflows `blog.research`, `blog.divergent_authoring` and `blog.review` are in
`seed/processes/workflows/catalogue.yaml`; the card type is `seed/processes/types/blog_article.yaml`
and `seed/catalogue.json` carries `blog_programme` and `blog_article`. Plans: `docs/plans/blog/00-INDEX.md`
(phases 1–3 and the phase-4 article pipeline landed via #2574, closed). Register:
`docs/architecture/blog-programme/manifest.json` (8 models, 11 artefacts, 5 processes).

**Built — media, produce, storyboard, narration, music, decks and browser primitives.** The
registry `docs/design/data/actions.json` carries 23 `media.*` actions (`media.render_html`,
`media.generate_image`, `media.generate_svg`, `media.generate_deck`, `media.inspect_app`,
`media.run_gherkin`, `media.record_browser`, `media.render_timeline`, `media.render_segment`,
`media.captions`, `media.export_captions`, `media.transcribe`, `media.generate_video`,
`media.compile_video`, `media.produce_video`, `media.mux_video`, `media.concat_audio`,
`media.analyze_audio`, `media.analyze_video`, `media.ocr`, `media.probe_video`, `media.thumbnail`,
`media.capabilities`), 15 `produce.*` actions (`produce.brief`, `produce.asset`, `produce.script`,
`produce.storyboard`, `produce.still`, `produce.qc`, `produce.deliver`, `produce.render`,
`produce.speech`, `produce.deck`, `produce.run`, `produce.blueprints`, `produce.redesign`,
`produce.publish_youtube`, `produce.walkthrough`), 12 `storyboards.*`, 4 `narration.*`, 3
`music.*`, 4 `decks.*` (`decks.render`, `decks.templates`, `decks.slide_preview`, `decks.animate`)
and `studio.project_create`/`studio.*`. The browser executor is
`apps/media/src/browser/cdp.rs` and siblings (`inspect.rs`, `gherkin.rs`, `produce.rs`, `record.rs`,
`render.rs`). There is no `captions.*` family; captions are `media.captions`/`media.export_captions`.

**Built — research, benchmark and evaluation primitives.**
`crates/actions/src/integrations/research_evidence.rs` and `docs/design/data/actions.json`
register `research.repo_snapshot`, `research.repo_read`, `research.web_capture`,
`research.media_search`, `research.media_transcript`, `research.papers_search`,
`research.book_query` and `research.artifact_lookup`. `crates/domain/src/benchmark/mcnemar.rs`
and `crates/domain/src/eval/climb.rs` implement paired comparison; `benchmark_runs.*`, `eval_*`
and `eval_climbs.*` are registered actions.

**Built — email, approval and delivery governance.** `crates/actions/src/email.rs` registers
`email.send` (single recipient, subject, plain text and optional HTML body; checks
`email_suppression` server-side and refuses `422 recipient_suppressed`; writes one `email_send`
row and one `usage_event` per send). `migrations/0193_email_sender.sql`,
`migrations/0194_email_suppression.sql` and `migrations/0195_email_send.sql` carry the substrate.
`lead.capture` is registered. Governance primitives exist: `approvals.request`, `approvals.decide`,
`development_projects.*`, `verify.command` (`crates/actions/src/verify.rs`), `dev.*`
(`crates/actions/src/development.rs`) and `crates/actions/src/integrations/github.rs`.

**Built — workflow engine, agents and prompts.** `crates/workflow/src/engine.rs`; registered
actions `workflow_runs.start`, `workflows.*`, `agent.run`, `prompt_recipes.*`,
`capability_agents.*`, `capability_domains.*`, `inference.chat`, `feedback.create`, `runs.*`.
`seed/role-agents.json` and `seed/processes/types/` (including `blog_article.yaml`) exist.

**Built — programme register, counts and register tooling.** `seed/programme.json` carries 71
projects, including `W1`, `BLOG-PROGRAMME`, `M5A`, `M5B`, `M5C`, `M5T`, `M5V`, `M4`, `M8` and `C1`;
there is no `CONTENT` row. M8 is the new-row precedent: #2779 (closed) added the M8 row and
`docs/plans/merqi/M8/strategy-capability.md`. The project count is pinned in
`crates/actions/tests/programme_refresh.rs:52` (71), `crates/store/src/seed_programme.rs:795`
(71), `crates/store/tests/seed_programme.rs` (72 created / 71 projects / 72 skipped) and
`crates/store/tests/seed_runnability.rs` (72 created / 71 projects). Register and modelling tools
exist: `scripts/model-artefacts.py`, `scripts/ci/check-modelling-skills.py`,
`scripts/ci/bpmn-validate.py`; the register precedent is `docs/architecture/blog-programme/`.

| Area | Evidence at baseline | State |
|---|---|---|
| W1 content spec `/1` | `crates/actions/src/site/page_spec.rs:PAGE_SPEC_SCHEMA`; `crates/actions/src/documents/actions.rs` hook | EXISTS |
| W1 inventory and harness publish | `site.inventory_list`, `site.publish_page` in `docs/design/data/actions.json` | EXISTS |
| Deterministic site plan/publish/verify | `site.plan`, `site.publish`, `site.verify`; `migrations/0191_site_publish.sql:site_publish` | EXISTS |
| Blog pipeline (actions, tables, workflows) | `crates/actions/src/blog/mod.rs`; `migrations/0167_blog_evidence.sql`; `seed/processes/workflows/catalogue.yaml` | EXISTS |
| Channel-neutral content spec `/2` | `PAGE_SPEC_SCHEMA` is `/1` only; no `content.*` schema or action | ABSENT |
| Content brief, evidence ledger, figure plan, QA report, audit formats | no `content.*` action/schema in `docs/design/data/actions.json` or `crates/actions/src/` | ABSENT |
| Evidence/benchmark/leaderboard/core check actions | `content.evidence_ingest`, `content.benchmark_record`, `content.leaderboard_snapshot`, `content.evidence_revise`, `content.copy_check`, `content.evidence_check`, `content.seo_a11y_check`, `content.figure_check`, `content.render_chart`, `content.public_link_check` absent from `docs/design/data/actions.json` | ABSENT |
| Mermaid/QA/build-verify/delivery actions and runners | `media.render_mermaid`, `media.qa_page`, `content.build_verify`, `content.page_render`, `content.page_commit`, `content.page_open_pr`, `content.page_status`, `content.qa_record`, `content.page_list`, `content.page_get` absent from `docs/design/data/actions.json` | ABSENT |
| Delivery ledger | no `content_delivery` table in `migrations/` | ABSENT |
| Newsletter issue/approval send | no `newsletter.*` action; `email.send` is single-recipient; `email_suppression` exists in `migrations/0194_email_suppression.sql` | ABSENT (composition to build) |
| Video-input pack hand-off | `produce.*`, `storyboards.*`, `narration.*`, `media.*`, `decks.*` exist; no pack format or hand-off action | ABSENT |
| Seeded content card type and workflow | no `page_publication`/`content_publication` in `seed/catalogue.json`; no type file in `seed/processes/types/`; no workflow in `seed/processes/workflows/catalogue.yaml` | ABSENT |
| Fresh role prompt/checklist pack | no content-production prompt pack; `seed/role-agents.json` and `prompt_recipes.*` exist | ABSENT |
| Workbench UI | no content pages screen; `apps/web/src/screens/` pattern exists | ABSENT |
| CONTENT project row | `seed/programme.json` has 71 projects and no `CONTENT`; pinned counts above | ABSENT |
| `docs/architecture/content/` register | `git ls-tree main docs/architecture` carries no `content` directory | ABSENT (to create) |
| `docs/plans/content-production.md`, `docs/plans/inception/CONTENT/`, `scripts/ci/check-content-plan.py` | absent at `main@5a1b6912f2`; created by this design lane | ABSENT at baseline; created by this design lane |

## Reuse sources

| Source (`path:symbol`) | Kind | Analysis question |
|---|---|---|
| `crates/actions/src/site/page_spec.rs:prepare_page_spec_tx`; actions `site.inventory_list` and `site.publish_page` (`docs/design/data/actions.json`); `migrations/0191_site_publish.sql:site_publish` | repo | how is the `/1` spec validated, gated and published, and what does `/2` extend without breaking `/1`? |
| `crates/actions/src/documents/actions.rs`, `crates/store/src/document.rs` | repo | can the brief, ledger, figure, QA and audit formats live as versioned documents through the existing meta hook? |
| `crates/actions/src/site/plan.rs:plan`, `publish.rs:site_publish`, `verify.rs`, `migrations/0191_site_publish.sql:site_publish` | repo | which deterministic plan/hash, single-PR adoption, never-merge and RLS ledger patterns are reused? |
| `crates/actions/src/blog/`, `crates/blog/src/{model,claim_map,figure,render,review,index_check}.rs`, `migrations/0167_blog_evidence.sql`, `seed/processes/workflows/catalogue.yaml` | repo | which blog actions, tables, workflows and publish pattern stay untouched, and which pure patterns generalise? |
| `crates/actions/src/media.rs`, `apps/media/src/browser/cdp.rs`, `crates/actions/src/produce/`, `crates/actions/src/integrations/research_evidence.rs` | repo | which render, capture, browser and production primitives are extended or composed? |
| `crates/domain/src/benchmark/mcnemar.rs`, `crates/domain/src/eval/climb.rs`, `crates/actions/src/benchmark/`, `crates/actions/src/eval/` | repo | which paired statistics and comparability computations already exist? |
| `crates/actions/src/{development.rs,verify.rs,integrations/github.rs}`, `crates/workflow/src/engine.rs`, `crates/actions/src/prompt/recipes.rs`, `seed/role-agents.json` | repo | which delivery, workflow, agent and prompt primitives are composed? |
| `crates/actions/src/email.rs:email_send`, `migrations/0193_email_sender.sql`, `migrations/0194_email_suppression.sql`, `migrations/0195_email_send.sql` | repo | how does the newsletter channel compose `email.send`, suppression and approval without a new transport? |
| `docs/design/data/actions.json` (`produce.*`, `storyboards.*`, `narration.*`, `music.*`, `decks.*`, `media.*`, `studio.*`) | repo | which video-input and multimedia assets exist as actions and are only referenced? |
| `seed/programme.json`, `seed/programme-definition.json`, `crates/store/tests/seed_programme.rs`, `crates/actions/tests/programme_refresh.rs`, `crates/store/tests/seed_runnability.rs`, `scripts/build-coverage.py`, `docs/design/scripts/check-coverage.cjs` | repo | what must the first build unit update to register the CONTENT row and satisfy coverage? |
| `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md`, `D10-m5t-content-tool-estate.md`, `D11-video-editing-studio.md`, `V2-ROADMAP.md`, `M5A/M5T/M5V` briefs, `M8/strategy-capability.md` | repo | which row owns which channel, where does the `websites` renderer ruling sit, and what is the video authority tension? |
| `docs/SPEC_V2.md` §0.4, §8.1, §12 (W1), §15.1 (D82, D84) | repo | what is the page/harness boundary and the deferred-video ruling? |
| `docs/plans/inception/W1/`, `docs/plans/inception/BLOG-PROGRAMME/`, `docs/architecture/blog-programme/manifest.json` | repo | what is the brief, analysis, architecture and register precedent? |
| the `websites` repository (private; the estate website repository) | estate (external) | what renderer contract does the website adapter target (D12 ruling 5)? Name by role only. |
| the page-production input plan (outside the repository) | source (local) | which units U1–U17 and decisions D1–D14 are re-grounded and generalised? |

## Build vs reuse

| Candidate | Decision | Boundary / constraint |
|---|---|---|
| Content spec | extend W1 `site.page_spec/1` to proposed `site.page_spec/2` in `documents.meta.page_spec`; `/1` accepted as legacy | one spec document format for every channel; no raw HTML; unknown block kinds refused |
| Content brief, ledger, figure plan, QA report, grounding audit | build as proposed conveyor documents (`content.content_brief/1`, `content.evidence_ledger/1`, `content.figure_plan/1`, `content.qa_report/1`, `content.architecture_audit/1`) through `documents.*` | document-first; no content tables; one delivery ledger only if measured |
| Evidence ingestion and claim/correction precedence | build proposed actions over existing `research.repo_*`/`web_capture` reads and the GitHub transport (`crates/actions/src/integrations/github.rs`) | full-commit pin required; uncommitted worktree reads refused; typed absence is an open question |
| Benchmark and leaderboard normalisation | build pure/normalising actions; reuse `crates/domain/src/benchmark/mcnemar.rs` and `crates/domain/src/eval/climb.rs` | no second paired-stat implementation; `official_rank: false`; caveats required |
| Figure and asset rendering | extend `media.render_html` and add proposed runner kinds; reuse `media.generate_svg`, `crates/render` | pinned Mermaid version; static SVG only; source→render sha provenance |
| Deterministic checks | build proposed pure check actions; reuse `analyse.site`/content analysis patterns | deterministic failures block; allowlisted exemptions recorded; no model override |
| Browser QA | build proposed `media.qa_page` runner kind over `apps/media/src/browser/cdp.rs` | one Chromium per pod (existing `LaunchLock`); local loopback server; no network by default |
| Build/verify runner | build proposed sandbox runner kind and action | repository-admin configured profiles only; no write token; no egress default; caps |
| Git delivery lane | build proposed actions over the GitHub transport; reuse the `site.publish`/blog single-PR adopt-never-merge pattern; one proposed `content_delivery` ledger if measured | one PR per plan; never merge; one bounded status read; RLS ENABLE+FORCE like `0191_site_publish.sql` |
| Roles, prompts, workflow and card type | reuse `agent.run`, `prompt_recipes.*`, `capability_agents.*`, `crates/workflow/src/engine.rs`, `seed/processes/`; seed a proposed content card type and workflow | fresh agents; strict `allowed_actions`; bounded review loop; serial engine with existing `foreach` |
| Workbench UI | reuse action invocation and `apps/web/src/screens/` patterns; proposed read actions `content.page_list`/`content.page_get` | action-driven controls only; no hand-written API routes |
| Website adapter | build a versioned repo-native adapter emitting manifest/body/assets; keep W1 `site.publish_page` unchanged | no renderer, build script, hosting or cluster ownership; renderer change is a harness request |
| Blog channel | reuse BLOG-PROGRAMME actions, five typed tables, workflows and publish pattern unchanged | no fork of the blog contract, paths or kinds; shared pure patterns only |
| Newsletter channel | build proposed issue spec/preview/send gate composing existing `email.send` + `email_suppression` + `approvals.*` + M4 consent | no new transport; single-recipient send loop; no auto-send or bulk send; distinct approver |
| Video-input channel | build a proposed `content.video_input_pack/1` hand-off referencing existing `produce.*`, `storyboards.*`, `narration.*`, `media.*` and M5V | no rendering action; adopts open units; M5V renders |
| Other multimedia | reuse figure/asset plan and checks; reuse `decks.*`, `produce.still`, `media.*` | deck theme/export stays with #2742 |
| Project row | register a proposed new row `CONTENT` in the first build unit; reuse the M8 (#2779) precedent | channel specifics stay on existing rows; no umbrella `MERQI-V2` row (ruling 25) |

**Ownership and dedupe.** No existing row owns the channel-neutral core: W1 owns `site.*` and the
websites harness seam (`seed/programme.json:W1`; `docs/plans/web-presence.md`), BLOG-PROGRAMME owns
the blog seam (`seed/programme.json:BLOG-PROGRAMME`; `docs/plans/blog/00-INDEX.md`), M5A/M5T/M5V
own content creation, the tool estate and the video studio (`seed/programme.json:M5A/M5T/M5V`;
their M0 briefs), M4 owns email/consent/campaigns (`seed/programme.json:M4`;
`crates/actions/src/email.rs`), M8 owns approved strategy claims and brand identity
(`docs/plans/merqi/M8/strategy-capability.md`), M5B/M5C own analysis and website review, and C1
owns measurement. The cheapest false ownership would be to attach a new capability to one of them
and contradict its boundary; the M8 precedent (#2779, ruling 31) is a new row for a new capability,
and ruling 25 forbids an umbrella `MERQI-V2` row. Decision: a proposed new project row `CONTENT`
with channel specifics remaining on the existing rows; registration is deferred to the first build
unit because the design lane is docs-only and `seed/programme.json` has no `CONTENT` row with
pinned counts in four test files. Open units #2433, #2738, #2746, #2742, #2484, #2711 and #2439
are adopted or referenced, not duplicated; closed #2652 (W1), #2574 (blog pipeline) and #2779
(roadmap + M8) are cited, and #1290 is the rollup.

**Authority tension — D82/D84 against merqi D10/D11/D12.** SPEC_V2 §0.4, D82 and D84
(2026-12-13) place website content under the W1 boundary with website scaffolding and hosting in a
shared harness the conveyor does not own, and keep video and render production deferred, requiring
a new owner decision for a video capability. The merqi decisions D10 (2026-12-06) and D11
(2026-12-07) place video/render in v1 through tenant-registered providers and M5V as the video
editing studio, and D12 (2026-12-12, rulings 5 and 13) says conveyor authors websites and the
`websites` repository (private, conveyor-maintained) renders them, amending D7/D9 for external
publishing. These are not silently reconciled here: the open question in
`docs/plans/content-production.md` records the tension and the recommendation — CONTENT produces
video-input packs and hand-off only (no rendering), M5V owns rendering under D11, the website
adapter emits the renderer contract into the `websites` repository beside W1's kept
`site.publish_page` seam, and the owner/SRO records a dated reconciling decision between D84 and
D10/D11. D82's "does not own the harness" is met by both paths: conveyor emits content/file plans
and never owns the renderer or hosting.

## Risks

| Risk | What breaks | Check |
|---|---|---|
| Harness boundary crossed | conveyor reimplements rendering/hosting or edits a renderer repo | the adapter contract emits files only; W1 scenarios in `crates/actions/tests/w1.rs` stay green; the `websites` repo is external by role |
| Duplicate row or unit | CONTENT overlaps W1, BLOG-PROGRAMME, M5A, M4, M8 or an open unit | ownership table; adoption list; `python3 scripts/ci/check-content-plan.py --continuity`; no umbrella merqi row |
| Blog fork | blog contract, paths, kinds or actions change | blog tests and `crates/actions/src/blog/` unchanged; only generic pure patterns reused |
| Video authority unresolved | D84 and D10/D11 are applied inconsistently | open decision recorded; CONTENT exposes no render action; M5V owns render; owner/SRO reconciles |
| Evidence and provenance drift | stale claims, mismatched W/L/T, branch reruns labelled committed, mock labelled product UI | deterministic checks fail closed; pinned commits and sha256; typed refusals; open questions for absence |
| Unreviewed send, merge or publish | self-approval or auto-send/auto-merge reaches a channel | distinct approver; refusal without approval; one PR never merged; QA gate bound to plan sha |
| Build/verify sandbox abuse | arbitrary commands, write token or egress in the runner | repository-admin profiles only; no write token; no egress default; caps; typed permanent failure |
| Public-detail leak | internal host, private repo slug, tenant id or commit hash in public copy or docs | copy-check rules; `bash scripts/ci/no-private-refs.sh`; role names only in docs |
| CI wait loop | a session blocks on a status watch | single bounded `content.page_status` read; no wait loops |
| Registration breaks the seed | pinned project counts or coverage gate fail | exact checklist in the plan; update the four pinned test files, `scripts/build-coverage.py` and generated coverage; open unit for the non-built project (`docs/design/scripts/check-coverage.cjs`: "a non-built project has no open unit") |
| Scope too large for one unit | M1's 13 units collapse or expand into repo/cluster edits | milestone order; at most five work packages; stop at unit boundaries with handoff contracts |
| Speculative tables | a new table per document type violates one record per fact | document-first; only the proposed `content_delivery` ledger if measured |
| Benchmark/leaderboard overclaim | an official rank or uncaveated comparison is published | `official_rank: false`; required caveats; reference-only labels; refusal rule |
| Newsletter deliverability/consent | send reaches a suppressed recipient or sends without consent | `email.send` checks `email_suppression` server-side; M4 consent; distinct approval; no bulk auto-send |
